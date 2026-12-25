//! Paritas edit poligon catchment (a98 `cpDel` + penyatuan arc, `cpLabPos`, `cpArea` sesudah edit), Pit Studio HTML 0.1.45.
//! Kunci `data/catchment/ctedit_k.json.gz` (`ekspor_ctedit.js`), poligon awal dari `ctpoly_k`.
mod umum;
use ps_core::catchment_poligon::{Arc, Poligon, hapus_titik, luas, sisip_titik, titik_label};

use serde_json::{Value, json};

fn poligon(s: &Value) -> Poligon {
    let v = s["V"].as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap()]).collect();
    let a = s["A"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| Arc { v: a["v"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect(), l: a["L"].as_i64().unwrap() as i32, r: a["R"].as_i64().unwrap() as i32 })
        .collect();
    Poligon { v, a }
}
fn arcs(g: &Poligon) -> Value {
    g.a.iter().map(|a| json!([a.l, a.r, a.v])).collect()
}
fn sama(a: f64, b: &Value) -> bool {
    a == b.as_f64().unwrap_or(f64::NAN)
}

#[test]
fn edit_poligon_sama_dengan_html() {
    let (k, e) = (umum::json("catchment/ctpoly_k.json"), umum::json("catchment/ctedit_k.json"));
    let mut n = 0;
    for (s, q) in k.as_array().unwrap().iter().zip(e.as_array().unwrap()) {
        let nm = s["nm"].as_str().unwrap();
        let g0 = poligon(s);
        let cek = |g: &Poligon, lab: Option<&Value>, l: Option<&Value>, ket: &str| {
            for (i, v) in lab.iter().flat_map(|v| v.as_array().unwrap()).enumerate() {
                let p = titik_label(g, i, [-(i as f64) - 1.0, -(i as f64) - 2.0, 0.0]);
                assert!(sama(p[0], &v[0]) && sama(p[1], &v[1]), "{nm} {ket} label {i}: {p:?} vs {v}");
            }
            for (i, v) in l.iter().flat_map(|v| v.as_array().unwrap()).enumerate() {
                assert!(sama(luas(g, i as i32), v), "{nm} {ket} luas {i}");
            }
        };
        cek(&g0, Some(&q["lab"]), None, "awal");
        for (i, h) in q["satu"].as_array().unwrap().iter().enumerate() {
            let mut g = g0.clone();
            let ok = hapus_titik(&mut g, i);
            let sidik = arcs(&g).to_string().bytes().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)));
            assert_eq!((i64::from(ok), i64::from(sidik)), (h[0].as_i64().unwrap(), h[1].as_i64().unwrap()), "{nm} hapus titik {i}");
            n += 1;
        }
        let mut g = g0.clone();
        let mut urut: Vec<i32> = (0..g.v.len()).step_by(3).map(|i| hapus_titik(&mut g, i).into()).collect();
        assert_eq!(arcs(&g), q["a1"], "{nm} a1");
        cek(&g, Some(&q["p1"]), Some(&q["l1"]), "sesudah tiap titik ke-3");
        urut.extend((0..g.v.len()).rev().map(|i| i32::from(hapus_titik(&mut g, i))));
        assert_eq!(json!(urut), q["urut"], "{nm} urutan");
        assert_eq!(arcs(&g), q["a2"], "{nm} a2");
        cek(&g, None, Some(&q["l2"]), "akhir");
    }
    println!("{n} titik dihapus satu per satu");
}

/// data sintetis tidak memuat dua arc yang bersambung di simpul berderajat dua: penyatuannya diuji langsung
#[test]
fn dua_arc_disatukan() {
    let v = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    // kotak dari dua arc berlawanan arah: 0→1→2 (kiri 0) dan 0→3→2 (kanan 0)
    let mut g = Poligon { v: v.clone(), a: vec![Arc { v: vec![0, 1, 2], l: 0, r: -1 }, Arc { v: vec![0, 3, 2], l: -1, r: 0 }] };
    assert_eq!(luas(&g, 0), 100.0);
    assert!(hapus_titik(&mut g, 0));
    assert_eq!((g.a.len(), luas(&g, 0)), (1, 50.0));
    let mut g = Poligon { v, a: vec![Arc { v: vec![0, 1, 2, 3, 0], l: 0, r: -1 }] };
    sisip_titik(&mut g, 0, 1, 0.5);
    assert_eq!((g.v[4], luas(&g, 0)), ([10.0, 5.0], 100.0));
    assert!(hapus_titik(&mut g, 0));
    assert_eq!((g.a[0].v.clone(), luas(&g, 0)), (vec![1, 4, 2, 3, 1], 50.0));
}
