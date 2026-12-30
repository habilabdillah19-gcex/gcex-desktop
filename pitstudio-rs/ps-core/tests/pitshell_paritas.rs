//! Paritas Optimasi pit shell (a99b PSC Pit Studio HTML 0.1.39): agg, polaLereng, run (kandidat lantai + shell bersarang RF).
//! Data sintetis; kunci `data/pitshell/pitshell_k.json.gz` dibuat `ekspor_pitshell.js` (Chromium).
mod umum;
use ps_core::pitshell::{BlokIn, Ekon, Kisi, OpsiRun, ShellOut, Voxel, agg, pola_lereng, run};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn vf(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}
fn vi(v: &Value, inf: f64) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(inf)).collect()
}
fn sama(a: f64, b: &Value) -> bool {
    if a.is_nan() || a.is_infinite() { b.is_null() } else { b.as_f64() == Some(a) }
}

fn cek_out(nm: &str, a: &ShellOut, b: &Value, beda: &mut Vec<String>) {
    if b["kosong"].as_bool() == Some(true) {
        if !a.kosong {
            beda.push(format!("{nm}: harus kosong"));
        }
        return;
    }
    for (k, x) in [("rl", a.rl), ("ton", a.ton), ("ore", a.ore), ("g", a.g), ("wv", a.wv), ("sr", a.sr), ("val", a.val), ("sel", a.sel as f64)] {
        if !sama(x, &b[k]) {
            beda.push(format!("{nm} {k}: {x} vs {}", b[k]));
        }
    }
    if !b["komp"].is_null() && a.komp as f64 != f(&b["komp"]) {
        beda.push(format!("{nm} komp {} vs {}", a.komp, b["komp"]));
    }
    let c: Vec<usize> = b["cells"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
    if a.cells != c {
        beda.push(format!("{nm} cells {} vs {}", a.cells.len(), c.len()));
    }
}

#[test]
fn pitshell_sama_dengan_html() {
    let h = umum::json("pitshell/pitshell_k.json");
    let mut beda = Vec::new();
    let campur = umum::json("pitshell/pitshell_campur.json");
    for s in h.as_array().unwrap().iter().chain(campur.as_array().unwrap()) {
        let nm = s["nm"].as_str().unwrap();
        let g = &s["g"];
        let us = |k: &str| g[k].as_u64().unwrap() as usize;
        let kisi = Kisi {
            x0: f(&g["x0"]),
            y0: f(&g["y0"]),
            zb: f(&g["zb"]),
            nx: us("nx"),
            ny: us("ny"),
            nz: us("nz"),
            b: f(&g["B"]),
            topo: vf(&g["topo"]),
            pit: vi(&g["pit"], f64::INFINITY),
            wil: g["wil"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect(),
        };
        let e = &s["ec"];
        let ec = Ekon {
            cut: f(&e["cut"]),
            rec: f(&e["rec"]),
            price: f(&e["price"]),
            proc_: f(&e["proc"]),
            mine: f(&e["mine"]),
            sgc: f(&e["sgc"]),
            d_ore: e["dOre"].as_f64().unwrap_or(0.0),
            mine_k: e.get("mineK").map(vf),
        };
        let hv = &s["V"];
        let v = if s["b"].is_null() {
            Voxel { ton: vf(&hv["ton"]), ore: vf(&hv["ore"]), met: vf(&hv["met"]), wv: vf(&hv["wv"]), st: hv["st"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect() }
        } else {
            let b = &s["b"];
            let (x, y, z, vol, sg, gr) = (vf(&b["x"]), vf(&b["y"]), vf(&b["z"]), vf(&b["vol"]), vf(&b["sg"]), vf(&b["gr"]));
            // skenario blok_campur: blok 80 … 5 m yang tidak sejajar voxel (kunci HTML 0.1.54)
            let uk: Option<Vec<[f32; 3]>> = b["s"].as_array().map(|l| l.iter().map(|s| [s[0].as_f64().unwrap() as f32, s[1].as_f64().unwrap() as f32, s[2].as_f64().unwrap() as f32]).collect());
            let v = agg(&kisi, &BlokIn { x: &x, y: &y, z: &z, vol: &vol, uk: uk.as_deref(), sg: Some(&sg), gr: &gr }, &ec);
            for (k, a) in [("ton", &v.ton), ("ore", &v.ore), ("met", &v.met), ("wv", &v.wv)] {
                let nb = a.iter().zip(hv[k].as_array().unwrap()).filter(|(p, q)| !sama(**p, q)).count();
                if nb > 0 {
                    beda.push(format!("{nm} agg {k}: {nb} beda"));
                }
            }
            if v.st.iter().zip(hv["st"].as_array().unwrap()).any(|(p, q)| *p as u64 != q.as_u64().unwrap()) {
                beda.push(format!("{nm} agg st beda"));
            }
            v
        };
        let op = &s["op"];
        let o = OpsiRun {
            ang: f(&op["ang"]),
            ang_k: op.get("angK").map(vf),
            level: f(&op["level"]),
            w: f(&op["W"]),
            sr: f(&op["sr"]),
            top: op["top"].as_u64().unwrap() as usize,
            rf: vf(&op["rf"]),
        };
        let pl = pola_lereng(o.ang, kisi.b, o.level);
        let hp: Vec<(i32, i32, i32)> = s["pola"].as_array().unwrap().iter().map(|t| (t[0].as_i64().unwrap() as i32, t[1].as_i64().unwrap() as i32, t[2].as_i64().unwrap() as i32)).collect();
        if pl != hp {
            beda.push(format!("{nm} pola {} vs {}", pl.len(), hp.len()));
        }
        let r = run(&v, &kisi, &ec, &o, None);
        let hr = &s["r"];
        for (k, a) in [("best", r.best as f64), ("nKand", r.n_kand as f64), ("nodes", r.nodes as f64), ("skala", r.skala)] {
            if a != f(&hr[k]) {
                beda.push(format!("{nm} {k}: {a} vs {}", hr[k]));
            }
        }
        let hk = hr["kand"].as_array().unwrap();
        if r.kand.len() != hk.len() {
            beda.push(format!("{nm} jumlah kand {} vs {}", r.kand.len(), hk.len()));
        }
        for (i, (a, b)) in r.kand.iter().zip(hk).enumerate() {
            cek_out(&format!("{nm} kand{i}"), a, b, &mut beda);
        }
        let hs = hr["shell"].as_array().unwrap();
        assert_eq!(r.shell.len(), hs.len(), "{nm} jumlah shell");
        for (i, (a, b)) in r.shell.iter().zip(hs).enumerate() {
            cek_out(&format!("{nm} shell{i}"), a, b, &mut beda);
        }
    }
    assert!(beda.is_empty(), "{} selisih:\n{}", beda.len(), beda[..beda.len().min(20)].join("\n"));
}
