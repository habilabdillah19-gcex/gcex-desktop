//! Paritas a99c `pshEkspor` + `pshKontur` (Pit Studio HTML 0.1.39): STR titik permukaan shell, DTM, outline crest / lantai,
//! selisih volume — semua kandidat + shell RF dari kunci `pitshell_k` (sintetis). Kunci `data/pitshell/shell_str_k.json.gz`
//! dibuat `ekspor_shell_str.js` (Chromium). Tanggal di baris kepala diambil dari kunci.
mod umum;
use ps_core::pitshell::Kisi;
use ps_core::shell_ekspor::ekspor;
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

#[test]
fn ekspor_shell_sama_dengan_html() {
    let k = umum::json("pitshell/pitshell_k.json");
    let ke = umum::json("pitshell/shell_str_k.json");
    let mut beda: Vec<String> = Vec::new();
    let mut n = 0;
    for r in ke.as_array().unwrap() {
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
        let kand: Vec<&Value> = sk["r"]["kand"].as_array().unwrap().iter().chain(sk["r"]["shell"].as_array().unwrap()).collect();
        for o in r["o"].as_array().unwrap() {
            let s = kand[o["i"].as_u64().unwrap() as usize];
            let cells: Vec<usize> = s["cells"].as_array().unwrap().iter().map(|c| c.as_u64().unwrap() as usize).collect();
            let kstr = o["str"].as_str().unwrap();
            let tgl = kstr.lines().next().unwrap().split(',').nth(1).unwrap();
            let e = ekspor(&kisi, f(&s["rl"]), &cells, o["pj"].as_str().unwrap(), tgl).unwrap();
            n += 1;
            let mut m = Vec::new();
            if e.nm != o["nm"].as_str().unwrap() { m.push(format!("nm {}", e.nm)); }
            if e.str_ != kstr { m.push("str".into()); }
            if e.dtm != o["dtm"].as_str().unwrap() { m.push(format!("dtm {} vs {}", e.n_tri, o["nTri"])); }
            if e.outline != o["outline"].as_str().unwrap() { m.push(format!("outline {}/{} vs {}/{}", e.crest, e.lantai, o["crest"], o["lantai"])); }
            if Some(e.dv) != o["dv"].as_f64() { m.push(format!("dv {} vs {}", e.dv, o["dv"])); }
            if !m.is_empty() { beda.push(format!("{nm} #{}: {}", o["i"], m.join(", "))); }
        }
    }
    println!("{n} ekspor shell dibandingkan");
    assert!(n > 30 && beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}
