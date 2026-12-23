//! Jenis desain Pit final / Staging di satu project (a2 modeSave / modeLoad, a8 + a66 stgInfo, berkas yang disimpan dari
//! Staging) terhadap Pit Studio HTML 0.1.45 — kunci `data/stage/stg_mode_k.json` dari `data/stage/ekspor_stg_mode.js`.
mod umum;
use ps_core::{pit_final, proyek_pit};
use serde_json::{Value, json};

const BERKAS: [&str; 2] = ["stg.pit.json", "stg_sec.pit.json"];

fn deret(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

/// *Buat pit* pada project yang sedang di jenis desain Staging = *Buat staging* HTML: volume, string, keterangan batas
#[test]
fn staging_lewat_jenis_desain_sama_dengan_html() {
    let kunci = umum::json("stage/stg_mode_k.json");
    let mut e = Vec::new();
    for f in BERKAS {
        let mut pj = umum::json(&format!("stage/{f}"));
        proyek_pit::sesudah_buka(&mut pj);
        assert!(proyek_pit::staging_aktif(&pj));
        for (nm, snap, zmax) in [("awal", None, None), ("tangkap0", Some("0"), None), ("tangkap30", Some("30"), None), ("zmax", None, Some("262"))] {
            let h = &kunci[f][nm];
            let mut q = pj.clone();
            if let Some(v) = snap {
                q["snap"] = v.into();
            }
            if let Some(v) = zmax {
                q["prm"]["pZmax"] = v.into();
            }
            let p = pit_final::buat(&q).unwrap();
            let i = p.hasil.stg.clone().unwrap();
            let mut beda = |a: String, b: String, apa: &str| {
                if a != b {
                    e.push(format!("{f} {nm} {apa}: {a} vs html {b}"));
                }
            };
            // `vol_akhir`: volOf permukaan akhir (HTML menampilkan volume basi, MIGRASI.md bug 4)
            beda(p.vol.tot.to_string(), h["vol_akhir"].as_f64().unwrap().to_string(), "volume");
            beda(p.hasil.bench.len().to_string(), h["nb"].to_string(), "bench");
            beda(p.hasil.s.len().to_string(), h["ns"].to_string(), "string");
            beda(format!("{:?}", i.kena), format!("{:?}", deret(&h["kena"])), "RL menempel");
            beda(format!("{:?}", i.tak_utuh), format!("{:?}", deret(&h["tak_utuh"])), "cincin tak utuh");
            beda(format!("{:?}", i.sektor.map_or(vec![], |s| vec![s.0 as f64, s.1 as f64])), format!("{:?}", if h["sektor"].is_null() { vec![] } else { deret(&h["sektor"]) }), "sektor");
            beda(p.awalan(), h["nama"].as_str().unwrap().into(), "nama berkas");
        }
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.join("\n"));
}

/// pindah jenis desain: isian RL & bentuk awal masing-masing; berkas simpanan memuat keduanya
#[test]
fn simpan_dari_staging_lalu_buka() {
    let kunci = umum::json("stage/stg_mode_k.json");
    for f in BERKAS {
        let asal = umum::json(&format!("stage/{f}"));
        let html = &kunci[f]["simpan"];
        let mut pj = asal.clone();
        proyek_pit::sesudah_buka(&mut pj);
        pj["prm"]["pZmax"] = "262".into();
        let b = proyek_pit::untuk_simpan(&pj);
        for k in ["base", "stg", "fbase", "mode"] {
            // `rs` / `rv` dan sejenisnya: HTML menulis undefined = tidak ada
            assert_eq!(b[k], html[k], "{f}: {k}");
        }
        assert!(b.get("_final").is_none());
        // HTML menulis isian Staging (262) ke `prm` milik Pit final; native tidak
        assert_eq!(html["prm"]["pZmax"], "262");
        assert_eq!(b["prm"]["pZmax"], kunci[f]["pindah"]["zmax"]);
        assert_eq!(b["prm"]["srl"], kunci[f]["pindah"]["srl"]);
        // berkas simpanan HTML pun dibuka benar: isian Pit final dipulihkan dari `fbase`
        for berkas in [&b, html] {
            let mut q = berkas.clone();
            proyek_pit::sesudah_buka(&mut q);
            assert_eq!((&q["prm"]["pZmax"], &q["base"]), (&json!("262"), &pj["base"]), "{f}: Staging");
            proyek_pit::pilih_staging(&mut q, false);
            assert_eq!((&q["prm"]["pZmax"], &q["base"], q["mode"].as_str()), (&kunci[f]["pindah"]["zmax"], &asal["base"], Some("new")), "{f}: Pit final");
        }
    }
}

/// tanpa batas pit final (atau batas tanpa string tertutup) Staging = desain baru, tidak ditolak
#[test]
fn staging_tanpa_batas_final() {
    let mut pj = umum::json("stage/stg.pit.json");
    let mut baru = pj.clone();
    baru["base"] = pj["stg"]["base"].clone();
    let v = pit_final::buat(&baru).unwrap();
    proyek_pit::sesudah_buka(&mut pj);
    for fin in [Value::Null, json!({"nm": "terbuka", "L": [[[500700.0, 9100500.0, 300.0], [500800.0, 9100520.0, 300.0]]]})] {
        pj["fin"] = fin;
        let p = pit_final::buat(&pj).unwrap();
        assert_eq!((p.vol.tot, p.hasil.s.len()), (v.vol.tot, v.hasil.s.len()));
        assert!(p.hasil.stg.is_none() && p.staging);
    }
}

/// kotak "Jalan staging menuju jalan pit final" tersimpan di project (`sfroad`) dan dibaca kembali
#[test]
fn setelan_jalan_ke_final_tersimpan() {
    let mut pj = umum::json("stage/stg.pit.json");
    let s = ps_core::desain::rapi::setelan_project(&pj).unwrap();
    assert!(s.sf);
    s.ke_project(&mut pj);
    assert!(pj.get("sfroad").is_none());
    ps_core::desain::rapi::Setelan { sf: false, ..s.clone() }.ke_project(&mut pj);
    assert!(!ps_core::desain::rapi::setelan_project(&pj).unwrap().sf);
    s.ke_project(&mut pj);
    assert!(ps_core::desain::rapi::setelan_project(&pj).unwrap().sf);
}
