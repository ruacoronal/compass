//! Windows exe'sine simge ve surum bilgisi gomer (MinGW windres varsa).
fn main() {
    println!("cargo:rerun-if-changed=assets/compass.ico");
    println!("cargo:rerun-if-changed=ui");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || !std::path::Path::new("assets/compass.ico").exists() { return; }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let v = env!("CARGO_PKG_VERSION");
    let c = v.replace('.', ",");
    let rc = format!("1 ICON \"assets/compass.ico\"\n1 VERSIONINFO\nFILEVERSION {c},0\nPRODUCTVERSION {c},0\nBEGIN\nBLOCK \"StringFileInfo\"\nBEGIN\nBLOCK \"041F04B0\"\nBEGIN\nVALUE \"FileDescription\", \"Compass\"\nVALUE \"ProductName\", \"Compass\"\nVALUE \"FileVersion\", \"{v}\"\nVALUE \"ProductVersion\", \"{v}\"\nEND\nEND\nBLOCK \"VarFileInfo\"\nBEGIN\nVALUE \"Translation\", 0x041F, 0x04B0\nEND\nEND\n");
    std::fs::write(out.join("p.rc"), rc).unwrap();
    let ok = std::process::Command::new("windres").arg(out.join("p.rc")).args(["-O", "coff", "-o"]).arg(out.join("p.o")).status().is_ok_and(|s| s.success());
    if ok { println!("cargo:rustc-link-arg-bins={}", out.join("p.o").display()); } else { println!("cargo:warning=windres yok, exe simgesiz derleniyor"); }
}
