//! Paritas generator mode Puncak pit (BASE.mode = "top", tahap 8e) dengan Pit Studio HTML 0.1.39.
//! Kunci `data/desain/top_k.json.gz` dari `data/desain/ekspor_top.js` (pengubah JSON pada k.pit.json, ditiru di sini).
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

/// pengubah sama dengan ekspor_top.js
fn skenario(nm: &str) -> Konteks {
    let mut pj = umum::json("proyek/k.pit.json");
    let z = match nm {
        "top_285_psb0" => 285,
        "top_poli" => 290,
        "top_tanpa_topo" => 280,
        "top_takik_360" => 360,
        "top_takik_380" => 380,
        "top_lebar_jalan" => 320,
        _ => 300,
    };
    pj["base"]["mode"] = json!("top");
    pj["base"]["z"] = json!(z);
    pj["rOn"] = json!(nm.ends_with("_jalan"));
    match nm {
        "top_300_zmin" => pj["prm"]["pZmin"] = json!("265"),
        "top_285_psb0" => pj["psb"] = json!("0"),
        "top_poli" => {
            pj["base"]["kind"] = json!("poly");
            pj["base"]["src"] = json!([[500820, 9100560], [500990, 9100540], [501010, 9100650], [500900, 9100700], [500810, 9100660]]);
        }
        "top_lebar" | "top_lebar_jalan" => pj["prm"]["vw"] = json!("110"),
        "top_tanpa_topo" => {
            pj["topo"] = json!([]);
            pj["pss"] = json!("0");
            pj["prm"]["pZmin"] = json!("250");
        }
        "top_takik" | "top_takik_360" | "top_takik_380" | "top_takik_jalan" => {
            pj["base"]["kind"] = json!("poly");
            pj["base"]["src"] = json!([[500820, 9100560], [501010, 9100550], [501020, 9100700], [500920, 9100700], [500920, 9100610], [500910, 9100610], [500910, 9100700], [500810, 9100690]]);
        }
        "top_sisir" => {
            pj["base"]["kind"] = json!("poly");
            pj["base"]["src"] = json!([[500800,9100600],[500900,9100600],[500900,9100640],[500894,9100640],[500894,9100740],[500880,9100740],[500880,9100640],[500874,9100640],[500874,9100740],[500860,9100740],[500860,9100640],[500854,9100640],[500854,9100740],[500840,9100740],[500840,9100640],[500834,9100640],[500834,9100740],[500820,9100740],[500820,9100640],[500814,9100640],[500814,9100740],[500800,9100740],[500800,9100640]]);
        }
        _ => {}
    }
    Konteks::dari_pit(&pj).expect("konteks")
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
    if h.zmin != d["zmin"].as_f64().unwrap() {
        e.push(format!("{nm}: zmin {} vs {}", h.zmin, d["zmin"]));
    }
    e
}

#[test]
fn mode_puncak_pit_sama_dengan_html() {
    let d = umum::json("desain/top_k.json");
    let mut e = Vec::new();
    for nm in ["top_300", "top_300_zmin", "top_285_psb0", "top_poli", "top_lebar", "top_tanpa_topo", "top_takik", "top_takik_360", "top_takik_380", "top_sisir", "top_300_jalan", "top_takik_jalan", "top_lebar_jalan"] {
        e.extend(uji(nm, &d[nm]));
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
