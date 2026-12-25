//! Ambang yang tidak tersentuh kunci paritas (mutasinya dulu lolos), nilainya dari sumber HTML.
use ps_core::desain::penghubung::{Penghubung, saring_celah};

/// a26: celah dianggap ditutup jalan penghubung hanya bila ujung bawah jalan ≤ W/2 + 1,5·W dari sumbunya
#[test]
fn celah_hanya_disaring_dekat_jalan_penghubung() {
    // penghubung datar-timur 100 m, lebar 10 m → ambang 20 m; di x = 0 RL-nya = RL lantai
    let u = Penghubung { a: [0.0, 0.0], b: [100.0, 0.0], z0: 200.0, g: 8.0 };
    let sisa = |y: f64| {
        // jalan atas berujung bawah di (0, y, 200); jalan lain mulai 5 m di sebelahnya → celah 5,0
        let c = vec![vec![[0.0, y + 80.0, 208.0], [0.0, y, 200.0]], vec![[0.0, y + 5.0, 200.0], [40.0, y + 60.0, 192.0]]];
        let mut g = vec![5.0, 9.0];
        saring_celah(&u, 10.0, 8.0, &c, &mut g);
        g
    };
    assert_eq!(sisa(19.9), [9.0]);
    assert_eq!(sisa(20.1), [5.0, 9.0]);
}

/// a58 `kdlHit`: lebar jalur dalam kotak dibulatkan ke bawah (`t.nb|0`), jadi 1,9 kotak = 1 kotak
#[test]
fn lebar_jalur_kendali_dibulatkan_ke_bawah() {
    let t = |nb: f64| ps_core::jalur::Tugas { jenis: "line".into(), on: true, nb, pts: vec![[0.0, 0.0, 0.0], [100.0, 0.0, 0.0]], ..Default::default() };
    // kotak 10 m; jalur baru 1 kotak sejajar 12 m: ambang 5 + 4,5 = 9,5 m (1 kotak) atau 14,5 m (2 kotak)
    let kena = |nb: f64| ps_core::kendali::bentrok(&[t(nb)], &|_| false, false, &[[0.0, 12.0, 0.0], [100.0, 12.0, 0.0]], 1.0, 10.0).is_some();
    assert_eq!([kena(1.0), kena(1.9), kena(2.0)], [false, false, true]);
}
