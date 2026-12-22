//! Paritas pemodelan string penampang dengan HTML (`solid`, `msAutoUjung`, ekspor, `msSave`).
//! Acuan: tests/pemodelan_acuan.json (model sintetis, dibuat dari HTML lewat Playwright).
use oreworks::pemodelan::*;
use serde_json::Value as J;

fn acuan() -> J {
    serde_json::from_str(&std::fs::read_to_string("tests/pemodelan_acuan.json").unwrap()).unwrap()
}

fn bangun_semua(r: &J) -> Vec<(ModelS, Option<Solid>)> {
    let mut l: Vec<ModelS> = r["models"].as_array().unwrap().iter().map(|m| ModelS::dari(&m["inp"])).collect();
    let mut o = Vec::new();
    for i in 0..l.len() {
        let induk = l[i].par.and_then(|p| l.iter().find(|x| x.id == p).cloned());
        let s = solid(&mut l[i], induk.as_ref());
        o.push((l[i].clone(), s));
    }
    o
}

#[test]
fn solid_seperti_html() {
    let r = acuan();
    let hasil = bangun_semua(&r);
    for (m, (mm, s)) in r["models"].as_array().unwrap().iter().zip(&hasil) {
        let nm = m["inp"]["nm"].as_str().unwrap();
        let rr = &m["R"];
        let s = s.as_ref().unwrap();
        assert_eq!(s.ns as u64, rr["ns"].as_u64().unwrap(), "{nm} ns");
        assert_eq!((s.open as u64, s.nm as u64), (rr["open"].as_u64().unwrap(), rr["nm"].as_u64().unwrap()), "{nm} open/nm");
        let t: Vec<u64> = rr["t"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
        let t2: Vec<u64> = s.t.iter().flatten().map(|x| *x as u64).collect();
        assert_eq!(t2, t, "{nm} segitiga");
        let v: Vec<f64> = rr["v"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert_eq!(s.v.len() * 3, v.len(), "{nm} nv");
        for (a, b) in s.v.iter().flatten().zip(&v) {
            assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{nm} v {a} vs {b}");
        }
        let vol = rr["vol"].as_f64().unwrap();
        assert!((s.vol - vol).abs() <= 1e-9 * vol.abs().max(1.0), "{nm} vol {} vs {vol}", s.vol);
        // ujung sesudah solid (cabang: ujung otomatis)
        let af = &m["after"];
        for e in 0..2 {
            assert_eq!(mm.cap_e[e].as_deref(), af[format!("cap{e}")].as_str(), "{nm} cap{e}");
            assert_eq!(mm.capd_e[e], af[format!("capd{e}")].as_f64(), "{nm} capd{e}");
        }
        match &mm.cap_auto {
            None => assert!(af["capAuto"].is_null()),
            Some(c) => assert_eq!((c.e as i64, c.d, c.c.as_str()), (af["capAuto"]["e"].as_i64().unwrap(), af["capAuto"]["d"].as_f64().unwrap(), af["capAuto"]["c"].as_str().unwrap())),
        }
        let sx: Vec<bool> = mm.s.iter().map(|s| self_x(&s.pts)).collect();
        let sx0: Vec<bool> = m["selfX"].as_array().unwrap().iter().map(|x| x.as_bool().unwrap()).collect();
        assert_eq!(sx, sx0);
    }
}

#[test]
fn ekspor_seperti_html() {
    let r = acuan();
    let hasil = bangun_semua(&r);
    let dl = r["dl"].as_array().unwrap();
    let teks = |f: &str| dl.iter().find(|d| d["f"] == f).unwrap()["t"].as_str().unwrap().to_string();
    // tanggal di STR / DTM diambil dari acuan
    let tgl = teks("vein_a.str").lines().next().unwrap().split(',').nth(1).unwrap().to_string();
    for (id, nm) in [(1, "Vein_A"), (2, "Level_B"), (7, "Terus")] {
        let (m, s) = hasil.iter().find(|x| x.0.id == id).unwrap();
        let s = s.as_ref().unwrap();
        assert_eq!(obj(m, s), teks(&format!("{nm}.obj")), "{nm} obj");
        assert_eq!(dxf(m, s), teks(&format!("{nm}.dxf")), "{nm} dxf");
        assert_eq!(dxf_string(m), teks(&format!("{nm}_string.dxf")), "{nm} string dxf");
        let (a, b) = str_dtm(m, s, &tgl);
        let sn = nm.to_lowercase();
        assert_eq!(a, teks(&format!("{sn}.str")), "{nm} str");
        assert_eq!(b, teks(&format!("{sn}.dtm")), "{nm} dtm");
    }
    assert_eq!(sdate(2026, 12, 22), "22-Dec-26");
    assert_eq!(sdate(2027, 1, 5), "05-Jan-27");
}

#[test]
fn simpan_seperti_html() {
    let r = acuan();
    let hasil = bangun_semua(&r);
    let pm = Pemodelan { l: hasil.into_iter().map(|x| x.0).collect(), cur: r["save"]["cur"].as_i64() };
    assert_eq!(pm.json().unwrap(), r["save"]);
    // buka → simpan identik
    assert_eq!(Pemodelan::dari(&r["save"]).json().unwrap(), r["save"]);
    assert_eq!(Pemodelan::default().json(), None);
}
