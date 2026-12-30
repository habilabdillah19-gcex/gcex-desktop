//! Paritas Edit pit → Perdalam (a6 runDeepen Pit Studio HTML 0.1.50) pada demo K: pit Desain baru (dengan / tanpa jalan)
//! dimuat sebagai pit lama (oldS, estOld), jalan lama diukur (rampMeasure), lalu diperdalam 10 / 25 / 15 m (dua dengan
//! pushback). Kunci `data/edit/perdalam_k.json.gz` dibuat `ekspor_perdalam.js` (Chromium).
mod umum;
use ps_core::desain::edit;
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}
fn sama(a: f64, b: &Value) -> bool {
    if a.is_nan() { b.is_null() } else { b.as_f64() == Some(a) }
}

#[test]
fn perdalam_sama_dengan_html() {
    umum::kunci_baru();
    banding("edit/perdalam_k.json", false);
}
/// a52: kedalaman bukan kelipatan tinggi bench (12, 4, 18 m pada bench 5 m) → tinggi bench dibagi rata sampai tepat RL target
#[test]
fn perdalam_bukan_kelipatan() {
    umum::kunci_baru();
    banding("edit/perdalam_h2.json", true);
}

/// 0.9.8: sambungan jalan lama → baru pada dinding tetap (vw90), dinding didorong (z270), dan jalan lurus bebas (z300).
/// Rekaman: `ekspor_perdalam.js` dengan project k yang `vw` = 90, `base.z` = 270, `base.z` = 300.
#[test]
fn perdalam_sambungan_jalan() {
    umum::kunci_baru();
    banding("edit/perdalam_sambung.json", false);
}

/// 0.9.9: Perdalam dengan sektor azimut dan transisi 20 m. Rekaman: `ekspor_perdalam.js … azimut` dengan project k + `saz` / `sazl` di bawah.
#[test]
fn perdalam_dengan_azimut() {
    umum::kunci_baru();
    let mut pj = umum::json("proyek/k.pit.json");
    pj["saz"] = serde_json::json!([{"nm": "Utara", "az0": 135, "az1": 225, "A": 50, "B": 6}, {"nm": "Timur", "az0": 225, "az1": 315, "A": 70, "B": 5}, {"nm": "Barat", "az0": 45, "az1": 135, "A": 55}]);
    pj["sazl"] = serde_json::json!(20);
    banding_pj("edit/perdalam_azimut.json", false, pj);
}

fn banding(kunci: &str, h2: bool) {
    banding_pj(kunci, h2, umum::json("proyek/k.pit.json"));
}

fn banding_pj(kunci: &str, h2: bool, mut pj: Value) {
    let k = umum::json(kunci);
    let mut beda: Vec<String> = Vec::new();
    for sk in k.as_array().unwrap() {
        let nm = sk["nm"].as_str().unwrap();
        pj["rOn"] = sk["ron"].clone();
        let l: Vec<Vec<[f64; 3]>> = sk["L"].as_array().unwrap().iter().map(pts3).collect();
        // 1. oldS + estOld
        let (s, e) = edit::uji_old(&pj, &l).unwrap();
        let ks = sk["S"].as_array().unwrap();
        let mut n_s = 0;
        for (a, b) in s.iter().zip(ks) {
            if !sama(a.0, &b["z"]) || Value::Bool(a.1) != b["flat"] || Value::Bool(a.2) != b["pure"] || Value::Bool(a.3) != b["closed"] || !sama(a.4, &b["area"]) || a.5 != pts3(&b["pts"]) {
                n_s += 1;
            }
        }
        if s.len() != ks.len() || n_s > 0 {
            beda.push(format!("{nm}: S {} vs {}, {} beda", s.len(), ks.len(), n_s));
        }
        for (x, kk) in [(e.h, "H"), (e.a, "A"), (e.b, "B"), (e.n, "N"), (e.zref, "zref")] {
            if !sama(x, &sk["est"][kk]) {
                beda.push(format!("{nm}: est {kk} {x} vs {}", sk["est"][kk]));
            }
        }
        // 2. rampMeasure
        let u = edit::uji_ukur(&l);
        match (&u, sk["ms"].is_null()) {
            (None, true) => {}
            (Some(u), false) => {
                let m = &sk["ms"];
                if !sama(u.g, &m["g"]) || !sama(u.w, &m["W"]) || u.mode != m["mode"].as_str().unwrap() || !sama(u.v[0], &m["v"][0]) || !sama(u.v[1], &m["v"][1]) {
                    beda.push(format!("{nm}: rampMeasure {:?} vs {}", u, m));
                }
            }
            _ => beda.push(format!("{nm}: rampMeasure ada/tidak beda")),
        }
        // 3. runDeepen
        let zt = f(&sk["zt"]);
        match edit::perdalam(&pj, &l, zt) {
            Err(g) => beda.push(format!("{nm}: galat {g}")),
            Ok(h) => {
                if h.h2.is_some() != h2 || (h2 && (h.zmin - zt).abs() > 1e-6) {
                    beda.push(format!("{nm}: tinggi bench {:?}, lantai {} target {zt}", h.h2, h.zmin));
                }
                let o = &sk["out"];
                let os = o["S"].as_array().unwrap();
                println!("{nm}: S {} vs {} · n {} vs {} · zmin {} vs {} · up {} delta {}", h.s.len(), os.len(), h.n, o["n"], h.zmin, o["zmin"], h.up, h.delta);
                if h.n as f64 != f(&o["n"]) || !sama(h.zmin, &o["zmin"]) {
                    beda.push(format!("{nm}: n/zmin beda"));
                }
                if h.s.len() != os.len() {
                    beda.push(format!("{nm}: jumlah string {} vs {}", h.s.len(), os.len()));
                }
                let mut nb = 0;
                for (i, (a, b)) in h.s.iter().zip(os).enumerate() {
                    if a.0 != b["t"].as_str().unwrap() || !sama(a.1, &b["z"]) || a.2 != pts3(&b["pts"]) {
                        if nb < 4 {
                            beda.push(format!("{nm}: string {i} {} z{} n{} vs {} z{} n{}", a.0, a.1, a.2.len(), b["t"], b["z"], b["pts"].as_array().unwrap().len()));
                        }
                        nb += 1;
                    }
                }
                if nb > 0 {
                    beda.push(format!("{nm}: {nb} string beda"));
                }
                let foot: Vec<Vec<[f64; 2]>> = o["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect();
                match ps_core::pit_final::perdalam(&pj, &l, zt) {
                    Ok((pf, _)) => {
                        let kv = f(&o["vol"]);
                        println!("{nm}: vol {} vs {}", pf.vol.tot, kv);
                        if (pf.vol.tot - kv).abs() > 1e-6 * kv.abs().max(1.0) {
                            beda.push(format!("{nm}: vol {} vs {}", pf.vol.tot, kv));
                        }
                    }
                    Err(g) => beda.push(format!("{nm}: pit_final galat {g}")),
                }
                if h.foot != foot {
                    beda.push(format!("{nm}: foot beda ({} vs {} cincin)", h.foot.len(), foot.len()));
                }
            }
        }
    }
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}

/// 0.9.6: berm terbawah pit impor (RL acuan) dan berm di RL lantai lama tetap ada saat diperdalam; dinding tanpa berm ≤ 3 bench.
#[test]
fn berm_pit_impor_tidak_hilang() {
    umum::kunci_baru();
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = Value::Bool(false);
    let l: Vec<Vec<[f64; 3]>> = ps_core::pit_final::buat(&pj).unwrap().hasil.s.iter().map(|q| q.pts.clone()).collect();
    let h = edit::perdalam(&pj, &l, 225.0).unwrap();
    let luas = |p: &[[f64; 3]]| p.windows(2).map(|w| (w[0][0] - p[0][0]) * (w[1][1] - p[0][1]) - (w[1][0] - p[0][0]) * (w[0][1] - p[0][1])).sum::<f64>().abs() / 2.0;
    for rl in [240.0, 255.0, 270.0, 285.0] {
        let a: Vec<f64> = h.s.iter().filter(|q| q.0 != "floor" && q.2.iter().all(|p| (p[2] - rl).abs() < 0.02)).map(|q| luas(&q.2)).collect();
        let (lo, hi) = a.iter().fold((f64::MAX, 0f64), |(l, h), &x| (l.min(x), h.max(x)));
        assert!(hi - lo > 1000.0, "RL {rl}: tidak ada berm ({a:?})");
    }
}
