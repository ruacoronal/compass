//! Kucuk resim ve on izleme uretimi: resim, video, PDF, belge, ses kapagi, uygulama simgesi.
use crate::fsops::rand_hex;
use anyhow::{bail, Context, Result};
use image::{metadata::Orientation, DynamicImage, ImageDecoder};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::Path;

pub const IMAGES: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "bmp"];
const MAX_IMAGE: u64 = 200 << 20;

fn ext(p: &Path) -> String { p.extension().unwrap_or_default().to_string_lossy().to_lowercase() }
fn kind(d: &[u8]) -> &'static str { if d.starts_with(b"\x89PNG") { "image/png" } else { "image/jpeg" } }

/// Uretilemeyenler: ayni dosya icin her kaydirmada yeniden ugrasilmasin.
static FAILED: Mutex<Option<HashSet<String>>> = Mutex::new(None);

pub fn thumb(cache: &Path, p: &Path, px: u32) -> Result<(Vec<u8>, &'static str)> {
    let md = fs::metadata(p)?;
    if !md.is_file() { bail!("Bu bir dosya değil"); }
    let key = blake3::hash(format!("2|{}|{}|{}|{px}", p.display(), md.len(), crate::index::secs(&md)).as_bytes()).to_hex();
    let file = cache.join(&key[..2]).join(&key[2..34]);
    if let Ok(d) = fs::read(&file) { let k = kind(&d); return Ok((d, k)); }
    if FAILED.lock().as_ref().is_some_and(|f| f.contains(key.as_str())) { bail!("Önizleme yok"); }
    let img = match make(p, px, &md) {
        Ok(i) => i,
        Err(e) => {
            let mut g = FAILED.lock();
            let f = g.get_or_insert_with(HashSet::new);
            if f.len() > 20_000 { f.clear(); }
            f.insert(key.to_string());
            return Err(e);
        }
    };
    let d = encode(img)?;
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
        let tmp = dir.join(rand_hex(6));
        if fs::write(&tmp, &d).is_ok() { let _ = fs::rename(&tmp, &file); }
    }
    let k = kind(&d);
    Ok((d, k))
}

fn encode(t: DynamicImage) -> Result<Vec<u8>> {
    let mut out = io::Cursor::new(Vec::new());
    let clear = t.color().has_alpha() && t.to_rgba8().pixels().any(|p| p.0[3] < 250);
    if clear { t.write_to(&mut out, image::ImageFormat::Png)?; }
    else { image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 84).encode_image(&t.to_rgb8())?; }
    Ok(out.into_inner())
}
fn fit(i: DynamicImage, px: u32) -> DynamicImage { if i.width().max(i.height()) > px { i.thumbnail(px, px) } else { i } }

fn make(p: &Path, px: u32, md: &fs::Metadata) -> Result<DynamicImage> {
    let e = ext(p);
    let e = e.as_str();
    // Buluttaki dosyayi yalnizca kucuk resim icin indirtme: sistemin elindeki kopyayi iste.
    if remote(md) { return os::thumb(p, px, e); }
    if IMAGES.contains(&e) {
        if md.len() > MAX_IMAGE { bail!("çok büyük"); }
        if matches!(e, "jpg" | "jpeg") { if let Ok(i) = jpeg(p, px) { return Ok(i); } }
        return picture(p, px).or_else(|_| os::thumb(p, px, e));
    }
    let own = match e {
        "mp3" => cover(p, px),
        "docx" | "pptx" | "xlsx" | "odt" | "odp" | "ods" | "epub" => packed(p, px, e),
        _ => Err(anyhow::anyhow!("-")),
    };
    own.or_else(|_| os::thumb(p, px, e))
}

fn picture(p: &Path, px: u32) -> Result<DynamicImage> {
    let mut r = image::ImageReader::open(p)?.with_guessed_format()?;
    r.limits(limits());
    let mut dec = r.into_decoder()?;
    let ori = dec.orientation().unwrap_or(Orientation::NoTransforms);
    let mut t = fit(DynamicImage::from_decoder(dec)?, px);
    t.apply_orientation(ori);
    Ok(t)
}
fn limits() -> image::Limits {
    let mut l = image::Limits::default();
    l.max_alloc = Some(512 << 20);
    l.max_image_width = Some(30_000);
    l.max_image_height = Some(30_000);
    l
}

/// JPEG'i dogrudan 1/2, 1/4 ya da 1/8 olcekte cozer; buyuk fotografta tam cozmekten birkac kat hizlidir.
fn jpeg(p: &Path, px: u32) -> Result<DynamicImage> {
    let mut d = jpeg_decoder::Decoder::new(BufReader::with_capacity(128 << 10, File::open(p)?));
    d.set_max_decoding_buffer_size(512 << 20);
    d.read_info()?;
    let i = d.info().context("bilgi yok")?;
    // Hedeften kucuk olmayan en yakin kademe cozulur, kalan kisim duzgun kucultulur.
    let (iw, ih) = (i.width as u32, i.height as u32);
    let side = |a: u32| (a * px.min(65_535)).div_ceil(iw.max(ih)).clamp(1, 65_535) as u16;
    let (w, h) = (side(iw), side(ih));
    d.scale(w, h)?;
    let raw = d.decode()?;
    let i = d.info().context("bilgi yok")?;
    let (w, h) = (i.width as u32, i.height as u32);
    let img = match i.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => DynamicImage::ImageRgb8(image::RgbImage::from_raw(w, h, raw).context("boyut")?),
        jpeg_decoder::PixelFormat::L8 => DynamicImage::ImageLuma8(image::GrayImage::from_raw(w, h, raw).context("boyut")?),
        _ => bail!("renk düzeni"),
    };
    let ori = d.exif_data().and_then(Orientation::from_exif_chunk).unwrap_or(Orientation::NoTransforms);
    let mut t = fit(img, px);
    t.apply_orientation(ori);
    Ok(t)
}

fn from_bytes(d: &[u8], px: u32) -> Result<DynamicImage> {
    let mut r = image::ImageReader::new(io::Cursor::new(d)).with_guessed_format()?;
    r.limits(limits());
    Ok(fit(r.decode()?, px))
}

/// MP3 icindeki album kapagi (ID3v2 APIC/PIC).
fn cover(p: &Path, px: u32) -> Result<DynamicImage> {
    let mut f = File::open(p)?;
    let mut h = [0u8; 10];
    f.read_exact(&mut h)?;
    if &h[..3] != b"ID3" { bail!("etiket yok"); }
    let sync = |b: &[u8]| b.iter().fold(0usize, |a, &x| a << 7 | (x & 127) as usize);
    let be = |b: &[u8]| b.iter().fold(0usize, |a, &x| a << 8 | x as usize);
    let mut t = vec![];
    f.take(sync(&h[6..10]).min(20 << 20) as u64).read_to_end(&mut t)?;
    let v = h[3];
    let (idn, hdr) = if v == 2 { (3, 6) } else { (4, 10) };
    let mut at = 0;
    while at + hdr < t.len() && t[at] != 0 {
        let n = match v { 2 => be(&t[at + 3..at + 6]), 4 => sync(&t[at + 4..at + 8]), _ => be(&t[at + 4..at + 8]) };
        let (id, end) = (&t[at..at + idn], (at + hdr).saturating_add(n).min(t.len()));
        if id == b"APIC" || id == b"PIC" {
            let b = &t[at + hdr..end];
            // Baslik alanlarini cozmek yerine resmin imzasini ara.
            let s = b.windows(3).take(600).position(|w| w == b"\xff\xd8\xff" || w == b"\x89PN").context("kapak yok")?;
            return from_bytes(&b[s..], px);
        }
        at = end;
    }
    bail!("kapak yok")
}

/// Office, OpenDocument ve EPUB dosyalarinin icindeki hazir on izleme.
fn packed(p: &Path, px: u32, e: &str) -> Result<DynamicImage> {
    let mut z = zip::ZipArchive::new(BufReader::new(File::open(p)?))?;
    let pic = |n: &str| { let n = n.to_lowercase(); n.ends_with(".jpg") || n.ends_with(".jpeg") || n.ends_with(".png") };
    let n = z.file_names().flatten().map(|n| n.into_owned()).find(|n| {
        let l = n.to_lowercase();
        pic(n) && if e == "epub" { l.contains("cover") } else { l.starts_with("docprops/thumbnail") || l.starts_with("thumbnails/") }
    }).context("önizleme yok")?;
    let mut d = vec![];
    z.by_name(&n)?.take(30 << 20).read_to_end(&mut d)?;
    from_bytes(&d, px)
}

/// Klasorun ilk resimleri ya da metnin basi: simgelerin icine cizilir.
pub fn peek(p: &Path) -> Result<Value> {
    let md = fs::metadata(p)?;
    if md.is_dir() {
        let mut v: Vec<String> = fs::read_dir(p)?.flatten().take(400)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !n.starts_with('.') && IMAGES.contains(&ext(Path::new(n)).as_str())).collect();
        v.sort();
        v.truncate(2);
        return Ok(json!({"i": v}));
    }
    if remote(&md) { return Ok(json!({})); }
    let mut b = vec![];
    let e = ext(p);
    if e == "docx" || e == "odt" {
        let mut z = zip::ZipArchive::new(BufReader::new(File::open(p)?))?;
        z.by_name(if e == "docx" { "word/document.xml" } else { "content.xml" })?.take(300 << 10).read_to_end(&mut b)?;
        return Ok(json!({"t": plain(&String::from_utf8_lossy(&b))}));
    }
    File::open(p)?.take(6 << 10).read_to_end(&mut b)?;
    if b.contains(&0) { return Ok(json!({})); }
    let s = String::from_utf8_lossy(&b);
    Ok(json!({"t": s.trim_start_matches('\u{feff}').trim_end_matches('\u{fffd}').lines().take(60).map(|l| l.chars().take(160).collect::<String>()).collect::<Vec<_>>().join("\n")}))
}
/// XML belgesinden paragraflari ayirarak duz metin.
fn plain(x: &str) -> String {
    let (mut o, mut rest) = (String::new(), x.find("<w:body").or_else(|| x.find("<office:body")).map_or("", |i| &x[i..]));
    while let Some(a) = rest.find('<') {
        o.push_str(&rest[..a]);
        let Some(b) = rest[a..].find('>') else { break };
        let tag = &rest[a + 1..a + b];
        if tag == "/w:p" || tag == "/text:p" || tag == "/text:h" { o.push('\n'); }
        rest = &rest[a + b + 1..];
        if o.len() > 3000 { break; }
    }
    o.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&").trim().to_string()
}

#[cfg(windows)]
fn remote(m: &fs::Metadata) -> bool { use std::os::windows::fs::MetadataExt; m.file_attributes() & (0x1000 | 0x40_0000) != 0 }
#[cfg(not(windows))]
fn remote(_: &fs::Metadata) -> bool { false }

#[cfg(windows)]
mod os {
    //! Dosya Gezgini'nin kullandigi kucuk resim saglayicilari; PDF icin Windows'un kendi cizicisi.
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{Interface, HSTRING, PCWSTR};
    use windows::Win32::{Foundation::SIZE, Graphics::Gdi::*, System::Com::*, UI::Shell::*};

    pub fn thumb(p: &Path, px: u32, e: &str) -> Result<DynamicImage> {
        thread_local!(static COM: () = unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); });
        COM.with(|_| ());
        let c = crate::app::clean(p);
        if e == "pdf" { if let Ok(i) = pdf(&c, px) { return Ok(i); } }
        // Uygulamalarin kendi simgesi anlamlidir; digerlerinde genel simge yerine bizimki kullanilir.
        let icon = matches!(e, "exe" | "msi" | "lnk" | "ico" | "appx" | "scr");
        unsafe {
            let w: Vec<u16> = c.as_os_str().encode_wide().chain([0]).collect();
            let f: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(w.as_ptr()), None)?;
            let s = if icon { px.min(256) } else { px } as i32;
            let h = f.GetImage(SIZE { cx: s, cy: s }, if icon { SIIGBF_ICONONLY } else { SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK })?;
            let r = bitmap(h);
            let _ = DeleteObject(h.into());
            Ok(fit(r?, px))
        }
    }
    unsafe fn bitmap(h: HBITMAP) -> Result<DynamicImage> {
        let mut b = BITMAP::default();
        if GetObjectW(h.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as *mut _)) == 0 { bail!("bitmap okunamadı"); }
        let (w, ht) = (b.bmWidth, b.bmHeight.abs());
        if w <= 0 || ht <= 0 || w > 8192 || ht > 8192 { bail!("bitmap boyutu"); }
        let mut i = BITMAPINFO::default();
        i.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -ht, biPlanes: 1, biBitCount: 32, ..Default::default() };
        let mut d = vec![0u8; w as usize * ht as usize * 4];
        let dc = GetDC(None);
        let n = GetDIBits(dc, h, 0, ht as u32, Some(d.as_mut_ptr() as *mut _), &mut i, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        if n == 0 { bail!("bitmap okunamadı"); }
        let solid = b.bmBitsPixel < 32 || d.chunks_exact(4).all(|p| p[3] == 0);
        for p in d.chunks_exact_mut(4) {
            p.swap(0, 2);
            if solid { p[3] = 255; }
            else if p[3] > 0 && p[3] < 255 { for k in 0..3 { p[k] = (p[k] as u32 * 255 / p[3] as u32).min(255) as u8; } } // on carpimli alfa
        }
        Ok(DynamicImage::ImageRgba8(image::RgbaImage::from_raw(w as u32, ht as u32, d).context("boyut")?))
    }
    fn pdf(p: &Path, px: u32) -> Result<DynamicImage> {
        use windows::{Data::Pdf::*, Storage::{StorageFile, Streams::*}};
        let f = StorageFile::GetFileFromPathAsync(&HSTRING::from(p.as_os_str()))?.get()?;
        let d = PdfDocument::LoadFromFileAsync(&f)?.get()?;
        let pg = d.GetPage(0)?;
        let s = pg.Size()?;
        let o = PdfPageRenderOptions::new()?;
        if s.Width >= s.Height { o.SetDestinationWidth(px)?; } else { o.SetDestinationHeight(px)?; }
        let m = InMemoryRandomAccessStream::new()?;
        pg.RenderWithOptionsToStreamAsync(&m.cast::<IRandomAccessStream>()?, &o)?.get()?;
        let n = m.Size()? as u32;
        let r = DataReader::CreateDataReader(&m.GetInputStreamAt(0)?)?;
        r.LoadAsync(n)?.get()?;
        let mut b = vec![0u8; n as usize];
        r.ReadBytes(&mut b)?;
        from_bytes(&b, px)
    }
}

#[cfg(all(unix, not(target_os = "android")))]
mod os {
    //! Sistemde kurulu araclar kullanilir; yoksa arayuz kendi simgesini gosterir.
    use super::*;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    fn run(c: &mut Command) -> Result<()> {
        let mut ch = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
        let t = Instant::now();
        loop {
            if let Some(s) = ch.try_wait()? { if s.success() { return Ok(()); } bail!("üretilemedi"); }
            if t.elapsed() > Duration::from_secs(12) { let _ = ch.kill(); let _ = ch.wait(); bail!("zaman aşımı"); }
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    pub fn thumb(p: &Path, px: u32, e: &str) -> Result<DynamicImage> {
        let dir = std::env::temp_dir().join(format!("compass-{}", rand_hex(8)));
        fs::create_dir(&dir)?;
        let r = (|| {
            let n = px.to_string();
            if cfg!(target_os = "macos") {
                run(Command::new("/usr/bin/qlmanage").args(["-t", "-s", &n, "-o"]).arg(&dir).arg(p))?;
            } else if e == "pdf" {
                run(Command::new("pdftoppm").args(["-png", "-singlefile", "-f", "1", "-scale-to", &n]).arg(p).arg(dir.join("o")))?;
            } else if matches!(e, "mp4" | "m4v" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "3gp" | "flac" | "m4a" | "heic" | "avif") {
                let o = dir.join("o.png");
                run(Command::new("ffmpegthumbnailer").arg("-i").arg(p).arg("-o").arg(&o).args(["-s", &n]))
                    .or_else(|_| run(Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(p).args(["-frames:v", "1", "-vf", &format!("scale={n}:{n}:force_original_aspect_ratio=decrease")]).arg(&o)))?;
            } else { bail!("önizleme yok"); }
            let f = fs::read_dir(&dir)?.flatten().next().context("önizleme yok")?.path();
            from_bytes(&fs::read(f)?, px)
        })();
        let _ = fs::remove_dir_all(&dir);
        r
    }
}
#[cfg(target_os = "android")]
mod os { // Android'de video ve PDF'yi kabuk uretir (MainActivity.preview)
    use super::*;
    pub fn thumb(_: &Path, _: u32, _: &str) -> Result<DynamicImage> { bail!("önizleme yok") }
}

/// Onbellek 500 MB'i asarsa en eski kucuk resimler silinir.
pub fn trim(cache: &Path) {
    let mut v: Vec<_> = fs::read_dir(cache).into_iter().flatten().flatten().flat_map(|d| fs::read_dir(d.path()).into_iter().flatten().flatten())
        .filter_map(|e| { let m = e.metadata().ok()?; Some((m.modified().ok()?, m.len(), e.path())) }).collect();
    let mut sum: u64 = v.iter().map(|x| x.1).sum();
    v.sort();
    for (_, n, p) in v { if sum < 500 << 20 { break; } if fs::remove_file(p).is_ok() { sum -= n; } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grad(w: u32, h: u32) -> DynamicImage { DynamicImage::ImageRgb8(image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 255 / w) as u8, (y * 255 / h) as u8, 90]))) }
    #[test]
    fn jpeg_olcekli_cozme_dogru_boyut_ve_renk() {
        let t = tempfile::tempdir().unwrap();
        for (w, h) in [(4000, 3000), (900, 2100), (200, 100)] {
            let p = t.path().join("a.jpg");
            grad(w, h).save(&p).unwrap();
            let i = jpeg(&p, 320).unwrap();
            assert_eq!(i.width().max(i.height()), 320.min(w.max(h)));
            let (a, b) = (i.to_rgb8(), picture(&p, 320).unwrap().to_rgb8());
            assert!((a.width() as i32 - b.width() as i32).abs() <= 1 && (a.height() as i32 - b.height() as i32).abs() <= 1);
            let (x, y) = (a.get_pixel(a.width() / 4, a.height() / 4), b.get_pixel(a.width() / 4, a.height() / 4));
            assert!((0..3).all(|k| (x.0[k] as i32 - y.0[k] as i32).abs() < 12), "{x:?} {y:?}");
        }
    }
    #[test]
    fn mp3_kapagi() {
        let t = tempfile::tempdir().unwrap();
        let pic = encode(grad(300, 300)).unwrap();
        let mut b = b"\0image/jpeg\0\x03\0".to_vec();
        b.extend(&pic);
        let mut tag = b"TIT2\0\0\0\x02\0\0\0a".to_vec();
        tag.extend(b"APIC"); tag.extend((b.len() as u32).to_be_bytes()); tag.extend([0, 0]); tag.extend(&b);
        let n = tag.len();
        let mut f = b"ID3\x03\0\0".to_vec();
        f.extend([(n >> 21 & 127) as u8, (n >> 14 & 127) as u8, (n >> 7 & 127) as u8, (n & 127) as u8]);
        f.extend(tag);
        let p = t.path().join("a.mp3");
        fs::write(&p, &f).unwrap();
        assert_eq!(cover(&p, 320).unwrap().width(), 300);
        for k in [4, 12, 30, 60, 200] { fs::write(&p, &f[..k]).unwrap(); let _ = cover(&p, 320); } // kesik dosyada cokmez
    }
    #[test]
    fn metin_ve_klasor_on_izlemesi() {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join("a.txt"), "bir\niki").unwrap();
        fs::write(t.path().join("b.png"), "x").unwrap();
        assert_eq!(peek(&t.path().join("a.txt")).unwrap()["t"], "bir\niki");
        assert_eq!(peek(t.path()).unwrap()["i"][0], "b.png");
        assert_eq!(plain("<w:body><w:p><w:t>A &amp; B</w:t></w:p><w:p><w:t>C</w:t></w:p>"), "A & B\nC");
    }
    #[cfg(windows)]
    #[test]
    fn windows_simge_ve_pdf() {
        let e = Path::new(r"C:\Windows\explorer.exe");
        assert!(os::thumb(e, 320, "exe").unwrap().width() >= 32);
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("ş belge.pdf");
        let (mut s, mut at) = ("%PDF-1.4\n".to_string(), vec![]);
        for o in ["<</Type/Catalog/Pages 2 0 R>>", "<</Type/Pages/Kids[3 0 R]/Count 1>>", "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 300]/Contents 4 0 R>>", "<</Length 27>>stream\n1 0 0 rg 0 0 200 150 re f  \nendstream"] {
            at.push(s.len()); s += &format!("{} 0 obj{o}endobj\n", at.len());
        }
        let x = s.len();
        s += "xref\n0 5\n0000000000 65535 f \n";
        for a in at { s += &format!("{a:010} 00000 n \n"); }
        s += &format!("trailer<</Size 5/Root 1 0 R>>\nstartxref\n{x}\n%%EOF");
        fs::write(&p, s).unwrap();
        let i = thumb(&t.path().join("c"), &fs::canonicalize(&p).unwrap(), 320).unwrap();
        let i = image::load_from_memory(&i.0).unwrap().to_rgb8();
        assert_eq!(i.height(), 320);
        let (up, dn) = (i.get_pixel(100, 40).0, i.get_pixel(100, 280).0);
        assert!(up[1] > 240 && dn[0] > 240 && dn[1] < 20, "{up:?} {dn:?}");
    }
}
