//! Paritas staging mode Batas topo (stg.base.mode = "topo", tahap 10d-2) dengan Pit Studio HTML 0.1.39.
//! Kunci `data/stage/stg_topo_k.json.gz` dari `data/stage/ekspor_stg_topo.js` (pengubah JSON pada k.pit.json, ditiru di sini).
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

/// pengubah sama dengan ekspor_stg_topo.js (stg.pit.json, mode stage)
fn skenario(nm: &str) -> Konteks {
    let mut pj = umum::json("stage/stg.pit.json");
    let src: Value = match nm.split('_').nth(2).unwrap() {
        "a" => json!([[500700, 9100470], [500900, 9100540], [500880, 9100640], [500690, 9100560]]),
        "t" => json!([[500860, 9100500], [501030, 9100580], [501030, 9100650], [500850, 9100590]]),
        "s" => json!([[500730, 9100410], [500900, 9100500], [500880, 9100580], [500700, 9100500]]),
        "w" => json!([[500600, 9100420], [500760, 9100480], [500740, 9100600], [500590, 9100560]]),
        "n" => json!([[500760, 9100600], [500960, 9100620], [500950, 9100740], [500750, 9100720]]),
        "sw" => json!([[500620, 9100340], [500820, 9100380], [500860, 9100500], [500640, 9100480]]),
        "se" => json!([[500850, 9100450], [501080, 9100560], [501060, 9100660], [500830, 9100560]]),
        "c0" => json!([[500794, 9100402], [501014, 9100441], [500992, 9100571], [500772, 9100532]]),
        "c2" => json!([[500879, 9100472], [501099, 9100511], [501077, 9100641], [500857, 9100602]]),
        "c3" => json!([[500924, 9100502], [501144, 9100541], [501122, 9100671], [500902, 9100632]]),
        "c5" => json!([[500694, 9100342], [500914, 9100381], [500892, 9100511], [500672, 9100472]]),
        x => panic!("skenario {x}"),
    };
    let z = match nm.split('_').nth(2).unwrap() {
        "a" | "t" => 240,
        "sw" | "se" => 260,
        _ => 250,
    };
    pj["stg"]["base"]["mode"] = json!("topo");
    pj["stg"]["base"]["kind"] = json!("poly");
    pj["stg"]["base"]["src"] = src;
    pj["stg"]["base"]["z"] = json!(z);
    pj["rOn"] = json!(nm.ends_with("_jalan") || nm.ends_with("_balik") || nm.ends_with("_tsf"));
    if nm.ends_with("_balik") {
        pj["dir"] = json!(-1);
    }
    Konteks::dari_pit(&pj).expect("konteks").staging().expect("staging")
}

fn uji(nm: &str, d: &Value) -> Vec<String> {
    let k = skenario(nm);
    let jl = d["jejak"].as_array().unwrap();
    let mut e = Vec::new();
    let mut i = 0;
    let h = ps_core::desain::buat_pit_jejak(&k, &Opsi { no_sfroad: nm.ends_with("_tsf"), ..Default::default() }, &mut |j| {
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
fn staging_batas_topo_sama_dengan_html() {
    umum::kunci_baru();
    let d = umum::json("stage/stg_topo_k.json");
    let mut e = Vec::new();
    for nm in ["stg_topo_a", "stg_topo_t", "stg_topo_s", "stg_topo_w", "stg_topo_n", "stg_topo_a_jalan", "stg_topo_t_jalan", "stg_topo_s_jalan", "stg_topo_w_jalan", "stg_topo_n_jalan", "stg_topo_sw_jalan", "stg_topo_se_jalan", "stg_topo_c0_jalan", "stg_topo_c2_jalan", "stg_topo_c3_jalan", "stg_topo_c5_jalan", "stg_topo_c2_balik", "stg_topo_se_tsf", "stg_topo_c0_tsf", "stg_topo_s_tsf"] {
        e.extend(uji(nm, &d[nm]));
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
