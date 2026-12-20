//! Paritas impor data (tabel, bor, raster, titik permukaan) Rust vs HTML (kunci: tools/ekspor_data.py).
use pso_core::{bor::*, permukaan::*, tabel::*};
use serde_json::Value;
use std::io::Read;

fn kunci() -> Value {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/data_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}
fn vf(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect() }
fn dekat(a: &[f64], b: &[f64], tol: f64, ket: &str) {
    assert_eq!(a.len(), b.len(), "{ket} panjang");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        assert!((x.is_nan() && y.is_nan()) || x == y || (x - y).abs() <= tol * y.abs().max(1.0), "{ket}[{i}]: Rust {x} vs HTML {y}");
    }
}

#[test]
fn tabel_identik() {
    for o in kunci()["tabel"].as_array().unwrap() {
        let t = o["t"].as_str().unwrap();
        let (kolom, baris) = baca_csv(t);
        let hk: Vec<&str> = o["csv"]["kolom"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        assert_eq!(kolom, hk);
        let hb = o["csv"]["baris"].as_array().unwrap();
        assert_eq!(baris.len(), hb.len());
        for (r, h) in baris.iter().zip(hb) {
            let h: Vec<f64> = h.as_array().unwrap().iter().map(|x| match x { Value::String(s) if s == "NaN" => f64::NAN, Value::String(_) => f64::INFINITY, v => v.as_f64().unwrap() }).collect();
            dekat(r, &h, 0.0, "csv");
        }
        let (k2, b2) = baca_tabel(t);
        assert_eq!(k2, hk);
        let hb2: Vec<Vec<String>> = o["tab"]["baris"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()).collect();
        assert_eq!(b2, hb2);
    }
}

#[test]
fn bor_identik() {
    let k = kunci();
    let t = &k["borTeks"];
    for o in k["bor"].as_array().unwrap() {
        let p = &o["p"];
        let bp = BorPar {
            kolom_kadar: p["kolomKadar"].as_str().unwrap().into(), konvensi_dip: p["konvensiDip"].as_str().unwrap().into(),
            komposit: p["komposit"].as_str().unwrap().into(), panjang_komposit: p["panjangKomposit"].as_f64().unwrap(), sisa_komposit: p["sisaKomposit"].as_f64().unwrap(),
            vein_aktif: p["veinAktif"].as_str() == Some("ya"), cutoff_vein: p["cutoffVein"].as_f64().unwrap(),
        };
        let sv = if o["survey"].as_bool().unwrap() { Some(t["survey"].as_str().unwrap()) } else { None };
        let h = muat_bor("T", Some(t["collar"].as_str().unwrap()), sv, Some(t["assay"].as_str().unwrap()), &bp).unwrap().unwrap();
        let ket = format!("bor {p}");
        assert_eq!(h.lubang.len(), o["lubang"].as_array().unwrap().len());
        for (l, hl) in h.lubang.iter().zip(o["lubang"].as_array().unwrap()) {
            assert_eq!(l.id, hl["id"].as_str().unwrap());
            dekat(&[l.x, l.y, l.z], &[hl["x"].as_f64().unwrap(), hl["y"].as_f64().unwrap(), hl["z"].as_f64().unwrap()], 0.0, "collar");
        }
        dekat(&h.sampel, &vf(&o["sampel"]), 1e-9, &format!("{ket} sampel"));
        dekat(&h.intercept, &vf(&o["intercept"]), 1e-9, &format!("{ket} intercept"));
    }
}

#[test]
fn raster_dan_titik_identik() {
    let k = kunci();
    let r = &k["raster"];
    let g = |m: &Value| GridXY { nx: m["nx"].as_u64().unwrap() as usize, ny: m["ny"].as_u64().unwrap() as usize, x0: m["x0"].as_f64().unwrap(), y0: m["y0"].as_f64().unwrap(), dx: m["dx"].as_f64().unwrap(), dy: m["dy"].as_f64().unwrap() };
    let v = vf(&r["v"]);
    let t: Vec<u32> = r["t"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect();
    let z = raster_permukaan(&g(&r["M"]), &[(&v, &t)]);
    dekat(&z, &vf(&r["z"]), 1e-12, "raster");
    let ti = &k["titik"];
    let z = permukaan_dari_titik(&g(&ti["M"]), ti["csv"].as_str().unwrap()).unwrap();
    dekat(&z, &vf(&ti["z"]), 1e-12, "titik");
}
