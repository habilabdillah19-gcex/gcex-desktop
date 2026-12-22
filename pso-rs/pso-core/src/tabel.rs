//! Pembaca tabel CSV/TSV dan pencocok judul kolom (`bacaCSV`, `bacaTabel`, `cariKolom`, `RE`).
use regex::Regex;
use std::sync::OnceLock;

/// `parseFloat` JS: awalan numerik terpanjang, NaN bila tak ada.
pub fn parse_float(s: &str) -> f64 {
    let t = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    if t[i..].starts_with("Infinity") {
        return if b.first() == Some(&b'-') { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    let (mut nd, mut j) = (0, i);
    while j < b.len() && b[j].is_ascii_digit() { j += 1; nd += 1; }
    if j < b.len() && b[j] == b'.' {
        j += 1;
        while j < b.len() && b[j].is_ascii_digit() { j += 1; nd += 1; }
    }
    if nd == 0 { return f64::NAN; }
    if j < b.len() && (b[j] == b'e' || b[j] == b'E') {
        let mut k = j + 1;
        if k < b.len() && (b[k] == b'+' || b[k] == b'-') { k += 1; }
        let k0 = k;
        while k < b.len() && b[k].is_ascii_digit() { k += 1; }
        if k > k0 { j = k; }
    }
    t[..j].parse::<f64>().unwrap_or(f64::NAN)
}

fn baris_tak_kosong(t: &str) -> Vec<&str> {
    t.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).filter(|s| !s.trim().is_empty()).collect()
}
fn pemisah(l0: &str) -> char {
    if l0.contains(';') && !l0.contains(',') { ';' } else if l0.contains('\t') { '\t' } else { ',' }
}
fn bersih(s: &str) -> String {
    let t = s.trim();
    let t = t.strip_prefix('"').unwrap_or(t);
    t.strip_suffix('"').unwrap_or(t).to_string()
}

/// `bacaCSV`: kolom + baris numerik (parseFloat).
pub fn baca_csv(t: &str) -> (Vec<String>, Vec<Vec<f64>>) {
    let l = baris_tak_kosong(t);
    if l.is_empty() {
        return (vec![], vec![]);
    }
    let pis = pemisah(l[0]);
    let kolom = l[0].split(pis).map(bersih).collect();
    let baris = l[1..].iter().map(|s| s.split(pis).map(parse_float).collect()).collect();
    (kolom, baris)
}

/// `bacaTabel`: kolom + baris teks.
pub fn baca_tabel(t: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let l = baris_tak_kosong(t);
    if l.is_empty() {
        return (vec![], vec![]);
    }
    let pis = pemisah(l[0]);
    let sp = |x: &str| x.split(pis).map(bersih).collect::<Vec<_>>();
    (sp(l[0]), l[1..].iter().map(|x| sp(x)).collect())
}

pub fn rx(pola: &'static str, cache: &'static OnceLock<Regex>) -> &'static Regex {
    cache.get_or_init(|| Regex::new(pola).unwrap())
}
macro_rules! re_kolom {
    ($nama:ident, $pola:expr) => {
        pub fn $nama(c: &str) -> bool {
            static R: OnceLock<Regex> = OnceLock::new();
            rx($pola, &R).is_match(c.trim())
        }
    };
}
re_kolom!(re_id, r"(?i)^(hole_?id|holeid|bhid|dhid|hole|drillhole|hole_?name|name)$");
re_kolom!(re_x, r"(?i)^(x|east|easting|e|x_?collar)$");
re_kolom!(re_y, r"(?i)^(y|north|northing|n|y_?collar)$");
re_kolom!(re_z, r"(?i)^(z|rl|elev|elevation|elevasi|z_?collar)$");
re_kolom!(re_az, r"(?i)^(az|azi|azim|azimuth|azimut|brg|bearing)$");
re_kolom!(re_dip, r"(?i)^(dip|incl|inclination)$");
re_kolom!(re_at, r"(?i)^(depth|at|distance|md|kedalaman|survey_?depth)$");
re_kolom!(re_dari, r"(?i)^(from|dari|depth_?from|mfrom|from_?m)$");
re_kolom!(re_ke, r"(?i)^(to|sampai|ke|depth_?to|mto|to_?m)$");

/// `cariKolom`: indeks kolom pertama yang cocok (-1 bila tak ada); galat bila `wajib` diisi dan tak ada.
pub fn cari_kolom(kolom: &[String], f: fn(&str) -> bool, wajib: Option<&str>, apa: &str) -> Result<i64, String> {
    match kolom.iter().position(|c| f(c)) {
        Some(i) => Ok(i as i64),
        None => match wajib {
            Some(w) => Err(format!("{apa}: kolom {w} tidak ditemukan (judul kolom: {}).", kolom.join(", "))),
            None => Ok(-1),
        },
    }
}
