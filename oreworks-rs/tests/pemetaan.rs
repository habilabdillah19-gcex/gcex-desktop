use oreworks::pemetaan::*;
use serde_json::{json, Value as J};

fn baca(n: &str) -> String {
    std::fs::read_to_string(format!("tests/fm_{n}")).unwrap()
}
fn topo(e: f64, _n: f64) -> f64 {
    if e < 400050.0 { 100.0 + 0.01 * (e - 400000.0) } else { f64::NAN }
}
fn sama_angka(a: &J, b: &J, t: &str) {
    match (a, b) {
        (J::Number(x), J::Number(y)) => assert!((x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-9, "{t}: {x} != {y}"),
        (J::Array(x), J::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{t}");
            x.iter().zip(y).for_each(|(p, q)| sama_angka(p, q, t))
        }
        _ => assert_eq!(a, b, "{t}"),
    }
}

#[test]
fn parse_dan_cek_pickup_seperti_html() {
    let a: J = serde_json::from_str(&baca("acuan_pu.json")).unwrap();
    let mut pf = Vec::new();
    for n in ["pu_a.csv", "pu_b.txt", "pu_c.csv", "pu_d.csv"] {
        let r = &a["parse"][n];
        match fm_parse(&baca(n), &topo, 0.0) {
            Ok((p, t)) => {
                sama_angka(&J::Array(p.clone()), &r["P"], n);
                assert_eq!(t as u64, r["topo"].as_u64().unwrap(), "{n} topo");
                pf.push(pf_baru(pf.len() as i64 + 1, n, p, false));
            }
            Err(e) => assert_eq!(e, r["err"].as_str().unwrap(), "{n}"),
        }
    }
    pf.push(pf_baru(4, "s.str", vec![json!(["1", 1, 2, 3, "S1"]), json!(["2", 1, 2, 3, "S1"])], true));
    for (awal, t) in [("t", true), ("n", false)] {
        for i in 0..pf.len() {
            let w = fmp_cek(&pf, i, if t { Some(&topo as &dyn Fn(f64, f64) -> f64) } else { None });
            let r = a["cek"][format!("{awal}{i}")].as_array().unwrap();
            let x: Vec<(&str, u8, &str)> = w.iter().map(|c| (c.t, c.lv, c.s.as_str())).collect();
            let y: Vec<(&str, u8, &str)> = r.iter().map(|c| (c["t"].as_str().unwrap(), c["lv"].as_u64().unwrap() as u8, c["s"].as_str().unwrap())).collect();
            assert_eq!(x, y, "{awal}{i}");
            for (c, q) in w.iter().zip(r) {
                if let Some(ii) = q.get("i") {
                    assert_eq!(c.i, Some(ii.as_u64().unwrap() as usize));
                }
            }
        }
    }
}

#[test]
fn koreksi_dan_pecah() {
    let mut f = pf_baru(1, "a.csv", vec![json!(["1", 1, 2, 3.5, "VN"]), json!(["2", 1, 2, 4, "VN"]), json!(["3", 1, 2, 5, "VN"])], false);
    koreksi_rl(&mut f, -1.25);
    koreksi_rl(&mut f, 0.5);
    assert_eq!(f["P"][0][3], json!(2.75));
    assert_eq!(f["kor"], json!(-0.75));
    let b = pecah(&mut f, 1, 7);
    assert_eq!(b["nm"], json!("a_b.csv"));
    assert_eq!(f["P"].as_array().unwrap().len(), 1);
    assert_eq!(b["P"].as_array().unwrap().len(), 2);
    assert_eq!(b.as_object().unwrap().keys().collect::<Vec<_>>(), ["id", "nm", "P", "on", "lab", "line", "kor"]);
}

fn mirip(a: &J, b: &J, t: &str) {
    match (a, b) {
        (J::Number(x), J::Number(y)) => assert!((x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-9, "{t}: {x} != {y}"),
        (J::Array(x), J::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{t} panjang");
            x.iter().zip(y).enumerate().for_each(|(i, (p, q))| mirip(p, q, &format!("{t}[{i}]")))
        }
        (J::Object(x), J::Object(y)) => {
            assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{t} kunci");
            for (k, v) in y {
                mirip(&x[k], v, &format!("{t}.{k}"));
            }
        }
        _ => assert_eq!(a, b, "{t}"),
    }
}

#[test]
fn fitur_seperti_html() {
    let a: J = serde_json::from_str(&baca("acuan_fitur.json")).unwrap();
    let hari = "2026-12-16";
    let mut fm = json!({"pf": [], "F": [], "els": ["Au_ppm", "Ag_ppm"], "id": 1, "sesi": {"tgl": "2026-12-01", "geolog": "AB", "lokasi": "B12"}});
    let i = fitur_baru(&mut fm, "ch", &[[0., 0., 0.], [3., 4., 0.], [3., 4., 2.5], [10., 4., 2.5]], "L1", hari);
    fm["F"][i]["a"]["lebar"] = json!(40);
    // urutan kunci objek fitur di HTML: id,k,nm,pts,on,a,ivn,ivm,iv
    let urut = |f: &J| {
        let mut o = serde_json::Map::new();
        for k in ["id", "k", "nm", "pts", "on", "a", "ivn", "ivm", "iv"] {
            if let Some(v) = f.get(k) {
                o.insert(k.into(), v.clone());
            }
        }
        J::Object(o)
    };
    mirip(&urut(&fm["F"][i]), &a["ch_seg"], "ch_seg");
    let mut f = fm["F"][i].clone();
    iv_len(&mut f, 1.5);
    mirip(&f["iv"], &a["ch_len"]["iv"], "ch_len");
    assert_eq!(f["ivm"], json!(1.5));
    iv_n(&mut f, 4.0);
    mirip(&f["iv"], &a["ch_n"]["iv"], "ch_n");
    isi_sid(&mut f, "CH1-", 7);
    mirip(&f["iv"], &a["ch_sid"]["iv"], "ch_sid");
    let mut els: Vec<String> = vec!["Au_ppm".into(), "Ag_ppm".into()];
    let t = "Sample_ID\tFrom\tAu_ppm\tCu_ppm\tLith\tAlt\nCH1-008\t0\t1,5\t<0.01\tAND\tARG\nX9\t1\t-0.5\t12\tDAC\t\n\t\t\t\t\t\nCH1-007\t2\t3\t\tAND\tSIL";
    let (n, ie) = tempel(&mut f, &mut els, t);
    assert_eq!(n as u64, a["tempel"]["n"].as_u64().unwrap());
    assert_eq!(ie, ["Au_ppm", "Cu_ppm"]);
    mirip(&f["iv"], &a["ch_tempel"]["iv"], "ch_tempel");
    assert_eq!(json!(els), a["els"]);
    fm["F"][i] = f.clone();
    let j = fitur_baru(&mut fm, "ch", &[[0., 10., 0.], [5., 10., 0.]], "", hari);
    mirip(&urut(&fm["F"][j]), &a["ch2"], "ch2");
    let p1 = fitur_baru(&mut fm, "pol", &[[0., 0., 0.], [10., 0., 0.], [10., 10., 0.], [0., 10., 0.]], "AND", hari);
    fm["F"][p1]["a"]["tipe"] = json!("Litologi");
    let p2 = fitur_baru(&mut fm, "pol", &[[20., 0., 0.], [30., 0., 0.], [30., 10., 0.]], "AND", hari);
    mirip(&urut(&fm["F"][p2]), &a["pol2"], "pol2");
    assert!((fm_area(&fm["F"][p1]) - a["area"].as_f64().unwrap()).abs() < 1e-9);
    assert!((fm_len(&fm["F"][p1]) - a["len"].as_f64().unwrap()).abs() < 1e-9);
    let g = fitur_baru(&mut fm, "grab", &[[1., 2., 3.]], "", hari);
    mirip(&urut(&fm["F"][g]), &a["grab"], "grab");
    let v = fitur_baru(&mut fm, "vein", &[[0., 0., 0.], [10., 0., 1.], [10., 10., 2.], [20., 10., 3.]], "", hari);
    let mut vf = fm["F"][v].clone();
    haluskan(&mut vf);
    mirip(&vf["pts"], &a["smooth"], "smooth");
    luruskan(&mut vf, 0.3);
    mirip(&vf["pts"], &a["simp"], "simp");
    let k = fitur_baru(&mut fm, "kon", &[[0., 0., 0.], [2., 0., 0.05], [4., 0., 0.], [6., 0., 3.], [8., 0., 0.]], "", hari);
    let mut kf = fm["F"][k].clone();
    luruskan(&mut kf, 0.3);
    mirip(&kf["pts"], &a["simp2"], "simp2");
    let zf = |e: f64, _n: f64| if e < 500.0 { 100.0 + 0.1 * e } else { f64::NAN };
    let (n1, m1) = ikuti_topo(&mut f, 1.0, &zf);
    assert_eq!((n1 as u64, m1 as u64), (a["follow"]["n"].as_u64().unwrap(), a["follow"]["miss"].as_u64().unwrap()));
    mirip(&f["pts"], &a["ch_follow"]["pts"], "ch_follow pts");
    mirip(&f["iv"], &a["ch_follow"]["iv"], "ch_follow iv");
    let q = fitur_baru(&mut fm, "ch", &[[490., 0., 0.], [510., 0., 0.]], "", hari);
    let mut qf = fm["F"][q].clone();
    let (n2, m2) = ikuti_topo(&mut qf, 4.0, &zf);
    assert_eq!((n2 as u64, m2 as u64), (a["follow2"]["n"].as_u64().unwrap(), a["follow2"]["miss"].as_u64().unwrap()));
    mirip(&qf["pts"], &a["ch_follow2"]["pts"], "ch_follow2");
    mirip(&qf["iv"], &a["ch_follow2"]["iv"], "ch_follow2 iv");
    let pp = fitur_baru(&mut fm, "pol", &[[0., 0., 0.], [6., 0., 0.], [6., 6., 0.]], "", hari);
    let mut pf = fm["F"][pp].clone();
    ikuti_topo(&mut pf, 2.5, &zf);
    mirip(&pf["pts"], &a["pol_follow"], "pol_follow");
}

#[test]
fn pilih_dari_pickup() {
    let p: Vec<J> = (1..=6).map(|i| json!([i.to_string(), i, i, 0, if i % 2 == 0 { "VN" } else { "KT" }])).collect();
    let id = |v: Vec<J>| v.iter().map(|r| baris(r).0).collect::<Vec<_>>().join(",");
    assert_eq!(id(pilih_pickup(&p, "").unwrap()), "1,2,3,4,5,6");
    assert_eq!(id(pilih_pickup(&p, "2-4; 6").unwrap()), "2,3,4,6");
    assert_eq!(id(pilih_pickup(&p, "5-3").unwrap()), "5,4,3");
    assert_eq!(id(pilih_pickup(&p, "kode:VN").unwrap()), "2,4,6");
    assert_eq!(pilih_pickup(&p, "9").unwrap_err(), "Nomor 9 tidak ditemukan.");
}

#[test]
fn ekspor_seperti_html() {
    let a: serde_json::Value = serde_json::from_str(&std::fs::read_to_string("tests/fm_acuan_ekspor.json").unwrap()).unwrap();
    let fm = &a["fm"];
    let s = |k: &str| a[k].as_str().unwrap().to_string();
    let ch = oreworks::pemetaan::ch_csv(fm).unwrap();
    assert_eq!(ch[0], s("co"));
    assert_eq!(ch[1], s("sv"));
    assert_eq!(ch[2], s("as"));
    assert_eq!(ch[3], s("ge"));
    assert_eq!(oreworks::pemetaan::grab_csv(fm).unwrap(), s("grab"));
    assert_eq!(oreworks::pemetaan::fitur_csv(fm).unwrap(), s("fitur"));
    assert_eq!(oreworks::pemetaan::fm_str(fm, "Uji, pemetaan", "16-Dec-26").unwrap(), s("str"));
    let mut ds = oreworks::kanal::fm_ch_ds(fm, [95.0, 190.0, 40.0]).unwrap();
    oreworks::pemetaan::lengkapi_ds(&mut ds);
    fn n(v: &serde_json::Value) -> serde_json::Value {
        match v {
            serde_json::Value::Number(x) => serde_json::json!(x.as_f64().unwrap()),
            serde_json::Value::Array(a) => serde_json::Value::Array(a.iter().map(n).collect()),
            serde_json::Value::Object(o) => serde_json::Value::Object(o.iter().map(|(k, v)| (k.clone(), n(v))).collect()),
            x => x.clone(),
        }
    }
    assert_eq!(n(&ds), n(&a["ds"]));
    assert_eq!(serde_json::to_string(&n(&ds)).unwrap(), serde_json::to_string(&n(&a["ds"])).unwrap(), "urutan kunci");
    let kosong = serde_json::json!({"F": [], "els": []});
    assert!(oreworks::pemetaan::ch_csv(&kosong).is_none() && oreworks::pemetaan::fm_str(&kosong, "x", "y").is_none());
}
