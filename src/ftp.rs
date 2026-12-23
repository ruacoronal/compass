//! Yerel ag icin FTP sunucusu. Dosya yoneticileri, televizyonlar, kameralar ve yazicilar dogrudan baglanabilir.
//! Sifresiz bir protokoldur: yalnizca yerel ag adresleri kabul edilir ve erisim secilen klasorle sinirlidir.
use crate::app::{same, Access, App};
use crate::fsops::{rand_hex, valid_name};
use crate::jobs::Job;
use anyhow::{bail, Context, Result};
use std::fs;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

const MAX: usize = 40;

#[derive(Clone)]
pub struct Conf { pub dir: PathBuf, pub user: String, pub pass: String, pub write: bool, /** Parolasiz, yalnizca okuma. */ pub anon: bool }
pub struct Server { pub conf: Conf, pub port: u16, pub clients: Arc<AtomicUsize>, stop: watch::Sender<bool> }
impl Drop for Server { fn drop(&mut self) { let _ = self.stop.send(true); } }

pub async fn start(app: Arc<App>, conf: Conf, bind: IpAddr, port: u16) -> Result<Server> {
    let l = TcpListener::bind((bind, port)).await.with_context(|| format!("{port} numaralı bağlantı noktası kullanılamıyor"))?;
    let port = l.local_addr()?.port();
    let root = fs::canonicalize(&conf.dir)?;
    let access = Access { roots: Some(Arc::new(vec![root.clone()])), guest: true };
    let (stop, rx) = watch::channel(false);
    let clients = Arc::new(AtomicUsize::new(0));
    let (n, c) = (clients.clone(), conf.clone());
    let mut end = rx.clone();
    tokio::spawn(async move {
        loop {
            let (s, peer) = tokio::select! { _ = end.changed() => return, r = l.accept() => match r { Ok(x) => x, Err(_) => { tokio::time::sleep(Duration::from_millis(200)).await; continue } } };
            if !local(peer.ip()) || n.load(Relaxed) >= MAX { continue; }
            let mut ses = Session { app: app.clone(), conf: c.clone(), root: root.clone(), access: access.clone(), peer, me: s.local_addr().map_or(Ipv4Addr::LOCALHOST.into(), |a| a.ip()), cwd: vec![], user: String::new(), auth: false, data: Data::None, rest: 0, from: None };
            let (n, mut end) = (n.clone(), rx.clone());
            n.fetch_add(1, Relaxed);
            tokio::spawn(async move {
                let _ = s.set_nodelay(true);
                tokio::select! { _ = end.changed() => {}, _ = ses.run(s) => {} }
                n.fetch_sub(1, Relaxed);
            });
        }
    });
    Ok(Server { conf, port, clients, stop })
}

fn local(ip: IpAddr) -> bool { matches!(ip, IpAddr::V4(i) if i.is_private() || i.is_loopback() || i.is_link_local()) }

enum Data { None, Passive(TcpListener), Active(SocketAddr) }
struct Session { app: Arc<App>, conf: Conf, root: PathBuf, access: Access, peer: SocketAddr, me: IpAddr, cwd: Vec<String>, user: String, auth: bool, data: Data, rest: u64, from: Option<PathBuf> }

type Reply = (u16, String);
fn re(c: u16, s: impl Into<String>) -> Result<Reply> { Ok((c, s.into())) }

impl Session {
    async fn run(&mut self, s: TcpStream) -> Result<()> {
        let (r, mut w) = s.into_split();
        let mut r = BufReader::new(r);
        w.write_all(b"220 Compass FTP\r\n").await?;
        loop {
            let mut b = vec![];
            let n = tokio::time::timeout(Duration::from_secs(900), (&mut r).take(8192).read_until(b'\n', &mut b)).await??;
            if n == 0 || b.last() != Some(&b'\n') { return Ok(()); }
            let line = String::from_utf8_lossy(&b);
            let line = line.trim_end_matches(['\r', '\n']);
            let (cmd, arg) = line.split_once(' ').unwrap_or((line, ""));
            let cmd = cmd.to_ascii_uppercase();
            let (code, text) = match self.handle(&cmd, arg, &mut w).await { Ok(x) => x, Err(e) => (550, format!("{e}").replace(['\r', '\n'], " ")) };
            if text.contains('\n') {
                let mut o = String::new();
                let v: Vec<&str> = text.lines().collect();
                for (i, l) in v.iter().enumerate() { o += &if i == 0 { format!("{code}-{l}\r\n") } else if i + 1 == v.len() { format!("{code} {l}\r\n") } else { format!(" {l}\r\n") }; }
                w.write_all(o.as_bytes()).await?;
            } else { w.write_all(format!("{code} {text}\r\n").as_bytes()).await?; }
            if code == 221 || code == 421 { return Ok(()); }
        }
    }

    /// Istemcinin yolunu kok altindaki parcalara cevirir; `..` kokun ustune cikamaz.
    fn parts(&self, a: &str) -> Result<Vec<String>> {
        let mut v = if a.starts_with('/') { vec![] } else { self.cwd.clone() };
        for c in a.split('/') { match c { "" | "." => {} ".." => { v.pop(); } c => { valid_name(c)?; if hidden(c) { bail!("Bulunamadı"); } v.push(c.into()); } } }
        Ok(v)
    }
    fn real(&self, a: &str, follow: bool) -> Result<PathBuf> {
        let p = self.parts(a)?.iter().fold(self.root.clone(), |p, c| p.join(c));
        self.access.path(&p.to_string_lossy(), follow)
    }
    fn can_write(&self) -> Result<()> { if !self.conf.write || self.conf.anon { bail!("Salt okunur"); } Ok(()) }

    async fn handle(&mut self, cmd: &str, arg: &str, w: &mut tokio::net::tcp::OwnedWriteHalf) -> Result<Reply> {
        match cmd {
            "USER" => { self.user = arg.into(); self.auth = false; return if self.conf.anon { self.auth = true; re(230, "Hos geldiniz") } else { re(331, "Parola gerekli") }; }
            "PASS" => {
                if self.conf.anon { return re(230, "Hos geldiniz"); }
                if !self.app.allowed(self.peer.ip()) { return re(421, "Cok fazla hatali deneme"); }
                if same(&self.user, &self.conf.user) & same(arg, &self.conf.pass) { self.auth = true; return re(230, "Hos geldiniz"); }
                self.app.failed(self.peer.ip());
                tokio::time::sleep(Duration::from_millis(700)).await;
                return re(530, "Kullanici adi ya da parola hatali");
            }
            "QUIT" => return re(221, "Gorusuruz"),
            "FEAT" => return re(211, "Ozellikler\nUTF8\nEPSV\nPASV\nSIZE\nMDTM\nMFMT\nREST STREAM\nMLST type*;size*;modify*;\nEnd"),
            "SYST" => return re(215, "UNIX Type: L8"),
            "NOOP" => return re(200, "Tamam"),
            "OPTS" => return if arg.to_ascii_uppercase().starts_with("UTF8") || arg.to_ascii_uppercase().starts_with("MLST") { re(200, "Tamam") } else { re(501, "Bilinmeyen secenek") },
            "AUTH" | "PBSZ" | "PROT" => return re(502, "TLS yok"),
            _ if !self.auth => return re(530, "Once giris yapin"),
            _ => {}
        }
        let rest = std::mem::take(&mut self.rest);
        let from = self.from.take();
        match cmd {
            "PWD" | "XPWD" => re(257, format!("\"/{}\"", self.cwd.join("/").replace('"', "\"\""))),
            "CWD" | "XCWD" | "CDUP" | "XCUP" => {
                let a = if cmd.ends_with("UP") { ".." } else { arg };
                if !self.real(a, true)?.is_dir() { bail!("Klasör bulunamadı"); }
                self.cwd = self.parts(a)?;
                re(250, "Tamam")
            }
            "TYPE" | "STRU" | "MODE" | "ALLO" => re(200, "Tamam"),
            "PASV" => {
                let IpAddr::V4(ip) = self.me else { return re(425, "EPSV kullanin") };
                let l = TcpListener::bind((self.me, 0)).await?;
                let p = l.local_addr()?.port();
                self.data = Data::Passive(l);
                let o = ip.octets();
                re(227, format!("Entering Passive Mode ({},{},{},{},{},{})", o[0], o[1], o[2], o[3], p >> 8, p & 255))
            }
            "EPSV" => {
                let l = TcpListener::bind((self.me, 0)).await?;
                let p = l.local_addr()?.port();
                self.data = Data::Passive(l);
                re(229, format!("Entering Extended Passive Mode (|||{p}|)"))
            }
            "PORT" | "EPRT" => {
                let a: SocketAddr = if cmd == "PORT" {
                    let v: Vec<u8> = arg.split(',').map(|x| x.trim().parse()).collect::<Result<_, _>>().context("Geçersiz adres")?;
                    if v.len() != 6 { bail!("Geçersiz adres"); }
                    (Ipv4Addr::new(v[0], v[1], v[2], v[3]), (v[4] as u16) << 8 | v[5] as u16).into()
                } else {
                    let v: Vec<&str> = arg.split('|').collect();
                    if v.len() < 4 { bail!("Geçersiz adres"); }
                    (v[2].parse::<IpAddr>()?, v[3].parse::<u16>()?).into()
                };
                // Sunucuyu baska makinelere baglanmaya zorlama (FTP bounce) kapali.
                if a.ip() != self.peer.ip() || a.port() < 1024 { return re(501, "Yalnizca kendi adresiniz"); }
                self.data = Data::Active(a);
                re(200, "Tamam")
            }
            "REST" => { self.rest = arg.trim().parse().context("Geçersiz konum")?; re(350, "Tamam") }
            "SIZE" => { let m = fs::metadata(self.real(arg, true)?)?; if !m.is_file() { bail!("Dosya değil"); } re(213, m.len().to_string()) }
            "MDTM" => re(213, stamp(crate::index::secs(&fs::metadata(self.real(arg, true)?)?))),
            "MFMT" => {
                self.can_write()?;
                let (t, p) = arg.split_once(' ').context("Eksik")?;
                filetime::set_file_mtime(self.real(p, true)?, filetime::FileTime::from_unix_time(unstamp(t)?, 0))?;
                re(213, format!("Modify={t}; {p}"))
            }
            "MLST" => { let p = self.real(arg, true)?; re(250, format!("Bilgi\n{}\nEnd", fact(&fs::metadata(&p)?, arg))) }
            "LIST" | "NLST" | "MLSD" => {
                // `LIST -la` gibi kabuk secenekleri yok sayilir.
                let a = if cmd == "MLSD" { arg } else { arg.trim_start_matches(|c| c == ' ').strip_prefix('-').map_or(arg, |x| x.split_once(' ').map_or("", |y| y.1)) };
                let (p, c) = (self.real(a, true)?, cmd.to_string());
                let text = tokio::task::spawn_blocking(move || listing(&p, &c)).await??;
                let mut d = self.open(w).await?;
                d.write_all(text.as_bytes()).await?;
                d.shutdown().await?;
                re(226, "Tamamlandi")
            }
            "RETR" => {
                let mut f = tokio::fs::File::open(self.real(arg, true)?).await?;
                if !f.metadata().await?.is_file() { bail!("Dosya değil"); }
                f.seek(std::io::SeekFrom::Start(rest)).await?;
                let mut d = self.open(w).await?;
                tokio::io::copy_buf(&mut BufReader::with_capacity(256 << 10, f), &mut d).await?;
                d.shutdown().await?;
                re(226, "Tamamlandi")
            }
            "STOR" | "APPE" => {
                self.can_write()?;
                let p = self.real(arg, true)?;
                if p == self.root || p.is_dir() { bail!("Bu ad bir klasöre ait"); }
                let whole = cmd == "STOR" && rest == 0;
                // Yarim kalan yukleme var olan dosyayi bozmasin: once gecici ada yazilir.
                let t = if whole { p.with_file_name(format!(".compass-{}.part", rand_hex(8))) } else { p.clone() };
                let mut f = tokio::fs::OpenOptions::new().write(true).create(true).truncate(false).open(&t).await?;
                if !whole {
                    let len = f.metadata().await?.len();
                    let at = if cmd == "APPE" { len } else { rest };
                    if at > len { return re(554, "Konum dosyanin disinda"); }
                    f.set_len(at).await?;
                    f.seek(std::io::SeekFrom::Start(at)).await?;
                }
                let r = async {
                    let d = self.open(w).await?;
                    tokio::io::copy_buf(&mut BufReader::with_capacity(256 << 10, d), &mut f).await?;
                    f.flush().await?;
                    anyhow::Ok(())
                }.await;
                drop(f);
                if whole { if r.is_ok() { fs::rename(&t, &p)?; } else { let _ = fs::remove_file(&t); } }
                r?;
                re(226, "Tamamlandi")
            }
            "MKD" | "XMKD" => { self.can_write()?; fs::create_dir(self.real(arg, true)?)?; re(257, format!("\"/{}\"", self.parts(arg)?.join("/").replace('"', "\"\""))) }
            "RMD" | "XRMD" => { self.can_write()?; fs::remove_dir(self.real(arg, false)?)?; re(250, "Silindi") }
            "DELE" => {
                self.can_write()?;
                let p = self.real(arg, false)?;
                if fs::symlink_metadata(&p)?.is_dir() { bail!("Dosya değil"); }
                let app = self.app.clone();
                // Yanlislikla silinen dosya geri alinabilsin.
                let n = tokio::task::spawn_blocking(move || app.trash().put(&[crate::app::clean(&p)], &Job::detached()).map(|v| v.len())).await??;
                if n == 0 { bail!("Silinemedi"); }
                re(250, "Cope tasindi")
            }
            "RNFR" => { self.can_write()?; let p = self.real(arg, false)?; fs::symlink_metadata(&p)?; self.from = Some(p); re(350, "Yeni ad?") }
            "RNTO" => {
                self.can_write()?;
                let (a, b) = (from.context("Önce RNFR")?, self.real(arg, false)?);
                if crate::fsops::exists(&b) && a.to_string_lossy().to_lowercase() != b.to_string_lossy().to_lowercase() { bail!("Bu ad zaten var"); }
                fs::rename(a, b)?;
                re(250, "Tamam")
            }
            "ABOR" => re(226, "Tamam"),
            _ => re(502, "Desteklenmiyor"),
        }
    }

    async fn open(&mut self, w: &mut tokio::net::tcp::OwnedWriteHalf) -> Result<TcpStream> {
        let d = std::mem::replace(&mut self.data, Data::None);
        w.write_all(b"150 Basliyor\r\n").await?;
        let t = Duration::from_secs(20);
        Ok(match d {
            Data::Passive(l) => tokio::time::timeout(t, async { loop { let (s, a) = l.accept().await?; if a.ip() == self.peer.ip() { return std::io::Result::Ok(s); } } }).await.context("Veri bağlantısı kurulamadı")??,
            Data::Active(a) => tokio::time::timeout(t, TcpStream::connect(a)).await.context("Veri bağlantısı kurulamadı")??,
            Data::None => bail!("Önce PASV ya da EPSV"),
        })
    }
}

fn hidden(n: &str) -> bool { n.to_ascii_lowercase().starts_with(".compass-") }
fn listing(p: &std::path::Path, cmd: &str) -> Result<String> {
    let now = crate::app::now();
    let mut v: Vec<(String, fs::Metadata)> = if p.is_dir() {
        fs::read_dir(p)?.flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, fs::metadata(e.path()).or_else(|_| e.metadata()).ok()?))).filter(|x| !hidden(&x.0) && !x.0.contains(['\r', '\n'])).collect()
    } else { vec![(p.file_name().unwrap_or_default().to_string_lossy().into(), fs::metadata(p)?)] };
    v.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(v.iter().map(|(n, m)| match cmd {
        "NLST" => format!("{n}\r\n"),
        "MLSD" => format!("{}\r\n", fact(m, n)),
        _ => format!("{} 1 compass compass {:>13} {} {n}\r\n", if m.is_dir() { "drwxr-xr-x" } else { "-rw-r--r--" }, m.len(), when(crate::index::secs(m), now)),
    }).collect())
}
fn fact(m: &fs::Metadata, n: &str) -> String { if m.is_dir() { format!("type=dir;modify={}; {n}", stamp(crate::index::secs(m))) } else { format!("type=file;size={};modify={}; {n}", m.len(), stamp(crate::index::secs(m))) } }

/// Unix saniyesi -> (yil, ay, gun, saat, dakika, saniye), UTC.
fn civil(t: i64) -> (i64, i64, i64, i64, i64, i64) {
    let (d, s) = (t.div_euclid(86400) + 719_468, t.rem_euclid(86400));
    let era = d.div_euclid(146_097);
    let doe = d.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1, s / 3600, s / 60 % 60, s % 60)
}
fn stamp(t: i64) -> String { let (y, m, d, h, i, s) = civil(t); format!("{y:04}{m:02}{d:02}{h:02}{i:02}{s:02}") }
fn unstamp(t: &str) -> Result<i64> {
    if t.len() < 14 || !t.as_bytes()[..14].iter().all(u8::is_ascii_digit) { bail!("Geçersiz tarih"); }
    let n = |a: usize, b: usize| t[a..b].parse::<i64>().unwrap_or(0);
    let (y, m, d) = (n(0, 4), n(4, 6), n(6, 8));
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) { bail!("Geçersiz tarih"); }
    let y2 = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y2.div_euclid(400), y2.rem_euclid(400));
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Ok((era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468) * 86400 + n(8, 10) * 3600 + n(10, 12) * 60 + n(12, 14))
}
fn when(t: i64, now: i64) -> String {
    let (y, m, d, h, i, _) = civil(t);
    let mon = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][m as usize - 1];
    if (now - t).abs() < 180 * 86400 { format!("{mon} {d:>2} {h:02}:{i:02}") } else { format!("{mon} {d:>2} {y:>5}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tarih_gidis_donus() {
        assert_eq!(stamp(1_766_490_000), "20251223114000");
        for t in [0, 951_782_400, 1_709_164_800, 1_766_490_000, 4_102_444_800] { assert_eq!(unstamp(&stamp(t)).unwrap(), t); }
        assert!(unstamp("2025").is_err() && unstamp("ş2025122311400").is_err());
    }
    #[test]
    fn yalnizca_yerel_ag() {
        for (a, k) in [("192.168.1.5", true), ("10.0.0.2", true), ("127.0.0.1", true), ("8.8.8.8", false), ("172.32.0.1", false)] { assert_eq!(local(a.parse().unwrap()), k, "{a}"); }
    }
}
