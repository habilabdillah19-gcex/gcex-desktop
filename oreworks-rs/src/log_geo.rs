//! Log geologi & label kadar di penampang (port `lgbar` / `draw` / `lab` HTML): palet kode, nilai interval,
//! format angka gaya `toLocaleString('id-ID')`.

use crate::komposit::to_fixed_s;
use crate::model::Iv;
use crate::poligon::GPAL;
use serde_json::Value as J;

/// `UCL()` untuk Au: batas bawah / atas skala warna & cut-off
pub const AU_LO: f64 = 0.1;
pub const AU_HI: f64 = 3.0;
pub const AU_CUT: f64 = 0.5;

/// `String(x||'').trim()` JavaScript
pub fn teks_kode(v: Option<&J>) -> String {
    match v {
        None | Some(J::Null) | Some(J::Bool(false)) => String::new(),
        Some(J::Number(n)) if n.as_f64() == Some(0.0) => String::new(),
        Some(J::String(s)) => s.trim().to_string(),
        Some(x) => crate::ekspor::js_str(x).trim().to_string(),
    }
}

/// interval pertama dengan `f <= d < t`
pub fn iv_pada(iv: Option<&Vec<Iv>>, d: f64) -> Option<&Iv> {
    iv?.iter().find(|q| q.f <= d && d < q.t)
}

/// `code(GA, id, d, c)`
pub fn kode(iv: Option<&Vec<Iv>>, d: f64, col: &str) -> String {
    iv_pada(iv, d).map(|q| teks_kode(q.v.get(col))).unwrap_or_default()
}

/// `nilaiAs`: kadar Au pada kedalaman d (kolom `Au`, atau kolom pertama yang cocok `^au([_\s(]|$)`)
pub fn nilai_au(iv: Option<&Vec<Iv>>, d: f64) -> f64 {
    let Some(q) = iv_pada(iv, d) else { return f64::NAN };
    let k = if q.v.contains_key("Au") {
        Some("Au")
    } else {
        q.v.keys().map(String::as_str).find(|c| {
            let l = c.to_lowercase();
            l.starts_with("au") && l[2..].chars().next().is_none_or(|x| x == '_' || x.is_whitespace() || x == '(')
        })
    };
    let Some(k) = k else { return f64::NAN };
    let s = match q.v.get(k) {
        Some(J::String(s)) => s.clone(),
        Some(J::Null) | None => "null".into(),
        Some(x) => crate::ekspor::js_str(x),
    };
    crate::komposit::parse_float(&s.replacen(',', ".", 1)).filter(|x| x.is_finite()).unwrap_or(f64::NAN)
}

/// `pal(GA, c, off)`: kode diurutkan menurut total panjang (menurun, stabil), warna `GPAL[(i+off)%16]`,
/// kode ke-17 dst. abu-abu.
pub fn pal(ga: &[(&str, &Vec<Iv>)], col: &str, off: usize) -> Vec<(String, [u8; 3])> {
    let mut cnt: Vec<(String, f64)> = Vec::new();
    let mut idx: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (_, iv) in ga {
        for q in iv.iter() {
            let v = teks_kode(q.v.get(col));
            if v.is_empty() {
                continue;
            }
            match idx.get(&v) {
                Some(&i) => cnt[i].1 += q.t - q.f,
                None => {
                    idx.insert(v.clone(), cnt.len());
                    cnt.push((v, q.t - q.f));
                }
            }
        }
    }
    cnt.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    cnt.into_iter().enumerate().map(|(i, (v, _))| (v, if i < GPAL.len() { GPAL[(i + off) % GPAL.len()] } else { [140, 140, 140] })).collect()
}

fn kelompok_id(s: &str) -> String {
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (ip, fp) = match s.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    let mut g = String::new();
    for (i, c) in ip.chars().enumerate() {
        if i > 0 && (ip.len() - i) % 3 == 0 {
            g.push('.');
        }
        g.push(c);
    }
    format!("{}{g}{}", if neg { "-" } else { "" }, fp.map(|f| format!(",{f}")).unwrap_or_default())
}

fn buang_nol(s: String) -> String {
    if !s.contains('.') {
        return s;
    }
    let t = s.trim_end_matches('0').trim_end_matches('.');
    t.to_string()
}

/// `v.toLocaleString('id-ID', {maximumSignificantDigits: sig})`
pub fn sig_id(v: f64, sig: i32) -> String {
    if !v.is_finite() {
        return if v.is_nan() { "NaN".into() } else if v > 0.0 { "∞".into() } else { "-∞".into() };
    }
    if v == 0.0 {
        return "0".into();
    }
    let e = v.abs().log10().floor() as i32;
    let s = if sig - 1 - e >= 0 {
        buang_nol(to_fixed_s(v, (sig - 1 - e) as usize))
    } else {
        let f = 10f64.powi(e - sig + 1);
        let r = to_fixed_s(v / f, 0).parse::<f64>().unwrap_or(0.0) * f;
        format!("{r:.0}")
    };
    let s = if s == "-0" { "0".to_string() } else { s };
    kelompok_id(&s)
}

/// `v.toLocaleString('id-ID')` (maks. 3 desimal)
pub fn lokal_id(v: f64) -> String {
    if !v.is_finite() {
        return if v.is_nan() { "NaN".into() } else if v > 0.0 { "∞".into() } else { "-∞".into() };
    }
    let s = buang_nol(to_fixed_s(v, 3));
    let s = if s == "-0" { "0".to_string() } else { s };
    kelompok_id(&s)
}

/// `UFMT`: kadar dengan 3 angka penting
pub fn ufmt(v: f64) -> String {
    sig_id(v, 3)
}

/// label kadar di penampang (`lab`, dp = -1): 3 angka penting, 4 bila ≥ 100
pub fn fmt_kadar(v: f64) -> String {
    sig_id(v, if v >= 100.0 { 4 } else { 3 })
}

/// `UCOL` Au
pub fn ucol(v: f64) -> [u8; 3] {
    let c = crate::warna::col_r(v.max(AU_LO), AU_LO, AU_HI);
    c.map(|x| (x * 255.0).round() as u8)
}

/// label kode: lebih dari 10 karakter → 9 karakter + "…"
pub fn ringkas(v: &str) -> String {
    let u: Vec<u16> = v.encode_utf16().collect();
    if u.len() > 10 {
        format!("{}…", String::from_utf16_lossy(&u[..9]))
    } else {
        v.to_string()
    }
}

/// pilihan bawaan kolom log (`fill`): kategori `gcat` dataset tampil, lalu nama kolom yang cocok
pub fn kolom_bawaan(gcols: &[String], gcat: &[(String, String)], kat: &str, cocok: fn(&str) -> bool) -> String {
    if let Some((c, _)) = gcat.iter().find(|(c, k)| k == kat && gcols.contains(c)) {
        return c.clone();
    }
    gcols.iter().find(|c| cocok(c)).cloned().unwrap_or_default()
}

pub fn cocok_lith(c: &str) -> bool {
    let l = c.to_lowercase();
    ["lith", "litho", "litologi", "batuan", "rock"].iter().any(|p| l.starts_with(p))
}

pub fn cocok_alt(c: &str) -> bool {
    let l = c.to_lowercase();
    ["alt", "alter", "ubahan"].iter().any(|p| l.starts_with(p))
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn format_id() {
        assert_eq!(sig_id(0.5477225575, 3), "0,548");
        assert_eq!(sig_id(1.125, 3), "1,13");
        assert_eq!(sig_id(9.996, 3), "10");
        assert_eq!(sig_id(12345.0, 3), "12.300");
        assert_eq!(sig_id(123.45, 4), "123,5");
        assert_eq!(sig_id(0.1, 3), "0,1");
        assert_eq!(sig_id(3.0, 3), "3");
        assert_eq!(lokal_id(2.2), "2,2");
        assert_eq!(lokal_id(1234.5678), "1.234,568");
        assert_eq!(ringkas("ABCDEFGHIJK"), "ABCDEFGHI…");
        assert_eq!(ringkas("ABCDEFGHIJ"), "ABCDEFGHIJ");
    }
}
