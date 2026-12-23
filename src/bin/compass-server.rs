//! Sunucu: tarayicidan erisim. Android uygulamasi da bu ikiliyi `android` komutuyla calistirir.
use anyhow::{bail, Context, Result};
use compass::app::{data_dir, App, Mode};
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

const HELP: &str = "Compass sunucusu

  compass-server [serve] [--port 7860] [--bind 0.0.0.0] [--root KLASOR]... [--data KLASOR]
  compass-server password [--data KLASOR]     parolayi standart girdiden degistirir

Ortam: COMPASS_PASSWORD ilk parolayi belirler, COMPASS_DATA veri klasorunu.
Trafik HTTP'dir; internete acarken onune TLS sonlandiran bir ters vekil (Caddy, nginx) koyun.";

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let (mut cmd, mut port, mut bind, mut roots, mut data) = ("serve".to_string(), 7860u16, IpAddr::from([0, 0, 0, 0]), vec![], data_dir());
    while let Some(a) = args.next() {
        let mut v = || args.next().with_context(|| format!("{a} bir deger ister"));
        match a.as_str() {
            "serve" | "password" | "android" => cmd = a,
            "--port" => port = v()?.parse().context("port")?,
            "--bind" => bind = v()?.parse().context("bind")?,
            "--root" => roots.push(PathBuf::from(v()?)),
            "--data" => data = v()?.into(),
            "-h" | "--help" => { println!("{HELP}"); return Ok(()); }
            "-V" | "--version" => { println!("compass {}", env!("CARGO_PKG_VERSION")); return Ok(()); }
            _ => bail!("Bilinmeyen secenek: {a}\n\n{HELP}"),
        }
    }
    let rt = tokio::runtime::Runtime::new()?;
    if cmd == "android" {
        let token = std::env::var("COMPASS_TOKEN").context("COMPASS_TOKEN gerekli")?;
        if token.len() < 32 { bail!("COMPASS_TOKEN cok kisa"); }
        let app = App::new(data, Mode::Android, vec![])?;
        // Ust surec (uygulama) kapaninca stdin kapanir; yetim surec kalmasin.
        std::thread::spawn(|| { let mut s = String::new(); while std::io::stdin().read_line(&mut s).is_ok_and(|n| n > 0) {} std::process::exit(0); });
        return rt.block_on(async {
            let (url, h) = compass::serve_local(app.clone(), 0, token).await?;
            println!("HAZIR {}", url.split('?').next().unwrap());
            app.start();
            h.await?;
            Ok(())
        });
    }
    let app = App::new(data, Mode::Server, roots)?;
    if cmd == "password" {
        let mut p = String::new();
        std::io::stdin().read_line(&mut p)?;
        app.set_password(p.trim_end_matches(['\r', '\n']))?;
        println!("Parola degistirildi. Sunucuyu yeniden baslatin.");
        return Ok(());
    }
    if app.cfg.read().password.is_empty() {
        match std::env::var("COMPASS_PASSWORD") {
            Ok(p) => app.set_password(&p)?,
            Err(_) => { let p = compass::fsops::rand_hex(8); app.set_password(&p)?; println!("Ilk parola (bir kez gosterilir): {p}"); }
        }
    }
    rt.block_on(async {
        let l = tokio::net::TcpListener::bind((bind, port)).await.with_context(|| format!("{bind}:{port} acilamadi"))?;
        println!("Compass calisiyor: http://{}", l.local_addr()?);
        app.start();
        let r = compass::api::router(app.clone(), port, None, false);
        let stop = async {
            #[cfg(unix)] {
                let mut t = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();
                tokio::select! { _ = t.recv() => {}, _ = tokio::signal::ctrl_c() => {} }
            }
            #[cfg(not(unix))] { let _ = tokio::signal::ctrl_c().await; }
        };
        // SSE baglantilari hic kapanmaz; zarif kapanis beklemek yerine keseriz.
        tokio::select! { r = axum::serve(l, r.into_make_service_with_connect_info::<SocketAddr>()) => r?, _ = stop => {} }
        app.index.persist();
        anyhow::Ok(())
    })?;
    rt.shutdown_background();
    Ok(())
}
