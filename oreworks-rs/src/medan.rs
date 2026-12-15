//! Pencarian RL di permukaan TIN (port `sfEmber` + `sfZTepat`): ember grid berisi segitiga.

use crate::tin::Tin;
use std::sync::Arc;

pub struct Medan {
    pub tin: Arc<Tin>,
    x0: f64,
    y0: f64,
    c: f64,
    nx: usize,
    ny: usize,
    /// CSR: awal[k]..awal[k+1] indeks ke `isi` (offset segitiga ×3)
    awal: Vec<u32>,
    isi: Vec<u32>,
}

impl Medan {
    pub fn baru(tin: Arc<Tin>) -> Medan {
        let (x, y, t) = (&tin.x, &tin.y, &tin.t);
        let (mut x0, mut y0, mut x1, mut y1) = (1e18f64, 1e18f64, -1e18f64, -1e18f64);
        for i in 0..x.len() {
            x0 = x0.min(x[i]);
            x1 = x1.max(x[i]);
            y0 = y0.min(y[i]);
            y1 = y1.max(y[i]);
        }
        let nt = (t.len() / 3).max(1) as f64;
        let c = ((((x1 - x0) * (y1 - y0)).max(1.0) / nt).sqrt() * 2.0).max(0.5);
        let nx = (((x1 - x0) / c).ceil() as usize + 1).max(1);
        let ny = (((y1 - y0) / c).ceil() as usize + 1).max(1);
        let sel = |s: usize| {
            let (a, b, d) = (t[s] as usize, t[s + 1] as usize, t[s + 2] as usize);
            let i0 = ((x[a].min(x[b]).min(x[d]) - x0) / c).floor() as usize;
            let i1 = (((x[a].max(x[b]).max(x[d]) - x0) / c).floor() as usize).min(nx - 1);
            let j0 = ((y[a].min(y[b]).min(y[d]) - y0) / c).floor() as usize;
            let j1 = (((y[a].max(y[b]).max(y[d]) - y0) / c).floor() as usize).min(ny - 1);
            (i0, i1, j0, j1)
        };
        let mut n = vec![0u32; nx * ny + 1];
        for s in (0..t.len()).step_by(3) {
            let (i0, i1, j0, j1) = sel(s);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    n[j * nx + i + 1] += 1;
                }
            }
        }
        for k in 1..n.len() {
            n[k] += n[k - 1];
        }
        let mut isi = vec![0u32; n[nx * ny] as usize];
        let mut pos = n.clone();
        for s in (0..t.len()).step_by(3) {
            let (i0, i1, j0, j1) = sel(s);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let k = j * nx + i;
                    isi[pos[k] as usize] = s as u32;
                    pos[k] += 1;
                }
            }
        }
        Medan { tin, x0, y0, c, nx, ny, awal: n, isi }
    }

    /// RL tepat di (E, N); NaN di luar permukaan.
    pub fn z(&self, e: f64, n: f64) -> f64 {
        let fi = ((e - self.x0) / self.c).floor();
        let fj = ((n - self.y0) / self.c).floor();
        if fi < 0.0 || fj < 0.0 || fi >= self.nx as f64 || fj >= self.ny as f64 {
            return f64::NAN;
        }
        let k = fj as usize * self.nx + fi as usize;
        let (x, y, z, t) = (&self.tin.x, &self.tin.y, &self.tin.z, &self.tin.t);
        for &s in &self.isi[self.awal[k] as usize..self.awal[k + 1] as usize] {
            let s = s as usize;
            let (a, b, d) = (t[s] as usize, t[s + 1] as usize, t[s + 2] as usize);
            let det = (y[b] - y[d]) * (x[a] - x[d]) + (x[d] - x[b]) * (y[a] - y[d]);
            if det == 0.0 {
                continue;
            }
            let l1 = ((y[b] - y[d]) * (e - x[d]) + (x[d] - x[b]) * (n - y[d])) / det;
            let l2 = ((y[d] - y[a]) * (e - x[d]) + (x[a] - x[d]) * (n - y[d])) / det;
            let l3 = 1.0 - l1 - l2;
            if l1 >= -1e-9 && l2 >= -1e-9 && l3 >= -1e-9 {
                return l1 * z[a] + l2 * z[b] + l3 * z[d];
            }
        }
        f64::NAN
    }

    /// segitiga (offset ×3) yang embernya menyentuh kotak [x0,x1]×[y0,y1]
    pub fn kandidat(&self, bx0: f64, by0: f64, bx1: f64, by1: f64) -> Vec<usize> {
        let cl = |v: f64, m: usize| (v.floor().max(0.0) as usize).min(m - 1);
        let (i0, i1) = (cl((bx0 - self.x0) / self.c, self.nx), cl((bx1 - self.x0) / self.c, self.nx));
        let (j0, j1) = (cl((by0 - self.y0) / self.c, self.ny), cl((by1 - self.y0) / self.c, self.ny));
        let mut o: Vec<usize> = Vec::new();
        for j in j0..=j1 {
            for i in i0..=i1 {
                let k = j * self.nx + i;
                o.extend(self.isi[self.awal[k] as usize..self.awal[k + 1] as usize].iter().map(|&s| s as usize));
            }
        }
        o.sort_unstable();
        o.dedup();
        o
    }
}

/// Permukaan tampil yang dipakai untuk menempelkan (drape) fitur.
#[derive(Default, Clone)]
pub struct Drape {
    pub topo: Vec<Arc<Medan>>,
    pub pit: Vec<Arc<Medan>>,
}

impl Drape {
    pub fn aktif(&self) -> bool {
        !self.topo.is_empty() || !self.pit.is_empty()
    }
    fn maks(l: &[Arc<Medan>], e: f64, n: f64) -> f64 {
        let mut z = f64::NAN;
        for m in l {
            let q = m.z(e, n);
            if !q.is_nan() && !(z >= q) {
                z = q;
            }
        }
        z
    }
    /// `fmSurfZ`: topografi tertinggi, bila tidak ada: desain pit
    pub fn z_permukaan(&self, e: f64, n: f64) -> f64 {
        let z = Self::maks(&self.topo, e, n);
        if z.is_finite() { z } else { Self::maks(&self.pit, e, n) }
    }
    /// `topoZ` filter lubang bor (`holesBuild`): topografi TERENDAH yang menutupi titik
    pub fn z_topo_min(&self, e: f64, n: f64) -> f64 {
        let mut z = f64::NAN;
        for m in &self.topo {
            let q = m.z(e, n);
            if !q.is_nan() && !(z <= q) {
                z = q;
            }
        }
        z
    }
    /// `surfZ('pit')`: desain pit TERENDAH yang menutupi titik
    pub fn z_pit_min(&self, e: f64, n: f64) -> f64 {
        let mut z = f64::NAN;
        for m in &self.pit {
            let q = m.z(e, n);
            if !q.is_nan() && !(z <= q) {
                z = q;
            }
        }
        z
    }
    /// topografi tertinggi
    pub fn z_topo(&self, e: f64, n: f64) -> f64 {
        Self::maks(&self.topo, e, n)
    }
}
