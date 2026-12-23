//! HTTP katmani. Ayni yonlendirici masaustu, sunucu ve yerel paylasim icin kullanilir.
use crate::app::{now, same, Access, App, Mode, Share, Undo};
use crate::backup::{self, Profile, Repo};
use crate::fsops::{self, exists, rand_hex, unique, valid_name, Policy};
use crate::index::{read_batch, secs, DIR, HIDDEN, LINK};
use crate::jobs::Job;
use crate::{peers, tools};
use anyhow::{bail, Context, Result};
use axum::body::Body;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Extension, Query, Request, State};
use axum::http::{header as h, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{from_fn_with_state, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use parking_lot::Mutex;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

#[derive(Clone)]
pub struct St { pub app: Arc<App>, cookie: Arc<str>, token: Option<Arc<str>>, share: bool, tickets: Arc<Mutex<HashMap<String, (Vec<PathBuf>, Instant)>>> }

pub struct Fail(StatusCode, String);
impl<E: Into<anyhow::Error>> From<E> for Fail {
    fn from(e: E) -> Self {
        let e: anyhow::Error = e.into();
        let io = e.chain().find_map(|c| c.downcast_ref::<std::io::Error>()).map(|i| i.kind());
        use std::io::ErrorKind::*;
        let (s, m) = match io {
            Some(NotFound) => (StatusCode::NOT_FOUND, Some("Bulunamadı")),
            Some(PermissionDenied) => (StatusCode::FORBIDDEN, Some("Erişim reddedildi")),
            Some(AlreadyExists) => (StatusCode::CONFLICT, Some("Bu ad zaten var")),
            _ => (StatusCode::BAD_REQUEST, None),
        };
        Fail(s, m.map_or_else(|| format!("{e:#}"), String::from))
    }
}
impl IntoResponse for Fail { fn into_response(self) -> Response { (self.0, Json(json!({"error": self.1}))).into_response() } }
type R<T = Json<Value>> = Result<T, Fail>;
type A = Extension<Access>;
type S = State<St>;

async fn blk<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T, Fail> {
    tokio::task::spawn_blocking(f).await.map_err(|_| Fail(StatusCode::INTERNAL_SERVER_ERROR, "İç hata".into()))?.map_err(Fail::from)
}
fn ok() -> R { Ok(Json(json!({"ok": true}))) }
fn started(j: Arc<Job>) -> R { Ok(Json(json!({"job": j.id}))) }
fn paths(a: &Access, v: &[String], follow: bool) -> Result<Vec<PathBuf>> { if v.is_empty() { bail!("Öğe seçilmedi"); } v.iter().map(|p| a.path(p, follow)).collect() }

const HTML: &str = include_str!("../ui/index.html");
const JS: &str = include_str!("../ui/app.js");
const CSS: &str = include_str!("../ui/app.css");
const ICON: &str = include_str!("../ui/icon.svg");
const MANIFEST: &str = include_str!("../ui/manifest.webmanifest");

async fn asset(req: Request) -> Response {
    let (name, ty, body) = match req.uri().path() {
        "/app.js" => ("app.js", "text/javascript; charset=utf-8", JS),
        "/app.css" => ("app.css", "text/css; charset=utf-8", CSS),
        "/icon.svg" => ("icon.svg", "image/svg+xml", ICON),
        "/manifest.webmanifest" => ("manifest.webmanifest", "application/manifest+json", MANIFEST),
        _ => ("index.html", "text/html; charset=utf-8", HTML),
    };
    // Gelistirirken arayuzu yeniden derlemeden denemek icin.
    let live = if cfg!(debug_assertions) { std::env::var("COMPASS_UI").ok().and_then(|d| fs::read_to_string(Path::new(&d).join(name)).ok()) } else { None };
    let body = live.unwrap_or_else(|| body.to_string());
    let tag = format!("\"{}\"", &blake3::hash(body.as_bytes()).to_hex()[..16]);
    let hd = [(h::CONTENT_TYPE, ty.to_string()), (h::ETAG, tag.clone()), (h::CACHE_CONTROL, "no-cache".into()),
        (h::CONTENT_SECURITY_POLICY, "default-src 'self'; img-src 'self' blob: data:; media-src 'self' blob:; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'".into())];
    if req.headers().get(h::IF_NONE_MATCH).is_some_and(|v| v.as_bytes() == tag.as_bytes()) { return (StatusCode::NOT_MODIFIED, hd).into_response(); }
    (hd, body).into_response()
}

fn cookie_of<'a>(hd: &'a HeaderMap, name: &str) -> Option<&'a str> {
    hd.get_all(h::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';')).find_map(|c| c.trim().strip_prefix(name)?.strip_prefix('='))
}
fn set_cookie(st: &St, hd: &HeaderMap, v: &str, age: u64) -> HeaderValue {
    let sec = if hd.get("x-forwarded-proto").is_some_and(|p| p == "https") { "; Secure" } else { "" };
    HeaderValue::from_str(&format!("{}={v}; HttpOnly; SameSite=Lax; Path=/; Max-Age={age}{sec}", st.cookie)).unwrap()
}

/// Misafirin (yerel paylasim) kullanabildigi uclar. Listede olmayan her sey kapali.
const GUEST: &[&str] = &["/api/me", "/api/list", "/api/file", "/api/thumb", "/api/peek", "/api/upload", "/api/mkdir", "/api/zip", "/api/zip-ticket", "/api/info", "/api/logout"];

async fn guard(State(st): S, mut req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    if !path.starts_with("/api/") {
        // Tek seferlik baglanti: masaustu penceresi ya da QR kodu.
        if let (Some(t), Some(k)) = (&st.token, req.uri().query().and_then(|q| q.split('&').find_map(|p| p.strip_prefix("k=")))) {
            if same(k, t) {
                let a = if st.share { guest(&st.app) } else { Some(st.app.owner()) };
                if let Some(a) = a {
                    let s = st.app.new_session(a);
                    let c = set_cookie(&st, req.headers(), &s, 30 * 86400);
                    return ([(h::SET_COOKIE, c)], Redirect::to("/")).into_response();
                }
            }
        }
        return next.run(req).await;
    }
    if req.method() != Method::GET && !req.headers().contains_key("x-compass") { return Fail(StatusCode::FORBIDDEN, "Geçersiz istek".into()).into_response(); }
    if matches!(path.as_str(), "/api/login" | "/api/hello") { return next.run(req).await; }
    let a = cookie_of(req.headers(), &st.cookie).and_then(|t| st.app.session(t)).filter(|a| a.guest == st.share);
    let Some(a) = a else { return Fail(StatusCode::UNAUTHORIZED, "Oturum gerekli".into()).into_response() };
    if a.guest && !GUEST.contains(&path.as_str()) { return Fail(StatusCode::FORBIDDEN, "Paylaşımda bu işlem kapalı".into()).into_response(); }
    req.extensions_mut().insert(a);
    let mut r = next.run(req).await;
    r.headers_mut().entry(h::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    r.headers_mut().insert(h::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    r
}

fn guest(app: &App) -> Option<Access> {
    let s = app.share.lock();
    Some(Access { roots: Some(Arc::new(vec![fs::canonicalize(&s.as_ref()?.dir).ok()?])), guest: true })
}

async fn hello(State(st): S) -> Json<Value> { Json(json!({"share": st.share, "mode": format!("{:?}", st.app.mode).to_lowercase()})) }

#[derive(Deserialize)] struct Login { password: String }
async fn login(State(st): S, ConnectInfo(ip): ConnectInfo<SocketAddr>, hd: HeaderMap, Json(b): Json<Login>) -> R<Response> {
    if !st.app.allowed(ip.ip()) { return Err(Fail(StatusCode::TOO_MANY_REQUESTS, "Çok fazla hatalı deneme. Bir dakika bekleyin.".into())); }
    let a = if st.share {
        let good = st.app.share.lock().as_ref().is_some_and(|s| same(&s.pin, b.password.trim()));
        good.then(|| guest(&st.app)).flatten()
    } else {
        let app = st.app.clone();
        blk(move || Ok(app.check_password(&b.password))).await?.then(|| st.app.owner())
    };
    let Some(a) = a else { st.app.failed(ip.ip()); return Err(Fail(StatusCode::UNAUTHORIZED, if st.share { "PIN hatalı" } else { "Parola hatalı" }.into())) };
    let s = st.app.new_session(a);
    Ok(([(h::SET_COOKIE, set_cookie(&st, &hd, &s, 30 * 86400))], Json(json!({"ok": true}))).into_response())
}
async fn logout(State(st): S, hd: HeaderMap) -> Response {
    if let Some(t) = cookie_of(&hd, &st.cookie) { st.app.end_session(t); }
    ([(h::SET_COOKIE, set_cookie(&st, &hd, "", 0))], Json(json!({"ok": true}))).into_response()
}

fn places(app: &App) -> Value {
    let mut fav = vec![];
    if let Some(hm) = crate::app::home().filter(|_| app.roots.is_none()) {
        fav.push(json!({"n": "Ana klasör", "p": hm.to_string_lossy(), "i": "home"}));
        for (dirs, n, i) in [(["Desktop", "Masaüstü"], "Masaüstü", "desktop"), (["Documents", "Belgeler"], "Belgeler", "doc"), (["Downloads", "Download"], "İndirilenler", "download"), (["Pictures", "DCIM"], "Resimler", "image"), (["Music", "Müzik"], "Müzik", "music"), (["Videos", "Movies"], "Videolar", "video")] {
            if let Some(p) = dirs.iter().map(|d| hm.join(d)).find(|p| p.is_dir()) { fav.push(json!({"n": n, "p": p.to_string_lossy(), "i": i})); }
        }
    }
    let mut vol = vec![];
    if let Some(r) = &app.roots { for p in r.iter().map(|p| crate::app::clean(p)) { vol.push(json!({"n": p.file_name().map_or(p.to_string_lossy(), |n| n.to_string_lossy()), "p": p.to_string_lossy(), "i": "drive"})); } }
    else if app.mode == Mode::Android {
        for p in crate::app::volumes() { vol.push(json!({"n": "SD kart / USB", "p": p.to_string_lossy(), "i": "drive"})); }
    } else {
        let d = sysinfo::Disks::new_with_refreshed_list();
        let mut seen = std::collections::HashSet::new();
        for d in d.iter() {
            let m = d.mount_point().to_string_lossy().into_owned();
            if d.total_space() == 0 || !seen.insert(m.clone()) { continue; }
            if cfg!(unix) && ["/boot", "/snap", "/etc", "/run", "/var/lib", "/System/Volumes"].iter().any(|x| m.starts_with(x)) { continue; }
            let l = d.name().to_string_lossy();
            let n = if cfg!(windows) { format!("{} ({})", if l.is_empty() { "Yerel Disk" } else { &l }, m.trim_end_matches('\\')) } else { m.clone() };
            vol.push(json!({"n": n, "p": m, "i": if d.is_removable() { "usb" } else { "drive" }, "total": d.total_space(), "free": d.available_space()}));
        }
        if cfg!(unix) && vol.is_empty() { vol.push(json!({"n": "/", "p": "/", "i": "drive"})); }
    }
    json!({"fav": fav, "vol": vol})
}

async fn me(State(st): S, Extension(a): A) -> R {
    blk(move || {
        let app = &st.app;
        if a.guest {
            let d = app.share.lock().as_ref().map(|s| s.dir.clone()).context("Paylaşım kapalı")?;
            let n = d.file_name().unwrap_or_default().to_string_lossy().into_owned();
            return Ok(Json(json!({"guest": true, "mode": "share", "sep": std::path::MAIN_SEPARATOR.to_string(), "home": d.to_string_lossy(), "device": peers::device_name(app),
                "places": {"fav": [{"n": n, "p": d.to_string_lossy(), "i": "folder"}], "vol": []}, "user": []})));
        }
        let c = app.cfg.read().clone();
        let home = a.roots.as_ref().and_then(|r| r.first().map(|p| crate::app::clean(p))).or_else(crate::app::home).unwrap_or_else(|| "/".into());
        Ok(Json(json!({
            "guest": false, "mode": format!("{:?}", app.mode).to_lowercase(), "os": std::env::consts::OS, "sep": std::path::MAIN_SEPARATOR.to_string(), "home": home.to_string_lossy(),
            "device": peers::device_name(app), "places": places(app), "user": c.favorites, "indexRoots": app.index_roots().iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>(), "excludes": c.excludes, "version": env!("CARGO_PKG_VERSION"), "isDefault": app.mode == Mode::Desktop && is_default(),
        })))
    }).await
}

#[derive(Deserialize)] struct P { path: String }
async fn list(State(st): S, Extension(a): A, Query(q): Query<P>) -> R<Response> {
    let body = blk(move || {
        let t = Instant::now();
        let p = a.path(&q.path, true)?;
        let b = read_batch(&p, &|n| n.starts_with(".compass-"))?;
        let ix = b.sorted();
        let mut size: Vec<i64> = ix.iter().map(|&i| if b.flags[i as usize] & DIR != 0 { -1 } else { b.size[i as usize] as i64 }).collect();
        // Klasor boyutlari indeksten bedavaya gelir.
        if !a.guest && !st.app.index.partial.load(Relaxed) {
            let s = st.app.index.store.read();
            if let Some((id, true)) = s.lookup(&p) {
                let tot = st.app.index.totals(&s);
                for (k, &i) in ix.iter().enumerate() {
                    if b.flags[i as usize] & (DIR | LINK) == DIR { if let Some(c) = s.dir_child(id, b.name(i as usize)) { size[k] = tot.size[c as usize] as i64; } }
                }
            }
        }
        #[derive(serde::Serialize)]
        struct L<'a> { path: &'a str, parent: Option<String>, n: Vec<&'a str>, s: Vec<i64>, m: Vec<i64>, f: Vec<u8>, us: u128 }
        let parent = p.parent().filter(|x| a.path(&x.to_string_lossy(), true).is_ok()).map(|x| x.to_string_lossy().into_owned());
        let l = L { path: &q.path, parent, n: ix.iter().map(|&i| b.name(i as usize)).collect(), s: size, m: ix.iter().map(|&i| b.mtime[i as usize]).collect(),
            f: ix.iter().map(|&i| b.flags[i as usize] & (DIR | HIDDEN | LINK)).collect(), us: t.elapsed().as_micros() };
        Ok(serde_json::to_vec(&l)?)
    }).await?;
    Ok(([(h::CONTENT_TYPE, "application/json")], body).into_response())
}

fn mime(p: &Path) -> (&'static str, bool) {
    let e = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let safe = match e.as_str() {
        "jpg" | "jpeg" => "image/jpeg", "png" => "image/png", "gif" => "image/gif", "webp" => "image/webp", "bmp" => "image/bmp", "avif" => "image/avif", "ico" => "image/x-icon", "svg" => "image/svg+xml",
        "mp4" | "m4v" => "video/mp4", "webm" => "video/webm", "mov" => "video/quicktime", "mkv" => "video/x-matroska",
        "mp3" => "audio/mpeg", "m4a" => "audio/mp4", "ogg" | "opus" => "audio/ogg", "wav" => "audio/wav", "flac" => "audio/flac", "aac" => "audio/aac",
        "pdf" => "application/pdf",
        _ => return ("application/octet-stream", false),
    };
    (safe, true)
}
fn disposition(name: &str, dl: bool) -> HeaderValue {
    let e: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    HeaderValue::from_str(&format!("{}; filename*=UTF-8''{e}", if dl { "attachment" } else { "inline" })).unwrap_or(HeaderValue::from_static("attachment"))
}

#[derive(Deserialize)] struct FileQ { path: String, #[serde(default)] dl: u8 }
async fn file(Extension(a): A, Query(q): Query<FileQ>, hd: HeaderMap) -> R<Response> {
    let p = blk(move || a.path(&q.path, true)).await?;
    let mut f = tokio::fs::File::open(&p).await?;
    let md = f.metadata().await?;
    if !md.is_file() { return Err(anyhow::anyhow!("Bu bir dosya değil").into()); }
    let len = md.len();
    let (ty, safe) = mime(&p);
    let mut r = Response::builder().header(h::CONTENT_TYPE, ty).header(h::ACCEPT_RANGES, "bytes")
        .header(h::CONTENT_DISPOSITION, disposition(&p.file_name().unwrap_or_default().to_string_lossy(), q.dl == 1 || !safe));
    // Kullanici dosyasi bizim kokenimizde betik calistiramasin (PDF goruntuleyici sandbox'ta acilmaz).
    if ty != "application/pdf" { r = r.header(h::CONTENT_SECURITY_POLICY, "sandbox; default-src 'none'; style-src 'unsafe-inline'; img-src data:; media-src 'self'"); }
    let range = hd.get(h::RANGE).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("bytes=")).filter(|v| !v.contains(',')).and_then(|v| v.split_once('-'));
    let (start, end) = match range {
        None => (0, len),
        Some(("", n)) => (len.saturating_sub(n.parse().unwrap_or(0)), len),
        Some((s, e)) => (s.parse().unwrap_or(u64::MAX), e.parse::<u64>().map_or(len, |e| e.saturating_add(1).min(len))),
    };
    if range.is_some() {
        if start >= end { return Ok(Response::builder().status(416).header(h::CONTENT_RANGE, format!("bytes */{len}")).body(Body::empty())?); }
        r = r.status(206).header(h::CONTENT_RANGE, format!("bytes {start}-{}/{len}", end - 1));
        f.seek(std::io::SeekFrom::Start(start)).await?;
    }
    let s = tokio_util::io::ReaderStream::with_capacity(f.take(end - start), 256 << 10);
    Ok(r.header(h::CONTENT_LENGTH, end - start).body(Body::from_stream(s))?)
}

#[derive(Deserialize)] struct ThumbQ { path: String, #[serde(default)] s: u32 }
async fn thumb(State(st): S, Extension(a): A, Query(q): Query<ThumbQ>) -> R<Response> {
    let _g = st.app.thumbs.acquire().await?;
    let app = st.app.clone();
    let (d, ty) = blk(move || crate::thumbs::thumb(&app.data.join("thumbs"), &a.path(&q.path, true)?, match q.s { 0..=400 => 320, 401..=800 => 800, _ => 1600 })).await?;
    Ok(([(h::CONTENT_TYPE, ty), (h::CACHE_CONTROL, "private, max-age=31536000, immutable")], d).into_response())
}

async fn peek(Extension(a): A, Query(q): Query<P>) -> R { blk(move || Ok(Json(crate::thumbs::peek(&a.path(&q.path, true)?)?))).await }

#[derive(Deserialize)] struct SearchQ { q: String, #[serde(default)] tz: i64, #[serde(default)] hidden: u8 }
async fn search(State(st): S, Query(q): Query<SearchQ>) -> R {
    blk(move || {
        let t = Instant::now();
        let mut qr = crate::search::Query::parse(&q.q, now(), q.tz.clamp(-86400, 86400));
        qr.hidden = q.hidden == 1;
        let s = st.app.index.store.read();
        let (hits, total) = qr.search(&s, 500);
        Ok(Json(json!({"hits": hits, "total": total, "us": t.elapsed().as_micros() as u64, "indexed": s.live(), "scanning": st.app.index.scanning.load(Relaxed)})))
    }).await
}

async fn info(State(st): S, Extension(a): A, Query(q): Query<P>) -> R {
    blk(move || {
        let p = a.path(&q.path, false).or_else(|_| a.path(&q.path, true))?;
        let m = fs::symlink_metadata(&p)?;
        let t = |x: std::io::Result<std::time::SystemTime>| x.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs());
        let mut v = json!({"path": q.path, "size": m.len(), "dir": m.is_dir(), "link": fs::read_link(&p).ok().map(|l| l.to_string_lossy().into_owned()), "mtime": secs(&m), "ctime": t(m.created()), "readonly": m.permissions().readonly()});
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; v["mode"] = json!(format!("{:o}", m.permissions().mode() & 0o7777)); }
        if m.is_dir() && !a.guest { let (s, c) = tools::with_store(&st.app, &p, |s, i| { let t = s.totals(); (t.size[i as usize], t.count[i as usize]) })?; v["size"] = json!(s); v["count"] = json!(c); }
        if let Ok((w, h)) = image::image_dimensions(&p) { v["dim"] = json!([w, h]); }
        Ok(Json(v))
    }).await
}

async fn text_get(Extension(a): A, Query(q): Query<P>) -> R {
    blk(move || {
        let p = a.path(&q.path, true)?;
        let m = fs::metadata(&p)?;
        if m.len() > 5 << 20 { bail!("Dosya düzenleyici için çok büyük (en çok 5 MB)"); }
        let d = fs::read(&p)?;
        if d.contains(&0) { bail!("Bu bir metin dosyası değil"); }
        let (t, edit) = match String::from_utf8(d) { Ok(s) => (s, true), Err(e) => (String::from_utf8_lossy(e.as_bytes()).into_owned(), false) };
        Ok(Json(json!({"text": t, "mtime": secs(&m), "size": m.len(), "editable": edit && !m.permissions().readonly()})))
    }).await
}
#[derive(Deserialize)] struct TextB { path: String, text: String, mtime: i64, size: u64 }
async fn text_put(Extension(a): A, Json(b): Json<TextB>) -> R {
    blk(move || {
        // Baglantiysa gosterdigi dosyaya yazilir, baglanti korunur.
        let p = fs::canonicalize(a.path(&b.path, true)?)?;
        let m = fs::metadata(&p)?;
        if secs(&m) != b.mtime || m.len() != b.size { bail!("Dosya siz açtıktan sonra değişmiş. Yeniden açıp düzenleyin."); }
        let t = p.with_file_name(format!(".compass-{}.part", rand_hex(8)));
        let r = (|| -> Result<()> { let mut f = fs::File::create(&t)?; f.write_all(b.text.as_bytes())?; f.sync_all()?; drop(f); fs::set_permissions(&t, m.permissions())?; Ok(fs::rename(&t, &p)?) })();
        if r.is_err() { let _ = fs::remove_file(&t); }
        r?;
        let m = fs::metadata(&p)?;
        Ok(Json(json!({"mtime": secs(&m), "size": m.len()})))
    }).await
}

#[derive(Deserialize)] struct New { dir: String, name: String, #[serde(default)] file: bool }
async fn mkdir(State(st): S, Extension(a): A, Json(b): Json<New>) -> R {
    blk(move || {
        valid_name(&b.name)?;
        let p = a.path(&b.dir, true)?.join(&b.name);
        if b.file { fs::OpenOptions::new().write(true).create_new(true).open(&p)?; } else { fs::create_dir(&p)?; }
        if !a.guest { push_undo(&st.app, Undo::Create(p.clone())); }
        Ok(Json(json!({"path": p.to_string_lossy()})))
    }).await
}

fn push_undo(app: &App, u: Undo) { let mut l = app.undo.lock(); l.push(u); if l.len() > 50 { l.remove(0); } }

#[derive(Deserialize)] struct Ren { pairs: Vec<(String, String)> }
async fn rename(State(st): S, Extension(a): A, Json(b): Json<Ren>) -> R {
    blk(move || {
        let v: Vec<(PathBuf, PathBuf)> = b.pairs.iter().map(|(p, n)| { valid_name(n)?; let p = a.path(p, false)?; let q = p.with_file_name(n); Ok((p, q)) }).collect::<Result<Vec<_>>>()?.into_iter().filter(|(a, b)| a != b).collect();
        fsops::rename_all(&v)?;
        if !v.is_empty() { push_undo(&st.app, Undo::Rename(v)); }
        Ok(())
    }).await?;
    ok()
}

#[derive(Deserialize)] struct Tr { items: Vec<String>, dest: String, #[serde(default)] mv: bool, #[serde(default)] policy: Policy, #[serde(default)] verify: bool }
async fn conflicts(Extension(a): A, Json(b): Json<Tr>) -> R {
    blk(move || {
        let d = a.path(&b.dest, true)?;
        let v: Vec<String> = paths(&a, &b.items, false)?.iter().filter(|p| p.parent() != Some(&d)).filter_map(|p| p.file_name()).filter(|n| exists(&d.join(n))).map(|n| n.to_string_lossy().into_owned()).collect();
        Ok(Json(json!({"names": v})))
    }).await
}
async fn transfer(State(st): S, Extension(a): A, Json(b): Json<Tr>) -> R {
    let (items, d) = blk(move || Ok((paths(&a, &b.items, false)?, a.path(&b.dest, true)?))).await?;
    let app = st.app.clone();
    let t = format!("{} öğe {}", items.len(), if b.mv { "taşınıyor" } else { "kopyalanıyor" });
    started(st.app.jobs.spawn(if b.mv { "move" } else { "copy" }, t, move |j| {
        let r = fsops::transfer(&items, &d, b.mv, b.policy, b.verify, j)?;
        if b.mv && !r.is_empty() { push_undo(&app, Undo::Rename(r)); }
        Ok(json!({"dest": d.to_string_lossy()}))
    }))
}
#[derive(Deserialize)] struct Del { items: Vec<String>, #[serde(default)] permanent: bool }
async fn delete(State(st): S, Extension(a): A, Json(b): Json<Del>) -> R {
    let items = blk(move || paths(&a, &b.items, false)).await?;
    let app = st.app.clone();
    if b.permanent { return started(st.app.jobs.spawn("delete", format!("{} öğe siliniyor", items.len()), move |j| { fsops::delete(&items, j)?; Ok(Value::Null) })); }
    started(st.app.jobs.spawn("trash", format!("{} öğe çöpe taşınıyor", items.len()), move |j| {
        let v = app.trash().put(&items, j)?;
        if !v.is_empty() { push_undo(&app, Undo::Trash(v)); }
        Ok(Value::Null)
    }))
}
async fn undo(State(st): S) -> R {
    blk(move || {
        let Some(u) = st.app.undo.lock().pop() else { bail!("Geri alınacak işlem yok") };
        let m = match u {
            Undo::Rename(v) => {
                for (from, to) in v.iter().rev() {
                    if exists(from) { bail!("Geri alınamadı, eski yerde aynı adda öğe var: {}", from.display()); }
                    if fs::rename(to, from).is_err() {
                        let (to, dir, from) = (to.clone(), from.parent().context("yol")?.to_path_buf(), from.clone());
                        st.app.jobs.spawn("move", "Taşıma geri alınıyor", move |j| { let r = fsops::transfer(&[to], &dir, true, Policy::Keep, false, j)?; if let Some((_, d)) = r.first() { if *d != from { fs::rename(d, &from)?; } } Ok(Value::Null) });
                    }
                }
                "Taşıma/adlandırma geri alındı"
            }
            Undo::Trash(v) => {
                let t = st.app.trash();
                let mut l = t.list()?;
                l.sort_by_key(|x| std::cmp::Reverse(x.at)); // ayni yoldan birden cok varsa en yenisi
                let ids: Vec<String> = v.iter().filter_map(|p| l.iter().find(|x| Path::new(&x.from) == p).map(|x| x.id.clone())).collect();
                if ids.is_empty() { bail!("Öğeler çöp kutusunda bulunamadı"); }
                t.restore(&ids)?;
                "Çöpten geri yüklendi"
            }
            Undo::Create(p) => { st.app.trash().put(&[p], &Job::detached())?; "Oluşturma geri alındı" }
        };
        Ok(Json(json!({"msg": m})))
    }).await
}

async fn trash_list(State(st): S) -> R { blk(move || { let mut v = st.app.trash().list()?; v.sort_by_key(|x| std::cmp::Reverse(x.at)); Ok(Json(json!(v))) }).await }
#[derive(Deserialize)] struct Ids { ids: Vec<String> }
async fn trash_restore(State(st): S, Json(b): Json<Ids>) -> R { blk(move || st.app.trash().restore(&b.ids)).await?; ok() }
async fn trash_purge(State(st): S, Json(b): Json<Ids>) -> R { blk(move || st.app.trash().purge(&b.ids)).await?; ok() }

#[derive(Deserialize)] struct JobQ { id: u64, #[serde(default)] act: String }
async fn job_get(State(st): S, Query(q): Query<JobQ>) -> R { Ok(Json(st.app.jobs.get(q.id).context("İş bulunamadı")?.json(true))) }
async fn job_act(State(st): S, Json(b): Json<JobQ>) -> R {
    if b.act == "clear" { st.app.jobs.clear(); return ok(); }
    let j = st.app.jobs.get(b.id).context("İş bulunamadı")?;
    match b.act.as_str() { "cancel" => j.cancel.store(true, Relaxed), "pause" => j.pause.store(true, Relaxed), "resume" => j.pause.store(false, Relaxed), _ => return Err(anyhow::anyhow!("Bilinmeyen işlem").into()) }
    ok()
}

#[derive(Deserialize)] struct Ev { #[serde(default)] watch: String }
async fn events(State(st): S, Extension(a): A, Query(q): Query<Ev>) -> impl IntoResponse {
    use notify::Watcher;
    let dirs: Vec<String> = serde_json::from_str(&q.watch).unwrap_or_default();
    let flags: Vec<(String, Arc<AtomicBool>, Option<notify::RecommendedWatcher>)> = blk(move || Ok(dirs.into_iter().take(4).filter_map(|d| {
        let p = a.path(&d, true).ok()?;
        let f = Arc::new(AtomicBool::new(false));
        let g = f.clone();
        let mut w = notify::recommended_watcher(move |e: notify::Result<notify::Event>| if e.is_ok_and(|e| !e.kind.is_access()) { g.store(true, Relaxed) }).ok()?;
        w.watch(&p, notify::RecursiveMode::NonRecursive).ok()?;
        Some((d, f, Some(w)))
    }).collect())).await.unwrap_or_default();
    let tick = tokio::time::interval(Duration::from_millis(250));
    let s = futures_util::stream::unfold((st, flags, tick, String::new()), |(st, flags, mut tick, mut last)| async move {
        loop {
            tick.tick().await;
            let ch: Vec<&String> = flags.iter().filter(|f| f.1.swap(false, Relaxed)).map(|f| &f.0).collect();
            let ix = &st.app.index;
            let state = json!({"jobs": st.app.jobs.json(), "index": {"n": ix.store.try_read().map(|s| s.live()), "scanning": ix.scanning.load(Relaxed), "ms": ix.last_ms.load(Relaxed)}, "undo": st.app.undo.lock().len()}).to_string();
            if !ch.is_empty() { let d = json!(ch).to_string(); return Some((Ok::<_, std::convert::Infallible>(Event::default().event("change").data(d)), (st, flags, tick, last))); }
            if state != last { last = state.clone(); return Some((Ok(Event::default().event("state").data(state)), (st, flags, tick, last))); }
        }
    });
    Sse::new(s).keep_alive(KeepAlive::default())
}

#[derive(Deserialize)] struct Up { dir: String, name: String, size: u64, #[serde(default)] offset: u64, id: String, #[serde(default)] mtime: i64 }
fn up_paths(a: &Access, q: &Up) -> Result<(PathBuf, PathBuf)> {
    if q.id.len() != 32 || !q.id.bytes().all(|c| c.is_ascii_hexdigit()) { bail!("Geçersiz kimlik"); }
    let dir = a.path(&q.dir, true)?;
    let mut t = dir.clone();
    for c in q.name.split('/') { valid_name(c)?; if c.starts_with(".compass-") { bail!("Ayrılmış ad"); } t.push(c); }
    a.path(&t.to_string_lossy(), true)?; // aradaki sembolik bag disari cikarmasin
    Ok((dir.join(format!(".compass-{}.part", q.id)), t))
}
async fn upload_get(Extension(a): A, Query(q): Query<Up>) -> R {
    blk(move || { let (p, _) = up_paths(&a, &q)?; Ok(Json(json!({"offset": fs::metadata(p).map_or(0, |m| m.len())}))) }).await
}
async fn upload(Extension(a): A, Query(q): Query<Up>, body: Body) -> R {
    let q = Arc::new(q);
    let q2 = q.clone();
    let (part, target) = blk(move || {
        let r = up_paths(&a, &q2)?;
        if q2.offset == 0 { if let Some(f) = fsops::free_space(&fs::canonicalize(&q2.dir)?) { if q2.size > f { bail!("Hedefte yeterli yer yok"); } } }
        Ok(r)
    }).await?;
    let mut o = tokio::fs::OpenOptions::new();
    o.write(true).create(true);
    if q.offset == 0 { o.truncate(true); }
    let mut f = o.open(&part).await?;
    let have = f.metadata().await?.len();
    if have != q.offset { return Err(Fail(StatusCode::CONFLICT, format!("Konum uyuşmuyor ({have})"))); }
    f.seek(std::io::SeekFrom::End(0)).await?;
    let mut n = q.offset;
    let mut s = body.into_data_stream();
    while let Some(c) = s.next().await {
        let c = c?;
        n += c.len() as u64;
        if n > q.size { drop(f); let _ = tokio::fs::remove_file(&part).await; return Err(anyhow::anyhow!("Bildirilenden fazla veri").into()); }
        f.write_all(&c).await?;
    }
    f.flush().await?;
    drop(f);
    if n < q.size { return Ok(Json(json!({"offset": n}))); }
    blk(move || {
        if let Some(p) = target.parent() { fs::create_dir_all(p)?; }
        let t = fsops::reserve(target, true)?;
        if q.mtime > 0 { let _ = filetime::set_file_mtime(&part, filetime::FileTime::from_unix_time(q.mtime, 0)); }
        if let Err(e) = fs::rename(&part, &t) { let _ = fs::remove_file(&t); return Err(e.into()); }
        Ok(Json(json!({"offset": n, "path": t.to_string_lossy()})))
    }).await
}

#[derive(Deserialize)] struct Items { items: Vec<String> }
async fn zip_ticket(State(st): S, Extension(a): A, Json(b): Json<Items>) -> R {
    let v = blk(move || paths(&a, &b.items, true)).await?;
    let t = rand_hex(16);
    let mut m = st.tickets.lock();
    m.retain(|_, x| x.1.elapsed() < Duration::from_secs(60));
    m.insert(t.clone(), (v, Instant::now()));
    Ok(Json(json!({"t": t})))
}
struct Chan(tokio::sync::mpsc::Sender<std::io::Result<bytes::Bytes>>);
impl Write for Chan {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.blocking_send(Ok(bytes::Bytes::copy_from_slice(b))).map_err(|_| std::io::ErrorKind::BrokenPipe)?; Ok(b.len()) }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}
#[derive(Deserialize)] struct Tk { t: String }
async fn zip(State(st): S, Query(q): Query<Tk>) -> R<Response> {
    let (v, _) = st.tickets.lock().remove(&q.t).context("Bağlantının süresi doldu")?;
    let n = if v.len() == 1 { v[0].file_name().unwrap_or_default().to_string_lossy().into_owned() } else { "Compass".into() };
    let (tx, rx) = tokio::sync::mpsc::channel(16);
    std::thread::spawn(move || {
        let e = tx.clone();
        // Hata olursa akis hatayla kesilir; yarim zip saglam sanilmaz.
        if let Err(x) = tools::write_zip(&v, std::io::BufWriter::with_capacity(128 << 10, Chan(tx)), &Job::detached()) { let _ = e.blocking_send(Err(std::io::Error::other(x.to_string()))); }
    });
    let s = futures_util::stream::unfold(rx, |mut r| async { r.recv().await.map(|x| (x, r)) });
    Ok(([(h::CONTENT_TYPE, HeaderValue::from_static("application/zip")), (h::CONTENT_DISPOSITION, disposition(&format!("{n}.zip"), true))], Body::from_stream(s)).into_response())
}
#[derive(Deserialize)] struct Arc_ { items: Vec<String>, dest: String, name: String }
async fn archive(State(st): S, Extension(a): A, Json(b): Json<Arc_>) -> R {
    let (v, d) = blk(move || { valid_name(&b.name)?; Ok((paths(&a, &b.items, true)?, a.path(&b.dest, true)?.join(&b.name))) }).await?;
    started(st.app.jobs.spawn("zip", format!("Sıkıştırılıyor: {}", d.file_name().unwrap_or_default().to_string_lossy()), move |j| Ok(json!({"path": tools::zip_to(&v, &d, j)?.to_string_lossy()}))))
}
#[derive(Deserialize)] struct Ex { path: String, dest: String }
async fn extract(State(st): S, Extension(a): A, Json(b): Json<Ex>) -> R {
    let (p, d) = blk(move || Ok((a.path(&b.path, true)?, a.path(&b.dest, true)?))).await?;
    started(st.app.jobs.spawn("unzip", format!("Açılıyor: {}", p.file_name().unwrap_or_default().to_string_lossy()), move |j| Ok(json!({"path": tools::extract(&p, &d, j)?.to_string_lossy()}))))
}

async fn usage(State(st): S, Extension(a): A, Query(q): Query<P>) -> R { blk(move || Ok(Json(tools::usage(&st.app, &a.path(&q.path, true)?, 3)?))).await }
#[derive(Deserialize)] struct Dq { path: String, #[serde(default)] min: u64 }
async fn dups(State(st): S, Extension(a): A, Json(b): Json<Dq>) -> R {
    let p = blk(move || a.path(&b.path, true)).await?;
    let app = st.app.clone();
    started(st.app.jobs.spawn("dups", "Kopyalar aranıyor", move |j| tools::duplicates(&app, &p, b.min, j)))
}
#[derive(Deserialize)] struct Sy { a: String, b: String, #[serde(default)] remove: bool, #[serde(default)] dry: bool }
async fn sync(State(st): S, Extension(ac): A, Json(b): Json<Sy>) -> R {
    let (x, y) = blk(move || Ok((ac.path(&b.a, true)?, ac.path(&b.b, true)?))).await?;
    if b.dry {
        return started(st.app.jobs.spawn("sync-plan", "Klasörler karşılaştırılıyor", move |j| {
            let d = tools::diff(&x, &y, j)?;
            let f = |v: &[(String, u64)]| json!({"n": v.len(), "bytes": v.iter().map(|x| x.1).sum::<u64>(), "list": v.iter().take(300).collect::<Vec<_>>()});
            Ok(json!({"new": f(&d.new), "changed": f(&d.changed), "extra": f(&d.extra), "same": d.same}))
        }));
    }
    let app = st.app.clone();
    started(st.app.jobs.spawn("sync", "Klasörler eşitleniyor", move |j| tools::sync(&x, &y, b.remove, &app.trash(), j)))
}
async fn hash(State(st): S, Extension(a): A, Json(b): Json<P>) -> R {
    let p = blk(move || a.path(&b.path, true)).await?;
    started(st.app.jobs.spawn("hash", format!("Sağlama: {}", p.file_name().unwrap_or_default().to_string_lossy()), move |j| tools::hashes(&p, j)))
}

#[derive(Deserialize)] struct Cf { favorites: Option<Vec<String>>, #[serde(rename = "indexRoots")] index_roots: Option<Vec<String>>, excludes: Option<Vec<String>>, device: Option<String>, password: Option<String>, old: Option<String> }
async fn config(State(st): S, Extension(a): A, Json(b): Json<Cf>) -> R {
    blk(move || {
        for p in b.favorites.iter().chain(&b.index_roots).flatten() { a.path(p, true)?; }
        if let Some(p) = &b.password {
            if !st.app.cfg.read().password.is_empty() && !st.app.check_password(b.old.as_deref().unwrap_or("")) { bail!("Şu anki parola hatalı"); }
            st.app.set_password(p)?;
        }
        let re = b.index_roots.is_some() || b.excludes.is_some();
        st.app.save_cfg(|c| {
            if let Some(v) = b.favorites { c.favorites = v; }
            if let Some(v) = b.index_roots { c.index_roots = v; }
            if let Some(v) = b.excludes { c.excludes = v; }
            if let Some(v) = b.device { c.device = v.chars().take(40).collect(); }
        })?;
        if re { reindex_now(&st.app); }
        Ok(())
    }).await?;
    ok()
}
fn reindex_now(app: &Arc<App>) {
    app.index.configure(app.index_roots(), &app.cfg.read().excludes);
    let ix = app.index.clone();
    std::thread::spawn(move || ix.rebuild());
}
async fn reindex(State(st): S) -> R { reindex_now(&st.app); ok() }

async fn backups(State(st): S) -> Json<Value> { Json(json!(st.app.cfg.read().backups)) }
async fn backup_save(State(st): S, Extension(a): A, Json(mut b): Json<Profile>) -> R {
    blk(move || {
        if b.name.trim().is_empty() || b.sources.is_empty() { bail!("Ad ve en az bir kaynak gerekli"); }
        for s in &b.sources { if !a.path(s, true)?.exists() { bail!("Kaynak bulunamadı: {s}"); } }
        let d = a.path(&b.dest, true)?;
        for s in &b.sources { if Path::new(s).starts_with(&d) { bail!("Hedef, kaynağın kendisi ya da üst klasörü olamaz"); } }
        if !d.parent().is_some_and(|p| p.is_dir()) { bail!("Hedef klasörün üst klasörü yok"); }
        if d.is_dir() && !d.join("compass-repo.json").exists() && fs::read_dir(&d)?.next().is_some() { bail!("Hedef klasör dolu. Boş ya da yeni bir klasör seçin."); }
        st.app.save_cfg(|c| {
            if let Some(o) = c.backups.iter_mut().find(|x| !b.id.is_empty() && x.id == b.id) { b.last = o.last; *o = b.clone(); }
            else { b.id = rand_hex(6); b.last = 0; c.backups.push(b.clone()); }
        })?;
        Ok(Json(json!({"id": b.id})))
    }).await
}
#[derive(Deserialize, Default)] #[serde(default)] struct Bk { id: String, snap: String, prefix: String, to: String, policy: Policy }
fn profile(st: &St, id: &str) -> Result<Profile> { st.app.cfg.read().backups.iter().find(|b| b.id == id).cloned().context("Yedek görevi bulunamadı") }
async fn backup_delete(State(st): S, Json(b): Json<Bk>) -> R { st.app.save_cfg(|c| c.backups.retain(|x| x.id != b.id))?; ok() }
async fn backup_run(State(st): S, Json(b): Json<Bk>) -> R { let p = profile(&st, &b.id)?; started(st.app.run_backup(p)) }
async fn backup_verify(State(st): S, Json(b): Json<Bk>) -> R {
    let p = profile(&st, &b.id)?;
    started(st.app.jobs.spawn("verify", format!("Doğrulanıyor: {}", p.name), move |j| Ok(json!({"chunks": Repo::open(Path::new(&p.dest), false)?.verify(j)?}))))
}
async fn backup_snaps(State(st): S, Query(b): Query<Bk>) -> R { blk(move || { let p = profile(&st, &b.id)?; Ok(Json(json!(backup::snapshots(Path::new(&p.dest))?))) }).await }
async fn backup_browse(State(st): S, Query(b): Query<Bk>) -> R {
    blk(move || {
        let p = profile(&st, &b.id)?;
        let s = backup::load_snap(Path::new(&p.dest), &b.snap)?;
        let v: Vec<Value> = s.entries.iter().filter(|e| if b.prefix.is_empty() { !e.p.contains('/') } else { e.p.strip_prefix(&b.prefix).and_then(|r| r.strip_prefix('/')).is_some_and(|r| !r.contains('/')) })
            .map(|e| { let n = if b.prefix.is_empty() { s.meta.sources.get(e.p.parse::<usize>().unwrap_or(0)).cloned().unwrap_or_default() } else { e.p.rsplit('/').next().unwrap_or("").into() }; json!({"p": e.p, "n": n, "d": e.t == 'd', "s": e.s, "m": e.m}) }).collect();
        Ok(Json(json!(v)))
    }).await
}
async fn backup_restore(State(st): S, Extension(a): A, Json(b): Json<Bk>) -> R {
    let p = profile(&st, &b.id)?;
    let to = blk({ let t = b.to.clone(); move || { let d = a.path(&t, true)?; if !d.is_dir() { bail!("Hedef klasör yok"); } Ok(d) } }).await?;
    started(st.app.jobs.spawn("restore", format!("Geri yükleniyor: {}", p.name), move |j| { let n = Repo::open(Path::new(&p.dest), false)?.restore(&b.snap, &b.prefix, &to, b.policy, j)?; Ok(json!({"n": n, "dest": to.to_string_lossy()})) }))
}

#[derive(Deserialize)] struct Op { path: String, #[serde(default)] reveal: bool }
async fn open_native(State(st): S, Extension(a): A, Json(b): Json<Op>) -> R {
    if st.app.mode != Mode::Desktop { return Err(anyhow::anyhow!("Yalnızca masaüstünde kullanılabilir").into()); }
    blk(move || {
        let p = a.path(&b.path, true)?;
        fs::metadata(&p)?;
        let p = if b.reveal { p.parent().map(Path::to_path_buf).unwrap_or(p) } else { p };
        Ok(open::that_detached(p)?)
    }).await?;
    ok()
}

// ---- Yerel ag paylasimi ----
fn share_json(app: &App) -> Value {
    let s = app.share.lock();
    let Some(s) = s.as_ref() else { return json!({"on": false}) };
    let ip = peers::lan_ip().map_or("127.0.0.1".into(), |i| i.to_string());
    let url = format!("http://{ip}:{}/?k={}", s.port, s.token);
    let qr = qrcode::QrCode::new(&url).map(|q| q.render::<qrcode::render::svg::Color>().min_dimensions(220, 220).quiet_zone(true).build()).unwrap_or_default();
    json!({"on": true, "dir": s.dir.to_string_lossy(), "pin": s.pin, "addr": format!("{ip}:{}", s.port), "url": url, "qr": qr})
}
async fn share_get(State(st): S) -> R { blk(move || Ok(Json(share_json(&st.app)))).await }
#[derive(Deserialize)] struct Sh { dir: Option<String> }
async fn share_set(State(st): S, Extension(a): A, Json(b): Json<Sh>) -> R {
    if let Some(s) = st.app.share.lock().take() { let _ = s.stop.send(true); }
    st.app.drop_guests();
    if let Some(d) = b.dir {
        let dir = blk(move || { let d = a.path(&d, true)?; if !d.is_dir() { bail!("Klasör bulunamadı"); } Ok(d) }).await?;
        let bind: IpAddr = std::env::var("COMPASS_SHARE_BIND").ok().and_then(|s| s.parse().ok()).unwrap_or(IpAddr::from([0, 0, 0, 0]));
        let mut l = None;
        for p in 7870..7890 { if let Ok(x) = tokio::net::TcpListener::bind((bind, p)).await { l = Some(x); break; } }
        let l = l.context("Paylaşım için boş port bulunamadı")?;
        let port = l.local_addr()?.port();
        let mut r = [0u8; 4];
        getrandom::fill(&mut r).map_err(|e| anyhow::anyhow!("{e}"))?;
        let (pin, token) = (format!("{:08}", u32::from_le_bytes(r) % 100_000_000), rand_hex(16));
        let (tx, mut rx) = tokio::sync::watch::channel(false);
        peers::respond(bind, port, peers::device_name(&st.app), rx.clone());
        let r = router(st.app.clone(), port, Some(token.clone()), true);
        *st.app.share.lock() = Some(Share { dir, pin, token, port, stop: tx });
        tokio::spawn(async move {
            tokio::select! { _ = axum::serve(l, r.into_make_service_with_connect_info::<SocketAddr>()) => {}, _ = rx.changed() => {} }
        });
    }
    share_get(State(st)).await
}
fn ftp_json(app: &App) -> Value {
    let g = app.ftp.lock();
    let Some(s) = g.as_ref() else { return json!({"on": false}) };
    let ip = peers::lan_ip().map_or("127.0.0.1".into(), |i| i.to_string());
    let url = format!("ftp://{ip}:{}", s.port);
    let qr = qrcode::QrCode::new(&url).map(|q| q.render::<qrcode::render::svg::Color>().min_dimensions(220, 220).quiet_zone(true).build()).unwrap_or_default();
    json!({"on": true, "url": url, "ip": ip, "port": s.port, "dir": crate::app::clean(&s.conf.dir).to_string_lossy(), "user": s.conf.user, "pass": s.conf.pass, "write": s.conf.write, "anon": s.conf.anon, "clients": s.clients.load(Relaxed), "qr": qr})
}
#[derive(Deserialize)] struct DefB { on: bool }
#[cfg(windows)] async fn def_set(State(st): S, Json(b): Json<DefB>) -> R {
    if st.app.mode != Mode::Desktop { return Err(anyhow::anyhow!("Yalnızca masaüstünde kullanılabilir").into()); }
    blk(move || crate::shell::set_default(b.on)).await?;
    ok()
}
#[cfg(not(windows))] async fn def_set(Json(b): Json<DefB>) -> R { let _ = b.on; Err(anyhow::anyhow!("Yalnızca Windows’ta kullanılabilir").into()) }
#[cfg(windows)] fn is_default() -> bool { crate::shell::is_default() }
#[cfg(not(windows))] fn is_default() -> bool { false }
async fn ftp_get(State(st): S) -> R { blk(move || Ok(Json(ftp_json(&st.app)))).await }
#[derive(Deserialize)] #[serde(default)] #[derive(Default)] struct FtpB { dir: Option<String>, user: String, pass: String, port: u16, write: bool, anon: bool }
async fn ftp_set(State(st): S, Extension(a): A, Json(b): Json<FtpB>) -> R {
    st.app.ftp.lock().take(); // birakilinca sunucu ve acik baglantilar kapanir
    if let Some(d) = b.dir {
        let dir = blk(move || { let d = a.path(&d, true)?; if !d.is_dir() { bail!("Klasör bulunamadı"); } Ok(d) }).await?;
        let user = if b.user.trim().is_empty() { "compass".into() } else { b.user.trim().to_string() };
        if user.contains(['\r', '\n']) || b.pass.contains(['\r', '\n']) || (!b.anon && b.pass.chars().count() < 6) { return Err(anyhow::anyhow!("Parola en az 6 karakter olmalı").into()); }
        let bind: IpAddr = std::env::var("COMPASS_SHARE_BIND").ok().and_then(|s| s.parse().ok()).unwrap_or(IpAddr::from([0, 0, 0, 0]));
        // Kapatilan sunucunun kapisi hemen bosalmayabilir.
        let conf = crate::ftp::Conf { dir, user, pass: if b.anon { String::new() } else { b.pass }, write: b.write && !b.anon, anon: b.anon };
        let port = if b.port == 0 { 2121 } else { b.port };
        let mut r = crate::ftp::start(st.app.clone(), conf.clone(), bind, port).await;
        for _ in 0..10 { if r.is_ok() { break; } tokio::time::sleep(std::time::Duration::from_millis(60)).await; r = crate::ftp::start(st.app.clone(), conf.clone(), bind, port).await; }
        *st.app.ftp.lock() = Some(r?);
    }
    ftp_get(State(st)).await
}
async fn peers_list() -> R { blk(|| Ok(Json(json!(peers::discover())))).await }
#[derive(Deserialize)] struct Send_ { addr: String, pin: String, items: Vec<String> }
async fn send(State(st): S, Extension(a): A, Json(b): Json<Send_>) -> R {
    let v = blk(move || paths(&a, &b.items, true)).await?;
    let rt = tokio::runtime::Handle::current();
    started(st.app.jobs.spawn("send", format!("{} öğe gönderiliyor: {}", v.len(), b.addr), move |j| peers::send(rt, b.addr, b.pin, v, j)))
}
async fn unique_name(Extension(a): A, Query(q): Query<P>) -> R { blk(move || Ok(Json(json!({"path": unique(&a.path(&q.path, false)?).to_string_lossy()})))).await }

pub fn router(app: Arc<App>, port: u16, token: Option<String>, share: bool) -> Router {
    let st = St { app, cookie: format!("compass_{port}").into(), token: token.map(Into::into), share, tickets: Default::default() };
    // Yalnizca JSON sikistirilir; dosya akislari Range ve hiz icin dokunulmaz.
    let gz = Router::new()
        .route("/api/list", get(list)).route("/api/search", get(search)).route("/api/usage", get(usage))
        .route("/api/text", get(text_get).put(text_put)).fallback(asset);
    let gz = if share || st.app.mode == Mode::Server { gz.layer(tower_http::compression::CompressionLayer::new()) } else { gz };
    gz.route("/api/hello", get(hello)).route("/api/login", post(login).layer(DefaultBodyLimit::max(4096))).route("/api/logout", post(logout)).route("/api/me", get(me))
        .route("/api/file", get(file)).route("/api/thumb", get(thumb)).route("/api/info", get(info)).route("/api/peek", get(peek)).route("/api/unique", get(unique_name))
        .route("/api/mkdir", post(mkdir)).route("/api/rename", post(rename)).route("/api/conflicts", post(conflicts)).route("/api/transfer", post(transfer)).route("/api/delete", post(delete)).route("/api/undo", post(undo))
        .route("/api/trash", get(trash_list)).route("/api/trash/restore", post(trash_restore)).route("/api/trash/purge", post(trash_purge))
        .route("/api/job", get(job_get).post(job_act)).route("/api/events", get(events))
        .route("/api/upload", get(upload_get).post(upload)).route("/api/zip-ticket", post(zip_ticket)).route("/api/zip", get(zip)).route("/api/archive", post(archive)).route("/api/extract", post(extract))
        .route("/api/dups", post(dups)).route("/api/sync", post(sync)).route("/api/hash", post(hash)).route("/api/config", post(config)).route("/api/reindex", post(reindex))
        .route("/api/backups", get(backups).post(backup_save)).route("/api/backups/delete", post(backup_delete)).route("/api/backups/run", post(backup_run)).route("/api/backups/verify", post(backup_verify))
        .route("/api/backups/snaps", get(backup_snaps)).route("/api/backups/browse", get(backup_browse)).route("/api/backups/restore", post(backup_restore))
        .route("/api/open", post(open_native)).route("/api/share", get(share_get).post(share_set)).route("/api/default", post(def_set)).route("/api/ftp", get(ftp_get).post(ftp_set)).route("/api/peers", get(peers_list)).route("/api/send", post(send))
        .layer(DefaultBodyLimit::max(64 << 20))
        .layer(from_fn_with_state(st.clone(), guard)).with_state(st)
}
