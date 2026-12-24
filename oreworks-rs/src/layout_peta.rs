//! Layout peta (port `flRender`, `flxGrid`, `flxInsets`, `flxLok`, `flxPanel` Ore Works HTML 0.8 – 0.36.4):
//! lembar peta A4 / A3 lanskap / potret dengan lapisan peta, grid koordinat, inset detail & lokasi,
//! panel keterangan (judul, legenda berkelompok, utara + skala, tanda tangan) → RGBA untuk pratinjau, PNG, PDF.
//!
//! Modul ini murni (tanpa egui): pemanggil menyiapkan [`Data`] dari project (warna kadar, warna kampanye,
//! label legenda kelas sudah diselesaikan), lalu [`render`] menggambar ke [`Kanvas`].

use crate::kanvas::{hex, lebar_teks, rgba, Gaya, Kanvas, Pena2, RataH, RataV, Rgba};
use serde_json::{json, Value as J};
use std::collections::BTreeMap;
use vello_cpu::kurbo::Affine;

/// `FLPAP`: lebar, tinggi px; lebar, tinggi mm.
pub fn kertas(k: &str) -> (u32, u32, f64, f64) {
    match k {
        "A4P" => (1240, 1754, 210.0, 297.0),
        "A3L" => (2480, 1754, 420.0, 297.0),
        "A3P" => (1754, 2480, 297.0, 420.0),
        _ => (1754, 1240, 297.0, 210.0),
    }
}

// ---------------------------------------------------------------- opsi (flxSave / flxLoad)

/// isian teks (`FLX_V`) dan bawaannya
pub const OPSI_V: [(&str, &str); 22] = [
    ("flpap", "A4L"), ("flt", ""), ("flsub", ""), ("fla", ""), ("flsk", ""), ("flki", "5"), ("flxlokp", "dock"), ("flxlokx", "all"), ("flxdf", "2"), ("flxgs", ""), ("flxgt", "line"),
    ("flxco", ""), ("flxpr", ""), ("flxck", ""), ("flxap", ""), ("flxno", ""), ("flxrv", ""), ("flxcs", ""), ("flxsr", ""), ("flxdt", ""), ("flxbw", "kadar"), ("flxbt", "2"),
];
/// centang (`FLX_C`)
pub const OPSI_C: [(&str, bool); 9] = [("flfl", true), ("flsid", true), ("flpid", false), ("flau", true), ("flxlok", true), ("flxltp", true), ("flxdid", true), ("flxnor", true), ("flxbar", true)];
/// lapisan (`#fmlay2 [data-k]`): kunci, label, bawaan
pub const LAPIS: [(&str, &str, bool); 21] = [
    ("orto", "Ortofoto", true), ("kont", "Kontur", true), ("tstr", "String topografi", true), ("klab", "Label kontur", true), ("pit", "Desain pit", true), ("bor", "Bor", false),
    ("pol", "Poligon", true), ("kon", "Kontak", true), ("sl", "Jejak struktur", true), ("vein", "Vein", true), ("ch", "Channel", true), ("grab", "Grab", true), ("obs", "Observasi", true),
    ("pf", "Titik pick-up", true), ("stp", "Titik struktur", true), ("sec", "Garis penampang", false), ("str2", "Bidang struktur", true), ("wft", "Wireframe (garis tengah)", true),
    ("wfp", "Wireframe (proyeksi)", true), ("grid", "Grid", true), ("gis", "Arsip GIS (MapInfo)", true),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Opsi {
    pub v: BTreeMap<String, String>,
    pub c: BTreeMap<String, bool>,
    pub k: BTreeMap<String, bool>,
    /// posisi elemen yang diseret: id → [fx, fy] (pecahan bingkai peta)
    pub pos: BTreeMap<String, [f64; 2]>,
    /// kotak detail [E0, E1, N0, N1] (maks. 3)
    pub det: Vec<[f64; 4]>,
    /// logo (data URL PNG)
    pub logo: Option<String>,
}

impl Default for Opsi {
    fn default() -> Self {
        Opsi {
            v: OPSI_V.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
            c: OPSI_C.iter().map(|(a, b)| (a.to_string(), *b)).collect(),
            k: LAPIS.iter().map(|(a, _, b)| (a.to_string(), *b)).collect(),
            pos: BTreeMap::new(),
            det: vec![],
            logo: None,
        }
    }
}

impl Opsi {
    pub fn s(&self, k: &str) -> &str {
        self.v.get(k).map(|s| s.as_str()).unwrap_or("")
    }
    pub fn t(&self, k: &str) -> String {
        self.s(k).trim().to_string()
    }
    pub fn n(&self, k: &str) -> f64 {
        self.s(k).trim().replace(',', ".").parse::<f64>().unwrap_or(f64::NAN)
    }
    pub fn c(&self, k: &str) -> bool {
        self.c.get(k).copied().unwrap_or(false)
    }
    /// `flOn`: lapisan tanpa centang dianggap aktif
    pub fn on(&self, k: &str) -> bool {
        self.k.get(k).copied().unwrap_or(true)
    }
    pub fn kertas(&self) -> &str {
        match self.s("flpap") {
            "A4P" | "A3L" | "A3P" => self.s("flpap"),
            _ => "A4L",
        }
    }
    /// interval kontur (`+flki||5`)
    pub fn ki(&self) -> f64 {
        let x = self.n("flki");
        if x.is_finite() && x > 0.0 { x } else { 5.0 }
    }

    /// `flxSave`
    pub fn json(&self) -> J {
        json!({
            "v": self.v, "c": self.c, "k": self.k,
            "pos": self.pos.iter().map(|(k, p)| (k.clone(), json!(p))).collect::<serde_json::Map<_, _>>(),
            "det": self.det, "logo": self.logo,
        })
    }
    /// `flxLoad` (pilihan yang tidak dikenal diabaikan, kotak detail tak sah dibuang)
    pub fn dari(o: &J) -> Opsi {
        let mut s = Opsi::default();
        if let Some(m) = o.get("v").and_then(J::as_object) {
            for (k, v) in m {
                let t = match v {
                    J::String(t) => t.clone(),
                    J::Number(n) => n.to_string(),
                    _ => continue,
                };
                if k == "flpap" && !["A4L", "A4P", "A3L", "A3P"].contains(&t.as_str()) {
                    continue;
                }
                s.v.insert(k.clone(), t);
            }
        }
        for (src, dst) in [("c", &mut s.c), ("k", &mut s.k)] {
            if let Some(m) = o.get(src).and_then(J::as_object) {
                for (k, v) in m {
                    dst.insert(k.clone(), v.as_bool().unwrap_or(false));
                }
            }
        }
        if let Some(m) = o.get("pos").and_then(J::as_object) {
            for (k, v) in m {
                if let (Some(a), Some(b)) = (v.get(0).and_then(J::as_f64), v.get(1).and_then(J::as_f64)) {
                    s.pos.insert(k.clone(), [a, b]);
                }
            }
        }
        if let Some(a) = o.get("det").and_then(J::as_array) {
            s.det = a.iter().filter_map(|d| {
                let v: Vec<f64> = d.as_array()?.iter().filter_map(J::as_f64).collect();
                (v.len() == 4 && d.as_array()?.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
            }).take(3).collect();
        }
        s.logo = o.get("logo").and_then(J::as_str).filter(|x| x.starts_with("data:")).map(String::from);
        s
    }
}

// ---------------------------------------------------------------- data peta

pub struct TinP {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub t: Vec<u32>,
}
pub struct OrtoP {
    pub rgba: Vec<u8>,
    pub iw: u32,
    pub ih: u32,
    /// ukuran asli (o.w, o.h) — gambar terdekode bisa lebih kecil
    pub w: u32,
    pub h: u32,
    pub aff: [f64; 6],
    pub op: f32,
}
pub struct BorP {
    pub id: String,
    pub pts: Vec<[f64; 2]>,
    /// warna kadar per ruas (None = di bawah batas / tanpa assay)
    pub seg: Vec<Option<Rgba>>,
    pub collar: Rgba,
}
pub struct IvP {
    pub f: f64,
    pub t: f64,
    pub sid: String,
    pub au: Option<f64>,
    pub col: Option<Rgba>,
}
pub struct FiturP {
    pub k: String,
    pub nm: String,
    pub pts: Vec<[f64; 3]>,
    pub hol: Vec<Vec<[f64; 2]>>,
    /// warna garis / poligon (sudah: f.col / warna kode / FMK)
    pub col: Rgba,
    /// opasitas isi poligon
    pub op: f64,
    pub kode: String,
    pub tipe: String,
    pub jenis: String,
    pub dip: f64,
    pub dd: f64,
    pub tebal: String,
    pub sid: String,
    pub au: Option<f64>,
    pub au_col: Option<Rgba>,
    pub iv: Vec<IvP>,
}
pub struct TitikPf {
    pub id: String,
    pub e: f64,
    pub n: f64,
    pub kode: String,
    pub col: Rgba,
}
pub struct StpP {
    pub e: f64,
    pub n: f64,
    pub jenis: String,
    pub kat: String,
    pub dip: f64,
    pub dd: f64,
    pub col: Rgba,
}
pub struct BidangP {
    pub nm: String,
    pub col: Rgba,
    pub usulan: bool,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub strike: f64,
    pub dip: f64,
    pub l: f64,
    pub h: f64,
}
pub struct WfP {
    pub nm: String,
    pub col: Rgba,
    /// verteks dunia (E, N, Z)
    pub v: Vec<[f64; 3]>,
    pub t: Vec<u32>,
}
pub struct GisGeom {
    /// "pt" | "ln" | "pg"
    pub t: &'static str,
    pub c: Vec<Vec<[f64; 2]>>,
    pub col: Rgba,
}
pub struct GisTeks {
    pub s: String,
    pub e: f64,
    pub n: f64,
    /// tinggi huruf (m)
    pub h: f64,
    pub ang: f64,
    pub col: Rgba,
}
pub struct GisP {
    pub nm: String,
    pub geom: Vec<GisGeom>,
    pub isi: bool,
    pub sz: f64,
    pub teks: Vec<GisTeks>,
    /// label kolom (E, N, teks)
    pub lab: Vec<(f64, f64, String)>,
    /// butir legenda (sesudah judul lapisan)
    pub leg: Vec<Leg>,
    pub bbox: Option<[f64; 4]>,
}
pub struct SecP {
    pub nm: String,
    pub a: [f64; 2],
    pub b: [f64; 2],
    /// arah sayatan (E, N) dan normal
    pub u: [f64; 2],
    pub nr: [f64; 2],
    pub on: bool,
}

#[derive(Default)]
pub struct Data {
    /// origin project (E, N) — titik pusat bila tak ada data
    pub origin: [f64; 2],
    pub tin: Vec<TinP>,
    pub topo_str: Vec<Vec<[f64; 2]>>,
    pub pit: Vec<Vec<[f64; 2]>>,
    pub orto: Vec<OrtoP>,
    pub bor: Vec<BorP>,
    /// legenda kelas jejak bor (butir pertama = "< lo / tanpa assay" abu-abu)
    pub bor_kelas: Vec<(String, Rgba)>,
    /// legenda collar (kampanye)
    pub collar_leg: Vec<(String, Rgba)>,
    pub fitur: Vec<FiturP>,
    /// unsur kadar pemetaan (`fmGK`) dan legenda kelasnya (`fmGlab` + `fmGhex`)
    pub au_kunci: Option<String>,
    pub au_kelas: Vec<(String, Rgba)>,
    pub pf: Vec<TitikPf>,
    pub stp: Vec<StpP>,
    pub bidang: Vec<BidangP>,
    pub wf: Vec<WfP>,
    pub gis: Vec<GisP>,
    pub sec: Vec<SecP>,
    /// tanggal hari ini (id-ID) untuk kolom tanggal kosong
    pub hari_ini: String,
    /// logo terdekode (RGBA, w, h)
    pub logo: Option<(Vec<u8>, u32, u32)>,
}

/// butir legenda (`leg.push([...])`)
#[derive(Clone, Debug, PartialEq)]
pub enum Leg {
    H(String),
    L(String, Rgba, f64),
    P(String, Rgba),
    C(String, Rgba),
    O(String, Rgba),
    T(String, Rgba),
    /// simbol struktur: teks, warna, kategori
    G(String, Rgba, String),
    Img(String),
}
impl Leg {
    pub fn teks(&self) -> &str {
        match self {
            Leg::H(s) | Leg::L(s, ..) | Leg::P(s, _) | Leg::C(s, _) | Leg::O(s, _) | Leg::T(s, _) | Leg::G(s, ..) | Leg::Img(s) => s,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pandang {
    pub cx: f64,
    pub cy: f64,
    /// px per meter
    pub k: f64,
}

/// elemen yang bisa diseret (inset)
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub struct Lembar {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
    pub v: Pandang,
    pub k0: f64,
    /// geometri bingkai peta (m, mw, mh, u)
    pub geo: [f64; 4],
    pub hit: Vec<Hit>,
    pub leg: Vec<Leg>,
    /// legenda terpotong
    pub leg_pot: bool,
}

// ---------------------------------------------------------------- bantu

fn fmt_id(v: f64) -> String {
    crate::komposit::angka_id(v.round(), 0)
}
/// `flxDen`: penyebut skala dibulatkan ke 2 angka penting (sig=1)
pub fn flx_den(den: f64, sig: i32) -> String {
    if !(den > 0.0) || !den.is_finite() {
        return "–".into();
    }
    let dn = 10f64.powi(den.log10().floor() as i32 - sig);
    fmt_id((den / dn).round() * dn)
}
/// `(+v.toFixed(2)).toLocaleString('id-ID')`
fn fmt2(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r.fract() == 0.0 {
        fmt_id(r)
    } else {
        let s = crate::komposit::angka_id(r, 2);
        s.trim_end_matches('0').trim_end_matches(',').to_string()
    }
}
fn ahex(c: Rgba, a: f64) -> Rgba {
    [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0).round() as u8]
}
fn px(s: f64) -> f64 {
    s.round().max(1.0)
}
fn gaya(s: f64, tebal: bool, c: Rgba) -> Gaya {
    Gaya::new(px(s), c).tebal(tebal)
}

/// `flxFit`: kecilkan huruf sampai muat (≥ min), lalu potong "…"
fn fit(t: &str, maks: f64, size: f64, tebal: bool, u: f64, min: f64) -> (String, f64) {
    let mut s = size;
    let mut f;
    loop {
        f = px(s * u);
        if lebar_teks(t, f, tebal) <= maks {
            break;
        }
        s -= 1.0;
        if s <= min {
            f = px(s * u);
            break;
        }
    }
    (crate::kanvas::pangkas(t, f, tebal, maks), f)
}

/// cari z TIN di (x, y) — `topoZ`
struct IndeksTin<'a> {
    tin: &'a [TinP],
    sel: f64,
    x0: f64,
    y0: f64,
    nx: usize,
    ny: usize,
    isi: Vec<Vec<(usize, usize)>>,
}
impl<'a> IndeksTin<'a> {
    fn baru(tin: &'a [TinP]) -> Self {
        let (mut x0, mut y0, mut x1, mut y1, mut n) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN, 0usize);
        for t in tin {
            for i in 0..t.x.len() {
                x0 = x0.min(t.x[i]);
                x1 = x1.max(t.x[i]);
                y0 = y0.min(t.y[i]);
                y1 = y1.max(t.y[i]);
            }
            n += t.t.len() / 3;
        }
        if n == 0 {
            return IndeksTin { tin, sel: 1.0, x0: 0.0, y0: 0.0, nx: 0, ny: 0, isi: vec![] };
        }
        let sel = (((x1 - x0) * (y1 - y0)) / n as f64).sqrt().max(1e-6) * 2.0;
        let nx = (((x1 - x0) / sel).ceil() as usize).clamp(1, 2048);
        let ny = (((y1 - y0) / sel).ceil() as usize).clamp(1, 2048);
        let sel = ((x1 - x0) / nx as f64).max((y1 - y0) / ny as f64).max(1e-6);
        let mut isi = vec![Vec::new(); nx * ny];
        for (ti, t) in tin.iter().enumerate() {
            for k in (0..t.t.len()).step_by(3) {
                let ii = [t.t[k] as usize, t.t[k + 1] as usize, t.t[k + 2] as usize];
                let (mut a0, mut a1, mut b0, mut b1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
                for &i in &ii {
                    a0 = a0.min(t.x[i]);
                    a1 = a1.max(t.x[i]);
                    b0 = b0.min(t.y[i]);
                    b1 = b1.max(t.y[i]);
                }
                let c = |v: f64, o: f64, n: usize| (((v - o) / sel).floor().max(0.0) as usize).min(n - 1);
                for j in c(b0, y0, ny)..=c(b1, y0, ny) {
                    for i in c(a0, x0, nx)..=c(a1, x0, nx) {
                        isi[j * nx + i].push((ti, k));
                    }
                }
            }
        }
        IndeksTin { tin, sel, x0, y0, nx, ny, isi }
    }
    fn z(&self, x: f64, y: f64) -> f64 {
        if self.nx == 0 {
            return f64::NAN;
        }
        let (i, j) = (((x - self.x0) / self.sel).floor(), ((y - self.y0) / self.sel).floor());
        if i < 0.0 || j < 0.0 || i as usize >= self.nx || j as usize >= self.ny {
            return f64::NAN;
        }
        for &(ti, k) in &self.isi[j as usize * self.nx + i as usize] {
            let t = &self.tin[ti];
            let (a, b, c) = (t.t[k] as usize, t.t[k + 1] as usize, t.t[k + 2] as usize);
            let d = (t.y[b] - t.y[c]) * (t.x[a] - t.x[c]) + (t.x[c] - t.x[b]) * (t.y[a] - t.y[c]);
            if d.abs() < 1e-12 {
                continue;
            }
            let l1 = ((t.y[b] - t.y[c]) * (x - t.x[c]) + (t.x[c] - t.x[b]) * (y - t.y[c])) / d;
            let l2 = ((t.y[c] - t.y[a]) * (x - t.x[c]) + (t.x[a] - t.x[c]) * (y - t.y[c])) / d;
            let l3 = 1.0 - l1 - l2;
            if l1 >= -1e-9 && l2 >= -1e-9 && l3 >= -1e-9 {
                return l1 * t.z[a] + l2 * t.z[b] + l3 * t.z[c];
            }
        }
        f64::NAN
    }
}

/// `flContours`: ruas kontur [x0, y0, x1, y1, z] tiap `ki` m dari semua TIN
pub fn kontur(tin: &[TinP], ki: f64) -> Vec<[f64; 5]> {
    let mut seg = Vec::new();
    for s in tin {
        let (x, y, z) = (&s.x, &s.y, &s.z);
        for t in (0..s.t.len()).step_by(3) {
            let (a, b, c) = (s.t[t] as usize, s.t[t + 1] as usize, s.t[t + 2] as usize);
            let (lo, hi) = (z[a].min(z[b]).min(z[c]), z[a].max(z[b]).max(z[c]));
            let mut z0 = (lo / ki - 1e-9).ceil() * ki;
            while z0 < hi {
                let zz = z0 + 1e-4;
                let mut q: Vec<[f64; 2]> = Vec::with_capacity(3);
                for (i, j) in [(a, b), (b, c), (c, a)] {
                    if (z[i] < zz) != (z[j] < zz) {
                        let u = (zz - z[i]) / (z[j] - z[i]);
                        q.push([x[i] + (x[j] - x[i]) * u, y[i] + (y[j] - y[i]) * u]);
                    }
                }
                if q.len() == 2 {
                    seg.push([q[0][0], q[0][1], q[1][0], q[1][1], (z0 * 1e6).round() / 1e6]);
                }
                z0 += ki;
            }
        }
    }
    seg
}

/// `flStrTrace`: jejak bidang struktur pada topografi
pub fn jejak_bidang(st: &BidangP, tin: &[TinP]) -> Vec<[f64; 4]> {
    let (u, d, n) = crate::struktur::st_dirs(st.strike, st.dip);
    let (a, b) = (st.l / 2.0, st.h / 2.0);
    let r2 = (a + b) * (a + b) * 1.1;
    let mut out = Vec::new();
    for s in tin {
        let sd = |i: usize| (s.x[i] - st.e) * n[0] + (s.y[i] - st.n) * n[1] + (s.z[i] - st.z) * n[2];
        for t in (0..s.t.len()).step_by(3) {
            let ii = [s.t[t] as usize, s.t[t + 1] as usize, s.t[t + 2] as usize];
            let (dx, dy) = (s.x[ii[0]] - st.e, s.y[ii[0]] - st.n);
            if dx * dx + dy * dy > r2 + 400.0 {
                continue;
            }
            let dd = ii.map(sd);
            if (dd[0] > 0.0 && dd[1] > 0.0 && dd[2] > 0.0) || (dd[0] < 0.0 && dd[1] < 0.0 && dd[2] < 0.0) {
                continue;
            }
            let mut q: Vec<[f64; 3]> = vec![];
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                if (dd[i] < 0.0) != (dd[j] < 0.0) {
                    let w = dd[i] / (dd[i] - dd[j]);
                    let (p, r) = (ii[i], ii[j]);
                    q.push([s.x[p] + (s.x[r] - s.x[p]) * w, s.y[p] + (s.y[r] - s.y[p]) * w, s.z[p] + (s.z[r] - s.z[p]) * w]);
                }
            }
            if q.len() < 2 {
                continue;
            }
            let m = [(q[0][0] + q[1][0]) / 2.0 - st.e, (q[0][1] + q[1][1]) / 2.0 - st.n, (q[0][2] + q[1][2]) / 2.0 - st.z];
            let pa = m[0] * u[0] + m[1] * u[1] + m[2] * u[2];
            let pb = m[0] * d[0] + m[1] * d[1] + m[2] * d[2];
            if pa.abs() > a || pb.abs() > b {
                continue;
            }
            out.push([q[0][0], q[0][1], q[1][0], q[1][1]]);
        }
    }
    out
}

/// `flWfTrace`: perpotongan wireframe dengan topografi
fn jejak_wf(m: &WfP, it: &IndeksTin) -> Vec<[f64; 4]> {
    let dz: Vec<f64> = m.v.iter().map(|p| p[2] - it.z(p[0], p[1])).collect();
    let mut out = Vec::new();
    for k in (0..m.t.len()).step_by(3) {
        let ii = [m.t[k] as usize, m.t[k + 1] as usize, m.t[k + 2] as usize];
        if ii.iter().any(|&i| i >= dz.len()) {
            continue;
        }
        let d = ii.map(|i| dz[i]);
        if d.iter().any(|x| x.is_nan()) || (d[0] > 0.0 && d[1] > 0.0 && d[2] > 0.0) || (d[0] < 0.0 && d[1] < 0.0 && d[2] < 0.0) {
            continue;
        }
        let mut q: Vec<[f64; 2]> = vec![];
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            if (d[a] < 0.0) != (d[b] < 0.0) {
                let w = d[a] / (d[a] - d[b]);
                let (pa, pb) = (m.v[ii[a]], m.v[ii[b]]);
                q.push([pa[0] + (pb[0] - pa[0]) * w, pa[1] + (pb[1] - pa[1]) * w]);
            }
        }
        if q.len() >= 2 {
            out.push([q[0][0], q[0][1], q[1][0], q[1][1]]);
        }
    }
    out
}

/// `flWfMid`: garis tengah singkapan (PCA + bin sepanjang sumbu utama)
pub fn garis_tengah(tr: &[[f64; 4]]) -> Vec<Vec<[f64; 2]>> {
    let mut p: Vec<[f64; 2]> = vec![];
    for g in tr {
        let l = (g[2] - g[0]).hypot(g[3] - g[1]);
        let n = ((l / 0.5).ceil() as usize).clamp(1, 400);
        for i in 0..=n {
            let t = i as f64 / n as f64;
            p.push([g[0] + (g[2] - g[0]) * t, g[1] + (g[3] - g[1]) * t]);
        }
    }
    let mut out = vec![];
    if p.len() < 6 {
        return out;
    }
    let (cx, cy) = (p.iter().map(|q| q[0]).sum::<f64>() / p.len() as f64, p.iter().map(|q| q[1]).sum::<f64>() / p.len() as f64);
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for q in &p {
        let (dx, dy) = (q[0] - cx, q[1] - cy);
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }
    let th = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let (ux, uy) = (th.cos(), th.sin());
    let (vx, vy) = (-uy, ux);
    let (mut a0, mut a1) = (f64::INFINITY, f64::NEG_INFINITY);
    let ab: Vec<[f64; 2]> = p.iter().map(|q| {
        let a = (q[0] - cx) * ux + (q[1] - cy) * uy;
        a0 = a0.min(a);
        a1 = a1.max(a);
        [a, (q[0] - cx) * vx + (q[1] - cy) * vy]
    }).collect();
    let nb = ((a1 - a0).round() as usize).clamp(12, 400);
    let bw = { let x = (a1 - a0) / nb as f64; if x > 0.0 { x } else { 1.0 } };
    let (mut lo, mut hi) = (vec![f64::INFINITY; nb], vec![f64::NEG_INFINITY; nb]);
    for q in &ab {
        let k = (((q[0] - a0) / bw).floor().max(0.0) as usize).min(nb - 1);
        lo[k] = lo[k].min(q[1]);
        hi[k] = hi[k].max(q[1]);
    }
    let (mut cur, mut gap) = (vec![], 0usize);
    let gmax = ((5.0 / bw).round() as usize).max(3);
    for k in 0..nb {
        if !lo[k].is_finite() {
            gap += 1;
            if gap > gmax && !cur.is_empty() {
                if cur.len() > 1 {
                    out.push(std::mem::take(&mut cur));
                } else {
                    cur.clear();
                }
            }
            continue;
        }
        gap = 0;
        let (a, b) = (a0 + (k as f64 + 0.5) * bw, (lo[k] + hi[k]) / 2.0);
        cur.push([cx + ux * a + vx * b, cy + uy * a + vy * b]);
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

fn kumulatif(p: &[[f64; 3]]) -> Vec<f64> {
    let mut c = vec![0.0];
    for k in 1..p.len() {
        let d = ((p[k][0] - p[k - 1][0]).powi(2) + (p[k][1] - p[k - 1][1]).powi(2) + (p[k][2] - p[k - 1][2]).powi(2)).sqrt();
        c.push(c[k - 1] + d);
    }
    c
}
/// `pathAt`
fn titik_di(p: &[[f64; 3]], cum: &[f64], d: f64) -> [f64; 3] {
    if d <= 0.0 {
        return p[0];
    }
    for k in 1..p.len() {
        if d <= cum[k] || k == p.len() - 1 {
            let l = { let x = cum[k] - cum[k - 1]; if x == 0.0 { 1.0 } else { x } };
            let t = ((d - cum[k - 1]) / l).clamp(0.0, 1.0);
            return [0, 1, 2].map(|i| p[k - 1][i] + (p[k][i] - p[k - 1][i]) * t);
        }
    }
    p[p.len() - 1]
}

/// `flExt`: cakupan awal (fitur, pick-up, titik struktur; kalau kosong collar bor; kalau kosong origin)
pub fn cakupan(d: &Data, o: &Opsi) -> [f64; 4] {
    let mut p: Vec<[f64; 2]> = vec![];
    for f in &d.fitur {
        p.extend(f.pts.iter().map(|q| [q[0], q[1]]));
    }
    p.extend(d.pf.iter().map(|q| [q.e, q.n]));
    p.extend(d.stp.iter().map(|q| [q.e, q.n]));
    let ada = !p.is_empty();
    if p.is_empty() {
        p.extend(d.bor.iter().filter_map(|h| h.pts.first().copied()));
    }
    if p.is_empty() {
        p.push(d.origin);
    }
    let (mut e0, mut e1, mut n0, mut n1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for q in &p {
        e0 = e0.min(q[0]);
        e1 = e1.max(q[0]);
        n0 = n0.min(q[1]);
        n1 = n1.max(q[1]);
    }
    let (pe, pn) = (((e1 - e0) * 0.12).max(10.0), ((n1 - n0) * 0.12).max(10.0));
    let r = [e0 - pe, e1 + pe, n0 - pn, n1 + pn];
    // 0.14.1: tanpa fitur pemetaan, cakupan ikut arsip GIS
    if ada || !o.on("gis") || !d.gis.iter().any(|t| t.bbox.is_some()) {
        return r;
    }
    let mut e = if d.bor.is_empty() { [f64::MAX, f64::MIN, f64::MAX, f64::MIN] } else { r };
    for t in &d.gis {
        if let Some(b) = t.bbox {
            e = [e[0].min(b[0]), e[1].max(b[2]), e[2].min(b[1]), e[3].max(b[3])];
        }
    }
    let (pe, pn) = ((e[1] - e[0]) * 0.04, (e[3] - e[2]) * 0.04);
    [e[0] - pe, e[1] + pe, e[2] - pn, e[3] + pn]
}

/// cakupan seluruh data (`flxExtAll`): "topo" = string topografi saja bila ada
fn cakupan_semua(d: &Data, mode: &str) -> Option<[f64; 4]> {
    let mut bb = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
    let n = std::cell::Cell::new(0usize);
    let mut a = |e: f64, nn: f64| {
        if !e.is_finite() || !nn.is_finite() {
            return;
        }
        bb = [bb[0].min(e), bb[1].max(e), bb[2].min(nn), bb[3].max(nn)];
        n.set(n.get() + 1);
    };
    for l in &d.topo_str {
        for q in l {
            a(q[0], q[1]);
        }
    }
    if mode != "topo" {
        for l in &d.pit {
            for q in l {
                a(q[0], q[1]);
            }
        }
    }
    if mode != "topo" || n.get() == 0 {
        for h in &d.bor {
            if let Some(q) = h.pts.first() {
                a(q[0], q[1]);
            }
        }
        for f in &d.fitur {
            for q in &f.pts {
                a(q[0], q[1]);
            }
        }
        for q in &d.pf {
            a(q.e, q.n);
        }
        for q in &d.stp {
            a(q.e, q.n);
        }
    }
    (n.get() > 0).then_some(bb)
}

/// `scKlip`: potong ruas ke kotak (Liang–Barsky)
fn klip_ruas(a: [f64; 2], b: [f64; 2], k: [f64; 4]) -> Option<[f64; 4]> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, a[0] - k[0]), (dx, k[2] - a[0]), (-dy, a[1] - k[1]), (dy, k[3] - a[1])] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
            if t0 > t1 {
                return None;
            }
        }
    }
    Some([a[0] + t0 * dx, a[1] + t0 * dy, a[0] + t1 * dx, a[1] + t1 * dy])
}

/// simbol struktur (`stpGlyph`) dari primitif `struktur::glyph`, skala k
fn glyph(kv: &mut Kanvas, x: f64, y: f64, jenis: &str, kat: &str, dip: f64, dd: f64, col: Rgba, k: f64, angka: bool) {
    use crate::struktur::Prim;
    let q = |a: &[f64; 2]| [x + a[0] * k, y + a[1] * k];
    for p in crate::struktur::glyph(jenis, kat, dip, dd, angka) {
        match p {
            Prim::Garis(a, b, w, putus) => {
                let mut pn = Pena2::new(w * k, col);
                if putus {
                    pn = pn.putus(&[3.0 * k, 2.0 * k]);
                }
                kv.garis(&[q(&a), q(&b)], &pn);
            }
            Prim::Isi(v) => kv.poligon(&[v.iter().map(q).collect()], Some(col), None),
            Prim::Tepi(v, w) => kv.poligon(&[v.iter().map(q).collect()], None, Some(&Pena2::new(w * k, col))),
            Prim::Lingkar(a, r, w) => {
                let c = q(&a);
                kv.lingkaran(c[0], c[1], r * k, None, Some(&Pena2::new(w * k, col)));
            }
            Prim::Bulat(a, r) => {
                let c = q(&a);
                kv.lingkaran(c[0], c[1], r * k, Some(col), None);
            }
            Prim::Teks(a, t) => {
                let c = q(&a);
                kv.teks(&t, c[0], c[1], &Gaya::new(px(9.0 * k), col).tebal(true).rata(RataH::Tengah, RataV::Tengah).halo(2.0 * k, [255, 255, 255, 230]));
            }
        }
    }
}

const ABU: Rgba = [0x86, 0x8e, 0x96, 255];

// ---------------------------------------------------------------- lapisan peta

struct Bingkai {
    m: f64,
    mw: f64,
    mh: f64,
    u: f64,
    v: Pandang,
}
impl Bingkai {
    fn x(&self, e: f64) -> f64 {
        self.m + self.mw / 2.0 + (e - self.v.cx) * self.v.k
    }
    fn y(&self, n: f64) -> f64 {
        self.m + self.mh / 2.0 - (n - self.v.cy) * self.v.k
    }
    fn p(&self, q: [f64; 2]) -> [f64; 2] {
        [self.x(q[0]), self.y(q[1])]
    }
}

/// gambar seluruh lapisan peta di dalam bingkai (klip) — `flRender` sebelum `x.restore()`.
/// `sub_hid` = inset detail (Some(label Hole ID)).
fn lapisan(kv: &mut Kanvas, o: &Opsi, d: &Data, b: &Bingkai, k0: f64, sub_hid: Option<bool>) -> Vec<Leg> {
    let (m, mw, mh, u) = (b.m, b.mw, b.mh, b.u);
    let mut leg: Vec<Leg> = vec![];
    kv.klip(m, m, mw, mh);
    // ortofoto
    if o.on("orto") && !d.orto.is_empty() {
        for g in &d.orto {
            let [a, dd, bb, e, c, f] = g.aff;
            let (sx, sy) = (b.v.k, -b.v.k);
            let (kx, ky) = (g.w as f64 / g.iw.max(1) as f64, g.h as f64 / g.ih.max(1) as f64);
            let t = Affine::new([sx * a, sy * dd, sx * bb, sy * e, b.x(c - a / 2.0 - bb / 2.0), b.y(f - dd / 2.0 - e / 2.0)]) * Affine::scale_non_uniform(kx, ky);
            kv.gambar(&g.rgba, g.iw, g.ih, t, g.op);
        }
        leg.push(Leg::Img("Ortofoto".into()));
    }
    // string topografi
    if o.on("tstr") && !d.topo_str.is_empty() {
        let pn = Pena2::new(1.1 * u, rgba(70, 70, 70, 0.9));
        let mut n = 0;
        for l in &d.topo_str {
            if l.len() < 2 {
                continue;
            }
            kv.garis(&l.iter().map(|q| b.p(*q)).collect::<Vec<_>>(), &pn);
            n += 1;
        }
        if n > 0 {
            leg.push(Leg::L("String topografi (survei)".into(), hex("#464646"), 1.0));
        }
    }
    // kontur + label
    if o.on("kont") {
        let ki = o.ki();
        let seg = kontur(&d.tin, ki);
        if !seg.is_empty() {
            let ix = |z: f64| ((z / ki).round() as i64).rem_euclid(5) == 0;
            let (mut tebal, mut tipis): (Vec<[f64; 4]>, Vec<[f64; 4]>) = (vec![], vec![]);
            for s in &seg {
                let r = [b.x(s[0]), b.y(s[1]), b.x(s[2]), b.y(s[3])];
                if ix(s[4]) { tebal.push(r) } else { tipis.push(r) }
            }
            kv.ruas(&tipis, &Pena2::new(1.0 * u, rgba(140, 100, 55, 0.8)));
            kv.ruas(&tebal, &Pena2::new(1.8 * u, rgba(110, 70, 30, 0.95)));
            if o.on("klab") {
                let zf = if k0 > 0.0 { b.v.k / k0 } else { 1.0 };
                let fs = (16.0 * zf.max(0.3).sqrt()).clamp(11.0, 36.0) * u;
                let sp = fs / (11.0 * u);
                let ada_ix = seg.iter().any(|s| ix(s[4]));
                let mut lb: Vec<[f64; 3]> = vec![];
                for s in &seg {
                    if zf < 1.8 && ada_ix && !ix(s[4]) {
                        continue;
                    }
                    let (ax, ay, bx, by) = (b.x(s[0]), b.y(s[1]), b.x(s[2]), b.y(s[3]));
                    let (cx, cy) = ((ax + bx) / 2.0, (ay + by) / 2.0);
                    if cx < m + 2.0 * fs || cx > m + mw - 2.0 * fs || cy < m + fs || cy > m + mh - fs {
                        continue;
                    }
                    if (bx - ax).hypot(by - ay) < 0.5 * fs {
                        continue;
                    }
                    if lb.iter().any(|q| {
                        let dd = (q[0] - cx).hypot(q[1] - cy);
                        dd < 45.0 * u * sp || (q[2] == s[4] && dd < 260.0 * u * sp)
                    }) {
                        continue;
                    }
                    lb.push([cx, cy, s[4]]);
                    let mut a = (by - ay).atan2(bx - ax);
                    if a > std::f64::consts::FRAC_PI_2 {
                        a -= std::f64::consts::PI;
                    }
                    if a < -std::f64::consts::FRAC_PI_2 {
                        a += std::f64::consts::PI;
                    }
                    let t = crate::bor::js_angka((s[4] * 100.0).round() / 100.0);
                    kv.teks(&t, cx, cy, &gaya(fs, true, hex("#6e461e")).rata(RataH::Tengah, RataV::Tengah).putar(a).halo((3.0 * u).max(fs * 0.28), [255, 255, 255, 255]));
                }
            }
            leg.push(Leg::L(format!("Kontur topografi {} m (tebal = tiap {} m)", crate::bor::js_angka(ki), crate::bor::js_angka(5.0 * ki)), hex("#8c6437"), 1.0));
        }
    }
    // desain pit
    if o.on("pit") && !d.pit.is_empty() {
        let pn = Pena2::new(1.2 * u, hex("#1c7ed6"));
        for l in &d.pit {
            kv.garis(&l.iter().map(|q| b.p(*q)).collect::<Vec<_>>(), &pn);
        }
        leg.push(Leg::L("Desain pit".into(), hex("#1c7ed6"), 1.2));
    }
    // arsip GIS
    if o.on("gis") && !d.gis.is_empty() {
        let k = b.v.k;
        let mut occ: Vec<[f64; 4]> = vec![];
        for t in &d.gis {
            let (mut npg, mut nln) = (0, 0);
            for g in &t.geom {
                match g.t {
                    "pt" => {
                        for r in &g.c {
                            if let Some(q) = r.first() {
                                kv.lingkaran(b.x(q[0]), b.y(q[1]), (t.sz * 0.42).max(2.0) * u, Some(g.col), Some(&Pena2::new(0.8 * u, hex("#222"))));
                            }
                        }
                    }
                    tt => {
                        let rings: Vec<Vec<[f64; 2]>> = g.c.iter().map(|r| r.iter().map(|q| b.p(*q)).collect()).collect();
                        if tt == "pg" {
                            npg += 1;
                            kv.poligon(&rings, t.isi.then_some(ahex(g.col, 0x47 as f64 / 255.0)), Some(&Pena2::new(1.1 * u, g.col)));
                        } else {
                            nln += 1;
                            for r in &rings {
                                kv.garis(r, &Pena2::new(1.5 * u, g.col));
                            }
                        }
                    }
                }
            }
            for tx in &t.teks {
                let fz = tx.h * k;
                if fz < 4.0 * u * 0.5 {
                    continue;
                }
                let baris: Vec<&str> = tx.s.split('\n').collect();
                let (x0, y0) = (b.x(tx.e), b.y(tx.n));
                let a = -tx.ang.to_radians();
                for (j, s2) in baris.iter().enumerate() {
                    let yy = -((baris.len() - 1 - j) as f64) * fz * 1.15;
                    let (px2, py2) = (x0 - yy * a.sin(), y0 + yy * a.cos());
                    kv.teks(s2, px2, py2, &Gaya::new(fz, tx.col).tebal(true).putar(a).halo((2.0 * u).max(fz * 0.16), rgba(255, 255, 255, 0.9)));
                }
            }
            let fz = (11.0 * u).round();
            for (e, n, s) in &t.lab {
                let (px2, py2) = (b.x(*e) + 5.0 * u, b.y(*n));
                let w = lebar_teks(s, fz, true);
                let bb = [px2, py2 - fz * 0.6, px2 + w, py2 + fz * 0.6];
                if occ.iter().any(|o2| bb[0] < o2[2] && bb[2] > o2[0] && bb[1] < o2[3] && bb[3] > o2[1]) {
                    continue;
                }
                occ.push(bb);
                kv.teks(s, px2, py2, &Gaya::new(fz, hex("#1d2433")).tebal(true).rata(RataH::Kiri, RataV::Tengah).halo(3.0 * u, rgba(255, 255, 255, 0.9)));
            }
            let _ = (npg, nln);
            leg.push(Leg::H(t.nm.replace('_', " ")));
            leg.extend(t.leg.iter().cloned());
        }
    }
    // bor
    let mut hl: Vec<(String, f64, f64)> = vec![];
    if o.on("bor") {
        let kadar = o.s("flxbw") != "abu";
        let bt = { let x = o.n("flxbt"); if x > 0.0 { x } else { 2.0 } };
        let mut ada_k = false;
        let mut n = 0;
        for h in &d.bor {
            if h.pts.len() < 2 {
                continue;
            }
            let c0 = b.p(h.pts[0]);
            if c0[0] < m - 50.0 || c0[0] > m + mw + 50.0 || c0[1] < m - 50.0 || c0[1] > m + mh + 50.0 {
                continue;
            }
            let s: Vec<[f64; 2]> = h.pts.iter().map(|q| b.p(*q)).collect();
            kv.garis(&s, &Pena2::new((bt + 1.6) * u, rgba(255, 255, 255, 0.9)).bulat());
            if kadar {
                for i in 0..s.len() - 1 {
                    let c = h.seg.get(i).copied().flatten();
                    ada_k |= c.is_some();
                    kv.garis(&[s[i], s[i + 1]], &Pena2::new(bt * u, c.unwrap_or(ABU)).bulat());
                }
            } else {
                kv.garis(&s, &Pena2::new(bt * u, ABU).bulat());
            }
            let r = (2.4 + bt * 0.6) * u;
            kv.lingkaran(c0[0], c0[1], r + u, Some([255; 4]), None);
            kv.lingkaran(c0[0], c0[1], r, Some(h.collar), None);
            if sub_hid == Some(true) {
                hl.push((h.id.clone(), c0[0] + 4.0 * u, c0[1] - 3.0 * u));
            }
            n += 1;
        }
        if n > 0 {
            if kadar && ada_k && !d.bor_kelas.is_empty() {
                for (t, c) in &d.bor_kelas {
                    leg.push(Leg::L(t.clone(), *c, bt));
                }
            } else {
                leg.push(Leg::L("Jejak bor".into(), ABU, bt));
            }
            if d.collar_leg.is_empty() {
                leg.push(Leg::O("Collar".into(), hex("#1971c2")));
            }
            for (t, c) in d.collar_leg.iter().take(10) {
                leg.push(Leg::O(t.clone(), *c));
            }
        }
    }
    let mut labs: Vec<(String, f64, f64, Rgba, bool)> = hl.into_iter().map(|(t, x, y)| (t, x, y, hex("#1b2a4e"), false)).collect();
    let fl = o.c("flfl");
    let fsid = o.c("flsid");
    // poligon
    if o.on("pol") {
        let mut done: Vec<String> = vec![];
        for f in d.fitur.iter().filter(|f| f.k == "pol" && f.pts.len() >= 3) {
            let mut rings = vec![f.pts.iter().map(|q| b.p([q[0], q[1]])).collect::<Vec<_>>()];
            rings.extend(f.hol.iter().map(|r| r.iter().map(|q| b.p(*q)).collect::<Vec<_>>()));
            kv.poligon(&rings, Some(ahex(f.col, f.op)), Some(&Pena2::new(1.6 * u, f.col)));
            let n = f.pts.len() as f64;
            let (cx, cy) = (f.pts.iter().map(|q| q[0]).sum::<f64>() / n, f.pts.iter().map(|q| q[1]).sum::<f64>() / n);
            if !f.kode.is_empty() {
                labs.push((f.kode.clone(), b.x(cx), b.y(cy), hex("#111"), true));
            }
            let key = format!("{}: {}", if f.tipe.is_empty() { "Poligon" } else { &f.tipe }, if f.kode.is_empty() { "(tanpa kode)" } else { &f.kode });
            if !done.contains(&key) {
                leg.push(Leg::P(key.clone(), f.col));
                done.push(key);
            }
        }
    }
    // kontak, jejak struktur, vein
    for k in ["kon", "sl", "vein"] {
        if !o.on(k) {
            continue;
        }
        let (nm, _, ck) = crate::lapangan::fmk(k);
        let lw = if k == "vein" { 3.2 } else if k == "sl" { 2.2 } else { 1.4 };
        let mut n = 0;
        for f in d.fitur.iter().filter(|f| f.k == k) {
            let mut pn = Pena2::new(lw * u, f.col);
            if k == "sl" && f.jenis.to_lowercase().contains("dugaan") {
                pn = pn.putus(&[10.0 * u, 6.0 * u]);
            }
            kv.garis(&f.pts.iter().map(|q| b.p([q[0], q[1]])).collect::<Vec<_>>(), &pn);
            if (k == "vein" || k == "sl") && f.pts.len() > 1 && f.dip.is_finite() && f.dd.is_finite() {
                let c = kumulatif(&f.pts);
                let q = titik_di(&f.pts, &c, c[c.len() - 1] / 2.0);
                let jenis = if f.jenis.is_empty() { if k == "vein" { "Vein" } else { "Sesar" } } else { &f.jenis };
                glyph(kv, b.x(q[0]), b.y(q[1]), jenis, if k == "vein" { "vein" } else { "geologi" }, f.dip, f.dd, f.col, u, true);
            }
            if fl && !f.pts.is_empty() {
                let t = format!("{}{}", f.nm, if k == "vein" && !f.tebal.is_empty() { format!(" ({} m)", f.tebal) } else { String::new() });
                labs.push((t, b.x(f.pts[0][0]), b.y(f.pts[0][1]), hex(ck), false));
            }
            n += 1;
        }
        if n > 0 {
            leg.push(Leg::L(nm.into(), hex(ck), lw));
        }
    }
    // channel
    if o.on("ch") {
        let (nm, _, ck) = crate::lapangan::fmk("ch");
        let (mut n, mut any_au) = (0, false);
        for f in d.fitur.iter().filter(|f| f.k == "ch" && f.pts.len() >= 2) {
            let c = kumulatif(&f.pts);
            let tot = c[c.len() - 1];
            let iv: Vec<(f64, f64, &str, Option<f64>, Option<Rgba>)> = if f.iv.is_empty() { vec![(0.0, tot, "", None, None)] } else { f.iv.iter().map(|v| (v.f, v.t, v.sid.as_str(), v.au, v.col)).collect() };
            for (vf, vt, sid, au, col) in iv {
                let (a, bb) = (titik_di(&f.pts, &c, vf), titik_di(&f.pts, &c, vt));
                any_au |= au.is_some();
                let (pa, pb) = (b.p([a[0], a[1]]), b.p([bb[0], bb[1]]));
                kv.garis(&[pa, pb], &Pena2::new(5.0 * u, col.unwrap_or(hex(ck))));
                let (dx, dy) = (pb[0] - pa[0], pb[1] - pa[1]);
                let dl = { let x = dx.hypot(dy); if x == 0.0 { 1.0 } else { x } };
                kv.garis(&[[pa[0] - dy / dl * 4.0 * u, pa[1] + dx / dl * 4.0 * u], [pa[0] + dy / dl * 4.0 * u, pa[1] - dx / dl * 4.0 * u]], &Pena2::new(u, hex("#111")));
                if fsid && !sid.is_empty() {
                    let mid = titik_di(&f.pts, &c, (vf + vt) / 2.0);
                    let t = format!("{}{}", sid, au.map(|v| format!(" · {}", crate::komposit::to_fixed_s(v, 2))).unwrap_or_default());
                    labs.push((t, b.x(mid[0]) + 6.0 * u, b.y(mid[1]) - 4.0 * u, hex("#1f2d6b"), false));
                }
            }
            if fl {
                labs.push((f.nm.clone(), b.x(f.pts[0][0]) - 10.0 * u, b.y(f.pts[0][1]) - 10.0 * u, hex(ck), true));
            }
            n += 1;
        }
        if n > 0 {
            let t = format!("{nm}{}", if any_au { format!(" (warna = {})", d.au_kunci.clone().unwrap_or_default()) } else { String::new() });
            leg.push(Leg::L(t, hex(ck), 5.0));
        }
    }
    // grab & observasi
    for k in ["grab", "obs"] {
        if !o.on(k) {
            continue;
        }
        let (nm, _, ck) = crate::lapangan::fmk(k);
        let mut n = 0;
        for f in d.fitur.iter().filter(|f| f.k == k && !f.pts.is_empty()) {
            let p = b.p([f.pts[0][0], f.pts[0][1]]);
            let au = if k == "grab" { f.au } else { None };
            let isi = if k == "grab" { f.au_col.unwrap_or(hex(ck)) } else { hex(ck) };
            let pn = Pena2::new(1.2 * u, hex("#111"));
            if k == "grab" {
                kv.poligon(&[vec![[p[0], p[1] - 6.0 * u], [p[0] + 6.0 * u, p[1] + 5.0 * u], [p[0] - 6.0 * u, p[1] + 5.0 * u]]], Some(isi), Some(&pn));
            } else {
                kv.lingkaran(p[0], p[1], 4.5 * u, Some(isi), Some(&pn));
            }
            if fsid || fl {
                let t = format!("{}{}", if k == "grab" && !f.sid.is_empty() { &f.sid } else { &f.nm }, au.map(|v| format!(" · {}", crate::komposit::to_fixed_s(v, 2))).unwrap_or_default());
                labs.push((t, p[0] + 7.0 * u, p[1] - 6.0 * u, hex("#111"), false));
            }
            n += 1;
        }
        if n > 0 {
            leg.push(if k == "grab" { Leg::T(nm.into(), hex(ck)) } else { Leg::O(nm.into(), hex(ck)) });
        }
    }
    // titik pick-up
    if o.on("pf") {
        let mut by: Vec<(String, Rgba)> = vec![];
        for q in &d.pf {
            let p = b.p([q.e, q.n]);
            kv.lingkaran(p[0], p[1], 1.8 * u, Some(q.col), None);
            if o.c("flpid") {
                labs.push((q.id.clone(), p[0] + 3.0 * u, p[1] - 2.0 * u, hex("#495057"), false));
            }
            match by.iter_mut().find(|x| x.0 == q.kode) {
                Some(x) => x.1 = q.col,
                None => by.push((q.kode.clone(), q.col)),
            }
        }
        for (cd, c) in by {
            leg.push(Leg::O(format!("Pick-up {}", if cd.is_empty() { "(tanpa kode)" } else { &cd }), c));
        }
    }
    // titik struktur
    if o.on("stp") && !d.stp.is_empty() {
        let mut it: Vec<(String, Rgba, String)> = vec![];
        for q in &d.stp {
            glyph(kv, b.x(q.e), b.y(q.n), &q.jenis, &q.kat, q.dip, q.dd, q.col, u, true);
            if !it.iter().any(|x| x.0 == q.jenis) {
                it.push((q.jenis.clone(), q.col, q.kat.clone()));
            }
        }
        for (j, c, k) in it {
            leg.push(Leg::G(format!("Struktur: {j}"), c, k));
        }
    }
    // garis penampang (`scPlan`)
    if o.on("sec") {
        let bx = [m, m, m + mw, m + mh];
        for q in &d.sec {
            let Some([ax, ay, bx2, by]) = klip_ruas(b.p(q.a), b.p(q.b), bx) else { continue };
            let col = if q.on { hex("#185FA5") } else { hex("#5b7fae") };
            let mut pn = Pena2::new(if q.on { 2.4 } else { 1.4 } * u, col).bulat();
            if !q.on {
                pn = pn.putus(&[6.0 * u, 4.0 * u]);
            }
            kv.garis(&[[ax, ay], [bx2, by]], &pn);
            let (sx, sy) = (q.u[0], -q.u[1]);
            let (mx, my) = ((ax + bx2) / 2.0, (ay + by) / 2.0);
            let (vx, vy) = (-q.nr[0], q.nr[1]);
            let la = 22.0 * u;
            kv.garis(&[[mx - vx * la, my - vy * la], [mx - vx * 3.0 * u, my - vy * 3.0 * u]], &Pena2::new(1.4 * u, col));
            kv.poligon(&[vec![[mx - vx * 3.0 * u, my - vy * 3.0 * u], [mx - vx * 10.0 * u + vy * 4.0 * u, my - vy * 10.0 * u - vx * 4.0 * u], [mx - vx * 10.0 * u - vy * 4.0 * u, my - vy * 10.0 * u + vx * 4.0 * u]]], Some(col), None);
            let fs = (if u > 1.2 { 15.0 } else { 12.0 } * u).round();
            let tc = if q.on { hex("#0C447C") } else { hex("#3d5a80") };
            let ki = 14.0 * u;
            for (t, x0, y0) in [(q.nm.clone(), ax + sx * ki, ay + sy * ki - 8.0 * u), (format!("{}'", q.nm), bx2 - sx * ki, by - sy * ki - 8.0 * u)] {
                kv.teks(&t, x0, y0 + 4.0 * u, &Gaya::new(fs, tc).tebal(true).rata(RataH::Tengah, RataV::Dasar).halo(3.0 * u, rgba(255, 255, 255, 0.95)));
            }
        }
    }
    // bidang struktur
    if o.on("str2") {
        for st in &d.bidang {
            let tr = jejak_bidang(st, &d.tin);
            let us = st.usulan;
            let mut pn = Pena2::new(2.4 * u, st.col).bulat();
            if us {
                pn = pn.putus(&[7.0 * u, 5.0 * u]);
            }
            let mid;
            if !tr.is_empty() {
                let mut best = -1.0f64;
                let mut md = [st.e, st.n];
                for g in &tr {
                    kv.garis(&[b.p([g[0], g[1]]), b.p([g[2], g[3]])], &pn);
                    let l2 = (g[2] - g[0]).hypot(g[3] - g[1]);
                    let dc = -(((g[0] + g[2]) / 2.0 - st.e).hypot((g[1] + g[3]) / 2.0 - st.n));
                    if (l2 > 0.01 && dc > best) || best == -1.0 {
                        best = dc;
                        md = [(g[0] + g[2]) / 2.0, (g[1] + g[3]) / 2.0];
                    }
                }
                mid = md;
            } else {
                let (uu, _, _) = crate::struktur::st_dirs(st.strike, st.dip);
                let h = st.l / 2.0;
                kv.garis(&[b.p([st.e - uu[0] * h, st.n - uu[1] * h]), b.p([st.e + uu[0] * h, st.n + uu[1] * h])], &Pena2::new(2.4 * u, st.col).bulat().putus(&[3.0 * u, 4.0 * u]));
                mid = [st.e, st.n];
            }
            let dd = (st.strike + 90.0).to_radians();
            let [px2, py2] = b.p(mid);
            let tk = 14.0 * u;
            kv.garis(&[[px2, py2], [px2 + dd.sin() * tk, py2 - dd.cos() * tk]], &Pena2::new(2.0 * u, st.col).bulat());
            let t1 = format!("{}{}", if us { "? " } else { "" }, st.nm);
            let t2 = format!("{}", st.dip.round());
            let g = Gaya::new((12.0 * u).round(), st.col).tebal(true).rata(RataH::Kiri, RataV::Tengah).halo(3.0 * u, [255; 4]);
            kv.teks(&t2, px2 + dd.sin() * (tk + 4.0 * u), py2 - dd.cos() * (tk + 4.0 * u), &g);
            kv.teks(&t1, px2 + 6.0 * u, py2 + 12.0 * u, &g);
            leg.push(Leg::L(format!("{}{} · {}/{:03}{}", if us { "? " } else { "" }, st.nm, st.dip.round(), ((st.strike + 90.0).round() as i64).rem_euclid(360), if tr.is_empty() { " (proyeksi)" } else { "" }), st.col, 2.0));
        }
    }
    // wireframe
    if !d.wf.is_empty() {
        let it = IndeksTin::baru(&d.tin);
        if o.on("wfp") {
            for w in &d.wf {
                kv.opasitas(0.18);
                let mut tri: Vec<Vec<[f64; 2]>> = vec![];
                for k in (0..w.t.len()).step_by(3) {
                    let ii = [w.t[k] as usize, w.t[k + 1] as usize, w.t[k + 2] as usize];
                    if ii.iter().any(|&i| i >= w.v.len()) {
                        continue;
                    }
                    tri.push(ii.iter().map(|&i| b.p([w.v[i][0], w.v[i][1]])).collect());
                }
                for t in &tri {
                    kv.poligon(std::slice::from_ref(t), Some(w.col), Some(&Pena2::new(1.0, w.col)));
                }
                kv.lepas();
            }
        }
        let mut ada_tr = vec![false; d.wf.len()];
        if o.on("wft") {
            for (wi, w) in d.wf.iter().enumerate() {
                let tr = jejak_wf(w, &it);
                ada_tr[wi] = !tr.is_empty();
                let ml = garis_tengah(&tr);
                if ml.is_empty() {
                    continue;
                }
                let pn = Pena2::new(2.8 * u, w.col).bulat();
                for l in &ml {
                    kv.garis(&l.iter().map(|q| b.p(*q)).collect::<Vec<_>>(), &pn);
                }
                let l0 = ml.iter().fold(&ml[0], |a, x| if x.len() > a.len() { x } else { a });
                let q = l0[l0.len() / 2];
                kv.teks(&w.nm, b.x(q[0]) + 5.0 * u, b.y(q[1]) - 3.0 * u, &Gaya::new((12.0 * u).round(), w.col).tebal(true).rata(RataH::Kiri, RataV::Bawah).halo(3.0 * u, [255; 4]));
            }
        }
        for (wi, w) in d.wf.iter().enumerate() {
            let ket = if o.on("wft") && ada_tr[wi] { " (garis tengah di topografi)" } else if o.on("wfp") { " (proyeksi)" } else { "" };
            leg.push(Leg::L(format!("Wireframe {}{}", w.nm, ket), w.col, 2.0));
        }
    }
    // legenda kelas Au pemetaan
    if o.c("flau") && d.fitur.iter().any(|f| f.k == "ch" || f.k == "grab") {
        if let Some(k) = &d.au_kunci {
            leg.push(Leg::H(k.clone()));
            for (t, c) in &d.au_kelas {
                leg.push(Leg::C(t.clone(), *c));
            }
        }
    }
    // label (tanpa tumpang tindih)
    let mut used: Vec<[f64; 3]> = vec![];
    for (t, x0, y0, col, bold) in labs {
        let fs = ((if bold { 13.0 } else { 10.5 }) * u).round();
        let tw = lebar_teks(&t, fs, bold);
        let h = 12.0 * u;
        if used.iter().any(|r| x0 < r[0] + r[2] && x0 + tw > r[0] && y0 - h < r[1] && y0 > r[1] - h) {
            continue;
        }
        used.push([x0, y0, tw]);
        kv.teks(&t, x0, y0, &Gaya::new(fs, col).tebal(bold).halo(2.5 * u, rgba(255, 255, 255, 0.9)));
    }
    kv.lepas();
    leg
}

// ---------------------------------------------------------------- grid, inset, panel

fn grid(kv: &mut Kanvas, o: &Opsi, b: &Bingkai) {
    let (m, mw, mh, u, v) = (b.m, b.mw, b.mh, b.u, b.v);
    let t3 = 160.0 * u / v.k;
    let p10 = 10f64.powf(t3.log10().floor());
    let auto = [1.0, 2.0, 5.0, 10.0].iter().map(|q| q * p10).find(|x| *x >= t3).unwrap_or(10.0 * p10);
    let gu = o.n("flxgs");
    let sx = if gu > 0.0 && mw / v.k / gu <= 80.0 && mh / v.k / gu <= 80.0 { gu } else { auto };
    let (e0, e1, n0, n1) = (v.cx - mw / 2.0 / v.k, v.cx + mw / 2.0 / v.k, v.cy - mh / 2.0 / v.k, v.cy + mh / 2.0 / v.k);
    let deret = |a: f64, z: f64| {
        let mut r = vec![];
        let mut g = (a / sx).ceil() * sx;
        while g <= z && r.len() < 2000 {
            r.push(g);
            g += sx;
        }
        r
    };
    let (ev, nv) = (deret(e0, e1), deret(n0, n1));
    let f = |x: f64| if sx < 1.0 { fmt2(x) } else { fmt_id(x) };
    match o.s("flxgt") {
        "cross" => {
            let c = 6.0 * u;
            let mut s = vec![];
            for e in &ev {
                for n in &nv {
                    let (x, y) = (b.x(*e), b.y(*n));
                    s.push([x - c, y, x + c, y]);
                    s.push([x, y - c, x, y + c]);
                }
            }
            kv.ruas(&s, &Pena2::new(u, rgba(30, 40, 60, 0.75)));
        }
        "edge" => {}
        _ => {
            let mut s: Vec<[f64; 4]> = ev.iter().map(|g| [b.x(*g), m, b.x(*g), m + mh]).collect();
            s.extend(nv.iter().map(|g| [m, b.y(*g), m + mw, b.y(*g)]));
            kv.ruas(&s, &Pena2::new(0.8 * u, rgba(90, 100, 120, 0.25)));
        }
    }
    let tk = 8.0 * u;
    let mut s = vec![];
    for g in &ev {
        s.push([b.x(*g), m, b.x(*g), m + tk]);
        s.push([b.x(*g), m + mh, b.x(*g), m + mh - tk]);
    }
    for g in &nv {
        s.push([m, b.y(*g), m + tk, b.y(*g)]);
        s.push([m + mw, b.y(*g), m + mw - tk, b.y(*g)]);
    }
    kv.ruas(&s, &Pena2::new(1.3 * u, hex("#111")));
    let fs = (10.0 * u).round();
    let mut last = -1e9;
    for g in &ev {
        let t = format!("{} mE", f(*g));
        let w = lebar_teks(&t, fs, false);
        let px2 = b.x(*g) - w / 2.0;
        if px2 < last + 8.0 * u || px2 < m - 2.0 || px2 + w > m + mw + 2.0 {
            continue;
        }
        kv.teks(&t, px2, m - 4.0 * u, &Gaya::new(fs, hex("#333")));
        last = px2 + w;
    }
    let mut last = 1e9;
    for g in &nv {
        let t = format!("{} mN", f(*g));
        let w = lebar_teks(&t, fs, false);
        let py2 = b.y(*g);
        if py2 + w / 2.0 > last - 8.0 * u || py2 - w / 2.0 < m - 2.0 || py2 + w / 2.0 > m + mh + 2.0 {
            continue;
        }
        kv.teks(&t, m - 4.0 * u, py2, &Gaya::new(fs, hex("#333")).rata(RataH::Tengah, RataV::Dasar).putar(-std::f64::consts::FRAC_PI_2));
        last = py2 - w / 2.0;
    }
}

/// `flxStrip`: bilah judul inset
fn strip(kv: &mut Kanvas, x0: f64, y0: f64, w: f64, ts: f64, t: &str, col: Rgba, u: f64) {
    kv.persegi(x0, y0, w, ts, [255; 4]);
    kv.garis(&[[x0, y0 + ts], [x0 + w, y0 + ts]], &Pena2::new(u, col));
    let fs = (11.5 * u).round();
    let mut s: Vec<char> = t.chars().collect();
    while s.len() > 4 && lebar_teks(&s.iter().collect::<String>(), fs, true) > w - 12.0 * u {
        s.truncate(s.len() - 2);
    }
    let c = if col == hex("#1b2a4e") { hex("#111") } else { col };
    kv.teks(&s.iter().collect::<String>(), x0 + 6.0 * u, y0 + ts / 2.0 + 0.5 * u, &Gaya::new(fs, c).tebal(true).rata(RataH::Kiri, RataV::Tengah));
}

/// `flxLok`: inset lokasi — seluruh data + kotak merah area lembar
fn inset_lokasi(o: &Opsi, d: &Data, w: f64, h: f64, u: f64, view: [f64; 4], wp: f64, mm_w: f64) -> Kanvas {
    let (wi, hi) = (w.round().max(1.0) as u32, h.round().max(1.0) as u32);
    let mut kv = Kanvas::new(wi, hi);
    let ts = (20.0 * u).round();
    let d0 = cakupan_semua(d, o.s("flxlokx"));
    let mut ex = match d0 {
        Some(a) => [a[0].min(view[0]), a[1].max(view[1]), a[2].min(view[2]), a[3].max(view[3])],
        None => view,
    };
    let (pe, pn) = ((ex[1] - ex[0]) * 0.06, (ex[3] - ex[2]) * 0.06);
    ex = [ex[0] - pe, ex[1] + pe, ex[2] - pn, ex[3] + pn];
    let ph = h - ts;
    let k = (w / (ex[1] - ex[0])).min(ph / (ex[3] - ex[2]));
    let (cx, cy) = ((ex[0] + ex[1]) / 2.0, (ex[2] + ex[3]) / 2.0);
    let x = |e: f64| w / 2.0 + (e - cx) * k;
    let y = |n: f64| ts + ph / 2.0 - (n - cy) * k;
    kv.persegi(0.0, 0.0, w, h, hex("#f4f6f1"));
    kv.klip(0.0, ts, w, ph);
    // relief berbayang berwarna elevasi
    if o.c("flxltp") && !d.tin.is_empty() {
        let (mut z0, mut z1) = (f64::MAX, f64::MIN);
        for s in &d.tin {
            for &z in &s.z {
                z0 = z0.min(z);
                z1 = z1.max(z);
            }
        }
        let dz = if z1 > z0 { z1 - z0 } else { 1.0 };
        let ramp = [(0.0, [214.0, 226.0, 196.0]), (0.5, [230.0, 220.0, 180.0]), (1.0, [196.0, 168.0, 128.0])];
        let warna = |t: f64| {
            let i = if t > ramp[1].0 { 1 } else { 0 };
            let (a, aa) = ramp[i];
            let (bb, b2) = ramp[i + 1];
            let f = ((t - a) / (bb - a)).clamp(0.0, 1.0);
            [0, 1, 2].map(|j| aa[j] + (b2[j] - aa[j]) * f)
        };
        for s in &d.tin {
            for t in (0..s.t.len()).step_by(3) {
                let (a, bb, c) = (s.t[t] as usize, s.t[t + 1] as usize, s.t[t + 2] as usize);
                let p = [[x(s.x[a]), y(s.y[a])], [x(s.x[bb]), y(s.y[bb])], [x(s.x[c]), y(s.y[c])]];
                if p.iter().all(|q| q[0] < 0.0) || p.iter().all(|q| q[0] > w) || p.iter().all(|q| q[1] < ts) || p.iter().all(|q| q[1] > h) {
                    continue;
                }
                let (ux, uy, uz) = (s.x[bb] - s.x[a], s.y[bb] - s.y[a], s.z[bb] - s.z[a]);
                let (vx, vy, vz) = (s.x[c] - s.x[a], s.y[c] - s.y[a], s.z[c] - s.z[a]);
                let (mut nx, mut ny, mut nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
                let nl = { let l = (nx * nx + ny * ny + nz * nz).sqrt(); if l == 0.0 { 1.0 } else { l } };
                if nz < 0.0 {
                    nx = -nx;
                    ny = -ny;
                    nz = -nz;
                }
                let sh = (0.35 + 0.9 * ((-nx * 0.5 + ny * 0.5 + nz * 0.707) / nl)).clamp(0.35, 1.15);
                let col = warna(((s.z[a] + s.z[bb] + s.z[c]) / 3.0 - z0) / dz).map(|v| (v * sh).min(255.0).round() as u8);
                let c4 = [col[0], col[1], col[2], 255];
                kv.poligon(&[p.to_vec()], Some(c4), Some(&Pena2::new(0.6, c4)));
            }
        }
    }
    let mut topo = false;
    if o.on("kont") {
        let ki = o.ki();
        let seg = kontur(&d.tin, ki);
        if !seg.is_empty() {
            topo = true;
            let st = seg.len().div_ceil(400000).max(1);
            let s: Vec<[f64; 4]> = seg.iter().step_by(st).filter(|s| ((s[4] / ki).round() as i64).rem_euclid(5) == 0).map(|s| [x(s[0]), y(s[1]), x(s[2]), y(s[3])]).collect();
            kv.ruas(&s, &Pena2::new(0.7 * u, rgba(150, 115, 75, 0.75)));
        }
    }
    if !topo {
        let st = d.topo_str.len().div_ceil(3000).max(1);
        let pn = Pena2::new(0.6 * u, rgba(110, 110, 110, 0.7));
        for l in d.topo_str.iter().step_by(st) {
            if l.len() >= 2 {
                kv.garis(&l.iter().map(|q| [x(q[0]), y(q[1])]).collect::<Vec<_>>(), &pn);
            }
        }
    }
    if o.on("pit") {
        let pn = Pena2::new(0.9 * u, hex("#1c7ed6"));
        for l in &d.pit {
            kv.garis(&l.iter().map(|q| [x(q[0]), y(q[1])]).collect::<Vec<_>>(), &pn);
        }
    }
    for f in &d.fitur {
        if f.pts.len() < 2 {
            continue;
        }
        let p: Vec<[f64; 2]> = f.pts.iter().map(|q| [x(q[0]), y(q[1])]).collect();
        if f.k == "pol" {
            if !o.on("pol") {
                continue;
            }
            let mut r = vec![p];
            r.extend(f.hol.iter().map(|h2| h2.iter().map(|q| [x(q[0]), y(q[1])]).collect::<Vec<_>>()));
            kv.poligon(&r, Some(ahex(f.col, f.op * 0.25 / 0.35)), Some(&Pena2::new(0.9 * u, f.col)));
        } else if ["kon", "sl", "vein"].contains(&f.k.as_str()) && o.on(&f.k) {
            kv.garis(&p, &Pena2::new(if f.k == "vein" { 1.6 } else { 1.1 } * u, f.col));
        }
    }
    if o.on("pf") {
        let st = d.pf.len().div_ceil(4000).max(1);
        for q in d.pf.iter().step_by(st) {
            kv.persegi(x(q.e) - 0.7 * u, y(q.n) - 0.7 * u, 1.4 * u, 1.4 * u, hex("#6b7280"));
        }
    }
    let st = d.bor.len().div_ceil(6000).max(1);
    for hb in d.bor.iter().step_by(st) {
        if let Some(q) = hb.pts.first() {
            kv.lingkaran(x(q[0]), y(q[1]), 1.3 * u, Some(hex("#1b2a4e")), None);
        }
    }
    kv.lepas();
    // tanda koordinat
    {
        let span = (ex[1] - ex[0]) / 2.5;
        let p10 = 10f64.powf(span.log10().floor());
        let s = [1.0, 2.0, 5.0, 10.0].iter().map(|q| q * p10).find(|v| *v >= span).unwrap_or(10.0 * p10);
        let fs = (9.0 * u).round();
        let g = Gaya::new(fs, hex("#333")).halo(3.0 * u, hex("#f4f6f1"));
        let mut gg = (ex[0] / s).ceil() * s;
        while gg <= ex[1] {
            let px2 = x(gg);
            if px2 >= 24.0 * u && px2 <= w - 24.0 * u {
                kv.garis(&[[px2, h], [px2, h - 6.0 * u]], &Pena2::new(u, hex("#111")));
                let t = fmt_id(gg);
                let tw = lebar_teks(&t, fs, false);
                kv.teks(&t, px2 - tw / 2.0, h - 8.0 * u, &g);
            }
            gg += s;
        }
        let mut gg = (ex[2] / s).ceil() * s;
        while gg <= ex[3] {
            let py2 = y(gg);
            if py2 >= ts + 12.0 * u && py2 <= h - 22.0 * u {
                kv.garis(&[[0.0, py2], [6.0 * u, py2]], &Pena2::new(u, hex("#111")));
                kv.teks(&fmt_id(gg), 8.0 * u, py2 + 3.0 * u, &g);
            }
            gg += s;
        }
    }
    strip(&mut kv, 0.0, 0.0, w, ts, &format!("INSET LOKASI · 1 : {}", flx_den(1000.0 * (wp / mm_w) / k, 1)), hex("#1b2a4e"), u);
    // kotak merah area lembar
    kv.klip(0.0, ts, w, ph);
    let (rx, ry, rw, rh) = (x(view[0]), y(view[3]), (view[1] - view[0]) * k, (view[3] - view[2]) * k);
    let pn = Pena2::new(2.0 * u, hex("#c62828"));
    if rw < 7.0 * u && rh < 7.0 * u {
        kv.lingkaran(rx + rw / 2.0, ry + rh / 2.0, 5.0 * u, Some(rgba(211, 47, 47, 0.14)), Some(&pn));
    } else {
        kv.persegi(rx, ry, rw, rh, rgba(211, 47, 47, 0.14));
        kv.bingkai(rx, ry, rw, rh, &pn);
    }
    kv.lepas();
    kv
}

/// `flxLegK`: 0 Geologi, 1 Struktur, 2 Bor & sampel, 3 Dasar peta
fn leg_k(it: &Leg) -> u8 {
    let s = it.teks();
    match it {
        Leg::P(..) => 0,
        Leg::Img(_) => 3,
        _ if s.starts_with("String topografi") || s.starts_with("Kontur topografi") || s.starts_with("Desain pit") => 3,
        Leg::O(..) | Leg::T(..) => 2,
        _ if s.starts_with("Jejak bor") || s.starts_with("Channel sampling") => 2,
        _ => 1,
    }
}
/// `flxLegGrup`
pub fn leg_grup(leg: &[Leg]) -> Vec<Leg> {
    let i = leg.iter().position(|q| matches!(q, Leg::H(_)));
    let (a, bb) = match i {
        Some(i) => (&leg[..i], &leg[i..]),
        None => (leg, &leg[leg.len()..]),
    };
    let mut out = vec![];
    for (k, n) in ["Geologi", "Struktur", "Bor & sampel", "Dasar peta"].iter().enumerate() {
        let g: Vec<&Leg> = a.iter().filter(|q| leg_k(q) == k as u8).collect();
        if !g.is_empty() {
            out.push(Leg::H(n.to_string()));
            out.extend(g.into_iter().cloned());
        }
    }
    out.extend(bb.iter().cloned());
    out
}

/// bungkus teks legenda: pecah sesudah spasi, "·", "(", "/", ","; maks 3 baris
fn baris_leg(s: &str, maks: f64, fs: f64) -> Vec<String> {
    let mut ws: Vec<String> = vec![];
    let mut cur = String::new();
    for ch in s.chars() {
        cur.push(ch);
        if ch.is_whitespace() || "·(/,".contains(ch) {
            ws.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        ws.push(cur);
    }
    let mut ln: Vec<String> = vec![];
    let mut cur = String::new();
    for wd in ws {
        if !cur.is_empty() && lebar_teks(&(cur.clone() + &wd), fs, false) > maks {
            ln.push(cur);
            cur = wd.trim_start().to_string();
        } else {
            cur += &wd;
        }
    }
    if !cur.is_empty() {
        ln.push(cur);
    }
    if ln.len() > 3 {
        ln.truncate(3);
        ln[2] = ln[2].trim_end().to_string() + "…";
    }
    ln.into_iter().map(|t| crate::kanvas::pangkas(t.trim(), fs, false, maks)).collect()
}

/// `flxLegenda`: mengembalikan true bila terpotong
fn legenda(kv: &mut Kanvas, r: [f64; 4], u: f64, leg: &[Leg], coba: &[(usize, f64)]) -> bool {
    let [lx, ly, w, h] = r;
    let its = leg_grup(leg);
    let (y0, y1) = (ly + 52.0 * u, ly + h - 8.0 * u);
    kv.teks("LEGENDA", lx + 14.0 * u, ly + 28.0 * u, &gaya(17.0 * u, true, hex("#111")));
    struct Bt {
        i: usize,
        ln: Vec<String>,
        cx: f64,
        yy: f64,
        hd: bool,
    }
    let susun = |cols: usize, f: f64| {
        let k = u * f;
        let cw = w / cols as f64;
        let mw2 = cw - 64.0 * k;
        let fs = (13.0 * k).round();
        let (mut c, mut yy, mut pot) = (0usize, y0, false);
        let mut out = vec![];
        for (i, it) in its.iter().enumerate() {
            let hd = matches!(it, Leg::H(_));
            let ln = if hd { vec![it.teks().to_string()] } else { baris_leg(it.teks(), mw2, fs) };
            let hh = if hd { 22.0 * k } else { 24.0 * k + (ln.len() as f64 - 1.0) * 15.0 * k };
            let perlu = if hd && i + 1 < its.len() { hh + 24.0 * k } else { hh };
            if yy + perlu - 10.0 * k > y1 && yy > y0 {
                c += 1;
                yy = y0;
            }
            if c >= cols || yy + hh - 10.0 * k > y1 {
                pot = true;
                break;
            }
            out.push(Bt { i, ln, cx: lx + c as f64 * cw, yy, hd });
            yy += hh;
        }
        (out, pot, k)
    };
    let mut l = susun(coba[0].0, coba[0].1);
    for &(cols, f) in coba {
        l = susun(cols, f);
        if !l.1 {
            break;
        }
    }
    let (out, pot, k) = l;
    for b in out {
        let it = &its[b.i];
        let (cx, yy) = (b.cx, b.yy);
        if b.hd {
            kv.teks(&it.teks().to_uppercase(), cx + 14.0 * k, yy, &gaya(12.5 * k, true, hex("#111")));
            continue;
        }
        match it {
            Leg::L(_, c, lw) => kv.garis(&[[cx + 14.0 * k, yy - 5.0 * k], [cx + 46.0 * k, yy - 5.0 * k]], &Pena2::new(if *lw > 0.0 { *lw } else { 1.5 } * k, *c)),
            Leg::P(_, c) | Leg::C(_, c) => {
                let isi = if matches!(it, Leg::P(..)) { ahex(*c, 0x59 as f64 / 255.0) } else { *c };
                kv.persegi(cx + 16.0 * k, yy - 13.0 * k, 28.0 * k, 15.0 * k, isi);
                kv.bingkai(cx + 16.0 * k, yy - 13.0 * k, 28.0 * k, 15.0 * k, &Pena2::new(1.5 * k, *c));
            }
            Leg::O(_, c) => kv.lingkaran(cx + 30.0 * k, yy - 5.0 * k, 5.0 * k, Some(*c), Some(&Pena2::new(k, hex("#111")))),
            Leg::T(_, c) => kv.poligon(&[vec![[cx + 30.0 * k, yy - 12.0 * k], [cx + 36.0 * k, yy - k], [cx + 24.0 * k, yy - k]]], Some(*c), Some(&Pena2::new(k, hex("#111")))),
            Leg::G(s, c, kat) => glyph(kv, cx + 30.0 * k, yy - 5.0 * k, s.trim_start_matches("Struktur: "), kat, 60.0, 90.0, *c, k * 1.1, false),
            Leg::Img(_) => {
                // gradasi hijau → coklat (diskret)
                let n = 14;
                for i in 0..n {
                    let t = i as f64 / (n - 1) as f64;
                    let c = [(0x7c as f64 + (0xa1 - 0x7c) as f64 * t) as u8, (0xb3 as f64 + (0x88 as f64 - 0xb3 as f64) * t) as u8, (0x42 as f64 + (0x7f - 0x42) as f64 * t) as u8, 255];
                    kv.persegi(cx + 16.0 * k + 28.0 * k * i as f64 / n as f64, yy - 13.0 * k, 28.0 * k / n as f64 + 0.5, 15.0 * k, c);
                }
            }
            Leg::H(_) => {}
        }
        for (i, t) in b.ln.iter().enumerate() {
            kv.teks(t, cx + 56.0 * k, yy + i as f64 * 15.0 * k, &gaya(13.0 * k, false, hex("#111")));
        }
    }
    if pot {
        kv.teks("… (legenda terpotong)", lx + 14.0 * u, ly + h - 4.0 * u, &gaya(11.0 * k, false, hex("#555")));
    }
    pot
}

/// `flxJudul`
fn judul(kv: &mut Kanvas, r: [f64; 4], u: f64, o: &Opsi, logo: Option<&(Vec<u8>, u32, u32)>) {
    let [x0, y0, w, h] = r;
    let pad = 12.0 * u;
    let lebar = w > 3.0 * h;
    let co: Vec<String> = [o.t("flxco"), o.t("flxpr")].into_iter().filter(|s| !s.is_empty()).collect();
    let co = co.join(" · ");
    let (mut tx, mut tw, mut yy) = (x0 + pad, w - 2.0 * pad, y0 + pad);
    if let Some((px_, iw, ih)) = logo {
        let (iw, ih) = (*iw as f64, *ih as f64);
        if lebar {
            let bh = h - 2.0 * pad;
            let bw = (bh * 1.4).min(w * 0.2);
            let s = (bw / iw).min(bh / ih);
            kv.gambar(px_, iw as u32, ih as u32, Affine::translate((x0 + pad, y0 + pad + (bh - ih * s) / 2.0)) * Affine::scale(s), 1.0);
            tx += iw * s + pad;
            tw -= iw * s + pad;
        } else {
            let bh = (46.0 * u).min(h * 0.36);
            let s = (w * 0.4 / iw).min(bh / ih);
            kv.gambar(px_, iw as u32, ih as u32, Affine::translate((x0 + pad, yy)) * Affine::scale(s), 1.0);
            if !co.is_empty() {
                let (t, f) = fit(&co.to_uppercase(), tw - iw * s - pad, 11.0, true, u, 8.0);
                kv.teks(&t, x0 + pad + iw * s + pad, yy + bh / 2.0 + 4.0 * u, &Gaya::new(f, hex("#444")).tebal(true));
            }
            yy += bh + 4.0 * u;
        }
    }
    if !co.is_empty() && (logo.is_none() || lebar) {
        let (t, f) = fit(&co.to_uppercase(), tw, 11.0, true, u, 8.0);
        kv.teks(&t, tx, yy + 11.0 * u, &Gaya::new(f, hex("#444")).tebal(true));
        yy += 18.0 * u;
    }
    yy += 26.0 * u;
    let jd = { let t = o.t("flt"); if t.is_empty() { "Peta Pemetaan Lapangan".to_string() } else { t } };
    let (t, f) = fit(&jd, tw, 23.0, true, u, 12.0);
    kv.teks(&t, tx, yy, &Gaya::new(f, hex("#111")).tebal(true));
    let sb = o.t("flsub");
    if !sb.is_empty() && yy + 20.0 * u <= y0 + h - 6.0 * u {
        yy += 20.0 * u;
        let (t, f) = fit(&sb, tw, 14.0, false, u, 10.0);
        kv.teks(&t, tx, yy, &Gaya::new(f, hex("#111")));
    }
}

fn skala_baris(o: &Opsi, d: &Data) -> Vec<String> {
    let mut r = vec![];
    if o.on("kont") && !d.tin.is_empty() {
        r.push(format!("Kontur tiap {} m", fmt2(o.ki())));
    }
    let cs = o.t("flxcs");
    r.push(format!("Sistem koordinat: {}", if cs.is_empty() { "sesuai data proyek (Easting / Northing)".to_string() } else { cs }));
    let sr = o.t("flxsr");
    if !sr.is_empty() {
        r.push(format!("Sumber data: {sr}"));
    }
    let p = o.kertas();
    r.push(format!("Kertas {}{} · Ore Works", &p[..2], if p.ends_with('L') { " lanskap" } else { " potret" }));
    r
}
fn skala_h(o: &Opsi, d: &Data, u: f64) -> f64 {
    (12.0 + if o.c("flxnor") { 106.0 } else { 42.0 } + if o.c("flxbar") { 44.0 } else { 0.0 } + skala_baris(o, d).len() as f64 * 15.0 + 6.0) * u
}
/// `flxSkala`: arah utara, skala, batang skala, keterangan
fn skala(kv: &mut Kanvas, r: [f64; 4], u: f64, o: &Opsi, d: &Data, den: f64, vk: f64) {
    let [x0, y0, w, h] = r;
    let pad = 12.0 * u;
    let xc = x0 + w / 2.0;
    let mut yy = y0 + pad;
    if o.c("flxnor") {
        let (nx, ny) = (xc, yy + 26.0 * u);
        kv.poligon(&[vec![[nx, ny - 26.0 * u], [nx + 11.0 * u, ny + 14.0 * u], [nx, ny + 6.0 * u]]], Some(hex("#111")), None);
        kv.poligon(&[vec![[nx, ny - 26.0 * u], [nx - 11.0 * u, ny + 14.0 * u], [nx, ny + 6.0 * u]]], None, Some(&Pena2::new(1.2 * u, hex("#111"))));
        kv.teks("U", nx, ny + 30.0 * u, &gaya(14.0 * u, true, hex("#111")).rata(RataH::Tengah, RataV::Dasar));
        yy += 64.0 * u;
    }
    kv.teks("SKALA", xc, yy + 10.0 * u, &gaya(10.0 * u, true, hex("#444")).rata(RataH::Tengah, RataV::Dasar));
    let st = format!("1 : {}", if o.n("flsk") > 0.0 { fmt_id(den) } else { flx_den(den, 1) });
    let (t, f) = fit(&st, w - 2.0 * pad, 22.0, true, u, 12.0);
    kv.teks(&t, xc, yy + 34.0 * u, &Gaya::new(f, hex("#111")).tebal(true).rata(RataH::Tengah, RataV::Dasar));
    yy += 42.0 * u;
    if o.c("flxbar") {
        let av = (w - 2.0 * pad - 16.0 * u) / vk;
        let mut bar = 0.0;
        for e in -2..7 {
            for q in [1.0, 2.0, 5.0] {
                let b2 = q * 10f64.powi(e);
                if b2 <= av {
                    bar = b2;
                }
            }
        }
        if bar > 0.0 {
            let bp = bar * vk;
            let (bx, by) = (x0 + (w - bp) / 2.0, yy + 12.0 * u);
            kv.persegi(bx, by, bp, 8.0 * u, [255; 4]);
            for q in 0..4 {
                kv.persegi(bx + q as f64 * bp / 4.0, by + if q % 2 == 1 { 4.0 * u } else { 0.0 }, bp / 4.0, 4.0 * u, hex("#111"));
            }
            kv.bingkai(bx, by, bp, 8.0 * u, &Pena2::new(u, hex("#111")));
            let g = gaya(11.0 * u, false, hex("#111")).rata(RataH::Tengah, RataV::Dasar);
            kv.teks("0", bx, by - 4.0 * u, &g);
            kv.teks(&fmt2(bar / 2.0), bx + bp / 2.0, by - 4.0 * u, &g);
            kv.teks(&fmt2(bar), bx + bp, by - 4.0 * u, &g);
            kv.teks("meter", bx + bp / 2.0, by + 20.0 * u, &g);
        }
        yy += 44.0 * u;
    }
    for t in skala_baris(o, d) {
        if yy + 11.0 * u > y0 + h - 4.0 * u {
            break;
        }
        let (s, f) = fit(&t, w - 2.0 * pad, 11.0, false, u, 8.0);
        kv.teks(&s, x0 + w / 2.0, yy + 11.0 * u, &Gaya::new(f, hex("#333")).rata(RataH::Tengah, RataV::Dasar));
        yy += 15.0 * u;
    }
}
/// `flxTtd`: kotak tanda tangan
fn ttd(kv: &mut Kanvas, r: [f64; 4], u: f64, o: &Opsi, d: &Data) {
    let [x0, y0, w, h] = r;
    let tgl = { let t = o.t("flxdt"); if t.is_empty() { d.hari_ini.clone() } else { t } };
    let rows = [("Dibuat", o.t("fla"), "No. lembar", o.t("flxno")), ("Diperiksa", o.t("flxck"), "Revisi", o.t("flxrv")), ("Disetujui", o.t("flxap"), "Tanggal", tgl)];
    let rh = h / 3.0;
    let cw = w * 0.56;
    let xm = x0 + cw;
    let pn = Pena2::new(u, hex("#111"));
    kv.garis(&[[xm, y0], [xm, y0 + h]], &pn);
    for i in 1..3 {
        kv.garis(&[[x0, y0 + i as f64 * rh], [x0 + w, y0 + i as f64 * rh]], &pn);
    }
    for (i, q) in rows.iter().enumerate() {
        let ry = y0 + i as f64 * rh;
        for (cx0, cwid, lb, val) in [(x0, cw, q.0, &q.1), (xm, w - cw, q.2, &q.3)] {
            kv.teks(&lb.to_uppercase(), cx0 + 8.0 * u, ry + (14.0 * u).min(rh * 0.36), &gaya(9.0 * u, true, hex("#555")));
            if !val.is_empty() {
                let (t, f) = fit(val, cwid - 16.0 * u, 13.5, true, u, 8.0);
                kv.teks(&t, cx0 + 8.0 * u, ry + (rh - 8.0 * u).min(rh * 0.8), &Gaya::new(f, hex("#111")).tebal(true));
            }
        }
    }
}

/// posisi elemen yang bisa diseret (`PS`)
fn posisi(o: &Opsi, hit: &mut Vec<Hit>, id: &str, dx: f64, dy: f64, w: f64, h: f64, g: [f64; 4]) -> (f64, f64) {
    let [m, mw, mh, _] = g;
    let (mut px2, mut py2) = match o.pos.get(id) {
        Some(p) => (m + p[0] * mw, m + p[1] * mh),
        None => (dx, dy),
    };
    px2 = px2.min(m + mw - w).max(m);
    py2 = py2.min(m + mh - h).max(m);
    hit.push(Hit { id: id.into(), x: px2, y: py2, w, h });
    (px2, py2)
}

/// Render lembar layout peta. `v` = pandangan (None = pas ke data), `k0` = skala "pas" awal (untuk label kontur).
pub fn render(o: &Opsi, d: &Data, v: Option<Pandang>, k0: Option<f64>) -> Lembar {
    let (wp_, hp_, mm_w, _mm_h) = kertas(o.kertas());
    let (wp, hp) = (wp_ as f64, hp_ as f64);
    let u = wp.max(hp) / 1754.0;
    let m = (40.0 * u).round();
    let pot = hp > wp;
    let tb = if pot { (hp * 0.21).round() } else { 0.0 };
    let lw = if pot { 0.0 } else { (wp * 0.2).round() };
    let mw = if pot { wp - 2.0 * m } else { wp - 2.0 * m - lw - 16.0 * u };
    let mh = if pot { hp - 2.0 * m - tb - 16.0 * u } else { hp - 2.0 * m };
    let (mut v, mut k0) = match (v, k0) {
        (Some(v), Some(k)) => (v, k),
        _ => {
            let e = cakupan(d, o);
            let k = (mw / (e[1] - e[0])).min(mh / (e[3] - e[2]));
            (Pandang { cx: (e[0] + e[1]) / 2.0, cy: (e[2] + e[3]) / 2.0, k }, k)
        }
    };
    if !(k0 > 0.0) {
        k0 = v.k;
    }
    let den0 = o.n("flsk");
    if den0 > 0.0 {
        v.k = 1000.0 * (wp / mm_w) / den0;
    }
    let b = Bingkai { m, mw, mh, u, v };
    let mut kv = Kanvas::new(wp_, hp_);
    let leg = lapisan(&mut kv, o, d, &b, k0, None);
    if o.on("grid") {
        grid(&mut kv, o, &b);
    }
    kv.bingkai(m / 2.0, m / 2.0, wp - m, hp - m, &Pena2::new(3.0 * u, hex("#111")));
    let geo = [m, mw, mh, u];
    let mut hit: Vec<Hit> = vec![];
    // inset detail
    let ts = (20.0 * u).round();
    let view = [v.cx - mw / 2.0 / v.k, v.cx + mw / 2.0 / v.k, v.cy - mh / 2.0 / v.k, v.cy + mh / 2.0 / v.k];
    let den = 1000.0 * (wp / mm_w) / v.k;
    kv.klip(m, m, mw, mh);
    let f0 = { let x = o.n("flxdf"); if x > 0.0 { x } else { 2.0 } };
    for (i, dt) in o.det.iter().enumerate() {
        let (bw, bh) = ((dt[1] - dt[0]) * v.k, (dt[3] - dt[2]) * v.k);
        if !(bw > 2.0 && bh > 2.0) {
            continue;
        }
        let f = f0.min(0.42 * mw / bw).min((0.45 * mh - ts) / bh).max(1.0);
        let (w, h) = ((bw * f).round(), (bh * f).round());
        let hh = h + ts;
        let dx = if i == 1 { m + mw - w - 12.0 * u } else { m + 12.0 * u };
        let dy = if i == 0 { m + 12.0 * u } else if i == 1 { m + mh - hh - 12.0 * u } else { m + mh - hh - 84.0 * u };
        let (px2, py2) = posisi(o, &mut hit, &format!("det{i}"), dx, dy, w, hh, geo);
        let (bx, by) = (b.x(dt[0]), b.y(dt[3]));
        let col = hex("#4a148c");
        let pn = Pena2::new(u, col).putus(&[4.0 * u, 4.0 * u]);
        let gr: [[f64; 4]; 2] = if px2 + w <= bx {
            [[bx, by, px2 + w, py2], [bx, by + bh, px2 + w, py2 + hh]]
        } else if px2 >= bx + bw {
            [[bx + bw, by, px2, py2], [bx + bw, by + bh, px2, py2 + hh]]
        } else if py2 + hh <= by {
            [[bx, by, px2, py2 + hh], [bx + bw, by, px2 + w, py2 + hh]]
        } else {
            [[bx, by + bh, px2, py2], [bx + bw, by + bh, px2 + w, py2]]
        };
        kv.ruas(&gr, &pn);
        kv.bingkai(bx, by, bw, bh, &Pena2::new(2.2 * u, col));
        kv.teks(&format!("Detail {}", i + 1), bx + 4.0 * u, by - 5.0 * u, &gaya(12.0 * u, true, col).halo(3.0 * u, [255; 4]));
        let sv = Pandang { cx: (dt[0] + dt[1]) / 2.0, cy: (dt[2] + dt[3]) / 2.0, k: v.k * f };
        let mut sk = Kanvas::new(w as u32, h as u32);
        let sb = Bingkai { m: 0.0, mw: w, mh: h, u, v: sv };
        lapisan(&mut sk, o, d, &sb, k0, Some(o.c("flxdid")));
        kv.persegi(px2, py2, w, hh, [255; 4]);
        kv.tempel(sk, px2, py2 + ts);
        strip(&mut kv, px2, py2, w, ts, &format!("DETAIL {} · 1 : {} ({}×)", i + 1, flx_den(den / f, 1), fmt2((f * 10.0).round() / 10.0)), col, u);
        kv.bingkai(px2, py2, w, hh, &Pena2::new(2.2 * u, col));
    }
    let lok = o.c("flxlok");
    let dock = o.s("flxlokp") != "map";
    if lok && !dock {
        let w = (mw * 0.27).round();
        let h = (w * 0.74).round() + ts;
        let (px2, py2) = posisi(o, &mut hit, "lok", m + mw - w - 12.0 * u, m + 112.0 * u, w, h, geo);
        let ik = inset_lokasi(o, d, w, h, u, view, wp, mm_w);
        kv.tempel(ik, px2, py2);
        kv.bingkai(px2, py2, w, h, &Pena2::new(1.5 * u, hex("#111")));
    }
    kv.lepas();
    kv.bingkai(m, m, mw, mh, &Pena2::new(1.5 * u, hex("#111")));
    // panel keterangan
    let uu = if pot { hp / 1754.0 } else { u };
    let mut blok: BTreeMap<&str, [f64; 4]> = BTreeMap::new();
    let luar;
    if !pot {
        let x0 = m + mw + 16.0 * u;
        let (hj, ht, hs) = ((118.0 * uu).round(), (108.0 * uu).round(), skala_h(o, d, uu).round());
        let hi = if lok && dock { ((lw * 0.74).round() + ts).min((mh * 0.2).round()) } else { 0.0 };
        let mut y = m;
        blok.insert("judul", [x0, y, lw, hj]);
        y += hj;
        if hi > 0.0 {
            blok.insert("inset", [x0, y, lw, hi]);
            y += hi;
        }
        let hl = mh - hj - hi - hs - ht;
        blok.insert("leg", [x0, y, lw, hl]);
        y += hl;
        blok.insert("skala", [x0, y, lw, hs]);
        y += hs;
        blok.insert("ttd", [x0, y, lw, ht]);
        luar = [x0, m, lw, mh];
    } else {
        let (x0, y0) = (m, m + mh + 16.0 * u);
        let ht = (108.0 * uu).round();
        let h1 = tb - ht;
        let ws = (mw * 0.24).round();
        let wi = if lok && dock { (mw * 0.24).round().min(((h1 - ts) / 0.74).round()) } else { 0.0 };
        let wl = mw - ws - wi;
        blok.insert("leg", [x0, y0, wl, h1]);
        blok.insert("skala", [x0 + wl, y0, ws, h1]);
        if wi > 0.0 {
            blok.insert("inset", [x0 + wl + ws, y0, wi, h1]);
        }
        blok.insert("judul", [x0, y0 + h1, wl, ht]);
        blok.insert("ttd", [x0 + wl, y0 + h1, mw - wl, ht]);
        luar = [x0, y0, mw, tb];
    }
    kv.persegi(luar[0], luar[1], luar[2], luar[3], [255; 4]);
    if let Some(r) = blok.get("inset") {
        let ik = inset_lokasi(o, d, r[2].round(), r[3].round(), u, view, wp, mm_w);
        kv.tempel(ik, r[0], r[1]);
    }
    judul(&mut kv, blok["judul"], uu, o, d.logo.as_ref());
    let coba: &[(usize, f64)] = if pot { &[(2, 1.0), (2, 0.9), (3, 0.9), (3, 0.8), (3, 0.72)] } else { &[(1, 1.0), (1, 0.9), (1, 0.8), (1, 0.72)] };
    let leg_pot = legenda(&mut kv, blok["leg"], uu, &leg, coba);
    skala(&mut kv, blok["skala"], uu, o, d, den, v.k);
    ttd(&mut kv, blok["ttd"], uu, o, d);
    for k in ["judul", "inset", "leg", "skala", "ttd"] {
        if let Some(r) = blok.get(k) {
            kv.bingkai(r[0], r[1], r[2], r[3], &Pena2::new(u, hex("#111")));
        }
    }
    kv.bingkai(luar[0], luar[1], luar[2], luar[3], &Pena2::new(1.5 * u, hex("#111")));
    Lembar { rgba: kv.selesai(), w: wp_, h: hp_, v, k0, geo, hit, leg, leg_pot }
}

/// nama berkas ekspor (`(flt||'Peta').replace(/[^\w-]+/g,'_')`)
pub fn nama_berkas(o: &Opsi, tanggal: &str, ext: &str) -> String {
    let t = { let t = o.s("flt"); if t.is_empty() { "Peta" } else { t } };
    let mut s = String::new();
    let mut ganti = false;
    for ch in t.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            s.push(ch);
            ganti = false;
        } else if !ganti {
            s.push('_');
            ganti = true;
        }
    }
    format!("{s}_{tanggal}.{ext}")
}

#[cfg(test)]
mod uji {
    use super::*;

    fn data_uji() -> Data {
        // bukit sintetis 200×200 m, puncak 100 m di (1000, 2000)
        let (mut x, mut y, mut z, mut t) = (vec![], vec![], vec![], vec![]);
        let n = 21;
        for j in 0..n {
            for i in 0..n {
                let (e, nn) = (900.0 + i as f64 * 10.0, 1900.0 + j as f64 * 10.0);
                x.push(e);
                y.push(nn);
                z.push(100.0 - ((e - 1000.0).powi(2) + (nn - 2000.0).powi(2)).sqrt() * 0.5);
            }
        }
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let a = (j * n + i) as u32;
                t.extend([a, a + 1, a + n as u32, a + 1, a + n as u32 + 1, a + n as u32]);
            }
        }
        let f = |k: &str, pts: Vec<[f64; 3]>| FiturP {
            k: k.into(), nm: format!("{k}-1"), pts, hol: vec![], col: hex(crate::lapangan::fmk(k).2), op: 0.35, kode: if k == "pol" { "AND".into() } else { String::new() }, tipe: String::new(), jenis: String::new(), dip: 60.0, dd: 90.0, tebal: "1.2".into(), sid: "S1".into(), au: Some(2.0), au_col: Some(hex("#e53935")), iv: vec![],
        };
        Data {
            origin: [1000.0, 2000.0],
            tin: vec![TinP { x, y, z, t }],
            fitur: vec![
                f("pol", vec![[950.0, 1950.0, 0.0], [1050.0, 1950.0, 0.0], [1050.0, 2050.0, 0.0], [950.0, 2050.0, 0.0]]),
                f("vein", vec![[940.0, 1960.0, 80.0], [1060.0, 2040.0, 80.0]]),
                f("grab", vec![[1010.0, 2010.0, 95.0]]),
            ],
            bor: vec![BorP { id: "GX01".into(), pts: vec![[1000.0, 2000.0], [1005.0, 2000.0], [1010.0, 2000.0]], seg: vec![Some(hex("#e53935")), None], collar: hex("#1971c2") }],
            bor_kelas: vec![("Jejak bor · Au < 0,1 / tanpa assay".into(), ABU), ("Jejak bor · Au ≥ 0,5".into(), hex("#e53935"))],
            au_kunci: Some("Au".into()),
            au_kelas: vec![("< 0,4".into(), hex("#5c6bc0")), ("≥ 3".into(), hex("#c2185b"))],
            stp: vec![StpP { e: 1020.0, n: 1980.0, jenis: "Sesar".into(), kat: "geologi".into(), dip: 70.0, dd: 120.0, col: hex("#d32f2f") }],
            bidang: vec![BidangP { nm: "F1".into(), col: hex("#7b1fa2"), usulan: false, e: 1000.0, n: 2000.0, z: 100.0, strike: 0.0, dip: 80.0, l: 200.0, h: 200.0 }],
            wf: vec![WfP { nm: "Vein A".into(), col: hex("#ff7f00"), v: vec![[980.0, 1950.0, 120.0], [1020.0, 1950.0, 120.0], [980.0, 2050.0, 50.0], [1020.0, 2050.0, 50.0]], t: vec![0, 1, 2, 1, 3, 2] }],
            hari_ini: "22/12/2026".into(),
            ..Default::default()
        }
    }

    #[test]
    fn opsi_json_pulang_pergi() {
        let mut o = Opsi::default();
        o.v.insert("flt".into(), "Peta uji".into());
        o.k.insert("bor".into(), true);
        o.pos.insert("det0".into(), [0.1, 0.2]);
        o.det.push([1.0, 2.0, 3.0, 4.0]);
        let j = o.json();
        assert_eq!(Opsi::dari(&j), o);
        // kertas tak dikenal & kotak detail rusak ditolak (flxLoad)
        let o2 = Opsi::dari(&json!({"v": {"flpap": "B5"}, "det": [[1, 2, 3], [1, 2, 3, 4], [1, 2, 3, 4], [1, 2, 3, 4], [5, 6, 7, 8]]}));
        assert_eq!(o2.kertas(), "A4L");
        assert_eq!(o2.det.len(), 3);
    }

    #[test]
    fn kontur_dan_jejak() {
        let d = data_uji();
        let seg = kontur(&d.tin, 5.0);
        assert!(!seg.is_empty());
        assert!(seg.iter().all(|s| (s[4] / 5.0).fract().abs() < 1e-9));
        // bidang tegak strike 0 lewat puncak: jejaknya di sekitar E = 1000 (dip 80 → sedikit miring)
        let tr = jejak_bidang(&d.bidang[0], &d.tin);
        assert!(!tr.is_empty());
        assert!(tr.iter().all(|g| (g[0] - 1000.0).abs() < 25.0));
        // wireframe miring memotong topografi → garis tengah ada
        let it = IndeksTin::baru(&d.tin);
        assert!((it.z(1000.0, 2000.0) - 100.0).abs() < 1e-6);
        assert!(it.z(0.0, 0.0).is_nan());
        let tw = jejak_wf(&d.wf[0], &it);
        assert!(!tw.is_empty());
        assert!(!garis_tengah(&tw).is_empty());
    }

    #[test]
    fn render_lanskap_potret() {
        let d = data_uji();
        let mut o = Opsi::default();
        o.k.insert("bor".into(), true);
        o.v.insert("flt".into(), "Peta uji sintetis".into());
        o.det.push([990.0, 1010.0, 1990.0, 2010.0]);
        let l = render(&o, &d, None, None);
        assert_eq!((l.w, l.h), (1754, 1240));
        assert_eq!(l.rgba.len(), 1754 * 1240 * 4);
        // legenda memuat unsur utama
        let t: Vec<&str> = l.leg.iter().map(|x| x.teks()).collect();
        for k in ["Kontur topografi 5 m (tebal = tiap 25 m)", "Vein pick-up", "Grab sample", "Jejak bor · Au ≥ 0,5", "Collar", "Struktur: Sesar", "Au"] {
            assert!(t.contains(&k), "legenda tanpa {k}: {t:?}");
        }
        assert!(t.contains(&"Poligon: AND"));
        assert!(t.iter().any(|s| s.starts_with("F1 · 80/090")));
        assert!(t.iter().any(|s| s.starts_with("Wireframe Vein A (garis tengah")));
        if let Some(f) = std::env::var_os("OW_UJI_LAYOUT") {
            std::fs::write(f, crate::kanvas::png(&l.rgba, l.w, l.h).unwrap()).unwrap();
        }
        assert!(!l.leg_pot);
        assert_eq!(l.hit.len(), 1);
        assert_eq!(l.hit[0].id, "det0");
        // bingkai luar hitam ada di m/2
        let m = l.geo[0] as usize;
        let i = ((m / 2) * 1754 + 600) * 4;
        assert!(l.rgba[i] < 60, "garis bingkai luar");
        // potret: panel di bawah
        o.v.insert("flpap".into(), "A4P".into());
        let lp = render(&o, &d, None, None);
        assert_eq!((lp.w, lp.h), (1240, 1754));
        assert!(lp.geo[2] < lp.geo[1] * 1.3, "potret: tinggi bingkai peta dikurangi pita legenda");
        // skala tetap 1:1000 → k = 1000 * (1754/297) / 1000
        o.v.insert("flpap".into(), "A4L".into());
        o.v.insert("flsk".into(), "1000".into());
        let ls = render(&o, &d, None, None);
        assert!((ls.v.k - 1754.0 / 297.0).abs() < 1e-9);
    }

    #[test]
    fn skala_dan_nama() {
        assert_eq!(flx_den(1234.0, 1), "1.200");
        assert_eq!(flx_den(987654.0, 1), "990.000");
        assert_eq!(flx_den(f64::NAN, 1), "–");
        assert_eq!(fmt2(2.5), "2,5");
        assert_eq!(fmt2(1000.0), "1.000");
        let mut o = Opsi::default();
        o.v.insert("flt".into(), "Peta Vein · Blok A/B".into());
        assert_eq!(nama_berkas(&o, "20261222", "png"), "Peta_Vein_Blok_A_B_20261222.png");
        let g = leg_grup(&[Leg::L("Kontur topografi 5 m".into(), [0; 4], 1.0), Leg::P("Poligon: AND".into(), [0; 4]), Leg::O("Collar".into(), [0; 4]), Leg::H("Au".into()), Leg::C("< 0,4".into(), [0; 4])]);
        let t: Vec<&str> = g.iter().map(|x| x.teks()).collect();
        assert_eq!(t, ["Geologi", "Poligon: AND", "Bor & sampel", "Collar", "Dasar peta", "Kontur topografi 5 m", "Au", "< 0,4"]);
    }
}
