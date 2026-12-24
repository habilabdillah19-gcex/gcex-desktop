//! Editor tabel bor ("Validasi & edit tabel"): ekspor CSV / laporan, susunan baris tampil, sisip
//! baris, dan bangun ulang dataset dari tabel mentah yang diedit → disimpan (`Tambal::GantiItem`).
//! Data fiktif.
use oreworks::bor::{csv_read, ds_build, Berkas, Csv};
use oreworks::model::Project;
use oreworks::simpan::{buat_owproj, simpan_owproj, Tambal};
use oreworks::tabel_bor::{self as tb, Mentah, Tabel};
use oreworks::validasi::{lampirkan, vg_check, vg_guess, vg_mapped, TabelPeta, KS};
use serde_json::{json, Value as J};
use std::collections::{HashMap, HashSet};

const COLLAR: &str = "Lubang;Timur;Utara;Elevasi;Kedalaman;Kemiringan;Arah\nGC_01;400010,5;8000020;220,4;30;-90;0\nGC_02;40O030;8000020;221;24;-60;90\nEX_01;400100;8000100;230;80,5;-60;45\n";
const ASSAY: &str = "Lubang,Dari,Sampai,Au_ppm\nGC_01,0,2,0.35\nGC_01,2,4,1.2\nGC_02,0,3,0.8\nEX_01,30,42,2.2\n";

fn csv(sep: char, hd0: &[&str], rows: &[&[&str]]) -> Csv {
    Csv { sep, hd0: hd0.iter().map(|s| s.to_string()).collect(), hd: hd0.iter().map(|s| s.to_lowercase()).collect(), rows: rows.iter().map(|r| r.iter().map(|s| s.to_string()).collect()).collect() }
}

#[test]
fn ekspor_csv_seperti_html() {
    // toCsv: pemisah asli, CRLF, kutip bila berisi pemisah / kutip / baris baru
    let t = csv(';', &["Hole ID", "Catatan"], &[&["GC_01", "a;b"], &["GC_02", "kata \"x\""], &["GC_03", "1,5"], &["GC_04", "dua\nbaris"]]);
    assert_eq!(tb::ke_csv(&t), "Hole ID;Catatan\r\nGC_01;\"a;b\"\r\nGC_02;\"kata \"\"x\"\"\"\r\nGC_03;1,5\r\nGC_04;\"dua\nbaris\"");
    let t = csv(',', &["a"], &[&["1,5"]]);
    assert_eq!(tb::ke_csv(&t), "a\r\n\"1,5\"");
    assert_eq!(tb::dasar("collar.csv"), "collar");
    assert_eq!(tb::dasar("data.v2.txt"), "data.v2");
    assert_eq!(tb::dasar(""), "tabel");
    assert_eq!(tb::nama_laporan(Some("GC Pit-A.csv")), "Laporan_validasi_GC_Pit-A.csv");
    assert_eq!(tb::nama_laporan(None), "Laporan_validasi_impor.csv");
}

fn tabel_uji() -> [Option<Tabel>; 4] {
    let mut t: [Option<Tabel>; 4] = Default::default();
    for (i, (k, s)) in [("collar", COLLAR), ("assay", ASSAY)].into_iter().enumerate() {
        let c = csv_read(s);
        let m = vg_guess(k, &c, &HashMap::new());
        t[if i == 0 { 0 } else { 2 }] = Some(Tabel { name: format!("{k}.csv"), tb: c, map: m });
    }
    t
}

fn cek(t: &[Option<Tabel>; 4]) -> HashMap<&'static str, oreworks::validasi::HasilCek> {
    let p: HashMap<&str, TabelPeta> = (0..4).filter_map(|i| t[i].as_ref().map(|x| (KS[i], TabelPeta { tb: &x.tb, map: &x.map }))).collect();
    vg_check(&p, &HashSet::new())
}

#[test]
fn laporan_dan_susunan_tampil() {
    let t = tabel_uji();
    let r = cek(&t);
    let c = r.get("collar").unwrap();
    assert!(c.rows.get(&1) == Some(&'E'), "Timur 40O030 harus galat: {:?}", c.iss);
    let lap = tb::laporan(&t, &r);
    let l: Vec<&str> = lap.split("\r\n").collect();
    assert_eq!(l[0], "Tabel,File,Baris,Hole_ID,Kolom,Nilai,Tingkat,Aturan,Pesan");
    assert!(l.iter().any(|x| x.starts_with("Collar,collar.csv,3,GC_02,Timur,40O030,Galat,")), "{lap}");
    // hanya baris bermasalah, cari, urut angka turun
    let ct = &t[0].as_ref().unwrap().tb;
    assert_eq!(tb::susun_tampil(ct, Some(c), "", true, None, None), vec![1]);
    assert_eq!(tb::susun_tampil(ct, Some(c), "ex_", false, None, None), vec![2]);
    assert_eq!(tb::susun_tampil(ct, Some(c), "", false, None, Some((4, true))), vec![2, 0, 1]);
    // kolom Timur tidak semuanya angka → urut teks alami
    assert_eq!(tb::susun_tampil(ct, Some(c), "", false, None, Some((1, false))), vec![1, 0, 2]);
    let rule = c.iss.iter().find(|q| q.r == 1).unwrap().rule;
    assert_eq!(tb::susun_tampil(ct, Some(c), "", false, Some(rule), None), vec![1]);
    assert_eq!(tb::banding_alami("GC_2", "GC_10"), std::cmp::Ordering::Less);
}

#[test]
fn sisip_baris_menyalin_hole_id_dan_from() {
    let mut t = tabel_uji();
    let a = t[2].as_mut().unwrap();
    let (at, c) = tb::sisip_baris(a, Some(1));
    assert_eq!(at, 2);
    assert_eq!(a.tb.rows[2], vec!["GC_01", "4", "", ""]);
    assert_eq!(c, 2, "pilihan pindah ke kolom To");
    let mut col = tabel_uji();
    let (at, c) = tb::sisip_baris(col[0].as_mut().unwrap(), None);
    assert_eq!((at, c), (3, 0));
    assert_eq!(col[0].as_ref().unwrap().tb.rows[3][0], "EX_01");
}

/// Project dengan dataset bertabel mentah; Timur GC_02 salah ketik (huruf O).
fn project_raw(dir: &std::path::Path) -> std::path::PathBuf {
    let t = tabel_uji();
    let files: Vec<Berkas> = [0usize, 2].iter().map(|&i| {
        let x = t[i].as_ref().unwrap();
        Berkas { name: x.name.clone(), txt: String::new(), kind: KS[i].into(), au: x.map.iter().position(|m| m == "au"), tb: Some(vg_mapped(KS[i], &x.tb, &x.map)) }
    }).collect();
    let (mut d, o) = ds_build(&files, "Bor uji", "upsert", "auto", None, &HashMap::new());
    let m: Vec<(&str, &str, &Csv, &[String])> = [0usize, 2].iter().map(|&i| {
        let x = t[i].as_ref().unwrap();
        (KS[i], x.name.as_str(), &x.tb, x.map.as_slice())
    }).collect();
    lampirkan(&mut d, &m, "auto");
    for k in ["used", "warn", "_sid", "_vert"] {
        d.as_object_mut().unwrap().remove(k);
    }
    let f = dir.join("tabel_bor.owproj");
    std::fs::remove_file(&f).ok();
    buat_owproj(&f, "tabel", [0.0; 3], "2026-12-16T00:00:00.000Z", "Ore Works (uji)").unwrap();
    let oj = json!(o.map(|x| x as i64));
    simpan_owproj(&f, &f, &[Tambal::Ganti { bagian: "origin", nilai: oj.clone() }, Tambal::Info { k: "origin", v: oj.to_string() }, Tambal::Tambah { bagian: "dataset", nilai: d }]).unwrap();
    f
}

#[test]
fn bangun_ulang_dataset_dari_tabel_diedit() {
    let dir = std::env::temp_dir().join(format!("ow_tabel_bor_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = project_raw(&dir);
    let p = Project::buka(&f).unwrap();
    assert_eq!(p.dataset.len(), 1);
    assert!(p.dataset[0].ada_raw);
    let ids: Vec<&str> = p.dataset[0].lubang.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, ["GC_01", "GC_02", "EX_01"]);
    // "40O030" terbaca 40 (parseFloat) → collar GC_02 jauh di luar lokasi
    assert!((p.dataset[0].lubang[1].p[0][0] + p.origin[0] - 40.0).abs() < 0.11);
    // tabel mentah dari berkas → edit sel → bangun ulang
    let m = oreworks::format::baca_owproj(&f).unwrap();
    let mut lama = m.bagian.get("dataset").unwrap().items()[0].ke_json();
    lama["fm"] = J::Null;
    lama["on"] = json!(true);
    let mut raw = Mentah::dari_json(&lama["raw"]).unwrap();
    assert_eq!(raw.kind, "auto");
    assert_eq!(raw.t[0].as_ref().unwrap().tb.sep, ';');
    assert_eq!(raw.ke_json(), lama["raw"], "raw bolak-balik identik");
    raw.t[0].as_mut().unwrap().tb.rows[1][1] = "400030".into();
    let j = tb::bangun_ulang(&lama, &raw, p.origin, &HashMap::new()).unwrap();
    let ks: Vec<&str> = j.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(&ks[..3], ["nm", "mode", "on"]);
    assert!(ks.ends_with(&["gcat", "raw"]));
    assert_eq!(j["nm"], "Bor uji");
    assert_eq!(j["raw"]["t"]["collar"]["tb"]["rows"][1][1], "400030");
    assert_eq!(j["raw"]["t"]["collar"]["tb"]["sep"], ";");
    let ids: Vec<&str> = j["holes"].as_array().unwrap().iter().map(|h| h["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["GC_01", "GC_02", "EX_01"]);
    // simpan sebagai pengganti dataset[0] lalu buka ulang
    simpan_owproj(&f, &f, &[Tambal::GantiItem { bagian: "dataset", i: 0, nilai: j }]).unwrap();
    let p2 = Project::buka(&f).unwrap();
    assert_eq!(p2.dataset.len(), 1);
    let ids: Vec<&str> = p2.dataset[0].lubang.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, ["GC_01", "GC_02", "EX_01"]);
    let gc2 = &p2.dataset[0].lubang[1];
    assert!((gc2.p[0][0] + p2.origin[0] - 400030.0).abs() < 0.11, "{:?}", gc2.p[0]);
    // pemetaan kolom wajib rusak → ditolak dengan pesan
    let mut rusak = raw.clone();
    rusak.t[0].as_mut().unwrap().map[0] = "ign".into();
    assert!(tb::bangun_ulang(&lama, &rusak, p.origin, &HashMap::new()).unwrap_err().starts_with("Perbaiki pemetaan kolom dulu: Collar"));
    // tabel tanpa lubang → ditolak
    let mut kosong = raw.clone();
    kosong.t[0].as_mut().unwrap().tb.rows.clear();
    kosong.t[2].as_mut().unwrap().tb.rows.clear();
    assert_eq!(tb::bangun_ulang(&lama, &kosong, p.origin, &HashMap::new()).unwrap_err(), "Tidak ada lubang atau geologi yang bisa dibangun dari tabel ini.");
    std::fs::remove_dir_all(&dir).ok();
}

/// Regresi: `.owproj` yang disimpan HTML menyimpan tabel mentah sebagai tabel SQL (`{$sql:"ds1_assay"}`);
/// dulu terbaca kosong sehingga editor tabel membuka tabel tanpa baris.
#[test]
fn raw_tabel_sql_dari_html() {
    let f = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/acuan_raw_sql.owproj");
    let m = oreworks::format::baca_owproj(&f).unwrap();
    let d = m.bagian.get("dataset").unwrap().items()[0].ke_json();
    let raw = Mentah::dari_json(&d["raw"]).unwrap();
    let c = raw.t[0].as_ref().unwrap();
    assert_eq!(c.tb.sep, ';');
    assert_eq!(c.tb.rows.len(), 3);
    assert_eq!(c.tb.rows[0], ["GC_01", "400010,5", "8000020", "220,4", "30", "-90", "0", "Grade Control"]);
    let a = raw.t[2].as_ref().unwrap();
    assert_eq!(a.tb.hd0, ["Lubang", "Dari", "Sampai", "Au_ppm", "Lab"]);
    assert_eq!(a.tb.rows.len(), 7);
    assert_eq!(a.tb.rows[0], ["GC_01", "0", "2", "5", "ALS"]);
    assert_eq!(a.tb.rows[1], ["GC_01", "2", "4", "<0.01", "ALS"]);
    assert_eq!(a.tb.rows[6], ["EX_01", "40", "50", "abc", "INT"]);
    assert_eq!(raw.t[3].as_ref().unwrap().tb.rows[2], ["EX_01", "0", "40", "AND", ""]);
    // bangun ulang dari tabel itu = lubang yang tersimpan
    let p = Project::buka(&f).unwrap();
    let j = tb::bangun_ulang(&d, &raw, p.origin, &HashMap::new()).unwrap();
    let norm = |x: &J| oreworks::format::V::dari_json(x).ke_json();
    assert_eq!(norm(&j["holes"]), norm(&d["holes"]));
}
