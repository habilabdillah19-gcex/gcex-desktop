//! Mode Batas topo (`BASE.mode = "topo"`, tahap 8e-2): proyeksi batas mengikuti topografi (a9 `makeProj` / `topoStart`).
//! `BASE.src3` (hanya dari digitasi di sesi, tidak tersimpan di
//! .pit.json) tidak dipakai — batas di-drape dari `BASE.src`.
use super::Poli;
use super::bangkit::Mesin;
use super::halus::densify;
use super::jalan::{orient_all, proj_dist};
use super::klip::{self, CS, c_area, c_clean};
use crate::clipper::{self, ClipperOffset, EndType, JoinType, Paths, PolyFillType};
use indexmap::IndexMap;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type P3 = [f64; 3];

/// `makeProj(src3)` → fungsi `proj(z)` dengan cache per cm
pub(crate) struct Proyeksi {
    ring: Vec<P3>,
    bp: Paths,
    cache: RefCell<HashMap<i64, Poli>>,
    /// `__BOXY`: RL acuan tunggal (titik batas tertinggi)
    acuan: Option<f64>,
}

/// `topoStart()`
pub(crate) struct AwalTopo {
    pub z: f64,
    pub c: Poli,
    pub proj: Proyeksi,
}

impl Mesin<'_> {
    /// `makeProj(src3)`: batas − pita offset bulat sepanjang batas, lebar pita = jarak horizontal lereng dari topo titik itu ke RL z
    pub(crate) fn make_proj(&self, src3: &[P3]) -> Proyeksi {
        let mut zmx = -1e9f64;
        for p in src3 {
            if p[2].is_finite() {
                zmx = zmx.max(p[2]);
            }
        }
        let mut s = src3.to_vec();
        s.push(src3[0]);
        let ring = densify(&s, 1.5)
            .into_iter()
            .map(|p| {
                let t = self.topo_z(p[0], p[1]);
                [p[0], p[1], if t.is_finite() { t } else { zmx }]
            })
            .collect();
        let bp = c_clean(&clipper::simplify_polygons(&vec![self.kl.to_c(src3)], PolyFillType::NonZero).unwrap_or_default(), 0.0);
        Proyeksi { ring, bp, cache: RefCell::new(HashMap::new()), acuan: self.k.kotak.then_some(zmx) }
    }
    /// `proj(z)`
    pub(crate) fn proj_at(&self, pr: &Proyeksi, z: f64) -> Poli {
        let k = klip::js_round(z * 100.0) as i64;
        if let Some(v) = pr.cache.borrow().get(&k) {
            return v.clone();
        }
        let p = self.prm_at(z);
        if let Some(zmx) = pr.acuan {
            // runcing: semua dinding diproyeksikan dari satu RL acuan → garis bench lurus dan sejajar
            let dd = proj_dist(zmx - z, &p);
            let k0 = self.kl.cor.get();
            self.kl.cor.set(klip::Sudut::Miter);
            let s = if dd > 0.05 { self.kl.c_off(&pr.bp, -dd) } else { pr.bp.clone() };
            self.kl.cor.set(k0);
            let s = Rc::new(c_clean(&s, 2.0));
            pr.cache.borrow_mut().insert(k, s.clone());
            return s;
        }
        let st = 0.5;
        let rr: Vec<f64> = pr.ring.iter().map(|q| proj_dist(q[2] - z, &p)).collect();
        let mut grp: IndexMap<i64, Vec<Vec<P3>>> = IndexMap::new();
        let mut cur: Option<(i64, usize)> = None;
        for i in 1..pr.ring.len() {
            let r = rr[i - 1].min(rr[i]);
            if r <= 0.05 {
                cur = None;
                continue;
            }
            let b = (r / st).floor() as i64;
            match cur {
                Some((cb, ix)) if cb == b && grp[&b][ix].len() < 60 => grp.get_mut(&b).unwrap()[ix].push(pr.ring[i]),
                _ => {
                    // polyline dipotong pendek (maks 60 titik): polyline yang menutup sendiri membuat offset terbalik
                    let l = grp.entry(b).or_default();
                    l.push(vec![pr.ring[i - 1], pr.ring[i]]);
                    cur = Some((b, l.len() - 1));
                }
            }
        }
        let mut u: Paths = Vec::new();
        for (b, l) in &grp {
            let mut co = ClipperOffset::new(2.0, 0.1 * CS);
            let ps: Paths = l.iter().map(|x| self.kl.to_c(x)).collect();
            co.add_paths(&ps, JoinType::Round, EndType::OpenRound);
            u.extend(co.execute((*b as f64 * st).max(st * 0.5) * CS).unwrap_or_default());
        }
        let s = if !u.is_empty() { self.kl.c_diff(&pr.bp, &orient_all(&u)) } else { pr.bp.clone() };
        let s = self.tidy(&Rc::new(s));
        pr.cache.borrow_mut().insert(k, s.clone());
        s
    }
    /// `topoStart()`: RL teratas = kelipatan tinggi bench di bawah elevasi tertinggi batas (dibatasi RL atas isian)
    pub(crate) fn topo_start(&self) -> AwalTopo {
        let b = &self.k.base;
        let src: Vec<P3> = b.batas_topo().iter().map(|p| [p[0], p[1], self.topo_z(p[0], p[1])]).collect();
        let mut zmx = -1e9f64;
        for p in &src {
            if p[2].is_finite() {
                zmx = zmx.max(p[2]);
            }
        }
        let h = self.pn_h();
        let zr = if b.z.is_finite() { b.z } else { 0.0 };
        let mut z = zr + ((zmx - zr) / h).floor() * h;
        let za = self.a_top();
        if za.is_finite() && za < z {
            z = zr + ((za - zr) / h + 1e-6).floor() * h;
        }
        let proj = self.make_proj(&src.iter().map(|p| [p[0], p[1], if p[2].is_finite() { p[2] } else { zmx }]).collect::<Vec<_>>());
        let mut c = self.proj_at(&proj, z);
        let mut g = 0;
        let luas = |c: &Paths| c.iter().fold(0.0, |s, r| s + c_area(r).max(0.0));
        while c.is_empty() || luas(&c) < 50.0 {
            let lanjut = g < 60;
            g += 1;
            if !lanjut {
                break;
            }
            z -= h;
            c = self.proj_at(&proj, z);
        }
        AwalTopo { z, c, proj }
    }
}
