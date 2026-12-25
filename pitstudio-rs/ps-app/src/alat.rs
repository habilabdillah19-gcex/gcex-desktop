//! Animasi alat (sama dengan Pit Studio HTML v25 a107): loader (excavator backhoe) tiap fleet berpindah blok demi blok
//! mengikuti urutan gali periode terpilih (lama di tiap blok sebanding volumenya); hauler (dump truck) bolak-balik
//! loader → mulut pit (tepi area terdekat) → dump 60 m di luar area. Visualisasi urutan & arah gerak, bukan simulasi siklus.

use glam::{Mat4, Vec3};
use ps_core::Proyek;
use std::collections::{HashMap, HashSet};

/// Satu blok dalam urutan gali sebuah fleet.
pub struct Titik {
    pub blok: usize,
    pub p: Vec3,
    t0: f32,
    t1: f32,
}

pub struct Fleet {
    pub f: usize,
    pub urut: Vec<Titik>,
    keluar: Vec3,
    dump: Vec3,
}

/// Rencana animasi satu periode.
pub struct Rencana {
    pub fleets: Vec<Fleet>,
    /// Lama satu periode (detik, kecepatan 1×).
    pub lama: f32,
    /// Tinggi permukaan per kotak di akhir periode (koordinat lokal), NaN = di luar.
    zs: Vec<f32>,
    nx: usize,
    ny: usize,
    /// Pusat kotak (lokal) untuk mencari kotak terdekat dari titik.
    pusat: Vec<[f32; 2]>,
}

/// Koordinat lokal (dikurangi pusat proyek) — sama dengan mesh blok.
fn node(p: &Proyek, o: &[f64; 3], i: usize, j: usize) -> [f64; 2] {
    let q = (j * (p.nx + 1) + i) * 2;
    [p.nodes[q] - o[0], p.nodes[q + 1] - o[1]]
}

fn pusat_kotak(p: &Proyek, o: &[f64; 3], c: usize) -> [f64; 2] {
    let (i, j) = (c % p.nx, c / p.nx);
    let a = node(p, o, i, j);
    let b = node(p, o, i + 1, j + 1);
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

/// Susun rencana untuk periode `per` (1-based): `urut_fleet[f]` = indeks blok proyek dalam urutan gali fleet f.
pub fn rencana(p: &Proyek, per: u32, urut_fleet: &[Vec<usize>]) -> Option<Rencana> {
    let o = p.pusat();
    let (nx, ny) = (p.nx, p.ny);
    // kotak per (strip, blok)
    let mut kol: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for c in 0..nx * ny {
        if let (Some(s), Some(b)) = (p.strip[c], p.blokx[c]) {
            kol.entry((s, b)).or_default().push(c);
        }
    }
    let posisi = |bi: usize| -> Option<(Vec3, f64)> {
        let ob = &p.blok[bi];
        let (mut x, mut y, mut z, mut n) = (0.0, 0.0, 0.0, 0.0);
        for &c in kol.get(&(ob.s, ob.b))? {
            if let Some((_, top)) = p.rentang(c, ob.k) {
                let w = pusat_kotak(p, &o, c);
                x += w[0];
                y += w[1];
                z += top;
                n += 1.0;
            }
        }
        (n > 0.0).then(|| (Vec3::new((x / n) as f32, (y / n) as f32, (z / n - o[2]) as f32), ob.vol.max(1.0)))
    };
    // tepi area (kotak strip yang bertetangga dengan kotak tanpa strip / batas grid)
    let sv = |c: usize| p.strip[c].is_some() && p.topo[c].is_some();
    let (mut cx, mut cy, mut cn) = (0.0f32, 0.0f32, 0.0f32);
    let mut tepi: Vec<Vec3> = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let c = j * nx + i;
            if !sv(c) {
                continue;
            }
            let w = pusat_kotak(p, &o, c);
            cx += w[0] as f32;
            cy += w[1] as f32;
            cn += 1.0;
            if i == 0 || j == 0 || i == nx - 1 || j == ny - 1 || !sv(c - 1) || !sv(c + 1) || !sv(c - nx) || !sv(c + nx) {
                tepi.push(Vec3::new(w[0] as f32, w[1] as f32, (p.topo[c].unwrap_or(o[2]) - o[2]) as f32));
            }
        }
    }
    let pusat_area = [cx / cn.max(1.0), cy / cn.max(1.0)];
    let mut fleets = Vec::new();
    let mut nmaks = 1usize;
    for (f, u) in urut_fleet.iter().enumerate() {
        let mut urut: Vec<Titik> = Vec::new();
        let mut vol = Vec::new();
        for &bi in u {
            if urut.last().is_some_and(|t| t.blok == bi) {
                continue;
            }
            if let Some((pt, v)) = posisi(bi) {
                urut.push(Titik { blok: bi, p: pt, t0: 0.0, t1: 0.0 });
                vol.push(v);
            }
        }
        if urut.is_empty() {
            continue;
        }
        let tot: f64 = vol.iter().sum();
        let mut acc = 0.0;
        for (t, v) in urut.iter_mut().zip(&vol) {
            t.t0 = (acc / tot) as f32;
            acc += v;
            t.t1 = (acc / tot) as f32;
        }
        nmaks = nmaks.max(urut.len());
        let q0 = urut[0].p;
        let keluar = tepi
            .iter()
            .copied()
            .min_by(|a, b| a.truncate().distance_squared(q0.truncate()).total_cmp(&b.truncate().distance_squared(q0.truncate())))
            .unwrap_or(q0);
        let arah = (keluar.truncate() - glam::Vec2::from(pusat_area)).normalize_or(glam::Vec2::X);
        let dump = (keluar.truncate() + arah * 60.0).extend(keluar.z);
        fleets.push(Fleet { f, urut, keluar, dump });
    }
    if fleets.is_empty() {
        return None;
    }
    // permukaan akhir periode: topo diturunkan oleh blok yang selesai s/d periode ini
    let mut zs = vec![f32::NAN; nx * ny];
    for c in 0..nx * ny {
        if let Some(t) = p.topo[c] {
            zs[c] = (t - o[2]) as f32;
        }
    }
    for ob in &p.blok {
        if ob.periode == 0 || ob.periode > per {
            continue;
        }
        if let Some(cs) = kol.get(&(ob.s, ob.b)) {
            for &c in cs {
                if let Some((bot, _)) = p.rentang(c, ob.k) {
                    let z = (bot - o[2]) as f32;
                    if z < zs[c] {
                        zs[c] = z;
                    }
                }
            }
        }
    }
    let pusat = (0..nx * ny).map(|c| {
        let w = pusat_kotak(p, &o, c);
        [w[0] as f32, w[1] as f32]
    });
    Some(Rencana { fleets, lama: (3.0 + 0.35 * nmaks as f32).clamp(5.0, 16.0), zs, nx, ny, pusat: pusat.collect() })
}

impl Rencana {
    /// Tinggi permukaan di titik (x, y): kotak terdekat (kasar, cukup untuk visual).
    fn z_di(&self, x: f32, y: f32) -> f32 {
        let mut best = (f32::MAX, f32::NAN);
        // cari kotak terdekat dengan langkah kasar lalu halus
        let step = ((self.nx * self.ny) / 600).max(1);
        let mut kand = 0usize;
        for c in (0..self.nx * self.ny).step_by(step) {
            let d = (self.pusat[c][0] - x).powi(2) + (self.pusat[c][1] - y).powi(2);
            if d < best.0 {
                best = (d, 0.0);
                kand = c;
            }
        }
        let (ki, kj) = ((kand % self.nx) as i64, (kand / self.nx) as i64);
        let r = (step as f64).sqrt().ceil() as i64 + 2;
        let mut bz = (f32::MAX, f32::NAN);
        for j in (kj - r).max(0)..=(kj + r).min(self.ny as i64 - 1) {
            for i in (ki - r).max(0)..=(ki + r).min(self.nx as i64 - 1) {
                let c = j as usize * self.nx + i as usize;
                let d = (self.pusat[c][0] - x).powi(2) + (self.pusat[c][1] - y).powi(2);
                if d < bz.0 && self.zs[c].is_finite() {
                    bz = (d, self.zs[c]);
                }
            }
        }
        bz.1
    }

    /// Bangun segitiga alat pada waktu `u` (0..1 dalam periode) dan jam `jam` (detik, untuk siklus truk).
    /// Mengembalikan blok yang sudah selesai digali.
    pub fn gambar(&self, u: f32, jam: f32, spd: f32, ukuran: f32, v: &mut Vec<f32>) -> HashSet<usize> {
        let mut gali = HashSet::new();
        let le = ukuran;
        let lt = ukuran * 1.1;
        for fl in &self.fleets {
            let b = &fl.urut;
            let bi = b.iter().position(|t| u < t.t1).unwrap_or(b.len() - 1);
            for t in &b[..bi] {
                gali.insert(t.blok);
            }
            let q = &b[bi];
            let pr = &b[bi.saturating_sub(1)];
            let w = (u - q.t0) / (q.t1 - q.t0).max(1e-6);
            let tr = if bi > 0 { (w / 0.2).min(1.0) } else { 1.0 };
            let l = pr.p.lerp(q.p, tr);
            let ang = if bi > 0 && tr < 1.0 { (q.p.y - pr.p.y).atan2(q.p.x - pr.p.x) } else { (fl.keluar.y - l.y).atan2(fl.keluar.x - l.x) };
            let ph = jam * 2.2 * spd;
            let gerak = tr >= 1.0;
            excavator(
                v,
                Mat4::from_translation(l + Vec3::Z * 0.05) * Mat4::from_rotation_z(ang),
                le,
                if gerak { ph.sin() * 1.3 } else { 0.0 },
                if gerak { 0.18 * (ph * 2.0).sin() } else { 0.0 },
                crate::tema::plc_rgb(fl.f * 3 + 1),
            );
            // hauler: 3 unit per loader
            let samping = Vec3::new((ang + std::f32::consts::FRAC_PI_2).cos(), (ang + std::f32::consts::FRAC_PI_2).sin(), 0.0);
            let l0 = l + samping * le * 1.2;
            let (e, d) = (fl.keluar, fl.dump);
            let d1 = l0.truncate().distance(e.truncate()).max(1.0);
            let d2 = e.truncate().distance(d.truncate()).max(1.0);
            let ll = d1 + d2;
            let siklus = 2.8 / spd;
            let di = |dd: f32| -> (Vec3, f32) {
                let dd = dd.clamp(0.0, ll);
                if dd <= d1 {
                    let t = dd / d1;
                    let mut p = l0.lerp(e, t);
                    let zs = self.z_di(p.x, p.y);
                    if zs.is_finite() {
                        p.z = p.z.max(zs);
                    }
                    (p, (e.y - l0.y).atan2(e.x - l0.x))
                } else {
                    (e.lerp(d, (dd - d1) / d2), (d.y - e.y).atan2(d.x - e.x))
                }
            };
            for j in 0..3 {
                let tm = (jam / siklus + j as f32 / 3.0).rem_euclid(1.0);
                let pi = std::f32::consts::PI;
                let (p, a, muat, jungkit) = if tm < 0.2 {
                    let (p, a) = di(0.0);
                    (p, a + pi, tm > 0.1, 0.0)
                } else if tm < 0.55 {
                    let (p, a) = di((tm - 0.2) / 0.35 * ll);
                    (p, a, true, 0.0)
                } else if tm < 0.65 {
                    let (p, a) = di(ll);
                    (p, a, tm < 0.6, ((tm - 0.55) / 0.1 * pi).sin() * 0.7)
                } else {
                    let (p, a) = di(ll - (tm - 0.65) / 0.35 * ll);
                    (p, a + pi, false, 0.0)
                };
                truk(v, Mat4::from_translation(p + Vec3::Z * 0.05) * Mat4::from_rotation_z(a), lt, muat, jungkit);
            }
        }
        gali
    }
}

const KUNING: [f32; 3] = [0.95, 0.72, 0.02];
const GELAP: [f32; 3] = [0.17, 0.17, 0.17];
const KACA: [f32; 3] = [0.56, 0.70, 0.79];
const MUATAN: [f32; 3] = [0.54, 0.42, 0.27];

/// Kotak berpusat `c` berukuran `s` di ruang lokal `m` → 12 segitiga (pos, normal, warna).
fn kotak(v: &mut Vec<f32>, m: Mat4, c: Vec3, s: Vec3, rgb: [f32; 3]) {
    let h = s * 0.5;
    let p = |x: f32, y: f32, z: f32| m.transform_point3(c + Vec3::new(x * h.x, y * h.y, z * h.z));
    let sisi: [([f32; 3], [[f32; 3]; 4]); 6] = [
        ([1.0, 0.0, 0.0], [[1., -1., -1.], [1., 1., -1.], [1., 1., 1.], [1., -1., 1.]]),
        ([-1.0, 0.0, 0.0], [[-1., 1., -1.], [-1., -1., -1.], [-1., -1., 1.], [-1., 1., 1.]]),
        ([0.0, 1.0, 0.0], [[1., 1., -1.], [-1., 1., -1.], [-1., 1., 1.], [1., 1., 1.]]),
        ([0.0, -1.0, 0.0], [[-1., -1., -1.], [1., -1., -1.], [1., -1., 1.], [-1., -1., 1.]]),
        ([0.0, 0.0, 1.0], [[-1., -1., 1.], [1., -1., 1.], [1., 1., 1.], [-1., 1., 1.]]),
        ([0.0, 0.0, -1.0], [[-1., 1., -1.], [1., 1., -1.], [1., -1., -1.], [-1., -1., -1.]]),
    ];
    for (n, q) in sisi {
        let nn = m.transform_vector3(Vec3::from(n)).normalize_or_zero();
        let t: Vec<Vec3> = q.iter().map(|a| p(a[0], a[1], a[2])).collect();
        for &i in &[0usize, 1, 2, 0, 2, 3] {
            v.extend_from_slice(&t[i].to_array());
            v.extend_from_slice(&nn.to_array());
            v.extend_from_slice(&rgb);
        }
    }
}

/// Excavator backhoe (sumbu lokal x = maju, z = atas), meniru schExc HTML.
pub fn excavator(v: &mut Vec<f32>, m: Mat4, l: f32, ayun: f32, angguk: f32, warna: [f32; 3]) {
    let b = |v: &mut Vec<f32>, m: Mat4, c: [f32; 3], s: [f32; 3], rgb| kotak(v, m, Vec3::from(c) * l, Vec3::from(s) * l, rgb);
    b(v, m, [0.0, 0.3, 0.11], [1.0, 0.22, 0.22], GELAP);
    b(v, m, [0.0, -0.3, 0.11], [1.0, 0.22, 0.22], GELAP);
    b(v, m, [0.0, 0.0, 0.25], [0.45, 0.42, 0.12], GELAP);
    let up = m * Mat4::from_translation(Vec3::Z * 0.31 * l) * Mat4::from_rotation_z(ayun);
    b(v, up, [-0.08, 0.0, 0.13], [0.75, 0.6, 0.26], KUNING);
    b(v, up, [-0.52, 0.0, 0.14], [0.14, 0.6, 0.24], GELAP);
    b(v, up, [0.16, 0.19, 0.37], [0.22, 0.2, 0.22], KACA);
    b(v, up, [-0.08, 0.0, 0.28], [0.76, 0.61, 0.03], warna);
    let bm = up * Mat4::from_translation(Vec3::new(0.24, -0.08, 0.22) * l) * Mat4::from_rotation_y(-(0.62 + angguk));
    b(v, bm, [0.47, 0.0, 0.0], [0.95, 0.1, 0.12], KUNING);
    let st = bm * Mat4::from_translation(Vec3::X * 0.93 * l) * Mat4::from_rotation_y(1.75);
    b(v, st, [0.3, 0.0, 0.0], [0.62, 0.08, 0.09], KUNING);
    let bk = st * Mat4::from_translation(Vec3::X * 0.6 * l) * Mat4::from_rotation_y(0.6);
    b(v, bk, [0.08, 0.0, -0.05], [0.2, 0.22, 0.18], GELAP);
}

/// Dump truck (sumbu lokal x = maju), meniru schTruck HTML; `jungkit` = sudut bak saat dump.
pub fn truk(v: &mut Vec<f32>, m: Mat4, l: f32, muat: bool, jungkit: f32) {
    let b = |v: &mut Vec<f32>, m: Mat4, c: [f32; 3], s: [f32; 3], rgb| kotak(v, m, Vec3::from(c) * l, Vec3::from(s) * l, rgb);
    b(v, m, [0.0, 0.0, 0.2], [1.0, 0.42, 0.14], GELAP);
    for x in [0.33, -0.12, -0.32] {
        for y in [0.24, -0.24] {
            b(v, m, [x, y, 0.13], [0.26, 0.12, 0.26], GELAP);
        }
    }
    b(v, m, [0.38, 0.0, 0.38], [0.22, 0.5, 0.22], KUNING);
    b(v, m, [0.4, 0.14, 0.52], [0.12, 0.2, 0.1], KACA);
    // bak berputar di engsel belakang
    let bak = m
        * Mat4::from_translation(Vec3::new(-0.45, 0.0, 0.3) * l)
        * Mat4::from_rotation_y(-(0.05 + jungkit))
        * Mat4::from_translation(Vec3::new(0.45, 0.0, -0.3) * l);
    b(v, bak, [-0.12, 0.0, 0.44], [0.66, 0.58, 0.3], KUNING);
    if muat {
        b(v, bak, [-0.12, 0.0, 0.6], [0.6, 0.5, 0.06], MUATAN);
    }
}
