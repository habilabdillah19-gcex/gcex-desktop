//! Triangulasi permukaan (TIN) — port dari `sfTin()` dan `__sfMask()` versi HTML.
//! Urutan langkah dan pembulatan dibuat sama agar jumlah segitiga identik.

use crate::model::{JenisPermukaan, Permukaan};
use anyhow::{bail, Result};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Tin {
    /// verteks unik (E, N, RL) absolut
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    /// indeks segitiga
    pub t: Vec<u32>,
    pub z0: f64,
    pub z1: f64,
    /// true bila saringan poligon kontur dipakai
    pub dimask: bool,
}

/// `Math.round` JS: .5 dibulatkan ke atas (ke +∞), berbeda dari `f64::round`.
fn js_round(v: f64) -> i64 {
    (v + 0.5).floor() as i64
}

fn rentang_z(z: &[f64]) -> (f64, f64) {
    z.iter().fold((1e9, -1e9), |(a, b), &v| (a.min(v), b.max(v)))
}

pub fn tin(s: &Permukaan, origin: [f64; 3]) -> Result<Tin> {
    let topo = s.jenis == JenisPermukaan::Topo;
    let (mut x, mut y, mut z) = (Vec::new(), Vec::new(), Vec::<f64>::new());
    let mut kunci: HashMap<(i64, i64), usize> = HashMap::new();
    for l in &s.garis {
        for q in l {
            let k = (js_round(q[0] * 100.0), js_round(q[1] * 100.0));
            if let Some(&i) = kunci.get(&k) {
                // topografi 2.5D: XY sama, RL berbeda -> ambil RL tertinggi
                if topo && q[2] > z[i] {
                    z[i] = q[2];
                }
                continue;
            }
            kunci.insert(k, x.len());
            x.push(q[0]);
            y.push(q[1]);
            z.push(q[2]);
        }
    }
    let n = x.len();
    if n < 3 {
        bail!("titik terlalu sedikit");
    }
    if let Some(tri) = &s.tri {
        if tri.len() % 3 == 0 && tri.iter().all(|&i| (i as usize) < n) {
            let (z0, z1) = rentang_z(&z);
            return Ok(Tin { x, y, z, t: tri.clone(), z0, z1, dimask: false });
        }
    }
    let c: Vec<f64> = (0..n).flat_map(|i| [x[i] - origin[0], y[i] - origin[1]]).collect();
    let d = crate::delaunay::triangulasi(&c);
    let (t, he) = (&d.triangles, &d.halfedges);
    let nt = t.len() / 3;
    // sisi terpanjang tiap segitiga (bidang XY)
    let me: Vec<f64> = (0..nt)
        .map(|k| {
            let v = [t[3 * k], t[3 * k + 1], t[3 * k + 2]];
            [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])]
                .iter()
                .map(|&(a, b)| (x[a] - x[b]).hypot(y[a] - y[b]))
                .fold(0.0, f64::max)
        })
        .collect();
    // batas sisi otomatis 'tepi': kupas segitiga panjang dari tepi luar ke dalam
    let kupas = s.max_e > 0.0 && (s.max_em.as_deref() == Some("tepi") || (s.max_em.is_none() && s.kt.as_ref().is_some_and(|k| k["auto"].as_f64() == Some(2.0))));
    let mut rm = vec![false; nt];
    if kupas {
        let mut q: Vec<usize> = (0..nt).filter(|&k| (0..3).any(|j| he[3 * k + j] == crate::delaunay::EMPTY)).collect();
        while let Some(k) = q.pop() {
            if rm[k] || me[k] <= s.max_e {
                continue;
            }
            rm[k] = true;
            for j in 0..3 {
                let h = he[3 * k + j];
                if h != crate::delaunay::EMPTY && !rm[h / 3] {
                    q.push(h / 3);
                }
            }
        }
    }
    let mut kept: Vec<u32> = Vec::with_capacity(t.len());
    for k in 0..nt {
        let ok = if kupas { !rm[k] } else { !(s.max_e > 0.0) || me[k] <= s.max_e };
        if ok {
            kept.extend([t[3 * k] as u32, t[3 * k + 1] as u32, t[3 * k + 2] as u32]);
        }
    }
    let mut dimask = false;
    if topo {
        if let Some(m) = mask(s, &x, &y, &kept) {
            kept = m;
            dimask = true;
        }
    }
    let (z0, z1) = rentang_z(&z);
    Ok(Tin { x, y, z, t: kept, z0, z1, dimask })
}

/// File berisi kontur datar (hasil ekspor "Kontur poligon")?
fn gaya_kontur(s: &Permukaan) -> bool {
    let (mut n, mut k) = (0usize, 0usize);
    for l in s.garis.iter().filter(|l| l.len() >= 3) {
        n += 1;
        let z = l[0][2];
        if l.iter().all(|q| (q[2] - z).abs() < 1e-3) {
            k += 1;
        }
    }
    n >= 5 && k as f64 / n as f64 > 0.8
}

/// Saring segitiga di luar poligon kontur tertutup (port `__sfMask`).
fn mask(s: &Permukaan, x: &[f64], y: &[f64], t: &[u32]) -> Option<Vec<u32>> {
    if !gaya_kontur(s) {
        return None;
    }
    let r: Vec<&Vec<[f64; 3]>> = s
        .garis
        .iter()
        .filter(|l| l.len() > 3 && (l[0][0] - l[l.len() - 1][0]).hypot(l[0][1] - l[l.len() - 1][1]) < 1e-3)
        .collect();
    if r.len() < 5 || (r.len() as f64) < 0.5 * s.garis.len() as f64 {
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (1e18f64, 1e18f64, -1e18f64, -1e18f64);
    for l in &r {
        for q in l.iter() {
            x0 = x0.min(q[0]);
            x1 = x1.max(q[0]);
            y0 = y0.min(q[1]);
            y1 = y1.max(q[1]);
        }
    }
    let c = 0.5f64.max(((x1 - x0) * (y1 - y0) / 4e6).sqrt());
    let nx = ((x1 - x0) / c).ceil() as i64 + 2;
    let ny = ((y1 - y0) / c).ceil() as i64 + 2;
    let mut m = vec![0u8; (nx * ny) as usize];
    for l in &r {
        let (a, b) = l.iter().fold((1e18f64, -1e18f64), |(a, b), q| (a.min(q[1]), b.max(q[1])));
        let r0 = 0.max(((a - y0) / c).floor() as i64);
        let r1 = (ny - 1).min(((b - y0) / c).ceil() as i64);
        for rr in r0..=r1 {
            let yy = y0 + (rr as f64 + 0.5) * c;
            let mut xs: Vec<f64> = Vec::new();
            for i in 1..l.len() {
                let (p, q) = (l[i - 1], l[i]);
                if (p[1] > yy) != (q[1] > yy) {
                    xs.push(p[0] + (yy - p[1]) / (q[1] - p[1]) * (q[0] - p[0]));
                }
            }
            xs.sort_by(|u, v| u.partial_cmp(v).unwrap());
            let mut k = 0;
            while k + 1 < xs.len() {
                let i0 = 0.max(((xs[k] - x0) / c - 0.5).ceil() as i64);
                let i1 = (nx - 1).min(((xs[k + 1] - x0) / c - 0.5).floor() as i64);
                for i in i0..=i1 {
                    m[(rr * nx + i) as usize] = 1;
                }
                k += 2;
            }
        }
    }
    let isi = |px: f64, py: f64| {
        let i = ((px - x0) / c).floor() as i64;
        let rr = ((py - y0) / c).floor() as i64;
        for dr in -1..=1 {
            for di in -1..=1 {
                let (ii, r2) = (i + di, rr + dr);
                if ii >= 0 && r2 >= 0 && ii < nx && r2 < ny && m[(r2 * nx + ii) as usize] != 0 {
                    return true;
                }
            }
        }
        false
    };
    // sah hanya bila poligon tertutup menutup hampir seluruh data
    let lk = 1.max(x.len() / 20000);
    let (mut nv, mut ni) = (0usize, 0usize);
    let mut i = 0;
    while i < x.len() {
        nv += 1;
        if isi(x[i], y[i]) {
            ni += 1;
        }
        i += lk;
    }
    if (ni as f64) < 0.98 * nv as f64 {
        return None;
    }
    let mut k2 = Vec::with_capacity(t.len());
    for tr in t.chunks_exact(3) {
        let (a, b, d) = (tr[0] as usize, tr[1] as usize, tr[2] as usize);
        if isi((x[a] + x[b] + x[d]) / 3.0, (y[a] + y[b] + y[d]) / 3.0) {
            k2.extend_from_slice(tr);
        }
    }
    Some(k2)
}
