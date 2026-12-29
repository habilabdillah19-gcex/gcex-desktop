//! Paritas a23 "Lantai bertingkat + jalan tengah" (TER) pada mode Batas topo dengan Pit Studio HTML 0.1.39.
//! Kunci `data/desain/teras_k.json.gz` dari `data/desain/ekspor_teras.js` (pengubah JSON pada k.pit.json + sumbu TER, ditiru di sini).
mod umum;
use ps_core::clipper::{IntPoint, Paths};
use ps_core::desain::{Konteks, Opsi};
use ps_core::desain::teras::Teras;
use serde_json::{Value, json};

fn paths(v: &Value) -> Paths {
    v.as_array().map(|a| a.iter().map(|r| r.as_array().unwrap().iter().map(|q| IntPoint { x: q[0].as_i64().unwrap(), y: q[1].as_i64().unwrap() }).collect()).collect()).unwrap_or_default()
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap()]).collect()
}

/// pengubah sama dengan ekspor_teras.js
fn skenario(nm: &str) -> Konteks {
    let mut pj = umum::json("proyek/k.pit.json");
    let pl = json!([[500820, 9100560], [500990, 9100540], [501010, 9100650], [500900, 9100700], [500810, 9100660]]);
    let bs = json!([[500700, 9100480], [501060, 9100500], [501080, 9100720], [500720, 9100700]]);
    pj["base"]["mode"] = json!("topo");
    pj["base"]["kind"] = json!("poly");
    pj["base"]["src"] = if nm == "ter_pl" { pl } else { bs };
    pj["base"]["z"] = json!(240);
    pj["rOn"] = json!(false);
    let (line, z0u, land): (Vec<[f64; 2]>, f64, f64) = match nm {
        "ter_bs_ns" => (vec![[500890.0, 9100710.0], [500890.0, 9100490.0]], f64::NAN, 20.0),
        "ter_bs_sn" => (vec![[500890.0, 9100490.0], [500890.0, 9100710.0]], f64::NAN, 20.0),
        "ter_bs_land0" => (vec![[500890.0, 9100710.0], [500890.0, 9100490.0]], f64::NAN, 0.0),
        "ter_bs_z0" => (vec![[500890.0, 9100710.0], [500900.0, 9100600.0], [500880.0, 9100490.0]], 330.0, 25.0),
        _ => (vec![[500900.0, 9100690.0], [500910.0, 9100550.0]], f64::NAN, 20.0),
    };
    let mut k = Konteks::dari_pit(&pj).expect("konteks");
    k.ter = Some(Teras { line, z0u, land });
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
    // baris pertama info = ringkasan TER (terInfo, sebelum runNew)
    let mut h = h;
    if h.info.first().map(|s| s.as_str()) != d["TI"].as_str() {
        e.push(format!("{nm}: TER.info {:?} vs {}", h.info.first(), d["TI"]));
    }
    if !h.info.is_empty() {
        h.info.remove(0);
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
fn lantai_bertingkat_sama_dengan_html() {
    umum::kunci_baru();
    let d = umum::json("desain/teras_k.json");
    let mut e = Vec::new();
    for nm in ["ter_bs_ns", "ter_bs_sn", "ter_bs_land0", "ter_bs_z0", "ter_pl"] {
        e.extend(uji(nm, &d[nm]));
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}
