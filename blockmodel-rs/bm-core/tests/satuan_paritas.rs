//! Paritas satuan elemen dengan web-src/multiel.js (kunci: alat/rekam_satuan.py).
mod umum;
use bm_core::satuan::*;
use umum::angka;

#[test]
fn satuan_bit_sama_html() {
    let k = umum::json("satuan/satuan_k.json");
    let nilai: Vec<f64> = k["nilai"].as_array().unwrap().iter().map(angka).collect();
    let ton: Vec<f64> = k["ton"].as_array().unwrap().iter().map(angka).collect();
    let (mut n, mut beda) = (0, Vec::new());
    let mut cek = |ket: String, dapat: String, harap: String| {
        n += 1;
        if dapat != harap {
            beda.push(format!("{ket}: {dapat} ≠ {harap}"));
        }
    };
    // NaN disamakan; selain itu dibandingkan bit per bit
    let bit = |x: f64| if x.is_nan() { "NaN".to_string() } else { format!("{:016x}", x.to_bits()) };
    for s in k["set"].as_array().unwrap() {
        let u: SatuanPengguna = s["rptU"].as_object().unwrap().iter().map(|(a, b)| (a.clone(), b.as_str().unwrap().into())).collect();
        for c in s["kasus"].as_array().unwrap() {
            let a = c["a"].as_str().unwrap();
            let t = |v: &serde_json::Value| v.as_str().unwrap().to_string();
            cek(format!("unit {a}"), el_unit(a, &u), t(&c["unit"]));
            cek(format!("met_u {a}"), el_met_u(a, &u).into(), t(&c["metU"]));
            for (i, &v) in nilai.iter().enumerate() {
                cek(format!("dp {a} {v}"), el_dp(a, v, &u).to_string(), c["dp"][i].to_string());
                cek(format!("f {a} {v}"), el_f(a, v, &u), t(&c["f"][i]));
                cek(format!("met_f {a} {v}"), el_met_f(a, v, &u), t(&c["metF"][i]));
                for (j, &w) in ton.iter().enumerate() {
                    cek(format!("met {a} {v} {w}"), bit(el_met(a, v, w, &u)), bit(angka(&c["met"][i][j])));
                }
            }
        }
    }
    assert!(n > 9000, "kasus {n}");
    assert!(beda.is_empty(), "{} dari {n} beda:\n{}", beda.len(), beda[..beda.len().min(20)].join("\n"));
}

#[test]
fn satuan_pengguna_kosong_pakai_tebakan() {
    let u = SatuanPengguna::from([("AU".to_string(), String::new())]);
    assert_eq!(el_unit("AU", &u), "g/t");
}
