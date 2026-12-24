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

/// Folder sementara yang terhapus sendiri.
pub struct Sementara(pub std::path::PathBuf);
impl Sementara {
    pub fn baru(nama: &str) -> Sementara {
        let p = std::env::temp_dir().join(format!("bm_{nama}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Sementara(p)
    }
}
impl Drop for Sementara {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn b64(v: &Value) -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(v.as_str().unwrap()).unwrap()
}
/// Folder proyek tulisan HTML asli (rekam_proyek.py), dipasang di `d`.
pub fn folder_html(d: &std::path::Path) -> Value {
    let k = json("proyek/folder_k.json");
    for (n, v) in k["folder"].as_object().unwrap() {
        let p = d.join(n);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b64(v)).unwrap();
    }
    k
}
