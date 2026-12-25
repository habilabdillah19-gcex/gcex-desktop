//! Pasangan `alat/bench_jadwal.js`: menjalankan masukan yang sama pada mesin Rust, mencatat waktu tiap ulangan, dan
//! memeriksa blok tiap periode sama persis dengan HTML. `cargo run --release --example bench_jadwal -- <folder> [ulang]`
use ps_core::jadwal::*;
use serde_json::{Value, json};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, ulang) = (&a[1], a.get(2).and_then(|x| x.parse().ok()).unwrap_or(7));
    let baca = |n: String| -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{dir}/{n}.json")).unwrap()).unwrap() };
    let mut ring = baca("js".into());
    let mut beda = 0;
    for k in ring["kasus"].as_array_mut().unwrap() {
        let (u, s) = (k["ukuran"].as_str().unwrap().to_string(), k["strategi"].as_str().unwrap().to_string());
        let inp: InputJadwal = serde_json::from_value(baca(u.clone())).unwrap();
        let v = baca(format!("{u}_{s}"));
        let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq: v["sq"].as_object().unwrap().clone() };
        let fl: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
        let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
        let mut ms = Vec::new();
        let mut h = None;
        for _ in 0..ulang {
            let t = Instant::now();
            h = Some(jalankan(&inp, &cfg, &fl, &kal).unwrap());
            ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let h = h.unwrap();
        let jp = v["periode"].as_array().unwrap();
        let sama = jp.len() == h.periode.len()
            && h.sisa.len() as u64 == v["sisa"].as_u64().unwrap()
            && h.periode.iter().zip(jp).all(|(q, j)| {
                q.lab == j["lab"].as_str().unwrap()
                    && q.miss == j["miss"].as_bool().unwrap()
                    && q.blok.len() == j["blok"].as_array().unwrap().len()
                    && q.blok.iter().zip(j["blok"].as_array().unwrap()).all(|(&i, x)| inp.blok[i].key == x.as_str().unwrap())
            });
        beda += !sama as usize;
        println!("{u} {s:7} {:6} blok {:5} periode {} | {}", inp.blok.len(), h.periode.len(), if sama { "SAMA" } else { "BEDA" }, ms.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" "));
        k["rs_ms"] = json!(ms);
        k["sama"] = json!(sama);
        k["tanpa_ore"] = json!(h.periode.iter().filter(|p| p.ore <= 0.0).count());
        k["ok_pct"] = json!(h.ok_pct);
    }
    std::fs::write(format!("{dir}/bench.json"), serde_json::to_string_pretty(&ring).unwrap()).unwrap();
    println!("beda: {beda}");
    std::process::exit((beda > 0) as i32);
}
