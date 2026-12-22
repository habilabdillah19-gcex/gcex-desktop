//! Paritas Rainbow Contour (a93 `rbCalc` Pit Studio HTML 0.1.44). Kunci `data/rainbow/rainbow_k.json.gz` dibuat
//! `ekspor_rainbow.js` (Chromium): topografi demo K (A) dan salinan yang digali / ditimbun sintetis (B), grid Float32 ikut.
use ps_core::rainbow::{Opsi, hitung};
use ps_core::tin_pit::{Grid, grid_z};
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
    match v.as_str() {
        Some("inf") => f64::INFINITY,
        Some("-inf") => f64::NEG_INFINITY,
        _ => v.as_f64().unwrap_or(f64::NAN),
    }
}
fn sama(a: f64, b: f64, rel: f64) -> bool {
    a == b || (a - b).abs() <= rel * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn rainbow_paritas() {
    let mut s = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/rainbow/rainbow_k.json.gz")).unwrap())
        .read_to_string(&mut s)
        .unwrap();
    let k: Value = serde_json::from_str(&s).unwrap();
    let g = &k["G"];
    let mk = |key: &str| {
        let z: Vec<f32> = b64(g[key].as_str().unwrap()).chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        Grid { x0: f(&g["x0"]), y0: f(&g["y0"]), cell: f(&g["cell"]), nx: g["nx"].as_u64().unwrap() as usize, ny: g["ny"].as_u64().unwrap() as usize, z }
    };
    let gs = [mk("za"), mk("zb")];
    let kotak = |g: &Grid| [g.x0, g.y0, g.x0 + g.cell * (g.nx - 1) as f64, g.y0 + g.cell * (g.ny - 1) as f64];
    let mut beda = Vec::new();
    for sk in k["o"].as_array().unwrap() {
        let nm = sk["nm"].as_str().unwrap();
        let (a, b) = (&gs[sk["a"].as_u64().unwrap() as usize], &gs[sk["b"].as_u64().unwrap() as usize]);
        let o = &sk["o"];
        let opsi = Opsi {
            kelas_sendiri: o["mode"] == "cus",
            step: f(&o["step"]),
            tol: f(&o["tol"]),
            cell: f(&o["cell"]),
            batas: o["br"].as_str().unwrap_or("").into(),
            warna: o["cc"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(kk, v)| {
                    let h = v.as_str().unwrap().trim_start_matches('#');
                    let x = u32::from_str_radix(h, 16).unwrap();
                    (kk.parse().unwrap(), [(x >> 16) as u8, (x >> 8) as u8, x as u8])
                })
                .collect(),
        };
        let r = hitung(&|x, y| grid_z(a, x, y), kotak(a), &|x, y| grid_z(b, x, y), kotak(b), &opsi).unwrap();
        let h = &sk["res"];
        for (n, v, w) in [
            ("x0", r.x0, f(&h["x0"])),
            ("y0", r.y0, f(&h["y0"])),
            ("cell", r.cell, f(&h["cell"])),
            ("lo", r.lo, f(&h["lo"])),
            ("hi", r.hi, f(&h["hi"])),
            ("zt", r.zt, f(&h["zt"])),
            ("k0", r.k0 as f64, f(&h["k0"])),
            ("k1", r.k1 as f64, f(&h["k1"])),
            ("nx", r.nx as f64, f(&h["nx"])),
            ("ny", r.ny as f64, f(&h["ny"])),
            ("vp", r.vp, f(&h["vp"])),
            ("vn", r.vn, f(&h["vn"])),
            ("ap", r.ap, f(&h["ap"])),
            ("an", r.an, f(&h["an"])),
        ] {
            if !sama(v, w, 1e-9) {
                beda.push(format!("{nm} {n}: {v} ≠ {w}"));
            }
        }
        let bb: Vec<f64> = h["bb"].as_array().unwrap().iter().map(f).collect();
        if r.bb.iter().map(|&v| v as f64).collect::<Vec<_>>() != bb {
            beda.push(format!("{nm} bb {:?} ≠ {bb:?}", r.bb));
        }
        let c = h["C"].as_array().unwrap();
        if c.len() != r.kelas.len() {
            beda.push(format!("{nm} jumlah kelas {} ≠ {}", r.kelas.len(), c.len()));
            continue;
        }
        for (x, y) in r.kelas.iter().zip(c) {
            let rgb: Vec<u8> = y["rgb"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect();
            if x.k as f64 != f(&y["k"]) || x.n as f64 != f(&y["n"]) || x.lo != f(&y["lo"]) || x.hi != f(&y["hi"])
                || !sama(x.area, f(&y["area"]), 1e-12) || !sama(x.vol, f(&y["vol"]), 1e-9) || x.rgb.to_vec() != rgb
            {
                beda.push(format!("{nm} kelas {}: {:?} ≠ {}", x.k, x, y));
            }
        }
    }
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}
