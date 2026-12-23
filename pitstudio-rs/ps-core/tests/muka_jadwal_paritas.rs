//! Paritas face position & permukaan jadwal blok (`muka_jadwal`) terhadap Pit Studio HTML 0.1.45
//! (`data/jadwal/ekspor_face.js` → `face45.json.gz`): garis bit-sama, permukaan sama, teks .str dan .dxf sama per byte.
mod umum;
use ps_core::jalur::Kisi;
use ps_core::muka_jadwal::Galian;
use serde_json::Value;

fn fnv(t: &str) -> String {
    let h = t.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("{h:016x}")
}
fn sama(nm: &str, t: &str, j: &Value) {
    let awal = j["awal"].as_str().unwrap();
    for (i, (a, b)) in t.lines().zip(awal.lines()).enumerate().take(awal.lines().count() - 1) {
        assert_eq!(a, b, "{nm} baris {i}");
    }
    assert_eq!((t.len() as u64, fnv(t).as_str()), (j["n"].as_u64().unwrap(), j["fnv"].as_str().unwrap()), "{nm}");
}

#[test]
fn face_position_sama() {
    let d = umum::json("jadwal/face45.json");
    let f = |v: &Value| v.as_f64().unwrap();
    let opsi = |v: &Value| -> Vec<Option<f64>> { serde_json::from_value(v.clone()).unwrap() };
    let g = &d["grid"];
    let z0: Vec<f32> = opsi(&d["z0"]).iter().map(|z| z.map_or(f32::NAN, |z| z as f32)).collect();
    let kisi = Kisi {
        bx: f(&g["bx"]), by: f(&g["by"]), u: [f(&g["ux"]), f(&g["uy"])], v: [f(&g["vx"]), f(&g["vy"])], s0: f(&g["s0"]), t0: f(&g["t0"]), h: f(&g["h"]),
        nx: d["nx"].as_u64().unwrap() as usize, ny: d["ny"].as_u64().unwrap() as usize, cx: vec![], cy: vec![], z0,
    };
    let (fl, sel) = (opsi(&d["fl"]), |k: &str| -> Vec<Option<i32>> { serde_json::from_value(d[k].clone()).unwrap() });
    let q = Galian::new(
        &kisi,
        f(&d["bh"]),
        (d["ns"].as_i64().unwrap(), d["nk"].as_i64().unwrap()),
        &fl,
        &sel("strip"),
        &sel("blokx"),
        serde_json::from_value(d["blok"].clone()).unwrap(),
        serde_json::from_value(d["done"].clone()).unwrap(),
    );
    for u in d["uji"].as_array().unwrap() {
        let p = u["p"].as_u64().unwrap() as usize;
        let j: Vec<Vec<[f64; 3]>> = serde_json::from_value(u["garis"].clone()).unwrap();
        assert!(!j.is_empty());
        assert_eq!(q.garis(p), j, "garis periode {p}");
        let s = q.permukaan(Some(p));
        let z: Vec<Option<f64>> = s.z.iter().map(|z| z.is_finite().then_some(*z as f64)).collect();
        assert_eq!(z, opsi(&u["z"]), "permukaan periode {p}");
        let b: Vec<Option<usize>> = serde_json::from_value(u["blok"].clone()).unwrap();
        assert_eq!(s.blok, b, "blok periode {p}");
        assert!(b.iter().any(|b| b.is_some()));
    }
    let lab: Vec<(usize, String)> = d["lab"].as_array().unwrap().iter().zip(d["n"].as_array().unwrap()).enumerate().filter(|q| q.1.1.as_u64() != Some(0)).map(|(i, q)| (i, q.0.as_str().unwrap().into())).collect();
    let t = q.str(d["nama"].as_str().unwrap(), "x", &lab);
    sama(".str", t.split_once("\r\n").unwrap().1, &d["str"]);
    sama(".dxf", &q.dxf(2), &d["dxf"]);
}
