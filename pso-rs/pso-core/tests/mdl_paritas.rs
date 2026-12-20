//! Paritas pembaca .mdl Rust vs HTML (kunci: tools/ekspor_mdl.py).
use base64::Engine;
use pso_core::mdl::mdl_ke_tabel;
use serde_json::Value;
use std::io::Read;

fn kunci() -> Vec<Value> {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/mdl_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}

#[test]
fn mdl_identik() {
    for k in kunci() {
        let nama = k["nama"].as_str().unwrap();
        let u = base64::engine::general_purpose::STANDARD.decode(k["b64"].as_str().unwrap()).unwrap();
        let r = mdl_ke_tabel(&u, &format!("{nama}.mdl"), 2_000_000);
        if let Some(g) = k["galat"].as_str() {
            assert_eq!(r.err().expect("harus galat"), g, "{nama} galat");
            continue;
        }
        let t = r.unwrap_or_else(|e| panic!("{nama}: {e}"));
        let h = &k["hasil"];
        assert_eq!(t.n as u64, h["n"].as_u64().unwrap(), "{nama} n");
        assert_eq!(t.n_sumber as u64, h["nSumber"].as_u64().unwrap(), "{nama} nSumber");
        assert_eq!(t.blok.to_vec(), h["blok"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>(), "{nama} blok");
        assert_eq!(t.sub, h["sub"].as_bool().unwrap());
        assert_eq!(t.atribut, h["atribut"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>(), "{nama} atribut");
        let (a, b): (Vec<&str>, Vec<&str>) = (t.teks.lines().collect(), h["teks"].as_str().unwrap().lines().collect());
        assert_eq!(a.len(), b.len(), "{nama} jumlah baris");
        for (i, (x, y)) in a.iter().zip(&b).enumerate() { assert_eq!(x, y, "{nama} baris {i}"); }
    }
}
