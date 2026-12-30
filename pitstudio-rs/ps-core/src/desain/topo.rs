//! Mode Batas topo (`BASE.mode = "topo"`, tahap 8e-2): proyeksi batas mengikuti topografi (a9 `makeProj` / `topoStart`).
//! `BASE.src3` (hanya dari digitasi di sesi, tidak tersimpan di
//! .pit.json) tidak dipakai — batas di-drape dari `BASE.src`.
use super::Poli;
use super::bangkit::Mesin;
use super::halus::densify;
use super::jalan::orient_all;
use super::klip::{self, CS, c_area, c_clean};
use crate::clipper::{self, ClipperOffset, EndType, JoinType, Paths, PolyFillType};
use indexmap::IndexMap;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type P3 = [f64; 3];

/// `makeProj(src3)` → fungsi `proj(z, toe)` dengan cache per cm
pub(crate) struct Proyeksi {
    ring: Vec<P3>,
    /// azimut / zona: titik `ring` tanpa z dan acuan arah dinding (batas)
    az: Option<(Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>)>,
    bp: Paths,
    cache: RefCell<HashMap<(i64, bool), Poli>>,
    /// `batuan` per RL
    batu: RefCell<HashMap<(i64, bool), Rc<Paths>>>,
    /// titik batas tertinggi
    zmx: f64,
    /// `__BOXY`: semua dinding dari satu RL acuan (`zmx`)
    pub(crate) kotak: bool,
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
            .collect::<Vec<P3>>();
        let bp = c_clean(&clipper::simplify_polygons(&vec![self.kl.to_c(src3)], PolyFillType::NonZero).unwrap_or_default(), 0.0);
        let az = (self.az_aktif() && !self.k.kotak).then(|| (ring.iter().map(|p: &P3| [p[0], p[1]]).collect(), self.kl.cincin_luar(&bp)));
        Proyeksi { ring, az, bp, cache: Default::default(), batu: Default::default(), zmx, kotak: self.k.kotak }
    }
    /// lebar berm di RL `z` (0 bila bukan RL berm)
    fn lebar_berm(&self, z: f64) -> f64 {
        let p = self.p_b(&self.prm_at(z + 0.01), z);
        if self.is_berm(z, self.k.base.z, &p) { p.b } else { 0.0 }
    }
    /// jarak muka / berm per ruas batas; None = seragam
    fn az_batas(&self, pr: &Proyeksi, zz: f64, which_a: bool, h: f64, dflt: f64) -> Option<Vec<f64>> {
        pr.az.as_ref().map(|(t, acu)| self.az_cincin(t, acu, zz, which_a, h, dflt))
    }
    /// batuan digeser ke dalam pit dengan jarak per arah dinding
    fn off_batu(&self, p: &Paths, acu: &[Vec<[f64; 2]>], zz: f64, which_a: bool, h: f64, dflt: f64) -> Paths {
        let pf = self.az_profil(p, acu, zz, which_a, h, dflt);
        let k0 = self.kl.cor.get();
        self.kl.cor.set(klip::Sudut::Round);
        let mut u = self.az_pita(&pf, 0.0);
        self.kl.cor.set(k0);
        u.extend(p.iter().cloned());
        clipper::execute(clipper::ClipType::Union, &u, &Vec::new(), PolyFillType::NonZero, PolyFillType::NonZero).unwrap_or_default()
    }
    /// pita selebar `r(RL bibir)` di kedua sisi batas; ruas dengan `r` ≤ 0,05 m dilewati. RL bibir tiap ruas dibulatkan 0,1 m
    /// (bukan jaraknya): selisih jarak antar-RL tetap persis = sudut muka rencana
    /// `r(RL bibir, indeks ruas)`
    fn pita(&self, pr: &Proyeksi, r: &dyn Fn(f64, usize) -> f64) -> Paths {
        let mut grp: IndexMap<i64, (f64, Vec<Vec<P3>>)> = IndexMap::new();
        let mut cur = None;
        for (i, w) in pr.ring.windows(2).enumerate() {
            let d = r(klip::js_round((w[0][2] + w[1][2]) * 5.0) / 10.0, i);
            if d <= 0.05 {
                cur = None;
                continue;
            }
            let k = klip::js_round(d * 1e4) as i64;
            let l = &mut grp.entry(k).or_insert((d, Vec::new())).1;
            // polyline dipotong pendek (maks 60 titik): polyline yang menutup sendiri membuat offset terbalik
            match l.last_mut() {
                Some(x) if cur == Some(k) && x.len() < 60 => x.push(w[1]),
                _ => l.push(vec![w[0], w[1]]),
            }
            cur = Some(k);
        }
        let mut u: Paths = Vec::new();
        for (d, l) in grp.values() {
            let mut co = ClipperOffset::new(2.0, 0.02 * CS);
            let ps: Paths = l.iter().map(|x| self.kl.to_c(x)).collect();
            co.add_paths(&ps, JoinType::Round, EndType::OpenRound);
            u.extend(co.execute(d * CS).unwrap_or_default());
        }
        orient_all(&u)
    }
    /// Batuan yang harus tersisa di RL z di bawah bibir yang lebih tinggi (cincin luar + lubang). RL bench dan berm pit tetap (RL acuan +
    /// kelipatan H), jadi batuan RL z = batuan RL z + H digeser satu muka bench (+ berm) ∪ pita bibir yang muncul di antara keduanya.
    /// `toe` = tepi luar berm di RL z, selain itu tepi dalamnya (crest bench di bawahnya).
    fn batuan(&self, pr: &Proyeksi, z: f64, toe: bool) -> Rc<Paths> {
        if z >= pr.zmx {
            return Rc::default();
        }
        let k = (klip::js_round(z * 100.0) as i64, toe);
        if let Some(v) = pr.batu.borrow().get(&k) {
            return v.clone();
        }
        let (h, a) = (self.prm_at(z - 0.01).h, self.prm_at(z + 0.01).a);
        let b = if toe { 0.0 } else { self.lebar_berm(z) };
        let atas = self.batuan(pr, z + h, false);
        // lereng menurut azimut / zona: muka dan berm per ruas batas
        let bd = self.prm_at(z + 0.01).b;
        let (va, vb) = (self.az_batas(pr, z + 0.01, true, h, a), self.az_batas(pr, z - 0.01, false, h, bd));
        let ada_b = b > 0.0;
        let mut u = self.pita(pr, &|zt, i| {
            let n = (zt - z) / h;
            if n > 1e-6 && n <= 1.0 + 1e-6 { (if ada_b { vb.as_ref().map_or(b, |v| v[i]) } else { 0.0 }) + n * va.as_ref().map_or(a, |v| v[i]) } else { 0.0 }
        });
        if let (false, Some((_, acu))) = (atas.is_empty(), &pr.az) {
            let mut q = self.off_batu(&atas, acu, z + 0.01, true, h, a);
            if ada_b {
                q = self.off_batu(&q, acu, z - 0.01, false, h, bd);
            }
            u.extend(q);
        } else if !atas.is_empty() {
            let mut co = ClipperOffset::new(2.0, 0.02 * CS);
            co.add_paths(&atas, JoinType::Round, EndType::ClosedPolygon);
            u.extend(co.execute((a + b) * CS).unwrap_or_default());
        }
        let v = clipper::execute(clipper::ClipType::Union, &u, &Vec::new(), PolyFillType::NonZero, PolyFillType::NonZero).unwrap_or_default();
        let v = Rc::new(clipper::clean_polygons(&v, 0.01 * CS));
        pr.batu.borrow_mut().insert(k, v.clone());
        v
    }
    /// `proj(z, toe)`: isi pit di RL z menurut batas = (batas − batuan) ∪ pita ke luar. Bibir di bawah RL z (udara): muka bench diteruskan
    /// ke luar batas, paling jauh satu bench, supaya muka itu lewat tepat di bibir dengan sudut rencana.
    pub(crate) fn proj_at(&self, pr: &Proyeksi, z: f64, toe: bool) -> Poli {
        let k = (klip::js_round(z * 100.0) as i64, toe);
        if let Some(v) = pr.cache.borrow().get(&k) {
            return v.clone();
        }
        let p = self.prm_at(z - 0.01);
        let s = if pr.kotak {
            // runcing: semua dinding diproyeksikan dari satu RL acuan (titik batas tertinggi) → garis bench lurus dan sejajar
            let mut dd = ((pr.zmx - z) / p.h).clamp(-1.0, 0.0) * p.a;
            let mut q = z;
            while pr.zmx - q > 1e-6 {
                dd += if toe && q == z { 0.0 } else { self.lebar_berm(q) } + ((pr.zmx - q) / p.h).min(1.0) * self.prm_at(q + 0.01).a;
                q += p.h;
            }
            let k0 = self.kl.cor.get();
            self.kl.cor.set(klip::Sudut::Miter);
            let s = if dd.abs() > 0.05 { self.kl.c_off(&pr.bp, -dd) } else { pr.bp.clone() };
            self.kl.cor.set(k0);
            Rc::new(c_clean(&s, 2.0))
        } else {
            let u = self.batuan(pr, z, toe);
            let va = self.az_batas(pr, z - 0.01, true, p.h, p.a);
            let l = self.pita(pr, &|zt, i| ((z - zt) / p.h).min(1.0) * va.as_ref().map_or(p.a, |v| v[i]));
            let mut s = if !u.is_empty() { self.kl.c_diff(&pr.bp, &u) } else { pr.bp.clone() };
            if !l.is_empty() {
                s = self.kl.c_union(&s, &self.kl.c_diff(&l, &pr.bp));
            }
            self.tidy(&Rc::new(s))
        };
        pr.cache.borrow_mut().insert(k, s.clone());
        s
    }
    /// `topoStart()`: RL teratas = kelipatan tinggi bench di atas elevasi tertinggi batas (dibatasi RL atas isian)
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
        let mut z = zr + ((zmx - zr) / h - 1e-6).ceil() * h;
        let za = self.a_top();
        if za.is_finite() && za < z {
            z = zr + ((za - zr) / h + 1e-6).floor() * h;
        }
        let proj = self.make_proj(&src.iter().map(|p| [p[0], p[1], if p[2].is_finite() { p[2] } else { zmx }]).collect::<Vec<_>>());
        let mut c = self.proj_at(&proj, z, false);
        let mut g = 0;
        let luas = |c: &Paths| c.iter().fold(0.0, |s, r| s + c_area(r).max(0.0));
        while c.is_empty() || luas(&c) < 50.0 {
            let lanjut = g < 60;
            g += 1;
            if !lanjut {
                break;
            }
            z -= h;
            c = self.proj_at(&proj, z, false);
        }
        AwalTopo { z, c, proj }
    }
}
