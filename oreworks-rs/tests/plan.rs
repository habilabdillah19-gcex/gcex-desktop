//! Tahap 5d: plan bor — paritas dengan Ore Works HTML (`tests/acuan_plan.json` dibuat dari halaman HTML:
//! `plParse` berkas `acuan_plan.csv`, `plExport`, `plNextId`, `plName`, `plInitDef` pada `acuan_raw_sql.owproj`,
//! `plGridMk`, `plLineMk`).
use oreworks::format::baca_owproj;
use oreworks::model::Project;
use oreworks::plan::{self, Plan};
use serde_json::Value as J;
use std::path::Path;

fn acuan() -> J {
    serde_json::from_str(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/acuan_plan.json")).unwrap()).unwrap()
}

fn csv() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/acuan_plan.csv")).unwrap()
}

#[test]
fn baca_dan_ekspor_csv_seperti_html() {
    let a = acuan();
    let (hd, rows) = plan::baca_csv(&csv(), "plan_uji.csv").unwrap();
    assert_eq!(serde_json::to_value(&hd).unwrap(), a["parse"]["hd"]);
    let rj: Vec<J> = rows.iter().map(|r| r.json()).collect();
    assert_eq!(J::Array(rj), a["parse"]["rows"]);
    let p = Plan { nm: "plan_uji.csv".into(), on: true, col: "#ff6d00".into(), hd: hd.clone(), rows: rows.clone(), edited: None };
    assert_eq!(p.ekspor_csv(true), a["ekspor"][0].as_str().unwrap());
    assert_eq!(p.ekspor_csv(false), a["ekspor"][1].as_str().unwrap());
    let q = Plan { nm: "Plan baru".into(), hd: plan::PLDEF.iter().map(|s| s.to_string()).collect(), edited: Some(true), ..p.clone() };
    assert_eq!(q.ekspor_csv(false), a["ekspor"][2].as_str().unwrap());
    assert_eq!(p.nama_ekspor(), "plan_uji.csv");
    assert_eq!(q.nama_ekspor(), "Plan baru_edit.csv");
    // kolom wajib hilang
    let e = plan::baca_csv("Hole,X,Y\nA,1,2\n", "x.csv").unwrap_err();
    assert_eq!(e, "x.csv: kolom tidak ditemukan (Z, az, dip, dep)");
    // simpan → baca: objek plan sama
    let j = p.json();
    assert_eq!(Plan::dari_json(&j).json(), j);
}

#[test]
fn penamaan_seperti_html() {
    let a = acuan();
    let ids: Vec<String> = ["PB_001", "X9", "PB_099", "A", "", "H-0007"].iter().map(|s| plan::id_berikut(s)).collect();
    assert_eq!(serde_json::to_value(ids).unwrap(), a["nextid"]);
    let nm: Vec<String> = [("{BENCH}_{NO}", "B230", 7, 3), ("{BENCH}_{NO}", "", 12, 2), ("GC-{BENCH}--{NO}", "", 5, 2), ("{NO}", "X", 123, 2), (" _{BENCH} {NO}_ ", "b1", 4, 4)]
        .iter()
        .map(|(f, b, s, p)| plan::nama_titik(f, b, *s, *p))
        .collect();
    assert_eq!(serde_json::to_value(nm).unwrap(), a["nama"]);
}

#[test]
fn nilai_bawaan_dari_lubang_gc_seperti_html() {
    let a = acuan();
    let m = baca_owproj(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/acuan_raw_sql.owproj")).unwrap();
    let p = Project::dari_mentah(m).unwrap();
    let hs: Vec<_> = oreworks::ekspor::lubang_aktif(&p, &|_| true).into_iter().map(|x| x.0).collect();
    let b = plan::bawaan(hs.into_iter(), p.origin);
    let w = &a["bawaan"];
    assert_eq!((b.az, b.dip, b.td, b.rl, b.pad as f64), (w["az"].as_f64().unwrap(), w["dip"].as_f64().unwrap(), w["td"].as_f64().unwrap(), w["rl"].as_f64().unwrap(), w["pad"].as_f64().unwrap()));
}

fn tiga(v: &[[f64; 2]]) -> Vec<[f64; 2]> {
    v.iter().map(|q| [format!("{:.3}", q[0]).parse().unwrap(), format!("{:.3}", q[1]).parse().unwrap()]).collect()
}

fn dari(j: &J) -> Vec<[f64; 2]> {
    j.as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap()]).collect()
}

#[test]
fn grid_dan_garis_seperti_html() {
    let a = acuan();
    let poly = dari(&a["gridpoly"]);
    for (k, (az, su, sv, st)) in [(0.0, 10.0, 10.0, true), (30.0, 7.0, 9.0, false), (120.0, 12.0, 6.0, true)].into_iter().enumerate() {
        assert_eq!(tiga(&plan::titik_grid(&poly, az, su, sv, st)), dari(&a["grid"][k]), "grid {k}");
    }
    let o = [a["O"][0].as_f64().unwrap(), a["O"][1].as_f64().unwrap()];
    assert_eq!(tiga(&plan::titik_garis(o, [o[0] + 30.0, o[1] + 12.0], 7.0)), dari(&a["garis"]));
    assert_eq!(tiga(&plan::titik_garis(o, [o[0] + 0.5, o[1] + 0.5], 7.0)), dari(&a["garis1"]));
}

#[test]
fn ujung_lubang_rencana() {
    let (_, rows) = plan::baca_csv(&csv(), "x").unwrap();
    let e = rows[0].ujung();
    // az 45, dip -60 (nilai mutlak), 25 m
    let h = 25.0 * 60f64.to_radians().cos();
    assert!((e[0] - (400100.5 + h * 45f64.to_radians().sin())).abs() < 1e-9);
    assert!((e[2] - (230.4 - 25.0 * 60f64.to_radians().sin())).abs() < 1e-9);
}
