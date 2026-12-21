//! a23 "Lantai bertingkat + jalan tengah" (pit lereng / sidehill) — port `terP` … `terRoad` + pembungkus genDown / benchStrings
//! (Pit Studio HTML 0.1.39). Sumbu jalan dari sisi atas lereng ke bawah; lantai RL z_k terbentang P = H/g + landasan sepanjang
//! sumbu, badan jalan ditinggalkan sebagai taji batuan. Dipakai bersama mode Batas topo (atas → bawah), tanpa jalan biasa.
use super::Poli;
use super::bangkit::Mesin;
use super::klip::{c_clean, hypot, js_round, CS};
use super::string::StrK;
use crate::clipper::{ClipperOffset, EndType, JoinType, Paths};
use std::rc::Rc;

/// `TER` yang dipakai: sumbu, RL lantai teratas isian (NaN = otomatis), landasan (m)
#[derive(Clone, Debug)]
pub struct Teras {
    pub line: Vec<[f64; 2]>,
    pub z0u: f64,
    pub land: f64,
}

pub(crate) struct TerP {
    pub g: f64,
    pub w: f64,
    pub h: f64,
    pub d: f64,
    pub lr: f64,
    pub p: f64,
}

fn arc(l: &[[f64; 2]]) -> Vec<f64> {
    let mut s = vec![0.0];
    for i in 1..l.len() {
        s.push(s[i - 1] + hypot(l[i][0] - l[i - 1][0], l[i][1] - l[i - 1][1]));
    }
    s
}

fn at(l: &[[f64; 2]], s_: &[f64], s: f64) -> [f64; 2] {
    if s <= 0.0 {
        let (a, b) = (l[0], l[1]);
        let ln = if s_[1] != 0.0 { s_[1] } else { 1.0 };
        return [a[0] + (b[0] - a[0]) * s / ln, a[1] + (b[1] - a[1]) * s / ln];
    }
    let n = l.len() - 1;
    if s >= s_[n] {
        let (a, b) = (l[n - 1], l[n]);
        let d = s_[n] - s_[n - 1];
        let ln = if d != 0.0 { d } else { 1.0 };
        let e = s - s_[n];
        return [b[0] + (b[0] - a[0]) * e / ln, b[1] + (b[1] - a[1]) * e / ln];
    }
    let mut i = 1;
    while s_[i] < s {
        i += 1;
    }
    let d = s_[i] - s_[i - 1];
    let t = (s - s_[i - 1]) / if d != 0.0 { d } else { 1.0 };
    [l[i - 1][0] + (l[i][0] - l[i - 1][0]) * t, l[i - 1][1] + (l[i][1] - l[i - 1][1]) * t]
}

impl<'a> Mesin<'a> {
    pub(crate) fn ter(&self) -> Option<&Teras> {
        self.k.ter.as_ref().filter(|t| t.line.len() >= 2)
    }
    /// `terP()` (RL lantai teratas `TER.z0` saat ini)
    pub(crate) fn ter_p(&self) -> TerP {
        let p = self.prm_at(self.ter_z0.get() - 0.01);
        let or = |v: f64, d: f64| if v == 0.0 || v.is_nan() { d } else { v };
        let g = 0.01f64.max(or(self.k.num("rG"), 10.0) / 100.0);
        let w = or(self.k.num("rW"), 12.0);
        let lr = p.h / g;
        let t = self.ter().map_or(0.0, |t| t.land);
        TerP { g, w, h: p.h, d: p.a, lr, p: lr + 0f64.max(t) }
    }
    /// `terZ0()` otomatis: RL topo di awal sumbu dibulatkan ke bawah per H (setengah H di bawah tanah)
    pub(crate) fn ter_z0_awal(&self) -> f64 {
        let Some(t) = self.ter() else { return f64::NAN };
        if t.z0u.is_finite() {
            return t.z0u;
        }
        let a = t.line[0];
        let tz = self.topo_z(a[0], a[1]);
        let h = self.prm_at(tz).h;
        let h = if h == 0.0 || h.is_nan() { 5.0 } else { h };
        if tz.is_finite() { ((tz - h * 0.5) / h).floor() * h } else { f64::NAN }
    }
    fn ter_sub(&self, s0: f64, s1: f64) -> Option<Vec<[f64; 2]>> {
        let l = &self.ter()?.line;
        let s_ = arc(l);
        let e = 3000.0;
        let s0 = (-e as f64).max(s0);
        let s1 = (s_[s_.len() - 1] + e).min(s1);
        if s1 - s0 < 0.5 {
            return None;
        }
        let mut o = vec![at(l, &s_, s0)];
        for i in 0..l.len() {
            if s_[i] > s0 && s_[i] < s1 {
                o.push(l[i]);
            }
        }
        o.push(at(l, &s_, s1));
        Some(o)
    }
    fn ter_band(&self, s0: f64, s1: f64, half: f64, butt: bool) -> Paths {
        let Some(l) = self.ter_sub(s0, s1) else { return Vec::new() };
        let mut co = ClipperOffset::new(2.0, 0.1 * CS);
        co.add_path(&self.kl.to_c(&l), JoinType::Round, if butt { EndType::OpenButt } else { EndType::OpenRound });
        c_clean(&co.execute(half * CS).unwrap_or_default(), 0.0)
    }
    /// `terDown(s)`: daerah hilir (proyeksi pada sumbu ≥ s), tembolok per 0,1 m
    fn ter_down(&self, s: f64) -> Paths {
        let k = js_round(s * 10.0) as i64;
        if let Some(r) = self.ter_rc.borrow().get(&k) {
            return r.clone();
        }
        let l = &self.ter().unwrap().line;
        let s_ = arc(l);
        let r = self.ter_band(s, s_[s_.len() - 1] + 3000.0, 3000.0, true);
        self.ter_rc.borrow_mut().insert(k, r.clone());
        r
    }
    fn ter_zroad(&self, s: f64) -> f64 {
        let p = self.ter_p();
        let z0 = self.ter_z0.get();
        if s <= 0.0 {
            return z0;
        }
        let k = (s / p.p).floor();
        let r = s - k * p.p;
        z0 - k * p.h - p.h.min(r * p.g)
    }
    /// `terSpur(z)`: badan jalan di atas RL z (taji batuan) + kaki lerengnya
    fn ter_spur(&self, z: f64) -> Paths {
        let p = self.ter_p();
        let k = ((self.ter_z0.get() - z) / p.h - 1e-6).floor();
        if k < 0.0 {
            return Vec::new();
        }
        let s0 = k * p.p;
        let s1 = s0 + p.lr;
        let mut u: Paths = Vec::new();
        let mut s = s0;
        while s < s1 - 0.01 {
            let e = s1.min(s + 5.0);
            let zr = self.ter_zroad(s + 0.01);
            if zr > z + 0.05 {
                let h = zr - z;
                let w = p.w / 2.0 + super::jalan::proj_dist(h, &self.prm_at(z + 0.01)) + 0.5;
                u.extend(self.ter_band(s, e + 1.0, w, true));
            }
            s += 5.0;
        }
        if u.is_empty() { Vec::new() } else { self.kl.c_union(&u, &Vec::new()) }
    }
    /// `terClip(P,z,kind)` (kind 'T' = toe)
    pub(crate) fn ter_clip(&self, pp: &Poli, z: f64, toe: bool) -> Poli {
        let z0 = self.ter_z0.get();
        if pp.is_empty() || self.ter().is_none() || !z0.is_finite() || z > z0 + 0.01 {
            return pp.clone();
        }
        let p = self.ter_p();
        let n = (z0 - z) / p.h;
        let s = if toe { (n - 1.0) * p.p + p.d } else { n * p.p };
        let mut q = if n < 0.999 && toe { (**pp).clone() } else { self.kl.c_inter(pp, &self.ter_down(s)) };
        let sp = self.ter_spur(z);
        if !sp.is_empty() && !q.is_empty() {
            q = self.kl.c_diff(&q, &sp);
        }
        Rc::new(c_clean(&q, 0.0))
    }
    /// pembungkus genDown: RL lantai teratas diselaraskan ke kelipatan H dari zc0
    pub(crate) fn ter_mulai(&self, zc0: f64) {
        let h0 = self.prm_at(zc0).h;
        let zu = self.ter_z0_awal();
        if zu.is_finite() {
            self.ter_z0.set(zc0 - 0f64.max(js_round((zc0 - zu) / h0)) * h0);
        } else {
            self.ter_z0.set(zu);
        }
        self.ter_rc.borrow_mut().clear();
    }
    /// `terRoad()`: tepi kiri / kanan jalan sepanjang sumbu, RL mengikuti terZroad
    pub(crate) fn ter_road(&self) -> Vec<StrK> {
        let Some(t) = self.ter() else { return Vec::new() };
        let p = self.ter_p();
        let l = &t.line;
        let s_ = arc(l);
        let ls = s_[s_.len() - 1];
        let z0 = self.ter_z0.get();
        let zm = self.k.num("pZmin");
        let zm = if zm == 0.0 || zm.is_nan() { -1e9 } else { zm };
        let s_end = ls.min(((z0 - zm) / p.h).ceil() * p.p);
        let mut pts: Vec<([f64; 2], f64, f64, f64)> = Vec::new();
        let mut s = 0.0;
        while s <= s_end + 1e-6 {
            let sm = s.min(s_end);
            let a = at(l, &s_, sm);
            let b = at(l, &s_, sm + 0.5);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let ln = hypot(dx, dy);
            let ln = if ln != 0.0 { ln } else { 1.0 };
            let z = self.ter_zroad(sm);
            pts.push((a, -dy / ln, dx / ln, z));
            let tz = self.topo_z(a[0], a[1]);
            if s > p.p * 0.5 && tz.is_finite() && z >= tz - 0.05 {
                pts.last_mut().unwrap().3 = tz;
                break;
            }
            s += 2.0;
        }
        if pts.len() < 2 {
            return Vec::new();
        }
        let ei: Vec<[f64; 3]> = pts.iter().map(|q| [q.0[0] + q.1 * p.w / 2.0, q.0[1] + q.2 * p.w / 2.0, q.3]).collect();
        let eo: Vec<[f64; 3]> = pts.iter().map(|q| [q.0[0] - q.1 * p.w / 2.0, q.0[1] - q.2 * p.w / 2.0, q.3]).collect();
        vec![StrK::new("road", z0, ei), StrK::new("road", z0, eo)]
    }
    /// `TER.info` (terInfo): ringkasan untuk hasil Buat pit
    pub(crate) fn ter_info(&self) -> String {
        let f1 = super::klip::f1;
        let z0 = self.ter_z0_awal();
        let k0 = self.ter_z0.replace(z0);
        let p = self.ter_p();
        self.ter_z0.set(k0);
        format!(
            "Lantai bertingkat + jalan tengah: lantai teratas RL {}, tiap {} m sepanjang sumbu lantai turun {} m (jalan {} m pada {}% + landasan {} m).",
            f1(z0),
            f1(p.p),
            f1(p.h),
            f1(p.lr),
            f1(p.g * 100.0),
            f1(self.ter().map_or(0.0, |t| t.land))
        )
    }
}
