//! `terjemah` Rust vs HTML (kunci: tools/ekspor_i18n.py): kamus penuh + semua pola.
use serde_json::Value;
use std::io::Read;
#[test]
fn terjemah_identik() {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/i18n_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    let k: Vec<Value> = serde_json::from_str(&s).unwrap();
    assert!(k.len() > 400);
    for e in &k { assert_eq!(pso_core::i18n::terjemah_en(e[0].as_str().unwrap()), e[1].as_str().unwrap(), "{:?}", e[0]); }
}
