//! Paritas Studio Implisit mode Stratified / Laterit dengan HTML Ore Works 0.40.2
//! (acuan: tests/alat/strata_acuan.js → tests/strata_acuan.json; data laterit sintetis fiktif).
use indexmap::IndexMap;
use oreworks::implisit::{Bor, Ctx};
use oreworks::model::Iv;
use oreworks::strata::{self as sl, BidangSl, Strata};
use serde_json::{json, Value as J};

fn ivs(v: &J) -> Vec<(String, Vec<Iv>)> {
    v.as_array().unwrap().iter().map(|e| (e[0].as_str().unwrap().to_string(), e[1].as_array().unwrap().iter().map(|q| Iv { f: q["f"].as_f64().unwrap(), t: q["t"].as_f64().unwrap(), v: q["v"].as_object().unwrap().clone() }).collect())).collect()
}

fn dekat(a: f64, b: f64, tol: f64, apa: &str) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{apa}: rust {a} ≠ html {b}");
}

fn sama_j(a: &J, b: &J, tol: f64, jalur: &str) {
    match (a, b) {
        (J::Number(x), J::Number(y)) => dekat(x.as_f64().unwrap(), y.as_f64().unwrap(), tol, jalur),
        (J::Array(x), J::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{jalur}: panjang");
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                sama_j(p, q, tol, &format!("{jalur}[{i}]"));
            }
        }
        (J::Object(x), J::Object(y)) => {
            let kx: Vec<_> = x.keys().collect();
            let ky: Vec<_> = y.keys().collect();
            assert_eq!(kx, ky, "{jalur}: kunci");
            for k in kx {
                sama_j(&x[k], &y[k], tol, &format!("{jalur}.{k}"));
            }
        }
        _ => assert_eq!(a, b, "{jalur}"),
    }
}

/// ringkasan grid seperti `ring` di harness
fn ring(x: &sl::HasilSl) -> J {
    let s: Vec<J> = x
        .s
        .iter()
        .map(|s| {
            let (mut a, mut n, mut b) = (0.0, 0usize, 0.0);
            for (k, v) in s.iter().enumerate() {
                if v.is_finite() {
                    a += v;
                    n += 1;
                    b += v * ((k % 97) + 1) as f64;
                }
            }
            json!([n, a, b])
        })
        .collect();
    let st: Vec<J> = x.st.iter().map(|s| json!({"n": s.n, "np": s.np, "nc": s.nc, "tav": s.tav, "tmin": s.tmin, "tmax": s.tmax})).collect();
    json!({"x0": x.x0, "y0": x.y0, "cell": x.cell, "nx": x.nx, "ny": x.ny, "nmask": x.mask.iter().filter(|m| **m).count(), "S": s,
        "nT": x.nt, "hasB": x.has_b, "st": st, "vol": x.vol, "topo": x.topo, "nf": x.nf})
}

fn rek_j(h: &[sl::HoleSl]) -> J {
    json!(h
        .iter()
        .map(|h| json!({"id": h.id, "L": h.l.iter().map(|r| match r {
            None => J::Null,
            Some(r) => json!({"f": r.f, "t": r.t, "pres": r.pres as i32, "cens": r.cens, "x": r.x, "y": r.y, "zt": r.zt, "zb": r.zb, "T": r.tt, "pt": r.pt, "c": r.c}),
        }).collect::<Vec<_>>()}))
        .collect::<Vec<_>>())
}

#[test]
fn strata_seperti_html() {
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/strata_acuan.json").unwrap()).unwrap();
    let o = [0, 1, 2].map(|i| r["O"][i].as_f64().unwrap());
    let mut bor = IndexMap::new();
    for h in r["holes"].as_array().unwrap() {
        let p: Vec<f64> = h["p"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        bor.insert(h["id"].as_str().unwrap().to_string(), Bor::baru(p.chunks(3).map(|q| [q[0] / 10.0 + o[0], q[1] / 10.0 + o[1], q[2] / 10.0 + o[2]]).collect()));
    }
    let asy = ivs(&r["asy"]);
    let geo = ivs(&r["geo"]);
    let topo_a = |e: f64, n: f64| {
        let (x, y) = (e - o[0] - 2000.0, n - o[1] - 3000.0);
        if x < -5.0 || y < -5.0 || x > 200.0 || y > 170.0 {
            None
        } else {
            Some(200.0 + 0.05 * x - 0.03 * y + 3.0 * (x / 40.0).sin())
        }
    };
    let mut cx = Ctx { bor, asy: asy.iter().map(|x| (x.0.as_str(), &x.1)).collect(), geo: geo.iter().map(|x| (x.0.as_str(), &x.1)).collect(), stp: Vec::new(), topo: Some(&topo_a) };
    let acols: Vec<String> = r["acols"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect();
    let tol = 1e-9;

    // 1. preset laterit
    let mut s = Strata { kol: "ZONE".into(), ..Default::default() };
    assert!(s.preset("lat", &cx, &acols));
    let l1: Vec<J> = s.l.iter().map(|l| json!({"id": l.id, "nm": l.nm, "col": l.col, "codes": l.codes, "dens": l.dens, "moist": l.moist, "vis": l.vis})).collect();
    sama_j(&json!(l1), &r["L1"], tol, "preset L");
    assert_eq!(json!(s.els), r["els1"]);
    assert_eq!(json!(s.o.base), r["base1"]);

    // 2. topografi + ketebalan
    s.o.cell = 6.0;
    s.o.ext = 20.0;
    let x1 = sl::bangun(&s, &cx, &[]).unwrap();
    sama_j(&rek_j(&x1.h), &r["H1"], tol, "H1");
    sama_j(&ring(&x1), &r["g1"], tol, "grid 1");
    assert_eq!(x1.msg, r["msg1"].as_str().unwrap());
    for (l, (m, h)) in x1.solid.iter().zip(r["sol1"].as_array().unwrap()).enumerate() {
        assert_eq!((m.0.len() / 3, m.1.len() / 3), (h["nv"].as_u64().unwrap() as usize, h["nt"].as_u64().unwrap() as usize), "solid {l}");
        dekat(m.0.iter().sum::<f64>(), h["sv"].as_f64().unwrap(), tol, "solid sv");
        assert_eq!(json!(m.1[..60]), h["t"], "solid {l} t awal");
        assert_eq!(json!(m.1[m.1.len() - 30..]), h["tt"], "solid {l} t akhir");
    }
    // volume laporan = volume solid yang diekspor (teorema divergensi pada mesh tertutup), bukan sel penuh per simpul
    for (l, m) in x1.solid.iter().enumerate() {
        // relatif terhadap simpul pertama supaya tidak kehilangan ketelitian pada koordinat besar
        let p = |i: u32| [m.0[i as usize * 3] - m.0[0], m.0[i as usize * 3 + 1] - m.0[1], m.0[i as usize * 3 + 2] - m.0[2]];
        let v6: f64 = m.1.chunks(3).map(|t| {
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
        }).sum();
        dekat(x1.vol[l], (v6 / 6.0).abs(), 1e-6, &format!("volume laporan vs solid lapisan {l}"));
    }
    let b1 = x1.dasar.as_ref().unwrap();
    assert_eq!((b1.0.len() / 3, b1.1.len() / 3), (r["dasar1"]["nv"].as_u64().unwrap() as usize, r["dasar1"]["nt"].as_u64().unwrap() as usize));
    assert_eq!(json!(b1.1[..30]), r["dasar1"]["t"]);
    sama_j(&json!(x1.kadar), &r["kadar1"], tol, "kadar");
    assert_eq!(sl::laporan_csv(&s, &x1), r["csv1"].as_str().unwrap());
    assert_eq!(sl::grid_csv(&s, &x1), r["grid1"].as_str().unwrap());

    // 3. elevasi kontak + 2 sesar (titik & mesh) + IDW p 3 / 6 tetangga
    let st = r["str"].as_array().unwrap();
    let mv: Vec<f64> = st[1]["mesh"]["v"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let mt: Vec<u32> = st[1]["mesh"]["t"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
    let bd = [
        BidangSl { id: 7, nm: "F1", e: st[0]["E"].as_f64().unwrap(), n: st[0]["N"].as_f64().unwrap(), z: 190.0, strike: 20.0, dip: 75.0, mesh: None },
        BidangSl { id: 9, nm: "F2", e: 0.0, n: 0.0, z: 0.0, strike: 0.0, dip: 0.0, mesh: Some((&mv, &mt)) },
    ];
    s.o.top = "kontak".into();
    s.o.sm = "elev".into();
    s.o.fs = vec![7, 9];
    s.o.p = 3.0;
    s.o.nmax = 6.0;
    s.o.ext = 12.0;
    s.o.cell = 4.0;
    let f = sl::sesar(&bd, &s.o.fs);
    assert_eq!(f.len(), 2);
    let x2 = sl::bangun_grid(&s, &cx, &f).unwrap();
    sama_j(&ring(&x2), &r["g2"], tol, "grid 2");
    let c2: Vec<J> = x2.h.iter().map(|h| json!({"id": h.id, "c": h.l.iter().map(|r| r.as_ref().and_then(|r| r.c.clone())).collect::<Vec<_>>()})).collect();
    assert_eq!(json!(c2), r["H2"]);

    // 4. atap "topo" tanpa topografi → pesan; tanpa batuan dasar
    cx.topo = None;
    s.o.top = "topo".into();
    s.o.sm = "tebal".into();
    s.o.fs.clear();
    s.o.base = false;
    s.o.ext = 15.0;
    s.o.cell = 7.0;
    let x3 = sl::bangun_grid(&s, &cx, &[]).unwrap();
    sama_j(&ring(&x3), &r["g3"], tol, "grid 3");
    assert_eq!(x3.msg, r["msg3"].as_str().unwrap());

    // 5. simpan = msSave HTML; buka → simpan identik
    let j = s.json(true).unwrap();
    sama_j(&j, &r["save"], 0.0, "save");
    assert_eq!(Strata::dari(&j).json(true).unwrap(), j);
    assert_eq!(Strata::dari(&j).sid, s.sid);
}
