//! Paritas berkas proyek .owproj Rust vs HTML (kunci: tools/ekspor_proyek.py): baca berkas HTML, tulis ulang dari Rust,
//! baca lagi, dan bandingkan isi logis (bagian JSON, tabel biner, tabel bor). Berkas tulisan Rust juga disimpan
//! ke $PSO_KELUAR (bila diset) agar dapat dibaca balik oleh HTML (tools/uji_proyek_balik.py).
use base64::Engine;
use pso_core::owproj::*;
use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;

fn kunci() -> Vec<Value> {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/proyek_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}

/// Bentuk kanonik: angka -> f64, rujukan biner -> isi sebenarnya.
fn kanon(p: &Proyek, v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(|x| kanon(p, x)).collect()),
        Value::Object(o) => {
            if let Some(id) = o.get("__biner").and_then(|x| x.as_i64()) {
                let b = &p.biner[&id];
                return json!({ "tipe": b.tipe, "n": b.n, "data": b.data.iter().map(|x| *x as u32).sum::<u32>(), "len": b.data.len(), "h": b.data.iter().enumerate().fold(0u64, |h, (i, x)| h.wrapping_mul(1099511628211).wrapping_add(*x as u64 + i as u64)) });
            }
            let mut m = serde_json::Map::new();
            for (k, x) in o { m.insert(k.clone(), kanon(p, x)); }
            Value::Object(m)
        }
        _ => v.clone(),
    }
}
fn isi(p: &Proyek) -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in &p.bagian { m.insert(k.clone(), kanon(p, v)); }
    Value::Object(m)
}
fn tabel_bor(path: &std::path::Path) -> Vec<(String, Vec<String>)> {
    let db = rusqlite::Connection::open(path).unwrap();
    let mut nm: Vec<String> = db.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name LIKE 'bor_%' ORDER BY name").unwrap().query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect();
    nm.sort();
    nm.into_iter().map(|n| {
        let mut st = db.prepare(&format!("SELECT * FROM \"{n}\"")).unwrap();
        let nk = st.column_count();
        let kol = st.column_names().into_iter().collect::<Vec<_>>().join("|");
        let mut baris = vec![kol];
        let tipe: Vec<String> = db.prepare(&format!("PRAGMA table_info(\"{n}\")")).unwrap().query_map([], |r| r.get::<_, String>(2)).unwrap().map(|x| x.unwrap()).collect();
        baris.push(tipe.join("|"));
        let rs = st.query_map([], |r| Ok((0..nk).map(|i| format!("{:?}", r.get_ref(i).unwrap())).collect::<Vec<_>>().join("|"))).unwrap();
        for r in rs { baris.push(r.unwrap()); }
        (n, baris)
    }).collect()
}

#[test]
fn proyek_identik() {
    let tmp = std::env::temp_dir().join(format!("pso_proyek_{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let keluar = std::env::var("PSO_KELUAR").ok().map(PathBuf::from);
    for k in kunci() {
        let nama = k["nama"].as_str().unwrap();
        let u = base64::engine::general_purpose::STANDARD.decode(k["b64"].as_str().unwrap()).unwrap();
        let a = tmp.join(format!("{nama}_html.owproj"));
        std::fs::write(&a, &u).unwrap();
        let p = baca_berkas(&a).unwrap_or_else(|e| panic!("{nama}: {e}"));
        assert_eq!(p.info["aplikasi"], APLIKASI);
        assert_eq!(p.info["format_versi"], "1");

        // tulis ulang: bagian generik disalin, model & hasil lewat konversi bertipe
        let mut w = Penulis::default();
        // biner dipindah ulang dengan id yang sama (berkas masukan harus terjaga)
        let mut ids: Vec<_> = p.biner.keys().cloned().collect();
        ids.sort();
        let mut peta = std::collections::HashMap::new();
        for id in &ids {
            let b = &p.biner[id];
            w.biner.push((w.biner.len() as i64 + 1, b.tipe.clone(), b.n, b.data.clone()));
            peta.insert(*id, w.biner.len() as i64);
        }
        fn petakan(v: &Value, peta: &std::collections::HashMap<i64, i64>) -> Value {
            match v {
                Value::Array(a) => Value::Array(a.iter().map(|x| petakan(x, peta)).collect()),
                Value::Object(o) => {
                    if let Some(id) = o.get("__biner").and_then(|x| x.as_i64()) { return json!({ "__biner": peta[&id] }); }
                    Value::Object(o.iter().map(|(k, x)| (k.clone(), petakan(x, peta))).collect())
                }
                _ => v.clone(),
            }
        }
        for (kb, v) in &p.bagian {
            if kb == "model" || kb == "hasil" { continue; }
            w.set_bagian(kb, petakan(v, &peta));
        }
        // model & hasil: baca bertipe lalu tulis lagi
        let mut w2 = Penulis::default();
        if let Some(mv) = p.bagian("model") {
            let m = model_dari_json(&p, mv).unwrap_or_else(|e| panic!("{nama}: {e}"));
            let j = model_ke_json(&mut w2, &m);
            // bandingkan dengan HTML: gunakan Proyek sementara yang memuat biner w2
            let mut q = Proyek::default();
            for (id, y, n, d) in &w2.biner { q.biner.insert(*id, Biner { tipe: y.clone(), n: *n, data: d.clone() }); }
            assert_eq!(kanon(&q, &j), kanon(&p, mv), "{nama}: model bolak-balik");
        }
        if let Some(hv) = p.bagian("hasil") {
            let (h, pil) = hasil_dari_json(&p, hv).unwrap_or_else(|e| panic!("{nama}: {e}"));
            let mut w3 = Penulis::default();
            let j = hasil_ke_json(&mut w3, &h, pil, &hv["param"]);
            let mut q = Proyek::default();
            for (id, y, n, d) in &w3.biner { q.biner.insert(*id, Biner { tipe: y.clone(), n: *n, data: d.clone() }); }
            let (e, mut b) = (kanon(&q, &j), kanon(&p, hv));
            // `detik` (waktu hitung) dan `npv` (jadwal/NPV, tahap 2) bukan bagian keluaran mesin: dilewati di sini.
            for kk in ["detik", "npv"] { b.as_object_mut().unwrap().remove(kk); }
            for (kk, v) in b.as_object().unwrap() { assert_eq!(e.get(kk), Some(v), "{nama}: hasil.{kk} bolak-balik"); }
            assert_eq!(e.as_object().unwrap().len(), b.as_object().unwrap().len(), "{nama}: kunci hasil");
        }
        // jalur tulis penuh dengan model/hasil asli (bagian disalin apa adanya) + tabel bor dari berkas masukan
        let b = p.bagian("berkas").unwrap();
        for (kk, e) in b.as_object().unwrap() {
            let (set, jenis) = match kk.as_str() { "collarGC" => ("gc", "collar"), "surveyGC" => ("gc", "survey"), "assayGC" => ("gc", "assay"), "collarEXP" => ("exp", "collar"), "surveyEXP" => ("exp", "survey"), "assayEXP" => ("exp", "assay"), _ => continue };
            let f = &e["files"][0];
            let id = f["id"].as_i64().unwrap();
            w.tabel_bor(set, jenis, &String::from_utf8(p.biner[&id].data.clone()).unwrap());
        }
        for (kb, v) in &p.bagian {
            if kb == "model" || kb == "hasil" { w.set_bagian(kb, petakan(v, &peta)); }
        }
        let c = tmp.join(format!("{nama}_rust.owproj"));
        w.tulis_berkas(&c, "2026-12-20T00:00:00.000Z").unwrap();
        let p2 = baca_berkas(&c).unwrap();
        assert_eq!(isi(&p2), isi(&p), "{nama}: isi bagian");
        assert_eq!(tabel_bor(&c), tabel_bor(&a), "{nama}: tabel bor");
        if let Some(d) = &keluar { std::fs::create_dir_all(d).unwrap(); std::fs::copy(&c, d.join(format!("{nama}.owproj"))).unwrap(); }
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn proyek_galat() {
    let tmp = std::env::temp_dir().join(format!("pso_galat_{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let f = tmp.join("x.owproj");
    std::fs::write(&f, b"bukan sqlite sama sekali, hanya teks biasa yang cukup panjang untuk dibaca.......").unwrap();
    assert!(baca_berkas(&f).is_err());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn skema_dan_tampil() {
    use pso_core::skema::*;
    let sk = muat();
    assert_eq!(sk.len(), 13); // 0.1.7: Permukaan → Topografi + Pit eksisting, + Block model (CSV / .mdl)
    let n = nilai_bawaan(&sk);
    assert_eq!(n["sumber"], "sintetis");
    let butir = |id: &str| sk.iter().flat_map(|g| g.item.iter()).find(|b| b.id == id).unwrap();
    assert!(butir("nx").terlihat(&n));
    assert!(!butir("csvBM").terlihat(&n));
    let mut p = n.clone();
    p.insert("sumber".into(), "csv".into());
    assert!(butir("csvBM").terlihat(&p) && !butir("nx").terlihat(&p) && !butir("lengkapiBuffer").terlihat(&p));
    p.insert("lengkapi".into(), "ya".into());
    assert!(butir("lengkapiBuffer").terlihat(&p));
    p.insert("sumber".into(), "proyek".into());
    p.insert("modeGrid".into(), "manual".into());
    assert!(butir("nx").terlihat(&p) && !butir("bufferGrid").terlihat(&p));
    assert!(eval_tampil("p.modeTopo==='datar'||p.modeTopo==='sintetis'", &n));
    // semua nilai bawaan membentuk Param yang sah
    let _: pso_core::param::Param = serde_json::from_value(Value::Object(n)).unwrap();
}

#[test]
fn tampil_identik_html() {
    use pso_core::skema::*;
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/tampil_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    let k: Vec<Value> = serde_json::from_str(&s).unwrap();
    let sk = muat();
    for (n, e) in k.iter().enumerate() {
        let mut p = nilai_bawaan(&sk);
        for (kk, v) in e["p"].as_object().unwrap() { p.insert(kk.clone(), v.clone()); }
        let vis: Vec<String> = sk.iter().flat_map(|g| g.item.iter()).filter(|b| b.terlihat(&p)).map(|b| b.id.clone()).collect();
        let ex: Vec<String> = e["vis"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        assert_eq!(vis, ex, "keadaan {n}: {:?}", e["p"]);
    }
}
