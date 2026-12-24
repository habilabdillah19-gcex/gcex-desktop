//! Paritas a100 `pshSurf` (permukaan pit shell berwarna nilai kolom) dan `pshGarisRf` (garis crest shell bersarang), Pit Studio HTML
//! 0.1.45. Kunci `data/pitshell/shell_nilai_k.json.gz` (`ekspor_shell_nilai.js`, Chromium) dari kisi & shell sintetis `pitshell_k`:
//! posisi, warna, indeks dibandingkan bit demi bit (f32) lewat sidik FNV.
mod umum;
use ps_core::pitshell::{Isian, Kisi, Voxel, permukaan_nilai, warna_rf};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn vf(v: &Value, nul: f64) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|y| y.as_f64().unwrap_or(nul)).collect()
}
fn fnv(b: impl Iterator<Item = u8>) -> u64 {
    b.fold(0x811c_9dc5u32, |h, x| (h ^ x as u32).wrapping_mul(0x0100_0193)) as u64
}

#[test]
fn permukaan_nilai_sama_dengan_html() {
    let k = umum::json("pitshell/pitshell_k.json");
    let kn = umum::json("pitshell/shell_nilai_k.json");
    let (mut beda, mut n): (Vec<String>, usize) = (Vec::new(), 0);
    for (sk, r) in k.as_array().unwrap().iter().zip(kn.as_array().unwrap()) {
        let nm = r["nm"].as_str().unwrap();
        assert_eq!(sk["nm"], r["nm"]);
        let (g, e, hv) = (&sk["g"], &sk["ec"], &sk["V"]);
        let us = |k: &str| g[k].as_u64().unwrap() as usize;
        let kisi = Kisi {
            x0: f(&g["x0"]),
            y0: f(&g["y0"]),
            zb: f(&g["zb"]),
            nx: us("nx"),
            ny: us("ny"),
            nz: us("nz"),
            b: f(&g["B"]),
            topo: vf(&g["topo"], f64::NAN),
            pit: vf(&g["pit"], f64::INFINITY),
            wil: Vec::new(),
        };
        let v = Voxel { ton: vf(&hv["ton"], f64::NAN), ore: vf(&hv["ore"], f64::NAN), met: vf(&hv["met"], f64::NAN), wv: vf(&hv["wv"], f64::NAN), st: Vec::new() };
        let p = Isian { rec: f(&e["rec"]), price: f(&e["price"]), proc_: f(&e["proc"]), mo: 1.25, mine: f(&e["mine"]), ..Isian::default() };
        let mk = e.get("mineK").map(|m| vf(m, f64::NAN));
        let o = vf(&r["O"], 0.0);
        let shells: Vec<&Value> = sk["r"]["kand"].as_array().unwrap().iter().chain(sk["r"]["shell"].as_array().unwrap()).collect();
        for (i, (s, q)) in shells.iter().zip(r["o"].as_array().unwrap()).enumerate() {
            if q.is_null() {
                continue;
            }
            let cells: Vec<usize> = s["cells"].as_array().unwrap().iter().map(|c| c.as_u64().unwrap() as usize).collect();
            let h = permukaan_nilai(&v, &kisi, &p, mk.as_deref(), &cells);
            n += 1;
            let pos = fnv(h.pos.iter().flat_map(|p| [p[0] - o[0], p[2] - o[2], -(p[1] - o[1])]).flat_map(|x| (x as f32).to_le_bytes()));
            let col = fnv(h.col.iter().flatten().flat_map(|x| (*x as f32).to_le_bytes()));
            let idx = fnv(h.idx.iter().flat_map(|x| x.to_le_bytes()));
            let ok = [h.pos.len() as u64 == q["n"].as_u64().unwrap(), h.sk == f(&q["sk"]), pos == q["pos"].as_u64().unwrap(), col == q["col"].as_u64().unwrap(), idx == q["idx"].as_u64().unwrap()];
            if ok.contains(&false) {
                beda.push(format!("{nm} #{i}: [n, sk, pos, col, idx] = {ok:?} · sk {} vs {} · c0 {:?} vs {}", h.sk, q["sk"], &h.col[..2], q["c0"]));
            }
        }
        // garis crest shell bersarang: warna tiap RF + jumlah garis
        let rf: Vec<&&Value> = shells.iter().filter(|s| !s["rf"].is_null() && s["kosong"] != true && s["cells"].as_array().is_some_and(|c| !c.is_empty())).collect();
        let kr = r["rf"].as_array().unwrap();
        assert_eq!(rf.len(), kr.len(), "{nm}: jumlah RF");
        let mut garis = 0;
        for (i, (s, q)) in rf.iter().zip(kr).enumerate() {
            let c = warna_rf(if rf.len() > 1 { i as f64 / (rf.len() - 1) as f64 } else { 1.0 });
            let hx = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
            if q[1] != hx.as_str() || f(&s["rf"]) != f(&q[0]) {
                beda.push(format!("{nm} RF #{i}: {hx} vs {}", q[1]));
            }
            let mut m = vec![false; kisi.nx * kisi.ny];
            for c in s["cells"].as_array().unwrap() {
                m[c.as_u64().unwrap() as usize % (kisi.nx * kisi.ny)] = true;
            }
            garis += ps_core::shell_ekspor::kontur(&m, &kisi).len();
        }
        if r["nrf"] != garis {
            beda.push(format!("{nm}: garis RF {garis} vs {}", r["nrf"]));
        }
    }
    println!("{n} permukaan dibandingkan");
    assert!(n > 25 && beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}
