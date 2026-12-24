//! Elemen laporan (`multiel.js`: elCands, elDef, elSel, elList): satu daftar centang untuk semua laporan kadar × tonase.
use crate::model::Model;
use regex::Regex;
use std::sync::LazyLock;

/// Kolom yang bukan kadar (koordinat, ukuran, kode, parameter estimasi, densitas).
static BUKAN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(x|y|z|xc|yc|zc|xcentre|ycentre|zcentre|xcenter|ycenter|zcenter|xinc|yinc|zinc|dx|dy|dz|xmorig|ymorig|zmorig|ijk|id|idx|index|blockid|block_id|ix|iy|iz|i|j|k|vol|volume|ton|tonnes|tonnage|mass|pass|domain|zone|class|rescat|rcat|cat|code|flag|seq|nsamp|ns|nsam|dist|kv|kvar|krig.*|slope|var|ss|pass_?[0-9]*|ndh|nhole|nholes|sg.*|dens.*|density|bd|moist.*|h2o|mc)$").unwrap()
});
static BAWAAN: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    ["^ag", "^cu", "^pb", "^zn", "^(sxs|s_?xs|scis|sulf)", "^(s_?tot|stot|ts)$", "^as([^h]|$)", "^hg", "^(c_?org|corg|tc|toc)$"].map(|r| Regex::new(&format!("(?i){r}")).unwrap()).into()
});

/// `elCands`
pub fn calon<'a>(m: &'a Model, sg_kol: &str) -> Vec<&'a str> {
    m.num.keys().map(String::as_str).filter(|a| *a != sg_kol && !BUKAN.is_match(a.trim())).collect()
}
/// `elDef`: elemen tambahan yang tercentang bawaan
pub fn bawaan(m: &Model, sg_kol: &str, utama: &str) -> Vec<String> {
    let c = calon(m, sg_kol);
    let mut o: Vec<String> = vec![];
    for r in BAWAAN.iter() {
        if let Some(a) = c.iter().find(|a| **a != utama && r.is_match(a)).filter(|a| !o.iter().any(|b| b == *a)) {
            o.push(a.to_string());
        }
    }
    o
}
/// `elList`: elemen utama, lalu yang dicentang menurut urutan kolom model
pub fn daftar(m: &Model, sg_kol: &str, utama: &str, centang: &[String]) -> Vec<String> {
    let lain = calon(m, sg_kol).into_iter().filter(|a| *a != utama && centang.iter().any(|b| b == a));
    (!utama.is_empty()).then_some(utama).into_iter().chain(lain).map(Into::into).collect()
}
