//! Paritas generator pit "Desain baru" (dari dasar, tanpa jalan) terhadap Pit Studio HTML 0.1.39.
//! Kunci: `data/desain/desain_k.json` dibuat `data/desain/ekspor_desain.js` dari `data/proyek/k.pit.json` + pengubah per skenario.
//! Dicocokkan persis: BASE.P, setiap jejak benchStep, B akhir, string S (bitwise), foot (bitwise), peringatan, zmin.
//! Skenario k_tahap_* menyalakan satu tahap perapian string (dewiggle / dwFinal / djFinal / bermFix) di atas k_mentah.
mod umum;
use ps_core::clipper::Paths;
use ps_core::desain::{self, Konteks, Opsi, Sudut};
use serde_json::{Value, json};

fn paths(v: &Value) -> Vec<Vec<[i64; 2]>> {
    v.as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|q| [q[0].as_i64().unwrap(), q[1].as_i64().unwrap()]).collect()).collect()
}
fn dari(p: &Paths) -> Vec<Vec<[i64; 2]>> {
    p.iter().map(|r| r.iter().map(|q| [q.x, q.y]).collect()).collect()
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

struct Jj {
    up: bool,
    pend: usize,
    z: f64,
    p: Vec<Vec<[i64; 2]>>,
    stop: Option<String>,
    toe: Option<Vec<Vec<[i64; 2]>>>,
    crest: Option<Vec<Vec<[i64; 2]>>>,
    berm: Option<bool>,
    next: Option<Vec<Vec<[i64; 2]>>>,
    warn: Vec<String>,
}

/// project masukan skenario (pengubah sama dengan ekspor_desain.js)
fn skenario(nm: &str) -> (Konteks, Opsi) {
    let mut pj = umum::json("proyek/k.pit.json");
    let mut op = Opsi::default();
    match nm {
        "k_mentah" => op = Opsi::mentah(),
        // satu tahap perapian string dinyalakan di atas k_mentah
        "k_tahap_dw" => op = Opsi { no_dw: false, ..Opsi::mentah() },
        "k_tahap_dwf" => op = Opsi { no_dwf: false, ..Opsi::mentah() },
        "k_tahap_dj" => op = Opsi { no_dj: false, ..Opsi::mentah() },
        "k_tahap_bermfix" => op = Opsi { no_bermfix: false, ..Opsi::mentah() },
        "k_bulat" => pj["cor"] = json!("round"),
        "k_polos" => {
            pj["ovr"] = json!([]);
            pj["sect"] = json!([]);
        }
        "k_poligon" => {
            pj["ovr"] = json!([]);
            let c = [500900.0f64, 9100600.0];
            let mut s = Vec::new();
            for i in 0..7 {
                let t = i as f64 / 7.0 * 2.0 * std::f64::consts::PI;
                s.push(json!([c[0] + 90.0 * libm_cos(t) + if i % 2 == 1 { 15.0 } else { 0.0 }, c[1] + 60.0 * libm_sin(t)]));
            }
            pj["base"] = json!({"kind":"poly","src":s,"z":250,"mode":"bot","extra":[]});
        }
        "k_tanpa_topo" => {
            pj["topo"] = json!([]);
            pj["pss"] = json!("0");
        }
        _ => {}
    }
    // semua skenario kunci ini direkam dengan $('rOn').checked=false
    pj["rOn"] = json!(false);
    let mut k = Konteks::dari_pit(&pj).expect("konteks");
    // cache topoMask / topoAbove HTML dihitung sekali per sesi (skenario pertama, sudut tajam)
    k.sudut_cache = Sudut::Miter;
    (k, op)
}

// titik k_poligon dibangun dengan Math.cos / Math.sin Chromium (dibulatkan benar, crate::jsmath)
fn libm_cos(x: f64) -> f64 {
    ps_core::desain::js_cos(x)
}
fn libm_sin(x: f64) -> f64 {
    ps_core::desain::js_sin(x)
}

fn uji(nm: &str) -> Vec<String> {
    let d = umum::json("desain/desain_k.json");
    let h = &d[nm];
    let (k, op) = skenario(nm);
    let mut jj: Vec<Jj> = Vec::new();
    let t0 = std::time::Instant::now();
    let r = desain::buat_pit_jejak(&k, &op, &mut |j| {
        jj.push(Jj {
            up: j.up,
            pend: j.pend,
            z: j.z,
            p: dari(j.p),
            stop: j.stop.map(str::to_string),
            toe: j.toe.map(dari),
            crest: j.crest.map(dari),
            berm: j.berm,
            next: j.next.map(dari),
            warn: j.warn.to_vec(),
        })
    })
    .expect("buat pit");
    let dt = t0.elapsed();
    let mut e = Vec::new();
    if dari(&r.base_p) != paths(&h["BASE"]["P"]) {
        e.push("BASE.P beda".into());
    }
    let hj = h["jejak"].as_array().unwrap();
    if hj.len() != jj.len() {
        e.push(format!("jumlah jejak {} vs html {}", jj.len(), hj.len()));
    }
    for (i, (a, b)) in jj.iter().zip(hj).enumerate() {
        let opt = |v: &Value| if v.is_null() { None } else { Some(paths(v)) };
        let mut beda = Vec::new();
        if a.z != f(&b["z"]) {
            beda.push("z");
        }
        if Some(a.up) != b["up"].as_bool() || Some(a.pend as u64) != b["pend"].as_u64() {
            beda.push("up/pend");
        }
        if a.p != paths(&b["P"]) {
            beda.push("P");
        }
        if a.stop.as_deref() != b["stop"].as_str() {
            beda.push("stop");
        }
        if a.toe != opt(&b["toe"]) {
            beda.push("toe");
        }
        if a.crest != opt(&b["crest"]) {
            beda.push("crest");
        }
        if a.berm != b["berm"].as_bool() {
            beda.push("berm");
        }
        if a.next != opt(&b["next"]) {
            beda.push("next");
        }
        let w: Vec<String> = b["warn"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        if a.warn != w {
            beda.push("warn");
        }
        if !beda.is_empty() {
            e.push(format!("jejak #{i} RL {}: {beda:?}", a.z));
        }
    }
    let hb = h["B"].as_array().unwrap();
    if hb.len() != r.bench.len() {
        e.push(format!("jumlah B {} vs html {}", r.bench.len(), hb.len()));
    }
    for (i, (a, b)) in r.bench.iter().zip(hb).enumerate() {
        if a.zt != f(&b["zt"]) || a.zc != f(&b["zc"]) || Some(a.berm) != b["berm"].as_bool() || a.a != f(&b["A"]) {
            e.push(format!("B#{i} atribut beda"));
        }
        if dari(&a.toe) != paths(&b["toe"]) {
            e.push(format!("B#{i} toe beda"));
        }
        if dari(&a.crest) != paths(&b["crest"]) {
            e.push(format!("B#{i} crest beda"));
        }
    }
    let hs = h["S"].as_array().unwrap();
    if hs.len() != r.s.len() {
        e.push(format!("jumlah S {} vs html {}", r.s.len(), hs.len()));
    }
    for (i, (a, b)) in r.s.iter().zip(hs).enumerate() {
        let pts: Vec<[f64; 3]> = b["pts"].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect();
        if a.t != b["t"].as_str().unwrap() || a.z != f(&b["z"]) {
            e.push(format!("S#{i} t/z beda ({} {} vs {} {})", a.t, a.z, b["t"], b["z"]));
        } else if a.pts.len() != pts.len() {
            e.push(format!("S#{i} {} RL {}: {} titik vs html {}", a.t, a.z, a.pts.len(), pts.len()));
        } else {
            let n = a.pts.iter().zip(&pts).filter(|(p, q)| p.iter().zip(q.iter()).any(|(x, y)| x.to_bits() != y.to_bits())).count();
            if n > 0 {
                let mx = a.pts.iter().zip(&pts).map(|(p, q)| (p[0] - q[0]).abs().max((p[1] - q[1]).abs())).fold(0.0, f64::max);
                e.push(format!("S#{i} {} RL {}: {n} titik beda (maks {mx:e} m)", a.t, a.z));
            }
        }
    }
    let hf: Vec<Vec<[f64; 2]>> = h["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|q| [f(&q[0]), f(&q[1])]).collect()).collect();
    let sama = hf.len() == r.foot.len()
        && hf
            .iter()
            .zip(&r.foot)
            .all(|(a, b)| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p[0].to_bits() == q[0].to_bits() && p[1].to_bits() == q[1].to_bits()));
    if !sama {
        e.push(format!(
            "foot beda ({} cincin {:?} vs html {:?})",
            r.foot.len(),
            r.foot.iter().map(Vec::len).collect::<Vec<_>>(),
            hf.iter().map(Vec::len).collect::<Vec<_>>()
        ));
    }
    let hw: Vec<String> = h["warn"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    if hw != r.warn {
        e.push(format!("warn beda: {:?} vs html {hw:?}", r.warn));
    }
    if r.zmin != f(&h["zmin"]) {
        e.push("zmin beda".into());
    }
    let titik: usize = r.s.iter().map(|s| s.pts.len()).sum();
    eprintln!(
        "{nm}: {} — jejak {}, B {}, S {} ({titik} titik), foot {}, warn {}, {dt:?}",
        if e.is_empty() { "COCOK bit-demi-bit" } else { "BEDA" },
        jj.len(),
        r.bench.len(),
        r.s.len(),
        r.foot.len(),
        r.warn.len()
    );
    e
}

fn cek(nm: &str) {
    let e = uji(nm);
    assert!(e.is_empty(), "{nm}: {} selisih:\n{}", e.len(), e[..e.len().min(40)].join("\n"));
}

#[test]
fn k_mentah() {
    cek("k_mentah");
}
#[test]
fn k_polos() {
    cek("k_polos");
}
#[test]
fn k_tanpa_jalan() {
    cek("k_tanpa_jalan");
}
#[test]
fn k_bulat() {
    cek("k_bulat");
}
#[test]
fn k_poligon() {
    cek("k_poligon");
}
#[test]
fn k_tanpa_topo() {
    cek("k_tanpa_topo");
}
#[test]
fn k_tahap_dw() {
    cek("k_tahap_dw");
}
#[test]
fn k_tahap_dwf() {
    cek("k_tahap_dwf");
}
#[test]
fn k_tahap_dj() {
    cek("k_tahap_dj");
}
#[test]
fn k_tahap_bermfix() {
    cek("k_tahap_bermfix");
}
