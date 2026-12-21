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

fn p3s(v: &Value) -> Vec<Vec<[f64; 3]>> {
    v.as_array().unwrap().iter().map(|s| s.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap()]).collect()).collect()
}
fn opt3(v: &Value) -> Option<Vec<f64>> {
    v.as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect())
}

/// `finRoadAdopt` per panggilan (staging sg_0 & sg_1): badan jalan C, potongan string, lo / lo2 / dirv / hi
#[test]
fn adopsi_jalan_final_per_panggilan() {
    let pj = umum::json("stage/stg.pit.json");
    let d = umum::json("stage/sg_k.json");
    let k = Konteks::dari_pit(&pj).expect("konteks").staging().expect("staging");
    let mut e = Vec::new();
    let mut n = 0;
    // sg_0 / sg_1: panggilan dari run staging; fav: varian sintetis sg_0 (area dikecilkan 6 / 14 m, ± prevC → cabang lanjutan)
    for v in ["sg_0", "sg_1", "fav"] {
        let fa: Vec<&Value> =
            if v == "fav" { d["sg_0"]["fav"].as_array().unwrap().iter().collect() } else { d[v]["log"].as_array().unwrap().iter().filter(|x| x["k"] == "fa").collect() };
        let calls: Vec<(Paths, f64, f64, Option<Paths>)> =
            fa.iter().map(|x| (paths(&x["P"]), x["z0"].as_f64().unwrap(), x["z1"].as_f64().unwrap(), if x["prevC"].is_null() { None } else { Some(paths(&x["prevC"])) })).collect();
        let got = batas::uji_adopsi(&k, &l_fin(&pj), &calls);
        for (i, (g, h)) in got.iter().zip(&fa).enumerate() {
            n += 1;
            let r = &h["r"];
            match (g, r.is_null()) {
                (None, true) => {}
                (Some(_), true) | (None, false) => e.push(format!("{v} fa#{i} RL {}: ada {} vs html {}", h["z0"], g.is_some(), !r.is_null())),
                (Some(g), false) => {
                    if let Some(x) = beda(&g.c, &paths(&r["C"])) {
                        e.push(format!("{v} fa#{i} RL {} C: {x}", h["z0"]));
                    }
                    if g.strs != p3s(&r["strs"]) {
                        e.push(format!("{v} fa#{i} RL {} strs {} vs {}", h["z0"], g.strs.len(), r["strs"].as_array().unwrap().len()));
                    }
                    if g.lo.map(|x| x.to_vec()) != opt3(&r["lo"]) || g.lo2.map(|x| x.to_vec()) != opt3(&r["lo2"]) || g.dirv.map(|x| x.to_vec()) != opt3(&r["dirv"]) || g.hi.map(|x| x.to_vec()) != opt3(&r["hi"]) {
                        e.push(format!("{v} fa#{i} RL {} lo/lo2/dirv/hi", h["z0"]));
                    }
                }
            }
        }
    }
    assert!(n >= 150, "rekaman finRoadAdopt {n}");
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}

/// run staging dari dasar tanpa jalan (sg_0): startSet(CL) + genUp jepit + adopsi jalan final → bench, string akhir, peringatan
#[test]
fn staging_tanpa_jalan_sama_dengan_html() {
    staging_sama("stage/stg.pit.json", "stage/sg_k.json", "sg_0", false);
}

/// run staging dari dasar DENGAN jalan (sg_1): jalan staging naik lalu menyambung ke jalan pit final (b.join, joinRoads)
#[test]
fn staging_dengan_jalan_sama_dengan_html() {
    staging_sama("stage/stg.pit.json", "stage/sg_k.json", "sg_1", true);
}

/// a66 staging menempel pit final per sektor: batas staging berjarak < 12 m dari tapak final (2 dari 3 ruas)
#[test]
fn staging_sektor_tanpa_jalan_sama_dengan_html() {
    staging_sama("stage/stg_sec.pit.json", "stage/sec_k.json", "sg_0", false);
}

#[test]
fn staging_sektor_dengan_jalan_sama_dengan_html() {
    staging_sama("stage/stg_sec.pit.json", "stage/sec_k.json", "sg_1", true);
}

fn staging_sama(fp: &str, fk: &str, v: &str, ron: bool) {
    let pj = umum::json(fp);
    let d = &umum::json(fk)[v];
    let mut k = Konteks::dari_pit(&pj).expect("konteks").staging().expect("staging");
    k.ron = ron;
    // per benchStep: masukan st (z, P, FC) dan hasil (stop, crest, toe, next.P, next.FC, warn)
    let hl: Vec<&Value> = d["log"].as_array().unwrap().iter().filter(|x| x["k"] == "bs").collect();
    let mut e = Vec::new();
    let mut i = 0;
    let op = ps_core::desain::Opsi::default();
    let h = ps_core::desain::buat_pit_jejak(&k, &op, &mut |j| {
        let Some(x) = hl.get(i) else {
            e.push(format!("benchStep#{i} lebih banyak dari html"));
            return;
        };
        let (st, r) = (&x["st"], &x["r"]);
        let opt = |v: &Value| if v.is_null() { None } else { Some(paths(v)) };
        let sama = |a: Option<&Paths>, h: Option<Paths>| match (a, h) {
            (None, None) => true,
            (Some(a), Some(h)) => beda(a, &h).is_none(),
            (Some(a), None) => a.is_empty(),
            (None, Some(h)) => h.is_empty(),
        };
        let mut m = Vec::new();
        if j.z != st["z"].as_f64().unwrap() || beda(j.p, &paths(&st["P"])).is_some() {
            m.push("st.P");
        }
        if !sama(j.fc, opt(&st["FC"])) {
            m.push("st.FC");
        }
        if j.stop != r["stop"].as_str() {
            m.push("stop");
        }
        let b = &r["bench"];
        if !sama(j.crest, if b.is_null() { None } else { opt(&b["crest"]) }) || !sama(j.toe, if b.is_null() { None } else { opt(&b["toe"]) }) {
            m.push("bench");
        }
        let nx = &r["next"];
        if !sama(j.next, if nx.is_null() { None } else { opt(&nx["P"]) }) {
            m.push("next.P");
        }
        if !sama(j.next_fc, if nx.is_null() { None } else { opt(&nx["FC"]) }) {
            m.push("next.FC");
        }
        let hw: Vec<String> = r["warn"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).collect();
        if j.warn != hw.as_slice() {
            m.push("warn");
        }
        if !m.is_empty() {
            e.push(format!("benchStep#{i} RL {}: {}", j.z, m.join(", ")));
        }
        i += 1;
    })
    .expect("buat_pit");
    if i != hl.len() {
        e.push(format!("jumlah benchStep {i} vs {}", hl.len()));
    }
    let hw: Vec<String> = d["warn"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).collect();
    if h.warn != hw {
        e.push(format!("warn\n  rust {:?}\n  html {:?}", h.warn, hw));
    }
    let hb = d["B"].as_array().unwrap();
    if h.bench.len() != hb.len() {
        e.push(format!("jumlah bench {} vs {}", h.bench.len(), hb.len()));
    }
    for (a, b) in h.bench.iter().zip(hb) {
        if a.zt != b["zt"].as_f64().unwrap() || beda(&a.toe, &paths(&b["toe"])).is_some() || beda(&a.crest, &paths(&b["crest"])).is_some() {
            e.push(format!("bench RL {} toe/crest", a.zt));
        }
    }
    let hs = d["S"].as_array().unwrap();
    if h.s.len() != hs.len() {
        e.push(format!("jumlah string {} vs {}", h.s.len(), hs.len()));
    }
    for (i, (a, s)) in h.s.iter().zip(hs).enumerate() {
        let hp = &p3s(&serde_json::json!([s["pts"]]))[0];
        if a.t != s["t"].as_str().unwrap() || a.z != s["z"].as_f64().unwrap() || &a.pts != hp {
            e.push(format!("string #{i} {} RL {} ({} vs {} titik)", a.t, a.z, a.pts.len(), hp.len()));
        }
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}

/// a9 `joinRoads` dengan varian sintetis (RL sambung 250/270/290 × crest teratas dikecilkan 0/80/150 m)
#[test]
fn join_roads_varian() {
    let pj = umum::json("stage/stg.pit.json");
    let d = umum::json("stage/sg_k.json");
    let k = Konteks::dari_pit(&pj).expect("konteks").staging().expect("staging");
    let jv = d["sg_1"]["jrv"].as_array().unwrap();
    let var: Vec<(f64, Paths, f64)> = jv.iter().map(|x| (x["zj"].as_f64().unwrap(), paths(&x["crest"]), x["zc"].as_f64().unwrap())).collect();
    let got = batas::uji_join_roads(&k, &l_fin(&pj), &var);
    let mut e = Vec::new();
    for (g, h) in got.iter().zip(jv) {
        let hr: Vec<(f64, Vec<[f64; 3]>)> = h["r"].as_array().unwrap().iter().map(|s| (s["z"].as_f64().unwrap(), p3s(&serde_json::json!([s["pts"]]))[0].clone())).collect();
        if *g != hr {
            e.push(format!("RL sambung {} crest {} cincin: {} vs {} potong", h["zj"], var.len(), g.len(), hr.len()));
        }
    }
    assert_eq!(got.len(), 9);
    assert!(e.is_empty(), "{}", e.join("\n"));
}
