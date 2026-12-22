//! Paritas Geoteknik per bench (a62: Tipe berm Standar / Catch / Tanpa, Muka °, Berm m, Zona tanpa poligon) terhadap
//! Pit Studio HTML 0.1.44. Kunci `data/geotek/geotek_k.json.gz` dibuat `ekspor_geotek.js`: demo K tanpa jalan, daftar bench
//! diisi (gbFill), baris diubah, runNew. String hasil (tipe, RL, titik) harus identik bit, volume volOf identik.
mod umum;

#[test]
fn geotek_per_bench_sama_dengan_html() {
    let k = umum::json("geotek/geotek_k.json");
    let mut beda = Vec::new();
    for (nm, sk) in k.as_object().unwrap() {
        let mut pj = umum::json("proyek/k.pit.json");
        pj["rOn"] = serde_json::Value::Bool(false);
        pj["ovr"] = sk["ovr"].clone();
        pj["sect"] = sk["sect"].clone();
        let p = match ps_core::pit_final::buat(&pj) {
            Ok(p) => p,
            Err(e) => {
                beda.push(format!("{nm}: galat {e}"));
                continue;
            }
        };
        let js = sk["S"].as_array().unwrap();
        if js.len() != p.hasil.s.len() {
            beda.push(format!("{nm}: jumlah string Rust {} ≠ HTML {}", p.hasil.s.len(), js.len()));
            continue;
        }
        for (i, (a, b)) in p.hasil.s.iter().zip(js).enumerate() {
            let pts: Vec<[f64; 3]> = b["pts"].as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), q[2].as_f64().unwrap()]).collect();
            if a.t != b["t"].as_str().unwrap() || a.z != b["z"].as_f64().unwrap() || a.pts != pts {
                beda.push(format!("{nm}: string {i} ({} RL {}) beda", b["t"], b["z"]));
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
