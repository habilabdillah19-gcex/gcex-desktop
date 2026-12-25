//! Flitch: blok yang masuk rentang RL, dan kadar komposit per kolom XY (rata-rata tertimbang tebal × SG).
//!
//! Penjumlahan mengikuti `Float32Array` di HTML: tiap akumulasi dibulatkan ke f32.
use crate::elemen;
use crate::model::{KOSONG, Model};
use crate::pilih::{Atur, Baris, IndeksZ, Statistik, jumlah};
use crate::setelan::Setelan;

/// `Math.round`
pub(crate) fn bulat(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 { f + 1.0 } else { f }
}
fn tambah(a: &mut f32, b: f64) {
    *a = (*a as f64 + b) as f32;
}
/// `lyZs`: RL tengah flitch
pub fn tengah(b: [f64; 2]) -> f64 {
    bulat((b[0] + b[1]) / 2.0 * 1000.0) / 1000.0
}
/// `lyOv`: tebal blok di dalam flitch; mode bidang tengah = tinggi flitch bila blok memotong bidang itu
pub fn tebal(m: &Model, i: usize, b: [f64; 2], komposit: bool) -> f64 {
    let h = m.sz[i] as f64 / 2.0;
    let (lo, hi) = (m.z[i] - h, m.z[i] + h);
    if !komposit {
        let z = tengah(b);
        return if lo <= z + 1e-9 && z < hi - 1e-9 { b[0] - b[1] } else { 0.0 };
    }
    let o = hi.min(b[0]) - lo.max(b[1]);
    if o > 1e-6 { o } else { 0.0 }
}
/// Blok yang mungkin menyentuh [bawah, atas], urut nomor blok
pub fn calon(m: &Model, zix: Option<&IndeksZ>, b: [f64; 2]) -> Vec<u32> {
    match zix {
        Some(z) => z.calon(b[1], b[0]),
        None => (0..m.n as u32).filter(|&i| m.z[i as usize] + m.sz[i as usize] as f64 / 2.0 > b[1] && m.z[i as usize] - m.sz[i as usize] as f64 / 2.0 < b[0]).collect(),
    }
}

/// Blok di dalam flitch beserta tebalnya (`lyIdx`).
#[derive(Debug, Clone, Default)]
pub struct Isi {
    pub idx: Vec<u32>,
    pub tebal: Vec<f32>,
}
impl Isi {
    pub fn baru(m: &Model, zix: Option<&IndeksZ>, b: [f64; 2], komposit: bool) -> Isi {
        let mut r = Isi::default();
        for i in calon(m, zix, b) {
            let v = tebal(m, i as usize, b, komposit);
            if v > 0.0 {
                r.idx.push(i);
                r.tebal.push(v as f32);
            }
        }
        r
    }
}

/// Persegi panjang sel berkelas sama: x, y, lebar, tinggi (koordinat lapangan).
#[derive(Debug, Clone, PartialEq)]
pub struct Petak {
    pub kelas: u32,
    pub r: [f64; 4],
}

pub struct Komposit<'a> {
    m: &'a Model,
    isi: Isi,
    pub x0: f64,
    pub y0: f64,
    pub s: f64,
    pub w: usize,
    pub h: usize,
    /// tebal × dan tebal × SG per sel
    pub ct: Vec<f32>,
    pub cw: Vec<f32>,
    /// kolom & baris tiap blok
    r: Vec<[usize; 4]>,
    sg: Vec<f32>,
}
impl<'a> Komposit<'a> {
    /// `lyComp`; `None` bila tidak ada blok di flitch atau model terotasi
    pub fn baru(m: &'a Model, u: &Atur, isi: Isi) -> Option<Komposit<'a>> {
        if isi.idx.is_empty() || m.rot.is_some() {
            return None;
        }
        let sisi = |i: usize| (m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0);
        let (mut x0, mut y0, mut x1, mut y1) = (1e18f64, 1e18f64, -1e18f64, -1e18f64);
        for &i in &isi.idx {
            let i = i as usize;
            let (a, b) = sisi(i);
            x0 = x0.min(m.x[i] - a);
            x1 = x1.max(m.x[i] + a);
            y0 = y0.min(m.y[i] - b);
            y1 = y1.max(m.y[i] + b);
        }
        let mut s = if m.s0 > 0.0 { m.s0 } else { 1.0 };
        while ((x1 - x0) / s) * ((y1 - y0) / s) > 12e6 {
            s *= 2.0;
        }
        let (w, h) = (bulat((x1 - x0) / s).max(1.0) as usize, bulat((y1 - y0) / s).max(1.0) as usize);
        let mut k = Komposit { m, x0, y0, s, w, h, ct: vec![0.0; w * h], cw: vec![0.0; w * h], r: Vec::with_capacity(isi.idx.len()), sg: vec![], isi };
        let sg = u.sg_blok(m);
        let sel = |a: f64, b: f64, n: usize| {
            let c0 = bulat(a).max(0.0);
            (c0 as usize, (n as f64).min((c0 + 1.0).max(bulat(b))) as usize)
        };
        for (t, &i) in k.isi.idx.iter().enumerate() {
            let i = i as usize;
            let (a, b) = sisi(i);
            let (c0, c1) = sel((m.x[i] - a - x0) / s, (m.x[i] + a - x0) / s, w);
            let (r0, r1) = sel((m.y[i] - b - y0) / s, (m.y[i] + b - y0) / s, h);
            let g = sg(i);
            let ov = k.isi.tebal[t] as f64;
            for r in r0..r1 {
                for q in r * w + c0..r * w + c1 {
                    tambah(&mut k.ct[q], ov);
                    tambah(&mut k.cw[q], ov * g);
                }
            }
            k.r.push([c0, c1, r0, r1]);
            k.sg.push(g as f32);
        }
        Some(k)
    }
    fn sel(&self, t: usize) -> impl Iterator<Item = usize> + use<> {
        let [c0, c1, r0, r1] = self.r[t];
        let w = self.w;
        (r0..r1).flat_map(move |r| r * w + c0..r * w + c1)
    }
    fn berat(&self, t: usize) -> f64 {
        self.isi.tebal[t] as f64 * self.sg[t] as f64
    }
    /// `lyFcNum`: kadar komposit tiap sel; NaN = tidak ada nilai
    pub fn angka(&self, a: &str) -> Option<Vec<f32>> {
        let g = self.m.num.get(a)?;
        let (mut s, mut b) = (vec![0f32; self.w * self.h], vec![0f32; self.w * self.h]);
        for (t, &i) in self.isi.idx.iter().enumerate() {
            let v = g[i as usize] as f64;
            if !v.is_finite() {
                continue;
            }
            let w = self.berat(t);
            for q in self.sel(t) {
                tambah(&mut s[q], v * w);
                tambah(&mut b[q], w);
            }
        }
        for (s, b) in s.iter_mut().zip(&b) {
            *s = if *b > 0.0 { (*s as f64 / *b as f64) as f32 } else { f32::NAN };
        }
        Some(s)
    }
    /// `lyFcCat`: kategori dominan tiap sel; -1 = tidak ada
    pub fn kategori(&self, a: &str) -> Option<Vec<i32>> {
        let k = self.m.kat.get(a)?;
        let (n, nd) = (self.w * self.h, k.kamus.len());
        let mut o = vec![-1i32; n];
        let isi = || self.isi.idx.iter().enumerate().map(|(t, &i)| (t, k.kode[i as usize])).filter(|(_, c)| *c != KOSONG);
        if nd <= 40 {
            let mut b = vec![0f32; n * nd];
            for (t, c) in isi() {
                let w = self.berat(t);
                self.sel(t).for_each(|q| tambah(&mut b[q * nd + c as usize], w));
            }
            for (q, o) in o.iter_mut().enumerate() {
                let mut maks = 0f32;
                for (c, v) in b[q * nd..(q + 1) * nd].iter().enumerate() {
                    if *v > maks {
                        maks = *v;
                        *o = c as i32;
                    }
                }
            }
        } else {
            let mut b = vec![0f32; n];
            for (t, c) in isi() {
                let w = self.berat(t);
                for q in self.sel(t) {
                    if w > b[q] as f64 {
                        b[q] = w as f32;
                        o[q] = c as i32;
                    }
                }
            }
        }
        Some(o)
    }
    /// `lyFcClass`: kelas tampilan tiap sel mengikuti warna, cut-off, dan kategori aktif; -1 = tidak tampil
    pub fn kelas(&self, u: &Atur) -> Vec<i16> {
        let mut k = vec![-1i16; self.w * self.h];
        if let Some(c) = self.kategori(&u.attr) {
            let tampil: Vec<bool> = self.m.kat[&u.attr].kamus.iter().map(|d| u.kategori_tampil(d)).collect();
            for (q, c) in c.into_iter().enumerate() {
                if c >= 0 && self.ct[q] > 0.0 && tampil[c as usize] {
                    k[q] = c as i16;
                }
            }
        } else if let Some(v) = self.angka(&u.attr) {
            for (q, v) in v.into_iter().enumerate() {
                if !v.is_nan() && self.ct[q] > 0.0 {
                    k[q] = u.kelas_aktif().iter().position(|c| c.memuat(v as f64)).map_or(-1, |p| p as i16);
                }
            }
        }
        if !u.f_nilai.is_empty()
            && u.f_op != "none"
            && let Some(f) = self.angka(&u.f_attr)
        {
            let t = crate::js::number(&u.f_nilai);
            for (k, f) in k.iter_mut().zip(f) {
                let f = f as f64;
                if f.is_nan() || (u.f_op == "ge" && !(f >= t)) || (u.f_op == "lt" && !(f < t)) {
                    *k = -1;
                }
            }
        }
        k
    }
    /// `lyFcRects`: sel berkelas sama (`k`) digabung jadi persegi panjang; `batas` = E min, E maks, N min, N maks.
    /// `tiap` dipanggil dengan kelas dan rentang sel setiap potongan baris.
    pub fn persegi(&self, k: &[i16], batas: Option<[f64; 4]>, mut tiap: impl FnMut(usize, std::ops::RangeInclusive<usize>)) -> Vec<Petak> {
        let [mut a0, mut a1, mut b0, mut b1] = [0, self.w, 0, self.h];
        if let Some(b) = batas {
            let (x, y) = (|v: f64| (v - self.x0) / self.s, |v: f64| (v - self.y0) / self.s);
            (a0, a1) = (x(b[0]).floor().max(0.0) as usize, (x(b[1]).ceil().max(0.0) as usize).min(self.w));
            (b0, b1) = (y(b[2]).floor().max(0.0) as usize, (y(b[3]).ceil().max(0.0) as usize).min(self.h));
        }
        let mut o = Vec::<Petak>::new();
        let mut lama: std::collections::HashMap<(i16, usize, usize), usize> = Default::default();
        for r in b0..b1 {
            let mut kini = std::collections::HashMap::new();
            let mut c = a0;
            while c < a1 {
                let j = k[r * self.w + c];
                if j < 0 {
                    c += 1;
                    continue;
                }
                let mut e = c;
                while e + 1 < a1 && k[r * self.w + e + 1] == j {
                    e += 1;
                }
                tiap(j as usize, r * self.w + c..=r * self.w + e);
                let kunci = (j, c, e);
                let n = match lama.get(&kunci) {
                    Some(&n) => {
                        o[n].r[3] += self.s;
                        n
                    }
                    None => {
                        o.push(Petak { kelas: j as u32, r: [self.x0 + c as f64 * self.s, self.y0 + r as f64 * self.s, (e - c + 1) as f64 * self.s, self.s] });
                        o.len() - 1
                    }
                };
                kini.insert(kunci, n);
                c = e + 1;
            }
            lama = kini;
        }
        o
    }
    /// Persegi panjang seluruh flitch dan ringkasan per kelas
    pub fn petak(&self, u: &Atur) -> (Vec<Petak>, Statistik) {
        let k = self.kelas(u);
        let el = elemen::daftar(self.m, &u.sg_kol, &u.utama_stat(self.m), &u.centang(self.m));
        let nilai: Vec<Vec<f32>> = el.iter().filter_map(|a| self.angka(a)).collect();
        let mut st = vec![Baris { el: vec![[0.0; 2]; el.len()], ..Default::default() }; u.n_kelas(self.m)];
        let ca = self.s * self.s;
        let o = self.persegi(&k, None, |j, sel| {
            let s = &mut st[j];
            for q in sel {
                s.n += 1;
                s.vol += self.ct[q] as f64 * ca;
                let t = self.cw[q] as f64 * ca;
                s.ton += t;
                for (e, v) in s.el.iter_mut().zip(&nilai) {
                    if !v[q].is_nan() {
                        e[0] += v[q] as f64 * t;
                        e[1] += t;
                    }
                }
            }
        });
        st.iter_mut().enumerate().for_each(|(k, r)| r.kelas = k);
        st.retain(|r| r.n > 0);
        (o, jumlah(el, st))
    }
}

/// Keadaan block model di flitch (`dbDiag`)
#[derive(Debug, Clone, PartialEq)]
pub struct Periksa {
    pub kena: usize,
    pub lolos: usize,
    pub kategori: usize,
    pub cutoff: usize,
    pub lo: f64,
    pub hi: f64,
    pub dekat: Option<f64>,
}
pub fn periksa(m: &Model, u: &Atur, s: &Setelan, b: [f64; 2]) -> Periksa {
    let z = tengah(b);
    let mut r = Periksa { kena: 0, lolos: 0, kategori: 0, cutoff: 0, lo: 1e18, hi: -1e18, dekat: None };
    let mut jarak = 1e18;
    let lolos = u.lolos(m);
    let kat = m.kat.get(&u.attr);
    let kelas = |i: usize| match kat {
        Some(c) => c.kode[i] != KOSONG,
        None => m.num.get(&u.attr).is_some_and(|a| (a[i] as f64).is_finite() && u.kelas_aktif().iter().any(|c| c.memuat(a[i] as f64))),
    };
    for i in 0..m.n {
        let h = m.sz[i] as f64 / 2.0;
        let (z0, z1) = (m.z[i] - h, m.z[i] + h);
        r.lo = r.lo.min(z0);
        r.hi = r.hi.max(z1);
        if tebal(m, i, b, s.komposit) <= 0.0 {
            let d = if z < z0 { z0 - z } else { z - z1 };
            if d < jarak {
                jarak = d;
                r.dekat = Some(if z < z0 { z0 + h.min(0.25) } else { z1 - h.min(0.25) });
            }
            continue;
        }
        r.kena += 1;
        if lolos(i) && kelas(i) {
            r.lolos += 1;
        } else if kat.is_some_and(|c| c.kamus.get(c.kode[i] as usize).is_some_and(|d| !u.kategori_tampil(d))) {
            r.kategori += 1;
        } else if m.num.contains_key(&u.f_attr) {
            r.cutoff += 1;
        }
    }
    r
}
