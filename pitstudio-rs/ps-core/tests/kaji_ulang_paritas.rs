//! Paritas pit shell a99c / a100, Pit Studio HTML 0.1.45: sudut geoteknik per RL, gabungan poligon wilayah, kaji ulang pit final
//! (sisa final / shell / dipangkas / ditambah) dan sebab tidak ada shell. Kunci `data/pitshell/kaji_ulang_k.json.gz`.
mod umum;
use ps_core::desain::{Konteks, klip::Kl};
use ps_core::pitshell::{HasilRun, Isian, Kisi, ShellOut, Voxel};
use ps_core::shell_desain::*;
use serde_json::{Value, json};

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn vf(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}
fn kunci() -> Value {
    umum::json("pitshell/kaji_ulang_k.json")
}

#[test]
fn sudut_per_rl_sama_dengan_html() {
    let g = &kunci()["geo"];
    let mut pj = umum::json("proyek/k.pit.json");
    let mut beda = Vec::new();
    for (nm, kc) in [("project", "a"), ("aturan sendiri", "c")] {
        if kc == "c" {
            pj["ovr"] = g["ovr2"].clone();
        }
        let s = sudut_geo(&Konteks::dari_pit(&pj).unwrap());
        let l = g[kc].as_array().unwrap();
        assert!(l.iter().map(|q| f(&q[1]).to_bits()).collect::<std::collections::HashSet<_>>().len() >= 3, "{nm}: sudutnya harus bervariasi");
        beda.extend(l.iter().filter(|q| s(f(&q[0])) != f(&q[1])).map(|q| format!("{nm} RL {}: {} vs {}", q[0], s(f(&q[0])), q[1])));
    }
    assert!(beda.is_empty(), "{}", beda.join("\n"));
}

#[test]
fn poligon_wilayah_digabung() {
    let g = &kunci()["geo"];
    let k = Konteks::dari_pit(&umum::json("proyek/k.pit.json")).unwrap();
    assert_eq!(k.o.to_vec(), vf(&g["O"]));
    let kl = Kl { o: k.o, cor: std::cell::Cell::new(k.corner), ujung_bulat: k.ujung_bulat };
    let mut w: Vec<Vec<[f64; 2]>> = Vec::new();
    for (r, u) in g["ring"].as_array().unwrap().iter().zip(g["u"].as_array().unwrap()) {
        let r: Vec<[f64; 2]> = serde_json::from_value(r.clone()).unwrap();
        w = wilayah_tambah(&kl, &w, &r);
        assert_eq!(serde_json::to_value(&w).unwrap(), serde_json::from_value::<Vec<Vec<[f64; 2]>>>(u["r"].clone()).map(|x| json!(x)).unwrap());
    }
}

#[test]
fn kaji_ulang_sama_dengan_html() {
    let (h, k) = (umum::json("pitshell/pitshell_k.json"), kunci());
    for (s, q) in h.as_array().unwrap().iter().zip(k["R"].as_array().unwrap()) {
        let (nm, g, e, hv) = (s["nm"].as_str().unwrap(), &s["g"], &s["ec"], &s["V"]);
        let us = |k: &str| g[k].as_u64().unwrap() as usize;
        let u8s = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect::<Vec<u8>>();
        let kisi = Kisi { x0: f(&g["x0"]), y0: f(&g["y0"]), zb: f(&g["zb"]), nx: us("nx"), ny: us("ny"), nz: us("nz"), b: f(&g["B"]), topo: vf(&g["topo"]), pit: vf(&g["pit"]), wil: u8s(&g["wil"]) };
        let v = Voxel { ton: vf(&hv["ton"]), ore: vf(&hv["ore"]), met: vf(&hv["met"]), wv: vf(&hv["wv"]), st: u8s(&hv["st"]) };
        let p = Isian { rec: f(&e["rec"]), price: f(&e["price"]), proc_: f(&e["proc"]), mine: f(&e["mine"]), mo: 1.25, ..Default::default() };
        let mk = e.get("mineK").map(vf);
        let d = dalam_final(&kisi, &v, &vf(&q["pitD"]));
        let sh: Vec<&Value> = s["r"]["kand"].as_array().unwrap().iter().chain(s["r"]["shell"].as_array().unwrap()).collect();
        for (i, bd) in q["bd"].as_array().unwrap().iter().enumerate() {
            let cells: Vec<usize> = if i == 0 { Vec::new() } else { sh[i - 1]["cells"].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect()).unwrap_or_default() };
            for (j, ((n, a), b)) in banding(&kisi, &v, &p, mk.as_deref(), &d, &cells).iter().zip(bd.as_array().unwrap()).enumerate() {
                let r = json!([n, a.ton, a.ore, a.g, a.sr, a.val]);
                let sama = b[0] == r[0] && (1..6).all(|k| if b[k].is_null() { r[k].is_null() } else { f(&b[k]) == f(&r[k]) });
                assert!(sama, "{nm} pilihan {i} bagian {j}: {r} vs {b}");
            }
        }
        // sebab tidak ada shell
        let kand = |val: Option<f64>| -> Vec<ShellOut> {
            let n = |x: &Value, k: &str| x[k].as_f64().unwrap_or(f64::INFINITY);
            s["r"]["kand"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| ShellOut { rf: f64::NAN, kosong: false, rl: 0.0, komp: 1, sel: 0, ton: n(x, "ton"), ore: n(x, "ore"), g: n(x, "g"), wv: n(x, "wv"), sr: n(x, "sr"), val: val.unwrap_or(n(x, "val")), cells: Vec::new() })
                .collect()
        };
        let run = |best: i64, kand: Vec<ShellOut>| HasilRun { kand, best, n_kand: 0, nodes: 0, skala: 1.0, shell: Vec::new() };
        for (r, h) in [run(0, kand(None)), run(-1, kand(None)), run(-1, kand(Some(-1.0))), run(-1, Vec::new())].iter().zip(q["rek"].as_array().unwrap()) {
            let (j, m, u) = match sebab_kosong(r) {
                None => (0, None, None),
                Some(SebabKosong::TanpaLantai) => (1, None, None),
                Some(SebabKosong::SemuaRugi) => (2, None, None),
                Some(SebabKosong::LewatSr(a, b)) => (3, Some(ps_core::js::to_fixed(a, 2)), Some(ps_core::js::to_fixed(b, 1))),
            };
            assert_eq!(json!([j, m, u]), *h, "{nm}");
        }
    }
}
