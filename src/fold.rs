//! Arama ve siralama icin metin katlama + dogal siralama.
use std::cmp::Ordering;

/// Buyuk/kucuk harf ve aksan farkini yok eder. Turkce I/ı/İ/i tek harfe iner.
pub fn fold_into(s: &str, out: &mut Vec<u8>) {
    if s.is_ascii() {
        out.extend(s.bytes().map(|b| b.to_ascii_lowercase()));
        return;
    }
    let mut buf = [0u8; 4];
    for c in s.chars() {
        let r = match c {
            'A'..='Z' => c.to_ascii_lowercase(),
            '\0'..='\x7f' => c,
            '\u{300}'..='\u{36f}' => continue, // macOS'un ayrik (NFD) aksanlari
            'ı' | 'İ' | 'î' | 'Î' | 'í' | 'Í' | 'ï' | 'Ï' | 'ì' | 'Ì' => 'i',
            'ş' | 'Ş' => 's',
            'ğ' | 'Ğ' => 'g',
            'ç' | 'Ç' => 'c',
            'ö' | 'Ö' | 'ó' | 'Ó' | 'ô' | 'Ô' | 'ò' | 'Ò' | 'õ' | 'Õ' => 'o',
            'ü' | 'Ü' | 'ú' | 'Ú' | 'û' | 'Û' | 'ù' | 'Ù' => 'u',
            'â' | 'Â' | 'á' | 'Á' | 'à' | 'À' | 'ä' | 'Ä' | 'ã' | 'Ã' | 'å' | 'Å' => 'a',
            'é' | 'É' | 'è' | 'È' | 'ê' | 'Ê' | 'ë' | 'Ë' => 'e',
            'ñ' | 'Ñ' => 'n',
            _ => {
                for l in c.to_lowercase() {
                    out.extend_from_slice(l.encode_utf8(&mut buf).as_bytes());
                }
                continue;
            }
        };
        out.extend_from_slice(r.encode_utf8(&mut buf).as_bytes());
    }
}

pub fn fold(s: &str) -> Vec<u8> {
    let mut v = Vec::with_capacity(s.len());
    fold_into(s, &mut v);
    v
}

/// "dosya2" < "dosya10" olacak sekilde karsilastirir (katlanmis girdiler).
pub fn natural_cmp(a: &[u8], b: &[u8]) -> Ordering {
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let (si, sj) = (i, j);
            while i < a.len() && a[i].is_ascii_digit() { i += 1; }
            while j < b.len() && b[j].is_ascii_digit() { j += 1; }
            let trim = |s: &[u8]| s.iter().position(|&c| c != b'0').unwrap_or(s.len());
            let (na, nb) = (&a[si..i], &b[sj..j]);
            let (na, nb) = (&na[trim(na)..], &nb[trim(nb)..]);
            match na.len().cmp(&nb.len()).then_with(|| na.cmp(nb)) {
                Ordering::Equal => {}
                o => return o,
            }
        } else {
            match a[i].cmp(&b[j]) {
                Ordering::Equal => { i += 1; j += 1; }
                o => return o,
            }
        }
    }
    (a.len() - i).cmp(&(b.len() - j)).then_with(|| a.cmp(b))
}

/// `*` ve `?` destekli basit eslesme.
pub fn glob(p: &[u8], s: &[u8]) -> bool {
    let (mut pi, mut si, mut star, mut mark) = (0, 0, usize::MAX, 0);
    while si < s.len() {
        if pi < p.len() && p[pi] == b'*' {
            star = pi; mark = si; pi += 1;
        } else if pi < p.len() && (p[pi] == b'?' || p[pi] == s[si]) {
            pi += 1; si += 1;
        } else if star != usize::MAX {
            pi = star + 1; mark += 1; si = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|&c| c == b'*')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turkce_katlama() {
        assert_eq!(fold("ÖĞRENCİ Işık"), b"ogrenci isik");
        assert_eq!(fold("o\u{308}g\u{306}renci"), b"ogrenci");
        assert_eq!(fold("ISPARTA"), fold("ısparta"));
    }
    #[test]
    fn dogal_siralama() {
        let mut v = vec!["d10", "d2", "d1", "d02", "a"];
        v.sort_by(|a, b| natural_cmp(a.as_bytes(), b.as_bytes()));
        assert_eq!(v, ["a", "d1", "d02", "d2", "d10"]);
    }
    #[test]
    fn joker() {
        assert!(glob(b"*.pdf", b"a.b.pdf"));
        assert!(glob(b"img_??.jpg", b"img_01.jpg"));
        assert!(!glob(b"*.pdf", b"a.pdfx"));
        assert!(glob(b"a*b*c", b"axxbyyc"));
    }
}
