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
