//! Windows'ta varsayilan dosya gezgini: klasorler, suruculer ve Win+E. Yalnizca bu kullanicinin kaydina yazar.
#![cfg(windows)]
use anyhow::{bail, Result};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

const WIN_E: &str = r"CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command";
const OLD: &str = "CompassOnceki"; // devralinan deger; kapatinca geri konur

fn base() -> String { std::env::var("COMPASS_REG").unwrap_or_else(|_| r"Software\Classes".into()) }

fn get(k: &str, name: &str) -> Option<String> {
    let mut b = [0u16; 2048];
    let mut n = size_of_val(&b) as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(k), &HSTRING::from(name), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)) };
    r.is_ok().then(|| String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]))
}
fn put(k: &str, name: &str, v: &str) -> Result<()> {
    let w: Vec<u16> = v.encode_utf16().chain([0]).collect();
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k), &HSTRING::from(name), REG_SZ.0, Some(w.as_ptr() as *const _), w.len() as u32 * 2) }.ok()?;
    Ok(())
}
fn drop_value(k: &str, name: &str) { unsafe { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k), &HSTRING::from(name)); } }
fn drop_tree(k: &str) -> Result<()> {
    let k = HSTRING::from(k);
    let r = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr())) };
    if r != ERROR_FILE_NOT_FOUND { r.ok()?; }
    Ok(())
}
fn ours(cmd: &str) -> bool { cmd.to_ascii_lowercase().contains(r"\compass.exe") }

pub fn is_default() -> bool { get(&format!(r"{}\Directory\shell", base()), "").as_deref() == Some("compass") }

pub fn set_default(on: bool) -> Result<()> {
    let exe = std::env::current_exe()?;
    if on && !ours(&exe.to_string_lossy()) { bail!("Yalnızca compass.exe varsayılan yapılabilir"); }
    apply(&base(), &exe.to_string_lossy(), on)?;
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None); }
    Ok(())
}

fn apply(base: &str, exe: &str, on: bool) -> Result<()> {
    for t in ["Directory", "Drive"] {
        let sh = format!(r"{base}\{t}\shell");
        let me = format!(r"{sh}\compass");
        let cur = get(&sh, "");
        if on {
            put(&me, "", "Compass’ta aç")?;
            put(&me, "Icon", exe)?;
            put(&format!(r"{me}\command"), "", &format!("\"{exe}\" \"%1\""))?;
            if let Some(c) = cur.filter(|c| c != "compass" && !c.is_empty()) { put(&me, OLD, &c)?; }
            put(&sh, "", "compass")?;
        } else {
            // Baska bir program sonradan devraldiysa onun ayarina dokunulmaz.
            if cur.as_deref() == Some("compass") { match get(&me, OLD) { Some(o) => put(&sh, "", &o)?, None => drop_value(&sh, "") } }
            drop_tree(&me)?;
        }
    }
    let k = format!(r"{base}\{WIN_E}");
    let cur = get(&k, "");
    if on {
        if let Some(c) = cur.filter(|c| !ours(c)) { put(&k, OLD, &c)?; }
        put(&k, "", &format!("\"{exe}\""))?;
        put(&k, "DelegateExecute", "")?;
    } else if cur.is_some_and(|c| ours(&c)) {
        match get(&k, OLD) { Some(o) => { put(&k, "", &o)?; drop_value(&k, OLD); } None => drop_tree(k.trim_end_matches(r"\command"))? }
    }
    Ok(())
}

/// Dosyalari baska programlara verilebilecek bicimde (CF_HDROP dahil) paketler.
fn data_object(paths: &[String]) -> Result<windows::Win32::System::Com::IDataObject> {
    use windows::Win32::UI::Shell::{BHID_DataObject, Common::ITEMIDLIST, ILFree, SHCreateShellItemArrayFromIDLists, SHParseDisplayName};
    let mut ids: Vec<*const ITEMIDLIST> = vec![];
    let r = (|| unsafe {
        for p in paths {
            let mut id = std::ptr::null_mut();
            SHParseDisplayName(&HSTRING::from(p), None, &mut id, 0, None)?;
            ids.push(id);
        }
        SHCreateShellItemArrayFromIDLists(&ids)?.BindToHandler(None, &BHID_DataObject)
    })();
    for id in ids { unsafe { ILFree(Some(id)); } }
    Ok(r?)
}

/// Sistem surukle-birakini baslatir; birakilana dek doner. Ana is parcaciginda cagrilmali.
pub fn drag_out(hwnd: isize, paths: &[String]) -> Result<()> {
    use windows::Win32::{Foundation::HWND, System::Ole::*, UI::{Input::KeyboardAndMouse::*, Shell::SHDoDragDrop}};
    if paths.is_empty() { return Ok(()); }
    let data = data_object(paths)?;
    // Dugme coktan birakildiysa baslatma: imlecin altina yanlislikla birakilirdi.
    if unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) | GetAsyncKeyState(VK_RBUTTON.0 as i32) } >= 0 { return Ok(()); }
    unsafe { SHDoDragDrop(Some(HWND(hwnd as *mut _)), &data, None::<&IDropSource>, DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK)?; }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suruklenen_veri_gercek_dosya_listesidir() {
        use windows::Win32::{System::{Com::*, Ole::{CF_HDROP, ReleaseStgMedium}}, UI::Shell::{DragQueryFileW, HDROP}};
        let t = tempfile::tempdir().unwrap();
        let v: Vec<String> = ["şarkı 1.txt", "alt/b.txt"].iter().map(|n| { let p = t.path().join(n.replace('/', "\\")); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(&p, "x").unwrap(); p.to_string_lossy().into_owned() }).collect();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let d = data_object(&v).unwrap();
            let mut m = d.GetData(&FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }).unwrap();
            let h = HDROP(m.u.hGlobal.0);
            let n = DragQueryFileW(h, u32::MAX, None);
            let got: Vec<String> = (0..n).map(|i| { let mut b = [0u16; 600]; let l = DragQueryFileW(h, i, Some(&mut b)); String::from_utf16_lossy(&b[..l as usize]) }).collect();
            ReleaseStgMedium(&mut m);
            let long = |p: &String| std::fs::canonicalize(p).unwrap();
            assert_eq!(got.iter().map(long).collect::<Vec<_>>(), v.iter().map(long).collect::<Vec<_>>());
        }
        assert!(data_object(&[r"C:\yok\boyle.txt".into()]).is_err());
    }
    #[test]
    fn varsayilan_ac_kapat_onceki_degeri_korur() {
        let root = format!(r"Software\CompassBirimTesti{}", std::process::id());
        let b = format!(r"{root}\Classes");
        let exe = r"C:\Araçlar\compass.exe";
        put(&format!(r"{b}\Directory\shell"), "", "baska").unwrap();
        for _ in 0..2 { apply(&b, exe, true).unwrap(); } // yinelemek onceki degeri ezmez
        assert_eq!(get(&format!(r"{b}\Directory\shell"), "").unwrap(), "compass");
        assert_eq!(get(&format!(r"{b}\Drive\shell\compass\command"), "").unwrap(), "\"C:\\Araçlar\\compass.exe\" \"%1\"");
        assert_eq!(get(&format!(r"{b}\{WIN_E}"), "DelegateExecute").unwrap(), "");
        apply(&b, exe, false).unwrap();
        assert_eq!(get(&format!(r"{b}\Directory\shell"), "").unwrap(), "baska");
        assert!(get(&format!(r"{b}\Drive\shell"), "").is_none() && get(&format!(r"{b}\{WIN_E}"), "").is_none());
        drop_tree(&root).unwrap();
    }
}
