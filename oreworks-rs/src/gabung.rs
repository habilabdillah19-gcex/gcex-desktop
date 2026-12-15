//! Gabung topografi beberapa periode — port `sfGabung` Ore Works HTML (pemilik 28 Nov 2026):
//! area yang di-update memakai data terbaru, area lain tetap dari periode lama. Titik periode lama
//! di dalam cakupan TIN periode lebih baru (+ penyangga 8 arah) dibuang; triangulasi sekali, lalu
//! hanya segitiga yang titik beratnya di dalam cakupan salah satu sumber yang dipakai.

use crate::model::{JenisPermukaan, Permukaan};
use crate::tin::{tin, Tin};
use anyhow::Result;
use std::collections::HashMap;

/// Indeks ember segitiga untuk uji titik-di-TIN (`ember` HTML).
pub struct Cakupan {
    tin: Tin,
    x0: f64,
    y0: f64,
    c: f64,
    nx: i64,
    ny: i64,
    b: HashMap<i64, Vec<usize>>,
}

impl Cakupan {
    pub fn dari(tin: Tin) -> Cakupan {
        let (x, y, t) = (&tin.x, &tin.y, &tin.t);
        let (mut x0, mut y0, mut x1, mut y1) = (1e18f64, 1e18f64, -1e18f64, -1e18f64);
        for &i in t.iter() {
            let i = i as usize;
            x0 = x0.min(x[i]);
            x1 = x1.max(x[i]);
            y0 = y0.min(y[i]);
            y1 = y1.max(y[i]);
        }
        let nt = (t.len() / 3) as f64;
        let c = (((x1 - x0) * (y1 - y0)).max(1.0) / nt.max(1.0)).sqrt() * 2.0;
        let c = c.max(1.0);
        let nx = ((x1 - x0) / c).ceil() as i64 + 1;
        let ny = ((y1 - y0) / c).ceil() as i64 + 1;
        let mut b: HashMap<i64, Vec<usize>> = HashMap::new();
        for k in (0..t.len()).step_by(3) {
            let v = [t[k] as usize, t[k + 1] as usize, t[k + 2] as usize];
            let mn = |q: &Vec<f64>| q[v[0]].min(q[v[1]]).min(q[v[2]]);
            let mx = |q: &Vec<f64>| q[v[0]].max(q[v[1]]).max(q[v[2]]);
            let (i0, i1) = (((mn(x) - x0) / c).floor() as i64, ((mx(x) - x0) / c).floor() as i64);
            let (j0, j1) = (((mn(y) - y0) / c).floor() as i64, ((mx(y) - y0) / c).floor() as i64);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    b.entry(j * nx + i).or_default().push(k);
                }
            }
        }
        Cakupan { tin, x0, y0, c, nx, ny, b }
    }

    /// `diTin(s, E, N)`
    pub fn berisi(&self, e: f64, n: f64) -> bool {
        let i = ((e - self.x0) / self.c).floor();
        let j = ((n - self.y0) / self.c).floor();
        if !(i >= 0.0 && j >= 0.0 && i < self.nx as f64 && j < self.ny as f64) {
            return false;
        }
        let Some(l) = self.b.get(&(j as i64 * self.nx + i as i64)) else { return false };
        let (x, y, t) = (&self.tin.x, &self.tin.y, &self.tin.t);
        for &k in l {
            let (a, b, d) = (t[k] as usize, t[k + 1] as usize, t[k + 2] as usize);
            let d1 = (x[b] - x[a]) * (n - y[a]) - (y[b] - y[a]) * (e - x[a]);
            let d2 = (x[d] - x[b]) * (n - y[b]) - (y[d] - y[b]) * (e - x[b]);
            let d3 = (x[a] - x[d]) * (n - y[d]) - (y[a] - y[d]) * (e - x[d]);
            let tol = 1e-9;
            if (d1 >= -tol && d2 >= -tol && d3 >= -tol) || (d1 <= tol && d2 <= tol && d3 <= tol) {
                return true;
            }
        }
        false
    }
}

fn cakup(s: &[&Cakupan], e: f64, n: f64) -> bool {
    s.iter().any(|c| c.berisi(e, n))
}

/// Statistik per sumber (urutan lama → baru).
#[derive(Debug, Clone, PartialEq)]
pub struct Stat {
    pub nm: String,
    pub dipakai: usize,
    pub dibuang: usize,
}

pub struct Gabungan {
    pub garis: Vec<Vec<[f64; 3]>>,
    pub tri: Vec<u32>,
    pub st: Vec<Stat>,
}

/// `sfGabung(list, {buf})`: `list` urut lama → baru. `origin` = titik acuan project (Delaunay).
/// Sumber tanpa TIN (kurang dari 3 titik) tidak memberi cakupan, seperti `s.tin` kosong di HTML.
pub fn gabung(list: &[&Permukaan], buf: f64, origin: [f64; 3]) -> Result<Gabungan> {
    let cak: Vec<Option<Cakupan>> = list.iter().map(|s| tin(s, origin).ok().map(Cakupan::dari)).collect();
    let mut l: Vec<Vec<[f64; 3]>> = Vec::new();
    let mut st = Vec::new();
    for k in (0..list.len()).rev() {
        let baru: Vec<&Cakupan> = cak[k + 1..].iter().flatten().collect();
        let ada_baru = k + 1 < list.len();
        let (mut n, mut b) = (0, 0);
        for g in &list[k].garis {
            let mut run: Vec<[f64; 3]> = Vec::new();
            for q in g {
                let mut kena = false;
                if ada_baru {
                    kena = cakup(&baru, q[0], q[1]);
                    if !kena && buf > 0.0 {
                        for a in 0..8 {
                            if kena {
                                break;
                            }
                            let t = a as f64 * std::f64::consts::PI / 4.0;
                            kena = cakup(&baru, q[0] + t.cos() * buf, q[1] + t.sin() * buf);
                        }
                    }
                }
                if kena {
                    b += 1;
                    if !run.is_empty() {
                        l.push(std::mem::take(&mut run));
                    }
                } else {
                    run.push(*q);
                    n += 1;
                }
            }
            if !run.is_empty() {
                l.push(run);
            }
        }
        st.push(Stat { nm: list[k].nm.clone(), dipakai: n, dibuang: b });
    }
    st.reverse();
    let tmp = Permukaan {
        nm: String::new(),
        jenis: JenisPermukaan::Topo,
        on: true,
        warna: [0; 3],
        opasitas: 1.0,
        warna_elev: false,
        max_e: 0.0,
        max_em: None,
        kt: None,
        tri: None,
        garis: l,
        baru: None,
    };
    let t = tin(&tmp, origin)?;
    let semua: Vec<&Cakupan> = cak.iter().flatten().collect();
    let mut tri = Vec::new();
    for k in (0..t.t.len()).step_by(3) {
        let (a, b, c) = (t.t[k] as usize, t.t[k + 1] as usize, t.t[k + 2] as usize);
        let cx = (t.x[a] + t.x[b] + t.x[c]) / 3.0;
        let cy = (t.y[a] + t.y[b] + t.y[c]) / 3.0;
        if cakup(&semua, cx, cy) {
            tri.extend([t.t[k], t.t[k + 1], t.t[k + 2]]);
        }
    }
    Ok(Gabungan { garis: tmp.garis, tri, st })
}
