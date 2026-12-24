//! Data tahap 2: ortofoto, struktur, pemetaan (fitur + titik pick-up), arsip GIS, kampanye.
//! Aturan warna/keanggotaan di-port dari versi HTML (fmCol, kelas GIS, KP.anggota).

use crate::format::V;
use crate::model::Lubang;
use std::collections::{BTreeMap, HashMap, HashSet};

pub fn hex_rgb(s: &str) -> Option<[u8; 3]> {
    let s = s.trim().strip_prefix('#')?;
    if s.len() < 6 {
        return None;
    }
    let p = |i| u8::from_str_radix(&s[i..i + 2], 16).ok();
    Some([p(0)?, p(2)?, p(4)?])
}

pub fn hx(s: &str) -> [u8; 3] {
    hex_rgb(s).unwrap_or([128, 128, 128])
}

/// Angka dari nilai JSON/teks (koma desimal diterima), seperti `num()` / `fmN()`.
pub fn angka(v: &V) -> f64 {
    match v {
        V::Num(x) => *x,
        V::Str(s) => s.trim().replace(',', ".").parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

pub fn teks_nilai(v: &V) -> String {
    teks(v)
}

fn teks(v: &V) -> String {
    match v {
        V::Str(s) => s.clone(),
        V::Num(x) => {
            if x.fract() == 0.0 && x.abs() < 1e15 {
                format!("{}", *x as i64)
            } else {
                format!("{x}")
            }
        }
        V::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn titik3(v: &V) -> Option<[f64; 3]> {
    let a = v.angka()?;
    (a.len() >= 3 && a[..3].iter().all(|x| x.is_finite())).then(|| [a[0], a[1], a[2]])
}

fn titik_list(v: &V) -> Vec<[f64; 3]> {
    v.items().iter().filter_map(titik3).collect()
}

// ------------------------------------------------------------------ ortofoto
#[derive(Debug, Clone)]
pub struct Ortofoto {
    pub nm: String,
    pub on: bool,
    /// nama permukaan tempat drape, atau "flat"
    pub target: String,
    pub rl: f64,
    /// world file: [A, D, B, E, C, F]
    pub aff: [f64; 6],
    pub w: u32,
    pub h: u32,
    pub op: f32,
    pub shade: bool,
    /// data URL (jpeg/png base64)
    pub src: String,
    /// indeks di larik `orto` berkas (item tanpa world file dilewati saat dibaca)
    pub asal: usize,
    /// kualitas GeoTIFF: "seimbang" / "tajam" (`mode`)
    pub mode: Option<String>,
    /// ukuran GeoTIFF asli (`gtW`, `gtH`)
    pub gt: Option<(u32, u32)>,
    pub alpha: bool,
    /// dihapus di sesi ini (belum disimpan): tidak tampil, dibuang dari berkas saat disimpan
    pub dihapus: bool,
}

impl Ortofoto {
    pub fn dari(asal: usize, o: &V) -> Option<Ortofoto> {
        let aff = o.get("aff").angka()?;
        if aff.len() < 6 {
            return None;
        }
        Some(Ortofoto {
            nm: o.get("nm").as_str().unwrap_or("ortofoto").into(),
            on: o.get("on").as_bool().unwrap_or(true),
            target: o.get("tg").as_str().unwrap_or("flat").into(),
            rl: angka(o.get("rl")),
            aff: [aff[0], aff[1], aff[2], aff[3], aff[4], aff[5]],
            w: o.get("w").as_f64().unwrap_or(0.0) as u32,
            h: o.get("h").as_f64().unwrap_or(0.0) as u32,
            op: o.get("op").as_f64().unwrap_or(1.0) as f32,
            shade: o.get("shade").as_bool().unwrap_or(true),
            src: o.get("src").as_str().unwrap_or("").into(),
            asal,
            mode: o.get("mode").as_str().map(String::from),
            gt: match (o.get("gtW").as_f64(), o.get("gtH").as_f64()) {
                (Some(w), Some(h)) => Some((w as u32, h as u32)),
                _ => None,
            },
            alpha: o.get("alpha").as_bool().unwrap_or(false),
            dihapus: false,
        })
    }
    /// (E, N) -> (kolom, baris) piksel (`orInv`)
    pub fn inv(&self, x: f64, y: f64) -> (f64, f64) {
        let [a, d, b, e, c, f] = self.aff;
        let det = a * e - b * d;
        let (dx, dy) = (x - c, y - f);
        ((e * dx - b * dy) / det, (-d * dx + a * dy) / det)
    }
    pub fn uv(&self, x: f64, y: f64) -> [f64; 2] {
        let (c, r) = self.inv(x, y);
        [(c + 0.5) / self.w as f64, (r + 0.5) / self.h as f64]
    }
    /// empat sudut (E, N) (`orCorners`)
    pub fn sudut(&self) -> [[f64; 2]; 4] {
        let [a, d, b, e, c, f] = self.aff;
        let (w, h) = (self.w as f64, self.h as f64);
        let pt = |cc: f64, r: f64| [a * cc + b * r + c, d * cc + e * r + f];
        [pt(-0.5, -0.5), pt(w - 0.5, -0.5), pt(w - 0.5, h - 0.5), pt(-0.5, h - 0.5)]
    }
}

// ------------------------------------------------------------------ struktur
#[derive(Debug, Clone, PartialEq)]
pub struct Struktur {
    pub id: u64,
    pub nm: String,
    pub on: bool,
    pub col: [u8; 3],
    pub usulan: bool,
    pub warn: bool,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub strike: f64,
    pub dip: f64,
    pub l: f64,
    pub h: f64,
    pub mesh: Option<(Vec<f64>, Vec<u32>)>,
    /// sumber (`pemetaan`, `deck`, `usul_*`, `manual`, `impor`)
    pub src: String,
    /// kategori tersimpan (`kat`); kosong = menurut sumber (`stKat`)
    pub kat: Option<String>,
    pub note: String,
    pub ev: String,
    /// objek JSON asli (kunci lain dipertahankan saat disimpan)
    pub j: serde_json::Map<String, serde_json::Value>,
}

impl Struktur {
    pub fn dari(s: &V) -> Struktur {
        Struktur::dari_json(&s.ke_json())
    }
    pub fn dari_json(j: &serde_json::Value) -> Struktur {
        let o = j.as_object().cloned().unwrap_or_default();
        let g = |k: &str| o.get(k);
        let f = |k: &str| crate::plan::angka(g(k));
        let ts = |k: &str| g(k).map(crate::plan::teks).unwrap_or_default();
        let mesh = match (g("mesh").and_then(|m| m.get("v")).and_then(|v| v.as_array()), g("mesh").and_then(|m| m.get("t")).and_then(|v| v.as_array())) {
            (Some(v), Some(t)) if !v.is_empty() => Some((v.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect(), t.iter().map(|x| x.as_f64().unwrap_or(0.0) as u32).collect())),
            _ => None,
        };
        Struktur {
            id: g("id").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0) as u64,
            nm: g("nm").and_then(|v| v.as_str()).unwrap_or("struktur").into(),
            on: g("on").and_then(|v| v.as_bool()).unwrap_or(true),
            col: hx(g("col").and_then(|v| v.as_str()).unwrap_or("#ad1457")),
            usulan: g("st").and_then(|v| v.as_str()) == Some("usulan"),
            warn: g("warn").and_then(|v| v.as_bool()).unwrap_or(false),
            e: f("E"),
            n: f("N"),
            z: f("Z"),
            strike: f("strike"),
            dip: f("dip"),
            l: f("L"),
            h: f("H"),
            mesh,
            src: ts("src"),
            kat: g("kat").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(String::from),
            note: ts("note"),
            ev: ts("ev"),
            j: o,
        }
    }
    /// kategori efektif (`stKat`)
    pub fn kat_ef(&self) -> &str {
        match &self.kat {
            Some(k) => k,
            None if self.src == "usul_par" => "vein",
            None => "geologi",
        }
    }
    /// objek JSON untuk disimpan (`struktur.list[i]`)
    pub fn json(&self) -> serde_json::Value {
        use crate::plan::jn;
        let mut m = self.j.clone();
        let mut set = |k: &str, v: serde_json::Value| {
            m.insert(k.into(), v);
        };
        set("id", self.id.into());
        set("on", self.on.into());
        set("col", format!("#{:02x}{:02x}{:02x}", self.col[0], self.col[1], self.col[2]).into());
        if self.usulan || self.j.contains_key("st") {
            set("st", (if self.usulan { "usulan" } else { "diterima" }).into());
        }
        set("note", self.note.clone().into());
        set("warn", self.warn.into());
        for (k, v) in [("E", self.e), ("N", self.n), ("Z", self.z), ("strike", self.strike), ("dip", self.dip), ("L", self.l), ("H", self.h)] {
            set(k, jn(v));
        }
        set("nm", self.nm.clone().into());
        if let Some(k) = &self.kat {
            set("kat", k.clone().into());
        }
        serde_json::Value::Object(m)
    }
    /// arah strike (u), dip (d) (`stDirs`)
    pub fn arah(&self) -> ([f64; 3], [f64; 3]) {
        let r = std::f64::consts::PI / 180.0;
        let (a, dd, dp) = (self.strike * r, (self.strike + 90.0) * r, self.dip * r);
        ([a.sin(), a.cos(), 0.0], [dp.cos() * dd.sin(), dp.cos() * dd.cos(), -dp.sin()])
    }
    /// empat sudut bidang (`stQuad`)
    pub fn quad(&self) -> [[f64; 3]; 4] {
        let (u, d) = self.arah();
        let (a, b) = (self.l / 2.0, self.h / 2.0);
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[i, j]| {
            [self.e + u[0] * i * a + d[0] * j * b, self.n + u[1] * i * a + d[1] * j * b, self.z + u[2] * i * a + d[2] * j * b]
        })
    }
}

// ------------------------------------------------------------------ pemetaan
/// Jenis fitur pemetaan (FMK): nama, geometri, warna bawaan.
pub fn fmk(k: &str) -> (&'static str, &'static str, &'static str) {
    match k {
        "vein" => ("Vein pick-up", "line", "#c92a2a"),
        "ch" => ("Channel sampling", "line", "#1971c2"),
        "kon" => ("Kontak geologi", "line", "#212529"),
        "sl" => ("Jejak struktur", "line", "#5f3dc4"),
        "pol" => ("Poligon litologi / alterasi", "poly", "#2b8a3e"),
        "grab" => ("Grab sample", "pt", "#e8590c"),
        "obs" => ("Stasiun observasi / foto", "pt", "#495057"),
        _ => ("Fitur", "line", "#495057"),
    }
}

pub const FMPAL: [&str; 14] = [
    "#e6194b", "#3cb44b", "#4363d8", "#f58231", "#911eb4", "#42d4f4", "#f032e6", "#9A6324", "#469990", "#800000", "#808000", "#000075", "#bfef45", "#fabed4",
];
/// palet kelas kadar 5 kelas (PTC) dan batas bawaan (ptCls)
pub const PTC: [&str; 5] = ["#5c6bc0", "#ffd54f", "#ff9800", "#e53935", "#c2185b"];
pub const KELAS_KADAR: [f64; 4] = [0.4, 0.5, 1.0, 3.0];

pub fn warna_kadar(v: f64) -> Option<[u8; 3]> {
    if !v.is_finite() {
        return None;
    }
    let i = KELAS_KADAR.iter().filter(|&&c| v >= c).count();
    Some(hx(PTC[i]))
}

#[derive(Debug, Clone)]
pub struct Interval {
    pub f: f64,
    pub t: f64,
    pub sid: String,
    pub v: BTreeMap<String, f64>,
}

#[derive(Debug, Clone)]
pub struct Fitur {
    pub id: i64,
    pub k: String,
    pub nm: String,
    pub on: bool,
    pub col: Option<[u8; 3]>,
    pub pts: Vec<[f64; 3]>,
    pub hol: Vec<Vec<[f64; 3]>>,
    pub a: BTreeMap<String, V>,
    pub iv: Vec<Interval>,
}

impl Fitur {
    pub fn attr_s(&self, k: &str) -> String {
        self.a.get(k).map(teks).unwrap_or_default()
    }
    pub fn attr_n(&self, k: &str) -> f64 {
        self.a.get(k).map(angka).unwrap_or(f64::NAN)
    }
    pub fn geom(&self) -> &'static str {
        fmk(&self.k).1
    }
    pub fn grup(&self) -> String {
        if self.k == "pol" {
            let t = self.attr_s("tipe");
            let k = self.attr_s("kode");
            format!("{}{}", if t.is_empty() { String::new() } else { format!("{t}: ") }, if k.is_empty() { "(tanpa kode)".into() } else { k })
        } else {
            let g = self.attr_s("grup");
            if g.is_empty() { "(tanpa layer)".into() } else { g }
        }
    }
    pub fn kode(&self) -> String {
        let k = self.attr_s("kode");
        if k.is_empty() { self.attr_s("tipe") } else { k }
    }
}

#[derive(Debug, Clone)]
pub struct BerkasTitik {
    pub nm: String,
    pub on: bool,
    pub garis: bool,
    /// "z", "code", "id" atau "none"
    pub lab: String,
    /// (id, E N Z, kode)
    pub p: Vec<(String, [f64; 3], String)>,
}

#[derive(Debug, Clone, Default)]
pub struct Pemetaan {
    pub fitur: Vec<Fitur>,
    pub titik: Vec<BerkasTitik>,
    pub unsur: Vec<String>,
    /// warna / opasitas per kode poligon
    pub pc: HashMap<String, (Option<[u8; 3]>, f64)>,
    /// bagian `pemetaan` apa adanya (`fmSave`); disunting lalu dibaca ulang
    pub mentah: serde_json::Value,
}

impl Pemetaan {
    pub fn dari(p: &V) -> Pemetaan {
        let fitur = p
            .get("F")
            .items()
            .iter()
            .map(|f| Fitur {
                id: f.get("id").as_f64().unwrap_or(1.0) as i64,
                k: f.get("k").as_str().unwrap_or("kon").into(),
                nm: f.get("nm").as_str().unwrap_or("").into(),
                on: f.get("on").as_bool().unwrap_or(true),
                col: f.get("col").as_str().and_then(hex_rgb),
                pts: titik_list(f.get("pts")),
                hol: f.get("hol").items().iter().map(titik_list).collect(),
                a: match f.get("a") {
                    V::Obj(m) => m.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
                    _ => BTreeMap::new(),
                },
                iv: f
                    .get("iv")
                    .items()
                    .iter()
                    .map(|v| Interval {
                        f: angka(v.get("f")),
                        t: angka(v.get("t")),
                        sid: teks(v.get("sid")),
                        v: match v.get("v") {
                            V::Obj(m) => m.iter().map(|(k, x)| (k.clone(), angka(x))).collect(),
                            _ => BTreeMap::new(),
                        },
                    })
                    .collect(),
            })
            .collect();
        let titik = p
            .get("pf")
            .items()
            .iter()
            .map(|f| BerkasTitik {
                nm: f.get("nm").as_str().unwrap_or("titik").into(),
                on: f.get("on").as_bool().unwrap_or(true),
                garis: f.get("line").as_bool().unwrap_or(false),
                lab: f.get("lab").as_str().unwrap_or("none").into(),
                p: f
                    .get("P")
                    .items()
                    .iter()
                    .filter_map(|r| {
                        let a = r.items();
                        if a.len() < 4 {
                            return None;
                        }
                        let q = [angka(&a[1]), angka(&a[2]), angka(&a[3])];
                        q.iter().all(|x| x.is_finite()).then(|| (teks(&a[0]), q, a.get(4).map(teks).unwrap_or_default()))
                    })
                    .collect(),
            })
            .collect();
        let pc = match p.get("pc") {
            V::Obj(m) => m.iter().map(|(k, v)| (k.clone(), (v.get("c").as_str().and_then(hex_rgb), angka(v.get("o"))))).collect(),
            _ => HashMap::new(),
        };
        Pemetaan { fitur, titik, unsur: p.get("els").items().iter().map(teks).collect(), pc, mentah: p.ke_json() }
    }

    /// kunci unsur kadar untuk 3D (`fmAuKey`)
    pub fn kunci_au(&self) -> Option<&str> {
        self.unsur.iter().map(String::as_str).find(|e| {
            let l = e.to_lowercase();
            l.starts_with("au") && l[2..].chars().next().is_none_or(|c| c == '_' || c == ' ' || c == '(' || c.is_whitespace())
        })
    }

    /// warna fitur (`fmCol`)
    pub fn warna(&self, f: &Fitur) -> [u8; 3] {
        let bawaan = hx(fmk(&f.k).2);
        match f.k.as_str() {
            "vein" | "kon" | "sl" => f.col.unwrap_or_else(|| {
                let mut g: Vec<String> = Vec::new();
                for q in self.fitur.iter().filter(|q| q.k == f.k) {
                    let n = q.grup();
                    if !g.contains(&n) {
                        g.push(n);
                    }
                }
                let i = g.iter().position(|x| *x == f.grup()).unwrap_or(0);
                if i == 0 { bawaan } else { hx(FMPAL[(i * 3 + f.k.len()) % FMPAL.len()]) }
            }),
            "pol" => f.col.unwrap_or_else(|| {
                let c = f.kode();
                if let Some((Some(w), _)) = self.pc.get(&c) {
                    return *w;
                }
                if c.is_empty() {
                    return bawaan;
                }
                let mut kode: Vec<String> = Vec::new();
                for q in self.fitur.iter().filter(|q| q.k == "pol") {
                    let k = q.kode();
                    if !k.is_empty() && !kode.contains(&k) {
                        kode.push(k);
                    }
                }
                let i = kode.iter().position(|x| *x == c).map(|i| i as i64).unwrap_or(-1);
                hx(FMPAL[((i + 3) as usize) % FMPAL.len()])
            }),
            "grab" => {
                let v = self.kunci_au().map(|k| f.attr_v(k)).unwrap_or(f64::NAN);
                warna_kadar(v).unwrap_or(f.col.unwrap_or(bawaan))
            }
            _ => f.col.unwrap_or(bawaan),
        }
    }

    /// opasitas isian poligon (`fmPolyOp`, bawaan 0,35)
    pub fn opasitas_poligon(&self, f: &Fitur) -> f32 {
        match self.pc.get(&f.kode()) {
            Some((_, o)) if o.is_finite() => (o * 0.35 / 0.35).clamp(0.0, 1.0) as f32,
            _ => 0.35,
        }
    }

    /// semua kode titik pick-up (urutan kemunculan) — untuk warna per kode
    pub fn kode_titik(&self) -> Vec<String> {
        let mut c: Vec<String> = Vec::new();
        for f in &self.titik {
            for p in &f.p {
                if !c.contains(&p.2) {
                    c.push(p.2.clone());
                }
            }
        }
        c
    }
}

impl Fitur {
    /// nilai kadar grab sample (a.v[unsur])
    pub fn attr_v(&self, k: &str) -> f64 {
        self.a.get("v").map(|v| angka(v.get(k))).unwrap_or(f64::NAN)
    }
}

// ------------------------------------------------------------------ GIS
#[derive(Debug, Clone)]
pub struct Geom {
    /// "pt", "ln", "pg", "tx"
    pub t: String,
    pub c: Vec<Vec<[f64; 2]>>,
    /// objek teks MapInfo: isi & warna
    pub tx: Option<(String, [u8; 3])>,
}

#[derive(Debug, Clone)]
pub enum Kelas {
    Angka(Vec<(f64, f64, [u8; 3])>),
    Kategori(HashMap<String, [u8; 3]>, Vec<String>),
}

#[derive(Debug, Clone)]
pub struct TabelGis {
    pub nm: String,
    pub on: bool,
    pub col: [u8; 3],
    pub ck: String,
    pub lk: String,
    pub sz: f32,
    pub isi: bool,
    /// tampilkan teks MapInfo
    pub tk: bool,
    pub sumber: String,
    /// zona UTM dari .MAP (bila ada)
    pub utm: String,
    pub kolom: Vec<String>,
    pub baris: Vec<Vec<V>>,
    pub geom: Vec<Option<Geom>>,
    /// kolom elevasi (bila ada) dan RL cadangan
    pub kz: Option<usize>,
    pub z0: f64,
    pub kelas: Option<Kelas>,
}

const GIS_PAL: [&str; 12] = ["#1e88e5", "#e53935", "#43a047", "#fb8c00", "#8e24aa", "#00acc1", "#fdd835", "#6d4c41", "#d81b60", "#7cb342", "#3949ab", "#546e7a"];
const GIS_KL: [&str; 5] = ["#5c6bc0", "#ffd54f", "#ff9800", "#e53935", "#c2185b"];

fn presisi2(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return v;
    }
    let e = v.abs().log10().floor() as i32 - 1;
    let k = 10f64.powi(e);
    (v / k).round() * k
}

impl TabelGis {
    pub fn dari(t: &V, origin_z: f64, wor: &[crate::gis::Wor]) -> TabelGis {
        let kolom: Vec<String> = t.get("kolom").items().iter().map(|k| k.get("nm").as_str().unwrap_or("").to_string()).collect();
        let baris: Vec<Vec<V>> = t.get("bb").items().iter().map(|r| r.items().to_vec()).collect();
        let geom = t
            .get("geom")
            .items()
            .iter()
            .map(|g| {
                let tt = g.get("t").as_str()?;
                let c = g
                    .get("c")
                    .items()
                    .iter()
                    .map(|r| r.items().iter().filter_map(|q| q.angka().filter(|a| a.len() >= 2).map(|a| [a[0], a[1]])).collect())
                    .collect();
                let tx = g.get("tx");
                let tx = tx.get("s").as_str().map(|s| (s.to_string(), hx(tx.get("col").as_str().unwrap_or("#111111"))));
                Some(Geom { t: tt.into(), c, tx })
            })
            .collect();
        let kz = kolom.iter().position(|c| matches!(c.to_lowercase().as_str(), "elev" | "elevation" | "rl" | "z" | "elev_m" | "height"));
        let mut zs: Vec<f64> = kz.map(|k| baris.iter().map(|r| r.get(k).map(angka).unwrap_or(f64::NAN)).filter(|z| z.is_finite() && *z > 0.0).collect()).unwrap_or_default();
        zs.sort_by(f64::total_cmp);
        let mut tb = TabelGis {
            nm: t.get("nm").as_str().unwrap_or("GIS").into(),
            on: t.get("on").as_bool().unwrap_or(true),
            col: hx(t.get("col").as_str().unwrap_or("#1e88e5")),
            ck: t.get("ck").as_str().unwrap_or("").into(),
            lk: t.get("lk").as_str().unwrap_or("").into(),
            sz: t.get("sz").as_f64().unwrap_or(6.0) as f32,
            isi: t.get("isi").as_bool().unwrap_or(true),
            tk: t.get("tk").as_bool().unwrap_or(true),
            sumber: t.get("sumber").as_str().unwrap_or("").into(),
            utm: t.get("proj").get("utm").as_str().unwrap_or("").into(),
            kolom,
            baris,
            geom,
            kz,
            z0: if zs.is_empty() { origin_z } else { zs[zs.len() / 2] },
            kelas: None,
        };
        tb.kelas = tb.hitung_kelas(wor);
        tb
    }

    /// sidik tampilan (cache mesh)
    pub fn tanda(&self) -> String {
        format!("{}|{:?}|{}|{}|{}|{}|{}|{}", self.nm, self.col, self.ck, self.lk, self.sz, self.isi, self.tk, self.geom.len())
    }

    /// jumlah objek per jenis (`tipe`)
    pub fn tipe(&self) -> [usize; 4] {
        let mut c = [0; 4];
        for g in self.geom.iter().flatten() {
            if let Some(i) = ["pt", "ln", "pg", "tx"].iter().position(|t| *t == g.t) {
                c[i] += 1;
            }
        }
        c
    }

    pub fn nilai(&self, i: usize, kol: &str) -> Option<&V> {
        let k = self.kolom.iter().position(|c| c == kol)?;
        self.baris.get(i)?.get(k)
    }

    /// kelas warna (`kelas()`; kelas angka dari tema .WOR bila nama kolomnya sama)
    fn hitung_kelas(&self, wor: &[crate::gis::Wor]) -> Option<Kelas> {
        if self.ck.is_empty() {
            return None;
        }
        let k = self.kolom.iter().position(|c| *c == self.ck)?;
        let vals: Vec<&V> = self.baris.iter().map(|r| r.get(k).unwrap_or(&V::Null)).collect();
        let nn: Vec<f64> = vals.iter().map(|v| angka(v)).filter(|x| x.is_finite()).collect();
        let tak_kosong = vals.iter().filter(|v| !teks(v).trim().is_empty()).count();
        if nn.len() as f64 >= (3.0f64).max(tak_kosong as f64 * 0.8) {
            if let Some(w) = wor.iter().find(|q| q.kolom.to_lowercase() == self.ck.to_lowercase()) {
                return Some(Kelas::Angka(w.kelas.iter().map(|q| (q.0, q.1, hx(&q.2))).collect()));
            }
            let mut s: Vec<f64> = nn.iter().copied().filter(|v| *v > 0.0).collect();
            s.sort_by(f64::total_cmp);
            let q = |p: f64| if s.is_empty() { 0.0 } else { s[((p * (s.len() - 1) as f64).floor() as usize).min(s.len() - 1)] };
            let mut br: Vec<f64> = [0.5, 0.75, 0.9, 0.975].iter().map(|&p| presisi2(q(p))).collect();
            for i in 1..4 {
                if br[i] <= br[i - 1] {
                    br[i] = presisi2(br[i - 1] * 1.5);
                }
            }
            let c = GIS_KL.map(hx);
            Some(Kelas::Angka(vec![
                (-1e300, br[0], c[0]),
                (br[0], br[1], c[1]),
                (br[1], br[2], c[2]),
                (br[2], br[3], c[3]),
                (br[3], 1e300, c[4]),
            ]))
        } else {
            let mut cnt: Vec<(String, usize)> = Vec::new();
            for v in &vals {
                let s = teks(v).trim().to_string();
                match cnt.iter_mut().find(|(k, _)| *k == s) {
                    Some(e) => e.1 += 1,
                    None => cnt.push((s, 1)),
                }
            }
            cnt.sort_by(|a, b| b.1.cmp(&a.1));
            let ks: Vec<String> = cnt.into_iter().map(|e| e.0).collect();
            let m = ks.iter().enumerate().map(|(i, k)| (k.clone(), if i < GIS_PAL.len() { hx(GIS_PAL[i]) } else { hx("#9e9e9e") })).collect();
            Some(Kelas::Kategori(m, ks))
        }
    }

    /// warna baris (`warnaRow`)
    pub fn warna(&self, i: usize) -> [u8; 3] {
        let Some(kl) = &self.kelas else { return self.col };
        let v = self.nilai(i, &self.ck).unwrap_or(&V::Null);
        match kl {
            Kelas::Angka(k) => {
                let x = angka(v);
                if !x.is_finite() {
                    return hx("#bdbdbd");
                }
                k.iter().find(|q| x >= q.0 && x < q.1).map(|q| q.2).unwrap_or(k[k.len() - 1].2)
            }
            Kelas::Kategori(m, _) => *m.get(teks(v).trim()).unwrap_or(&hx("#9e9e9e")),
        }
    }

    pub fn z_kolom(&self, i: usize) -> Option<f64> {
        let z = angka(self.baris.get(i)?.get(self.kz?)?);
        (z.is_finite() && z > 0.0).then_some(z)
    }

    pub fn jumlah_objek(&self) -> usize {
        self.geom.iter().filter(|g| g.is_some()).count()
    }
}

// ------------------------------------------------------------------ kampanye
#[derive(Debug, Clone, Default)]
pub struct FilterKp {
    pub id: String,
    pub rl0: Option<f64>,
    pub rl1: Option<f64>,
    pub ore: Option<bool>,
    pub cut: Option<f64>,
    pub len: Option<f64>,
    /// bench (`rngs`, mis. "295; 300-310")
    pub bench: String,
}

#[derive(Debug, Clone)]
pub struct Kampanye {
    pub id: String,
    pub nm: String,
    pub jenis: String,
    pub col: [u8; 3],
    pub on: bool,
    pub par: Vec<String>,
    pub f: Option<FilterKp>,
    pub ids: Option<HashSet<String>>,
    /// objek JSON asli di berkas (kunci lain: `mrg`, `f` mentah, urutan `ids`) — dipertahankan saat disimpan
    pub mentah: Option<serde_json::Value>,
}

impl Kampanye {
    /// kampanye dasar baru (`baru`)
    pub fn dasar_baru(id: String, nm: String, jenis: String, col: [u8; 3]) -> Kampanye {
        Kampanye { id, nm, jenis, col, on: true, par: vec![], f: None, ids: None, mentah: None }
    }

    /// objek `kampanye.list[i]` HTML
    pub fn json(&self, on: bool) -> serde_json::Value {
        let mut o = match &self.mentah {
            Some(serde_json::Value::Object(m)) => m.clone(),
            _ => serde_json::Map::new(),
        };
        o.insert("id".into(), self.id.clone().into());
        o.insert("nm".into(), self.nm.clone().into());
        o.insert("jenis".into(), self.jenis.clone().into());
        o.insert("col".into(), format!("#{:02x}{:02x}{:02x}", self.col[0], self.col[1], self.col[2]).into());
        o.insert("on".into(), on.into());
        if self.par.is_empty() {
            for k in ["par", "f", "mrg"] {
                o.remove(k);
            }
        }
        if self.ids.is_none() {
            o.remove("ids");
        }
        serde_json::Value::Object(o)
    }
    pub fn turunan(&self) -> bool {
        !self.par.is_empty() || self.ids.is_some()
    }
}

#[derive(Debug, Clone)]
pub struct SetKampanye {
    pub list: Vec<Kampanye>,
    /// aturan awalan Hole ID saat impor (`KP.atur` = [{aw, kp}])
    pub atur: Vec<(String, String)>,
    /// penomoran id kampanye baru (`KP.n`, id = "k" + n)
    pub n: u64,
    /// mode warna collar: "kp", "ore", "kadar", "kol"
    pub cw_m: String,
    pub cw_cut: f64,
    pub cw_len: f64,
    pub cw_st_avg: bool,
    pub cw_kls: Vec<f64>,
    /// objek `cw` asli (string seperti diketik di HTML: cut, len, kls, kol, ...)
    pub cw_json: serde_json::Value,
    /// kolom collar untuk mode warna "kol" (`KP.cw.kol`)
    pub cw_kol: String,
    /// nilai unik kolom itu di semua lubang, urut alami (`kolNilai`; diisi aplikasi lewat `kol_nilai`)
    pub kol_nilai: Vec<String>,
}

/// `CW0()` HTML
pub fn cw_bawaan() -> serde_json::Value {
    serde_json::json!({"m": "kp", "cut": "", "len": 1, "st": "max", "kls": "", "kol": ""})
}

fn opsi_angka(v: &V) -> Option<f64> {
    let x = angka(v);
    x.is_finite().then_some(x)
}

impl SetKampanye {
    pub fn dari(k: &V) -> SetKampanye {
        let bawaan = || {
            vec![
                Kampanye::dasar_baru("gc".into(), "GC".into(), "GC".into(), hx("#1565c0")),
                Kampanye::dasar_baru("eks".into(), "Eksplorasi".into(), "EKS".into(), hx("#222222")),
            ]
        };
        let list: Vec<Kampanye> = k
            .get("list")
            .items()
            .iter()
            .map(|c| Kampanye {
                id: teks(c.get("id")),
                nm: teks(c.get("nm")),
                jenis: c.get("jenis").as_str().unwrap_or("GC").into(),
                col: hx(c.get("col").as_str().unwrap_or("#1565c0")),
                on: c.get("on").as_bool().unwrap_or(true),
                par: c.get("par").items().iter().map(teks).collect(),
                f: (!c.get("f").is_null()).then(|| {
                    let f = c.get("f");
                    FilterKp {
                        id: teks(f.get("id")),
                        rl0: opsi_angka(f.get("rl0")),
                        rl1: opsi_angka(f.get("rl1")),
                        ore: f.get("ore").as_str().filter(|s| !s.is_empty()).map(|s| s == "ada"),
                        cut: opsi_angka(f.get("cut")),
                        len: opsi_angka(f.get("len")),
                        bench: teks(f.get("bench")),
                    }
                }),
                ids: (!c.get("ids").is_null()).then(|| c.get("ids").items().iter().map(teks).collect()),
                mentah: Some(c.ke_json()),
            })
            .collect();
        let mut cw_json = cw_bawaan();
        if let (Some(o), serde_json::Value::Object(m)) = (cw_json.as_object_mut(), k.get("cw").ke_json()) {
            o.extend(m);
        }
        let mut list = if list.is_empty() { bawaan() } else { list };
        // `prjOpen`: kampanye bawaan yang hilang disisipkan di depan
        for b in bawaan().into_iter().rev() {
            if !list.iter().any(|c| c.id == b.id) {
                list.insert(0, b);
            }
        }
        let mut s = SetKampanye {
            list,
            atur: k.get("atur").items().iter().map(|a| (teks(a.get("aw")), teks(a.get("kp")))).collect(),
            n: k.get("n").as_f64().filter(|x| *x != 0.0 && x.is_finite()).map(|x| x as u64).unwrap_or(1),
            cw_m: String::new(),
            cw_cut: 0.5,
            cw_len: 0.0,
            cw_st_avg: false,
            cw_kls: Vec::new(),
            cw_json,
            cw_kol: String::new(),
            kol_nilai: Vec::new(),
        };
        s.urai_cw();
        s
    }

    /// Baca ulang parameter warna collar dari `cw_json` (dipanggil sesudah `cw_json` disunting).
    pub fn urai_cw(&mut self) {
        let cw = &self.cw_json;
        let t = |k: &str| match cw.get(k) {
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(serde_json::Value::Number(n)) => n.to_string(),
            _ => String::new(),
        };
        let a = |k: &str| t(k).trim().replace(',', ".").parse::<f64>().ok().filter(|x| x.is_finite());
        let mut kls: Vec<f64> = t("kls").split([';', ' ']).filter_map(|s| s.replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite()).collect();
        kls.sort_by(f64::total_cmp);
        kls.truncate(6);
        self.cw_m = cw.get("m").and_then(|v| v.as_str()).unwrap_or("kp").into();
        // potong(): cut kosong → cut unsur aktif (Au 0,5)
        self.cw_cut = a("cut").unwrap_or(0.5);
        self.cw_len = a("len").filter(|x| *x > 0.0).unwrap_or(0.0);
        self.cw_st_avg = t("st") == "avg";
        self.cw_kls = kls;
        self.cw_kol = t("kol");
    }

    /// `kolNilai`: nilai unik kolom collar `cw_kol` di lubang `hs`, urut alami.
    pub fn hitung_kol_nilai<'a>(&self, hs: impl Iterator<Item = &'a Lubang>) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        let mut ada = HashSet::new();
        for h in hs {
            if let Some((_, x)) = h.cx.iter().find(|(k, _)| *k == self.cw_kol) {
                if !x.is_empty() && ada.insert(x.clone()) {
                    v.push(x.clone());
                }
            }
        }
        v.sort_by(|a, b| crate::tabel_bor::banding_alami(a, b));
        v
    }

    /// `legItems` untuk mode selain kampanye: (warna, label).
    pub fn item_legenda(&self) -> Vec<([u8; 3], String)> {
        let f = |v: f64| {
            let s = format!("{}", format!("{:.*e}", 2, v).parse::<f64>().unwrap_or(v));
            s.replace('.', ",")
        };
        match self.cw_m.as_str() {
            "ore" => vec![(hx("#2e7d32"), "ada ore".into()), (hx("#9e9e9e"), "tanpa ore".into())],
            "kadar" => {
                let b = if self.cw_kls.is_empty() { vec![self.cw_cut] } else { self.cw_kls.clone() };
                let mut r: Vec<([u8; 3], String)> = (0..=b.len())
                    .map(|i| {
                        let t = if i == 0 {
                            format!("< {}", f(b[0]))
                        } else if i == b.len() {
                            format!("≥ {}", f(b[i - 1]))
                        } else {
                            format!("{} – {}", f(b[i - 1]), f(b[i]))
                        };
                        (hx(warna_kelas(i, b.len())), t)
                    })
                    .collect();
                r.push((hx("#e0e0e0"), "tanpa data".into()));
                r
            }
            "kol" => {
                let v = &self.kol_nilai;
                let mut r: Vec<([u8; 3], String)> = v.iter().take(12).enumerate().map(|(i, x)| (hx(PAL_KP[i % PAL_KP.len()]), x.clone())).collect();
                if v.len() > 12 {
                    r.push((hx("#8c8c8c"), format!("lainnya ({})", v.len() - 12)));
                }
                r.push((hx("#bdbdbd"), "kosong".into()));
                r
            }
            _ => Vec::new(),
        }
    }

    /// objek bagian `kampanye` HTML (`{list, atur, cw, n}`)
    pub fn json(&self, on: &[bool]) -> serde_json::Value {
        serde_json::json!({
            "list": self.list.iter().enumerate().map(|(i, c)| c.json(on.get(i).copied().unwrap_or(c.on))).collect::<Vec<_>>(),
            "atur": self.atur.iter().map(|(aw, kp)| serde_json::json!({"aw": aw, "kp": kp})).collect::<Vec<_>>(),
            "cw": self.cw_json,
            "n": self.n,
        })
    }

    pub fn get(&self, id: &str) -> Option<&Kampanye> {
        self.list.iter().find(|c| c.id == id)
    }

    /// kampanye dasar lubang (`dasar`)
    pub fn dasar(&self, h: &Lubang) -> Option<&Kampanye> {
        if let Some(c) = h.kp.as_deref().and_then(|k| self.get(k)) {
            if !c.turunan() {
                return Some(c);
            }
        }
        self.get(if h.src == "EKS" { "eks" } else { "gc" })
    }

    fn lolos(&self, f: &FilterKp, h: &Lubang) -> bool {
        let id = h.id.to_uppercase();
        let t: Vec<String> = f.id.to_uppercase().split([';', ',']).map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
        if !t.is_empty() && !t.iter().any(|x| id.contains(x.as_str())) {
            return false;
        }
        if !f.bench.trim().is_empty() {
            let r = crate::saring::rngs(&f.bench);
            let b = crate::saring::h_bench(h);
            if !r.is_empty() && !r.iter().any(|q| b >= q.0.min(q.1) && b <= q.0.max(q.1)) {
                return false;
            }
        }
        let z = h.collar_rl;
        if f.rl0.is_some_and(|r| z < r) || f.rl1.is_some_and(|r| z > r) {
            return false;
        }
        if let Some(ada) = f.ore {
            if ada != stat_lubang(h, f.cut.unwrap_or(self.cw_cut), f.len.unwrap_or(self.cw_len)).ore {
                return false;
            }
        }
        true
    }

    /// apakah lubang anggota kampanye c (`anggota`)
    pub fn anggota(&self, c: &Kampanye, h: &Lubang, d: usize) -> bool {
        if let Some(ids) = &c.ids {
            return ids.contains(&h.id);
        }
        if !c.par.is_empty() {
            return d < 6 && c.par.iter().any(|q| self.get(q).is_some_and(|p| self.anggota(p, h, d + 1))) && c.f.as_ref().is_none_or(|f| self.lolos(f, h));
        }
        self.dasar(h).is_some_and(|b| b.id == c.id)
    }

    /// lubang tampil bila ada kampanye menyala yang memuatnya (`tampil`)
    pub fn tampil(&self, h: &Lubang, on: &[bool]) -> bool {
        self.list.iter().enumerate().any(|(i, c)| on.get(i).copied().unwrap_or(c.on) && self.anggota(c, h, 0))
    }

    /// warna kepala collar (`kpWarna`)
    pub fn warna_collar(&self, h: &Lubang, on: &[bool]) -> [u8; 3] {
        match self.cw_m.as_str() {
            "ore" => hx(if stat_lubang(h, self.cw_cut, self.cw_len).ore { "#2e7d32" } else { "#9e9e9e" }),
            "kadar" => {
                let s = stat_lubang(h, self.cw_cut, self.cw_len);
                let v = if self.cw_st_avg { s.avg } else { s.max };
                if !v.is_finite() {
                    return hx("#e0e0e0");
                }
                let b = if self.cw_kls.is_empty() { vec![self.cw_cut] } else { self.cw_kls.clone() };
                let i = b.iter().filter(|&&x| v >= x).count();
                hx(warna_kelas(i, b.len()))
            }
            "kol" => match h.cx.iter().find(|(k, _)| *k == self.cw_kol).map(|(_, v)| v).filter(|v| !v.is_empty()) {
                None => hx("#bdbdbd"),
                Some(v) => hx(PAL_KP[self.kol_nilai.iter().position(|x| x == v).unwrap_or(0) % PAL_KP.len()]),
            },
            _ => {
                for (i, c) in self.list.iter().enumerate().rev() {
                    if on.get(i).copied().unwrap_or(c.on) && c.turunan() && self.anggota(c, h, 0) {
                        return c.col;
                    }
                }
                self.dasar(h).map(|c| c.col).unwrap_or(hx("#1565c0"))
            }
        }
    }

    pub fn judul_warna(&self) -> String {
        match self.cw_m.as_str() {
            "ore" => format!("Collar: intercept ore (Au ≥ {}{})", self.cw_cut, if self.cw_len > 0.0 { format!(", ≥ {} m", self.cw_len) } else { String::new() }),
            "kadar" => format!("Collar: Au {} per lubang", if self.cw_st_avg { "rata-rata" } else { "maksimum" }),
            "kol" => format!("Collar: {}", if self.cw_kol.is_empty() { "(pilih kolom)" } else { &self.cw_kol }),
            _ => "Collar: kampanye".into(),
        }
    }
}

/// `PAL` kampanye HTML
pub const PAL_KP: [&str; 12] = ["#1e88e5", "#e53935", "#43a047", "#fb8c00", "#8e24aa", "#00acc1", "#6d4c41", "#d81b60", "#7cb342", "#3949ab", "#f4511e", "#546e7a"];

/// `wKls(i, nb)`: warna kelas kadar collar
fn warna_kelas(i: usize, nb: usize) -> &'static str {
    const RAMP: [&str; 7] = ["#9e9e9e", "#42a5f5", "#66bb6a", "#fdd835", "#fb8c00", "#e53935", "#ad1457"];
    if i == 0 {
        RAMP[0]
    } else if nb == 1 {
        RAMP[5]
    } else {
        RAMP[1 + ((i - 1) as f64 * 5.0 / (nb - 1) as f64).round() as usize]
    }
}

/// `kolDaftar`: nama kolom collar tambahan di lubang `hs` (urutan pertama muncul).
pub fn kolom_collar<'a>(hs: impl Iterator<Item = &'a Lubang>) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for h in hs {
        for (k, _) in &h.cx {
            if !v.contains(k) {
                v.push(k.clone());
            }
        }
    }
    v
}

/// `pindah(H, c)` pada satu lubang: `kp` = (id, jenis) kampanye dasar tujuan; `None` = lepas dari
/// kampanye (`delete h.kp`, saat kampanye dihapus). Jenis GC / EKS ikut kampanye kecuali channel (CH).
pub fn pindah_lubang(h: &mut Lubang, kp: Option<(&str, &str)>) {
    match kp {
        Some((id, jenis)) => {
            h.kp = Some(id.into());
            if h.src != "CH" {
                h.src = if jenis == "EKS" { "EKS" } else { "GC" }.into();
            }
        }
        None => h.kp = None,
    }
}

/// `pindah` pada objek dataset HTML (`holes[]`): mengubah lubang yang Hole_ID-nya ada di `ids`.
/// Mengembalikan jumlah lubang yang diubah.
pub fn pindah_json(dsj: &mut serde_json::Value, ids: &HashSet<String>, kp: Option<(&str, &str)>) -> usize {
    let Some(hs) = dsj.get_mut("holes").and_then(|v| v.as_array_mut()) else { return 0 };
    let mut n = 0;
    for h in hs {
        let Some(o) = h.as_object_mut() else { continue };
        if !o.get("id").and_then(|v| v.as_str()).is_some_and(|id| ids.contains(id)) {
            continue;
        }
        n += 1;
        match kp {
            Some((id, jenis)) => {
                o.insert("kp".into(), id.into());
                if o.get("src").and_then(|v| v.as_str()) != Some("CH") {
                    o.insert("src".into(), (if jenis == "EKS" { "EKS" } else { "GC" }).into());
                }
            }
            None => {
                o.remove("kp");
            }
        }
    }
    n
}

pub struct StatLubang {
    pub max: f64,
    pub avg: f64,
    pub ore: bool,
}

/// statistik per lubang untuk Au (`stat`): maks, rata-rata tertimbang, intercept ≥ cut sepanjang ≥ len
pub fn stat_lubang(h: &Lubang, cut: f64, len: f64) -> StatLubang {
    let (mut mx, mut sw, mut sl, mut run, mut best) = (f64::NEG_INFINITY, 0.0, 0.0, 0.0, 0.0f64);
    for (i, w) in h.p.windows(2).enumerate() {
        let v = h.au.get(i).copied().unwrap_or(f64::NAN);
        let l = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt();
        if !v.is_finite() {
            run = 0.0;
            continue;
        }
        mx = mx.max(v);
        sw += v * l;
        sl += l;
        if v >= cut {
            run += l;
            best = best.max(run);
        } else {
            run = 0.0;
        }
    }
    StatLubang { max: if mx.is_finite() { mx } else { f64::NAN }, avg: if sl > 0.0 { sw / sl } else { f64::NAN }, ore: best > 0.0 && best >= len }
}

/// daftar tabel GIS dari bagian `gis` (`gisRestore`)
pub fn gis_dari(g: &V, origin_z: f64) -> Vec<TabelGis> {
    let wor: Vec<crate::gis::Wor> = g.get("wor").items().iter().filter_map(|w| crate::gis::Wor::dari(&w.ke_json())).collect();
    g.get("t").items().iter().map(|t| TabelGis::dari(t, origin_z, &wor)).collect()
}

// ------------------------------------------------------------------ gabungan
#[derive(Debug, Clone)]
pub struct Lapangan {
    pub orto: Vec<Ortofoto>,
    pub struktur: Vec<Struktur>,
    /// kunci usulan yang ditolak (`struktur.tolak`, `STRJ`)
    pub struktur_tolak: Vec<String>,
    /// kode log sesar (`struktur.codes`)
    pub struktur_codes: String,
    /// titik struktur lapangan (`titikStruktur`)
    pub titik_struktur: Vec<crate::struktur::Stp>,
    pub pemetaan: Pemetaan,
    pub gis: Vec<TabelGis>,
    /// bagian `gis` utuh (JSON terurai) — sumber kebenaran saat disunting
    pub gis_j: serde_json::Value,
    /// penampang geofisika tegak (`geov`)
    pub geov: Vec<crate::georef::GeoV>,
    pub kampanye: SetKampanye,
    pub ui: UiProj,
    /// folder Project Tree (bagian `pohon` = HTML `st.pohon`)
    pub pohon: Option<serde_json::Value>,
    /// penampang tersimpan (st.penampang)
    pub penampang: Vec<crate::penampang::Sayatan>,
    /// isian panel Filter tersimpan (`st.filter`: flid, flbe, flr0, flr1, fltp)
    pub filter: crate::saring::FilterBor,
    /// filter geologi / pit / poligon (`st.filter2`)
    pub filter2: crate::poligon::FilterPos,
    /// komposit sampel (`st.komposit`)
    pub komposit: crate::komposit::Komposit,
    /// plan bor (`plan`)
    pub plan: Vec<crate::plan::Plan>,
    /// pemodelan string penampang (`pemodelan`)
    pub pemodelan: crate::pemodelan::Pemodelan,
}

fn sayatan_dari(v: &V) -> Option<crate::penampang::Sayatan> {
    use crate::penampang::{Mode, Sayatan};
    let nm = v.get("nm").as_str()?.to_string();
    let a = |k: &str, d: f64| {
        let x = angka(v.get(k));
        if x.is_finite() { x } else { d }
    };
    Some(Sayatan {
        nm,
        m: if v.get("m").as_str() == Some("h") { Mode::Level } else { Mode::Vertikal },
        e: a("E", 0.0),
        n: a("N", 0.0),
        azd: a("azd", 0.0),
        off: a("off", 0.0),
        len: a("len", 0.0).max(0.0),
        rl: a("rl", 0.0),
        t: a("t", 5.0).max(0.05),
        st: 10.0,
    })
}

/// Status antarmuka tersimpan (st.ui): lapisan (l), nilai isian (v), centang (c).
#[derive(Debug, Clone, Default)]
pub struct UiProj {
    pub lapis: HashMap<String, bool>,
    pub v: HashMap<String, String>,
    pub c: HashMap<String, bool>,
    /// pengaturan Layout peta (`ui.fl`, `flxSave`)
    pub fl: Option<serde_json::Value>,
}

impl UiProj {
    pub fn lapis(&self, k: &str, bawaan: bool) -> bool {
        self.lapis.get(k).copied().unwrap_or(bawaan)
    }
    pub fn centang(&self, k: &str, bawaan: bool) -> bool {
        self.c.get(k).copied().unwrap_or(bawaan)
    }
    pub fn angka(&self, k: &str, bawaan: f64) -> f64 {
        self.v.get(k).and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite()).unwrap_or(bawaan)
    }
}

impl Lapangan {
    pub fn dari(get: impl Fn(&str) -> V, origin_z: f64) -> Lapangan {
        let ts = match get("titikStruktur") {
            V::Obj(m) => m.get("list").map(|l| l.ke_json()).unwrap_or_default(),
            v => v.ke_json(),
        };
        Lapangan {
            orto: get("orto").items().iter().enumerate().filter_map(|(i, o)| Ortofoto::dari(i, o)).collect(),
            struktur: get("struktur").get("list").items().iter().map(Struktur::dari).collect(),
            struktur_tolak: get("struktur").get("tolak").items().iter().map(|v| teks_nilai(v)).collect(),
            struktur_codes: get("struktur").get("codes").as_str().map(String::from).unwrap_or_else(|| "BFZ; SZM; FLT; FBX; GOU".into()),
            titik_struktur: crate::struktur::daftar_dari(&ts),
            pemetaan: Pemetaan::dari(&get("pemetaan")),
            gis: gis_dari(&get("gis"), origin_z),
            gis_j: get("gis").ke_json(),
            pohon: match get("pohon") {
                V::Obj(_) => Some(get("pohon").ke_json()),
                _ => None,
            },
            geov: crate::georef::daftar_dari(&get("geov").ke_json()),
            kampanye: SetKampanye::dari(&get("kampanye")),
            penampang: get("penampang").items().iter().filter_map(sayatan_dari).collect(),
            filter: {
                let f = get("filter");
                crate::saring::FilterBor {
                    id: teks(f.get("flid")),
                    bench: teks(f.get("flbe")),
                    rl0: teks(f.get("flr0")),
                    rl1: teks(f.get("flr1")),
                    topo: f.get("fltp").as_bool().unwrap_or(false),
                    ..Default::default()
                }
            },
            filter2: crate::poligon::FilterPos::dari(&get("filter2").ke_json()),
            komposit: crate::komposit::Komposit::dari(&get("komposit").ke_json()),
            plan: crate::plan::daftar_dari(&get("plan").ke_json()),
            pemodelan: crate::pemodelan::Pemodelan::dari(&get("pemodelan").ke_json()),
            ui: {
                let u = get("ui");
                let peta_b = |v: &V| match v {
                    V::Obj(m) => m.iter().filter_map(|(k, x)| x.as_bool().map(|b| (k.clone(), b))).collect(),
                    _ => HashMap::new(),
                };
                UiProj {
                    fl: match u.get("fl") {
                        V::Obj(_) => Some(u.get("fl").ke_json()),
                        _ => None,
                    },
                    lapis: peta_b(u.get("l")),
                    c: peta_b(u.get("c")),
                    v: match u.get("v") {
                        V::Obj(m) => m.iter().map(|(k, x)| (k.clone(), teks(x))).collect(),
                        _ => HashMap::new(),
                    },
                }
            },
        }
    }
}
