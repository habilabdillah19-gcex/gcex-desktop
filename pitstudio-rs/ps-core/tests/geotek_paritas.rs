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

/// lebar Standar / Catch sendiri (`gbh`) = baris yang sama dengan `Berm m` diisi lebar itu
#[test]
fn lebar_standar_catch_sendiri() {
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = false.into();
    let baris = |bs: Option<f64>, bc: Option<f64>| {
        let mut a = serde_json::json!([{"z0": 260.0, "z1": 265.0, "bench": true, "bt": "std", "zn": ""}, {"z0": 280.0, "z1": 285.0, "bench": true, "bt": "catch", "zn": ""}]);
        for (i, v) in [bs, bc].into_iter().enumerate() {
            if let Some(v) = v {
                a[i]["_B"] = v.into();
            }
        }
        a
    };
    let vol = |pj: &serde_json::Value| ps_core::pit_final::buat(pj).unwrap().vol.tot;
    pj["ovr"] = baris(None, None);
    let bawaan = vol(&pj);
    pj["gbh"] = serde_json::json!([6.0, 12.0]);
    let sendiri = vol(&pj);
    pj.as_object_mut().unwrap().remove("gbh");
    pj["ovr"] = baris(Some(6.0), Some(12.0));
    assert_eq!(sendiri, vol(&pj));
    assert!(sendiri > bawaan, "{sendiri} {bawaan}");
}
