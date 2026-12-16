use oreworks::pemetaan::*;
use serde_json::{json, Value as J};

fn baca(n: &str) -> String {
    std::fs::read_to_string(format!("tests/fm_{n}")).unwrap()
}
fn topo(e: f64, _n: f64) -> f64 {
    if e < 400050.0 { 100.0 + 0.01 * (e - 400000.0) } else { f64::NAN }
}
fn sama_angka(a: &J, b: &J, t: &str) {
    match (a, b) {
        (J::Number(x), J::Number(y)) => assert!((x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-9, "{t}: {x} != {y}"),
        (J::Array(x), J::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{t}");
            x.iter().zip(y).for_each(|(p, q)| sama_angka(p, q, t))
        }
        _ => assert_eq!(a, b, "{t}"),
    }
}

#[test]
fn parse_dan_cek_pickup_seperti_html() {
    let a: J = serde_json::from_str(&baca("acuan_pu.json")).unwrap();
    let mut pf = Vec::new();
    for n in ["pu_a.csv", "pu_b.txt", "pu_c.csv", "pu_d.csv"] {
        let r = &a["parse"][n];
        match fm_parse(&baca(n), &topo, 0.0) {
            Ok((p, t)) => {
                sama_angka(&J::Array(p.clone()), &r["P"], n);
                assert_eq!(t as u64, r["topo"].as_u64().unwrap(), "{n} topo");
                pf.push(pf_baru(pf.len() as i64 + 1, n, p, false));
            }
            Err(e) => assert_eq!(e, r["err"].as_str().unwrap(), "{n}"),
        }
    }
    pf.push(pf_baru(4, "s.str", vec![json!(["1", 1, 2, 3, "S1"]), json!(["2", 1, 2, 3, "S1"])], true));
    for (awal, t) in [("t", true), ("n", false)] {
        for i in 0..pf.len() {
            let w = fmp_cek(&pf, i, if t { Some(&topo as &dyn Fn(f64, f64) -> f64) } else { None });
            let r = a["cek"][format!("{awal}{i}")].as_array().unwrap();
            let x: Vec<(&str, u8, &str)> = w.iter().map(|c| (c.t, c.lv, c.s.as_str())).collect();
            let y: Vec<(&str, u8, &str)> = r.iter().map(|c| (c["t"].as_str().unwrap(), c["lv"].as_u64().unwrap() as u8, c["s"].as_str().unwrap())).collect();
            assert_eq!(x, y, "{awal}{i}");
            for (c, q) in w.iter().zip(r) {
                if let Some(ii) = q.get("i") {
                    assert_eq!(c.i, Some(ii.as_u64().unwrap() as usize));
                }
            }
        }
    }
}

#[test]
fn koreksi_dan_pecah() {
    let mut f = pf_baru(1, "a.csv", vec![json!(["1", 1, 2, 3.5, "VN"]), json!(["2", 1, 2, 4, "VN"]), json!(["3", 1, 2, 5, "VN"])], false);
    koreksi_rl(&mut f, -1.25);
    koreksi_rl(&mut f, 0.5);
    assert_eq!(f["P"][0][3], json!(2.75));
    assert_eq!(f["kor"], json!(-0.75));
    let b = pecah(&mut f, 1, 7);
    assert_eq!(b["nm"], json!("a_b.csv"));
    assert_eq!(f["P"].as_array().unwrap().len(), 1);
    assert_eq!(b["P"].as_array().unwrap().len(), 2);
    assert_eq!(b.as_object().unwrap().keys().collect::<Vec<_>>(), ["id", "nm", "P", "on", "lab", "line", "kor"]);
}
