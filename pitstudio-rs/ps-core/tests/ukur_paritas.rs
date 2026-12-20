//! Paritas alat Ukur (a49 `ukText` / `ukBear` / `ukFmt` id-ID) Pit Studio HTML 0.1.39; kunci `data/sayatan/ukur_k.json` (`ekspor_ukur.js`).
mod umum;
use ps_core::sayatan::uk_text;

#[test]
fn ukur_sama_dengan_html() {
    let h = umum::json("sayatan/ukur_k.json");
    let p = |v: &serde_json::Value| [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()];
    for (i, q) in h.as_array().unwrap().iter().enumerate() {
        let r = uk_text(p(&q["a"]), p(&q["b"]));
        assert_eq!((r.h, r.s, r.dz, r.an, r.az), (q["h"].as_f64().unwrap(), q["s"].as_f64().unwrap(), q["dz"].as_f64().unwrap(), q["an"].as_f64().unwrap(), q["az"].as_f64().unwrap()), "#{i} angka");
        assert_eq!(r.teks, q["teks"].as_str().unwrap(), "#{i} teks");
        assert_eq!(r.pendek, q["pendek"].as_str().unwrap(), "#{i} pendek");
    }
}
