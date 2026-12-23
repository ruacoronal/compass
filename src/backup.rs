//! Tekillestirilmis, artimli yedek deposu.
//! Yazim sirasi: paket -> indeks -> anlik goruntu. Yarida kesilirse eski yedekler saglam kalir.
use crate::fsops::{exists, rand_hex, unique, Policy};
use crate::index::secs;
use crate::jobs::{Cancelled, Job};
use anyhow::{bail, Context, Result};
use parking_lot::Mutex;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::Ordering::*;

type Id = [u8; 32];
const MIN: usize = 256 << 10;
const AVG_BITS: u32 = 20;
const MAX: usize = 4 << 20;
const PACK: u64 = 128 << 20;
const REC: usize = 48;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Profile {
    #[serde(default)] pub id: String,
    pub name: String,
    pub sources: Vec<String>,
    pub dest: String,
    #[serde(default)] pub every_hours: u32,
    #[serde(default)] pub keep: u32,
    #[serde(default)] pub excludes: Vec<String>,
    #[serde(default)] pub last: i64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    pub p: String,               // "0/klasor/dosya": ilk parca kaynak sirasi
    pub t: char,                 // f | d | l
    #[serde(default)] pub s: u64,
    #[serde(default)] pub m: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub c: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub l: Option<String>,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Meta { pub id: String, pub name: String, pub at: i64, pub sources: Vec<String>, pub files: u64, pub bytes: u64, pub added: u64, pub errors: u64 }
#[derive(Serialize, Deserialize)]
pub struct Snapshot { pub meta: Meta, pub chunks: Vec<String>, pub entries: Vec<Entry> }

#[derive(Clone, Copy)]
struct Loc { pack: u32, off: u64, clen: u32, rlen: u32 }

pub struct Repo { dir: PathBuf, packs: Vec<String>, map: HashMap<Id, Loc>, _lock: Lock }

struct Lock(PathBuf);
impl Drop for Lock { fn drop(&mut self) { let _ = fs::remove_file(&self.0); } }

fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }
fn hex(i: &Id) -> String { i.iter().map(|b| format!("{b:02x}")).collect() }
fn unhex(s: &str) -> Result<Id> {
    if s.len() != 64 || !s.is_ascii() { bail!("bozuk parça kimliği"); }
    let mut o = [0; 32];
    for i in 0..32 { o[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)?; }
    Ok(o)
}
fn atomic(p: &Path, d: &[u8]) -> Result<()> {
    let t = p.with_extension("tmp");
    let mut f = File::create(&t)?;
    f.write_all(d)?;
    f.sync_all()?;
    drop(f);
    Ok(fs::rename(&t, p)?)
}

/// Icerik tabanli kesme (gear hash): dosyanin basina veri eklense de sonraki parcalar ayni kalir.
fn cut(d: &[u8]) -> usize {
    static G: std::sync::OnceLock<[u64; 256]> = std::sync::OnceLock::new();
    let g = G.get_or_init(|| std::array::from_fn(|i| u64::from_le_bytes(blake3::hash(&[i as u8]).as_bytes()[..8].try_into().unwrap())));
    if d.len() <= MIN { return d.len(); }
    let mask = !0u64 << (64 - AVG_BITS);
    let end = d.len().min(MAX);
    let mut h = 0u64;
    for (i, &b) in d[MIN - 64..end].iter().enumerate() {
        h = (h << 1).wrapping_add(g[b as usize]);
        if i >= 64 && h & mask == 0 { return MIN - 64 + i + 1; }
    }
    end
}

struct Writer<'a> { dir: &'a Path, cur: Option<(File, String, u64, Vec<u8>)>, packs: Vec<(String, Vec<u8>)>, added: u64 }
impl Writer<'_> {
    fn put(&mut self, id: &Id, raw_len: u32, data: &[u8]) -> Result<()> {
        if self.cur.is_none() {
            let n = rand_hex(12);
            self.cur = Some((OpenOptions::new().write(true).create_new(true).open(self.dir.join("packs").join(format!("{n}.pack")))?, n, 0, vec![]));
        }
        let (f, _, off, idx) = self.cur.as_mut().unwrap();
        f.write_all(data)?;
        idx.extend_from_slice(id);
        idx.extend_from_slice(&off.to_le_bytes());
        idx.extend_from_slice(&(data.len() as u32).to_le_bytes());
        idx.extend_from_slice(&raw_len.to_le_bytes());
        *off += data.len() as u64;
        self.added += data.len() as u64;
        if *off >= PACK { self.finish()?; }
        Ok(())
    }
    fn finish(&mut self) -> Result<()> {
        if let Some((f, n, _, idx)) = self.cur.take() {
            f.sync_all()?; // indeks, diske inmemis pakete isaret etmesin
            let h = blake3::hash(&idx);
            let mut out = idx.clone();
            out.extend_from_slice(h.as_bytes());
            atomic(&self.dir.join("index").join(format!("{n}.idx")), &out)?;
            self.packs.push((n, idx));
        }
        Ok(())
    }
}

impl Repo {
    pub fn open(dir: &Path, create: bool) -> Result<Repo> {
        let mark = dir.join("compass-repo.json");
        if !mark.exists() {
            if !create { bail!("Burada Compass yedeği yok: {}", dir.display()); }
            for d in ["packs", "index", "snapshots"] { fs::create_dir_all(dir.join(d))?; }
            atomic(&mark, br#"{"version":1}"#)?;
        }
        let v: serde_json::Value = serde_json::from_slice(&fs::read(&mark)?)?;
        if v["version"] != 1 { bail!("Bu yedek daha yeni bir Compass sürümüyle oluşturulmuş"); }
        let lp = dir.join("kilit");
        // Kapanan islemden kalan kilit 12 saat sonra gecersiz sayilir.
        if let Ok(m) = fs::metadata(&lp) { if now() - secs(&m) > 43200 { let _ = fs::remove_file(&lp); } }
        OpenOptions::new().write(true).create_new(true).open(&lp).map_err(|_| anyhow::anyhow!("Yedek deposu kullanımda. Başka işlem yoksa şu dosyayı silin: {}", lp.display()))?;
        let mut r = Repo { dir: dir.into(), packs: vec![], map: HashMap::new(), _lock: Lock(lp) };
        for e in fs::read_dir(dir.join("index"))?.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let Some(n) = n.strip_suffix(".idx") else { continue };
            let d = fs::read(e.path())?;
            if d.len() < 32 || (d.len() - 32) % REC != 0 || blake3::hash(&d[..d.len() - 32]).as_bytes() != &d[d.len() - 32..] { bail!("Yedek indeksi bozuk: {n}.idx"); }
            r.add_pack(n, &d[..d.len() - 32]);
        }
        Ok(r)
    }
    fn add_pack(&mut self, n: &str, idx: &[u8]) {
        let pack = self.packs.len() as u32;
        self.packs.push(n.into());
        for c in idx.chunks_exact(REC) {
            let id: Id = c[..32].try_into().unwrap();
            self.map.insert(id, Loc { pack, off: u64::from_le_bytes(c[32..40].try_into().unwrap()), clen: u32::from_le_bytes(c[40..44].try_into().unwrap()), rlen: u32::from_le_bytes(c[44..48].try_into().unwrap()) });
        }
    }
    fn raw(&self, id: &Id) -> Result<(Loc, Vec<u8>)> {
        let l = *self.map.get(id).context("yedekte eksik parça")?;
        let mut f = File::open(self.dir.join("packs").join(format!("{}.pack", self.packs[l.pack as usize])))?;
        f.seek(SeekFrom::Start(l.off))?;
        let mut b = vec![0; l.clen as usize];
        f.read_exact(&mut b)?;
        Ok((l, b))
    }
    fn chunk(&self, id: &Id) -> Result<Vec<u8>> {
        let (l, b) = self.raw(id)?;
        if l.rlen as usize > MAX { bail!("bozuk parça boyutu"); }
        let d = if l.clen == l.rlen { b } else { lz4_flex::block::decompress(&b, l.rlen as usize).map_err(|_| anyhow::anyhow!("parça açılamadı"))? };
        if blake3::hash(&d).as_bytes() != id { bail!("parça bozulmuş (sağlama tutmuyor)"); }
        Ok(d)
    }

    fn snap_ids(&self) -> Result<Vec<String>> {
        let mut v: Vec<String> = fs::read_dir(self.dir.join("snapshots"))?.flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".snap").map(String::from)).collect();
        v.sort();
        Ok(v)
    }
    pub fn load(&self, id: &str) -> Result<Snapshot> { load_snap(&self.dir, id) }

    pub fn backup(&mut self, p: &Profile, job: &Job) -> Result<Meta> {
        let sources: Vec<PathBuf> = p.sources.iter().map(PathBuf::from).collect();
        let ex = crate::index::Excludes::new(&p.excludes);
        let at = now();
        let ids = self.snap_ids()?;
        // Kimlik hep artar: ayni anda alinan yedekler ya da geri alinan saat budama sirasini bozamaz.
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let seq = ms.max(ids.last().and_then(|i| i.split('-').next()?.parse::<u64>().ok()).map_or(0, |l| l + 1));
        // Ayni kaynagin son goruntusu: boyut+tarih ayniysa dosya hic okunmaz.
        let mut prev: HashMap<String, (u64, i64, Vec<Id>)> = HashMap::new();
        let mut prev_at = 0;
        for id in ids.into_iter().rev() {
            let s = self.load(&id)?;
            if s.meta.sources != p.sources { continue; }
            prev_at = s.meta.at;
            let ids: Vec<Id> = s.chunks.iter().map(|c| unhex(c)).collect::<Result<_>>()?;
            for e in s.entries { if e.t == 'f' { prev.insert(e.p, (e.s, e.m, e.c.iter().filter_map(|&i| ids.get(i as usize).copied()).collect())); } }
            break;
        }
        let real_repo = fs::canonicalize(&self.dir)?;
        let mut found: Vec<(PathBuf, String, fs::Metadata)> = vec![];
        for (i, s) in sources.iter().enumerate() {
            let md = fs::symlink_metadata(s).with_context(|| format!("Kaynak açılamadı: {}", s.display()))?;
            let mut st = vec![(s.clone(), i.to_string(), md)];
            while let Some((path, rel, md)) = st.pop() {
                job.tick()?;
                if md.is_dir() {
                    if fs::canonicalize(&path).map_or(false, |r| r == real_repo) { continue; } // depo kendini yedeklemesin
                    match fs::read_dir(&path) {
                        Ok(rd) => for e in rd.flatten() {
                            let n = e.file_name().to_string_lossy().into_owned();
                            if ex.names.contains(&n) || ex.paths.contains(&e.path()) { continue; }
                            match e.metadata() { Ok(m) => st.push((e.path(), format!("{rel}/{n}"), m)), Err(x) => job.error(e.path().display(), x) }
                        },
                        Err(e) => job.error(path.display(), e),
                    }
                } else if md.is_file() { job.total.fetch_add(md.len(), Relaxed); job.items.fetch_add(1, Relaxed); }
                found.push((path, rel, md));
            }
        }
        let w = Mutex::new((Writer { dir: &self.dir, cur: None, packs: vec![], added: 0 }, HashSet::<Id>::new()));
        let known = &self.map;
        let done: Vec<Option<(Entry, Vec<Id>)>> = crate::fsops::io_pool().install(|| found.par_iter().map(|(path, rel, md)| -> Result<Option<(Entry, Vec<Id>)>> {
            job.tick()?;
            let mut e = Entry { p: rel.clone(), t: 'd', s: 0, m: secs(md), c: vec![], l: None };
            if md.is_dir() { return Ok(Some((e, vec![]))); }
            if md.is_symlink() { e.t = 'l'; e.l = fs::read_link(path).ok().map(|l| l.to_string_lossy().into()); return Ok(Some((e, vec![]))); }
            if !md.is_file() { return Ok(None); }
            e.t = 'f'; e.s = md.len();
            if let Some((s, m, ids)) = prev.get(rel) {
                // Yedek aninda ya da sonra yazilmis dosyada saniyelik tarih yetmez, yeniden okunur.
                if *s == e.s && *m == e.m && *m < prev_at && ids.iter().all(|i| known.contains_key(i)) { job.add(e.s); job.item(); return Ok(Some((e, ids.clone()))); }
            }
            job.at(path.to_string_lossy());
            let r = (|| -> Result<(Vec<Id>, u64)> {
                let (mut f, mut ids, mut len) = (File::open(path)?, vec![], 0u64);
                let mut buf: Vec<u8> = Vec::new();
                let mut eof = false;
                loop {
                    job.tick()?;
                    if !eof && buf.len() < MAX {
                        let want = MAX - buf.len();
                        if (&mut f).take(want as u64).read_to_end(&mut buf)? < want { eof = true; }
                    }
                    if buf.is_empty() { break; }
                    let n = cut(&buf);
                    let id = *blake3::hash(&buf[..n]).as_bytes();
                    if !known.contains_key(&id) && !w.lock().1.contains(&id) {
                        let z = lz4_flex::block::compress(&buf[..n]);
                        let data = if z.len() < n { &z[..] } else { &buf[..n] };
                        let mut g = w.lock();
                        if g.1.insert(id) { g.0.put(&id, n as u32, data)?; }
                    }
                    ids.push(id);
                    len += n as u64;
                    job.add(n as u64);
                    buf.drain(..n);
                }
                Ok((ids, len))
            })();
            job.item();
            match r {
                Ok((ids, len)) => {
                    // Okurken degisen dosya bir sonraki yedekte yeniden okunsun.
                    if len != e.s || fs::metadata(path).map_or(true, |m| secs(&m) != e.m) { e.m = -1; e.s = len; }
                    Ok(Some((e, ids)))
                }
                Err(x) if x.is::<Cancelled>() => Err(x),
                Err(x) if x.downcast_ref::<std::io::Error>().is_some_and(|i| matches!(i.kind(), std::io::ErrorKind::StorageFull)) => Err(x.context("Yedek diskinde yer kalmadı")),
                Err(x) => { job.error(path.display(), x); Ok(None) }
            }
        }).collect::<Result<Vec<_>>>())?;
        let mut w = w.into_inner().0;
        w.finish()?;
        let (packs, added) = (std::mem::take(&mut w.packs), w.added);
        for (n, idx) in packs { self.add_pack(&n, &idx); }
        let (mut table, mut chunks, mut entries) = (HashMap::<Id, u32>::new(), vec![], vec![]);
        for (mut e, ids) in done.into_iter().flatten() {
            e.c = ids.iter().map(|i| *table.entry(*i).or_insert_with(|| { chunks.push(hex(i)); chunks.len() as u32 - 1 })).collect();
            entries.push(e);
        }
        entries.sort_by(|a, b| a.p.cmp(&b.p));
        let meta = Meta {
            id: format!("{seq:015}-{}", rand_hex(3)), name: p.name.clone(), at, sources: p.sources.clone(),
            files: entries.iter().filter(|e| e.t == 'f').count() as u64, bytes: entries.iter().map(|e| e.s).sum(), added, errors: job.error_count(),
        };
        let snap = Snapshot { meta: meta.clone(), chunks, entries };
        let raw = lz4_flex::block::compress_prepend_size(&serde_json::to_vec(&snap)?);
        let mut out = blake3::hash(&raw).as_bytes().to_vec();
        out.extend(raw);
        atomic(&self.dir.join("snapshots").join(format!("{}.snap", meta.id)), &out)?;
        if p.keep > 0 { self.prune(p.keep as usize, &p.sources, job)?; }
        Ok(meta)
    }

    /// Ayni kaynagin yalnizca son `keep` goruntusunu birakir, sahipsiz parcalari temizler.
    fn prune(&mut self, keep: usize, sources: &[String], job: &Job) -> Result<()> {
        let mut mine = vec![];
        let mut live: HashSet<Id> = HashSet::new();
        let ids = self.snap_ids()?;
        // Okunamayan tek goruntu bile temizligi durdurur; yoksa onun parcalari silinirdi.
        let snaps: Vec<Snapshot> = ids.iter().map(|i| self.load(i)).collect::<Result<_>>().context("Temizlik yapılmadı")?;
        for s in &snaps { if s.meta.sources == sources { mine.push(s.meta.id.clone()); } }
        let drop: HashSet<String> = mine.iter().take(mine.len().saturating_sub(keep)).cloned().collect();
        if drop.is_empty() { return Ok(()); }
        for s in &snaps { if !drop.contains(&s.meta.id) { for c in &s.chunks { live.insert(unhex(c)?); } } }
        for d in &drop { fs::remove_file(self.dir.join("snapshots").join(format!("{d}.snap")))?; }
        let mut use_: Vec<(u64, u64)> = vec![(0, 0); self.packs.len()];
        for (id, l) in &self.map { let u = &mut use_[l.pack as usize]; u.1 += l.clen as u64; if live.contains(id) { u.0 += l.clen as u64; } }
        let kill: HashSet<u32> = (0..self.packs.len() as u32).filter(|&i| { let (a, t) = use_[i as usize]; a * 2 < t || t == 0 }).collect();
        let packs = {
            let mut w = Writer { dir: &self.dir, cur: None, packs: vec![], added: 0 };
            for (id, l) in &self.map {
                if kill.contains(&l.pack) && live.contains(id) { job.tick()?; let (l, b) = self.raw(id)?; w.put(id, l.rlen, &b)?; }
            }
            w.finish()?;
            std::mem::take(&mut w.packs)
        };
        self.map.retain(|_, l| !kill.contains(&l.pack));
        for (n, idx) in packs { self.add_pack(&n, &idx); }
        for k in kill {
            let n = &self.packs[k as usize];
            // Bu oturumda daha once temizlenmis paket listede kalir; dosyasinin olmamasi hata degildir.
            match fs::remove_file(self.dir.join("index").join(format!("{n}.idx"))) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()), _ => {} }
            let _ = fs::remove_file(self.dir.join("packs").join(format!("{n}.pack")));
        }
        Ok(())
    }

    /// `prefix` bossa tumu. Kaynaklar hedefte kendi adlariyla olusur.
    pub fn restore(&self, id: &str, prefix: &str, to: &Path, policy: Policy, job: &Job) -> Result<u64> {
        let s = self.load(id)?;
        let ids: Vec<Id> = s.chunks.iter().map(|c| unhex(c)).collect::<Result<_>>()?;
        let pick: Vec<&Entry> = s.entries.iter().filter(|e| prefix.is_empty() || e.p == prefix || e.p.strip_prefix(prefix).is_some_and(|r| r.starts_with('/'))).collect();
        if pick.is_empty() { bail!("Yedekte böyle bir öğe yok"); }
        let base = prefix.rsplit_once('/').map_or("", |x| x.0);
        let path = |e: &Entry| -> Result<PathBuf> {
            let rel = if base.is_empty() { &e.p[..] } else { &e.p[base.len() + 1..] };
            let mut parts = rel.split('/');
            let mut out = to.to_path_buf();
            if base.is_empty() {
                let i: usize = parts.next().unwrap_or("").parse()?;
                let src = s.meta.sources.get(i).context("bozuk kaynak")?;
                out.push(src.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or("kaynak").replace(':', ""));
            }
            for p in parts.by_ref().filter(|p| !p.is_empty()) {
                if !matches!(Path::new(p).components().next(), Some(Component::Normal(_))) || p.contains(['\\', '\0']) && cfg!(windows) { bail!("güvensiz yol: {}", e.p); }
                out.push(p);
            }
            Ok(out)
        };
        job.total.store(pick.iter().map(|e| e.s).sum(), Relaxed);
        job.items.store(pick.iter().filter(|e| e.t == 'f').count() as u64, Relaxed);
        for e in pick.iter().filter(|e| e.t == 'd') { fs::create_dir_all(path(e)?)?; }
        crate::fsops::io_pool().install(|| pick.par_iter().filter(|e| e.t == 'f').try_for_each(|e| -> Result<()> {
            job.tick()?;
            let r = (|| -> Result<()> {
                let mut dst = path(e)?;
                if exists(&dst) {
                    match policy {
                        Policy::Skip => { job.add(e.s); return Ok(()); }
                        Policy::Newer if fs::metadata(&dst).map_or(false, |m| secs(&m) >= e.m) => { job.add(e.s); return Ok(()); }
                        Policy::Keep => dst = unique(&dst),
                        _ => {}
                    }
                }
                if let Some(p) = dst.parent() { fs::create_dir_all(p)?; }
                job.at(dst.to_string_lossy());
                let tmp = dst.with_file_name(format!(".compass-{}.part", rand_hex(8)));
                let r = (|| -> Result<()> {
                    let mut f = File::create(&tmp)?;
                    for &c in &e.c { job.tick()?; let d = self.chunk(ids.get(c as usize).context("bozuk kayıt")?)?; f.write_all(&d)?; job.add(d.len() as u64); }
                    drop(f);
                    if e.m >= 0 { let _ = filetime::set_file_mtime(&tmp, filetime::FileTime::from_unix_time(e.m, 0)); }
                    Ok(fs::rename(&tmp, &dst)?)
                })();
                if r.is_err() { let _ = fs::remove_file(&tmp); }
                r
            })();
            job.item();
            match r { Err(x) if x.is::<Cancelled>() => Err(x), Err(x) => { job.error(&e.p, x); Ok(()) } Ok(()) => Ok(()) }
        }))?;
        #[cfg(unix)]
        for e in pick.iter().filter(|e| e.t == 'l') {
            if let (Some(l), Ok(p)) = (&e.l, path(e)) { if !exists(&p) { if let Err(x) = std::os::unix::fs::symlink(l, &p) { job.error(&e.p, x); } } }
        }
        Ok(pick.len() as u64)
    }

    /// Tum goruntulerin butun parcalarini okuyup saglamasini denetler.
    pub fn verify(&self, job: &Job) -> Result<u64> {
        let mut all = HashSet::new();
        for i in self.snap_ids()? {
            match self.load(&i) { Ok(s) => for c in &s.chunks { all.insert(unhex(c)?); }, Err(e) => job.error(i, e) }
        }
        job.items.store(all.len() as u64, Relaxed);
        job.total.store(all.iter().filter_map(|i| self.map.get(i)).map(|l| l.rlen as u64).sum(), Relaxed);
        crate::fsops::io_pool().install(|| all.par_iter().try_for_each(|i| -> Result<()> {
            job.tick()?;
            match self.chunk(i) { Ok(d) => job.add(d.len() as u64), Err(e) => job.error(&hex(i)[..12], e) }
            job.item();
            Ok(())
        }))?;
        Ok(all.len() as u64)
    }
}

pub fn load_snap(dir: &Path, id: &str) -> Result<Snapshot> {
    if !id.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-') { bail!("Geçersiz yedek kimliği"); }
    let d = fs::read(dir.join("snapshots").join(format!("{id}.snap")))?;
    if d.len() < 36 || blake3::hash(&d[32..]).as_bytes() != &d[..32] { bail!("Yedek kaydı bozuk: {id}"); }
    Ok(serde_json::from_slice(&lz4_flex::block::decompress_size_prepended(&d[32..])?)?)
}
pub fn snapshots(dir: &Path) -> Result<Vec<Meta>> {
    let mut v: Vec<Meta> = fs::read_dir(dir.join("snapshots")).context("Henüz yedek yok")?.flatten()
        .filter_map(|e| load_snap(dir, e.file_name().to_string_lossy().strip_suffix(".snap")?).ok()).map(|s| s.meta).collect();
    v.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn noise(n: usize, seed: u8) -> Vec<u8> { let mut o = vec![0; n]; blake3::Hasher::new().update(&[seed]).finalize_xof().fill(&mut o); o }
    fn setup() -> (tempfile::TempDir, Profile) {
        let t = tempfile::tempdir().unwrap();
        let src = t.path().join("kaynak");
        fs::create_dir_all(src.join("alt/boş")).unwrap();
        fs::write(src.join("alt/büyük.bin"), noise(6 << 20, 1)).unwrap();
        fs::write(src.join("not.txt"), "merhaba").unwrap();
        let p = Profile { name: "T".into(), sources: vec![src.to_string_lossy().into()], dest: t.path().join("depo").to_string_lossy().into(), ..Default::default() };
        (t, p)
    }
    #[test]
    fn yedekle_geri_yukle() {
        let (t, p) = setup();
        let j = Job::detached();
        let mut r = Repo::open(Path::new(&p.dest), true).unwrap();
        let a = r.backup(&p, &j).unwrap();
        assert_eq!(a.files, 2);
        // Degisiklik yok: hicbir sey eklenmez.
        assert_eq!(r.backup(&p, &j).unwrap().added, 0);
        // Basa 10 bayt eklenir: icerik tabanli kesme sayesinde cogu parca yeniden kullanilir.
        let f = t.path().join("kaynak/alt/büyük.bin");
        let mut d = b"0123456789".to_vec();
        d.extend(noise(6 << 20, 1));
        fs::write(&f, &d).unwrap();
        let c = r.backup(&p, &j).unwrap();
        assert!(c.added < 5 << 20, "eklenen {}", c.added);
        let out = t.path().join("geri");
        r.restore(&c.id, "", &out, Policy::Keep, &j).unwrap();
        assert_eq!(fs::read(out.join("kaynak/alt/büyük.bin")).unwrap(), d);
        assert!(out.join("kaynak/alt/boş").is_dir());
        r.restore(&a.id, "0/not.txt", &out, Policy::Keep, &j).unwrap();
        assert_eq!(fs::read_to_string(out.join("not.txt")).unwrap(), "merhaba");
        assert_eq!(j.error_count(), 0);
        assert!(Repo::open(Path::new(&p.dest), false).is_err(), "kilit tutulmali");
    }
    #[test]
    fn budama_ve_bozulma() {
        let (t, mut p) = setup();
        p.keep = 1;
        let j = Job::detached();
        let dest = PathBuf::from(&p.dest);
        let mut r = Repo::open(&dest, true).unwrap();
        r.backup(&p, &j).unwrap();
        fs::write(t.path().join("kaynak/alt/büyük.bin"), noise(5 << 20, 2)).unwrap();
        let m = r.backup(&p, &j).unwrap();
        assert_eq!(snapshots(&dest).unwrap()[0].id, m.id, "en yeni yedek kalmali");
        // Ayni boyut, ayni saniye: icerik degisikligi yine de yakalanir.
        fs::write(t.path().join("kaynak/not.txt"), "MERHABA").unwrap();
        let m = r.backup(&p, &j).unwrap();
        assert!(m.added > 0);
        assert_eq!(snapshots(&dest).unwrap().len(), 1);
        drop(r);
        let size: u64 = fs::read_dir(dest.join("packs")).unwrap().flatten().map(|e| e.metadata().unwrap().len()).sum();
        assert!(size < 6 << 20, "eski veri temizlenmeli: {size}");
        let r = Repo::open(&dest, false).unwrap();
        r.verify(&j).unwrap();
        r.restore(&m.id, "", &t.path().join("g"), Policy::Keep, &j).unwrap();
        assert_eq!(j.error_count(), 0);
        drop(r);
        // Bir bayt bozulursa dogrulama yakalar.
        let pk = fs::read_dir(dest.join("packs")).unwrap().flatten().max_by_key(|e| e.metadata().unwrap().len()).unwrap().path();
        let mut d = fs::read(&pk).unwrap();
        d[1000] ^= 1;
        fs::write(&pk, d).unwrap();
        Repo::open(&dest, false).unwrap().verify(&j).unwrap();
        assert_eq!(j.error_count(), 1);
    }
}
