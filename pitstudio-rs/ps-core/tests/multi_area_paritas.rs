//! Paritas multi-area (BASE.extra: area poligon tambahan, RL lantai sama / berbeda / tumpang tindih, tiga area) dari dasar
//! tanpa jalan terhadap Pit Studio HTML 0.1.44. Kunci `data/multi_area/multi_k.json.gz` (`ekspor_multi.js`, demo K + area fiktif):
//! string hasil (tipe, RL, titik) identik bit dan volume volOf identik.
mod umum;

#[test]
fn multi_area_sama_dengan_html() {
    let k = umum::json("multi_area/multi_k.json");
    let mut beda = Vec::new();
    for (nm, sk) in k.as_object().unwrap() {
        let mut pj = umum::json("proyek/k.pit.json");
        pj["rOn"] = serde_json::Value::Bool(sk["rOn"].as_bool().unwrap_or(false));
        pj["base"]["extra"] = sk["extra"].clone();
        if let Some(z) = sk["zTop"].as_f64() {
            pj["base"]["zTop"] = serde_json::json!(z);
        }

        let p = match ps_core::pit_final::buat(&pj) {
            Ok(p) => p,
            Err(e) => {
                beda.push(format!("{nm}: galat {e}"));
                continue;
            }
        };
        // a14 CAPG: RL atas & k per area bertop (k dibulatkan 3 desimal seperti __PS3.cap)
        let cap = p.hasil.cap.as_ref().map(|g| (g.l.iter().map(|q| q.0).collect::<Vec<_>>(), g.l.iter().map(|q| (q.1 * 1000.0).round() / 1000.0).collect::<Vec<_>>()));
        let hc = (!sk["cap"].is_null()).then(|| {
            let v = |k: &str| sk["cap"][k].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>();
            (v("t"), v("k"))
        });
        if cap != hc {
            beda.push(format!("{nm}: CAPG Rust {cap:?} ≠ HTML {hc:?}"));
        }
        let hw: Vec<&str> = sk["warn"].as_array().unwrap().iter().filter_map(|w| w.as_str()).filter(|w| w.contains("RL atas")).collect();
        let rw: Vec<&str> = p.hasil.warn.iter().map(String::as_str).filter(|w| w.contains("RL atas")).collect();
        if hw != rw {
            beda.push(format!("{nm}: keterangan RL atas Rust {rw:?} ≠ HTML {hw:?}"));
        }
        let js = sk["S"].as_array().unwrap();
        if js.len() != p.hasil.s.len() {
            beda.push(format!("{nm}: jumlah string Rust {} ≠ HTML {}", p.hasil.s.len(), js.len()));
            continue;
        }
        for (i, (a, b)) in p.hasil.s.iter().zip(js).enumerate() {
            let pts: Vec<[f64; 3]> = b["pts"].as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), q[2].as_f64().unwrap()]).collect();
            if a.t != b["t"].as_str().unwrap() || a.z != b["z"].as_f64().unwrap() || a.pts != pts {
                let d = a.pts.iter().zip(&pts).position(|(x, y)| x != y);
                beda.push(format!("{nm}: string {i} ({} RL {}) beda: n Rust {} JS {}, titik beda pertama {:?} R {:?} J {:?}", b["t"], b["z"], a.pts.len(), pts.len(), d, d.map(|k| a.pts[k]), d.map(|k| pts[k])));
                break;
            }
        }
        let v = sk["vol"].as_f64().unwrap();
        if (p.vol.tot - v).abs() > 1e-6 * v.abs().max(1.0) {
            beda.push(format!("{nm}: volume Rust {} ≠ HTML {v}", p.vol.tot));
        }
        println!("{nm}: {} string, vol {:.0}", p.hasil.s.len(), p.vol.tot);
    }
    assert!(beda.is_empty(), "{}", beda.join("\n"));
}
