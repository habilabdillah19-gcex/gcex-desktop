//! Lisensi native identik dengan electron/license.js (kunci jawaban: pso-rs/tools/ekspor_lisensi.js; salinan dari pso-rs/data/mesin, kunci UJI, bukan kunci penerbit).
use base64::Engine;
use bm_core::lisensi::*;
use serde_json::Value;

fn data() -> Value { serde_json::from_str(include_str!("../../data/lisensi/lisensi_k.json")).unwrap() }
fn pk_uji(d: &Value) -> ed25519_dalek::VerifyingKey {
    let der = base64::engine::general_purpose::STANDARD.decode(d["pub_spki"].as_str().unwrap()).unwrap();
    ed25519_dalek::VerifyingKey::from_bytes(der[der.len() - 32..].try_into().unwrap()).unwrap()
}

#[test]
fn id_komputer_sama_dengan_js() {
    for p in data()["id_mentah"].as_array().unwrap() { assert_eq!(id_dari_mentah(p[0].as_str().unwrap()), p[1].as_str().unwrap()); }
}

#[test]
fn kunci_publik_penerbit_terbaca() {
    // kunci publik asli dari electron/license.js harus dapat dimuat (32 byte terakhir SPKI)
    let src = include_str!("../../../electron/license.js");
    let b64 = src.split("-----BEGIN PUBLIC KEY-----\\n").nth(1).unwrap().split("\\n").next().unwrap();
    assert_eq!(b64, PUBKEY_SPKI, "PUBKEY di Rust harus sama dengan electron/license.js");
    let _ = kunci_publik();
}

#[test]
fn verifikasi_identik_60_kasus() {
    let d = data();
    let pk = pk_uji(&d);
    let (mid, hari) = (d["mid"].as_str().unwrap(), d["hari"].as_str().unwrap());
    let mut n = 0;
    for k in d["kasus"].as_array().unwrap() {
        let key = d["kunci"][k["nama"].as_str().unwrap()].as_str().unwrap();
        let r = periksa_dengan(key, k["app"].as_str().unwrap(), k["last"].as_str(), mid, hari, &pk);
        let ctx = format!("{} {} {:?}", k["nama"], k["app"], k["last"]);
        assert_eq!(r.ok, k["ok"].as_bool().unwrap(), "{ctx}: {}", r.alasan);
        assert_eq!(r.alasan, k["reason"].as_str().unwrap(), "{ctx}");
        assert_eq!(r.kedaluwarsa, k["expired"].as_bool().unwrap(), "{ctx}");
        assert_eq!(r.sisa_hari, k["days"].as_i64(), "{ctx}");
        match (&r.info, k["info"].is_null()) {
            (None, true) => {}
            (Some(i), false) => {
                let j = &k["info"];
                assert_eq!((i.id.as_str(), i.n.as_str(), i.o.as_str(), i.e.as_str(), i.i.as_str(), i.m.as_str()), (j["id"].as_str().unwrap(), j["n"].as_str().unwrap(), j["o"].as_str().unwrap(), j["e"].as_str().unwrap(), j["i"].as_str().unwrap(), j["m"].as_str().unwrap()), "{ctx}");
            }
            _ => panic!("{ctx}: info beda"),
        }
        n += 1;
    }
    assert_eq!(n, 60);
}

#[test]
fn penyimpan_aktivasi_jam_mundur_dan_hapus() {
    let d = data();
    let dir = std::env::temp_dir().join(format!("bm_lis_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let hari = std::sync::Arc::new(std::sync::Mutex::new("2026-06-01".to_string()));
    let h2 = hari.clone();
    let p = Penyimpan::dengan(&dir, d["mid"].as_str().unwrap().into(), pk_uji(&d), Box::new(move || h2.lock().unwrap().clone()));
    assert!(p.periksa("pso").tidak_ada);
    assert!(!p.aktifkan(d["kunci"]["lain_app"].as_str().unwrap(), "pso").ok);
    assert!(!p.berkas.exists(), "kunci yang ditolak tidak disimpan");
    let r = p.aktifkan(d["kunci"]["exp"].as_str().unwrap(), "pso");
    assert!(r.ok && r.sisa_hari == Some(29), "{r:?}");
    assert!(p.periksa("pso").ok);
    *hari.lock().unwrap() = "2026-07-20".into();
    assert!(p.periksa("pso").kedaluwarsa);
    *hari.lock().unwrap() = "2026-06-10".into(); // jam dimundurkan: tetap kedaluwarsa
    let r = p.periksa("pso");
    assert!(!r.ok && r.kedaluwarsa && r.alasan.contains("lebih awal"), "{r:?}");
    // berkas sama dengan format Electron: {key, at, last}
    let v: Value = serde_json::from_slice(&std::fs::read(&p.berkas).unwrap()).unwrap();
    assert_eq!(v["last"], "2026-07-20");
    assert!(v["key"].as_str().unwrap().starts_with("GCEX1."));
    p.hapus();
    assert!(p.periksa("pso").tidak_ada);
    // syarat penggunaan: kunci lain di settings.json dipertahankan
    assert!(!syarat_disetujui(&dir));
    std::fs::create_dir_all(berkas_setelan(&dir).parent().unwrap()).unwrap();
    std::fs::write(berkas_setelan(&dir), r#"{"theme":"gelap"}"#).unwrap();
    setujui_syarat(&dir, "2026-06-01T00:00:00.000Z").unwrap();
    assert!(syarat_disetujui(&dir));
    let v: Value = serde_json::from_slice(&std::fs::read(berkas_setelan(&dir)).unwrap()).unwrap();
    assert_eq!(v["theme"], "gelap");
    // versi mengikuti teks yang ditampilkan; persetujuan teks lama diminta ulang, yang lebih baru berlaku
    let teks = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../legal-gcex/SYARAT_PENGGUNAAN.txt")).unwrap();
    assert!(teks.contains(&format!("terms version: {VERSI_SYARAT}")));
    for (t, ok) in [("2026-10-29", false), ("2027-01-05", true)] {
        std::fs::write(berkas_setelan(&dir), format!(r#"{{"termsAccepted":"{t}"}}"#)).unwrap();
        assert_eq!(syarat_disetujui(&dir), ok, "{t}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn tanggal_utc() {
    assert_eq!(tanggal_dari_hari(0), "1970-01-01");
    assert_eq!(tanggal_dari_hari(20_819), "2027-01-01");
    assert_eq!(tanggal_dari_hari(19_782), "2024-02-29");
}
