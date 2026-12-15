//! Impor data bor: angka acuan dari `dsBuild` Ore Works HTML 0.40.2 pada CSV sintetis (fiktif).
use oreworks::bor::{ds_build, kp_impor, rapikan, Berkas, KpKonteks};
use serde_json::Value as J;
use std::collections::HashMap;

const COLLAR: &str = r#"﻿Hole_ID,East,North,RL,Depth,Dip,Azimuth,Hole_Purpose,Campaign,Geologist,Note
"GC_001",500010.5,9100020.25,120.4,30,-90,0,Grade Control,GC 2026,AB,
PDH001,500100,9100100,130,80.5,-60,45,Exploration,,CD,deep
123,500050,9100060,125,25,,,,,,
45,500055,9100065,126.5,20,-55,270,,Fase 2,,x
TR01,500200,9100200,140,15,-5,90,,,,
XYZ,500060,9100070,124,40,,,,,,
BAD1,abc,9100000,100,10,,,,,,
,500000,9100000,100,10,,,,,,
GC_001,500011,9100021,121,32,-90,0,Grade Control,GC 2026,AB,dup
RES-7,500300,9100300,150,60,-70,180,res,,,
"#;
const SURVEY: &str = r#"Hole_ID;Depth;Dip;Azimuth
PDH001;0;-60;45
PDH001;40,5;-58,5;47
PDH001;80;-57;50
TR01;0;-3;90
TR01;10;-4;92
45;0;-55;270
RES-7;30;-72;181
RES-7;0;-70;180
XYZ;;-80;10
BADS;10;x;5
"#;
const ASSAY: &str = r#"HoleID	From	To	Au_ppm	Cu_pct	Ag	Sample_ID	Remark
GC_001	0	2	0.35	0.1	1	S001	ok
GC_001	2	4	<0.01	0.2	2	S002	ok
GC_001	4	6.5	1.25	-0.005	NA	S003	x
GC_001	8	10	-99	0.3	3	S004	
PDH001	0	1.5	>10	0.4		P1	
PDH001	1.5	3	0.7	0.5	4	P2	
PDH001	3	2	5	1	1	P3	
PDH001	50	90	2.2	0.1	1	P4	
TR01	0	5	0.9	0.1	1	T1	
TR01	5	10	≤0.02	0.1	1	T2	
ORPHAN	0	1	3	1	1	O1	
123	5	10	0.6	0.2	2	N1	
45	2	4	-0.02	<0.05	1	N2	
XYZ	0	40	0.55	0.1	1	X1	
"#;
const GEO: &str = r#"Hole_ID,From,To,Lith,Domain,Ox
GC_001,0,3,SAP,D1,OX
GC_001,3,10,QV,D2,
PDH001,10,20,AND,,FR
123,0,25,TUF,D1,
PDH001,0,10,SAP,D1,OX
PDH001,20,20,X,,
"#;
const COLLAR2: &str = r#"BHID;X;Y;Z;EOH
A1;500000,5;9100000;100;12
A2;500010;9100010,25;101;
"#;
const ASSAY2: &str = r#"BHID;from;to;Au (g/t)
A1;0;6;0,8
A1;6;12;<0,01
A2;0;3;2
"#;

fn b(name: &str, txt: &str, kind: &str) -> Berkas {
    Berkas { name: name.into(), txt: txt.into(), kind: kind.into(), au: None }
}

fn hole<'a>(d: &'a J, id: &str) -> &'a J {
    d["holes"].as_array().unwrap().iter().find(|h| h["id"] == id).unwrap()
}

fn p_sama(h: &J, harap: &[f64]) {
    let p: Vec<f64> = h["p"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    assert_eq!(p.len(), harap.len(), "{}", h["id"]);
    for (a, b) in p.iter().zip(harap) {
        assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{}: {a} vs {b}", h["id"]);
    }
}

fn au(h: &J) -> Vec<Option<f64>> {
    h["au"].as_array().unwrap().iter().map(|x| x.as_f64()).collect()
}

#[test]
fn empat_tabel_sama_dengan_html() {
    let f = [b("collar.csv", COLLAR, "collar"), b("survey.csv", SURVEY, "survey"), b("assay.tsv", ASSAY, "assay"), b("geo.csv", GEO, "geo")];
    let (d, o) = ds_build(&f, "uji", "upsert", "auto", None, &HashMap::new());
    assert_eq!(o, [500111.0, 9100117.0, 131.0]);
    let ids: Vec<&str> = d["holes"].as_array().unwrap().iter().map(|h| h["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["45", "123", "GC_001", "PDH001", "TR01", "XYZ", "RES-7"]);
    let src: Vec<&str> = d["holes"].as_array().unwrap().iter().map(|h| h["src"].as_str().unwrap()).collect();
    assert_eq!(src, ["GC", "GC", "GC", "EKS", "CH", "GC", "EKS"]);
    p_sama(hole(&d, "45"), &[-560.0, -520.0, -45.0, -571.4715287269792, -520.0, -61.38304088577215, -582.9430574539583, -520.0, -77.76608177154415, -674.7152872703737, -520.0, -208.83040885772104]);
    p_sama(hole(&d, "GC_001"), &[-1000.0, -960.0, -100.0, -1000.0, -960.0, -120.0, -1000.0, -960.0, -140.0, -1000.0, -960.0, -165.0, -1000.0, -960.0, -180.0, -1000.0, -960.0, -200.0, -1000.0, -960.0, -420.0]);
    p_sama(hole(&d, "PDH001"), &[-110.0, -170.0, -10.0, -104.69669914105907, -164.69669913873076, -22.990381056675062, -99.39339828211814, -159.39339827746153, -35.98076211334998, 69.49159283132758, 7.041723802685738, -441.7411041434741, 225.85274127835874, 148.95339542999864, -781.4002102450933]);
    p_sama(hole(&d, "XYZ"), &[-510.0, -470.0, -70.0, -497.93852415692527, -401.5959713421762, -463.9231012048832]);
    p_sama(hole(&d, "RES-7"), &[1890.0, 1830.0, 190.0, 1888.3820729452418, 1634.7029781341553, -377.22474112431854]);
    assert_eq!(au(hole(&d, "45")), vec![None, Some(0.02_f64), None]);
    assert_eq!(au(hole(&d, "123")), vec![None, Some(0.6_f64), None]);
    assert_eq!(au(hole(&d, "GC_001")), vec![Some(0.35_f64), Some(0.01_f64), Some(1.25_f64), None, Some(0.0_f64), None]);
    assert_eq!(au(hole(&d, "PDH001")), vec![Some(10.0_f64), Some(0.7_f64), None, Some(2.2_f64)]);
    assert_eq!(d["dlx"], serde_json::json!({"Au_ppm": 0.02, "Cu_pct": 0.05}));
    assert_eq!(d["info"], "7 lubang ber-assay · geologi 3 lubang");
    assert_eq!(d["warn"], serde_json::json!(["collar.csv: 1 baris tanpa koordinat dilewati", "1 Hole_ID tanpa collar dan tidak ada di data lama → dilewati: ORPHAN (periksa penulisan Hole_ID antar tabel)", "1 lubang tanpa survey → dianggap vertikal"]));
    assert_eq!(d["used"], serde_json::json!(["collar.csv → collar", "survey.csv → survey", "assay.tsv → assay (Au: Au_ppm; 3 kolom elemen)", "geo.csv → geologi (3 lubang, kolom: Lith, Domain, Ox)", "5 nilai di bawah batas deteksi (\"<x\" atau negatif) dibaca sebagai nilai DL: Au_ppm 0.02, Cu_pct 0.05"]));
    // langkah sesudahnya: channel TR01 dilewati, kn/tk dibuang, kunci seperti prjState HTML
    let r = rapikan(d, &mut kp_bawaan(None, vec![]));
    assert_eq!(r.n_lubang, 6);
    let kunci: Vec<&str> = r.simpan.as_object().unwrap().keys().map(|k| k.as_str()).collect();
    assert_eq!(kunci, ["nm", "mode", "on", "dlx", "holes", "hi", "info", "geo", "gcols", "ael", "acols"]);
    assert!(r.simpan["holes"].as_array().unwrap().iter().all(|h| h.get("kn").is_none() && h.get("tk").is_none() && h["src"] != "CH"));
    assert!(r.simpan["ael"].get("TR01").is_none());
}

#[test]
fn deteksi_otomatis_titik_koma_desimal_koma() {
    let f = [b("collar2.csv", COLLAR2, ""), b("assay2.csv", ASSAY2, "")];
    let (d, o) = ds_build(&f, "uji", "upsert", "auto", None, &HashMap::new());
    assert_eq!(o, [500005.0, 9100005.0, 101.0]);
    p_sama(hole(&d, "A1"), &[-45.0, -50.0, -10.0, -45.0, -50.0, -70.0, -45.0, -50.0, -130.0]);
    assert_eq!(au(hole(&d, "A1")), vec![Some(0.8_f64), Some(0.01_f64)]);
    p_sama(hole(&d, "A2"), &[50.0, 52.5, 0.0, 50.0, 52.5, -30.0]);
    assert_eq!(au(hole(&d, "A2")), vec![Some(2.0_f64)]);
    assert_eq!(d["warn"], serde_json::json!(["2 lubang tanpa survey → dianggap vertikal"]));
}

#[test]
fn append_melewati_lubang_yang_ada() {
    use oreworks::bor::Lama;
    let mut prev = HashMap::new();
    prev.insert("A1".to_string(), Lama { pts: vec![[0.0; 3], [0.0, 0.0, -5.0]], au: vec![None], src: "GC".into(), kp: None });
    let f = [b("collar2.csv", COLLAR2, ""), b("assay2.csv", ASSAY2, "")];
    let (d, _) = ds_build(&f, "uji", "append", "auto", Some([0.0; 3]), &prev);
    let ids: Vec<&str> = d["holes"].as_array().unwrap().iter().map(|h| h["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["A2"]);
    assert!(d["warn"].as_array().unwrap().iter().any(|w| w == "1 Hole_ID sudah ada → dilewati (Append)"));
}

#[test]
fn simpan_lalu_buka_dataset_baru() {
    use oreworks::model::Project;
    use oreworks::simpan::{buat_owproj, simpan_owproj, Tambal};
    let f = [b("collar.csv", COLLAR, "collar"), b("survey.csv", SURVEY, "survey"), b("assay.tsv", ASSAY, "assay"), b("geo.csv", GEO, "geo")];
    let (d, o) = ds_build(&f, "uji", "upsert", "auto", None, &HashMap::new());
    let r = rapikan(d, &mut kp_bawaan(None, vec![]));
    let dir = std::env::temp_dir().join(format!("owrs_bor_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let berkas = dir.join("bor.owproj");
    buat_owproj(&berkas, "bor", [0.0; 3], "2026-12-15T00:00:00.000Z", "Ore Works (uji)").unwrap();
    let oj = serde_json::json!(o.map(|x| x as i64));
    let t = [
        Tambal::Ganti { bagian: "origin", nilai: oj.clone() },
        Tambal::Info { k: "origin", v: oj.to_string() },
        Tambal::Tambah { bagian: "dataset", nilai: r.simpan.clone() },
    ];
    simpan_owproj(&berkas, &berkas, &t).unwrap();
    let p = Project::buka(&berkas).unwrap();
    assert_eq!(p.origin, o);
    assert_eq!(p.dataset.len(), 1);
    let ds = &p.dataset[0];
    assert_eq!(ds.lubang.len(), 6);
    let pdh = ds.lubang.iter().find(|h| h.id == "PDH001").unwrap();
    // collar absolut kembali persis
    assert_eq!([pdh.p[0][0] + o[0], pdh.p[0][1] + o[1], pdh.collar_rl], [500100.0, 9100100.0, 130.0]);
    assert_eq!(ds.n_assay, 11);
    std::fs::remove_dir_all(&dir).ok();
}

fn kp_bawaan(pil: Option<&str>, atur: Vec<(String, String)>) -> KpKonteks {
    KpKonteks {
        list: vec![("gc".into(), "GC".into(), "GC".into(), false), ("eks".into(), "Eksplorasi".into(), "EKS".into(), false)],
        atur,
        n: 1,
        pil: pil.map(str::to_string),
    }
}

/// (pesan, [(id, src, kp)], kampanye baru [(id, nm, col)], n) dari `kpImpor` HTML 0.40.2
fn cek_kp(files: &[Berkas], kp: &mut KpKonteks, pesan: &str, harap: &[(&str, &str, Option<&str>)], baru: &[(&str, &str, &str)], n: u64) {
    let (d, _) = ds_build(files, "uji", "upsert", "auto", None, &HashMap::new());
    let mut holes = d["holes"].as_array().unwrap().clone();
    let (m, b) = kp_impor(&mut holes, kp);
    assert_eq!(m, pesan);
    let dapat: Vec<(String, String, Option<String>)> =
        holes.iter().map(|h| (h["id"].as_str().unwrap().into(), h["src"].as_str().unwrap().into(), h.get("kp").and_then(|v| v.as_str()).map(str::to_string))).collect();
    let harap: Vec<(String, String, Option<String>)> = harap.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.map(str::to_string))).collect();
    assert_eq!(dapat, harap);
    assert!(holes.iter().all(|h| h.get("kn").is_none() && h.get("tk").is_none()));
    let bb: Vec<(String, String, String)> = b.iter().map(|c| (c["id"].as_str().unwrap().into(), c["nm"].as_str().unwrap().into(), c["col"].as_str().unwrap().into())).collect();
    assert_eq!(bb, baru.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())).collect::<Vec<_>>());
    assert_eq!(kp.n, n);
}

#[test]
fn kampanye_dari_kolom_campaign() {
    let f = [b("collar.csv", COLLAR, "collar"), b("survey.csv", SURVEY, "survey"), b("assay.tsv", ASSAY, "assay")];
    cek_kp(
        &f,
        &mut kp_bawaan(None, vec![]),
        "Kampanye: Fase 2 1 · GC 3 · GC 2026 1 · Eksplorasi 2 · 2 lubang tidak dikenali kampanyenya (mis. 123, XYZ) → masuk GC.",
        &[("45", "GC", Some("k1")), ("123", "GC", None), ("GC_001", "GC", Some("k2")), ("PDH001", "EKS", None), ("TR01", "CH", None), ("XYZ", "GC", None), ("RES-7", "EKS", None)],
        &[("k1", "Fase 2", "#e53935"), ("k2", "GC 2026", "#43a047")],
        3,
    );
}

#[test]
fn kampanye_aturan_awalan_dan_pilihan() {
    let f = [b("collar.csv", COLLAR, "collar"), b("survey.csv", SURVEY, "survey")];
    cek_kp(
        &f,
        &mut kp_bawaan(None, vec![("res".into(), "eks".into()), ("X".into(), "gc".into())]),
        "Kampanye: Fase 2 1 · GC 3 · GC 2026 1 · Eksplorasi 2 · 1 lubang tidak dikenali kampanyenya (mis. 123) → masuk GC.",
        &[("45", "GC", Some("k1")), ("123", "GC", None), ("GC_001", "GC", Some("k2")), ("PDH001", "EKS", None), ("TR01", "CH", None), ("XYZ", "GC", Some("gc")), ("RES-7", "EKS", Some("eks"))],
        &[("k1", "Fase 2", "#e53935"), ("k2", "GC 2026", "#43a047")],
        3,
    );
    let f = [b("collar.csv", COLLAR, "collar")];
    cek_kp(
        &f,
        &mut kp_bawaan(Some("eks"), vec![]),
        "Kampanye: Eksplorasi 7",
        &[("45", "EKS", Some("eks")), ("123", "EKS", Some("eks")), ("GC_001", "EKS", Some("eks")), ("PDH001", "EKS", Some("eks")), ("TR01", "CH", Some("eks")), ("XYZ", "EKS", Some("eks")), ("RES-7", "EKS", Some("eks"))],
        &[],
        1,
    );
}
