//! Paritas blok tambang + cadangan (mbCalc) native terhadap Pit Studio HTML 0.1.39, demo K: cara pusat (TIN presisi),
//! cara pusat (permukaan raster) dan cara proporsional (TIN). Data: `data/cadangan/cadangan_k.json`
//! (`data/cadangan/ekspor_cadangan.js`) + TIN dari `data/tin/tin_k.json`.
mod umum;
use indexmap::IndexMap;
use ps_core::cadangan::{self, Aturan, GridHitung, Kelas, Lantai};
use ps_core::{mdl::ModelBlok, tin};
use serde_json::Value;

fn baca(p: &str) -> Value {
    umum::json(p.strip_prefix("data/").unwrap())
}
fn f64s(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
}
fn f32s(v: &Value) -> Vec<f32> {
    f64s(v).into_iter().map(|x| x as f32).collect()
}
fn i32s(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap() as i32).collect()
}
fn sama(a: f64, b: &Value) -> bool {
    match b.as_f64() {
        Some(b) => a == b || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0),
        None => !a.is_finite(),
    }
}

#[test]
fn cadangan_sama_dengan_html() {
    uji("data/cadangan/cadangan_k.json");
}

/// block model octree rekaan (`data/cadangan/buat_oktree.py`): blok induk 40 x 40 x 20 m dipecah ke sub-blok 5 x 5 x 2,5 m
#[test]
fn cadangan_oktree_sama_dengan_html() {
    uji("data/cadangan/cadangan_oktree.json");
}

fn uji(berkas: &str) {
    let d = baca(berkas);
    let tk = baca("data/tin/tin_k.json");
    let g = &d["grid"];
    let n = |k: &str| g[k].as_f64().unwrap();
    let grid = GridHitung {
        bx: n("bx"),
        by: n("by"),
        ux: n("ux"),
        uy: n("uy"),
        vx: n("vx"),
        vy: n("vy"),
        s0: n("s0"),
        t0: n("t0"),
        nx: g["nx"].as_u64().unwrap() as usize,
        ny: g["ny"].as_u64().unwrap() as usize,
        h: n("h"),
        cx: f64s(&g["cx"]),
        cy: f64s(&g["cy"]),
        z0: f32s(&g["z0"]),
    };
    let _ = Lantai {
        fl: f32s(&d["fl"]),
        cs: i32s(&d["cs"]),
        cb: i32s(&d["cb"]),
        smin: d["smin"].as_i64().unwrap() as i32,
        bmin: d["bmin"].as_i64().unwrap() as i32,
        bh: d["bhE"].as_f64().unwrap(),
    };
    let m = &d["m"];
    let num: IndexMap<String, Vec<f32>> = m["num"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), f32s(v))).collect();
    let model = ModelBlok::dari_larik(f64s(&m["x"]), f64s(&m["y"]), f64s(&m["z"]), f32s(&m["sx"]), f32s(&m["sy"]), f32s(&m["sz"]), num);
    let gt = &d["gt"];
    let kelas: Vec<Kelas> = gt["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| Kelas { nama: r["m"].as_str().unwrap().into(), lo: r["lo"].as_f64().unwrap(), hi: r["hi"].as_f64() })
        .collect();
    let topo_l: Vec<Vec<[f64; 3]>> = tk["topoL"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            l.as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    let a = f64s(p);
                    [a[0], a[1], a[2]]
                })
                .collect()
        })
        .collect();
    let ft = tin::dari_string(&topo_l).unwrap();
    let tn = &tk["des"]["tin"];
    let tri: Vec<u32> = f64s(&tn["T"]).iter().map(|&v| v as u32).collect();
    let fd = tin::tinz_tri(&f64s(&tn["X"]), &f64s(&tn["Y"]), &f64s(&tn["Z"]), &tri).unwrap();
    let mut gagal = Vec::new();
    for (nm, prop, px) in [("pusat_tin", false, true), ("pusat_raster", false, false), ("prop_tin", true, true)] {
        let aturan = Aturan {
            rinci: Default::default(),
            attr: gt["attr"].as_str().unwrap().into(),
            sg: gt["sg"].as_str().filter(|s| !s.is_empty()).map(Into::into),
            sgc: gt["sgc"].as_f64().unwrap(),
            proporsional: prop,
            kelas: kelas.clone(),
            sg_vol: d["sgD"].as_f64().unwrap(),
        };
        let v = &d[nm];
        let lantai = Lantai {
            fl: f32s(&v["fl"]),
            cs: i32s(&v["cs"]),
            cb: i32s(&v["cb"]),
            smin: v["smin"].as_i64().unwrap() as i32,
            bmin: v["bmin"].as_i64().unwrap() as i32,
            bh: d["bhE"].as_f64().unwrap(),
        };
        let grid = GridHitung { z0: f32s(&v["z0"]), cx: grid.cx.clone(), cy: grid.cy.clone(), ..grid };
        let h = cadangan::hitung(&grid, &lantai, Some((&model, px.then_some(&ft), px.then_some(&fd))), &aturan).unwrap();
        let e = d[nm]["L"].as_array().unwrap();
        if h.blok.len() != e.len() {
            gagal.push(format!("{nm}: jumlah blok native {} html {}", h.blok.len(), e.len()));
            continue;
        }
        for (o, x) in h.blok.iter().zip(e) {
            let mut beda = Vec::new();
            if o.key() != x["key"].as_str().unwrap() {
                beda.push(format!("key {} vs {}", o.key(), x["key"]));
            }
            for (k, v) in [
                ("vol", o.vol),
                ("bw", o.bw),
                ("unc", o.unc),
                ("nb", o.nb),
                ("ore", o.ore),
                ("met", o.met),
                ("g", o.g),
                ("waste", o.waste),
                ("wv", o.wv),
                ("tot", o.tot),
                ("sr", o.sr),
                ("zt", o.zt),
                ("top", o.top),
                ("dom", o.dom as f64),
                ("nc", o.nc as f64),
            ] {
                if !sama(v, &x[k]) {
                    beda.push(format!("{k} {v} vs {}", x[k]));
                }
            }
            for (i, v) in o.t.iter().chain(&o.gt).enumerate() {
                let ex = if i < o.t.len() { &x["t"][i] } else { &x["gt"][i - o.t.len()] };
                if !sama(*v, ex) {
                    beda.push(format!("t/gt[{i}] {v} vs {ex}"));
                }
            }
            for (k, v) in &o.xa {
                if !sama(*v, &x["xa"][k]) {
                    beda.push(format!("xa.{k} {v} vs {}", x["xa"][k]));
                }
            }
            if o.xa.len() != x["xa"].as_object().map_or(0, |m| m.len()) {
                beda.push("jumlah xa beda".into());
            }
            if !beda.is_empty() {
                gagal.push(format!("{nm} {}: {}", o.key(), beda.join("; ")));
            }
        }
    }
    assert!(gagal.is_empty(), "{} selisih, mis.:\n{}", gagal.len(), gagal[..gagal.len().min(12)].join("\n"));
}
