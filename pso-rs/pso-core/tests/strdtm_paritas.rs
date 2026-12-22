//! Paritas pembaca STR / DTM Rust vs HTML (kunci: tools/ekspor_strdtm.py).
use base64::Engine;
use pso_core::strdtm::*;
use serde_json::Value;
use std::io::Read;

fn kunci() -> Value {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/strdtm_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}
fn dec(v: &Value) -> Vec<u8> { base64::engine::general_purpose::STANDARD.decode(v.as_str().unwrap()).unwrap() }

#[test]
fn str_identik() {
    for o in kunci()["str"].as_array().unwrap() {
        let nama = o["nama"].as_str().unwrap();
        let yx = o["yx"].as_bool().unwrap();
        let segs = read_str(&dec(&o["b64"]), yx).unwrap();
        let hs = o["segs"].as_array().unwrap();
        assert_eq!(segs.len(), hs.len(), "{nama} yx={yx} jumlah string");
        for (s, h) in segs.iter().zip(hs) {
            assert_eq!(s.sn, h["sn"].as_f64(), "{nama} nomor string");
            let hp = h["pts"].as_array().unwrap();
            assert_eq!(s.pts.len(), hp.len(), "{nama} titik");
            for (p, q) in s.pts.iter().zip(hp) {
                let q: Vec<f64> = q.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
                assert_eq!(p.to_vec(), q, "{nama} yx={yx} koordinat");
            }
        }
    }
}

#[test]
fn dtm_identik() {
    for o in kunci()["dtm"].as_array().unwrap() {
        let nama = o["nama"].as_str().unwrap();
        let strs = vec![(o["strName"].as_str().unwrap().to_string(), dec(&o["str"]))];
        let s = read_dtm(&dec(&o["dtm"]), nama, &strs, o["yx"].as_bool().unwrap()).unwrap();
        assert_eq!(s.nama, o["name"].as_str().unwrap());
        assert_eq!((s.nv, s.nt, s.bin, s.drop), (o["nv"].as_u64().unwrap() as usize, o["nt"].as_u64().unwrap() as usize, o["bin"].as_bool().unwrap(), o["drop"].as_u64().unwrap() as usize), "{nama}");
        let hv: Vec<f64> = o["v"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert_eq!(s.v, hv, "{nama} vertex");
        let ht: Vec<u32> = o["t"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect();
        assert_eq!(s.t, ht, "{nama} segitiga");
    }
}
