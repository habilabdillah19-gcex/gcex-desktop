//! Paritas Math.sin/cos/tan/atan2/acos/atan Chromium (kunci: data/jsmath/trig_k.json.gz; asal pitstudio-rs/data/jsmath).
mod umum;
use bm_core::jsmath;

fn f(v: &serde_json::Value) -> f64 {
    v.as_f64().unwrap()
}

#[test]
fn trig_bit_sama_chromium() {
    let k = umum::json("jsmath/trig_k.json");
    let mut beda = Vec::new();
    let mut n = 0;
    let mut cek = |nama: &str, arg: String, a: f64, b: f64| {
        n += 1;
        if a.to_bits() != b.to_bits() {
            beda.push(format!("{nama}({arg}) = {a:e} ≠ {b:e}"));
        }
    };
    for r in k["T"].as_array().unwrap() {
        let x = f(&r[0]);
        cek("sin", format!("{x:e}"), jsmath::sin(x), f(&r[1]));
        cek("cos", format!("{x:e}"), jsmath::cos(x), f(&r[2]));
        cek("tan", format!("{x:e}"), jsmath::tan(x), f(&r[3]));
    }
    for r in k["A"].as_array().unwrap() {
        let (y, x) = (f(&r[0]), f(&r[1]));
        cek("atan2", format!("{y:e},{x:e}"), jsmath::atan2(y, x), f(&r[2]));
    }
    for r in k["C"].as_array().unwrap() {
        let v = f(&r[0]);
        cek("acos", format!("{v:e}"), jsmath::acos(v), f(&r[1]));
        cek("atan", format!("{:e}", v * 50.0), jsmath::atan(v * 50.0), f(&r[2]));
    }
    assert!(n > 30000, "sampel {n}");
    assert!(beda.is_empty(), "{} dari {n} beda:\n{}", beda.len(), beda[..beda.len().min(20)].join("\n"));
}

/// libm memang berbeda dari Chromium pada sampel ini (bukti uji di atas bermakna).
#[test]
fn libm_tidak_cukup() {
    let k = umum::json("jsmath/trig_k.json");
    let b = k["T"].as_array().unwrap().iter().filter(|r| libm::sin(f(&r[0])).to_bits() != f(&r[1]).to_bits()).count();
    assert!(b > 0);
}
