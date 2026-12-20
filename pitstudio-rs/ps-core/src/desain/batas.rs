//! Batas pit final untuk staging (tahap 10) — port persis Pit Studio HTML 0.1.39 `a8_stage.js`: `FIN` dari string pit final
//! tersimpan (`finFromL` ← `pj.fin.L`, `oldS` a6), level RL (`addLv`), tapak (`footOf` string lama), penampang raster
//! permukaan final (`rasSec`), batas per RL (`limAt`, termasuk level bertambal `cum`) dan penjepit `finClamp`.
//! Cache JS (`FIN.rc`, `FIN.rs`, `FIN.cum`) direplikasi dengan kunci yang sama: hasil bergantung urutan panggilan
//! (dua RL yang membulat ke kunci sama memakai hasil pertama), persis seperti HTML.
//! Belum diport (dicatat, bukan diam-diam): `ktRestore` (a92, cincin string bench yang ditutup lurus di udara dipulihkan
//! mengikuti cincin acuan) dan `ktFootRings` (string bench terbuka ditutup mengikuti kontur topo) — keduanya tidak
//! mengubah apa pun bila string pit final berasal dari *Buat pit* (fixture `data/stage`); mode kotak `__BOXY` (a12 plan).
//! Catatan uji: `footP` hanya dipakai `limAt` bila raster final tidak ada (tidak terjadi lewat `finFromL`), sehingga
//! mutasi koridor tepi jalan di `foot_old` tidak terlihat oleh uji paritas.
use super::bangkit::Mesin;
use super::klip::{Sudut, c_area, c_clean, hypot, in_poly};
use crate::clipper::{self, ClipType, Paths};
use crate::tin_pit::{self, Grid};
use std::cell::RefCell;
use std::collections::HashMap;

/// string lama (`oldS`): `t = "old"`
#[derive(Clone, Debug)]
pub(crate) struct OldS {
    pub z: f64,
    pub pts: Vec<[f64; 3]>,
    pub flat: bool,
    pub pure: bool,
    pub closed: bool,
    pub area: f64,
}

/// `ringArea(pts)` a6 (|luas|, tanpa sisi penutup)
fn ring_area(p: &[[f64; 3]]) -> f64 {
    let mut a = 0.0;
    for i in 0..p.len().saturating_sub(1) {
        a += p[i][0] * p[i + 1][1] - p[i + 1][0] * p[i][1];
    }
    (a / 2.0).abs()
}

/// `oldS(L)` a6 (tanpa pembungkus ktRestore a92)
pub(crate) fn old_s(l: &[Vec<[f64; 3]>]) -> Vec<OldS> {
    l.iter()
        .map(|l| {
            // Map JS: urutan sisip; kunci dengan hitungan terbanyak pertama yang menang
            let mut cnt: Vec<(i64, usize)> = Vec::new();
            for p in l {
                let k = super::klip::js_round(p[2] * 10.0) as i64;
                match cnt.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.1 += 1,
                    None => cnt.push((k, 1)),
                }
            }
            let (mut km, mut bc) = (0i64, -1i64);
            for &(k, c) in &cnt {
                if c as i64 > bc {
                    bc = c as i64;
                    km = k;
                }
            }
            let zm = km as f64 / 10.0;
            let on = l.iter().filter(|p| (p[2] - zm).abs() < 0.3).count();
            let (mut z0, mut z1, mut zs) = (1e9f64, -1e9f64, 0.0);
            for p in l {
                z0 = z0.min(p[2]);
                z1 = z1.max(p[2]);
                zs += p[2];
            }
            let n = l.len();
            let closed = n > 3 && hypot(l[0][0] - l[n - 1][0], l[0][1] - l[n - 1][1]) < 0.5;
            let mut pts = l.clone();
            if closed {
                pts[n - 1] = pts[0];
            }
            let flat = n >= 3 && on as f64 / n as f64 >= 0.6;
            let pure = z1 - z0 < 0.25;
            let area = if closed { ring_area(&pts) } else { 0.0 };
            OldS { z: if flat { zm } else { zs / n as f64 }, pts, flat, pure, closed, area }
        })
        .collect()
}

/// `footOf(S)` untuk string lama: cincin tertutup + koridor 6 m tepi jalan terbuka (+ badan jalan berbentuk U).
/// `ktFootRings` tidak diport (lihat kepala modul).
pub(crate) fn foot_old(m: &Mesin, s: &[OldS]) -> Paths {
    let kl = &m.kl;
    let mut u: Paths = Vec::new();
    for q in s {
        if q.pts.len() < 4 {
            continue;
        }
        let (a, b) = (q.pts[0], q.pts[q.pts.len() - 1]);
        if hypot(a[0] - b[0], a[1] - b[1]) > 0.5 {
            continue;
        }
        let c = vec![kl.to_c(&q.pts)];
        u = if !u.is_empty() { kl.c_union(&u, &c) } else { c_clean(&kl.simplify(&c), 0.0) };
    }
    if !u.is_empty() {
        for q in s {
            if q.flat || q.pts.len() < 2 {
                continue;
            }
            let (a, b) = (q.pts[0], q.pts[q.pts.len() - 1]);
            let d = hypot(a[0] - b[0], a[1] - b[1]);
            if d <= 0.5 {
                continue;
            }
            let p2: Vec<[f64; 2]> = q.pts.iter().map(|p| [p[0], p[1]]).collect();
            let k0 = kl.cor.get();
            kl.cor.set(Sudut::Miter);
            let qq = kl.c_line_buf(&p2, 6.0);
            kl.cor.set(k0);
            if !qq.is_empty() {
                u = kl.c_union(&u, &qq);
            }
            if q.pts.len() >= 4 && d <= 25.0 {
                let p2c = c_clean(&kl.simplify(&vec![kl.to_c(&p2)]), 20.0);
                if !p2c.is_empty() {
                    u = kl.c_union(&u, &p2c);
                }
            }
        }
    }
    u
}

/// satu level RL pit final: `P` = toe / irisan atas, `C` = crest / irisan bawah
#[derive(Clone, Debug)]
pub struct Lv {
    pub z: f64,
    pub p: Paths,
    pub c: Paths,
}

/// objek `FIN`
pub struct Fin {
    /// string pit final (`t: "fin"`)
    pub s: Vec<(f64, Vec<[f64; 3]>)>,
    pub lv: Vec<Lv>,
    pub foot_p: Paths,
    pub zmin: f64,
    pub zmax: f64,
    /// raster permukaan final (`FIN.rg.G`, tinFrom(L,30) + gridOf 1 m)
    pub g: Option<Grid>,
    rc: RefCell<HashMap<i64, Paths>>,
    rs: RefCell<HashMap<String, Paths>>,
    cum: RefCell<HashMap<String, Paths>>,
    /// `FIN.hits` (RL yang menempel / dipotong pit final)
    pub hits: RefCell<Vec<f64>>,
}

/// `addLv(m,z,P,kind)` (Map JS: kunci round(z*100))
fn add_lv(m: &Mesin, lv: &mut Vec<(i64, Paths, Paths)>, z: f64, p: &Paths, kind: &str) {
    if p.is_empty() {
        return;
    }
    let k = super::klip::js_round(z * 100.0) as i64;
    let i = match lv.iter().position(|e| e.0 == k) {
        Some(i) => i,
        None => {
            lv.push((k, Vec::new(), Vec::new()));
            lv.len() - 1
        }
    };
    let kl = &m.kl;
    if kind != "C" {
        lv[i].1 = if !lv[i].1.is_empty() { kl.c_union(&lv[i].1, p) } else { p.clone() };
    }
    if kind != "T" {
        lv[i].2 = if !lv[i].2.is_empty() { kl.c_union(&lv[i].2, p) } else { p.clone() };
    }
}

impl Fin {
    /// `finFromL(L, nm)` → `finBuild`
    pub(crate) fn dari_l(m: &Mesin, l: &[Vec<[f64; 3]>]) -> Fin {
        let kl = &m.kl;
        let s = old_s(l);
        let mut mp: Vec<(i64, Paths, Paths)> = Vec::new();
        let fl: Vec<&OldS> = s.iter().filter(|q| q.flat && q.pure && q.closed && q.area > 5.0).collect();
        for (si, q) in fl.iter().enumerate() {
            let p = c_clean(&kl.simplify(&vec![kl.to_c(&q.pts)]), 0.0);
            let inner = fl.iter().enumerate().any(|(qi, r)| qi != si && (r.z - q.z).abs() < 0.2 && r.area < q.area - 5.0 && in_poly([r.pts[0][0], r.pts[0][1]], &q.pts));
            add_lv(m, &mut mp, q.z, &p, if inner { "T" } else { "" });
        }
        for e in mp.iter_mut() {
            if e.1.is_empty() {
                e.1 = e.2.clone();
            }
        }
        let g = tin_pit::tin_from(l, 30.0, false, m.k.o).ok().map(|t| tin_pit::grid_of(&t, Some(1.0)));
        // finBuild
        let mut lv: Vec<Lv> = mp.into_iter().map(|(k, t, c)| Lv { z: k as f64 / 100.0, c: if !c.is_empty() { c } else { t.clone() }, p: t }).collect();
        lv.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap());
        let foot = foot_old(m, &s);
        let foot_p = if !foot.is_empty() {
            // footOf mengembalikan cincin dunia (ringOf) lalu toC lagi
            let rings: Paths = foot.iter().map(|r| kl.to_c(&kl.ring_of(r))).collect();
            c_clean(&kl.simplify(&rings), 0.0)
        } else {
            Vec::new()
        };
        let (zmin, zmax) = if lv.is_empty() { (f64::NAN, f64::NAN) } else { (lv[0].z, lv[lv.len() - 1].z) };
        Fin {
            s: s.iter().map(|q| (q.z, q.pts.clone())).collect(),
            lv,
            foot_p,
            zmin,
            zmax,
            g,
            rc: RefCell::new(HashMap::new()),
            rs: RefCell::new(HashMap::new()),
            cum: RefCell::new(HashMap::new()),
            hits: RefCell::new(Vec::new()),
        }
    }

    /// `rasSec(z)`: area sel raster dengan RL final ≤ z (dan di bawah topografi − 0,3 m)
    pub(crate) fn ras_sec(&self, m: &Mesin, z: f64) -> Paths {
        let k = super::klip::js_round(z * 100.0) as i64 * 2;
        if let Some(p) = self.rc.borrow().get(&k) {
            return p.clone();
        }
        let kl = &m.kl;
        let Some(gd) = self.g.as_ref() else { return Vec::new() };
        let ada_topo = m.ada_topo();
        let mut r: Paths = Vec::new();
        for j in 0..gd.ny {
            let mut i0: isize = -1;
            for i in 0..=gd.nx {
                let v = if i < gd.nx { gd.z[j * gd.nx + i] as f64 } else { f64::NAN };
                let mut ok = v <= z;
                if ok && ada_topo {
                    let tz = m.topo_z(gd.x0 + i as f64 * gd.cell, gd.y0 + j as f64 * gd.cell);
                    if tz.is_finite() && v > tz - 0.3 {
                        ok = false;
                    }
                }
                if ok && i0 < 0 {
                    i0 = i as isize;
                } else if !ok && i0 >= 0 {
                    let x0 = gd.x0 + (i0 as f64 - 0.5) * gd.cell;
                    let x1 = gd.x0 + (i as f64 - 0.5) * gd.cell;
                    let y0 = gd.y0 + (j as f64 - 0.5) * gd.cell;
                    let y1 = y0 + gd.cell;
                    r.push(kl.to_c(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]]));
                    i0 = -1;
                }
            }
        }
        let mut p = if !r.is_empty() { kl.c_bool(&r, &Vec::new(), ClipType::Union) } else { Vec::new() };
        let k0 = kl.cor.get();
        kl.cor.set(Sudut::Round);
        p = kl.c_off(&kl.c_off(&p, 2.0), -2.0);
        p = kl.c_off(&kl.c_off(&p, -2.0), 2.0);
        kl.cor.set(k0);
        p = c_clean(&clipper::clean_polygons(&p, 0.15 * super::klip::CS), 4.0);
        self.rc.borrow_mut().insert(k, p.clone());
        p
    }

    /// `limAt(z, kind)`: batas pit final pada RL z (`kind` "T" toe / "C" crest)
    pub(crate) fn lim_at(&self, m: &Mesin, z: f64, kind: &str) -> Paths {
        let kl = &m.kl;
        if self.g.is_some() && (z > self.zmax + 0.01 || !self.lv.iter().any(|l| (l.z - z).abs() < 0.02)) {
            let lr = self.ras_sec(m, if kind == "C" { z - 0.05 } else { z + 0.05 });
            if z > self.zmax + 0.01 {
                return lr;
            }
            let k = format!("{}{}", super::klip::js_round(z * 100.0), kind);
            if let Some(p) = self.rs.borrow().get(&k) {
                return p.clone();
            }
            let (mut bl, mut bu): (Option<&Lv>, Option<&Lv>) = (None, None);
            for l in &self.lv {
                if l.z < z - 0.02 {
                    bl = Some(l);
                } else if l.z > z + 0.02 && bu.is_none() {
                    bu = Some(l);
                }
            }
            let mut lp = lr;
            if let Some(u) = bu.filter(|u| !u.c.is_empty()) {
                let q = kl.c_inter(&lp, &u.c);
                if !q.is_empty() {
                    lp = q;
                }
            }
            if let Some(b) = bl.filter(|b| !b.p.is_empty()) {
                lp = kl.c_union(&lp, &b.p);
            }
            self.rs.borrow_mut().insert(k, lp.clone());
            return lp;
        }
        let mut bi: Option<usize> = None;
        for (i, l) in self.lv.iter().enumerate() {
            if l.z <= z + 0.01 {
                bi = Some(i);
            } else {
                break;
            }
        }
        let Some(i) = bi else { return Vec::new() };
        let b = &self.lv[i];
        if z > self.zmax + 0.01 && !self.foot_p.is_empty() {
            return self.foot_p.clone();
        }
        let tepat_c = kind == "C" && (b.z - z).abs() < 0.02;
        let out = if tepat_c { b.c.clone() } else { b.p.clone() };
        if self.g.is_none() {
            return out;
        }
        if i > 0 { self.cum(m, i, if tepat_c { "C" } else { "P" }) } else { out }
    }

    /// `cum(i, kd)` dalam limAt: level yang cincinnya tidak utuh ditambal level bawah + satu proyeksi muka bench
    fn cum(&self, m: &Mesin, i: usize, kd: &str) -> Paths {
        let key = format!("{i}{kd}");
        if let Some(p) = self.cum.borrow().get(&key) {
            return p.clone();
        }
        let kl = &m.kl;
        let a = |q: &Paths| q.iter().fold(0.0, |t, r| t + c_area(r).max(0.0));
        let l = &self.lv[i];
        let mut p = if kd == "C" { if !l.c.is_empty() { l.c.clone() } else { l.p.clone() } } else { l.p.clone() };
        if i > 0 {
            let lo = self.cum(m, i - 1, "P");
            if !lo.is_empty() && a(&kl.c_diff(&lo, &p)) > 25.0 {
                let mut lo2 = lo.clone();
                let pa = m.prm_at(l.z - 0.01);
                let g = kl.c_off(&lo, if pa.a == 0.0 || pa.a.is_nan() { 0.0 } else { pa.a });
                if !g.is_empty() {
                    lo2 = g;
                }
                p = if !p.is_empty() { kl.c_union(&p, &lo2) } else { lo2 };
            }
        }
        self.cum.borrow_mut().insert(key, p.clone());
        p
    }

    /// `finClamp()(P, z, kind)`; `snap` = jarak tangkap (`sfsnap`)
    pub(crate) fn clamp(&self, m: &Mesin, snap: f64, p: &Paths, z: f64, kind: &str) -> Paths {
        let kl = &m.kl;
        let d = snap.max(0.0);
        let l = self.lim_at(m, z, kind);
        if l.is_empty() {
            return Vec::new();
        }
        let a = kl.c_inter(p, &l);
        if a.is_empty() {
            return Vec::new();
        }
        let mut out = a.clone();
        let hit = |s: &Self| {
            let v = super::klip::js_round(z * 10.0) / 10.0;
            let mut h = s.hits.borrow_mut();
            if !h.contains(&v) {
                h.push(v);
            }
        };
        if d > 0.0 {
            let gap = kl.c_diff(&l, &a);
            if !gap.is_empty() {
                let open = kl.c_off(&kl.c_off(&gap, -d / 2.0), d / 2.0 + 0.05);
                let thin = if !open.is_empty() { kl.c_diff(&gap, &open) } else { gap };
                let ag = kl.c_off(&a, 0.3);
                let th: Paths = thin.into_iter().filter(|r| !kl.c_inter(&vec![r.clone()], &ag).is_empty()).collect();
                if !th.is_empty() {
                    out = kl.c_union(&a, &th);
                    hit(self);
                }
            }
        }
        let a0: f64 = p.iter().map(c_area).sum();
        let a1: f64 = a.iter().map(c_area).sum();
        if a0 - a1 > 2.0 {
            hit(self);
        }
        out
    }
    /// `finRoadStrings()`: string pit final yang miring (jalan)
    pub(crate) fn road_strings(&self) -> Vec<&Vec<[f64; 3]>> {
        self.s
            .iter()
            .filter(|(_, p)| {
                let (mut z0, mut z1) = (1e9f64, -1e9f64);
                for q in p {
                    z0 = z0.min(q[2]);
                    z1 = z1.max(q[2]);
                }
                z1 - z0 > 0.3 && p.len() > 1
            })
            .map(|(_, p)| p)
            .collect()
    }
}

/// hasil uji paritas FIN (koordinat Clipper)
pub struct FinUji {
    pub lv: Vec<Lv>,
    pub foot_p: Paths,
    pub zmin: f64,
    pub zmax: f64,
    pub grid: Option<(usize, usize, f64, f64, f64, Vec<f32>)>,
    pub lim: Vec<Paths>,
    pub ras: Vec<Paths>,
}

/// uji: bangun FIN dari L, lalu `limAt` (urutan sama dengan rekaman, cache segar) dan `rasSec`
pub fn uji_fin(k: &super::Konteks, l: &[Vec<[f64; 3]>], lim: &[(f64, &str)], ras: &[f64]) -> FinUji {
    let op = super::Opsi::default();
    let m = Mesin::new(k, &op);
    let f = Fin::dari_l(&m, l);
    let lim = lim.iter().map(|(z, kd)| f.lim_at(&m, *z, kd)).collect();
    let ras = ras.iter().map(|z| f.ras_sec(&m, *z)).collect();
    FinUji { grid: f.g.as_ref().map(|g| (g.nx, g.ny, g.x0, g.y0, g.cell, g.z.clone())), lv: f.lv, foot_p: f.foot_p, zmin: f.zmin, zmax: f.zmax, lim, ras }
}

