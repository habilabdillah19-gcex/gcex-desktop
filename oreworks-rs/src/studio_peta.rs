//! Studio Pemetaan (HTML 0.34.0, F8): geometri meja gambar 2D — tampilan plan / muka dinding (`W2S`, `S2W`),
//! garis dinding, kunci arah ortho 45°, jarak ke ruas (`dSeg`), ukur, langkah grid (`nice`), strike → dip direction.

/// pusat tampilan + skala (px per meter)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pandang {
    pub cx: f64,
    pub cy: f64,
    pub sc: f64,
}

/// garis dinding (alat W): penampang tegak sejajar a→b, tebal ±t
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dinding {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub ux: f64,
    pub uy: f64,
    pub len: f64,
    pub az: f64,
    pub t: f64,
}

impl Dinding {
    /// `setWall`: None bila lebih pendek dari 2 m
    pub fn baru(a: [f64; 2], b: [f64; 2], t: f64) -> Option<Dinding> {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy);
        if len < 2.0 {
            return None;
        }
        Some(Dinding { a, b, ux: dx / len, uy: dy / len, len, az: (dx.atan2(dy).to_degrees() + 360.0) % 360.0, t: if t > 0.0 { t } else { 5.0 } })
    }
    /// jarak sepanjang dinding
    pub fn u(&self, e: f64, n: f64) -> f64 {
        (e - self.a[0]) * self.ux + (n - self.a[1]) * self.uy
    }
    /// jarak tegak lurus dinding (`perp`)
    pub fn tegak(&self, e: f64, n: f64) -> f64 {
        (e - self.a[0]) * -self.uy + (n - self.a[1]) * self.ux
    }
    pub fn di(&self, u: f64) -> [f64; 2] {
        [self.a[0] + u * self.ux, self.a[1] + u * self.uy]
    }
}

/// koordinat layar (relatif kiri-atas kanvas w×h) dari titik dunia; `dinding` = None → plan
pub fn w2s(v: &Pandang, dinding: Option<&Dinding>, w: f64, h: f64, p: [f64; 3]) -> [f64; 2] {
    match dinding {
        None => [w / 2.0 + (p[0] - v.cx) * v.sc, h / 2.0 - (p[1] - v.cy) * v.sc],
        Some(d) => [w / 2.0 + (d.u(p[0], p[1]) - v.cx) * v.sc, h / 2.0 - (p[2] - v.cy) * v.sc],
    }
}

/// titik dunia dari layar: plan → (E, N, NaN); dinding → (E, N, Z) di bidang dinding. Kedua: `u` sepanjang dinding.
pub fn s2w(v: &Pandang, dinding: Option<&Dinding>, w: f64, h: f64, x: f64, y: f64) -> ([f64; 3], f64) {
    let a = v.cx + (x - w / 2.0) / v.sc;
    let b = v.cy - (y - h / 2.0) / v.sc;
    match dinding {
        None => ([a, b, f64::NAN], 0.0),
        Some(d) => {
            let q = d.di(a);
            ([q[0], q[1], b], a)
        }
    }
}

/// zoom di sekitar titik layar (x, y)
pub fn zoom(v: &mut Pandang, k: f64, w: f64, h: f64, x: f64, y: f64) {
    let a = (v.cx + (x - w / 2.0) / v.sc, v.cy - (y - h / 2.0) / v.sc);
    v.sc = (v.sc * k).clamp(0.01, 200.0);
    let b = (v.cx + (x - w / 2.0) / v.sc, v.cy - (y - h / 2.0) / v.sc);
    v.cx += a.0 - b.0;
    v.cy += a.1 - b.1;
}

/// pas ke titik (plan: E/N, dinding: u/Z), dengan ruang `k` (1,15 plan)
pub fn pas(pts: &[[f64; 2]], w: f64, h: f64, k: f64, min: f64) -> Option<Pandang> {
    if pts.is_empty() {
        return None;
    }
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    let sc = (w / ((x1 - x0) * k).max(min)).min(h / ((y1 - y0) * k).max(min)).clamp(0.02, 40.0);
    Some(Pandang { cx: (x0 + x1) / 2.0, cy: (y0 + y1) / 2.0, sc })
}

/// kunci arah 0/45/90° dari titik terakhir `a` ke `p` (bidang plan: E/N; dinding: u/Z)
pub fn ortho(a: [f64; 2], p: [f64; 2]) -> [f64; 2] {
    let (dx, dy) = (p[0] - a[0], p[1] - a[1]);
    let l = dx.hypot(dy);
    let an = (dy.atan2(dx) / std::f64::consts::FRAC_PI_4).round() * std::f64::consts::FRAC_PI_4;
    [a[0] + l * an.cos(), a[1] + l * an.sin()]
}

/// jarak titik layar ke ruas a–b + parameter t (`dSeg`)
pub fn d_seg(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> (f64, f64) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = (dx * dx + dy * dy).max(1e-9);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0);
    ((p[0] - a[0] - dx * t).hypot(p[1] - a[1] - dy * t), t)
}

/// alat Ukur: (jarak datar, jarak miring, azimut ruas terakhir, beda tinggi dari titik awal)
pub fn ukur(p: &[[f64; 3]]) -> Option<(f64, f64, f64, f64)> {
    if p.len() < 2 {
        return None;
    }
    let z = |q: &[f64; 3]| if q[2].is_finite() { q[2] } else { 0.0 };
    let (mut l, mut ls) = (0.0, 0.0);
    for w in p.windows(2) {
        let (dx, dy, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1], z(&w[1]) - z(&w[0]));
        l += dx.hypot(dy);
        ls += (dx * dx + dy * dy + dz * dz).sqrt();
    }
    let (a, b) = (p[p.len() - 2], p[p.len() - 1]);
    let az = ((b[0] - a[0]).atan2(b[1] - a[1]).to_degrees() + 360.0) % 360.0;
    Some((l, ls, az, z(&b) - z(&p[0])))
}

/// langkah "bagus" 1 / 2 / 5 × 10ⁿ
pub fn nice(x: f64) -> f64 {
    if !(x > 0.0) {
        return 1.0;
    }
    let p = 10f64.powf(x.log10().floor());
    let m = x / p;
    (if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    }) * p
}

/// azimut seret a→b (plan), untuk strike (aturan tangan kanan: dip direction = strike + 90)
pub fn azimut(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((b[0] - a[0]).atan2(b[1] - a[1]).to_degrees() + 360.0) % 360.0
}

pub fn dd_dari_strike(stk: f64) -> f64 {
    (stk + 90.0).rem_euclid(360.0)
}

/// titik dalam poligon (plan)
pub fn dalam(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut c = false;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn plan_dan_muka_dinding_bolak_balik() {
        let v = Pandang { cx: 500.0, cy: 9100.0, sc: 2.0 };
        let s = w2s(&v, None, 800.0, 600.0, [510.0, 9095.0, 120.0]);
        assert_eq!(s, [420.0, 310.0]);
        let (p, _) = s2w(&v, None, 800.0, 600.0, s[0], s[1]);
        assert!((p[0] - 510.0).abs() < 1e-9 && (p[1] - 9095.0).abs() < 1e-9);
        // dinding timur–barat ke arah timur (az 90)
        let d = Dinding::baru([500.0, 9100.0], [540.0, 9100.0], 5.0).unwrap();
        assert!((d.az - 90.0).abs() < 1e-9 && (d.len - 40.0).abs() < 1e-9);
        assert!((d.tegak(510.0, 9103.0) - 3.0).abs() < 1e-9);
        let vw = Pandang { cx: 20.0, cy: 100.0, sc: 4.0 };
        let s = w2s(&vw, Some(&d), 800.0, 600.0, [510.0, 9103.0, 104.0]);
        assert_eq!(s, [360.0, 284.0]);
        let (q, u) = s2w(&vw, Some(&d), 800.0, 600.0, s[0], s[1]);
        assert!((u - 10.0).abs() < 1e-9 && (q[0] - 510.0).abs() < 1e-9 && (q[1] - 9100.0).abs() < 1e-9 && (q[2] - 104.0).abs() < 1e-9);
        assert!(Dinding::baru([0.0, 0.0], [1.0, 1.0], 5.0).is_none());
    }

    #[test]
    fn ortho_ukur_dseg_zoom() {
        let o = ortho([0.0, 0.0], [10.0, 1.0]);
        assert!((o[1]).abs() < 1e-9 && (o[0] - 10.0498756).abs() < 1e-6);
        let o = ortho([0.0, 0.0], [5.0, 4.6]);
        assert!((o[0] - o[1]).abs() < 1e-9);
        let (l, ls, az, dz) = ukur(&[[0.0, 0.0, 100.0], [3.0, 4.0, 100.0], [3.0, 4.0 + 6.0, 108.0]]).unwrap();
        assert!((l - 11.0).abs() < 1e-9 && (ls - 15.0).abs() < 1e-9 && az.abs() < 1e-9 && (dz - 8.0).abs() < 1e-9);
        let (d, t) = d_seg([5.0, 3.0], [0.0, 0.0], [10.0, 0.0]);
        assert!((d - 3.0).abs() < 1e-9 && (t - 0.5).abs() < 1e-9);
        let mut v = Pandang { cx: 0.0, cy: 0.0, sc: 1.0 };
        zoom(&mut v, 2.0, 800.0, 600.0, 600.0, 300.0);
        // titik di bawah kursor tetap di tempat
        let (p, _) = s2w(&v, None, 800.0, 600.0, 600.0, 300.0);
        assert!((p[0] - 200.0).abs() < 1e-9 && p[1].abs() < 1e-9);
        assert_eq!((nice(0.7), nice(23.0), nice(60.0)), (0.5, 20.0, 50.0));
        assert!((dd_dari_strike(300.0) - 30.0).abs() < 1e-9 && (azimut([0.0, 0.0], [1.0, 0.0]) - 90.0).abs() < 1e-9);
        assert!(dalam([1.0, 1.0], &[[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]]) && !dalam([5.0, 1.0], &[[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]]));
    }
}
