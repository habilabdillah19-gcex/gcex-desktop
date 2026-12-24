//! Tahap 5c-10: pindah lubang ke kampanye (`kpPindahDlg` / `pindah`), warna collar menurut kolom collar.
use oreworks::format::V;
use oreworks::lapangan::{kolom_collar, pindah_json, SetKampanye};
use oreworks::model::dataset_dari;
use serde_json::json;
use std::collections::HashSet;

fn ds() -> serde_json::Value {
    json!({"nm": "uji", "on": true, "holes": [
        {"id": "AA01", "src": "GC", "p": [0, 0, 100, 0, 0, 0], "au": [1.0], "cx": {"Rig": "R10", "Bit": "HQ"}},
        {"id": "AA02", "src": "EKS", "kp": "eks", "p": [10, 0, 100, 10, 0, 0], "au": [0.2], "cx": {"Rig": "R2"}},
        {"id": "CH03", "src": "CH", "p": [20, 0, 100, 20, 0, 90], "au": [0.1]},
        {"id": "AA04", "src": "GC", "p": [30, 0, 100, 30, 0, 0], "au": [0.3], "cx": {"Rig": ""}}
    ]})
}

fn kp() -> SetKampanye {
    SetKampanye::dari(&V::dari_json(&json!({"list": [
        {"id": "gc", "nm": "GC", "jenis": "GC", "col": "#1565c0", "on": true},
        {"id": "eks", "nm": "Eksplorasi", "jenis": "EKS", "col": "#222222", "on": true},
        {"id": "k1", "nm": "DDH 2026", "jenis": "EKS", "col": "#e53935", "on": true}
    ], "atur": [], "n": 2, "cw": {"m": "kol", "kol": "Rig"}})))
}

#[test]
fn pindah_lubang_ke_kampanye_seperti_html() {
    let mut j = ds();
    let ids: HashSet<String> = ["AA01", "CH03", "XX"].iter().map(|s| s.to_string()).collect();
    assert_eq!(pindah_json(&mut j, &ids, Some(("k1", "EKS"))), 2);
    // h.kp = c.id; h.src = jenis kecuali channel
    assert_eq!(j["holes"][0]["kp"], "k1");
    assert_eq!(j["holes"][0]["src"], "EKS");
    assert_eq!(j["holes"][2]["kp"], "k1");
    assert_eq!(j["holes"][2]["src"], "CH");
    assert!(j["holes"][3].get("kp").is_none());
    let k = kp();
    let d = dataset_dari(&V::dari_json(&j), [0.0; 3]);
    let c = k.get("k1").unwrap();
    let anggota: Vec<&str> = d.lubang.iter().filter(|h| k.anggota(c, h, 0)).map(|h| h.id.as_str()).collect();
    assert_eq!(anggota, ["AA01", "CH03"]);
    // kampanye dihapus: `delete h.kp` → kembali ke kampanye bawaan menurut jenis
    let ids: HashSet<String> = ["AA01"].iter().map(|s| s.to_string()).collect();
    pindah_json(&mut j, &ids, None);
    assert!(j["holes"][0].get("kp").is_none());
    let d = dataset_dari(&V::dari_json(&j), [0.0; 3]);
    assert_eq!(k.dasar(&d.lubang[0]).unwrap().id, "eks");
}

#[test]
fn warna_collar_menurut_kolom_collar() {
    let d = dataset_dari(&V::dari_json(&ds()), [0.0; 3]);
    assert_eq!(d.lubang[0].cx, vec![("Rig".to_string(), "R10".to_string()), ("Bit".to_string(), "HQ".to_string())]);
    assert_eq!(kolom_collar(d.lubang.iter()), ["Rig", "Bit"]);
    let mut k = kp();
    assert_eq!(k.cw_kol, "Rig");
    // kolNilai: unik, urut alami (R2 sebelum R10), kosong diabaikan
    k.kol_nilai = k.hitung_kol_nilai(d.lubang.iter());
    assert_eq!(k.kol_nilai, ["R2", "R10"]);
    let on = [true; 3];
    assert_eq!(k.warna_collar(&d.lubang[1], &on), [0x1e, 0x88, 0xe5]); // PAL[0]
    assert_eq!(k.warna_collar(&d.lubang[0], &on), [0xe5, 0x39, 0x35]); // PAL[1]
    assert_eq!(k.warna_collar(&d.lubang[2], &on), [0xbd, 0xbd, 0xbd]); // tanpa kolom
    assert_eq!(k.warna_collar(&d.lubang[3], &on), [0xbd, 0xbd, 0xbd]); // kosong
    assert_eq!(k.judul_warna(), "Collar: Rig");
    let leg: Vec<String> = k.item_legenda().into_iter().map(|x| x.1).collect();
    assert_eq!(leg, ["R2", "R10", "kosong"]);
}

#[test]
fn legenda_kelas_kadar_seperti_html() {
    let k = SetKampanye::dari(&V::dari_json(&json!({"cw": {"m": "kadar", "kls": "1; 0,5 ; 3"}})));
    let leg: Vec<String> = k.item_legenda().into_iter().map(|x| x.1).collect();
    assert_eq!(leg, ["< 0,5", "0,5 – 1", "1 – 3", "≥ 3", "tanpa data"]);
}
