//! Ortofoto GeoTIFF kualitas **Tajam (ber-tile)** (HTML 0.18.0): tekstur dasar tetap, lalu saat kamera mendekat
//! potongan 1.024 px dibaca langsung dari GeoTIFF asli pada resolusi yang dibutuhkan dan ditempel di atasnya.
//! Tiap segitiga drape hanya milik satu tile (menurut titik beratnya); tekstur tile memuat tepi cadangan selebar
//! segitiga terbesar sehingga tanpa garis sambungan. Maks 48 tile aktif. UV: v = 0 di tepi atas citra.

use crate::scene::{MeshCpu, Topologi, Vertex};
use glam::Vec3;
use std::collections::HashMap;

pub const TS: u32 = 1024;
pub const MAXT: usize = 48;
pub const MAXCACHE: usize = 96;

pub struct Level {
    pub l: u32,
    /// lebar tile dalam piksel asli
    pub sp: f64,
    pub nx: u32,
    pub ny: u32,
    pub du: f64,
    pub dv: f64,
    /// segitiga (indeks awal di `m.i`) per tile; kosong untuk ortofoto datar
    pub t: HashMap<(u32, u32), Vec<usize>>,
    /// kotak batas tile (koordinat lokal)
    pub kotak: HashMap<(u32, u32), (Vec3, Vec3)>,
}

pub struct Rencana {
    /// level tile tertinggi (−1 = tekstur dasar sudah setajam aslinya)
    pub lmax: i32,
    pub lv: Vec<Level>,
    /// m / piksel asli, m / texel dasar
    pub p0: f64,
    pub tb: f64,
    pub flat: bool,
    pub w0: u32,
    pub h0: u32,
}

fn datar(m: &MeshCpu) -> bool {
    m.v.len() == 4 && m.i.len() == 6
}

/// titik pada ortofoto datar (jajaran genjang dari sudut 0, 1, 3)
fn pos_datar(m: &MeshCpu, u: f64, v: f64) -> Vec3 {
    let (p0, p1, p3) = (Vec3::from(m.v[0].pos), Vec3::from(m.v[1].pos), Vec3::from(m.v[3].pos));
    p0 + (p1 - p0) * u as f32 + (p3 - p0) * v as f32
}

/// `siapkan(o)`: level tile dan pembagian segitiga
pub fn rencana(m: &MeshCpu, w0: u32, h0: u32, p0: f64, tb: f64) -> Rencana {
    let lmax = ((tb / p0).log2() - 1e-9).ceil() as i32 - 1;
    let flat = datar(m);
    let mut lv = Vec::new();
    for l in 0..=lmax.max(-1) {
        let sp = TS as f64 * 2f64.powi(l);
        let (nx, ny) = ((w0 as f64 / sp).ceil() as u32, (h0 as f64 / sp).ceil() as u32);
        let (du, dv) = (sp / w0 as f64, sp / h0 as f64);
        let mut t: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        let mut kotak: HashMap<(u32, u32), (Vec3, Vec3)> = HashMap::new();
        if flat {
            for i in 0..nx {
                for j in 0..ny {
                    let (u0, u1, v0, v1) = persegi(du, dv, i, j);
                    let q = [pos_datar(m, u0, v0), pos_datar(m, u1, v0), pos_datar(m, u1, v1), pos_datar(m, u0, v1)];
                    kotak.insert((i, j), (q.iter().fold(Vec3::INFINITY, |a, b| a.min(*b)), q.iter().fold(Vec3::NEG_INFINITY, |a, b| a.max(*b))));
                }
            }
        } else {
            for s in (0..m.i.len()).step_by(3) {
                let k = [m.i[s] as usize, m.i[s + 1] as usize, m.i[s + 2] as usize];
                let u = k.iter().map(|&a| m.uv[a][0] as f64).sum::<f64>() / 3.0;
                let v = k.iter().map(|&a| m.uv[a][1] as f64).sum::<f64>() / 3.0;
                let i = ((u / du).floor().max(0.0) as u32).min(nx - 1);
                let j = ((v / dv).floor().max(0.0) as u32).min(ny - 1);
                t.entry((i, j)).or_default().push(s);
                let e = kotak.entry((i, j)).or_insert((Vec3::INFINITY, Vec3::NEG_INFINITY));
                for &a in &k {
                    e.0 = e.0.min(Vec3::from(m.v[a].pos));
                    e.1 = e.1.max(Vec3::from(m.v[a].pos));
                }
            }
        }
        lv.push(Level { l: l as u32, sp, nx, ny, du, dv, t, kotak });
    }
    Rencana { lmax, lv, p0, tb, flat, w0, h0 }
}

fn persegi(du: f64, dv: f64, i: u32, j: u32) -> (f64, f64, f64, f64) {
    (i as f64 * du, ((i + 1) as f64 * du).min(1.0), j as f64 * dv, ((j + 1) as f64 * dv).min(1.0))
}

/// Mesh satu tile (`buatTile`) dan jendela UV teksturnya [u0, u1, v0, v1] (dengan tepi cadangan).
pub fn mesh_tile(m: &MeshCpu, r: &Rencana, l: u32, i: u32, j: u32) -> Option<(MeshCpu, [f64; 4])> {
    let lv = r.lv.get(l as usize)?;
    let (u0, u1, v0, v1) = persegi(lv.du, lv.dv, i, j);
    let mut g = MeshCpu::baru(Topologi::Segitiga, m.transparan);
    g.bias = true;
    g.datar = m.datar;
    let col = m.v.first().map(|v| v.col).unwrap_or([1.0; 4]);
    let win;
    if r.flat {
        for (u, v) in [(u0, v0), (u1, v0), (u1, v1), (u0, v1)] {
            g.v.push(Vertex { pos: pos_datar(m, u, v).into(), col });
        }
        g.uv = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        g.i = vec![0, 2, 1, 0, 3, 2];
        win = [u0, u1, v0, v1];
    } else {
        let tri = lv.t.get(&(i, j))?;
        let mut peta: HashMap<u32, u32> = HashMap::new();
        let (mut mu, mut mv) = (0f64, 0f64);
        for &s in tri {
            for e in 0..3 {
                let a = m.i[s + e];
                let b = *peta.entry(a).or_insert_with(|| {
                    g.v.push(m.v[a as usize]);
                    g.uv.push(m.uv[a as usize]);
                    (g.v.len() - 1) as u32
                });
                let q = m.uv[a as usize];
                mu = mu.max(u0 - q[0] as f64).max(q[0] as f64 - u1);
                mv = mv.max(v0 - q[1] as f64).max(q[1] as f64 - v1);
                g.i.push(b);
            }
        }
        let f = 2f64.powi(l as i32);
        let mu = (mu.max(0.0) + 0.5 / r.w0 as f64 * f).min((u1 - u0) * 0.5);
        let mv = (mv.max(0.0) + 0.5 / r.h0 as f64 * f).min((v1 - v0) * 0.5);
        win = [(u0 - mu).max(0.0), (u1 + mu).min(1.0), (v0 - mv).max(0.0), (v1 + mv).min(1.0)];
        for q in &mut g.uv {
            q[0] = ((q[0] as f64 - win[0]) / (win[1] - win[0])) as f32;
            q[1] = ((q[1] as f64 - win[2]) / (win[3] - win[2])) as f32;
        }
    }
    g.hitung_batas();
    Some((g, win))
}

/// jendela piksel asli [x0, y0, x1, y1] dan ukuran tekstur tile (`muat`)
pub fn jendela_piksel(r: &Rencana, l: u32, win: [f64; 4]) -> ([f64; 4], u32, u32) {
    let f = 2f64.powi(l as i32);
    let (x0, x1, y0, y1) = (win[0] * r.w0 as f64, win[1] * r.w0 as f64, win[2] * r.h0 as f64, win[3] * r.h0 as f64);
    ([x0, y0, x1, y1], (((x1 - x0) / f).round() as u32).max(1), (((y1 - y0) / f).round() as u32).max(1))
}

fn jarak_kotak(a: Vec3, b: Vec3, p: Vec3) -> f32 {
    (p.max(a).min(b) - p).length()
}

/// Tile yang dibutuhkan (`perbarui`): turun dari level kasar selama resolusi layar menuntut lebih tajam.
/// `f` = piksel layar per radian ((H/2)/tan(fov/2)); `tampak` = uji frustum kotak. Hasil terurut dari yang terdekat,
/// maks `MAXT`: (level, i, j, jarak).
pub fn pilih(r: &Rencana, mata: Vec3, f: f32, tampak: &dyn Fn(Vec3, Vec3) -> bool) -> Vec<(u32, u32, u32, f32)> {
    let mut o = Vec::new();
    if r.lmax < 0 {
        return o;
    }
    fn cek(r: &Rencana, l: u32, i: u32, j: u32, mata: Vec3, f: f32, tampak: &dyn Fn(Vec3, Vec3) -> bool, o: &mut Vec<(u32, u32, u32, f32)>) {
        let lv = &r.lv[l as usize];
        let Some(&(a, b)) = lv.kotak.get(&(i, j)) else { return };
        if !tampak(a, b) {
            return;
        }
        let d = jarak_kotak(a, b, mata);
        let sreq = (d / f) as f64;
        let up = if l as i32 == r.lmax { r.tb } else { r.p0 * 2f64.powi(l as i32 + 1) };
        if sreq >= up {
            return;
        }
        o.push((l, i, j, d));
        if l > 0 {
            let c = &r.lv[l as usize - 1];
            for x in i * 2..(i * 2 + 2).min(c.nx) {
                for y in j * 2..(j * 2 + 2).min(c.ny) {
                    cek(r, l - 1, x, y, mata, f, tampak, o);
                }
            }
        }
    }
    let top = &r.lv[r.lmax as usize];
    for i in 0..top.nx {
        for j in 0..top.ny {
            cek(r, r.lmax as u32, i, j, mata, f, tampak, &mut o);
        }
    }
    o.sort_by(|a, b| a.3.total_cmp(&b.3));
    o.truncate(MAXT);
    o
}

#[cfg(test)]
mod uji {
    use super::*;

    fn quad(w: f32, h: f32) -> MeshCpu {
        let mut m = MeshCpu::baru(Topologi::Segitiga, false);
        for p in [[0.0, h, 0.0], [w, h, 0.0], [w, 0.0, 0.0], [0.0, 0.0, 0.0]] {
            m.v.push(Vertex { pos: p, col: [1.0; 4] });
        }
        m.uv = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        m.i = vec![0, 2, 1, 0, 3, 2];
        m
    }

    #[test]
    fn datar_level_dan_pilih_tile_dekat() {
        // 8192 px × 0,1 m = 819,2 m; dasar 4096 texel (0,2 m) → satu level tile (L0, 8 × 8)
        let m = quad(819.2, 819.2);
        let r = rencana(&m, 8192, 8192, 0.1, 0.2);
        assert_eq!(r.lmax, 0);
        assert_eq!((r.lv[0].nx, r.lv[0].ny), (8, 8));
        // kamera 50 m di atas pojok kiri atas citra, 1000 px/rad → hanya tile di sekitarnya
        let p = pilih(&r, Vec3::new(10.0, 809.0, 50.0), 1000.0, &|_, _| true);
        assert!(!p.is_empty() && p.len() < 8);
        assert_eq!((p[0].1, p[0].2), (0, 0));
        // tile (0,0) menutup x 0–102,4 m, y 716,8–819,2 m (v=0 di atas)
        let (g, win) = mesh_tile(&m, &r, 0, 0, 0).unwrap();
        assert_eq!(win, [0.0, 0.125, 0.0, 0.125]);
        assert!((g.min[0] - 0.0).abs() < 1e-3 && (g.max[0] - 102.4).abs() < 1e-3 && (g.min[1] - 716.8).abs() < 1e-3);
        let (px, tw, th) = jendela_piksel(&r, 0, win);
        assert_eq!((px, tw, th), ([0.0, 0.0, 1024.0, 1024.0], 1024, 1024));
        // jauh: tidak ada tile
        assert!(pilih(&r, Vec3::new(400.0, 400.0, 5000.0), 1000.0, &|_, _| true).is_empty());
        // tekstur dasar sudah setajam asli
        assert_eq!(rencana(&m, 4096, 4096, 0.2, 0.2).lmax, -1);
    }

    #[test]
    fn drape_segitiga_milik_satu_tile_dengan_tepi_cadangan() {
        // grid 4 × 4 segitiga ganda di atas citra 2048 px (2 × 2 tile L0)
        let mut m = MeshCpu::baru(Topologi::Segitiga, false);
        let n = 5;
        for y in 0..n {
            for x in 0..n {
                m.v.push(Vertex { pos: [x as f32 * 25.0, (4 - y) as f32 * 25.0, 1.0], col: [1.0; 4] });
                m.uv.push([x as f32 / 4.0, y as f32 / 4.0]);
            }
        }
        for y in 0..4u32 {
            for x in 0..4u32 {
                let a = y * 5 + x;
                m.i.extend([a, a + 5, a + 1, a + 1, a + 5, a + 6]);
            }
        }
        let r = rencana(&m, 2048, 2048, 0.05, 0.2);
        assert_eq!(r.lmax, 1);
        let total: usize = r.lv[0].t.values().map(|v| v.len()).sum();
        assert_eq!(total, 32, "setiap segitiga tepat satu tile");
        let (g, win) = mesh_tile(&m, &r, 0, 1, 0).unwrap();
        assert_eq!(g.i.len(), 8 * 3);
        // tepi cadangan: segitiga tidak melampaui jendela, jendela sedikit lebih lebar dari 0,5–1
        assert!(win[0] < 0.5 && win[1] == 1.0);
        assert!(g.uv.iter().all(|q| (0.0..=1.0).contains(&q[0]) && (0.0..=1.0).contains(&q[1])));
    }
}
