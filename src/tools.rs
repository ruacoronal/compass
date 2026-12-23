//! Disk analizi, kopya bulucu, esitleme, arsiv, saglama, kucuk resim.
use crate::app::App;
use crate::fsops::{copy_file, free_space, rand_hex, unique, Policy, Trash};
use crate::index::{scan, Excludes, Store, DEL, DIR, LINK, NONE};
use crate::jobs::Job;
use anyhow::{bail, Context, Result};
use parking_lot::RwLock;
use rayon::prelude::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::*};

/// Indekste varsa oradan, yoksa yerinde tarayarak calisir.
pub fn with_store<T>(app: &App, path: &Path, f: impl FnOnce(&Store, u32) -> T) -> Result<T> {
    if !app.index.scanning.load(Relaxed) {
        let s = app.index.store.read();
        if let Some((id, true)) = s.lookup(path) { return Ok(f(&s, id)); }
    }
    if !path.is_dir() { bail!("Klasör bulunamadı"); }
    let st = RwLock::new(Store::default());
    scan(&[path.to_path_buf()], &st, &Excludes::new(&[]), &AtomicBool::new(false), false);
    let s = st.into_inner();
    if s.is_empty() { bail!("Klasör okunamadı"); }
    Ok(f(&s, 0))
}

pub fn usage(app: &App, path: &Path, depth: u8) -> Result<Value> {
    with_store(app, path, |s, root| {
        let t = s.totals();
        let mut lvl = vec![0u8; s.len()];
        let mut kids: HashMap<u32, Vec<u32>> = HashMap::new();
        lvl[root as usize] = 1;
        for i in root as usize + 1..s.len() {
            let p = s.parent[i];
            if p == NONE || s.flags[i] & DEL != 0 { continue; }
            let l = lvl[p as usize];
            if l > 0 && l <= depth { lvl[i] = l + 1; kids.entry(p).or_default().push(i as u32); }
        }
        fn node(s: &Store, t: &crate::index::Totals, kids: &mut HashMap<u32, Vec<u32>>, i: u32, top: bool) -> Value {
            let mut c = kids.remove(&i).unwrap_or_default();
            c.sort_unstable_by_key(|&k| std::cmp::Reverse(t.size[k as usize]));
            let max = if top { 200 } else { 24 };
            let ch: Vec<Value> = c.iter().take(max).filter(|&&k| t.size[k as usize] > 0).map(|&k| node(s, t, kids, k, false)).collect();
            json!({"n": s.name(i), "s": t.size[i as usize], "c": t.count[i as usize], "d": s.is_dir(i), "k": ch})
        }
        let mut v = node(s, &t, &mut kids, root, true);
        v["path"] = json!(path.to_string_lossy());
        v
    })
}

fn hash_head(p: &Path, limit: u64) -> io::Result<[u8; 32]> {
    let mut f = File::open(p)?.take(limit);
    let mut h = blake3::Hasher::new();
    let mut b = vec![0u8; 256 << 10];
    loop { let n = f.read(&mut b)?; if n == 0 { break; } h.update(&b[..n]); }
    Ok(*h.finalize().as_bytes())
}

/// Boyut -> ilk 16 KB -> tam icerik. Cogu dosya hic okunmadan elenir.
pub fn duplicates(app: &App, path: &Path, min: u64, job: &Job) -> Result<Value> {
    job.at("Boyutlar karşılaştırılıyor");
    let cand = with_store(app, path, |s, root| {
        let mut inside = vec![false; s.len()];
        inside[root as usize] = true;
        let mut f = vec![];
        for i in root as usize + 1..s.len() {
            let p = s.parent[i];
            if p == NONE || !inside[p as usize] || s.flags[i] & DEL != 0 { continue; }
            if s.flags[i] & DIR != 0 { inside[i] = true; }
            else if s.flags[i] & LINK == 0 && s.size[i] >= min.max(1) { f.push((s.size[i], i as u32)); }
        }
        f.sort_unstable();
        f.chunk_by(|a, b| a.0 == b.0).filter(|g| g.len() > 1).flatten().map(|&(z, i)| (z, PathBuf::from(s.path(i)), s.mtime[i as usize])).collect::<Vec<_>>()
    })?;
    #[cfg(unix)]
    let cand = { // sabit baglantilar ayni veridir, kopya sayilmaz
        use std::os::unix::fs::MetadataExt;
        let mut seen = std::collections::HashSet::new();
        cand.into_iter().filter(|c| fs::symlink_metadata(&c.1).map_or(false, |m| seen.insert((m.dev(), m.ino())))).collect::<Vec<_>>()
    };
    job.items.store(cand.len() as u64, Relaxed);
    type G = HashMap<(u64, [u8; 32]), Vec<(PathBuf, i64)>>;
    let pass = |list: Vec<(u64, PathBuf, i64)>, limit: u64| -> Result<G> {
        let r: Vec<_> = crate::fsops::io_pool().install(|| list.into_par_iter().map(|(z, p, m)| -> Result<_> {
            job.tick()?;
            job.at(p.to_string_lossy());
            let h = match fs::metadata(&p) { Ok(md) if md.len() == z => hash_head(&p, limit), _ => return Ok(None) };
            job.item();
            Ok(match h { Ok(h) => Some((z, h, p, m)), Err(e) => { job.error(p.display(), e); None } })
        }).collect::<Result<Vec<_>>>())?;
        let mut g: G = HashMap::new();
        for (z, h, p, m) in r.into_iter().flatten() { g.entry((z, h)).or_default().push((p, m)); }
        g.retain(|_, v| v.len() > 1);
        Ok(g)
    };
    let head = pass(cand, 16 << 10)?;
    let (tiny, big): (Vec<_>, Vec<_>) = head.into_iter().partition(|((z, _), _)| *z <= 16 << 10);
    let big: Vec<_> = big.into_iter().flat_map(|((z, _), v)| v.into_iter().map(move |(p, m)| (z, p, m))).collect();
    job.items.fetch_add(big.len() as u64, Relaxed);
    let mut all: Vec<_> = pass(big, u64::MAX)?.into_iter().chain(tiny).collect();
    all.sort_unstable_by_key(|((z, _), v)| std::cmp::Reverse(z * (v.len() as u64 - 1)));
    let waste: u64 = all.iter().map(|((z, _), v)| z * (v.len() as u64 - 1)).sum();
    let n = all.len();
    let groups: Vec<Value> = all.into_iter().take(1000).map(|((z, _), mut v)| {
        v.sort_by_key(|x| x.1);
        json!({"size": z, "files": v.iter().map(|(p, m)| json!({"p": p.to_string_lossy(), "m": m})).collect::<Vec<_>>()})
    }).collect();
    Ok(json!({"groups": groups, "count": n, "waste": waste}))
}

// ---- Tek yonlu esitleme ----
#[derive(Default)]
pub struct Diff { pub new: Vec<(String, u64)>, pub changed: Vec<(String, u64)>, pub extra: Vec<(String, u64)>, pub dirs: Vec<String>, pub same: u64 }

fn tree(p: &Path, job: &Job) -> Result<HashMap<String, (u64, i64, bool)>> {
    let mut out = HashMap::new();
    let mut st = vec![(p.to_path_buf(), String::new())];
    while let Some((d, rel)) = st.pop() {
        job.tick()?;
        let b = crate::index::read_batch(&d, &|n| n == ".compass-trash").with_context(|| format!("Okunamadı: {}", d.display()))?;
        for i in 0..b.len() {
            if b.flags[i] & LINK != 0 { continue; }
            let r = if rel.is_empty() { b.name(i).to_string() } else { format!("{rel}/{}", b.name(i)) };
            let dir = b.flags[i] & DIR != 0;
            if dir { st.push((d.join(b.name(i)), r.clone())); }
            out.insert(r, (b.size[i], b.mtime[i], dir));
        }
    }
    Ok(out)
}

pub fn diff(a: &Path, b: &Path, job: &Job) -> Result<Diff> {
    let (ra, rb) = (fs::canonicalize(a)?, fs::canonicalize(b)?);
    if ra.starts_with(&rb) || rb.starts_with(&ra) { bail!("Kaynak ve hedef iç içe olamaz"); }
    job.at("Karşılaştırılıyor");
    let (ta, tb) = rayon::join(|| tree(a, job), || tree(b, job));
    let (ta, mut tb) = (ta?, tb?);
    let mut d = Diff::default();
    for (p, (s, m, dir)) in ta {
        match tb.remove(&p) {
            None if dir => d.dirs.push(p),
            None => d.new.push((p, s)),
            Some((_, _, d2)) if dir && d2 => {}
            Some((s2, m2, false)) if !dir => if s != s2 || (m - m2).abs() > 2 { d.changed.push((p, s)) } else { d.same += 1 }, // FAT 2 sn hassasiyetli
            Some(_) => bail!("Tür çakışması (biri klasör, biri dosya): {p}"),
        }
    }
    d.extra = tb.into_iter().filter(|(_, v)| !v.2).map(|(p, v)| (p, v.0)).collect();
    d.dirs.sort();
    for v in [&mut d.new, &mut d.changed, &mut d.extra] { v.sort(); }
    Ok(d)
}

pub fn sync(a: &Path, b: &Path, remove: bool, trash: &Trash, job: &Job) -> Result<Value> {
    let d = diff(a, b, job)?;
    let list: Vec<_> = d.new.iter().chain(&d.changed).collect();
    let extra: Vec<PathBuf> = if remove { d.extra.iter().map(|(p, _)| b.join(p)).collect() } else { vec![] };
    job.total.store(list.iter().map(|x| x.1).sum(), Relaxed);
    job.items.store(list.len() as u64, Relaxed);
    if let Some(f) = free_space(&fs::canonicalize(b)?) { if job.total.load(Relaxed) > f { bail!("Hedefte yeterli yer yok"); } }
    for p in &d.dirs { fs::create_dir_all(b.join(p))?; }
    crate::fsops::io_pool().install(|| list.par_iter().try_for_each(|(p, _)| -> Result<()> {
        job.tick()?;
        job.at(p.as_str());
        if let Err(e) = copy_file(&a.join(p), &b.join(p), Policy::Replace, false, job) {
            if e.is::<crate::jobs::Cancelled>() { return Err(e); }
            job.error(p, e);
        }
        job.item();
        Ok(())
    }))?;
    if !extra.is_empty() { trash.put(&extra, job)?; }
    Ok(json!({"copied": list.len(), "removed": extra.len(), "same": d.same}))
}

// ---- Arsiv ----
fn zip_time(t: i64) -> zip::DateTime {
    let (z, s) = (t.div_euclid(86400) + 719468, t.rem_euclid(86400));
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as i64;
    zip::DateTime::from_date_and_time(y.clamp(1980, 2107) as u16, m as u8, d as u8, (s / 3600) as u8, (s / 60 % 60) as u8, (s % 60) as u8).unwrap_or_default()
}

/// Akis halinde zip; hem dosyaya hem indirme yanitina yazar.
pub fn write_zip<W: Write>(items: &[PathBuf], w: W, job: &Job) -> Result<W> {
    let mut z = zip::ZipWriter::new_stream(w);
    let mut buf = vec![0u8; 1 << 20];
    for root in items {
        let mut st = vec![(root.clone(), root.file_name().unwrap_or_default().to_string_lossy().into_owned())];
        while let Some((p, rel)) = st.pop() {
            job.tick()?;
            let md = match fs::symlink_metadata(&p) { Ok(m) => m, Err(e) => { job.error(p.display(), e); continue } };
            let ext = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
            let packed = matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "heic" | "mp4" | "mkv" | "mov" | "webm" | "mp3" | "m4a" | "zip" | "7z" | "rar" | "gz" | "xz" | "zst" | "docx" | "xlsx" | "pptx" | "apk");
            let o = zip::write::SimpleFileOptions::default().last_modified_time(zip_time(crate::index::secs(&md))).large_file(md.len() > 3 << 30)
                .compression_method(if packed { zip::CompressionMethod::Stored } else { zip::CompressionMethod::Deflated });
            if md.is_dir() {
                z.add_directory(format!("{rel}/"), o)?;
                match fs::read_dir(&p) { Ok(rd) => for e in rd.flatten() { let n = e.file_name().to_string_lossy().into_owned(); st.push((e.path(), format!("{rel}/{n}"))); }, Err(e) => job.error(p.display(), e) }
            } else if md.is_file() {
                let mut f = match File::open(&p) { Ok(f) => f, Err(e) => { job.error(p.display(), e); continue } };
                job.at(rel.clone());
                z.start_file(rel, o)?;
                loop { job.tick()?; let n = f.read(&mut buf)?; if n == 0 { break; } z.write_all(&buf[..n])?; job.add(n as u64); }
                job.item();
            }
        }
    }
    let mut w = z.finish()?.into_inner();
    w.flush()?;
    Ok(w)
}

pub fn zip_to(items: &[PathBuf], dst: &Path, job: &Job) -> Result<PathBuf> {
    let mut st = items.to_vec();
    while let Some(p) = st.pop() {
        job.tick()?;
        let Ok(m) = fs::symlink_metadata(&p) else { continue };
        if m.is_dir() { st.extend(fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path())); } else if m.is_file() { job.total.fetch_add(m.len(), Relaxed); job.items.fetch_add(1, Relaxed); }
    }
    let part = dst.with_file_name(format!(".compass-{}.part", rand_hex(8)));
    let r = (|| -> Result<PathBuf> {
        let w = write_zip(items, io::BufWriter::with_capacity(1 << 20, File::create(&part)?), job)?;
        drop(w);
        let d = unique(dst);
        fs::rename(&part, &d)?;
        Ok(d)
    })();
    if r.is_err() { let _ = fs::remove_file(&part); }
    r
}

pub fn extract(src: &Path, dst_dir: &Path, job: &Job) -> Result<PathBuf> {
    let name = src.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let low = name.to_lowercase();
    let suf = [".tar.gz", ".tgz", ".tar", ".zip"].into_iter().find(|s| low.ends_with(s)).context("Desteklenen türler: zip, tar, tar.gz, tgz")?;
    let out = unique(&dst_dir.join(&name[..name.len() - suf.len()]));
    fs::create_dir(&out)?;
    let r = (|| -> Result<()> {
        if suf == ".zip" {
            let mut z = zip::ZipArchive::new(io::BufReader::new(File::open(src)?))?;
            let total: u64 = z.decompressed_size().map_or(0, |s| s.min(u64::MAX as u128) as u64);
            if free_space(&fs::canonicalize(&out)?).is_some_and(|f| total > f) { bail!("Yeterli yer yok"); }
            job.total.store(total, Relaxed);
            job.items.store(z.len() as u64, Relaxed);
            let mut left = total.saturating_add(1 << 20);
            for i in 0..z.len() {
                job.tick()?;
                let mut f = z.by_index(i)?;
                let Some(rel) = f.enclosed_name() else { job.error(format!("Öğe {i}"), "güvensiz yol atlandı"); continue };
                let p = out.join(&rel);
                if f.is_dir() { fs::create_dir_all(&p)?; continue; }
                if f.is_symlink() { job.error(rel.display(), "sembolik bağ atlandı"); continue; }
                if let Some(d) = p.parent() { fs::create_dir_all(d)?; }
                job.at(rel.to_string_lossy());
                let mut w = File::create(&p)?;
                let mut b = vec![0u8; 256 << 10];
                loop {
                    job.tick()?;
                    let n = f.read(&mut b)?;
                    if n == 0 { break; }
                    // Basliktaki boyut yalan soyluyorsa (zip bombasi) dur.
                    left = left.checked_sub(n as u64).context("Arşiv bildirdiğinden büyük, durduruldu")?;
                    w.write_all(&b[..n])?;
                    job.add(n as u64);
                }
                job.item();
            }
        } else {
            let f = io::BufReader::new(File::open(src)?);
            let r: Box<dyn Read> = if suf == ".tar" { Box::new(f) } else { Box::new(flate2::read::GzDecoder::new(f)) };
            for e in tar::Archive::new(r).entries()? {
                job.tick()?;
                let mut e = e?;
                if !matches!(e.header().entry_type(), tar::EntryType::Regular | tar::EntryType::Directory | tar::EntryType::Continuous | tar::EntryType::GNUSparse) { continue; }
                let p = e.path()?.into_owned();
                job.at(p.to_string_lossy());
                if !e.unpack_in(&out)? { job.error(p.display(), "güvensiz yol atlandı"); }
                job.add(e.size());
                job.item();
            }
        }
        Ok(())
    })();
    if r.is_err() { let _ = fs::remove_dir_all(&out); }
    r.map(|_| out)
}

pub fn hashes(p: &Path, job: &Job) -> Result<Value> {
    use sha2::Digest;
    let mut f = File::open(p)?;
    job.total.store(f.metadata()?.len(), Relaxed);
    let (mut b3, mut s2, mut m5) = (blake3::Hasher::new(), sha2::Sha256::new(), md5::Md5::new());
    let mut b = vec![0u8; 1 << 20];
    loop {
        job.tick()?;
        let n = f.read(&mut b)?;
        if n == 0 { break; }
        let d = &b[..n];
        rayon::scope(|s| { s.spawn(|_| { b3.update(d); }); s.spawn(|_| s2.update(d)); s.spawn(|_| m5.update(d)); });
        job.add(n as u64);
    }
    let hx = |v: &[u8]| v.iter().map(|x| format!("{x:02x}")).collect::<String>();
    Ok(json!({"blake3": b3.finalize().to_hex().as_str(), "sha256": hx(&s2.finalize()), "md5": hx(&m5.finalize())}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zip_gidis_donus_ve_kacis() {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir_all(t.path().join("k/iç")).unwrap();
        fs::write(t.path().join("k/iç/ş.txt"), "merhaba".repeat(1000)).unwrap();
        let j = Job::detached();
        let z = zip_to(&[t.path().join("k")], &t.path().join("a.zip"), &j).unwrap();
        let o = extract(&z, t.path(), &j).unwrap();
        assert_eq!(fs::read_to_string(o.join("k/iç/ş.txt")).unwrap(), "merhaba".repeat(1000));
        // Zip-slip: arsiv disina yazma girisimi atlanir.
        let mut w = zip::ZipWriter::new(File::create(t.path().join("kotu.zip")).unwrap());
        w.start_file("../../kacak.txt", zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(b"x").unwrap();
        w.finish().unwrap();
        let _ = extract(&t.path().join("kotu.zip"), t.path(), &j);
        assert!(!t.path().join("../kacak.txt").exists() && !t.path().join("kacak.txt").exists());
    }
    #[test]
    fn esitleme() {
        let t = tempfile::tempdir().unwrap();
        let (a, b) = (t.path().join("a"), t.path().join("b"));
        fs::create_dir_all(a.join("x")).unwrap();
        fs::create_dir_all(&b).unwrap();
        fs::write(a.join("x/1"), "bir").unwrap();
        fs::write(b.join("fazla"), "f").unwrap();
        let tr = Trash { own: true, bases: vec![fs::canonicalize(t.path()).unwrap()] };
        let j = Job::detached();
        sync(&a, &b, false, &tr, &j).unwrap();
        assert!(b.join("fazla").exists() && b.join("x/1").exists());
        sync(&a, &b, true, &tr, &j).unwrap();
        assert!(!b.join("fazla").exists());
        let d = diff(&a, &b, &j).unwrap();
        assert_eq!((d.new.len(), d.changed.len(), d.extra.len(), d.same), (0, 0, 0, 1));
        assert!(diff(&a, &a.join("x"), &j).is_err());
    }
    #[test]
    fn zip_tarihi() { let d = zip_time(1_766_490_000); assert_eq!((d.year(), d.month(), d.day(), d.hour()), (2025, 12, 23, 11)); }
}
