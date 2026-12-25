//! Block model 3D di dalam desain (a60) serta kelas & filter per unsur (a84): blok yang pusatnya di bawah / pada topografi dan di atas /
//! pada desain, disaring menurut RL, unsur, dan kelas; warna kelas atau gradasi atribut.
use crate::cadangan::Aturan;
use crate::laporan_bm::{Permukaan, Raster, jendela};
use crate::mdl::ModelBlok;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// kelas kadar satu unsur; `hi` kosong = tanpa batas atas
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kelas {
    pub m: String,
    pub lo: f64,
    pub hi: Option<f64>,
    pub c: u32,
}
/// warna kelas Laporan G×T bawaan (LG, HG, lainnya)
pub fn warna_utama(i: usize) -> u32 {
    [0x7ee04a, 0xff1a1a].get(i).copied().unwrap_or(0xffa94d)
}
/// kelas unsur utama = kelas Laporan G×T
pub fn kelas_utama(a: &Aturan) -> Vec<Kelas> {
    a.kelas.iter().enumerate().map(|(i, k)| Kelas { m: k.nama.clone(), lo: k.lo, hi: k.hi, c: warna_utama(i) }).collect()
}
/// `toPrecision(3)`
fn tiga(v: f64) -> f64 {
    format!("{v:.2e}").parse().unwrap_or(v)
}
/// `ufAuto`: kuantil P50 / P75 / P90 dari paling banyak ±20.000 contoh
pub fn kelas_otomatis(a: &[f32]) -> Vec<Kelas> {
    let langkah = (a.len() / 20000).max(1);
    let mut v: Vec<f64> = a.iter().step_by(langkah).map(|x| *x as f64).filter(|x| *x > -1e29 && *x < 1e29).collect();
    v.sort_by(f64::total_cmp);
    let q = |f: f64| if v.is_empty() { 0.0 } else { tiga(v[((f * (v.len() - 1) as f64).floor() as usize).min(v.len() - 1)]) };
    let (a, b, c) = (q(0.5), q(0.75), q(0.9));
    let k = |m: &str, lo, hi, c| Kelas { m: m.into(), lo, hi, c };
    vec![k("Rendah", a, Some(b), 0x9ccf6c), k("Sedang", b, Some(c), 0xfcc419), k("Tinggi", c, None, 0xe03131)]
}
/// `gtCls` / `ufCls`: −1 = di bawah kelas / tanpa nilai
pub fn kelas_dari(r: &[Kelas], v: f64) -> i32 {
    r.iter().position(|r| v >= r.lo && r.hi.is_none_or(|h| v < h)).map_or(-1, |i| i as i32)
}

/// satu baris filter unsur (semua baris berlaku bersamaan)
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Saring {
    pub a: String,
    /// menurut kelas (`tutup`), bukan rentang
    pub kelas: bool,
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    /// kelas yang disembunyikan; −1 = di bawah kelas
    pub tutup: BTreeSet<i32>,
}
/// kelas tiap unsur; unsur yang belum ada memakai kelas otomatis
pub type KelasUnsur = BTreeMap<String, Vec<Kelas>>;

/// `ufPass`
pub fn lolos(f: &[Saring], kls: &KelasUnsur, nilai: impl Fn(&str) -> f64) -> bool {
    f.iter().all(|f| {
        if f.a.is_empty() {
            return true;
        }
        let v = nilai(&f.a);
        if f.kelas {
            return !f.tutup.contains(&kls.get(&f.a).map_or(-1, |r| kelas_dari(r, v)));
        }
        (f.lo.is_none() && f.hi.is_none()) || (v >= f.lo.unwrap_or(f64::NEG_INFINITY) && v <= f.hi.unwrap_or(f64::INFINITY))
    })
}

/// kotak galian desain [x0, x1, y0, y1, RL terendah, RL topografi tertinggi]
pub fn galian(topo: &Raster, g: &Raster) -> Option<[f64; 6]> {
    let mut w = [1e18f64, -1e18, 1e18, -1e18, 1e18, -1e18];
    for j in 0..g.ny {
        for i in 0..g.nx {
            let z = g.z[j * g.nx + i] as f64;
            if z.is_nan() {
                continue;
            }
            let (x, y) = (g.x0 + i as f64 * g.cell, g.y0 + j as f64 * g.cell);
            let zt = topo.z(x, y);
            if z < zt - 0.05 {
                w = [w[0].min(x), w[1].max(x), w[2].min(y), w[3].max(y), w[4].min(z), w[5].max(zt)];
            }
        }
    }
    (w[4] < 1e17).then_some(w)
}

/// blok di jendela satu desain, dengan RL topografi dan desain di pusat tiap blok (NaN = di luar permukaan)
pub struct Siap {
    pub m: ModelBlok,
    zt: Vec<f64>,
    zd: Vec<f64>,
}
pub fn siapkan(m: &ModelBlok, topo: Permukaan, des: Permukaan) -> Result<Siap, String> {
    let w = galian(topo.raster, des.raster).ok_or("Desain tidak memotong topografi aktif.")?;
    let c = des.raster.cell;
    let (x0, x1, y0, y1) = (w[0] - c, w[1] + c, w[2] - c, w[3] + c);
    let m = jendela(m, [x0, x1, y0, y1], w[4], w[5], c.max(1.0), topo.raster);
    // jendela baca diperlebar setengah blok akar; yang tampil hanya kotak galian (+1 sel)
    let di = |b: usize| m.x[b] >= x0 && m.x[b] <= x1 && m.y[b] >= y0 && m.y[b] <= y1;
    let z = |p: &Permukaan, b: usize| match p.tin {
        Some(t) => t.z(m.x[b], m.y[b]).unwrap_or(f64::NAN),
        None => p.raster.z(m.x[b], m.y[b]),
    };
    let zt = (0..m.n).map(|b| if di(b) { z(&topo, b) } else { f64::NAN }).collect();
    let zd = (0..m.n).map(|b| z(&des, b)).collect();
    Ok(Siap { m, zt, zd })
}

/// pengaturan tampilan (B3)
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Atur {
    /// atribut gradasi
    pub attr: String,
    /// unsur penentu kelas
    pub ka: String,
    pub gradasi: bool,
    pub skema: Skema,
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    /// hanya di dalam desain (selain itu semua di bawah topografi)
    pub dalam: bool,
    /// kelas yang disembunyikan per unsur; −1 = waste / di bawah kelas
    pub tutup: BTreeMap<String, BTreeSet<i32>>,
    pub zlo: Option<f64>,
    pub zhi: Option<f64>,
    pub saring: Vec<Saring>,
    pub op: f32,
    pub celah: f32,
}
impl Default for Atur {
    fn default() -> Self {
        let s = String::new;
        Atur { attr: s(), ka: s(), gradasi: false, skema: Skema::Viridis, lo: None, hi: None, dalam: true, tutup: BTreeMap::new(), zlo: None, zhi: None, saring: Vec::new(), op: 1.0, celah: 0.06 }
    }
}
/// blok yang tampil + jumlah per kelas (indeks terakhir = waste / di bawah kelas)
#[derive(Clone, Debug, Default)]
pub struct Pilihan {
    pub blok: Vec<u32>,
    pub ton: Vec<f64>,
    pub n: Vec<usize>,
    /// rentang nilai atribut gradasi dan RL pusat blok
    pub v: Option<[f64; 2]>,
    pub z: Option<[f64; 2]>,
}
impl Siap {
    /// `b3Run`; `kls` harus memuat kelas unsur `o.ka` dan semua unsur di filter kelas
    pub fn pilih(&self, o: &Atur, a: &Aturan, kls: &KelasUnsur) -> Pilihan {
        let m = &self.m;
        let ada = |k: &str| m.num.get(k);
        let (Some(at), Some(ka)) = (ada(&o.attr), ada(&o.ka)) else { return Pilihan::default() };
        let sg = a.sg.as_deref().and_then(ada);
        let kosong = Vec::new();
        let r = kls.get(&o.ka).unwrap_or(&kosong);
        let tutup = o.tutup.get(&o.ka);
        // filter untuk atribut yang tidak ada di model ini diabaikan
        let f: Vec<Saring> = o.saring.iter().filter(|f| m.num.contains_key(&f.a)).cloned().collect();
        let mut h = Pilihan { ton: vec![0.0; r.len() + 1], n: vec![0; r.len() + 1], ..Default::default() };
        let lebar = |k: &mut Option<[f64; 2]>, v: f64| {
            let q = k.get_or_insert([v, v]);
            *q = [q[0].min(v), q[1].max(v)];
        };
        for b in 0..m.n {
            let cz = m.z[b];
            if !(cz <= self.zt[b]) || (o.dalam && !(cz >= self.zd[b])) || o.zlo.is_some_and(|z| cz < z) || o.zhi.is_some_and(|z| cz > z) {
                continue;
            }
            let c = kelas_dari(r, ka[b] as f64);
            if tutup.is_some_and(|t| t.contains(&c)) || !lolos(&f, kls, |a| m.num[a][b] as f64) {
                continue;
            }
            let k = if c < 0 { r.len() } else { c as usize };
            let s = sg.map_or(a.sgc, |v| v[b] as f64);
            h.ton[k] += m.sx[b] as f64 * m.sy[b] as f64 * m.sz[b] as f64 * if s >= 0.0 { s } else { a.sgc };
            h.n[k] += 1;
            let v = at[b] as f64;
            if !v.is_nan() {
                lebar(&mut h.v, v);
            }
            lebar(&mut h.z, cz);
            h.blok.push(b as u32);
        }
        h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Skema {
    Viridis,
    Cividis,
    Spektrum,
    Panas,
    Hijau,
    Abu,
}
impl Skema {
    pub const SEMUA: [Skema; 6] = [Skema::Viridis, Skema::Cividis, Skema::Spektrum, Skema::Panas, Skema::Hijau, Skema::Abu];
    pub fn nama(self) -> &'static str {
        match self {
            Skema::Viridis => "viridis",
            Skema::Cividis => "cividis",
            Skema::Spektrum => "spektrum",
            Skema::Panas => "panas",
            Skema::Hijau => "hijau",
            Skema::Abu => "abu",
        }
    }
    pub fn tingkat(self) -> &'static [u32] {
        match self {
            Skema::Viridis => &[0x440154, 0x472d7b, 0x3b528b, 0x2c728e, 0x21918c, 0x28ae80, 0x5ec962, 0xaddc30, 0xfde725],
            Skema::Cividis => &[0x00204d, 0x233e6c, 0x575d6d, 0x7c7b78, 0xa69d75, 0xd3c164, 0xffea46],
            Skema::Spektrum => &[0x2b5fb4, 0x33a86f, 0xeed64d, 0xdb5438],
            Skema::Panas => &[0xfff5c0, 0xf9a13a, 0xd7301f, 0x67000d],
            Skema::Hijau => &[0xf2f7e6, 0x9ccf6c, 0x3c8f3a, 0x0b4d1e],
            Skema::Abu => &[0xf0f0f0, 0xb0b0b0, 0x6e6e6e, 0x2e2e2e],
        }
    }
    /// `b3Ramp`: t dijepit 0..1
    pub fn warna(self, t: f64) -> [f32; 3] {
        let r = self.tingkat();
        let u = t.clamp(0.0, 1.0) * (r.len() - 1) as f64;
        let a = (u.floor() as usize).min(r.len() - 2);
        let (p, q, f) = (crate::hex(r[a]), crate::hex(r[a + 1]), (u - a as f64) as f32);
        [0, 1, 2].map(|j| p[j] + (q[j] - p[j]) * f)
    }
}
/// batas gradasi yang dipakai
pub fn batas(o: &Atur, h: &Pilihan) -> [f64; 2] {
    let v = h.v.unwrap_or([0.0, 1.0]);
    let (lo, hi) = (o.lo.unwrap_or(v[0]), o.hi.unwrap_or(v[1]));
    [lo, if hi > lo { hi } else { lo + 1.0 }]
}
pub const WASTE: u32 = 0x9aa0a6;
/// warna tiap blok terpilih
pub fn warna(s: &Siap, h: &Pilihan, o: &Atur, kls: &KelasUnsur) -> Vec<[f32; 3]> {
    let m = &s.m;
    if o.gradasi {
        let ([lo, hi], v) = (batas(o, h), &m.num[&o.attr]);
        return h.blok.iter().map(|&b| v[b as usize] as f64).map(|v| if v.is_nan() { crate::hex(0xcccccc) } else { o.skema.warna((v - lo) / (hi - lo)) }).collect();
    }
    let (r, v) = (&kls[&o.ka], &m.num[&o.ka]);
    h.blok.iter().map(|&b| kelas_dari(r, v[b as usize] as f64)).map(|c| crate::hex(if c < 0 { WASTE } else { r[c as usize].c })).collect()
}

/// blok pertama yang kena sinar `a + t·d` (koordinat dikurangi `o`), kotak diperkecil `celah`
pub fn kena(s: &Siap, h: &Pilihan, o: &[f64; 3], a: [f32; 3], d: [f32; 3], celah: f32) -> Option<(u32, f32)> {
    let m = &s.m;
    let k = (1.0 - celah.clamp(0.0, 0.4)) / 2.0;
    let mut hasil: Option<(u32, f32)> = None;
    for &b in &h.blok {
        let i = b as usize;
        let c = [(m.x[i] - o[0]) as f32, (m.y[i] - o[1]) as f32, (m.z[i] - o[2]) as f32];
        let u = [m.sx[i] * k, m.sy[i] * k, m.sz[i] * k];
        let (mut t0, mut t1) = (0f32, f32::MAX);
        for j in 0..3 {
            let (p, q) = ((c[j] - u[j] - a[j]) / d[j], (c[j] + u[j] - a[j]) / d[j]);
            // f32::min / max mengabaikan NaN (sinar sejajar tepat di bidang sisi)
            t0 = t0.max(p.min(q));
            t1 = t1.min(p.max(q));
        }
        if t0 <= t1 && hasil.is_none_or(|h| t0 < h.1) {
            hasil = Some((b, t0));
        }
    }
    hasil
}
