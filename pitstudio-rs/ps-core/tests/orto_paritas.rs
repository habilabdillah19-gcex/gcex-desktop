//! Paritas ortofoto a96 (`orMesh`, `orUV`, `orWorld`, pengecilan ≤ 4096 px) dengan Pit Studio HTML 0.1.45. Kunci `data/orto/orto.json.gz`
//! (perekam `ekspor_orto.js`) memakai titik topografi demo K dari `data/warna/topo.json.gz`.
mod umum;
use ps_core::orto;
use ps_core::topowarna::TopoWarna;
use serde_json::Value;
use std::collections::HashMap;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn a<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| f(&v[i]))
}

#[test]
fn uv_dan_bayangan_sama_dengan_html() {
    let t = umum::json("warna/topo.json");
    let k = umum::json("orto/orto.json");
    let p: Vec<[f64; 3]> = t["xyz"].as_array().unwrap().iter().map(a).collect();
    let tri: Vec<u32> = t["T"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
    let o: [f64; 3] = a(&t["O"]);
    let kol = |i: usize| p.iter().map(|q| q[i]).collect::<Vec<_>>();
    let mut m = ps_core::Mesh::default();
    ps_core::tambah_topo(&mut m, &kol(0), &kol(1), &kol(2), &tri, &o);
    for v in k["v"].as_array().unwrap() {
        let (w, h) = (v["w"].as_u64().unwrap() as usize, v["h"].as_u64().unwrap() as usize);
        let aff: [f64; 6] = a(&v["aff"]);
        let g = |k: &str, d: f64| v["tpc"][k].as_f64().unwrap_or(d);
        let tw = TopoWarna { az: g("az", 315.0), alt: g("alt", 45.0), k: g("k", 0.6), ..Default::default() };
        let hasil = orto::tempel(&m, &o, &aff, w, h, (v["shade"] == true).then_some(&tw));
        let cerah: HashMap<[u32; 3], [f32; 3]> = hasil.chunks_exact(6).map(|q| ([q[0], q[1], q[2]].map(|v| (v + 0.0).to_bits()), [q[3], q[4], q[5]])).collect();
        let mut n = 0;
        for q in v["q"].as_array().unwrap() {
            let i = q[0].as_u64().unwrap() as usize;
            let u = orto::uv(&aff, w, h, p[i][0], p[i][1]);
            assert!((u[0] - f(&q[1])).abs() < 1e-5 && (u[1] - f(&q[2])).abs() < 1e-5, "uv {i}: {u:?} ≠ {q}");
            if let Some(c) = cerah.get(&[0, 1, 2].map(|j| ((p[i][j] - o[j]) as f32 + 0.0).to_bits())) {
                assert!((c[2] as f64 - f(&q[3])).abs() < 1e-5 && (c[0] as f64 - u[0]).abs() < 1e-5 && ((1.0 - c[1]) as f64 - u[1]).abs() < 1e-5, "bayangan {i}: {c:?} ≠ {q}");
                n += 1;
            }
        }
        // HTML membuang segitiga yang satu sudutnya di luar foto; native memotongnya per piksel
        let dalam = hasil.chunks_exact(18).filter(|t| t.chunks_exact(6).all(|q| (0.0..=1.0).contains(&q[3]) && (0.0..=1.0).contains(&q[4]))).count();
        assert_eq!(dalam as u64, v["t"].as_u64().unwrap());
        assert!(n > 20 && hasil.len() / 18 >= dalam, "{n}");
    }
    let q = &k["aff"][0];
    let u0 = (q["W"].as_u64().unwrap() as usize, q["H"].as_u64().unwrap() as usize);
    let u = orto::ukuran(u0.0, u0.1);
    assert_eq!(u, (q["w"].as_u64().unwrap() as usize, q["h"].as_u64().unwrap() as usize));
    let b = orto::skala(orto::world(q["world"].as_str().unwrap()).unwrap(), u0, u);
    assert!(b.iter().zip(a::<6>(&q["aff"])).all(|(x, y)| (x - y).abs() < 1e-9), "{b:?}");
}

#[test]
fn georeferensi_dan_base64() {
    assert!(orto::world("1 0 0 -1 5").is_err() && orto::world("1 0 0 x 5 6").is_err());
    assert_eq!(orto::world("1;0\n0,-1 5 6 7"), Ok([1.0, 0.0, 0.0, -1.0, 5.0, 6.0]));
    // tiepoint di sudut kiri-atas → pusat piksel digeser setengah piksel; tiepoint di piksel (2, 3) menunjuk tempat yang sama
    let s = [0.5, 0.25, 0.0];
    assert_eq!(orto::geotiff(Some(&s), Some(&[0.0, 0.0, 0.0, 1000.0, 2000.0, 0.0]), None), Some([0.5, 0.0, 0.0, -0.25, 1000.25, 1999.875]));
    assert_eq!(orto::geotiff(Some(&s), Some(&[2.0, 3.0, 0.0, 1001.0, 1999.25, 0.0]), None), Some([0.5, 0.0, 0.0, -0.25, 1000.25, 1999.875]));
    let m = [0.5, 0.0, 0.0, 1000.0, 0.0, -0.25, 0.0, 2000.0];
    assert_eq!(orto::geotiff(None, None, Some(&m)), Some([0.5, 0.0, 0.0, -0.25, 1000.25, 1999.875]));
    assert_eq!(orto::geotiff(None, None, None), None);
    assert_eq!(orto::geokey(&[1, 1, 0, 2, 1024, 0, 1, 1, 3072, 0, 1, 32751]), (Some(32751), false));
    assert_eq!(orto::geokey(&[1, 1, 0, 1, 2048, 0, 1, 4326]), (None, true));
    for n in 0..7 {
        let b: Vec<u8> = (0..n).map(|i| 250 - i * 37).collect();
        assert_eq!(orto::dari_data_url(&format!("data:image/jpeg;base64,{}", orto::ke_base64(&b))), Some(b));
    }
    assert_eq!(orto::ke_base64(b"Pit"), "UGl0");
    assert_eq!(orto::ke_base64(b"Pi"), "UGk=");
}
