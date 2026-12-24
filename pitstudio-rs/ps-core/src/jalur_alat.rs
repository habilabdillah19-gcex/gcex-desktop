//! Letak alat pada hasil "Tarik jalur alat": excavator & dump truck tiap jam (a31 `schPaint`) dan DT bolak-balik di jalur
//! angkut (`schAnimStep`, 1 menit siklus = 1 detik tampilan). Sudut = radian dari sumbu X ke arah +Y.

use crate::jalur::{Simulasi, Tugas, atau, ruas};
use crate::tin::js_hypot;
use std::f64::consts::PI;

type P3 = [f64; 3];

/// alat satu armada pada satu jam
#[derive(Clone, Debug)]
pub struct Letak {
    /// indeks armada & tugas pertamanya
    pub armada: usize,
    pub tugas: usize,
    /// panjang badan excavator (m)
    pub l: f64,
    /// [x, y, z, sudut]
    pub ex: Vec<[f64; 4]>,
    /// DT yang menunggu di samping excavator (tanpa jalur angkut)
    pub dt: Vec<[f64; 4]>,
    /// titik muat DT yang memakai jalur angkut
    pub muat: Vec<P3>,
}

/// satu DT di jalur angkut
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dt {
    pub p: P3,
    pub sudut: f64,
    pub isi: bool,
    pub jungkit: f64,
    /// panjang badan (m)
    pub l: f64,
}

/// panjang badan DT dari muatannya
pub fn panjang_dt(t: &Tugas) -> f64 {
    2.2 * t.hp.max(5.0).cbrt()
}

impl Simulasi {
    /// letak alat sesudah jam `p`; `s` = permukaan jam itu (`permukaan(Some(p))`)
    pub fn letak(&self, p: usize, s: &[f32], tugas: &[Tugas]) -> Vec<Letak> {
        let g = &self.g;
        let mut out = Vec::new();
        for (ti, a) in self.ts.iter().enumerate() {
            let Some(c) = (0..=p).rev().find_map(|q| self.ps[q][ti]) else { continue };
            if a.done.is_some_and(|d| p as f64 > d as f64 + self.jam) {
                continue;
            }
            let (x0, y0) = (g.cx[c], g.cy[c]);
            let Some(&t0) = a.tugas.first() else { continue };
            // tugas terdekat menentukan arah gerak & jalur angkut
            let mut dekat = (t0, f64::INFINITY);
            for &i in a.tugas.iter().filter(|_| a.garis) {
                let d = ruas(&tugas[i].pts, x0, y0, false).0;
                if d < dekat.1 {
                    dekat = (i, d);
                }
            }
            let (t, u) = (&tugas[dekat.0], &tugas[t0]);
            let (mut dx, mut dy) = (1.0, 0.0);
            if t.jenis == "poly" {
                (dx, dy) = ((atau(t.adv, 0.0) * PI / 180.0).sin(), (atau(t.adv, 0.0) * PI / 180.0).cos());
            } else {
                let mut bd = 1e18;
                for w in t.pts.windows(2) {
                    let r = ruas(w, x0, y0, false).0;
                    if r < bd {
                        bd = r;
                        let l = atau(js_hypot(w[1][0] - w[0][0], w[1][1] - w[0][1]), 1.0);
                        (dx, dy) = ((w[1][0] - w[0][0]) / l, (w[1][1] - w[0][1]) / l);
                    }
                }
                // per lapis bolak-balik
                if t.pm != "lantai" && ((s[c] as f64 + 1e-3) / g.h).floor() as i64 & 1 == 1 {
                    (dx, dy) = (-dx, -dy);
                }
            }
            let (lx, ly) = (-dy, dx);
            let l = 4.0 * ((if u.pm2 == "bkt" { u.bkt } else { 2.0 }).max(0.3) / 0.9).cbrt();
            let n = u.nu.trunc().clamp(1.0, 4.0) as usize;
            let z_di = |x: f64, y: f64| g.kotak(x, y).map(|k| s[k] as f64).filter(|z| z.is_finite());
            let mut o = Letak { armada: ti, tugas: t0, l, ex: Vec::new(), dt: Vec::new(), muat: Vec::new() };
            for i in 0..n {
                let geser = (i as f64 - (n as f64 - 1.0) / 2.0) * l * 3.4;
                let (x, y) = (x0 - dx * l * 0.95 + lx * geser, y0 - dy * l * 0.95 + ly * geser);
                let sc = s[c] as f64;
                let z = z_di(x, y).unwrap_or(sc).max(sc);
                o.ex.push([x, y, z + 0.05, dy.atan2(dx)]);
                if !u.hl {
                    continue;
                }
                let (tx, ty) = (x - dx * l * 0.35 + lx * l * 1.35, y - dy * l * 0.35 + ly * l * 1.35);
                if t.hl && t.hr.is_some() {
                    o.muat.push([tx, ty, z]);
                } else {
                    o.dt.push([tx, ty, z_di(tx, ty).unwrap_or(z).max(z - 0.5) + 0.05, (-dy).atan2(-dx)]);
                }
            }
            out.push(o);
        }
        out
    }

    /// DT di jalur angkut pada detik tampilan `dtk`
    pub fn dt_angkut(&self, p: usize, letak: &[Letak], tugas: &[Tugas], dtk: f64, topo: &dyn Fn(f64, f64) -> f64) -> Vec<Dt> {
        let mut out = Vec::new();
        for a in letak.iter().filter(|a| !a.muat.is_empty()) {
            let t = &tugas[a.tugas];
            let (Some(hr), Some(h)) = (t.hr.as_ref().filter(|_| t.hl), (0..=p).rev().find_map(|q| self.hd[q][a.armada])) else { continue };
            let n = h.need.min(30.0) as usize;
            let rute: Vec<P3> = hr.iter().map(|q| [q[0], q[1], Some(topo(q[0], q[1])).filter(|z| z.is_finite()).unwrap_or(q[2])]).collect();
            let (ts, td, l) = (atau(t.ts, 0.0), atau(t.td, 0.0), panjang_dt(t));
            for j in 0..n {
                let mut q = vec![a.muat[j % a.muat.len()]];
                q.extend(&rute);
                let mut d = vec![0.0];
                for w in q.windows(2) {
                    d.push(d[d.len() - 1] + js_hypot(w[1][0] - w[0][0], w[1][1] - w[0][1]));
                }
                let ll = atau(d[d.len() - 1], 1.0);
                let (hl, rt) = (ll / 1000.0 / t.vl.max(1.0) * 60.0, ll / 1000.0 / t.ve.max(1.0) * 60.0);
                let ct = h.lt + ts + hl + td + rt;
                let tm = ((dtk / ct + j as f64 / n as f64) % 1.0) * ct;
                let di = |x: f64| {
                    let i = (1..d.len() - 1).find(|&i| d[i] >= x).unwrap_or(d.len() - 1);
                    let (a, b) = (q[i - 1], q[i]);
                    let f = ((x - d[i - 1]) / (d[i] - d[i - 1]).max(1e-6)).clamp(0.0, 1.0);
                    ([0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * f), (b[1] - a[1]).atan2(b[0] - a[0]))
                };
                let (t2, t3) = (ts + h.lt, ts + h.lt + hl);
                let t4 = t3 + td;
                // manuver & muat → angkut isi → dump → kembali kosong
                let ((c, s), isi, jungkit) = if tm < t2 {
                    let (c, s) = di(0.0);
                    ((c, s + PI), tm >= ts && tm > ts + h.lt * 0.4, 0.0)
                } else if tm < t3 {
                    (di((tm - t2) / hl * ll), true, 0.0)
                } else if tm < t4 {
                    (di(ll), tm < t3 + td * 0.5, ((tm - t3) / atau(td, 1.0) * PI).sin() * 0.7)
                } else {
                    let (c, s) = di(ll - (tm - t4) / rt * ll);
                    ((c, s + PI), false, 0.0)
                };
                out.push(Dt { p: [c[0], c[1], c[2] + 0.05], sudut: s, isi, jungkit, l });
            }
        }
        out
    }
}
