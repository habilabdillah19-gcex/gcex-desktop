//! Pembaca kunci jawaban: `json("satuan/satuan_k.json")` membuka `blockmodel-rs/data/satuan/satuan_k.json.gz`.
#![allow(dead_code)]
use serde_json::Value;
use std::io::Read;

pub fn json(nama: &str) -> Value {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../data/{nama}.gz"));
    let f = std::fs::File::open(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut v = Vec::new();
    flate2::read::GzDecoder::new(f).read_to_end(&mut v).unwrap();
    serde_json::from_slice(&v).unwrap()
}

/// Angka kunci; NaN / tak hingga ditulis perekam sebagai teks karena JSON tidak mengenalnya.
pub fn angka(v: &Value) -> f64 {
    match v.as_str() {
        Some("NaN") => f64::NAN,
        Some("Infinity") => f64::INFINITY,
        Some("-Infinity") => f64::NEG_INFINITY,
        Some(t) => panic!("bukan angka: {t}"),
        None => v.as_f64().unwrap_or_else(|| panic!("bukan angka: {v}")),
    }
}
