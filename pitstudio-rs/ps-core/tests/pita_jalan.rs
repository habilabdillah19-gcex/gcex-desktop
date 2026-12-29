//! Jalan pit impor yang disimpan sebagai pita tertutup (ekspor "Tutup string") dibelah kembali menjadi dua tepi, sehingga jalan
//! lama terbaca dan diteruskan saat diperdalam (HTML: a6 `belahPita`, kasus regresi 36).
mod umum;
use serde_json::{Value, json};

#[test]
fn jalan_pita_diteruskan_seperti_string_terbuka() {
    let mut pj: Value = umum::json("proyek/k.pit.json");
    pj["rOn"] = json!(true);
    pj["base"]["z"] = json!(270.0);
    let p = ps_core::pit_final::buat(&pj).unwrap();
    pj["base"] = Value::Null;
    let pj = ps_core::proyek_pit::untuk_edit(&pj);
    let mut hasil = Vec::new();
    for tutup in [false, true] {
        let l = ps_core::berkas::baca_garis(p.teks_str("01/01/2027", true, tutup).as_bytes(), "p.str").unwrap().0;
        let q = ps_core::pit_final::muat(&pj, &l).unwrap().0;
        let l: Vec<Vec<[f64; 3]>> = q.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let (_, e) = ps_core::pit_final::perdalam(&pj, &l, 255.0).unwrap();
        hasil.push((e.mode, e.rl, e.rp));
    }
    let (a, b) = (&hasil[0], &hasil[1]);
    assert_eq!(a.0, b.0, "pola jalan {a:?} vs {b:?}");
    assert!(a.1 > 100.0 && (a.1 - b.1).abs() < 0.05 * a.1, "panjang jalan {a:?} vs {b:?}");
    assert!((a.2.0 - b.2.0).abs() < 0.1 && (a.2.1 - b.2.1).abs() < 0.001, "lebar / kemiringan {a:?} vs {b:?}");
}
