//! Batas pit final untuk staging (tahap 10) — port persis Pit Studio HTML 0.1.39 `a8_stage.js`: `FIN` dari string pit final
//! tersimpan (`finFromL` ← `pj.fin.L`, `oldS` a6), level RL (`addLv`), tapak (`footOf` string lama), penampang raster
//! permukaan final (`rasSec`), batas per RL (`limAt`, termasuk level bertambal `cum`) dan penjepit `finClamp`.
//! Cache JS (`FIN.rc`, `FIN.rs`, `FIN.cum`) direplikasi dengan kunci yang sama: hasil bergantung urutan panggilan
//! (dua RL yang membulat ke kunci sama memakai hasil pertama), persis seperti HTML.
//! `oldS` memakai `ktRestore` (a92) dan tapak memakai `ktFootRings` (`kt.rs`).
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

/// `oldS(L)` a6 mentah; dengan topografi pakai `Mesin::old_s` (+ ktRestore a92)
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

impl Mesin<'_> {
    /// `oldS(L)` lengkap dengan pembungkus a92: `ktRestore` bila ada topografi
    pub(crate) fn old_s(&self, l: &[Vec<[f64; 3]>]) -> Vec<OldS> {
        let mut s = old_s(l);
        if self.ada_topo() {
            super::kt::kt_restore(&self.kl, &mut s, &|e, n| self.topo_z(e, n));
        }
        s
    }
    /// bagian `footOf` a92: tapak + poligon bench terbuka (`ktFootRings`, dilonggarkan 2 m)
    pub(crate) fn foot_terbuka(&self, mut u: Paths, s: &[(f64, &[[f64; 3]])]) -> Paths {
        if !self.ada_topo() {
            return u;
        }
        let kl = &self.kl;
        for r in super::kt::kt_foot_rings(s, &|e, n| self.topo_z(e, n)) {
            let q = c_clean(&kl.simplify(&vec![kl.to_c(&r)]), 0.0);
            let k0 = kl.cor.get();
            kl.cor.set(Sudut::Miter);
            let q2 = kl.c_off(&q, 2.0);
            kl.cor.set(k0);
            if !q2.is_empty() {
                u = if u.is_empty() { q2 } else { kl.c_union(&u, &q2) };
            }
        }
        u
    }
}

/// `footOf(S)` untuk string lama: cincin tertutup + koridor 6 m tepi jalan terbuka (+ badan jalan berbentuk U).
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
    let tb: Vec<(f64, &[[f64; 3]])> = s.iter().filter(|q| q.flat).map(|q| (q.z, &q.pts[..])).collect();
    u = m.foot_terbuka(u, &tb);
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

/// `tapakRapat(S)` a8 0.1.54: impor > 50.000 titik ditipiskan 1 m dan string yang seluruhnya di dalam cincin lain dilewati (hanya untuk tapak); `None` = apa adanya.
fn tapak_rapat(s: &[OldS]) -> Option<Vec<OldS>> {
    if s.iter().map(|q| q.pts.len()).sum::<usize>() <= 50_000 {
        return None;
    }
    let mut urut: Vec<&OldS> = s.iter().collect();
    urut.sort_by(|a, b| b.area.total_cmp(&a.area));
    let mut cincin: Vec<(Vec<[f64; 3]>, [f64; 4])> = Vec::new();
    let mut o = Vec::new();
    for q in urut {
        let mut p = vec![q.pts[0]];
        for v in &q.pts {
            let u = p[p.len() - 1];
            if hypot(v[0] - u[0], v[1] - u[1]) >= 1.0 {
                p.push(*v);
            }
        }
        let z = q.pts[q.pts.len() - 1];
        if p[p.len() - 1] != z {
            p.push(z);
        }
        let di = |(r, b): &(Vec<[f64; 3]>, [f64; 4])| p.iter().all(|v| v[0] >= b[0] && v[0] <= b[2] && v[1] >= b[1] && v[1] <= b[3]) && p.iter().all(|v| in_poly([v[0], v[1]], r));
        if cincin.iter().any(di) {
            continue;
        }
        if q.closed && p.len() >= 4 {
            let b = p.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, v| [b[0].min(v[0]), b[1].min(v[1]), b[2].max(v[0]), b[3].max(v[1])]);
            cincin.push((p.clone(), b));
        }
        o.push(OldS { pts: p, ..q.clone() });
    }
    Some(o)
}

/// satu level RL pit final: `P` = toe / irisan atas, `C` = crest / irisan bawah
#[derive(Clone, Debug)]
pub struct Lv {
    pub z: f64,
    pub p: Paths,
    pub c: Paths,
}

/// `rdpC(r, tol)`: penyederhanaan Douglas–Peucker cincin tertutup (dibelah di titik 0 dan titik terjauhnya)
pub(crate) fn rdp_c(r: &crate::clipper::Path, tol: f64) -> crate::clipper::Path {
    let n = r.len();
    if n < 5 {
        return r.clone();
    }
    let t = tol * super::klip::CS;
    let xy = |p: &crate::clipper::IntPoint| (p.x as f64, p.y as f64);
    let (x0, y0) = xy(&r[0]);
    let (mut ib, mut bd) = (0, -1.0);
    for (i, p) in r.iter().enumerate().skip(1) {
        let (x, y) = xy(p);
        let d = (x - x0) * (x - x0) + (y - y0) * (y - y0);
        if d > bd {
            bd = d;
            ib = i;
        }
    }
    let ruas = |pts: Vec<crate::clipper::IntPoint>| -> crate::clipper::Path {
        let mut keep = vec![false; pts.len()];
        keep[0] = true;
        keep[pts.len() - 1] = true;
        let mut st = vec![(0, pts.len() - 1)];
        while let Some((i0, i1)) = st.pop() {
            if i1 - i0 < 2 {
                continue;
            }
            let ((ax, ay), (bx, by)) = (xy(&pts[i0]), xy(&pts[i1]));
            let (dx, dy) = (bx - ax, by - ay);
            let l2 = dx * dx + dy * dy;
            let l2 = if l2 == 0.0 { 1.0 } else { l2 };
            let (mut m, mut mi) = (-1.0, i0);
            for i in i0 + 1..i1 {
                let (x, y) = xy(&pts[i]);
                let u = (((x - ax) * dx + (y - ay) * dy) / l2).clamp(0.0, 1.0);
                let (ex, ey) = (x - ax - u * dx, y - ay - u * dy);
                let d = ex * ex + ey * ey;
                if d > m {
                    m = d;
                    mi = i;
                }
            }
            if m > t * t {
                keep[mi] = true;
                st.push((i0, mi));
                st.push((mi, i1));
            }
        }
        // titik terakhir = titik pertama ruas berikutnya
        pts[..pts.len() - 1].iter().zip(&keep).filter(|q| *q.1).map(|q| *q.0).collect()
    };
    let mut a = ruas(r[..=ib].to_vec());
    a.extend(ruas(r[ib..].iter().chain(&r[..1]).copied().collect()));
    a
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
    rb: RefCell<HashMap<String, Paths>>,
    rs: RefCell<HashMap<String, Paths>>,
    cum: RefCell<HashMap<String, Paths>>,
    /// `FIN.hits` (RL yang menempel / dipotong pit final)
    pub hits: RefCell<Vec<f64>>,
    /// `FIN.patched` (round(z*100) level bertambal di `cum`)
    pub patched: RefCell<Vec<i64>>,
    /// a66 `FIN.sec`: sektor "ikut final" (n ruas dekat, N ruas, Z gabungan kipas)
    pub sec: Option<(usize, usize, Paths)>,
    /// a66 `FIN.secOff`: RL bertambal (sektor dimatikan)
    pub sec_off: Option<Vec<f64>>,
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
        let s = m.old_s(l);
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
        let g = tin_pit::tin_desain_impor(l, m.k.o).ok().map(|t| tin_pit::grid_of(&t, Some(1.0)));
        // finBuild
        let mut lv: Vec<Lv> = mp.into_iter().map(|(k, t, c)| Lv { z: k as f64 / 100.0, c: if !c.is_empty() { c } else { t.clone() }, p: t }).collect();
        lv.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap());
        let foot = foot_old(m, tapak_rapat(&s).as_deref().unwrap_or(&s));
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
            rb: RefCell::new(HashMap::new()),
            rs: RefCell::new(HashMap::new()),
            cum: RefCell::new(HashMap::new()),
            hits: RefCell::new(Vec::new()),
            patched: RefCell::new(Vec::new()),
            sec: None,
            sec_off: None,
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
        if m.k.kotak {
            // dinding runcing (`__BOXY`): garis lurus, digeser masuk setengah sel agar tetap di dalam pit final
            let q: Paths = p.iter().map(|r| rdp_c(r, gd.cell)).filter(|r| r.len() >= 3).collect();
            kl.cor.set(Sudut::Miter);
            p = kl.c_off(&q, -0.5 * gd.cell);
            kl.cor.set(k0);
            p = c_clean(&p, 4.0);
        }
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
                {
                    let k = super::klip::js_round(l.z * 100.0) as i64;
                    let mut pt = self.patched.borrow_mut();
                    if !pt.contains(&k) {
                        pt.push(k);
                    }
                }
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

    /// a66: pembungkus `finClamp()` saat dibuat — cek level bertambal (`secOff`) lalu `stgSector(d)` dari batas staging `top`
    pub(crate) fn pasang_sektor(&mut self, m: &Mesin, snap: f64, top: &[[f64; 2]]) {
        let d = snap.max(0.0);
        self.sec_off = None;
        self.cum.borrow_mut().clear();
        self.patched.borrow_mut().clear();
        for i in 0..self.lv.len() {
            let z = self.lv[i].z;
            self.lim_at(m, z, "T");
        }
        let pt = self.patched.borrow().clone();
        if !pt.is_empty() {
            let mut v: Vec<f64> = pt.iter().map(|q| *q as f64 / 100.0).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            self.sec_off = Some(v);
        }
        self.sec = None;
        if d > 0.0 && self.sec_off.is_none() {
            self.sec = self.sektor(m, d, top);
        }
    }

    /// `stgInfo` a8 + a66 (angka saja, teksnya di antarmuka)
    pub(crate) fn info(&self) -> super::InfoStaging {
        let mut kena = self.hits.borrow().clone();
        kena.sort_by(f64::total_cmp);
        super::InfoStaging { kena, sektor: self.sec.as_ref().map(|s| (s.0, s.1)).filter(|s| s.0 > 0), tak_utuh: self.sec_off.clone().unwrap_or_default() }
    }

    /// `stgSector(d)`
    fn sektor(&self, m: &Mesin, d: f64, top: &[[f64; 2]]) -> Option<(usize, usize, Paths)> {
        if self.foot_p.is_empty() || top.len() <= 2 {
            return None;
        }
        let kl = &m.kl;
        let f: Vec<Vec<[f64; 2]>> = self.foot_p.iter().map(|r| kl.ring_of(r)).filter(|r| r.len() > 2).collect();
        if f.is_empty() {
            return None;
        }
        let d_seg = |p: [f64; 2], a: [f64; 2], b: [f64; 2]| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            let l2 = if l2 == 0.0 { 1.0 } else { l2 };
            let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).min(1.0).max(0.0);
            hypot(p[0] - a[0] - dx * t, p[1] - a[1] - dy * t)
        };
        let d_f = |p: [f64; 2]| {
            let mut mm = 1e18f64;
            for r in &f {
                for i in 0..r.len() {
                    let v = d_seg(p, r[i], r[(i + 1) % r.len()]);
                    if v < mm {
                        mm = v;
                    }
                }
            }
            mm
        };
        let (mut cx, mut cy, mut n) = (0.0, 0.0, 0.0);
        for r in &f {
            for p in r {
                cx += p[0];
                cy += p[1];
                n += 1.0;
            }
        }
        cx /= n;
        cy /= n;
        let nn = top.len();
        let near: Vec<bool> = top.iter().map(|p| d_f(*p) < d).collect();
        let ex = |p: [f64; 2]| {
            let (vx, vy) = (p[0] - cx, p[1] - cy);
            let l = hypot(vx, vy);
            let l = if l == 0.0 { 1.0 } else { l };
            [p[0] + vx / l * (d + 5.0), p[1] + vy / l * (d + 5.0)]
        };
        let mut tri: Paths = Vec::new();
        for i in 0..nn {
            let j = (i + 1) % nn;
            if !(near[i] && near[j]) {
                continue;
            }
            tri.push(kl.to_c(&[[cx, cy], ex(top[i]), ex(top[j])]));
        }
        let nb = near.iter().filter(|b| **b).count();
        if tri.is_empty() {
            return Some((nb, nn, Vec::new()));
        }
        let z = kl.c_bool(&tri, &Vec::new(), ClipType::Union);
        Some((nb, nn, z))
    }

    /// `finClamp()(P, z, kind)` dengan pembungkus a66 (sektor ikut final)
    pub(crate) fn clamp(&self, m: &Mesin, snap: f64, p: &Paths, z: f64, kind: &str) -> Paths {
        let out = self.clamp0(m, snap, p, z, kind);
        let Some((_, _, sz)) = self.sec.as_ref().filter(|s| !s.2.is_empty()) else { return out };
        if !(z <= self.zmax - 0.01) {
            return out;
        }
        let kl = &m.kl;
        let l = self.lim_at(m, z, kind);
        if l.is_empty() {
            return out;
        }
        let add = kl.c_inter(&l, sz);
        if add.is_empty() {
            return out;
        }
        let a = if !out.is_empty() { &out } else { p };
        let ag = kl.c_off(a, 0.5);
        let keep: Paths = add.into_iter().filter(|r| !kl.c_inter(&vec![r.clone()], &ag).is_empty()).collect();
        if keep.is_empty() {
            return out;
        }
        {
            let v = super::klip::js_round(z * 10.0) / 10.0;
            let mut h = self.hits.borrow_mut();
            if !h.contains(&v) {
                h.push(v);
            }
        }
        (*m.tidy(&std::rc::Rc::new(kl.c_union(a, &keep)))).clone()
    }

    /// `finClamp()(P, z, kind)` asli (a8); `snap` = jarak tangkap (`sfsnap`)
    fn clamp0(&self, m: &Mesin, snap: f64, p: &Paths, z: f64, kind: &str) -> Paths {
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

/// hasil `finRoadAdopt`: badan jalan final yang diadopsi `C`, potongan string jalan final `strs`, ujung bawah `lo`
/// (+ ujung sebelahnya `lo2`, arah turun `dirv`) dan ujung atas `hi`
#[derive(Clone, Debug)]
pub struct Adopsi {
    pub c: Paths,
    pub strs: Vec<Vec<[f64; 3]>>,
    pub lo: Option<[f64; 3]>,
    pub lo2: Option<[f64; 3]>,
    pub dirv: Option<[f64; 2]>,
    pub hi: Option<[f64; 3]>,
}

impl Fin {
    /// `finRoadBand(z0,z1)`: sel raster final yang landai (< 25 %) di antara RL bench (badan jalan final)
    pub(crate) fn road_band(&self, m: &Mesin, z0: f64, z1: f64) -> Paths {
        let k = format!("{}_{}", super::klip::js_round(z0 * 100.0), super::klip::js_round(z1 * 100.0));
        if let Some(p) = self.rb.borrow().get(&k) {
            return p.clone();
        }
        let Some(gd) = self.g.as_ref() else { return Vec::new() };
        let kl = &m.kl;
        let (c, nx, ny) = (gd.cell, gd.nx, gd.ny);
        let at = |i: isize, j: isize| if i < 0 || j < 0 || i >= nx as isize || j >= ny as isize { f64::NAN } else { gd.z[j as usize * nx + i as usize] as f64 };
        let ada_topo = m.ada_topo();
        let mut r: Paths = Vec::new();
        for j in 0..ny as isize {
            let mut i0: isize = -1;
            for i in 0..=nx as isize {
                let mut ok = false;
                if i < nx as isize {
                    let v = at(i, j);
                    if v > z0 + 0.15 && v < z1 - 0.15 {
                        let gx = (at(i + 1, j) - at(i - 1, j)) / (2.0 * c);
                        let gy = (at(i, j + 1) - at(i, j - 1)) / (2.0 * c);
                        ok = gx.is_finite() && gy.is_finite() && hypot(gx, gy) < 0.25;
                        if ok && ada_topo {
                            let tz = m.topo_z(gd.x0 + i as f64 * c, gd.y0 + j as f64 * c);
                            if tz.is_finite() && v > tz - 0.3 {
                                ok = false;
                            }
                        }
                    }
                }
                if ok && i0 < 0 {
                    i0 = i;
                } else if !ok && i0 >= 0 {
                    let x0 = gd.x0 + (i0 as f64 - 0.5) * c;
                    let x1 = gd.x0 + (i as f64 - 0.5) * c;
                    let y0 = gd.y0 + (j as f64 - 0.5) * c;
                    r.push(kl.to_c(&[[x0, y0], [x1, y0], [x1, y0 + c], [x0, y0 + c]]));
                    i0 = -1;
                }
            }
        }
        let mut u = if !r.is_empty() { kl.c_bool(&r, &Vec::new(), ClipType::Union) } else { Vec::new() };
        let w = m.ramp_wg().0;
        if !u.is_empty() {
            u = kl.c_off(&kl.c_off(&u, -(2f64.min(w / 4.0))), 2f64.min(w / 4.0) + c);
            u.retain(|q| c_area(q) > 40f64.max(w * w * 0.5));
        }
        self.rb.borrow_mut().insert(k, u.clone());
        u
    }

    /// `finRoadAdopt(P,z0,z1,up,prevC)` (tanpa `__FINRAW`, tanpa `FIN_HITOP`)
    pub(crate) fn road_adopt(&self, m: &Mesin, p: &Paths, z0: f64, z1: f64, prev_c: Option<&Paths>) -> Option<Adopsi> {
        self.g.as_ref()?;
        let snap = m.k.snap.max(0.0);
        if !(snap > 0.0) || p.is_empty() {
            return None;
        }
        let bd = self.road_band(m, z0, z1);
        if bd.is_empty() {
            return None;
        }
        let kl = &m.kl;
        let w = m.ramp_wg().0;
        let near = kl.c_off(p, snap + w);
        let pw = prev_c.filter(|q| !q.is_empty()).map(|q| kl.c_off(q, w));
        let besar = |x: &clipper::Path| c_area(x) > w * w * 0.25;
        let mut c: Paths = Vec::new();
        for r in &bd {
            let rr = vec![r.clone()];
            if let Some(pw) = pw.as_ref()
                && !kl.c_inter(&rr, pw).is_empty()
            {
                c.extend(kl.c_inter(&rr, &near).into_iter().filter(besar));
                continue;
            }
            let q: Paths = kl.c_inter(&rr, &near).into_iter().filter(besar).collect();
            if q.is_empty() {
                continue;
            }
            if kl.c_inter(&rr, &kl.c_off(p, snap)).is_empty() {
                continue;
            }
            c.extend(q);
        }
        if c.is_empty() {
            return None;
        }
        let mut c = kl.c_bool(&c, &Vec::new(), ClipType::Union);
        let cr: Vec<Vec<[f64; 2]>> = kl.c_off(&c, 1.5).iter().filter(|r| c_area(r) > 0.0).map(|r| kl.ring_of(r)).collect();
        let di_cr = |q: &[f64; 3]| cr.iter().any(|r| in_poly([q[0], q[1]], r));
        let rs = self.road_strings();
        let mut strs: Vec<Vec<[f64; 3]>> = Vec::new();
        for s in &rs {
            let mut cur: Vec<[f64; 3]> = Vec::new();
            for q in super::halus::densify(s, 1.5) {
                if q[2] >= z0 - 0.2 && q[2] <= z1 + 0.2 && di_cr(&q) {
                    cur.push(q);
                } else {
                    if cur.len() > 2 {
                        strs.push(std::mem::take(&mut cur));
                    }
                    cur.clear();
                }
            }
            if cur.len() > 2 {
                strs.push(cur);
            }
        }
        // strsX: potongan per bench, ujung dipanjangkan sampai tepat di RL batas bench
        let mut sx: Vec<Vec<[f64; 3]>> = Vec::new();
        {
            const EXT: usize = 12;
            let inz = |q: &[f64; 3]| q[2] >= z0 - 1e-6 && q[2] <= z1 + 1e-6;
            let cut = |a: [f64; 3], b: [f64; 3]| {
                let zb = if b[2] > z1 { z1 } else { z0 };
                let d = b[2] - a[2];
                let t = (zb - a[2]) / if d == 0.0 { 1e-9 } else { d };
                [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, zb]
            };
            for s in &rs {
                let dd = super::halus::densify(s, 1.5);
                let n = dd.len();
                let ok: Vec<bool> = dd.iter().map(|q| inz(q) && di_cr(q)).collect();
                let mut i = 0;
                while i < n {
                    if !ok[i] {
                        i += 1;
                        continue;
                    }
                    let mut j = i;
                    while j + 1 < n && ok[j + 1] {
                        j += 1;
                    }
                    if j - i >= 2 {
                        let mut cur: std::collections::VecDeque<[f64; 3]> = dd[i..=j].iter().copied().collect();
                        let (mut k, mut e) = (i as isize - 1, 0);
                        while k >= 0 && e < EXT {
                            let q = dd[k as usize];
                            if inz(&q) {
                                if ok[k as usize] {
                                    break;
                                }
                                cur.push_front(q);
                            } else {
                                let c0 = cur[0];
                                cur.push_front(cut(c0, q));
                                break;
                            }
                            k -= 1;
                            e += 1;
                        }
                        let (mut k, mut e) = (j + 1, 0);
                        while k < n && e < EXT {
                            let q = dd[k];
                            if inz(&q) {
                                if ok[k] {
                                    break;
                                }
                                cur.push_back(q);
                            } else {
                                let cl = cur[cur.len() - 1];
                                cur.push_back(cut(cl, q));
                                break;
                            }
                            k += 1;
                            e += 1;
                        }
                        let (mut za, mut zb) = (1e9f64, -1e9f64);
                        for q in &cur {
                            za = za.min(q[2]);
                            zb = zb.max(q[2]);
                        }
                        if zb - za > 0.3 || (zb - z1).abs() < 0.2 {
                            sx.push(cur.into_iter().collect());
                        }
                    }
                    i = j + 1;
                }
            }
            // badan jalan dari pasangan tepi string jalan final, dilebarkan setengah proyeksi muka bench
            let rentang = |q: &[[f64; 3]]| {
                let (mut a, mut b) = (1e9f64, -1e9f64);
                for x in q {
                    a = a.min(x[2]);
                    b = b.max(x[2]);
                }
                b - a
            };
            let nf: Vec<&Vec<[f64; 3]>> = sx.iter().filter(|q| rentang(q) > 0.3).collect();
            let mid = |q: &[[f64; 3]]| q[q.len() >> 1];
            let mut used = vec![false; nf.len()];
            let mut nused = 0;
            let mut pl: Paths = Vec::new();
            let dl = 0.6f64.max(0.5 * m.prm_at(z0 + 0.01).a);
            for x in 0..nf.len() {
                if used[x] {
                    continue;
                }
                let (mut bj, mut bdist) = (usize::MAX, 1e9f64);
                for y in x + 1..nf.len() {
                    if used[y] {
                        continue;
                    }
                    let (mx, my) = (mid(nf[x]), mid(nf[y]));
                    let d = hypot(mx[0] - my[0], mx[1] - my[1]);
                    if d < bdist && d > 0.3 * w && d < 1.8 * w && (mx[2] - my[2]).abs() < 2.0 {
                        bdist = d;
                        bj = y;
                    }
                }
                if bj == usize::MAX {
                    continue;
                }
                used[x] = true;
                used[bj] = true;
                nused += 2;
                let a = nf[x].clone();
                let mut b = nf[bj].clone();
                if (a[a.len() - 1][2] - a[0][2]) * (b[b.len() - 1][2] - b[0][2]) < 0.0 {
                    b.reverse();
                }
                let sh = |q: &[[f64; 3]], o: &[[f64; 3]]| -> Vec<[f64; 2]> {
                    let mm = q.len() >> 1;
                    let (a, b) = (q[mm.saturating_sub(1)], q[(mm + 1).min(q.len() - 1)]);
                    let l = hypot(b[0] - a[0], b[1] - a[1]);
                    let l = if l == 0.0 { 1.0 } else { l };
                    let nn = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
                    let mo = mid(o);
                    let sg = if nn[0] * (q[mm][0] - mo[0]) + nn[1] * (q[mm][1] - mo[1]) >= 0.0 { 1.0 } else { -1.0 };
                    (0..q.len())
                        .map(|i| {
                            let p = q[i];
                            if i == 0 || i == q.len() - 1 {
                                return [p[0], p[1]];
                            }
                            let (u, v) = (q[i - 1], q[i + 1]);
                            let ll = hypot(v[0] - u[0], v[1] - u[1]);
                            let ll = if ll == 0.0 { 1.0 } else { ll };
                            [p[0] - ((sg * (v[1] - u[1])) / ll) * dl, p[1] + ((sg * (v[0] - u[0])) / ll) * dl]
                        })
                        .collect()
                };
                let mut ring = sh(&a, &b);
                let mut r2 = sh(&b, &a);
                r2.reverse();
                ring.extend(r2);
                pl.push(kl.to_c(&ring));
            }
            if !pl.is_empty() && nused == nf.len() {
                let cx = kl.c_bool(&c_clean(&kl.simplify(&pl), 0.0), &Vec::new(), ClipType::Union);
                let ar = |q: &Paths| q.iter().fold(0.0, |t, r| t + c_area(r).abs());
                let (a0, a1) = (ar(&c), ar(&cx));
                if a1 > 0.4 * a0 && a1 < 2.5 * a0 {
                    c = cx;
                }
            }
        }
        // ujung bawah (lo, dari potongan mentah), ujung sebelahnya, arah turun, ujung atas
        let mut lo: Option<([f64; 3], usize, usize)> = None;
        for (si, s) in strs.iter().enumerate() {
            for pi in [0, s.len() - 1] {
                let q = s[pi];
                if lo.is_none_or(|l| q[2] < l.0[2]) {
                    lo = Some((q, si, pi));
                }
            }
        }
        let mut lo2 = None;
        if let Some((l, ls, _)) = lo {
            let mut d = 1e9;
            for (si, s) in strs.iter().enumerate() {
                if si == ls {
                    continue;
                }
                for q in [s[0], s[s.len() - 1]] {
                    let e = hypot(q[0] - l[0], q[1] - l[1]);
                    if (q[2] - l[2]).abs() < 1.5 && e < d && e < 2.0 * w {
                        d = e;
                        lo2 = Some(q);
                    }
                }
            }
        }
        let mut dirv = None;
        if let Some((l, ls, li)) = lo {
            let s = &strs[ls];
            let j = if li == 0 { (s.len() - 1).min(5) } else { s.len().saturating_sub(6) };
            let q = s[j];
            let ll = hypot(l[0] - q[0], l[1] - q[1]);
            let ll = if ll == 0.0 { 1.0 } else { ll };
            dirv = Some([(l[0] - q[0]) / ll, (l[1] - q[1]) / ll]);
        }
        let mut hi: Option<[f64; 3]> = None;
        for s in &strs {
            for q in [s[0], s[s.len() - 1]] {
                if hi.is_none_or(|h| q[2] > h[2]) {
                    hi = Some(q);
                }
            }
        }
        // FIN_HITOP: ujung atas = puncak potongan yang MIRING (ramp), bukan ujung landasan datar
        if !sx.is_empty() && m.fin_hitop.get() {
            let mut h2: Option<[f64; 3]> = None;
            for q in &sx {
                let (mut a, mut b) = (1e9f64, -1e9f64);
                for p in q {
                    a = a.min(p[2]);
                    b = b.max(p[2]);
                }
                if b - a < 0.3 {
                    continue;
                }
                for p in [q[0], q[q.len() - 1]] {
                    if h2.is_none_or(|h| p[2] > h[2]) {
                        h2 = Some(p);
                    }
                }
            }
            if h2.is_some() {
                hi = h2;
            }
        }
        Some(Adopsi { c, strs: if !sx.is_empty() { sx } else { strs }, lo: lo.map(|x| x.0), lo2, dirv, hi })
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


/// Batas pit final untuk keterangan antarmuka (`finBuild`): (jumlah level RL, RL terbawah, RL teratas); None = tidak ada
/// string bench tertutup. Level tidak bergantung pada topografi & bentuk awal project.
pub fn ringkas_fin(pj: &serde_json::Value) -> Option<(usize, f64, f64)> {
    let q = serde_json::json!({"O": pj["O"], "prm": pj["prm"], "fin": pj["fin"], "base": {"kind": "poly", "mode": "bot", "z": 0, "src": [[0, 0], [1, 0], [0, 1]]}});
    let k = super::Konteks::dari_pit(&q).ok()?;
    let f = uji_fin(&k, &k.fin_l, &[], &[]);
    (!f.lv.is_empty()).then_some((f.lv.len(), f.zmin, f.zmax))
}

/// uji: `finRoadAdopt` per panggilan rekaman (P, z0, z1, prevC) dengan FIN dari L (cache segar, urutan sama)
pub fn uji_adopsi(k: &super::Konteks, l: &[Vec<[f64; 3]>], calls: &[(Paths, f64, f64, Option<Paths>)]) -> Vec<Option<Adopsi>> {
    let op = super::Opsi::default();
    let m = Mesin::new(k, &op);
    let f = Fin::dari_l(&m, l);
    calls.iter().map(|(p, z0, z1, pc)| f.road_adopt(&m, p, *z0, *z1, pc.as_ref())).collect()
}

/// uji paritas a9 `joinRoads`: per varian (RL sambung, crest teratas, RL crest) → potongan string jalan final (z, titik)
pub fn uji_join_roads(k: &super::Konteks, l: &[Vec<[f64; 3]>], var: &[(f64, Paths, f64)]) -> Vec<Vec<(f64, Vec<[f64; 3]>)>> {
    let op = super::Opsi::default();
    let m = Mesin::new(k, &op);
    let f = Fin::dari_l(&m, l);
    var.iter().map(|(zj, cr, zc)| m.join_roads_z(*zj, cr, *zc, &f).into_iter().map(|s| (s.z, s.pts)).collect()).collect()
}
