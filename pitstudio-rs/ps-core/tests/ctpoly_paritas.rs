//! Paritas Catchment → poligon (a98 Pit Studio HTML 0.1.39): simpul & arc bersama (L/R), cincin per catchment, luas, nama layer,
//! DXF dan STR. Kunci `data/catchment/ctpoly_k.json.gz` dibuat `ekspor_ctpoly.js` (Chromium; pencuplik z = sel terdekat grid Z).
use ps_core::catchment::{Opsi, hitung};
use ps_core::catchment_poligon::{bangun, cincin, dxf, layer, luas, str_surpac, terapkan};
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
fn ctpoly_paritas() {
    let mut s = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/catchment/ctpoly_k.json.gz")).unwrap())
        .read_to_string(&mut s)
        .unwrap();
    let k: Value = serde_json::from_str(&s).unwrap();
    let mut beda = Vec::new();
    for sk in k.as_array().unwrap() {
        let nm = sk["nm"].as_str().unwrap();
        let z: Vec<f32> = b64(sk["Z"].as_str().unwrap()).chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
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
        // grid pertama dari kotak untuk menurunkan x0/y1/sel/nx (sama dengan ctCalc)
        let cell = if op.cell > 0.0 { op.cell } else { 2f64.max(((kt[2] - kt[0]).max(kt[3] - kt[1]) / 360.0).ceil()) };
        let nx = 3usize.max(((kt[2] - kt[0]) / cell).floor() as usize);
        let ny = 3usize.max(((kt[3] - kt[1]) / cell).floor() as usize);
        let (x0, y1) = (kt[0], kt[3]);
        let samp = |x: f64, y: f64| {
            let i = ((x - x0) / cell).floor();
            let j = ((y1 - y) / cell).floor();
            if i < 0.0 || j < 0.0 || i >= nx as f64 || j >= ny as f64 { f64::NAN } else { z[j as usize * nx + i as usize] as f64 }
        };
        let mut h = hitung([kt[0], kt[1], kt[2], kt[3]], &samp, &op).unwrap();
        let pg = bangun(&h);
        let v: Vec<[f64; 2]> = sk["V"].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect();
        if pg.v != v {
            beda.push(format!("{nm} V {} vs {}", pg.v.len(), v.len()));
        }
        let a = sk["A"].as_array().unwrap();
        if pg.a.len() != a.len() {
            beda.push(format!("{nm} A {} vs {}", pg.a.len(), a.len()));
        }
        for (x, y) in pg.a.iter().zip(a) {
            let yv: Vec<usize> = y["v"].as_array().unwrap().iter().map(|q| q.as_u64().unwrap() as usize).collect();
            if x.v != yv || x.l as i64 != y["L"].as_i64().unwrap() || x.r as i64 != y["R"].as_i64().unwrap() {
                beda.push(format!("{nm} arc beda {:?} vs {}", x, y));
                break;
            }
        }
        for (l, (rg, ar)) in sk["ring"].as_array().unwrap().iter().zip(sk["ar"].as_array().unwrap()).enumerate() {
            let rr: Vec<Vec<usize>> = rg.as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|q| q.as_u64().unwrap() as usize).collect()).collect();
            if cincin(&pg, l as i32) != rr {
                beda.push(format!("{nm} cincin {l}"));
            }
            if luas(&pg, l as i32) != f(ar) {
                beda.push(format!("{nm} luas {l}: {} vs {}", luas(&pg, l as i32), ar));
            }
        }
        for (c, ly) in h.c.iter().zip(sk["lay"].as_array().unwrap()) {
            if layer(&c.nm) != ly.as_str().unwrap() {
                beda.push(format!("{nm} layer {} vs {}", layer(&c.nm), ly));
            }
        }
        terapkan(&mut h, &pg, op.rain, op.c);
        let d = dxf(&h, &pg, &samp);
        if d != sk["dxf"].as_str().unwrap() {
            beda.push(format!("{nm} dxf beda (panjang {} vs {})", d.len(), sk["dxf"].as_str().unwrap().len()));
        }
        let t = str_surpac(&h, &pg, &samp, "Latihan K", "01/02/2026");
        let ts = sk["str"].as_str().unwrap();
        if t != ts {
            let n = t.lines().zip(ts.lines()).position(|(a, b)| a != b);
            beda.push(format!("{nm} str beda di baris {n:?}: {:?}", n.map(|n| (t.lines().nth(n), ts.lines().nth(n)))));
        }
        println!("{nm}: V {} A {}", pg.v.len(), pg.a.len());
    }
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}
