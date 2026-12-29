//! Paritas generator mode Batas topo (BASE.mode = "topo", tahap 8e-2) dengan Pit Studio HTML 0.1.39.
//! Kunci `data/desain/topo_k.json.gz` dari `data/desain/ekspor_topo.js` (pengubah JSON pada k.pit.json, ditiru di sini).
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

/// pengubah sama dengan ekspor_topo.js
fn skenario(nm: &str) -> Konteks {
    let mut pj = umum::json("proyek/k.pit.json");
    let tk = json!([[500820, 9100560], [501010, 9100550], [501020, 9100700], [500920, 9100700], [500920, 9100610], [500910, 9100610], [500910, 9100700], [500810, 9100690]]);
    let pl = json!([[500820, 9100560], [500990, 9100540], [501010, 9100650], [500900, 9100700], [500810, 9100660]]);
    let bs = json!([[500700, 9100480], [501060, 9100500], [501080, 9100720], [500720, 9100700]]);
    let src = if nm.contains("takik") || nm == "topo_z243" { tk } else if nm.contains("besar") { bs } else { pl };
    pj["base"]["mode"] = json!("topo");
    pj["base"]["kind"] = json!("poly");
    pj["base"]["src"] = src;
    pj["base"]["z"] = json!(if nm == "topo_z243" { 243 } else { 240 });
    pj["rOn"] = json!(nm.ends_with("_jalan") || nm.contains("tarik") || nm.ends_with("_balik"));
    match nm {
        "topo_zmin" => pj["prm"]["pZmin"] = json!("300"),
        "topo_zmax" => pj["prm"]["pZmax"] = json!("340"),
        "topo_U_jalan" => pj["base"]["src"] = json!([[500760, 9100520], [501040, 9100520], [501040, 9100720], [500960, 9100720], [500960, 9100580], [500880, 9100580], [500880, 9100720], [500760, 9100720]]),
        "topo_U2_jalan" => pj["base"]["src"] = json!([[500760, 9100520], [501040, 9100520], [501040, 9100720], [500980, 9100720], [500980, 9100580], [500860, 9100580], [500860, 9100720], [500760, 9100720]]),
        "topo_U3_balik" => {
            pj["base"]["src"] = json!([[500760, 9100520], [501040, 9100520], [501040, 9100720], [500990, 9100720], [500990, 9100590], [500830, 9100590], [500830, 9100720], [500760, 9100720]]);
            pj["dir"] = json!(-1);
        }
        "topo_luar" => pj["base"]["src"] = json!([[500850, 9099960], [501000, 9099960], [501000, 9100080], [500850, 9100080]]),
        "topo_kecil" => pj["base"]["src"] = json!([[500890, 9100630], [500920, 9100630], [500920, 9100660], [500890, 9100660]]),
        "topo_besar_tarik" => {
            pj["base"]["rs"] = json!([501060, 9100600]);
            pj["base"]["rv"] = json!([-1, 0]);
        }
        "topo_besar_tarik2" => {
            pj["base"]["rs"] = json!([500710, 9100600]);
            pj["base"]["rv"] = json!([1, 0]);
        }
        _ => {}
    }
    let mut k = Konteks::dari_pit(&pj).expect("konteks");
    k.kotak = nm.contains("kotak");
    k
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
fn mode_batas_topo_sama_dengan_html() {
    umum::kunci_baru();
    let d = umum::json("desain/topo_k.json");
    let mut e = Vec::new();
    for nm in ["topo_poli", "topo_takik", "topo_besar", "topo_zmin", "topo_zmax", "topo_z243", "topo_luar", "topo_kecil", "topo_poli_jalan", "topo_besar_jalan", "topo_U_jalan", "topo_U2_jalan", "topo_U3_balik", "topo_takik_jalan", "topo_besar_tarik", "topo_besar_tarik2"] {
        e.extend(uji(nm, &d[nm]));
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
