//! Format project sama dengan HTML: angka JSON, hash, kemasan, .dh3d, .prj, gcex_proyek.db.
mod umum;
use bm_core::{js, json, kemas, prj, projdb, proyek::Proyek};
use serde_json::{Value, json};
use std::io::Cursor;
use umum::{Sementara, b64};

fn teks(v: &Value) -> String {
    String::from_utf8(b64(v)).unwrap()
}

#[test]
fn angka_sama_dengan_json_stringify() {
    let k = umum::json("proyek/folder_k.json");
    let a = k["angka"].as_array().unwrap();
    assert!(a.len() > 4000);
    for x in a {
        let n = |i: usize| x[i].as_str().unwrap().parse::<u64>().unwrap();
        let v = f64::from_bits(n(0) << 32 | n(1));
        assert_eq!(js::angka(v), x[2].as_str().unwrap());
    }
}

#[test]
fn hash_dan_nama_berkas_sama_html() {
    for h in umum::json("proyek/folder_k.json")["hash"].as_array().unwrap() {
        let s = h[0].as_str().unwrap();
        assert_eq!(kemas::hash(s), h[1].as_str().unwrap());
        assert_eq!(kemas::slug(s), h[2].as_str().unwrap(), "{s}");
    }
    assert_eq!(kemas::slug_prj("  Vein A/B  "), "Vein_A_B");
    assert_eq!(kemas::slug_prj("測"), "proyek");
}

#[test]
fn berkas_folder_html_terbaca_dan_tertulis_sama() {
    let k = umum::json("proyek/folder_k.json");
    for (n, v) in k["folder"].as_object().unwrap().iter().filter(|(n, _)| n.ends_with(".json")) {
        let t = teks(v);
        let i = kemas::buka(&t).unwrap();
        let mut meta = i.meta.clone();
        meta.as_object_mut().unwrap().shift_remove("hash");
        assert!(kemas::kemas(meta, &json::tulis(&i.body)) == t, "{n}: tulisan ulang berbeda");
        assert_eq!(kemas::meta_saja(&t[..t.len().min(6000)]).unwrap(), i.meta);
    }
}

#[test]
fn berkas_rusak_ditolak() {
    let t = teks(&umum::json("proyek/folder_k.json")["folder"]["gcex_project.json"]);
    let galat = |t: &str| kemas::buka(t).unwrap_err();
    for potong in [t.len() / 2, t.len() - 1000] {
        assert_eq!(galat(&t[..potong]), "file terpotong");
    }
    assert!(galat(&t.replacen("\"cutoff\":\"\"", "\"cutoff\":\"1\"", 1)).contains("tidak cocok dengan hash"));
    assert!(galat("").contains("tidak dikenali"));
    assert!(kemas::buka(&format!("{t}\r\n")).is_ok(), "baris kosong di akhir bukan kerusakan");
    // terpotong di batas karakter mana pun: ditolak, tidak panik
    for i in (0..400).chain([t.len() - 3, t.len() - 2, t.len() - 1]) {
        if t.is_char_boundary(i) {
            assert!(kemas::buka(&t[..i]).is_err());
        }
    }
}

#[test]
fn dh3d_bolak_balik_sama() {
    let k = umum::json("proyek/folder_k.json");
    let t = teks(&k["berkas"]["VeinA_Simulasi.dh3d"]);
    let p = Proyek::dari_dh3d(&t).unwrap();
    assert!(p.ke_dh3d() == t);
    assert_eq!(p.site(), "Site Uji é \"A\"\\ 😀");
    let s = p.sumber().unwrap();
    assert_eq!(s.nama, "SIM_BM_GC_kadar.csv");
    assert!(s.ukuran > 0 && !p.bm_besar());
    // pekerjaan yang masuk folder = yang ditulis FP.save HTML pada keadaan yang sama
    let f = kemas::buka(&teks(&k["folder"]["gcex_project.json"])).unwrap();
    assert_eq!(p.kerja_folder(), f.body["work"]);
    for x in ["{}", "[]", "x", r#"{"format":"dh3d-project","name":"a"}"#, r#"{"format":"dh3d-project","data":{}}"#] {
        assert!(Proyek::dari_dh3d(x).is_err(), "{x}");
    }
}

#[test]
fn koordinat_rusak_dibuang() {
    let p = Proyek::baru("a".into(), String::new(), json!({"topoData": [[500000, 9000000, 10], [1e200, 5, 1], null, [0, 0, 0], [500010, 9000010, null]], "pitData": [], "anch": [-1e300, 1, 1, 1, 0, 1]}), Value::Null);
    assert_eq!(json::tulis(&p.data), r#"{"topoData":[[500000,9000000,10],null,[500010,9000010,null]],"pitData":[],"anch":[500000,500010,9000000,9000010,0,10]}"#);
}

#[test]
fn prj_html_terbaca() {
    let k = umum::json("proyek/folder_k.json");
    let d = Sementara::baru("prj_html");
    let f = d.0.join("a.prj");
    let isi = b64(&k["berkas"]["VeinA_Simulasi.prj"]);
    std::fs::write(&f, &isi).unwrap();
    let a = prj::Arsip::buka(&f).unwrap();
    assert_eq!(json::teks(&a.manifest, "createdBy"), "Uji Sátu 測");
    assert!(a.proyek().unwrap().ke_dh3d() == teks(&k["berkas"]["VeinA_Simulasi.dh3d"]));
    assert_eq!(a.sumber().len(), 1);
    // satu bita isi berubah: ketahuan dari CRC
    let mut r = isi.clone();
    let n = r.len();
    r[n / 3] ^= 0x55;
    std::fs::write(&f, r).unwrap();
    assert!(prj::Arsip::buka(&f).and_then(|a| a.proyek()).is_err());
    for potong in [0, 10, n / 2, n - 5] {
        std::fs::write(&f, &isi[..potong]).unwrap();
        assert!(prj::Arsip::buka(&f).is_err(), "terpotong {potong}");
    }
}

#[test]
fn prj_native_terbaca_ulang_dengan_sumber() {
    let k = umum::json("proyek/folder_k.json");
    let p = Proyek::dari_dh3d(&teks(&k["berkas"]["VeinA_Simulasi.dh3d"])).unwrap();
    let d = Sementara::baru("prj_native");
    let (s, f) = (d.0.join("lokasi lain.csv"), d.0.join("a.prj"));
    let isi: Vec<u8> = (0..700_000u32).map(|i| (i * 7 % 251) as u8).collect();
    std::fs::write(&s, &isi).unwrap();
    let mut c = Cursor::new(vec![]);
    let n = prj::tulis(&mut c, &p, "Uji", Some(("model é.csv", &s)), 1_796_000_000_000).unwrap();
    assert_eq!(n as usize, c.get_ref().len());
    std::fs::write(&f, c.get_ref()).unwrap();
    let a = prj::Arsip::buka(&f).unwrap();
    assert!(a.proyek().unwrap().ke_dh3d() == p.ke_dh3d());
    assert_eq!(a.sumber(), [("model é.csv".to_string(), 700_000)]);
    let mut b = vec![];
    a.salin("sumber/model é.csv", &mut b).unwrap();
    assert!(b == isi);
    // milik aplikasi lain
    let r = String::from_utf8_lossy(c.get_ref()).contains("GC-Ex Block Model");
    assert!(r);
    let mut x = c.into_inner();
    let i = x.windows(17).position(|w| w == b"GC-Ex Block Model").unwrap();
    x[i..i + 17].copy_from_slice(b"GC-Ex Drillhole\x20\x20");
    std::fs::write(&f, x).unwrap();
    assert!(prj::Arsip::buka(&f).is_err());
}

#[test]
fn database_sama_dengan_python() {
    let k = umum::json("proyek/projdb_k.json");
    let d = Sementara::baru("projdb");
    let kunci = "ProyekUji|Vein é";
    let p = projdb::lokasi(&d.0, kunci);
    assert_eq!(p.file_name().unwrap().to_str().unwrap(), k["cache"].as_str().unwrap());
    let l = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for (i, langkah) in k["langkah"].as_array().unwrap().iter().enumerate() {
        let tab: Vec<_> = langkah.as_array().unwrap().iter().map(|t| projdb::Tabel {
            nama: t["name"].as_str().unwrap().into(),
            kunci: l(&t["key"]),
            kolom: l(&t["cols"]),
            baris: t["rows"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().clone()).collect(),
            penuh: t.get("full") != Some(&json!(false)),
        }).collect();
        let h = &k["hasil"][i];
        let r = projdb::sinkron(&p, kunci, "bm", "Uji Sátu", "0.24.125", &format!("2026-12-01 03:{:02}:05", i + 1), &tab).unwrap();
        assert_eq!(r, h["ringkas"], "langkah {i}");
        let c = rusqlite::Connection::open(&p).unwrap();
        for (t, isi) in h["isi"].as_object().unwrap() {
            let mut q = c.prepare(&format!("SELECT * FROM \"{t}\"")).unwrap();
            let n = q.column_count();
            let baris: Vec<Value> = q.query_map([], |r| Ok((0..n).map(|j| match r.get_ref(j).unwrap() {
                rusqlite::types::ValueRef::Null => Value::Null,
                rusqlite::types::ValueRef::Integer(x) => json!(x),
                rusqlite::types::ValueRef::Real(x) => json!(x),
                x => json!(x.as_str().unwrap()),
            }).collect())).unwrap().map(|x| x.unwrap()).collect();
            let mau: Vec<Value> = isi.as_array().unwrap().iter().map(|b| b.as_array().unwrap().iter().map(|x| x.get("r").map_or(x.clone(), |r| json!(r.as_str().unwrap().parse::<f64>().unwrap()))).collect()).collect();
            assert_eq!(baris, mau, "langkah {i} tabel {t}");
        }
        let info = projdb::info(&p, 15).unwrap();
        let mau: Vec<(String, i64)> = h["info"]["tabel"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_i64().unwrap())).collect();
        assert_eq!(info.tabel, mau);
        assert_eq!(info.view, l(&h["info"]["view"]));
        assert_eq!(info.riwayat.len(), h["info"]["riwayat"].as_array().unwrap().len());
        assert_eq!(info.sinkron.unwrap()[1], "Uji Sátu");
    }
    // berkas rusak dari folder tidak mengganti salinan kerja
    let baik = std::fs::read(&p).unwrap();
    assert!(projdb::muat(&p, b"bukan sqlite").unwrap_err().contains("bukan file SQLite"));
    let mut rusak = baik.clone();
    let n = rusak.len();
    rusak[4096..n].fill(7);
    assert!(projdb::muat(&p, &rusak).is_err());
    assert!(std::fs::read(&p).unwrap() == baik);
    projdb::muat(&p, &baik).unwrap();
}

/// Folder kedua bernama sama tanpa database tidak mewarisi isi folder pertama.
#[test]
fn folder_senama_tidak_mewarisi_database() {
    use bm_core::projdb::*;
    let d = std::env::temp_dir().join(format!("bm-senama-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let (a, b, akar) = (d.join("A/Pit"), d.join("B/Pit"), d.join("akar"));
    for x in [&a, &b] {
        std::fs::create_dir_all(x).unwrap();
    }
    let mut t = tabel_asmined_kosong();
    t.baris = vec![t.kolom.iter().map(|k| if k == "ton" { serde_json::json!(9999) } else { serde_json::json!(k) }).collect()];
    ke_folder(&akar, &a, "Pit|Z", "Budi", "1", &[t]).unwrap();
    ke_folder(&akar, &b, "Pit|Z", "Budi", "1", &[tabel_asmined_kosong()]).unwrap();
    let n = |f: &std::path::Path| info(&f.join(NAMA), 9).unwrap();
    assert_eq!(n(&a).riwayat.len(), 1);
    assert!(n(&b).riwayat.is_empty());
    assert_eq!(n(&b).tabel.iter().find(|t| t.0 == "asmined").unwrap().1, 0);
    // berkas yang dihapus dari folder juga mulai dari kosong
    std::fs::remove_file(a.join(NAMA)).unwrap();
    ke_folder(&akar, &a, "Pit|Z", "Budi", "1", &[tabel_asmined_kosong()]).unwrap();
    assert!(n(&a).riwayat.is_empty());
    let _ = std::fs::remove_dir_all(&d);
}
