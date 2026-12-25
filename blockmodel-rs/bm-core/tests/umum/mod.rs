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
/// Block model rekam_reporting.py beserta atribut yang dipasang `__pasang`
pub fn model_fiktif(mdl: &[u8]) -> bm_core::model::Model {
    use bm_core::mdl::{OpsiMdl, baca_kepala, baca_mdl};
    use std::io::Cursor;
    let h = baca_kepala(&mut Cursor::new(mdl), "fiktif.mdl").unwrap();
    let mut m = baca_mdl(&mut Cursor::new(mdl), &h, &OpsiMdl::default(), &mut |_, _, _| true).unwrap();
    m.nama = "fiktif".into();
    let n = m.n;
    let au = m.num.get_mut("au").unwrap();
    for i in 0..n {
        if i % 17 == 0 {
            au[i] = -99.0;
        }
        if i % 23 == 0 {
            au[i] = f32::NAN;
        }
    }
    m.num.insert("sb_frac".into(), (0..n).map(|i| if i % 29 == 0 { f32::NAN } else { ((i * 37) % 11) as f32 / 10.0 }).collect());
    m.num.insert("cu_pct".into(), (0..n).map(|i| if i % 31 == 0 { f32::NAN } else { ((i * 53) % 97) as f32 / 40.0 }).collect());
    m
}
