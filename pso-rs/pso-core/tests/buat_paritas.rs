//! Paritas pembentukan model Rust vs HTML (kunci: tools/ekspor_buat.py).
use pso_core::{buat::*, bor::*, model::Grid, strdtm::*, tabel::baca_csv};
use serde_json::Value;
use std::io::Read;

fn kunci() -> Value {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/buat_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}
fn vf(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect() }
fn cmp(a: &[f64], b: &[f64], tol: f64, ket: &str) {
    assert_eq!(a.len(), b.len(), "{ket} panjang");
    let mut maks = 0f64;
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        if x.is_nan() && y.is_nan() { continue; }
        let d = (x - y).abs() / y.abs().max(1.0);
        maks = maks.max(d);
        assert!(d <= tol, "{ket}[{i}]: Rust {x} vs HTML {y}");
    }
}
fn bandingkan(m: &Grid, h: &Value, ket: &str) {
    for (k, v) in [("nx", m.nx as f64), ("ny", m.ny as f64), ("nz", m.nz as f64), ("dx", m.dx), ("dy", m.dy), ("dz", m.dz), ("x0", m.x0), ("y0", m.y0), ("z0", m.z0)] {
        assert!((v - h[k].as_f64().unwrap()).abs() < 1e-9, "{ket} {k}: {v} vs {}", h[k]);
    }
    cmp(&m.topo, &vf(&h["topo"]), 1e-9, &format!("{ket} topo"));
    match (&m.pit, h["pit"].is_null()) {
        (Some(p), false) => cmp(p, &vf(&h["pit"]), 1e-9, &format!("{ket} pit")),
        (None, true) => {}
        _ => panic!("{ket} pit ada/tidak"),
    }
    let g: Vec<f64> = m.grade.iter().map(|&x| x as f64).collect();
    cmp(&g, &vf(&h["grade"]), 1e-5, &format!("{ket} grade"));
    if let Some(f) = &m.frac { cmp(&f.iter().map(|&x| x as f64).collect::<Vec<_>>(), &vf(&h["frac"]), 1e-6, &format!("{ket} frac")); } else { assert!(h["frac"].is_null(), "{ket} frac"); }
    if let Some(f) = &m.dens { cmp(&f.iter().map(|&x| x as f64).collect::<Vec<_>>(), &vf(&h["dens"]), 1e-6, &format!("{ket} dens")); } else { assert!(h["dens"].is_null(), "{ket} dens"); }
    if let Some(pp) = m.pusat_pit { cmp(&pp, &vf(&h["pusatPit"]), 1e-9, &format!("{ket} pusatPit")); }
}

#[test]
fn sintetis_identik() {
    for (i, o) in kunci()["sintetis"].as_array().unwrap().iter().enumerate() {
        let p = Nilai(o["p"].clone());
        let mut m = model_sintetis(&p);
        lengkapi_topo_pit(&p, &mut m, &SumberPermukaan::default(), false).unwrap();
        bandingkan(&m, &o["M"], &format!("sintetis#{i}"));
    }
}

#[test]
fn csv_identik() {
    for (i, o) in kunci()["csv"].as_array().unwrap().iter().enumerate() {
        let p = Nilai(o["p"].clone());
        let (kolom, baris) = baca_csv(o["csv"].as_str().unwrap());
        let _ = kolom;
        let pt = |k: &str| -> Option<usize> { let s = o["p"]["peta"][k].as_str().unwrap(); if s.is_empty() { None } else { s.parse().ok() } };
        let pk = PetaKolom { x: pt("x").unwrap(), y: pt("y").unwrap(), z: pt("z").unwrap(), kadar: pt("kadar").unwrap(), dens: pt("dens"), frac: pt("frac") };
        let wil = if o["wil"].is_null() { None } else { Some(Bbox { x1: o["wil"]["x1"].as_f64().unwrap(), x2: o["wil"]["x2"].as_f64().unwrap(), y1: o["wil"]["y1"].as_f64().unwrap(), y2: o["wil"]["y2"].as_f64().unwrap() }) };
        let (mut m, _) = model_dari_csv(&p, &baris, &pk, wil, &p.s("modeTopo")).unwrap();
        lengkapi_topo_pit(&p, &mut m, &SumberPermukaan::default(), false).unwrap();
        bandingkan(&m, &o["M"], &format!("csv#{i}"));
    }
}

fn solid_dari(teks: &[Value]) -> Solid {
    let (nm, str_t, dtm_t) = (teks[0].as_str().unwrap(), teks[1].as_str().unwrap(), teks[2].as_str().unwrap());
    read_dtm(dtm_t.as_bytes(), &format!("{nm}.dtm"), &[(format!("{nm}.str"), str_t.as_bytes().to_vec())], true).unwrap()
}

#[test]
fn proyek_identik() {
    for (i, o) in kunci()["proyek"].as_array().unwrap().iter().enumerate() {
        let pv = &o["p"];
        let p = Nilai(pv.clone());
        let bp = BorPar { kolom_kadar: p.s("kolomKadar"), konvensi_dip: p.s("konvensiDip"), komposit: p.s("komposit"), panjang_komposit: p.f("panjangKomposit"), sisa_komposit: p.f("sisaKomposit"), vein_aktif: p.s("veinAktif") == "ya", cutoff_vein: p.f("cutoffVein") };
        let bor = |k: &str| -> Option<BorHasil> { let b = &o["bor"][k]; if b.is_null() { None } else { muat_bor(k, b["collar"].as_str(), None, b["assay"].as_str(), &bp).unwrap() } };
        let (gc, ex) = (bor("GC"), bor("EXP"));
        let wf = |k: &str| -> Vec<Solid> { o["wf"][k].as_array().unwrap().iter().map(|t| solid_dari(t.as_array().unwrap())).collect() };
        let (wf_gc, wf_exp) = (wf("GC"), wf("EXP"));
        let topo: Option<Vec<Solid>> = o["topo"].as_array().map(|t| vec![read_dtm(t[1].as_str().unwrap().as_bytes(), "topo.dtm", &[("topo.str".into(), t[0].as_str().unwrap().as_bytes().to_vec())], true).unwrap()]);
        let koridor = o["koridor"].as_str().map(|t| {
            let segs = read_str(t.as_bytes(), true).unwrap();
            let pj = |g: &Seg| g.pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
            let mut b = &segs[0];
            for s in &segs { if pj(s) > pj(b) { b = s; } }
            b.pts.iter().map(|q| [q[0], q[1]]).collect::<Vec<_>>()
        });
        let masuk = MasukanProyek { gc: gc.as_ref(), exp: ex.as_ref(), wf_gc: &wf_gc, wf_exp: &wf_exp, topo: topo.as_deref(), koridor };
        let h = model_proyek(&p, &masuk, &|_, _| {}).unwrap();
        let mut m = h.model;
        let sp = SumberPermukaan { dtm_topo: topo.as_deref().unwrap_or(&[]), ..Default::default() };
        lengkapi_topo_pit(&p, &mut m, &sp, true).unwrap();
        let ket = format!("proyek#{i}");
        bandingkan(&m, &o["M"], &ket);
        assert_eq!(h.lubang.len() as u64, o["M"]["nLubang"].as_u64().unwrap(), "{ket} lubang");
        assert_eq!(h.sampel.len() as u64, o["M"]["nSampel"].as_u64().unwrap(), "{ket} sampel");
        let hd = o["M"]["dom"].as_array().unwrap();
        assert_eq!(m.dom.len(), hd.len(), "{ket} domain");
        for (d, k) in m.dom.iter().zip(hd) {
            assert_eq!(d.nama, k["nama"].as_str().unwrap());
            cmp(&d.frac.as_ref().unwrap().iter().map(|&x| x as f64).collect::<Vec<_>>(), &vf(&k["frac"]), 1e-6, &format!("{ket}/{} frac", d.nama));
            cmp(&d.grade.iter().map(|&x| x as f64).collect::<Vec<_>>(), &vf(&k["grade"]), 1e-5, &format!("{ket}/{} grade", d.nama));
        }
    }
}
