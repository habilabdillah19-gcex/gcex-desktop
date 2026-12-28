//! Pelukis TIN ber-hillshade dengan z-buffer (CPU, dua utas atau lebih): permukaan DTM asli, vein tembus pandang, blok kadar.
//! Pakem tampilan 3D (sama dengan `ps-core/src/topowarna.rs` Pit Studio): cahaya azimut 315°, tinggi 45°, dipanggang ke warna titik,
//! sehingga bench, jalan dan alur lereng terbaca dari sudut pandang mana pun.
use eframe::egui::{Color32, ColorImage};
use std::collections::HashMap;

/// matahari: azimut & tinggi (derajat), kekuatan 0..1
pub const MATAHARI: (f64, f64, f64) = (315.0, 45.0, 0.72);
/// rusuk yang patahannya lebih tajam dari ini tetap tegas (crest / toe), selebihnya dihaluskan
const PATAH: f64 = 0.64; // cos 50°

/// Warna elevasi alami rendah → tinggi (`Skema::Alami` Pit Studio).
pub fn elevasi(t: f64) -> [f32; 3] {
    const R: [[f64; 3]; 4] = [[0.62, 0.70, 0.52], [0.72, 0.78, 0.58], [0.84, 0.82, 0.66], [0.93, 0.91, 0.84]];
    let t = t.clamp(0.0, 1.0) * 3.0;
    let a = (t as usize).min(2);
    let f = t - a as f64;
    [0, 1, 2].map(|j| (R[a][j] + (R[a + 1][j] - R[a][j]) * f) as f32)
}
/// Pengali kecerahan untuk normal (E, N, atas).
pub fn bayangan(n: [f64; 3]) -> f32 {
    let (az, al, k) = (MATAHARI.0.to_radians(), MATAHARI.1.to_radians(), MATAHARI.2);
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
    let s = if n[2] < 0.0 { -1.0 } else { 1.0 } / l;
    let d = s * (n[0] * al.cos() * az.sin() + n[1] * al.cos() * az.cos() + n[2] * al.sin());
    ((1.0 - k + k * (0.25 + 0.95 * d.max(0.0))) * (1.0 - 0.06 * k)) as f32
}

/// Segitiga siap lukis: 3 sudut per segitiga, titik relatif terhadap origin model.
#[derive(Default, Clone)]
pub struct Tin { pub p: Vec<[f32; 3]>, pub w: Vec<[f32; 3]> }

impl Tin {
    /// `v` = x,y,z beruntun; warna dasar menurut RL; normal per sudut dirata-ratakan hanya antar-bidang yang tidak patah.
    pub fn dari(v: &[f64], t: &[u32], o: [f64; 3], dalam: impl Fn(f64, f64) -> bool, warna: impl Fn(f64) -> [f32; 3]) -> Tin {
        let q = |i: u32| { let i = i as usize * 3; [v[i] - o[0], v[i + 1] - o[1], v[i + 2] - o[2]] };
        let mut muka: Vec<([[f64; 3]; 3], [f64; 3], [f64; 3])> = vec![];
        let mut tetangga: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
        let kunci = |p: [f64; 3]| p.map(|a| (a * 100.0).round() as i64);
        for tr in t.chunks_exact(3) {
            if tr.iter().any(|&i| i as usize * 3 + 2 >= v.len()) { continue; }
            let p = [q(tr[0]), q(tr[1]), q(tr[2])];
            if p.iter().flatten().any(|a| !a.is_finite()) || !p.iter().any(|a| dalam(a[0], a[1])) { continue; }
            let (a, b) = ([0, 1, 2].map(|i| p[1][i] - p[0][i]), [0, 1, 2].map(|i| p[2][i] - p[0][i]));
            let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if l < 1e-9 { continue; }
            for s in &p { tetangga.entry(kunci(*s)).or_default().push(muka.len() as u32); }
            muka.push((p, n, n.map(|a| a / l)));
        }
        let mut r = Tin { p: Vec::with_capacity(muka.len() * 3), w: Vec::with_capacity(muka.len() * 3) };
        for (p, _, u) in &muka {
            for s in p {
                let mut n = [0.0; 3];
                for &j in &tetangga[&kunci(*s)] { let (_, m, e) = &muka[j as usize]; if (0..3).map(|i| e[i] * u[i]).sum::<f64>() > PATAH { for i in 0..3 { n[i] += m[i]; } } }
                let (b, c) = (bayangan(n), warna(s[2] + o[2]));
                r.p.push(s.map(|a| a as f32));
                r.w.push(c.map(|a| a * b));
            }
        }
        r
    }
    /// Kubus (blok kadar), sisi diarsir menurut arah.
    pub fn kubus(&mut self, c: [f64; 3], h: [f64; 3], w: [f32; 3]) {
        for s in 0..3 { for t in [-1.0, 1.0] {
            let (a, b) = ((s + 1) % 3, (s + 2) % 3);
            let mut n = [0.0; 3]; n[s] = t;
            let f = if s == 2 { 1.0 } else { bayangan(n).max(0.5) };
            let sudut = |i: f64, j: f64| { let mut p = c; p[s] += t * h[s]; p[a] += i * h[a]; p[b] += j * h[b]; p.map(|v| v as f32) };
            for q in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] { self.p.push(sudut(q[0], q[1])); self.w.push(w.map(|v| v * f)); }
        } }
    }
}

/// Bidang nilai di pusat kolom blok; dibaca bilinear.
pub struct Bidang { pub nx: usize, pub ny: usize, pub dx: f32, pub dy: f32, pub v: Vec<f32> }
impl Bidang {
    pub fn di(&self, x: f32, y: f32) -> f32 {
        let (fx, fy) = ((x / self.dx - 0.5).clamp(0.0, self.nx as f32 - 1.001), (y / self.dy - 0.5).clamp(0.0, self.ny as f32 - 1.001));
        let (i, j) = (fx as usize, fy as usize);
        let (a, b) = (fx - i as f32, fy - j as f32);
        let g = |i: usize, j: usize| self.v[i.min(self.nx - 1) + self.nx * j.min(self.ny - 1)];
        (g(i, j) * (1.0 - a) + g(i + 1, j) * a) * (1.0 - b) + (g(i, j + 1) * (1.0 - a) + g(i + 1, j + 1) * a) * b
    }
}

/// Proyeksi ortografis: titik relatif origin model → (x px, y px, kedalaman; besar = dekat).
pub type Proy = [[f32; 4]; 3];
fn kena(m: &Proy, p: &[f32; 3]) -> [f32; 3] { [0, 1, 2].map(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3]) }

pub struct Kanvas { pub w: usize, pub h: usize, pub z: Vec<f32>, pub c: Vec<[f32; 3]> }

/// Aturan piksel sebuah lapisan: (x, y, z relatif origin) → digambar?
pub type Saring<'a> = &'a (dyn Fn(f32, f32, f32) -> bool + Sync);

impl Kanvas {
    pub fn baru(w: usize, h: usize, latar: [f32; 3]) -> Kanvas { Kanvas { w, h, z: vec![f32::NEG_INFINITY; w * h], c: vec![latar; w * h] } }

    /// Lukis lapisan; `mundur` = geseran kedalaman (negatif = kalah dari permukaan yang berimpit).
    pub fn lukis(&mut self, m: &Proy, t: &Tin, mundur: f32, saring: Option<Saring>) {
        let s: Vec<[f32; 3]> = t.p.iter().map(|p| kena(m, p)).collect();
        let utas = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8);
        let baris = self.h.div_ceil(utas);
        let w = self.w;
        std::thread::scope(|g| {
            for (b, (z, c)) in self.z.chunks_mut(baris * w).zip(self.c.chunks_mut(baris * w)).enumerate() {
                let s = &s;
                g.spawn(move || {
                    let (y0, y1) = ((b * baris) as f32, (b * baris + z.len() / w) as f32);
                    for (i, q) in s.chunks_exact(3).enumerate() {
                        let (ya, yb) = (q[0][1].min(q[1][1]).min(q[2][1]), q[0][1].max(q[1][1]).max(q[2][1]));
                        let (xa, xb) = (q[0][0].min(q[1][0]).min(q[2][0]), q[0][0].max(q[1][0]).max(q[2][0]));
                        if yb < y0 || ya >= y1 || xb < 0.0 || xa >= w as f32 { continue; }
                        let d = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
                        if d.abs() < 1e-9 { continue; }
                        let (p, k) = (&t.p[i * 3..i * 3 + 3], &t.w[i * 3..i * 3 + 3]);
                        // bobot barisentris linear di layar: b1 = (a1·x + e1·y + g1), b2 serupa
                        let (a1, e1) = ((q[2][1] - q[0][1]) / d, -(q[2][0] - q[0][0]) / d);
                        let (a2, e2) = (-(q[1][1] - q[0][1]) / d, (q[1][0] - q[0][0]) / d);
                        for y in (ya.max(y0).ceil() as usize)..=(yb.min(y1 - 1.0).max(0.0) as usize) {
                            let fy = y as f32 - q[0][1];
                            let br = (y - b * baris) * w;
                            for x in (xa.max(0.0).ceil() as usize)..=(xb.min(w as f32 - 1.0).max(0.0) as usize) {
                                let fx = x as f32 - q[0][0];
                                let (b1, b2) = (a1 * fx + e1 * fy, a2 * fx + e2 * fy);
                                let b0 = 1.0 - b1 - b2;
                                if b0 < -1e-4 || b1 < -1e-4 || b2 < -1e-4 { continue; }
                                let zz = q[0][2] * b0 + q[1][2] * b1 + q[2][2] * b2 + mundur;
                                let o = br + x;
                                if zz <= z[o] { continue; }
                                let r = |f: fn(&[f32; 3]) -> f32, v: &[[f32; 3]]| f(&v[0]) * b0 + f(&v[1]) * b1 + f(&v[2]) * b2;
                                if let Some(f) = saring { if !f(r(|a| a[0], p), r(|a| a[1], p), r(|a| a[2], p)) { continue; } }
                                z[o] = zz;
                                c[o] = [r(|a| a[0], k), r(|a| a[1], k), r(|a| a[2], k)];
                            }
                        }
                    }
                });
            }
        });
    }
    /// Titik persegi (sampel bor, collar) berukuran `r` piksel ke tiap sisi, ikut z-buffer.
    pub fn titik(&mut self, m: &Proy, t: &[([f32; 3], [f32; 3])], r: f32) {
        for (p, c) in t {
            let q = kena(m, p);
            if q[0] + r < 0.0 || q[1] + r < 0.0 { continue; }
            for y in (q[1] - r).max(0.0).round() as usize..((q[1] + r).round() as usize).min(self.h) { for x in (q[0] - r).max(0.0).round() as usize..((q[0] + r).round() as usize).min(self.w) {
                let i = y * self.w + x;
                if q[2] > self.z[i] { self.z[i] = q[2]; self.c[i] = *c; }
            } }
        }
    }
    /// Gabungkan kanvas lain: bagian yang di depan digambar penuh, yang tersembunyi dibayangkan `samar`.
    pub fn tumpuk(&mut self, b: &Kanvas, samar: f32) {
        for i in 0..self.c.len() {
            if b.z[i] == f32::NEG_INFINITY { continue; }
            let a = if b.z[i] >= self.z[i] { self.z[i] = b.z[i]; 1.0 } else { samar };
            for k in 0..3 { self.c[i][k] += (b.c[i][k] - self.c[i][k]) * a; }
        }
    }
    /// Rata-ratakan `s`×`s` piksel (antialias) menjadi gambar.
    pub fn gambar(&self, s: usize) -> ColorImage {
        let (w, h) = (self.w / s, self.h / s);
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h { for x in 0..w {
            let mut c = [0f32; 3];
            for j in 0..s { for i in 0..s { let q = &self.c[(y * s + j) * self.w + x * s + i]; for k in 0..3 { c[k] += q[k]; } } }
            let f = 255.0 / (s * s) as f32;
            px.push(Color32::from_rgb((c[0] * f).min(255.0) as u8, (c[1] * f).min(255.0) as u8, (c[2] * f).min(255.0) as u8));
        } }
        ColorImage::new([w, h], px)
    }
}

pub fn rgbf(c: Color32) -> [f32; 3] { [c.r(), c.g(), c.b()].map(|v| v as f32 / 255.0) }

#[cfg(test)]
mod uji {
    use super::*;
    const M: Proy = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
    fn datar(z: f32, w: [f32; 3]) -> Tin { Tin { p: vec![[-9.0, -9.0, z], [90.0, -9.0, z], [-9.0, 90.0, z]], w: vec![w; 3] } }

    /// Bug native ≤ 0.1.7: bidang dekat dilukis dulu lalu ditimpa bidang jauh.
    #[test]
    fn yang_dekat_menutupi_yang_jauh() {
        for urut in [[1.0, 5.0], [5.0, 1.0]] {
            let mut k = Kanvas::baru(8, 8, [0.0; 3]);
            for z in urut { k.lukis(&M, &datar(z, [z / 5.0, 0.0, 0.0]), 0.0, None); }
            assert_eq!(k.c[27][0], 1.0, "urutan {urut:?}");
        }
    }
    #[test]
    fn saringan_melubangi_dan_vein_terpendam_samar() {
        let mut k = Kanvas::baru(8, 8, [0.0; 3]);
        k.lukis(&M, &datar(5.0, [1.0; 3]), 0.0, Some(&|x, _, _| x > 3.5));
        assert_eq!((k.c[8 * 3 + 1], k.c[8 * 3 + 6]), ([0.0; 3], [1.0; 3]));
        let mut v = Kanvas::baru(8, 8, [0.0; 3]);
        v.lukis(&M, &datar(1.0, [0.0, 1.0, 0.0]), 0.0, None);
        k.tumpuk(&v, 0.25);
        assert_eq!(k.c[8 * 3 + 1], [0.0, 1.0, 0.0], "tanpa penutup: penuh");
        assert_eq!(k.c[8 * 3 + 6], [0.75, 1.0, 0.75], "di bawah permukaan: samar");
    }
    #[test]
    fn titik_bor_ikut_kedalaman() {
        let mut k = Kanvas::baru(8, 8, [0.0; 3]);
        k.titik(&M, &[([4.0, 4.0, 5.0], [1.0; 3]), ([4.0, 4.0, 1.0], [0.5; 3]), ([-50.0, 4.0, 9.0], [0.5; 3])], 1.0);
        assert_eq!((k.c[8 * 4 + 4], k.c[8 * 7 + 7]), ([1.0; 3], [0.0; 3]));
    }
    /// Hillshade TIN: lereng menghadap barat laut terang, tenggara gelap; crest tetap tegas.
    #[test]
    fn hillshade_tin_dan_rusuk_tegas() {
        assert!(bayangan([-1.0, 1.0, 1.0]) > bayangan([0.0, 0.0, 1.0]) && bayangan([0.0, 0.0, 1.0]) > bayangan([1.0, -1.0, 1.0]) + 0.2);
        // lantai datar bertemu dinding 63° pada rusuk bersama
        let v = [0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 15.0, 0.0, 10.0, 15.0, 10.0, 10.0];
        let t = Tin::dari(&v, &[0, 1, 2, 1, 3, 2, 1, 4, 3, 4, 5, 3], [0.0; 3], |_, _| true, |_| [1.0; 3]);
        let datar = bayangan([0.0, 0.0, 1.0]);
        assert!(t.w[..6].iter().all(|w| (w[0] - datar).abs() < 1e-6), "lantai tidak ikut ternaungi dinding");
        let dinding = bayangan([-10.0, 0.0, 5.0]);
        assert!((dinding - datar).abs() > 0.01 && t.w[6..].iter().all(|w| (w[0] - dinding).abs() < 1e-6), "dinding tidak tercampur lantai");
    }
}
