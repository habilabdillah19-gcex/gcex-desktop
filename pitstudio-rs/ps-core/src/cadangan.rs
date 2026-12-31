//! Blok tambang & cadangan dari block model — port Pit Studio HTML 0.1.39 `mbCalc` (a40_blok.js) beserta `gtCls`,
//! `gtSubN` / `gtEachSub` (blok induk octree → sub-blok minimum), `gtCov` / `gtUnc` (ruang galian tanpa blok) dan
//! `pxFrac` (a43_presisi.js).
//!
//! Volume blok tambang dihitung per kotak hitung di antara topografi grid dan lantai; tonase & kadar dari block model:
//! * cara pusat (Surpac): blok masuk utuh bila pusatnya di antara permukaan; blok INDUK dipecah ke sub-blok minimum dan tiap
//!   sub-blok dinilai dari pusatnya.
//! * cara proporsional (GC-Ex): bagian volume blok di antara permukaan.
//!
//! Permukaan: TIN presisi (`tin::Tin`) untuk topografi dan desain bila keduanya ada, selain itu grid kotak hitung.

use crate::mdl::ModelBlok;
use crate::tin::Tin;
use indexmap::IndexMap;
use serde::Deserialize;
use std::collections::HashMap;

// ---------------------------------------------------------------- data proyek

#[derive(Debug, Clone, Deserialize)]
pub struct ParamGrid {
    pub bx: f64,
    pub by: f64,
    pub ux: f64,
    pub uy: f64,
    pub vx: f64,
    pub vy: f64,
    pub s0: f64,
    pub t0: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TinData {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub t: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DesainData {
    pub nama: String,
    #[serde(default)]
    pub tin: Option<TinData>,
    #[serde(default)]
    pub l: Option<Vec<Vec<[Option<f64>; 3]>>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KelasData {
    pub nama: String,
    pub lo: f64,
    pub hi: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AturanData {
    pub attr: String,
    #[serde(default)]
    pub sg: String,
    pub sgc: f64,
    #[serde(default)]
    pub prop: bool,
    pub sg_vol: f64,
    pub kelas: Vec<KelasData>,
}

/// Bagian `hitung` proyek JSON (diekspor dari HTML: SCH.grid, MB.R.fl, topografi TP.L, desain acuan, GT).
#[derive(Debug, Clone, Deserialize)]
pub struct DataHitung {
    /// tinggi bench desain (#pH HTML) — bawaan tinggi bench laporan block model
    #[serde(default)]
    pub hb: Option<f64>,
    pub grid: ParamGrid,
    pub z0: Vec<Option<f64>>,
    pub fl: Vec<Option<f64>>,
    #[serde(default)]
    pub topo_l: Option<Vec<Vec<[Option<f64>; 3]>>>,
    #[serde(default)]
    pub desain: Option<DesainData>,
    pub aturan: AturanData,
    /// nama block model yang dipakai saat ekspor
    #[serde(default)]
    pub bm: Option<String>,
}

pub(crate) fn garis(l: &[Vec<[Option<f64>; 3]>]) -> Vec<Vec<[f64; 3]>> {
    l.iter().map(|g| g.iter().map(|p| p.map(|v| v.unwrap_or(f64::NAN))).collect()).collect()
}

/// Semua masukan hitung cadangan untuk satu proyek.
pub struct Siap {
    pub grid: GridHitung,
    pub lantai: Lantai,
    pub topo: Option<Tin>,
    pub desain: Option<Tin>,
    pub aturan: Aturan,
}

/// Siapkan grid (pusat kotak seperti `schGridFit`), lantai, TIN topografi & desain, dan aturan dari proyek.
pub fn siapkan(p: &crate::Proyek) -> Result<Siap, String> {
    let d = p.hitung.as_ref().ok_or("Proyek ini belum membawa data hitung cadangan (ekspor ulang dari Pit Studio HTML 0.1.39+).")?;
    let (nx, ny, gp) = (p.nx, p.ny, &d.grid);
    let n = nx * ny;
    if d.z0.len() != n || d.fl.len() != n {
        return Err("data hitung: panjang z0 / fl tidak sesuai grid".into());
    }
    let (mut cx, mut cy) = (vec![0.0; n], vec![0.0; n]);
    for j in 0..ny {
        for i in 0..nx {
            let k = j * nx + i;
            let (s, q) = (gp.s0 + (i as f64 + 0.5) * gp.bx, gp.t0 + (j as f64 + 0.5) * gp.by);
            cx[k] = s * gp.ux + q * gp.vx;
            cy[k] = s * gp.uy + q * gp.vy;
        }
    }
    let f32v = |v: &Vec<Option<f64>>| v.iter().map(|x| x.map_or(f32::NAN, |x| x as f32)).collect::<Vec<f32>>();
    let grid = GridHitung { bx: gp.bx, by: gp.by, ux: gp.ux, uy: gp.uy, vx: gp.vx, vy: gp.vy, s0: gp.s0, t0: gp.t0, nx, ny, h: gp.h, cx, cy, z0: f32v(&d.z0) };
    let tanpa = -1_000_000_000;
    let lantai = Lantai {
        fl: f32v(&d.fl),
        cs: p.strip.iter().map(|v| v.unwrap_or(tanpa)).collect(),
        cb: p.blokx.iter().map(|v| v.unwrap_or(tanpa)).collect(),
        smin: 1,
        bmin: 1,
        bh: p.bh,
    };
    let topo = d.topo_l.as_ref().and_then(|l| crate::tin::dari_string(&garis(l)));
    let desain = d.desain.as_ref().and_then(|ds| match (&ds.tin, &ds.l) {
        // pxDesFn: string desain lebih dulu, lalu TIN desain asli
        (_, Some(l)) => crate::tin::dari_string(&garis(l)),
        (Some(t), None) => crate::tin::tinz_tri(&t.x, &t.y, &t.z, &t.t),
        _ => None,
    });
    let a = &d.aturan;
    let aturan = Aturan {
        attr: a.attr.clone(),
        sg: (!a.sg.is_empty()).then(|| a.sg.clone()),
        sgc: a.sgc,
        proporsional: a.prop,
        kelas: a.kelas.iter().map(|k| Kelas { nama: k.nama.clone(), lo: k.lo, hi: k.hi }).collect(),
        rinci: Rinci::default(),
        sg_vol: a.sg_vol,
    };
    Ok(Siap { grid, lantai, topo, desain, aturan })
}

impl Siap {
    pub fn hitung(&self, m: Option<&ModelBlok>) -> Result<HasilCadangan, String> {
        hitung(&self.grid, &self.lantai, m.map(|m| (m, self.topo.as_ref(), self.desain.as_ref())), &self.aturan)
    }
}

/// Grid kotak hitung (SCH.grid): sumbu strip u = (ux, uy), sumbu blok v = (vx, vy).
pub struct GridHitung {
    pub bx: f64,
    pub by: f64,
    pub ux: f64,
    pub uy: f64,
    pub vx: f64,
    pub vy: f64,
    pub s0: f64,
    pub t0: f64,
    pub nx: usize,
    pub ny: usize,
    /// tebal lapis hitung (m)
    pub h: f64,
    pub cx: Vec<f64>,
    pub cy: Vec<f64>,
    /// topografi per kotak (Float32 seperti HTML; NaN = tanpa topografi)
    pub z0: Vec<f32>,
}

/// Lantai & pembagian strip / blok per kotak (MB.R): `cs` / `cb` < -1e8 = di luar batas fase.
pub struct Lantai {
    pub fl: Vec<f32>,
    pub cs: Vec<i32>,
    pub cb: Vec<i32>,
    pub smin: i32,
    pub bmin: i32,
    /// tinggi bench efektif (m)
    pub bh: f64,
}

#[derive(Clone, Debug)]
pub struct Kelas {
    pub nama: String,
    pub lo: f64,
    /// batas atas (kosong = tak hingga)
    pub hi: Option<f64>,
}

/// Satu kategori ore: nilai atribut dalam [lo, hi); None = tanpa batas (`GT.cats`).
#[derive(Clone, Debug, PartialEq)]
pub struct Kategori {
    pub nama: String,
    pub lo: Option<f64>,
    pub hi: Option<f64>,
}

/// Tujuan satu kelas; `sulfida` None = berlaku untuk kategori apa pun (`GT.destR`).
#[derive(Clone, Debug, PartialEq)]
pub struct Tujuan {
    pub kelas: String,
    pub sulfida: Option<bool>,
    pub ke: String,
}

/// Rincian laporan grade × tonnage: kategori ore dari satu atribut, unsur lain, dan tujuan material.
#[derive(Clone, Debug, PartialEq)]
pub struct Rinci {
    /// atribut kategori; None = tanpa kategori
    pub atribut: Option<String>,
    pub kategori: Vec<Kategori>,
    pub unsur: Vec<String>,
    pub tujuan: Vec<Tujuan>,
    /// tujuan kelas yang tidak punya aturan
    pub umum: String,
    pub waste: String,
}

impl Default for Rinci {
    fn default() -> Rinci {
        let t = |k: &str, d: &str| Tujuan { kelas: k.into(), sulfida: None, ke: d.into() };
        Rinci {
            atribut: None,
            kategori: Rinci::oksida(0.8),
            unsur: Vec::new(),
            tujuan: vec![t("LG", "Stockpile LG"), t("HG", "ROM")],
            umum: String::new(),
            waste: "Waste dump".into(),
        }
    }
}

impl Rinci {
    /// Oxide < `b` ≤ Sulfide
    pub fn oksida(b: f64) -> Vec<Kategori> {
        vec![Kategori { nama: "Oxide".into(), lo: None, hi: Some(b) }, Kategori { nama: "Sulfide".into(), lo: Some(b), hi: None }]
    }
    /// kategori aktif
    pub fn aktif(&self) -> &[Kategori] {
        if self.atribut.is_some() { &self.kategori } else { &[] }
    }
    /// `gtCatNames`: nama kategori + "tanpa kategori"; kosong bila mati
    pub fn nama(&self) -> Vec<String> {
        let k = self.aktif();
        if k.is_empty() {
            return Vec::new();
        }
        k.iter().map(|k| if k.nama.is_empty() { "?".into() } else { k.nama.clone() }).chain(["tanpa kategori".to_string()]).collect()
    }
    /// `gtCat`: indeks kategori; di luar semua rentang / kosong = jumlah kategori
    pub fn cari(&self, v: f64) -> usize {
        let k = self.aktif();
        let ada = v > -1e29 && v < 1e29;
        k.iter().position(|k| ada && k.lo.is_none_or(|l| v >= l) && k.hi.is_none_or(|h| v < h)).unwrap_or(k.len())
    }
    /// `gtDestOf`
    pub fn tujuan_dari(&self, kelas: &str, sulfida: bool) -> &str {
        let cari = |s: Option<bool>| self.tujuan.iter().find(|t| t.kelas == kelas && t.sulfida == s);
        let r = cari(Some(sulfida)).or_else(|| cari(None)).map_or(self.umum.as_str(), |t| &t.ke);
        if r.is_empty() { "—" } else { r }
    }
}

#[derive(Clone, Debug)]
pub struct Aturan {
    pub attr: String,
    /// atribut SG (kosong = konstanta `sgc`)
    pub sg: Option<String>,
    pub sgc: f64,
    pub proporsional: bool,
    pub kelas: Vec<Kelas>,
    /// SG volume bila tanpa block model (#schsg)
    pub sg_vol: f64,
    /// kategori ore, unsur lain, tujuan material (laporan)
    pub rinci: Rinci,
}

impl Aturan {
    /// `gtCls`: indeks kelas kadar, -1 = waste / tanpa kadar.
    pub fn kelas_dari(&self, g: f64) -> i32 {
        if g.is_nan() {
            return -1;
        }
        for (i, r) in self.kelas.iter().enumerate() {
            if g >= r.lo && r.hi.is_none_or(|h| g < h) {
                return i as i32;
            }
        }
        -1
    }
}

#[derive(Clone, Debug, Default)]
pub struct BlokCadangan {
    pub k: i32,
    pub s: i32,
    pub b: i32,
    pub vol: f64,
    /// volume blok model waste
    pub bw: f64,
    /// volume galian tanpa blok model (waste, tonase × SG konstanta)
    pub unc: f64,
    /// ton per kelas (indeks terakhir = waste)
    pub t: Vec<f64>,
    pub gt: Vec<f64>,
    pub nb: f64,
    pub i0: i64,
    pub i1: i64,
    pub j0: i64,
    pub j1: i64,
    pub zs: f64,
    pub nc: u32,
    pub rim: bool,
    xs: Vec<f64>,
    xw: Vec<f64>,
    pub ore: f64,
    pub met: f64,
    pub g: f64,
    pub waste: f64,
    pub wv: f64,
    pub tot: f64,
    pub sr: f64,
    pub dom: i32,
    pub zt: f64,
    pub top: f64,
    /// rata-rata tertimbang tonase atribut angka block model (NaN = tidak ada)
    pub xa: IndexMap<String, f64>,
}

impl BlokCadangan {
    pub fn key(&self) -> String {
        format!("{}|{}|{}", self.k, self.s, self.b)
    }
}

pub struct HasilCadangan {
    /// urut bench turun, strip, blok
    pub blok: Vec<BlokCadangan>,
    pub ada_bm: bool,
    pub presisi: bool,
}

// ---------------------------------------------------------------- sub-blok & cakupan

/// `gtSubN`: jumlah sub-blok per sumbu; kolom (x, y) paling banyak 4 juta per blok.
pub(crate) fn sub_n(m: &ModelBlok, s: &[f64; 3], q: usize) -> [i64; 3] {
    let r = |v: f32, mn: f64| ((v as f64 / mn + 0.5).floor() as i64).max(1); // Math.round
    let (mut nx, mut ny, nz) = (r(m.sx[q], s[0]), r(m.sy[q], s[1]), r(m.sz[q], s[2]));
    while nx * ny > 1 << 22 {
        nx = (nx + 1) / 2;
        ny = (ny + 1) / 2;
    }
    [nx, ny, nz]
}

/// Satu kolom sub-blok: pusat ke-k di `z0 + k × dz`, tiap sub-blok = `w` bagian volume bloknya.
pub(crate) struct Kolom {
    z0: f64,
    dx: f64,
    dy: f64,
    dz: f64,
    nz: i64,
    pub(crate) w: f64,
}

impl Kolom {
    fn z(&self, k: i64) -> f64 {
        self.z0 + k as f64 * self.dz
    }

    /// `gtKolRentang`: indeks sub-blok pertama dan terakhir yang pusatnya di [za, zb] (`tegas`: di antara, tanpa batasnya).
    pub(crate) fn rentang(&self, za: f64, zb: f64, tegas: bool) -> (i64, i64) {
        let n = self.nz as f64;
        let mut a = (((za - self.z0) / self.dz).floor() - 1.0).max(0.0).min(n) as i64;
        while a < self.nz && !(if tegas { self.z(a) > za } else { self.z(a) >= za }) {
            a += 1;
        }
        let mut e = (((zb - self.z0) / self.dz).ceil() + 1.0).min(n - 1.0).max(-1.0) as i64;
        while e >= 0 && !(if tegas { self.z(e) < zb } else { self.z(e) <= zb }) {
            e -= 1;
        }
        (a, e)
    }

    /// `gtKolBench`: sub-blok a … e dibagi per bench setinggi `hb` menurut pusatnya → f(nomor bench, bagian volume).
    pub(crate) fn per_bench(&self, a: i64, e: i64, hb: f64, mut f: impl FnMut(i64, f64)) {
        self.kelompok(a, e, hb, |b, p, q| f(b, (q - p + 1) as f64 * self.w));
    }

    /// bagian kolom di antara `za` dan `zb` (aturan proporsional).
    pub(crate) fn irisan(&self, za: f64, zb: f64) -> f64 {
        let b = self.z0 - self.dz / 2.0;
        (zb.min(b + self.nz as f64 * self.dz) - za.max(b)).max(0.0) / self.dz * self.w
    }

    /// `gtKolBagi`: bagian kolom di antara `za` dan `zb`, per bench menurut pusat tiap sub-blok. Aturan proporsional pada blok gabungan sama dengan
    /// model yang ditulis dalam blok minimum (sampai 0.9.10: 4 × 4 kolom untuk seluruh blok, poligon dan bench dari pusatnya).
    pub(crate) fn bagi(&self, za: f64, zb: f64, hb: f64, mut f: impl FnMut(i64, f64)) {
        let h = self.dz / 2.0;
        let (a, e) = self.rentang(za - h, zb + h, true);
        self.kelompok(a, e, hb, |b, p, q| {
            let t = zb.min(self.z(q) + h) - za.max(self.z(p) - h);
            if t > 0.0 {
                f(b, t / self.dz * self.w);
            }
        });
    }

    /// `gtKolSinar`: tapak kolom dibagi 4 × 4 sinar seperti `px_frac`; benar bila ada sinar di dalam kedua permukaan.
    pub(crate) fn sinar(&self, ft: &Tin, fd: Option<&Tin>, x: f64, y: f64, hb: f64, mut f: impl FnMut(i64, f64)) -> bool {
        let n = 4;
        let w = 1.0 / (n * n) as f64;
        let mut ada = false;
        for a in 0..n {
            for b in 0..n {
                let xx = x - self.dx / 2.0 + (a as f64 + 0.5) * self.dx / n as f64;
                let yy = y - self.dy / 2.0 + (b as f64 + 0.5) * self.dy / n as f64;
                let Some(d) = fd.map_or(Some(f64::NEG_INFINITY), |d| d.z(xx, yy)) else { continue };
                let Some(t) = ft.z(xx, yy) else { continue };
                ada = true;
                self.bagi(d, t, hb, |k, v| f(k, v * w));
            }
        }
        ada
    }

    /// sub-blok a … e dikelompokkan per bench menurut pusatnya → f(nomor bench, sub-blok pertama, terakhir).
    fn kelompok(&self, a: i64, e: i64, hb: f64, mut f: impl FnMut(i64, i64, i64)) {
        let bench = |k: i64| (self.z(k) / hb).floor();
        let mut k = a;
        while k <= e {
            let b = bench(k);
            let mut q = (((b + 1.0) * hb - self.z0) / self.dz).ceil().min(e as f64).max(k as f64) as i64;
            while q > k && bench(q) > b {
                q -= 1;
            }
            while q < e && bench(q + 1) == b {
                q += 1;
            }
            f(b as i64, k, q);
            k = q + 1;
        }
    }
}

/// `gtEachKol`: blok dipecah ke sub-blok minimum, dipanggil per kolom (x, y).
pub(crate) fn each_kol(m: &ModelBlok, n: [i64; 3], q: usize, mut f: impl FnMut(f64, f64, &Kolom)) {
    let [nx, ny, nz] = n;
    let (sx, sy, sz) = (m.sx[q] as f64, m.sy[q] as f64, m.sz[q] as f64);
    let (dx, dy, dz) = (sx / nx as f64, sy / ny as f64, sz / nz as f64);
    let (x0, y0, z0) = (m.x[q] - sx / 2.0 + dx / 2.0, m.y[q] - sy / 2.0 + dy / 2.0, m.z[q] - sz / 2.0 + dz / 2.0);
    let k = Kolom { z0, dx, dy, dz, nz, w: 1.0 / (nx * ny * nz) as f64 };
    for i in 0..nx {
        for j in 0..ny {
            f(x0 + i as f64 * dx, y0 + j as f64 * dy, &k);
        }
    }
}

/// `gtCov`: indeks kolom blok model untuk `gtUnc`.
pub(crate) struct Cakupan {
    h: HashMap<i64, Vec<usize>>,
    pub(crate) hs: f64,
    pub(crate) mz: f64,
    i0: i64,
    j0: i64,
    nj: i64,
}

impl Cakupan {
    pub(crate) fn baru(m: &ModelBlok) -> Cakupan {
        let (mut hs, mut x0, mut y0, mut x1, mut y1) = (1e9f64, 1e18f64, 1e18f64, -1e18f64, -1e18f64);
        for b in 0..m.n {
            let (sx, sy) = (m.sx[b] as f64, m.sy[b] as f64);
            hs = hs.min(sx).min(sy);
            x0 = x0.min(m.x[b] - sx / 2.0);
            y0 = y0.min(m.y[b] - sy / 2.0);
            x1 = x1.max(m.x[b] + sx / 2.0);
            y1 = y1.max(m.y[b] + sy / 2.0);
        }
        // sel indeks minimal 5 m: blok gabungan ratusan meter tidak didaftarkan ke ratusan ribu sel
        hs = (if hs < 1e8 { hs } else { 5.0 }).max(5.0);
        // semua blok yang menyentuh kolom di bawah topografi termuat: hanya celah setipis satu sub-blok yang dianggap tertutup
        let mz = if m.n > 0 { m.sub_min()[2] } else { 0.0 };
        let i0 = (x0 / hs).floor() as i64 - 1;
        let j0 = (y0 / hs).floor() as i64 - 1;
        let nj = (y1 / hs).floor() as i64 - j0 + 2;
        let mut h: HashMap<i64, Vec<usize>> = HashMap::new();
        for b in 0..m.n {
            let (sx, sy) = (m.sx[b] as f64, m.sy[b] as f64);
            let a0 = ((m.x[b] - sx / 2.0) / hs + 1e-6).floor() as i64;
            let a1 = ((m.x[b] + sx / 2.0) / hs - 1e-6).floor() as i64;
            let b0 = ((m.y[b] - sy / 2.0) / hs + 1e-6).floor() as i64;
            let b1 = ((m.y[b] + sy / 2.0) / hs - 1e-6).floor() as i64;
            for i in a0..=a1 {
                for j in b0..=b1 {
                    h.entry((i - i0) * nj + (j - j0)).or_default().push(b);
                }
            }
        }
        Cakupan { h, hs, mz, i0, j0, nj }
    }

    /// Selang z [bawah, atas] blok yang kolomnya memuat (x, y), urutan indeks.
    pub(crate) fn kolom(&self, m: &ModelBlok, x: f64, y: f64) -> Vec<(f64, f64)> {
        let k = ((x / self.hs).floor() as i64 - self.i0) * self.nj + ((y / self.hs).floor() as i64 - self.j0);
        let mut iv = Vec::new();
        if let Some(a) = self.h.get(&k) {
            for &b in a {
                let (sx, sy, sz) = (m.sx[b] as f64, m.sy[b] as f64, m.sz[b] as f64);
                if (x - m.x[b]).abs() <= sx / 2.0 + 1e-6 && (y - m.y[b]).abs() <= sy / 2.0 + 1e-6 {
                    iv.push((m.z[b] - sz / 2.0, m.z[b] + sz / 2.0));
                }
            }
        }
        iv
    }

    /// `gtUnc`: panjang selang [za, zb] di (x, y) yang tidak berisi blok.
    pub(crate) fn unc(&self, m: &ModelBlok, x: f64, y: f64, za: f64, zb: f64, is_top: bool) -> f64 {
        if !(zb > za + 1e-6) {
            return 0.0;
        }
        let mut iv = self.kolom(m, x, y);
        if iv.is_empty() {
            return zb - za;
        }
        // Array.prototype.sort stabil, pembanding p[0] - q[0]
        iv.sort_by(|p, q| (p.0 - q.0).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
        let (mut cur, mut u) = (za, 0.0);
        for (lo, hi) in iv {
            if lo > cur && cur < zb {
                u += lo.min(zb) - cur;
            }
            cur = cur.max(hi);
            if cur >= zb {
                break;
            }
        }
        if cur < zb {
            let last = zb - cur;
            u += last;
            if is_top && last <= self.mz + 1e-6 {
                u -= last;
            }
        }
        u.max(0.0)
    }
}

/// `pxFrac`: bagian volume blok di antara topografi & desain (telapak 4 × 4 kolom).
pub(crate) fn px_frac(ft: &Tin, fd: Option<&Tin>, x: f64, y: f64, cz: f64, sx: f64, sy: f64, sz: f64) -> f64 {
    let n = 4;
    let (z0, z1) = (cz - sz / 2.0, cz + sz / 2.0);
    let mut s = 0.0;
    for a in 0..n {
        for b in 0..n {
            let xx = x - sx / 2.0 + (a as f64 + 0.5) * sx / n as f64;
            let yy = y - sy / 2.0 + (b as f64 + 0.5) * sy / n as f64;
            let Some(t) = ft.z(xx, yy) else { continue };
            let d = match fd {
                Some(fd) => match fd.z(xx, yy) {
                    Some(d) => d,
                    None => continue,
                },
                None => f64::NEG_INFINITY,
            };
            let (top, bot) = (t.min(z1), d.max(z0));
            if top > bot {
                s += top - bot;
            }
        }
    }
    s / ((n * n) as f64 * sz)
}

// ---------------------------------------------------------------- mbCalc

/// Blok tambang + cadangan. `bm` = (block model, TIN topografi, TIN desain); TIN dipakai hanya bila keduanya ada.
pub fn hitung(g: &GridHitung, l: &Lantai, bm: Option<(&ModelBlok, Option<&Tin>, Option<&Tin>)>, a: &Aturan) -> Result<HasilCadangan, String> {
    let (nx, ny) = (g.nx, g.ny);
    let area = g.bx * g.by;
    let bh = l.bh;
    let kk_n = a.kelas.len();
    let mut mm: IndexMap<(i32, i32, i32), BlokCadangan> = IndexMap::new();
    let baru = |k, s, b| BlokCadangan {
        k,
        s,
        b,
        t: vec![0.0; kk_n + 1],
        gt: vec![0.0; kk_n + 1],
        i0: 1_000_000_000,
        i1: -1,
        j0: 1_000_000_000,
        j1: -1,
        ..Default::default()
    };
    let luar = |c: usize| l.cs[c] < -100_000_000;
    // volume per kotak hitung
    for j in 0..ny {
        for i in 0..nx {
            let c = j * nx + i;
            let (zt, zf) = (g.z0[c] as f64, l.fl[c] as f64);
            if luar(c) || !(zf < zt - 0.05) {
                continue;
            }
            let (s, b) = (l.cs[c] - l.smin + 1, l.cb[c] - l.bmin + 1);
            let k0 = ((zf + 1e-6) / bh).floor() as i32;
            let k1 = ((zt - 1e-6) / bh).floor() as i32;
            for k in k0..=k1 {
                let top = zt.min((k + 1) as f64 * bh);
                let bot = zf.max(k as f64 * bh);
                if !(top > bot + 1e-6) {
                    continue;
                }
                let o = mm.entry((k, s, b)).or_insert_with(|| baru(k, s, b));
                o.vol += (top - bot) * area;
                let (ii, jj) = (i as i64, j as i64);
                o.i0 = o.i0.min(ii);
                o.i1 = o.i1.max(ii);
                o.j0 = o.j0.min(jj);
                o.j1 = o.j1.max(jj);
                o.zs += top;
                o.nc += 1;
            }
        }
    }
    let mut xn: Vec<String> = Vec::new();
    let presisi = matches!(bm, Some((_, Some(_), Some(_))));
    if let Some((m, ft, fd)) = bm {
        let gr = m.num.get(&a.attr).ok_or_else(|| format!("Atribut kadar \"{}\" tidak ada di block model.", a.attr))?;
        let sga = a.sg.as_ref().and_then(|s| m.num.get(s));
        xn = m.num.keys().cloned().collect();
        let xa_: Vec<&Vec<f32>> = m.num.values().collect();
        let px = if let (Some(t), Some(d)) = (ft, fd) { Some((t, d)) } else { None };
        let smin = m.sub_min();
        let sel = |x: f64, y: f64| -> Option<usize> {
            let i = ((x * g.ux + y * g.uy - g.s0) / g.bx).floor();
            let j = ((x * g.vx + y * g.vy - g.t0) / g.by).floor();
            if i < 0.0 || j < 0.0 || i >= nx as f64 || j >= ny as f64 {
                return None;
            }
            Some(j as usize * nx + i as usize)
        };
        let tambah = |o: &mut BlokCadangan, q: usize, f: f64| {
            let mut sg = sga.map_or(a.sgc, |v| v[q] as f64);
            if !(sg >= 0.0) {
                sg = a.sgc;
            }
            let gv = gr[q] as f64;
            let kc = a.kelas_dari(gv);
            let (sx, sy, sz) = (m.sx[q] as f64, m.sy[q] as f64, m.sz[q] as f64);
            let t = sx * sy * sz * sg * f;
            let kk = if kc < 0 { kk_n } else { kc as usize };
            o.t[kk] += t;
            o.gt[kk] += t * if gv.is_nan() { 0.0 } else { gv };
            if kk == kk_n {
                o.bw += sx * sy * sz * f;
            }
            o.nb += 1.0;
            if o.xs.is_empty() {
                o.xs = vec![0.0; xa_.len()];
                o.xw = vec![0.0; xa_.len()];
            }
            for (e, v) in xa_.iter().enumerate() {
                let xv = v[q] as f64;
                if !xv.is_nan() && xv > -1e29 && xv < 1e29 {
                    o.xs[e] += t * xv;
                    o.xw[e] += t;
                }
            }
        };
        for q in 0..m.n {
            let n = sub_n(m, &smin, q);
            if n[0] * n[1] * n[2] > 1 {
                // blok induk octree → sub-blok minimum; bobot per blok tambang (urutan sisip Map JS)
                let mut w: IndexMap<(i32, i32, i32), f64> = IndexMap::new();
                each_kol(m, n, q, |sx, sy, kol| {
                    let Some(c) = sel(sx, sy).filter(|&c| !luar(c)) else { return };
                    let mut isi = |k: i64, f: f64| {
                        let key = (k as i32, l.cs[c] - l.smin + 1, l.cb[c] - l.bmin + 1);
                        if px.is_some() {
                            mm.entry(key).or_insert_with(|| baru(key.0, key.1, key.2));
                        } else if !mm.contains_key(&key) {
                            return;
                        }
                        *w.entry(key).or_insert(0.0) += f;
                    };
                    if let (true, Some((t, d))) = (a.proporsional, px) {
                        kol.sinar(t, Some(d), sx, sy, bh, isi);
                        return;
                    }
                    let (zd, zz) = match px {
                        Some((t, d)) => match (d.z(sx, sy), t.z(sx, sy)) {
                            (Some(zd), Some(zz)) => (zd, zz),
                            _ => return,
                        },
                        None => (l.fl[c] as f64, g.z0[c] as f64),
                    };
                    if zd.is_nan() || zz.is_nan() {
                        return;
                    }
                    if a.proporsional {
                        kol.bagi(zd, zz, bh, isi);
                        return;
                    }
                    let (a, e) = kol.rentang(zd, zz, px.is_none());
                    kol.per_bench(a, e, bh, &mut isi);
                });
                for (key, fw) in w {
                    tambah(mm.get_mut(&key).expect("blok ada"), q, fw);
                }
                continue;
            }
            let (x, y) = (m.x[q], m.y[q]);
            let Some(c) = sel(x, y) else { continue };
            if luar(c) {
                continue;
            }
            let (cz, hz) = (m.z[q], m.sz[q] as f64 / 2.0);
            let (zt, zf) = (g.z0[c] as f64, l.fl[c] as f64);
            let mut f = 1.0;
            if let Some((t, d)) = px {
                if !a.proporsional {
                    let Some(zd) = d.z(x, y) else { continue };
                    let zz = t.z(x, y);
                    match zz {
                        Some(zz) if !(cz > zz || cz < zd) => {}
                        _ => continue,
                    }
                } else {
                    f = px_frac(t, Some(d), x, y, cz, m.sx[q] as f64, m.sy[q] as f64, m.sz[q] as f64);
                    if !(f > 0.0) {
                        continue;
                    }
                }
            } else if !a.proporsional {
                if !(cz > zf && cz < zt) {
                    continue;
                }
            } else {
                let (top, bot) = (zt.min(cz + hz), zf.max(cz - hz));
                if !(top > bot) {
                    continue;
                }
                f = (top - bot) / (2.0 * hz);
            }
            let key = ((cz / bh).floor() as i32, l.cs[c] - l.smin + 1, l.cb[c] - l.bmin + 1);
            if px.is_some() {
                mm.entry(key).or_insert_with(|| baru(key.0, key.1, key.2));
            }
            let Some(o) = mm.get_mut(&key) else { continue };
            tambah(o, q, f);
        }
        // ruang galian tanpa blok → waste
        let cov = Cakupan::baru(m);
        for j in 0..ny {
            for i in 0..nx {
                let c = j * nx + i;
                let (zt, zf) = (g.z0[c] as f64, l.fl[c] as f64);
                if luar(c) || !(zf < zt - 0.05) {
                    continue;
                }
                for k in ((zf + 1e-6) / bh).floor() as i32..=((zt - 1e-6) / bh).floor() as i32 {
                    let top = zt.min((k + 1) as f64 * bh);
                    let bot = zf.max(k as f64 * bh);
                    if !(top > bot + 1e-6) {
                        continue;
                    }
                    let Some(o) = mm.get_mut(&(k, l.cs[c] - l.smin + 1, l.cb[c] - l.bmin + 1)) else {
                        continue;
                    };
                    o.unc += cov.unc(m, g.cx[c], g.cy[c], bot, top, (top - zt).abs() < 1e-6) * area;
                }
            }
        }
    }
    let ada_bm = bm.is_some();
    let sgc = if a.sgc != 0.0 && !a.sgc.is_nan() { a.sgc } else { 2.6 };
    let mut out = Vec::new();
    for (_, mut o) in mm {
        if !(o.vol > area * g.h * 0.5) && !(o.nb > 0.0) {
            continue;
        }
        if o.nc == 0 {
            o.nc = 1;
            o.zs = (o.k + 1) as f64 * bh;
            o.i0 = 0;
            o.i1 = 0;
            o.j0 = 0;
            o.j1 = 0;
            o.rim = true;
        }
        let (mut ore, mut met) = (0.0, 0.0);
        for k in 0..kk_n {
            ore += o.t[k];
            met += o.gt[k];
        }
        o.ore = ore;
        o.met = met;
        o.g = if ore > 0.0 { met / ore } else { 0.0 };
        if !o.xs.is_empty() {
            for (e, n) in xn.iter().enumerate() {
                o.xa.insert(n.clone(), if o.xw[e] > 0.0 { o.xs[e] / o.xw[e] } else { f64::NAN });
            }
        }
        o.waste = if ada_bm { o.t[kk_n] + o.unc * sgc } else { o.vol * a.sg_vol };
        o.wv = if ada_bm { o.bw + o.unc } else { o.vol };
        o.tot = if ada_bm { ore + o.waste } else { o.vol * a.sg_vol };
        o.sr = if ore > 0.0 { o.wv / ore } else { f64::INFINITY };
        o.dom = -1;
        let mut mx = o.t[kk_n];
        for k in 0..kk_n {
            if o.t[k] > mx {
                mx = o.t[k];
                o.dom = k as i32;
            }
        }
        o.zt = o.zs / o.nc as f64;
        o.top = (o.k + 1) as f64 * bh;
        out.push(o);
    }
    out.sort_by(|p, q| q.k.cmp(&p.k).then(p.s.cmp(&q.s)).then(p.b.cmp(&q.b)));
    Ok(HasilCadangan { blok: out, ada_bm, presisi })
}
