//! Permukaan grid dari string topografi / desain pit (`SA.surfGrid`), dipakai menyaring blok saat impor `.mdl`.
use crate::tin::{js_hypot as hypot, tinz, tinz_tri};
use serde_json::Value;
use std::collections::HashMap;

pub type P3 = [f64; 3];

/// `topoData` / `pitData` (titik dipisah null) menjadi string.
pub fn garis(v: Option<&Value>) -> Vec<Vec<P3>> {
    let (mut o, mut c) = (vec![], vec![]);
    for p in v.and_then(Value::as_array).into_iter().flatten() {
        match p.as_array() {
            None if !c.is_empty() => o.push(std::mem::take(&mut c)),
            None => {}
            Some(a) => {
                let g = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
                let q = [g(0), g(1), g(2)];
                if q.iter().all(|x| x.is_finite()) {
                    c.push(q);
                }
            }
        }
    }
    if !c.is_empty() {
        o.push(c);
    }
    o
}

pub struct Grid {
    pub x0: f64,
    pub y0: f64,
    pub c: f64,
    pub nx: usize,
    pub ny: usize,
    pub v: Vec<f32>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Cakupan {
    /// selubung cembung semua titik
    Selubung,
    /// di dalam string tertutup (crest pit)
    Crest,
}

impl Grid {
    /// `SA.surfAt`; NaN = di luar cakupan
    pub fn z(&self, x: f64, y: f64) -> f64 {
        let (i, j) = (((x - self.x0) / self.c).floor(), ((y - self.y0) / self.c).floor());
        if i < 0.0 || j < 0.0 || i >= self.nx as f64 || j >= self.ny as f64 {
            return f64::NAN;
        }
        self.v[j as usize * self.nx + i as usize] as f64
    }

    pub fn dari(segs: &[Vec<P3>], mode: Cakupan) -> Option<Grid> {
        let semua = || segs.iter().flatten();
        semua().next()?;
        let mut b = [1e18, -1e18, 1e18, -1e18];
        for p in semua() {
            b = [p[0].min(b[0]), p[0].max(b[1]), p[1].min(b[2]), p[1].max(b[3])];
        }
        let (w, h) = (b[1] - b[0], b[3] - b[2]);
        let mut c = ((w * h).max(1.0) / 4e6).sqrt().max(0.5);
        c = if c <= 0.5 { 0.5 } else if c <= 1.0 { 1.0 } else { c.ceil() };
        let (x0, y0) = (b[0] - c, b[2] - c);
        let (nx, ny) = (((w + 2.0 * c) / c).ceil() as usize + 1, ((h + 2.0 * c) / c).ceil() as usize + 1);
        let (mut s, mut k) = (vec![0f64; nx * ny], vec![0f32; nx * ny]);
        let mut put = |x: f64, y: f64, z: f64| {
            let (i, j) = (((x - x0) / c).floor(), ((y - y0) / c).floor());
            if i >= 0.0 && j >= 0.0 && i < nx as f64 && j < ny as f64 {
                let q = j as usize * nx + i as usize;
                s[q] += z;
                k[q] += 1.0;
            }
        };
        for p in segs {
            if let [a] = p[..] {
                put(a[0], a[1], a[2]);
            }
            for w in p.windows(2) {
                let (a, b) = (w[0], w[1]);
                let m = (hypot(b[0] - a[0], b[1] - a[1]) / (c * 0.5)).ceil().max(1.0) as usize;
                for t in 0..=m {
                    let f = t as f64 / m as f64;
                    put(a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f);
                }
            }
        }
        let mut v: Vec<f32> = s.iter().zip(&k).map(|(s, &k)| if k > 0.0 { (s / k as f64) as f32 } else { 0.0 }).collect();
        let tahu: Vec<bool> = k.iter().map(|&k| k > 0.0).collect();
        isi_kosong(&mut v, &tahu, nx, ny);
        let tin = match segitiga_asli(segs) {
            Some((x, y, z, t)) => tinz_tri(&x, &y, &z, &t),
            None => tinz(&segs.concat(), 8.0, false),
        };
        if let Some(t) = tin {
            for j in 0..ny {
                for i in 0..nx {
                    if let Some(z) = t.z(x0 + (i as f64 + 0.5) * c, y0 + (j as f64 + 0.5) * c).filter(|z| z.is_finite()) {
                        v[j * nx + i] = z as f32;
                    }
                }
            }
        }
        let mut poli: Vec<Vec<[f64; 2]>> = vec![];
        if mode == Cakupan::Crest {
            for p in segs.iter().filter(|p| p.len() >= 4) {
                let (a, b) = (p[0], p[p.len() - 1]);
                if hypot(a[0] - b[0], a[1] - b[1]) <= (2.0 * c).max(1.5) {
                    poli.push(p.iter().map(|q| [q[0], q[1]]).collect());
                }
            }
        }
        if poli.is_empty() {
            poli = vec![selubung(semua().map(|q| [q[0], q[1]]).collect())];
        }
        let mut m = vec![false; nx * ny];
        poli.iter().for_each(|p| raster(p, &mut m, x0, y0, c, nx, ny));
        v.iter_mut().zip(&m).filter(|(_, m)| !**m).for_each(|(v, _)| *v = f32::NAN);
        Some(Grid { x0, y0, c, nx, ny, v })
    }
}

/// `TIN.soup`: DXF 3DFACE = segitiga DTM asli, dipakai apa adanya.
pub type Segitiga = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<u32>);
pub fn segitiga_asli(segs: &[Vec<P3>]) -> Option<Segitiga> {
    if segs.iter().map(|p| p.len() + 1).sum::<usize>() < 80 {
        return None;
    }
    let mut f: Vec<P3> = vec![];
    let mut nf = 0usize;
    for p in segs.iter().filter(|p| (p.len() == 4 || p.len() == 5) && p[0] == p[p.len() - 1]) {
        nf += 1;
        f.extend([p[0], p[1], p[2]]);
        if p.len() == 5 {
            f.extend([p[0], p[2], p[3]]);
        }
    }
    if nf < 20 || (nf as f64) < 0.8 * segs.len() as f64 {
        return None;
    }
    let bulat = |v: f64| (v * 1000.0 + 0.5).floor() as i64;
    let mut no: HashMap<[i64; 3], u32> = HashMap::new();
    let (mut x, mut y, mut z, mut t) = (vec![], vec![], vec![], vec![]);
    for s in f.as_chunks::<3>().0 {
        let id = s.map(|p| {
            *no.entry(p.map(bulat)).or_insert_with(|| {
                x.push(p[0]);
                y.push(p[1]);
                z.push(p[2]);
                x.len() as u32 - 1
            })
        });
        if id[0] != id[1] && id[1] != id[2] && id[0] != id[2] {
            t.extend(id);
        }
    }
    (t.len() >= 60).then_some((x, y, z, t))
}

/// `SA.gridFill`: sel kosong diisi piramida (rata-rata ke kasar, bilinear ke halus, tiga kali penghalusan)
fn isi_kosong(z: &mut [f32], tahu: &[bool], nx: usize, ny: usize) {
    let ada = tahu.iter().filter(|&&k| k).count();
    if ada == 0 || ada == z.len() {
        return;
    }
    if nx <= 2 && ny <= 2 {
        let s: f64 = z.iter().zip(tahu).filter(|(_, k)| **k).map(|(z, _)| *z as f64).sum();
        z.iter_mut().zip(tahu).filter(|(_, k)| !**k).for_each(|(z, _)| *z = (s / ada as f64) as f32);
        return;
    }
    let (cx, cy) = (nx.div_ceil(2), ny.div_ceil(2));
    let (mut cz, mut cs) = (vec![0f32; cx * cy], vec![0f32; cx * cy]);
    for j in 0..ny {
        for i in 0..nx {
            if tahu[j * nx + i] {
                let q = (j >> 1) * cx + (i >> 1);
                cz[q] = (cz[q] as f64 + z[j * nx + i] as f64) as f32;
                cs[q] += 1.0;
            }
        }
    }
    for (z, s) in cz.iter_mut().zip(&cs).filter(|(_, s)| **s > 0.0) {
        *z = (*z as f64 / *s as f64) as f32;
    }
    isi_kosong(&mut cz, &cs.iter().map(|&s| s > 0.0).collect::<Vec<_>>(), cx, cy);
    let tarik = |i: usize, n: usize| {
        let f = ((i as f64 + 0.5) / 2.0 - 0.5).max(0.0).min(n as f64 - 1.0);
        let a = f.floor();
        (a as usize, (a as usize + 1).min(n - 1), f - a)
    };
    for j in 0..ny {
        let (j0, j1, ty) = tarik(j, cy);
        for i in 0..nx {
            if !tahu[j * nx + i] {
                let (i0, i1, tx) = tarik(i, cx);
                let g = |j: usize, i: usize| cz[j * cx + i] as f64;
                z[j * nx + i] = ((g(j0, i0) * (1.0 - tx) + g(j0, i1) * tx) * (1.0 - ty) + (g(j1, i0) * (1.0 - tx) + g(j1, i1) * tx) * ty) as f32;
            }
        }
    }
    for _ in 0..3 {
        for j in 0..ny {
            for i in 0..nx {
                let p = j * nx + i;
                if tahu[p] {
                    continue;
                }
                let (mut s, mut k) = (0f64, 0f64);
                for (ok, q) in [(i > 0, p.wrapping_sub(1)), (i + 1 < nx, p + 1), (j > 0, p.wrapping_sub(nx)), (j + 1 < ny, p + nx)] {
                    if ok {
                        s += z[q] as f64;
                        k += 1.0;
                    }
                }
                z[p] = (s / k) as f32;
            }
        }
    }
}

/// `SA.hull2d`
fn selubung(mut p: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let cr = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let sisi = |it: &mut dyn Iterator<Item = [f64; 2]>| {
        let mut h: Vec<[f64; 2]> = vec![];
        for q in it {
            while h.len() >= 2 && cr(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
                h.pop();
            }
            h.push(q);
        }
        h.pop();
        h
    };
    let mut lo = sisi(&mut p.iter().copied());
    lo.extend(sisi(&mut p.iter().rev().copied()));
    lo
}

/// `SA.rasterPoly`
fn raster(p: &[[f64; 2]], m: &mut [bool], x0: f64, y0: f64, c: f64, nx: usize, ny: usize) {
    let n = p.len();
    if n < 3 {
        return;
    }
    for j in 0..ny {
        let yc = y0 + (j as f64 + 0.5) * c;
        let mut xs: Vec<f64> = (0..n)
            .filter_map(|k| {
                let (a, b) = (p[k], p[(k + 1) % n]);
                ((a[1] > yc) != (b[1] > yc)).then(|| a[0] + (yc - a[1]) / (b[1] - a[1]) * (b[0] - a[0]))
            })
            .collect();
        xs.sort_by(f64::total_cmp);
        for w in xs.as_chunks::<2>().0 {
            let i0 = ((w[0] - x0) / c - 0.5).ceil().max(0.0) as i64;
            let i1 = (((w[1] - x0) / c - 0.5).floor() as i64).min(nx as i64 - 1);
            for i in i0..=i1 {
                m[j * nx + i as usize] = true;
            }
        }
    }
}
