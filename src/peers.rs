//! Yerel agda cihaz bulma ve cihazdan cihaza gonderim.
use crate::app::App;
use crate::jobs::Job;
use anyhow::{bail, Context, Result};
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Method, Request};
use hyper_util::{client::legacy::{connect::HttpConnector, Client}, rt::TokioExecutor};
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::{atomic::Ordering::*, Arc};
use std::time::{Duration, Instant};

const DISCOVERY: u16 = 47870;
const ASK: &[u8] = b"COMPASS1?";
const PIECE: usize = 4 << 20;

/// Paket gondermeden varsayilan cikis arayuzunun adresini bulur.
pub fn lan_ip() -> Option<IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    s.local_addr().ok().map(|a| a.ip()).filter(|i| !i.is_unspecified())
}

pub fn device_name(app: &App) -> String {
    let n = app.cfg.read().device.clone();
    if !n.is_empty() { return n; }
    ["COMPUTERNAME", "HOSTNAME", "COMPASS_DEVICE"].iter().find_map(|k| std::env::var(k).ok())
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok().map(|s| s.trim().to_string())).filter(|s| !s.is_empty()).unwrap_or_else(|| "Compass".into())
}

/// Paylasim acikken arayan cihazlara yanit verir.
pub fn respond(bind: IpAddr, port: u16, name: String, mut stop: tokio::sync::watch::Receiver<bool>) {
    tokio::spawn(async move {
        let Ok(s) = tokio::net::UdpSocket::bind((bind, DISCOVERY)).await else { return };
        let mut b = [0u8; 64];
        loop {
            tokio::select! {
                _ = stop.changed() => return,
                r = s.recv_from(&mut b) => if let Ok((n, from)) = r { if &b[..n] == ASK { let _ = s.send_to(json!({"name": name, "port": port}).to_string().as_bytes(), from).await; } }
            }
        }
    });
}

pub fn discover() -> Vec<Value> {
    let Ok(s) = UdpSocket::bind("0.0.0.0:0") else { return vec![] };
    let _ = s.set_broadcast(true);
    let _ = s.set_read_timeout(Some(Duration::from_millis(150)));
    let _ = s.send_to(ASK, ("255.255.255.255", DISCOVERY));
    let (end, me) = (Instant::now() + Duration::from_millis(900), lan_ip());
    let mut out: Vec<Value> = vec![];
    let mut b = [0u8; 512];
    while Instant::now() < end && out.len() < 50 {
        let Ok((n, from)) = s.recv_from(&mut b) else { continue };
        let Ok(v) = serde_json::from_slice::<Value>(&b[..n]) else { continue };
        let Some(p) = v["port"].as_u64().filter(|p| *p > 0 && *p < 65536) else { continue };
        let addr = format!("{}:{p}", from.ip());
        if Some(from.ip()) == me || out.iter().any(|o| o["addr"] == addr) { continue; }
        out.push(json!({"name": v["name"].as_str().unwrap_or("Cihaz").chars().take(60).collect::<String>(), "addr": addr}));
    }
    out
}

fn enc(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }

struct Peer { http: Client<HttpConnector, Full<Bytes>>, base: String, cookie: String }
impl Peer {
    async fn call(&self, m: Method, path: &str, body: Bytes, json: bool) -> Result<(u16, Value, Option<String>)> {
        let mut r = Request::builder().method(m).uri(format!("{}{path}", self.base)).header("x-compass", "1").header("cookie", &self.cookie);
        if json { r = r.header("content-type", "application/json"); }
        let r = tokio::time::timeout(Duration::from_secs(60), self.http.request(r.body(Full::new(body))?)).await.context("Cihaz yanıt vermiyor")??;
        let set = r.headers().get("set-cookie").and_then(|c| c.to_str().ok()).and_then(|c| c.split(';').next()).map(String::from);
        let st = r.status().as_u16();
        let b = http_body_util::Limited::new(r.into_body(), 1 << 20).collect().await.map_err(|e| anyhow::anyhow!("{e}"))?.to_bytes();
        Ok((st, serde_json::from_slice(&b).unwrap_or(Value::Null), set))
    }
}

pub fn send(rt: tokio::runtime::Handle, addr: String, pin: String, items: Vec<PathBuf>, job: &Arc<Job>) -> Result<Value> {
    let addr: SocketAddr = addr.trim().trim_start_matches("http://").trim_end_matches('/').parse().context("Adres 192.168.1.20:7870 biçiminde olmalı")?;
    let mut p = Peer { http: Client::builder(TokioExecutor::new()).build_http(), base: format!("http://{addr}"), cookie: String::new() };
    let (st, v, c) = rt.block_on(p.call(Method::POST, "/api/login", json!({"password": pin}).to_string().into(), true)).context("Cihaza bağlanılamadı")?;
    if st != 200 { bail!("{}", v["error"].as_str().unwrap_or("PIN kabul edilmedi")); }
    p.cookie = c.context("Beklenmeyen yanıt")?;
    let (_, me, _) = rt.block_on(p.call(Method::GET, "/api/me", Bytes::new(), false))?;
    let dir = me["home"].as_str().context("Karşı cihaz klasör bildirmedi")?.to_string();

    let mut files = vec![];
    for i in items {
        let mut stk = vec![(i.clone(), i.file_name().unwrap_or_default().to_string_lossy().into_owned())];
        while let Some((path, rel)) = stk.pop() {
            job.tick()?;
            let Ok(m) = std::fs::symlink_metadata(&path) else { continue };
            if m.is_dir() { for e in std::fs::read_dir(&path).into_iter().flatten().flatten() { let n = e.file_name().to_string_lossy().into_owned(); stk.push((e.path(), format!("{rel}/{n}"))); } }
            else if m.is_file() { job.total.fetch_add(m.len(), Relaxed); files.push((path, rel, m.len(), crate::index::secs(&m))); }
        }
    }
    job.items.store(files.len() as u64, Relaxed);
    let mut buf = vec![0u8; PIECE];
    for (path, rel, size, mtime) in files {
        job.at(rel.clone());
        let id = &blake3::hash(format!("{rel}|{size}|{mtime}").as_bytes()).to_hex()[..32];
        let q = format!("dir={}&name={}&size={size}&mtime={mtime}&id={id}", enc(&dir), enc(&rel));
        let r = (|| -> Result<()> {
            let mut f = std::fs::File::open(&path)?;
            // Onceki deneme yarida kaldiysa kaldigi yerden surer.
            let (st, v, _) = rt.block_on(p.call(Method::GET, &format!("/api/upload?{q}"), Bytes::new(), false))?;
            if st != 200 { bail!("{}", v["error"].as_str().unwrap_or("reddedildi")); }
            let mut off = v["offset"].as_u64().unwrap_or(0).min(size);
            f.seek(SeekFrom::Start(off))?;
            job.add(off);
            loop {
                job.tick()?;
                let mut n = 0;
                while n < PIECE { let k = f.read(&mut buf[n..])?; if k == 0 { break; } n += k; }
                if n == 0 && off < size { bail!("dosya gönderilirken küçüldü"); }
                let (st, v, _) = rt.block_on(p.call(Method::POST, &format!("/api/upload?{q}&offset={off}"), Bytes::copy_from_slice(&buf[..n]), false))?;
                if st != 200 { bail!("{}", v["error"].as_str().unwrap_or("aktarım reddedildi")); }
                off += n as u64;
                job.add(n as u64);
                if off >= size { return Ok(()); }
            }
        })();
        match r { Err(e) if e.is::<crate::jobs::Cancelled>() => return Err(e), Err(e) => job.error(path.display(), format!("{e:#}")), Ok(()) => {} }
        job.item();
    }
    Ok(Value::Null)
}
