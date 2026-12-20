//! Paritas staging (tahap 10) dengan Pit Studio HTML 0.1.39 — kunci `data/stage/*` dari `data/stage/ekspor_stage.js`.
mod umum;
use ps_core::clipper::{IntPoint, Paths};
use ps_core::desain::{Konteks, batas};
use serde_json::Value;

fn paths(v: &Value) -> Paths {
    v.as_array().map(|a| a.iter().map(|r| r.as_array().unwrap().iter().map(|q| IntPoint { x: q[0].as_i64().unwrap(), y: q[1].as_i64().unwrap() }).collect()).collect()).unwrap_or_default()
}
fn l_fin(pj: &Value) -> Vec<Vec<[f64; 3]>> {
    pj["fin"]["L"].as_array().unwrap().iter().map(|s| s.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap()]).collect()).collect()
}
fn beda(a: &Paths, h: &Paths) -> Option<String> {
    if a.len() != h.len() {
        return Some(format!("cincin {} vs html {}", a.len(), h.len()));
    }
    for (i, (x, y)) in a.iter().zip(h).enumerate() {
        if x != y {
            return Some(format!("cincin#{i} titik {} vs {}", x.len(), y.len()));
        }
    }
    None
}

/// FIN dari string pit final tersimpan (`finFromL`): level RL, tapak, raster, limAt di 168 RL/jenis × 2 varian (asli, potong), rasSec
#[test]
fn fin_dari_project_sama_dengan_html() {
    let pj = umum::json("stage/stg.pit.json");
    let dd = umum::json("stage/fin_k.json");
    let k = Konteks::dari_pit(&pj).expect("konteks");
    let mut e = Vec::new();
    for v in ["asli", "potong"] {
    let d = &dd[v];
    let l = if d["L"].is_null() { l_fin(&pj) } else { l_fin(&serde_json::json!({"fin": {"L": d["L"]}})) };
    let lim: Vec<(f64, String)> = d["lim"].as_array().unwrap().iter().map(|e| (e["z"].as_f64().unwrap(), e["k"].as_str().unwrap().to_string())).collect();
    let lim_r: Vec<(f64, &str)> = lim.iter().map(|(z, k)| (*z, k.as_str())).collect();
    let ras: Vec<f64> = d["ras"].as_array().unwrap().iter().map(|e| e["z"].as_f64().unwrap()).collect();
    let f = batas::uji_fin(&k, &l, &lim_r, &ras);
    let hl = d["lv"].as_array().unwrap();
    if f.lv.len() != hl.len() {
        e.push(format!("level {} vs {}", f.lv.len(), hl.len()));
    }
    for (a, h) in f.lv.iter().zip(hl) {
        if a.z != h["z"].as_f64().unwrap() {
            e.push(format!("level z {} vs {}", a.z, h["z"]));
        }
        if let Some(x) = beda(&a.p, &paths(&h["P"])) {
            e.push(format!("{v} level {} P: {x}", a.z));
        }
        if let Some(x) = beda(&a.c, &paths(&h["C"])) {
            e.push(format!("{v} level {} C: {x}", a.z));
        }
    }
    if let Some(x) = beda(&f.foot_p, &paths(&d["footP"])) {
        e.push(format!("{v} footP: {x}"));
    }
    if f.zmin != d["zmin"].as_f64().unwrap() || f.zmax != d["zmax"].as_f64().unwrap() {
        e.push("zmin/zmax".into());
    }
    let g = f.grid.as_ref().expect("grid");
    let hg = &d["grid"];
    if hg.is_null() {
    } else if (g.0, g.1) != (hg["nx"].as_u64().unwrap() as usize, hg["ny"].as_u64().unwrap() as usize) || g.2 != hg["x0"].as_f64().unwrap() || g.3 != hg["y0"].as_f64().unwrap() || g.4 != hg["cell"].as_f64().unwrap() {
        e.push("grid ukuran / asal".into());
    } else {
        let nb = g.5.iter().zip(hg["Z"].as_array().unwrap()).filter(|(a, h)| match h.as_f64() { Some(v) => **a as f64 != v, None => !a.is_nan() }).count();
        if nb > 0 {
            e.push(format!("grid Z beda {nb} sel"));
        }
    }
    assert_eq!((f.lim.len(), f.ras.len()), (d["lim"].as_array().unwrap().len(), d["ras"].as_array().unwrap().len()));
    for (i, (a, h)) in f.lim.iter().zip(d["lim"].as_array().unwrap()).enumerate() {
        if let Some(x) = beda(a, &paths(&h["L"])) {
            e.push(format!("{v} limAt#{i} RL {} {}: {x}", h["z"], h["k"]));
        }
    }
    for (a, h) in f.ras.iter().zip(d["ras"].as_array().unwrap()) {
        if let Some(x) = beda(a, &paths(&h["P"])) {
            e.push(format!("{v} rasSec RL {}: {x}", h["z"]));
        }
    }
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}
