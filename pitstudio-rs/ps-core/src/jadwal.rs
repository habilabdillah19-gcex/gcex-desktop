//! Jadwal tambang otomatis — port dari `apRun` Pit Studio HTML v24 (0.1.37), termasuk a101/a103/a104/a106.
//!
//! Port dibuat setia baris demi baris agar hasilnya IDENTIK dengan versi HTML (diuji terhadap
//! data/jadwal/v_*.json). Hal yang sengaja ditiru:
//! - urutan iterasi `Map` JS (set kunci lama tidak memindah posisi) → `IndexMap` + `shift_remove`;
//! - `Math.hypot` V8 (penjumlahan Kahan) → [`js_hypot`];
//! - trigonometri fdlibm (V8) → crate `libm` (juga menjamin hasil sama di Windows/Linux);
//! - konversi angka JS (`+x`, `x||0`, `x|0`) → [`js_num`] dkk.
//! Kalender diberikan sebagai input.

use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

const INF: f64 = f64::INFINITY;
/// Bobot 1 bench kerucut dalam skor calon (a104).
const AP_KW: f64 = 1.5;

// ---------- konversi gaya JavaScript ----------

/// `+v` di JavaScript (undefined → NaN, null → 0, "" → 0, true → 1).
pub fn js_num(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => *b as i32 as f64,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() { 0.0 } else { t.parse().unwrap_or(f64::NAN) }
        }
        Some(_) => f64::NAN,
    }
}
/// `+v || 0`
fn num0(v: Option<&Value>) -> f64 {
    let x = js_num(v);
    if x.is_nan() { 0.0 } else { x }
}
/// `v | 0` (ToInt32)
fn int32(v: Option<&Value>) -> i64 {
    let x = js_num(v);
    if !x.is_finite() { 0 } else { (x.trunc() as i64 as i32) as i64 }
}
pub(crate) fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
fn teks(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}
/// `Math.round` JavaScript (setengah dibulatkan ke atas).
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}
/// `Math.hypot(a, b)` persis seperti V8 (skala + penjumlahan Kahan).
pub fn js_hypot(a: f64, b: f64) -> f64 {
    let (a, b) = (a.abs(), b.abs());
    if a.is_infinite() || b.is_infinite() {
        return INF;
    }
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    let m = a.max(b);
    if m == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for v in [a, b] {
        let n = v / m;
        let s = n * n - comp;
        let p = sum + s;
        comp = (p - sum) - s;
        sum = p;
    }
    sum.sqrt() * m
}

// ---------- input ----------

#[derive(Debug, Clone, Deserialize)]
pub struct BlokJ {
    pub key: String,
    pub k: i32,
    pub s: i32,
    pub b: i32,
    pub vol: f64,
    pub ore: f64,
    pub met: f64,
    pub g: Option<f64>,
    pub waste: f64,
    pub wv: Option<f64>,
    pub i0: i64,
    pub i1: i64,
    pub j0: i64,
    pub j1: i64,
    /// Nilai kolom sulfur (untuk kuncian oksida/sulfida); None = tidak ada.
    #[serde(default)]
    pub s_attr: Option<f64>,
}
impl BlokJ {
    fn wv_(&self) -> f64 {
        self.wv.unwrap_or(self.vol)
    }
    fn g_(&self) -> f64 {
        self.g.unwrap_or(f64::NAN)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct GridJ {
    pub nx: usize,
    pub ny: usize,
    pub cx: Vec<Option<f64>>,
    pub cy: Vec<Option<f64>>,
    pub ux: Option<f64>,
    pub uy: Option<f64>,
    pub vx: Option<f64>,
    pub vy: Option<f64>,
    /// ukuran blok grid jadwal (m); None = 5
    #[serde(default)]
    pub bx: Option<f64>,
    #[serde(default)]
    pub by: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InputJadwal {
    pub blok: Vec<BlokJ>,
    pub grid: GridJ,
    /// Tinggi bench (m).
    pub bh: f64,
    /// Nama kolom atribut numerik (untuk pemilihan kolom sulfur).
    #[serde(default)]
    pub xn: Vec<String>,
    /// Titik string jalan (`RES.S` t='road') pit aktif, untuk aturan drop cut (0.1.42 `sq.ramp`).
    #[serde(default)]
    pub jalan: Vec<[f64; 3]>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Fleet {
    /// Kapasitas per shift (BCM).
    pub cap: f64,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PeriodeKal {
    pub lab: String,
    pub shifts: f64,
}

/// Pengaturan dalam bentuk objek JSON `tg` (target) dan `sq` (aturan) seperti di Pit Studio HTML.
#[derive(Debug, Clone)]
pub struct Pengaturan {
    pub tg: serde_json::Map<String, Value>,
    pub sq: serde_json::Map<String, Value>,
}

// ---------- output ----------

#[derive(Debug, Clone, Default)]
pub struct PeriodeHasil {
    /// blok terkunci yang digali melanggar urutan
    pub viol: usize,
    pub p: usize,
    pub lab: String,
    pub cap: f64,
    pub fc: Vec<f64>,
    pub fu: Vec<f64>,
    /// Indeks blok (urut pertama kali disentuh).
    pub blok: Vec<usize>,
    pub vol: f64,
    pub ore: f64,
    pub met: f64,
    pub su: f64,
    pub wv: f64,
    pub wt: f64,
    pub tail: bool,
    /// 0.1.38: ore umpan (blok ore sah, bukan serpihan kadar rendah) — periode tanpa ore umpan tidak dihitung meleset kuncian Grade
    pub ore_l: f64,
    pub lack: bool,
    pub sr: f64,
    pub g: Option<f64>,
    pub sh: Option<f64>,
    pub miss_s: bool,
    pub miss_g: bool,
    pub miss_x: bool,
    pub exc_x: bool,
    pub miss: bool,
    pub forced: bool,
    /// Urutan gali per fleet: indeks blok (bisa berulang bila blok digali sebagian di beberapa langkah).
    pub pos: Vec<Vec<usize>>,
    /// Fraksi volume tiap blok yang digali di periode ini (indeks blok, fraksi), urut langkah gali.
    pub frac: Vec<(usize, f64)>,
    /// fleet penggali tiap potongan `frac`
    pub frac_fleet: Vec<usize>,
    pub(crate) ada: HashSet<usize>,
}

#[derive(Debug, Clone)]
pub struct Berhenti {
    pub lock: String,
    pub p: usize,
    pub lab: String,
    pub sr: f64,
    pub miss: usize,
    pub allow: f64,
    pub left: usize,
    pub lo: f64,
    pub lw: f64,
    pub sr_left: f64,
    pub sr_all: f64,
}

#[derive(Debug, Clone)]
pub struct HasilJadwal {
    pub periode: Vec<PeriodeHasil>,
    /// Periode tempat tiap blok selesai (indeks periode kalender), per indeks blok.
    pub selesai: Vec<Option<usize>>,
    pub sisa: Vec<usize>,
    pub stop: Option<Berhenti>,
    pub ok_pct: i64,
    pub n_relax: usize,
    /// Pembukaan tiap bench (`PL._buka`): (k, blok di jalan?, blok tergali bench atas, blok bench atas, dilonggarkan)
    pub buka: Vec<Buka>,
    pub lock: String,
    pub lock_on: bool,
}

impl HasilJadwal {
    /// Jumlah periode yang tidak memenuhi target (`plRep` okO / okS / okG). `pintar` = hasil `apRun`: rentang ore & kadar
    /// (min–maks), selain itu hanya batas bawah.
    pub fn meleset(&self, tg: &serde_json::Map<String, Value>, pintar: bool) -> usize {
        let v = |k: &str| js_num(tg.get(k));
        let (ore, oremax, gmin, gmax, srmax) = (v("ore"), v("oremax"), v("gmin"), v("gmax"), v("srmax"));
        self.periode
            .iter()
            .filter(|q| {
                let o = (!(ore > 0.0) || q.ore >= ore * 0.98) && (!pintar || !(oremax > 0.0) || q.ore <= oremax * 1.02);
                let s = !(srmax > 0.0) || !(q.ore > 0.0) || q.wv / q.ore <= srmax * 1.02;
                let g = q.met / q.ore;
                let g = !(q.ore > 0.0) || ((!(gmin > 0.0) || g >= gmin) && (!pintar || !(gmax > 0.0) || g <= gmax));
                !(o && s && g)
            })
            .count()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Buka {
    pub k: i32,
    pub ramp: Option<bool>,
    pub atas: usize,
    pub ada_atas: usize,
    pub relax: bool,
}

/// 0.1.42 `apRampAkses` (a112): blok pertama sebuah bench harus dekat titik jalan pada elevasi bench itu
/// (≤ max(0,75·lebar blok + 10 m, jarak terdekat bench + 0,75·lebar)). Bench tanpa titik jalan tidak dibatasi.
/// None = tidak ada jalan / grid. Some(v): v[i] = blok i boleh membuka bench-nya.
fn ap_ramp_akses(b: &[BlokJ], gd: &GridJ, bh: f64, jalan: &[[f64; 3]]) -> Option<Vec<bool>> {
    if jalan.is_empty() || gd.cx.is_empty() {
        return None;
    }
    let (p, _) = ap_xy(b, gd);
    let h = if bh > 0.0 { bh } else { 5.0 };
    let (bx, by) = (gd.bx.filter(|v| *v != 0.0).unwrap_or(5.0), gd.by.filter(|v| *v != 0.0).unwrap_or(5.0));
    let mut d = vec![f64::NAN; b.len()];
    let mut w = vec![0.0; b.len()];
    let mut ada: HashSet<i32> = HashSet::new();
    let mut dmin: HashMap<i32, f64> = HashMap::new();
    for (i, o) in b.iter().enumerate() {
        let top = (o.k + 1) as f64 * h;
        let (zlo, zhi) = (top - h - 0.5, top + 0.5);
        let c = p[i];
        let mut dd = INF;
        for q in jalan {
            if q[2] < zlo || q[2] > zhi {
                continue;
            }
            let v = js_hypot(q[0] - c[0], q[1] - c[1]);
            if v < dd {
                dd = v;
            }
        }
        if !dd.is_finite() {
            continue;
        }
        ada.insert(o.k);
        d[i] = dd;
        w[i] = ((o.i1 - o.i0 + 1) as f64 * bx).max((o.j1 - o.j0 + 1) as f64 * by);
        let m = dmin.entry(o.k).or_insert(INF);
        if !(*m <= dd) {
            *m = dd;
        }
    }
    Some(b.iter().enumerate().map(|(i, o)| !ada.contains(&o.k) || (!d[i].is_nan() && d[i] <= (0.75 * w[i] + 10.0).max(dmin[&o.k] + 0.75 * w[i]))).collect())
}

// ---------- geometri (apXY, apPusat, apRadFn, apDzOre, apDzStr, apCone) ----------

fn ap_xy(b: &[BlokJ], gd: &GridJ) -> (Vec<[f64; 2]>, f64) {
    let p: Vec<[f64; 2]> = b
        .iter()
        .map(|o| {
            let c = js_round((o.j0 + o.j1) as f64 / 2.0) as i64 * gd.nx as i64 + js_round((o.i0 + o.i1) as f64 / 2.0) as i64;
            if c >= 0 && (c as usize) < gd.cx.len() {
                let (x, y) = (gd.cx[c as usize], gd.cy[c as usize]);
                if let (Some(x), Some(y)) = (x, y) {
                    return [x, y];
                }
            }
            [(o.i0 + o.i1) as f64 / 2.0, (o.j0 + o.j1) as f64 / 2.0]
        })
        .collect();
    let mut by_k: IndexMap<i32, Vec<usize>> = IndexMap::new();
    for (i, o) in b.iter().enumerate() {
        by_k.entry(o.k).or_default().push(i);
    }
    let mut nn = Vec::new();
    for (i, o) in b.iter().enumerate().take(400) {
        let a = p[i];
        let mut m = INF;
        for &q in &by_k[&o.k] {
            if q == i {
                continue;
            }
            let d = js_hypot(a[0] - p[q][0], a[1] - p[q][1]);
            if d > 1e-9 && d < m {
                m = d;
            }
        }
        if m.is_finite() {
            nn.push(m);
        }
    }
    nn.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let u = if nn.is_empty() { 1.0 } else { nn[nn.len() >> 1] };
    (p, u)
}

fn ap_pusat(b: &[BlokJ], p: &[[f64; 2]], sq: &serde_json::Map<String, Value>) -> [f64; 2] {
    let (cx, cy) = (sq.get("cx"), sq.get("cy"));
    let kosong = |v: Option<&Value>| matches!(v, None | Some(Value::Null)) || matches!(v, Some(Value::String(s)) if s.is_empty());
    if js_num(cx).is_finite() && js_num(cy).is_finite() && !kosong(cx) && !kosong(cy) {
        return [js_num(cx), js_num(cy)];
    }
    let (mut w, mut x, mut y) = (0.0, 0.0, 0.0);
    for (i, o) in b.iter().enumerate() {
        let t = o.ore;
        if t > 0.0 {
            w += t;
            x += t * p[i][0];
            y += t * p[i][1];
        }
    }
    if !(w > 0.0) {
        for pi in p {
            w += 1.0;
            x += pi[0];
            y += pi[1];
        }
    }
    if w > 0.0 { [x / w, y / w] } else { [0.0, 0.0] }
}

enum RadFn {
    Tetap(f64),
    Persegi { ux: f64, uy: f64, vx: f64, vy: f64, up: f64, um: f64, vp: f64, vm: f64, rm: f64 },
    Pit { r3: Vec<f64>, u: f64 },
}
impl RadFn {
    fn r(&self, th: f64) -> f64 {
        match self {
            RadFn::Tetap(r) => *r,
            RadFn::Persegi { ux, uy, vx, vy, up, um, vp, vm, rm } => {
                let (cx, cy) = (crate::jsmath::cos(th), crate::jsmath::sin(th));
                let (a, b) = (cx * ux + cy * uy, cx * vx + cy * vy);
                let mut t = INF;
                if a > 1e-9 {
                    t = t.min(up / a);
                } else if a < -1e-9 {
                    t = t.min(um / -a);
                }
                if b > 1e-9 {
                    t = t.min(vp / b);
                } else if b < -1e-9 {
                    t = t.min(vm / -b);
                }
                if t.is_finite() { t } else { *rm }
            }
            RadFn::Pit { r3, u } => {
                let nb = r3.len() as i64;
                let tw = 2.0 * std::f64::consts::PI;
                let f = ((th + tw) % tw) / tw * nb as f64 - 0.5;
                let i = f.floor();
                let t = f - i;
                let i = i as i64;
                let a = r3[(i + nb).rem_euclid(nb) as usize];
                let b = r3[(i + 1 + nb).rem_euclid(nb) as usize];
                u.max(a + (b - a) * t)
            }
        }
    }
}

fn ap_rad_fn(p: &[[f64; 2]], c: [f64; 2], pola: &str, gd: &GridJ, u: f64) -> RadFn {
    const NB: usize = 72;
    let tw = 2.0 * std::f64::consts::PI;
    let mut rm = 0.0f64;
    let mut pts = Vec::with_capacity(p.len());
    for pi in p {
        let (dx, dy) = (pi[0] - c[0], pi[1] - c[1]);
        let r = js_hypot(dx, dy);
        pts.push((dx, dy, r));
        if r > rm {
            rm = r;
        }
    }
    let pad = u * 0.5;
    rm = (rm + pad).max(u);
    if pola == "persegi"
        && let (Some(ux), Some(uy), Some(vx), Some(vy)) = (gd.ux, gd.uy, gd.vx, gd.vy)
        && ux.is_finite()
    {
        let (mut up, mut um, mut vp, mut vm) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for &(dx, dy, _) in &pts {
            let a = dx * ux + dy * uy;
            let b = dx * vx + dy * vy;
            if a > up {
                up = a;
            }
            if -a > um {
                um = -a;
            }
            if b > vp {
                vp = b;
            }
            if -b > vm {
                vm = -b;
            }
        }
        return RadFn::Persegi { ux, uy, vx, vy, up: up + pad, um: um + pad, vp: vp + pad, vm: vm + pad, rm };
    }
    if pola == "pit" {
        let mut r = [0.0f64; NB];
        for &(dx, dy, rr) in &pts {
            let mut i = (((crate::jsmath::atan2(dy, dx) + tw) % tw) / tw * NB as f64).floor() as usize;
            if i >= NB {
                i = 0;
            }
            if rr > r[i] {
                r[i] = rr;
            }
        }
        let mut r2 = r;
        for i in 0..NB {
            if r[i] > 0.0 {
                continue;
            }
            let (mut a, mut b): (Option<(usize, f64)>, Option<(usize, f64)>) = (None, None);
            let mut k = 1;
            while k < NB && (a.is_none() || b.is_none()) {
                if a.is_none() && r[(i + NB - k) % NB] > 0.0 {
                    a = Some((k, r[(i + NB - k) % NB]));
                }
                if b.is_none() && r[(i + k) % NB] > 0.0 {
                    b = Some((k, r[(i + k) % NB]));
                }
                k += 1;
            }
            r2[i] = match (a, b) {
                (Some(a), Some(b)) => (a.1 * b.0 as f64 + b.1 * a.0 as f64) / (a.0 + b.0) as f64,
                (Some(a), None) => a.1,
                (None, Some(b)) => b.1,
                _ => rm,
            };
        }
        let r3: Vec<f64> = (0..NB).map(|i| r2[i].max(0.5 * (r2[(i + NB - 1) % NB] + r2[(i + 1) % NB])) + pad).collect();
        return RadFn::Pit { r3, u };
    }
    RadFn::Tetap(rm)
}

fn ap_dz_ore(b: &[BlokJ], gd: &GridJ) -> Vec<f64> {
    let (p, u) = ap_xy(b, gd);
    let ore: Vec<usize> = (0..b.len()).filter(|&i| b[i].ore > 0.0).collect();
    b.iter()
        .enumerate()
        .map(|(i, o)| {
            if o.ore > 0.0 {
                return 0.0;
            }
            let a = p[i];
            let (mut m, mut m2) = (INF, INF);
            for &q in &ore {
                let d = js_hypot(a[0] - p[q][0], a[1] - p[q][1]);
                if b[q].k <= o.k {
                    if d < m {
                        m = d;
                    }
                } else if d < m2 {
                    m2 = d;
                }
            }
            (if m.is_finite() {
                m
            } else if m2.is_finite() {
                m2
            } else {
                0.0
            }) / u
        })
        .collect()
}

fn slope_deg(sq: &serde_json::Map<String, Value>) -> f64 {
    let a = js_num(sq.get("slope"));
    if !(a > 0.0) { 25.0 } else { a.clamp(1.0, 88.0) }
}

fn radial(s: &str) -> bool {
    s == "pusat" || s == "tepi"
}

/// apDzStr (versi a104 untuk pusat/tepi: urutan kerucut).
fn ap_dz_str(b: &[BlokJ], gd: &GridJ, sq: &serde_json::Map<String, Value>, bh: f64) -> Vec<f64> {
    let st = teks(sq.get("str"));
    if !radial(&st) {
        return ap_dz_ore(b, gd);
    }
    let (p, u) = ap_xy(b, gd);
    let c = ap_pusat(b, &p, sq);
    let pola = {
        let t = teks(sq.get("pola"));
        if truthy(sq.get("pola")) { t } else { "radial".to_string() }
    };
    let rad = ap_rad_fn(&p, c, &pola, gd, u);
    let mut rs: Vec<f64> = (0..36).map(|i| rad.r(i as f64 / 36.0 * 2.0 * std::f64::consts::PI)).collect();
    rs.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let rm = rs[rs.len() >> 1];
    let tb = crate::jsmath::tan(slope_deg(sq) * std::f64::consts::PI / 180.0);
    let kx = b.iter().map(|o| o.k).max().unwrap_or(-1_000_000_000);
    b.iter()
        .enumerate()
        .map(|(i, o)| {
            let (dx, dy) = (p[i][0] - c[0], p[i][1] - c[1]);
            let rho = (js_hypot(dx, dy) / rad.r(crate::jsmath::atan2(dy, dx)).max(1e-9)).min(1.2);
            let r = (if st == "tepi" { (1.0 - rho).max(0.0) } else { rho }) * rm;
            AP_KW * (r * tb / bh + (kx - o.k) as f64)
        })
        .collect()
}

/// Kerucut lereng kerja (a104): tetangga per kolom terurut menurut jarak nyata.
pub(crate) struct Kerucut {
    pub(crate) nb: Vec<Vec<(usize, f64)>>,
    pub(crate) r1: f64,
    pub(crate) kmax: i32,
    pub(crate) eps: f64,
}

pub(crate) fn ap_cone(b: &[BlokJ], gd: &GridJ, sq: &serde_json::Map<String, Value>, bh: f64, kol_blok: &[usize], n_kol: usize) -> Kerucut {
    let (p, u) = ap_xy(b, gd);
    let r1 = bh / crate::jsmath::tan(slope_deg(sq) * std::f64::consts::PI / 180.0);
    // posisi kolom = posisi blok pertama (urutan B) di kolom tsb; kolom diindeks menurut kemunculan pertama
    let mut xy: Vec<Option<[f64; 2]>> = vec![None; n_kol];
    let (mut kmin, mut kmax) = (1_000_000_000i32, -1_000_000_000i32);
    for (i, o) in b.iter().enumerate() {
        let c = kol_blok[i];
        if xy[c].is_none() {
            xy[c] = Some(p[i]);
        }
        kmin = kmin.min(o.k);
        kmax = kmax.max(o.k);
    }
    let uu = if u != 0.0 && !u.is_nan() { u } else { 1.0 };
    let rmax = (((kmax - kmin + 1) as f64) * r1).min(60.0 * uu) * (1.0 + 1e-6);
    let nb = (0..n_kol)
        .map(|a| {
            let pa = xy[a].unwrap();
            let mut l: Vec<(usize, f64)> = (0..n_kol)
                .filter_map(|bq| {
                    let q = xy[bq].unwrap();
                    let d = js_hypot(pa[0] - q[0], pa[1] - q[1]);
                    (d <= rmax).then_some((bq, d))
                })
                .collect();
            l.sort_by(|x, y| x.1.partial_cmp(&y.1).unwrap());
            l
        })
        .collect();
    Kerucut { nb, r1, kmax, eps: 1e-6 * uu }
}

// ---------- mesin ----------

#[derive(Clone, Copy)]
struct Sisa {
    r: f64,
    fi: usize,
}

/// kolom sulfur: pilihan pengguna bila ada di block model, selain itu kolom pertama bernama sulfur ("" = tidak ada)
pub fn kolom_sulfur(pilihan: &str, xn: &[String]) -> String {
    if !pilihan.is_empty() && xn.iter().any(|x| x == pilihan) { pilihan.into() } else { xn.iter().find(|n| sulfur_nama(n)).cloned().unwrap_or_default() }
}

/// Jalankan jadwal otomatis (setara `apRun` pada mode otomatis pintar).
pub fn jalankan(inp: &InputJadwal, cfg: &Pengaturan, fleet: &[Fleet], kal: &[PeriodeKal]) -> Result<HasilJadwal, String> {
    jalankan_kunci(inp, cfg, fleet, kal, &[])
}

/// [`jalankan`] dengan blok yang dikunci ke periode (`PL.lock`: kunci blok → indeks periode, urut sisipan). Blok terkunci tidak
/// dipilih mesin; pada akhir periodenya digali utuh oleh fleet pertama dan dihitung sebagai pelanggaran urutan (`viol`).
/// Beda dengan HTML: bench di atas blok terkunci tetap bisa digali sesudahnya, dan blok terkunci tidak pernah digali dua kali
/// (HTML memajukan puncak kolom walau yang digali bukan bench teratas).
pub fn jalankan_kunci(inp: &InputJadwal, cfg: &Pengaturan, fleet: &[Fleet], kal: &[PeriodeKal], kunci: &[(String, usize)]) -> Result<HasilJadwal, String> {
    let (tg, sq) = (&cfg.tg, &cfg.sq);
    let b = &inp.blok;
    let nbk = b.len();
    if nbk == 0 {
        return Err("Belum ada blok tambang.".into());
    }
    let caps: Vec<f64> = fleet.iter().map(|f| f.cap).collect();
    if !caps.iter().any(|&v| v > 0.0) {
        return Err("Kapasitas fleet 0 — atur unit di Pengaturan unit.".into());
    }
    let tgn = |k: &str| js_num(tg.get(k));
    let lock = match teks(tg.get("lock")).as_str() {
        "grade" => "grade",
        "oks" => "oks",
        _ => "sr",
    }
    .to_string();
    // Map JS: kunci yang sama ditimpa tanpa memindah posisi; kunci yang bukan blok diabaikan
    let mut kunci_b: IndexMap<usize, usize> = IndexMap::new();
    for (key, p) in kunci {
        if let Some(i) = b.iter().position(|o| &o.key == key) {
            kunci_b.insert(i, *p);
        }
    }
    // kolom sulfur (apSattr)
    let sa: String = if lock == "oks" {
        let st = teks(tg.get("sattr"));
        kolom_sulfur(&st, &inp.xn)
    } else {
        String::new()
    };
    let (gmin, gmax, scut) = (tgn("gmin"), tgn("gmax"), tgn("scut"));
    if lock == "grade" && !(gmin > 0.0) && !(gmax > 0.0) {
        return Err("Kuncian Grade: isi kadar min dan / atau maks dulu.".into());
    }
    if lock == "oks" && sa.is_empty() {
        return Err(format!(
            "Kuncian oksida / sulfida perlu kolom sulfur di block model (mis. S, SXS, STOT). Kolom angka yang ada: {}.",
            if inp.xn.is_empty() { "tidak ada".to_string() } else { inp.xn.join(", ") }
        ));
    }
    let is_su = |o: &BlokJ| o.s_attr.is_some_and(|v| !v.is_nan() && v >= scut);
    let s_t = num0(tg.get("sulf")).clamp(0.0, 100.0) / 100.0;
    let s_tol = num0(tg.get("sulftol")).max(0.0) / 100.0;
    if lock == "oks" {
        let (mut n_s, mut n_o) = (0, 0);
        for o in b {
            if !(o.ore > 0.0) {
                continue;
            }
            if is_su(o) { n_s += 1 } else { n_o += 1 }
        }
        if n_s == 0 || n_o == 0 {
            return Err(format!(
                "Kuncian oksida / sulfida: semua blok ore tergolong {} pada batas {} ≥ {} — ubah batas atau kolomnya.",
                if n_s > 0 { "sulfida" } else { "oksida" },
                sa,
                scut
            ));
        }
    }
    let gd = &inp.grid;
    // pola loading dari arah
    let mut d_of: Vec<Option<f64>> = vec![None; nbk];
    let mut dir_on = false;
    let dirv = sq.get("dir");
    let dir_isi = !matches!(dirv, None | Some(Value::Null)) && !matches!(dirv, Some(Value::String(s)) if s.is_empty());
    if dir_isi && js_num(dirv).is_finite() {
        let a = js_num(dirv) * std::f64::consts::PI / 180.0;
        let (sx, cy) = (crate::jsmath::sin(a), crate::jsmath::cos(a));
        let (mut hi, mut lo) = (-1e18f64, 1e18f64);
        let mut pr: Vec<(usize, f64)> = Vec::new();
        let mut cols = HashSet::new();
        for (i, o) in b.iter().enumerate() {
            let c = (js_round((o.j0 + o.j1) as f64 / 2.0) as i64 * gd.nx as i64 + js_round((o.i0 + o.i1) as f64 / 2.0) as i64) as usize;
            let v = gd.cx[c].unwrap_or(f64::NAN) * sx + gd.cy[c].unwrap_or(f64::NAN) * cy;
            if v.is_nan() {
                continue;
            }
            pr.push((i, v));
            cols.insert((o.s, o.b));
            if v > hi {
                hi = v;
            }
            if v < lo {
                lo = v;
            }
        }
        let u = (hi - lo) / (cols.len() as f64).sqrt().max(1.0);
        if u > 0.0 {
            for (i, v) in pr {
                d_of[i] = Some((hi - v) / u);
            }
            dir_on = true;
        }
    }
    // kolom (s|b) → blok urut bench atas → bawah
    let mut kol_id: IndexMap<(i32, i32), usize> = IndexMap::new();
    let mut kol: Vec<Vec<usize>> = Vec::new();
    let mut kol_blok = vec![0usize; nbk];
    for (i, o) in b.iter().enumerate() {
        let n = kol_id.len();
        let c = *kol_id.entry((o.s, o.b)).or_insert(n);
        if c == kol.len() {
            kol.push(Vec::new());
        }
        kol[c].push(i);
        kol_blok[i] = c;
    }
    for a in kol.iter_mut() {
        a.sort_by(|&p, &q| b[q].k.cmp(&b[p].k));
    }
    let n_kol = kol.len();
    let mut top = vec![0usize; n_kol];
    let by_key: HashMap<(i32, i32, i32), usize> = b.iter().enumerate().map(|(i, o)| ((o.k, o.s, o.b), i)).collect();
    let maxd = int32(sq.get("maxd")).max(1) as f64;
    let sep = int32(sq.get("sep")).max(0) as i32;
    let prec = truthy(sq.get("prec"));
    let acc = truthy(sq.get("acc"));
    let cn = prec.then(|| ap_cone(b, gd, sq, inp.bh, &kol_blok, n_kol));
    let mut st_a = vec![false; nbk];
    let mut st_b: HashSet<i32> = HashSet::new();
    let mut n_relax = 0usize;
    let ra = if truthy(sq.get("ramp")) { ap_ramp_akses(b, gd, inp.bh, &inp.jalan) } else { None };
    let ramp_on = truthy(sq.get("ramp"));
    let lead = int32(sq.get("lead2")).max(0) as usize;
    let mut n_bk: HashMap<i32, usize> = HashMap::new();
    let mut left_bk: HashMap<i32, usize> = HashMap::new();
    for o in b {
        *left_bk.entry(o.k).or_insert(0) += 1;
    }
    let mut buka: Vec<Buka> = Vec::new();
    let st = teks(sq.get("str"));
    let ore_s = st == "ore" || radial(&st);
    let rad = radial(&st);
    let dz: Vec<f64> = if ore_s { ap_dz_str(b, gd, sq, inp.bh) } else { Vec::new() };

    let top_k = |top: &[usize], s: i32, bb: i32| -> Option<f64> {
        let &c = kol_id.get(&(s, bb))?;
        let a = &kol[c];
        let i = top[c];
        Some(if i < a.len() { b[a[i]].k as f64 } else { -1e9 })
    };
    let avail = |o: usize, top: &[usize], st_a: &[bool], st_b: &HashSet<i32>, n_bk: &HashMap<i32, usize>, relax: bool| -> bool {
        let q = &b[o];
        let c = kol_blok[o];
        if kol[c].get(top[c]) != Some(&o) {
            return false;
        }
        for (ds, db) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let Some(t) = top_k(top, q.s + ds, q.b + db) else { continue };
            if t - (q.k - 1) as f64 > maxd {
                return false;
            }
        }
        if let Some(cn) = &cn {
            let d_max = (cn.kmax - q.k) as f64 * cn.r1 + cn.eps;
            for &(ck, d) in &cn.nb[c] {
                if d > d_max {
                    break;
                }
                let a = &kol[ck];
                let t = if top[ck] < a.len() { b[a[top[ck]]].k as f64 } else { -1e9 };
                if t <= q.k as f64 {
                    continue;
                }
                if d <= (t - q.k as f64) * cn.r1 + cn.eps {
                    return false;
                }
            }
        }
        if acc && !relax && st_b.contains(&q.k) && !st_a[o] {
            let mut ok = false;
            for (ds, db) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(&qi) = by_key.get(&(q.k, q.s + ds, q.b + db))
                    && st_a[qi]
                {
                    ok = true;
                    break;
                }
            }
            if !ok {
                return false;
            }
        }
        if !relax && !st_b.contains(&q.k) {
            if let Some(ra) = &ra
                && !ra[o]
            {
                return false;
            }
            if lead > 0
                && let Some(&la) = left_bk.get(&(q.k + 1))
                && n_bk.get(&(q.k + 1)).copied().unwrap_or(0) < lead.min(la)
            {
                return false;
            }
        }
        true
    };
    let type_below = |o: usize, d: usize, su: bool| -> f64 {
        let a = &kol[kol_blok[o]];
        let i = a.iter().position(|&x| x == o).unwrap();
        let mut t = 0.0;
        let mut j = i + 1;
        while j < a.len() && j <= i + d {
            let q = &b[a[j]];
            if q.ore > 0.0 && is_su(q) == su {
                t += q.ore;
            }
            j += 1;
        }
        t
    };
    let rich_below = |o: usize, d: usize, gm: f64| -> f64 {
        let a = &kol[kol_blok[o]];
        let i = a.iter().position(|&x| x == o).unwrap();
        let mut t = 0.0;
        let mut j = i + 1;
        while j < a.len() && j <= i + d {
            let q = &b[a[j]];
            if q.ore > 0.0 && q.g.unwrap_or(0.0) >= gm {
                t += q.ore;
            }
            j += 1;
        }
        t
    };
    let ore_below = |o: usize, d: usize| -> f64 {
        let a = &kol[kol_blok[o]];
        let i = a.iter().position(|&x| x == o).unwrap();
        let mut t = 0.0;
        let mut j = i + 1;
        while j < a.len() && j <= i + d {
            t += b[a[j]].ore;
            j += 1;
        }
        t
    };

    let sum_cap: f64 = caps.iter().fold(0.0, |a, &v| a + v);
    let mut pp: Vec<PeriodeHasil> = kal
        .iter()
        .enumerate()
        .map(|(p, q)| PeriodeHasil {
            p,
            lab: q.lab.clone(),
            cap: sum_cap * q.shifts,
            fc: caps.iter().map(|v| v * q.shifts).collect(),
            fu: vec![0.0; caps.len()],
            pos: vec![Vec::new(); caps.len()],
            frac: Vec::new(),
            ..Default::default()
        })
        .collect();
    let (mut tot_v, mut tot_o, mut tot_w) = (0.0, 0.0, 0.0);
    for o in b {
        tot_v += o.vol;
        tot_o += o.ore;
        tot_w += o.wv_();
    }
    let per_cap = if pp.is_empty() {
        1.0
    } else if pp[0].cap != 0.0 && !pp[0].cap.is_nan() {
        pp[0].cap
    } else {
        1.0
    };
    let est_n = (tot_v / per_cap.max(1.0)).ceil().max(1.0);
    let pct = num0(tg.get("srpct")).clamp(0.0, 100.0);
    let srmax = tgn("srmax");
    let lock_on = if lock == "sr" { srmax > 0.0 } else { true };
    let allow = if lock_on { (est_n * (100.0 - pct) / 100.0 + 1e-9).floor() } else { 1e9 };
    let role = |i: usize| fleet[i].role.clone().filter(|r| !r.is_empty()).unwrap_or_else(|| "any".into());
    let roles: Vec<String> = (0..caps.len()).map(role).collect();
    let mut last: Vec<Option<usize>> = vec![None; caps.len()];
    let mut done: Vec<Option<usize>> = vec![None; nbk];
    let mut n_done = 0usize;
    let mut rem: IndexMap<usize, Sisa> = IndexMap::new();

    let fleet_for = |o: usize, p0: &PeriodeHasil, is_ore: bool, last: &[Option<usize>]| -> Option<usize> {
        let mut bi = None;
        let mut bs = -1e18;
        let q = &b[o];
        for i in 0..caps.len() {
            let room = p0.fc[i] - p0.fu[i];
            if room <= 1e-3 {
                continue;
            }
            let r = &roles[i];
            if r == "ore" && !is_ore {
                continue;
            }
            if r == "waste" && is_ore {
                continue;
            }
            let mut near = false;
            if sep > 0 {
                'g: for g in 0..caps.len() {
                    if g == i {
                        continue;
                    }
                    for &x in &p0.pos[g] {
                        if (b[x].s - q.s).abs() < sep && (b[x].b - q.b).abs() < sep {
                            near = true;
                            break 'g;
                        }
                    }
                }
            }
            if near {
                continue;
            }
            let d = match last[i] {
                Some(l) => ((b[l].s - q.s).abs() + (b[l].b - q.b).abs() + (b[l].k - q.k).abs()) as f64,
                None => 0.0,
            };
            let sc = room / p0.fc[i].max(1.0) - 0.03 * d + if r != "any" { 0.5 } else { 0.0 };
            if sc > bs {
                bs = sc;
                bi = Some(i);
            }
        }
        bi
    };
    let tgmin = gmin;
    let is_ore_b = |o: &BlokJ| o.ore > 0.0 && (!(tgmin > 0.0) || !(o.g_() < tgmin * 0.5));
    let g_hi = if lock == "grade" && gmax > 0.0 { gmax } else { INF };
    let f_max_g = |q: &BlokJ, p0: &PeriodeHasil| -> f64 {
        if !g_hi.is_finite() || !(q.ore > 0.0) {
            return 1.0;
        }
        let ex = q.met - g_hi * q.ore;
        if ex <= 0.0 {
            return 1.0;
        }
        ((g_hi * p0.ore - p0.met) / ex).max(0.0)
    };
    let oremax = tgn("oremax");
    let tg_ore = tgn("ore");
    let bcm = tgn("bcm");
    let lvl = truthy(tg.get("lvl"));
    let expo_q = js_num(sq.get("expo"));
    let ds_pos = js_num(sq.get("ds")) > 0.0;
    let db_pos = js_num(sq.get("db")) > 0.0;

    let mut miss = 0usize;
    let mut stop: Option<Berhenti> = None;
    let mut idle = 0;
    let mut ore_ada = false;

    // take(o, P0, f, fi)
    macro_rules! ambil {
        ($pi:expr, $o:expr, $ob:expr, $r:expr, $f:expr, $fi:expr) => {{
            let (o, ob, r, f, fi) = ($o, $ob, $r, $f, $fi);
            if !st_b.contains(&ob.k) {
                buka.push(Buka {
                    k: ob.k,
                    ramp: ra.as_ref().map(|v| v[o]),
                    atas: n_bk.get(&(ob.k + 1)).copied().unwrap_or(0),
                    ada_atas: left_bk.get(&(ob.k + 1)).copied().unwrap_or(0),
                    relax: false,
                });
            }
            if !st_a[o] {
                *n_bk.entry(ob.k).or_insert(0) += 1;
            }
            st_a[o] = true;
            st_b.insert(ob.k);
            let r = r - f;
            rem.insert(o, Sisa { r, fi });
            let p0 = &mut pp[$pi];
            if p0.ada.insert(o) {
                p0.blok.push(o);
            }
            p0.vol += ob.vol * f;
            p0.ore += ob.ore * f;
            p0.met += ob.met * f;
            if is_ore_b(ob) {
                p0.ore_l += ob.ore * f;
            }
            if !sa.is_empty() && is_su(ob) {
                p0.su += ob.ore * f;
            }
            p0.wv += ob.wv_() * f;
            p0.wt += ob.waste * f;
            p0.fu[fi] += ob.vol * f;
            p0.pos[fi].push(o);
            p0.frac.push((o, f));
            p0.frac_fleet.push(fi);
            last[fi] = Some(o);
            if r <= 1e-6 {
                done[o] = Some(p0.p);
                n_done += 1;
                rem.shift_remove(&o);
                let a = &kol[kol_blok[o]];
                let t = &mut top[kol_blok[o]];
                while a.get(*t).is_some_and(|&x| done[x].is_some()) {
                    *t += 1;
                }
            }
        }};
    }
    for pi in 0..pp.len() {
        if n_done >= nbk && rem.is_empty() {
            break;
        }
        let lim = if bcm > 0.0 { pp[pi].cap.min(bcm) } else { pp[pi].cap };
        let mut forced = false;
        let ore_need = if tg_ore > 0.0 { tg_ore } else { tot_o / est_n };
        let (mut r_o, mut r_w, mut r_m) = (0.0, 0.0, 0.0);
        for (i, o) in b.iter().enumerate() {
            if done[i].is_some() {
                continue;
            }
            let f = rem.get(&i).map_or(1.0, |v| v.r);
            r_o += o.ore * f;
            r_w += o.wv_() * f;
            r_m += o.met * f;
        }
        let sr_rem = if r_o > 0.0 { r_w / r_o } else { INF };
        let sr_t = if ore_s {
            if srmax > 0.0 { srmax } else { INF }
        } else if srmax > 0.0 {
            if lvl { srmax.min(sr_rem) } else { srmax }
        } else if lvl && sr_rem.is_finite() {
            sr_rem
        } else {
            INF
        };
        pp[pi].tail = ore_s && !(r_o > 1e-6);
        // 0.1.38: sasaran kadar kuncian Grade = rata-rata sisa cadangan, dijepit [min + 15 %, maks − 5 %] rentang
        // (dulu tengah rentang → ore kaya menumpuk di periode akhir)
        let g_tg = {
            let g_lo = if gmin > 0.0 { gmin } else { 0.0 };
            let g_hi2 = if gmax > 0.0 { gmax } else { INF };
            let g_pad = if g_hi2.is_finite() { 0.15 * (g_hi2 - g_lo) } else { 0.0 };
            (g_hi2 - g_pad / 3.0).min((g_lo + g_pad).max(if r_o > 0.0 { r_m / r_o } else { (g_lo + g_hi2) / 2.0 }))
        };
        let mut guard = 0;
        while guard < 20000 && lim - pp[pi].vol > 1e-3 {
            guard += 1;
            let p0 = &pp[pi];
            let mut o: Option<usize> = None;
            let mut fi = 0usize;
            let mut fb_g: Option<usize> = None;
            let mut force_g = false;
            let ore_full0 = oremax > 0.0 && p0.ore >= oremax * 0.999;
            if !ore_s {
                for (&key, v) in &rem {
                    if p0.fc[v.fi] - p0.fu[v.fi] > 1e-3 {
                        let q = &b[key];
                        if ore_full0 && q.ore > 0.0 {
                            continue;
                        }
                        if f_max_g(q, p0) < 0.02 {
                            if fb_g.is_none() {
                                fb_g = Some(key);
                            }
                            continue;
                        }
                        o = Some(key);
                        fi = v.fi;
                        break;
                    }
                }
            }
            if o.is_none() {
                let fill_e = |relax: bool| -> Vec<usize> {
                    let mut e = Vec::new();
                    for c in 0..n_kol {
                        let a = &kol[c];
                        let i = top[c];
                        if i >= a.len() {
                            continue;
                        }
                        let q = a[i];
                        if (ore_s || !rem.contains_key(&q)) && !kunci_b.contains_key(&q) && avail(q, &top, &st_a, &st_b, &n_bk, relax) {
                            e.push(q);
                        }
                    }
                    e
                };
                let mut e = fill_e(false);
                if e.is_empty() && (acc || ramp_on || lead > 0) {
                    e = fill_e(true);
                    if !e.is_empty() {
                        n_relax += 1;
                    }
                }
                if e.is_empty()
                    && let Some(f) = fb_g
                {
                    e.push(f);
                    force_g = true;
                }
                if e.is_empty() {
                    break;
                }
                let eo: Vec<usize> = e.iter().copied().filter(|&q| is_ore_b(&b[q])).collect();
                let ew: Vec<usize> = e.iter().copied().filter(|&q| !is_ore_b(&b[q])).collect();
                let sr = if p0.ore > 0.0 { p0.wv / p0.ore } else { INF };
                let g = if p0.ore > 0.0 { Some(p0.met / p0.ore) } else { None };
                let mut expo = 0.0;
                for &q in &eo {
                    expo += b[q].ore;
                }
                let need_strip = expo_q > 0.0 && expo < expo_q * ore_need && !ew.is_empty();
                let ore_full = oremax > 0.0 && p0.ore >= oremax * 0.999;
                let want_su = lock == "oks" && (if p0.ore > 0.0 { p0.su / p0.ore < s_t } else { s_t >= 0.5 });
                let lack_x = lock == "oks" && !eo.is_empty() && !eo.iter().any(|&q| is_su(&b[q]) == want_su);
                let lack_now = lack_x || eo.is_empty();
                let mut want_ore = if ore_full || eo.is_empty() {
                    false
                } else if ew.is_empty() {
                    true
                } else if need_strip && sr <= sr_t {
                    false
                } else if sr > (if ore_s { sr_t * 0.97 } else { sr_t }) {
                    true
                } else {
                    !sr_t.is_finite()
                };
                if lack_x && !ew.is_empty() && !ore_full && p0.ore >= 0.5 * ore_need && (p0.su / p0.ore - s_t).abs() > s_tol {
                    want_ore = false;
                }
                // 0.1.42 kuncian Grade: semua ore terbuka di bawah kadar min → kupas waste menuju ore berkadar cukup
                let lack_g = lock == "grade"
                    && gmin > 0.0
                    && !eo.is_empty()
                    && !eo.iter().any(|&q| b[q].g.unwrap_or(0.0) >= gmin)
                    && (p0.ore <= 0.0 || p0.met / p0.ore < gmin);
                if lack_g && !ew.is_empty() && !ore_full {
                    want_ore = false;
                }
                let eog: Vec<usize> = if g_hi.is_finite() { eo.iter().copied().filter(|&q| f_max_g(&b[q], p0) >= 0.02).collect() } else { eo.clone() };
                if g_hi.is_finite() && want_ore && eog.is_empty() && !ew.is_empty() {
                    want_ore = false;
                }
                ore_ada = !eo.is_empty() && !ore_full;
                // C dan identitasnya (JS membandingkan C===EO; EOg===EO bila tanpa kuncian kadar)
                let (mut c, mut c_is_eo) = if want_ore { (eog.clone(), !g_hi.is_finite()) } else { (ew.clone(), false) };
                if c.is_empty() {
                    if want_ore {
                        c = ew.clone();
                        c_is_eo = false;
                    } else if ore_full {
                        c = Vec::new();
                        c_is_eo = false;
                    } else {
                        c = eo.clone();
                        c_is_eo = true;
                    }
                }
                if g_hi.is_finite() && c.is_empty() && !ore_full && !eo.is_empty() {
                    c = eo.clone();
                    c_is_eo = true;
                    force_g = true;
                }
                if c.is_empty() {
                    if lock == "oks" {
                        pp[pi].lack = lack_now;
                    }
                    break;
                }
                if want_ore && eo.is_empty() {
                    forced = true;
                }
                let mut best: Option<usize> = None;
                let mut bs = -1e18;
                let mut bf = 0usize;
                for &q in &c {
                    let qb = &b[q];
                    let Some(f2) = fleet_for(q, p0, is_ore_b(qb), &last) else { continue };
                    let mut sc = 0.0;
                    if is_ore_b(qb) {
                        let bsr = qb.wv_() / qb.ore.max(1.0);
                        sc -= bsr.min(30.0) * (if sr > sr_t { 1.2 } else { 0.4 });
                        let qg = qb.g_();
                        if g.is_some_and(|g| gmin > 0.0 && g < gmin) {
                            sc += (qg - gmin) * 4.0;
                        } else if g.is_some_and(|g| gmax > 0.0 && g > gmax) {
                            sc -= (qg - gmax) * 4.0;
                        } else if gmin > 0.0 && qg < gmin {
                            sc -= (gmin - qg) * 3.0;
                        } else if gmax > 0.0 && qg > gmax {
                            sc -= (qg - gmax) * 2.0;
                        }
                        if lock == "grade" {
                            let lo = if gmin > 0.0 { gmin } else { 0.0 };
                            let hi = if gmax > 0.0 { gmax } else { INF };
                            let g2 = (p0.met + qb.met) / (p0.ore + qb.ore).max(1e-9);
                            sc += if g2 < lo {
                                -(lo - g2) * 14.0
                            } else if g2 > hi {
                                -(g2 - hi) * 14.0
                            } else {
                                3.0 - if hi.is_finite() { (g2 - g_tg).abs() / (hi - lo).max(0.05) * 5.0 } else { 0.0 }
                            };
                        }
                        if lock == "oks" {
                            let sh2 = (p0.su + if is_su(qb) { qb.ore } else { 0.0 }) / (p0.ore + qb.ore).max(1e-9);
                            let sh1 = if p0.ore > 0.0 {
                                p0.su / p0.ore
                            } else if is_su(qb) {
                                0.0
                            } else {
                                1.0
                            };
                            sc += ((sh1 - s_t).abs() - (sh2 - s_t).abs()) * 30.0 + if (sh2 - s_t).abs() <= s_tol { 2.0 } else { 0.0 };
                        }
                    } else {
                        sc += (ore_below(q, 3) / ore_need.max(1.0) * 6.0).min(6.0) * (if need_strip { 2.0 } else { 1.0 }) * (if rad { 0.5 } else { 1.0 });
                    }
                    if lack_g {
                        sc += (rich_below(q, 4, gmin) / ore_need.max(1.0) * 6.0).min(6.0) * 1.5;
                    }
                    if lack_x || (lock == "oks" && eo.is_empty()) {
                        sc += (type_below(q, 4, want_su) / ore_need.max(1.0) * 6.0).min(6.0) * 1.5;
                    }
                    sc += if ore_s {
                        let v = dz[q];
                        -1.0 * (if v.is_nan() || v == 0.0 { 0.0 } else { v }) + if rem.contains_key(&q) { 2.5 } else { 0.0 }
                    } else {
                        qb.k as f64 * 0.15
                    };
                    if let Some(l) = last[f2] {
                        let lb = &b[l];
                        sc -= 0.25 * ((lb.s - qb.s).abs() + (lb.b - qb.b).abs()) as f64 + 0.4 * (lb.k - qb.k).abs() as f64;
                    }
                    sc -= 1e-4 * ((if ds_pos { qb.s } else { -qb.s }) + (if db_pos { qb.b } else { -qb.b })) as f64;
                    if dir_on && !rad {
                        let v = d_of[q].unwrap_or(0.0);
                        sc -= 0.45 * (if v.is_nan() { 0.0 } else { v });
                    }
                    if sc > bs {
                        bs = sc;
                        best = Some(q);
                        bf = f2;
                    }
                }
                if best.is_none() {
                    let c2 = if c_is_eo { &ew } else { &eo };
                    for &q in c2 {
                        if let Some(f2) = fleet_for(q, p0, is_ore_b(&b[q]), &last) {
                            best = Some(q);
                            bf = f2;
                            break;
                        }
                    }
                }
                if lock == "oks" {
                    pp[pi].lack = lack_now;
                }
                let Some(bq) = best else { break };
                o = Some(bq);
                fi = bf;
            }
            let o = o.unwrap();
            let p0 = &pp[pi];
            let ob = &b[o];
            let r0 = rem.get(&o).map_or(1.0, |v| v.r);
            let mut room = (lim - p0.vol).min(p0.fc[fi] - p0.fu[fi]);
            if oremax > 0.0 && ob.ore > 0.0 {
                let or = oremax - p0.ore;
                if or <= 1e-6 {
                    break;
                }
                room = room.min(or / ob.ore.max(1e-9) * ob.vol);
            }
            if g_hi.is_finite() && !force_g && ob.ore > 0.0 {
                let fm = f_max_g(ob, p0);
                if fm < 1.0 {
                    room = room.min(fm.max(0.02) * ob.vol);
                }
            }
            if ore_s {
                room = room.min((0.25 * ob.vol).max(1.0));
                let o_full = oremax > 0.0 && p0.ore >= oremax * 0.999;
                if (ore_ada || o_full) && sr_t.is_finite() && !is_ore_b(ob) {
                    let wpv = ob.wv_() / ob.vol.max(1e-9);
                    let rw = (sr_t * p0.ore - p0.wv) / wpv.max(1e-9);
                    if o_full && rw <= 0.01 * ob.vol {
                        break;
                    }
                    room = room.min((0.02 * ob.vol).max(rw));
                }
            }
            let f = r0.min(room / ob.vol.max(1e-9));
            // take(o, P0, f, fi)
            let r = rem.get(&o).map_or(1.0, |v| v.r);
            let f = f.min(r);
            if !(f > 1e-6) {
                break;
            }
            ambil!(pi, o, ob, r, f, fi);
        }
        // blok terkunci ke periode ini
        for (&o, &p) in &kunci_b {
            if p == pp[pi].p && done[o].is_none() {
                let ob = &b[o];
                let r = rem.get(&o).map_or(1.0, |v| v.r);
                pp[pi].viol += 1;
                ambil!(pi, o, ob, r, r, 0);
            }
        }
        let p0 = &mut pp[pi];
        if p0.blok.is_empty() {
            idle += 1;
            if idle > 3 {
                break;
            }
            continue;
        }
        idle = 0;
        let sr = if p0.ore > 0.0 {
            p0.wv / p0.ore
        } else if p0.wv > 0.0 {
            INF
        } else {
            0.0
        };
        p0.sr = sr;
        p0.miss_s = srmax > 0.0 && sr > srmax * 1.02;
        p0.forced = forced;
        p0.g = (p0.ore > 0.0).then(|| p0.met / p0.ore);
        p0.sh = (!sa.is_empty() && p0.ore > 0.0).then(|| p0.su / p0.ore);
        p0.miss_g = p0.g.is_some_and(|g| (gmin > 0.0 && g < gmin * 0.98) || (gmax > 0.0 && g > gmax * 1.02));
        p0.miss_x = p0.sh.is_some_and(|s| (s - s_t).abs() > s_tol + 0.005) && !p0.lack;
        p0.exc_x = p0.sh.is_some_and(|s| (s - s_t).abs() > s_tol + 0.005) && p0.lack;
        p0.miss = match lock.as_str() {
            "grade" => p0.miss_g,
            "oks" => p0.miss_x,
            _ => p0.miss_s,
        };
        if p0.tail {
            p0.miss = false;
        }
        // 0.1.38: periode kupas (hanya serpihan kadar rendah terbawa) tidak dihitung meleset kuncian Grade
        if lock == "grade" && !(p0.ore_l > 0.0) {
            p0.miss = false;
        }
        if lock_on && p0.miss {
            miss += 1;
            if miss as f64 > allow {
                let (mut lo, mut lw, mut ln) = (0.0, 0.0, 0usize);
                for (i, o) in b.iter().enumerate() {
                    if done[i].is_some() {
                        continue;
                    }
                    let f = rem.get(&i).map_or(1.0, |v| v.r);
                    lo += o.ore * f;
                    lw += o.wv_() * f;
                    ln += 1;
                }
                stop = Some(Berhenti {
                    lock: lock.clone(),
                    p: p0.p,
                    lab: p0.lab.clone(),
                    sr,
                    miss,
                    allow,
                    left: ln,
                    lo,
                    lw,
                    sr_left: if lo > 0.0 { lw / lo } else { INF },
                    sr_all: if tot_o > 0.0 { tot_w / tot_o } else { INF },
                });
                break;
            }
        }
    }
    while pp.last().is_some_and(|q| q.blok.is_empty()) {
        pp.pop();
    }
    if let Some(s) = &stop
        && let Some(i) = pp.iter().position(|q| q.p == s.p)
    {
        pp.truncate(i + 1);
    }
    let sisa: Vec<usize> = (0..nbk).filter(|&i| done[i].is_none()).collect();
    let n_miss = pp.iter().filter(|q| q.miss).count();
    let ok_pct = if pp.is_empty() { 100 } else { js_round(100.0 * (pp.len() - n_miss) as f64 / pp.len() as f64) as i64 };
    Ok(HasilJadwal { periode: pp, selesai: done, sisa, stop, ok_pct, n_relax, buka, lock, lock_on })
}

fn sulfur_nama(n: &str) -> bool {
    // /^(s|sxs|scis|stot|ss|s_?tot(al)?|s_?(cis|xs)|sul(f|ph)(ur|ide?|ida)?(_?pct)?)$/i
    let n = n.to_ascii_lowercase();
    let n = n.as_str();
    if matches!(n, "s" | "sxs" | "scis" | "stot" | "ss" | "s_tot" | "stotal" | "s_total" | "s_cis" | "s_xs") {
        return true;
    }
    let Some(r) = n.strip_prefix("sul") else { return false };
    let r = r.strip_prefix('f').or_else(|| r.strip_prefix("ph"));
    let Some(r) = r else { return false };
    let r = r.strip_suffix("_pct").or_else(|| r.strip_suffix("pct")).unwrap_or(r);
    matches!(r, "" | "ur" | "id" | "ide" | "ida")
}
