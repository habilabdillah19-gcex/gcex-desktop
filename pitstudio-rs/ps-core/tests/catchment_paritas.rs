//! Paritas Catchment (a97 ctCalc Pit Studio HTML 0.1.39): label sel, daftar catchment (jenis, nama, sel keluaran, luas, volume,
//! warna), alur air, cekungan nyata/dangkal. Kunci `data/catchment/catchment_k.json.gz` dibuat `ekspor_catchment.js` (Chromium);
//! grid Z yang dicuplik HTML disimpan sehingga algoritmanya diuji terlepas dari interpolasi topografi.
use ps_core::catchment::{Jenis, Opsi, PAL, hitung};
use serde_json::Value;
use std::io::Read;

fn b64(s: &str) -> Vec<u8> {
    let t = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut m = [255u8; 256];
    for (i, &c) in t.iter().enumerate() {
        m[c as usize] = i as u8;
    }
    let (mut o, mut acc, mut nb) = (Vec::new(), 0u32, 0);
    for &c in s.as_bytes() {
        if m[c as usize] == 255 {
            continue;
        }
        acc = (acc << 6) | m[c as usize] as u32;
        nb += 6;
        if nb >= 8 {
            nb -= 8;
            o.push((acc >> nb) as u8);
        }
    }
    o
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

#[test]
fn catchment_paritas() {
    let mut s = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/catchment/catchment_k.json.gz")).unwrap())
        .read_to_string(&mut s)
        .unwrap();
    let k: Value = serde_json::from_str(&s).unwrap();
    let mut beda = Vec::new();
    for sk in k.as_array().unwrap() {
        let nm = sk["nm"].as_str().unwrap();
        let r = &sk["res"];
        let z: Vec<f32> = b64(sk["Z"].as_str().unwrap()).chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let lb: Vec<i32> = b64(sk["lb"].as_str().unwrap()).chunks(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let (x0, y1, cell, nx) = (f(&r["x0"]), f(&r["y1"]), f(&r["cell"]), r["nx"].as_u64().unwrap() as usize);
        let samp = |x: f64, y: f64| {
            let i = ((x - x0) / cell).floor() as usize;
            let j = ((y1 - y) / cell).floor() as usize;
            z[j * nx + i] as f64
        };
        let o = &sk["o"];
        let g = |n: &str, d: f64| o[n].as_f64().unwrap_or(d);
        let op = Opsi {
            cell: g("cell", 0.0),
            fill: g("fill", 2.0),
            thr: g("thr", 0.0),
            rain: g("rain", 100.0),
            c: g("c", 0.8),
            pts: o["pts"].as_array().map(|a| a.iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).unwrap_or_default(),
        };
        let kt: Vec<f64> = sk["kotak"].as_array().unwrap().iter().map(f).collect();
        let h = hitung([kt[0], kt[1], kt[2], kt[3]], &samp, &op).unwrap();
        for (kk, a) in [("x0", h.x0), ("y0", h.y0), ("x1", h.x1), ("y1", h.y1), ("cell", h.cell), ("thr", h.thr), ("fill", h.fill), ("area", h.area), ("un", h.un)] {
            if a != f(&r[kk]) {
                beda.push(format!("{nm} {kk}: {a} vs {}", r[kk]));
            }
        }
        for (kk, a) in [("nx", h.nx), ("ny", h.ny), ("nv", h.nv), ("ndep", h.ndep), ("nshal", h.nshal)] {
            if a as u64 != r[kk].as_u64().unwrap() {
                beda.push(format!("{nm} {kk}: {a} vs {}", r[kk]));
            }
        }
        if h.lb != lb {
            beda.push(format!("{nm} lb: {} sel beda", h.lb.iter().zip(&lb).filter(|(a, b)| a != b).count()));
        }
        let c = r["C"].as_array().unwrap();
        if c.len() != h.c.len() {
            beda.push(format!("{nm} jumlah C {} vs {}", h.c.len(), c.len()));
        }
        for (a, b) in h.c.iter().zip(c) {
            let kj = match a.k {
                Jenis::Titik => "titik",
                Jenis::Cekung => "cekung",
                Jenis::Keluar => "keluar",
            };
            let col = format!("#{:06x}", PAL[a.warna]);
            if kj != b["k"] || a.nm != b["nm"].as_str().unwrap() || a.q as u64 != b["q"].as_u64().unwrap() || a.n as u64 != b["n"].as_u64().unwrap() || col != b["col"].as_str().unwrap() {
                beda.push(format!("{nm} C {} {kj} q{} n{} vs {}", a.nm, a.q, a.n, b));
            }
            for (kk, x) in [("dep", a.dep), ("zlo", a.zlo), ("area", a.area), ("vol", a.vol), ("xy0", a.xy[0]), ("xy1", a.xy[1]), ("xy2", a.xy[2])] {
                let y = if kk.starts_with("xy") { f(&b["xy"][kk[2..].parse::<usize>().unwrap()]) } else { f(&b[kk]) };
                if x != y {
                    beda.push(format!("{nm} C {} {kk}: {x} vs {y}", a.nm));
                }
            }
        }
        let l = r["lines"].as_array().unwrap();
        if l.len() != h.lines.len() {
            beda.push(format!("{nm} jumlah alur {} vs {}", h.lines.len(), l.len()));
        } else {
            for (a, b) in h.lines.iter().zip(l) {
                let p: Vec<[f64; 3]> = b["p"].as_array().unwrap().iter().map(|q| [f(&q[0]), f(&q[1]), f(&q[2])]).collect();
                if a.a != f(&b["a"]) || a.p != p {
                    beda.push(format!("{nm} alur beda (a {} vs {})", a.a, b["a"]));
                    break;
                }
            }
        }
        println!("{nm}: {}x{} C {} alur {} dep {}/{}", h.nx, h.ny, h.c.len(), h.lines.len(), h.ndep, h.nshal);
    }
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda[..beda.len().min(30)].join("\n"));
}
