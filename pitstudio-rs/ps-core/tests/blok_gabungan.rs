//! Regresi 0.9.9: blok gabungan ratusan meter dibuang bila pusatnya di luar jendela, ukuran sub-blok minimum diambil dari blok terkecil
//! yang kebetulan termuat, dan satu blok dipecah paling banyak 65.536 bagian. Model sintetis yang sama dengan uji regresi HTML 45.
use ps_core::laporan_bm::{self, OpsiLaporan, Permukaan, Raster};
use ps_core::{Proyek, cadangan, mdl};

const E: f64 = 500000.0;
const N: f64 = 9100000.0;

/// blok 384 × 384 × 192 m (level 2) bertemu di (E − 20, N − 20); minimum 1,5 × 1,5 × 0,75 m (level 10) dari header atau dari satu blok di sudut terjauh
fn model(kepala: bool) -> Vec<u8> {
    let mut b = b"### Block Model ###\nVersion 4.0\n\0gabungan.mdl\0\0".to_vec();
    let i = |b: &mut Vec<u8>, v: i32| b.extend(v.to_be_bytes());
    let f = |b: &mut Vec<u8>, v: f64| b.extend(v.to_be_bytes());
    for v in if kepala { [1, 9, 10] } else { [0; 3] } {
        i(&mut b, v);
    }
    for v in [E - 788.0, N - 788.0, 212.0, 1536.0, 1536.0, 768.0, 1536.0, 1536.0, 768.0] {
        f(&mut b, v);
    }
    i(&mut b, 0);
    i(&mut b, 2);
    for (n, d) in [("au", 0.0), ("sg", 2.6)] {
        b.extend(n.as_bytes());
        b.push(0);
        [0, 2, 2].map(|v| i(&mut b, v));
        f(&mut b, d);
        b.push(0);
    }
    i(&mut b, 0);
    let mut rec = |hi: u32, lo: u32| {
        b.extend(hi.to_be_bytes());
        b.extend(lo.to_be_bytes());
        f(&mut b, 1.5);
        f(&mut b, 2.5);
    };
    for q in 0..if kepala { 64 } else { 63 } {
        let (x, y, z) = (q >> 4, q >> 2 & 3, q & 3);
        let d = |s: u32| (x >> s & 1) << 2 | (y >> s & 1) << 1 | (z >> s & 1);
        rec((d(1) | d(0) << 3) << 5 | 2, 0);
    }
    if !kepala {
        rec(0x3ffff << 14 | 0x1ff << 5 | 10, 7);
    }
    b.extend([0xff; 8]);
    b.extend([0; 16]);
    b
}

#[test]
fn blok_gabungan_dihitung_penuh() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/demo_k.json");
    let mut a = cadangan::siapkan(&Proyek::dari_json(&std::fs::read_to_string(dir).unwrap()).unwrap()).unwrap().aturan;
    (a.attr, a.sg) = ("au".into(), Some("sg".into()));
    // topografi datar RL 290,2 (200 × 200 m) dan lantai pit RL 260,1 (60 × 60 m)
    let datar = |r: f64, z: f32| { let n = 2 * r as usize + 1; Raster { x0: E - r, y0: N - r, cell: 1.0, nx: n, ny: n, z: vec![z; n * n] } };
    let (rt, rd) = (datar(100.0, 290.2), datar(30.0, 260.1));
    let p = vec![[E - 31.0, N - 31.0], [E + 29.0, N - 31.0], [E + 29.0, N + 29.0], [E - 31.0, N + 29.0]];
    let kolom = |k: &dyn Fn(f64, f64) -> bool| (0..1024 * 1024).filter(|q| k(-788.0 + ((q >> 10) as f64 + 0.5) * 1.5, -788.0 + ((q & 1023) as f64 + 0.5) * 1.5)).count() as f64;
    let pusat = |za: f64, zb: f64| (0..1024).filter(|k| (za..=zb).contains(&(212.375 + *k as f64 * 0.75))).count() as f64;
    let v = 1.5 * 1.5 * 0.75;
    for kepala in [true, false] {
        let m = mdl::baca_mdl(&mut std::io::Cursor::new(model(kepala)), "gabungan.mdl", &Default::default(), &mut |_, _, _| {}).unwrap();
        assert_eq!(m.sub_min(), [1.5, 1.5, 0.75], "header: {kepala}");
        let (t, d) = (Permukaan { raster: &rt, tin: None }, Permukaan { raster: &rd, tin: None });
        let o = |poli| OpsiLaporan { hb: 10.0, poli, luar: false, presisi: false };
        let vol = |h: &laporan_bm::HasilLaporan| h.rek.iter().map(|r| r.vol).sum::<f64>();
        let h = laporan_bm::laporan_topo(&m, t, &a, &o(vec![p.clone()])).unwrap();
        let harap = kolom(&|x, y| (-31.0..29.0).contains(&x) && (-31.0..29.0).contains(&y)) * pusat(0.0, 290.2) * v;
        assert!((vol(&h) - harap).abs() < 1e-6 * harap, "poligon {} vs {harap}", vol(&h));
        let h = laporan_bm::laporan_desain(&m, t, d, &a, &o(vec![])).unwrap();
        let harap = kolom(&|x, y| !rd.z(E + x, N + y).is_nan()) * pusat(260.1, 290.2) * v;
        assert_eq!(h.unc, 0.0);
        assert!((vol(&h) - harap).abs() < 1e-6 * harap, "desain {} vs {harap}", vol(&h));
    }
}
