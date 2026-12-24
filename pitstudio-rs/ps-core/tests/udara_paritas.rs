//! Saran terukur "badan jalan di atas topografi" (a14 `airAdvice`): teks sama dengan HTML. Kunci `data/udara/udara.json.gz`.
mod umum;
use ps_core::desain::{Konteks, Opsi, buat_pit};

#[test]
fn saran_jalan_di_udara_sama_dengan_html() {
    let (mut air, mut n) = (0, 0);
    for (nm, sk) in umum::json("udara/udara.json").as_object().unwrap() {
        let mut pj = umum::json("proyek/k.pit.json");
        for (k, v) in sk["ubah"].as_object().unwrap() {
            pj[k] = v.clone();
        }
        let r = buat_pit(&Konteks::dari_pit(&pj).unwrap(), &Opsi::default()).unwrap();
        let w: Vec<&String> = r.warn.iter().filter(|w| w.contains("badan jalan berada di atas")).collect();
        assert_eq!(serde_json::json!(w), sk["warn"], "{nm}");
        assert_eq!(r.saran_udara.as_deref().unwrap_or(""), sk["s"].as_str().unwrap(), "{nm}");
        air += w.len();
        n += 1;
    }
    println!("{n} skenario, {air} dengan jalan di udara");
    assert!(air >= 1);
}
