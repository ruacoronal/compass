//! Sorgu dili ve paralel arama. Ornek: `rapor ext:pdf size:>1mb date:7d -taslak`
use crate::fold::{fold, glob};
use crate::index::{Store, DEL, DIR, HIDDEN};
use memchr::memmem;
use rayon::prelude::*;
use serde::Serialize;

#[derive(Default, Debug)]
pub struct Query {
    pub terms: Vec<Vec<u8>>,
    pub not: Vec<Vec<u8>>,
    pub globs: Vec<Vec<u8>>,
    pub paths: Vec<Vec<u8>>,
    pub exts: Vec<Vec<u8>>,
    pub size: Option<(u64, u64)>,
    pub time: Option<(i64, i64)>,
    pub dir: Option<bool>,
    pub hidden: bool,
}

#[derive(Serialize, Clone)]
pub struct Hit { pub path: String, pub name: String, pub size: u64, pub mtime: i64, pub dir: bool }

pub fn kind_exts(k: &str) -> Option<&'static [&'static str]> {
    Some(match k {
        "image" | "resim" | "foto" => &["jpg", "jpeg", "png", "gif", "webp", "bmp", "svg", "heic", "avif", "tif", "tiff", "raw", "cr2", "nef", "psd", "ico"],
        "video" => &["mp4", "mkv", "mov", "avi", "webm", "m4v", "wmv", "flv", "3gp", "ts"],
        "audio" | "ses" | "muzik" => &["mp3", "flac", "wav", "m4a", "ogg", "aac", "opus", "wma"],
        "doc" | "belge" => &["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "txt", "md", "rtf", "csv", "epub"],
        "archive" | "arsiv" => &["zip", "rar", "7z", "tar", "gz", "tgz", "bz2", "xz", "zst", "iso"],
        "code" | "kod" => &["rs", "js", "ts", "py", "java", "kt", "c", "cpp", "h", "cs", "go", "rb", "php", "html", "css", "json", "xml", "yml", "yaml", "toml", "sh", "ps1", "sql"],
        _ => return None,
    })
}

fn bytes(s: &str) -> Option<u64> {
    let s = s.trim();
    let cut = s.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(s.len());
    let n: f64 = s[..cut].parse().ok()?;
    let m = match s[cut..].trim_end_matches('b') { "" => 1u64, "k" => 1 << 10, "m" => 1 << 20, "g" => 1 << 30, "t" => 1 << 40, _ => return None };
    Some((n * m as f64) as u64)
}

/// Takvim gununden epoch gunune (Howard Hinnant algoritmasi).
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

fn time(s: &str, now: i64, tz: i64) -> Option<(i64, i64)> {
    let today = (now + tz).div_euclid(86400) * 86400 - tz;
    match s {
        "today" | "bugun" => return Some((today, i64::MAX)),
        "yesterday" | "dun" => return Some((today - 86400, today - 1)),
        _ => {}
    }
    if s.len() > 1 && s.is_ascii() {
        if let Ok(n) = s[..s.len() - 1].parse::<i64>() {
            let u = match &s[s.len() - 1..] { "h" => 3600, "d" | "g" => 86400, "w" => 604800, "m" => 2592000, "y" => 31536000, _ => 0 };
            if u > 0 { return Some((now - n.checked_mul(u)?, i64::MAX)); }
        }
    }
    let p: Vec<i64> = s.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    if !(1600..9999).contains(p.first()?) || p.get(1).is_some_and(|m| !(1..=12).contains(m)) || p.get(2).is_some_and(|d| !(1..=31).contains(d)) { return None; }
    let (a, b) = match p[..] {
        [y] => (days(y, 1, 1), days(y + 1, 1, 1)),
        [y, 12] => (days(y, 12, 1), days(y + 1, 1, 1)),
        [y, m] => (days(y, m, 1), days(y, m + 1, 1)),
        [y, m, d] => (days(y, m, d), days(y, m, d) + 1),
        _ => return None,
    };
    Some((a * 86400 - tz, b * 86400 - tz - 1))
}

fn split(q: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted) = (vec![], String::new(), false);
    for c in q.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => if !cur.is_empty() { out.push(std::mem::take(&mut cur)); },
            c => cur.push(c),
        }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

impl Query {
    pub fn parse(q: &str, now: i64, tz: i64) -> Query {
        let mut r = Query::default();
        for t in split(q) {
            if let Some((k, v)) = t.split_once(':') {
                let (k, v) = (String::from_utf8(fold(k)).unwrap_or_default(), String::from_utf8(fold(v)).unwrap_or_default());
                let ok = match k.as_str() {
                    "ext" | "uzanti" => { r.exts.extend(v.split(',').filter(|x| !x.is_empty()).map(|x| x.trim_start_matches('.').as_bytes().to_vec())); true }
                    "path" | "yol" => { r.paths.push(v.into_bytes()); true }
                    "type" | "tur" => match v.as_str() {
                        "folder" | "dir" | "klasor" => { r.dir = Some(true); true }
                        "file" | "dosya" => { r.dir = Some(false); true }
                        v => kind_exts(v).map(|e| { r.dir = Some(false); r.exts.extend(e.iter().map(|x| x.as_bytes().to_vec())) }).is_some(),
                    },
                    "size" | "boyut" => {
                        let z = if let Some(x) = v.strip_prefix('>') { bytes(x).map(|n| (n, u64::MAX)) }
                            else if let Some(x) = v.strip_prefix('<') { bytes(x).map(|n| (0, n)) }
                            else if let Some((a, b)) = v.split_once('-') { bytes(a).zip(bytes(b)) }
                            else { bytes(&v).map(|n| (n, u64::MAX)) };
                        if z.is_some() { r.size = z; r.dir = Some(false); }
                        z.is_some()
                    }
                    "date" | "tarih" => { let z = time(&v, now, tz); if z.is_some() { r.time = z; } z.is_some() }
                    _ => false,
                };
                if ok { continue; }
            }
            let (neg, body) = match t.strip_prefix(['-', '!']) { Some(b) if !b.is_empty() => (true, b), _ => (false, t.as_str()) };
            let f = fold(body);
            if f.is_empty() { continue; }
            if neg { r.not.push(f) }
            else if body.contains(['*', '?']) { r.globs.push(f) }
            else if body.contains(['/', '\\']) { r.paths.push(f) }
            else { r.terms.push(f) }
        }
        r
    }
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty() && self.globs.is_empty() && self.paths.is_empty() && self.exts.is_empty() && self.size.is_none() && self.time.is_none() && self.dir.is_none()
    }

    fn accept(&self, s: &Store, i: u32, loose: bool) -> bool {
        let k = i as usize;
        let fl = s.flags[k];
        if fl & DEL != 0 || s.parent[k] == u32::MAX { return false; }
        if !self.hidden && fl & HIDDEN != 0 { return false; }
        if self.dir.is_some_and(|d| d != (fl & DIR != 0)) { return false; }
        if self.size.is_some_and(|(a, b)| s.size[k] < a || s.size[k] > b) { return false; }
        if self.time.is_some_and(|(a, b)| s.mtime[k] < a || s.mtime[k] > b) { return false; }
        let n = s.fold(i);
        if !self.exts.is_empty() {
            let Some(d) = memchr::memrchr(b'.', n) else { return false };
            if !self.exts.iter().any(|e| e == &n[d + 1..]) { return false; }
        }
        if !self.globs.iter().all(|g| glob(g, n)) { return false; }
        if self.not.iter().any(|t| memmem::find(n, t).is_some()) { return false; }
        let need_path = !self.paths.is_empty() || loose;
        if !need_path { return self.terms.iter().all(|t| memmem::find(n, t).is_some()); }
        let full = fold(&s.path(i));
        let slash = |v: &[u8]| v.iter().map(|&c| if c == b'\\' { b'/' } else { c }).collect::<Vec<u8>>();
        let full = slash(&full);
        self.paths.iter().all(|t| memmem::find(&full, &slash(t)).is_some())
            && self.terms.iter().all(|t| memmem::find(if loose { &full[..] } else { n }, t).is_some())
    }

    fn rank(&self, s: &Store, i: u32) -> (u8, u8, u16, i64) {
        let n = s.fold(i);
        let stem = memchr::memrchr(b'.', n).filter(|&d| d > 0).map_or(n, |d| &n[..d]);
        let best = self.terms.first().map_or(3, |t| {
            if n == &t[..] || stem == &t[..] { 0 }
            else if n.starts_with(t) { 1 }
            else if memmem::find_iter(n, t).any(|p| p > 0 && !n[p - 1].is_ascii_alphanumeric()) { 2 }
            else { 3 }
        });
        let len = if self.terms.is_empty() { 0 } else { n.len().min(u16::MAX as usize) as u16 };
        (best, (s.flags[i as usize] & DIR == 0) as u8, len, -s.mtime[i as usize])
    }

    fn run(&self, s: &Store, limit: usize, loose: bool) -> (Vec<u32>, usize) {
        let n = s.len();
        let step = 32_768;
        // Loose modda yalnizca son terim adda aranir, digerleri yolda olabilir.
        let anchor = if loose { self.terms.last() } else { self.terms.iter().max_by_key(|t| t.len()) };
        let parts: Vec<(Vec<((u8, u8, u16, i64), u32)>, usize)> = (0..n.div_ceil(step)).into_par_iter().map(|c| {
            let (a, b) = (c * step, ((c + 1) * step).min(n));
            let mut hits = Vec::new();
            match anchor {
                Some(t) => {
                    let lo = s.foff[a] as usize;
                    let hi = s.foff.get(b).map_or(s.folds.len(), |&x| x as usize);
                    let hay = &s.folds[lo..hi];
                    let f = memmem::Finder::new(t);
                    let (mut pos, mut e) = (0, a);
                    while let Some(p) = f.find(&hay[pos..]) {
                        let at = (lo + pos + p) as u32;
                        e += s.foff[e..b].partition_point(|&o| o <= at) - 1;
                        if self.accept(s, e as u32, loose) { hits.push((self.rank(s, e as u32), e as u32)); }
                        e += 1;
                        if e >= b { break; }
                        pos = s.foff[e] as usize - lo;
                    }
                }
                None => for i in a..b { if self.accept(s, i as u32, loose) { hits.push((self.rank(s, i as u32), i as u32)); } },
            }
            let cnt = hits.len();
            if cnt > limit { hits.select_nth_unstable(limit); hits.truncate(limit); }
            (hits, cnt)
        }).collect();
        let total = parts.iter().map(|p| p.1).sum();
        let mut all: Vec<_> = parts.into_iter().flat_map(|p| p.0).collect();
        all.sort_unstable();
        all.truncate(limit);
        (all.into_iter().map(|x| x.1).collect(), total)
    }

    pub fn search(&self, s: &Store, limit: usize) -> (Vec<Hit>, usize) {
        if self.is_empty() { return (vec![], 0); }
        let (mut ids, mut total) = self.run(s, limit, false);
        if self.terms.len() > 1 && ids.len() < 50 {
            // "proje rapor" -> proje klasorundeki rapor dosyasi
            let (more, t2) = self.run(s, limit, true);
            for m in more { if !ids.contains(&m) && ids.len() < limit { ids.push(m); } }
            total = total.max(t2);
        }
        let hits = ids.into_iter().map(|i| Hit {
            path: s.path(i), name: s.name(i).to_string(), size: s.size[i as usize], mtime: s.mtime[i as usize], dir: s.is_dir(i),
        }).collect();
        (hits, total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::Batch;
    fn store() -> Store {
        let mut s = Store::default();
        let mut r = Batch::default();
        r.push("/kök", 0, 0, DIR);
        s.append(u32::MAX, &r);
        let mut b = Batch::default();
        b.push("Projeler", 0, 10, DIR);
        b.push("Öğrenci Raporu.PDF", 5 << 20, 1_766_448_000, 0);
        b.push("rapor.txt", 10, 100, 0);
        b.push(".gizli-rapor", 10, 100, HIDDEN);
        s.append(0, &b);
        let mut c = Batch::default();
        c.push("rapor-taslak.docx", 2000, 200, 0);
        s.append(1, &c);
        s
    }
    fn names(q: &str) -> Vec<String> {
        let s = store();
        Query::parse(q, 1_766_490_000, 10800).search(&s, 50).0.into_iter().map(|h| h.name).collect()
    }
    #[test]
    fn sorgular() {
        assert_eq!(names("ogrenci"), ["Öğrenci Raporu.PDF"]);
        assert_eq!(names("rapor")[0], "rapor.txt");
        assert_eq!(names("rapor").len(), 3);
        assert_eq!(names("rapor -taslak").len(), 2);
        assert_eq!(names("ext:pdf"), ["Öğrenci Raporu.PDF"]);
        assert_eq!(names("size:>1mb"), ["Öğrenci Raporu.PDF"]);
        assert_eq!(names("tür:klasör"), ["Projeler"]);
        assert_eq!(names("*.docx"), ["rapor-taslak.docx"]);
        assert_eq!(names("projeler rapor"), ["rapor-taslak.docx"]);
        assert_eq!(names("yol:projeler/rapor"), ["rapor-taslak.docx"]);
        assert_eq!(names("date:2025-12"), ["Öğrenci Raporu.PDF"]);
        assert_eq!(names("tarih:bugun"), ["Öğrenci Raporu.PDF"]);
        assert!(names("yokboyle").is_empty() && names("").is_empty());
    }
    #[test]
    fn takvim() { assert_eq!((days(1970, 1, 1), days(2000, 3, 1)), (0, 11017)); }
}
