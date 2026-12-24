//! Cara gali "Tarik jalur alat": simulasi kotak hitung jam demi jam sepanjang garis gerak alat (Pit Studio HTML 0.1.45 a31
//! `schRun` + `schLnFill` / `schLnPass` / `schHaul`, a40 lantai blok tambang `mbz`). Tiap armada menggali jalurnya berurutan,
//! antar-armada paralel; permukaan `S` (f32 seperti Float32Array HTML) dipakai bersama.

use crate::bentuk_blok::{ALAT, di_dalam as pip, js_round, tanggal};
use crate::js::to_fixed as fx;
use crate::sayatan::uk_fmt as angka_id;
use crate::tin::{js_hypot, js_hypot3};
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

type P3 = [f64; 3];

/// Nilai kosong / null pada berkas project = nilai bawaan.
fn nol<'de, D: Deserializer<'de>, T: Default + Deserialize<'de>>(d: D) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

macro_rules! tugas {
    ($($(#[$m:meta])* $f:ident : $t:ty = $d:expr),* $(,)?) => {
        /// Satu area / jalur gali (`SCH.tasks`); nama kolom sama dengan berkas project HTML, kolom lain disimpan utuh di `lain`.
        #[derive(Clone, Debug, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Tugas {
            $($(#[$m])* #[serde(deserialize_with = "nol")] pub $f: $t,)*
            #[serde(rename = "type")]
            pub jenis: String,
            /// jalur angkut (string 3D) ke disposal / ROM
            pub hr: Option<Vec<P3>>,
            /// RL dasar bench blok tambang (a40)
            #[serde(skip_serializing_if = "Option::is_none")]
            pub mbz: Option<f64>,
            #[serde(flatten)]
            pub lain: serde_json::Map<String, Value>,
        }
        impl Default for Tugas {
            fn default() -> Self {
                Tugas { $($f: $d,)* jenis: "line".into(), hr: None, mbz: None, lain: Default::default() }
            }
        }
    };
}
tugas! {
    id: f64 = 0.0,
    nm: String = String::new(),
    pts: Vec<P3> = Vec::new(),
    /// lebar jalur m (`wm` = "m") atau jumlah kotak `nb`
    w: f64 = 10.0,
    wm: String = "blok".into(),
    nb: f64 = 1.0,
    alat: String = "ex120".into(),
    pm2: String = "bkt".into(),
    bkt: f64 = 6.7,
    cyc: f64 = 27.0,
    ff: f64 = 0.85,
    eff: f64 = 0.83,
    sw: f64 = 30.0,
    prod: f64 = 250.0,
    unit: String = "bcmh".into(),
    sch: f64 = 11.0,
    pa: f64 = 90.0,
    ua: f64 = 80.0,
    nu: f64 = 1.0,
    start: f64 = 1.0,
    /// hitung alat angkut
    hl: bool = false,
    hk: String = "r90".into(),
    hp: f64 = 91.0,
    hv: f64 = 60.0,
    vl: f64 = 22.0,
    ve: f64 = 38.0,
    td: f64 = 1.0,
    ts: f64 = 0.8,
    hn: f64 = 0.0,
    hd: f64 = 800.0,
    hf: f64 = 1.15,
    hg: f64 = 8.0,
    /// batas lantai: `none` / `rl` / `depth` / `des`
    fm: String = "depth".into(),
    fv: f64 = 5.0,
    fd: String = "res".into(),
    rlmin: f64 = 0.0,
    bat: f64 = 0.0,
    adv: f64 = 90.0,
    pm: String = "lapis".into(),
    col: String = "#e8590c".into(),
    on: bool = true,
    /// armada, flitch per lintasan, jumlah lintasan, urutan antar jalur (`lapis` / `jalur`)
    grp: String = "A1".into(),
    fl: f64 = 1.0,
    rep: f64 = 1.0,
    ord: String = "lapis".into(),
}

/// `t.x|0` lalu minimal 1
fn bulat1(v: f64) -> f64 {
    if v.is_finite() { v.trunc().max(1.0) } else { 1.0 }
}
pub(crate) fn atau(v: f64, d: f64) -> f64 {
    if v.is_nan() || v == 0.0 { d } else { v }
}
/// `schRL`: panjang string 3D
pub fn panjang(p: &[P3]) -> f64 {
    p.windows(2).map(|q| js_hypot3(q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2])).sum()
}
/// `schSeg`: (jarak terdekat, panjang sampai titik terdekat)
pub(crate) fn ruas(p: &[P3], x: f64, y: f64, tutup: bool) -> (f64, f64) {
    let (mut best, mut acc, mut bs) = (1e18, 0.0, 0.0);
    let n = p.len();
    for i in 0..n - usize::from(!tutup) {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = atau(js_hypot(dx, dy), 1e-9);
        let u = (((x - a[0]) * dx + (y - a[1]) * dy) / (l * l)).clamp(0.0, 1.0);
        let d = js_hypot(a[0] + dx * u - x, a[1] + dy * u - y);
        if d < best {
            best = d;
            bs = acc + u * l;
        }
        acc += l;
    }
    (best, bs)
}

impl Tugas {
    /// `schPrd`: BCM/jam per unit
    pub fn prod_jam(&self, sg: f64) -> f64 {
        if self.pm2 == "bkt" {
            return if self.cyc > 0.0 { self.bkt * self.ff * (3600.0 / self.cyc) * self.eff / (1.0 + self.sw / 100.0) } else { 0.0 };
        }
        self.prod / if self.unit == "tonh" { sg } else { 1.0 }
    }
    /// `schCap`: BCM/shift seluruh unit
    pub fn kapasitas(&self, sg: f64) -> f64 {
        bulat1(self.nu) * self.prod_jam(sg) * (self.sch.max(0.0) * self.pa.max(0.0) / 100.0 * self.ua.max(0.0) / 100.0)
    }
    /// isi parameter dari pustaka unit (a53 `ulApply`)
    pub fn pakai_unit(&mut self, u: &crate::bentuk_blok::Unit) {
        self.alat = u.alat.clone();
        self.pm2 = if u.alat == "man" { "prod" } else { "bkt" }.into();
        (self.bkt, self.cyc, self.ff, self.eff, self.sw) = (u.bkt, u.cyc, u.ff, u.eff, u.sw);
        (self.sch, self.pa, self.ua, self.prod) = (u.sch, u.pa, u.ua, u.prod);
        self.unit = "bcmh".into();
        self.lain.insert("ulib".into(), u.id.clone().into());
    }
    fn nama_alat(&self) -> String {
        let nu = self.nu.trunc();
        ALAT.iter().find(|a| a.0 == self.alat).map_or(self.alat.clone(), |a| a.1.replace("Excavator ", "Excavator kelas ")) + &if nu > 1.0 { format!(" × {}", self.nu) } else { String::new() }
    }
}

/// pengaturan simulasi
#[derive(Clone, Debug)]
pub struct Setelan {
    pub bx: f64,
    pub by: f64,
    pub h: f64,
    /// azimut grid (°), jarak tepi (m), SG, shift per hari, lereng antar-kotak (°, 0 = mati)
    pub az: f64,
    pub tepi: f64,
    pub sg: f64,
    pub shift: f64,
    pub lereng: f64,
    /// jam sebelum fase ini (`off`), tanggal mulai (hari sejak 1970; None = tanpa tanggal)
    pub off: usize,
    pub mulai: Option<i64>,
}

/// `schGridFit`
#[derive(Clone, Debug)]
pub struct Kisi {
    pub bx: f64,
    pub by: f64,
    pub u: [f64; 2],
    pub v: [f64; 2],
    pub s0: f64,
    pub t0: f64,
    pub nx: usize,
    pub ny: usize,
    pub h: f64,
    pub cx: Vec<f64>,
    pub cy: Vec<f64>,
    pub z0: Vec<f32>,
}

impl Kisi {
    fn susun(t: &[&Tugas], bnd: Option<&[[f64; 2]]>, a: &Setelan, topo: &dyn Fn(f64, f64) -> f64) -> Result<Kisi, String> {
        let (bx, by, mg) = (a.bx, a.by, atau(a.tepi, 0.0).max(0.0));
        if !(bx > 0.0 && by > 0.0) {
            return Err("Ukuran blok harus > 0.".into());
        }
        let az = atau(a.az, 0.0) * std::f64::consts::PI / 180.0;
        let u = [crate::jsmath::sin(az), crate::jsmath::cos(az)];
        let v = [-u[1], u[0]];
        let (mut s0, mut s1, mut t0, mut t1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        let mut tambah = |x: f64, y: f64, pad: f64| {
            let (s, q) = (x * u[0] + y * u[1], x * v[0] + y * v[1]);
            (s0, s1) = (s0.min(s - pad), s1.max(s + pad));
            (t0, t1) = (t0.min(q - pad), t1.max(q + pad));
        };
        for t in t {
            let pad = mg
                + if t.jenis == "poly" {
                    0.0
                } else if t.wm != "m" {
                    (bulat1(t.nb) + 1.0) * bx.max(by)
                } else {
                    t.w / 2.0
                };
            t.pts.iter().for_each(|p| tambah(p[0], p[1], pad));
        }
        bnd.into_iter().flatten().for_each(|p| tambah(p[0], p[1], mg));
        s0 = (s0 / bx).floor() * bx;
        t0 = (t0 / by).floor() * by;
        let (nx, ny) = (((s1 - s0) / bx).ceil() as usize, ((t1 - t0) / by).ceil() as usize);
        if nx * ny > 400000 {
            return Err(format!("Grid terlalu besar ({nx} × {ny} blok). Perbesar ukuran blok atau perkecil area."));
        }
        let n = nx * ny;
        let (mut cx, mut cy, mut z0) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
        for j in 0..ny {
            for i in 0..nx {
                let (s, q) = (s0 + (i as f64 + 0.5) * bx, t0 + (j as f64 + 0.5) * by);
                let (x, y) = (s * u[0] + q * v[0], s * u[1] + q * v[1]);
                cx.push(x);
                cy.push(y);
                z0.push(topo(x, y) as f32);
            }
        }
        Ok(Kisi { bx, by, u, v, s0, t0, nx, ny, h: atau(a.h, 2.5).max(0.1), cx, cy, z0 })
    }
    /// `schCorner`
    pub fn sudut(&self, i: f64, j: f64) -> [f64; 2] {
        let (s, q) = (self.s0 + i * self.bx, self.t0 + j * self.by);
        [s * self.u[0] + q * self.v[0], s * self.u[1] + q * self.v[1]]
    }
    /// kotak yang memuat titik (x, y)
    pub fn kotak(&self, x: f64, y: f64) -> Option<usize> {
        let i = ((x * self.u[0] + y * self.u[1] - self.s0) / self.bx).floor();
        let j = ((x * self.v[0] + y * self.v[1] - self.t0) / self.by).floor();
        (i >= 0.0 && j >= 0.0 && i < self.nx as f64 && j < self.ny as f64).then(|| j as usize * self.nx + i as usize)
    }
    /// `schPathMask`: kotak yang dilewati garis, dilebarkan (nb − 1) / 2 kotak ke kiri-kanan
    fn lewat(&self, p: &[P3], nb: f64) -> Vec<bool> {
        let mut m = vec![false; self.nx * self.ny];
        let (st, hw) = (self.bx.min(self.by) / 8.0, nb.max(1.0) / 2.0);
        let ri = hw.ceil() as i64 + 1;
        for k in 0..p.len().saturating_sub(1) {
            let (a, b) = (p[k], p[k + 1]);
            let n = (js_hypot(b[0] - a[0], b[1] - a[1]) / st).ceil().max(1.0);
            for u in 0..=n as usize {
                let u = u as f64;
                let (x, y) = (a[0] + (b[0] - a[0]) * u / n, a[1] + (b[1] - a[1]) * u / n);
                let fs = (x * self.u[0] + y * self.u[1] - self.s0) / self.bx;
                let fq = (x * self.v[0] + y * self.v[1] - self.t0) / self.by;
                let (i, j) = (fs.floor() as i64, fq.floor() as i64);
                for dj in -ri..=ri {
                    for di in -ri..=ri {
                        let (a, b) = (i + di, j + dj);
                        if (a as f64 + 0.5 - fs).abs() > hw || (b as f64 + 0.5 - fq).abs() > hw {
                            continue;
                        }
                        if a >= 0 && b >= 0 && (a as usize) < self.nx && (b as usize) < self.ny {
                            m[b as usize * self.nx + a as usize] = true;
                        }
                    }
                }
            }
        }
        m
    }
}

/// jenis dump truck (`SCHH`): kode, nama, muatan t, bak m³, km/jam isi, km/jam kosong
pub const DT: [(&str, &str, [f64; 4]); 5] = [
    ("dt20", "Dump truck 6×4 (±20 t)", [20.0, 14.0, 20.0, 30.0]),
    ("adt40", "Articulated DT 40 t", [39.0, 24.0, 22.0, 35.0]),
    ("r60", "Rigid DT 60 t (HD465)", [55.0, 34.0, 22.0, 36.0]),
    ("r90", "Rigid DT 90 t (HD785)", [91.0, 60.0, 22.0, 38.0]),
    ("r100", "Rigid DT 100 t (CAT 777)", [98.0, 64.0, 22.0, 40.0]),
];

/// siklus angkut satu jam muat (`schHaul`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Angkut {
    /// jarak sekali jalan (m)
    pub d: f64,
    /// waktu muat & siklus (menit)
    pub lt: f64,
    pub ct: f64,
    /// kebutuhan DT, faktor produksi bila DT kurang
    pub need: f64,
    pub f: f64,
}

fn angkut(t: &Tugas, g: &Kisi, c: usize, zc: f64, sg: f64) -> Angkut {
    let rl = sg / (1.0 + atau(t.sw, 0.0) / 100.0);
    let ld = t.hp.min(t.hv * rl);
    let (lcm, bcm) = (ld / rl, ld / sg);
    let lt = if t.pm2 == "bkt" && t.bkt > 0.0 && t.cyc > 0.0 { (lcm / (t.bkt * t.ff) - 1e-9).ceil() * t.cyc / 60.0 } else { bcm / t.prod_jam(sg).max(1e-6) * 60.0 };
    let gr = atau(t.hg, 8.0).max(1.0) / 100.0;
    let d = match &t.hr {
        Some(h) if h.len() > 1 => {
            let a = h[0];
            let hz = js_hypot(a[0] - g.cx[c], a[1] - g.cy[c]) * atau(t.hf, 1.15);
            hz.max((a[2] - zc).abs() / gr) + panjang(h)
        }
        _ => atau(t.hd, 0.0) + (g.z0[c] as f64 - zc).max(0.0) / gr,
    };
    let (hl, rt) = (d / 1000.0 / t.vl.max(1.0) * 60.0, d / 1000.0 / t.ve.max(1.0) * 60.0);
    let ct = lt + atau(t.ts, 0.0) + hl + atau(t.td, 0.0) + rt;
    let nu = bulat1(t.nu);
    Angkut { d, lt, ct, need: (nu * ct / lt - 1e-6).ceil(), f: if t.hn > 0.0 { (t.hn * lt / (nu * ct)).min(1.0) } else { 1.0 } }
}

/// satu kotak di antrean gali
#[derive(Clone, Debug)]
struct Sel {
    c: usize,
    /// lapis (area) atau None = kolom jalur gali
    k: Option<f64>,
    /// lantai (area) / target tetap (kolom melebar)
    fl: Option<f64>,
    /// target kolom jalur: flitch per lintasan & batas lantai
    nf: Option<(f64, f64)>,
    tg: Option<f64>,
    kunci: [f64; 3],
}

fn urutkan(b: &mut [Sel]) {
    b.sort_by(|a, b| {
        for i in 0..3 {
            let d = a.kunci[i] - b.kunci[i];
            if d != 0.0 && !d.is_nan() {
                return d.partial_cmp(&0.0).unwrap();
            }
        }
        std::cmp::Ordering::Equal
    });
}

/// satu baris rekap: area cepat atau satu armada
#[derive(Clone, Debug)]
pub struct Armada {
    pub nm: String,
    /// indeks tugas anggota (area: satu)
    pub tugas: Vec<usize>,
    pub garis: bool,
    pub cap: f64,
    pub cells: usize,
    pub vol: f64,
    /// jam selesai
    pub done: Option<usize>,
    /// per jalur anggota: (volume, jam mulai, jam selesai)
    pub rinci: Vec<(f64, Option<usize>, usize)>,
    b: Vec<Sel>,
    i: usize,
    start: usize,
    fin: bool,
    li: usize,
    pass: usize,
    kini: usize,
    ld: Option<usize>,
}

/// kotak yang berubah dalam satu jam: (kotak, RL baru, indeks armada)
pub type Ubah = Vec<(u32, f32, u8)>;

/// kontur teras permukaan jadwal: ruas garis flitch, ruas garis bench, titik label RL (satu per elevasi bench)
#[derive(Default)]
pub struct Kontur {
    pub flitch: Vec<[P3; 2]>,
    pub bench: Vec<[P3; 2]>,
    pub label: Vec<P3>,
}

#[derive(Clone)]
pub struct Simulasi {
    pub g: Kisi,
    pub ts: Vec<Armada>,
    pub dc: Vec<Ubah>,
    /// volume per jam per armada
    pub vv: Vec<Vec<f64>>,
    /// kotak kerja terakhir per jam per armada
    pub ps: Vec<Vec<Option<usize>>>,
    pub hd: Vec<Vec<Option<Angkut>>>,
    /// lapis terdalam yang sudah tersentuh sampai jam itu
    pub km: Vec<f64>,
    pub first: Vec<Option<usize>>,
    pub np: usize,
    /// jam per shift
    pub jam: f64,
    pub vtot: f64,
    pub warn: Vec<String>,
    pub a: Setelan,
}

/// permukaan desain untuk lantai: (id, RL TIN presisi → raster, RL raster)
pub struct Desain<'a> {
    pub id: String,
    pub z: Box<dyn Fn(f64, f64) -> f64 + 'a>,
    pub raster: Box<dyn Fn(f64, f64) -> f64 + 'a>,
}

impl<'a> Desain<'a> {
    /// pit / staging hasil desain (`schDes` 'res' / 'stg'): TIN presisi, di luar TIN raster (`schDesZ`)
    pub fn dari_pit(p: &'a crate::pit_final::PitFinal) -> Desain<'a> {
        let t = &p.surf.tin;
        let tin = crate::tin::tinz_tri(&t.x, &t.y, &t.z, &t.t);
        let raster = |x: f64, y: f64| crate::tin_pit::grid_z(&p.surf.g, x, y);
        Desain { id: if p.staging { "stg" } else { "res" }.into(), z: Box::new(move |x, y| tin.as_ref().and_then(|t| t.z(x, y)).unwrap_or_else(|| raster(x, y))), raster: Box::new(raster) }
    }
}

struct Lintasan<'a> {
    g: &'a Kisi,
    bm: &'a [bool],
    tn: f64,
}

impl Lintasan<'_> {
    /// `schLnPass`: kotak satu lintasan jalur gali dari permukaan sekarang
    fn satu(&self, ln: &Tugas, lim: &[f64], pass: usize, s: &[f32]) -> Vec<Sel> {
        let Kisi { nx, ny, bx, by, h, .. } = *self.g;
        let n = nx * ny;
        let lm = self.g.lewat(&ln.pts, bulat1(ln.nb));
        let (mut t, mut pt) = (vec![f32::NAN; n], vec![f32::NAN; n]);
        let mut q: Vec<usize> = Vec::new();
        let nf = bulat1(ln.fl);
        for c in 0..n {
            if !lm[c] || !self.bm[c] || !self.g.z0[c].is_finite() {
                continue;
            }
            let cur = s[c] as f64;
            let tg = ((((cur - 1e-6) / h).floor() - nf + 1.0) * h).max(lim[c]);
            if tg < cur - 0.01 {
                t[c] = tg as f32;
                pt[c] = tg as f32;
                q.push(c);
            }
        }
        if q.is_empty() {
            return Vec::new();
        }
        if self.tn > 0.0 {
            // lereng antar-kotak dijaga: tetangga ikut digali; di luar batas fase / mentok lantai, kotak ini dinaikkan
            let dg = js_hypot(bx, by);
            let nb: [(i64, i64, f64); 8] = [(1, 0, bx), (-1, 0, bx), (0, 1, by), (0, -1, by), (1, 1, dg), (1, -1, dg), (-1, 1, dg), (-1, -1, dg)];
            let mut it = 0;
            while let Some(&c) = q.last() {
                if it >= 3_000_000 {
                    break;
                }
                it += 1;
                q.pop();
                let (i, j) = ((c % nx) as i64, (c / nx) as i64);
                for (di, dj, d) in nb {
                    let (a, b) = (i + di, j + dj);
                    if a < 0 || b < 0 || a >= nx as i64 || b >= ny as i64 {
                        continue;
                    }
                    let k = b as usize * nx + a as usize;
                    if !self.g.z0[k].is_finite() {
                        continue;
                    }
                    let zc = |c: usize| if t[c].is_nan() { s[c] as f64 } else { t[c] as f64 };
                    let (z1, zq, mx) = (zc(c), zc(k), d * self.tn);
                    if zq - z1 <= mx + 1e-3 {
                        continue;
                    }
                    if self.bm[k] {
                        let nt = (z1 + mx).max(lim[k]);
                        if nt < zq - 1e-3 {
                            t[k] = nt as f32;
                            q.push(k);
                        }
                        if nt > z1 + mx + 1e-3 {
                            let rc = (s[c] as f64).min(nt - mx);
                            if rc > z1 + 1e-3 {
                                t[c] = rc as f32;
                                q.push(c);
                            }
                        }
                    } else {
                        let rc = (s[c] as f64).min(zq - mx);
                        if rc > z1 + 1e-3 {
                            t[c] = rc as f32;
                            q.push(c);
                        }
                    }
                }
            }
        }
        let wb = bx.min(by);
        let l = atau(panjang(&ln.pts.iter().map(|p| [p[0], p[1], 0.0]).collect::<Vec<_>>()), 1.0);
        let mut o = Vec::new();
        for c in 0..n {
            if t[c].is_nan() || t[c] as f64 >= s[c] as f64 - 0.01 {
                continue;
            }
            let r = ruas(&ln.pts, self.g.cx[c], self.g.cy[c], false);
            let st = if pass & 1 == 1 { l - r.1 } else { r.1 };
            let kunci = [(st / wb).floor(), 0.0, r.0];
            // pt NaN (kotak tetangga) → bukan kolom jalur; perbandingan JS dengan NaN = false tetapi lm-nya juga harus benar
            let jalur = lm[c] && !(t[c] as f64 > pt[c] as f64 + 1e-3);
            o.push(Sel { c, k: None, fl: (!jalur).then_some(t[c] as f64), nf: jalur.then_some((nf, lim[c])), tg: None, kunci });
        }
        urutkan(&mut o);
        o
    }
}

/// `schRun`
pub fn jalankan(tugas: &[Tugas], bnd: Option<&[[f64; 2]]>, a: &Setelan, topo: &dyn Fn(f64, f64) -> f64, des: &[Desain]) -> Result<Simulasi, String> {
    let sg = atau(a.sg, 2.5).max(0.01);
    let ta: Vec<usize> = (0..tugas.len()).filter(|&i| tugas[i].on && tugas[i].pts.len() >= if tugas[i].jenis == "poly" { 3 } else { 2 }).collect();
    if ta.is_empty() {
        return Err("Belum ada jalur gali: tarik garis jalur alat di 3D dulu.".into());
    }
    let nyala: Vec<&Tugas> = tugas.iter().filter(|t| t.on).collect();
    let g = Kisi::susun(&nyala, bnd, a, topo)?;
    let (nx, ny, h, bx, by) = (g.nx, g.ny, g.h, g.bx, g.by);
    let (n, luas) = (nx * ny, bx * by);
    let sd = atau(a.shift, 2.0);
    let jam = 24.0 / sd;
    let mut warn = Vec::new();
    let cari = |t: &Tugas| des.iter().find(|d| d.id == t.fd).or(des.first()).ok_or_else(|| format!("\"{}\": batas lantai ikut desain, tetapi belum ada desain pit / staging.", t.nm));
    let mulai = |t: &Tugas| js_round((t.start.trunc() - 1.0).max(0.0) * jam) as usize;
    let baru = |nm: String, tugas: Vec<usize>, garis: bool, cap: f64, start: usize| Armada {
        nm,
        rinci: vec![(0.0, None, 0); tugas.len()],
        tugas,
        garis,
        cap,
        cells: 0,
        vol: 0.0,
        done: None,
        b: Vec::new(),
        i: 0,
        start,
        fin: false,
        li: 0,
        pass: 0,
        kini: 0,
        ld: None,
    };
    let mut ts: Vec<Armada> = Vec::new();
    for &ti in ta.iter().filter(|&&i| tugas[i].jenis != "line") {
        let t = &tugas[ti];
        let cap = t.kapasitas(sg);
        if !(cap > 0.0) {
            return Err(format!("Produktivitas \"{}\" harus > 0.", t.nm));
        }
        let fg = if t.fm == "des" { Some(cari(t)?) } else { None };
        let mut s = baru(t.nm.clone(), vec![ti], false, cap, mulai(t));
        let p = &t.pts;
        let tb = (atau(t.bat, 0.0).clamp(0.0, 89.9) * std::f64::consts::PI / 180.0).tan();
        let ar = atau(t.adv, 0.0) * std::f64::consts::PI / 180.0;
        let (ax, ay) = (crate::jsmath::sin(ar), crate::jsmath::cos(ar));
        let (lx, ly, rw) = (ay, -ax, bx.max(by));
        // schCells
        let ko = p.iter().fold([1e18, -1e18, 1e18, -1e18], |b: [f64; 4], q| [b[0].min(q[0]), b[1].max(q[0]), b[2].min(q[1]), b[3].max(q[1])]);
        let nb = bulat1(t.nb);
        let pm = (t.jenis == "path" && t.wm != "m").then(|| g.lewat(p, nb));
        let hw = nb * bx.min(by) / 2.0;
        let pad = if t.jenis != "path" {
            0.0
        } else if pm.is_some() {
            (nb + 1.0) * bx.max(by)
        } else {
            t.w / 2.0
        };
        for c in 0..n {
            let (x, y, z) = (g.cx[c], g.cy[c], g.z0[c] as f64);
            if !z.is_finite() || x < ko[0] - pad || x > ko[1] + pad || y < ko[2] - pad || y > ko[3] + pad {
                continue;
            }
            let (de, stn) = if t.jenis == "poly" {
                if !pip(p, x, y) {
                    continue;
                }
                (ruas(p, x, y, true).0, 0.0)
            } else {
                let r = ruas(p, x, y, false);
                match &pm {
                    Some(m) if !m[c] => continue,
                    Some(_) => ((bx.min(by) / 2.0).max(hw - r.0), r.1),
                    None if r.0 > t.w / 2.0 => continue,
                    None => (t.w / 2.0 - r.0, r.1),
                }
            };
            let mut fl = match (&t.fm[..], &fg) {
                ("rl", _) => t.fv,
                (_, Some(d)) => {
                    let v = (d.raster)(x, y);
                    if v.is_nan() { v } else { z.min(v).max(if t.rlmin > 0.0 { t.rlmin } else { -1e9 }) }
                }
                ("depth", _) => z - t.fv,
                _ => f64::NAN,
            };
            if !fl.is_finite() {
                continue;
            }
            if tb > 0.0 {
                fl = fl.max(z - de * tb);
            }
            if fl >= z - 0.01 {
                continue;
            }
            s.cells += 1;
            s.vol += (z - fl) * luas;
            let (kt, kb) = (((z - 1e-6) / h).floor(), ((fl + 1e-6) / h).floor());
            let (sa, la) = (x * ax + y * ay, x * lx + y * ly);
            let mut k = kt;
            while k >= kb {
                if ((k + 1.0) * h).min(z) - (k * h).max(fl) >= 1e-4 {
                    let kunci = if t.jenis == "poly" {
                        let r = (sa / rw).floor();
                        [-k, r, if r.rem_euclid(2.0) == 1.0 { -la } else { la }]
                    } else if t.pm == "lantai" {
                        [stn, -k, 0.0]
                    } else {
                        [-k, if k.rem_euclid(2.0) == 1.0 { -stn } else { stn }, de]
                    };
                    s.b.push(Sel { c, k: Some(k), fl: Some(fl), nf: None, tg: None, kunci });
                }
                k -= 1.0;
            }
        }
        urutkan(&mut s.b);
        if s.cells == 0 {
            warn.push(format!("\"{}\" tidak memuat blok tergali (cek lantai / lereng / topo).", t.nm));
        }
        s.fin = s.b.is_empty();
        ts.push(s);
    }
    // jalur gali: per armada, urut daftar
    let bm: Vec<bool> = (0..n).map(|c| bnd.is_none_or(|b| crate::bentuk_blok::di_dalam(b, g.cx[c], g.cy[c]))).collect();
    let tn = (atau(a.lereng, 0.0).clamp(0.0, 89.0) * std::f64::consts::PI / 180.0).tan();
    let mut lim: Vec<Vec<f64>> = vec![Vec::new(); tugas.len()];
    let mut gr: IndexMap<String, Vec<usize>> = IndexMap::new();
    for &ti in ta.iter().filter(|&&i| tugas[i].jenis == "line") {
        let t = &tugas[ti];
        if !(t.kapasitas(sg) > 0.0) {
            return Err(format!("Produktivitas \"{}\" harus > 0.", t.nm));
        }
        // schLimFn + lantai blok tambang (a40)
        let d = if t.fm == "des" { Some(cari(t)?) } else { None };
        lim[ti] = (0..n)
            .map(|c| {
                let z0 = g.z0[c] as f64;
                let v = match (&t.fm[..], &d) {
                    ("rl", _) => t.fv,
                    ("depth", _) => z0 - t.fv,
                    (_, Some(d)) => {
                        let z = (d.z)(g.cx[c], g.cy[c]);
                        let z = if z.is_finite() { z0.min(z) } else { z0 };
                        if z.is_nan() { z } else { z.max(if t.rlmin > 0.0 { t.rlmin } else { -1e9 }) }
                    }
                    _ => -1e9,
                };
                match t.mbz {
                    Some(m) => (if v.is_nan() { -1e9 } else { v }).max(m),
                    None => v,
                }
            })
            .collect();
        gr.entry(if t.grp.is_empty() { "A1".into() } else { t.grp.clone() }).or_default().push(ti);
    }
    for (nm, l) in gr {
        let (cap, st) = (tugas[l[0]].kapasitas(sg), mulai(&tugas[l[0]]));
        ts.push(baru(format!("Fleet {nm}"), l, true, cap, st));
    }
    let x = Lintasan { g: &g, bm: &bm, tn };
    // schLnFill: antrean lintasan berikut armada (false = habis)
    let isi = |s: &mut Armada, sf: &[f32]| -> bool {
        let jalur = tugas[s.tugas[0]].ord == "jalur";
        let mr = s.tugas.iter().map(|&i| bulat1(tugas[i].rep)).fold(1.0, f64::max) as usize;
        for _ in 0..100000 {
            let ps;
            if jalur {
                if s.li >= s.tugas.len() {
                    return false;
                }
                if s.pass >= bulat1(tugas[s.tugas[s.li]].rep) as usize {
                    s.li += 1;
                    s.pass = 0;
                    continue;
                }
                s.kini = s.li;
                ps = s.pass;
                s.pass += 1;
            } else {
                if s.li >= s.tugas.len() {
                    s.li = 0;
                    s.pass += 1;
                }
                if s.pass >= mr {
                    return false;
                }
                let l = s.li;
                s.li += 1;
                if s.pass >= bulat1(tugas[s.tugas[l]].rep) as usize {
                    continue;
                }
                s.kini = l;
                ps = s.pass;
            }
            let ti = s.tugas[s.kini];
            s.b = x.satu(&tugas[ti], &lim[ti], ps, sf);
            s.i = 0;
            if !s.b.is_empty() {
                return true;
            }
        }
        false
    };
    let mut sf = g.z0.clone();
    let (mut first, mut last_k) = (vec![None; n], 1e9f64);
    let (mut dc, mut vv, mut ps, mut hd, mut km) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    const MAXP: usize = 200000;
    let mut p = 0;
    while p < MAXP {
        let mut any = false;
        let mut ch: IndexMap<usize, (f32, u8)> = IndexMap::new();
        let m = ts.len();
        let (mut vols, mut locs, mut hds) = (vec![0.0; m], vec![None; m], vec![None; m]);
        for (si, s) in ts.iter_mut().enumerate() {
            if s.fin {
                continue;
            }
            any = true;
            if p < s.start {
                continue;
            }
            if s.garis && s.i >= s.b.len() && !isi(s, &sf) {
                s.fin = true;
                s.done = s.ld;
                continue;
            }
            let t = &tugas[s.tugas[s.kini]];
            let mut rem = t.kapasitas(sg) / jam;
            let (mut v, mut lc) = (0.0, None);
            if t.hl {
                let rentang = |b: &Sel| match b.k {
                    None => (sf[b.c] as f64, b.tg.or(b.fl).unwrap_or(-1e9)),
                    Some(k) => (((k + 1.0) * h).min(sf[b.c] as f64), (k * h).max(b.fl.unwrap_or(-1e9))),
                };
                if let Some(b) = s.b[s.i..].iter().find(|b| {
                    let (a, z) = rentang(b);
                    a > z + 1e-6
                }) {
                    let r = angkut(t, &g, b.c, rentang(b).0, sg);
                    rem *= r.f;
                    hds[si] = Some(r);
                }
            }
            while rem > 1e-9 {
                if s.i >= s.b.len() {
                    if s.garis && isi(s, &sf) {
                        continue;
                    }
                    break;
                }
                let kini = s.kini;
                let b = &mut s.b[s.i];
                let c = b.c;
                let (top, bot, k) = match b.k {
                    None => {
                        let cur = sf[c] as f64;
                        let tg = *b.tg.get_or_insert_with(|| match b.nf {
                            Some((nf, lim)) => ((((cur - 1e-6) / h).floor() - nf + 1.0) * h).max(lim),
                            None => b.fl.unwrap_or(f64::NAN),
                        });
                        (cur, tg, ((tg + 1e-6) / h).floor())
                    }
                    Some(k) => (((k + 1.0) * h).min(sf[c] as f64), (k * h).max(b.fl.unwrap_or(f64::NAN)), k),
                };
                if top <= bot + 1e-6 {
                    s.i += 1;
                    continue;
                }
                let need = (top - bot) * luas;
                let gali;
                if need <= rem + 1e-9 {
                    sf[c] = bot as f32;
                    rem -= need;
                    gali = need;
                    s.i += 1;
                } else {
                    sf[c] = (top - rem / luas) as f32;
                    gali = rem;
                    rem = 0.0;
                }
                v += gali;
                if s.garis {
                    s.rinci[kini].0 += gali;
                }
                ch.insert(c, (sf[c], si as u8));
                lc = Some(c);
                last_k = last_k.min(k);
                first[c].get_or_insert(p);
            }
            if v > 0.0 {
                s.ld = Some(p);
                if s.garis {
                    s.vol += v;
                    s.rinci[s.kini].2 = p;
                    s.rinci[s.kini].1.get_or_insert(p);
                }
            }
            if !s.garis && s.i >= s.b.len() && s.done.is_none() {
                s.done = Some(p);
                s.fin = true;
            }
            vols[si] = v;
            locs[si] = lc;
        }
        if !any {
            break;
        }
        dc.push(ch.into_iter().map(|(c, (z, t))| (c as u32, z, t)).collect::<Ubah>());
        vv.push(vols);
        ps.push(locs);
        hd.push(hds);
        km.push(last_k);
        p += 1;
    }
    while vv.last().is_some_and(|v| v.iter().all(|x| *x <= 0.0)) {
        vv.pop();
        dc.pop();
        ps.pop();
        hd.pop();
        km.pop();
    }
    if p >= MAXP {
        warn.push(format!("Dihentikan pada {MAXP} jam — kapasitas terlalu kecil dibanding volume."));
    }
    let fc = first.iter().flatten().count();
    for s in ts.iter_mut().filter(|s| s.garis) {
        s.cells = fc;
    }
    let vtot = vv.iter().fold(0.0, |a, r: &Vec<f64>| a + r.iter().fold(0.0, |x, y| x + y));
    Ok(Simulasi { np: vv.len(), g, ts, dc, vv, ps, hd, km, first, jam, vtot, warn, a: a.clone() })
}

/// satu periode tampilan / tabel (`schBnd`): jam a..=b
#[derive(Clone, Debug, PartialEq)]
pub struct Rentang {
    pub a: usize,
    pub b: usize,
    pub lab: String,
}

/// satu baris tabel (`schRows`)
#[derive(Clone, Debug)]
pub struct Baris {
    pub r: Rentang,
    pub v: Vec<f64>,
    pub tot: f64,
    pub cum: f64,
    /// per armada: (jarak angkut rata-rata, DT perlu)
    pub hh: Vec<Option<(f64, f64)>>,
}

/// `schLab(p)`: label jam ke-p ("H1 DS · 01/12/2026")
pub fn label(a: &Setelan, p: usize, jam: bool) -> String {
    let sd = atau(a.shift, 2.0);
    let hps = 24.0 / sd;
    let g = p + a.off;
    let (d, hr) = (g / 24, g % 24);
    let s = (hr as f64 / hps).floor() as usize;
    let nm = match sd as i64 {
        2 => ["DS", "NS"][s.min(1)],
        3 => ["S1", "S2", "S3"][s.min(2)],
        _ => "Shift",
    };
    let mut t = format!("H{} {nm}", d + 1);
    if jam {
        t += &format!(" {:02}:00", (6 + hr) % 24);
    }
    if let Some(m) = a.mulai {
        let (y, b, h) = tanggal(m + d as i64);
        t += &format!(" · {h:02}/{b:02}/{y}");
    }
    t
}

impl Simulasi {
    /// `schBnd`: unit `h` jam, `s` shift, `d` hari, `w` minggu, `m` bulan (30 hari), `f` flitch, `b` bench (tinggi `hb`)
    pub fn rentang(&self, unit: &str, hb: f64) -> Vec<Rentang> {
        let (off, np, h) = (self.a.off, self.np, self.g.h);
        let mut o = Vec::new();
        if unit == "f" || unit == "b" {
            let hb = if unit == "f" { h } else { h.max(atau(hb, 10.0)) };
            let key = |q: usize| ((self.km[q] * h + 1e-6) / hb).floor();
            let mut a = 0;
            for q in 1..=np {
                if q == np || key(q) != key(q - 1) {
                    let k = key(a);
                    o.push(Rentang { a, b: q - 1, lab: format!("{} RL {} → {}", if unit == "f" { "Flitch" } else { "Bench" }, angka_id((k + 1.0) * hb, 1), angka_id(k * hb, 1)) });
                    a = q;
                }
            }
            return o;
        }
        let l = match unit {
            "h" => 1,
            "s" => self.jam as usize,
            "d" => 24,
            "w" => 168,
            _ => 720,
        };
        let mut a = 0;
        while a < np {
            let n = (a + off) / l + 1;
            let b = (n * l - off - 1).min(np - 1);
            let lab = match unit {
                "h" => label(&self.a, a, true),
                "s" => label(&self.a, a, false),
                "d" => format!("Hari {n}"),
                "w" => format!("Minggu {n}"),
                _ => format!("Bulan {n}"),
            };
            o.push(Rentang { a, b, lab });
            a = b + 1;
        }
        o
    }
    /// `schSurf(p)`: permukaan sesudah jam p (None = topografi awal)
    pub fn permukaan(&self, p: Option<usize>) -> Vec<f32> {
        let mut s = self.g.z0.clone();
        for d in p.into_iter().flat_map(|p| &self.dc[..=p]) {
            for &(c, z, _) in d {
                s[c as usize] = z;
            }
        }
        s
    }
    /// `schContour`: kontur teras permukaan `s` tiap flitch dan tiap kelipatan tinggi bench `hb`
    pub fn kontur(&self, s: &[f32], hb: f64) -> Kontur {
        let g = &self.g;
        let (nx, h) = (g.nx, g.h);
        let hb = h.max(atau(hb, 10.0));
        let z = |c: usize| s[c] as f64;
        let mut o = Kontur::default();
        for j in 0..g.ny.saturating_sub(1) {
            for i in 0..nx.saturating_sub(1) {
                let a = j * nx + i;
                let q = [a, a + 1, a + nx + 1, a + nx];
                if q.iter().any(|&c| !g.z0[c].is_finite()) {
                    continue;
                }
                let (lo, hi) = q.iter().fold((f64::MAX, f64::MIN), |(l, t), &c| (l.min(z(c)), t.max(z(c))));
                if hi - lo < 1e-3 {
                    continue;
                }
                let mut k = ((lo + 1e-4) / h).ceil();
                while k * h < hi - 1e-4 {
                    let zz = k * h;
                    k += 1.0;
                    let mut p: Vec<P3> = Vec::with_capacity(4);
                    for m in 0..4 {
                        let (u, v) = (q[m], q[(m + 1) % 4]);
                        if (z(u) - zz) * (z(v) - zz) < 0.0 {
                            let t = (zz - z(u)) / (z(v) - z(u));
                            p.push([g.cx[u] + (g.cx[v] - g.cx[u]) * t, g.cy[u] + (g.cy[v] - g.cy[u]) * t, zz]);
                        }
                    }
                    if p.len() < 2 {
                        continue;
                    }
                    let bench = (zz / hb - bulat1(zz / hb)).abs() < 1e-6;
                    let l = if bench { &mut o.bench } else { &mut o.flitch };
                    l.extend(p.chunks_exact(2).map(|w| [w[0], w[1]]));
                    if bench && !o.label.iter().any(|q| q[2] == zz) {
                        o.label.push(p[0]);
                    }
                }
            }
        }
        o
    }
    /// `schRows`
    pub fn tabel(&self, r: &[Rentang]) -> Vec<Baris> {
        let mut cum = 0.0;
        r.iter()
            .map(|r| {
                let v: Vec<f64> = (0..self.ts.len()).map(|t| (r.a..=r.b).fold(0.0, |s, k| s + self.vv[k][t])).collect();
                let tot = v.iter().fold(0.0, |a, b| a + b);
                cum += tot;
                let hh = (0..self.ts.len())
                    .map(|t| {
                        let (mut d, mut k, mut n) = (0.0, 0.0, 0.0f64);
                        for j in r.a..=r.b {
                            if let Some(h) = self.hd[j][t].filter(|_| self.vv[j][t] > 0.0) {
                                d += h.d;
                                k += 1.0;
                                n = n.max(h.need);
                            }
                        }
                        (k > 0.0).then(|| (d / k, n))
                    })
                    .collect();
                Baris { r: r.clone(), v, tot, cum, hh }
            })
            .collect()
    }
    /// `schCsv`
    pub fn csv(&self, r: &[Rentang], tugas: &[Tugas]) -> String {
        let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        let t1 = |s: &Armada| &tugas[s.tugas[0]];
        let sg = self.a.sg;
        let ht: Vec<usize> = (0..self.ts.len()).filter(|&i| t1(&self.ts[i]).hl).collect();
        let mut kepala = vec!["Periode".to_string()];
        kepala.extend(self.ts.iter().map(|s| q(&format!("{} (BCM)", s.nm))));
        kepala.extend(["Total BCM".into(), "Kumulatif BCM".into(), format!("Ton (SG {sg})")]);
        for &i in &ht {
            kepala.extend([q(&format!("{} DT perlu", self.ts[i].nm)), q(&format!("{} jarak angkut m", self.ts[i].nm))]);
        }
        let mut l = vec![kepala.join(",")];
        for b in self.tabel(r) {
            let mut k = vec![q(&b.r.lab)];
            k.extend(b.v.iter().map(|v| fx(*v, 1)));
            k.extend([fx(b.tot, 1), fx(b.cum, 1), fx(b.tot * sg, 1)]);
            for &i in &ht {
                k.extend(b.hh[i].map_or([String::new(), String::new()], |(d, n)| [n.to_string(), fx(d, 0)]));
            }
            l.push(k.join(","));
        }
        l.push(String::new());
        l.push("Area,Alat,Jenis,Kapasitas BCM/shift,Volume BCM,Blok kolom,Selesai".into());
        for s in &self.ts {
            let t = t1(s);
            l.push(
                [
                    q(&s.nm),
                    q(&format!("{} ×{} PA {}% UA {}% jadwal {} jam", t.nama_alat(), bulat1(t.nu), t.pa, t.ua, t.sch)),
                    if t.jenis == "poly" { "poligon" } else { "jalur" }.into(),
                    fx(s.cap, 1),
                    fx(s.vol, 1),
                    s.cells.to_string(),
                    q(&s.done.map_or("-".into(), |p| label(&self.a, p, false))),
                ]
                .join(","),
            );
        }
        l.push(String::new());
        l.push(q(&format!("Grid {} x {} m, lapis {} m, azimut {}°", self.g.bx, self.g.by, self.g.h, self.a.az)));
        l.join("\r\n")
    }
    /// `schMask`: kotak tergali sampai jam `upto`, dilebarkan `dil` kotak
    pub fn topeng(&self, dil: usize, upto: Option<usize>) -> Vec<bool> {
        let (nx, ny) = (self.g.nx as i64, self.g.ny as i64);
        let mut m: Vec<bool> = self.first.iter().map(|f| f.is_some_and(|f| upto.is_none_or(|u| f <= u))).collect();
        for _ in 0..dil {
            let l = m.clone();
            for j in 0..ny {
                for i in 0..nx {
                    let c = (j * nx + i) as usize;
                    m[c] = l[c] || (-1..=1).any(|dj| (-1..=1).any(|di| (0..nx).contains(&(i + di)) && (0..ny).contains(&(j + dj)) && l[((j + dj) * nx + i + di) as usize]));
                }
            }
        }
        m
    }
    /// `schStr`: permukaan satu periode (`semua` = None → jam p) atau semua periode, `.str` Surpac
    pub fn str(&self, p: usize, semua: Option<&[Rentang]>, tgl: &str) -> String {
        let mut l = vec![format!("pit_schedule,{tgl},,ssi_styles:survey.ssi"), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into()];
        let rapi = |s: &str, x: &[char]| s.replace(x, " ").split_whitespace().collect::<Vec<_>>().join(" ");
        let g = &self.g;
        let mut put = |sn: usize, s: &[f32], m: Option<&[bool]>, d: &str| {
            for j in 0..g.ny {
                let mut ada = false;
                for i in 0..=g.nx {
                    let c = j * g.nx + i;
                    if i < g.nx && g.z0[c].is_finite() && m.is_none_or(|m| m[c]) {
                        l.push(format!("{sn}, {}, {}, {}, {d}", fx(g.cy[c], 3), fx(g.cx[c], 3), fx(s[c] as f64, 3)));
                        ada = true;
                    } else if ada {
                        l.push("0, 0.000, 0.000, 0.000,".into());
                        ada = false;
                    }
                }
            }
        };
        match semua {
            None => put(1, &self.permukaan(Some(p)), None, &rapi(&label(&self.a, p, false), &[',', '·'])),
            Some(r) => {
                let m = self.topeng(1, None);
                for (i, r) in r.iter().enumerate() {
                    put((i + 1).min(32000), &self.permukaan(Some(r.b)), Some(&m), &rapi(&r.lab, &[',', '·', '→']));
                }
            }
        }
        l.push("0, 0.000, 0.000, 0.000, END".into());
        l.join("\r\n") + "\r\n"
    }
    /// `schToTopo`: string topografi baru = topografi lama di luar galian + titik permukaan di dalamnya
    pub fn topografi(&self, p: usize, lama: &[Vec<P3>]) -> Vec<Vec<P3>> {
        let (rm, ad, s) = (self.topeng(1, Some(p)), self.topeng(2, Some(p)), self.permukaan(Some(p)));
        let mut o = Vec::new();
        for g in lama {
            let mut seg: Vec<P3> = Vec::new();
            for q in g {
                if self.g.kotak(q[0], q[1]).is_some_and(|c| rm[c]) {
                    if !seg.is_empty() {
                        o.push(std::mem::take(&mut seg));
                    }
                } else {
                    seg.push(*q);
                }
            }
            if !seg.is_empty() {
                o.push(seg);
            }
        }
        for c in 0..s.len() {
            if ad[c] && s[c].is_finite() {
                o.push(vec![[self.g.cx[c], self.g.cy[c], s[c] as f64]]);
            }
        }
        o
    }
}

/// potong poligon cembung pada `±(p[k] − v) ≥ 0`
fn belah(p: &[P3], k: usize, v: f64, atas: bool) -> Vec<P3> {
    let d = |q: &P3| if atas { q[k] - v } else { v - q[k] };
    let mut o = Vec::with_capacity(p.len() + 1);
    for i in 0..p.len() {
        let (a, b) = (&p[i], &p[(i + 1) % p.len()]);
        let (da, db) = (d(a), d(b));
        if da >= 0.0 {
            o.push(*a);
        }
        if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
            let u = da / (da - db);
            o.push([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * u));
        }
    }
    o
}

impl Kisi {
    /// segitiga topografi tanpa bagian yang jatuh di kotak tergali; hasil = poligon cembung (koordinat asli)
    pub fn topo_terpotong(&self, gali: &[bool], tri: impl Iterator<Item = [P3; 3]>) -> Vec<Vec<P3>> {
        let g = self;
        let (nx, ny) = (g.nx as i64, g.ny as i64);
        let ke = |p: &P3| [(p[0] * g.u[0] + p[1] * g.u[1] - g.s0) / g.bx, (p[0] * g.v[0] + p[1] * g.v[1] - g.t0) / g.by, p[2]];
        let dari = |p: &P3| {
            let c = g.sudut(p[0], p[1]);
            [c[0], c[1], p[2]]
        };
        let tergali = |i: i64, j: i64| i >= 0 && j >= 0 && i < nx && j < ny && gali[(j * nx + i) as usize];
        let mut o = Vec::new();
        for s in tri {
            let q = s.map(|p| ke(&p));
            let r = |k: usize| (q[0][k].min(q[1][k]).min(q[2][k]).floor() as i64, q[0][k].max(q[1][k]).max(q[2][k]).ceil() as i64);
            let ((i0, i1), (j0, j1)) = (r(0), r(1));
            let (a0, a1, b0, b1) = (i0.max(0), i1.min(nx), j0.max(0), j1.min(ny));
            if !(b0..b1).any(|j| (a0..a1).any(|i| tergali(i, j))) {
                o.push(s.to_vec());
                continue;
            }
            // per baris kotak; deretan kotak yang tidak tergali digabung menjadi satu potongan
            let mut p = q.to_vec();
            for j in b0 - 1..=b1 {
                // baris sebelum / sesudah grid = seluruh sisa di luar
                let baris = if j < b0 {
                    let x = belah(&p, 1, b0 as f64, false);
                    p = belah(&p, 1, b0 as f64, true);
                    x
                } else if j == b1 {
                    std::mem::take(&mut p)
                } else {
                    let x = belah(&p, 1, (j + 1) as f64, false);
                    p = belah(&p, 1, (j + 1) as f64, true);
                    x
                };
                if baris.len() < 3 {
                    continue;
                }
                if j < b0 || j == b1 {
                    o.push(baris.iter().map(dari).collect());
                    continue;
                }
                let mut a = i0 - 1;
                let mut i = a0;
                while i <= a1 {
                    if i == a1 || tergali(i, j) {
                        let b = if i == a1 { i1 + 1 } else { i };
                        if b > a {
                            let x = belah(&belah(&baris, 0, a as f64, true), 0, b as f64, false);
                            if x.len() > 2 {
                                o.push(x.iter().map(dari).collect());
                            }
                        }
                        a = i + 1;
                    }
                    i += 1;
                }
            }
        }
        o
    }

    /// permukaan galian `s`: kotak `gali` berundak (warna per kotak) + topografi di luarnya
    #[allow(clippy::too_many_arguments)]
    pub fn mesh(&self, m: &mut crate::Mesh, s: &[f32], gali: &[bool], tri: Option<&crate::tin::Tin>, o: &[f64; 3], topo: &dyn Fn(f64, f64) -> f64, warna: &dyn Fn(usize) -> [f32; 3]) {
        let g = self;
        if let Some(t) = tri {
            let (z0, z1) = t.segitiga().flatten().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q[2]), b.max(q[2])));
            for q in self.topo_terpotong(gali, t.segitiga()) {
                let z = q.iter().map(|p| p[2]).sum::<f64>() / q.len() as f64;
                let v: Vec<glam::Vec3> = q.iter().map(|p| glam::Vec3::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32)).collect();
                m.poli(&v, crate::warna_topo(z, z0, z1), crate::TOPO);
            }
        }
        let v = |q: [f64; 2], z: f64| glam::Vec3::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (z - o[2]) as f32);
        for c in (0..s.len()).filter(|&c| gali[c]) {
            let (i, j) = ((c % g.nx) as i64, (c / g.nx) as i64);
            let q = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| g.sudut((i + a) as f64, (j + b) as f64));
            let (z, rgb) = (s[c] as f64, warna(c));
            m.quad(v(q[0], z), v(q[1], z), v(q[2], z), v(q[3], z), rgb, crate::PERMUKAAN);
            // dinding ke tetangga yang lebih tinggi: kotak tergali = datar, topografi = mengikuti permukaannya
            let gelap = rgb.map(|x| x * 0.72);
            for (k, (di, dj)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                let (a, b) = (q[k], q[(k + 1) % 4]);
                let (x, y) = (i + di, j + dj);
                let t = (x >= 0 && y >= 0 && x < g.nx as i64 && y < g.ny as i64).then(|| (y * g.nx as i64 + x) as usize);
                let (za, zb) = match t {
                    Some(t) if gali[t] => (s[t] as f64, s[t] as f64),
                    _ => (topo(a[0], a[1]), topo(b[0], b[1])),
                };
                if za.max(zb) > z + 1e-3 {
                    m.quad(v(b, z), v(a, z), v(a, za.max(z)), v(b, zb.max(z)), gelap, crate::PERMUKAAN);
                }
            }
        }
    }
}

impl Simulasi {
    pub fn topo_terpotong(&self, gali: &[bool], tri: impl Iterator<Item = [P3; 3]>) -> Vec<Vec<P3>> {
        self.g.topo_terpotong(gali, tri)
    }

    /// permukaan sesudah jam `p`
    pub fn mesh(&self, m: &mut crate::Mesh, p: Option<usize>, tri: Option<&crate::tin::Tin>, o: &[f64; 3], topo: &dyn Fn(f64, f64) -> f64, warna: &dyn Fn(usize) -> [f32; 3]) {
        let gali: Vec<bool> = self.first.iter().map(|f| p.is_some_and(|p| f.is_some_and(|f| f <= p))).collect();
        self.g.mesh(m, &self.permukaan(p), &gali, tri, o, topo, warna);
    }
}

/// `schPar`: `n` salinan sejajar selebar jalur di sisi kanan (`sisi` = 1) / kiri (−1), arah bolak-balik
pub fn sejajar(t: &Tugas, n: usize, sisi: f64, kotak: f64) -> Vec<Tugas> {
    let (Some(a), Some(b)) = (t.pts.first(), t.pts.last()) else { return Vec::new() };
    let l = atau(js_hypot(b[0] - a[0], b[1] - a[1]), 1.0);
    let (ox, oy, w) = ((b[1] - a[1]) / l * sisi, -(b[0] - a[0]) / l * sisi, bulat1(t.nb) * kotak);
    (1..=n)
        .map(|k| {
            let mut c = t.clone();
            c.nm = format!("{} +{k}", t.nm);
            c.pts = t.pts.iter().map(|q| [q[0] + ox * w * k as f64, q[1] + oy * w * k as f64, q[2]]).collect();
            if k & 1 == 1 {
                c.pts.reverse();
            }
            c
        })
        .collect()
}
