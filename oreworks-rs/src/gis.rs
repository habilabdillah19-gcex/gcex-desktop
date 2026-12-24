//! Arsip GIS: ZIP (`zipTulis` / `zipBaca`), DBF (`dbfTulis` / `dbfBaca`), Shapefile (`shpTulis` / `shpBaca`)
//! dan pembaca tabel MapInfo native (`MITAB`: .TAB + .DAT + .MAP + .ID, .WOR) — port langsung versi HTML.

use crate::bor::js_angka;
use crate::komposit::{to_fixed, to_fixed_s};
use crate::pemetaan::js_str;
use regex::Regex;
use serde_json::{json, Map, Value as J};
use std::sync::LazyLock;

// ------------------------------------------------------------------ teks

const CP1252: [u16; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022,
    0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
];

/// `TextDecoder('windows-1252')`
pub fn dek_1252(b: &[u8]) -> String {
    b.iter().map(|&c| if (0x80..0xA0).contains(&c) { char::from_u32(CP1252[(c - 0x80) as usize] as u32).unwrap_or('\u{fffd}') } else { c as char }).collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dek {
    Utf8,
    W1252,
}
impl Dek {
    pub fn dek(self, b: &[u8]) -> String {
        match self {
            Dek::Utf8 => String::from_utf8_lossy(b).into_owned(),
            Dek::W1252 => dek_1252(b),
        }
    }
}

/// `num` blok Arsip GIS ⇄ Pemetaan (0.25.0)
pub fn num(v: &J) -> f64 {
    match v {
        J::Null => f64::NAN,
        J::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        J::String(s) if s.is_empty() => f64::NAN,
        _ => {
            static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(-?\d+),(\d+)$").unwrap());
            let s = js_str(v);
            let s = s.trim();
            let s = RE.replace(s, "$1.$2");
            if s.is_empty() {
                f64::NAN
            } else {
                crate::saring::js_angka(&s)
            }
        }
    }
}

/// angka JS → JSON (bulat tetap bulat)
pub fn jn(x: f64) -> J {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 9e15 {
        J::from(x as i64)
    } else {
        json!(x)
    }
}

// ------------------------------------------------------------------ ZIP

static CRC: LazyLock<[u32; 256]> = LazyLock::new(|| {
    let mut t = [0u32; 256];
    for (n, e) in t.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
        }
        *e = c;
    }
    t
});
pub fn crc32(u: &[u8]) -> u32 {
    let mut c = 0xFFFFFFFFu32;
    for &b in u {
        c = CRC[((c ^ b as u32) & 255) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFFFFFF
}

/// `zipTulis` (metode store, nama UTF-8)
pub fn zip_tulis(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut cd, mut off) = (Vec::new(), Vec::new(), 0u32);
    for (nm, d) in files {
        let n = nm.as_bytes();
        let c = crc32(d);
        let mut h = [0u8; 30];
        h[0..4].copy_from_slice(&0x04034b50u32.to_le_bytes());
        h[4..6].copy_from_slice(&20u16.to_le_bytes());
        h[6..8].copy_from_slice(&0x0800u16.to_le_bytes());
        h[14..18].copy_from_slice(&c.to_le_bytes());
        h[18..22].copy_from_slice(&(d.len() as u32).to_le_bytes());
        h[22..26].copy_from_slice(&(d.len() as u32).to_le_bytes());
        h[26..28].copy_from_slice(&(n.len() as u16).to_le_bytes());
        out.extend_from_slice(&h);
        out.extend_from_slice(n);
        out.extend_from_slice(d);
        let mut e = [0u8; 46];
        e[0..4].copy_from_slice(&0x02014b50u32.to_le_bytes());
        e[4..6].copy_from_slice(&20u16.to_le_bytes());
        e[6..8].copy_from_slice(&20u16.to_le_bytes());
        e[8..10].copy_from_slice(&0x0800u16.to_le_bytes());
        e[16..20].copy_from_slice(&c.to_le_bytes());
        e[20..24].copy_from_slice(&(d.len() as u32).to_le_bytes());
        e[24..28].copy_from_slice(&(d.len() as u32).to_le_bytes());
        e[28..30].copy_from_slice(&(n.len() as u16).to_le_bytes());
        e[42..46].copy_from_slice(&off.to_le_bytes());
        cd.extend_from_slice(&e);
        cd.extend_from_slice(n);
        off += (30 + n.len() + d.len()) as u32;
    }
    let cs = cd.len() as u32;
    out.extend_from_slice(&cd);
    let mut z = [0u8; 22];
    z[0..4].copy_from_slice(&0x06054b50u32.to_le_bytes());
    z[8..10].copy_from_slice(&(files.len() as u16).to_le_bytes());
    z[10..12].copy_from_slice(&(files.len() as u16).to_le_bytes());
    z[12..16].copy_from_slice(&cs.to_le_bytes());
    z[16..20].copy_from_slice(&off.to_le_bytes());
    out.extend_from_slice(&z);
    out
}

fn u16_(u: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_le_bytes(u.get(p..p + 2)?.try_into().ok()?))
}
fn u32_(u: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_le_bytes(u.get(p..p + 4)?.try_into().ok()?))
}
fn i16_(u: &[u8], p: usize) -> Option<i16> {
    Some(i16::from_le_bytes(u.get(p..p + 2)?.try_into().ok()?))
}
fn i32_(u: &[u8], p: usize) -> Option<i32> {
    Some(i32::from_le_bytes(u.get(p..p + 4)?.try_into().ok()?))
}
fn i32b(u: &[u8], p: usize) -> Option<i32> {
    Some(i32::from_be_bytes(u.get(p..p + 4)?.try_into().ok()?))
}
fn f64_(u: &[u8], p: usize) -> Option<f64> {
    Some(f64::from_le_bytes(u.get(p..p + 8)?.try_into().ok()?))
}

/// `zipBaca` (store + deflate)
pub fn zip_baca(u: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let rusak = || "ZIP rusak".to_string();
    let mut e = None;
    if u.len() >= 22 {
        let lo = u.len().saturating_sub(65600);
        let mut i = u.len() - 22;
        loop {
            if u32_(u, i) == Some(0x06054b50) {
                e = Some(i);
                break;
            }
            if i == lo || i == 0 {
                break;
            }
            i -= 1;
        }
    }
    let e = e.ok_or("Bukan berkas ZIP")?;
    let n = u16_(u, e + 10).ok_or_else(rusak)?;
    let mut p = u32_(u, e + 16).ok_or_else(rusak)? as usize;
    let mut out = Vec::new();
    for _ in 0..n {
        if u32_(u, p) != Some(0x02014b50) {
            break;
        }
        let g = |o: usize| u16_(u, p + o).ok_or_else(rusak);
        let (fl, met, nl, xl, cl) = (g(8)?, g(10)?, g(28)? as usize, g(30)? as usize, g(32)? as usize);
        let cs = u32_(u, p + 20).ok_or_else(rusak)? as usize;
        let lo = u32_(u, p + 42).ok_or_else(rusak)? as usize;
        let nb = u.get(p + 46..p + 46 + nl).ok_or_else(rusak)?;
        let nm = if fl & 0x800 != 0 { String::from_utf8_lossy(nb).into_owned() } else { dek_1252(nb) };
        p += 46 + nl + xl + cl;
        if nm.ends_with('/') {
            continue;
        }
        let ln = u16_(u, lo + 26).ok_or_else(rusak)? as usize;
        let lx = u16_(u, lo + 28).ok_or_else(rusak)? as usize;
        let d0 = lo + 30 + ln + lx;
        let raw = u.get(d0..(d0 + cs).min(u.len())).ok_or_else(rusak)?;
        let d = match met {
            0 => raw.to_vec(),
            8 => {
                use std::io::Read;
                let mut v = Vec::new();
                flate2::read::DeflateDecoder::new(raw).read_to_end(&mut v).map_err(|x| x.to_string())?;
                v
            }
            m => return Err(format!("Metode kompresi ZIP {m} tidak didukung")),
        };
        out.push((nm, d));
    }
    Ok(out)
}

// ------------------------------------------------------------------ DBF

#[derive(Debug, Clone, PartialEq)]
pub struct Kol {
    pub nm: String,
    pub tp: String,
    pub w: u32,
    pub d: u32,
}
impl Kol {
    pub fn json(&self) -> J {
        json!({"nm": self.nm, "tp": self.tp, "w": self.w, "d": self.d})
    }
    pub fn dari(v: &J) -> Kol {
        Kol {
            nm: v["nm"].as_str().unwrap_or("").into(),
            tp: v["tp"].as_str().unwrap_or("char").into(),
            w: v["w"].as_u64().unwrap_or(0) as u32,
            d: v["d"].as_u64().unwrap_or(0) as u32,
        }
    }
}

/// kolom tulis DBF: `t` 'C' | 'N', `d` desimal
#[derive(Debug, Clone)]
pub struct KolDbf {
    pub nm: String,
    pub t: char,
    pub d: u32,
}

/// `String(nm).normalize('NFKD').replace(/[^\w]/g,'_')` (huruf Latin-1 beraksen → huruf dasar + '_')
fn nama_dbf(s: &str) -> String {
    const DASAR: &str = "AAAAAA_CEEEEIIII_NOOOOO_OUUUUY__aaaaaa_ceeeeiiii_nooooo_ouuuuy_y";
    let mut o = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            o.push(c);
        } else if ('\u{C0}'..='\u{FF}').contains(&c) {
            let b = DASAR.as_bytes()[c as usize - 0xC0] as char;
            if b == '_' {
                o.push('_');
            } else {
                o.push(b);
                o.push('_');
            }
        } else {
            for _ in 0..c.len_utf16() {
                o.push('_');
            }
        }
    }
    o
}

/// `dbfTulis` — `tgl` = (tahun, bulan, hari) header
pub fn dbf_tulis(cols: &[KolDbf], rows: &[Vec<J>], tgl: (i32, u32, u32)) -> Vec<u8> {
    let mut used: Vec<String> = Vec::new();
    let fns: Vec<String> = cols
        .iter()
        .map(|c| {
            let nm = if c.nm.is_empty() { "F".to_string() } else { c.nm.clone() };
            let mut b: String = nama_dbf(&nm).to_uppercase().chars().take(10).collect();
            if b.is_empty() {
                b = "F".into();
            }
            let mut k = 1;
            while used.contains(&b) {
                let s = k.to_string();
                k += 1;
                b = b.chars().take(10 - s.len()).collect::<String>() + &s;
            }
            used.push(b.clone());
            b
        })
        .collect();
    let vals: Vec<Vec<String>> = rows
        .iter()
        .map(|r| {
            cols.iter()
                .enumerate()
                .map(|(j, c)| {
                    let v = r.get(j).unwrap_or(&J::Null);
                    if c.t == 'N' {
                        let x = num(v);
                        if !x.is_finite() {
                            return String::new();
                        }
                        if c.d > 0 { to_fixed_s(x, c.d as usize) } else { js_angka(crate::struktur::js_round(x)) }
                    } else {
                        js_str(v)
                    }
                })
                .collect()
        })
        .collect();
    let ws: Vec<usize> = cols
        .iter()
        .enumerate()
        .map(|(j, c)| {
            let w = vals.iter().map(|r| r[j].len()).max().unwrap_or(0).max(1);
            if c.t == 'N' { (w.max(if c.d > 0 { c.d as usize + 3 } else { 4 })).min(19) } else { w.min(254) }
        })
        .collect();
    let hl = 32 + 32 * cols.len() + 1;
    let rl = 1 + ws.iter().sum::<usize>();
    let mut buf = vec![0u8; hl + rl * rows.len() + 1];
    buf[0] = 3;
    buf[1] = (tgl.0 - 1900) as u8;
    buf[2] = tgl.1 as u8;
    buf[3] = tgl.2 as u8;
    buf[4..8].copy_from_slice(&(rows.len() as u32).to_le_bytes());
    buf[8..10].copy_from_slice(&(hl as u16).to_le_bytes());
    buf[10..12].copy_from_slice(&(rl as u16).to_le_bytes());
    for (j, c) in cols.iter().enumerate() {
        let o = 32 + 32 * j;
        for (k, ch) in fns[j].bytes().enumerate() {
            buf[o + k] = ch;
        }
        buf[o + 11] = c.t as u8;
        buf[o + 16] = ws[j] as u8;
        buf[o + 17] = if c.t == 'N' { c.d as u8 } else { 0 };
    }
    buf[hl - 1] = 0x0D;
    let mut p = hl;
    for r in &vals {
        buf[p] = 0x20;
        p += 1;
        for (j, c) in cols.iter().enumerate() {
            let w = ws[j];
            let b = &r[j].as_bytes()[..r[j].len().min(w)];
            let pad = w - b.len();
            if c.t == 'N' {
                buf[p..p + pad].fill(0x20);
                buf[p + pad..p + w].copy_from_slice(b);
            } else {
                buf[p..p + b.len()].copy_from_slice(b);
                buf[p + b.len()..p + w].fill(0x20);
            }
            p += w;
        }
    }
    buf[p] = 0x1A;
    buf
}

#[derive(Debug, Clone, Default)]
pub struct Atribut {
    pub kolom: Vec<Kol>,
    /// nilai per baris, urut kolom
    pub baris: Vec<Vec<J>>,
    pub hapus: Vec<bool>,
}

/// `dbfBaca`
pub fn dbf_baca(u: &[u8], cpg: &str) -> Atribut {
    let n = u32_(u, 4).unwrap_or(0) as usize;
    let hl = u16_(u, 8).unwrap_or(0) as usize;
    let rl = u16_(u, 10).unwrap_or(0) as usize;
    let mut f = Vec::new();
    let mut p = 32;
    while p + 32 <= hl && p < u.len() && u[p] != 0x0D {
        let nm: String = u[p..p + 11].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
        f.push((nm.trim().to_string(), u[p + 11] as char, u[p + 16] as u32, u[p + 17] as u32));
        p += 32;
    }
    let cp = cpg.trim().to_uppercase();
    static UTF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"UTF-?8").unwrap());
    let dek = if UTF.is_match(&cp) {
        Dek::Utf8
    } else if !cp.is_empty() {
        Dek::W1252
    } else {
        let a = hl.min(u.len());
        let b = u.len().min(hl + rl * n.min(2000));
        if std::str::from_utf8(&u[a..b.max(a)]).is_ok() { Dek::Utf8 } else { Dek::W1252 }
    };
    let kolom: Vec<Kol> = f
        .iter()
        .map(|(nm, t, w, d)| {
            let tp = match t {
                'C' => "char",
                'N' if *d == 0 => "integer",
                'N' | 'F' => "float",
                'L' => "logical",
                'D' => "date",
                _ => "char",
            };
            Kol { nm: nm.clone(), tp: tp.into(), w: *w, d: *d }
        })
        .collect();
    let mut a = Atribut { kolom, ..Default::default() };
    let mut p = hl;
    for _ in 0..n {
        a.hapus.push(u.get(p) == Some(&0x2A));
        let mut q = p + 1;
        let mut r = Vec::new();
        for (j, fd) in f.iter().enumerate() {
            let sub = u.get(q.min(u.len())..(q + fd.2 as usize).min(u.len())).unwrap_or(&[]);
            let s = dek.dek(sub).replace('\0', "");
            let s = s.trim();
            q += fd.2 as usize;
            let v = match a.kolom[j].tp.as_str() {
                "integer" | "float" => {
                    let x = crate::saring::js_angka(s);
                    if s.is_empty() || !x.is_finite() { J::Null } else { jn(x) }
                }
                "logical" => J::from(match s.chars().next() {
                    Some('T' | 't' | 'Y' | 'y') => "T",
                    Some('F' | 'f' | 'N' | 'n') => "F",
                    _ => "",
                }),
                "date" if s.len() == 8 && s.bytes().all(|c| c.is_ascii_digit()) => J::from(format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..])),
                _ => J::from(s),
            };
            r.push(v);
        }
        a.baris.push(r);
        p += rl;
    }
    a
}

// ------------------------------------------------------------------ SHP

/// geometri: `t` "pt" | "ln" | "pg" | "tx"; `c` cincin/bagian → titik [x, y(, z)]
#[derive(Debug, Clone, PartialEq)]
pub struct Geo {
    pub t: String,
    pub c: Vec<Vec<Vec<f64>>>,
    pub tx: Option<J>,
}
impl Geo {
    fn baru(t: &str, c: Vec<Vec<Vec<f64>>>) -> Geo {
        Geo { t: t.into(), c, tx: None }
    }
    pub fn json(&self) -> J {
        let mut m = Map::new();
        m.insert("t".into(), J::from(self.t.clone()));
        m.insert("c".into(), J::Array(self.c.iter().map(|r| J::Array(r.iter().map(|q| J::Array(q.iter().map(|&x| json!(x)).collect())).collect())).collect()));
        if let Some(tx) = &self.tx {
            m.insert("tx".into(), tx.clone());
        }
        J::Object(m)
    }
    /// bentuk tersimpan `gisSave`: koordinat 2D `toFixed(3)`
    pub fn json_simpan(&self) -> J {
        let mut m = Map::new();
        m.insert("t".into(), J::from(self.t.clone()));
        m.insert("c".into(), J::Array(self.c.iter().map(|r| J::Array(r.iter().map(|q| json!([jn(to_fixed(q[0], 3)), jn(to_fixed(q[1], 3))])).collect())).collect()));
        if let Some(tx) = &self.tx {
            m.insert("tx".into(), tx.clone());
        }
        J::Object(m)
    }
    pub fn dari(v: &J) -> Option<Geo> {
        let t = v["t"].as_str()?;
        let c = v["c"]
            .as_array()?
            .iter()
            .map(|r| r.as_array().map(|r| r.iter().filter_map(|q| q.as_array().map(|q| q.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect())).collect()).unwrap_or_default())
            .collect();
        Some(Geo { t: t.into(), c, tx: v.get("tx").filter(|x| !x.is_null()).cloned() })
    }
}

fn ring_area(r: &[Vec<f64>]) -> f64 {
    let mut a = 0.0;
    let n = r.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        a += r[j][0] * r[i][1] - r[i][0] * r[j][1];
        j = i;
    }
    a / 2.0
}

fn zz(q: &[f64]) -> f64 {
    q.get(2).copied().filter(|z| !z.is_nan()).unwrap_or(0.0)
}

/// `shpTulis` — tipe "pt" | "ln" | "pg"; recs: bagian → titik [x,y,z] → (shp, shx), tipe Z, M nol
pub fn shp_tulis(tipe: &str, recs: &[Vec<Vec<Vec<f64>>>]) -> (Vec<u8>, Vec<u8>) {
    let st: i32 = match tipe {
        "pt" => 11,
        "ln" => 13,
        _ => 15,
    };
    let r: Vec<Vec<Vec<Vec<f64>>>> = recs
        .iter()
        .map(|parts| {
            let parts: Vec<Vec<Vec<f64>>> = if tipe == "pg" {
                parts
                    .iter()
                    .map(|r| {
                        let mut q = r.clone();
                        if !q.is_empty() && (q[0][0] != q[q.len() - 1][0] || q[0][1] != q[q.len() - 1][1]) {
                            q.push(q[0].clone());
                        }
                        if ring_area(&q) > 0.0 {
                            q.reverse();
                        }
                        q
                    })
                    .collect()
            } else {
                parts.clone()
            };
            parts.into_iter().filter(|p| !p.is_empty()).collect()
        })
        .collect();
    let len: Vec<usize> = r
        .iter()
        .map(|parts| {
            if st == 11 {
                return 36;
            }
            let np: usize = parts.iter().map(|p| p.len()).sum();
            44 + 4 * parts.len() + 16 * np + 16 + 8 * np + 16 + 8 * np
        })
        .collect();
    let tot = 100 + len.iter().map(|l| 8 + l).sum::<usize>();
    let mut a = vec![0u8; tot];
    let mut x = vec![0u8; 100 + 8 * r.len()];
    let mut bb = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for parts in &r {
        for p in parts {
            for q in p {
                bb[0] = bb[0].min(q[0]);
                bb[1] = bb[1].min(q[1]);
                bb[2] = bb[2].max(q[0]);
                bb[3] = bb[3].max(q[1]);
                let z = zz(q);
                bb[4] = bb[4].min(z);
                bb[5] = bb[5].max(z);
            }
        }
    }
    if !bb[0].is_finite() {
        bb = [0.0; 6];
    }
    let wi32b = |b: &mut [u8], o: usize, v: i32| b[o..o + 4].copy_from_slice(&v.to_be_bytes());
    let wi32 = |b: &mut [u8], o: usize, v: i32| b[o..o + 4].copy_from_slice(&v.to_le_bytes());
    let wf = |b: &mut [u8], o: usize, v: f64| b[o..o + 8].copy_from_slice(&v.to_le_bytes());
    let hd = |b: &mut [u8], l: usize| {
        wi32b(b, 0, 9994);
        wi32b(b, 24, (l / 2) as i32);
        wi32(b, 28, 1000);
        wi32(b, 32, st);
        for (i, v) in [bb[0], bb[1], bb[2], bb[3], bb[4], bb[5], 0.0, 0.0].iter().enumerate() {
            wf(b, 36 + 8 * i, *v);
        }
    };
    hd(&mut a, tot);
    let xl = x.len();
    hd(&mut x, xl);
    let mut o = 100;
    for (i, parts) in r.iter().enumerate() {
        wi32b(&mut x, 100 + 8 * i, (o / 2) as i32);
        wi32b(&mut x, 104 + 8 * i, (len[i] / 2) as i32);
        wi32b(&mut a, o, i as i32 + 1);
        wi32b(&mut a, o + 4, (len[i] / 2) as i32);
        let mut p = o + 8;
        wi32(&mut a, p, st);
        p += 4;
        if st == 11 {
            let q = &parts[0][0];
            wf(&mut a, p, q[0]);
            wf(&mut a, p + 8, q[1]);
            wf(&mut a, p + 16, zz(q));
            wf(&mut a, p + 24, 0.0);
        } else {
            let pp: Vec<&Vec<f64>> = parts.iter().flatten().collect();
            let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
            let (mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY);
            for q in &pp {
                b[0] = b[0].min(q[0]);
                b[1] = b[1].min(q[1]);
                b[2] = b[2].max(q[0]);
                b[3] = b[3].max(q[1]);
                let z = zz(q);
                z0 = z0.min(z);
                z1 = z1.max(z);
            }
            for (k, v) in b.iter().enumerate() {
                wf(&mut a, p + 8 * k, *v);
            }
            p += 32;
            wi32(&mut a, p, parts.len() as i32);
            wi32(&mut a, p + 4, pp.len() as i32);
            p += 8;
            let mut s = 0;
            for pt in parts {
                wi32(&mut a, p, s);
                p += 4;
                s += pt.len() as i32;
            }
            for q in &pp {
                wf(&mut a, p, q[0]);
                wf(&mut a, p + 8, q[1]);
                p += 16;
            }
            wf(&mut a, p, z0);
            wf(&mut a, p + 8, z1);
            p += 16;
            for q in &pp {
                wf(&mut a, p, zz(q));
                p += 8;
            }
            p += 16 + 8 * pp.len(); // rentang M & nilai M = 0
        }
        let _ = p;
        o += 8 + len[i];
    }
    (a, x)
}

/// `shpBaca`
pub fn shp_baca(v: &[u8]) -> Vec<Option<Geo>> {
    let mut g = Vec::new();
    let mut p = 100;
    let l = v.len();
    while p + 8 <= l {
        let cl = i32b(v, p + 4).unwrap_or(0) as i64 * 2;
        let s = p + 8;
        if cl < 4 || s as i64 + cl > l as i64 {
            break;
        }
        p = s + cl as usize;
        g.push(shp_rekam(v, s));
    }
    g
}

fn shp_rekam(v: &[u8], s: usize) -> Option<Geo> {
    let t = i32_(v, s)?;
    if t == 0 {
        return None;
    }
    let has_z = matches!(t, 11 | 13 | 15 | 18);
    if matches!(t, 1 | 11 | 21) {
        let mut q = vec![f64_(v, s + 4)?, f64_(v, s + 12)?];
        if t == 11 {
            q.push(f64_(v, s + 20)?);
        }
        return Some(Geo::baru("pt", vec![vec![q]]));
    }
    if matches!(t, 8 | 18 | 28) {
        let np = i32_(v, s + 36)?.max(0) as usize;
        let mut c = Vec::new();
        for k in 0..np {
            c.push(vec![vec![f64_(v, s + 40 + 16 * k)?, f64_(v, s + 48 + 16 * k)?]]);
        }
        if has_z {
            let z0 = s + 40 + 16 * np + 16;
            for (k, r) in c.iter_mut().enumerate() {
                r[0].push(f64_(v, z0 + 8 * k)?);
            }
        }
        return Some(Geo::baru("pt", c));
    }
    if matches!(t, 3 | 5 | 13 | 15 | 23 | 25) {
        let n_p = i32_(v, s + 36)?.max(0) as usize;
        let np = i32_(v, s + 40)?.max(0) as usize;
        let mut pa = Vec::new();
        for k in 0..n_p {
            pa.push(i32_(v, s + 44 + 4 * k)?.max(0) as usize);
        }
        let x0 = s + 44 + 4 * n_p;
        let mut pts = Vec::new();
        for k in 0..np {
            pts.push(vec![f64_(v, x0 + 16 * k)?, f64_(v, x0 + 16 * k + 8)?]);
        }
        if has_z {
            let z0 = x0 + 16 * np + 16;
            for (k, q) in pts.iter_mut().enumerate() {
                q.push(f64_(v, z0 + 8 * k)?);
            }
        }
        let c: Vec<Vec<Vec<f64>>> = pa
            .iter()
            .enumerate()
            .map(|(k, &a)| {
                let b = if k + 1 < n_p { pa[k + 1] } else { np };
                pts.get(a.min(pts.len())..b.min(pts.len()).max(a.min(pts.len()))).unwrap_or(&[]).to_vec()
            })
            .filter(|r| !r.is_empty())
            .collect();
        return Some(Geo::baru(if matches!(t, 5 | 15 | 25) { "pg" } else { "ln" }, c));
    }
    None
}

// ------------------------------------------------------------------ MapInfo (MITAB)

fn dek_cs(cs: &str) -> Dek {
    match cs {
        "UTF8" | "UTF-8" => Dek::Utf8,
        _ => Dek::W1252,
    }
}

#[derive(Debug, Clone)]
pub struct Tab {
    pub kolom: Vec<Kol>,
    pub cs: String,
    pub jenis: String,
    pub tebak: bool,
}

/// `bacaTAB`
pub fn baca_tab(teks: &str) -> Tab {
    static CS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)!charset\s+(\S+)").unwrap());
    static TY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)Type\s+(\w+)").unwrap());
    static FL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)Fields\s+(\d+)\s*\r?\n(.*)").unwrap());
    const TP: &str = r"(Char|Integer|SmallInt|LargeInt|Decimal|Float|Date|Time|DateTime|Logical)\s*(?:\((\d+)(?:\s*,\s*(\d+))?\))?";
    static KQ: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r#"(?i)^"(.+?)"\s+{TP}"#)).unwrap());
    static KU: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)^(.+?)\s+{TP}")).unwrap());
    let mut o = Tab { kolom: vec![], cs: "WindowsLatin1".into(), jenis: "NATIVE".into(), tebak: false };
    if let Some(m) = CS.captures(teks) {
        o.cs = m[1].into();
    }
    if let Some(m) = TY.captures(teks) {
        o.jenis = m[1].to_uppercase();
    }
    if let Some(f) = FL.captures(teks) {
        let n: usize = f[1].parse().unwrap_or(0);
        for s in f[2].split('\n').map(|s| s.trim_end_matches('\r').trim()).filter(|s| !s.is_empty()).take(n) {
            if let Some(q) = KQ.captures(s).or_else(|| KU.captures(s)) {
                o.kolom.push(Kol {
                    nm: q[1].into(),
                    tp: q[2].to_lowercase(),
                    w: q.get(3).and_then(|x| x.as_str().parse().ok()).unwrap_or(0),
                    d: q.get(4).and_then(|x| x.as_str().parse().ok()).unwrap_or(0),
                });
            }
        }
    }
    o
}

/// `tebakTAB` (tanpa .TAB)
pub fn tebak_tab(u: &[u8]) -> Tab {
    let n = i32_(u, 4).unwrap_or(0).max(0) as usize;
    let hl = u16_(u, 8).unwrap_or(0) as usize;
    let rl = u16_(u, 10).unwrap_or(0) as usize;
    let mut k = Vec::new();
    let mut off = 1;
    let mut p = 32;
    while p + 32 <= hl && p < u.len() && u[p] != 0x0d {
        let nm: String = u[p..p + 11].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
        let l = u[p + 16] as usize;
        let (mut cetak, mut tgl) = (true, true);
        for i in 0..n.min(60) {
            let s0 = hl + i * rl + off;
            for kk in 0..l {
                let c = u.get(s0 + kk).copied();
                // JS: u[s0+k] di luar berkas = undefined → bukan karakter cetak? (undefined!==0 && (undefined<32…) = false) → tetap cetak
                if let Some(c) = c {
                    if c != 0 && (c < 32 || c == 127) {
                        cetak = false;
                    }
                }
            }
            if l == 4 {
                let y = i16_(u, s0);
                let (m, d) = (u.get(s0 + 2).copied().unwrap_or(0), u.get(s0 + 3).copied().unwrap_or(0));
                match y {
                    Some(y) if y == 0 || (y > 1800 && y < 2200 && (1..=12).contains(&m) && (1..=31).contains(&d)) => {}
                    _ => tgl = false,
                }
            }
        }
        let tp = if cetak {
            "char"
        } else if l == 8 {
            "float"
        } else if l == 4 {
            if tgl { "date" } else { "integer" }
        } else if l == 2 {
            "smallint"
        } else {
            "char"
        };
        k.push(Kol { nm, tp: tp.into(), w: l as u32, d: 0 });
        off += l;
        p += 32;
    }
    Tab { kolom: k, cs: "WindowsLatin1".into(), jenis: "NATIVE".into(), tebak: true }
}

/// `bacaDAT` → baris (urut kolom .TAB) + hapus
pub fn baca_dat(u: &[u8], tab: &Tab) -> (Vec<Vec<J>>, Vec<bool>) {
    let n = i32_(u, 4).unwrap_or(0).max(0) as usize;
    let hl = u16_(u, 8).unwrap_or(0) as usize;
    let rl = u16_(u, 10).unwrap_or(0) as usize;
    let mut f = Vec::new();
    let mut p = 32;
    while p + 32 <= hl && p < u.len() && u[p] != 0x0d {
        f.push(u[p + 16] as usize);
        p += 32;
    }
    let td = dek_cs(&tab.cs);
    let (mut out, mut del) = (Vec::new(), Vec::new());
    for i in 0..n {
        let s = hl + i * rl;
        if s + rl > u.len() {
            break;
        }
        del.push(u[s] == 0x2a);
        let mut p = s + 1;
        let mut r = vec![J::Null; tab.kolom.len()];
        for (j, &l) in f.iter().enumerate() {
            if let Some(k) = tab.kolom.get(j) {
                let tgl = || -> Option<J> {
                    let y = i16_(u, p)?;
                    let (mo, d) = (*u.get(p + 2)?, *u.get(p + 3)?);
                    Some(if y > 0 { J::from(format!("{y}-{mo:02}-{d:02}")) } else { J::Null })
                };
                let x: Option<J> = match k.tp.as_str() {
                    "integer" => i32_(u, p).map(J::from),
                    "smallint" => i16_(u, p).map(J::from),
                    "largeint" => u.get(p..p + 8).map(|b| jn(i64::from_le_bytes(b.try_into().unwrap()) as f64)),
                    "float" => f64_(u, p).map(|x| if x.is_finite() { json!(x) } else { J::Null }),
                    "decimal" => u.get(p..p + l).map(|b| {
                        let s2 = td.dek(b);
                        let s2 = s2.trim();
                        if s2.is_empty() { J::Null } else { let x = crate::saring::js_angka(s2); if x.is_finite() { jn(x) } else { J::Null } }
                    }),
                    "date" | "datetime" => tgl(),
                    "logical" => u.get(p).map(|&c| J::Bool(c == b'T')),
                    _ => u.get(p..p + l).map(|b| {
                        let s = td.dek(b);
                        let s = match s.find('\0') {
                            Some(z) => &s[..z],
                            None => &s,
                        };
                        J::from(s.trim())
                    }),
                };
                r[j] = x.unwrap_or(J::Null);
            }
            p += l;
        }
        out.push(r);
    }
    (out, del)
}

pub struct HasilMap {
    pub geom: Vec<Option<Geo>>,
    pub proj: J,
    pub cat: std::collections::BTreeMap<u8, usize>,
}

/// pembaca koordinat lintas blok (`cr`)
struct Cr<'a> {
    v: &'a [u8],
    blk: usize,
    end: usize,
    pos: usize,
    hop: usize,
}
impl<'a> Cr<'a> {
    fn baru(v: &'a [u8], p: usize, bs: usize) -> Option<Cr<'a>> {
        let blk = p / bs * bs;
        let end = (blk as i64 + 8 + i16_(v, blk + 2)? as i64).max(0) as usize;
        Some(Cr { v, blk, end, pos: p, hop: 0 })
    }
    fn by(&mut self) -> Option<u8> {
        if self.pos >= self.end {
            let nx = i32_(self.v, self.blk + 4)?;
            self.hop += 1;
            if !(nx > 0 && (nx as usize) + 8 < self.v.len()) || self.hop > 1_000_000 {
                return None;
            }
            self.blk = nx as usize;
            self.end = (self.blk as i64 + 8 + i16_(self.v, self.blk + 2)? as i64).max(0) as usize;
            self.pos = self.blk + 8;
        }
        let b = self.v.get(self.pos).copied();
        self.pos += 1;
        Some(b.unwrap_or(0))
    }
    fn i16(&mut self) -> Option<i16> {
        if self.pos + 2 <= self.end {
            let a = i16_(self.v, self.pos)?;
            self.pos += 2;
            return Some(a);
        }
        Some(i16::from_le_bytes([self.by()?, self.by()?]))
    }
    fn i32(&mut self) -> Option<i32> {
        if self.pos + 4 <= self.end {
            let a = i32_(self.v, self.pos)?;
            self.pos += 4;
            return Some(a);
        }
        Some(i32::from_le_bytes([self.by()?, self.by()?, self.by()?, self.by()?]))
    }
    fn teks(&mut self, n: usize, td: Dek) -> Option<String> {
        let mut a = Vec::with_capacity(n);
        for _ in 0..n {
            a.push(self.by()?);
        }
        Some(td.dek(&a))
    }
}

fn ellip(x0: f64, y0: f64, x1: f64, y1: f64, sudut: Option<(f64, f64)>) -> Vec<Vec<f64>> {
    let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0).abs() / 2.0, (y1 - y0).abs() / 2.0);
    let n = 180;
    let mut p = Vec::new();
    match sudut {
        None => {
            for i in 0..=n {
                let t = i as f64 / n as f64 * 2.0 * std::f64::consts::PI;
                p.push(vec![cx + rx * t.cos(), cy + ry * t.sin()]);
            }
        }
        Some((a0, a1)) => {
            let b = if a1 <= a0 { a1 + 360.0 } else { a1 };
            for i in 0..=n {
                let t = (a0 + (b - a0) * i as f64 / n as f64) * std::f64::consts::PI / 180.0;
                p.push(vec![cx + rx * t.cos(), cy + ry * t.sin()]);
            }
        }
    }
    p
}

/// `bacaMAP`
pub fn baca_map(v: &[u8], idb: &[u8], nbaris: Option<usize>, cs: &str) -> Result<HasilMap, String> {
    if i32_(v, 0x100) != Some(42424242) {
        return Err("bukan berkas .MAP MapInfo".into());
    }
    let td = dek_cs(cs);
    let h = |o| f64_(v, o).unwrap_or(0.0);
    let bs = u16_(v, 0x106).filter(|&b| b != 0).unwrap_or(512) as usize;
    let quad = v.get(0x161).copied().unwrap_or(0);
    let (xs, ys, xd, yd) = (h(0x170), h(0x178), h(0x180), h(0x188));
    let par: Vec<f64> = (0..6).map(|i| h(0x190 + i * 8)).collect();
    let pid = v.get(0x16d).copied().unwrap_or(0);
    let mut proj = Map::new();
    proj.insert("id".into(), J::from(pid));
    proj.insert("datum".into(), J::from(i16_(v, 0x16a).unwrap_or(0)));
    proj.insert("ell".into(), J::from(v.get(0x16e).copied().unwrap_or(0)));
    proj.insert("unit".into(), J::from(v.get(0x16f).copied().unwrap_or(0)));
    proj.insert("par".into(), J::Array(par.iter().map(|&x| jn(x)).collect()));
    if pid == 8 && (par[2] - 0.9996).abs() < 1e-6 && (par[3] - 500000.0).abs() < 1e-3 {
        let z = crate::struktur::js_round((par[0] + 183.0) / 6.0);
        proj.insert("utm".into(), J::from(format!("{}{}", js_angka(z), if par[4] > 1.0 { "S" } else { "N" })));
    }
    let cx = |x: f64| if matches!(quad, 2 | 3 | 0) { -(x + xd) / xs } else { (x - xd) / xs };
    let cy = |y: f64| if matches!(quad, 3 | 4 | 0) { -(y + yd) / ys } else { (y - yd) / ys };
    let nid = (idb.len() / 4).min(nbaris.unwrap_or(usize::MAX));
    let mut geom = Vec::new();
    let mut cat = std::collections::BTreeMap::new();
    let nn = v.len();
    for i in 0..nid {
        let off = i32_(idb, i * 4).unwrap_or(0);
        if off <= 0 || off as usize >= nn {
            geom.push(None);
            continue;
        }
        let off = off as usize;
        let t = v[off];
        let blk = off / bs * bs;
        *cat.entry(t).or_insert(0) += 1;
        #[allow(unused_assignments)]
        let g = (|| -> Option<Geo> {
            let ox = i32_(v, blk + 4)? as f64;
            let oy = i32_(v, blk + 8)? as f64;
            let mut p = off + 5;
            let komp = [1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 37, 40, 43, 46, 49, 52, 55].contains(&t) || (t >= 0x3a && t % 3 == 1);
            macro_rules! i16r { () => {{ let a = i16_(v, p)?; p += 2; a }} }
            macro_rules! i32r { () => {{ let a = i32_(v, p)?; p += 4; a }} }
            macro_rules! u8r { () => {{ let a = *v.get(p)?; p += 1; a }} }
            macro_rules! xy { () => {{
                if komp { let a = i16r!() as f64; let b = i16r!() as f64; vec![cx(ox + a), cy(oy + b)] }
                else { let a = i32r!() as f64; let b = i32r!() as f64; vec![cx(a), cy(b)] }
            }} }
            let g = if t == 1 || t == 2 {
                Geo::baru("pt", vec![vec![xy!()]])
            } else if t == 40 || t == 41 {
                p += 12;
                Geo::baru("pt", vec![vec![xy!()]])
            } else if t == 43 || t == 44 {
                p += 2;
                Geo::baru("pt", vec![vec![xy!()]])
            } else if t == 4 || t == 5 {
                let a = xy!();
                let b = xy!();
                Geo::baru("ln", vec![vec![a, b]])
            } else if [19, 20, 22, 23, 25, 26].contains(&t) {
                if t == 22 || t == 23 {
                    p += if komp { 4 } else { 8 };
                }
                let a = xy!();
                let b = xy!();
                let r = if t == 25 || t == 26 {
                    ellip(a[0], a[1], b[0], b[1], None)
                } else {
                    vec![vec![a[0], a[1]], vec![b[0], a[1]], vec![b[0], b[1]], vec![a[0], b[1]], vec![a[0], a[1]]]
                };
                Geo::baru("pg", vec![r])
            } else if t == 10 || t == 11 {
                let a0 = i16r!() as f64 / 10.0;
                let a1 = i16r!() as f64 / 10.0;
                let e0 = xy!();
                let e1 = xy!();
                Geo::baru("ln", vec![ellip(e0[0], e0[1], e1[0], e1[1], Some((a0, a1)))])
            } else if [7, 8, 13, 14, 37, 38, 46, 47, 49, 50].contains(&t) || (0x3a..0x55).contains(&t) {
                let cbp = i32r!();
                let cds = (i32r!() as u32 & 0x7fffffff) as f64;
                let v800 = t >= 0x3a;
                let v450 = (46..=50).contains(&t) || v800;
                let pl1 = t == 7 || t == 8;
                let mut ns = 1i64;
                if !pl1 {
                    ns = if v450 { i32r!() as i64 } else { i16r!() as i64 };
                }
                if v800 {
                    p += 4;
                }
                let (mut orx, mut ory) = (0.0, 0.0);
                if komp {
                    let _ = i16r!();
                    let _ = i16r!();
                    orx = i32r!() as f64;
                    ory = i32r!() as f64;
                    p += 8;
                } else {
                    let _ = i32r!();
                    let _ = i32r!();
                    p += 16;
                }
                let _ = p;
                let reg = [13, 14, 46, 47].contains(&t);
                let mut c = Cr::baru(v, cbp.max(0) as usize, bs)?;
                let mut ring = Vec::new();
                let rc = |c: &mut Cr| -> Option<Vec<f64>> {
                    Some(if komp {
                        let a = c.i16()? as f64;
                        let b = c.i16()? as f64;
                        vec![cx(orx + a), cy(ory + b)]
                    } else {
                        let a = c.i32()? as f64;
                        let b = c.i32()? as f64;
                        vec![cx(a), cy(b)]
                    })
                };
                if pl1 {
                    let n = cds / if komp { 4.0 } else { 8.0 };
                    let mut pp = Vec::new();
                    let mut k = 0.0;
                    while k < n {
                        pp.push(rc(&mut c)?);
                        k += 1.0;
                    }
                    ring.push(pp);
                } else {
                    if ns < 0 || ns > 10_000_000 {
                        return None;
                    }
                    let th = ns as f64 * if v800 { 28.0 } else if v450 { 26.0 } else { 24.0 };
                    let mut hh = Vec::new();
                    let mut tot = 0i64;
                    for _ in 0..ns {
                        let nv = if v450 { c.i32()? as i64 } else { c.i16()? as i64 };
                        if v800 {
                            c.i32()?;
                        } else {
                            c.i16()?;
                        }
                        for _ in 0..4 {
                            if komp {
                                c.i16()?;
                            } else {
                                c.i32()?;
                            }
                        }
                        let o = c.i32()? as f64;
                        hh.push((nv, crate::struktur::js_round((o - th) / 8.0) as i64));
                        tot += nv;
                    }
                    if !(0..=50_000_000).contains(&tot) {
                        return None;
                    }
                    let mut a = Vec::with_capacity(tot as usize);
                    for _ in 0..tot {
                        a.push(rc(&mut c)?);
                    }
                    for (nv, vo) in hh {
                        let o2 = if vo >= 0 && vo + nv <= tot { vo } else { 0 };
                        let (s, e) = (o2.max(0) as usize, ((o2 + nv).max(0) as usize).min(a.len()));
                        ring.push(if s < e { a[s..e].to_vec() } else { vec![] });
                    }
                }
                Geo::baru(if reg { "pg" } else { "ln" }, ring.into_iter().filter(|r| r.len() > 1).collect())
            } else if t == 16 || t == 17 {
                let sp = i32r!();
                let sl = u16_(v, p)? as usize;
                p += 2;
                let al = i16r!();
                let ang = i16r!() as f64 / 10.0;
                p += 2;
                let col = format!("#{:02x}{:02x}{:02x}", u8r!(), u8r!(), u8r!());
                p += 3;
                let _ = xy!();
                let hh = if komp { i16r!() as f64 } else { i32r!() as f64 };
                p += 1;
                let a = xy!();
                let b = xy!();
                let hgt = (hh / ys).abs();
                let mut s = Cr::baru(v, sp.max(0) as usize, bs).and_then(|mut c| c.teks(sl.min(32000), td)).unwrap_or_default();
                let (x0, x1, y0, y1) = (a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
                let (sn, cs2) = ((ang * std::f64::consts::PI / 180.0).sin(), (ang * std::f64::consts::PI / 180.0).cos());
                let (x, y) = if sn > 0.0 && cs2 > 0.0 {
                    (x0 + sn * hgt, y0)
                } else if sn > 0.0 && cs2 < 0.0 {
                    (x1, y0 - cs2 * hgt)
                } else if sn < 0.0 && cs2 < 0.0 {
                    (x1 + sn * hgt, y1)
                } else {
                    (x0, y1 - cs2 * hgt)
                };
                s = s.replace("\\n", "\n").trim_end_matches('\0').to_string();
                if s.trim().is_empty() {
                    return None;
                }
                let alg = match al & 0x0600 {
                    0x0200 => "c",
                    0x0400 => "r",
                    _ => "l",
                };
                Geo {
                    t: "tx".into(),
                    c: vec![vec![vec![x, y]]],
                    tx: Some(json!({"s": s, "ang": jn(ang), "h": jn(hgt), "al": alg, "col": col, "w": jn((x1 - x0).hypot(y1 - y0))})),
                }
            } else if t == 52 || t == 53 {
                let n = i32r!();
                p += if komp { 28 } else { 40 };
                let mut pp = Vec::new();
                for _ in 0..n.max(0) {
                    pp.push(vec![xy!()]);
                }
                Geo::baru("pt", pp)
            } else {
                return None;
            };
            Some(g)
        })();
        geom.push(g.filter(|g| !g.c.is_empty()));
    }
    Ok(HasilMap { geom, proj: J::Object(proj), cat })
}

pub fn bbox(geom: &[Option<Geo>]) -> Option<[f64; 4]> {
    let mut a: [f64; 4] = [1e300, 1e300, -1e300, -1e300];
    for g in geom.iter().flatten() {
        for r in &g.c {
            for q in r {
                a[0] = a[0].min(q[0]);
                a[1] = a[1].min(q[1]);
                a[2] = a[2].max(q[0]);
                a[3] = a[3].max(q[1]);
            }
        }
    }
    (a[0] <= a[2]).then_some(a)
}

/// tabel hasil impor (bentuk `tambah(R)` HTML)
#[derive(Debug, Clone, Default)]
pub struct TabelBaru {
    pub nm: String,
    pub kolom: Vec<Kol>,
    pub baris: Vec<Vec<J>>,
    pub hapus: Vec<bool>,
    pub geom: Vec<Option<Geo>>,
    pub proj: J,
    pub sumber: String,
    pub tebak: bool,
    pub tanpa_dat: bool,
    pub cat: std::collections::BTreeMap<u8, usize>,
}

/// berkas satu tabel MapInfo
#[derive(Default)]
pub struct BerkasTab<'a> {
    pub tab: Option<String>,
    pub dat: Option<&'a [u8]>,
    pub map: Option<&'a [u8]>,
    pub id: Option<&'a [u8]>,
}

/// `bacaTabel`
pub fn baca_tabel(nama: &str, f: &BerkasTab) -> Result<TabelBaru, String> {
    let tab = match (&f.tab, f.dat) {
        (Some(t), _) => baca_tab(t),
        (None, Some(d)) => tebak_tab(d),
        _ => Tab { kolom: vec![], cs: "WindowsLatin1".into(), jenis: "NATIVE".into(), tebak: false },
    };
    if tab.jenis != "NATIVE" && tab.jenis != "DBF" {
        return Err(format!("{nama}: tabel jenis {} (bukan tabel data native) belum didukung", tab.jenis));
    }
    let (baris, hapus) = if let Some(d) = f.dat {
        baca_dat(d, &tab)
    } else if let (Some(_), Some(id)) = (f.map, f.id) {
        let n = id.len() / 4;
        (vec![vec![J::Null; tab.kolom.len()]; n], vec![false; n])
    } else {
        return Err(format!("{nama}: berkas .DAT tidak ada"));
    };
    let mut geom: Vec<Option<Geo>> = vec![None; baris.len()];
    let (mut proj, mut cat, mut sumber) = (J::Null, Default::default(), "tidak ada".to_string());
    if let (Some(m), Some(id)) = (f.map, f.id) {
        let r = baca_map(m, id, Some(baris.len()), &tab.cs)?;
        for (i, g) in geom.iter_mut().enumerate() {
            *g = r.geom.get(i).cloned().flatten();
        }
        proj = r.proj;
        cat = r.cat;
        sumber = ".MAP".into();
    }
    if !geom.iter().any(|g| g.is_some()) {
        static KE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(utm_?m?e|easting|east|x|e)$").unwrap());
        static KN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(utm_?m?n|northing|north|y|n)$").unwrap());
        let ke = tab.kolom.iter().position(|c| KE.is_match(&c.nm));
        let kn = tab.kolom.iter().position(|c| KN.is_match(&c.nm));
        if let (Some(ke), Some(kn)) = (ke, kn) {
            let jsn = |v: &J| match v {
                J::Null => 0.0,
                J::Bool(b) => *b as u8 as f64,
                J::Number(n) => n.as_f64().unwrap_or(f64::NAN),
                J::String(s) => crate::saring::js_angka(s),
                _ => f64::NAN,
            };
            geom = baris
                .iter()
                .map(|r| {
                    let (x, y) = (jsn(&r[ke]), jsn(&r[kn]));
                    (x.is_finite() && y.is_finite() && x != 0.0 && y != 0.0).then(|| Geo::baru("pt", vec![vec![vec![x, y]]]))
                })
                .collect();
            sumber = format!("kolom {}/{}", tab.kolom[ke].nm, tab.kolom[kn].nm);
        }
    }
    for (i, g) in geom.iter_mut().enumerate() {
        if hapus.get(i) == Some(&true) {
            *g = None;
        }
    }
    Ok(TabelBaru { nm: nama.into(), kolom: tab.kolom, baris, hapus, geom, proj, sumber, tebak: tab.tebak, tanpa_dat: f.dat.is_none(), cat })
}

/// tema kelas warna `.WOR` (`bacaWOR`)
#[derive(Debug, Clone, PartialEq)]
pub struct Wor {
    pub lapis: u32,
    pub kolom: String,
    pub kelas: Vec<(f64, f64, String)>,
}
impl Wor {
    pub fn json(&self) -> J {
        json!({"lapis": self.lapis, "kolom": self.kolom, "kelas": self.kelas.iter().map(|k| json!([jn(k.0), jn(k.1), k.2])).collect::<Vec<_>>()})
    }
    pub fn dari(v: &J) -> Option<Wor> {
        Some(Wor {
            lapis: v["lapis"].as_u64().unwrap_or(0) as u32,
            kolom: v["kolom"].as_str()?.into(),
            kelas: v["kelas"].as_array()?.iter().filter_map(|k| Some((k[0].as_f64()?, k[1].as_f64()?, k[2].as_str()?.to_string()))).collect(),
        })
    }
}

pub fn baca_wor(teks: &str) -> Vec<Wor> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)shade\s+(\d+)\s+with\s+(\S+)[^\n]*ranges[^\n]*\n((?s:.*?))\n\s*default").unwrap());
    static LN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*(-?[\d.]+)\s*:\s*(-?[\d.]+)\s+Symbol\s*\((\d+),\s*(\d+)").unwrap());
    let mut out = Vec::new();
    for m in RE.captures_iter(teks) {
        let kl: Vec<(f64, f64, String)> = m[3]
            .split('\n')
            .filter_map(|l| {
                let q = LN.captures(l.trim_end_matches('\r'))?;
                let c: u64 = q[4].parse().ok()?;
                Some((crate::saring::js_angka(&q[1]), crate::saring::js_angka(&q[2]), format!("#{c:06x}")))
            })
            .collect();
        if !kl.is_empty() {
            out.push(Wor { lapis: m[1].parse().unwrap_or(0), kolom: m[2].into(), kelas: kl });
        }
    }
    out
}

// ------------------------------------------------------------------ Shapefile → tabel (`imporSHP`)

/// satu set berkas shapefile (.shp wajib, .dbf / .cpg / .prj opsional)
#[derive(Default, Debug)]
pub struct SetShp {
    pub nm: String,
    pub shp: Option<Vec<u8>>,
    pub dbf: Option<Vec<u8>>,
    pub cpg: Option<Vec<u8>>,
    pub prj: Option<Vec<u8>>,
}

/// kelompokkan berkas (nama, isi) per nama dasar; ZIP dibuka
pub fn kelompok_shp(files: Vec<(String, Vec<u8>)>) -> Vec<SetShp> {
    let mut by: Vec<SetShp> = Vec::new();
    let mut masuk = |nm: &str, d: Vec<u8>| {
        let base = nm.rsplit(['/', '\\']).next().unwrap_or(nm);
        let Some(i) = base.rfind('.') else { return };
        if i == 0 && base.len() == 1 {
            return;
        }
        let (stem, ext) = (&base[..i], base[i + 1..].to_lowercase());
        let k = stem.to_lowercase();
        let e = match by.iter_mut().position(|s| s.nm.to_lowercase() == k) {
            Some(p) => &mut by[p],
            None => {
                by.push(SetShp { nm: stem.into(), ..Default::default() });
                by.last_mut().unwrap()
            }
        };
        match ext.as_str() {
            "shp" => e.shp = Some(d),
            "dbf" => e.dbf = Some(d),
            "cpg" => e.cpg = Some(d),
            "prj" => e.prj = Some(d),
            _ => {}
        }
    };
    for (nm, d) in files {
        if nm.to_lowercase().ends_with(".zip") {
            if let Ok(z) = zip_baca(&d) {
                for (n, x) in z {
                    masuk(&n, x);
                }
            }
        } else {
            masuk(&nm, d);
        }
    }
    by
}

/// satu set shapefile → tabel + pesan
pub fn tabel_shp(s: &SetShp) -> Result<(TabelBaru, String), String> {
    let shp = s.shp.as_ref().ok_or_else(|| format!("{}: tanpa .shp, dilewati", s.nm))?;
    let g = shp_baca(shp);
    let mut a = match &s.dbf {
        Some(d) => dbf_baca(d, &s.cpg.as_ref().map(|c| String::from_utf8_lossy(c).into_owned()).unwrap_or_default()),
        None => Atribut { kolom: vec![], baris: vec![vec![]; g.len()], hapus: vec![false; g.len()] },
    };
    while a.baris.len() < g.len() {
        a.baris.push(vec![J::Null; a.kolom.len()]);
        a.hapus.push(false);
    }
    a.baris.truncate(g.len());
    a.hapus.truncate(g.len());
    let prj = s.prj.as_ref().map(|p| String::from_utf8_lossy(p).trim().to_string()).unwrap_or_default();
    static PN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^(PROJCS|GEOGCS|PROJCRS|GEOGCRS)\["([^"]+)""#).unwrap());
    let pn = PN.captures(&prj).map(|m| m[2].to_string());
    let nz = g.iter().filter(|x| x.is_some()).count();
    let mut msg = format!("{}: {} baris, {} objek{}", s.nm, ribu(g.len()), ribu(nz), pn.as_ref().map(|p| format!(" · {p}")).unwrap_or_default());
    if prj.starts_with("GEOG") {
        msg = format!("{}: koordinat geografis (derajat) — pastikan sistem koordinat sama dengan project\n{msg}", s.nm);
    }
    let proj = if prj.is_empty() { J::Null } else { json!({"wkt": prj, "nm": pn.unwrap_or_else(|| "WKT".into())}) };
    Ok((TabelBaru { nm: s.nm.clone(), kolom: a.kolom, baris: a.baris, hapus: a.hapus, geom: g, proj, sumber: "Shapefile".into(), ..Default::default() }, msg))
}

/// `toLocaleString('id-ID')` bilangan bulat
pub fn ribu(n: usize) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push('.');
        }
        o.push(c);
    }
    o
}

// ------------------------------------------------------------------ tabel → JSON tersimpan (`tambah` + `gisSave`)

pub const GIS_PAL: [&str; 12] = ["#1e88e5", "#e53935", "#43a047", "#fb8c00", "#8e24aa", "#00acc1", "#fdd835", "#6d4c41", "#d81b60", "#7cb342", "#3949ab", "#546e7a"];

/// entri `gis.t[]` untuk tabel baru (`tambah` lalu `gisSave`); `ke` = urutan tabel (warna palet),
/// `wor` = tema kelas (kolom kelas otomatis)
pub fn json_tabel(t: &TabelBaru, ke: usize, wor: &[Wor]) -> J {
    let ck = wor.iter().find_map(|w| t.kolom.iter().find(|k| k.nm.to_lowercase() == w.kolom.to_lowercase())).map(|k| k.nm.clone()).unwrap_or_default();
    let bb: Vec<J> = t
        .baris
        .iter()
        .map(|r| J::Array((0..t.kolom.len()).map(|j| match r.get(j) { Some(J::String(s)) if s.is_empty() => J::Null, Some(v) => v.clone(), None => J::Null }).collect()))
        .collect();
    let mut m = Map::new();
    m.insert("nm".into(), J::from(t.nm.clone()));
    m.insert("kolom".into(), J::Array(t.kolom.iter().map(Kol::json).collect()));
    m.insert("bb".into(), J::Array(bb));
    m.insert("hapus".into(), J::Array(t.hapus.iter().map(|&h| J::Bool(h)).collect()));
    m.insert("geom".into(), J::Array(t.geom.iter().map(|g| g.as_ref().map(Geo::json_simpan).unwrap_or(J::Null)).collect()));
    m.insert("proj".into(), t.proj.clone());
    m.insert("sumber".into(), J::from(t.sumber.clone()));
    m.insert("on".into(), J::Bool(true));
    m.insert("col".into(), J::from(GIS_PAL[ke % GIS_PAL.len()]));
    m.insert("ck".into(), J::from(ck));
    m.insert("lk".into(), J::from(""));
    m.insert("tk".into(), J::Bool(true));
    m.insert("sz".into(), J::from(6));
    m.insert("isi".into(), J::Bool(true));
    J::Object(m)
}

// ------------------------------------------------------------------ ekspor SHP (`gisSHP`, `fmSHP`)

/// satu lapis paket SHP
pub struct Lapis {
    pub akhir: &'static str,
    pub tipe: &'static str,
    pub recs: Vec<Vec<Vec<Vec<f64>>>>,
    pub cols: Vec<KolDbf>,
    pub rows: Vec<Vec<J>>,
}

/// `slug` blok 0.25.0
pub fn slug(s: &str) -> String {
    static R1: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[\\/:*?"<>|]+"#).unwrap());
    static R2: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
    let s = if s.is_empty() { "data" } else { s };
    let a = R1.replace_all(s, "_");
    let b = R2.replace_all(&a, "_");
    let c: Vec<u16> = b.encode_utf16().take(60).collect();
    let c = String::from_utf16_lossy(&c);
    if c.is_empty() { "data".into() } else { c }
}

/// `paketSHP` → (nama zip, isi zip, jumlah lapis); None bila tidak ada geometri
pub fn paket_shp(nama: &str, lapis: &[Lapis], prj: Option<&str>, tgl: (i32, u32, u32)) -> Option<(String, Vec<u8>, usize)> {
    let isi: Vec<&Lapis> = lapis.iter().filter(|l| !l.recs.is_empty()).collect();
    let mut f: Vec<(String, Vec<u8>)> = Vec::new();
    for l in &isi {
        let b = slug(nama) + &if isi.len() > 1 { format!("_{}", l.akhir) } else { String::new() };
        let (shp, shx) = shp_tulis(l.tipe, &l.recs);
        f.push((format!("{b}.shp"), shp));
        f.push((format!("{b}.shx"), shx));
        f.push((format!("{b}.dbf"), dbf_tulis(&l.cols, &l.rows, tgl)));
        f.push((format!("{b}.cpg"), b"UTF-8".to_vec()));
        if let Some(p) = prj {
            f.push((format!("{b}.prj"), p.as_bytes().to_vec()));
        }
    }
    if f.is_empty() {
        return None;
    }
    Some((format!("{}_shp.zip", slug(nama)), zip_tulis(&f), isi.len()))
}

/// `gisSHP` — `t` = entri tersimpan `gis.t[i]`; `ztopo(E,N)` RL topografi (NaN bila di luar)
pub fn gis_shp(t: &J, z0: f64, ztopo: &dyn Fn(f64, f64) -> f64, tgl: (i32, u32, u32)) -> Option<(String, Vec<u8>, String)> {
    let kol: Vec<Kol> = t["kolom"].as_array().map(|a| a.iter().map(Kol::dari).collect()).unwrap_or_default();
    let cols: Vec<KolDbf> = kol
        .iter()
        .map(|k| {
            let n = ["integer", "smallint", "largeint", "float", "decimal"].contains(&k.tp.as_str());
            let d = match k.tp.as_str() {
                "integer" | "smallint" | "largeint" => 0,
                "decimal" => if k.d == 0 { 3 } else { k.d.min(8) },
                _ => 6,
            };
            KolDbf { nm: k.nm.clone(), t: if n { 'N' } else { 'C' }, d }
        })
        .collect();
    let bb = t["bb"].as_array().cloned().unwrap_or_default();
    let hapus = t["hapus"].as_array().cloned().unwrap_or_default();
    let kz = kol.iter().position(|c| matches!(c.nm.to_lowercase().as_str(), "elev" | "elevation" | "rl" | "z" | "elev_m" | "height"));
    let mut l3 = [
        Lapis { akhir: "titik", tipe: "pt", recs: vec![], cols: cols.clone(), rows: vec![] },
        Lapis { akhir: "garis", tipe: "ln", recs: vec![], cols: cols.clone(), rows: vec![] },
        Lapis { akhir: "poligon", tipe: "pg", recs: vec![], cols, rows: vec![] },
    ];
    let zt = |e: f64, n: f64| {
        let z = ztopo(e, n);
        if z.is_finite() { z } else { z0 }
    };
    for (i, g) in t["geom"].as_array().into_iter().flatten().enumerate() {
        let Some(g) = Geo::dari(g) else { continue };
        if hapus.get(i).and_then(|h| h.as_bool()).unwrap_or(false) {
            continue;
        }
        let li = match g.t.as_str() {
            "pt" => 0,
            "ln" => 1,
            "pg" => 2,
            _ => continue,
        };
        let row: Vec<J> = (0..kol.len()).map(|j| bb.get(i).and_then(|r| r.get(j)).cloned().unwrap_or(J::Null)).collect();
        let z = |q: &[f64]| -> f64 {
            if let Some(z) = q.get(2).filter(|z| z.is_finite()) {
                return *z;
            }
            if let Some(k) = kz {
                let v = num(row.get(k).unwrap_or(&J::Null));
                if v > 0.0 {
                    return v;
                }
            }
            zt(q[0], q[1])
        };
        if li == 0 {
            for r in &g.c {
                let q = &r[0];
                l3[0].recs.push(vec![vec![vec![q[0], q[1], z(q)]]]);
                l3[0].rows.push(row.clone());
            }
            continue;
        }
        l3[li].recs.push(g.c.iter().map(|r| r.iter().map(|q| vec![q[0], q[1], z(q)]).collect()).collect());
        l3[li].rows.push(row);
    }
    let prj = t["proj"]["wkt"].as_str().filter(|s| !s.is_empty());
    let nm = t["nm"].as_str().unwrap_or("data");
    let (zn, zb, _) = paket_shp(nm, &l3, prj, tgl)?;
    let n = l3.iter().map(|l| l.recs.len()).sum::<usize>();
    Some((zn, zb, format!("SHP \"{nm}\": {} objek{}", ribu(n), if prj.is_some() { "" } else { " (tanpa .prj — sistem koordinat = koordinat project)" })))
}

/// `fmSHP` — fitur pemetaan (`pemetaan.F` mentah) → paket SHP "Pemetaan"
pub fn fm_shp(fm: &J, tgl: (i32, u32, u32)) -> Option<(String, Vec<u8>, String)> {
    let ff = fm["F"].as_array().filter(|a| !a.is_empty())?;
    let vk = |f: &J| -> Map<String, J> {
        let mut o = Map::new();
        if let Some(a) = f["a"].as_object() {
            for (k, v) in a {
                if !v.is_object() && !v.is_array() {
                    o.insert(k.clone(), v.clone());
                }
            }
            if let Some(vv) = a.get("v").and_then(|v| v.as_object()) {
                for (e, x) in vv {
                    if !x.is_null() && !o.keys().any(|k| k.to_lowercase() == e.to_lowercase()) {
                        o.insert(e.clone(), x.clone());
                    }
                }
            }
        }
        o
    };
    let grup = ["pt", "line", "poly"];
    let mut l3: Vec<Lapis> = [("titik", "pt"), ("garis", "ln"), ("poligon", "pg")].iter().map(|&(a, t)| Lapis { akhir: a, tipe: t, recs: vec![], cols: vec![], rows: vec![] }).collect();
    for (gi, g) in grup.iter().enumerate() {
        let fs: Vec<&J> = ff.iter().filter(|f| f["k"].as_str().map(|k| crate::lapangan::fmk(k)).filter(|x| x.0 != "Fitur").map(|x| x.1) == Some(g)).collect();
        let vv: Vec<Map<String, J>> = fs.iter().map(|f| vk(f)).collect();
        let mut ks: Vec<String> = Vec::new();
        for o in &vv {
            for k in o.keys() {
                if !ks.contains(k) {
                    ks.push(k.clone());
                }
            }
        }
        let kosong = |v: Option<&J>| matches!(v, None | Some(J::Null)) || matches!(v, Some(J::String(s)) if s.is_empty());
        let mut cols = vec![
            KolDbf { nm: "OW_ID".into(), t: 'N', d: 0 },
            KolDbf { nm: "OW_JENIS".into(), t: 'C', d: 0 },
            KolDbf { nm: "OW_NAMA".into(), t: 'C', d: 0 },
            KolDbf { nm: "OW_LAYER".into(), t: 'C', d: 0 },
            KolDbf { nm: "OW_PJG_M".into(), t: 'N', d: 2 },
        ];
        for k in &ks {
            let n = vv.iter().all(|o| kosong(o.get(k)) || num(o.get(k).unwrap()).is_finite()) && vv.iter().any(|o| !kosong(o.get(k)));
            cols.push(KolDbf { nm: k.clone(), t: if n { 'N' } else { 'C' }, d: 6 });
        }
        let l = &mut l3[gi];
        l.cols = cols;
        for (fi, f) in fs.iter().enumerate() {
            let pts: Vec<Vec<f64>> = f["pts"].as_array().map(|a| a.iter().map(|q| (0..3).map(|i| q[i].as_f64().unwrap_or(f64::NAN)).collect()).collect()).unwrap_or_default();
            if pts.is_empty() {
                continue;
            }
            let mut len = 0.0;
            for i in 1..pts.len() {
                let (a, b) = (&pts[i - 1], &pts[i]);
                len += ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
            }
            let k = f["k"].as_str().unwrap_or("");
            let mut row = vec![f["id"].clone(), J::from(crate::lapangan::fmk(k).0), f["nm"].clone(), J::from(crate::pemetaan::fm_grp(f)), json!(len)];
            row.extend(ks.iter().map(|k| vv[fi].get(k).cloned().unwrap_or(J::Null)));
            if *g == "pt" {
                for q in &pts {
                    l.recs.push(vec![vec![q.clone()]]);
                    l.rows.push(row.clone());
                }
            } else {
                l.recs.push(vec![pts.clone()]);
                l.rows.push(row);
            }
        }
    }
    let (zn, zb, _) = paket_shp("Pemetaan", &l3, None, tgl)?;
    let n = l3.iter().map(|l| l.recs.len()).sum::<usize>();
    Some((zn, zb, format!("SHP Pemetaan: {} fitur (koordinat = koordinat project)", ribu(n))))
}

// ------------------------------------------------------------------ ekspor tabel GIS (`ekspCSV`, `ekspDXF`)

fn csvq(v: &J) -> String {
    let s = js_str(v);
    if s.contains(['"', ',', '\n', ';']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }
}

/// nilai baris `i` kolom `j` dari entri tersimpan
fn sel(t: &J, i: usize, j: usize) -> J {
    t["bb"].get(i).and_then(|r| r.get(j)).cloned().unwrap_or(J::Null)
}

/// `ekspCSV` (tanpa BOM; BOM ditambahkan penulis berkas)
pub fn gis_csv(t: &J) -> String {
    let kol: Vec<Kol> = t["kolom"].as_array().map(|a| a.iter().map(Kol::dari).collect()).unwrap_or_default();
    let mut l = vec![["MI_X", "MI_Y", "MI_GEOM"].iter().map(|s| s.to_string()).chain(kol.iter().map(|k| csvq(&J::from(k.nm.clone())))).collect::<Vec<_>>().join(",")];
    let n = t["bb"].as_array().map(|a| a.len()).unwrap_or(0);
    for i in 0..n {
        if t["hapus"][i].as_bool() == Some(true) {
            continue;
        }
        let g = t["geom"].get(i).and_then(Geo::dari);
        let (mut x, mut y, mut gt) = (String::new(), String::new(), String::new());
        if let Some(g) = &g {
            let a: Vec<&Vec<f64>> = g.c.iter().flatten().collect();
            let m = a.len() as f64;
            x = to_fixed_s(a.iter().map(|q| q[0]).sum::<f64>() / m, 2);
            y = to_fixed_s(a.iter().map(|q| q[1]).sum::<f64>() / m, 2);
            gt = g.t.clone();
        }
        let mut r = vec![csvq(&J::from(x)), csvq(&J::from(y)), csvq(&J::from(gt))];
        r.extend((0..kol.len()).map(|j| csvq(&sel(t, i, j))));
        l.push(r.join(","));
    }
    l.join("\r\n")
}

/// `ekspDXF` — `z_of(E, N, baris)` RL (kolom elevasi bila baris diberikan, topografi + 0,5, cadangan z0)
pub fn gis_dxf(t: &J, z_of: &dyn Fn(f64, f64, Option<usize>) -> f64) -> String {
    let nm = t["nm"].as_str().unwrap_or("");
    let kol: Vec<Kol> = t["kolom"].as_array().map(|a| a.iter().map(Kol::dari).collect()).unwrap_or_default();
    let ck = t["ck"].as_str().and_then(|c| if c.is_empty() { None } else { kol.iter().position(|k| k.nm == c).or(Some(usize::MAX)) });
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^\w-]+").unwrap());
    let ly = |v: &J| {
        let falsy = match v {
            J::Null => true,
            J::Bool(b) => !b,
            J::Number(n) => n.as_f64().is_none_or(|x| x == 0.0 || x.is_nan()),
            J::String(s) => s.is_empty(),
            _ => false,
        };
        let s = if falsy { nm.to_string() } else { js_str(v) };
        let r = RE.replace_all(&s, "_");
        let c: String = r.chars().take(60).collect();
        if c.is_empty() { "GIS".to_string() } else { c }
    };
    let f3 = |x: f64| to_fixed_s(if x.is_nan() { 0.0 } else { x }, 3);
    let mut o: Vec<String> = ["0", "SECTION", "2", "ENTITIES"].iter().map(|s| s.to_string()).collect();
    for (i, g) in t["geom"].as_array().into_iter().flatten().enumerate() {
        let Some(g) = Geo::dari(g) else { continue };
        let lay = match ck {
            Some(j) => ly(&if j == usize::MAX { J::Null } else { sel(t, i, j) }),
            None => ly(&J::from(nm)),
        };
        if g.t == "pt" {
            for r in &g.c {
                let q = &r[0];
                let z = z_of(q[0], q[1], Some(i));
                o.extend(["0", "POINT", "8"].map(String::from));
                o.extend([lay.clone(), "10".into(), f3(q[0]), "20".into(), f3(q[1]), "30".into(), f3(z)]);
            }
            continue;
        }
        for r in &g.c {
            o.extend(["0".into(), "POLYLINE".into(), "8".into(), lay.clone(), "66".into(), "1".into(), "70".into(), if g.t == "pg" { "9" } else { "8" }.into()]);
            for q in r {
                o.extend(["0".into(), "VERTEX".into(), "8".into(), lay.clone(), "10".into(), f3(q[0]), "20".into(), f3(q[1]), "30".into(), f3(z_of(q[0], q[1], None)), "70".into(), "32".into()]);
            }
            o.extend(["0", "SEQEND"].map(String::from));
        }
    }
    o.extend(["0", "ENDSEC", "0", "EOF"].map(String::from));
    o.join("\r\n")
}

// ------------------------------------------------------------------ Arsip GIS → Pemetaan (`dialog`, `jadikan`)

/// `gT`
pub fn g_t(t: &str) -> &'static str {
    match t {
        "pg" => "poly",
        "ln" => "line",
        _ => "pt",
    }
}

/// pilihan kategori per jenis geometri (`KAT`)
pub fn kat(gt: &str) -> &'static [(&'static str, &'static str)] {
    match gt {
        "line" => &[("vein", "Vein pick-up"), ("kon", "Kontak geologi"), ("sl", "Jejak struktur"), ("ch", "Channel sampling")],
        "poly" => &[("pol", "Poligon litologi / alterasi"), ("kon", "Kontak geologi (sebagai garis)")],
        _ => &[("obs", "Stasiun observasi / foto"), ("grab", "Grab sample")],
    }
}

/// `tebak`: kategori awal sebuah kelas
pub fn tebak(nm: &str, gt: &str, kolom: &[String]) -> &'static str {
    static AU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(au|au_?ppm|au_?gpt|grade)$").unwrap());
    static GR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"grab|sampel|sample|rock").unwrap());
    static VN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"vein|urat|vn\b|qz|kuarsa|quartz|lode").unwrap());
    static SL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"sesar|fault|struk|kekar|joint|shear|lineament|kelurusan|frac").unwrap());
    static CH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"channel|ch\b|parit|trench").unwrap());
    let s = nm.to_lowercase();
    if gt == "pt" {
        return if kolom.iter().any(|k| AU.is_match(k)) || GR.is_match(&s) { "grab" } else { "obs" };
    }
    if gt == "poly" {
        return "pol";
    }
    if VN.is_match(&s) {
        "vein"
    } else if SL.is_match(&s) {
        "sl"
    } else if CH.is_match(&s) {
        "ch"
    } else {
        "kon"
    }
}

fn nilai_kelas(t: &J, i: usize, ck: Option<usize>) -> String {
    match ck {
        Some(j) => {
            let s = js_str(&sel(t, i, j));
            let s = s.trim();
            if s.is_empty() { "(kosong)".into() } else { s.into() }
        }
        None => t["nm"].as_str().unwrap_or("").into(),
    }
}

fn kol_ix(t: &J, nm: &str) -> Option<usize> {
    if nm.is_empty() {
        return None;
    }
    t["kolom"].as_array()?.iter().position(|k| k["nm"].as_str() == Some(nm))
}

/// kelas (jenis geometri, nilai, jumlah objek) untuk dialog "Jadikan data pemetaan"
pub fn kelas_jadikan(t: &J, ck: &str) -> Vec<(&'static str, String, usize)> {
    let ck = kol_ix(t, ck);
    let mut m: Vec<(&'static str, String, usize)> = Vec::new();
    for (i, g) in t["geom"].as_array().into_iter().flatten().enumerate() {
        let Some(g) = Geo::dari(g) else { continue };
        if t["hapus"][i].as_bool() == Some(true) {
            continue;
        }
        let gt = g_t(&g.t);
        let v = nilai_kelas(t, i, ck);
        let n = if g.t == "pt" { g.c.len() } else { 1 };
        match m.iter_mut().find(|x| x.0 == gt && x.1 == v) {
            Some(e) => e.2 += n,
            None => m.push((gt, v, n)),
        }
    }
    m.sort_by(|a, b| a.0.cmp(b.0).then(b.2.cmp(&a.2)));
    m
}

/// `drape`: RL tiap titik (Z bila ada & ≠ 0, selain itu topografi) + titik sisipan tiap `step` m
fn drape_garis(r: &[Vec<f64>], z0: f64, step: f64, zt: &dyn Fn(f64, f64) -> f64) -> Vec<[f64; 3]> {
    let ada = |z: Option<&f64>| z.is_some_and(|z| z.is_finite() && *z != 0.0);
    let ztopo = |e: f64, n: f64| {
        let z = zt(e, n);
        if z.is_finite() { z } else { z0 }
    };
    let mut p = Vec::new();
    for i in 0..r.len() {
        let a = &r[i];
        p.push([a[0], a[1], if ada(a.get(2)) { a[2] } else { ztopo(a[0], a[1]) }]);
        if i + 1 < r.len() && !ada(a.get(2)) {
            let b = &r[i + 1];
            let d = (b[0] - a[0]).hypot(b[1] - a[1]);
            let n = ((d / step).floor() as usize).min(200);
            for k in 1..n {
                let t = k as f64 / n as f64;
                let (e, nn) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
                p.push([e, nn, ztopo(e, nn)]);
            }
        }
    }
    p
}

/// `jadikan`: objek tabel GIS (entri tersimpan) → fitur pemetaan; `peta` = (jenis, nilai kelas) → kategori.
/// Mengembalikan jumlah fitur baru.
pub fn jadikan(t: &J, z0: f64, ck: &str, lk: &str, peta: &[((&str, String), String)], fm: &mut J, ztopo: &dyn Fn(f64, f64) -> f64) -> usize {
    use crate::pemetaan as pm;
    let kol: Vec<Kol> = t["kolom"].as_array().map(|a| a.iter().map(Kol::dari).collect()).unwrap_or_default();
    let tnm = t["nm"].as_str().unwrap_or("").to_string();
    let (cki, lki) = (kol_ix(t, ck), kol_ix(t, lk));
    let kz = kol.iter().position(|c| matches!(c.nm.to_lowercase().as_str(), "elev" | "elevation" | "rl" | "z" | "elev_m" | "height"));
    let els: Vec<String> = fm["els"].as_array().map(|a| a.iter().map(js_str).collect()).unwrap_or_default();
    static SUF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s_]*(\(?(ppm|ppb|gpt|g/t|pct|%)\)?)$").unwrap());
    let el_of = |nm: &str| -> Option<String> {
        let lo = nm.to_lowercase();
        let s = SUF.replace(&lo, "").to_string();
        els.iter().find(|e| e.to_lowercase() == lo || e.to_lowercase() == s).cloned()
    };
    let atr = |i: usize, grab: bool| -> Map<String, J> {
        let mut a = Map::new();
        for (j, k) in kol.iter().enumerate() {
            let v = sel(t, i, j);
            if v.is_null() || v.as_str() == Some("") {
                continue;
            }
            let lo = k.nm.to_lowercase();
            if lo == "sid" {
                a.insert("sid".into(), J::from(js_str(&v)));
                continue;
            }
            let key = if ["grup", "kode", "tipe"].contains(&lo.as_str()) { format!("gis_{}", k.nm) } else { k.nm.clone() };
            a.insert(key, v.clone());
            let x = num(&v);
            if grab && x.is_finite() && !v.is_boolean() {
                if let Some(e) = el_of(&k.nm) {
                    let vv = a.entry("v").or_insert_with(|| json!({}));
                    vv[e] = jn(x);
                }
            }
        }
        a.insert("sumber".into(), J::from(tnm.clone()));
        a
    };
    if !fm["F"].is_array() {
        fm["F"] = json!([]);
    }
    let mut cnt: std::collections::HashMap<String, usize> = Default::default();
    let mut n = 0;
    let geoms: Vec<J> = t["geom"].as_array().cloned().unwrap_or_default();
    for (i, g) in geoms.iter().enumerate() {
        let Some(g) = Geo::dari(g) else { continue };
        if t["hapus"][i].as_bool() == Some(true) {
            continue;
        }
        let gt = g_t(&g.t);
        let v = nilai_kelas(t, i, cki);
        let Some(k) = peta.iter().find(|(key, _)| key.0 == gt && key.1 == v).map(|x| x.1.clone()) else { continue };
        if k.is_empty() || !pm::FMK.iter().any(|x| x.0 == k) {
            continue;
        }
        let kk = pm::fmk(&k);
        let mut tambah = |pts: Vec<[f64; 3]>, fm: &mut J| {
            let mut a = atr(i, k == "grab");
            if k == "pol" {
                a.insert("kode".into(), J::from(v.clone()));
                if cki.is_some() {
                    a.insert("tipe".into(), J::from(ck));
                }
            } else {
                a.insert("grup".into(), J::from(v.clone()));
            }
            let id = fm["id"].as_i64().unwrap_or(fm["F"].as_array().map(|x| x.len()).unwrap_or(0) as i64 + 1);
            fm["id"] = json!(id + 1);
            let nama = (|| {
                if let Some(j) = lki {
                    let s = js_str(&sel(t, i, j));
                    if !s.trim().is_empty() {
                        return s.trim().to_string();
                    }
                }
                if k == "grab" {
                    if let Some(s) = a.get("sid").and_then(|x| x.as_str()) {
                        return s.to_string();
                    }
                }
                let c = cnt.entry(k.clone()).or_insert_with(|| fm["F"].as_array().map(|x| x.iter().filter(|f| pm::kunci(f) == k).count()).unwrap_or(0));
                *c += 1;
                format!("{}-{:03}", kk.4, c)
            })();
            if k == "grab" && !a.contains_key("sid") {
                a.insert("sid".into(), J::from(nama.clone()));
            }
            let mut f = json!({"id": id, "k": k, "nm": nama, "pts": [], "on": true, "a": J::Object(a)});
            pm::set_pts(&mut f, &pts);
            if k == "ch" {
                pm::iv_seg(&mut f);
            }
            fm["F"].as_array_mut().unwrap().push(f);
            n += 1;
        };
        if kk.2 == "pt" {
            for r in &g.c {
                let q = &r[0];
                let z = match q.get(2) {
                    Some(z) if z.is_finite() && *z != 0.0 => *z,
                    _ => {
                        let zk = kz.map(|j| num(&sel(t, i, j))).filter(|z| z.is_finite() && *z > 0.0);
                        zk.unwrap_or_else(|| {
                            let z = ztopo(q[0], q[1]);
                            if z.is_finite() { z } else { z0 }
                        })
                    }
                };
                tambah(vec![[q[0], q[1], z]], fm);
            }
            continue;
        }
        for r0 in &g.c {
            let mut r: Vec<Vec<f64>> = r0.iter().filter(|q| q[0].is_finite() && q[1].is_finite()).cloned().collect();
            if (kk.2 == "poly" || g.t == "pg") && r.len() > 1 && r[0][0] == r[r.len() - 1][0] && r[0][1] == r[r.len() - 1][1] {
                r.pop();
            }
            if kk.2 == "poly" && r.len() < 3 {
                continue;
            }
            if kk.2 == "line" && g.t == "pg" && r.len() > 2 {
                r.push(r[0].clone());
            }
            if r.len() < 2 {
                continue;
            }
            tambah(drape_garis(&r, z0, 5.0, ztopo), fm);
        }
    }
    n
}
