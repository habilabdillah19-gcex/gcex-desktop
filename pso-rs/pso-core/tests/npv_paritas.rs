//! Paritas NPV / sensitivitas / CSV ringkasan Rust vs HTML (kunci: tools/ekspor_npv.py).
use pso_core::npv::*;
use pso_core::optim::{Bangku, Shell, Statistik};
use serde_json::Value;
use std::io::Read;

fn kunci() -> Vec<Value> {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/npv_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}
fn num(v: &Value) -> f64 {
    match v { Value::String(s) => match s.as_str() { "Infinity" => f64::INFINITY, "-Infinity" => f64::NEG_INFINITY, _ => f64::NAN }, _ => v.as_f64().unwrap() }
}
fn larik(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(num).collect() }
fn shells(k: &Value) -> Vec<Shell> {
    k["shell"].as_array().unwrap().iter().map(|s| {
        let st = &s["st"]; let g = |n: &str| num(&st[n]);
        let b = &s["bangku"];
        Shell { label: s["label"].as_str().unwrap().into(), rf: 0.0, harga: s["harga"].as_f64().unwrap(), cutoff: 0.0, rl: None, mask: vec![],
            st: Statistik { tot: g("tot"), ore: g("ore"), logam_gram: g("logamGram"), kadar: g("kadar"), limbah: g("limbah"), limbah_bcm: g("limbahBcm"), sr: g("sr"), nilai: g("nilai"), nilai_dasar: g("nilaiDasar") },
            bangku: Bangku { tot: larik(&b["tot"]), ore: larik(&b["ore"]), rv: larik(&b["rv"]), pc: larik(&b["pc"]), tb: larik(&b["tb"]) } }
    }).collect()
}
fn dekat(a: f64, b: f64) -> bool { a == b || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0) }

#[test]
fn npv_identik() {
    for k in kunci() {
        let nama = k["nama"].as_str().unwrap();
        let sh = shells(&k);
        let bers = k["mode"] == "bersarang";
        let q = NpvPar { kap_tambang: k["q"]["kapTambang"].as_f64().unwrap(), kap_proses: k["q"]["kapProses"].as_f64().unwrap(), diskon: k["q"]["diskon"].as_f64().unwrap(), modal: k["q"]["modal"].as_f64().unwrap() };
        let n = hitung_npv(&sh, bers, &q, NETRAL).unwrap();
        let e = k["npv"].as_array().unwrap();
        assert_eq!(n.len(), e.len());
        let mut maks = 0.0f64;
        for (i, (a, b)) in n.iter().zip(e).enumerate() {
            for (nm, x) in [("terbaik", a.terbaik), ("terburuk", a.terburuk), ("tahun", a.tahun), ("total", a.total)] {
                let y = b[nm].as_f64().unwrap();
                maks = maks.max((x - y).abs() / y.abs().max(1.0));
                assert!(dekat(x, y), "{nama} shell {i} {nm}: {x} vs {y}");
            }
            let ty = larik(&b["tahunan"]);
            assert_eq!(a.tahunan.len(), ty.len(), "{nama} shell {i} panjang tahunan");
            for (x, y) in a.tahunan.iter().zip(&ty) { assert!(dekat(*x, *y), "{nama} shell {i} tahunan {x} vs {y}"); }
        }
        eprintln!("{nama}: NPV selisih relatif maks {maks:e}");
        for s in k["sens"].as_array().unwrap() {
            let (pil, ks) = (s["pil"].as_i64().unwrap(), s["kasus"].as_str().unwrap());
            let r = hitung_sensitivitas(&sh, bers, &q, pil, ks == "terbaik").unwrap();
            let e = &s["r"];
            assert_eq!(r.shell as u64, e["shell"].as_u64().unwrap(), "{nama} sens shell");
            assert!(dekat(r.dasar, e["dasar"].as_f64().unwrap()), "{nama} sens dasar");
            for (g, eg) in r.garis.iter().zip(e["garis"].as_array().unwrap()) {
                assert_eq!(g.0, eg["id"].as_str().unwrap());
                for (x, y) in g.1.iter().zip(larik(&eg["nilai"])) { assert!(dekat(*x, y), "{nama} sens {} {x} vs {y}", g.0); }
            }
        }
        let pg = match k["satHarga"].as_str().unwrap() { "oz" => 31.1035, "g" => 1.0, "lb" => 453.59237, _ => 1e6 };
        assert_eq!(ekspor_ringkas(&sh, pg, Some(&n)), k["csv"].as_str().unwrap(), "{nama} CSV ringkasan");
    }
}
