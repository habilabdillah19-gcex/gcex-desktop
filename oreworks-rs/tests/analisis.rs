//! Tahap 5g: Analisis (`anIcp` wireframe, `ogCalc`, ringkasan) terhadap HTML 0.40.2.
//! Project sintetis dibuat di sini (lubang fiktif + dua wireframe vein miring). `OW_UJI_TULIS=<dir>` menyalin
//! project ke `<dir>/analisis.owproj` untuk skrip acuan HTML (scratchpad `acuan_analisis.js`).
use oreworks::analisis::*;
use oreworks::bor::{ds_build, rapikan, Berkas, FmKonteks, KpKonteks};
use oreworks::model::{Project, Wireframe};
use oreworks::simpan::{buat_owproj, simpan_owproj, Tambal};
use serde_json::Value as J;
use std::collections::HashMap;

struct Acak(u64);
impl Acak {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// parallelepiped miring: alas di RL z0, bergeser `geser` m ke timur per meter turun
fn vein(e0: f64, n0: f64, z0: f64, panjang: f64, tebal: f64, tinggi: f64, geser: f64) -> (Vec<f64>, Vec<u32>) {
    let mut v = Vec::new();
    for dz in [0.0, tinggi] {
        for (a, b) in [(0.0, 0.0), (tebal, 0.0), (tebal, panjang), (0.0, panjang)] {
            v.extend([e0 + a + geser * dz, n0 + b, z0 - dz]);
        }
    }
    let t = vec![0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7];
    (v, t)
}

fn project() -> std::path::PathBuf {
    let mut a = Acak(11);
    let (mut col, mut sur, mut asy) = (String::from("Hole_ID,East,North,RL,Depth\n"), String::from("Hole_ID,Depth,Dip,Azimuth\n"), String::from("Hole_ID,From,To,Au,Ag_ppm,Cu_ppm,SxS\n"));
    let mut geo = String::from("Hole_ID,From,To,Lith\n");
    for i in 0..60 {
        let (gc, id) = if i % 3 == 0 { (false, format!("PDH{i:03}")) } else { (true, format!("GC_300_{i:03}")) };
        let e = 500000.0 + (i % 6) as f64 * 12.0 + (a.f() * 4.0).round();
        let n = 9100000.0 + (i / 6) as f64 * 8.0 + (a.f() * 4.0).round();
        let rl = 300.0 + (a.f() * 6.0).round();
        let dep = if gc { 40.0 + (a.f() * 20.0).round() } else { 90.0 + (a.f() * 30.0).round() };
        col += &format!("{id},{e},{n},{rl},{dep}\n");
        let dip = if i % 4 == 0 { -90.0 } else { -60.0 - (a.f() * 20.0).round() };
        let az = [90.0, 270.0, 100.0, 80.0][i % 4];
        sur += &format!("{id},0,{dip},{az}\n{id},{dep},{},{az}\n", dip + 2.0);
        let mut f = 0.0;
        while f < dep {
            let t = (f + 1.0 + (a.f() * 2.0).round()).min(dep);
            let au = if a.f() < 0.1 { "".to_string() } else { format!("{}", (a.f() * a.f() * 6.0 * 100.0).round() / 100.0) };
            let ag = if a.f() < 0.15 { "".to_string() } else { format!("{}", (a.f() * 40.0 * 10.0).round() / 10.0) };
            // SxS sintetis: naik dengan kedalaman; sebagian lubang tanpa SxS, sebagian sulfida sejak atas
            let sx = if i % 7 == 3 { String::new() } else { format!("{}", ((f * f / 500.0 + (i % 5) as f64 * 0.07 + if i % 10 == 0 { 1.2 } else { 0.0 }) * 100.0).round() / 100.0) };
            asy += &format!("{id},{f},{t},{au},{ag},{},{sx}\n", (a.f() * 500.0).round());
            f = t;
        }
    }
    {
        let mut a2 = Acak(5);
        for l in col.lines().skip(1) {
            let id = l.split(',').next().unwrap();
            let dep: f64 = l.split(',').nth(4).unwrap().parse().unwrap();
            let mut f = 0.0;
            while f < dep {
                let t = (f + 3.0 + (a2.f() * 6.0).round()).min(dep);
                let k = ["AND", "QVN", "QVN", "MVN", "DAC", "", "NA"][(a2.f() * 7.0) as usize];
                geo += &format!("{id},{f},{t},{k}\n");
                f = t;
            }
        }
    }
    let b = |n: &str, t: &str, k: &str| Berkas { name: n.into(), txt: t.into(), kind: k.into(), au: None, tb: None };
    let fs = [b("collar.csv", &col, "collar"), b("survey.csv", &sur, "survey"), b("assay.csv", &asy, "assay"), b("geologi.csv", &geo, "geo")];
    let (d, o) = ds_build(&fs, "uji", "upsert", "auto", None, &HashMap::new());
    let kp = KpKonteks { list: vec![("gc".into(), "GC".into(), "GC".into(), false), ("eks".into(), "Eksplorasi".into(), "EKS".into(), false)], atur: vec![], n: 1, pil: None };
    let fm = FmKonteks { els: vec!["Au_ppm".into()], ada: Default::default(), o };
    let mut kp = kp;
    let r = rapikan(d, &mut kp, &fm);
    let dir = std::env::temp_dir().join(format!("owrs_an_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let berkas = dir.join(format!("analisis_{}.owproj", N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    let _ = std::fs::remove_file(&berkas);
    buat_owproj(&berkas, "analisis", [0.0; 3], "2026-12-22T00:00:00.000Z", "Ore Works (uji)").unwrap();
    let oj = serde_json::json!(o.map(|x| x as i64));
    let mut t = vec![Tambal::Ganti { bagian: "origin", nilai: oj.clone() }, Tambal::Info { k: "origin", v: oj.to_string() }, Tambal::Tambah { bagian: "dataset", nilai: r.simpan.clone() }];
    for (nm, dom, (v, tt)) in [
        ("vein_a.obj", "Vein A", vein(500010.0, 9099990.0, 292.0, 100.0, 8.0, 45.0, 0.3)),
        ("vein_b.obj", "Vein B", vein(500020.0, 9099995.0, 290.0, 90.0, 5.0, 50.0, 0.3)),
        ("vein_c.obj", "Vein A", vein(500058.0, 9100030.0, 275.0, 40.0, 3.0, 30.0, 0.0)),
    ] {
        let w = Wireframe { nm: nm.into(), on: true, warna: [200, 60, 60], opasitas: 0.5, v, t: tt, dom: Some(dom.into()), use_dom: None, dihapus: false, ganti: 0, ms: None, im: None };
        let mut j = oreworks::wireframe::json_wireframe(&w);
        j["dom"] = J::String(dom.into());
        t.push(Tambal::Tambah { bagian: "wireframe", nilai: j });
    }
    simpan_owproj(&berkas, &berkas, &t).unwrap();
    if let Ok(d) = std::env::var("OW_UJI_TULIS") {
        std::fs::copy(&berkas, std::path::Path::new(&d).join("analisis.owproj")).unwrap();
    }
    berkas
}

fn hitung(p: &Project) -> (Vec<(String, Vec<Icp>)>, HasilOg, Vec<LubangA>) {
    let hs: Vec<LubangA> = oreworks::ekspor::lubang_aktif(p, &|_| true).iter().map(|(h, _)| LubangA::dari(h, h.au.clone())).collect();
    let wf: Vec<WfDom> = p
        .wireframe
        .iter()
        .map(|w| WfDom::baru(w.dom.clone().unwrap_or_else(|| w.nm.clone()), w.v.clone(), w.t.clone()))
        .collect();
    let ic = icp_wf(&hs, &wf, p.origin);
    let og = og_calc(&hs, &ic, p.origin, 15.0, 3.0, false);
    (ic, og, hs)
}

fn dekat(a: f64, b: &J, k: &str) {
    let b = b.as_f64().unwrap_or(f64::NAN);
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1.0) || (a.is_nan() && b.is_nan()), "{k}: {a} vs {b}");
}

#[test]
fn intercept_dan_geometri_seperti_html() {
    let berkas = project();
    let p = Project::buka(&berkas).unwrap();
    let (ic, og, _) = hitung(&p);
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/analisis_acuan.json").unwrap()).unwrap();
    // anIcp
    let ri = r["icp"].as_array().unwrap();
    assert_eq!(ic.len(), ri.len());
    for ((id, l), h) in ic.iter().zip(ri) {
        assert_eq!(id, h[0].as_str().unwrap());
        let hl = h[1].as_array().unwrap();
        assert_eq!(l.len(), hl.len(), "{id}");
        for (q, x) in l.iter().zip(hl) {
            assert_eq!(q.d, x["d"].as_str().unwrap());
            dekat(q.f, &x["f"], "f");
            dekat(q.t, &x["t"], "t");
        }
    }
    // OG.X
    let rx = r["X"].as_array().unwrap();
    assert_eq!(og.x.len(), rx.len());
    assert!(og.x.len() > 20, "intercept terlalu sedikit: {}", og.x.len());
    for (q, x) in og.x.iter().zip(rx) {
        assert_eq!(q.id, x["id"].as_str().unwrap());
        assert_eq!(q.d, x["d"].as_str().unwrap());
        for (a, k) in [(q.f, "f"), (q.t, "t"), (q.l, "L"), (q.au, "au"), (q.e, "E"), (q.n, "N"), (q.z, "Z"), (q.tt, "T"), (q.gt, "gt"), (q.s, "s")] {
            dekat(a, &x[k], k);
        }
    }
    let rz = r["zones"].as_array().unwrap();
    assert_eq!(og.zones.len(), rz.len());
    for (z, x) in og.zones.iter().zip(rz) {
        assert_eq!(z.doms, x["doms"].as_str().unwrap());
        assert_eq!(z.nd as u64, x["nd"].as_u64().unwrap());
        dekat(z.gt, &x["gt"], "zgt");
        dekat(z.l, &x["L"], "zL");
    }
    assert_eq!(og.doms, r["doms"].as_array().unwrap().iter().map(|d| d.as_str().unwrap().to_string()).collect::<Vec<_>>());
    assert!(og.zones.iter().any(|z| z.nd >= 2), "tidak ada pertemuan vein");
    // ekspor CSV identik
    assert_eq!(csv_intercept(&og.x), r["csv"].as_str().unwrap());
    // Ringkasan: angka tabel
    let rs = r["sum"].as_array().unwrap();
    for ((d, v), x) in ringkasan(&og, 0.6).iter().zip(rs) {
        assert_eq!(d, x[0].as_str().unwrap());
        for (k, a) in v.iter().enumerate() {
            dekat(*a, &x[k + 1], "sum");
        }
    }
}

#[test]
fn icp_geo_menimpa_dan_menggabung() {
    let mut out = vec![("A".to_string(), vec![Icp { d: "W".into(), f: 0.0, t: 1.0 }])];
    let geo = vec![
        ("A".to_string(), vec![(0.0, 1.0, "QV".to_string()), (1.2, 2.0, "QV".into()), (2.0, 3.0, "NA".into()), (3.0, 4.0, "QV".into())]),
        ("B".to_string(), vec![(0.0, 1.0, "x".to_string())]),
    ];
    let n = icp_geo(&mut out, &|id| id != "B", &geo, "0; -; NA");
    assert_eq!(n, 1);
    assert_eq!(out[0].1, vec![Icp { d: "QV".into(), f: 0.0, t: 2.0 }, Icp { d: "QV".into(), f: 3.0, t: 4.0 }]);
    assert_eq!(sc_nice(100.0), 20.0);
    assert_eq!(med(&[3.0, 1.0, 2.0, 10.0]), 2.5);
}


#[test]
fn pertemuan_dan_belum_teruji_seperti_html() {
    let p = Project::buka(&project()).unwrap();
    let (ic, _, hs) = hitung(&p);
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/analisis_acuan.json").unwrap()).unwrap();
    let j = jun(&hs, &ic, 3.0, 1.0);
    let rj = &r["jun"];
    assert!(!j.is_empty());
    assert_eq!(j.len(), rj["gt"].as_array().unwrap().len());
    for (k, q) in j.iter().enumerate() {
        dekat(q.gt, &rj["gt"][k], "gt");
        assert_eq!(q.id, rj["ids"][k].as_str().unwrap());
        assert_eq!(q.info, rj["info"][k].as_str().unwrap());
    }
    let dasar: Vec<[f64; 3]> = hs.iter().filter(|h| h.src == "GC").map(|h| { let q = h.p[h.p.len() - 1]; [q[0] / 10.0 + p.origin[0], q[1] / 10.0 + p.origin[1], q[2] / 10.0 + p.origin[2]] }).collect();
    let u = ParamUt { az: 15.0, dip: 70.0, rlt: 200.0, bw: 20.0, mn: 2, stat: "med".into() };
    let (pos, idx, nb) = ut_lembar(&dasar, &u);
    let ru = &r["ut"];
    assert_eq!(idx, ru["idx"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect::<Vec<_>>());
    assert_eq!(pos.len(), ru["pos"].as_array().unwrap().len());
    for (a, b) in pos.iter().zip(ru["pos"].as_array().unwrap()) {
        for k in 0..3 {
            assert!((a[k] - b[k].as_f64().unwrap()).abs() < 2e-3, "{a:?} vs {b}");
        }
    }
    assert!(r["anw"].as_str().unwrap().contains(&format!("belum teruji: {nb} bin dari {} lubang GC", dasar.len())));
    let (pos25, _, _) = ut_lembar(&dasar, &ParamUt { stat: "p25".into(), ..u });
    assert_eq!(pos25.len() * 3, r["ut25"].as_u64().unwrap() as usize);
}

#[test]
fn envelope_seperti_html() {
    let p = Project::buka(&project()).unwrap();
    let (ic, _, hs) = hitung(&p);
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/analisis_acuan.json").unwrap()).unwrap();
    let e = env_run(&hs, &ic, &ParamEnv::default());
    let re = r["env"].as_array().unwrap();
    assert_eq!(e.len(), re.len());
    for (a, b) in e.iter().zip(re) {
        assert_eq!(a.dom, b["dom"].as_str().unwrap());
        assert_eq!(a.t, b["t"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect::<Vec<_>>());
        let bp = b["p"].as_array().unwrap();
        assert_eq!(a.p.len(), bp.len());
        for (x, y) in a.p.iter().zip(bp) {
            assert!((x - y.as_f64().unwrap()).abs() < 1e-6, "{x} vs {y}");
        }
        for (x, y) in a.au.iter().zip(b["au"].as_array().unwrap()) {
            assert!((x - y.as_f64().unwrap()).abs() < 1e-9);
        }
    }
    let e2 = env_run(&hs, &ic, &ParamEnv { gt: 2.0, grid: 3.0, jangkau: 30.0, min: 5.0 });
    for (a, b) in e2.iter().zip(r["env2"].as_array().unwrap()) {
        assert_eq!(a.p.len() as u64, b["np"].as_u64().unwrap(), "{}", a.dom);
        assert_eq!(a.t.len() as u64, b["nt"].as_u64().unwrap());
        let sp: f64 = a.p.iter().sum();
        assert!((sp - b["sp"].as_f64().unwrap()).abs() < 1e-3 * sp.abs().max(1.0));
    }
}


#[test]
fn profil_vertikal_seperti_html() {
    let p = Project::buka(&project()).unwrap();
    let (ic, _, hs) = hitung(&p);
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/analisis_acuan.json").unwrap()).unwrap();
    let on = |_| true;
    let ga = oreworks::ekspor::interval_aktif(&p, &on, |d| &d.geo);
    let aa = oreworks::ekspor::interval_aktif(&p, &on, |d| &d.ael);
    let mut els = vec!["Au".to_string()];
    let mut gcols: Vec<String> = Vec::new();
    for d in &p.dataset {
        els.extend(d.acols.iter().filter(|c| !kolom_au(c) && !els.contains(c)).cloned().collect::<Vec<_>>());
        gcols.extend(d.gcols.iter().cloned());
    }
    let s = pv_def(&els, &gcols, None, &ga);
    let gm: HashMap<&str, &Vec<oreworks::model::Iv>> = ga.iter().cloned().collect();
    let am: HashMap<&str, &Vec<oreworks::model::Iv>> = aa.iter().cloned().collect();
    let cek = |x: &HasilPv, y: &J| {
        assert_eq!(x.k, y["K"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect::<Vec<_>>());
        assert_eq!(x.n, y["n"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect::<Vec<_>>());
        for (a, b) in x.v.iter().zip(y["V"].as_array().unwrap()) {
            for (u, w) in a.iter().zip(b.as_array().unwrap()) {
                dekat(*u, w, "pv");
            }
        }
    };
    for y in r["pvs"].as_array().unwrap() {
        let sj: Vec<J> = y["PVC"].as_array().unwrap().clone();
        assert_eq!(s.len(), sj.len());
        for (a, b) in s.iter().zip(&sj) {
            assert_eq!(a.t, b["t"].as_str().unwrap());
            assert_eq!(a.label().is_empty(), false);
            if a.t == "cat" {
                assert_eq!(a.c, b["c"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>());
            } else {
                assert_eq!(a.a, b["a"].as_str().unwrap());
            }
        }
        let x = pv_calc(&hs, &ic, &am, &gm, &s, y["d"].as_str().unwrap(), y["bw"].as_f64().unwrap(), y["mn"].as_f64().unwrap(), p.origin, None);
        assert_eq!(x.ns as u64, y["nS"].as_u64().unwrap());
        cek(&x, y);
    }
    let x = pv_calc(&hs, &ic, &am, &gm, &s, "*", 10.0, 2.0, p.origin, Some(&|_, _| f64::NAN));
    cek(&x, &r["pvdt"]);
    let c = csv_pv(&x, &s);
    assert!(c.starts_with("Kedalaman_dari,Kedalaman_sampai,n,Au,Ag_ppm / Au,"));
}

#[test]
fn dashboard_geokimia_seperti_html() {
    use oreworks::geokimia::*;
    let p = Project::buka(&project()).unwrap();
    let (ic, og, hs) = hitung(&p);
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/geokimia_acuan.json").unwrap()).unwrap();
    let on = |_| true;
    let ga = oreworks::ekspor::interval_aktif(&p, &on, |d| &d.geo);
    let aa = oreworks::ekspor::interval_aktif(&p, &on, |d| &d.ael);
    let gm: HashMap<&str, &Vec<oreworks::model::Iv>> = ga.iter().cloned().collect();
    let am: HashMap<&str, &Vec<oreworks::model::Iv>> = aa.iter().cloned().collect();
    let icm: HashMap<String, Vec<Icp>> = ic.iter().cloned().collect();
    let gcat: Vec<(String, String)> = p.dataset.iter().flat_map(|d| d.gcat.clone()).collect();
    let lg: Vec<LubangGd> = hs.iter().map(|h| LubangGd { h, fm: false }).collect();
    let s = |v: &J| v.as_str().unwrap_or("").to_string();
    let nums = |v: &J| v.as_array().unwrap().clone();
    for y in r.as_array().unwrap() {
        let cf = &y["cf"];
        let px = ParamOx { src: s(&cf["oxSrc"]), col: s(&cf["oxCol"]), a: cf["oxA"].as_f64(), b: cf["oxB"].as_f64(), fill: cf["oxFill"].as_bool().unwrap_or(false) };
        let c = data(&lg, &am, &gm, &icm, &gcat, &[], p.origin, &|_, _| f64::NAN, &px);
        let mut g = Gd::default();
        g.rapikan(&c);
        let o = cf.as_object().unwrap();
        for (k, v) in o {
            match k.as_str() {
                "oxSrc" | "oxCol" | "oxA" | "oxB" | "oxFill" => {}
                "w" => g.w = v.as_bool().unwrap(),
                "dl" => g.dl = v.as_bool().unwrap(),
                "log" => g.log = v.as_bool().unwrap(),
                "cdl" => g.cdl = v.as_bool().unwrap(),
                "src" => g.src = s(v),
                "pvS" => g.pv_s = s(v),
                "pvAx" => g.pv_dt = s(v) == "dt",
                "pvB" => g.pv_b = v.as_f64().unwrap(),
                "bm" => g.bm = s(v),
                "kGrp" => g.k_grp = s(v),
                "sumBy" => g.sum_by = s(v),
                "sumV" => g.sum_v = s(v),
                "bench" => g.bench = s(v),
                "dom" => g.dom = s(v),
                "sc" => g.sc = s(v),
                "sx" => g.sx = s(v),
                "sy" => g.sy = s(v),
                "bEl" => g.b_el = s(v),
                "pvR" => g.pv_r = Some(nums(v).iter().map(s).collect()),
                "pvE" => g.pv_e = Some(nums(v).iter().map(s).collect()),
                k => panic!("cf {k}"),
            }
        }
        g.rapikan(&c);
        let el = c.el_nama();
        assert_eq!(el, nums(&y["EL"]).iter().map(s).collect::<Vec<_>>());
        assert_eq!(c.g_lith, s(&y["G"]["lith"]));
        assert_eq!(c.g_alt, s(&y["G"]["alt"]));
        assert_eq!(c.g_vein, s(&y["G"]["vein"]));
        assert_eq!(c.sx.map(|i| c.nama[i].clone()).unwrap_or_default(), s(&y["SX"]));
        for (i, &e) in c.el.iter().enumerate() {
            dekat(c.dl[e], &y["dl"][i], "dl");
            let d = &y["dlc"][i];
            if d.is_null() { assert!(c.dlc[e] == f64::NEG_INFINITY) } else { dekat(c.dlc[e], d, "dlc") }
        }
        assert_eq!(c.benches, nums(&y["benches"]).iter().map(|v| v.as_i64().unwrap()).collect::<Vec<_>>());
        assert_eq!(c.doms, nums(&y["doms"]).iter().map(s).collect::<Vec<_>>());
        assert_eq!(c.s.len() as u64, y["nS"].as_u64().unwrap());
        for (q, w) in c.s.iter().zip(nums(&y["S"])) {
            assert_eq!(q.id, s(&w[0]));
            assert_eq!(q.src, s(&w[1]));
            for (k, x) in [q.f, q.t, q.e, q.n, q.z, q.dt].iter().enumerate() {
                dekat(*x, &w[[2, 3, 4, 5, 6, 7][k]], "S");
            }
            assert_eq!(q.dom, s(&w[8]));
            assert_eq!(q.bench, w[9].as_i64());
            assert_eq!(q.ox, s(&w[10]), "{}", q.id);
            for (i, &e) in c.el.iter().enumerate() {
                let v = &w[11 + i];
                if v.is_null() { assert!(q.v[e].is_nan()) } else { dekat(q.v[e], v, "v") }
            }
        }
        let rr = saring(&c, &g);
        assert_eq!(rr, nums(&y["R"]).iter().map(|v| v.as_u64().unwrap() as usize).collect::<Vec<_>>());
        let ox = nums(&y["OX"]);
        assert_eq!(c.ox.len(), ox.len());
        for (a, b) in c.ox.iter().zip(&ox) {
            assert_eq!(a.id, s(&b["id"]));
            assert_eq!(a.n as u64, b["n"].as_u64().unwrap());
            assert_eq!(a.no_ox, b["noOx"].as_bool().unwrap());
            for (x, k) in [(a.bo, "bo"), (a.e, "E"), (a.nn, "N"), (a.cz, "cz"), (a.surf, "surf"), (a.dbo, "dbo")] {
                dekat(x, &b[k], k);
            }
            assert_eq!(a.ts.is_some(), !b["ts"].is_null());
            if let Some(t) = a.ts {
                dekat(t, &b["ts"], "ts");
                dekat(a.dts.unwrap(), &b["dts"], "dts");
                dekat(a.pt.unwrap()[2], &b["pt"][2], "pt");
            }
            for j in 0..3 {
                dekat(a.pb[j], &b["pb"][j], "pb");
                dekat(a.pe[j], &b["pe"][j], "pe");
            }
        }
        let gd = &y["GD"];
        assert_eq!((g.grp.as_str(), g.k_grp.as_str(), g.sc.as_str(), g.sx.as_str(), g.sy.as_str()), (gd["grp"].as_str().unwrap(), gd["kGrp"].as_str().unwrap(), gd["sc"].as_str().unwrap(), gd["sx"].as_str().unwrap(), gd["sy"].as_str().unwrap()));
        assert_eq!((g.b_el.as_str(), g.k_el.as_str(), g.sum_el.as_str(), g.x_el.as_str()), (gd["bEl"].as_str().unwrap(), gd["kEl"].as_str().unwrap(), gd["sumEl"].as_str().unwrap(), gd["xEl"].as_str().unwrap()));
        assert_eq!(g.pv_e.clone().unwrap(), nums(&gd["pvE"]).iter().map(s).collect::<Vec<_>>());
        let rt = rasio(&el, &g.cr);
        assert_eq!(rt.iter().map(|x| x.k.clone()).collect::<Vec<_>>(), nums(&y["RT"]).iter().map(s).collect::<Vec<_>>());
        let cek_st = |a: &Stat, b: &J| {
            assert_eq!(a.n as u64, b["n"].as_u64().unwrap());
            for k in ["min", "p025", "p25", "med", "p75", "p975", "max", "mean", "sd", "cv"] {
                dekat(a.ambil(k), &b[k], k);
            }
            dekat(a.l, &b["L"], "L");
        };
        let mut st = Vec::new();
        for (i, &e) in c.el.iter().enumerate() {
            let a = stat_v(&nilai(&c, &rr, e, &g));
            let b = &y["ST"][i][1];
            assert_eq!(a.is_some(), !b.is_null());
            if let Some(a) = a {
                cek_st(&a, b);
                st.push((el[i].clone(), a));
            }
        }
        assert_eq!(csv_stat(&st), s(&y["csvStat"]));
        if !c.ox.is_empty() {
            assert_eq!(csv_ox(&c.ox), s(&y["csvOx"]));
        }
        for (i, &a) in c.el.iter().take(10).enumerate() {
            for (j, &b) in c.el.iter().take(10).enumerate() {
                let (x, n) = spearman(&c, &rr, a, b, g.cdl);
                let w = &y["SP"][i][j];
                assert_eq!(n as u64, w[1].as_u64().unwrap());
                if w[0].is_null() { assert!(x.is_nan()) } else { dekat(x, &w[0], "sp") }
            }
        }
        let (bands, ser) = pv(&c, &rr, &g, &rt);
        assert_eq!(bands.len(), y["PV"]["bands"].as_array().unwrap().len());
        for (a, b) in ser.iter().zip(nums(&y["PV"]["ser"])) {
            assert_eq!(a.k, s(&b[0]));
            assert_eq!(a.pts.len(), b[1].as_array().unwrap().len(), "{}", a.k);
            for (u, w) in a.pts.iter().zip(b[1].as_array().unwrap()) {
                dekat(u.0, &w[0], "pv");
                dekat(u.1, &w[1], "pv");
                assert_eq!(u.2 as u64, w[2].as_u64().unwrap());
            }
        }
        let (be, _, _) = bench(&c, &rr, &g, &rt);
        assert_eq!(be.len(), y["BE"].as_array().unwrap().len());
        for (a, b) in be.iter().zip(nums(&y["BE"])) {
            dekat(a.0, &b[0], "be");
            if b[1].is_null() { assert!(a.1.is_nan()) } else { dekat(a.1, &b[1], "be") }
            assert_eq!(a.2 as u64, b[2].as_u64().unwrap());
        }
        let gr = kelompok(&c, &rr, &g);
        assert_eq!(gr.len(), y["GR"].as_array().unwrap().len());
        for (a, b) in gr.iter().zip(nums(&y["GR"])) {
            assert_eq!(a.0, s(&b[0]));
            cek_st(&a.1, &b[1]);
        }
        let (sp, sg, sr) = sebar(&c, &rr, &g);
        assert_eq!(sp.len() as u64, y["SC"]["n"].as_u64().unwrap());
        assert_eq!(sg, nums(&y["SC"]["g"]).iter().map(s).collect::<Vec<_>>());
        for (a, b) in sp.iter().zip(nums(&y["SC"]["h"])) {
            dekat(a.0, &b[0], "sc");
            dekat(a.1, &b[1], "sc");
            assert_eq!(a.2 as u64, b[2].as_u64().unwrap());
        }
        if y["SC"]["r"].is_null() { assert!(sr.is_nan()) } else { dekat(sr, &y["SC"]["r"], "scr") }
        let (cats, ss, _) = ringkas(&c, &rr, &g, &og.x).unwrap();
        let mut t = Vec::new();
        for (judul, _, v) in &ss {
            t.push(judul.clone());
            for (k, x) in cats.iter().zip(v) {
                if x.is_finite() {
                    t.push(format!("{k} · {}", gd_f(*x, None)));
                }
            }
        }
        assert_eq!(t, nums(&y["SUMT"]).iter().map(s).collect::<Vec<_>>());
        let pr = prob(&nilai(&c, &rr, c.idx(&g.x_el).unwrap(), &g));
        assert_eq!(pr.len(), y["PROB"].as_array().unwrap().len());
        for (a, b) in pr.iter().zip(nums(&y["PROB"])) {
            dekat(a.0, &b[0], "prob");
            dekat(a.1, &b[1], "prob");
        }
        let gf: Vec<String> = [0.0, 0.00123, 0.5, 1.234, 12.345, 123.6, -0.0456, 1e-7, 98765.4].iter().map(|v| gd_f(*v, None)).collect();
        assert_eq!(gf, nums(&y["GF"]).iter().map(s).collect::<Vec<_>>());
    }
}

#[test]
fn interpretasi_struktur_seperti_html() {
    use oreworks::interpretasi::*;
    let p = Project::buka(&project()).unwrap();
    let (_, og, hs) = hitung(&p);
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/interpretasi_acuan.json").unwrap()).unwrap();
    let stp: Vec<oreworks::struktur::Stp> = r["stp"].as_array().unwrap().iter().map(oreworks::struktur::Stp::dari_json).collect();
    let on = |_| true;
    let ga = oreworks::ekspor::interval_aktif(&p, &on, |d| &d.geo);
    let o = p.origin;
    let mut segs = Vec::new();
    for h in &hs {
        for w in h.p.windows(2) {
            segs.push([0, 1, 2].map(|j| (w[0][j] + w[1][j]) / 20.0 + o[j]));
        }
    }
    let f = |v: &J| v.as_f64().unwrap_or(f64::NAN);
    for y in r["out"].as_array().unwrap() {
        let cf = &y["cf"];
        let g = |k: &str, d: f64| cf.get(k).and_then(|v| v.as_f64()).unwrap_or(d);
        let ps = ParamSi { cut: g("sicut", 0.6), drop: g("sidrop", 0.25), off: g("sioff", 15.0), p: g("sip", 0.05), sg: g("sisg", 2.0), mb: g("simb", 3.0), cap: g("sicap", 3.0), lemah: cf["sishow"].as_bool().unwrap_or(false), rad: g("sirad", 20.0), min: g("simin", 8.0), dn: 10.0 };
        let lp = titik_log(&hs, &ga, cf["stcol"].as_str().unwrap_or(""), cf["stcodes"].as_str().unwrap_or(""), o);
        assert_eq!(lp.len() as u64, y["LP"].as_u64().unwrap());
        for (a, b) in lp.iter().zip(y["lp5"].as_array().unwrap()) {
            for j in 0..3 {
                dekat(a.0[j], &b[j], "lp");
            }
            assert_eq!(a.1, b[3].as_str().unwrap());
        }
        let (x, ce, cn) = if y["XS"].is_null() {
            (og.x.clone(), og.ce, og.cn)
        } else {
            let xs = &y["XS"];
            let x: Vec<Intercept> = xs["X"]
                .as_array()
                .unwrap()
                .iter()
                .map(|q| Intercept { id: q["id"].as_str().unwrap().into(), d: q["d"].as_str().unwrap().into(), f: 0.0, t: 0.0, l: f(&q["L"]), au: 0.0, src: String::new(), e: f(&q["E"]), n: f(&q["N"]), z: f(&q["Z"]), u: [f(&q["u"][0]), f(&q["u"][1]), f(&q["u"][2])], tt: 0.0, gt: f(&q["gt"]), s: f(&q["s"]) })
                .collect();
            (x, f(&xs["cE"]), f(&xs["cN"]))
        };
        let (u, _, siv) = si_run(&x, ce, cn, &segs, 15.0, g("ubin", 25.0), &ps, &lp, &stp);
        let ru = y["U"].as_array().unwrap();
        assert_eq!(u.iter().map(|q| format!("{}:{}", q.src, q.nm)).collect::<Vec<_>>(), ru.iter().map(|q| format!("{}:{}", q["src"].as_str().unwrap(), q["nm"].as_str().unwrap())).collect::<Vec<_>>());
        for (a, b) in u.iter().zip(ru) {
            for (v, k) in [(a.e, "E"), (a.n, "N"), (a.z, "Z"), (a.strike, "strike"), (a.dip, "dip"), (a.l, "L"), (a.h, "H")] {
                dekat(v, &b[k], k);
            }
            assert_eq!(a.ev, b["ev"].as_str().unwrap());
            assert_eq!(a.key, b["key"].as_str().unwrap());
            assert_eq!(a.col, b["col"].as_str().unwrap());
            if let Some(gs) = &a.geser {
                dekat(gs.dw, &b["dw"], "dw");
                dekat(gs.dw_lo, &b["dwLo"], "dwLo");
                dekat(gs.dw_hi, &b["dwHi"], "dwHi");
                dekat(gs.dw_p, &b["dwP"], "dwP");
            }
        }
        let rs = y["SIV"].as_array().unwrap();
        assert_eq!(siv.len(), rs.len());
        for (a, b) in siv.iter().zip(rs) {
            assert_eq!(stp[a.stp].nm, b[0].as_str().unwrap());
            assert_eq!(a.dom.as_deref(), b[1].as_str());
            dekat(a.dn, &b[2], "siv dn");
            dekat(a.ang, &b[3], "siv ang");
        }
        for (a, b) in u.iter().zip(y["rel"].as_array().unwrap()) {
            let bd = Bidang { e: a.e, n: a.n, z: a.z, strike: a.strike, dip: a.dip, l: a.l, h: a.h, kat: "" };
            let (n, mn, mf, pp) = si_rel(&bd, &x, 10.0);
            assert_eq!(n as u64, b[0].as_u64().unwrap());
            dekat(mn, &b[1], "mn");
            dekat(mf, &b[2], "mf");
            dekat(pp, &b[3], "p");
        }
        let mw = [mw_p(&[1., 2., 3., 4., 5.], &[3., 4., 5., 6., 7., 8.]), mw_p(&[1., 1., 2., 2., 3.], &[2., 2., 3., 3., 4., 4.]), mw_p(&[1., 2.], &[3., 4., 5.])];
        for (a, b) in mw.iter().zip(y["mw"].as_array().unwrap()) {
            dekat(*a, b, "mw");
        }
    }
}

#[test]
fn potensi_terbuka_seperti_html() {
    use oreworks::potensi::*;
    let p = Project::buka(&project()).unwrap();
    let (_, og, hs) = hitung(&p);
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/potensi_acuan.json").unwrap()).unwrap();
    for y in r.as_array().unwrap() {
        let cf = &y["cf"];
        let g = |k: &str, d: f64| cf.get(k).and_then(|v| v.as_f64()).unwrap_or(d);
        let pr = ParamOp { au: g("opau", 0.5), len: g("oplen", 3.0), gt: g("opgt", 0.6), cell: g("opcell", 10.0), dist: g("opdist", 25.0), w: g("opw", 15.0), top: 15, sz: 1.0 };
        let ut = ParamUt { bw: g("ubin", 25.0), mn: g("umin", 3.0) as usize, stat: cf.get("ustat").and_then(|v| v.as_str()).unwrap_or("med").into(), ..Default::default() };
        let h = op_run(&hs, &og.x, og.ce, og.cn, 15.0, &pr, &ut, p.origin);
        let rf = y["F"].as_array().unwrap();
        assert_eq!(h.f.iter().map(|b| b.t).collect::<Vec<_>>(), rf.iter().map(|b| b["t"].as_str().unwrap()).collect::<Vec<_>>());
        for (a, b) in h.f.iter().zip(rf) {
            assert_eq!(a.id, b["id"].as_str().unwrap());
            assert_eq!(a.dom, b["dom"].as_str().unwrap());
            for (v, k) in [(a.e, "E"), (a.n, "N"), (a.z, "Z"), (a.s, "s"), (a.au, "au"), (a.gt, "gt")] {
                dekat(v, &b[k], k);
            }
            if a.t == "eoh" {
                dekat(a.m, &b["m"], "m");
            }
            match a.below {
                Some(v) => dekat(v, &b["below"], "below"),
                None => assert!(b["below"].is_null()),
            }
            assert_eq!(a.dirs, b["dirs"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>());
        }
        let rz = y["Z"].as_array().unwrap();
        assert_eq!(h.zones.len(), rz.len());
        for (a, b) in h.zones.iter().zip(rz) {
            assert_eq!(a.lab, b["lab"].as_str().unwrap());
            for (v, k) in [(a.e, "E"), (a.n, "N"), (a.z, "Z"), (a.s, "s"), (a.gt, "gt"), (a.au, "au"), (a.score, "score")] {
                dekat(v, &b[k], k);
            }
            assert_eq!(a.ut, b["ut"].as_bool().unwrap());
            assert_eq!(a.n_f as u64, b["n"].as_u64().unwrap());
            let sv = |k: &str| b[k].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>();
            assert_eq!(a.ty.iter().map(|s| s.to_string()).collect::<Vec<_>>(), sv("ty"));
            assert_eq!(a.doms, sv("doms"));
            assert_eq!(a.ids, sv("ids"));
            assert_eq!(a.dirs, sv("dirs"));
        }
        assert_eq!(csv(&h), y["csv"].as_str().unwrap());
        assert!(!mesh(&h, &pr, p.origin).is_empty());
    }
}

#[test]
fn potensi_collar_usulan_menembus_zona() {
    use oreworks::potensi::*;
    let z = ZonaOp { lab: "P1".into(), e: 1000.0, n: 2000.0, z: 250.0, s: 0.0, ty: vec!["eoh"], gt: 1.0, au: 1.0, ut: true, n_f: 1, f: vec![0], doms: vec![], ids: vec![], dirs: vec![], score: 3.0 };
    let (e, n, dep) = collar_usulan(&z, 90.0, 60.0, &|_, _| 300.0);
    let l = 50.0 / 60f64.to_radians().sin();
    assert!((e - (1000.0 - 60f64.to_radians().cos() * l)).abs() < 1e-9 && (n - 2000.0).abs() < 1e-6);
    assert_eq!(dep, ((l + 10.0) * 10.0).round() / 10.0);
    // dip < 10 dibatasi 10°; panjang minimum 5 m
    let (_, _, d2) = collar_usulan(&z, 0.0, 60.0, &|_, _| 240.0);
    assert_eq!(d2, 15.0);
}

#[test]
fn peta_level_seperti_html() {
    use oreworks::peta_level::*;
    let p = Project::buka(&project()).unwrap();
    let (ic, _, hs) = hitung(&p);
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/peta_level_acuan.json").unwrap()).unwrap();
    let on = |_| true;
    let ga = oreworks::ekspor::interval_aktif(&p, &on, |d| &d.geo);
    let gm: HashMap<&str, &Vec<oreworks::model::Iv>> = ga.iter().cloned().collect();
    let icm: HashMap<&str, &Vec<Icp>> = ic.iter().map(|(k, v)| (k.as_str(), v)).collect();
    for y in r.as_array().unwrap() {
        let cf = &y["cf"];
        let g = |k: &str, d: f64| cf.get(k).and_then(|v| v.as_f64()).unwrap_or(d);
        let s = |k: &str, d: &str| cf.get(k).and_then(|v| v.as_str()).unwrap_or(d).to_string();
        let pr = ParamPt { rl: g("ptrl", 270.0), t: g("ptt", 5.0), mode: s("ptmode", "anom"), rat: g("ptrat", 4.0), az: cf.get("ptaz").and_then(|v| v.as_f64()), rng: g("ptrng", 40.0), mask: g("ptmask", 25.0), alt: s("ptalt", ""), amin: g("ptamin", 50.0), res: g("ptres", 1.5) };
        let c = hitung_pt(&hs, &icm, &gm, &pr, g("ustk", 0.0), p.origin);
        let rc = &y["c"];
        for (v, k) in [(c.x0, "x0"), (c.y0, "y0"), (c.x1, "x1"), (c.y1, "y1"), (c.res, "res"), (c.az, "az"), (c.rat, "rat")] {
            dekat(v, &rc[k], k);
        }
        assert_eq!((c.nx as u64, c.ny as u64, c.n as u64), (rc["nx"].as_u64().unwrap(), rc["ny"].as_u64().unwrap(), rc["n"].as_u64().unwrap()));
        let cats: Vec<String> = rc["cats"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        assert_eq!(c.cats, cats);
        let rs = rc["S"].as_array().unwrap();
        assert_eq!(c.s.len(), rs.len());
        for (a, b) in c.s.iter().zip(rs) {
            dekat(a.e, &b[0], "S.E");
            dekat(a.n, &b[1], "S.N");
            dekat(a.au, &b[2], "S.au");
            assert_eq!(a.dom.as_deref(), b[3].as_str());
            assert_eq!(a.alt.as_deref(), b[4].as_str());
            assert_eq!(a.id, b[5].as_str().unwrap());
        }
        let rh = rc["H"].as_array().unwrap();
        assert_eq!(c.h.len(), rh.len());
        for (a, b) in c.h.iter().zip(rh) {
            assert_eq!((a.id.as_str(), a.k), (b[0].as_str().unwrap(), b[3].as_str().unwrap()));
            dekat(a.e, &b[1], "H.E");
            dekat(a.n, &b[2], "H.N");
        }
        let (rv, ra) = (rc["V"].as_array().unwrap(), rc["A"].as_array().unwrap());
        assert_eq!(c.v.len(), rv.len());
        let mut nv = 0;
        for (i, (a, b)) in c.v.iter().zip(rv).enumerate() {
            match b.as_f64() {
                None => assert!(a.is_nan(), "V[{i}]"),
                Some(x) => {
                    assert!(((*a as f64) - x).abs() <= 1e-5 * x.abs().max(1.0), "V[{i}] {a} vs {x}");
                    nv += 1;
                }
            }
            assert_eq!(c.a[i].map(|k| c.cats[k as usize].as_str()), ra[i].as_str(), "A[{i}]");
        }
        assert!(nv > 100);
        // ptMid pada potongan HTML
        let cuts: Vec<([f64; 2], [f64; 2], usize)> = Vec::new();
        let rcut = rc["cuts"].as_array().unwrap();
        let mut nm: Vec<String> = Vec::new();
        let mut cuts = cuts;
        for q in rcut {
            let n = q[4].as_str().unwrap().to_string();
            let gi = nm.iter().position(|x| *x == n).unwrap_or_else(|| {
                nm.push(n.clone());
                nm.len() - 1
            });
            cuts.push(([q[0].as_f64().unwrap(), q[1].as_f64().unwrap()], [q[2].as_f64().unwrap(), q[3].as_f64().unwrap()], gi));
        }
        let mids = garis_tengah(&cuts, &|g| nm[g].clone());
        let rm = y["mids"].as_array().unwrap();
        assert_eq!(mids.len(), rm.len());
        for (a, b) in mids.iter().zip(rm) {
            assert_eq!(a.nm, b["nm"].as_str().unwrap());
            dekat(a.len, &b["len"], "len");
            let bp = b["pts"].as_array().unwrap();
            assert_eq!(a.pts.len(), bp.len());
            for (x, z) in a.pts.iter().zip(bp) {
                dekat(x[0], &z[0], "mid x");
                dekat(x[1], &z[1], "mid y");
            }
        }
    }
    assert_eq!(kelas("3; 1 5;0.4"), [0.4, 1.0, 3.0, 5.0]);
    assert_eq!(kelas("3; 1 0,5;0.4"), [0.4, 0.5, 1.0, 3.0]);
    assert_eq!(kelas("1;2"), [0.4, 0.5, 1.0, 3.0]);
}
