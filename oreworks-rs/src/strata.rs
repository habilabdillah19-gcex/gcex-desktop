//! Studio Implisit mode Stratified / Laterit (HTML Ore Works 0.30+, port Geomodeller Stratified-Laterite GC-Ex 0.21).
//! Lapisan atas → bawah dari kode log geologi; atap lapisan pertama = topografi − kedalaman kontak (atau elevasi
//! kontak); lantai tiap lapisan = atap − ketebalan (isopach, IDW) atau elevasi kontak; ekstrapolasi dibatasi jarak
//! dari bor; sesar (bidang struktur) = batas keras. Hasil: solid tertutup per lapisan + permukaan atap batuan dasar,
//! laporan volume / WMT / DMT / tebal / kadar.
//!
//! Disimpan di blok `pemodelan` kunci `strata`.
use crate::implisit::{nilai, num, num_or, teks_iv, Ctx};
use regex::Regex;
use serde_json::{json, Map, Value as J};
use std::collections::HashMap;

pub const PAL: [&str; 8] = ["#c2410c", "#a16207", "#65a30d", "#0f766e", "#1d4ed8", "#7c3aed", "#be185d", "#57534e"];

/// angka JSON gaya JS (bilangan bulat tanpa ".0")
pub fn jn(x: f64) -> J {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 9.0e15 {
        json!(x as i64)
    } else if x.is_finite() {
        json!(x)
    } else {
        J::Null
    }
}

/// satu lapisan
#[derive(Clone, Debug, PartialEq)]
pub struct Lapis {
    pub id: String,
    pub nm: String,
    pub col: String,
    pub codes: Vec<String>,
    pub dens: f64,
    pub moist: f64,
    pub vis: bool,
}

/// opsi grid (`SL.o`)
#[derive(Clone, Debug, PartialEq)]
pub struct OpsiSl {
    pub cell: f64,
    pub ext: f64,
    pub p: f64,
    pub nmax: f64,
    /// "auto" | "kontak" | "topo"
    pub top: String,
    /// "tebal" | "elev"
    pub sm: String,
    pub base: bool,
    /// id bidang struktur yang dipakai sebagai sesar
    pub fs: Vec<u64>,
    pub lain: Map<String, J>,
}

impl Default for OpsiSl {
    fn default() -> Self {
        OpsiSl { cell: 5.0, ext: 30.0, p: 2.0, nmax: 12.0, top: "auto".into(), sm: "tebal".into(), base: true, fs: Vec::new(), lain: Map::new() }
    }
}

/// isi mode strata (`SL`)
#[derive(Clone, Debug, PartialEq)]
pub struct Strata {
    pub kol: String,
    pub l: Vec<Lapis>,
    pub o: OpsiSl,
    pub els: Vec<String>,
    pub op: f64,
    pub ctc: bool,
    /// dibangun saat disimpan (dibangun ulang saat dibuka)
    pub dibangun: bool,
    /// penghitung id lapisan berikutnya (`slId`)
    pub sid: u64,
}

impl Default for Strata {
    fn default() -> Self {
        Strata { kol: String::new(), l: Vec::new(), o: OpsiSl::default(), els: Vec::new(), op: 0.6, ctc: true, dibangun: false, sid: 1 }
    }
}

impl Strata {
    /// `slBaru`
    pub fn baru(&mut self, i: usize) -> Lapis {
        let id = format!("L{}", self.sid);
        self.sid += 1;
        Lapis { id, nm: format!("Lapisan {}", i + 1), col: PAL[i % PAL.len()].into(), codes: Vec::new(), dens: 1.8, moist: 20.0, vis: true }
    }

    /// `msRestore` (blok `strata`)
    pub fn dari(j: &J) -> Strata {
        let mut s = Strata::default();
        let Some(m) = j.as_object() else { return s };
        s.kol = m.get("kol").and_then(|v| v.as_str()).unwrap_or("").into();
        if let Some(l) = m.get("L").and_then(|v| v.as_array()) {
            for x in l {
                let g = |k: &str| x.get(k);
                s.l.push(Lapis {
                    id: match g("id") {
                        Some(J::String(t)) => t.clone(),
                        Some(J::Number(n)) => n.to_string(),
                        _ => String::new(),
                    },
                    nm: g("nm").and_then(|v| v.as_str()).unwrap_or("").into(),
                    col: g("col").and_then(|v| v.as_str()).unwrap_or(PAL[0]).into(),
                    codes: g("codes").and_then(|v| v.as_array()).map(|a| a.iter().map(|c| c.as_str().map(String::from).unwrap_or_else(|| c.to_string())).collect()).unwrap_or_default(),
                    dens: num(g("dens")),
                    moist: num(g("moist")),
                    vis: !matches!(g("vis"), Some(J::Bool(false))),
                });
            }
        }
        if let Some(o) = m.get("o").and_then(|v| v.as_object()) {
            for (k, v) in o {
                match k.as_str() {
                    "cell" => s.o.cell = num(Some(v)),
                    "ext" => s.o.ext = num(Some(v)),
                    "p" => s.o.p = num(Some(v)),
                    "nmax" => s.o.nmax = num(Some(v)),
                    "top" => s.o.top = v.as_str().unwrap_or("auto").into(),
                    "sm" => s.o.sm = v.as_str().unwrap_or("tebal").into(),
                    "base" => s.o.base = v.as_bool().unwrap_or(false),
                    "fs" => s.o.fs = v.as_array().map(|a| a.iter().filter_map(|x| x.as_f64().map(|f| f as u64)).collect()).unwrap_or_default(),
                    _ => {
                        s.o.lain.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        s.els = m.get("els").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        s.op = num_or(m.get("op"), 0.6);
        s.ctc = !matches!(m.get("ctc"), Some(J::Bool(false)));
        s.dibangun = matches!(m.get("dibangun"), Some(J::Bool(true)));
        for l in &s.l {
            if let Ok(n) = l.id.get(1..).unwrap_or("").parse::<u64>() {
                if n >= s.sid {
                    s.sid = n + 1;
                }
            }
        }
        s
    }

    /// `msSave` (None bila belum ada lapisan)
    pub fn json(&self, dibangun: bool) -> Option<J> {
        if self.l.is_empty() {
            return None;
        }
        let l: Vec<J> = self
            .l
            .iter()
            .map(|l| json!({"id": l.id, "nm": l.nm, "col": l.col, "codes": l.codes, "dens": jn(l.dens), "moist": jn(l.moist), "vis": l.vis}))
            .collect();
        let mut o = Map::new();
        o.insert("cell".into(), jn(self.o.cell));
        o.insert("ext".into(), jn(self.o.ext));
        o.insert("p".into(), jn(self.o.p));
        o.insert("nmax".into(), jn(self.o.nmax));
        o.insert("top".into(), json!(self.o.top));
        o.insert("sm".into(), json!(self.o.sm));
        o.insert("base".into(), json!(self.o.base));
        o.insert("fs".into(), json!(self.o.fs));
        for (k, v) in &self.o.lain {
            o.insert(k.clone(), v.clone());
        }
        Some(json!({"kol": self.kol, "L": l, "o": o, "els": self.els, "op": jn(self.op), "ctc": self.ctc, "dibangun": dibangun}))
    }

    /// `slPreset`: lapisan baku + kode yang cocok + unsur laporan
    pub fn preset(&mut self, k: &str, cx: &Ctx, kolom_as: &[String]) -> bool {
        let Some(p) = PRESET.iter().find(|p| p.0 == k) else { return false };
        let kd: Vec<String> = if self.kol.is_empty() { Vec::new() } else { cx.kode_di(&self.kol).into_iter().map(|x| x.0).collect() };
        let n = p.2.len();
        let mut l = Vec::new();
        for (i, (nm, re, dens, moist)) in p.2.iter().enumerate() {
            let re = Regex::new(re).unwrap();
            let mut x = self.baru(i);
            x.nm = (*nm).into();
            x.dens = *dens;
            x.moist = *moist;
            x.codes = kd.iter().filter(|c| re.is_match(c)).cloned().collect();
            if !x.codes.is_empty() || i == n - 1 {
                l.push(x);
            }
        }
        for (i, x) in l.iter_mut().enumerate() {
            x.col = PAL[i % PAL.len()].into();
        }
        self.l = l;
        self.o.base = p.3;
        let re = Regex::new(p.4).unwrap();
        self.els = kolom_as.iter().filter(|e| re.is_match(e)).take(5).cloned().collect();
        if self.els.is_empty() {
            self.els = kolom_as.iter().take(3).cloned().collect();
        }
        true
    }
}

/// (kunci, judul, lapisan (nama, pola kode, densitas, kadar air), lapisan terakhir = batuan dasar, pola unsur)
pub type Preset = (&'static str, &'static str, &'static [(&'static str, &'static str, f64, f64)], bool, &'static str);

/// `SLPRE`
pub const PRESET: [Preset; 3] = [
    (
        "lat",
        "Laterit nikel",
        &[("Tanah penutup", "(?i)^(TS|TOP|SOIL|OB|RED)", 1.5, 30.0), ("Limonit", "(?i)LIM", 1.6, 35.0), ("Saprolit", "(?i)SAP", 1.65, 30.0), ("Bedrock", "(?i)BED|BRK|^BR$|FRESH|PERID|ULTRA|HARZ|DUNIT", 2.4, 5.0)],
        true,
        "(?i)^(ni|co|fe|mgo|sio2)",
    ),
    (
        "bx",
        "Bauksit",
        &[("Overburden", "(?i)^OB|OVERB|SOIL|TOP", 1.5, 25.0), ("Bauksit", "(?i)BX|BAUX", 1.9, 15.0), ("Kaolin / lempung", "(?i)KAOL|CLAY|LEMP|^CL", 1.8, 20.0), ("Batuan dasar", "(?i)BED|BRK|GRAN|FRESH|BASAL", 2.5, 3.0)],
        true,
        "(?i)^(al2o3|sio2|fe2o3|tio2|loi)",
    ),
    ("sdx", "Stratiform (sedex)", &[("Hanging wall", "(?i)^HW|HANG", 2.6, 2.0), ("Lapisan bijih", "(?i)ORE|MSU|SULF|SEDEX|^MS", 3.4, 1.0), ("Footwall", "(?i)^FW|FOOT", 2.6, 2.0)], false, "(?i)^(zn|pb|ag|cu|fe)"),
];

// ---------------- sesar ----------------

/// bidang struktur sebagai sesar: titik pusat + normal satuan
#[derive(Clone, Copy, Debug)]
pub struct Sesar {
    pub c: [f64; 3],
    pub n: [f64; 3],
}

/// bidang struktur yang tersedia (`STR`): id, titik, strike, dip, mesh
pub struct BidangSl<'a> {
    pub id: u64,
    pub nm: &'a str,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub strike: f64,
    pub dip: f64,
    pub mesh: Option<(&'a [f64], &'a [u32])>,
}

/// `slSesar`
pub fn sesar(bd: &[BidangSl], fs: &[u64]) -> Vec<Sesar> {
    let mut o = Vec::new();
    for s in bd {
        if !fs.contains(&s.id) {
            continue;
        }
        let (c, n) = match s.mesh {
            Some((v, t)) if !v.is_empty() => {
                let mut c = [0.0; 3];
                let nv = (v.len() / 3) as f64;
                for p in v.chunks(3) {
                    for k in 0..3 {
                        c[k] += p[k] / nv;
                    }
                }
                let mut n = [0.0; 3];
                for q in t.chunks(3) {
                    let (a, b, d) = (q[0] as usize * 3, q[1] as usize * 3, q[2] as usize * 3);
                    let u = [v[b] - v[a], v[b + 1] - v[a + 1], v[b + 2] - v[a + 2]];
                    let w = [v[d] - v[a], v[d + 1] - v[a + 1], v[d + 2] - v[a + 2]];
                    n[0] += u[1] * w[2] - u[2] * w[1];
                    n[1] += u[2] * w[0] - u[0] * w[2];
                    n[2] += u[0] * w[1] - u[1] * w[0];
                }
                (c, n)
            }
            _ => ([s.e, s.n, s.z], crate::struktur::st_dirs(s.strike, s.dip).2),
        };
        let m = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if m > 0.0 {
            o.push(Sesar { c, n: [n[0] / m, n[1] / m, n[2] / m] });
        }
    }
    o
}

/// `slKode`: sisi tiap sesar ("1" / "0")
pub fn kode(f: &[Sesar], x: f64, y: f64, z: f64) -> Option<String> {
    if f.is_empty() {
        return None;
    }
    Some(f.iter().map(|s| if (x - s.c[0]) * s.n[0] + (y - s.c[1]) * s.n[1] + (z - s.c[2]) * s.n[2] >= 0.0 { '1' } else { '0' }).collect())
}

// ---------------- kontak per lubang ----------------

/// kontak satu lapisan di satu lubang
#[derive(Clone, Debug, PartialEq)]
pub struct Rek {
    pub f: f64,
    pub t: f64,
    /// lapisan ditembus (bukan hanya kontak lapisan di bawahnya)
    pub pres: bool,
    /// lubang berakhir di dalam lapisan (tebal tak diketahui)
    pub cens: bool,
    pub x: f64,
    pub y: f64,
    pub zt: f64,
    pub zb: f64,
    /// tebal vertikal
    pub tt: f64,
    pub pt: [f64; 3],
    pub c: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HoleSl {
    pub id: String,
    pub l: Vec<Option<Rek>>,
}

/// `slData`
pub fn data(s: &Strata, cx: &Ctx, f: &[Sesar]) -> Vec<HoleSl> {
    let (kol, nl) = (&s.kol, s.l.len());
    let mut h = Vec::new();
    if kol.is_empty() || nl == 0 {
        return h;
    }
    let mut cm: HashMap<&str, usize> = HashMap::new();
    for (i, l) in s.l.iter().enumerate() {
        for c in &l.codes {
            cm.insert(c, i);
        }
    }
    for (id, iv) in &cx.geo {
        let Some(lb) = cx.lubang(id) else { continue };
        let md = lb.max_d();
        let mut t: Vec<Option<(f64, f64)>> = vec![None; nl];
        for x in iv.iter() {
            let v = teks_iv(x, kol);
            let Some(&i) = cm.get(v.as_str()) else { continue };
            let (a, b) = (x.f, x.t.min(md));
            if !(b > a) {
                continue;
            }
            t[i] = Some(match t[i] {
                None => (a, b),
                Some(o) => (o.0.min(a), o.1.max(b)),
            });
        }
        if !t.iter().any(|x| x.is_some()) {
            continue;
        }
        let mut rec = HoleSl { id: id.to_string(), l: Vec::new() };
        for i in 0..nl {
            let r = match t[i] {
                Some(o) => Some((o.0, o.1, true)),
                None => (i + 1..nl).find_map(|j| t[j].map(|o| (o.0, o.0, false))),
            };
            rec.l.push(r.and_then(|(rf, rt, pres)| {
                let cens = pres && rt >= md - 0.05 && !(s.o.base && i == nl - 1);
                let (a, b) = (cx.pos(id, rf)?, cx.pos(id, rt)?);
                let (x, y) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
                Some(Rek { f: rf, t: rt, pres, cens, x, y, zt: a[2], zb: b[2], tt: (a[2] - b[2]).max(0.0), pt: a, c: kode(f, x, y, (a[2] + b[2]) / 2.0) })
            }));
        }
        h.push(rec);
    }
    h
}

// ---------------- IDW tetangga terdekat dengan batas sesar ----------------

#[derive(Clone, Debug)]
pub struct Dt {
    pub x: f64,
    pub y: f64,
    pub v: f64,
    pub c: Option<String>,
}

/// `slIdx`
pub struct Idx {
    b: f64,
    m: HashMap<(i64, i64), Vec<usize>>,
}

pub fn idx(d: &[Dt], b: f64) -> Idx {
    let mut m: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in d.iter().enumerate() {
        m.entry(((p.x / b).floor() as i64, (p.y / b).floor() as i64)).or_default().push(i);
    }
    Idx { b, m }
}

/// `slNear`: n tetangga terdekat (jarak, indeks), pencarian cincin sel
pub fn near(d: &[Dt], ix: &Idx, x: f64, y: f64, n: usize, code: Option<&str>, max_r: Option<f64>) -> Vec<(f64, usize)> {
    let b = ix.b;
    let (ci, cj) = ((x / b).floor() as i64, (y / b).floor() as i64);
    let mut best: Vec<(f64, usize)> = Vec::new();
    let lim = 2i64.max((max_r.unwrap_or(1e9) / b).ceil() as i64 + 1);
    let mut r = 0i64;
    while r <= lim {
        for i in ci - r..=ci + r {
            for j in cj - r..=cj + r {
                if (i - ci).abs().max((j - cj).abs()) != r {
                    continue;
                }
                let Some(l) = ix.m.get(&(i, j)) else { continue };
                for &t in l {
                    let p = &d[t];
                    if let (Some(c), Some(pc)) = (code, p.c.as_deref()) {
                        if c != pc {
                            continue;
                        }
                    }
                    let e = (p.x - x).hypot(p.y - y);
                    if best.len() < n {
                        best.push((e, t));
                    } else if e < best[n - 1].0 {
                        best[n - 1] = (e, t);
                    } else {
                        continue;
                    }
                    best.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                }
            }
        }
        if best.len() >= n && best[best.len() - 1].0 <= r as f64 * b {
            break;
        }
        r += 1;
        if r > 400 {
            break;
        }
    }
    best
}

/// `slIdw`
pub fn idw(o: &OpsiSl, d: &[Dt], ix: &Idx, x: f64, y: f64, code: Option<&str>) -> f64 {
    let nm = (if o.nmax == 0.0 || o.nmax.is_nan() { 12.0 } else { o.nmax }).max(1.0) as usize;
    let mut nn = near(d, ix, x, y, nm, code, None);
    if nn.is_empty() && code.is_some() {
        nn = near(d, ix, x, y, nm, None, None);
    }
    if nn.is_empty() {
        return f64::NAN;
    }
    if nn[0].0 < 1e-6 {
        return d[nn[0].1].v;
    }
    let p = (if o.p == 0.0 || o.p.is_nan() { 2.0 } else { o.p }).max(0.5);
    let (mut sw, mut sv) = (0.0, 0.0);
    for q in &nn {
        let w = 1.0 / q.0.powf(p);
        sw += w;
        sv += w * d[q.1].v;
    }
    sv / sw
}

// ---------------- grid permukaan ----------------

/// statistik ketebalan per lapisan
#[derive(Clone, Debug, PartialEq)]
pub struct StatL {
    pub n: usize,
    pub np: usize,
    pub nc: usize,
    pub tav: f64,
    pub tmin: f64,
    pub tmax: f64,
}

/// hasil bangun (`SL.R`)
#[derive(Clone, Debug)]
pub struct HasilSl {
    pub x0: f64,
    pub y0: f64,
    pub cell: f64,
    pub nx: usize,
    pub ny: usize,
    pub mask: Vec<bool>,
    /// permukaan 0..=nT (atap lapisan pertama, lalu lantai tiap lapisan)
    pub s: Vec<Vec<f64>>,
    pub nt: usize,
    pub has_b: bool,
    pub h: Vec<HoleSl>,
    pub st: Vec<StatL>,
    pub vol: Vec<f64>,
    pub topo: bool,
    pub nf: usize,
    /// pesan (mis. topografi tidak menutupi bor)
    pub msg: String,
    pub solid: Vec<(Vec<f64>, Vec<u32>)>,
    pub dasar: Option<(Vec<f64>, Vec<u32>)>,
    /// kadar rata-rata per lapisan × unsur
    pub kadar: Vec<Vec<f64>>,
}

/// `slBangunGrid`
pub fn bangun_grid(s: &Strata, cx: &Ctx, f: &[Sesar]) -> Result<HasilSl, String> {
    let h = data(s, cx, f);
    let (nl, o) = (s.l.len(), &s.o);
    if nl < 1 {
        return Err("belum ada lapisan".into());
    }
    if h.is_empty() {
        return Err("tidak ada lubang yang menembus kode lapisan (periksa kolom & kode)".into());
    }
    let has_b = o.base && nl > 1;
    let nt = if has_b { nl - 1 } else { nl };
    let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for r in h.iter().flat_map(|h| h.l.iter().flatten()) {
        x0 = x0.min(r.x);
        x1 = x1.max(r.x);
        y0 = y0.min(r.y);
        y1 = y1.max(r.y);
    }
    let ext = (if o.ext.is_nan() { 0.0 } else { o.ext }).max(0.0);
    let mut cell = (if o.cell == 0.0 || o.cell.is_nan() { 5.0 } else { o.cell }).max(0.5);
    x0 -= ext;
    x1 += ext;
    y0 -= ext;
    y1 += ext;
    while ((x1 - x0) / cell + 1.0) * ((y1 - y0) / cell + 1.0) > 160000.0 {
        cell *= 1.25;
    }
    let nx = 2usize.max(((x1 - x0) / cell).ceil() as usize + 1);
    let ny = 2usize.max(((y1 - y0) / cell).ceil() as usize + 1);
    let n = nx * ny;
    let gx = |i: usize| x0 + i as f64 * cell;
    let gy = |j: usize| y0 + j as f64 * cell;
    let tz = |x: f64, y: f64| cx.topo.and_then(|t| t(x, y)).filter(|z| z.is_finite());
    let topo_ok = h.iter().any(|h| h.l[0].as_ref().is_some_and(|r| tz(r.pt[0], r.pt[1]).is_some()));
    let use_topo = o.top != "kontak" && topo_ok;
    let mut msg = String::new();
    if o.top == "topo" && !use_topo {
        msg = "Topografi tidak menutupi bor: atap memakai elevasi kontak.".into();
    }
    let d0: Vec<Dt> = h
        .iter()
        .filter_map(|h| {
            let r = h.l[0].as_ref()?;
            let v = if use_topo { (tz(r.pt[0], r.pt[1])? - r.pt[2]).max(0.0) } else { r.zt };
            Some(Dt { x: r.x, y: r.y, v, c: r.c.clone() })
        })
        .collect();
    if d0.is_empty() {
        return Err("kontak atap lapisan pertama tidak ada".into());
    }
    let ext_or = if ext == 0.0 { 10.0 } else { ext };
    let ih = idx(&d0, (cell * 2.0).max(ext_or));
    let i0 = idx(&d0, (cell * 2.0).max(10.0));
    let dz: Vec<Dt> = h.iter().filter_map(|h| h.l[0].as_ref().map(|r| Dt { x: r.x, y: r.y, v: r.zt, c: None })).collect();
    let iz = idx(&dz, (cell * 2.0).max(10.0));
    let mut mask = vec![false; n];
    let mut zr = vec![f64::NAN; n];
    let mut code: Vec<Option<String>> = vec![None; n];
    for j in 0..ny {
        for i in 0..nx {
            let (k, x, y) = (j * nx + i, gx(i), gy(j));
            let nn = near(&d0, &ih, x, y, 1, None, Some(ext + cell));
            if nn.is_empty() || nn[0].0 > ext + 1e-6 {
                continue;
            }
            mask[k] = true;
            zr[k] = idw(o, &dz, &iz, x, y, None);
            if !f.is_empty() {
                code[k] = kode(f, x, y, zr[k]);
            }
        }
    }
    let mut sv: Vec<Vec<f64>> = (0..=nt).map(|_| vec![f64::NAN; n]).collect();
    for k in 0..n {
        if !mask[k] {
            continue;
        }
        let (xx, yy) = (gx(k % nx), gy(k / nx));
        let v0 = idw(o, &d0, &i0, xx, yy, code[k].as_deref());
        sv[0][k] = if use_topo {
            match tz(xx, yy) {
                Some(t) => t - v0,
                None => zr[k],
            }
        } else {
            v0
        };
    }
    let mut st = Vec::new();
    for l in 0..nt {
        let (mut dt, mut de) = (Vec::new(), Vec::new());
        for hh in &h {
            let Some(r) = &hh.l[l] else { continue };
            if !r.cens {
                dt.push(Dt { x: r.x, y: r.y, v: r.tt, c: r.c.clone() });
            }
            if !r.cens || !r.pres {
                de.push(Dt { x: r.x, y: r.y, v: r.zb, c: r.c.clone() });
            }
        }
        let it = idx(&dt, (cell * 2.0).max(10.0));
        let ie = idx(&de, (cell * 2.0).max(10.0));
        let (mut tm, mut tn, mut tx) = (0.0, 1e18f64, 0.0f64);
        for d in &dt {
            tm += d.v;
            tn = tn.min(d.v);
            tx = tx.max(d.v);
        }
        st.push(StatL {
            n: dt.len(),
            np: h.iter().filter(|x| x.l[l].as_ref().is_some_and(|r| r.pres)).count(),
            nc: h.iter().filter(|x| x.l[l].as_ref().is_some_and(|r| r.cens)).count(),
            tav: if dt.is_empty() { 0.0 } else { tm / dt.len() as f64 },
            tmin: if dt.is_empty() { 0.0 } else { tn },
            tmax: tx,
        });
        for k in 0..n {
            if !mask[k] {
                continue;
            }
            let a = sv[l][k];
            let (xk, yk) = (gx(k % nx), gy(k / nx));
            let b = if o.sm == "elev" && !de.is_empty() {
                a.min(idw(o, &de, &ie, xk, yk, code[k].as_deref()))
            } else {
                let t = if dt.is_empty() { 0.0 } else { idw(o, &dt, &it, xk, yk, code[k].as_deref()) };
                a - (if t.is_finite() { t } else { 0.0 }).max(0.0)
            };
            // Math.min(a, NaN) = NaN seperti JS
            sv[l + 1][k] = if a.is_nan() || b.is_nan() { f64::NAN } else { b };
        }
    }
    // volume = volume solid lapisan (`solid`): prisma per segitiga grid yang ketiga simpulnya sah, bukan sel penuh per
    // simpul (sel penuh menambah setengah sel di sepanjang tepi, sehingga laporan lebih besar dari solid yang diekspor)
    let vol: Vec<f64> = (0..nt)
        .map(|l| {
            let ok = |k: usize| mask[k] && sv[l][k].is_finite() && sv[l + 1][k].is_finite();
            let th = |k: usize| (sv[l][k] - sv[l + 1][k]).max(0.0);
            let mut v = 0.0;
            for j in 0..ny - 1 {
                for i in 0..nx - 1 {
                    let a = j * nx + i;
                    let (b, c, d) = (a + 1, a + nx + 1, a + nx);
                    for [p, q, r] in [[a, b, c], [a, c, d]] {
                        if ok(p) && ok(q) && ok(r) {
                            v += (th(p) + th(q) + th(r)) / 3.0 * cell * cell / 2.0;
                        }
                    }
                }
            }
            v
        })
        .collect();
    Ok(HasilSl { x0, y0, cell, nx, ny, mask, s: sv, nt, has_b, h, st, vol, topo: use_topo, nf: f.len(), msg, solid: Vec::new(), dasar: None, kadar: Vec::new() })
}

/// `slPermukaan`: permukaan terbuka dari satu grid
pub fn permukaan(r: &HasilSl, sk: &[f64]) -> (Vec<f64>, Vec<u32>) {
    let n = r.nx * r.ny;
    let mut ix = vec![-1i64; n];
    let (mut v, mut t) = (Vec::new(), Vec::new());
    for k in 0..n {
        if !r.mask[k] || !sk[k].is_finite() {
            continue;
        }
        ix[k] = (v.len() / 3) as i64;
        v.extend([r.x0 + (k % r.nx) as f64 * r.cell, r.y0 + (k / r.nx) as f64 * r.cell, sk[k]]);
    }
    for j in 0..r.ny - 1 {
        for i in 0..r.nx - 1 {
            let a = j * r.nx + i;
            let (b, c, d) = (a + 1, a + r.nx + 1, a + r.nx);
            for [p, q, s] in [[a, b, c], [a, c, d]] {
                if ix[p] >= 0 && ix[q] >= 0 && ix[s] >= 0 {
                    t.extend([ix[p] as u32, ix[q] as u32, ix[s] as u32]);
                }
            }
        }
    }
    (v, t)
}

/// `slSolid`: solid tertutup lapisan l (atap + lantai + dinding batas)
pub fn solid(r: &HasilSl, l: usize) -> (Vec<f64>, Vec<u32>) {
    let n = r.nx * r.ny;
    let (a, b) = (&r.s[l], &r.s[l + 1]);
    let (mut it, mut ib) = (vec![0u32; n], vec![0u32; n]);
    let (mut v, mut t) = (Vec::new(), Vec::new());
    let ok = |k: usize| r.mask[k] && a[k].is_finite() && b[k].is_finite();
    for k in 0..n {
        if !ok(k) {
            continue;
        }
        let (x, y) = (r.x0 + (k % r.nx) as f64 * r.cell, r.y0 + (k / r.nx) as f64 * r.cell);
        it[k] = (v.len() / 3) as u32;
        v.extend([x, y, a[k]]);
        ib[k] = (v.len() / 3) as u32;
        v.extend([x, y, a[k].min(b[k])]);
    }
    // sisi: hitung pemakaian (urutan sisipan dipertahankan seperti Map JS)
    let mut e: indexmap::IndexMap<(usize, usize), (usize, usize, u32)> = indexmap::IndexMap::new();
    let mut ed = |p: usize, q: usize| {
        let k = if p < q { (p, q) } else { (q, p) };
        e.entry(k).and_modify(|x| x.2 += 1).or_insert((p, q, 1));
    };
    for j in 0..r.ny - 1 {
        for i in 0..r.nx - 1 {
            let a0 = j * r.nx + i;
            let (b0, c0, d0) = (a0 + 1, a0 + r.nx + 1, a0 + r.nx);
            for [p, q, s] in [[a0, b0, c0], [a0, c0, d0]] {
                if !ok(p) || !ok(q) || !ok(s) {
                    continue;
                }
                t.extend([it[p], it[q], it[s], ib[p], ib[s], ib[q]]);
                ed(p, q);
                ed(q, s);
                ed(s, p);
            }
        }
    }
    for (p, q, c) in e.values() {
        if *c == 1 {
            t.extend([it[*p], ib[*p], ib[*q], it[*p], ib[*q], it[*q]]);
        }
    }
    (v, t)
}

/// `slKadar`: kadar komposit rata-rata per lapisan (tertimbang panjang)
pub fn kadar(s: &Strata, r: &HasilSl, cx: &Ctx) -> Vec<Vec<f64>> {
    (0..s.l.len())
        .map(|k| {
            let mut sm = vec![(0.0, 0.0); s.els.len()];
            for h in &r.h {
                let Some(Some(rr)) = h.l.get(k) else { continue };
                if !rr.pres || !(rr.t > rr.f) {
                    continue;
                }
                for q in cx.asy_of(&h.id) {
                    let o = rr.t.min(q.t) - rr.f.max(q.f);
                    if o <= 0.0 {
                        continue;
                    }
                    for (i, el) in s.els.iter().enumerate() {
                        if let Some(v) = nilai(q, el) {
                            if v >= 0.0 {
                                sm[i].0 += v * o;
                                sm[i].1 += o;
                            }
                        }
                    }
                }
            }
            sm.iter().map(|x| if x.1 > 0.0 { x.0 / x.1 } else { f64::NAN }).collect()
        })
        .collect()
}

/// `slBangun` (tanpa UI): grid + solid + atap batuan dasar + kadar
pub fn bangun(s: &Strata, cx: &Ctx, f: &[Sesar]) -> Result<HasilSl, String> {
    let mut r = bangun_grid(s, cx, f)?;
    r.solid = (0..r.nt).map(|l| solid(&r, l)).collect();
    if r.has_b {
        r.dasar = Some(permukaan(&r, &r.s[r.nt]));
    }
    r.kadar = kadar(s, &r, cx);
    Ok(r)
}

pub use crate::pemodelan::slug;

/// laporan CSV (`Laporan_lapisan.csv`)
pub fn laporan_csv(s: &Strata, r: &HasilSl) -> String {
    use crate::komposit::to_fixed_s as tf;
    let mut o = vec![["Lapisan", "Tebal_rata_m", "Volume_m3", "Densitas", "Kadar_air_%", "WMT", "DMT"].iter().map(|x| x.to_string()).chain(s.els.iter().cloned()).collect::<Vec<_>>().join(",")];
    for (k, l) in s.l.iter().enumerate() {
        let is_b = k >= r.nt;
        let mut row = vec![l.nm.clone(), r.st.get(k).map(|x| tf(x.tav, 2)).unwrap_or_default()];
        if is_b {
            row.push(String::new());
        } else {
            row.push(tf(r.vol[k], 1));
        }
        row.push(crate::bor::js_angka(l.dens));
        row.push(crate::bor::js_angka(l.moist));
        if is_b {
            row.extend([String::new(), String::new()]);
        } else {
            let wm = r.vol[k] * l.dens;
            row.push(tf(wm, 1));
            row.push(tf(wm * (1.0 - l.moist / 100.0), 1));
        }
        for i in 0..s.els.len() {
            row.push(r.kadar.get(k).and_then(|x| x.get(i)).filter(|v| v.is_finite()).map(|v| tf(*v, 3)).unwrap_or_default());
        }
        o.push(row.join(","));
    }
    o.join("\r\n") + "\r\n"
}

/// nama permukaan ke-q (atap lapisan pertama, lalu lantai)
pub fn nama_permukaan(s: &Strata, q: usize) -> String {
    if q == 0 {
        format!("Atap_{}", s.l[0].nm)
    } else {
        format!("Lantai_{}", s.l[q - 1].nm)
    }
}

/// grid permukaan CSV (`Grid_permukaan_lapisan.csv`)
pub fn grid_csv(s: &Strata, r: &HasilSl) -> String {
    use crate::komposit::to_fixed_s as tf;
    let kep: Vec<String> = (0..r.s.len()).map(|q| if q == 0 { format!("Atap_{}", slug(&s.l[0].nm)) } else { format!("Lantai_{}", slug(&s.l[q - 1].nm)) }).collect();
    let mut o = vec![format!("X,Y,{}", kep.join(","))];
    for k in 0..r.nx * r.ny {
        if !r.mask[k] {
            continue;
        }
        let mut row = vec![tf(r.x0 + (k % r.nx) as f64 * r.cell, 2), tf(r.y0 + (k / r.nx) as f64 * r.cell, 2)];
        row.extend(r.s.iter().map(|sk| if sk[k].is_finite() { tf(sk[k], 3) } else { String::new() }));
        o.push(row.join(","));
    }
    o.join("\r\n") + "\r\n"
}
