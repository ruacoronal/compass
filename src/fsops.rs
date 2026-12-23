//! Kopyala / tasi / sil / yeniden adlandir. Kural: basari kesinlesmeden kaynak silinmez.
use crate::index::secs;
use crate::jobs::Job;
use anyhow::{bail, Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::*;

#[derive(Clone, Copy, Deserialize, PartialEq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Policy { #[default] Keep, Skip, Replace, Newer }

const SMALL: u64 = 8 << 20;
const BUF: usize = 4 << 20;

pub fn exists(p: &Path) -> bool { fs::symlink_metadata(p).is_ok() }

pub fn rand_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("rastgele kaynak yok");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn valid_name(n: &str) -> Result<()> {
    if n.is_empty() || n == "." || n == ".." || n.contains(['/', '\0']) || n.len() > 255 { bail!("Geçersiz ad: {n:?}"); }
    if cfg!(windows) {
        if n.contains(['\\', '<', '>', ':', '"', '|', '?', '*']) || n.chars().any(|c| (c as u32) < 32) || n.ends_with(['.', ' ']) { bail!("Windows bu ada izin vermiyor: {n:?}"); }
        let stem = n.split('.').next().unwrap_or("").to_ascii_uppercase();
        if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit()) { bail!("Ayrılmış ad: {n}"); }
    }
    Ok(())
}

/// "ad.txt" -> "ad (2).txt"
pub fn unique(p: &Path) -> PathBuf {
    if !exists(p) { return p.to_path_buf(); }
    let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let (stem, ext) = match name.rfind('.') { Some(i) if i > 0 && !p.is_dir() => (&name[..i], &name[i..]), _ => (&name[..], "") };
    (2..).map(|i| p.with_file_name(format!("{stem} ({i}){ext}"))).find(|c| !exists(c)).unwrap()
}

/// Hedef adi atomik olarak ayirir; paralel isler ayni adi alamaz.
pub fn reserve(mut p: PathBuf, keep: bool) -> io::Result<PathBuf> {
    loop {
        match OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(_) => return Ok(p),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && keep => p = unique(&p),
            Err(e) => return Err(e),
        }
    }
}

fn unlock(p: &Path) {
    if let Ok(md) = fs::symlink_metadata(p) {
        let mut pm = md.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        if cfg!(windows) && pm.readonly() { pm.set_readonly(false); let _ = fs::set_permissions(p, pm); }
    }
}
pub fn remove_any(p: &Path) -> io::Result<()> {
    let md = fs::symlink_metadata(p)?;
    // Windows'ta klasor baglantilari (junction) remove_dir ister.
    let go = || if md.is_dir() || (md.is_symlink() && cfg!(windows) && fs::metadata(p).map_or(false, |m| m.is_dir())) { fs::remove_dir(p) } else { fs::remove_file(p) };
    go().or_else(|_| { unlock(p); go() })
}

struct Part(Option<PathBuf>);
impl Drop for Part { fn drop(&mut self) { if let Some(p) = &self.0 { let _ = fs::remove_file(p); } } }

fn hash_file(p: &Path, job: &Job) -> Result<blake3::Hash> {
    let (mut f, mut h, mut b) = (File::open(p)?, blake3::Hasher::new(), vec![0u8; 1 << 20]);
    loop { job.tick()?; let n = f.read(&mut b)?; if n == 0 { break; } h.update(&b[..n]); }
    Ok(h.finalize())
}

/// Tek dosya. Donus: yazilan hedef; None = ilkeye gore atlandi.
pub fn copy_file(src: &Path, dst: &Path, policy: Policy, verify: bool, job: &Job) -> Result<Option<PathBuf>> {
    let md = fs::metadata(src)?;
    let mut replace = false;
    if let Ok(old) = fs::symlink_metadata(dst) {
        match policy {
            Policy::Skip => return Ok(None),
            Policy::Newer if secs(&md) <= secs(&old) => return Ok(None),
            Policy::Keep => {}
            _ if old.is_dir() => bail!("hedefte aynı adda klasör var"),
            _ => replace = true,
        }
    }
    let (target, mut reserved) = if replace { (dst.to_path_buf(), Part(None)) } else {
        let t = reserve(dst.to_path_buf(), policy == Policy::Keep)?;
        (t.clone(), Part(Some(t)))
    };
    let part = target.with_file_name(format!(".compass-{}.part", rand_hex(8)));
    let small = md.len() <= SMALL;
    // Kucuk ve yeni dosyada ayrilan ada dogrudan yazilir: bir yeniden adlandirma eksilir.
    let out = if small && !replace { target.clone() } else { part.clone() };
    let mut guard = Part((out != target).then(|| part.clone()));
    let mut h = None;
    if small {
        fs::copy(src, &out)?;
        job.add(md.len());
    } else {
        let mut r = File::open(src)?;
        let mut w = File::create(&out)?;
        let _ = w.set_len(md.len()); // parcalanmayi azaltir, yer yoksa erken hata verir
        let mut hasher = verify.then(blake3::Hasher::new);
        let mut buf = vec![0u8; BUF];
        let mut n = 0u64;
        loop {
            job.tick()?;
            let k = r.read(&mut buf)?;
            if k == 0 { break; }
            w.write_all(&buf[..k])?;
            if let Some(h) = &mut hasher { h.update(&buf[..k]); }
            n += k as u64;
            job.add(k as u64);
        }
        if n != md.len() { w.set_len(n)?; }
        h = hasher.map(|h| h.finalize());
        drop(w);
        #[cfg(windows)] // "Internet'ten indirildi" isareti kaybolmasin
        {
            let z = |p: &Path| { let mut s = p.as_os_str().to_owned(); s.push(":Zone.Identifier"); PathBuf::from(s) };
            if let Ok(d) = fs::read(z(src)) { let _ = fs::write(z(&out), d); }
        }
    }
    if verify {
        let a = match h { Some(h) => h, None => hash_file(src, job)? };
        if a != hash_file(&out, job)? { bail!("doğrulama başarısız: kopya kaynakla aynı değil"); }
    }
    let _ = filetime::set_file_times(&out, filetime::FileTime::from_last_access_time(&md), filetime::FileTime::from_last_modification_time(&md));
    if !small { let _ = fs::set_permissions(&out, md.permissions()); }
    if out != target {
        if replace { unlock(&target); }
        fs::rename(&out, &target)?;
        guard.0 = None;
    }
    reserved.0 = None;
    Ok(Some(target))
}

fn copy_link(src: &Path, dst: &Path) -> io::Result<()> {
    let to = fs::read_link(src)?;
    #[cfg(unix)] { std::os::unix::fs::symlink(to, dst) }
    #[cfg(windows)] { if fs::metadata(src).map_or(false, |m| m.is_dir()) { std::os::windows::fs::symlink_dir(to, dst) } else { std::os::windows::fs::symlink_file(to, dst) } }
}

struct Item { src: PathBuf, dst: PathBuf, size: u64, link: bool }

/// Cok ogeli kopyalama/tasima. Donus: tamamen tasinan/kopyalanan ust duzey ciftler.
pub fn transfer(items: &[PathBuf], dst_dir: &Path, mv: bool, policy: Policy, verify: bool, job: &Job) -> Result<Vec<(PathBuf, PathBuf)>> {
    let real_dst = fs::canonicalize(dst_dir).context("Hedef klasör açılamadı")?;
    if !real_dst.is_dir() { bail!("Hedef bir klasör değil"); }
    let (mut pairs, mut dirs, mut files) = (vec![], vec![], vec![]);
    for src in items {
        job.tick()?;
        let Some(name) = src.file_name() else { job.error(src.display(), "kök öğe aktarılamaz"); continue };
        let md = match fs::symlink_metadata(src) { Ok(m) => m, Err(e) => { job.error(src.display(), e); continue } };
        if md.is_dir() && fs::canonicalize(src).map_or(false, |r| real_dst.starts_with(r)) { job.error(src.display(), "klasör kendi içine aktarılamaz"); continue; }
        let same = src.parent().and_then(|p| fs::canonicalize(p).ok()).is_some_and(|p| p == real_dst);
        if same && mv { continue; }
        let mut dst = dst_dir.join(name);
        if exists(&dst) && (same || policy == Policy::Keep) { dst = unique(&dst); }
        if mv && !exists(&dst) && fs::rename(src, &dst).is_ok() { job.item(); pairs.push((src.clone(), dst)); continue; }
        pairs.push((src.clone(), dst.clone()));
        let mut stack = vec![(src.clone(), dst, md)];
        while let Some((s, d, m)) = stack.pop() {
            job.tick()?;
            if m.is_symlink() { files.push(Item { src: s, dst: d, size: 0, link: true }); }
            else if m.is_dir() {
                match fs::read_dir(&s) {
                    Ok(rd) => for e in rd {
                        match e.and_then(|e| e.metadata().map(|m| (e, m))) {
                            Ok((e, m)) => stack.push((e.path(), d.join(e.file_name()), m)),
                            Err(e) => job.error(s.display(), e),
                        }
                    },
                    Err(e) => { job.error(s.display(), e); continue }
                }
                dirs.push((s, d));
            } else if m.is_file() { job.total.fetch_add(m.len(), Relaxed); files.push(Item { src: s, dst: d, size: m.len(), link: false }); }
        }
    }
    job.items.store(files.len() as u64 + job.items_done.load(Relaxed), Relaxed);
    let need = job.total.load(Relaxed);
    if let Some(free) = free_space(&real_dst) {
        if need > free { bail!("Yeterli yer yok: {} MB gerekli, {} MB boş", need >> 20, free >> 20); }
    }
    for (_, d) in &dirs { if let Err(e) = fs::create_dir_all(d) { job.error(d.display(), e); } }
    let one = |it: &Item| -> Result<()> {
        job.tick()?;
        job.at(it.src.to_string_lossy());
        let r = if it.link {
            if exists(&it.dst) && policy != Policy::Keep { Ok(None) } else { let d = unique(&it.dst); copy_link(&it.src, &d).map(|_| Some(d)).map_err(Into::into) }
        } else { copy_file(&it.src, &it.dst, policy, verify, job) };
        match r {
            Ok(Some(_)) => if mv { if let Err(e) = remove_any(&it.src) { job.error(it.src.display(), format!("kopyalandı ama kaynak silinemedi: {e}")); } },
            Ok(None) => job.add(it.size),
            Err(e) if e.is::<crate::jobs::Cancelled>() => return Err(e),
            Err(e) => job.error(it.src.display(), e),
        }
        job.item();
        Ok(())
    };
    let (small, large): (Vec<_>, Vec<_>) = files.iter().partition(|f| f.size <= SMALL);
    io_pool().install(|| small.par_iter().try_for_each(|f| one(f)))?;
    large.into_iter().try_for_each(one)?;
    // Ic klasorler sonda: icerik yazildiktan sonra tarih bozulmasin.
    for (s, d) in dirs.iter().rev() {
        if let Ok(m) = fs::metadata(s) { let _ = filetime::set_file_mtime(d, filetime::FileTime::from_last_modification_time(&m)); }
        if mv { let _ = fs::remove_dir(s); } // yalnizca bossa silinir
    }
    pairs.retain(|(s, d)| exists(d) && (!mv || !exists(s)));
    Ok(pairs)
}

pub fn io_pool() -> &'static rayon::ThreadPool {
    static P: std::sync::OnceLock<rayon::ThreadPool> = std::sync::OnceLock::new();
    P.get_or_init(|| rayon::ThreadPoolBuilder::new().num_threads(8).thread_name(|i| format!("io-{i}")).build().unwrap())
}

pub fn free_space(p: &Path) -> Option<u64> {
    let strip = |p: &Path| PathBuf::from(p.to_string_lossy().trim_start_matches(r"\\?\"));
    let p = strip(p);
    let d = sysinfo::Disks::new_with_refreshed_list();
    d.iter().filter(|d| p.starts_with(strip(d.mount_point()))).max_by_key(|d| d.mount_point().as_os_str().len()).map(|d| d.available_space()).filter(|&f| f > 0)
}

pub fn delete(items: &[PathBuf], job: &Job) -> Result<()> {
    let (mut files, mut dirs) = (vec![], vec![]);
    for i in items {
        let mut st = vec![i.clone()];
        while let Some(p) = st.pop() {
            job.tick()?;
            match fs::symlink_metadata(&p) {
                Ok(m) if m.is_dir() => {
                    match fs::read_dir(&p) { Ok(rd) => st.extend(rd.flatten().map(|e| e.path())), Err(e) => job.error(p.display(), e) }
                    dirs.push(p);
                }
                Ok(_) => files.push(p),
                Err(e) => job.error(p.display(), e),
            }
        }
    }
    job.items.store((files.len() + dirs.len()) as u64, Relaxed);
    io_pool().install(|| files.par_iter().try_for_each(|f| -> Result<()> {
        job.tick()?;
        if let Err(e) = remove_any(f) { job.error(f.display(), e); }
        job.item();
        Ok(())
    }))?;
    for d in dirs.iter().rev() { if let Err(e) = remove_any(d) { job.error(d.display(), e); } job.item(); }
    Ok(())
}

/// Toplu yeniden adlandirma. Iki asamali: a->b, b->a gibi takaslar calisir; hata olursa geri alinir.
pub fn rename_all(pairs: &[(PathBuf, PathBuf)]) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    let key = |p: &Path| if cfg!(any(windows, target_os = "macos")) { p.to_string_lossy().to_lowercase() } else { p.to_string_lossy().into_owned() };
    let from: std::collections::HashSet<_> = pairs.iter().map(|(a, _)| key(a)).collect();
    for (a, b) in pairs {
        valid_name(&b.file_name().unwrap_or_default().to_string_lossy())?;
        if !exists(a) { bail!("Bulunamadı: {}", a.display()); }
        if !seen.insert(key(b)) { bail!("İki öğe aynı adı alıyor: {}", b.display()); }
        if exists(b) && !from.contains(&key(b)) { bail!("Bu ad zaten var: {}", b.file_name().unwrap_or_default().to_string_lossy()); }
    }
    if let [(a, b)] = pairs { return Ok(fs::rename(a, b)?); }
    let tmp: Vec<PathBuf> = pairs.iter().map(|(a, _)| a.with_file_name(format!(".compass-{}.ren", rand_hex(8)))).collect();
    let mut log: Vec<(&Path, &Path)> = vec![];
    let steps = pairs.iter().zip(&tmp).map(|((a, _), t)| (a.as_path(), t.as_path())).chain(pairs.iter().zip(&tmp).map(|((_, b), t)| (t.as_path(), b.as_path())));
    for (a, b) in steps {
        if let Err(e) = fs::rename(a, b) {
            for (x, y) in log.into_iter().rev() { let _ = fs::rename(y, x); }
            bail!("{}: {e} (tüm değişiklikler geri alındı)", a.display());
        }
        log.push((a, b));
    }
    Ok(())
}

// ---- Cop kutusu ----
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Trashed { pub id: String, pub name: String, pub from: String, pub at: i64 }

/// `own`: sunucu/Android'de sistemin cop kutusu yoktur; kok icinde `.compass-trash` kullanilir.
pub struct Trash { pub own: bool, pub bases: Vec<PathBuf> }

impl Trash {
    fn base_for(&self, p: &Path) -> Option<PathBuf> {
        let real = fs::canonicalize(p.parent()?).ok()?;
        self.bases.iter().filter(|b| real.starts_with(b)).max_by_key(|b| b.as_os_str().len()).map(|b| b.join(".compass-trash"))
    }
    pub fn put(&self, items: &[PathBuf], job: &Job) -> Result<Vec<PathBuf>> {
        job.items.store(items.len() as u64, Relaxed);
        let mut ok = vec![];
        for p in items {
            job.tick()?;
            job.at(p.to_string_lossy());
            let r = if self.own { self.put_own(p) } else { sys_trash(p).map_err(|e| anyhow::anyhow!("{e}")) };
            match r { Ok(()) => ok.push(p.clone()), Err(e) => job.error(p.display(), e) }
            job.item();
        }
        Ok(ok)
    }
    fn put_own(&self, p: &Path) -> Result<()> {
        let base = self.base_for(p).context("bu konumda çöp kutusu yok; kalıcı silmeyi kullanın")?;
        let id = rand_hex(8);
        let dir = base.join(&id);
        fs::create_dir_all(&dir)?;
        let name = p.file_name().context("ad yok")?;
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64;
        let t = Trashed { id, name: name.to_string_lossy().into(), from: p.to_string_lossy().into(), at };
        fs::write(dir.join("info.json"), serde_json::to_vec(&t)?)?;
        let r = fs::create_dir(dir.join("o")).and_then(|_| fs::rename(p, dir.join("o").join(name)));
        if let Err(e) = r { let _ = fs::remove_dir_all(&dir); return Err(e.into()); }
        Ok(())
    }
    pub fn list(&self) -> Result<Vec<Trashed>> {
        if !self.own {
            #[cfg(not(any(target_os = "macos", target_os = "android")))]
            return Ok(trash::os_limited::list().map_err(|e| anyhow::anyhow!("{e}"))?.into_iter().map(|t| Trashed {
                id: t.id.to_string_lossy().into(), name: t.name.to_string_lossy().into(), from: t.original_path().to_string_lossy().into(), at: t.time_deleted,
            }).collect());
            #[cfg(any(target_os = "macos", target_os = "android"))]
            bail!("macOS çöp kutusunu Finder'dan açın");
        }
        let mut v = vec![];
        for b in &self.bases {
            for e in fs::read_dir(b.join(".compass-trash")).into_iter().flatten().flatten() {
                if let Ok(t) = fs::read(e.path().join("info.json")).map_err(anyhow::Error::from).and_then(|d| Ok(serde_json::from_slice(&d)?)) { v.push(t); }
            }
        }
        Ok(v)
    }
    fn own_dir(&self, id: &str) -> Result<PathBuf> {
        if id.len() != 16 || !id.bytes().all(|c| c.is_ascii_hexdigit()) { bail!("Geçersiz kimlik"); }
        self.bases.iter().map(|b| b.join(".compass-trash").join(id)).find(|d| d.is_dir()).context("Çöp öğesi bulunamadı")
    }
    pub fn restore(&self, ids: &[String]) -> Result<()> {
        if self.own {
            for id in ids {
                let d = self.own_dir(id)?;
                let t: Trashed = serde_json::from_slice(&fs::read(d.join("info.json"))?)?;
                let to = unique(Path::new(&t.from));
                if let Some(p) = to.parent() { fs::create_dir_all(p)?; }
                fs::rename(d.join("o").join(&t.name), &to)?;
                let _ = fs::remove_dir_all(d);
            }
            return Ok(());
        }
        #[cfg(not(any(target_os = "macos", target_os = "android")))]
        {
            let all = trash::os_limited::list().map_err(|e| anyhow::anyhow!("{e}"))?;
            trash::os_limited::restore_all(all.into_iter().filter(|t| ids.iter().any(|i| *i == t.id.to_string_lossy()))).map_err(|e| anyhow::anyhow!("Geri yüklenemedi: {e}"))
        }
        #[cfg(any(target_os = "macos", target_os = "android"))]
        bail!("macOS'ta geri yükleme Finder'dan yapılır")
    }
    pub fn purge(&self, ids: &[String]) -> Result<()> {
        if self.own { for id in ids { fs::remove_dir_all(self.own_dir(id)?)?; } return Ok(()); }
        #[cfg(not(any(target_os = "macos", target_os = "android")))]
        {
            let all = trash::os_limited::list().map_err(|e| anyhow::anyhow!("{e}"))?;
            trash::os_limited::purge_all(all.into_iter().filter(|t| ids.iter().any(|i| *i == t.id.to_string_lossy()))).map_err(|e| anyhow::anyhow!("{e}"))
        }
        #[cfg(any(target_os = "macos", target_os = "android"))]
        bail!("macOS çöp kutusunu Finder'dan boşaltın")
    }
}

#[cfg(not(target_os = "android"))]
fn sys_trash(p: &Path) -> Result<()> { trash::delete(p).map_err(Into::into) }
#[cfg(target_os = "android")] // Android'de sistem cop kutusu yok; her zaman kendi kutumuz kullanilir
fn sys_trash(_: &Path) -> Result<()> { bail!("Bu cihazda sistem çöp kutusu yok") }

#[cfg(test)]
mod tests {
    use super::*;
    fn w(p: &Path, s: &str) { fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, s).unwrap(); }
    fn r(p: &Path) -> String { fs::read_to_string(p).unwrap() }

    #[test]
    fn kopya_ilkeleri() {
        let t = tempfile::tempdir().unwrap();
        let (a, b) = (t.path().join("a"), t.path().join("b"));
        w(&a.join("k/x.txt"), "yeni"); w(&b.join("k/x.txt"), "eski");
        let j = Job::detached();
        let go = |p| transfer(&[a.join("k")], &b, false, p, true, &j).unwrap();
        go(Policy::Skip); assert_eq!(r(&b.join("k/x.txt")), "eski");
        go(Policy::Keep); assert_eq!(r(&b.join("k (2)/x.txt")), "yeni"); assert_eq!(r(&b.join("k/x.txt")), "eski");
        go(Policy::Replace); assert_eq!(r(&b.join("k/x.txt")), "yeni");
        assert_eq!(j.error_count(), 0);
        assert!(fs::read_dir(b.join("k")).unwrap().count() == 1, "gecici dosya kalmamali");
    }
    #[test]
    fn tasima_birlestirir_ve_atlananı_silmez() {
        let t = tempfile::tempdir().unwrap();
        let (a, b) = (t.path().join("a/k"), t.path().join("b"));
        w(&a.join("ortak.txt"), "kaynak"); w(&a.join("tek.txt"), "1"); w(&b.join("k/ortak.txt"), "hedef");
        let j = Job::detached();
        transfer(&[a.clone()], &b, true, Policy::Skip, false, &j).unwrap();
        assert_eq!(r(&b.join("k/ortak.txt")), "hedef");
        assert_eq!(r(&a.join("ortak.txt")), "kaynak"); // atlanan kaynakta durur
        assert!(b.join("k/tek.txt").exists() && !a.join("tek.txt").exists());
    }
    #[test]
    fn kendi_icine_kopya_reddedilir() {
        let t = tempfile::tempdir().unwrap();
        w(&t.path().join("a/b/x"), "1");
        let j = Job::detached();
        transfer(&[t.path().join("a")], &t.path().join("a/b"), false, Policy::Keep, false, &j).unwrap();
        assert_eq!(j.error_count(), 1);
    }
    #[test]
    fn buyuk_dosya_ve_iptal() {
        let t = tempfile::tempdir().unwrap();
        let big = t.path().join("b.bin");
        fs::write(&big, vec![7u8; 9 << 20]).unwrap();
        fs::create_dir(t.path().join("d")).unwrap();
        let j = Job::detached();
        assert!(copy_file(&big, &t.path().join("d/b.bin"), Policy::Keep, true, &j).unwrap().is_some());
        assert_eq!(fs::metadata(t.path().join("d/b.bin")).unwrap().len(), 9 << 20);
        j.cancel.store(true, Relaxed);
        assert!(copy_file(&big, &t.path().join("d/c.bin"), Policy::Keep, false, &j).is_err());
        assert_eq!(fs::read_dir(t.path().join("d")).unwrap().count(), 1); // iptalde kalinti yok
    }
    #[test]
    fn takasli_yeniden_adlandirma() {
        let t = tempfile::tempdir().unwrap();
        let (a, b) = (t.path().join("a"), t.path().join("b"));
        w(&a, "A"); w(&b, "B");
        rename_all(&[(a.clone(), b.clone()), (b.clone(), a.clone())]).unwrap();
        assert_eq!((r(&a), r(&b)), ("B".into(), "A".into()));
        w(&t.path().join("c"), "C");
        assert!(rename_all(&[(a.clone(), t.path().join("c"))]).is_err());
        assert!(rename_all(&[(a.clone(), t.path().join("z")), (b.clone(), t.path().join("z"))]).is_err());
        assert_eq!(r(&a), "B");
    }
    #[test]
    fn kendi_cop_kutusu() {
        let t = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(t.path()).unwrap();
        let tr = Trash { own: true, bases: vec![base] };
        let f = t.path().join("d/x.txt");
        w(&f, "1");
        tr.put(&[f.clone()], &Job::detached()).unwrap();
        assert!(!f.exists());
        let l = tr.list().unwrap();
        assert_eq!(l.len(), 1);
        tr.restore(&[l[0].id.clone()]).unwrap();
        assert_eq!(r(&f), "1");
        assert!(tr.list().unwrap().is_empty());
        assert!(tr.purge(&["../../../etc".into()]).is_err());
    }
}
