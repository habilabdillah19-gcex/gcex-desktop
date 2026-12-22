//! Paritas mesin optimasi Rust vs HTML (kunci jawaban: tools/ekspor_mesin.py, data sintetis).
use pso_core::{model::Grid, optim::{jalankan, Statistik}, param::Param};
use serde_json::Value;
use std::io::Read;

fn kunci() -> Vec<Value> {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/mesin_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}
fn dekat(a: f64, b: &Value, ket: &str) {
    match b.as_f64() {
        None => assert!(a.is_infinite() || a.is_nan(), "{ket}: HTML null/Infinity, Rust {a}"),
        Some(b) => assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{ket}: Rust {a} vs HTML {b}"),
    }
}
fn st_sama(s: &Statistik, h: &Value, ket: &str) {
    for (k, v) in [("tot", s.tot), ("ore", s.ore), ("logamGram", s.logam_gram), ("kadar", s.kadar), ("limbah", s.limbah), ("limbahBcm", s.limbah_bcm), ("sr", s.sr), ("nilai", s.nilai), ("nilaiDasar", s.nilai_dasar)] {
        dekat(v, &h[k], &format!("{ket}.{k}"));
    }
}

#[test]
fn mesin_identik_dengan_html() {
    for kasus in kunci() {
        let nama = kasus["nama"].as_str().unwrap();
        let g: Grid = serde_json::from_value(kasus["M"].clone()).unwrap();
        let p: Param = serde_json::from_value(kasus["p"].clone()).unwrap();
        let k = jalankan(&g, &p, None, &|_, _| {}).unwrap();
        let h = &kasus["H"];
        dekat(k.cutoff, &h["cutoff"], &format!("{nama} cutoff"));
        assert_eq!(k.simpul as u64, h["simpul"].as_u64().unwrap(), "{nama} simpul");
        let hb: Vec<(i64, i64, i64)> = h["busur"].as_array().unwrap().iter().map(|b| (b[0].as_i64().unwrap(), b[1].as_i64().unwrap(), b[2].as_i64().unwrap())).collect();
        let rb: Vec<(i64, i64, i64)> = k.busur.iter().map(|b| (b.0 as i64, b.1 as i64, b.2 as i64)).collect();
        assert_eq!(rb, hb, "{nama} busur");
        for (q, v) in h["val"].as_array().unwrap().iter().enumerate() {
            dekat(k.val[q], v, &format!("{nama} val[{q}]"));
        }
        let hs = h["shell"].as_array().unwrap();
        assert_eq!(k.shell.len(), hs.len(), "{nama} jumlah shell");
        for (i, (s, hh)) in k.shell.iter().zip(hs).enumerate() {
            let ket = format!("{nama} shell{i}");
            assert_eq!(s.label, hh["label"].as_str().unwrap(), "{ket} label");
            let m: String = s.mask.iter().map(|&b| if b != 0 { '1' } else { '0' }).collect();
            assert_eq!(m, hh["mask"].as_str().unwrap(), "{ket} mask");
            dekat(s.cutoff, &hh["cutoff"], &format!("{ket} cutoff"));
            st_sama(&s.st, &hh["st"], &ket);
            for (kk, v) in [("tot", &s.bangku.tot), ("ore", &s.bangku.ore), ("rv", &s.bangku.rv), ("pc", &s.bangku.pc), ("tb", &s.bangku.tb)] {
                for (z, x) in hh["bangku"][kk].as_array().unwrap().iter().enumerate() {
                    dekat(v[z], x, &format!("{ket} bangku.{kk}[{z}]"));
                }
            }
        }
        let hk = h["kandidat"].as_array().unwrap();
        assert_eq!(k.kandidat.len(), hk.len(), "{nama} kandidat");
        for (c, hh) in k.kandidat.iter().zip(hk) {
            dekat(c.rl, &hh["rl"], "kand rl");
            assert_eq!(c.komp as u64, hh["komp"].as_u64().unwrap());
            assert_eq!(c.sel as u64, hh["sel"].as_u64().unwrap());
            assert_eq!(c.tak_layak, hh["takLayak"].as_bool().unwrap());
            st_sama(&c.st, &hh["st"], "kand");
        }
        println!("LULUS {nama}: {} shell, {} kandidat, {} blok", k.shell.len(), k.kandidat.len(), g.nx * g.ny * g.nz);
    }
}
