//! Impor bentuk awal dari berkas (#plf Pit Studio HTML 0.1.44): `data/batas/batas_uji.str` (poligon 9 titik, garis, kotak kecil)
//! → jenis, titik dan RL (isian RL kosong = rata-rata dibulatkan; terisi = dipakai) identik dengan BASE HTML (`batas_k.json`).
mod umum;

#[test]
fn impor_batas_sama_dengan_html() {
    let k = umum::json("batas/batas_k.json");
    let b = umum::byte("batas/batas_uji.str");
    let (l, bad) = ps_core::berkas::baca_garis(&b, "batas_uji.str").unwrap();
    assert_eq!(bad, 0);
    let (jenis, src, zm) = ps_core::digit::pilih_batas(&l).unwrap();
    for (nm, rl) in [("rl_kosong", None), ("rl_200", Some(200.0))] {
        let h = &k[nm];
        assert_eq!(jenis, h["kind"].as_str().unwrap(), "{nm}");
        let hs: Vec<[f64; 2]> = h["src"].as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap()]).collect();
        assert_eq!(src, hs, "{nm}");
        let z = rl.unwrap_or(zm.round());
        assert_eq!(z, h["z"].as_f64().unwrap(), "{nm}");
    }
}
