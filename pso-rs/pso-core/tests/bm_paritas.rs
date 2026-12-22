//! Paritas pembangun block model Rust vs HTML (kunci: tools/ekspor_bm.py, data sintetis).
use pso_core::{bm::{bangun_bm, DomBm, EPar}, model::Grid};
use serde_json::Value;
use std::io::Read;

fn kunci() -> Vec<Value> {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/bm_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}

#[test]
fn bm_identik_dengan_html() {
    for kasus in kunci() {
        let nama = kasus["nama"].as_str().unwrap();
        let g: Grid = serde_json::from_value(kasus["G"].clone()).unwrap();
        let dom: Vec<DomBm> = serde_json::from_value(kasus["dom"].clone()).unwrap();
        let e: EPar = serde_json::from_value(kasus["e"].clone()).unwrap();
        let h = bangun_bm(&g, &dom, &e, &|_, _| {});
        let hh = kasus["H"].as_array().unwrap();
        assert_eq!(h.len(), hh.len(), "{nama} jumlah domain");
        for (d, k) in h.iter().zip(hh) {
            let ket = format!("{nama}/{}", d.nama);
            assert_eq!(d.nama, k["nama"].as_str().unwrap());
            let (mut maks_f, mut maks_g, mut beda_f, mut beda_g) = (0f64, 0f64, 0usize, 0usize);
            for (q, (&f, &gr)) in d.frac.iter().zip(&d.grade).enumerate() {
                let (kf, kg) = (k["frac"][q].as_f64().unwrap(), k["grade"][q].as_f64().unwrap());
                let (df, dg) = ((f as f64 - kf).abs(), (gr as f64 - kg).abs() / kg.abs().max(1.0));
                maks_f = maks_f.max(df);
                maks_g = maks_g.max(dg);
                beda_f += (f as f64 != kf) as usize;
                beda_g += (gr as f64 != kg) as usize;
            }
            assert!(maks_f < 1e-6 && maks_g < 1e-5, "{ket}: selisih frac {maks_f}, grade {maks_g}");
            assert_eq!(d.info.as_deref(), k["info"].as_str(), "{ket} info");
            let lap = k["lap"].as_array().unwrap();
            assert_eq!(d.lap.len(), lap.len(), "{ket} lap");
            for (l, kl) in d.lap.iter().zip(lap) {
                assert_eq!(l.nama, kl["nama"].as_str().unwrap());
                for (a, b, n) in [(l.subcell, "subcell", 0), (l.vol, "vol", 1), (l.sampel, "sampel", 2), (l.rata, "rata", 3), (l.cap, "cap", 4), (l.tidak, "tidak", 5)] {
                    let kb = kl[b].as_f64().unwrap();
                    assert!((a - kb).abs() <= 1e-9 * kb.abs().max(1.0), "{ket} lap.{b}({n}): {a} vs {kb}");
                }
            }
            println!("LULUS {ket}: {} blok bijih, beda bit frac={beda_f} grade={beda_g}", d.frac.iter().filter(|&&f| f > 0.0).count());
        }
    }
}
