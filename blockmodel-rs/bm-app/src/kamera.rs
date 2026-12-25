//! Kamera 3D (putar mengelilingi pusat) dan pandangan 2D. Semua posisi = koordinat lokal project.
use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};
use glam::{DMat4, DVec3, DVec4};

pub type P3 = [f64; 3];
const FOV: f64 = 0.7;

/// Proyeksi satu frame: lokal → layar, dan sinar dari titik layar.
#[derive(Clone, Copy)]
pub struct Proyeksi {
    pub mvp: DMat4,
    balik: DMat4,
    pub layar: Rect,
}
impl Proyeksi {
    fn baru(mvp: DMat4, layar: Rect) -> Proyeksi {
        Proyeksi { mvp, balik: mvp.inverse(), layar }
    }
    pub fn titik(&self, p: P3) -> Option<Pos2> {
        let q = self.mvp * DVec4::new(p[0], p[1], p[2], 1.0);
        (q.w > 1e-9).then(|| {
            let (x, y) = (q.x / q.w, q.y / q.w);
            pos2(self.layar.left() + (x as f32 + 1.0) / 2.0 * self.layar.width(), self.layar.top() + (1.0 - y as f32) / 2.0 * self.layar.height())
        })
    }
    /// dua titik pada sinar: bidang dekat dan bidang jauh
    pub fn sinar(&self, p: Pos2) -> [P3; 2] {
        let x = 2.0 * ((p.x - self.layar.left()) / self.layar.width()) as f64 - 1.0;
        let y = 1.0 - 2.0 * ((p.y - self.layar.top()) / self.layar.height()) as f64;
        [0.0, 1.0].map(|z| {
            let q = self.balik * DVec4::new(x, y, z, 1.0);
            [q.x / q.w, q.y / q.w, q.z / q.w]
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kamera {
    pub pusat: P3,
    /// arah dari pusat ke mata: azimuth (derajat, 0 = dari utara) dan kemiringan (90 = dari atas)
    pub az: f64,
    pub miring: f64,
    pub jarak: f64,
    /// ortografik: tanpa perspektif
    pub orto: bool,
}
impl Default for Kamera {
    fn default() -> Self {
        Kamera { pusat: [0.0; 3], az: 215.0, miring: 32.0, jarak: 1000.0, orto: false }
    }
}
impl Kamera {
    /// (kanan, atas, ke arah mata) di ruang yang Z-nya sudah dikali eksagerasi
    pub fn basis(&self) -> [DVec3; 3] {
        let (a, m) = (self.az.to_radians(), self.miring.to_radians());
        let mata = DVec3::new(m.cos() * a.sin(), m.cos() * a.cos(), m.sin());
        let kanan = DVec3::new(-a.cos(), a.sin(), 0.0);
        [kanan, mata.cross(kanan), mata]
    }
    pub fn proyeksi(&self, layar: Rect, zx: f64) -> Proyeksi {
        let [r, u, m] = self.basis();
        let c = DVec3::new(self.pusat[0], self.pusat[1], self.pusat[2] * zx);
        let mata = c + m * self.jarak;
        let lihat = DMat4::from_cols(DVec4::new(r.x, u.x, m.x, 0.0), DVec4::new(r.y, u.y, m.y, 0.0), DVec4::new(r.z, u.z, m.z, 0.0), DVec4::new(-r.dot(mata), -u.dot(mata), -m.dot(mata), 1.0));
        let aspek = (layar.width() / layar.height()) as f64;
        let p = if self.orto {
            let h = self.jarak * (FOV / 2.0).tan();
            DMat4::orthographic_rh(-h * aspek, h * aspek, -h, h, -self.jarak * 20.0, self.jarak * 20.0)
        } else {
            DMat4::perspective_rh(FOV, aspek, self.jarak * 0.01, self.jarak * 20.0)
        };
        Proyeksi::baru(p * lihat * DMat4::from_scale(DVec3::new(1.0, 1.0, zx)), layar)
    }
    /// meter per piksel di pusat pandangan
    pub fn mpp(&self, layar: Rect) -> f64 {
        2.0 * self.jarak * (FOV / 2.0).tan() / layar.height() as f64
    }
    pub fn putar(&mut self, d: Vec2) {
        self.az = (self.az + d.x as f64 * 0.35).rem_euclid(360.0);
        self.miring = (self.miring + d.y as f64 * 0.35).clamp(-90.0, 90.0);
    }
    pub fn geser(&mut self, d: Vec2, layar: Rect, zx: f64) {
        let [r, u, _] = self.basis();
        let k = self.mpp(layar);
        let v = u * (d.y as f64 * k) - r * (d.x as f64 * k);
        self.pusat = [self.pusat[0] + v.x, self.pusat[1] + v.y, self.pusat[2] + v.z / zx];
    }
    /// Mendekat ke titik di bawah kursor.
    pub fn dekat(&mut self, f: f64, kursor: Option<Pos2>, layar: Rect, zx: f64) {
        let j = (self.jarak * f).clamp(1.0, 1e7);
        if let Some(p) = kursor {
            self.geser((layar.center() - p) * (1.0 - j / self.jarak) as f32, layar, zx);
        }
        self.jarak = j;
    }
    pub fn muat(&mut self, g: [f64; 6], layar: Rect, zx: f64) {
        self.pusat = [(g[0] + g[1]) / 2.0, (g[2] + g[3]) / 2.0, (g[4] + g[5]) / 2.0];
        let r = (DVec3::new(g[1] - g[0], g[3] - g[2], (g[5] - g[4]) * zx).length() / 2.0).max(5.0);
        let aspek = (layar.width() / layar.height()).min(1.0) as f64;
        self.jarak = r / (FOV / 2.0).sin() / aspek.max(0.2) * 0.85;
    }
    /// Mata pada arah ini dari pusat.
    pub fn arah(&mut self, v: P3) {
        let h = v[0].hypot(v[1]);
        self.miring = v[2].atan2(h).to_degrees();
        self.az = if h > 1e-9 { v[0].atan2(v[1]).to_degrees().rem_euclid(360.0) } else { 180.0 };
    }
}

/// Pandangan 2D: sumbu datar `x` dan sumbu tegak `y` (denah: E N lapangan; penampang: jarak sepanjang strike, elevasi).
#[derive(Debug, Clone, PartialEq)]
pub struct Pandang2 {
    pub pusat: [f64; 2],
    pub mpp: f64,
}
impl Default for Pandang2 {
    fn default() -> Self {
        Pandang2 { pusat: [0.0; 2], mpp: 1.0 }
    }
}
impl Pandang2 {
    pub fn ke_layar(&self, p: [f64; 2], layar: Rect, ve: f64) -> Pos2 {
        layar.center() + vec2(((p[0] - self.pusat[0]) / self.mpp) as f32, (-(p[1] - self.pusat[1]) * ve / self.mpp) as f32)
    }
    pub fn dari_layar(&self, p: Pos2, layar: Rect, ve: f64) -> [f64; 2] {
        let d = p - layar.center();
        [self.pusat[0] + d.x as f64 * self.mpp, self.pusat[1] - d.y as f64 * self.mpp / ve]
    }
    pub fn geser(&mut self, d: Vec2, ve: f64) {
        self.pusat[0] -= d.x as f64 * self.mpp;
        self.pusat[1] += d.y as f64 * self.mpp / ve;
    }
    pub fn dekat(&mut self, f: f64, kursor: Pos2, layar: Rect, ve: f64) {
        let a = self.dari_layar(kursor, layar, ve);
        self.mpp = (self.mpp * f).clamp(1e-4, 1e4);
        let b = self.dari_layar(kursor, layar, ve);
        self.pusat = [self.pusat[0] + a[0] - b[0], self.pusat[1] + a[1] - b[1]];
    }
    pub fn muat(&mut self, k: [f64; 4], layar: Rect, ve: f64) {
        self.pusat = [(k[0] + k[1]) / 2.0, (k[2] + k[3]) / 2.0];
        let w = (layar.width() - 90.0).max(50.0) as f64;
        let h = (layar.height() - 70.0).max(50.0) as f64;
        self.mpp = ((k[1] - k[0]) / w).max((k[3] - k[2]) * ve / h).max(1e-3) * 1.04;
    }
    /// Matriks untuk renderer: sumbu datar `u` lewat `c`, sumbu tegak `v`, dan arah ke pemirsa `n` (semua lokal).
    pub fn mvp(&self, layar: Rect, ve: f64, [u, v, n]: [P3; 3], c: P3, nol: [f64; 2], dalam: f64) -> DMat4 {
        let (sx, sy) = (2.0 / (layar.width() as f64 * self.mpp), 2.0 * ve / (layar.height() as f64 * self.mpp));
        let baris = |a: P3, s: f64, t: f64| DVec4::new(a[0] * s, a[1] * s, a[2] * s, t - s * (a[0] * c[0] + a[1] * c[1] + a[2] * c[2]));
        let sd = -0.5 / dalam;
        DMat4::from_cols(baris(u, sx, (nol[0] - self.pusat[0]) * sx), baris(v, sy, (nol[1] - self.pusat[1]) * sy), baris(n, sd, 0.5), DVec4::new(0.0, 0.0, 0.0, 1.0)).transpose()
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn titik_dan_sinar_saling_balik() {
        let l = Rect::from_min_size(pos2(100.0, 40.0), vec2(900.0, 600.0));
        for (az, miring, zx, orto) in [(215.0, 32.0, 1.0, false), (180.0, 90.0, 2.0, false), (45.0, -20.0, 3.0, false), (215.0, 32.0, 1.0, true)] {
            let k = Kamera { pusat: [10.0, 20.0, 5.0], az, miring, jarak: 300.0, orto };
            let p = k.proyeksi(l, zx);
            assert!((p.titik(k.pusat).unwrap() - l.center()).length() < 0.01);
            let q = [40.0, -10.0, 12.0];
            let [a, b] = p.sinar(p.titik(q).unwrap());
            let (a, b, q) = (DVec3::from(a), DVec3::from(b), DVec3::from(q));
            assert!((q - a).cross((b - a).normalize()).length() < 0.05, "{az} {miring}");
            // utara di atas dan timur di kanan bila dilihat dari atas dengan azimuth 180
            if miring == 90.0 {
                let (c, u, t) = (l.center(), p.titik([10.0, 30.0, 5.0]).unwrap(), p.titik([20.0, 20.0, 5.0]).unwrap());
                assert!(u.y < c.y - 1.0 && (u.x - c.x).abs() < 0.01 && t.x > c.x + 1.0);
            }
        }
    }

    #[test]
    fn titik_di_bawah_kursor_tetap_saat_mendekat() {
        let l = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 500.0));
        let mut v = Pandang2 { pusat: [500.0, 100.0], mpp: 0.5 };
        let k = pos2(620.0, 90.0);
        let a = v.dari_layar(k, l, 2.0);
        v.dekat(0.4, k, l, 2.0);
        let b = v.dari_layar(k, l, 2.0);
        assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
        assert!((v.ke_layar(a, l, 2.0) - k).length() < 0.01);
        // matriks renderer = pemetaan yang sama
        let m = v.mvp(l, 2.0, [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]], [3.0, 7.0, 0.0], [0.0, 0.0], 100.0);
        let q = m * DVec4::new(3.0, 7.0 + a[0], a[1], 1.0);
        let s = pos2((q.x as f32 + 1.0) * 400.0, (1.0 - q.y as f32) * 250.0);
        assert!((s - k).length() < 0.05 && q.w == 1.0, "{s:?}");
    }
}
