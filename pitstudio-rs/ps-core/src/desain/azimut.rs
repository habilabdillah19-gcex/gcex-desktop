//! Lereng menurut azimut dinding dan transisi antarzona (HTML 0.1.53, a115 `azProfil` / `offVar`).
//!
//! Azimut sektor = arah hadap dinding (arah turun lereng, 0° = utara, searah jarum jam). Arah dinding di satu titik diambil terhadap
//! bentuk acuan yang tetap (lantai / batas desain), bukan terhadap bench sebelumnya, sehingga batas sektor tidak merayap antar-bench.
//! Urutan nilai: umum → rentang RL → azimut → zona poligon → per bench (`off_s` a62). Bila bertumpuk, baris paling bawah yang dipakai.
//! Transisi (m sepanjang dinding) seluruhnya berada di sisi yang lebih curam: sisi yang lebih landai selalu memakai nilainya sendiri.
use super::bangkit::{Mesin, Prm};
use super::jalan::orient_all;
use super::klip::{CS, Sudut, hypot, in_poly};
use super::{Konteks, Opsi, Poli, SektorAz};
use crate::pit_final::PitFinal;
use crate::clipper::{ClipperOffset, EndType, JoinType, Paths};
use std::rc::Rc;

type P2 = [f64; 2];

/// titik cincin (tertutup, titik terakhir = pertama) dan nilai jarak per ruas
pub(crate) struct Profil {
    pub t: Vec<P2>,
    pub v: Vec<f64>,
}

/// jarak titik ke ruas dan titik terdekatnya
fn ke_ruas(p: P2, a: P2, b: P2) -> (f64, P2) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 { ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l } else { 0.0 };
    let t = 0f64.max(1f64.min(t));
    let q = [a[0] + dx * t, a[1] + dy * t];
    (hypot(q[0] - p[0], q[1] - p[1]), q)
}

/// azimut 0–360 dari vektor (timur, utara)
pub fn azimut(v: P2) -> f64 {
    let a = crate::jsmath::atan2(v[0], v[1]) * 180.0 / std::f64::consts::PI;
    if a < 0.0 { a + 360.0 } else { a }
}

impl SektorAz {
    /// azimut `d` di dalam sektor (az0 → az1 searah jarum jam; keduanya sama = semua arah)
    pub fn memuat(&self, d: f64) -> bool {
        if !self.az0.is_finite() || !self.az1.is_finite() {
            return false;
        }
        let m = |x: f64| ((x % 360.0) + 360.0) % 360.0;
        let w = m(self.az1 - self.az0);
        w < 1e-9 || m(d - self.az0) < w
    }
    pub fn di_rl(&self, z: f64) -> bool {
        !(self.z0.is_finite() && z < self.z0 - 1e-6) && !(self.z1.is_finite() && z >= self.z1 - 1e-6)
    }
}

/// Nilai per ruas `v` (panjang `l`, melingkar): maksimum dalam ± L/2 lalu rata-rata dalam ± L/2.
/// Ruas yang jendelanya seragam mendapat nilai persis.
fn haluskan(v: &[f64], l: &[f64], lt: f64) -> Vec<f64> {
    let n = v.len();
    if lt <= 0.0 || v.iter().all(|x| *x == v[0]) {
        return v.to_vec();
    }
    let r = lt / 2.0;
    let jendela = |i: usize| {
        let mut j = vec![i];
        for maju in [true, false] {
            let (mut d, mut k) = (l[i] / 2.0, i);
            for _ in 1..n {
                k = if maju { (k + 1) % n } else { (k + n - 1) % n };
                if d + l[k] / 2.0 > r {
                    break;
                }
                d += l[k];
                j.push(k);
            }
        }
        j
    };
    let m: Vec<f64> = (0..n).map(|i| jendela(i).iter().fold(v[i], |a, &k| a.max(v[k]))).collect();
    (0..n)
        .map(|i| {
            let j = jendela(i);
            if j.iter().all(|&k| m[k] == m[i]) {
                return m[i];
            }
            let (s, w) = j.iter().fold((0.0, 0.0), |(s, w), &k| (s + m[k] * l[k], w + l[k]));
            s / w
        })
        .collect()
}

impl Mesin<'_> {
    /// aturan azimut atau transisi dipakai (selain itu mesin lama, hasil identik)
    pub(crate) fn az_aktif(&self) -> bool {
        !self.k.saz.is_empty() || (self.k.transisi > 0.0 && !self.k.sect.is_empty())
    }
    /// acuan arah dinding: cincin luar bentuk awal desain, atau yang dipasang operasi edit (`az_acuan`)
    pub(crate) fn az_acu(&self, p: &Paths) -> Rc<Vec<Vec<P2>>> {
        if let Some(a) = self.az_acuan.borrow().as_ref() {
            return a.clone();
        }
        let b = self.base_p();
        let a = Rc::new(self.kl.cincin_luar(if b.is_empty() { p } else { &b }));
        *self.az_acuan.borrow_mut() = Some(a.clone());
        a
    }
    pub(crate) fn az_pasang(&self, p: &Paths) {
        *self.az_acuan.borrow_mut() = Some(Rc::new(self.kl.cincin_luar(p)));
    }
    /// azimut hadap dinding yang melewati titik `q`
    fn az_di(&self, acu: &[Vec<P2>], q: P2) -> f64 {
        let (mut d, mut k) = (1e18, None);
        for r in acu {
            for i in 0..r.len() {
                let (a, b) = (r[i], r[(i + 1) % r.len()]);
                let (e, t) = ke_ruas(q, a, b);
                if e < d {
                    d = e;
                    k = Some((r, a, b, t));
                }
            }
        }
        let Some((r, a, b, t)) = k else { return 0.0 };
        if d > 0.5 {
            // hadap dinding = ke arah acuan dari luar, menjauhi acuan dari dalam
            let s = if in_poly(q, r) { -1.0 } else { 1.0 };
            azimut([(t[0] - q[0]) * s, (t[1] - q[1]) * s])
        } else {
            azimut([-(b[1] - a[1]), b[0] - a[0]])
        }
    }
    /// sudut muka untuk dinding yang menghadap `d`, hanya dari aturan azimut (jalan lurus bebas: dinding kiri-kanan koridor)
    pub(crate) fn az_sudut(&self, d: f64, zz: f64, dflt: f64) -> f64 {
        self.k.saz.iter().filter(|s| s.di_rl(zz) && s.memuat(d) && s.a.is_finite() && s.a > 0.0).fold(dflt, |_, s| s.a)
    }
    /// jarak muka bench dan lebar berm terbesar yang mungkin di RL `zz` (perkiraan lebar lantai saat Perdalam)
    pub(crate) fn az_maks(&self, zz: f64, p: &Prm) -> (f64, f64) {
        if !self.az_aktif() {
            return (p.a, p.b);
        }
        let l = self.k.saz.iter().filter(|s| s.di_rl(zz)).map(|s| (s.a, s.b)).chain(self.sec_at(zz).into_iter().map(|s| (s.a, s.b)));
        l.fold((p.a, p.b), |m, (a, b)| (if a > 0.0 { m.0.max(Self::proj(p.h, a)) } else { m.0 }, if b >= 0.0 { m.1.max(b) } else { m.1 }))
    }
    /// jarak mendatar muka bench (`which_a`) atau lebar berm menurut aturan azimut lalu zona poligon di titik `q`; `zz` = RL di dalam benchnya
    fn az_nilai(&self, acu: &[Vec<P2>], q: P2, zz: f64, which_a: bool, h: f64, dflt: f64) -> f64 {
        let mut v = dflt;
        let mut pakai = |a: f64, b: f64| {
            if which_a && a.is_finite() && a > 0.0 {
                v = Self::proj(h, a);
            } else if !which_a && b.is_finite() && b >= 0.0 {
                v = b;
            }
        };
        if !self.k.saz.is_empty() {
            let d = self.az_di(acu, q);
            for s in self.k.saz.iter().filter(|s| s.di_rl(zz) && s.memuat(d)) {
                pakai(s.a, s.b);
            }
        }
        for s in self.sec_at(zz) {
            if in_poly(q, &s.ring) {
                pakai(s.a, s.b);
            }
        }
        v
    }
    /// nilai per ruas cincin tertutup `t` (sudah dirapatkan), dihaluskan sepanjang dinding
    pub(crate) fn az_cincin(&self, t: &[P2], acu: &[Vec<P2>], zz: f64, which_a: bool, h: f64, dflt: f64) -> Vec<f64> {
        // nilai per bench (a62) mengalahkan azimut dan zona
        let o = self.gb_row_at(zz);
        let g = if which_a { Self::proj(h, self.gb_row_a(o)) } else { self.gb_row_b(o) };
        if !g.is_nan() {
            return vec![g; t.len() - 1];
        }
        let v: Vec<f64> = t.windows(2).map(|w| self.az_nilai(acu, [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0], zz, which_a, h, dflt)).collect();
        let l: Vec<f64> = t.windows(2).map(|w| hypot(w[1][0] - w[0][0], w[1][1] - w[0][1])).collect();
        haluskan(&v, &l, self.k.transisi)
    }
    /// `azProfil(P,acu,zz,which,H,dflt)`: tiap cincin `p` dirapatkan 2 m + jarak per ruas
    pub(crate) fn az_profil(&self, p: &Paths, acu: &[Vec<P2>], zz: f64, which_a: bool, h: f64, dflt: f64) -> Vec<Profil> {
        p.iter()
            .filter(|r| r.len() > 2)
            .map(|r| {
                let mut q: Vec<[f64; 3]> = r.iter().map(|c| self.kl.w(c)).map(|c| [c[0], c[1], 0.0]).collect();
                q.push(q[0]);
                let t: Vec<P2> = super::halus::densify(&q, 2.0).into_iter().map(|c| [c[0], c[1]]).collect();
                let v = self.az_cincin(&t, acu, zz, which_a, h, dflt);
                Profil { t, v }
            })
            .collect()
    }
    /// pita di kedua sisi garis, lebar per ruas: ruas bernilai tetap memakai sudut bench (tajam / bulat), ruas transisi bulat
    pub(crate) fn az_pita(&self, pf: &[Profil], vmin: f64) -> Paths {
        let mut u: Paths = Vec::new();
        for q in pf {
            let n = q.v.len();
            // mulai dari pergantian nilai supaya ruas tetap tidak terpotong di awal cincin
            let s0 = (0..n).find(|&i| q.v[i] != q.v[(i + n - 1) % n]).unwrap_or(0);
            let mut i = 0;
            while i < n {
                let v = q.v[(s0 + i) % n];
                let mut j = i + 1;
                while j < n && q.v[(s0 + j) % n] == v {
                    j += 1;
                }
                if v > vmin + 1e-9 && v > 0.0 {
                    let tetap = j - i > 2;
                    let t = |k: usize| q.t[(s0 + k) % n];
                    let mut a = i;
                    while a < j {
                        // polyline pendek yang saling tindih: garis yang menutup sendiri membuat offset terbalik
                        let b = (a + 60).min(j);
                        let l: Vec<P2> = (a..=b).map(t).collect();
                        let mut co = ClipperOffset::new(2.5, 0.02 * CS);
                        let m = tetap && self.kl.cor.get() == Sudut::Miter;
                        co.add_path(&self.kl.to_c(&l), if m { JoinType::Miter } else { JoinType::Round }, if tetap { EndType::OpenButt } else { EndType::OpenRound });
                        u.extend(co.execute(v * CS).unwrap_or_default());
                        if b == j {
                            break;
                        }
                        a = b - 4;
                    }
                }
                i = j;
            }
        }
        orient_all(&u)
    }
    /// `offVar(P,sg,zz,which,H,dflt)`: offset dengan jarak berbeda di sepanjang dinding
    pub(crate) fn off_var(&self, p: &Poli, sg: f64, zz: f64, which_a: bool, h: f64, dflt: f64) -> Poli {
        let pf = self.az_profil(p, &self.az_acu(p), zz, which_a, h, dflt);
        let vmin = pf.iter().flat_map(|q| &q.v).fold(1e18f64, |a, &b| a.min(b));
        if vmin > 1e17 {
            return p.clone();
        }
        let mut r: Paths = if vmin > 0.0 { self.kl.c_off(p, sg * vmin) } else { (**p).clone() };
        let u = self.az_pita(&pf, vmin);
        if u.is_empty() {
            return Rc::new(r);
        }
        r = if sg > 0.0 { self.kl.c_union(&r, &u) } else { self.kl.c_diff(&r, &u) };
        self.tidy(&Rc::new(r))
    }
}

// ------------------------------------------------------------ tabel lereng per sektor

/// satu baris tabel (`azTabel`): aturan, nilai rencana, dan overall slope terukur [rata-rata, paling curam (persentil 95), jumlah titik]
pub struct Baris {
    pub jenis: &'static str,
    pub nm: String,
    /// azimut dari / sampai, RL dari / sampai (NaN = tidak dibatasi)
    pub batas: [f64; 4],
    pub h: f64,
    pub a: f64,
    pub b: f64,
    pub n: f64,
    pub ukur: Option<(f64, f64, usize)>,
}

impl Baris {
    /// sudut antar-ramp rencana: N bench + satu berm, tanpa jalan
    pub fn antar_ramp(&self) -> f64 {
        antar_ramp(self.h, self.a, self.b, self.n)
    }
}

fn antar_ramp(h: f64, a: f64, b: f64, n: f64) -> f64 {
    crate::jsmath::atan2(n * h, n * Mesin::proj(h, a) + b) * 180.0 / std::f64::consts::PI
}

/// sudut antar-ramp rencana tiap sektor azimut (untuk daftar isian)
pub fn antar_ramp_sektor(k: &Konteks) -> Vec<f64> {
    let op = Opsi::default();
    let m = Mesin::new(k, &op);
    k.saz.iter().map(|s| pakai(s.a, s.b, f64::NAN, &m.prm_at(if s.z0.is_finite() { s.z0 + 0.01 } else { -1e9 }))).map(|(h, a, b, n)| antar_ramp(h, a, b, n)).collect()
}

fn pakai(a: f64, b: f64, n: f64, p: &Prm) -> (f64, f64, f64, f64) {
    (p.h, if a > 0.0 { a } else { p.aa }, if b >= 0.0 { b } else { p.b }, if n >= 1.0 { super::klip::js_round(p.n.min(n)) } else { p.n })
}

/// `azTabel(R)`; `edit` = pit hasil Edit / impor: arah dinding diambil terhadap lantainya, bukan bentuk awal desain
pub fn tabel(k: &Konteks, p: Option<&PitFinal>, edit: bool) -> Vec<Baris> {
    let op = Opsi::default();
    let m = Mesin::new(k, &op);
    let umum = |z: f64| m.prm_at(if z.is_finite() { z + 0.01 } else { -1e9 });
    let titik = p.map(|p| p.lereng_titik()).unwrap_or_default();
    let ukur = |f: &dyn Fn(P2) -> bool| {
        let mut a: Vec<f64> = titik.iter().filter(|q| f([q[0], q[1]])).map(|q| q[3]).collect();
        a.sort_by(f64::total_cmp);
        let n = a.len();
        (n > 0).then(|| (a.iter().sum::<f64>() / n as f64, a[(n as f64 * 0.95).floor() as usize], n))
    };
    let acu: Vec<Vec<P2>> = match p {
        Some(p) if edit => p.hasil.s.iter().filter(|q| q.t == "floor").flat_map(|q| m.kl.cincin_luar(&vec![m.kl.to_c(&q.pts.iter().map(|v| [v[0], v[1]]).collect::<Vec<_>>())])).collect(),
        _ => m.az_acu(&Vec::new()).to_vec(),
    };
    let nan = f64::NAN;
    let u = umum(nan);
    let mut o = Vec::new();
    let mut tambah = |jenis, nm: &str, batas, (h, a, b, n), ukur| o.push(Baris { jenis, nm: nm.into(), batas, h, a, b, n, ukur });
    tambah("Umum", "", [nan; 4], (u.h, u.aa, u.b, u.n), ukur(&|_| true));
    for r in k.ovr.iter().filter(|r| !r.bench) {
        tambah("Rentang RL", "", [nan, nan, r.z0, r.z1], pakai(r.a, r.b, r.n, &u), None);
    }
    for s in &k.saz {
        let t = if acu.is_empty() { None } else { ukur(&|q| s.memuat(m.az_di(&acu, q))) };
        tambah("Azimut", &s.nm, [s.az0, s.az1, s.z0, s.z1], pakai(s.a, s.b, nan, &umum(s.z0)), t);
    }
    for s in &k.sect {
        tambah("Zona", &s.nm, [nan, nan, s.z0, s.z1], pakai(s.a, s.b, s.n, &umum(s.z0)), ukur(&|q| in_poly(q, &s.ring)));
    }
    for r in k.ovr.iter().filter(|r| r.bench && (!r.bt.is_empty() || !r.zn.is_empty() || r.a.is_finite())) {
        let q = m.prm_at(r.z0 + 0.01);
        let (a, b) = (m.gb_row_a(Some(r)), m.gb_row_b(Some(r)));
        let (b, n) = if b.is_nan() { (q.b, q.n) } else { (b, 1.0) };
        tambah("Per bench", "", [nan, nan, r.z0, r.z1], (q.h, if a.is_nan() { q.aa } else { a }, b, n), None);
    }
    o
}

/// `azCSV(R)`
pub fn teks_csv(k: &Konteks, p: Option<&PitFinal>, edit: bool) -> String {
    let f = |v: f64| if v.is_finite() { format!("{v:.2}").parse::<f64>().unwrap_or(v).to_string() } else { String::new() };
    let kutip = |s: &str| if s.contains([';', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() };
    let mut l = vec!["Aturan;Nama;Azimut dari;Azimut sampai;RL dari;RL sampai;Tinggi bench m;Muka rencana °;Berm rencana m;Berm tiap N bench;Antar-ramp rencana °;Overall terukur rata-rata °;Overall terukur paling curam °;Titik ukur".to_string()];
    for r in tabel(k, p, edit) {
        let u = r.ukur.map_or([const { String::new() }; 3], |u| [format!("{:.1}", u.0), format!("{:.1}", u.1), u.2.to_string()]);
        let mut c = vec![r.jenis.to_string(), kutip(&r.nm)];
        c.extend(r.batas.iter().chain(&[r.h, r.a, r.b, r.n]).map(|v| f(*v)));
        c.push(format!("{:.1}", r.antar_ramp()));
        c.extend(u);
        l.push(c.join(";"));
    }
    l.push(String::new());
    l.push(format!("Transisi;{} m", f(k.transisi)));
    l.push("Urutan nilai;umum → rentang RL → azimut → zona → per bench".into());
    l.push("Azimut;arah hadap dinding, 0° = utara, searah jarum jam".into());
    l.push("Overall terukur;dari crest ke lantai terdekat, termasuk jalan".into());
    l.join("\r\n")
}

/// jarak di titik `q` = nilai ruas terdekat
pub(crate) fn nilai_di(pf: &[Profil], q: P2) -> f64 {
    let (mut d, mut v) = (1e18, 0.0);
    for p in pf {
        for (w, x) in p.t.windows(2).zip(&p.v) {
            let e = ke_ruas(q, w[0], w[1]).0;
            if e < d {
                (d, v) = (e, *x);
            }
        }
    }
    v
}
