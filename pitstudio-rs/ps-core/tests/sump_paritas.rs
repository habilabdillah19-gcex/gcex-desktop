//! Paritas Edit pit → Perdalam dengan poligon sump (a6 runDeepen + ED.dzone Pit Studio HTML 0.1.50) pada demo K: pit Desain baru (dengan / tanpa jalan)
//! dimuat sebagai pit lama (oldS, estOld), jalan lama diukur (rampMeasure), lalu diperdalam 10 / 25 / 15 m (dua dengan
//! pushback). Kunci `data/edit/sump_k.json.gz` dibuat `ekspor_sump.js` (Chromium).
mod umum;
use ps_core::desain::edit;
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}
fn sama(a: f64, b: &Value) -> bool {
    if a.is_nan() { b.is_null() } else { b.as_f64() == Some(a) }
}

#[test]
fn sump_sama_dengan_html() {
    umum::kunci_baru();
    let k = umum::json("edit/sump_k.json");
    let mut pj = umum::json("proyek/k.pit.json");
    let mut beda: Vec<String> = Vec::new();
    for sk in k.as_array().unwrap() {
        let nm = sk["nm"].as_str().unwrap();
        pj["rOn"] = sk["ron"].clone();
        let l: Vec<Vec<[f64; 3]>> = sk["L"].as_array().unwrap().iter().map(pts3).collect();
        let zona: Vec<Vec<[f64; 2]>> = sk["Z"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect();
        let zt = f(&sk["zt"]);
        let (jl, lm) = (sk["edzr"].as_bool().unwrap(), f(&sk["edzf"]));
        match (edit::perdalam_sump(&pj, &l, zt, &zona, jl, lm), sk["galat"].as_str()) {
            (Err(g), Some(kg)) => {
                if g != kg {
                    beda.push(format!("{nm}: galat «{g}» vs «{kg}»"));
                }
            }
            (Err(g), None) => beda.push(format!("{nm}: galat {g}")),
            (Ok(_), Some(kg)) => beda.push(format!("{nm}: tanpa galat, kunci «{kg}»")),
            (Ok(h), None) => {
                let o = &sk["out"];
                let os = o["S"].as_array().unwrap();
                println!("{nm}: S {} vs {} · n {} vs {} · zmin {} vs {} · mode {}", h.s.len(), os.len(), h.n, o["n"], h.zmin, o["zmin"], h.mode);
                if h.n as f64 != f(&o["n"]) || !sama(h.zmin, &o["zmin"]) {
                    beda.push(format!("{nm}: n/zmin beda"));
                }
                if h.s.len() != os.len() {
                    beda.push(format!("{nm}: jumlah string {} vs {}", h.s.len(), os.len()));
                }
                let nb = h.s.iter().zip(os).filter(|(a, b)| a.0 != b["t"].as_str().unwrap() || !sama(a.1, &b["z"]) || a.2 != pts3(&b["pts"])).count();
                if nb > 0 {
                    beda.push(format!("{nm}: {nb} string beda"));
                }
                let foot: Vec<Vec<[f64; 2]>> = o["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect();
                if h.foot != foot {
                    beda.push(format!("{nm}: foot beda"));
                }
                match ps_core::pit_final::perdalam_sump(&pj, &l, zt, &zona, jl, lm) {
                    Ok((pf, _)) => {
                        let kv = f(&o["vol"]);
                        if (pf.vol.tot - kv).abs() > 1e-6 * kv.abs().max(1.0) {
                            beda.push(format!("{nm}: vol {} vs {}", pf.vol.tot, kv));
                        }
                    }
                    Err(g) => beda.push(format!("{nm}: pit_final galat {g}")),
                }
            }
        }
    }
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}
