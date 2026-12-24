//! Penurunan terkendali (a58 `kdlClash`): jalur / area baru yang menimpa tugas yang BELUM dijalankan ditolak, supaya bench
//! di bawahnya baru ditarik sesudah ▶ Jalankan. Paritas `tests/kendali_paritas.rs`.
use crate::jalur::Tugas;

type P2 = [f64; 2];
type P3 = [f64; 3];

fn dalam(p: &[P3], x: f64, y: f64) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// jarak titik ke garis (`schSeg(…)[0]`)
fn jarak(p: &[P3], x: f64, y: f64, tutup: bool) -> f64 {
    let n = p.len();
    (0..n.saturating_sub(usize::from(!tutup))).fold(1e18, |m: f64, i| {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = match dx.hypot(dy) {
            0.0 => 1e-9,
            l => l,
        };
        let u = (((x - a[0]) * dx + (y - a[1]) * dy) / (l * l)).clamp(0.0, 1.0);
        m.min((a[0] + dx * u - x).hypot(a[1] + dy * u - y))
    })
}

/// titik contoh sepanjang garis (2 m) dan, untuk area, isi poligonnya
fn contoh(p: &[P3], area: bool) -> Vec<P2> {
    let n = p.len();
    let mut o = Vec::new();
    for i in 0..n.saturating_sub(usize::from(!area)) {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let k = ((b[0] - a[0]).hypot(b[1] - a[1]) / 2.0).ceil().max(1.0);
        for j in 0..=k as usize {
            let j = j as f64;
            o.push([a[0] + (b[0] - a[0]) * j / k, a[1] + (b[1] - a[1]) * j / k]);
        }
    }
    if area {
        let kt = |i: usize| p.iter().fold((1e18f64, -1e18f64), |(a, b), q| (a.min(q[i]), b.max(q[i])));
        let ((x0, x1), (y0, y1)) = (kt(0), kt(1));
        let s = ((x1 - x0) * (y1 - y0) / 4000.0).sqrt().max(3.0);
        let mut x = x0;
        while x <= x1 {
            let mut y = y0;
            while y <= y1 {
                if dalam(p, x, y) {
                    o.push([x, y]);
                }
                y += s;
            }
            x += s;
        }
    }
    o
}

/// tugas pertama yang belum dijalankan (`!sudah`) dan tertimpa ≥ 2 titik contoh jalur (`area` = false, lebar `nb` kotak) / area baru;
/// `bw` = sisi kotak terkecil
pub fn bentrok<'a>(tugas: &'a [Tugas], sudah: &dyn Fn(&Tugas) -> bool, area: bool, p: &[P3], nb: f64, bw: f64) -> Option<&'a Tugas> {
    let pad = if area { -0.5 } else { nb.max(1.0) * bw / 2.0 - 0.5 };
    let s = contoh(p, area);
    let kena = |t: &Tugas, q: &P2| {
        if t.jenis == "poly" {
            dalam(&t.pts, q[0], q[1]) || jarak(&t.pts, q[0], q[1], true) <= pad
        } else {
            jarak(&t.pts, q[0], q[1], false) <= t.nb.trunc().max(1.0) * bw / 2.0 + pad
        }
    };
    tugas
        .iter()
        .filter(|t| t.on && !t.lain.contains_key("_elev") && (t.jenis == "line" || t.jenis == "poly") && !sudah(t))
        .find(|t| s.iter().filter(|q| kena(t, q)).nth(1).is_some())
}
