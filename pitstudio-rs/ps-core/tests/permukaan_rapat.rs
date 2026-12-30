//! 0.9.10: topografi yang sebagian titiknya sangat rapat tetap utuh, dan raster desain impor tidak berlubang di lantai lebar (GAGAL di 0.9.9).
use ps_core::{laporan_bm, tin, tin_pit};

#[test]
fn topografi_bertitik_rapat_utuh() {
    let z = |x: f64| 100.0 + 0.04 * x;
    let mut l: Vec<Vec<[f64; 3]>> = (0..61).map(|j| (0..61).map(|i| [i as f64 * 5.0, j as f64 * 5.0, z(i as f64 * 5.0)]).collect()).collect();
    l.extend((0..150).map(|j| (0..150).map(|i| [2.0 + i as f64 * 0.2, 2.0 + j as f64 * 0.2, z(2.0 + i as f64 * 0.2)]).collect::<Vec<_>>()));
    let t = tin::dari_string(&l).unwrap();
    for (x, y) in [(150.3, 150.7), (290.1, 11.2), (77.7, 222.2)] {
        assert!((t.z(x, y).expect("permukaan hilang") - z(x)).abs() < 1e-6);
    }
}

#[test]
fn desain_impor_lantai_lebar_utuh() {
    // lantai 80 x 80 m dan crest 100 x 100 m, hanya titik sudut (ruas 80 – 100 m)
    let ring = |h: f64, z: f64| vec![[-h, -h, z], [h, -h, z], [h, h, z], [-h, h, z], [-h, -h, z]];
    let l = vec![ring(40.0, 0.0), ring(50.0, 10.0)];
    let (x, y, z, t) = laporan_bm::tin_html(&l, [0.0, 0.0], 30.0).unwrap();
    let r = laporan_bm::Raster::dari_tin(&x, &y, &z, &t, Some(1.0));
    let g = tin_pit::grid_of(&tin_pit::tin_desain_impor(&l, [0.0; 3]).unwrap(), Some(1.0));
    for (e, n, h) in [(0.5, 0.5, 0.0), (-30.0, 12.0, 0.0), (45.0, 3.0, 5.0)] {
        assert!((r.z(e, n) - h).abs() < 0.2 && (tin_pit::grid_z(&g, e, n) - h).abs() < 0.2, "{e} {n}: {} {}", r.z(e, n), tin_pit::grid_z(&g, e, n));
    }
}
