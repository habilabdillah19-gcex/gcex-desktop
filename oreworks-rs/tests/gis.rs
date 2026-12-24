//! Arsip GIS (ZIP / DBF / SHP / MapInfo) = HTML (`tests/gis_acuan.json` dari app-ow/index.html; data MapInfo fiktif).
use base64::Engine;
use oreworks::gis::*;
use serde_json::{json, Map, Value as J};

fn acuan() -> J {
    serde_json::from_str(&std::fs::read_to_string("tests/gis_acuan.json").unwrap()).unwrap()
}
fn b64(s: &J) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD.decode(s.as_str().unwrap()).unwrap()
}
fn sama(a: &J, b: &J, t: &str) {
    match (a, b) {
        (J::Number(x), J::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!((x - y).abs() <= 1e-9 * x.abs().max(1.0), "{t}: {x} != {y}")
        }
        (J::Array(x), J::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{t}: panjang");
            x.iter().zip(y).enumerate().for_each(|(i, (p, q))| sama(p, q, &format!("{t}[{i}]")))
        }
        (J::Object(x), J::Object(y)) => {
            assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{t}: kunci");
            x.iter().for_each(|(k, v)| sama(v, &y[k], &format!("{t}.{k}")))
        }
        _ => assert_eq!(a, b, "{t}"),
    }
}
const TGL: (i32, u32, u32) = (2026, 12, 16);

fn tabel_json(t: &TabelBaru) -> J {
    let baris: Vec<J> = t.baris.iter().map(|r| J::Object(t.kolom.iter().zip(r).map(|(k, v)| (k.nm.clone(), v.clone())).collect::<Map<_, _>>())).collect();
    let cat: Map<String, J> = t.cat.iter().map(|(k, v)| (k.to_string(), J::from(*v))).collect();
    json!({
        "kolom": t.kolom.iter().map(Kol::json).collect::<Vec<_>>(), "baris": baris, "hapus": t.hapus,
        "geom": t.geom.iter().map(|g| g.as_ref().map(Geo::json).unwrap_or(J::Null)).collect::<Vec<_>>(),
        "proj": t.proj, "cat": cat, "sumber": t.sumber, "bbox": bbox(&t.geom).map(|b| json!(b)).unwrap_or(J::Null),
        "tebak": t.tebak, "tanpaDat": t.tanpa_dat,
    })
}

#[test]
fn mapinfo_seperti_html() {
    let r = acuan();
    let baca = |e: &str| std::fs::read(format!("tests/gis/campur_fiktif.{e}")).unwrap();
    let (dat, map, id) = (baca("dat"), baca("map"), baca("id"));
    let tab = dek_1252(&baca("tab"));
    let t = baca_tabel("campur_fiktif", &BerkasTab { tab: Some(tab), dat: Some(&dat), map: Some(&map), id: Some(&id) }).unwrap();
    sama(&tabel_json(&t), &r["mitab"], "mitab");
    let t = baca_tabel("campur_fiktif", &BerkasTab { tab: None, dat: Some(&dat), map: Some(&map), id: Some(&id) }).unwrap();
    sama(&tabel_json(&t), &r["mitab_tebak"], "tebak");
    let w = baca_wor(r["wor_teks"].as_str().unwrap());
    sama(&J::Array(w.iter().map(Wor::json).collect()), &r["wor"], "wor");
}

#[test]
fn shp_dbf_zip_seperti_html() {
    let r = acuan();
    let rec = |v: &J| -> Vec<Vec<Vec<Vec<f64>>>> { serde_json::from_value(v.clone()).unwrap() };
    for t in ["pt", "ln", "pg"] {
        let (shp, shx) = shp_tulis(t, &rec(&r["recs"][t]));
        assert_eq!(shp, b64(&r["shp"][t]["shp"]), "shp {t}");
        assert_eq!(shx, b64(&r["shp"][t]["shx"]), "shx {t}");
        let g = J::Array(shp_baca(&shp).iter().map(|g| g.as_ref().map(Geo::json).unwrap_or(J::Null)).collect());
        sama(&g, &r["shp"][t]["baca"], &format!("baca {t}"));
    }
    assert_eq!(shp_tulis("ln", &[]).0, b64(&r["shp_kosong"]["shp"]));
    let cols: Vec<KolDbf> = r["dbf_cols"].as_array().unwrap().iter().map(|c| KolDbf { nm: c["nm"].as_str().unwrap().into(), t: c["t"].as_str().unwrap().chars().next().unwrap(), d: c["d"].as_u64().unwrap_or(0) as u32 }).collect();
    let rows: Vec<Vec<J>> = serde_json::from_value(r["dbf_rows"].clone()).unwrap();
    let d = dbf_tulis(&cols, &rows, TGL);
    assert_eq!(d, b64(&r["dbf"]), "dbf");
    for (cp, k) in [("", "dbf_baca"), ("1252", "dbf_baca1252")] {
        let a = dbf_baca(&d, cp);
        let baris: Vec<J> = a.baris.iter().map(|r| J::Object(a.kolom.iter().zip(r).map(|(k, v)| (k.nm.clone(), v.clone())).collect::<Map<_, _>>())).collect();
        sama(&json!({"kolom": a.kolom.iter().map(Kol::json).collect::<Vec<_>>(), "baris": baris, "hapus": a.hapus}), &r[k], k);
    }
    let z = zip_tulis(&[("a.txt".into(), b"halo".to_vec()), ("b/\u{fc}.bin".into(), vec![0, 1, 2, 255])]);
    assert_eq!(z, b64(&r["zip"]), "zip");
    let isi = zip_baca(&z).unwrap();
    assert_eq!(isi[1], ("b/\u{fc}.bin".to_string(), vec![0, 1, 2, 255]));
}

#[test]
fn ekspor_shp_seperti_html() {
    let r = acuan();
    let topo = |e: f64, _n: f64| if e < 500105.0 { 90.0 + 0.5 * (e - 500100.0) } else { f64::NAN };
    let (nm, z, _) = gis_shp(&r["gis_save"], r["gis_z0"].as_f64().unwrap(), &topo, TGL).unwrap();
    assert_eq!(nm, r["gis_zip_nm"].as_str().unwrap());
    let a = zip_baca(&z).unwrap();
    let b = zip_baca(&b64(&r["gis_zip"])).unwrap();
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x, y, "berkas {}", y.0);
    }
    assert_eq!(z, b64(&r["gis_zip"]));
    let (nm, z, _) = fm_shp(&r["fm"], TGL).unwrap();
    assert_eq!(nm, r["fm_zip_nm"].as_str().unwrap());
    let a = zip_baca(&z).unwrap();
    let b = zip_baca(&b64(&r["fm_zip"])).unwrap();
    assert_eq!(a.iter().map(|x| &x.0).collect::<Vec<_>>(), b.iter().map(|x| &x.0).collect::<Vec<_>>());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x, y, "berkas {}", y.0);
    }
}

#[test]
fn impor_shp_dari_zip() {
    // paket hasil ekspor dibuka lagi: atribut, geometri (Z) dan .cpg UTF-8
    let r = acuan();
    let s = kelompok_shp(vec![("x.zip".into(), b64(&r["fm_zip"]))]);
    assert_eq!(s.iter().map(|x| x.nm.as_str()).collect::<Vec<_>>(), ["Pemetaan_titik", "Pemetaan_garis", "Pemetaan_poligon"]);
    let (t, msg) = tabel_shp(&s[0]).unwrap();
    assert_eq!(t.geom.len(), 3);
    assert_eq!(t.geom[0].as_ref().unwrap().c[0][0], vec![500101.0, 9100051.0, 99.0]);
    assert!(msg.starts_with("Pemetaan_titik: 3 baris, 3 objek"), "{msg}");
    // kunci `au_ppm` (null) sudah ada → `v.Au_ppm` tidak ikut (seperti HTML); `Ag` ikut sebagai teks
    let ag = t.kolom.iter().position(|k| k.nm == "AG").unwrap();
    assert_eq!(t.baris[0][ag], json!("<0.1"));
    assert_eq!(t.kolom[ag].tp, "char");
}

#[test]
fn jadikan_pemetaan_seperti_html() {
    let r = acuan();
    let t = &r["gis_save"];
    let z0 = r["gis_z0"].as_f64().unwrap();
    let topo = |e: f64, _n: f64| if e < 500105.0 { 90.0 + 0.5 * (e - 500100.0) } else { f64::NAN };
    let tn = t["nm"].as_str().unwrap().to_string();
    let kasus: [(&str, &str, Vec<((&str, String), String)>, &str, &str); 2] = [
        ("", "", vec![(("pt", tn.clone()), "grab".into()), (("line", tn.clone()), "ch".into()), (("poly", tn.clone()), "pol".into())], "jd", "jd_n"),
        ("ID", "ID", vec![(("pt", "P1".into()), "obs".into()), (("pt", "P2".into()), "grab".into()), (("line", "L1".into()), "kon".into()), (("poly", "G1".into()), "kon".into())], "jd2", "jd2_n"),
    ];
    for (ck, lk, peta, k, kn) in kasus {
        let mut fm = json!({"F": [], "id": 1, "els": ["Au_ppm", "N"]});
        let n = jadikan(t, z0, ck, lk, &peta, &mut fm, &topo);
        assert_eq!(n as u64, r[kn].as_u64().unwrap(), "{k}");
        sama(&fm["F"], &r[k], k);
    }
    // kelas dialog: satu kelas per jenis geometri
    let kl = kelas_jadikan(t, "");
    assert_eq!(kl.iter().map(|c| (c.0, c.2)).collect::<Vec<_>>(), [("line", 1), ("poly", 1), ("pt", 3)]);
    assert_eq!(tebak("Vein_kuarsa", "line", &[]), "vein");
    assert_eq!(tebak("x", "pt", &["Au_ppm".into()]), "grab");
}
