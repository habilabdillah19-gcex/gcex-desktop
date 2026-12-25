//! Paritas Layout & Plot PDF dan ringkasan harian: isi PDF sama bita demi bita dengan HTML (`alat/rekam_lembar.py`).
mod umum;
use bm_core::ekspor::Bahan as BahanEkspor;
use bm_core::lembar::{self, Bahan, Op, Tata};
use bm_core::orto::Orto;
use bm_core::pilih::{Atur, IndeksZ};
use bm_core::poligon::P2;
use bm_core::setelan::Setelan;
use bm_core::{bmcsv, strdb};
use serde_json::{Value, json};
use umum::b64;

const ZONA: &str = "VeinA_Simulasi";

fn hash(b: &[u8]) -> String {
    b.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3)).to_string()
}
/// Garis disimpan relatif ke titik nol project lalu dikembalikan, seperti di aplikasi.
fn garis(v: &Value, off: P2) -> Vec<Vec<P2>> {
    let f = |v: &Value, k: usize| v[k].as_f64().unwrap() - off[k] + off[k];
    v.as_array().into_iter().flatten().map(|l| l.as_array().unwrap().iter().map(|p| [f(p, 0), f(p, 1)]).collect()).collect()
}

#[test]
fn pdf_dan_ringkasan_harian_sama_html() {
    let k = umum::json("flitch/komposit_k.json");
    let off = [k["off"][0].as_f64().unwrap(), k["off"][1].as_f64().unwrap()];
    let t = bmcsv::Tabel::baca(k["model"]["kasar"]["csv"].as_str().unwrap().as_bytes(), "kasar.csv").unwrap();
    let mut m = bmcsv::bangun(&t, &bmcsv::Atur::bawaan(&t)).unwrap();
    m.nama = "kasar".into();
    let z = IndeksZ::baru(&m);
    let d = umum::json("lembar/lembar_k.json");
    let jam = d["jam"].as_i64().unwrap();
    let mut n = 0;
    for q in d["q"].as_array().unwrap() {
        let (ket, h) = (q["n"].as_str().unwrap(), &q["k"]);
        let mut v = Atur::bawaan(&m).ke_json();
        v.as_object_mut().unwrap().extend(q["u"].as_object().unwrap().clone());
        let mut lay = json!({"date": "261224"});
        lay.as_object_mut().unwrap().extend(q["l"].as_object().unwrap().clone());
        let tata = Tata::dari(Some(&lay));
        // simpan → buka tidak mengubah apa pun
        let mut o = serde_json::Map::new();
        tata.catat(&mut o);
        assert_eq!(Tata::dari(Some(&Value::Object(o))), tata, "{ket}");
        v["lay"] = lay;
        let mut u = Atur::dari_json(&v, &m);
        u.siapkan(&m);
        let s = Setelan::dari(&u, &m);
        let l = strdb::dari_json(Some(&h["awal"]));
        let (topo, pit) = (garis(&q["topo"], off), garis(&q["pit"], off));
        let bor: Vec<(String, P2)> = q["bor"].as_array().into_iter().flatten().map(|b| (b[0].as_str().unwrap().into(), [b[1].as_f64().unwrap(), b[2].as_f64().unwrap()])).collect();
        let orto = q.get("orto").map(|o| {
            let f = |k: &str| o[k].as_f64().unwrap();
            let (w, h) = (f("w") as usize, f("h") as usize);
            Orto { nama: "uji".into(), w, h, e0: f("e0"), n0: f("n0"), dx: f("dx"), dy: f("dy"), px: (0..w * h * 3).map(|i| (i * 37 + (i >> 3) * 11) as u8).collect(), info: String::new() }
        });
        let b = s.bangku([0.0, 1.0]);
        let e = BahanEkspor { m: &m, u: &u, s: &s, zix: z.as_ref(), l: &l, off, zona: ZONA };
        let r = lembar::susun(&Bahan { e, t: &tata, b, topo: &topo, pit: &pit, bor: &bor, orto: orto.as_ref(), sumber: "BM kasar | topografi topo uji.str | pit pit (v2).dxf".into(), jam });
        let skala: Vec<f64> = r.iter().map(|l| l.skala).collect();
        assert_eq!(skala, h["skala"].as_array().map_or(vec![], |a| a.iter().map(|v| v.as_f64().unwrap()).collect()), "{ket}: skala");
        if let Some(p) = h.get("pdf") {
            let (a, b) = (lembar::pdf(&r, ZONA), b64(p));
            for (i, (x, y)) in a.split(|c| *c == b'\n').zip(b.split(|c| *c == b'\n')).enumerate().filter(|(_, (x, _))| !x.starts_with(b"<< /Length")) {
                assert_eq!(String::from_utf8_lossy(x), String::from_utf8_lossy(y), "{ket}: baris {i}");
            }
            assert!(a == b, "{ket}: panjang {} / {}", a.len(), b.len());
            n += 1;
        }
        let g: Vec<Value> = r.iter().flat_map(|l| &l.isi).filter_map(|u| if let Op::Gambar { g, .. } = &u.op { Some(json!([g.w, g.h, hash(&g.rgb)])) } else { None }).collect();
        assert_eq!(json!(g), h["raster"], "{ket}: ortofoto");
        assert_eq!(!g.is_empty(), orto.is_some());
        match (lembar::harian(&e, b), h.get("hari")) {
            (Some(a), Some(k)) => {
                let c = a.csv(jam);
                assert_eq!((c.0.as_str(), String::from_utf8(c.1).unwrap()), (k[0].as_str().unwrap(), String::from_utf8(b64(&k[1])).unwrap()), "{ket}: harian");
            }
            (a, k) => assert!(a.is_none() && k.is_none(), "{ket}"),
        }
    }
    assert_eq!(n, 9);
}

/// Urutan `Object.keys` di JavaScript: bilangan bulat menaik dahulu, sisanya menurut kemunculan.
#[test]
fn urutan_kunci_seperti_javascript() {
    let mut m: indexmap::IndexMap<String, ()> = ["LG", "10", "01", "2", "HG", "4294967295"].map(|k| (k.to_string(), ())).into_iter().collect();
    lembar::urut_kunci(&mut m);
    assert_eq!(m.keys().map(String::as_str).collect::<Vec<_>>(), ["2", "10", "LG", "01", "HG", "4294967295"]);
}
