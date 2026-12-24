//! Pemilihan objek di layar 3D (hover / klik kanan, HTML `Raycaster` dengan ambang garis): proyeksi titik lokal ke
//! piksel layar, lalu cari segmen lintasan lubang bor terdekat dari kursor.

use glam::{Mat4, Vec4};

/// matriks view-proj + persegi kanvas (kiri, atas, lebar, tinggi) dalam titik logis
#[derive(Clone, Copy, Debug)]
pub struct Layar {
    pub vp: Mat4,
    pub r: [f32; 4],
}

impl Layar {
    /// titik lokal (meter, relatif origin) → (x, y layar, kedalaman 0..1); `None` bila di belakang kamera / di luar
    pub fn titik(&self, p: [f64; 3]) -> Option<([f32; 2], f32)> {
        let c = self.vp * Vec4::new(p[0] as f32, p[1] as f32, p[2] as f32, 1.0);
        if c.w <= 0.0 {
            return None;
        }
        let (x, y, z) = (c.x / c.w, c.y / c.w, c.z / c.w);
        if !(0.0..=1.0).contains(&z) {
            return None;
        }
        Some(([self.r[0] + (x * 0.5 + 0.5) * self.r[2], self.r[1] + (0.5 - y * 0.5) * self.r[3]], z))
    }
}

/// jarak titik p ke segmen ab (piksel) + posisi relatif t ∈ [0, 1]
pub fn jarak_seg(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> (f32, f32) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 < 1e-9 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) };
    let (qx, qy) = (a[0] + dx * t, a[1] + dy * t);
    (((p[0] - qx).powi(2) + (p[1] - qy).powi(2)).sqrt(), t)
}

/// polyline terdekat dari kursor dalam `batas` piksel (string permukaan, `sfhv`): (indeks garis, titik lokal
/// terinterpolasi pada segmen, jarak piksel). Titik dikonversi ke lokal oleh `lok`.
pub fn garis_terdekat<'a>(ly: &Layar, garis: impl Iterator<Item = &'a [[f64; 3]]>, lok: impl Fn([f64; 3]) -> [f64; 3], pos: [f32; 2], batas: f32) -> Option<(usize, [f64; 3], f32)> {
    let mut best: Option<(usize, [f64; 3], f32, f32)> = None;
    for (gi, g) in garis.enumerate() {
        let mut prev: Option<([f64; 3], [f32; 2], f32)> = None;
        for q in g {
            let l = lok(*q);
            let cur = ly.titik(l).map(|(s, z)| (l, s, z));
            if let (Some((la, sa, za)), Some((lb, sb, zb))) = (prev, cur) {
                let (d, t) = jarak_seg(pos, sa, sb);
                let z = za + (zb - za) * t;
                if d <= batas && best.is_none_or(|b| d < b.2 - 0.5 || ((d - b.2).abs() <= 0.5 && z < b.3)) {
                    let t = t as f64;
                    best = Some((gi, [la[0] + (lb[0] - la[0]) * t, la[1] + (lb[1] - la[1]) * t, la[2] + (lb[2] - la[2]) * t], d, z));
                }
            }
            prev = cur;
        }
    }
    best.map(|b| (b.0, b.1, b.2))
}

/// hasil pilih lubang
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kena {
    /// kunci lubang (dataset, indeks lubang)
    pub di: usize,
    pub hi: usize,
    /// indeks segmen (p[seg] → p[seg+1])
    pub seg: usize,
    /// posisi relatif di segmen
    pub t: f32,
    /// kursor dekat collar (titik pertama)
    pub collar: bool,
    pub d_px: f32,
    pub z: f32,
}

/// lubang terdekat dari kursor dalam `batas` piksel; collar didahulukan bila kursor ≤ `batas` dari titik pertama
pub fn lubang_terdekat<'a>(ly: &Layar, lubang: impl Iterator<Item = (usize, usize, &'a [[f64; 3]])>, pos: [f32; 2], batas: f32) -> Option<Kena> {
    let mut best: Option<Kena> = None;
    let lebih_baik = |k: &Kena, b: &Option<Kena>| match b {
        None => true,
        Some(b) => (k.collar && !b.collar) || (k.collar == b.collar && (k.d_px < b.d_px - 0.5 || ((k.d_px - b.d_px).abs() <= 0.5 && k.z < b.z))),
    };
    for (di, hi, p) in lubang {
        let mut prev: Option<([f32; 2], f32)> = None;
        for (i, q) in p.iter().enumerate() {
            let cur = ly.titik(*q);
            if i == 0 {
                if let Some((s, z)) = cur {
                    let d = ((s[0] - pos[0]).powi(2) + (s[1] - pos[1]).powi(2)).sqrt();
                    let k = Kena { di, hi, seg: 0, t: 0.0, collar: true, d_px: d, z };
                    if d <= batas && lebih_baik(&k, &best) {
                        best = Some(k);
                    }
                }
            }
            if let (Some((a, za)), Some((b, zb))) = (prev, cur) {
                let (d, t) = jarak_seg(pos, a, b);
                let k = Kena { di, hi, seg: i - 1, t, collar: false, d_px: d, z: za + (zb - za) * t };
                if d <= batas && lebih_baik(&k, &best) {
                    best = Some(k);
                }
            }
            prev = cur;
        }
    }
    best
}

#[cfg(test)]
mod uji {
    use super::*;

    /// proyeksi ortografik sederhana: x,y lokal −100..100 → layar 0..200 (y ke atas), z dekat 0
    fn layar() -> Layar {
        Layar { vp: Mat4::from_translation(glam::Vec3::new(0.0, 0.0, 0.5)) * Mat4::from_scale(glam::Vec3::new(0.01, 0.01, 0.005)), r: [0.0, 0.0, 200.0, 200.0] }
    }

    #[test]
    fn proyeksi_dan_jarak() {
        let ly = layar();
        let (s, _) = ly.titik([0.0, 0.0, 0.0]).unwrap();
        assert!((s[0] - 100.0).abs() < 1e-3 && (s[1] - 100.0).abs() < 1e-3);
        let (s, _) = ly.titik([50.0, 50.0, 0.0]).unwrap();
        assert!((s[0] - 150.0).abs() < 1e-3 && (s[1] - 50.0).abs() < 1e-3);
        assert_eq!(jarak_seg([5.0, 3.0], [0.0, 0.0], [10.0, 0.0]), (3.0, 0.5));
        assert_eq!(jarak_seg([-4.0, 3.0], [0.0, 0.0], [10.0, 0.0]), (5.0, 0.0));
    }

    #[test]
    fn pilih_segmen_dan_collar() {
        let ly = layar();
        // lubang A: tegak di layar dari (10,0) ke (10,-60) lokal = layar x 110, y 100→160
        let a = vec![[10.0, 0.0, 0.0], [10.0, -30.0, 0.0], [10.0, -60.0, 0.0]];
        // lubang B: x 40
        let b = vec![[40.0, 0.0, 0.0], [40.0, -60.0, 0.0]];
        let l = || [(0usize, 0usize, a.as_slice()), (0, 1, b.as_slice())].into_iter();
        let k = lubang_terdekat(&ly, l(), [113.0, 145.0], 6.0).unwrap();
        assert_eq!((k.hi, k.seg, k.collar), (0, 1, false));
        assert!((k.t - 0.5).abs() < 1e-3 && (k.d_px - 3.0).abs() < 1e-3);
        // dekat collar B
        let k = lubang_terdekat(&ly, l(), [141.0, 102.0], 6.0).unwrap();
        assert_eq!((k.hi, k.collar), (1, true));
        // terlalu jauh
        assert!(lubang_terdekat(&ly, l(), [125.0, 130.0], 6.0).is_none());
    }

    #[test]
    fn garis_string_terdekat_dan_rl_terinterpolasi() {
        let ly = layar();
        // dua string mendatar; kursor di tengah string kedua (RL 10 → 20 dari ujung ke ujung)
        let a = vec![[0.0, 0.0, 0.0], [40.0, 0.0, 0.0]];
        let b = vec![[0.0, 30.0, 10.0], [40.0, 30.0, 20.0]];
        let g = [a.as_slice(), b.as_slice()];
        let p = ly.titik([20.0, 30.0, 15.0]).unwrap().0;
        let (gi, q, d) = garis_terdekat(&ly, g.iter().copied(), |x| x, p, 6.0).unwrap();
        assert_eq!(gi, 1);
        assert!((q[2] - 15.0).abs() < 0.2 && d < 0.5, "{q:?} {d}");
        assert!(garis_terdekat(&ly, g.iter().copied(), |x| x, [p[0], p[1] - 400.0], 6.0).is_none());
    }
}
