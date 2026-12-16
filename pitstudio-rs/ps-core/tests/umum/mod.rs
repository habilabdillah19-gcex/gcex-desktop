//! Pembaca fikstur uji bersama. Fikstur besar disimpan ter-gzip (`<nama>.gz`) agar repo tetap kecil:
//! `byte("x.json")` membaca `data/x.json` bila ada, bila tidak `data/x.json.gz` didekompresi.
#![allow(dead_code)]
use std::io::Read;
use std::path::PathBuf;

pub fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

pub fn byte(rel: &str) -> Vec<u8> {
    let p = data().join(rel);
    if p.exists() {
        return std::fs::read(p).unwrap();
    }
    let gz = data().join(format!("{rel}.gz"));
    let f = std::fs::File::open(&gz).unwrap_or_else(|e| panic!("{}: {e}", gz.display()));
    let mut v = Vec::new();
    flate2::read::GzDecoder::new(f).read_to_end(&mut v).unwrap();
    v
}

pub fn json(rel: &str) -> serde_json::Value {
    serde_json::from_slice(&byte(rel)).unwrap()
}

/// berkas .mdl siap dibaca `mdl::baca_mdl` (Read + Seek)
pub fn mdl(rel: &str) -> std::io::Cursor<Vec<u8>> {
    std::io::Cursor::new(byte(rel))
}
