//! Paritas alat bantu digitasi a3 (angAt, chamferPts, dgaMin, dgaLock, topoSnap, dgaSnap) vs Pit Studio HTML 0.1.39.
//! Kunci: data/digit/digit_k.json.gz (perekam data/digit/ekspor_digit.js), topografi demo K.
mod umum;
use ps_core::digit;
use ps_core::tin_pit;
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn p3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn p3s(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(p3).collect()
}

#[test]
fn alat_digitasi_sama_dengan_html() {
    let pj = umum::json("proyek/k.pit.json");
    let d = umum::json("digit/digit_k.json");
    let isi = ps_core::proyek_pit::isi(&pj);
    let o = isi.o;
    let tt: Vec<_> = isi.topo.iter().filter(|t| t.tampil).map(|t| tin_pit::tin_from(&t.l, 0.0, false, o).unwrap()).collect();
    let tg: Vec<_> = tt.iter().map(|t| tin_pit::grid_of(t, None)).collect();
    let gr: Vec<&tin_pit::Grid> = tg.iter().collect();
    let tz = |x: f64, y: f64| tin_pit::topo_z(&gr, x, y);
    let mut e = Vec::new();
    for (i, c) in d["tz"].as_array().unwrap().iter().enumerate() {
        let z = tz(f(&c["p"][0]), f(&c["p"][1]));
        let h = f(&c["z"]);
        if !(z == h || (z.is_nan() && h.is_nan())) {
            e.push(format!("topoZ #{i}: {z} vs {h}"));
        }
    }
    for (i, c) in d["ang"].as_array().unwrap().iter().enumerate() {
        let r = digit::ang_at(&[f(&c["a"][0]), f(&c["a"][1])], &[f(&c["b"][0]), f(&c["b"][1])], &[f(&c["c"][0]), f(&c["c"][1])]);
        if r != f(&c["r"]) {
            e.push(format!("angAt #{i}: {r} vs {}", c["r"]));
        }
    }
    for (i, c) in d["ch"].as_array().unwrap().iter().enumerate() {
        let r = digit::chamfer_pts(&p3s(&c["P"]), f(&c["mn"]), f(&c["cut"]), c["cl"].as_bool().unwrap(), &tz);
        if r != p3s(&c["r"]) {
            e.push(format!("chamferPts #{i}: {} vs {} titik", r.len(), c["r"].as_array().unwrap().len()));
        }
    }
    for (i, c) in d["mi"].as_array().unwrap().iter().enumerate() {
        let r = digit::dga_min(&p3s(&c["pts"]), p3(&c["p"]), f(&c["min"]), &tz);
        if r != p3(&c["r"]) {
            e.push(format!("dgaMin #{i}: {r:?} vs {}", c["r"]));
        }
    }
    for (i, c) in d["lk"].as_array().unwrap().iter().enumerate() {
        let r = digit::dga_lock(&p3s(&c["pts"]), p3(&c["p"]), f(&c["step"]), &tz);
        if r != p3(&c["r"]) {
            e.push(format!("dgaLock #{i}: {r:?} vs {}", c["r"]));
        }
    }
    let idx: Vec<digit::IdxTopo> = isi.topo.iter().filter(|t| t.tampil).map(|t| digit::IdxTopo::baru(&t.l)).collect();
    for (i, c) in d["ts"].as_array().unwrap().iter().enumerate() {
        let r = digit::topo_snap(&idx, f(&c["p"][0]), f(&c["p"][1]), f(&c["tol"]));
        let h = &c["r"];
        let ok = match r {
            None => h.is_null(),
            Some((x, y, z, uj)) => !h.is_null() && x == f(&h[0]) && y == f(&h[1]) && z == f(&h[2]) && (if uj { "v" } else { "s" }) == h[3].as_str().unwrap(),
        };
        if !ok {
            e.push(format!("topoSnap #{i}: {r:?} vs {h}"));
        }
    }
    let l: Vec<[f64; 4]> = d["L"].as_array().unwrap().iter().map(|g| [f(&g[0]), f(&g[1]), f(&g[2]), f(&g[3])]).collect();
    for (i, c) in d["ds"].as_array().unwrap().iter().enumerate() {
        let r = digit::dga_snap(&l, f(&c["p"][0]), f(&c["p"][1]), f(&c["tol"]));
        let h = &c["r"];
        let ok = match r {
            None => h.is_null(),
            Some(q) => !h.is_null() && q[0] == f(&h[0]) && q[1] == f(&h[1]),
        };
        if !ok {
            e.push(format!("dgaSnap #{i}: {r:?} vs {h}"));
        }
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}
