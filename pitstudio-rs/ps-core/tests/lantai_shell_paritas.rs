//! Paritas a100 `pshLantaiShell` (Pit Studio HTML 0.1.39): lantai shell → poligon dasar "Pit final dari lantai shell", sudut
//! bulat & tajam, semua kandidat + shell RF dari kunci `pitshell_k` (data sintetis). Kunci `data/pitshell/lantai_shell_k.json.gz`
//! dibuat `ekspor_lantai_shell.js` (Chromium).
mod umum;
use ps_core::desain::klip::{Kl, Sudut};
use ps_core::pitshell::{Kisi, lantai_shell};
use serde_json::Value;
use std::cell::Cell;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

#[test]
fn lantai_shell_sama_dengan_html() {
    let k = umum::json("pitshell/pitshell_k.json");
    let kl_ = umum::json("pitshell/lantai_shell_k.json");
    let mut beda: Vec<String> = Vec::new();
    let mut n = 0;
    for r in kl_.as_array().unwrap() {
        let nm = r["nm"].as_str().unwrap();
        let sk = k.as_array().unwrap().iter().find(|x| x["nm"] == nm).unwrap();
        let g = &sk["g"];
        let v = |x: &Value, nul: f64| -> Vec<f64> { x.as_array().unwrap().iter().map(|y| if y.is_null() { nul } else { f(y) }).collect() };
        let kisi = Kisi {
            x0: f(&g["x0"]),
            y0: f(&g["y0"]),
            zb: f(&g["zb"]),
            nx: g["nx"].as_u64().unwrap() as usize,
            ny: g["ny"].as_u64().unwrap() as usize,
            nz: g["nz"].as_u64().unwrap() as usize,
            b: f(&g["B"]),
            topo: v(&g["topo"], f64::NAN),
            pit: v(&g["pit"], f64::INFINITY),
            wil: g["wil"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect(),
        };
        let cor = if r["cor"] == "miter" { Sudut::Miter } else { Sudut::Round };
        let kl = Kl { o: [0.0, 0.0, 0.0], cor: Cell::new(cor), ujung_bulat: true };
        let shells: Vec<&Value> = sk["r"]["kand"].as_array().unwrap().iter().chain(sk["r"]["shell"].as_array().unwrap()).filter(|s| s["cells"].as_array().is_some_and(|c| !c.is_empty())).collect();
        let o = r["o"].as_array().unwrap();
        if shells.len() != o.len() {
            beda.push(format!("{nm}: jumlah shell {} vs {}", shells.len(), o.len()));
            continue;
        }
        for (i, (s, ko)) in shells.iter().zip(o).enumerate() {
            let cells: Vec<usize> = s["cells"].as_array().unwrap().iter().map(|c| c.as_u64().unwrap() as usize).collect();
            let h = lantai_shell(&kl, &kisi, &cells);
            n += 1;
            let kp = ko["P"].as_array().unwrap();
            let sama_zf = if h.zf.is_nan() { ko["zf"].is_null() } else { ko["zf"].as_f64() == Some(h.zf) };
            let mut ok = sama_zf && h.p.len() == kp.len() && Value::from(h.n) == ko["n"];
            for (a, b) in h.p.iter().zip(kp) {
                let rr: Vec<[f64; 2]> = b["r"].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect();
                if a.0 != rr || b["a"].as_f64() != Some(a.1) {
                    ok = false;
                }
            }
            if !ok {
                beda.push(format!("{nm} {} #{i}: zf {} vs {} · n {} vs {} · P {} vs {}", r["cor"], h.zf, ko["zf"], h.n, ko["n"], h.p.len(), kp.len()));
            }
        }
    }
    println!("{n} lantai shell dibandingkan");
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}
