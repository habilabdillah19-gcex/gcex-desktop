//! Permukaan lantai dan atap satu poligon dari titik pick-up atau permukaan yang dimuat (`amfloor.js`, `amroof.js`).
use super::impor::NamaBerkas;
use super::{AsMined, Atap, Titik, jarak_tepi, median};
use crate::flitch::bulat;
use crate::js::{self, r_fixed};
use crate::mesh::Mesh;
use crate::poligon::{P2, dalam, di_garis};
use crate::tin::{Tin, tinz};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

/// Pita elevasi dan jarak titik yang dipakai
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pita {
    pub lo: f64,
    pub hi: f64,
    pub jarak: f64,
}
/// Titik di dalam pita satu flitch, untuk laporan
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ringkas {
    pub semua: usize,
    pub di_pita: usize,
    pub di_bawah: usize,
    pub di_atas: usize,
    pub tanpa_z: usize,
    /// median, rata-rata, min, maks titik di pita
    pub z: Option<[f64; 4]>,
}

pub(crate) struct Bentuk<'a> {
    pub p: &'a [P2],
    pub b: [f64; 4],
    /// tanggal poligon
    pub tgl: &'a str,
}
impl Bentuk<'_> {
    fn dekat(&self, x: f64, y: f64, j: f64) -> bool {
        let b = self.b;
        !(x < b[0] - j || x > b[1] + j || y < b[2] - j || y > b[3] + j) && (di_garis(self.p, x, y) || dalam(self.p, x, y) || jarak_tepi(self.p, x, y) <= j)
    }
}

enum Isi {
    Rata(f64),
    Titik { p: Vec<[f64; 3]>, kisi: Option<HashMap<(i64, i64), Vec<u32>>>, tin: Option<Tin>, lo: f64, hi: f64 },
    Mesh { acuan: f64, ganda: Cell<usize> },
}
/// Permukaan z(x, y). `ok` = `false`: memakai RL nominal.
pub struct Permukaan<'a> {
    pub ok: bool,
    pub n: usize,
    pub zmin: f64,
    pub zmaks: f64,
    pub med: f64,
    isi: Isi,
    mesh: Option<&'a IndeksMesh<'a>>,
    /// lantai saja: poligon flitch di bawahnya yang digali di hari yang sama, dan atapnya
    bawah: Vec<Bawah<'a>>,
}
struct Bawah<'a> {
    titik: Vec<P2>,
    /// RL atas flitch itu
    top: f64,
    /// tepat di bawah flitch ini, bukan berselang
    tepat: bool,
    atap: Option<Permukaan<'a>>,
}
const KS: f64 = 5.0;
fn idw(p: impl Iterator<Item = [f64; 3]>, x: f64, y: f64) -> f64 {
    let (mut sw, mut sz) = (0.0, 0.0);
    for q in p {
        let (dx, dy) = (q[0] - x, q[1] - y);
        let d2 = dx * dx + dy * dy;
        if d2 < 1e-6 {
            return q[2];
        }
        let w = 1.0 / d2;
        sw += w;
        sz += w * q[2];
    }
    sz / sw
}
impl<'a> Permukaan<'a> {
    fn nominal(z: f64, n: usize) -> Permukaan<'a> {
        Permukaan { ok: false, n, zmin: z, zmaks: z, med: z, isi: Isi::Rata(z), mesh: None, bawah: vec![] }
    }
    fn dari_titik(t: Vec<[f64; 3]>, lo: f64, hi: f64) -> Permukaan<'a> {
        let n = t.len();
        let mut z: Vec<f64> = t.iter().map(|q| q[2]).collect();
        z.sort_by(f64::total_cmp);
        let kisi = (n > 300).then(|| {
            let mut h: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
            t.iter().enumerate().for_each(|(i, q)| h.entry(((q[0] / KS).floor() as i64, (q[1] / KS).floor() as i64)).or_default().push(i as u32));
            h
        });
        let tin = tinz(&t, 0.0, false);
        Permukaan { ok: true, n, zmin: z[0], zmaks: z[n - 1], med: median(&z), isi: Isi::Titik { p: t, kisi, tin, lo, hi }, mesh: None, bawah: vec![] }
    }
    /// permukaannya bukan RL nominal di seluruh poligon
    pub fn dipakai(&self) -> bool {
        self.ok || !self.bawah.is_empty()
    }
    /// NaN hanya di luar permukaan yang dimuat
    pub fn z(&self, x: f64, y: f64) -> f64 {
        let mut z = self.z_sendiri(x, y);
        // galian di bawah atap flitch bawah milik flitch bawah itu; tanpa ini terhitung di dua flitch
        for b in self.bawah.iter().filter(|b| di_garis(&b.titik, x, y) || dalam(&b.titik, x, y)) {
            let a = b.atap.as_ref().map(|a| a.z(x, y)).filter(|a| a.is_finite()).unwrap_or(b.top);
            z = if b.tepat { a } else { z.max(a) };
        }
        z
    }
    fn z_sendiri(&self, x: f64, y: f64) -> f64 {
        match &self.isi {
            Isi::Rata(z) => *z,
            Isi::Mesh { acuan, ganda } => {
                let (z, n) = self.mesh.unwrap().z(x, y, *acuan);
                ganda.set(ganda.get() + (n > 1) as usize);
                z
            }
            Isi::Titik { p, kisi, tin, lo, hi } => {
                let v = tin.as_ref().and_then(|t| t.z(x, y)).filter(|v| v.is_finite()).unwrap_or_else(|| match kisi {
                    None => idw(p.iter().copied(), x, y),
                    Some(h) => {
                        let (ci, cj) = ((x / KS).floor() as i64, (y / KS).floor() as i64);
                        let mut l: Vec<u32> = vec![];
                        for r in 0..40i64 {
                            if l.len() >= 16 {
                                break;
                            }
                            for i in ci - r..=ci + r {
                                for j in cj - r..=cj + r {
                                    if (i - ci).abs().max((j - cj).abs()) == r
                                        && let Some(c) = h.get(&(i, j))
                                    {
                                        l.extend(c);
                                    }
                                }
                            }
                        }
                        if l.len() > 16 {
                            // urutan dan pembulatan sama dengan pembanding di HTML
                            l.sort_by(|&a, &b| {
                                let (a, b) = (p[a as usize], p[b as usize]);
                                let d = (a[0] - x) * (a[0] - x) + (a[1] - y) * (a[1] - y) - (b[0] - x) * (b[0] - x) - (b[1] - y) * (b[1] - y);
                                d.partial_cmp(&0.0).unwrap()
                            });
                            l.truncate(16);
                        }
                        idw(l.iter().map(|&i| p[i as usize]), x, y)
                    }
                });
                if v < *lo {
                    *lo
                } else if v > *hi {
                    *hi
                } else {
                    v
                }
            }
        }
    }
    /// titik yang mengenai lebih dari satu segitiga: yang dipilih mungkin solid tertutup, bukan permukaan
    pub fn ganda(&self) -> usize {
        match &self.isi {
            Isi::Mesh { ganda, .. } => ganda.get(),
            _ => 0,
        }
    }
}

/// `amRoofIndex`: segitiga per sel kisi
pub struct IndeksMesh<'a> {
    m: &'a Mesh,
    x: [f64; 2],
    y: [f64; 2],
    s: [f64; 2],
    h: HashMap<(i64, i64), Vec<u32>>,
}
impl<'a> IndeksMesh<'a> {
    pub fn baru(m: &'a Mesh) -> IndeksMesh<'a> {
        let (mut x, mut y) = ([f64::INFINITY, f64::NEG_INFINITY], [f64::INFINITY, f64::NEG_INFINITY]);
        for v in &m.v {
            x = [x[0].min(v[0]), x[1].max(v[0])];
            y = [y[0].min(v[1]), y[1].max(v[1])];
        }
        let n = bulat((m.t.len() as f64 / 2.0).sqrt()).clamp(1.0, 400.0);
        let s = [((x[1] - x[0]) / n).max(1e-6), ((y[1] - y[0]) / n).max(1e-6)];
        let mut h: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
        for (t, k) in m.t.iter().enumerate() {
            let v = k.map(|i| m.v[i as usize]);
            let r = |k: usize, a: f64, s: f64| {
                let (lo, hi) = (v[0][k].min(v[1][k]).min(v[2][k]), v[0][k].max(v[1][k]).max(v[2][k]));
                ((lo - a) / s).floor() as i64..=((hi - a) / s).floor() as i64
            };
            for i in r(0, x[0], s[0]) {
                for j in r(1, y[0], s[1]) {
                    h.entry((i, j)).or_default().push(t as u32);
                }
            }
        }
        IndeksMesh { m, x, y, s, h }
    }
    fn sel(&self, x: f64, y: f64) -> (i64, i64) {
        (((x - self.x[0]) / self.s[0]).floor() as i64, ((y - self.y[0]) / self.s[1]).floor() as i64)
    }
    /// Z yang terdekat dengan `acuan`, dan jumlah segitiga yang kena
    fn z(&self, x: f64, y: f64, acuan: f64) -> (f64, usize) {
        let (mut z, mut jarak, mut n) = (f64::NAN, f64::INFINITY, 0);
        if x < self.x[0] || x > self.x[1] || y < self.y[0] || y > self.y[1] {
            return (z, 0);
        }
        for &t in self.h.get(&self.sel(x, y)).into_iter().flatten() {
            let [a, b, c] = self.m.t[t as usize].map(|i| self.m.v[i as usize]);
            let d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if d.abs() < 1e-12 {
                continue;
            }
            let w1 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / d;
            let w2 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / d;
            let w3 = 1.0 - w1 - w2;
            if w1 < -1e-9 || w2 < -1e-9 || w3 < -1e-9 {
                continue;
            }
            let q = w1 * a[2] + w2 * b[2] + w3 * c[2];
            n += 1;
            if (q - acuan).abs() < jarak {
                jarak = (q - acuan).abs();
                z = q;
            }
        }
        (z, n)
    }
    /// Z tertinggi segitiga di sel yang disentuh kotak poligon
    fn tertinggi(&self, b: [f64; 4]) -> f64 {
        let (a, z) = (self.sel(b[0], b[2]), self.sel(b[1], b[3]));
        let mut lihat = HashSet::new();
        let mut r = f64::NEG_INFINITY;
        // sel di luar kisi kosong, jadi tidak perlu dikunjungi
        for i in a.0.max(0)..=z.0.min(400) {
            for j in a.1.max(0)..=z.1.min(400) {
                for &t in self.h.get(&(i, j)).into_iter().flatten() {
                    if lihat.insert(t) {
                        r = self.m.t[t as usize].iter().fold(r, |r, &k| r.max(self.m.v[k as usize][2]));
                    }
                }
            }
        }
        r
    }
}

/// Titik dari beberapa tanggal pick-up tidak boleh bercampur menjadi satu permukaan. Lantai: tanggal pertama sejak tanggal
/// poligon yang punya ≥ 3 titik di pita, karena pick-up yang masih setinggi atap tidak masuk pita lantai. Atap: tanggal
/// terakhir sampai tanggal poligon. Tidak ada: tanggal terdekat di sisi lain. Titik tanpa tanggal selalu ikut.
fn satu_tanggal(t: Vec<&Titik>, tgl: &str, atap: bool) -> Vec<[f64; 3]> {
    let mut n = NamaBerkas::default();
    let mut h = std::collections::BTreeMap::<String, usize>::new();
    let d: Vec<String> = t.iter().map(|q| n.tanggal(&q.berkas).to_string()).collect();
    d.iter().filter(|d| !d.is_empty()).for_each(|d| *h.entry(d.clone()).or_default() += 1);
    let cukup = || h.iter().filter(|q| *q.1 >= 3).map(|q| q.0.as_str());
    let pilih = if atap { cukup().rfind(|d| *d <= tgl).or(cukup().next()) } else { cukup().find(|d| *d >= tgl).or(cukup().next_back()) };
    t.iter().zip(&d).filter(|(_, d)| d.is_empty() || pilih.is_none_or(|p| p == d.as_str())).map(|(q, _)| q.p).collect()
}

fn pola(k: &str) -> Option<regex::Regex> {
    if k.is_empty() { None } else { regex::RegexBuilder::new(k).case_insensitive(true).build().ok() }
}
impl AsMined {
    /// `amFloorPar`
    pub fn pita_lantai(&self, b: [f64; 2]) -> Pita {
        let r = &self.reg;
        let up = r.fl_atas.unwrap_or(r_fixed(0.6 * (b[0] - b[1]), 2)).max(0.0);
        Pita { lo: b[1] - r.fl_bawah.unwrap_or(2.0).max(0.0), hi: (b[0] - 0.05).min(b[1] + up), jarak: r.fl_jarak.unwrap_or(2.0).max(0.0) }
    }
    /// `amRoofPar`
    pub fn pita_atap(&self, b: [f64; 2]) -> Pita {
        let r = &self.reg;
        let dn = r.rf_bawah.unwrap_or(r_fixed(0.6 * (b[0] - b[1]), 2)).max(0.0);
        Pita { lo: (b[1] + 0.05).max(b[0] - dn), hi: b[0] + r.rf_atas.unwrap_or(2.0).max(0.0), jarak: r.rf_jarak.unwrap_or(2.0).max(0.0) }
    }
    fn titik_pita<'t>(l: &'t [Titik], f: Pita, kode: &str, o: &Bentuk) -> Vec<&'t Titik> {
        let re = pola(kode);
        l.iter()
            .filter(|q| q.p[2].is_finite() && !(q.p[2] < f.lo || q.p[2] > f.hi) && re.as_ref().is_none_or(|r| r.is_match(&q.kode) || r.is_match(&q.id)) && o.dekat(q.p[0], q.p[1], f.jarak))
            .collect()
    }
    /// `amFloorFn`
    pub(crate) fn lantai<'a>(&self, o: &Bentuk, b: [f64; 2], mesh: Option<&'a IndeksMesh<'a>>) -> Permukaan<'a> {
        let f = self.pita_lantai(b);
        let t = satu_tanggal(AsMined::titik_pita(&self.data.lantai, f, &self.reg.fl_kode, o), o.tgl, false);
        let mut r = if t.len() < 3 { Permukaan::nominal(b[1], t.len()) } else { Permukaan::dari_titik(t, f.lo, f.hi) };
        for x in self.di_bawah(o, b) {
            let atap = self.atap(&Bentuk { p: &x.titik, b: x.batas(), tgl: &x.tanggal }, x.b, mesh).filter(|a| a.ok);
            r.zmin = r.zmin.min(atap.as_ref().map_or(x.b[0], |a| a.zmin));
            r.bawah.push(Bawah { titik: x.titik.clone(), top: x.b[0], tepat: (x.b[0] - b[1]).abs() < 1e-6, atap });
        }
        // yang tepat di bawah menggantikan lantai pick-up, jadi harus didahulukan
        r.bawah.sort_by_key(|b| !b.tepat);
        r
    }
    /// Poligon aktif flitch di bawah `b` yang digali di hari yang sama dan mungkin bertampalan
    fn di_bawah<'t>(&'t self, o: &'t Bentuk, b: [f64; 2]) -> impl Iterator<Item = &'t super::Poligon> {
        self.data.poligon.iter().filter(move |x| {
            let g = x.batas();
            x.aktif && x.tanggal == o.tgl && x.b[0] <= b[1] + 1e-6 && !(g[0] >= o.b[1] || g[1] <= o.b[0] || g[2] >= o.b[3] || g[3] <= o.b[2])
        })
    }
    /// Bagian kunci hasil khusus poligon ini: flitch bawah yang ditambah, diubah, atau dimatikan membuatnya kedaluwarsa
    pub(crate) fn kunci_bawah(&self, x: &super::Poligon) -> String {
        if !self.reg.lantai_pickup {
            return String::new();
        }
        let o = Bentuk { p: &x.titik, b: x.batas(), tgl: &x.tanggal };
        self.di_bawah(&o, x.b).map(|q| format!("|b:{},{}", q.id, js::to_fixed(q.luas(), 2))).collect()
    }
    /// `amRoofPts`: titik di pita, ditambah titik berkas ber-RL flitch sama walau Z-nya di luar pita, tanpa titik berkas flitch lain
    fn titik_atap(&self, o: &Bentuk, b: [f64; 2]) -> Vec<[f64; 3]> {
        let f = self.pita_atap(b);
        let mut t = AsMined::titik_pita(&self.data.atap, f, &self.reg.rf_kode, o);
        let bit = |p: [f64; 3]| p.map(|v| (v + 0.0).to_bits());
        let mut n = NamaBerkas::default();
        t.retain(|q| n.flitch(&q.berkas).is_none_or(|x| (x[0] - b[0]).abs() <= 1e-3));
        let ada: HashSet<_> = t.iter().map(|q| bit(q.p)).collect();
        t.extend(
            self.data
                .atap
                .iter()
                .filter(|q| n.flitch(&q.berkas).is_some_and(|x| !((x[0] - b[0]).abs() > 1e-3)) && q.p[2].is_finite() && !ada.contains(&bit(q.p)) && o.dekat(q.p[0], q.p[1], f.jarak)),
        );
        satu_tanggal(t, o.tgl, true)
    }
    /// `amRoofFn`; `None` = RL atas flitch
    pub(crate) fn atap<'a>(&self, o: &Bentuk, b: [f64; 2], mesh: Option<&'a IndeksMesh<'a>>) -> Option<Permukaan<'a>> {
        if self.reg.atap == Atap::Flitch {
            return None;
        }
        if self.reg.atap == Atap::Dtm {
            let Some(m) = mesh else { return Some(Permukaan::nominal(b[0], 0)) };
            let z = m.tertinggi(o.b);
            let z = if z.is_finite() { z.max(b[0]) } else { b[0] };
            return Some(Permukaan { ok: true, n: m.m.t.len(), zmin: b[1], zmaks: z, med: f64::NAN, isi: Isi::Mesh { acuan: b[0], ganda: Cell::new(0) }, mesh: Some(m), bawah: vec![] });
        }
        let f = self.pita_atap(b);
        let t = self.titik_atap(o, b);
        if t.len() < 3 {
            return Some(Permukaan::nominal(b[0], t.len()));
        }
        let mut z: Vec<f64> = t.iter().map(|q| q[2]).collect();
        z.sort_by(f64::total_cmp);
        let mut r = Permukaan::dari_titik(t, f.lo, f.hi);
        if self.reg.atap == Atap::Rata {
            let v = if self.reg.rf_rerata { z.iter().sum::<f64>() / z.len() as f64 } else { r.med };
            (r.zmaks, r.isi) = (v, Isi::Rata(v));
        }
        Some(r)
    }
    /// `amSGKey`: berbeda dari saat dihitung = hasil kedaluwarsa. `sg` = teks setelan SG.
    pub fn kunci_hitung(&self, surpac: bool, u: &crate::pilih::Atur, m: &crate::model::Model, mesh: Option<&Mesh>) -> String {
        let r = &self.reg;
        // yang belum diisi: `undefined` digabung `join` menjadi kosong
        let a = |v: Option<f64>| v.map_or(String::new(), js::angka);
        let mut k = format!("{}|{}|{}", if surpac { "surpac" } else { "clip" }, u.sg_kol, js::angka(if u.sg_kol.is_empty() { u.sg } else { u.sg_kosong(m) }));
        if r.lantai_pickup {
            k += &format!("|fl:tin,{},{},{},{},{}", a(r.fl_bawah), a(r.fl_atas), a(r.fl_jarak), r.fl_kode, self.data.lantai.len());
        }
        match r.atap {
            Atap::Flitch => {}
            Atap::Dtm => k += &format!("|rf:dtm,{},{}", r.rf_model, mesh.map_or(0, |m| m.t.len())),
            _ => {
                let st = if r.rf_rerata { "mean" } else { "" };
                k += &format!("|rf:{},tin,{},{},{},{},{st},{}", r.atap.kode(), a(r.rf_atas), a(r.rf_bawah), a(r.rf_jarak), r.rf_kode, self.data.atap.len());
            }
        }
        // v2 (30 Des 2026): tanggal pick-up dipisah dan sel di luar model diperbaiki; hasil sebelumnya perlu dihitung ulang
        k + "|v2"
    }
    /// `amFloorStat` / `amRoofStat`
    pub fn ringkas_titik(&self, atap: bool, b: [f64; 2]) -> Ringkas {
        let (l, f) = if atap { (&self.data.atap, self.pita_atap(b)) } else { (&self.data.lantai, self.pita_lantai(b)) };
        let mut r = Ringkas { semua: l.len(), ..Default::default() };
        let mut z = vec![];
        for q in l {
            let v = q.p[2];
            if !v.is_finite() {
                r.tanpa_z += 1;
            } else if v < f.lo {
                r.di_bawah += 1;
            } else if v > f.hi {
                r.di_atas += 1;
            } else {
                z.push(v);
            }
        }
        r.di_pita = z.len();
        z.sort_by(f64::total_cmp);
        if !z.is_empty() {
            r.z = Some([median(&z), z.iter().sum::<f64>() / z.len() as f64, z[0], z[z.len() - 1]]);
        }
        r
    }
}
