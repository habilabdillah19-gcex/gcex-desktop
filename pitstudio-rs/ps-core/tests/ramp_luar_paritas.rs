//! a18 "Bandingkan ramp di luar poligon": angka pembanding, cara yang dipilih, batas baru & kerapian sama dengan HTML.
//! Kunci `data/jalan/ramp_luar.json.gz` (`ekspor_ramp_luar.js`).
mod umum;
use ps_core::desain::{Konteks, ramp_luar::{Rapi, Saran, banding}};
use serde_json::Value;

fn uji(nm: &str, sk: &Value) -> Vec<String> {
    let stg = sk["stg"].is_number();
    let mut pj = umum::json(if stg { "stage/stg.pit.json" } else { "proyek/k.pit.json" });
    // kunci dibuat dari HTML 0.1.49: bench melingkar tidak lagi dibuang (0.1.48)
    ps_core::desain::CINCIN_RUNTUH_SEPERTI_HTML.store(false, std::sync::atomic::Ordering::Relaxed);
    pj["rOn"] = true.into();
    pj["base"] = sk["base"].clone();
    if stg {
        pj["_final"] = serde_json::json!({}); // jenis desain Staging aktif (`proyek_pit::pilih_staging`)
        pj["prm"]["pZmax"] = "".into();
    }
    pj["dir"] = sk.get("dir").cloned().unwrap_or(1.into());
    let r = banding(&Konteks::dari_pit(&pj).unwrap());
    let (r, c) = match (r, sk["err"].as_str()) {
        (Ok(r), None) => (r, &sk["cmp"]),
        (Err(e), Some(h)) if e == h => return Vec::new(),
        (Err(e), h) => return vec![format!("{nm}: galat Rust {e} ≠ HTML {h:?}")],
        (Ok(_), Some(h)) => return vec![format!("{nm}: HTML galat {h}")],
    };
    let mut e = Vec::new();
    let mut f = |n: &str, a: f64, b: &Value| {
        let b = b.as_f64().unwrap_or(f64::NAN);
        if !(a.is_nan() && b.is_nan()) && !((a - b).abs() <= 1e-6 * b.abs().max(1.0)) {
            e.push(format!("{nm}.{n}: {a} ≠ {b}"));
        }
    };
    let t = |r: Option<Rapi>| r.map_or(Value::Null, |r| serde_json::json!({"d": r.d, "x": r.x, "n": r.n}));
    for (s, k) in [(&r.dalam, ["vin", "ain", "zin", "Lin", "zti"]), (&r.luar, ["vout", "aout", "zout", "Lout", "ztop"])] {
        for (v, k) in [s.vol, s.luas_lantai, s.z_lantai, s.panjang, s.z_atas].into_iter().zip(k) {
            f(k, v, &c[k]);
        }
    }
    f("bI", r.dalam.buntu.unwrap_or(f64::NAN), &c["bI"]);
    f("bO", r.luar.buntu.unwrap_or(f64::NAN), &c["bO"]);
    f("oD", r.keluar, &c["oD"]);
    f("tried", r.coba as f64, &c["tried"]);
    if let Some((ring, ent)) = &r.batas {
        for (i, p) in ring.iter().enumerate() {
            f("ring", p[0], &sk["ring"][i][0]);
            f("ring", p[1], &sk["ring"][i][1]);
        }
        f("n ring", ring.len() as f64, &(sk["ring"].as_array().map_or(0, |a| a.len()).into()));
        if ent.is_some() != sk["ent"].is_array() {
            e.push(format!("{nm}: pintu {ent:?} ≠ {}", sk["ent"]));
        }
    }
    if r.label != c["lab"].as_str().unwrap_or("") || t(r.dalam.rapi) != c["tI"] || t(r.luar.rapi) != c["tO"] || r.ok_atas != c["okTop"].as_bool().unwrap_or(false) {
        e.push(format!("{nm}: {} {:?} {:?} {} ≠ {} {} {} {}", r.label, r.dalam.rapi, r.luar.rapi, r.ok_atas, c["lab"], c["tI"], c["tO"], c["okTop"]));
    }
    if r.batas.is_some() != (c["method"] == "B") || r.hasil.is_some() != (c["method"] == "A") {
        e.push(format!("{nm}: cara ≠ {}", c["method"]));
    }
    println!("{nm}: {} {:.0} → {:.0} m² {:?}", c["method"], r.dalam.luas_lantai, r.luar.luas_lantai, r.saran());
    e.truncate(14);
    e
}

#[test]
fn ramp_luar_sama_dengan_html() {
    umum::kunci_baru();
    let k = umum::json("jalan/ramp_luar.json");
    let pilih = std::env::var("ONLY").unwrap_or_default();
    // dua skenario sekaligus (tiap skenario memakai 2 utas)
    let q: Vec<(&String, &Value)> = k.as_object().unwrap().iter().filter(|q| pilih.is_empty() || pilih == *q.0).collect();
    let l: Vec<String> = std::thread::scope(|t| {
        let h: Vec<_> = (0..2).map(|i| (i, &q)).map(|(i, q)| t.spawn(move || q.iter().skip(i).step_by(2).flat_map(|(n, s)| uji(n, s)).collect::<Vec<_>>())).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(l.is_empty(), "\n{}", l.join("\n"));
}

/// Ramp luar tidak boleh direkomendasikan bila jalannya berhenti di atas lantai. Dulu poligon ini dijawab "Pakai" padahal
/// jalan berhenti di RL 315 dan lantai di RL 270 (hanya bibir pit yang diperiksa).
#[test]
fn ramp_luar_buntu_tidak_disarankan() {
    umum::kunci_baru();
    ps_core::desain::CINCIN_RUNTUH_SEPERTI_HTML.store(false, std::sync::atomic::Ordering::Relaxed);
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = true.into();
    pj["ovr"] = serde_json::json!([]);
    for (k, v) in [("pH", "5"), ("pA", "60"), ("pB", "5"), ("pN", "2"), ("rW", "12"), ("rG", "10"), ("vw", "20"), ("srl", "330"), ("pZmin", "")] {
        pj["prm"][k] = v.into();
    }
    let q = [[500_711.0, 9_100_510.0], [500_941.0, 9_100_510.0], [500_941.0, 9_100_640.0], [500_711.0, 9_100_640.0]];
    pj["base"] = serde_json::json!({"kind": "poly", "src": ps_core::desain::ramp_luar::rapat(&q), "z": 330.0, "mode": "topo", "extra": []});
    let r = banding(&Konteks::dari_pit(&pj).unwrap()).unwrap();
    println!("lantai RL {} buntu {:?} {:?}", r.luar.z_lantai, r.luar.buntu, r.saran());
    assert!(r.dalam.buntu.is_none());
    assert!(r.saran() != Saran::Pakai || r.luar.buntu.is_none());
}
