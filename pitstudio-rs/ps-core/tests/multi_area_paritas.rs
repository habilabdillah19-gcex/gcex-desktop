//! Paritas multi-area (BASE.extra: area poligon tambahan, RL lantai sama / berbeda / tumpang tindih, tiga area) dari dasar
//! tanpa jalan terhadap Pit Studio HTML 0.1.44. Kunci `data/multi_area/multi_k.json.gz` (`ekspor_multi.js`, demo K + area fiktif):
//! string hasil (tipe, RL, titik) identik bit dan volume volOf identik.
mod umum;
use ps_core::desain::teras::Teras;
use ps_core::desain::{Konteks, Opsi, buat_pit};

/// jalankan tiap skenario di beberapa utas (hasil per skenario saling lepas), kumpulkan selisihnya
fn paralel(nm: Vec<&String>, f: impl Fn(&str) -> Vec<String> + Sync) -> Vec<String> {
    let n = std::thread::available_parallelism().map_or(2, |n| n.get()).min(4);
    let i = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| {
                while let Some(q) = nm.get(i.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let r = f(q);
                    out.lock().unwrap().extend(r);
                }
            });
        }
    });
    out.into_inner().unwrap()
}

/// hasil Rust vs kunci HTML satu skenario: CAPG, keterangan, string, volume.
/// `vol` None (staging: `buat_pit` tanpa volume) → seluruh keterangan dibandingkan
fn banding(nm: &str, hasil: &ps_core::desain::Hasil, vol: Option<f64>, sk: &serde_json::Value) -> Vec<String> {
    let mut beda = Vec::new();
    let semua_ket = vol.is_none();
    // a14 CAPG: RL atas & k per area bertop (k dibulatkan 3 desimal seperti __PS3.cap)
    let cap = hasil.cap.as_ref().map(|g| (g.l.iter().map(|q| q.0).collect::<Vec<_>>(), g.l.iter().map(|q| (q.1 * 1000.0).round() / 1000.0).collect::<Vec<_>>()));
    let hc = (!sk["cap"].is_null()).then(|| {
        let v = |k: &str| sk["cap"][k].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>();
        (v("t"), v("k"))
    });
    if cap != hc {
        beda.push(format!("{nm}: CAPG Rust {cap:?} ≠ HTML {hc:?}"));
    }
    let hw: Vec<&str> = sk["warn"].as_array().unwrap().iter().filter_map(|w| w.as_str()).filter(|w| semua_ket || w.contains("RL atas")).collect();
    let rw: Vec<&str> = hasil.warn.iter().map(String::as_str).filter(|w| semua_ket || w.contains("RL atas")).collect();
    if hw != rw {
        beda.push(format!("{nm}: keterangan Rust {rw:?} ≠ HTML {hw:?}"));
    }
    let js = sk["S"].as_array().unwrap();
    if js.len() != hasil.s.len() {
        beda.push(format!("{nm}: jumlah string Rust {} ≠ HTML {}", hasil.s.len(), js.len()));
        return beda;
    }
    for (i, (a, b)) in hasil.s.iter().zip(js).enumerate() {
        let pts: Vec<[f64; 3]> = b["pts"].as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), q[2].as_f64().unwrap()]).collect();
        if a.t != b["t"].as_str().unwrap() || a.z != b["z"].as_f64().unwrap() || a.pts != pts {
            let d = a.pts.iter().zip(&pts).position(|(x, y)| x != y);
            beda.push(format!("{nm}: string {i} ({} RL {}) beda: n Rust {} JS {}, titik beda pertama {:?} R {:?} J {:?}", b["t"], b["z"], a.pts.len(), pts.len(), d, d.map(|k| a.pts[k]), d.map(|k| pts[k])));
            break;
        }
    }
    if let Some(vr) = vol {
        let v = sk["vol"].as_f64().unwrap();
        if (vr - v).abs() > 1e-6 * v.abs().max(1.0) {
            beda.push(format!("{nm}: volume Rust {vr} ≠ HTML {v}"));
        }
    }
    println!("{nm}: {} string, vol {:.0}", hasil.s.len(), vol.unwrap_or(f64::NAN));
    beda
}

#[test]
fn multi_area_sama_dengan_html() {
    umum::kunci_baru();
    let k = umum::json("multi_area/multi_k.json");
    let beda = paralel(k.as_object().unwrap().keys().collect(), |nm| {
        let sk = &k[nm];
        let mut pj = umum::json("proyek/k.pit.json");
        pj["rOn"] = serde_json::Value::Bool(sk["rOn"].as_bool().unwrap_or(false));
        pj["base"]["extra"] = sk["extra"].clone();
        if let Some(z) = sk["zTop"].as_f64() {
            pj["base"]["zTop"] = serde_json::json!(z);
        }
        match ps_core::pit_final::buat(&pj) {
            Ok(p) => banding(nm, &p.hasil, Some(p.vol.tot), sk),
            Err(e) => vec![format!("{nm}: galat {e}")],
        }
    });
    assert!(beda.is_empty(), "{}", beda.join("\n"));
}

/// staging multi-area (startSet dengan batas pit final per area): kunci `multi_stage.json.gz` (`ekspor_multi_stage.js`)
#[test]
fn multi_area_staging_sama_dengan_html() {
    umum::kunci_baru();
    let k = umum::json("multi_area/multi_stage.json");
    let beda = paralel(k.as_object().unwrap().keys().collect(), |nm| {
        let sk = &k[nm];
        let mut pj = umum::json("stage/stg.pit.json");
        pj["rOn"] = sk["rOn"].clone();
        pj["stg"]["base"]["extra"] = sk["extra"].clone();
        let r = Konteks::dari_pit(&pj).and_then(Konteks::staging).and_then(|k| buat_pit(&k, &Opsi::default()));
        match (r, sk["err"].as_str()) {
            (Err(e), Some(h)) if e == h => Vec::new(),
            (Err(e), h) => vec![format!("{nm}: galat Rust {e} ≠ HTML {h:?}")],
            (Ok(_), Some(h)) => vec![format!("{nm}: HTML galat {h}, Rust tidak")],
            (Ok(h), None) => banding(nm, &h, None, sk),
        }
    });
    assert!(beda.is_empty(), "{}", beda.join("\n"));
}

/// mode Puncak pit / Batas topo / lantai bertingkat dengan area tambahan, pit final & staging: `multi_mode.json.gz`
/// (`ekspor_multi_mode.js`)
#[test]
fn multi_area_mode_sama_dengan_html() {
    umum::kunci_baru();
    let k = umum::json("multi_area/multi_mode.json");
    let beda = paralel(k.as_object().unwrap().keys().collect(), |nm| {
        let sk = &k[nm];
        let stg = sk["stg"].is_object();
        let mut pj = umum::json(if stg { "stage/stg.pit.json" } else { "proyek/k.pit.json" });
        pj["rOn"] = sk["rOn"].clone();
        if stg {
            pj["stg"]["base"] = sk["stg"].clone();
            return match Konteks::dari_pit(&pj).and_then(Konteks::staging).and_then(|k| buat_pit(&k, &Opsi::default())) {
                Ok(h) => banding(nm, &h, None, sk),
                Err(e) => vec![format!("{nm}: galat {e}")],
            };
        }
        pj["base"] = sk["base"].clone();
        let ter = sk["ter"].is_object().then(|| Teras {
            line: sk["ter"]["line"].as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap()]).collect(),
            z0u: f64::NAN,
            land: sk["ter"]["land"].as_f64().unwrap(),
        });
        match ps_core::pit_final::buat_ter(&pj, ter) {
            Ok(p) => banding(nm, &p.hasil, Some(p.vol.tot), sk),
            Err(e) => vec![format!("{nm}: galat {e}")],
        }
    });
    assert!(beda.is_empty(), "{}", beda.join("\n"));
}

/// a26 jalan penghubung dua lantai: kunci `penghubung.json.gz` (`ekspor_penghubung.js`)
#[test]
fn jalan_penghubung_sama_dengan_html() {
    umum::kunci_baru();
    use ps_core::desain::penghubung::{Penghubung, pas_bench, rl_lantai};
    let k = umum::json("multi_area/penghubung.json");
    let beda = paralel(k.as_object().unwrap().keys().collect(), |nm| {
        let sk = &k[nm];
        let mut pj = umum::json("proyek/k.pit.json");
        pj["rOn"] = sk["rOn"].clone();
        pj["base"] = sk["base"].clone();
        let p2 = |v: &serde_json::Value| [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()];
        let u = &sk["lnk"];
        let (a, z0) = (p2(&u["a"]), u["z"].as_f64().unwrap());
        assert_eq!(rl_lantai(&Konteks::dari_pit(&pj).unwrap(), a), z0, "{nm}: RL lantai A");
        let u = Penghubung { a, b: p2(&u["b"]), z0, g: u["g"].as_f64().unwrap() };
        match ps_core::pit_final::buat_dgn(&pj, None, Some(u)) {
            Ok(p) => banding(nm, &p.hasil, Some(p.vol.tot), sk),
            Err(e) => vec![format!("{nm}: galat {e}")],
        }
    });
    assert!(beda.is_empty(), "{}", beda.join("\n"));
    // punggungan 137,8 m × 10 % ÷ 2 = 6,9 m → 1 bench 5 m
    assert_eq!(pas_bench(137.8, 10.0, 5.0), 7.257);
}

/// label RL di 3D, simpang jalan, dan pengecualian sambungan di jalan penghubung (`ekspor_simpang.js`)
#[test]
fn label_dan_simpang_jalan() {
    umum::kunci_baru();
    use ps_core::desain::penghubung::{JenisLabel, Penghubung, label_rl, saring_celah};
    let k = umum::json("multi_area/simpang.json");
    let p3 = |v: &serde_json::Value| [0, 1, 2].map(|i| v[i].as_f64().unwrap());
    let beda = paralel(k.as_object().unwrap().keys().collect(), |nm| {
        let sk = &k[nm];
        let mut pj = umum::json("proyek/k.pit.json");
        pj["rOn"] = sk["rOn"].clone();
        if !sk["base"].is_null() {
            pj["base"] = sk["base"].clone();
        }
        let p2 = |v: &serde_json::Value| [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()];
        let u = &sk["lnk"];
        let u = (!u.is_null()).then(|| Penghubung { a: p2(&u["a"]), b: p2(&u["b"]), z0: u["z"].as_f64().unwrap(), g: u["g"].as_f64().unwrap() });
        let p = match ps_core::pit_final::buat_dgn(&pj, None, u.clone()) {
            Ok(p) => p,
            Err(e) => return vec![format!("{nm}: galat {e}")],
        };
        let mut beda = banding(nm, &p.hasil, Some(p.vol.tot), sk);
        let b = &sk["buatan"];
        let (w, rg) = (b["w"].as_f64().unwrap_or(12.0), b["rG"].as_f64().unwrap_or(10.0));
        let l = label_rl(&p.hasil.s, u.as_ref().map(|u| (u, w, rg)));
        let r: Vec<(String, [f64; 3])> = l
            .iter()
            .map(|l| {
                let d = match l.jenis {
                    JenisLabel::Crest => "",
                    JenisLabel::Lantai => "Lantai ",
                    JenisLabel::Simpang => "Simpang jalan ",
                };
                (format!("{d}RL {}", (l.rl * 10.0).round() / 10.0), l.p)
            })
            .collect();
        let j: Vec<(String, [f64; 3])> = sk["label"].as_array().unwrap().iter().map(|q| (q[0].as_str().unwrap().into(), [1, 2, 3].map(|i| q[i].as_f64().unwrap()))).collect();
        if r != j {
            beda.push(format!("{nm}: label {r:?} ≠ {j:?}"));
        }
        let putus = p.rapi.as_ref().map(|r| r.putus as u64);
        if putus != sk["brk"].as_u64() {
            beda.push(format!("{nm}: sambungan putus {putus:?} ≠ {}", sk["brk"]));
        }
        if let Some(u) = u.as_ref().filter(|_| !b.is_null()) {
            let c: Vec<Vec<[f64; 3]>> = b["c"].as_array().unwrap().iter().map(|c| c.as_array().unwrap().iter().map(p3).collect()).collect();
            let g = |k: &str| b[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
            let mut m = g("mentah");
            saring_celah(u, w, rg, &c, &mut m);
            if m != g("gaps") {
                beda.push(format!("{nm}: celah {m:?} ≠ {:?}", g("gaps")));
            }
        }
        beda
    });
    assert!(beda.is_empty(), "{}", beda.join("\n"));
}
