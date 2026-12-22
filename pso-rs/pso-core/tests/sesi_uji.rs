//! Uji sesi aplikasi: alur lengkap sintetis -> optimasi -> NPV -> ekspor -> simpan/buka proyek (dibandingkan dengan kunci HTML).
use pso_core::sesi::*;
use serde_json::{json, Value};
use std::io::Read;

fn npv_kunci() -> Vec<Value> {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/npv_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}

fn sesi_bawaan() -> Sesi {
    let mut s = Sesi::baru();
    for (k, v) in [("nx", 20), ("ny", 16), ("nz", 10)] { s.nilai.insert(k.into(), json!(v)); }
    s.nilai.insert("rlTopo".into(), json!(110));
    s.nilai.insert("rlAcuan".into(), json!(110));
    s
}

#[test]
fn alur_lengkap_sama_dengan_html() {
    let mut s = sesi_bawaan();
    s.jalankan(&|_, _| {}).unwrap();
    let k = npv_kunci().into_iter().find(|k| k["nama"] == "bersarang_bawaan").unwrap();
    let h = s.hasil.as_ref().unwrap();
    assert_eq!(h.k.shell.len(), 7);
    let n = s.npv.as_ref().unwrap();
    for (a, b) in n.iter().zip(k["npv"].as_array().unwrap()) {
        assert_eq!(a.terbaik, b["terbaik"].as_f64().unwrap());
        assert_eq!(a.terburuk, b["terburuk"].as_f64().unwrap());
    }
    assert_eq!(s.shell_pilih, 6);
    assert!(s.sensitivitas().is_some());
    // ekspor
    let t = tanggal_surpac(1_797_724_800); // 2026-12-20
    assert_eq!(t, "20-Dec-26");
    assert_eq!(s.ekspor_str(&t).unwrap().len(), 2);
    assert_eq!(s.ekspor_outline(&t).unwrap().len(), 1);
    assert!(s.ekspor_blok().unwrap()[0].1.starts_with(b"x,y,z,i,j,k,kadar,shell\n"));
    assert!(s.ekspor_mdl().unwrap()[0].0.ends_with("_shell.mdl"));
    let csv = String::from_utf8(s.ekspor_ringkas().unwrap().remove(0).1).unwrap();
    assert_eq!(csv.lines().count(), 8);
    s.set_wilayah_poligon(vec![[10000.0, 20000.0], [10100.0, 20000.0], [10100.0, 20100.0]]).unwrap();
    assert!(s.ekspor_wilayah(&t).unwrap()[0].1.starts_with(b"PSO_wilayah,20-Dec-26"));
}

#[test]
fn simpan_buka_proyek_identik() {
    let mut s = sesi_bawaan();
    s.nilai.insert("namaProyek".into(), json!("Uji Sesi"));
    s.jalankan(&|_, _| {}).unwrap();
    s.set_wilayah_persegi(10050.0, 10150.0, 20020.0, 20100.0);
    s.shell_pilih = 3;
    let f = std::env::temp_dir().join(format!("sesi_{}.owproj", std::process::id()));
    s.simpan_proyek(&f, "2026-12-20T00:00:00.000Z").unwrap();
    assert_eq!(s.nama_berkas_proyek(), "Uji_Sesi.owproj");
    let mut b = Sesi::baru();
    b.buka_proyek(&f).unwrap();
    let _ = std::fs::remove_file(&f);
    assert_eq!(b.nilai["namaProyek"], "Uji Sesi");
    assert_eq!(b.shell_pilih, 3);
    assert_eq!(b.wilayah, s.wilayah);
    let (m1, m2) = (s.model.as_ref().unwrap(), b.model.as_ref().unwrap());
    assert_eq!((m1.nx, m1.ny, m1.nz), (m2.nx, m2.ny, m2.nz));
    assert_eq!(m1.grade, m2.grade);
    let (h1, h2) = (s.hasil.as_ref().unwrap(), b.hasil.as_ref().unwrap());
    assert_eq!(h1.k.shell.len(), h2.k.shell.len());
    for (x, y) in h1.k.shell.iter().zip(&h2.k.shell) { assert_eq!(x.mask, y.mask); assert_eq!(x.st.nilai, y.st.nilai); }
    assert_eq!(s.npv.as_ref().unwrap()[6].terbaik, b.npv.as_ref().unwrap()[6].terbaik);
    // dari proyek yang dibuka, ekspor tetap jalan
    assert!(b.ekspor_mdl().is_ok());
}

#[test]
fn csv_dan_wilayah_str() {
    let mut s = sesi_bawaan();
    // CSV block model sintetis 8x8x6, kadar 1 di tengah
    let mut c = String::from("x,y,z,au\n");
    for k in 0..6 { for j in 0..8 { for i in 0..8 { let au = if (2..6).contains(&i) && (2..6).contains(&j) && k < 4 { 2.5 } else { 0.0 }; c += &format!("{},{},{},{au}\n", 1005 + i * 10, 2005 + j * 10, 105 + k * 10); } } }
    s.nilai.insert("sumber".into(), json!("csv"));
    s.nilai.insert("modeTopo".into(), json!("puncak"));
    s.set_berkas("csvBM", vec![("bm.csv".into(), c.into_bytes())]).unwrap();
    assert_eq!(s.nilai["peta"]["kadar"], "3");
    s.nilai.insert("srMaks".into(), json!(20));
    s.jalankan(&|_, _| {}).unwrap();
    assert!(s.hasil.as_ref().unwrap().k.shell.iter().any(|x| x.st.ore > 0.0));
    // STR poligon wilayah
    let str_ = "w,20-Dec-26,,x\n0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000\n1, 2000.000, 1000.000, 160.000, a\n1, 2000.000, 1060.000, 160.000, a\n1, 2060.000, 1060.000, 160.000, a\n1, 2060.000, 1000.000, 160.000, a\n1, 2000.000, 1000.000, 160.000, a\n0, 0.000, 0.000, 0.000,\n0, 0.000, 0.000, 0.000, END\n";
    s.set_berkas("strWilayah", vec![("w.str".into(), str_.as_bytes().to_vec())]).unwrap();
    assert!(s.poligon_wilayah().is_some_and(|p| p.len() >= 4), "{:?} / {:?}", s.wilayah, s.status);
}

#[test]
fn format_angka_id() {
    assert_eq!(fmt_id(1234567.0, 0), "1.234.567");
    assert_eq!(fmt_id(1234.5, 1), "1.234,5");
    assert_eq!(fmt_id(-12.0, 0), "-12");
    assert_eq!(fmt_id(0.31679, 3), "0,317");
}
