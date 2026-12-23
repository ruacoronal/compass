//! Uygulama durumu, ayarlar, oturumlar ve yol yetkilendirmesi.
use crate::backup::Profile;
use crate::fsops::{rand_hex, Trash};
use crate::index::Index;
use crate::jobs::Jobs;
use anyhow::{bail, Context, Result};
use parking_lot::{Mutex, RwLock};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Config {
    pub index_roots: Vec<String>,
    pub excludes: Vec<String>,
    pub favorites: Vec<String>,
    pub password: String,
    pub backups: Vec<Profile>,
    pub device: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode { Desktop, Server, Android }

/// Bir istegin nereye erisebilecegi. `roots: None` = sinirsiz (cihaz sahibi).
#[derive(Clone)]
pub struct Access { pub roots: Option<Arc<Vec<PathBuf>>>, pub guest: bool }

impl Access {
    /// `follow=false`: ogenin kendisi (sil/adlandir), `true`: gosterdigi yer (oku/yaz).
    pub fn path(&self, s: &str, follow: bool) -> Result<PathBuf> {
        let p = PathBuf::from(s);
        if !p.is_absolute() || s.contains('\0') { bail!("Geçersiz yol"); }
        if p.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir)) { bail!("Geçersiz yol"); }
        if let Some(roots) = &self.roots {
            // Baglanti degilse tam cozulur: Windows'ta harf buyuklugu ve kisa adlar da tek bicime iner.
            let link = fs::symlink_metadata(&p).is_ok_and(|m| m.is_symlink());
            let real = if follow || !link { canon(&p)? } else { canon(p.parent().context("Kök değiştirilemez")?)?.join(p.file_name().context("Kök değiştirilemez")?) };
            if !roots.iter().any(|r| real.starts_with(r)) || (!follow && roots.contains(&real)) { bail!("Bu konuma erişim izni yok"); }
            if real.components().any(|c| c.as_os_str().eq_ignore_ascii_case(".compass-trash")) { bail!("Bu konuma erişim izni yok"); }
        }
        Ok(p)
    }
}

/// Var olan en derin ustu cozer; kopuk sembolik bag uzerinden disari yazmayi engeller.
fn canon(p: &Path) -> Result<PathBuf> {
    let mut tail = vec![];
    let mut cur = p;
    loop {
        match fs::canonicalize(cur) {
            Ok(mut r) => { r.extend(tail.iter().rev()); return Ok(r); }
            Err(_) => {
                if fs::symlink_metadata(cur).is_ok() { bail!("Bağlantı çözülemedi"); }
                tail.push(cur.file_name().context("Geçersiz yol")?.to_owned());
                cur = cur.parent().context("Geçersiz yol")?;
            }
        }
    }
}

pub enum Undo { Rename(Vec<(PathBuf, PathBuf)>), Trash(Vec<PathBuf>), Create(PathBuf) }

pub struct Share { pub dir: PathBuf, pub pin: String, pub token: String, pub port: u16, pub stop: tokio::sync::watch::Sender<bool> }

pub struct App {
    pub data: PathBuf,
    pub mode: Mode,
    pub cfg: RwLock<Config>,
    pub roots: Option<Arc<Vec<PathBuf>>>,
    pub index: Arc<Index>,
    pub jobs: Jobs,
    pub undo: Mutex<Vec<Undo>>,
    pub share: Mutex<Option<Share>>,
    pub ftp: Mutex<Option<crate::ftp::Server>>,
    sessions: RwLock<HashMap<[u8; 32], (Access, Instant)>>,
    fails: Mutex<HashMap<std::net::IpAddr, (u32, Instant)>>,
    pub thumbs: tokio::sync::Semaphore,
}

const SESSION: Duration = Duration::from_secs(30 * 86400);

impl App {
    pub fn new(data: PathBuf, mode: Mode, roots: Vec<PathBuf>) -> Result<Arc<App>> {
        fs::create_dir_all(&data).with_context(|| format!("Veri klasörü açılamadı: {}", data.display()))?;
        let cf = data.join("config.json");
        let cfg: Config = match fs::read(&cf) {
            Ok(d) => serde_json::from_slice(&d).with_context(|| format!("Ayar dosyası bozuk: {}", cf.display()))?,
            Err(_) => Config::default(),
        };
        let roots = if roots.is_empty() { None } else {
            Some(Arc::new(roots.iter().map(|r| fs::canonicalize(r).with_context(|| format!("Kök bulunamadı: {}", r.display()))).collect::<Result<Vec<_>>>()?))
        };
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).div_ceil(2).clamp(2, 6);
        let app = Arc::new(App {
            index: Index::new(data.join("index.bin")), data, mode, cfg: RwLock::new(cfg), roots, jobs: Jobs::default(), undo: Default::default(),
            share: Default::default(), ftp: Default::default(), sessions: Default::default(), fails: Default::default(), thumbs: tokio::sync::Semaphore::new(n),
        });
        Ok(app)
    }

    pub fn index_roots(&self) -> Vec<PathBuf> {
        let c = self.cfg.read();
        if !c.index_roots.is_empty() { return c.index_roots.iter().map(PathBuf::from).filter(|p| p.is_dir()).collect(); }
        match &self.roots {
            Some(r) => r.iter().map(|p| clean(p)).collect(),
            None => home().into_iter().collect(),
        }
    }
    pub fn start(self: &Arc<Self>) {
        self.index.start(self.index_roots(), &self.cfg.read().excludes);
        let me = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(20)); // acilisla yarismasin
            crate::thumbs::trim(&me.data.join("thumbs"));
            loop { me.run_due_backups(); std::thread::sleep(Duration::from_secs(60)); }
        });
    }
    fn run_due_backups(self: &Arc<Self>) {
        let now = now();
        let due: Vec<Profile> = self.cfg.read().backups.iter().filter(|b| b.every_hours > 0 && now - b.last >= b.every_hours as i64 * 3600).cloned().collect();
        for p in due { if Path::new(&p.dest).parent().is_some_and(|d| d.is_dir()) { self.run_backup(p); } }
    }
    pub fn run_backup(self: &Arc<Self>, p: Profile) -> Arc<crate::jobs::Job> {
        // Basarisiz olsa da her dakika yeniden denenmesin.
        let _ = self.save_cfg(|c| if let Some(b) = c.backups.iter_mut().find(|b| b.id == p.id) { b.last = now(); });
        self.jobs.spawn("backup", format!("Yedekleniyor: {}", p.name), move |j| {
            let mut r = crate::backup::Repo::open(Path::new(&p.dest), true)?;
            Ok(serde_json::to_value(r.backup(&p, j)?)?)
        })
    }
    pub fn save_cfg(&self, f: impl FnOnce(&mut Config)) -> Result<()> {
        let mut c = self.cfg.write();
        f(&mut c);
        let p = self.data.join("config.json");
        let t = self.data.join("config.tmp");
        fs::write(&t, serde_json::to_vec_pretty(&*c)?)?;
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&t, fs::Permissions::from_mode(0o600))?; }
        Ok(fs::rename(t, p)?)
    }
    pub fn trash(&self) -> Trash {
        let own = self.mode != Mode::Desktop;
        let bases = match &self.roots {
            Some(r) => r.to_vec(),
            None if own => home().into_iter().chain(volumes()).filter_map(|h| fs::canonicalize(h).ok()).collect(),
            None => vec![],
        };
        Trash { own, bases }
    }
    pub fn owner(&self) -> Access { Access { roots: self.roots.clone(), guest: false } }

    // ---- Oturum ----
    pub fn new_session(&self, a: Access) -> String {
        let t = rand_hex(32);
        let mut s = self.sessions.write();
        s.retain(|_, v| v.1.elapsed() < SESSION);
        s.insert(*blake3::hash(t.as_bytes()).as_bytes(), (a, Instant::now()));
        t
    }
    pub fn session(&self, t: &str) -> Option<Access> {
        self.sessions.read().get(blake3::hash(t.as_bytes()).as_bytes()).filter(|s| s.1.elapsed() < SESSION).map(|s| s.0.clone())
    }
    pub fn end_session(&self, t: &str) { self.sessions.write().remove(blake3::hash(t.as_bytes()).as_bytes()); }
    pub fn drop_guests(&self) { self.sessions.write().retain(|_, v| !v.0.guest); }

    /// 5 yanlis denemeden sonra adres 60 sn kilitlenir.
    pub fn allowed(&self, ip: std::net::IpAddr) -> bool {
        let mut f = self.fails.lock();
        f.retain(|_, v| v.1.elapsed() < Duration::from_secs(60));
        f.get(&ip).map_or(true, |v| v.0 < 5) && f.values().map(|v| v.0).sum::<u32>() < 50
    }
    pub fn failed(&self, ip: std::net::IpAddr) { let mut f = self.fails.lock(); let e = f.entry(ip).or_insert((0, Instant::now())); e.0 += 1; e.1 = Instant::now(); }

    pub fn check_password(&self, p: &str) -> bool {
        use argon2::{Argon2, PasswordHash, PasswordVerifier};
        let h = self.cfg.read().password.clone();
        PasswordHash::new(&h).is_ok_and(|h| Argon2::default().verify_password(p.as_bytes(), &h).is_ok())
    }
    pub fn set_password(&self, p: &str) -> Result<()> {
        use argon2::{password_hash::SaltString, Argon2, PasswordHasher};
        if p.chars().count() < 8 { bail!("Parola en az 8 karakter olmalı"); }
        let mut b = [0u8; 16];
        getrandom::fill(&mut b).map_err(|e| anyhow::anyhow!("{e}"))?;
        let salt = SaltString::encode_b64(&b).map_err(|e| anyhow::anyhow!("{e}"))?;
        let h = Argon2::default().hash_password(p.as_bytes(), &salt).map_err(|e| anyhow::anyhow!("{e}"))?.to_string();
        self.save_cfg(|c| c.password = h)
    }
}

pub fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }

pub fn same(a: &str, b: &str) -> bool { blake3::hash(a.as_bytes()) == blake3::hash(b.as_bytes()) } // sabit zamanli

/// canonicalize'in Windows'ta ekledigi `\\?\` onekini gosterimden atar.
pub fn clean(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") { Some(r) if !r.starts_with("UNC") => PathBuf::from(r), _ => p.to_path_buf() }
}

/// Android kabugunun bildirdigi SD kart ve USB kokleri; /storage uygulamalara listelenmez.
pub fn volumes() -> Vec<PathBuf> {
    std::env::var("COMPASS_VOLUMES").unwrap_or_default().split(':').filter(|p| !p.is_empty()).map(PathBuf::from).filter(|p| p.is_dir()).collect()
}
pub fn home() -> Option<PathBuf> {
    if let Some(h) = std::env::var_os("COMPASS_HOME") { return Some(h.into()); }
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).filter(|p| p.is_dir())
}
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("COMPASS_DATA") { return d.into(); }
    let h = home().unwrap_or_else(std::env::temp_dir);
    if cfg!(windows) { std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or(h).join("Compass") }
    else if cfg!(target_os = "macos") { h.join("Library/Application Support/Compass") }
    else { std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| h.join(".local/share")).join("compass") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kok_disina_cikilamaz() {
        let t = tempfile::tempdir().unwrap();
        let (r, out) = (t.path().join("kok"), t.path().join("kok-disi"));
        fs::create_dir_all(r.join("a")).unwrap();
        fs::create_dir_all(&out).unwrap();
        let a = Access { roots: Some(Arc::new(vec![fs::canonicalize(&r).unwrap()])), guest: true };
        let s = |p: PathBuf| p.to_string_lossy().into_owned();
        assert!(a.path(&s(r.join("a/yeni/dosya")), true).is_ok());
        assert!(a.path(&s(r.clone()), true).is_ok());
        assert!(a.path(&s(r.clone()), false).is_err(), "kokun kendisi silinemez");
        assert!(a.path(&s(out.clone()), true).is_err(), "ortak onekli komsu klasor");
        assert!(a.path(&format!("{}/a/../../kok-disi", r.display()), true).is_err());
        assert!(a.path("goreli/yol", true).is_err());
        #[cfg(windows)] assert!(a.path(&s(t.path().join("KOK")), false).is_err(), "harf buyuklugu ile kok asilamaz");
        assert!(a.path(&s(r.join(".Compass-Trash")), false).is_err());
        #[cfg(unix)] {
            std::os::unix::fs::symlink(&out, r.join("bag")).unwrap();
            std::os::unix::fs::symlink(out.join("yok"), r.join("kopuk")).unwrap();
            assert!(a.path(&s(r.join("bag/x")), true).is_err());
            assert!(a.path(&s(r.join("kopuk")), true).is_err());
            assert!(a.path(&s(r.join("bag")), false).is_ok(), "bagin kendisi silinebilir");
        }
    }
    #[test]
    fn parola_ve_kilit() {
        let t = tempfile::tempdir().unwrap();
        let a = App::new(t.path().into(), Mode::Server, vec![]).unwrap();
        assert!(!a.check_password(""));
        assert!(a.set_password("kisa").is_err());
        a.set_password("uzun-parola").unwrap();
        assert!(a.check_password("uzun-parola") && !a.check_password("uzun-parolA"));
        let ip = "10.0.0.1".parse().unwrap();
        for _ in 0..5 { assert!(a.allowed(ip)); a.failed(ip); }
        assert!(!a.allowed(ip));
        let s = a.new_session(Access { roots: None, guest: true });
        assert!(a.session(&s).is_some());
        a.drop_guests();
        assert!(a.session(&s).is_none());
    }
}
