//! Kirim register ke workbook Excel sama dengan `xlsx_patch.py` (kunci: `alat/rekam_xlsx.py`).
mod umum;
use bm_core::asmined::register::Isi;
use bm_core::prj::Arsip;
use bm_core::xlsx::{Kirim, Status, kirim};
use bm_core::{xlsx, xml};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

fn isi(v: &Value) -> Isi {
    match v {
        Value::Number(n) => Isi::N(n.as_f64().unwrap()),
        v => Isi::T(v.as_str().unwrap_or("").into()),
    }
}
fn bagian(p: &Path, n: &str) -> Vec<u8> {
    let mut b = vec![];
    Arsip::buka_zip(p).unwrap().salin(n, &mut b).unwrap();
    b
}
/// Bentuk baku: angka dibaca sebagai angka, teks tanpa beda cara menulis tanda khusus
fn baku(e: &xml::Elemen) -> Value {
    let mut a: Vec<_> = e.atr.iter().filter(|a| !a.0.starts_with("xmlns")).map(|a| (a.0.clone(), xml::buka_lolos(&a.1))).collect();
    a.sort();
    let t = e.teks();
    json!([e.lokal(), a, t.parse::<f64>().map_or(json!(t), |v| json!(v)), e.el().map(baku).collect::<Vec<_>>()])
}

#[test]
fn kirim_register_sama_python() {
    let d = umum::Sementara::baru("xlsx");
    let k = umum::json("asmined/xlsx_k.json");
    for q in k.as_array().unwrap() {
        let n = q["n"].as_str().unwrap();
        let p = d.0.join(format!("{n}.xlsx"));
        let awal = umum::b64(&q["file"]);
        fs::write(&p, &awal).unwrap();
        let kepala: Vec<String> = q["kepala"].as_array().unwrap().iter().map(|h| h.as_str().unwrap().into()).collect();
        let baris: Vec<Vec<Isi>> = q["baris"].as_array().unwrap().iter().map(|b| b.as_array().unwrap().iter().map(isi).collect()).collect();
        let a = Kirim { kepala: &kepala, baris: &baris, sheet: q["sheet"].as_str().unwrap(), kunci: "Kode Poligon GC", perbarui: q["perbarui"] == true };
        let r = kirim(&p, &a, false, 0);
        assert_eq!(fs::read(&p).unwrap(), awal, "{n}: memeriksa tidak mengubah file");
        if let Some(g) = q.get("galat") {
            assert_eq!(&json!(r.unwrap_err()), g, "{n}");
            assert!(kirim(&p, &a, true, 0).is_err() && fs::read(&p).unwrap() == awal);
            continue;
        }
        let r = r.unwrap();
        let w = &q["rencana"];
        let peta: Vec<_> = r.peta.iter().map(|m| json!({"header": m.0, "column": if m.1.is_empty() { Value::Null } else { json!(m.1) }, "status": match m.2 { Status::Ditulis => "ditulis", Status::Rumus => "rumus (tidak ditimpa)", Status::TidakAda => "tidak ada di sheet" }})).collect();
        assert_eq!((json!(r.sheet), json!(r.baris_header), json!(r.kolom_kunci), json!(peta)), (w["sheet"].clone(), w["header_row"].clone(), w["key_column"].clone(), w["mapping"].clone()), "{n}");
        assert_eq!(json!(r.baris.iter().map(|b| json!({"code": b.kode, "row": b.baris, "action": if b.baru { "baru" } else { "perbarui" }})).collect::<Vec<_>>()), w["rows"], "{n}");
        assert_eq!(json!(r.lewat.iter().map(|b| json!({"code": b.0, "reason": b.1})).collect::<Vec<_>>()), w["skipped"], "{n}");
        assert_eq!((json!(r.baru()), json!(r.diperbarui()), json!(r.peringatan)), (w["added"].clone(), w["updated"].clone(), w["warnings"].clone()), "{n}");

        let r = kirim(&p, &a, true, 0).unwrap();
        let ubah = q["bagian"].as_object().unwrap();
        for b in &Arsip::buka_zip(&p).unwrap().berkas {
            match ubah.get(&b.nama) {
                Some(x) => assert_eq!(baku(&xml::baca(&bagian(&p, &b.nama)).unwrap().akar), baku(&xml::baca(x.as_str().unwrap().as_bytes()).unwrap().akar), "{n} {}", b.nama),
                None => {
                    let asli = d.0.join("asli.xlsx");
                    fs::write(&asli, &awal).unwrap();
                    assert_eq!(bagian(&p, &b.nama), bagian(&asli, &b.nama), "{n} {}", b.nama);
                }
            }
        }
        assert_eq!(r.cadangan.map(|c| fs::read(c).unwrap() == awal), (!ubah.is_empty()).then_some(true), "{n}: cadangan");
        assert!(!fs::read_dir(&d.0).unwrap().flatten().any(|f| f.file_name().to_string_lossy().starts_with(".gcex")));
    }
}

#[test]
fn cadangan_workbook_lain_tidak_ikut_terhapus() {
    let d = umum::Sementara::baru("xlsx_cadangan");
    let k = umum::json("asmined/xlsx_k.json");
    let p = d.0.join("reg.xlsx");
    fs::write(&p, umum::b64(&k[0]["file"])).unwrap();
    let b = d.0.join("_backup_gcex");
    fs::create_dir(&b).unwrap();
    for i in 0..40 {
        fs::write(b.join(format!("reg_202501{:02}-0000{:02}.xlsx", i % 28 + 1, i)), "a").unwrap();
        fs::write(b.join(format!("reg_lain_202501{:02}-0000{:02}.xlsx", i % 28 + 1, i)), "a").unwrap();
    }
    let kepala = ["Kode Poligon GC".to_string(), "Pit".into()];
    kirim(&p, &Kirim { kepala: &kepala, baris: &[vec![Isi::T("X".into()), Isi::T("P1".into())]], sheet: "", kunci: "", perbarui: false }, true, 1_800_000_000_000).unwrap();
    let n = |a: &str| fs::read_dir(&b).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().starts_with(a)).count();
    assert_eq!((n("reg_2"), n("reg_lain")), (30, 40));
}

#[test]
fn huruf_kolom() {
    assert_eq!([1, 26, 27, 52, 703].map(xlsx::huruf), ["A", "Z", "AA", "AZ", "AAA"]);
}
