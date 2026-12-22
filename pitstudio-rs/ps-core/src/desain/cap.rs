//! a14 `capBuild` / `capZ` (Pit Studio HTML): ≥ 2 area dengan RL atas (`aTop`) — permukaan batas atas gabungan.
//! Tiap area bertop: tapak area diperlebar proyeksi lereng dari lantai ke RL atas, lalu z(x,y) = t + k·jarak ke tapak itu
//! (k = H / (a + B/N), kemiringan lereng keseluruhan di RL atas); permukaan = minimum semua area, grid 2 m (Float32Array),
//! interpolasi bilinear. `topoZ` dijepit ke permukaan ini (bagian di atasnya dianggap sudah tergali tahap sebelumnya);
//! `rlTrim` hanya memberi keterangan dan `rlCap` tidak dipakai.

#[derive(Clone, Debug)]
pub struct CapG {
    pub x0: f64,
    pub y0: f64,
    pub c: f64,
    pub nx: usize,
    pub ny: usize,
    pub z: Vec<f32>,
    /// (RL atas, k) per area bertop — untuk uji (`__PS3.cap`)
    pub l: Vec<(f64, f64)>,
}

impl CapG {
    /// `capZ(x,y)`: Infinity di luar grid
    pub fn z(&self, x: f64, y: f64) -> f64 {
        let fx = (x - self.x0) / self.c;
        let fy = (y - self.y0) / self.c;
        let (i, j) = (fx.floor(), fy.floor());
        if i < 0.0 || j < 0.0 || i >= (self.nx - 1) as f64 || j >= (self.ny - 1) as f64 {
            return f64::INFINITY;
        }
        let (i, j) = (i as usize, j as usize);
        let (u, v) = (fx - i as f64, fy - j as f64);
        let n = self.nx;
        let zz = |k: usize| self.z[k] as f64;
        zz(j * n + i) * (1.0 - u) * (1.0 - v) + zz(j * n + i + 1) * u * (1.0 - v) + zz((j + 1) * n + i) * (1.0 - u) * v + zz((j + 1) * n + i + 1) * u * v
    }
}

/// jarak titik ke cincin (0 bila di dalam salah satu cincin) — `dist` capBuild
pub(crate) fn jarak(r: &[Vec<[f64; 2]>], x: f64, y: f64) -> f64 {
    let mut bd = 1e18f64;
    let mut ins = false;
    for ring in r {
        let mut c2 = false;
        let n = ring.len();
        let mut j = n.wrapping_sub(1);
        for i in 0..n {
            let (a, b) = (ring[i], ring[j]);
            if ((a[1] > y) != (b[1] > y)) && (x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]) {
                c2 = !c2;
            }
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let l2 = {
                let v = ex * ex + ey * ey;
                if v == 0.0 { 1e-9 } else { v }
            };
            let tt = (((x - a[0]) * ex + (y - a[1]) * ey) / l2).clamp(0.0, 1.0);
            let tt = if tt.is_nan() { 0.0 } else { tt };
            let (dx, dy) = (x - a[0] - ex * tt, y - a[1] - ey * tt);
            let d = dx * dx + dy * dy;
            if d < bd {
                bd = d;
            }
            j = i;
        }
        if c2 {
            ins = true;
        }
    }
    if ins { 0.0 } else { bd.sqrt() }
}
