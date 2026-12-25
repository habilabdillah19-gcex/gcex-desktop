//! a26 "Jalan penghubung dua lantai": dua dasar pit pada RL sama dihubungkan jalan yang naik dari tepi lantai A ke
//! punggungan lalu turun ke tepi lantai B; irisan galiannya digabung ke tiap bench (`genUp`), tepinya menjadi string jalan.
//! Hanya mode dari dasar.
use super::bangkit::{BenchK, Mesin, Prm};
use super::jalan::proj_dist;
use super::klip::{c_area, c_clean, hypot, js_round};
use super::string::StrK;
use super::{Konteks, Opsi, Poli};
use crate::clipper::Paths;
use std::collections::HashMap;
use std::rc::Rc;

/// `LNK` yang dipakai: ujung di tepi lantai A dan B, RL lantai (NaN = dari area terdekat A), kemiringan % (≤ 0 / NaN = ikut kemiringan jalan)
#[derive(Clone, Debug)]
pub struct Penghubung {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub z0: f64,
    pub g: f64,
}

struct Geo {
    g: f64,
    w: f64,
    l: f64,
    ux: f64,
    uy: f64,
}

/// RL lantai di titik `p` = `areaZ` area yang tepinya paling dekat. (HTML `lnkSet` selalu menghasilkan RL kosong bila RL
/// tidak diberikan — `areas()` tidak punya `pts` — sehingga jendelanya tidak berpengaruh; lihat MIGRASI.md.)
pub fn rl_lantai(k: &Konteks, p: [f64; 2]) -> f64 {
    let op = Opsi::default();
    let m = Mesin::new(k, &op);
    let mut b = (f64::INFINITY, f64::NAN);
    for a in std::iter::once(&k.base).chain(&k.base.extra) {
        let n = a.src.len();
        for i in 0..n {
            let (q, r) = (a.src[i], a.src[(i + 1) % n]);
            let (dx, dy) = (r[0] - q[0], r[1] - q[1]);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 && (i + 1 < n || a.kind == "poly") { (((p[0] - q[0]) * dx + (p[1] - q[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let d = hypot(q[0] + t * dx - p[0], q[1] + t * dy - p[1]);
            if d < b.0 {
                b = (d, m.area_z_of(a));
            }
        }
    }
    b.1
}

/// `lnkfit` pada project: kemiringan (%) supaya punggungan tepat di RL bench terdekat
pub fn pas(k: &Konteks, a: [f64; 2], b: [f64; 2]) -> f64 {
    let op = Opsi::default();
    let m = Mesin::new(k, &op);
    let g = m.lnk_geo(&Penghubung { a, b, z0: 0.0, g: 0.0 });
    pas_bench(g.l, g.g * 100.0, m.prm_at(rl_lantai(k, a) + 0.01).h)
}

impl Mesin<'_> {
    pub(crate) fn lnk(&self) -> Option<&Penghubung> {
        self.k.lnk.as_ref().filter(|u| u.z0.is_finite() && self.k.base.mode == "bot")
    }

    /// `lnkGeo()`
    fn lnk_geo(&self, u: &Penghubung) -> Geo {
        geo(u, self.k.num("rW"), self.k.num("rG"))
    }

    /// `roadCheck` pembungkus a26: jalan yang berpangkal di punggungan jalan penghubung bukan sambungan putus
    pub(crate) fn lnk_saring(&self, b: &[BenchK], gaps: &mut Vec<f64>) {
        let Some(u) = self.lnk().filter(|_| !gaps.is_empty()) else { return };
        let c: Vec<Vec<[f64; 3]>> = b
            .iter()
            .flat_map(|x| &x.roads)
            .filter(|r| r.inn.len() > 1 && r.inn.len() == r.out.len())
            .map(|r| r.inn.iter().zip(&r.out).map(|(p, o)| [0, 1, 2].map(|k| (p[k] + o[k]) / 2.0)).collect())
            .collect();
        saring_celah(u, self.k.num("rW"), self.k.num("rG"), &c, gaps);
    }

    /// `lnkSlice(z,kind)`: irisan galian jalan pada RL z (`toe` = kind 'T')
    pub(crate) fn lnk_iris(&self, z: f64, toe: bool) -> Paths {
        let Some(u) = self.lnk() else { return Vec::new() };
        if z < u.z0 - 0.01 {
            return Vec::new();
        }
        let g = self.lnk_geo(u);
        let pz: Prm = self.prm_at(z - 0.01);
        let h_of = |s: f64| {
            let d = 0f64.max(z - lnk_z(u.z0, &g, s));
            g.w / 2.0 + if toe { if d > 1e-3 { proj_dist(d + 1e-3, &pz) } else { 0.0 } } else { proj_dist(d - 1e-3, &pz) }
        };
        const EXT: f64 = 3.0;
        let ranges = if z >= lnk_z(u.z0, &g, g.l / 2.0) - 1e-6 {
            vec![(-EXT, g.l + EXT)]
        } else {
            let s1 = (z - u.z0) / g.g;
            vec![(-EXT, s1), (g.l - s1, g.l + EXT)]
        };
        let mut r: Paths = Vec::new();
        for (r0, r1) in ranges {
            if r1 - r0 < 0.5 {
                continue;
            }
            let mut ss = Vec::new();
            let mut s = r0;
            while s < r1 {
                ss.push(s);
                s += 1.0;
            }
            ss.push(r1);
            let sisi = |sg: f64| ss.iter().map(move |&s| (s, sg)).map(|(s, sg)| {
                let h = h_of(g.l.min(0f64.max(s)));
                [u.a[0] + g.ux * s - sg * g.uy * h, u.a[1] + g.uy * s + sg * g.ux * h]
            });
            let mut ring: Vec<[f64; 2]> = sisi(1.0).collect();
            ring.extend(sisi(-1.0).rev());
            if c_area(&self.kl.to_c(&ring)) < 0.0 {
                ring.reverse();
            }
            let c = vec![self.kl.to_c(&ring)];
            r = if r.is_empty() { c_clean(&self.kl.simplify(&c), 0.0) } else { self.kl.c_union(&r, &c) };
        }
        r
    }

    /// `clamp` pembungkus genUp a26: cangkang lama → gabung irisan → cangkang lama
    pub(crate) fn lnk_jepit(&self, c0: Option<super::jalan::Jepit>, p: &Poli, z: f64, toe: bool) -> Poli {
        let mut q = c0.map_or_else(|| p.clone(), |c| c(p, z, toe));
        let s = self.lnk_iris(z, toe);
        if !s.is_empty() {
            q = Rc::new(self.kl.c_union(&q, &s));
            if let Some(c) = c0 {
                q = c(&q, z, toe);
            }
        }
        Rc::new(c_clean(&q, 0.0))
    }

    /// a26: irisan dikembalikan sesudah pemotongan taji jalan (`spur` a9)
    pub(crate) fn lnk_pulih(&self, b: &mut [BenchK]) {
        let mut done: HashMap<*const Paths, Poli> = HashMap::new();
        let mut fix = |r: &Poli, z: f64, toe: bool| -> Poli {
            if r.is_empty() {
                return r.clone();
            }
            if let Some(q) = done.get(&Rc::as_ptr(r)) {
                return q.clone();
            }
            let s = self.lnk_iris(z, toe);
            let o = if s.is_empty() { r.clone() } else { Rc::new(c_clean(&self.kl.c_union(r, &s), 0.0)) };
            done.insert(Rc::as_ptr(r), o.clone());
            o
        };
        // objek lama tetap hidup selama kamus dipakai (kunci = alamat)
        let lama: Vec<(Poli, Poli)> = b.iter().map(|q| (q.toe.clone(), q.crest.clone())).collect();
        for (q, (t, c)) in b.iter_mut().zip(&lama) {
            q.toe = fix(t, q.zt, true);
            q.crest = fix(c, q.zc, false);
        }
    }

    /// `lnkRoad()`: kedua tepi badan jalan
    pub(crate) fn lnk_jalan(&self) -> Vec<StrK> {
        let Some(u) = self.lnk() else { return Vec::new() };
        let g = self.lnk_geo(u);
        let n = 2f64.max((g.l / 4.0).ceil()) as usize;
        let (mut i, mut o) = (Vec::new(), Vec::new());
        for k in 0..=n {
            let s = g.l * k as f64 / n as f64;
            let (x, y, z) = (u.a[0] + g.ux * s, u.a[1] + g.uy * s, lnk_z(u.z0, &g, s));
            i.push([x - g.uy * g.w / 2.0, y + g.ux * g.w / 2.0, z]);
            o.push([x + g.uy * g.w / 2.0, y - g.ux * g.w / 2.0, z]);
        }
        vec![StrK::new("road", u.z0, i), StrK::new("road", u.z0, o)]
    }

    /// (panjang m, kemiringan %, RL lantai, RL punggungan)
    pub(crate) fn lnk_info(&self) -> Option<[f64; 4]> {
        let u = self.lnk()?;
        let g = self.lnk_geo(u);
        Some([g.l, g.g * 100.0, u.z0, lnk_z(u.z0, &g, g.l / 2.0)])
    }
}

/// `lnkZ(s)`: RL permukaan jalan di jarak s
/// `lnkGeo()`: `rw` = lebar jalan, `rg` = kemiringan jalan rencana (%)
fn geo(u: &Penghubung, rw: f64, rg: f64) -> Geo {
    let or = |v: f64, d: f64| if v == 0.0 || v.is_nan() { d } else { v };
    let l = hypot(u.b[0] - u.a[0], u.b[1] - u.a[1]);
    Geo { g: 0.01f64.max(if u.g > 0.0 { u.g } else { or(rg, 10.0) } / 100.0), w: or(rw, 12.0), l, ux: (u.b[0] - u.a[0]) / l, uy: (u.b[1] - u.a[1]) / l }
}

/// (jarak sepanjang jalan penghubung, jarak tegak lurus)
fn posisi(u: &Penghubung, g: &Geo, x: f64, y: f64) -> (f64, f64) {
    ((x - u.a[0]) * g.ux + (y - u.a[1]) * g.uy, (-(x - u.a[0]) * g.uy + (y - u.a[1]) * g.ux).abs())
}

/// celah sambungan `gaps` tanpa jalan (garis tengah `c`) yang ujung bawahnya berada di jalan penghubung
pub fn saring_celah(u: &Penghubung, rw: f64, rg: f64, c: &[Vec<[f64; 3]>], gaps: &mut Vec<f64>) {
    let g = geo(u, rw, rg);
    let ujung = |c: &Vec<[f64; 3]>| if c[0][2] >= c[c.len() - 1][2] { (c[0], c[c.len() - 1]) } else { (c[c.len() - 1], c[0]) };
    for (i, q) in c.iter().enumerate() {
        let e = ujung(q).1;
        let bd = c.iter().enumerate().filter(|x| x.0 != i).map(|x| ujung(x.1).0).filter(|t| (t[2] - e[2]).abs() < 0.6).fold(1e9, |b: f64, t| b.min(hypot(t[0] - e[0], t[1] - e[1])));
        if bd <= 1.5 || bd > 1e8 {
            continue;
        }
        let (s, dn) = posisi(u, &g, e[0], e[1]);
        if s >= 0.0 && s <= g.l && dn <= g.w / 2.0 + 1.5 * g.w && (lnk_z(u.z0, &g, s) - e[2]).abs() <= 0.6 {
            let v: f64 = crate::js::to_fixed(bd, 1).parse().unwrap_or(f64::NAN);
            if let Some(k) = gaps.iter().position(|x| (x - v).abs() < 0.15) {
                gaps.remove(k);
            }
        }
    }
}

/// `lnkJct`: lantai area tambahan di punggungan jalan penghubung = simpang jalan, bukan lantai pit
pub fn simpang(u: &Penghubung, rw: f64, rg: f64, z: f64, pts: &[[f64; 3]]) -> bool {
    let g = geo(u, rw, rg);
    let n = pts.len() as f64;
    let c = pts.iter().fold([0.0; 2], |a, p| [a[0] + p[0], a[1] + p[1]]);
    let (t, dn) = posisi(u, &g, c[0] / n, c[1] / n);
    t > g.w && t < g.l - g.w && dn <= g.w && (lnk_z(u.z0, &g, t) - z).abs() < 0.6
}

/// `labels(S)`: label RL di 3D — crest (tiap bench ke-3 bila lebih dari 8), lantai, dan simpang jalan; di titik paling timur stringnya
#[derive(Clone, Debug, PartialEq)]
pub struct LabelRl {
    pub jenis: JenisLabel,
    pub rl: f64,
    pub p: [f64; 3],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JenisLabel {
    Crest,
    Lantai,
    Simpang,
}
pub fn label_rl(s: &[super::Str], lnk: Option<(&Penghubung, f64, f64)>) -> Vec<LabelRl> {
    let kz = |z: f64| super::klip::js_round(z * 10.0) as i64;
    let mut zs: Vec<i64> = s.iter().filter(|s| s.t == "crest").map(|s| kz(s.z)).collect();
    zs.sort_unstable();
    zs.dedup();
    let n = zs.len();
    let mut ada = std::collections::HashSet::new();
    let (mut out, mut akhir) = (Vec::new(), Vec::new());
    for q in s.iter().filter(|q| !q.pts.is_empty() && matches!(q.t.as_str(), "crest" | "floor")) {
        let crest = q.t == "crest";
        let mut p = q.pts[0];
        for v in &q.pts {
            if v[0] > p[0] {
                p = *v;
            }
        }
        p[2] = q.z + 0.6;
        if !crest && lnk.is_some_and(|(u, w, g)| simpang(u, w, g, q.z, &q.pts)) {
            akhir.push(LabelRl { jenis: JenisLabel::Simpang, rl: q.z, p });
            continue;
        }
        let i = zs.binary_search(&kz(q.z)).unwrap_or(0);
        if (crest && n > 8 && i % 3 != 2 && i != n - 1) || !ada.insert((crest, kz(q.z))) {
            continue;
        }
        out.push(LabelRl { jenis: if crest { JenisLabel::Crest } else { JenisLabel::Lantai }, rl: q.z, p });
    }
    out.append(&mut akhir);
    out
}

fn lnk_z(z0: f64, g: &Geo, s: f64) -> f64 {
    if s <= 0.0 || s >= g.l { z0 } else { z0 + g.g * s.min(g.l - s) }
}

/// `lnkfit`: kemiringan (%) supaya punggungan tepat di RL bench terdekat; `h` = tinggi bench, `g` = kemiringan jalan rencana (%)
pub fn pas_bench(panjang: f64, g: f64, h: f64) -> f64 {
    let h = if h > 0.0 { h } else { 10.0 };
    let k = 1f64.max(js_round(0.01f64.max(g / 100.0) * panjang / 2.0 / h));
    js_round(100.0 * k * h / (panjang / 2.0) * 1000.0) / 1000.0
}
