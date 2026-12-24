use oreworks::struktur::*;
use serde_json::Value as J;

fn acuan() -> J {
    serde_json::from_str(&std::fs::read_to_string("tests/acuan_str.json").unwrap()).unwrap()
}
fn dekat(a: f64, b: f64, t: &str) {
    assert!((a - b).abs() <= 1e-6 * (1.0 + b.abs()), "{t}: {a} != {b}");
}
fn berkas() -> Vec<(String, Vec<u8>)> {
    ["sesar_a.str", "bidang_f.dxf", "jejak_p.dxf"].iter().map(|n| (n.to_string(), std::fs::read(format!("tests/str_{n}")).unwrap())).collect()
}

#[test]
fn eig_dan_fit_seperti_html() {
    let a = acuan();
    let (val, vec) = eig3([[4., 1., 0.5], [1., 3., 0.2], [0.5, 0.2, 2.]]);
    for i in 0..3 {
        dekat(val[i], a["eig"]["val"][i].as_f64().unwrap(), "val");
        for k in 0..3 {
            dekat(vec[i][k], a["eig"]["vec"][i][k].as_f64().unwrap(), "vec");
        }
    }
    let p1 = [[0., 0., 0.], [10., 0., 1.], [0., 10., 2.], [10., 10., 3.5], [5., 5., 1.2], [3., 8., 2.9]];
    let p2 = [[100., 200., 50.], [110., 205., 40.], [120., 210., 30.], [105., 220., 48.], [115., 190., 35.]];
    let fs = [st_fit(&p1, 0., 0.), st_fit(&p2, 20., 20.), st_fit(&[[1., 1., 1.], [2., 2., 2.], [3., 3., 3.]], 0., 0.)];
    for (f, r) in fs.iter().zip(a["fit"].as_array().unwrap()) {
        for (x, k) in [(f.e, "E"), (f.n, "N"), (f.z, "Z"), (f.strike, "strike"), (f.dip, "dip"), (f.l, "L"), (f.h, "H"), (f.w2, "w2")] {
            dekat(x, r[k].as_f64().unwrap(), k);
        }
        assert!((f.plan - r["plan"].as_f64().unwrap()).abs() < 1e-9);
    }
}

#[test]
fn impor_dan_ekspor_seperti_html() {
    let a = acuan();
    let mut id = 1;
    let (mut l, msg) = impor_bidang(&berkas(), 75., 50., &mut id);
    let m: Vec<String> = msg.iter().map(|x| x.0.clone()).collect();
    assert_eq!(m.join("<br>"), a["msg"].as_str().unwrap());
    let js: Vec<J> = l.iter().map(|s| s.json()).collect();
    let r = a["STR"].as_array().unwrap();
    assert_eq!(js.len(), r.len());
    for (x, y) in js.iter().zip(r) {
        let (xo, yo) = (x.as_object().unwrap(), y.as_object().unwrap());
        assert_eq!(xo.keys().collect::<Vec<_>>(), yo.keys().collect::<Vec<_>>(), "urutan kunci");
        for (k, v) in yo {
            match (v.as_f64(), &xo[k]) {
                (Some(b), w) if w.is_number() => dekat(w.as_f64().unwrap(), b, k),
                _ if k == "mesh" => {
                    for (p, q) in xo[k]["v"].as_array().unwrap().iter().zip(v["v"].as_array().unwrap()) {
                        dekat(p.as_f64().unwrap(), q.as_f64().unwrap(), "mesh v");
                    }
                    assert_eq!(xo[k]["t"], v["t"]);
                }
                _ => assert_eq!(&xo[k], v, "{k}"),
            }
        }
    }
    l[0].note = "catat, \"a\"".into();
    let tgl = a["ex_str"].as_str().unwrap()[9..19].to_string();
    for k in ["csv", "str", "dxf"] {
        assert_eq!(ekspor_bidang(&l, k, &tgl).unwrap(), a[format!("ex_{k}")].as_str().unwrap(), "ekspor {k}");
    }
}

#[test]
fn jejak_pemetaan_jadi_bidang_seperti_html() {
    use oreworks::format::V;
    use oreworks::lapangan::Fitur;
    let a: J = serde_json::from_str(&std::fs::read_to_string("tests/acuan_jejak.json").unwrap()).unwrap();
    let fitur = |j: &J| Fitur {
        id: j["id"].as_i64().unwrap(),
        k: "sl".into(),
        nm: j["nm"].as_str().unwrap().into(),
        on: true,
        col: None,
        pts: j["pts"].as_array().unwrap().iter().map(|p| [0, 1, 2].map(|k| p[k].as_f64().unwrap())).collect(),
        hol: vec![],
        a: j["a"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), V::dari_json(v))).collect(),
        iv: vec![],
    };
    let fs: Vec<Fitur> = a["F"].as_array().unwrap().iter().map(fitur).collect();
    let (mut l, mut id) = (Vec::new(), 1u64);
    let mut hasil = Vec::new();
    for f in &fs {
        hasil.push(match st_dari_jejak(&mut l, &mut id, f, None) {
            Ok(i) => l[i].json(),
            Err(true) => J::from("perlu"),
            Err(false) => J::Null,
        });
    }
    l[0].l = 99.0;
    let mut f2 = fs[0].clone();
    f2.nm = "J-a2".into();
    f2.a.insert("dip".into(), V::dari_json(&J::from(50)));
    f2.a.insert("dd".into(), V::dari_json(&J::from(100)));
    let i = st_dari_jejak(&mut l, &mut id, &f2, None).unwrap();
    hasil.push(l[i].json());
    assert_eq!(l.len(), a["n"].as_u64().unwrap() as usize);
    for (x, y) in hasil.iter().zip(a["o"].as_array().unwrap()) {
        if let Some(yo) = y.as_object() {
            let xo = x.as_object().unwrap();
            assert_eq!(xo.keys().collect::<Vec<_>>(), yo.keys().collect::<Vec<_>>());
            for (k, v) in yo {
                match v.as_f64() {
                    Some(b) => dekat(xo[k].as_f64().unwrap(), b, k),
                    None => assert_eq!(&xo[k], v, "{k}"),
                }
            }
        } else {
            assert_eq!(x, y);
        }
    }
    // isian dip / dd bila atribut kosong dan bentuk jejak tidak cukup
    let i = st_dari_jejak(&mut l, &mut id, &fs[2], Some((70.0, 405.0))).unwrap();
    assert_eq!((l[i].dip, l[i].strike), (70.0, 315.0));
}
