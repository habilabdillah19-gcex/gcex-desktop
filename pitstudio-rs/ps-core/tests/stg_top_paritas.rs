//! Paritas staging mode Puncak pit (stg.base.mode = "top", tahap 10d) dengan Pit Studio HTML 0.1.39.
//! Kunci `data/stage/stg_top_k.json.gz` dari `data/desain/data/stage/ekspor_stg_top.js` (pengubah JSON pada k.pit.json, ditiru di sini).
mod umum;
use ps_core::clipper::{IntPoint, Paths};
use ps_core::desain::{Konteks, Opsi};
use serde_json::{Value, json};

fn paths(v: &Value) -> Paths {
    v.as_array().map(|a| a.iter().map(|r| r.as_array().unwrap().iter().map(|q| IntPoint { x: q[0].as_i64().unwrap(), y: q[1].as_i64().unwrap() }).collect()).collect()).unwrap_or_default()
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap()]).collect()
}

/// pengubah sama dengan ekspor_stg_top.js (stg.pit.json, mode stage)
fn skenario(nm: &str) -> Konteks {
    let mut pj = umum::json("stage/stg.pit.json");
    let z = match nm {
        "stg_top_320" | "stg_top_320_jalan" => 320,
        "stg_top_280" => 280,
        "stg_top_poli" | "stg_top_poli_jalan" => 310,
        "stg_top_selatan" | "stg_top_selatan_jalan" => 315,
        _ => 300,
    };
    pj["stg"]["base"]["mode"] = json!("top");
    pj["stg"]["base"]["z"] = json!(z);
    pj["rOn"] = json!(nm.ends_with("_jalan"));
    if nm.contains("poli") {
        pj["stg"]["base"]["kind"] = json!("poly");
        pj["stg"]["base"]["src"] = json!([[500700, 9100470], [500860, 9100540], [500850, 9100600], [500690, 9100530]]);
    }
    if nm.contains("timur") {
        pj["stg"]["base"]["kind"] = json!("poly");
        pj["stg"]["base"]["src"] = json!([[500860, 9100500], [501030, 9100580], [501030, 9100650], [500850, 9100590]]);
    }
    if nm.contains("selatan") {
        pj["stg"]["base"]["kind"] = json!("poly");
        pj["stg"]["base"]["src"] = json!([[500730, 9100410], [500900, 9100500], [500880, 9100580], [500700, 9100500]]);
    }
    Konteks::dari_pit(&pj).expect("konteks").staging().expect("staging")
}

fn uji(nm: &str, d: &Value) -> Vec<String> {
    let k = skenario(nm);
    let jl = d["jejak"].as_array().unwrap();
    let mut e = Vec::new();
    let mut i = 0;
    let h = ps_core::desain::buat_pit_jejak(&k, &Opsi::default(), &mut |j| {
        let Some(x) = jl.get(i) else {
            e.push(format!("{nm}: benchStep#{i} lebih banyak"));
            return;
        };
        let opt = |v: &Value| if v.is_null() { None } else { Some(paths(v)) };
        let mut m = Vec::new();
        if j.up != x["up"].as_bool().unwrap() || j.z != x["z"].as_f64().unwrap() || *j.p != paths(&x["P"]) {
            m.push("st");
        }
        if j.stop != x["stop"].as_str() {
            m.push("stop");
        }
        if j.toe.cloned() != opt(&x["toe"]) || j.crest.cloned() != opt(&x["crest"]) {
            m.push("bench");
        }
        if j.next.cloned() != opt(&x["next"]) {
            m.push("next");
        }
        let hw: Vec<&str> = x["warn"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
        if j.warn.iter().map(|w| w.as_str()).collect::<Vec<_>>() != hw {
            m.push("warn");
        }
        if !m.is_empty() {
            e.push(format!("{nm}: benchStep#{i} {} RL {}: {}", if j.up { "naik" } else { "turun" }, j.z, m.join(", ")));
        }
        i += 1;
    });
    let h = match h {
        Ok(h) => h,
        Err(g) => {
            e.push(format!("{nm}: galat {g}"));
            return e;
        }
    };
    if i != jl.len() {
        e.push(format!("{nm}: jumlah benchStep {i} vs {}", jl.len()));
    }
    let hw: Vec<String> = d["warn"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).collect();
    if h.warn != hw {
        e.push(format!("{nm}: warn {:?} vs {:?}", h.warn, hw));
    }
    let hb = d["B"].as_array().unwrap();
    if h.bench.len() != hb.len() {
        e.push(format!("{nm}: jumlah bench {} vs {}", h.bench.len(), hb.len()));
    }
    for (a, b) in h.bench.iter().zip(hb) {
        if a.zt != b["zt"].as_f64().unwrap() || a.toe != paths(&b["toe"]) || a.crest != paths(&b["crest"]) {
            e.push(format!("{nm}: bench RL {}", a.zt));
        }
    }
    let hs = d["S"].as_array().unwrap();
    if h.s.len() != hs.len() {
        e.push(format!("{nm}: jumlah string {} vs {}", h.s.len(), hs.len()));
    }
    for (n, (a, s)) in h.s.iter().zip(hs).enumerate() {
        if a.t != s["t"].as_str().unwrap() || a.z != s["z"].as_f64().unwrap() || a.pts != pts3(&s["pts"]) {
            e.push(format!("{nm}: string #{n} {} RL {}", a.t, a.z));
        }
    }
    let hi: Vec<String> = d["info"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).collect();
    if h.info != hi {
        e.push(format!("{nm}: info {:?} vs {:?}", h.info, hi));
    }
    if h.zmin != d["zmin"].as_f64().unwrap() {
        e.push(format!("{nm}: zmin {} vs {}", h.zmin, d["zmin"]));
    }
    e
}

#[test]
fn staging_puncak_pit_sama_dengan_html() {
    let d = umum::json("stage/stg_top_k.json");
    let mut e = Vec::new();
    for nm in ["stg_top_300", "stg_top_320", "stg_top_280", "stg_top_300_jalan", "stg_top_320_jalan", "stg_top_poli", "stg_top_poli_jalan", "stg_top_timur", "stg_top_timur_jalan", "stg_top_selatan", "stg_top_selatan_jalan"] {
        e.extend(uji(nm, &d[nm]));
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
