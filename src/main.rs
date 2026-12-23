//! Masaustu uygulamasi. Windows/macOS: sistem WebView'i. Linux: varsayilan tarayicida uygulama penceresi.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use compass::app::{data_dir, App, Mode};
use std::time::Instant;

const PORT: u16 = 47_615;

fn main() -> anyhow::Result<()> {
    let t0 = Instant::now();
    let arg = std::env::args_os().nth(1);
    #[cfg(windows)]
    if arg.as_ref().is_some_and(|a| a == "--varsayilan") { return compass::shell::set_default(std::env::args().nth(2).as_deref() != Some("kapat")); }
    let target = arg.and_then(|a| folder(&a.to_string_lossy()));
    let lone = std::env::var_os("COMPASS_HIDDEN").is_some();
    if !lone && hand_over(target.as_deref().unwrap_or("")) { return Ok(()); }
    let app = App::new(data_dir(), Mode::Desktop, vec![])?;
    let rt = tokio::runtime::Runtime::new()?;
    let (url, h) = rt.block_on(compass::serve_local(app.clone(), PORT, compass::fsops::rand_hex(32)))?;
    app.start();
    run(app, rt, url, h, t0, target)
}

/// Komut satirindan gelen yol. Windows `"C:\"` yazimini `C:"` olarak iletir; dosya verilirse klasoru acilir.
fn folder(a: &str) -> Option<String> {
    let mut s = a.trim_end_matches('"').to_string();
    if s.ends_with(':') { s.push('\\'); }
    let p = std::path::absolute(&s).ok()?;
    let p = if p.is_dir() { p } else { p.parent().filter(|_| p.exists())?.to_path_buf() };
    Some(p.components().collect::<std::path::PathBuf>().to_string_lossy().into_owned())
}

/// Acik bir Compass varsa klasoru ona iletir; yeni pencere yerine yeni sekme acilir.
fn hand_over(path: &str) -> bool {
    use std::io::{Read, Write};
    let go = || -> Option<()> {
        let s = std::fs::read_to_string(data_dir().join("acik")).ok()?;
        let (port, key) = s.split_once(' ')?;
        let t = Some(std::time::Duration::from_millis(1500));
        let mut c = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port.parse().ok()?).into(), t?).ok()?;
        c.set_read_timeout(t).ok()?;
        #[cfg(windows)]
        unsafe { let _ = windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(u32::MAX); }
        c.write_all(format!("{key}\n{path}\n").as_bytes()).ok()?;
        let mut b = [0; 2];
        c.read_exact(&mut b).ok()?;
        (&b == b"ok").then_some(())
    };
    go().is_some()
}

/// Sonraki acilislarin yollarini dinler. Anahtar yalnizca kullanicinin veri klasorundedir.
#[cfg(all(feature = "window", any(windows, target_os = "macos")))]
fn listen(open: impl Fn(String) + Send + 'static) -> anyhow::Result<()> {
    use std::io::{BufRead, BufReader, Read, Write};
    let l = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    let key = compass::fsops::rand_hex(32);
    std::fs::write(data_dir().join("acik"), format!("{} {key}", l.local_addr()?.port()))?;
    std::thread::spawn(move || for mut c in l.incoming().flatten() {
        let _ = c.set_read_timeout(Some(std::time::Duration::from_secs(1)));
        let mut v = BufReader::new((&c).take(70_000)).lines().map_while(Result::ok);
        if !v.next().is_some_and(|k| compass::app::same(&k, &key)) { continue; }
        let p = v.next().unwrap_or_default();
        let _ = c.write_all(b"ok");
        open(p);
    });
    Ok(())
}

#[cfg(all(feature = "window", any(windows, target_os = "macos")))]
fn run(app: std::sync::Arc<App>, _rt: tokio::runtime::Runtime, url: String, _h: tokio::task::JoinHandle<()>, t0: Instant, target: Option<String>) -> anyhow::Result<()> {
    use tao::{dpi::LogicalSize, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoopBuilder}, window::WindowBuilder};
    // Otomatik testte pencere hic gosterilmez.
    let hidden = std::env::var_os("COMPASS_HIDDEN").is_some();
    let el = EventLoopBuilder::<String>::with_user_event().build();
    let proxy = el.create_proxy();
    let wb = WindowBuilder::new().with_title("Compass").with_inner_size(LogicalSize::new(1240.0, 800.0)).with_min_inner_size(LogicalSize::new(480.0, 420.0)).with_visible(false);
    // Sistem baslik cubugu yok; pencere dugmelerini arayuz cizer, golge ve kenara yaslama sistemden gelir.
    #[cfg(windows)]
    let wb = { use tao::platform::windows::WindowBuilderExtWindows; wb.with_decorations(false).with_undecorated_shadow(true) };
    #[cfg(target_os = "macos")]
    let wb = { use tao::platform::macos::WindowBuilderExtMacOS; wb.with_titlebar_transparent(true).with_title_hidden(true).with_fullsize_content_view(true).with_traffic_light_inset(tao::dpi::LogicalPosition::new(18.0, 20.0)) };
    let win = wb.build(&el)?;
    #[cfg(windows)]
    round(&win);
    if !hidden { let p = el.create_proxy(); let _ = listen(move |s| { let _ = p.send_event(format!("open:{s}")); }); }
    let first = target.map(|p| format!("window.COMPASS_OPEN={}", serde_json::to_string(&p).unwrap())).unwrap_or_default();
    let mut ctx = wry::WebContext::new(Some(app.data.join("webview")));
    let origin = url.split("/?").next().unwrap().to_string();
    let wv = wry::WebViewBuilder::new_with_web_context(&mut ctx).with_url(&url).with_initialization_script(&first)
        .with_navigation_handler(move |u| u.starts_with(&origin) || u.starts_with("blob:"))
        .with_new_window_req_handler(|u, _| { if u.starts_with("https://") || u.starts_with("http://") { let _ = open::that_detached(u); } wry::NewWindowResponse::Deny })
        .with_ipc_handler(move |m| { let _ = proxy.send_event(m.body().clone()); })
        .build(&win)?;
    if hidden { println!("pencere_ms={}", t0.elapsed().as_millis()); }
    let mut max = false;
    el.run(move |ev, _, cf| {
        *cf = ControlFlow::Wait;
        match ev {
            // Ilk kare cizilince goster: beyaz parlama olmaz.
            Event::UserEvent(m) if m == "ready" => {
                if hidden { println!("hazir_ms={}", t0.elapsed().as_millis()); *cf = ControlFlow::Exit; } else { win.set_visible(true); win.set_focus(); }
            }
            Event::UserEvent(m) => match m.split_once(':').unwrap_or((&m, "")) {
                ("title", t) => win.set_title(t),
                ("win", "drag") => { let _ = win.drag_window(); }
                ("win", "min") => win.set_minimized(true),
                ("win", "max") => win.set_maximized(!win.is_maximized()),
                ("win", "close") => *cf = ControlFlow::Exit,
                #[cfg(windows)]
                ("drag", p) => {
                    use tao::platform::windows::WindowExtWindows;
                    let e = serde_json::from_str::<Vec<String>>(p).map_err(anyhow::Error::from).and_then(|v| compass::shell::drag_out(win.hwnd() as isize, &v)).err().map(|e| e.to_string());
                    let _ = wv.evaluate_script(&format!("compassDragEnd({})", serde_json::to_string(&e).unwrap()));
                }
                ("open", p) => {
                    if !p.is_empty() { let _ = wv.evaluate_script(&format!("compassOpen({})", serde_json::to_string(p).unwrap())); }
                    win.set_minimized(false);
                    win.set_focus();
                }
                ("size", d) => {
                    use tao::window::ResizeDirection::*;
                    let d = match d { "n" => North, "s" => South, "e" => East, "w" => West, "ne" => NorthEast, "nw" => NorthWest, "se" => SouthEast, "sw" => SouthWest, _ => return };
                    let _ = win.drag_resize_window(d);
                }
                _ => {}
            },
            Event::WindowEvent { event: WindowEvent::Focused(f), .. } => { let _ = wv.evaluate_script(&format!("document.documentElement.classList.toggle('blur',{})", !f)); }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let m = win.is_maximized();
                if m != max { max = m; let _ = wv.evaluate_script(&format!("document.documentElement.classList.toggle('max',{m})")); }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *cf = ControlFlow::Exit,
            Event::LoopDestroyed => { if !hidden { let _ = std::fs::remove_file(app.data.join("acik")); } app.index.persist() }
            _ => {}
        }
    })
}

/// Windows 11'de yuvarlak kose; onceki surumlerde etkisizdir.
#[cfg(all(feature = "window", windows))]
fn round(w: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::{Foundation::HWND, Graphics::Dwm::*};
    let c = DWMWCP_ROUND;
    unsafe { let _ = DwmSetWindowAttribute(HWND(w.hwnd() as *mut _), DWMWA_WINDOW_CORNER_PREFERENCE, &c as *const _ as *const _, size_of_val(&c) as u32); }
}

#[cfg(not(all(feature = "window", any(windows, target_os = "macos"))))]
fn run(app: std::sync::Arc<App>, rt: tokio::runtime::Runtime, url: String, h: tokio::task::JoinHandle<()>, _t0: Instant, _target: Option<String>) -> anyhow::Result<()> {
    let opened = ["chromium", "chromium-browser", "google-chrome", "brave-browser", "microsoft-edge"].iter()
        .any(|b| std::process::Command::new(b).arg(format!("--app={url}")).stderr(std::process::Stdio::null()).spawn().is_ok()) || open::that_detached(&url).is_ok();
    println!("Compass: {url}");
    if !opened { println!("Tarayici acilamadi; adresi elle acin."); }
    rt.block_on(async { tokio::select! { _ = h => {}, _ = tokio::signal::ctrl_c() => {} } });
    app.index.persist();
    Ok(())
}
