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
    let pm = Pemodelan { l: hasil.into_iter().map(|x| x.0).collect(), cur: r["save"]["cur"].as_i64(), ..Default::default() };
    assert_eq!(pm.json().unwrap(), r["save"]);
    // buka → simpan identik
    assert_eq!(Pemodelan::dari(&r["save"]).json().unwrap(), r["save"]);
    assert_eq!(Pemodelan::default().json(), None);
}

/// boolean (pengganti Manifold): volume sama dengan Manifold HTML (acuan diambil sekali dari `MFB` di HTML)
#[test]
fn boolean_cabang_dan_potong_bidang() {
    let r = acuan();
    let hasil = bangun_semua(&r);
    let (m, s) = hasil.iter().find(|x| x.0.id == 5).unwrap();
    let (k, ks) = hasil.iter().find(|x| x.0.id == 6).unwrap();
    let l: Vec<ModelS> = hasil.iter().map(|x| x.0.clone()).collect();
    assert!(bool_perlu(m, &l));
    let kids = vec![(k.nm.clone(), ks.clone().unwrap())];
    let h = bool_run(m, s.as_ref().unwrap(), &kids, None, None);
    // Manifold: union 22135,810783 m³, 2 bagian (cabang tidak menyentuh induk)
    assert!((h.vol - 22135.810783001183).abs() < 1e-3, "{}", h.vol);
    assert_eq!(h.nb, 2);
    assert_eq!(h.pisah, vec!["Cabang".to_string()]);
    assert_eq!(h.bst, "union 2 solid · 2 bagian");
    // potong bidang n = (0,3; −0,5; 0,81) melalui (500000, 9100000, 252)
    let mut m2 = m.clone();
    let n = [0.3005867167052005, -0.5009778611753342, 0.8115841351040414];
    for (side, vol, nb) in [("atas", 10146.620881904195, 2), ("bawah", 11989.189664132002, 1)] {
        m2.clip_pl = Some(serde_json::json!({"sid": "1", "side": side}));
        // sisi atas: Manifold trimByPlane(n, off) — `bool_run` memakai n × (+1 atas / −1 bawah)
        let h = bool_run(&m2, s.as_ref().unwrap(), &kids, None, Some((n, [500000.0, 9100000.0, 252.0], "B1".into())));
        assert!((h.vol - vol).abs() < 1e-3, "{side} {}", h.vol);
        assert_eq!(h.nb, nb, "{side}");
        assert!(h.bst.contains(&format!("dipotong bidang B1 (sisi {side})")));
    }
}

/// potong topografi datar RL 250 = potong bidang horizontal (simpan sisi bawah)
#[test]
fn boolean_potong_topografi() {
    let r = acuan();
    let hasil = bangun_semua(&r);
    let (m, s) = hasil.iter().find(|x| x.0.id == 5).unwrap();
    let s = s.as_ref().unwrap();
    // TIN datar 2 segitiga menutupi solid
    let (x0, x1, y0, y1) = (499900.0, 500100.0, 9099900.0, 9100100.0);
    let tin = oreworks::tin::Tin { x: vec![x0, x1, x1, x0], y: vec![y0, y0, y1, y1], z: vec![250.0; 4], t: vec![0, 1, 2, 0, 2, 3], z0: 250.0, z1: 250.0, dimask: false };
    let mut m2 = m.clone();
    m2.clip_topo = true;
    let h = bool_run(&m2, s, &[], Some(&tin), None);
    let mut m3 = m.clone();
    m3.clip_pl = Some(serde_json::json!({"sid": "1"}));
    let h2 = bool_run(&m3, s, &[], None, Some(([0.0, 0.0, 1.0], [0.0, 0.0, 250.0], "datar".into())));
    assert!(h.vol > 1000.0 && h.vol < s.vol, "{} {} {}", h.vol, h2.vol, h.bst);
    assert!((h.vol - h2.vol).abs() < 1e-3, "{} vs {}", h.vol, h2.vol);
    assert_eq!(h.bst, "dipotong topografi · 1 bagian");
    // tanpa topografi
    assert!(bool_run(&m2, s, &[], None, None).bst.starts_with("topografi aktif tidak ada"));
}

/// simpan → buka: bagian `pemodelan` + wireframe solid (`ms`) kembali utuh
#[test]
fn simpan_buka_project() {
    use oreworks::simpan::{buat_owproj, simpan_owproj, Tambal};
    let r = acuan();
    let hasil = bangun_semua(&r);
    let mut pm = Pemodelan { l: hasil.iter().map(|x| x.0.clone()).collect(), cur: Some(2), ..Default::default() };
    pm.l[0].s[0].a = Some(1);
    let (m, s) = &hasil[0];
    let s = s.as_ref().unwrap();
    let w = oreworks::model::Wireframe {
        nm: m.nm.clone(), on: true, warna: [0xd8, 0x1b, 0x60], opasitas: 0.55,
        v: s.v.iter().flatten().copied().collect(), t: s.t.iter().flatten().copied().collect(),
        dom: Some(m.nm.clone()), use_dom: None, dihapus: false, ganti: 0, ms: Some(m.id), im: None,
    };
    let dir = std::env::temp_dir().join(format!("owrs_ms_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let berkas = dir.join("ms.owproj");
    let _ = std::fs::remove_file(&berkas);
    buat_owproj(&berkas, "ms", [0.0; 3], "2026-12-22T00:00:00.000Z", "Ore Works (uji)").unwrap();
    let t = vec![Tambal::Ganti { bagian: "pemodelan", nilai: pm.json().unwrap() }, Tambal::Tambah { bagian: "wireframe", nilai: oreworks::wireframe::json_wireframe(&w) }];
    simpan_owproj(&berkas, &berkas, &t).unwrap();
    let p = oreworks::model::Project::buka(&berkas).unwrap();
    // `capAuto` tidak ikut disimpan (msSave): dihitung ulang saat solid dibangun
    let mut harap = pm.clone();
    harap.l.iter_mut().for_each(|m| m.cap_auto = None);
    assert_eq!(p.lap.pemodelan, harap);
    assert_eq!(p.wireframe.len(), 1);
    assert_eq!(p.wireframe[0].ms, Some(m.id));
    assert_eq!(p.wireframe[0].t, w.t);
    std::fs::remove_dir_all(&dir).ok();
}

/// regresi: blok `pemodelan` juga memuat `implisit` / `strata` (Studio Implisit HTML); mengubah solid string lalu
/// menyimpan tidak boleh membuang kunci itu (dulu `Pemodelan` hanya membawa `L` / `cur`).
#[test]
fn pemodelan_pertahankan_implisit_strata() {
    let j = serde_json::json!({
        "L": [{"id": 1, "nm": "Solid 1", "col": "#d81b60", "den": 2.6, "m": "v", "az": 90, "E": 1000, "N": 2000, "S": []}],
        "cur": 1,
        "implisit": {"v": 2, "doms": [{"id": 1, "nm": "Vein_1", "col": "#d81b60", "p": {}, "vis": true}], "flags": {"DH01": [[1.0, 3.5, 1]]}, "nid": 2, "sid": 1, "act": 1},
        "strata": {"kol": "LITO", "L": [{"kode": "LIM"}], "o": {"cell": 5}}
    });
    let mut pm = Pemodelan::dari(&j);
    pm.l[0].nm = "Solid diubah".into();
    let o = pm.json().unwrap();
    assert_eq!(o["implisit"], j["implisit"]);
    assert_eq!(o["strata"], j["strata"]);
    assert_eq!(o["L"][0]["nm"], "Solid diubah");
    // tanpa solid string: blok tetap ditulis bila ada implisit
    let mut pm2 = pm.clone();
    pm2.l.clear();
    let o2 = pm2.json().unwrap();
    assert!(o2.get("L").is_none());
    assert_eq!(o2["implisit"], j["implisit"]);
}
