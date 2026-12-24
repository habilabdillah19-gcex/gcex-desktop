//! Paritas impor DXF pemetaan dengan versi HTML (`dxfRead`, `dxfGrades`, `fmDxfPlan`, `fmDxfApply`)

use oreworks::dxf_fm::{self, Tipe};
use serde_json::{json, Value as J};

fn nan(v: &J) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn sama(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-9 * a.abs().max(1.0)
}

#[test]
fn dxf_seperti_html() {
    let acuan: J = serde_json::from_str(&std::fs::read_to_string("tests/fm_acuan_dxf.json").unwrap()).unwrap();
    let fa = dxf_fm::dxf_read(&std::fs::read_to_string("tests/fm_dx_a.dxf").unwrap());
    let fb = dxf_fm::dxf_read(&std::fs::read_to_string("tests/fm_dx_b.dxf").unwrap());
    for (rs, js) in [(&fa, &acuan["read"][0]), (&fb, &acuan["read"][1])] {
        let js = js.as_array().unwrap();
        assert_eq!(rs.len(), js.len());
        for (e, j) in rs.iter().zip(js) {
            assert_eq!(if e.t == Tipe::Garis { "LINE" } else { "PT" }, j["t"]);
            assert_eq!(e.lay, j["lay"].as_str().unwrap_or(""));
            assert_eq!(e.closed, j["closed"].as_bool().unwrap_or(false), "{}", e.lay);
            assert_eq!(e.text, j["text"].as_str().unwrap_or(""));
            let pj = j["pts"].as_array().unwrap();
            assert_eq!(e.pts.len(), pj.len(), "{}", e.lay);
            for (p, q) in e.pts.iter().zip(pj) {
                for k in 0..3 {
                    assert!(sama(p[k], nan(&q[k])), "{} {p:?} {q}", e.lay);
                }
            }
            match (&e.att, j.get("att")) {
                (None, None) => {}
                (Some(a), Some(o)) => {
                    let o = o.as_object().unwrap();
                    assert_eq!(a.len(), o.len());
                    for (k, v) in a {
                        assert_eq!(o[k], json!(v));
                    }
                }
                x => panic!("att {x:?}"),
            }
        }
    }
    for (i, t) in ["Au: 1,25 ppm, Cu=0.5% Ag_3 gpt Zn 1200ppb", "cu12 Au>0.5", "xAu 3"].iter().enumerate() {
        assert_eq!(J::Object(dxf_fm::dxf_grades(t)), acuan["grades"][i], "{t}");
    }
    // keadaan awal seperti di HTML: channel + vein yang sudah ada, satu titik struktur
    let f0 = acuan["fm"]["F"].as_array().unwrap()[..2].to_vec();
    let mut fm = json!({"F": f0, "els": ["Au_ppm", "Ag_ppm"], "id": 3});
    let p = dxf_fm::rencana(vec![("peta_a.dxf".into(), fa), ("peta_b.dxf".into(), fb)], &fm, &[]);
    let pl = &acuan["plan"];
    assert_eq!(p.lines.len(), pl["lines"].as_array().unwrap().len());
    for (g, j) in p.lines.iter().zip(pl["lines"].as_array().unwrap()) {
        assert_eq!((g.file.as_str(), g.lay.as_str(), g.ents.len() as u64, g.kind.as_str(), g.guess), (j["file"].as_str().unwrap(), j["lay"].as_str().unwrap(), j["n"].as_u64().unwrap(), j["kind"].as_str().unwrap(), j["guess"].as_bool().unwrap()));
        assert!(sama(g.len, nan(&j["len"])));
    }
    for (l, j) in [(&p.smp, &pl["smp"]), (&p.named, &pl["named"])] {
        let j = j.as_array().unwrap();
        assert_eq!(l.len(), j.len());
        for (q, k) in l.iter().zip(j) {
            assert!(sama(q.e, nan(&k["E"])) && sama(q.n, nan(&k["N"])) && sama(q.z, nan(&k["Z"])));
            assert_eq!(q.tx, k["tx"].as_str().unwrap());
            assert_eq!(q.file, k["file"].as_str().unwrap());
            assert_eq!(q.dup, k["dup"].as_bool().unwrap_or(false));
            if let Some(v) = k.get("v") {
                assert_eq!(&J::Object(q.v.clone()), v);
            }
        }
    }
    assert_eq!(p.stp.len(), pl["stp"].as_array().unwrap().len());
    for (q, k) in p.stp.iter().zip(pl["stp"].as_array().unwrap()) {
        assert!(sama(q.e, nan(&k["E"])) && sama(q.z, nan(&k["Z"])) && sama(q.dip, nan(&k["dip"])) && sama(q.dd, nan(&k["dd"])));
    }
    assert_eq!(json!(p.bad), pl["bad"]);
    // terapkan: + titik bernama, kategori titik struktur geologi
    let mut stp = vec![oreworks::struktur::Stp { id: 1, nm: "S-001".into(), e: 500200.01, n: 9100100.0, z: 240.0, dip: 65.2, dd: 135.0, ..Default::default() }];
    let mut sid = 2;
    let pil = dxf_fm::Pilihan { bernama: true, kat: "geologi".into(), ..Default::default() };
    let topo = |e: f64, _n: f64| if e > 500150.0 && e < 500180.0 { 200.0 + 0.01 * (e - 500150.0) } else { f64::NAN };
    let r = dxf_fm::terapkan(&p, &pil, &mut fm, &mut stp, &mut sid, &topo);
    assert_eq!((r.line, r.pt, r.stp, r.noz), (7, 3, 1, 1), "{r:?}");
    let fj = acuan["fm"]["F"].as_array().unwrap();
    let fr = fm["F"].as_array().unwrap();
    assert_eq!(fr.len(), fj.len());
    for (a, b) in fr.iter().zip(fj) {
        for k in ["id", "k", "nm", "a"] {
            assert_eq!(a[k], b[k], "{k} {}", b["nm"]);
        }
        let (pa, pb) = (oreworks::pemetaan::pts(a), oreworks::pemetaan::pts(b));
        assert_eq!(pa.len(), pb.len());
        for (x, y) in pa.iter().zip(&pb) {
            assert!((0..3).all(|k| sama(x[k], y[k])), "{} {x:?} {y:?}", b["nm"]);
        }
    }
    assert_eq!(fm["els"], acuan["fm"]["els"]);
    assert_eq!(fm["id"], acuan["fm"]["id"]);
    let sj = acuan["stp"].as_array().unwrap();
    assert_eq!(stp.len(), sj.len());
    let s = &stp[1];
    assert_eq!((s.id, s.nm.as_str(), s.kat.as_str(), s.jenis.as_str(), s.ket.as_str()), (2, "S-002", "geologi", "Sesar", "DXF peta_b"));
    assert!(sama(s.e, nan(&sj[1]["E"])) && sama(s.z, nan(&sj[1]["Z"])) && sama(s.dd, nan(&sj[1]["dd"])) && sama(s.dip, nan(&sj[1]["dip"])));
}
