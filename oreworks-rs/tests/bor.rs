//! Impor data bor: angka acuan dari `dsBuild` Ore Works HTML 0.40.2 pada CSV sintetis (fiktif).
use oreworks::bor::{ds_build, kp_impor, rapikan, Berkas, FmKonteks, KpKonteks, Rapi, Titik};
use serde_json::Value as J;
use std::collections::{HashMap, HashSet};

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
    Berkas { name: name.into(), txt: txt.into(), kind: kind.into(), au: None, tb: None }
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
    // langkah sesudahnya: channel TR01 pindah ke Pemetaan, kn/tk dibuang, kunci seperti prjState HTML
    let r = rapikan(d, &mut kp_bawaan(None, vec![]), &fm_kosong(o));
    assert_eq!(r.n_lubang, 6);
    let kunci: Vec<&str> = r.simpan.as_object().unwrap().keys().map(|k| k.as_str()).collect();
    assert_eq!(kunci, ["nm", "mode", "on", "dlx", "holes", "hi", "info", "geo", "gcols", "ael", "acols"]);
    assert!(r.simpan["holes"].as_array().unwrap().iter().all(|h| h.get("kn").is_none() && h.get("tk").is_none() && h["src"] != "CH"));
    assert!(r.simpan["ael"].get("TR01").is_none());
    let ch = r.kanal.expect("TR01 masuk ke Pemetaan");
    assert_eq!((ch.n_baru, ch.n_ubah, ch.n_iv), (1, 0, 2));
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
    let r = rapikan(d, &mut kp_bawaan(None, vec![]), &fm_kosong(o));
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
    let (m, b, _) = kp_impor(&mut holes, kp);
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

const CH_COLLAR: &str = r#"Hole_ID,East,North,RL,Depth,Dip,Azimuth,Hole_Purpose
TR01,500200,9100200,140,12,-2,95,Channel
TR02,500300,9100250,150,8,-3,180,Trench
TR03,500320,9100260,151,6,-1,10,CH
DH9,500310,9100240,160,40,-90,0,GC
"#;
const CH_SURVEY: &str = r#"Hole_ID,Depth,Dip,Azimuth
TR01,0,-2,95
TR01,6,-2,95
TR01,12,-6,100
TR02,0,-3,180
TR02,4,-3,180.2
TR02,8,-3,180
"#;
const CH_ASSAY: &str = r#"Hole_ID,From,To,Au_g/t,Cu %,SampleNo
TR01,0,3,1.234,0.05,C1
TR01,3,7,0.4,0.07,C2
TR01,7,12,<0.01,0.02,C3
DH9,0,2,0.8,0.1,D1
"#;
const CH_GEO: &str = r#"Hole_ID,From,To,Lithology,Alteration,Description
TR01,0,5,QV,SIL,  urat kuarsa 
TR01,5,12,AND,ARG,
TR02,0,3,SAP,,soil
TR02,3,8,AND,PRO,
"#;
/// `FM.F`, `FM.els`, `FM.id`, dataset "Channel sampling (pemetaan)" dan lubang yang tersisa dari
/// `dsChToFm` + `fmChDs` Ore Works HTML 0.40.2 sesudah impor (COLLAR..GEO) lalu (CH_*).
const ACUAN_KANAL: &str = r#"{"F": [{"id": 1, "k": "ch", "nm": "TR01", "pts": [[500200, 9100200, 140], [500211.947, 9100198.955, 139.581]], "on": true, "a": {"grup": "uji", "ket": "impor CSV Data bor"}, "iv": [{"f": 0, "t": 3, "sid": "C1", "v": {"Au_g/t": 1.234, "Cu_pct": 0.05}, "lith": "QV", "alt": "SIL", "desc": "urat kuarsa"}, {"f": 3, "t": 7, "sid": "C2", "v": {"Au_g/t": 0.4, "Cu_pct": 0.07}, "lith": "QV", "alt": "SIL", "desc": "urat kuarsa"}, {"f": 7, "t": 12, "sid": "C3", "v": {"Au_g/t": 0.01, "Cu_pct": 0.02}, "lith": "AND", "alt": "ARG", "desc": ""}], "ivm": 3, "geo": [{"f": 0, "t": 5, "v": {"Lith": "QV", "Alt": "SIL", "Deskripsi": "urat kuarsa"}}, {"f": 5, "t": 12, "v": {"Lith": "AND", "Alt": "ARG", "Deskripsi": ""}}]}, {"id": 2, "k": "ch", "nm": "TR02", "pts": [[500300, 9100250, 150], [500299.986, 9100242.011, 149.581]], "on": true, "a": {"grup": "uji", "ket": "impor CSV Data bor"}, "iv": [{"f": 0, "t": 3, "sid": "", "v": {}, "lith": "SAP", "alt": "", "desc": "soil"}, {"f": 3, "t": 8, "sid": "", "v": {}, "lith": "AND", "alt": "PRO", "desc": ""}], "ivm": 3, "geo": [{"f": 0, "t": 3, "v": {"Lith": "SAP", "Alt": "", "Deskripsi": "soil"}}, {"f": 3, "t": 8, "v": {"Lith": "AND", "Alt": "PRO", "Deskripsi": ""}}]}, {"id": 3, "k": "ch", "nm": "TR03", "pts": [[500320, 9100260, 151], [500321.042, 9100265.908, 150.895]], "on": true, "a": {"grup": "uji", "ket": "impor CSV Data bor"}, "iv": [{"f": 0, "t": 6, "sid": "", "v": {}, "lith": "", "alt": "", "desc": ""}], "ivm": 6, "geo": []}], "els": ["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm", "Cu_pct", "Au_g/t"], "id": 4, "ds": {"nm": "Channel sampling (pemetaan)", "mode": "upsert", "on": true, "fm": true, "holes": [{"id": "TR01", "src": "CH", "p": [890, 830, 90, 919.8676664504455, 827.387485448271, 88.95249416231906, 959.6912217180943, 823.904132694006, 87.55581971207789, 1009.4699999998556, 819.5500000007451, 85.80999999999989, 1009.4699999998556, 819.5500000007451, 85.80999999999989], "au": [0, 0, 0, 0]}, {"id": "TR02", "src": "CH", "p": [1890, 1330, 190, 1889.9474999500671, 1300.0412214547396, 188.42874850241174, 1889.8599999997532, 1250.109999999404, 185.8099999999999, 1889.8599999997532, 1250.109999999404, 185.8099999999999], "au": [0, 0, 0]}, {"id": "TR03", "src": "CH", "p": [2090, 1430, 200, 2100.4198186681606, 1489.0789718739688, 198.95001827240947, 2100.4200000001583, 1489.0799999982119, 198.9500000000001], "au": [0, 0]}], "hi": {}, "info": "3 channel dari pemetaan lapangan", "geo": {"TR01": [{"f": 0, "t": 5, "v": {"Lith": "QV", "Alt": "SIL", "Deskripsi": "urat kuarsa"}}, {"f": 5, "t": 12, "v": {"Lith": "AND", "Alt": "ARG", "Deskripsi": ""}}], "TR02": [{"f": 0, "t": 3, "v": {"Lith": "SAP", "Alt": "", "Deskripsi": "soil"}}, {"f": 3, "t": 8, "v": {"Lith": "AND", "Alt": "PRO", "Deskripsi": ""}}]}, "gcols": ["Lith", "Alt", "Deskripsi"], "ael": {"TR01": [{"f": 0, "t": 3, "v": {"Cu_pct": 0.05, "Au_g/t": 1.234}}, {"f": 3, "t": 7, "v": {"Cu_pct": 0.07, "Au_g/t": 0.4}}, {"f": 7, "t": 12, "v": {"Cu_pct": 0.02, "Au_g/t": 0.01}}], "TR02": [{"f": 0, "t": 3, "v": {}}, {"f": 3, "t": 8, "v": {}}], "TR03": [{"f": 0, "t": 6, "v": {}}]}, "acols": ["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm", "Cu_pct", "Au_g/t"]}, "holes": ["DH9"]}"#;

fn fm_kosong(o: Titik) -> FmKonteks {
    FmKonteks { els: ["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm"].map(String::from).to_vec(), ada: HashSet::new(), o }
}

/// sama seperti JSON HTML: urutan kunci, isi, angka sampai 1e-9
fn sama_j(a: &J, b: &J, jalur: &str) {
    match (a, b) {
        (J::Object(x), J::Object(y)) => {
            assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{jalur}");
            for (k, v) in x {
                sama_j(v, &y[k], &format!("{jalur}.{k}"));
            }
        }
        (J::Array(x), J::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{jalur}");
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                sama_j(p, q, &format!("{jalur}[{i}]"));
            }
        }
        (J::Number(x), J::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!((x - y).abs() <= 1e-9 * x.abs().max(1.0), "{jalur}: {x} vs {y}");
        }
        _ => assert_eq!(a, b, "{jalur}"),
    }
}

/// impor berurutan seperti HTML (project baru), pemetaan sebagai JSON bagian `pemetaan`
fn impor_kanal(set: &[[(&str, &str); 4]]) -> (J, Titik, Rapi) {
    let mut pm = J::Null;
    let (mut o, mut akhir) = (None, None);
    for f in set {
        let files: Vec<Berkas> = f.iter().zip(["collar", "survey", "assay", "geo"]).map(|((n, t), k)| b(n, t, k)).collect();
        let (d, o2) = ds_build(&files, "uji", "upsert", "auto", o, &HashMap::new());
        o = Some(o2);
        let els = pm["els"].as_array().map(|e| e.iter().map(|x| x.as_str().unwrap().to_string()).collect()).unwrap_or_else(|| fm_kosong(o2).els);
        let ada = pm["F"].as_array().into_iter().flatten().filter(|f| f["k"] == "ch").map(|f| f["nm"].as_str().unwrap().to_string()).collect();
        let r = rapikan(d, &mut kp_bawaan(None, vec![]), &FmKonteks { els, ada, o: o2 });
        let ch = r.kanal.as_ref().unwrap();
        oreworks::kanal::gabung_kanal(&mut pm, &ch.fitur, &ch.els);
        akhir = Some(r);
    }
    (pm, o.unwrap(), akhir.unwrap())
}

const SET1: [(&str, &str); 4] = [("collar.csv", COLLAR), ("survey.csv", SURVEY), ("assay.tsv", ASSAY), ("geo.csv", GEO)];
const SET2: [(&str, &str); 4] = [("ch_collar.csv", CH_COLLAR), ("ch_survey.csv", CH_SURVEY), ("ch_assay.csv", CH_ASSAY), ("ch_geo.csv", CH_GEO)];

#[test]
fn channel_ke_pemetaan_sama_dengan_html() {
    let (pm, o, r) = impor_kanal(&[SET1, SET2]);
    let h: J = serde_json::from_str(ACUAN_KANAL).unwrap();
    sama_j(&pm["F"], &h["F"], "F");
    sama_j(&pm["els"], &h["els"], "els");
    sama_j(&pm["id"], &h["id"], "id");
    sama_j(&oreworks::kanal::fm_ch_ds(&pm, o).unwrap(), &h["ds"], "ds");
    let holes: Vec<J> = r.simpan["holes"].as_array().unwrap().iter().map(|x| x["id"].clone()).collect();
    sama_j(&J::Array(holes), &h["holes"], "holes");
    assert!(r.pesan.iter().any(|m| m.starts_with("3 channel / trench masuk ke Pemetaan sebagai Channel sampling (2 baru, 1 diperbarui, 6 interval)")));
}

#[test]
fn simpan_channel_lalu_buka() {
    use oreworks::model::Project;
    use oreworks::simpan::{buat_owproj, simpan_owproj, Tambal};
    let dir = std::env::temp_dir().join(format!("owrs_kanal_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let berkas = dir.join("kanal.owproj");
    buat_owproj(&berkas, "kanal", [0.0; 3], "2026-12-15T00:00:00.000Z", "Ore Works (uji)").unwrap();
    // dua kali impor, dua kali simpan: channel TR01 diperbarui, bukan digandakan
    let mut o0 = None;
    for set in [SET1, SET2] {
        let files: Vec<Berkas> = set.iter().zip(["collar", "survey", "assay", "geo"]).map(|((n, t), k)| b(n, t, k)).collect();
        let p0 = Project::buka(&berkas).unwrap();
        let (d, o) = ds_build(&files, "uji", "upsert", "auto", o0, &HashMap::new());
        let fm = FmKonteks {
            els: p0.lap.pemetaan.unsur.clone(),
            ada: p0.lap.pemetaan.fitur.iter().filter(|f| f.k == "ch").map(|f| f.nm.clone()).collect(),
            o,
        };
        let r = rapikan(d, &mut kp_bawaan(None, vec![]), &fm);
        let ch = r.kanal.unwrap();
        let oj = serde_json::json!(o.map(|x| x as i64));
        let mut t = vec![Tambal::Tambah { bagian: "dataset", nilai: r.simpan }, Tambal::Kanal { fitur: ch.fitur, els: ch.els }];
        if o0.is_none() {
            t.insert(0, Tambal::Ganti { bagian: "origin", nilai: oj.clone() });
            t.insert(1, Tambal::Info { k: "origin", v: oj.to_string() });
        }
        simpan_owproj(&berkas, &berkas, &t).unwrap();
        o0 = Some(o);
    }
    let p = Project::buka(&berkas).unwrap();
    let nm: Vec<(&str, &str, i64, usize)> = p.lap.pemetaan.fitur.iter().map(|f| (f.k.as_str(), f.nm.as_str(), f.id, f.iv.len())).collect();
    assert_eq!(nm, [("ch", "TR01", 1, 3), ("ch", "TR02", 2, 2), ("ch", "TR03", 3, 1)]);
    // dataset channel tepat satu, sebelum dataset bor yang ditambahkan pada simpan terakhir
    let ds: Vec<(&str, bool, usize)> = p.dataset.iter().map(|d| (d.nm.as_str(), d.pemetaan, d.lubang.len())).collect();
    assert_eq!(ds, [("uji", false, 6), ("Channel sampling (pemetaan)", true, 3), ("uji", false, 1)]);
    let h: J = serde_json::from_str(ACUAN_KANAL).unwrap();
    let tr01 = p.dataset[1].lubang.iter().find(|l| l.id == "TR01").unwrap();
    let hp: Vec<f64> = h["ds"]["holes"][0]["p"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() / 10.0).collect();
    let rp: Vec<f64> = tr01.p.iter().flatten().copied().collect();
    assert_eq!(rp.len(), hp.len());
    assert!(rp.iter().zip(&hp).all(|(a, b)| (a - b).abs() < 1e-9));
    assert_eq!(p.lap.pemetaan.unsur, h["els"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect::<Vec<_>>());
    std::fs::remove_dir_all(&dir).ok();
}

/// Project baru di memori memakai templat HTML: channel yang diimpor sebelum disimpan
/// menambah unsur ke `FM.els` bawaan (Au_ppm, Ag_ppm, …), bukan ke daftar kosong.
#[test]
fn project_baru_membawa_unsur_bawaan() {
    use oreworks::format::Mentah;
    use oreworks::model::Project;
    let p = Project::dari_mentah(Mentah { info: Default::default(), bagian: oreworks::simpan::templat_bagian() }).unwrap();
    assert_eq!(p.lap.pemetaan.unsur, ["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm"]);
    let files: Vec<Berkas> = SET2.iter().zip(["collar", "survey", "assay", "geo"]).map(|((n, t), k)| b(n, t, k)).collect();
    let (d, o) = ds_build(&files, "uji", "upsert", "auto", None, &HashMap::new());
    let fm = FmKonteks { els: p.lap.pemetaan.unsur.clone(), ada: HashSet::new(), o };
    let ch = rapikan(d, &mut kp_bawaan(None, vec![]), &fm).kanal.unwrap();
    assert_eq!(ch.els, ["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm", "Au_g/t", "Cu_pct"]);
}

/// −1 / −2 di kolom Au yang kadar positif terkecilnya 0,01 = kode tanpa assay, bukan batas deteksi 1 g/t;
/// −0,005 (di bawah kadar terkecil) dan −1 di kolom Cu_ppm berisi ≥ 3 tetap dibaca sebagai nilai DL.
#[test]
fn negatif_di_atas_kadar_terkecil_adalah_kode_tanpa_assay() {
    let collar = "Hole_ID,East,North,RL,Depth\nK1,500000,9100000,100,10\n";
    let assay = "Hole_ID,From,To,Au,Cu_ppm\nK1,0,2,0.01,5\nK1,2,4,-1,-1\nK1,4,6,-2,12\nK1,6,8,-0.005,3\nK1,8,10,1.5,8\n";
    let f = [b("collar.csv", collar, "collar"), b("assay.csv", assay, "assay")];
    let (d, _) = ds_build(&f, "uji", "upsert", "auto", None, &HashMap::new());
    // tanpa assay diperlakukan seperti −99: kadar tampilan 0 dan tidak ada nilai unsur pada interval itu
    assert_eq!(au(hole(&d, "K1")), vec![Some(0.01_f64), Some(0.0_f64), Some(0.0_f64), Some(0.005_f64), Some(1.5_f64)]);
    let v: Vec<&J> = d["ael"]["K1"].as_array().unwrap().iter().map(|x| &x["v"]).collect();
    assert_eq!(v, [&serde_json::json!({"Au": 0.01, "Cu_ppm": 5.0}), &serde_json::json!({"Cu_ppm": 1.0}), &serde_json::json!({"Cu_ppm": 12.0}), &serde_json::json!({"Au": 0.005, "Cu_ppm": 3.0}), &serde_json::json!({"Au": 1.5, "Cu_ppm": 8.0})]);
    assert_eq!(d["dlx"], serde_json::json!({"Au": 0.005, "Cu_ppm": 1.0}));
    assert_eq!(d["warn"], serde_json::json!(["1 lubang tanpa survey → dianggap vertikal", "2 nilai negatif di atas kadar terkecil kolomnya dibaca sebagai kode tanpa assay: Au 2"]));
}

/// Pilihan impor "Separuh batas deteksi": nilai di bawah deteksi dibaca ½ DL; `dlx` tetap DL penuh.
#[test]
fn separuh_batas_deteksi() {
    let collar = "Hole_ID,East,North,RL,Depth\nK1,500000,9100000,100,10\n";
    let assay = "Hole_ID,From,To,Au,Cu_ppm\nK1,0,2,0.01,5\nK1,2,4,-1,-1\nK1,4,6,<0.02,12\nK1,6,8,-0.005,3\nK1,8,10,>1.5,8\n";
    let f = [b("collar.csv", collar, "collar"), b("assay.csv", assay, "assay")];
    let (d, _) = oreworks::bor::ds_build_opsi(&f, "uji", "upsert", "auto", None, &HashMap::new(), oreworks::bor::OpsiBor { separuh: true, mc: false });
    assert_eq!(au(hole(&d, "K1")), vec![Some(0.01_f64), Some(0.0_f64), Some(0.01_f64), Some(0.0025_f64), Some(1.5_f64)]);
    assert_eq!(d["ael"]["K1"][1]["v"], serde_json::json!({"Cu_ppm": 0.5}));
    assert_eq!(d["dlx"], serde_json::json!({"Au": 0.02, "Cu_ppm": 1.0}));
    assert!(d["used"].as_array().unwrap().iter().any(|u| u.as_str().unwrap().contains("dibaca sebagai ½ nilai DL: Cu_ppm 1, Au 0.02")), "{}", d["used"]);
    // bawaan tidak berubah
    let (d0, _) = ds_build(&f, "uji", "upsert", "auto", None, &HashMap::new());
    assert_eq!(au(hole(&d0, "K1")), vec![Some(0.01_f64), Some(0.0_f64), Some(0.02_f64), Some(0.005_f64), Some(1.5_f64)]);
}

/// Desurvey minimum curvature: angka acuan dihitung terpisah dengan rumus baku (inklinasi dari vertikal, dogleg,
/// faktor rasio); di bawah survey terakhir lurus mengikuti survey itu. Bawaan `ds_build` tetap tangent.
#[test]
fn desurvey_minimum_curvature() {
    use oreworks::bor::{desurvey_mc, Collar, Survey};
    let c = Collar { x: 0.0, y: 0.0, z: 0.0, d: 90.0, dip: f64::NAN, az: f64::NAN, pu: String::new(), kn: String::new(), cx: None };
    let st = [Survey { d: 80.0, dip: -57.0, az: 50.0 }, Survey { d: 0.0, dip: -60.0, az: 45.0 }, Survey { d: 40.5, dip: -58.5, az: 47.0 }];
    let p = desurvey_mc(&c, &st, 90.0);
    let harap = [
        [0.0, 0.0, 0.0],
        [14.898860380931499, 14.376607770720367, -34.805889101524166],
        [30.687930772097534, 28.330312094241776, -68.21335611822701],
        [34.860107834886975, 31.831184328834702, -76.60006179768125],
    ];
    assert_eq!(p.len(), harap.len());
    for (a, b) in p.iter().zip(&harap) {
        for j in 0..3 {
            assert!((a[j] - b[j]).abs() < 1e-9, "{a:?} vs {b:?}");
        }
    }
    // tanpa survey (lubang lurus) = sama dengan tangent
    let c2 = Collar { dip: -60.0, az: 90.0, ..c.clone() };
    assert_eq!(desurvey_mc(&c2, &[], 10.0), oreworks::bor::desurvey(&c2, &[], 10.0));
    // lewat impor: pilihan mc menggeser lubang miring ber-survey, bawaan tidak berubah
    let f = [b("collar.csv", COLLAR, "collar"), b("survey.csv", SURVEY, "survey"), b("assay.tsv", ASSAY, "assay")];
    let (d0, _) = ds_build(&f, "uji", "upsert", "auto", None, &HashMap::new());
    let (d1, _) = oreworks::bor::ds_build_opsi(&f, "uji", "upsert", "auto", None, &HashMap::new(), oreworks::bor::OpsiBor { separuh: false, mc: true });
    assert_ne!(hole(&d0, "PDH001")["p"], hole(&d1, "PDH001")["p"]);
    assert_eq!(hole(&d0, "GC_001")["p"], hole(&d1, "GC_001")["p"]);
}
