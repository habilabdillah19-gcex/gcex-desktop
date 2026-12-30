//! Hitungan as-mined satu flitch (`amRun`): sub-blok terkecil block model di dalam poligon, di antara lantai dan atap, dengan
//! kadar yang diperbarui dari sampel baru (kriging selisih) atau diestimasi ulang penuh.
use super::atap::{Bentuk, IndeksMesh, Permukaan};
use super::sampel::{Komposit, Sampel};
use super::{AsMined, Lantai, Param, Poligon, Stat};
use crate::flitch::{bulat, calon};
use crate::js;
use crate::mesh::Mesh;
use crate::model::Model;
use crate::pilih::{Atur, IndeksZ};
use crate::poligon::{P2, dalam, di_garis, luas, potong};
use crate::tin::js_hypot3;
use crate::waktu;
use indexmap::IndexMap;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Kisi sub-blok terkecil (`amGrid`)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kisi {
    pub d: [f64; 3],
    pub o: [f64; 3],
    /// tingkat octree `.mdl`; `None` = bukan kelipatan blok induk
    pub tingkat: Option<u32>,
}
impl Kisi {
    pub fn baru(m: &Model) -> Kisi {
        let kecil = |v: &[f32]| v.iter().fold(f64::INFINITY, |a, b| a.min(*b as f64));
        let d = [kecil(&m.sx), kecil(&m.sy), kecil(&m.sz)];
        let tiga = |k: &str| m.mdl[k].as_array().filter(|a| a.len() >= 3).map(|a| [0, 1, 2].map(|i| a[i].as_f64().unwrap_or(f64::NAN)));
        let o = tiga("origin").unwrap_or([0, 1, 2].map(|k| m.ext[2 * k] - d[k] / 2.0));
        let tingkat = tiga("root").and_then(|r| {
            let l = bulat((r[0] / d[0]).log2());
            (l >= 0.0 && l < 31.0 && (0..3).all(|k| (r[k] / 2f64.powi(l as i32) - d[k]).abs() < 1e-6)).then_some(l as u32)
        });
        Kisi { d, o, tingkat }
    }
    pub fn pusat(&self, i: [i32; 3]) -> [f64; 3] {
        [0, 1, 2].map(|k| self.o[k] + (i[k] as f64 + 0.5) * self.d[k])
    }
    pub fn volume(&self) -> f64 {
        self.d[0] * self.d[1] * self.d[2]
    }
}

/// Satu sub-blok hasil hitungan
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sel {
    pub i: [i32; 3],
    /// nomor blok model; `None` = di luar sebaran model
    pub blok: Option<u32>,
    /// nomor poligon di `Hasil::poligon`
    pub pol: u32,
    /// bagian sel yang terhitung, 0–1
    pub f: f64,
    pub p: [f64; 3],
    /// kadar model dan kadar as-mined
    pub go: f64,
    pub g: f64,
    pub t: f64,
    /// diperbarui / diestimasi dari sampel
    pub est: bool,
    pub ns: u32,
    pub kv: f64,
    pub dmin: f64,
    pub koreksi: f64,
}
/// Elemen lain ikut model: Σ kadar × ton dan ton berkadar
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Jumlah {
    pub vol: f64,
    pub t: f64,
    pub tu: f64,
    /// Σ kadar model × ton, Σ kadar as-mined × ton
    pub go: f64,
    pub ga: f64,
    pub ne: usize,
    pub nf: usize,
    pub el: IndexMap<String, f64>,
    pub elw: IndexMap<String, f64>,
    pub elemen: Vec<String>,
}
/// Hasil satu flitch (`AM.res[...]`)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hasil {
    pub b: [f64; 2],
    pub sel: Vec<Sel>,
    pub jum: Jumlah,
    /// id dan nama poligon yang dihitung
    pub poligon: Vec<(String, String)>,
    pub vol_pol: f64,
    /// volume bila setiap sel dihitung penuh, seperti bila dihitung ulang dari ukuran blok
    pub vol_penuh: f64,
    pub penuh: bool,
    pub attr: String,
    /// luas yang atapnya di bawah lantai (tebal nol), dan luas di luar permukaan atap
    pub jepit: f64,
    pub luar_atap: f64,
    pub ganda: usize,
    /// komposit di luar block model, tidak dipakai
    pub di_luar: usize,
    pub surpac: bool,
    /// poligon terkunci yang dipertahankan, dan selisih tonase bila dihitung ulang
    pub kunci: Option<(usize, f64)>,
}
impl Hasil {
    pub fn id(&self, s: &Sel) -> &str {
        &self.poligon[s.pol as usize].0
    }
}

/// `amCov`: sferis isotropik
fn cov(h: f64, u: &Param) -> f64 {
    let n = |v: f64| if v.is_nan() { 0.0 } else { v };
    let (c0, c1) = (n(u.c0), n(u.c1));
    let a = if u.a.is_nan() || u.a == 0.0 { 1.0 } else { u.a.max(1e-6) };
    if h < 1e-9 {
        return c0 + c1;
    }
    if h >= a {
        return 0.0;
    }
    let r = h / a;
    c1 * (1.0 - 1.5 * r + 0.5 * r * r * r)
}
/// `amSolve`: Gauss-Jordan dengan pivot; matriks `n × (n + 1)` diselesaikan di tempat
fn selesaikan(a: &mut [f64], n: usize) -> Option<Vec<f64>> {
    let w = n + 1;
    for c in 0..n {
        let mut p = c;
        for r in c + 1..n {
            if a[r * w + c].abs() > a[p * w + c].abs() {
                p = r;
            }
        }
        if a[p * w + c].abs() < 1e-12 {
            return None;
        }
        if p != c {
            (0..w).for_each(|k| a.swap(c * w + k, p * w + k));
        }
        for r in (0..n).filter(|r| *r != c) {
            let f = a[r * w + c] / a[c * w + c];
            if f == 0.0 || f.is_nan() {
                continue;
            }
            for k in c..=n {
                a[r * w + k] -= f * a[c * w + k];
            }
        }
    }
    Some((0..n).map(|r| a[r * w + n] / a[r * w + r]).collect())
}
fn jarak(a: [f64; 3], b: [f64; 3]) -> f64 {
    js_hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}
/// `amModelAt`: blok yang memuat titik
fn blok_di(m: &Model, zix: Option<&IndeksZ>, p: [f64; 3]) -> Option<usize> {
    let kena = |i: usize| (m.z[i] - p[2]).abs() <= m.sz[i] as f64 / 2.0 && (m.x[i] - p[0]).abs() <= m.sx[i] as f64 / 2.0 && (m.y[i] - p[1]).abs() <= m.sy[i] as f64 / 2.0;
    match zix {
        Some(z) => z.calon(p[2], p[2]).into_iter().map(|i| i as usize).find(|&i| kena(i)),
        None => (0..m.n).find(|&i| kena(i)),
    }
}

struct Krig<'a> {
    u: &'a Param,
    k: &'a [Komposit],
    r: f64,
    min: usize,
    maks: usize,
    dp: Vec<[f64; 3]>,
    cbb: f64,
}
struct Kadar {
    g: f64,
    kv: f64,
    ns: usize,
    dmin: f64,
    koreksi: f64,
    est: bool,
}
type Ember = HashMap<[i64; 3], Vec<u32>>;
impl Krig<'_> {
    fn sel(&self, p: [f64; 3]) -> [i64; 3] {
        p.map(|v| (v / self.r).floor() as i64)
    }
    /// `selisih` = nilai per komposit terhadap model; `None` = Ordinary Kriging kadar asli
    fn hitung(&self, h: &Ember, p: [f64; 3], go: f64, selisih: Option<&[f64]>) -> Kadar {
        let g = self.sel(p);
        let mut d: Vec<(f64, u32)> = vec![];
        for a in -1..=1 {
            for b in -1..=1 {
                for c in -1..=1 {
                    for &j in h.get(&[g[0] + a, g[1] + b, g[2] + c]).into_iter().flatten() {
                        let q = jarak(self.k[j as usize].p, p);
                        if q <= self.r {
                            d.push((q, j));
                        }
                    }
                }
            }
        }
        d.sort_by(|a, b| a.0.total_cmp(&b.0));
        d.truncate(self.maks);
        let n = d.len();
        let dmin = d.first().map_or(f64::NAN, |q| q.0);
        if n < self.min {
            return Kadar { g: go, kv: f64::NAN, ns: n, dmin, koreksi: 0.0, est: false };
        }
        let ok = selisih.is_none();
        let (w, t) = (n + ok as usize, n + ok as usize + 1);
        let mut a = vec![0.0; w * t];
        for i in 0..n {
            let q = self.k[d[i].1 as usize].p;
            for j in 0..n {
                a[i * t + j] = cov(jarak(q, self.k[d[j].1 as usize].p), self.u);
            }
            if ok {
                a[i * t + n] = 1.0;
                a[n * t + i] = 1.0;
            }
            let cb: f64 = self.dp.iter().fold(0.0, |s, e| s + cov(js_hypot3(q[0] - (p[0] + e[0]), q[1] - (p[1] + e[1]), q[2] - (p[2] + e[2])), self.u));
            a[i * t + w] = cb / self.dp.len() as f64;
        }
        if ok {
            a[n * t + w] = 1.0;
        }
        let kanan: Vec<f64> = (0..n).map(|i| a[i * t + w]).collect();
        let b = selesaikan(&mut a, w);
        let mut kv = self.cbb;
        let mut jumlah = |b: &[f64], v: &dyn Fn(usize) -> f64| {
            let mut s = 0.0;
            for i in 0..n {
                s += b[i] * v(d[i].1 as usize);
                kv -= b[i] * kanan[i];
            }
            s
        };
        let (g, koreksi) = match (&b, selisih) {
            (Some(b), Some(r)) => {
                let s = jumlah(b, &|j| r[j]);
                (f64::max(0.0, if go.is_finite() { go } else { 0.0 } + s), s)
            }
            (None, Some(_)) => (f64::max(0.0, if go.is_finite() { go } else { 0.0 }), 0.0),
            (Some(b), None) => (jumlah(b, &|j| self.k[j].g), f64::NAN),
            (None, None) => {
                let (mut sw, mut sg) = (0.0, 0.0);
                for q in &d {
                    let w = 1.0 / f64::max(0.01, q.0 * q.0);
                    sw += w;
                    sg += w * self.k[q.1 as usize].g;
                }
                (sg / sw, f64::NAN)
            }
        };
        if ok && let Some(b) = &b {
            kv -= b[n];
        }
        Kadar { g, kv: if b.is_some() { kv } else { f64::NAN }, ns: n, dmin, koreksi, est: true }
    }
}
/// `+v || d`
fn atau(v: f64, d: f64) -> f64 {
    if v.is_nan() || v == 0.0 { d } else { v }
}
/// `elQ…`: penjumlah elemen satu poligon / satu flitch
struct Elemen<'a> {
    nama: &'a [String],
    kol: &'a [Option<&'a Vec<f32>>],
    s: Vec<[f64; 2]>,
}
impl<'a> Elemen<'a> {
    fn baru(nama: &'a [String], kol: &'a [Option<&'a Vec<f32>>]) -> Elemen<'a> {
        Elemen { nama, kol, s: vec![[0.0; 2]; nama.len()] }
    }
    fn tambah(&mut self, blok: Option<u32>, t: f64) {
        let Some(i) = blok else { return };
        for (s, k) in self.s.iter_mut().zip(self.kol) {
            if let Some(v) = k.map(|k| k[i as usize] as f64).filter(|v| v.is_finite()) {
                s[0] += v * t;
                s[1] += t;
            }
        }
    }
    /// kadar elemen utama diganti kadar as-mined
    fn hasil(&self, ga: f64) -> (IndexMap<String, f64>, IndexMap<String, f64>) {
        let mut el: IndexMap<String, f64> = self.nama.iter().zip(&self.s).map(|(n, s)| (n.clone(), if s[1] != 0.0 { s[0] / s[1] } else { f64::NAN })).collect();
        let elw = self.nama.iter().zip(&self.s).map(|(n, s)| (n.clone(), s[1])).collect();
        if let Some(n) = self.nama.first().filter(|_| ga.is_finite()) {
            el.insert(n.clone(), ga);
        }
        (el, elw)
    }
}

pub struct Bahan<'a> {
    pub m: &'a Model,
    pub u: &'a Atur,
    pub zix: Option<&'a IndeksZ>,
    pub kisi: Kisi,
    pub sampel: &'a Sampel,
    /// `true` = blok utuh bila titik tengahnya di dalam (cara Surpac)
    pub surpac: bool,
    /// permukaan yang dimuat, untuk atap dari DTM
    pub mesh: &'a [Arc<Mesh>],
}

pub const TEROTASI: &str = "Block model ini terotasi. As-mined belum mendukung block model terotasi: hasilnya akan salah, jadi tidak dihitung.";
pub const TANPA_POLIGON: &str = "Belum ada poligon as-mined aktif di flitch ini. Digit atau impor boundary dulu.";
pub const TANPA_SAMPEL: &str = "Estimasi ulang penuh butuh data sampel. Impor collar dan assay dulu, atau pakai cara Perbarui model GC.";

/// Hitung flitch `b`. Hasil per poligon juga ditulis ke `am.data.poligon[..].st`, kecuali poligon terkunci: angkanya tetap.
/// `lama` = hasil flitch ini sebelumnya, untuk mempertahankan sub-blok poligon terkunci.
pub fn hitung(am: &mut AsMined, h: &Bahan, b: [f64; 2], lama: Option<&Hasil>, ms: i64) -> Result<Hasil, String> {
    let (m, u) = (h.m, am.par.clone());
    // `bmrot.js`: kisi as-mined sejajar sumbu lapangan
    if m.rot.is_some() {
        return Err(TEROTASI.into());
    }
    let pol: Vec<Poligon> = am.data.di_flitch(b).filter(|x| x.aktif).cloned().collect();
    if pol.is_empty() {
        return Err(TANPA_POLIGON.into());
    }
    // satu titik nyasar membuat kisinya milyaran sel
    const BATAS_KOLOM: f64 = 5e6;
    if let Some(x) = pol.iter().find(|x| {
        let g = x.batas();
        (g[1] - g[0]) / h.kisi.d[0] * ((g[3] - g[2]) / h.kisi.d[1]) > BATAS_KOLOM
    }) {
        return Err(format!("Poligon {} terlalu luas untuk ukuran sel block model ini; kemungkinan ada titik yang letaknya salah. Periksa lewat Edit bentuk.", if x.nama.is_empty() { &x.id } else { &x.nama }));
    }
    if u.penuh && h.sampel.komposit.is_empty() {
        return Err(TANPA_SAMPEL.into());
    }
    let mesh = h.mesh.iter().find(|x| x.nama == am.reg.rf_model && am.reg.atap == super::Atap::Dtm).map(|x| &**x);
    let im = mesh.map(IndeksMesh::baru);
    let Kisi { d: [dx, dy, dz], o, .. } = h.kisi;
    let ca = dx * dy;
    let bentuk: Vec<Bentuk> = pol.iter().map(|x| Bentuk { p: &x.titik, b: x.batas(), tgl: &x.tanggal }).collect();
    let lantai: Option<Vec<Permukaan>> = am.reg.lantai_pickup.then(|| bentuk.iter().map(|q| am.lantai(q, b, im.as_ref())).collect());
    let atap: Vec<Option<Permukaan>> = bentuk.iter().map(|q| am.atap(q, b, im.as_ref())).collect();
    let (mut lo, mut hi) = (b[1], b[0]);
    lantai.iter().flatten().filter(|f| f.dipakai()).for_each(|f| lo = lo.min(f.zmin));
    atap.iter().flatten().filter(|f| f.ok).for_each(|f| hi = hi.max(f.zmaks));
    let ix = calon(m, h.zix, [hi, lo]);
    let bawah = |z: f64| ((z - o[2]) / dz + 1e-9).floor() as i32;
    let atas = |z: f64| ((z - o[2]) / dz - 1e-9).ceil() as i32 - 1;
    let mut sel: Vec<Sel> = vec![];
    let mut ada: HashSet<([i32; 3], u32)> = HashSet::new();
    let mut taruh = |i: [i32; 3], pol: u32, blok: Option<u32>, f: f64| {
        if ada.insert((i, pol)) {
            sel.push(Sel { i, blok, pol, f, p: [0.0; 3], go: f64::NAN, g: f64::NAN, t: 0.0, est: false, ns: 0, kv: f64::NAN, dmin: f64::NAN, koreksi: 0.0 });
        }
    };
    // sel milik blok model, termasuk blok yang titik tengahnya di luar poligon: bukan "di luar sebaran model"
    let mut model: HashSet<[i32; 3]> = HashSet::new();
    let kolom = |g: [f64; 4]| [[((g[0] - o[0]) / dx).floor() as i32, ((g[1] - o[0]) / dx).ceil() as i32], [((g[2] - o[1]) / dy).floor() as i32, ((g[3] - o[1]) / dy).ceil() as i32]];
    let di = |p: &[P2], x: f64, y: f64| di_garis(p, x, y) || dalam(p, x, y);
    let (mut jepit, mut luar) = (0.0, 0.0);
    // lantai dan atap yang benar-benar dari pick-up / permukaan
    let fl = |k: usize| lantai.as_ref().map(|l| &l[k]).filter(|f| f.dipakai());
    let rf = |k: usize| atap[k].as_ref().filter(|f| f.ok);
    for (k, q) in bentuk.iter().enumerate() {
        let (f0, r0, g) = (fl(k), rf(k), q.b);
        let (z0, z1) = (bawah(f0.map_or(b[1], |f| f.zmin)), atas(r0.map_or(b[0], |f| f.zmaks)));
        let kolom = kolom(g);
        for &t in &ix {
            let i = t as usize;
            let (c, s) = ([m.x[i], m.y[i], m.z[i]], [m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0, m.sz[i] as f64 / 2.0]);
            if c[0] + s[0] <= g[0] || c[0] - s[0] >= g[1] || c[1] + s[1] <= g[2] || c[1] - s[1] >= g[3] {
                continue;
            }
            let r = [0, 1, 2].map(|k| [bulat((c[k] - s[k] - o[k]) / h.kisi.d[k]) as i32, bulat((c[k] + s[k] - o[k]) / h.kisi.d[k]) as i32]);
            if h.surpac {
                for x in r[0][0].max(kolom[0][0])..r[0][1].min(kolom[0][1]) {
                    for y in r[1][0].max(kolom[1][0])..r[1][1].min(kolom[1][1]) {
                        model.extend((r[2][0].max(z0)..r[2][1].min(z1 + 1)).map(|z| [x, y, z]));
                    }
                }
                let dasar = f0.map_or(b[1], |f| f.z(c[0], c[1]));
                let puncak = Some(r0.map_or(b[0], |f| f.z(c[0], c[1]))).filter(|z| z.is_finite()).unwrap_or(b[0]);
                if !(c[2] > dasar + 1e-9 && c[2] <= puncak + 1e-9) || !di(q.p, c[0], c[1]) {
                    continue;
                }
                for x in r[0][0]..r[0][1] {
                    for y in r[1][0]..r[1][1] {
                        for z in r[2][0]..r[2][1] {
                            taruh([x, y, z], k as u32, Some(t), 1.0);
                        }
                    }
                }
                continue;
            }
            let [(x0, x1), (y0, y1)] = [0, 1].map(|k| (r[k][0].max(kolom[k][0]), r[k][1].min(kolom[k][1])));
            let (z0, z1) = (z0.max(r[2][0]), z1.min(r[2][1] - 1));
            if z1 < z0 {
                continue;
            }
            for x in x0..x1 {
                for y in y0..y1 {
                    let (px, py) = (o[0] + x as f64 * dx, o[1] + y as f64 * dy);
                    let af = potong(q.p, [px, px + dx, py, py + dy]) / ca;
                    if af <= 1e-9 {
                        continue;
                    }
                    let af = af.min(1.0);
                    let dasar = f0.map_or(b[1], |f| f.z(px + dx / 2.0, py + dy / 2.0));
                    let mut puncak = r0.map_or(b[0], |f| f.z(px + dx / 2.0, py + dy / 2.0));
                    if !puncak.is_finite() {
                        luar += af * ca;
                        puncak = b[0];
                    }
                    if puncak <= dasar + 1e-9 {
                        jepit += af * ca;
                        continue;
                    }
                    for z in z0..=z1 {
                        let zb = o[2] + z as f64 * dz;
                        let zf = ((zb + dz).min(puncak) - zb.max(dasar)) / dz;
                        if zf > 1e-9 {
                            taruh([x, y, z], k as u32, Some(t), af * zf.min(1.0));
                        }
                    }
                }
            }
        }
    }
    // sel di luar sebaran model: kisi sama, tanpa kadar model
    for (k, q) in bentuk.iter().enumerate() {
        let (f0, r0, g) = (fl(k), rf(k), q.b);
        let (z0, z1) = (bawah(f0.map_or(b[1], |f| f.zmin)), atas(r0.map_or(b[0], |f| f.zmaks)));
        let kolom = kolom(g);
        for x in kolom[0][0]..kolom[0][1] {
            for y in kolom[1][0]..kolom[1][1] {
                let (px, py) = (o[0] + x as f64 * dx, o[1] + y as f64 * dy);
                let (xc, yc) = (px + dx / 2.0, py + dy / 2.0);
                let af = if h.surpac {
                    if !di(q.p, xc, yc) {
                        continue;
                    }
                    1.0
                } else {
                    let a = potong(q.p, [px, px + dx, py, py + dy]) / ca;
                    if a <= 1e-9 {
                        continue;
                    }
                    a.min(1.0)
                };
                let dasar = f0.map_or(b[1], |f| f.z(xc, yc));
                let puncak = Some(r0.map_or(b[0], |f| f.z(xc, yc))).filter(|z| z.is_finite()).unwrap_or(b[0]);
                if !h.surpac && puncak <= dasar + 1e-9 {
                    continue;
                }
                for z in z0..=z1 {
                    if h.surpac {
                        let zc = o[2] + (z as f64 + 0.5) * dz;
                        if zc > dasar + 1e-9 && zc <= puncak + 1e-9 && !model.contains(&[x, y, z]) {
                            taruh([x, y, z], k as u32, None, 1.0);
                        }
                    } else {
                        let zb = o[2] + z as f64 * dz;
                        let zf = ((zb + dz).min(puncak) - zb.max(dasar)) / dz;
                        if zf > 1e-9 {
                            taruh([x, y, z], k as u32, None, af * zf.min(1.0));
                        }
                    }
                }
            }
        }
    }
    let ganda = atap.iter().flatten().map(Permukaan::ganda).sum();

    // ---- kadar
    let gm = m.num.get(&u.attr);
    let kadar = |i: usize| gm.map_or(f64::NAN, |g| g[i] as f64);
    let komp = &h.sampel.komposit;
    let selisih: Vec<f64> = if u.penuh { vec![] } else { komp.iter().map(|q| q.g - blok_di(m, h.zix, q.p).map_or(f64::NAN, kadar)).map(|r| if r.is_finite() { r } else { f64::NAN }).collect() };
    let r = atau(u.radius, 15.0).max(0.1);
    let nd = atau(u.nd, 2.0).clamp(1.0, 4.0);
    let mut dp = vec![];
    let langkah: Vec<f64> = (0..).map(f64::from).take_while(|a| *a < nd).map(|a| (a + 0.5) / nd - 0.5).collect();
    for a in &langkah {
        for b in &langkah {
            for c in &langkah {
                dp.push([a * dx, b * dy, c * dz]);
            }
        }
    }
    let mut cbb = 0.0;
    for p in &dp {
        for q in &dp {
            cbb += cov(jarak(*p, *q), &u);
        }
    }
    cbb /= (dp.len() * dp.len()) as f64;
    let min = atau(u.min, 1.0).max(1.0);
    let maks = atau(u.maks, 12.0).max(min);
    let kr = Krig { u: &u, k: komp, r, min: min.ceil() as usize, maks: maks as usize, dp, cbb };
    let (mut hs, mut hf) = (Ember::new(), Ember::new());
    for (j, q) in komp.iter().enumerate() {
        let k = kr.sel(q.p);
        hf.entry(k).or_default().push(j as u32);
        if u.penuh || selisih[j].is_finite() {
            hs.entry(k).or_default().push(j as u32);
        }
    }
    let sg = h.u.sg_blok(m);
    let sg_luar = if m.num.contains_key(&h.u.sg_kol) { h.u.sg_kosong(m) } else { h.u.sg };
    let elemen = crate::elemen::daftar(m, &h.u.sg_kol, &u.attr, &h.u.centang(m));
    let kol: Vec<Option<&Vec<f32>>> = elemen.iter().map(|a| m.num.get(a)).collect();
    let (ag, sx) = (m.num.get(&am.reg.ag), m.num.get(&am.reg.sulfida));
    let syarat: Vec<&String> = am.reg.kelas.iter().filter_map(|k| Some(&k.syarat.as_ref()?.0)).collect::<indexmap::IndexSet<_>>().into_iter().collect();
    let kol_sy: Vec<Option<&Vec<f32>>> = syarat.iter().map(|a| m.num.get(*a)).collect();
    #[derive(Default, Clone)]
    struct P {
        n: usize,
        ne: usize,
        v: f64,
        t: f64,
        tu: f64,
        ga: f64,
        go: f64,
        ag: [f64; 2],
        sx: [f64; 2],
        sy: Vec<[f64; 2]>,
    }
    let mut per: Vec<(P, Elemen)> = pol.iter().map(|_| (P { sy: vec![[0.0; 2]; syarat.len()], ..Default::default() }, Elemen::baru(&elemen, &kol))).collect();
    let mut se = Elemen::baru(&elemen, &kol);
    let mut j = Jumlah { elemen: elemen.clone(), ..Default::default() };
    let v0 = dx * dy * dz;
    // kriging dibagi ke beberapa utas; penjumlahannya tetap berurutan
    let nilai: Vec<Kadar> = {
        let satu = |c: &Sel| {
            let p = h.kisi.pusat(c.i);
            let go = c.blok.map_or(f64::NAN, |i| kadar(i as usize));
            let perbarui = !u.penuh && c.blok.is_some();
            kr.hitung(if !u.penuh && c.blok.is_none() { &hf } else { &hs }, p, go, perbarui.then_some(&selisih[..]))
        };
        let n = std::thread::available_parallelism().map_or(1, |n| n.get());
        let potongan = sel.len().div_ceil(n).max(256);
        std::thread::scope(|s| {
            let t: Vec<_> = sel.chunks(potongan).map(|c| s.spawn(move || c.iter().map(satu).collect::<Vec<_>>())).collect();
            t.into_iter().flat_map(|t| t.join().unwrap()).collect()
        })
    };
    for (c, k) in sel.iter_mut().zip(nilai) {
        c.p = h.kisi.pusat(c.i);
        c.go = c.blok.map_or(f64::NAN, |i| kadar(i as usize));
        (c.g, c.kv, c.ns, c.dmin, c.koreksi, c.est) = (k.g, k.kv, k.ns as u32, k.dmin, k.koreksi, k.est);
        let v = v0 * c.f;
        let t = v * c.blok.map_or(sg_luar, |i| sg(i as usize));
        c.t = t;
        let (q, e) = &mut per[c.pol as usize];
        j.vol += v;
        j.t += t;
        q.n += 1;
        q.v += v;
        q.t += t;
        if c.go.is_finite() {
            j.go += c.go * t;
            q.go += c.go * t;
        }
        if c.g.is_finite() {
            j.ga += c.g * t;
            q.ga += c.g * t;
        }
        if c.est {
            j.ne += 1;
            j.tu += t;
            q.ne += 1;
            q.tu += t;
        } else {
            j.nf += 1;
        }
        for (a, s) in [(ag, &mut q.ag), (sx, &mut q.sx)].into_iter().chain(kol_sy.iter().copied().zip(&mut q.sy)) {
            if let Some(x) = a.zip(c.blok).map(|(a, i)| a[i as usize] as f64).filter(|x| x.is_finite()) {
                s[0] += x * t;
                s[1] += t;
            }
        }
        e.tambah(c.blok, t);
        se.tambah(c.blok, t);
    }
    let bagi = |a: f64, b: f64| if b != 0.0 { a / b } else { f64::NAN };
    (j.el, j.elw) = se.hasil(bagi(j.ga, j.t));
    let kunci = am.kunci_hitung(h.surpac, h.u, m, mesh);
    let waktu = waktu::iso(ms);
    let mut o = Hasil {
        b,
        poligon: pol.iter().map(|x| (x.id.clone(), x.nama.clone())).collect(),
        vol_pol: pol.iter().fold(0.0, |s, x| s + luas(&x.titik)) * (b[0] - b[1]),
        vol_penuh: sel.len() as f64 * dx * dy * dz,
        penuh: u.penuh,
        attr: u.attr.clone(),
        jepit,
        luar_atap: luar,
        ganda,
        di_luar: selisih.iter().filter(|r| !r.is_finite()).count(),
        surpac: h.surpac,
        jum: j,
        sel,
        kunci: None,
    };
    let mut beku: Vec<(String, Stat, Stat)> = vec![];
    for (k, x) in pol.iter().enumerate() {
        let (q, e) = &per[k];
        let ga = bagi(q.ga, q.t);
        let (el, elw) = e.hasil(ga);
        let st = Stat {
            lantai: lantai.as_ref().map(|l| Lantai { n: l[k].n, med: l[k].ok.then_some([l[k].med, l[k].zmin, l[k].zmaks]) }),
            elemen: elemen.clone(),
            el,
            elw,
            n: q.n,
            ne: q.ne,
            v: q.v,
            t: q.t,
            tu: q.tu,
            surpac: h.surpac,
            kunci: kunci.clone() + &am.kunci_bawah(x),
            sg: bagi(q.t, q.v),
            ga,
            go: bagi(q.go, q.t),
            ag: bagi(q.ag[0], q.ag[1]),
            sx: bagi(q.sx[0], q.sx[1]),
            syarat: syarat.iter().zip(&q.sy).filter(|q| q.1[1] > 0.0).map(|(a, s)| (a.to_string(), s[0] / s[1])).collect(),
            attr: u.attr.clone(),
            attr_ag: am.reg.ag.clone(),
            attr_sx: am.reg.sulfida.clone(),
            penuh: u.penuh,
            waktu: waktu.clone(),
        };
        if am.data.terkunci(x) {
            if let Some(a) = &x.st {
                beku.push((x.id.clone(), a.clone(), st));
            }
        } else if let Some(y) = am.data.poligon.iter_mut().find(|y| y.id == x.id) {
            y.st = Some(st);
        }
    }
    let n_kunci = pol.iter().filter(|x| am.data.terkunci(x)).count();
    if n_kunci > 0 {
        bekukan(&mut o, &beku, lama);
        o.kunci = Some((n_kunci, beku.iter().fold(0.0, |s, (_, a, b)| s + ada0(b.t) - ada0(a.t))));
    }
    Ok(o)
}
fn ada0(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}
/// Rekap flitch memakai angka beku poligon terkunci (`amkunci.js`), dan sub-bloknya dari hitungan sebelumnya
fn bekukan(o: &mut Hasil, l: &[(String, Stat, Stat)], lama: Option<&Hasil>) {
    let s = &mut o.jum;
    for (_, a, b) in l {
        let (ta, tb) = (ada0(a.t), ada0(b.t));
        s.vol += ada0(a.v) - ada0(b.v);
        s.t += ta - tb;
        s.tu += ada0(a.tu) - ada0(b.tu);
        s.ne = (s.ne + a.ne).saturating_sub(b.ne);
        s.nf = (s.nf + (a.n - a.ne.min(a.n))).saturating_sub(b.n - b.ne);
        s.ga += ada0(a.ga) * ta - ada0(b.ga) * tb;
        s.go += ada0(a.go) * ta - ada0(b.go) * tb;
        for (e, v) in s.el.iter_mut() {
            let w = |m: &IndexMap<String, f64>| ada0(m.get(e).copied().unwrap_or(0.0));
            let (wa, wb, w0) = (w(&a.elw), w(&b.elw), w(&s.elw));
            let jum = ada0(*v) * w0 + w(&a.el) * wa - w(&b.el) * wb;
            let w1 = w0 + (wa - wb);
            *v = if w1 > 0.0 { jum / w1 } else { f64::NAN };
            s.elw.insert(e.clone(), w1);
        }
    }
    if s.t > 0.0
        && let Some(e) = s.elemen.first()
    {
        s.el.insert(e.clone(), s.ga / s.t);
    }
    let Some(lama) = lama else { return };
    let tetap: HashSet<&str> = l.iter().map(|q| q.0.as_str()).filter(|id| lama.sel.iter().any(|c| lama.id(c) == *id)).collect();
    if tetap.is_empty() {
        return;
    }
    let no: HashMap<String, u32> = o.poligon.iter().enumerate().map(|(i, p)| (p.0.clone(), i as u32)).collect();
    let poligon = &o.poligon;
    o.sel.retain(|c| !tetap.contains(poligon[c.pol as usize].0.as_str()));
    o.sel.extend(lama.sel.iter().filter(|c| tetap.contains(lama.id(c))).map(|c| Sel { pol: no[lama.id(c)], ..*c }));
}
/// Hitungan baru wajib bila poligon dihapus / dimatikan: sel miliknya dibuang, kecuali poligon terkunci (`amClearRes`)
pub fn buang(am: &AsMined, h: &mut Hasil) -> usize {
    let n = h.sel.len();
    let tetap: HashSet<String> = am.data.poligon.iter().filter(|x| am.data.terkunci(x)).map(|x| x.id.clone()).collect();
    let pol = &h.poligon;
    h.sel.retain(|c| tetap.contains(&pol[c.pol as usize].0));
    n - h.sel.len()
}
/// Teks setelan SG di laporan
pub fn sg_teks(u: &Atur, m: &Model) -> String {
    if u.sg_kol.is_empty() { format!("SG tetap {}", js::angka(u.sg)) } else { format!("SG kolom {}, blok <=0 = {}", u.sg_kol, js::angka(u.sg_kosong(m))) }
}
