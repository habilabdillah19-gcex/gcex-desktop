//! Paritas warna topografi a59 (`tpcPaint` Pit Studio HTML 0.1.45): lima gabungan skema / matahari / kekuatan pada topografi demo K.
//! Kunci `data/warna/topo.json.gz` (perekam `ekspor_warna.js`). Toleransi 1e-5: kunci dibulatkan 6 angka, posisi dan normal HTML Float32.
mod umum;
use ps_core::topowarna::{Skema, TopoWarna, warnai};

#[test]
fn warna_topografi_sama_dengan_html() {
    let k = umum::json("warna/topo.json");
    let f = |v: &serde_json::Value| v.as_f64().unwrap();
    let p: Vec<[f64; 3]> = k["xyz"].as_array().unwrap().iter().map(|q| [f(&q[0]), f(&q[1]), f(&q[2])]).collect();
    let t: Vec<u32> = k["T"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
    let o = [f(&k["O"][0]), f(&k["O"][1]), f(&k["O"][2])];
    let kol = |i: usize| p.iter().map(|q| q[i]).collect::<Vec<_>>();
    let mut m = ps_core::Mesh::default();
    ps_core::tambah_topo(&mut m, &kol(0), &kol(1), &kol(2), &t, &o);
    // titik keluaran → indeks titik asal lewat posisi lokal
    let idx: std::collections::HashMap<[u32; 3], usize> = p.iter().enumerate().map(|(i, q)| ([0, 1, 2].map(|j| ((q[j] - o[j]) as f32 + 0.0).to_bits()), i)).collect();
    let hx = |v: &serde_json::Value| u32::from_str_radix(v.as_str().unwrap().trim_start_matches('#'), 16).unwrap();
    for v in k["v"].as_array().unwrap() {
        let q = &v["o"];
        let w = TopoWarna { sk: Skema::dari_kode(q["sk"].as_str().unwrap()), satu: hx(&q["one"]), hs: q["hs"] == true, az: f(&q["az"]), alt: f(&q["alt"]), k: f(&q["k"]), ..Default::default() };
        let mut m2 = m.clone();
        warnai(&mut m2, &w);
        let (mut n, mut maks) = (0, 0f64);
        for (a, c) in m2.pos.iter().zip(&m2.col) {
            let i = idx[&a.map(|x| (x + 0.0).to_bits())];
            for j in 0..3 {
                maks = maks.max((c[j] as f64 - f(&v["c"][i * 3 + j])).abs());
            }
            n += 1;
        }
        println!("{q}: {n} titik, beda maks {maks:.6}");
        assert!(n > 1000 && maks < 1e-5, "{q}: beda maks {maks}");
    }
}
