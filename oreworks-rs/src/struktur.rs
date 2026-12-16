//! Struktur: titik struktur lapangan (`STP`, `stpAdd`, `stpCsv`, ekspor / template CSV, `stpFmt`, `stpCol`,
//! `stpGlyph`) — port dari versi HTML.

use crate::komposit::{parse_float, to_fixed_s};
use crate::plan::{angka, jn, teks};
use regex::Regex;
use serde_json::{Map, Value as J};
use std::sync::LazyLock;

/// jenis per kategori (`STPJ`)
pub const JENIS_GEO: [&str; 8] = ["Sesar", "Kekar", "Bedding", "Foliasi", "Shear zone", "Breksi sesar", "Lineasi / striasi", "Lainnya"];
pub const JENIS_VEIN: [&str; 7] = ["Vein", "Veinlet", "Stockwork", "Breksi hidrotermal", "Kontak vein", "Lineasi / striasi", "Lainnya"];

pub fn jenis_kat(kat: &str) -> &'static [&'static str] {
    if kat == "vein" {
        &JENIS_VEIN
    } else {
        &JENIS_GEO
    }
}

/// warna per jenis (`STPC`)
pub fn warna_jenis(j: &str) -> Option<&'static str> {
    Some(match j {
        "Sesar" => "#d32f2f",
        "Kekar" => "#1976d2",
        "Bedding" => "#6d4c41",
        "Foliasi" => "#7b1fa2",
        "Shear zone" => "#c2185b",
        "Breksi sesar" => "#283593",
        "Lineasi / striasi" => "#00897b",
        "Vein" => "#f9a825",
        "Veinlet" => "#ffb300",
        "Stockwork" => "#ef6c00",
        "Breksi hidrotermal" => "#8d6e63",
        "Kontak vein" => "#fdd835",
        "Lainnya" => "#546e7a",
        _ => return None,
    })
}

static RE_LIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)lineasi|striasi|lineation|slicken").unwrap());

/// `Math.round` JavaScript (setengah ke atas)
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn pad3(x: f64) -> String {
    let s = crate::bor::js_angka(x);
    format!("{s:0>3}")
}

/// Titik struktur (pengukuran lapangan / singkapan).
#[derive(Clone, Debug, PartialEq)]
pub struct Stp {
    pub id: u64,
    pub on: bool,
    pub kat: String,
    pub jenis: String,
    pub nm: String,
    pub dip: f64,
    pub dd: f64,
    pub ket: String,
    pub pol: Option<f64>,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub tebal: Option<f64>,
    /// warna khusus (`p.col`); kosong = menurut jenis
    pub col: Option<String>,
    /// kunci lain yang tidak dikenal (dipertahankan saat disimpan)
    pub lain: Map<String, J>,
}

impl Default for Stp {
    fn default() -> Self {
        Stp { id: 0, on: true, kat: "geologi".into(), jenis: "Sesar".into(), nm: String::new(), dip: 0.0, dd: 0.0, ket: String::new(), pol: None, e: f64::NAN, n: f64::NAN, z: f64::NAN, tebal: None, col: None, lain: Map::new() }
    }
}

const KUNCI: [&str; 14] = ["id", "on", "kat", "jenis", "nm", "dip", "dd", "ket", "pol", "E", "N", "Z", "tebal", "col"];

fn opsi(v: Option<&J>) -> Option<f64> {
    match v {
        Some(J::Number(n)) => n.as_f64(),
        Some(J::String(s)) if !s.trim().is_empty() => Some(crate::saring::js_angka(s)).filter(|x| x.is_finite()),
        _ => None,
    }
}

impl Stp {
    pub fn dari_json(j: &J) -> Stp {
        let o = j.as_object();
        let g = |k: &str| o.and_then(|o| o.get(k));
        let nan = |k: &str| match g(k) {
            Some(J::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
            Some(J::String(s)) => crate::saring::js_angka(s),
            _ => f64::NAN,
        };
        Stp {
            id: g("id").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0) as u64,
            on: g("on").and_then(|v| v.as_bool()).unwrap_or(true),
            kat: g("kat").map(teks).filter(|s| !s.is_empty()).unwrap_or_else(|| "geologi".into()),
            jenis: g("jenis").map(teks).unwrap_or_default(),
            nm: g("nm").map(teks).unwrap_or_default(),
            dip: angka(g("dip")),
            dd: angka(g("dd")),
            ket: g("ket").map(teks).unwrap_or_default(),
            pol: opsi(g("pol")),
            e: nan("E"),
            n: nan("N"),
            z: nan("Z"),
            tebal: opsi(g("tebal")),
            col: g("col").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(String::from),
            lain: o.map(|o| o.iter().filter(|(k, _)| !KUNCI.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default(),
        }
    }

    pub fn json(&self) -> J {
        let mut m = Map::new();
        m.insert("id".into(), J::from(self.id));
        m.insert("on".into(), J::Bool(self.on));
        m.insert("kat".into(), J::from(self.kat.clone()));
        m.insert("jenis".into(), J::from(self.jenis.clone()));
        m.insert("nm".into(), J::from(self.nm.clone()));
        m.insert("dip".into(), jn(self.dip));
        m.insert("dd".into(), jn(self.dd));
        m.insert("ket".into(), J::from(self.ket.clone()));
        m.insert("pol".into(), self.pol.map(jn).unwrap_or(J::Null));
        m.insert("E".into(), jn(self.e));
        m.insert("N".into(), jn(self.n));
        m.insert("Z".into(), jn(self.z));
        m.insert("tebal".into(), self.tebal.map(jn).unwrap_or(J::Null));
        if let Some(c) = &self.col {
            m.insert("col".into(), J::from(c.clone()));
        }
        for (k, v) in &self.lain {
            m.insert(k.clone(), v.clone());
        }
        J::Object(m)
    }

    /// lineasi / striasi (`stpLin`): plunge → trend
    pub fn lin(&self) -> bool {
        lin_jenis(&self.jenis)
    }

    /// `stpFmt`: "75/240" atau "35→155"
    pub fn fmt(&self) -> String {
        format!("{}{}{}", crate::bor::js_angka(js_round(self.dip)), if self.lin() { "→" } else { "/" }, pad3(js_round(self.dd)))
    }

    /// `stpCol`
    pub fn warna(&self) -> String {
        if let Some(c) = &self.col {
            return c.clone();
        }
        warna_jenis(&self.jenis).unwrap_or(if self.kat == "vein" { "#f9a825" } else { "#d32f2f" }).into()
    }

    /// strike kaidah tangan kanan
    pub fn strike(&self) -> f64 {
        (self.dd + 270.0) % 360.0
    }
}

pub fn lin_jenis(j: &str) -> bool {
    RE_LIN.is_match(j)
}

pub fn daftar_dari(v: &J) -> Vec<Stp> {
    v.as_array().map(|a| a.iter().map(Stp::dari_json).collect()).unwrap_or_default()
}

pub fn daftar_json(l: &[Stp]) -> J {
    J::Array(l.iter().map(Stp::json).collect())
}

/// `STPID` berikutnya sesudah memuat daftar
pub fn id_berikut(l: &[Stp]) -> u64 {
    l.iter().map(|p| p.id + 1).max().unwrap_or(1).max(1)
}

/// `stpAdd`: id baru, arah dinormalkan, nama otomatis
pub fn tambah(list: &mut Vec<Stp>, id: &mut u64, mut p: Stp) -> usize {
    p.id = *id;
    *id += 1;
    p.dd = ((p.dd % 360.0) + 360.0) % 360.0;
    p.dip = p.dip.clamp(0.0, 90.0);
    if p.nm.is_empty() {
        p.nm = format!("{}-{}", if p.kat == "vein" { "V" } else { "S" }, pad3(p.id as f64));
    }
    list.push(p);
    list.len() - 1
}

/// `csvRows`: deteksi pemisah dari baris pertama berisi, kutip ganda, baris kosong dibuang
pub fn csv_rows(t: &str) -> (Vec<Vec<String>>, char) {
    let t = t.strip_prefix('\u{feff}').unwrap_or(t);
    let first = t.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).find(|l| !l.trim().is_empty()).unwrap_or("");
    let mut dl = ';';
    let mut best = 0;
    for c in [';', '\t', ',', '|'] {
        let n = first.matches(c).count();
        if n > best {
            best = n;
            dl = c;
        }
    }
    let mut r2 = Vec::new();
    let (mut row, mut f, mut q) = (Vec::<String>::new(), String::new(), false);
    let ch: Vec<char> = t.chars().collect();
    let mut i = 0;
    let isi = |row: &Vec<String>| row.iter().any(|v| !v.trim().is_empty());
    while i < ch.len() {
        let c = ch[i];
        if q {
            if c == '"' {
                if ch.get(i + 1) == Some(&'"') {
                    f.push('"');
                    i += 1;
                } else {
                    q = false;
                }
            } else {
                f.push(c);
            }
            i += 1;
            continue;
        }
        if c == '"' {
            q = true;
        } else if c == dl {
            row.push(std::mem::take(&mut f));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && ch.get(i + 1) == Some(&'\n') {
                i += 1;
            }
            row.push(std::mem::take(&mut f));
            if isi(&row) {
                r2.push(std::mem::take(&mut row));
            }
            row.clear();
        } else {
            f.push(c);
        }
        i += 1;
    }
    row.push(f);
    if isi(&row) {
        r2.push(row);
    }
    (r2, dl)
}

/// hasil `stpCsv`
#[derive(Debug, Default, PartialEq)]
pub struct HasilCsv {
    pub ok: usize,
    pub skip: Vec<usize>,
    pub topo: usize,
}

static RE_KAT0: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"vein|urat|kuarsa|quartz").unwrap());
static RE_KATJ: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)vein|urat|stock|kuarsa|hidrotermal").unwrap());
static RE_KATK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(^|[_\s,;])(qz|qtz|quartz|kuarsa|cal|calc|calcite|vein|urat|vn|rd|rhodo)").unwrap());
static RE_KOMA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^-?\d+,\d+$").unwrap());
static RE_HD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s_\-\.()°]+").unwrap());

/// `stpCsv`: tambah (`ganti` = false) atau ganti semua titik struktur. `kd` = kategori bila kolom
/// Kategori / Jenis kosong (`auto`, `geologi`, `vein`); `topo` = RL dari topografi (NaN bila di luar).
pub fn baca_csv(text: &str, ganti: bool, kd: &str, topo: &dyn Fn(f64, f64) -> f64, list: &mut Vec<Stp>, id: &mut u64) -> Result<HasilCsv, String> {
    let (rows, dl) = csv_rows(text);
    if rows.len() < 2 {
        return Err("CSV kosong".into());
    }
    let h: Vec<String> = rows[0].iter().map(|x| RE_HD.replace_all(&x.trim().to_lowercase(), "").into_owned()).collect();
    let fi = |a: &[&str]| h.iter().position(|x| a.contains(&x.as_str()));
    let ix_id = fi(&["id", "nama", "name", "no", "station", "stasiun", "kode", "code", "sta"]);
    let ix_kat = fi(&["kategori", "category", "kelas", "kat"]);
    let ix_jenis = fi(&["jenis", "tipe", "type", "struktur", "structure", "feature"]);
    let ix_e = fi(&["x", "e", "east", "easting", "timur", "coordx", "xcoord"]);
    let ix_n = fi(&["y", "n", "north", "northing", "utara", "coordy", "ycoord"]);
    let ix_z = fi(&["z", "rl", "elev", "elevasi", "elevation", "level"]);
    let ix_dip = fi(&["dip", "kemiringan", "plunge", "dipangle"]);
    let ix_dd = fi(&["dipdir", "dipdirection", "dipazimuth", "dipaz", "dd", "azimuth", "azimut", "az", "trend", "arah", "arahkemiringan"]);
    let ix_strike = fi(&["strike", "jurus"]);
    let ix_tebal = fi(&["tebal", "width", "thickness", "lebar", "tw"]);
    let ix_pol = fi(&["polarity", "polaritas", "pol"]);
    let ix_ket = fi(&["ket", "keterangan", "catatan", "note", "notes", "remark", "remarks", "desc", "deskripsi", "description"]);
    let mut miss: Vec<&str> = Vec::new();
    for (k, ix) in [("E", ix_e), ("N", ix_n), ("dip", ix_dip)] {
        if ix.is_none() {
            miss.push(k);
        }
    }
    if ix_dd.is_none() && ix_strike.is_none() {
        miss.push("dip direction / azimuth / strike");
    }
    if !miss.is_empty() {
        return Err(format!("kolom tidak ditemukan: {} (header: {})", miss.join(", "), rows[0].join(&dl.to_string())));
    }
    // String(r[i]) — sel di luar baris = "undefined" seperti JavaScript
    let sel = |r: &Vec<String>, i: Option<usize>| -> Option<String> { i.map(|i| r.get(i).cloned().unwrap_or_else(|| "undefined".into())) };
    let num = |v: Option<String>| -> f64 {
        let mut v = v.unwrap_or_default().trim().to_string();
        if dl != ',' && RE_KOMA.is_match(&v) {
            v = v.replacen(',', ".", 1);
        }
        parse_float(&v).unwrap_or(f64::NAN)
    };
    if ganti {
        list.clear();
    }
    let mut res = HasilCsv::default();
    for (i, r) in rows.iter().skip(1).enumerate() {
        let (e, n, dip) = (num(sel(r, ix_e)), num(sel(r, ix_n)), num(sel(r, ix_dip)));
        let mut z = if ix_z.is_some() { num(sel(r, ix_z)) } else { f64::NAN };
        let mut dd = if ix_dd.is_some() { num(sel(r, ix_dd)) } else { f64::NAN };
        if !dd.is_finite() && ix_strike.is_some() {
            let s = num(sel(r, ix_strike));
            if s.is_finite() {
                dd = s + 90.0;
            }
        }
        if !e.is_finite() || !n.is_finite() || !dip.is_finite() || !dd.is_finite() {
            res.skip.push(i + 2);
            continue;
        }
        if !z.is_finite() {
            z = topo(e, n);
            if !z.is_finite() {
                res.skip.push(i + 2);
                continue;
            }
            res.topo += 1;
        }
        let jn_ = sel(r, ix_jenis).map(|s| s.trim().to_string()).unwrap_or_default();
        let kt0 = sel(r, ix_kat).map(|s| s.trim().to_lowercase()).unwrap_or_default();
        let kt1 = sel(r, ix_ket).unwrap_or_default();
        let kat = if !kt0.is_empty() {
            if RE_KAT0.is_match(&kt0) { "vein" } else { "geologi" }
        } else if !jn_.is_empty() {
            if RE_KATJ.is_match(&jn_) { "vein" } else { "geologi" }
        } else if kd != "auto" {
            kd
        } else if RE_KATK.is_match(&kt1) {
            "vein"
        } else {
            "geologi"
        };
        let daftar = jenis_kat(kat);
        let jl = jn_.to_lowercase();
        let awal: String = jl.chars().take(4).collect();
        let jenis = daftar
            .iter()
            .find(|j| j.to_lowercase() == jl)
            .or_else(|| daftar.iter().find(|j| !jn_.is_empty() && j.to_lowercase().starts_with(&awal)))
            .map(|s| s.to_string())
            .unwrap_or_else(|| if jn_.is_empty() { daftar[0].to_string() } else { jn_.clone() });
        let tb = if ix_tebal.is_some() { num(sel(r, ix_tebal)) } else { f64::NAN };
        let pl = if ix_pol.is_some() { num(sel(r, ix_pol)) } else { f64::NAN };
        tambah(
            list,
            id,
            Stp {
                pol: Some(pl).filter(|x| x.is_finite()),
                nm: sel(r, ix_id).map(|s| s.trim().to_string()).unwrap_or_default(),
                kat: kat.into(),
                jenis,
                e,
                n,
                z: crate::komposit::to_fixed(z, 2),
                dip,
                dd,
                tebal: Some(tb).filter(|x| x.is_finite()),
                ket: sel(r, ix_ket).map(|s| s.trim().to_string()).unwrap_or_default(),
                ..Stp::default()
            },
        );
        res.ok += 1;
    }
    Ok(res)
}

fn kutip(v: String) -> String {
    if v.contains(['"', ',', ';', '\n']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v
    }
}

/// Ekspor CSV titik struktur (BOM + CRLF), seperti tombol *Ekspor CSV*.
pub fn ekspor_csv(l: &[Stp]) -> String {
    let mut o = vec!["ID,Kategori,Jenis,X,Y,Z,Dip,DipDirection,Strike,Polarity,Tebal,Keterangan".to_string()];
    for p in l {
        let f = [
            p.nm.clone(),
            (if p.kat == "vein" { "Vein" } else { "Geologi" }).into(),
            p.jenis.clone(),
            to_fixed_s(p.e, 2),
            to_fixed_s(p.n, 2),
            to_fixed_s(p.z, 2),
            to_fixed_s(p.dip, 1),
            to_fixed_s(p.dd, 1),
            if p.lin() { String::new() } else { to_fixed_s(p.strike(), 1) },
            p.pol.map(crate::bor::js_angka).unwrap_or_default(),
            p.tebal.map(crate::bor::js_angka).unwrap_or_default(),
            p.ket.clone(),
        ];
        o.push(f.into_iter().map(kutip).collect::<Vec<_>>().join(","));
    }
    format!("\u{feff}{}\r\n", o.join("\r\n"))
}

/// Template CSV (contoh fiktif di sekitar titik acuan project).
pub fn template_csv(o: [f64; 3]) -> String {
    let (e, n, z) = (js_round(o[0]), js_round(o[1]), js_round(o[2]));
    let a = crate::bor::js_angka;
    let l = [
        "ID,Kategori,Jenis,X,Y,Z,Dip,DipDirection,Tebal,Keterangan".to_string(),
        format!("S-001,Geologi,Sesar,{},{},{},75,240,,contoh fiktif (Z kosong = dari topografi)", a(e + 10.0), a(n + 20.0), a(z)),
        format!("S-002,Geologi,Kekar,{},{},,60,130,,contoh fiktif", a(e - 15.0), a(n + 5.0)),
        format!("V-001,Vein,Vein,{},{},{},80,062,0.8,contoh fiktif singkapan vein", a(e + 5.0), a(n - 10.0), a(z)),
        format!("L-001,Geologi,Lineasi / striasi,{},{},{},35,155,,plunge/trend", a(e + 12.0), a(n + 18.0), a(z)),
    ];
    format!("\u{feff}{}\r\n", l.join("\r\n"))
}

// ------------------------------------------------------------------ simbol peta (stpGlyph)

/// Primitif simbol dalam piksel kanvas (x ke kanan, y ke bawah), relatif terhadap titik.
#[derive(Clone, Debug, PartialEq)]
pub enum Prim {
    /// garis (titik a, b, lebar px, putus-putus)
    Garis([f64; 2], [f64; 2], f64, bool),
    /// poligon terisi
    Isi(Vec<[f64; 2]>),
    /// poligon garis tepi (lebar px)
    Tepi(Vec<[f64; 2]>, f64),
    /// lingkaran garis tepi (pusat, jari-jari, lebar)
    Lingkar([f64; 2], f64, f64),
    /// lingkaran terisi
    Bulat([f64; 2], f64),
    /// teks angka dip di posisi ini
    Teks([f64; 2], String),
}

static RE_BED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"bedding|pelapisan|lapisan").unwrap());
static RE_FOL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"foliasi|foliation|cleavage|belahan").unwrap());
static RE_VEINJ: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"vein|veinlet|stockwork|hidrotermal|kontak vein|urat").unwrap());

/// `stpGlyph` (k = 1): simbol gaya USGS untuk satu pengukuran.
pub fn glyph(jenis: &str, kat: &str, dip: f64, dd: f64, angka: bool) -> Vec<Prim> {
    let k = 1.0;
    let u = |a: f64| [(a * std::f64::consts::PI / 180.0).sin(), -(a * std::f64::consts::PI / 180.0).cos()];
    let (dv, sv) = (u(dd), u(dd - 90.0));
    let (ls, t) = (11.0 * k, 7.0 * k);
    let j = jenis.to_lowercase();
    let lin = lin_jenis(&j);
    let dip = if dip.is_finite() { dip } else { 0.0 };
    let (hor, ver) = (!lin && dip <= 2.0, !lin && dip >= 88.0);
    let p = |a: f64, b: f64| [dv[0] * a + sv[0] * b, dv[1] * a + sv[1] * b];
    let mut o: Vec<Prim> = Vec::new();
    let ln = |o: &mut Vec<Prim>, a: [f64; 2], b: [f64; 2], w: f64| o.push(Prim::Garis(a, b, w * k, false));
    let s = |o: &mut Vec<Prim>, w: f64| o.push(Prim::Garis(p(0.0, -ls), p(0.0, ls), w * k, false));
    let mut tx: Option<[f64; 2]> = None;
    if lin {
        ln(&mut o, p(-ls * 0.9, 0.0), p(ls * 0.7, 0.0), 2.0);
        o.push(Prim::Isi(vec![p(ls * 1.35, 0.0), p(ls * 0.6, 3.2 * k), p(ls * 0.6, -3.2 * k)]));
        tx = Some(p(ls * 1.35 + 7.0 * k, 0.0));
    } else if RE_BED.is_match(&j) {
        if hor {
            o.push(Prim::Lingkar([0.0, 0.0], 5.5 * k, 1.6 * k));
            ln(&mut o, p(-5.5 * k, 0.0), p(5.5 * k, 0.0), 1.4);
            ln(&mut o, p(0.0, -5.5 * k), p(0.0, 5.5 * k), 1.4);
        } else {
            s(&mut o, 2.2);
            ln(&mut o, p(0.0, 0.0), p(t, 0.0), 2.2);
            if ver {
                ln(&mut o, p(0.0, 0.0), p(-t, 0.0), 2.2);
            } else {
                tx = Some(p(t + 7.0 * k, 0.0));
            }
        }
    } else if RE_FOL.is_match(&j) {
        if hor {
            s(&mut o, 2.0);
            ln(&mut o, p(0.0, -ls * 0.5), p(0.0, ls * 0.5), 2.0);
            ln(&mut o, p(-ls * 0.5, 0.0), p(ls * 0.5, 0.0), 2.0);
        } else {
            s(&mut o, 2.0);
            o.push(Prim::Isi(vec![p(0.0, -3.6 * k), p(0.0, 3.6 * k), p(t * 1.25, 0.0)]));
            if ver {
                o.push(Prim::Isi(vec![p(0.0, -3.6 * k), p(0.0, 3.6 * k), p(-t * 1.25, 0.0)]));
            } else {
                tx = Some(p(t * 1.25 + 7.0 * k, 0.0));
            }
        }
    } else if j.contains("shear") {
        s(&mut o, 2.0);
        o.push(Prim::Tepi(vec![p(0.0, -3.6 * k), p(0.0, 3.6 * k), p(t * 1.25, 0.0)], 1.4 * k));
        ln(&mut o, p(0.0, -ls * 0.55), p(0.0, ls * 0.55), 3.4);
        if !ver {
            tx = Some(p(t * 1.25 + 7.0 * k, 0.0));
        } else {
            o.push(Prim::Tepi(vec![p(0.0, -3.6 * k), p(0.0, 3.6 * k), p(-t * 1.25, 0.0)], 1.4 * k));
        }
    } else if j.contains("kekar") || j.contains("joint") {
        if hor {
            o.push(Prim::Lingkar([0.0, 0.0], 5.0 * k, 1.6 * k));
            ln(&mut o, p(0.0, -ls), p(0.0, ls), 1.6);
        } else {
            s(&mut o, 1.7);
            if ver {
                ln(&mut o, p(-t, 0.0), p(t, 0.0), 1.7);
            } else {
                ln(&mut o, p(0.0, 0.0), p(t, 0.0), 1.7);
                o.push(Prim::Tepi(vec![p(t, -2.0 * k), p(t, 2.0 * k), p(t + 3.2 * k, 2.0 * k), p(t + 3.2 * k, -2.0 * k)], 1.4 * k));
                tx = Some(p(t + 10.0 * k, 0.0));
            }
        }
    } else if j.contains("sesar") || j.contains("fault") {
        let dg = j.contains("dugaan") || j.contains("inferred");
        o.push(Prim::Garis(p(0.0, -ls), p(0.0, ls), 2.6 * k, dg));
        if ver {
            ln(&mut o, p(-t, 0.0), p(t, 0.0), 2.2);
        } else {
            ln(&mut o, p(0.0, 0.0), p(t, 0.0), 2.2);
            o.push(Prim::Isi(vec![p(t + 4.0 * k, 0.0), p(t - k, 2.8 * k), p(t - k, -2.8 * k)]));
            tx = Some(p(t + 11.0 * k, 0.0));
        }
    } else if kat == "vein" || RE_VEINJ.is_match(&j) {
        if j.contains("stockwork") {
            ln(&mut o, p(-2.0 * k, -ls), p(-2.0 * k, ls), 1.6);
            ln(&mut o, p(2.0 * k, -ls), p(2.0 * k, ls), 1.6);
        } else {
            s(&mut o, if j.contains("veinlet") { 2.0 } else { 3.4 });
        }
        o.push(Prim::Isi(vec![p(0.0, -4.2 * k), p(2.6 * k, 0.0), p(0.0, 4.2 * k), p(-2.6 * k, 0.0)]));
        if ver {
            ln(&mut o, p(-t, 0.0), p(t, 0.0), 2.0);
        } else {
            ln(&mut o, p(0.0, 0.0), p(t, 0.0), 2.0);
            o.push(Prim::Bulat(p(t, 0.0), 1.9 * k));
            tx = Some(p(t + 8.0 * k, 0.0));
        }
    } else {
        s(&mut o, 2.0);
        if !ver {
            ln(&mut o, p(0.0, 0.0), p(t, 0.0), 2.0);
            tx = Some(p(t + 7.0 * k, 0.0));
        } else {
            ln(&mut o, p(-t, 0.0), p(t, 0.0), 2.0);
        }
    }
    if angka {
        if let Some(tx) = tx {
            o.push(Prim::Teks(tx, crate::bor::js_angka(js_round(dip))));
        }
    }
    o
}

// ------------------------------------------------------------------ tampilan 3D

/// Pengaturan tampilan titik struktur (isian `stpm`, `stpsz`, `stplab`, `stppl`, `stpph`, `stppm`, `stppo`,
/// centang kelompok `stkg` / `stkv`).
#[derive(Clone, Debug, PartialEq)]
pub struct GayaStp {
    /// both | disk | plsym | pl | sym
    pub mode: String,
    pub sz: f64,
    pub lab: bool,
    pub pl: f64,
    pub ph: f64,
    /// c | d | u
    pub pm: String,
    pub op: f64,
    pub kg: bool,
    pub kv: bool,
}

impl Default for GayaStp {
    fn default() -> Self {
        GayaStp { mode: "both".into(), sz: 4.0, lab: true, pl: 30.0, ph: 20.0, pm: "c".into(), op: 0.55, kg: true, kv: true }
    }
}

impl GayaStp {
    /// kelompok geologi / vein tampil (`stKatOn`)
    pub fn kat_on(&self, kat: &str) -> bool {
        if kat == "vein" {
            self.kv
        } else {
            self.kg
        }
    }
    pub fn tanda(&self) -> String {
        format!("{self:?}")
    }
}

// ------------------------------------------------------------------ bidang struktur (STR)

use crate::lapangan::Struktur;

/// `eig3` (Jacobi 3×3 simetris, versi kedua HTML yang berlaku): nilai diri + vektor diri (kolom)
pub fn eig3(c: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut a = c;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..50 {
        let (mut p, mut q, mut mx) = (0, 1, a[0][1].abs());
        if a[0][2].abs() > mx {
            mx = a[0][2].abs();
            p = 0;
            q = 2;
        }
        if a[1][2].abs() > mx {
            mx = a[1][2].abs();
            p = 1;
            q = 2;
        }
        if mx < 1e-12 {
            break;
        }
        let th = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
        let t = (if th >= 0.0 { 1.0 } else { -1.0 }) / (th.abs() + (th * th + 1.0).sqrt());
        let c = 1.0 / (t * t + 1.0).sqrt();
        let s = t * c;
        for k in 0..3 {
            let (x, y) = (a[k][p], a[k][q]);
            a[k][p] = c * x - s * y;
            a[k][q] = s * x + c * y;
        }
        for k in 0..3 {
            let (x, y) = (a[p][k], a[q][k]);
            a[p][k] = c * x - s * y;
            a[q][k] = s * x + c * y;
        }
        for k in 0..3 {
            let (x, y) = (v[k][p], v[k][q]);
            v[k][p] = c * x - s * y;
            v[k][q] = s * x + c * y;
        }
    }
    ([a[0][0], a[1][1], a[2][2]], [0, 1, 2].map(|j| [v[0][j], v[1][j], v[2][j]]))
}

/// arah strike (u), dip (d), normal (n) (`stDirs`)
pub fn st_dirs(strike: f64, dip: f64) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let r = std::f64::consts::PI / 180.0;
    let (a, dd, dp) = (strike * r, (strike + 90.0) * r, dip * r);
    let u = [a.sin(), a.cos(), 0.0];
    let d = [dp.cos() * dd.sin(), dp.cos() * dd.cos(), -dp.sin()];
    let n = [u[1] * d[2] - u[2] * d[1], u[2] * d[0] - u[0] * d[2], u[0] * d[1] - u[1] * d[0]];
    (u, d, n)
}

/// hasil `stFit`
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub strike: f64,
    pub dip: f64,
    pub l: f64,
    pub h: f64,
    pub plan: f64,
    pub w2: f64,
}

/// `stFit`: bidang terbaik (PCA) melalui titik-titik, ukuran L × H minimal minL / minH
pub fn st_fit(p: &[[f64; 3]], min_l: f64, min_h: f64) -> Fit {
    let nf = p.len() as f64;
    let mut c = [0.0; 3];
    for q in p {
        for k in 0..3 {
            c[k] += q[k];
        }
    }
    for k in 0..3 {
        c[k] /= nf;
    }
    let mut m = [[0.0; 3]; 3];
    for q in p {
        let v = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
        for a in 0..3 {
            for b in 0..3 {
                m[a][b] += v[a] * v[b];
            }
        }
    }
    let (val, vec) = eig3(m);
    let mut o = [0usize, 1, 2];
    o.sort_by(|&a, &b| val[a].partial_cmp(&val[b]).unwrap_or(std::cmp::Ordering::Equal));
    let mut n = vec[o[0]];
    if n[2] < 0.0 {
        n = n.map(|x| -x);
    }
    let dip = n[2].abs().min(1.0).acos() * 180.0 / std::f64::consts::PI;
    let ddir = (n[0].atan2(n[1]) * 180.0 / std::f64::consts::PI + 360.0) % 360.0;
    let strike = if dip < 0.5 { 0.0 } else { (ddir + 270.0) % 360.0 };
    let (strike, dip) = (crate::komposit::to_fixed(strike, 1), crate::komposit::to_fixed(dip, 1));
    let (u, d, _) = st_dirs(strike, dip);
    let (mut a0, mut a1, mut b0, mut b1) = (1e9f64, -1e9f64, 1e9f64, -1e9f64);
    for q in p {
        let v = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
        let a = v[0] * u[0] + v[1] * u[1] + v[2] * u[2];
        let b = v[0] * d[0] + v[1] * d[1] + v[2] * d[2];
        a0 = a0.min(a);
        a1 = a1.max(a);
        b0 = b0.min(b);
        b1 = b1.max(b);
    }
    let (am, bm) = ((a0 + a1) / 2.0, (b0 + b1) / 2.0);
    let v1 = val[o[1]];
    Fit {
        e: c[0] + u[0] * am + d[0] * bm,
        n: c[1] + u[1] * am + d[1] * bm,
        z: c[2] + u[2] * am + d[2] * bm,
        strike,
        dip,
        l: crate::komposit::to_fixed(min_l.max(a1 - a0), 1),
        h: crate::komposit::to_fixed(min_h.max(b1 - b0), 1),
        plan: val[o[0]] / if v1 != 0.0 && !v1.is_nan() { v1 } else { 1.0 },
        w2: (v1.max(0.0) / nf).sqrt(),
    }
}

fn obj(pasangan: Vec<(&str, J)>) -> Map<String, J> {
    pasangan.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

/// `stAdd`: struktur baru (id berikutnya) dari kunci-kunci `o` (urutan seperti HTML)
pub fn st_baru(id: &mut u64, o: Vec<(&str, J)>) -> Struktur {
    let mut m = obj(vec![("id", J::from(*id)), ("on", J::Bool(true)), ("col", J::from("#7e57c2")), ("st", J::from("diterima")), ("note", J::from("")), ("warn", J::Bool(false))]);
    *id += 1;
    for (k, v) in o {
        m.insert(k.into(), v);
    }
    Struktur::dari_json(&J::Object(m))
}

fn kunci_fit(f: &Fit, plan: bool) -> Vec<(&'static str, J)> {
    let mut v = vec![("E", jn(f.e)), ("N", jn(f.n)), ("Z", jn(f.z)), ("strike", jn(f.strike)), ("dip", jn(f.dip)), ("L", jn(f.l)), ("H", jn(f.h))];
    if plan {
        v.push(("plan", jn(f.plan)));
        v.push(("w2", jn(f.w2)));
    }
    v
}

/// bidang dari jejak datar a → b: dip & tinggi dari isian, pusat digeser setengah tinggi ke arah dip
pub fn bidang_jejak(a: [f64; 3], b: [f64; 3], z: f64, dip: f64, h: f64) -> Fit {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let strike = crate::komposit::to_fixed((dx.atan2(dy) * 180.0 / std::f64::consts::PI + 360.0) % 360.0, 1);
    let (_, d, _) = st_dirs(strike, dip);
    Fit {
        e: (a[0] + b[0]) / 2.0 + d[0] * h / 2.0,
        n: (a[1] + b[1]) / 2.0 + d[1] * h / 2.0,
        z: z + d[2] * h / 2.0,
        strike,
        dip,
        l: crate::komposit::to_fixed(dx.hypot(dy), 1),
        h,
        plan: f64::NAN,
        w2: f64::NAN,
    }
}

/// struktur gambar manual (tekan–tarik–lepas di 3D); None bila jejak < 2 m
pub fn st_manual(id: &mut u64, a: [f64; 3], b: [f64; 3], dip: f64, h: f64) -> Option<Struktur> {
    if (b[0] - a[0]).hypot(b[1] - a[1]) < 2.0 {
        return None;
    }
    let f = bidang_jejak(a, b, (a[2] + b[2]) / 2.0, dip.clamp(1.0, 90.0), h);
    let nm = format!("Struktur manual {id}");
    let mut o = kunci_fit(&f, false);
    o.extend([("nm", J::from(nm)), ("src", J::from("manual")), ("col", J::from("#ad1457")), ("ev", J::from("digambar geologist"))]);
    Some(st_baru(id, o))
}

/// nama berkas tanpa ekstensi (`bnm`)
pub fn bnm(nm: &str) -> String {
    match nm.rfind('.') {
        Some(i) if i > 0 => nm[..i].to_string(),
        _ => nm.to_string(),
    }
}

/// Impor bidang struktur (`stimp`): .msh / .dtm (+ .str) / .obj / .dxf 3DFACE = mesh; .str / .dxf garis =
/// jejak datar (dip & tinggi dari isian) atau bidang hasil fit. Mengembalikan struktur baru + pesan per berkas.
pub fn impor_bidang(berkas: &[(String, Vec<u8>)], dip: f64, h: f64, id: &mut u64) -> (Vec<Struktur>, Vec<(String, bool)>) {
    let ext = |n: &str| crate::wireframe::ext(n);
    let strs: Vec<(String, Vec<u8>)> = berkas.iter().filter(|(n, _)| ext(n) == "str").cloned().collect();
    let ada_dtm = berkas.iter().any(|(n, _)| ext(n) == "dtm");
    let (mut out, mut msg) = (Vec::new(), Vec::new());
    for (nm, isi) in berkas {
        let x = ext(nm);
        let r: anyhow::Result<()> = (|| {
            let teks_3df = x == "dxf" && String::from_utf8_lossy(isi).contains("3DFACE");
            if matches!(x.as_str(), "msh" | "dtm" | "obj") || teks_3df {
                let m = match x.as_str() {
                    "msh" => crate::wireframe::baca_msh(isi, nm)?,
                    "dtm" => crate::wireframe::baca_dtm(isi, nm, &strs)?,
                    "obj" => crate::wireframe::baca_obj(&String::from_utf8_lossy(isi), nm)?,
                    _ => crate::wireframe::baca_dxf_mesh(&String::from_utf8_lossy(isi), nm)?,
                };
                let p: Vec<[f64; 3]> = m.v.chunks_exact(3).map(|q| [q[0], q[1], q[2]]).collect();
                let f = st_fit(&p, 0.0, 0.0);
                let mut o = kunci_fit(&f, true);
                let mesh = serde_json::json!({ "v": m.v.iter().map(|&x| jn(x)).collect::<Vec<_>>(), "t": m.t });
                o.extend([("nm", J::from(bnm(nm))), ("src", J::from("impor")), ("col", J::from("#5d4037")), ("mesh", mesh), ("ev", J::from(nm.clone()))]);
                out.push(st_baru(id, o));
                msg.push((format!("{nm}: mesh"), false));
                return Ok(());
            }
            if x == "str" && ada_dtm {
                return Ok(());
            }
            let ls = crate::impor::str_read(isi, nm)?;
            let mut k = 0;
            for l in &ls {
                if l.len() < 2 {
                    continue;
                }
                let zs: Vec<f64> = l.iter().map(|p| p[2]).collect();
                let (z0, z1) = zs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &z| (a.min(z), b.max(z)));
                let datar = z1 - z0 < 2.0;
                let f = if datar { bidang_jejak(l[0], l[l.len() - 1], zs[0], dip, h) } else { st_fit(l, 10.0, 10.0) };
                let mut o = kunci_fit(&f, !datar);
                let nama = if ls.len() > 1 {
                    k += 1;
                    format!("{} #{k}", bnm(nm))
                } else {
                    bnm(nm)
                };
                o.extend([("nm", J::from(nama)), ("src", J::from("impor")), ("col", J::from("#5d4037")), ("ev", J::from(format!("{nm}{}", if datar { " (jejak, dip dari isian)" } else { " (bidang hasil fit)" })))]);
                out.push(st_baru(id, o));
            }
            msg.push((format!("{nm}: {} string", ls.len()), false));
            Ok(())
        })();
        if let Err(e) = r {
            msg.push((format!("{nm}: {e}"), true));
        }
    }
    (out, msg)
}

fn nomor(x: f64) -> String {
    crate::bor::js_angka(x)
}

/// Ekspor bidang terdaftar (bukan usulan): `csv`, `str` (tanggal YYYY-MM-DD), `dxf` (3DFACE). Tanpa BOM, CRLF.
pub fn ekspor_bidang(l: &[Struktur], jenis: &str, tanggal: &str) -> Option<String> {
    let r: Vec<&Struktur> = l.iter().filter(|s| !s.usulan).collect();
    if r.is_empty() {
        return None;
    }
    let k2 = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    Some(match jenis {
        "csv" => {
            let mut o = vec!["Nama,Sumber,Easting,Northing,RL,Strike,Dip,Dip_direction,Panjang,Tinggi,Catatan".to_string()];
            for s in &r {
                o.push(
                    [k2(&s.nm), s.src.clone(), to_fixed_s(s.e, 2), to_fixed_s(s.n, 2), to_fixed_s(s.z, 2), nomor(s.strike), nomor(s.dip), to_fixed_s((s.strike + 90.0) % 360.0, 1), nomor(s.l), nomor(s.h), k2(&s.note)].join(","),
                );
            }
            o.join("\r\n")
        }
        "str" => {
            let mut o = vec![format!("struktur,{tanggal},,"), "0, 0.000, 0.000, 0.000,".to_string()];
            for (i, s) in r.iter().enumerate() {
                if s.mesh.is_none() {
                    let q = s.quad();
                    for p in q.iter().chain(std::iter::once(&q[0])) {
                        o.push(format!("{}, {}, {}, {}, {}", i + 1, to_fixed_s(p[1], 3), to_fixed_s(p[0], 3), to_fixed_s(p[2], 3), s.nm.replace(',', " ")));
                    }
                }
                o.push("0, 0.000, 0.000, 0.000,".into());
            }
            o.push("0, 0.000, 0.000, 0.000, END".into());
            o.join("\r\n")
        }
        _ => {
            static RE_LAY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^A-Za-z0-9_-]").unwrap());
            let mut o: Vec<String> = ["0", "SECTION", "2", "ENTITIES"].map(String::from).to_vec();
            for s in &r {
                if s.mesh.is_some() {
                    continue;
                }
                let lay: String = RE_LAY.replace_all(&s.nm, "_").chars().take(30).collect();
                o.extend(["0".into(), "3DFACE".into(), "8".into(), lay]);
                for (k, p) in s.quad().iter().enumerate() {
                    o.extend([(10 + k).to_string(), to_fixed_s(p[0], 3), (20 + k).to_string(), to_fixed_s(p[1], 3), (30 + k).to_string(), to_fixed_s(p[2], 3)]);
                }
            }
            o.extend(["0", "ENDSEC", "0", "EOF"].map(String::from));
            o.join("\r\n")
        }
    })
}

/// bagian `struktur` project: { list (tanpa usulan), tolak, codes }
pub fn struktur_json(l: &[Struktur], tolak: &[String], codes: &str) -> J {
    serde_json::json!({ "list": l.iter().filter(|s| !s.usulan).map(Struktur::json).collect::<Vec<_>>(), "tolak": tolak, "codes": codes })
}

/// `STRID` berikutnya
pub fn id_bidang(l: &[Struktur]) -> u64 {
    l.iter().map(|s| s.id + 1).max().unwrap_or(1).max(1)
}

/// `bidangDari`: bidang dari jejak struktur pemetaan (`sl`). dip / dd dari atribut, bila kosong dari bentuk 3D jejak
/// (≥ 4 titik, cukup datar & lebar), bila tidak bisa dari `isian` (dip, dd). `Err(true)` = perlu isian; `Err(false)` = < 2 titik.
pub fn bidang_dari(f: &crate::lapangan::Fitur, isian: Option<(f64, f64)>) -> Result<(Fit, &'static str), bool> {
    let p: Vec<[f64; 3]> = f.pts.iter().filter(|p| p.iter().all(|x| x.is_finite())).copied().collect();
    if p.len() < 2 {
        return Err(false);
    }
    let nf = p.len() as f64;
    let c = p.iter().fold([0.0; 3], |a, q| [a[0] + q[0], a[1] + q[1], a[2] + q[2]]).map(|x| x / nf);
    let ada = |k: &str| !f.attr_s(k).is_empty() && f.attr_n(k).is_finite();
    let (mut dip, mut dd, mut asal) = (f.attr_n("dip"), f.attr_n("dd"), "atribut");
    if !(ada("dip") && ada("dd")) {
        let mut ok = false;
        if p.len() >= 4 {
            let g = st_fit(&p, 0.0, 0.0);
            if g.plan < 0.02 && g.w2 > 1.0 {
                (dip, dd, asal, ok) = (g.dip, (g.strike + 90.0) % 360.0, "bentuk 3D jejak", true);
            }
        }
        if !ok {
            match isian {
                Some((a, b)) if (0.0..=90.0).contains(&a) && b.is_finite() => (dip, dd, asal) = (a, b.rem_euclid(360.0), "isian"),
                _ => return Err(true),
            }
        }
    }
    let strike = crate::komposit::to_fixed((dd + 270.0) % 360.0, 1);
    let dip = crate::komposit::to_fixed(dip, 1);
    let (u, d, _) = st_dirs(strike, dip);
    let (mut a0, mut a1) = (1e9f64, -1e9f64);
    for q in &p {
        let a = (q[0] - c[0]) * u[0] + (q[1] - c[1]) * u[1] + (q[2] - c[2]) * u[2];
        a0 = a0.min(a);
        a1 = a1.max(a);
    }
    let l = 10f64.max(a1 - a0);
    let h = 20f64.max(js_round(l / 2.0));
    let am = (a0 + a1) / 2.0;
    let fit = Fit { e: c[0] + u[0] * am + d[0] * h / 2.0, n: c[1] + u[1] * am + d[1] * h / 2.0, z: c[2] + u[2] * am + d[2] * h / 2.0, strike, dip, l: crate::komposit::to_fixed(l, 1), h, plan: f64::NAN, w2: f64::NAN };
    Ok((fit, asal))
}

/// arah jejak (PCA horizontal) untuk saran isian `70/<tr+90>`
pub fn arah_jejak(f: &crate::lapangan::Fitur) -> f64 {
    let p: Vec<&[f64; 3]> = f.pts.iter().filter(|p| p.iter().all(|x| x.is_finite())).collect();
    let nf = p.len().max(1) as f64;
    let (cx, cy) = (p.iter().map(|q| q[0]).sum::<f64>() / nf, p.iter().map(|q| q[1]).sum::<f64>() / nf);
    let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
    for q in &p {
        let (x, y) = (q[0] - cx, q[1] - cy);
        sxx += x * x;
        sxy += x * y;
        syy += y * y;
    }
    let th = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    ((90.0 - th * 180.0 / std::f64::consts::PI) % 180.0 + 180.0) % 180.0
}

/// `stDariJejak`: jadikan / perbarui bidang struktur dari jejak `f`; mengembalikan indeks di `l`
pub fn st_dari_jejak(l: &mut Vec<Struktur>, id: &mut u64, f: &crate::lapangan::Fitur, isian: Option<(f64, f64)>) -> Result<usize, bool> {
    let (o, asal) = bidang_dari(f, isian)?;
    let ada = l.iter().position(|s| s.j.get("fmId").and_then(|v| v.as_i64()) == Some(f.id));
    let jen = f.attr_s("jenis");
    let ev = format!("{} · dip/arah dari {asal}", if jen.is_empty() { "jejak struktur" } else { &jen });
    let (col, lh) = match ada {
        Some(i) => (J::from(l[i].json()["col"].clone()), (l[i].l, l[i].h)),
        None => (J::from("#d32f2f"), (o.l, o.h)),
    };
    let isi: Vec<(&str, J)> = vec![
        ("nm", J::from(f.nm.clone())),
        ("src", J::from("pemetaan")),
        ("fmId", J::from(f.id)),
        ("kat", J::from("geologi")),
        ("col", col),
        ("ev", J::from(ev)),
        ("E", jn(o.e)),
        ("N", jn(o.n)),
        ("Z", jn(o.z)),
        ("strike", jn(o.strike)),
        ("dip", jn(o.dip)),
        ("L", jn(lh.0)),
        ("H", jn(lh.1)),
    ];
    Ok(match ada {
        Some(i) => {
            let mut j = l[i].json();
            for (k, v) in isi {
                j[k] = v;
            }
            l[i] = Struktur::dari_json(&j);
            i
        }
        None => {
            l.push(st_baru(id, isi));
            l.len() - 1
        }
    })
}

const DIR16: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];
/// `dirN`: arah mata angin 16 arah
pub fn dir_n(a: f64) -> &'static str {
    DIR16[(js_round(a.rem_euclid(360.0) / 22.5) as i64).rem_euclid(16) as usize]
}

/// `SRCN`: nama sumber struktur
pub fn nama_sumber(src: &str) -> &str {
    match src {
        "pemetaan" => "dari jejak pemetaan",
        "deck" => "deck 11 Nov",
        "usul_end" => "usulan: ujung ore",
        "usul_off" => "usulan: pergeseran",
        "usul_log" => "usulan: log sesar",
        "usul_par" => "usulan: paralel",
        "manual" => "gambar manual",
        "impor" => "impor",
        s => s,
    }
}
