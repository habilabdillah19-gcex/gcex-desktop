//! Warna kadar fitur pemetaan (fmGcls / fmGpal / fmGhex) = HTML.
use oreworks::scene_lapangan::GayaFm;
use serde_json::Value as J;

#[test]
fn warna_kadar_seperti_html() {
    let r: Vec<J> = serde_json::from_str(&std::fs::read_to_string("tests/fm_acuan_gaya.json").unwrap()).unwrap();
    let vs = [0.0, 0.1, 0.39, 0.4, 0.45, 0.5, 0.99, 1.0, 2.5, 3.0, 8.0, 50.0];
    for c in &r {
        let g = GayaFm { gcl: GayaFm::kelas_dari(c["t"].as_str().unwrap()), grad: c["gr"].as_bool().unwrap(), ..Default::default() };
        let cls: Vec<f64> = c["cls"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert_eq!(g.gcl, cls, "{}", c["t"]);
        for (v, w) in vs.iter().zip(c["w"].as_array().unwrap()) {
            let h = g.warna(*v).map(|x| format!("#{:02x}{:02x}{:02x}", x[0], x[1], x[2])).unwrap();
            assert_eq!(h, w.as_str().unwrap(), "{} grad={} v={v}", c["t"], g.grad);
        }
    }
}
