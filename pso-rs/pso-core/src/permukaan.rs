//! Raster permukaan (TIN → RL per kolom) dan permukaan dari titik CSV.
use crate::tabel::*;

pub struct GridXY {
    pub nx: usize,
    pub ny: usize,
    pub x0: f64,
    pub y0: f64,
    pub dx: f64,
    pub dy: f64,
}

/// `rasterPermukaan`: RL titik tengah kolom (NaN = di luar mesh); meshes = (vertex xyz, segitiga).
pub fn raster_permukaan(m: &GridXY, meshes: &[(&[f64], &[u32])]) -> Vec<f64> {
    let c = m.nx * m.ny;
    let mut z = vec![f64::NAN; c];
    for (v, t) in meshes {
        for ti in (0..t.len()).step_by(3) {
            let (a, b, cc) = (t[ti] as usize * 3, t[ti + 1] as usize * 3, t[ti + 2] as usize * 3);
            let (ax, ay, bx, by, cx, cy) = (v[a], v[a + 1], v[b], v[b + 1], v[cc], v[cc + 1]);
            let d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
            if d.abs() < 1e-12 { continue; }
            let i0 = (((ax.min(bx).min(cx) - m.x0) / m.dx - 0.5).ceil() as i64).max(0);
            let i1 = (((ax.max(bx).max(cx) - m.x0) / m.dx - 0.5).floor() as i64).min(m.nx as i64 - 1);
            let j0 = (((ay.min(by).min(cy) - m.y0) / m.dy - 0.5).ceil() as i64).max(0);
            let j1 = (((ay.max(by).max(cy) - m.y0) / m.dy - 0.5).floor() as i64).min(m.ny as i64 - 1);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let x = m.x0 + (i as f64 + 0.5) * m.dx;
                    let y = m.y0 + (j as f64 + 0.5) * m.dy;
                    let u = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / d;
                    let vv = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / d;
                    let w = 1.0 - u - vv;
                    if u < -1e-9 || vv < -1e-9 || w < -1e-9 { continue; }
                    let zz = u * v[a + 2] + vv * v[b + 2] + w * v[cc + 2];
                    let q = i as usize + m.nx * j as usize;
                    if !(zz <= z[q]) { z[q] = zz; }
                }
            }
        }
    }
    z
}

/// Isi NaN dengan tetangga terdekat (BFS 4-arah) mulai dari kolom berisi `q`.
pub fn isi_tetangga(s: &mut [f64], mut q: Vec<usize>, nx: usize, ny: usize) {
    let mut h = 0;
    while h < q.len() {
        let c = q[h];
        h += 1;
        let (i, j) = ((c % nx) as i64, (c / nx) as i64);
        for (a, b) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
            let (u, v) = (i + a, j + b);
            if u < 0 || v < 0 || u >= nx as i64 || v >= ny as i64 { continue; }
            let e = u as usize + nx * v as usize;
            if s[e].is_nan() {
                s[e] = s[c];
                q.push(e);
            }
        }
    }
}

/// `permukaanDariTitik`: rata-rata z per kolom dari CSV titik, lubang diisi tetangga terdekat.
pub fn permukaan_dari_titik(m: &GridXY, teks: &str) -> Result<Vec<f64>, String> {
    use regex::Regex;
    let (kolom, baris) = baca_csv(teks);
    let cari = |p: &str| { let r = Regex::new(p).unwrap(); kolom.iter().position(|c| r.is_match(c)) };
    let (cx, cy, cz) = (cari(r"(?i)^x|east").unwrap_or(0), cari(r"(?i)^y|north").unwrap_or(1), cari(r"(?i)^z|rl|elev").unwrap_or(2));
    let c = m.nx * m.ny;
    let (mut jum, mut n) = (vec![0.0f64; c], vec![0u32; c]);
    for r in &baris {
        let (x, y, z) = (*r.get(cx).unwrap_or(&f64::NAN), *r.get(cy).unwrap_or(&f64::NAN), *r.get(cz).unwrap_or(&f64::NAN));
        if !(x + y + z).is_finite() { continue; }
        let (i, j) = (((x - m.x0) / m.dx).floor() as i64, ((y - m.y0) / m.dy).floor() as i64);
        if i < 0 || j < 0 || i >= m.nx as i64 || j >= m.ny as i64 { continue; }
        let q = i as usize + m.nx * j as usize;
        jum[q] += z;
        n[q] += 1;
    }
    let mut s = vec![f64::NAN; c];
    let mut q = Vec::new();
    for k in 0..c {
        if n[k] > 0 { s[k] = jum[k] / n[k] as f64; q.push(k); }
    }
    if q.is_empty() {
        return Err("Tidak ada titik permukaan di dalam batas block model. Periksa kolom x, y, z berkas permukaan.".into());
    }
    isi_tetangga(&mut s, q, m.nx, m.ny);
    Ok(s)
}
