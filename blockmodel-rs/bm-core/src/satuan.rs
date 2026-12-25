//! Satuan elemen laporan dan hitungan logam, port `web-src/multiel.js` (elUnit elDp elF elMetU elMet elMetF).
//!
//! Logam: g/t × t = g; ppm × t = g; ppb × t = mg → g/1000; % × t / 100 = t.
use crate::js::to_fixed;

/// Satuan yang ditetapkan pengguna per atribut (`BX.ui.rptU`); teks kosong berarti "pakai tebakan".
pub type SatuanPengguna = indexmap::IndexMap<String, String>;

/// Satuan sebuah atribut. Urutan aturannya menentukan: %, ppm, ppb, g/t dari nama lengkap, baru awalan unsur
/// (CU_PPM = ppm, bukan %).
pub fn el_unit(a: &str, u: &SatuanPengguna) -> String {
    if let Some(s) = u.get(a).filter(|s| !s.is_empty()) {
        return s.clone();
    }
    let s = a.to_lowercase();
    let awalan = |d: &[&str]| d.iter().any(|p| s.starts_with(p));
    if ["pct", "perc", "%"].iter().any(|p| s.contains(p)) || s.ends_with("_p") || s.ends_with("pc") {
        "%"
    } else if s.contains("ppm") {
        "ppm"
    } else if s.contains("ppb") {
        "ppb"
    } else if s.contains("gpt") || s.ends_with("g_t") || s.ends_with("gt") || awalan(&["au", "ag", "pt", "pd"]) {
        "g/t"
    } else if awalan(&["cu", "pb", "zn", "fe", "mn", "ni", "s", "c", "al", "mg"]) {
        // daftar HTML juga menyebut sxs, scis, stot, si (tercakup "s") dan ca (tercakup "c")
        "%"
    } else {
        ""
    }
    .to_string()
}

/// Jumlah desimal kadar.
pub fn el_dp(a: &str, v: f64, u: &SatuanPengguna) -> usize {
    match el_unit(a, u).as_str() {
        "ppm" | "ppb" => if v.abs() >= 100.0 { 0 } else { 1 },
        "%" => if v.abs() < 1.0 { 3 } else { 2 },
        _ => if v.abs() < 10.0 { 2 } else { 1 },
    }
}

/// Teks kadar; "-" bila bukan angka berhingga.
pub fn el_f(a: &str, v: f64, u: &SatuanPengguna) -> String {
    if v.is_finite() { to_fixed(v, el_dp(a, v, u)) } else { "-".into() }
}

/// Satuan logam: "t" untuk %, "g" untuk satuan lain, kosong bila satuannya tidak dikenal.
pub fn el_met_u(a: &str, u: &SatuanPengguna) -> &'static str {
    match el_unit(a, u).as_str() {
        "%" => "t",
        "" => "",
        _ => "g",
    }
}

/// Logam dari kadar `g` dan tonase `t`.
pub fn el_met(a: &str, g: f64, t: f64, u: &SatuanPengguna) -> f64 {
    if !g.is_finite() || !t.is_finite() {
        return f64::NAN;
    }
    match el_unit(a, u).as_str() {
        "%" => g * t / 100.0,
        "ppb" => g * t / 1000.0,
        "" => f64::NAN,
        _ => g * t,
    }
}

/// Teks logam; "-" bila bukan angka berhingga.
pub fn el_met_f(a: &str, v: f64, u: &SatuanPengguna) -> String {
    if !v.is_finite() {
        return "-".into();
    }
    let d = if el_met_u(a, u) == "t" {
        if v.abs() < 10.0 { 3 } else { 1 }
    } else if v.abs() < 100.0 { 1 } else { 0 };
    to_fixed(v, d)
}
