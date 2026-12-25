//! Penurunan terkendali (a58 `kdlClash`): tugas yang tertimpa sama dengan HTML. Kunci `data/kendali/kendali.json.gz`.
mod umum;
use ps_core::{jalur::Tugas, kendali};

#[test]
fn jalur_yang_menimpa_sama_dengan_html() {
    let k = umum::json("kendali/kendali.json");
    let mut kena = 0;
    for (i, q) in k.as_array().unwrap().iter().enumerate() {
        let t: Vec<Tugas> = serde_json::from_value(q["tasks"].clone()).unwrap();
        let p: Vec<[f64; 3]> = serde_json::from_value(q["P"].clone()).unwrap();
        let sudah = |x: &Tugas| q["ran"][x.id as usize - 1].as_bool().unwrap();
        let h = kendali::bentrok(&t, &sudah, q["type"] == "poly", &p, q["nb"].as_f64().unwrap(), q["bw"].as_f64().unwrap()).map(|t| t.nm.as_str());
        assert_eq!(h, q["h"].as_str(), "kasus {i}");
        kena += usize::from(h.is_some());
    }
    assert!((60..400).contains(&kena), "{kena}");
}
