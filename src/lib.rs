//! Compass cekirdegi.
#![allow(deprecated)] // filetime: std karsiligi baglanti ve klasorlerde yol uzerinden calismiyor
pub mod api;
pub mod app;
pub mod backup;
pub mod fold;
pub mod fsops;
pub mod ftp;
pub mod index;
pub mod jobs;
pub mod peers;
pub mod search;
pub mod shell;
pub mod thumbs;
pub mod tools;

use std::net::SocketAddr;
use std::sync::Arc;

/// Yalnizca bu cihazdan erisilen sunucu; belirtecli adresi dondurur.
pub async fn serve_local(app: Arc<app::App>, port: u16, token: String) -> anyhow::Result<(String, tokio::task::JoinHandle<()>)> {
    // Masaustunde adres sabit kalir: tercihler ve tarayici onbellegi kokene baglidir. Doluysa bos bir kapi secilir.
    let l = match tokio::net::TcpListener::bind(("127.0.0.1", port)).await {
        Err(_) if port != 0 => tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?,
        r => r?,
    };
    let port = l.local_addr()?.port();
    let r = api::router(app, port, Some(token.clone()), false);
    let h = tokio::spawn(async move { let _ = axum::serve(l, r.into_make_service_with_connect_info::<SocketAddr>()).await; });
    Ok((format!("http://127.0.0.1:{port}/?k={token}"), h))
}
