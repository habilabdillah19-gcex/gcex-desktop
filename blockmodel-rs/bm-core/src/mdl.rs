//! Pembaca block model Surpac `.mdl` Version 4.0 (`SA.mdlParseHead`, `web-src/mdlattr.js`, `SA.readMDL`, `SA.mdlExpr`).
//! Disalin dari `pitstudio-rs/ps-core/src/mdl.rs`, ditambah saringan pit / topografi dan pemilihan atribut.
//! Dibaca per potongan, jadi file GB tidak dimuat sekaligus. Hanya blok yang lolos saringan yang tersimpan di memori.
use crate::js;
use crate::model::{Model, buat_kategori, ukuran_teks};
use crate::permukaan::Grid;
use crate::waktu;
use serde_json::{Value, json};
use std::io::Read;

#[derive(Debug, Clone, PartialEq)]
pub enum NilaiBawaan {
    Angka(f64),
    Teks(String),
}

#[derive(Debug, Clone)]
pub struct AtributMdl {
    pub nama: String,
    pub kalkulasi: bool,
    pub ekspresi: String,
    /// 1 = integer, 2 = real, 3 = karakter, 4/5 = float / double (tersimpan)
    pub tipe: i32,
    pub bawaan: NilaiBawaan,
    pub deskripsi: String,
}

#[derive(Debug, Clone)]
pub struct KepalaMdl {
    pub nama: String,
    pub origin: [f64; 3],
    pub root: [f64; 3],
    pub extent: [f64; 3],
    pub rot: i32,
    pub atribut: Vec<AtributMdl>,
    /// posisi byte record blok pertama
    pub data: usize,
    /// kepala berkas apa adanya dan letak nama model di dalamnya, dipakai lagi saat ekspor `.mdl`
    pub mentah: Vec<u8>,
    pub nm: (usize, usize),
    pub berkas: String,
    pub ukuran: u64,
}

#[derive(Default)]
pub struct OpsiMdl<'a> {
    pub z_min: Option<f64>,
    pub z_maks: Option<f64>,
    /// atribut yang dimuat; `None` = semua
    pub atribut: Option<Vec<String>>,
    pub pit: Option<&'a Grid>,
    pub topo: Option<&'a Grid>,
    /// batas jumlah blok; `None` = dari ukuran memori per blok
    pub maks_blok: Option<usize>,
}

// ---------------------------------------------------------------- kepala
enum Gagal {
    Kurang,
    Galat(String),
}

struct Buf<'a>(&'a [u8]);
impl Buf<'_> {
    fn i32(&self, p: usize) -> i32 {
        i32::from_be_bytes(self.0[p..p + 4].try_into().unwrap())
    }
    fn u32(&self, p: usize) -> u32 {
        u32::from_be_bytes(self.0[p..p + 4].try_into().unwrap())
    }
    fn f64(&self, p: usize) -> f64 {
        f64::from_be_bytes(self.0[p..p + 8].try_into().unwrap())
    }
    fn latin1(&self, a: usize, b: usize) -> String {
        self.0[a..b].iter().map(|&c| cp1252(c)).collect()
    }
    /// teks sampai byte 0 → (teks, posisi sesudah 0)
    fn str0(&self, p: usize) -> Result<(String, usize), Gagal> {
        let mut e = p;
        while e < self.0.len() && self.0[e] != 0 {
            e += 1;
        }
        if e >= self.0.len() {
            return Err(Gagal::Kurang);
        }
        Ok((self.latin1(p, e), e + 1))
    }
}

fn cp1252(b: u8) -> char {
    const T: [u16; 32] = [
        0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C,
        0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
    ];
    if (0x80..0xA0).contains(&b) { char::from_u32(T[(b - 0x80) as usize] as u32).unwrap_or('\u{fffd}') } else { b as char }
}

#[derive(Clone, Copy)]
enum Lebar {
    B(usize),
    S(usize),
    D4,
    D8,
    Ds,
}

fn kandidat(ty: i32) -> Vec<Lebar> {
    use Lebar::*;
    match ty {
        1 => vec![B(5), B(9), B(4), B(8), B(13), D4, D8],
        2 | 4 | 5 => vec![B(9), B(8), B(13), B(5), B(17), D8, D4],
        3 => vec![S(1), S(0), S(5), S(9), Ds],
        _ => vec![B(9), B(5), S(1), B(8), B(4), B(13), B(17), S(0), S(5), D8, D4, Ds],
    }
}

fn dikenal(ty: i32) -> bool {
    matches!(ty, 1..=5)
}
fn cetak(b: u8) -> bool {
    (32..127).contains(&b)
}

/// `mdlAttrs`: daftar atribut dengan verifikasi lebar nilai bawaan (runut-balik sampai kunci blok pertama).
fn mdl_attrs(b: &Buf, p: usize, na: usize) -> Result<(Vec<AtributMdl>, usize), Gagal> {
    let l = b.0.len();
    let mut langkah = 0usize;
    let dat_ok = |q: usize| -> Result<bool, Gagal> {
        let q = q + 4;
        if q + 8 > l {
            return Err(Gagal::Kurang);
        }
        Ok((b.u32(q) & 31) <= 24)
    };
    let desk = |q: usize| -> Result<Option<(String, usize)>, Gagal> {
        let mut e = q;
        while e < l && e - q < 128 && cetak(b.0[e]) {
            e += 1;
        }
        if e >= l {
            return Err(Gagal::Kurang);
        }
        Ok((e - q < 128 && b.0[e] == 0).then(|| (b.latin1(q, e), e + 1)))
    };
    fn baca(
        b: &Buf,
        p: usize,
        i: usize,
        na: usize,
        langkah: &mut usize,
        dat_ok: &dyn Fn(usize) -> Result<bool, Gagal>,
        desk: &dyn Fn(usize) -> Result<Option<(String, usize)>, Gagal>,
    ) -> Result<Option<(Vec<AtributMdl>, usize)>, Gagal> {
        let l = b.0.len();
        *langkah += 1;
        if *langkah > 20000 {
            return Ok(None);
        }
        if i == na {
            return Ok(if dat_ok(p)? { Some((Vec::new(), p)) } else { None });
        }
        let mut e = p;
        while e < l && e - p < 96 && cetak(b.0[e]) {
            e += 1;
        }
        if e >= l {
            return Err(Gagal::Kurang);
        }
        if e == p || e - p >= 96 || b.0[e] != 0 {
            return Ok(None);
        }
        let nm = b.latin1(p, e);
        let mut q = e + 1;
        if q + 12 > l {
            return Err(Gagal::Kurang);
        }
        let calc = b.i32(q);
        if calc != 0 && calc != 1 {
            return Ok(None);
        }
        q += 8;
        let atr = |kalk: bool, eks: String, tipe: i32, bawaan: NilaiBawaan, ds: String| AtributMdl {
            nama: nm.clone(),
            kalkulasi: kalk,
            ekspresi: eks,
            tipe,
            bawaan,
            deskripsi: ds,
        };
        if calc == 1 {
            let (x, xp) = b.str0(q)?;
            for k in 0..2 {
                if let Some((mut a, pp)) = baca(b, xp + k, i + 1, na, langkah, dat_ok, desk)? {
                    a.insert(0, atr(true, x.clone(), 0, NilaiBawaan::Angka(0.0), String::new()));
                    return Ok(Some((a, pp)));
                }
            }
            if let Some((ds, dp)) = desk(xp)? {
                if !ds.is_empty() {
                    if let Some((mut a, pp)) = baca(b, dp, i + 1, na, langkah, dat_ok, desk)? {
                        a.insert(0, atr(true, x, 0, NilaiBawaan::Angka(0.0), ds));
                        return Ok(Some((a, pp)));
                    }
                }
            }
            return Ok(None);
        }
        if q + 28 > l {
            return Err(Gagal::Kurang);
        }
        let ty = b.i32(q);
        q += 4;
        for w in kandidat(ty) {
            match w {
                Lebar::D4 | Lebar::D8 | Lebar::Ds => {
                    let (dvl, vq) = match w {
                        Lebar::Ds => {
                            let (s, sp) = b.str0(q)?;
                            (NilaiBawaan::Teks(s), sp)
                        }
                        _ => {
                            if q + 8 > l {
                                return Err(Gagal::Kurang);
                            }
                            if matches!(w, Lebar::D4) { (NilaiBawaan::Angka(b.i32(q) as f64), q + 4) } else { (NilaiBawaan::Angka(b.f64(q)), q + 8) }
                        }
                    };
                    let Some((ds, dp)) = desk(vq)? else { continue };
                    if ds.is_empty() {
                        continue;
                    }
                    if let Some((mut a, pp)) = baca(b, dp, i + 1, na, langkah, dat_ok, desk)? {
                        let tipe = if dikenal(ty) {
                            ty
                        } else if matches!(w, Lebar::Ds) {
                            3
                        } else if matches!(w, Lebar::D4) {
                            1
                        } else {
                            2
                        };
                        a.insert(0, atr(false, String::new(), tipe, dvl, ds));
                        return Ok(Some((a, pp)));
                    }
                }
                Lebar::S(k) | Lebar::B(k) => {
                    let teks = matches!(w, Lebar::S(_));
                    let (dvl, nq, v0) = if teks {
                        let (s, sp) = b.str0(q)?;
                        (NilaiBawaan::Teks(s), sp + k, sp)
                    } else {
                        let int = k == 5 || k == 4;
                        let v = if int { b.i32(q) as f64 } else { b.f64(q) };
                        (NilaiBawaan::Angka(v), q + k, q + if int { 4 } else { 8 })
                    };
                    if nq > l {
                        return Err(Gagal::Kurang);
                    }
                    // byte ekor sesudah nilai tidak boleh huruf (itu awal nama atribut berikutnya)
                    if (v0..nq).any(|z| cetak(b.0[z])) {
                        continue;
                    }
                    if let Some((mut a, pp)) = baca(b, nq, i + 1, na, langkah, dat_ok, desk)? {
                        let tipe = if dikenal(ty) {
                            ty
                        } else if teks {
                            3
                        } else if k == 5 || k == 4 {
                            1
                        } else {
                            2
                        };
                        a.insert(0, atr(false, String::new(), tipe, dvl, String::new()));
                        return Ok(Some((a, pp)));
                    }
                }
            }
        }
        Ok(None)
    }
    match baca(b, p, 0, na, &mut langkah, &dat_ok, &desk)? {
        Some(r) => Ok(r),
        None => Err(Gagal::Galat("Daftar atribut .mdl tidak bisa dipastikan. Kirim file .mdl ini ke admin GC-Ex.".into())),
    }
}

fn parse_kepala(u: &[u8], nama_berkas: &str) -> Result<KepalaMdl, Gagal> {
    let b = Buf(u);
    let l = u.len();
    if l < 19 {
        return Err(Gagal::Kurang);
    }
    if &u[..19] != b"### Block Model ###" {
        return Err(Gagal::Galat(format!("{nama_berkas}: bukan file block model Surpac (.mdl).")));
    }
    let nl = |a: usize| u[a..].iter().position(|&c| c == 10).map(|k| a + k);
    let Some(a) = nl(0) else { return Err(Gagal::Kurang) };
    let Some(c) = nl(a + 1) else { return Err(Gagal::Kurang) };
    let mut p = c + 1;
    let ver = if p >= 21 { b.latin1(20.min(p - 1), p - 1) } else { String::new() };
    let ok_ver = ver.find("Version").is_some_and(|k| ver[k + 7..].trim_start().starts_with('4'));
    if !ok_ver {
        return Err(Gagal::Galat(format!("{nama_berkas}: versi {ver} belum didukung (yang didukung: Version 4.0).")));
    }
    if p >= l {
        return Err(Gagal::Kurang);
    }
    if u[p] == 0 {
        p += 1;
    }
    let nm0 = p;
    let (nm, np) = b.str0(p)?;
    p = np + 1;
    if p + 12 + 72 + 8 > l {
        return Err(Gagal::Kurang);
    }
    p += 12;
    let d: Vec<f64> = (0..9).map(|i| b.f64(p + i * 8)).collect();
    p += 72;
    let (rot, na) = (b.i32(p), b.i32(p + 4));
    p += 8;
    if !(na > 0 && na < 500) {
        return Err(Gagal::Galat(format!("Header .mdl tidak dikenali (jumlah atribut {na}).")));
    }
    if !(d[3] > 0.0 && d[4] > 0.0 && d[5] > 0.0 && d[6] > 0.0) {
        return Err(Gagal::Galat("Header .mdl tidak dikenali (ukuran model).".into()));
    }
    let (atribut, pp) = mdl_attrs(&b, p, na as usize)?;
    p = pp + 4;
    if p > l {
        return Err(Gagal::Kurang);
    }
    let nama = if nm.to_ascii_lowercase().ends_with(".mdl") { nm[..nm.len() - 4].to_string() } else { nm };
    Ok(KepalaMdl { nama, origin: [d[0], d[1], d[2]], root: [d[3], d[4], d[5]], extent: [d[6], d[7], d[8]], rot, atribut, data: p, mentah: u[..p].to_vec(), nm: (nm0, np - 1), berkas: nama_berkas.into(), ukuran: 0 })
}

/// Baca kepala dari awal berkas (1 MB, diperbesar × 8 bila belum cukup), seperti `SA.mdlHead`.
pub fn baca_kepala(f: &mut (impl Read + std::io::Seek), nama_berkas: &str) -> Result<KepalaMdl, String> {
    let n = f.seek(std::io::SeekFrom::End(0)).map_err(|e| e.to_string())? as usize;
    let mut len = n.min(1 << 20);
    loop {
        f.seek(std::io::SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        let mut u = vec![0u8; len];
        f.read_exact(&mut u).map_err(|e| e.to_string())?;
        match parse_kepala(&u, nama_berkas) {
            Ok(mut k) => {
                k.ukuran = n as u64;
                return Ok(k);
            }
            Err(Gagal::Galat(e)) => return Err(e),
            Err(Gagal::Kurang) if len < n => len = n.min(len * 8),
            Err(Gagal::Kurang) => return Err(format!("{nama_berkas}: header .mdl terpotong.")),
        }
    }
}

// ---------------------------------------------------------------- ekspresi IIF (SA.mdlExpr)
#[derive(Debug, Clone, PartialEq)]
pub enum Nilai {
    Angka(f64),
    Teks(String),
    Bool(bool),
    /// `undefined` (kode kategori kosong)
    Kosong,
    /// `null` (nama atribut tanpa nilai tersimpan)
    Null,
}

impl Nilai {
    fn angka(&self) -> f64 {
        match self {
            Nilai::Angka(v) => *v,
            Nilai::Bool(b) => *b as i32 as f64,
            Nilai::Teks(s) => js::number(s),
            Nilai::Kosong => f64::NAN,
            Nilai::Null => 0.0,
        }
    }
    fn benar(&self) -> bool {
        match self {
            Nilai::Angka(v) => *v != 0.0 && !v.is_nan(),
            Nilai::Bool(b) => *b,
            Nilai::Teks(s) => !s.is_empty(),
            Nilai::Kosong | Nilai::Null => false,
        }
    }
    /// String(v) JavaScript
    pub fn teks(&self) -> String {
        match self {
            Nilai::Angka(v) => js::angka(*v),
            Nilai::Teks(s) => s.clone(),
            Nilai::Bool(b) => b.to_string(),
            Nilai::Kosong => "undefined".into(),
            Nilai::Null => "null".into(),
        }
    }
}

#[derive(Debug, Clone)]
enum Tok {
    Angka(f64),
    Teks(String),
    Var(String),
    Iif,
    Op(&'static str),
}

#[derive(Debug, Clone)]
enum Eks {
    Lit(Nilai),
    Var(String),
    Iif(Box<Eks>, Box<Eks>, Box<Eks>),
    Un(&'static str, Box<Eks>),
    Bin(&'static str, Box<Eks>, Box<Eks>),
}

/// Ekspresi atribut kalkulasi Surpac (IIF, AND/OR/NOT, perbandingan, + − × ÷, teks "…"/'…').
pub struct Ekspresi {
    akar: Eks,
    pub vars: Vec<String>,
}

impl Ekspresi {
    pub fn parse(ex: &str, atribut: &[AtributMdl]) -> Result<Ekspresi, String> {
        let names: std::collections::HashMap<String, String> = atribut.iter().map(|a| (a.nama.to_lowercase(), a.nama.clone())).collect();
        let s: Vec<char> = ex.chars().collect();
        let (mut t, mut i, mut vars) = (Vec::new(), 0usize, Vec::<String>::new());
        while i < s.len() {
            let c = s[i];
            if c.is_whitespace() {
                i += 1;
                continue;
            }
            if c == '"' || c == '\'' {
                let j = s[i + 1..].iter().position(|&d| d == c).map(|k| i + 1 + k).ok_or("string tidak tertutup")?;
                t.push(Tok::Teks(s[i + 1..j].iter().collect()));
                i = j + 1;
                continue;
            }
            // /^[0-9]*\.?[0-9]+(e[-+]?\d+)?/i
            let rest: String = s[i..].iter().collect();
            if let Some(m) = cocok_angka(&rest) {
                t.push(Tok::Angka(m.parse().unwrap_or(f64::NAN)));
                i += m.chars().count();
                continue;
            }
            if c.is_ascii_alphabetic() || c == '_' {
                let w: String = s[i..].iter().take_while(|d| d.is_ascii_alphanumeric() || **d == '_').collect();
                i += w.len();
                let lw = w.to_lowercase();
                match lw.as_str() {
                    "iif" => t.push(Tok::Iif),
                    "and" => t.push(Tok::Op("&&")),
                    "or" => t.push(Tok::Op("||")),
                    "not" => t.push(Tok::Op("!")),
                    _ => match names.get(&lw) {
                        Some(n) => {
                            if !vars.contains(n) {
                                vars.push(n.clone());
                            }
                            t.push(Tok::Var(n.clone()));
                        }
                        None => return Err(format!("nama tidak dikenal: {w}")),
                    },
                }
                continue;
            }
            let two: String = s[i..s.len().min(i + 2)].iter().collect();
            let op: Option<(&'static str, usize)> = match two.as_str() {
                ">=" => Some((">=", 2)),
                "<=" => Some(("<=", 2)),
                "<>" | "!=" => Some(("!=", 2)),
                "==" => Some(("==", 2)),
                _ => match c {
                    '<' => Some(("<", 1)),
                    '>' => Some((">", 1)),
                    '+' => Some(("+", 1)),
                    '-' => Some(("-", 1)),
                    '*' => Some(("*", 1)),
                    '/' => Some(("/", 1)),
                    '(' => Some(("(", 1)),
                    ')' => Some((")", 1)),
                    ',' => Some((",", 1)),
                    '=' => Some(("==", 1)),
                    _ => None,
                },
            };
            match op {
                Some((o, n)) => {
                    t.push(Tok::Op(o));
                    i += n;
                }
                None => return Err(format!("karakter tidak dikenal: {c}")),
            }
        }
        let mut ps = Parser { t, i: 0 };
        let akar = ps.atau()?;
        if ps.i != ps.t.len() {
            return Err("ekspresi tidak sah".into());
        }
        Ok(Ekspresi { akar, vars })
    }

    pub fn hitung(&self, r: &dyn Fn(&str) -> Nilai) -> Nilai {
        hitung(&self.akar, r)
    }
}

fn cocok_angka(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut j = i;
    if j < b.len() && b[j] == b'.' {
        j += 1;
    }
    let k0 = j;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    if j == k0 {
        // [0-9]+ wajib sesudah titik opsional; tanpa titik: digit awal sendiri sudah cocok
        if i > 0 && k0 == i {
            j = i;
        } else if i > 0 && k0 == i + 1 {
            // "12." → regex mundur: "1" + "2" (titik tidak ikut)
            j = i;
        } else {
            return None;
        }
    }
    let mut e = j;
    if e < b.len() && (b[e] == b'e' || b[e] == b'E') {
        let mut q = e + 1;
        if q < b.len() && (b[q] == b'+' || b[q] == b'-') {
            q += 1;
        }
        let q0 = q;
        while q < b.len() && b[q].is_ascii_digit() {
            q += 1;
        }
        if q > q0 {
            e = q;
        }
    }
    Some(s[..e].to_string())
}

struct Parser {
    t: Vec<Tok>,
    i: usize,
}

impl Parser {
    fn op(&self) -> Option<&'static str> {
        match self.t.get(self.i) {
            Some(Tok::Op(o)) => Some(o),
            _ => None,
        }
    }
    fn butuh(&mut self, o: &str) -> Result<(), String> {
        if self.op() == Some(o) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("ekspresi: '{o}' diharapkan"))
        }
    }
    fn biner(&mut self, ops: &[&'static str], sub: fn(&mut Parser) -> Result<Eks, String>) -> Result<Eks, String> {
        let mut a = sub(self)?;
        while let Some(o) = self.op().filter(|o| ops.contains(o)) {
            self.i += 1;
            let b = sub(self)?;
            a = Eks::Bin(o, Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    fn atau(&mut self) -> Result<Eks, String> {
        self.biner(&["||"], Parser::dan)
    }
    fn dan(&mut self) -> Result<Eks, String> {
        self.biner(&["&&"], Parser::sama)
    }
    fn sama(&mut self) -> Result<Eks, String> {
        self.biner(&["==", "!="], Parser::banding)
    }
    fn banding(&mut self) -> Result<Eks, String> {
        self.biner(&["<", ">", "<=", ">="], Parser::tambah)
    }
    fn tambah(&mut self) -> Result<Eks, String> {
        self.biner(&["+", "-"], Parser::kali)
    }
    fn kali(&mut self) -> Result<Eks, String> {
        self.biner(&["*", "/"], Parser::unary)
    }
    fn unary(&mut self) -> Result<Eks, String> {
        match self.op() {
            Some(o @ ("!" | "-" | "+")) => {
                self.i += 1;
                Ok(Eks::Un(o, Box::new(self.unary()?)))
            }
            _ => self.primer(),
        }
    }
    fn primer(&mut self) -> Result<Eks, String> {
        let t = self.t.get(self.i).cloned().ok_or("ekspresi terpotong")?;
        self.i += 1;
        match t {
            Tok::Angka(v) => Ok(Eks::Lit(Nilai::Angka(v))),
            Tok::Teks(s) => Ok(Eks::Lit(Nilai::Teks(s))),
            Tok::Var(n) => Ok(Eks::Var(n)),
            Tok::Iif => {
                self.butuh("(")?;
                let c = self.atau()?;
                self.butuh(",")?;
                let a = self.atau()?;
                self.butuh(",")?;
                let b = self.atau()?;
                self.butuh(")")?;
                Ok(Eks::Iif(Box::new(c), Box::new(a), Box::new(b)))
            }
            Tok::Op("(") => {
                let e = self.atau()?;
                self.butuh(")")?;
                Ok(e)
            }
            _ => Err("ekspresi tidak sah".into()),
        }
    }
}

fn sama_longgar(a: &Nilai, b: &Nilai) -> bool {
    use Nilai::*;
    match (a, b) {
        (Kosong | Null, Kosong | Null) => true,
        (Kosong | Null, _) | (_, Kosong | Null) => false,
        (Teks(x), Teks(y)) => x == y,
        _ => a.angka() == b.angka(),
    }
}

fn hitung(e: &Eks, r: &dyn Fn(&str) -> Nilai) -> Nilai {
    use Nilai::*;
    match e {
        Eks::Lit(v) => v.clone(),
        Eks::Var(n) => r(n),
        Eks::Iif(c, a, b) => {
            // IIF dievaluasi sebagai fungsi JS: ketiga argumen dihitung dulu
            let (cv, av, bv) = (hitung(c, r), hitung(a, r), hitung(b, r));
            if cv.benar() { av } else { bv }
        }
        Eks::Un(o, a) => {
            let v = hitung(a, r);
            match *o {
                "!" => Bool(!v.benar()),
                "-" => Angka(-v.angka()),
                _ => Angka(v.angka()),
            }
        }
        Eks::Bin(o, a, b) => {
            let x = hitung(a, r);
            match *o {
                "&&" => {
                    if !x.benar() {
                        x
                    } else {
                        hitung(b, r)
                    }
                }
                "||" => {
                    if x.benar() {
                        x
                    } else {
                        hitung(b, r)
                    }
                }
                _ => {
                    let y = hitung(b, r);
                    match *o {
                        "==" => Bool(sama_longgar(&x, &y)),
                        "!=" => Bool(!sama_longgar(&x, &y)),
                        "<" | ">" | "<=" | ">=" => {
                            if let (Teks(p), Teks(q)) = (&x, &y) {
                                let c = p.encode_utf16().cmp(q.encode_utf16());
                                Bool(match *o {
                                    "<" => c.is_lt(),
                                    ">" => c.is_gt(),
                                    "<=" => c.is_le(),
                                    _ => c.is_ge(),
                                })
                            } else {
                                let (p, q) = (x.angka(), y.angka());
                                Bool(match *o {
                                    "<" => p < q,
                                    ">" => p > q,
                                    "<=" => p <= q,
                                    _ => p >= q,
                                })
                            }
                        }
                        "+" => {
                            if matches!(x, Teks(_)) || matches!(y, Teks(_)) {
                                Teks(x.teks() + &y.teks())
                            } else {
                                Angka(x.angka() + y.angka())
                            }
                        }
                        "-" => Angka(x.angka() - y.angka()),
                        "*" => Angka(x.angka() * y.angka()),
                        _ => Angka(x.angka() / y.angka()),
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- isi
impl KepalaMdl {
    /// ukuran sisi blok per level: x, y, z
    pub fn sisi(&self) -> [[f64; 32]; 3] {
        self.root.map(|r| std::array::from_fn(|l| r * 2f64.powi(-(l as i32))))
    }
    /// `mdlTingkat`: jumlah tingkat octree L di kepala berkas (sub-blok minimum = akar / 2^L)
    pub fn tingkat(&self) -> Option<usize> {
        tingkat(&self.mentah, self.nm.1)
    }
    pub fn tersimpan(&self) -> impl Iterator<Item = &AtributMdl> {
        self.atribut.iter().filter(|a| !a.kalkulasi)
    }
    /// perkiraan jumlah blok dari ukuran berkas
    pub fn kira(&self) -> u64 {
        let r: u64 = self.tersimpan().map(|a| if a.tipe == 3 || a.tipe == 1 { 4 } else { 8 }).sum();
        (self.ukuran.saturating_sub(self.data as u64)) / (8 + r)
    }
    /// `SA.mdlDeps`: atribut pilihan ditambah atribut yang dibutuhkan ekspresinya
    fn kebutuhan(&self, pilih: &[String]) -> Vec<String> {
        let mut s: Vec<String> = pilih.to_vec();
        let mut i = 0;
        while i < s.len() {
            if let Some(a) = self.atribut.iter().find(|a| a.kalkulasi && a.nama == s[i])
                && let Ok(e) = Ekspresi::parse(&a.ekspresi, &self.atribut)
            {
                for v in e.vars {
                    if !s.contains(&v) {
                        s.push(v);
                    }
                }
            }
            i += 1;
        }
        s
    }
}

/// `mdlTingkat`: tiga int32 (1, tingkat blok pengguna, L) sesudah nama model (berkas nyata: 1/10/10 dan 1/11/12); `nm_akhir` = letak byte 0 penutup nama. Berkas tanpa nilai yang masuk akal = `None`.
pub fn tingkat(u: &[u8], nm_akhir: usize) -> Option<usize> {
    let p = nm_akhir + 2;
    if nm_akhir == 0 || p + 12 > u.len() {
        return None;
    }
    let b = Buf(u);
    let (a, c) = (b.i32(p + 4), b.i32(p + 8));
    (a >= 1 && a <= c && c <= 30).then_some(c as usize)
}
/// Nasib blok terhadap grid desain pit dan topografi.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sentuh {
    Ikut,
    /// ikut, tetapi di luar cakupan topografi
    LuarTopo,
    LuarPit,
    AtasTopo,
}
/// `mdlSentuh`: blok ikut bila salah satu kolom sub-bloknya (ukuran `d`; `None` = selebar sel grid) lolos. `z` = dasar dan atap blok.
pub fn sentuh(pit: Option<&Grid>, topo: Option<&Grid>, c: [f64; 2], s: [f64; 2], z: [f64; 2], d: Option<[f64; 2]>) -> Sentuh {
    let Some(sel) = pit.or(topo).map(|g| g.c) else { return Sentuh::Ikut };
    let n: [usize; 2] = std::array::from_fn(|k| d.map_or((s[k] / sel).ceil(), |d| (s[k] / d[k] + 0.5).floor()).max(1.0) as usize);
    let di = |k: usize, j: usize| if n[k] > 1 { c[k] - s[k] / 2.0 + (j as f64 + 0.5) * s[k] / n[k] as f64 } else { c[k] };
    let mut r = if pit.is_some() { Sentuh::LuarPit } else { Sentuh::AtasTopo };
    for a in 0..n[0] {
        for b in 0..n[1] {
            let (x, y) = (di(0, a), di(1, b));
            if pit.is_some_and(|g| !(g.z(x, y) < z[1])) {
                continue;
            }
            let Some(t) = topo else { return Sentuh::Ikut };
            r = Sentuh::AtasTopo;
            let t = t.z(x, y);
            if t.is_nan() {
                return Sentuh::LuarTopo;
            }
            if z[0] < t {
                return Sentuh::Ikut;
            }
        }
    }
    r
}

const POTONG: usize = 32 << 20;
/// Memori untuk blok yang disimpan: sepertiga RAM yang bebas (larik yang bertambah memakai sampai dua kali isinya), paling banyak 4 GB.
fn batas_memori() -> usize {
    ram_bebas().map_or(4 << 30, |b| (b / 3).clamp(256 << 20, 4 << 30)) as usize
}
#[cfg(windows)]
fn ram_bebas() -> Option<u64> {
    // MEMORYSTATUSEX: panjang, beban, lalu tujuh angka 64 bit; yang kedua = RAM bebas
    #[repr(C)]
    struct Status {
        panjang: u32,
        beban: u32,
        n: [u64; 7],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(s: *mut Status) -> i32;
    }
    let mut s = Status { panjang: std::mem::size_of::<Status>() as u32, beban: 0, n: [0; 7] };
    // SAFETY: `s` sah dan `panjang` terisi, sesuai syarat fungsi Windows ini
    (unsafe { GlobalMemoryStatusEx(&mut s) } != 0).then_some(s.n[1])
}
#[cfg(not(windows))]
fn ram_bebas() -> Option<u64> {
    let t = std::fs::read_to_string("/proc/meminfo").ok()?;
    let l = t.lines().find_map(|l| l.strip_prefix("MemAvailable:"))?;
    l.trim().trim_end_matches(" kB").parse::<u64>().ok().map(|k| k * 1024)
}

pub const BATAL: &str = "Pembacaan dibatalkan.";

/// Baca seluruh rekaman blok satu per satu tanpa menyimpannya: `blok(level, titik pusat, nilai per atribut tersimpan)`. Nilai teks
/// berupa nomor kamus. `maju(persen, blok dibaca)`; `false` = batalkan. Hasil: jumlah blok.
pub fn pindai(f: &mut (impl Read + std::io::Seek), k: &KepalaMdl, kamus: &mut std::collections::HashMap<i32, String>, maju: &mut dyn FnMut(u32, usize) -> bool, blok: &mut dyn FnMut(usize, [f64; 3], &[(f32, i32)])) -> Result<usize, String> {
    let io = |e: std::io::Error| e.to_string();
    let n_berkas = f.seek(std::io::SeekFrom::End(0)).map_err(io)?;
    let st: Vec<&AtributMdl> = k.tersimpan().collect();
    let o = k.origin;
    let [lx, ly, lz] = k.sisi();
    let (mut n_baca, mut selesai) = (0usize, false);
    let (mut off, mut ch) = (k.data as u64, POTONG as u64);
    let mut nilai: Vec<(f32, i32)> = Vec::with_capacity(st.len());
    let mut buf = Vec::new();
    while off < n_berkas && !selesai {
        if !maju((off as f64 / n_berkas as f64 * 100.0).round() as u32, n_baca) {
            return Err(BATAL.into());
        }
        let end = n_berkas.min(off + ch);
        f.seek(std::io::SeekFrom::Start(off)).map_err(io)?;
        buf.resize((end - off) as usize, 0);
        f.read_exact(&mut buf).map_err(io)?;
        let u = &buf[..];
        let b = Buf(u);
        let l = u.len();
        let mut p = 0usize;
        'rec: while p + 8 <= l {
            let (hi, lo) = (b.u32(p), b.u32(p + 4));
            if u[p + 4] == 255 && u[p + 5] == 255 && hi >= 0xffff_ff00 {
                selesai = true;
                break;
            }
            let mut q = p + 8;
            let fl = hi & 0x3fff;
            let lvl = (fl & 31) as usize;
            let (dg, ix) = (fl >> 5, hi >> 14);
            let (mut xx, mut yy, mut zz) = (0.0, 0.0, 0.0);
            for l2 in 1..=lvl {
                let dd = if l2 <= 3 {
                    (dg >> (3 * (l2 - 1))) & 7
                } else if l2 <= 9 {
                    (ix >> (3 * (l2 - 4))) & 7
                } else {
                    (lo >> ((3 * (l2 - 10)) & 31)) & 7
                };
                if dd & 4 != 0 {
                    xx += lx[l2];
                }
                if dd & 2 != 0 {
                    yy += ly[l2];
                }
                if dd & 1 != 0 {
                    zz += lz[l2];
                }
            }
            let hz = lz[lvl] / 2.0;
            let (cx, cy, cz) = (o[0] + xx + lx[lvl] / 2.0, o[1] + yy + ly[lvl] / 2.0, o[2] + zz + hz);
            nilai.clear();
            for a in &st {
                let perlu = if a.tipe == 3 || a.tipe == 1 { 4 } else { 8 };
                if q + perlu > l {
                    break 'rec;
                }
                if a.tipe == 3 {
                    let mut c = b.i32(q);
                    q += 4;
                    if c < 0 {
                        let Some(e) = u[q..].iter().position(|&v| v == 0) else { break 'rec };
                        kamus.insert(c.wrapping_neg(), b.latin1(q, q + e));
                        q += e + 1;
                        c = c.wrapping_neg();
                    }
                    nilai.push((0.0, c));
                } else if a.tipe == 1 {
                    nilai.push((b.i32(q) as f32, 0));
                    q += 4;
                } else {
                    nilai.push((b.f64(q) as f32, 0));
                    q += 8;
                }
            }
            p = q;
            n_baca += 1;
            blok(lvl, [cx, cy, cz], &nilai);
        }
        if !selesai && end >= n_berkas {
            if l - p >= 8 {
                return Err("File .mdl terpotong atau rusak di akhir file.".into());
            }
            break;
        }
        if p == 0 && !selesai {
            ch *= 2;
            continue;
        }
        off += p as u64;
    }
    Ok(n_baca)
}

/// Baca block model. `maju(persen, blok disimpan, blok dibaca)`; `false` = batalkan.
pub fn baca_mdl(f: &mut (impl Read + std::io::Seek), k: &KepalaMdl, opsi: &OpsiMdl, maju: &mut dyn FnMut(u32, usize, usize) -> bool) -> Result<Model, String> {
    let t0 = waktu::sekarang();
    let io = |e: std::io::Error| e.to_string();
    let n_berkas = f.seek(std::io::SeekFrom::End(0)).map_err(io)?;
    let st: Vec<&AtributMdl> = k.tersimpan().collect();
    let mau = opsi.atribut.as_ref().map(|a| k.kebutuhan(a));
    let pakai = |n: &str| mau.as_ref().is_none_or(|m| m.iter().any(|x| x == n));
    let isi: Vec<bool> = st.iter().map(|a| pakai(&a.nama)).collect();
    let (o, rt) = (k.origin, k.root);
    let [lx, ly, lz] = k.sisi();
    let (z_lo, z_hi) = (opsi.z_min.unwrap_or(f64::NEG_INFINITY), opsi.z_maks.unwrap_or(f64::INFINITY));
    let (mut x, mut y, mut z, mut lv) = (Vec::new(), Vec::new(), Vec::new(), Vec::<u8>::new());
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); st.len()];
    let mut kode: Vec<Vec<i32>> = vec![Vec::new(); st.len()];
    let mut kamus: std::collections::HashMap<i32, String> = Default::default();
    let (mut n_z, mut n_pit, mut n_topo, mut luar_topo) = (0usize, 0usize, 0usize, 0usize);
    // batas memori: di atasnya tidak ada yang disimpan, hanya dihitung per 0,25 m supaya pengguna diberi rentang RL yang muat
    let muat = opsi.maks_blok.unwrap_or(batas_memori() / (37 + 4 * isi.iter().filter(|i| **i).count()));
    let mut hist: Vec<usize> = vec![];
    let mut n_lolos = 0usize;
    let disimpan = std::cell::Cell::new(0);
    let terkecil = k.tingkat().map(|l| [lx[l], ly[l]]);
    let mut terdalam = 0; // tingkat terdalam SELURUH berkas, sebelum disaring
    let mut simpan = |lvl: usize, [cx, cy, cz]: [f64; 3], nilai: &[(f32, i32)]| {
        terdalam = terdalam.max(lvl);
        let hz = lz[lvl] / 2.0;
        if cz + hz <= z_lo || cz - hz >= z_hi {
            n_z += 1;
            return;
        }
        // P08 butir 4c: blok induk ikut bila sebagian sub-bloknya lolos (dulu hanya pusat induk)
        match sentuh(opsi.pit, opsi.topo, [cx, cy], [lx[lvl], ly[lvl]], [cz - hz, cz + hz], terkecil) {
            Sentuh::Ikut => {}
            Sentuh::LuarTopo => luar_topo += 1,
            Sentuh::LuarPit => {
                n_pit += 1;
                return;
            }
            Sentuh::AtasTopo => {
                n_topo += 1;
                return;
            }
        }
        n_lolos += 1;
        // blok ikut bila sisi atasnya di atas RL bawah, jadi dihitung menurut sisi atas
        let h = (((cz + hz - o[2]) / 0.25).ceil() - 1.0).max(0.0) as usize;
        if h < 1 << 20 {
            if hist.len() <= h {
                hist.resize(h + 1, 0);
            }
            hist[h] += 1;
        }
        if n_lolos > muat {
            disimpan.set(0);
            (x, y, z, lv) = Default::default();
            val.iter_mut().for_each(|v| *v = vec![]);
            kode.iter_mut().for_each(|v| *v = vec![]);
            return;
        }
        x.push(cx);
        y.push(cy);
        z.push(cz);
        lv.push(lvl as u8);
        disimpan.set(lv.len());
        for (kk, &(v, c)) in nilai.iter().enumerate() {
            if isi[kk] {
                if st[kk].tipe == 3 { kode[kk].push(c) } else { val[kk].push(v) }
            }
        }
    };
    let n_baca = pindai(f, k, &mut kamus, &mut |p, n| maju(p, disimpan.get(), n), &mut simpan)?;
    maju(100, n_lolos, n_baca);
    if n_lolos > muat {
        let (mut ada, mut b) = (0, hist.len());
        while b > 0 && ada + hist[b - 1] <= muat {
            b -= 1;
            ada += hist[b];
        }
        return Err(format!(
            "Model terlalu besar untuk dimuat sekaligus: {} blok lolos filter, batasnya {}. Bagian teratas yang muat: isi RL bawah {}. Bisa juga dibatasi dengan desain pit / topografi, atau kurangi atribut yang dibaca.",
            js::ribuan(n_lolos), js::ribuan(muat), js::angka(o[2] + b as f64 * 0.25)
        ));
    }
    let n = x.len();
    let batas = |v: Option<f64>, d: &str| v.map_or(d.to_string(), js::angka);
    let mut saring = vec![];
    if opsi.z_min.is_some() || opsi.z_maks.is_some() {
        saring.push(format!("RL {}–{}", batas(opsi.z_min, "min"), batas(opsi.z_maks, "max")));
    }
    if opsi.pit.is_some() {
        saring.push("di dalam desain pit".into());
    }
    if opsi.topo.is_some() {
        saring.push("di bawah topografi".into());
    }
    if n == 0 {
        let s = if saring.is_empty() { "tanpa filter".into() } else { saring.join(", ") };
        return Err(format!("Tidak ada blok yang lolos filter ({s}). Dari {} blok: {} di luar RL, {} di luar pit, {} di atas topografi.", js::ribuan(n_baca), js::ribuan(n_z), js::ribuan(n_pit), js::ribuan(n_topo)));
    }
    let mut m = Model { nama: k.nama.clone(), n, x, y, z, ..Default::default() };
    m.sx = lv.iter().map(|&v| lx[v as usize] as f32).collect();
    m.sy = lv.iter().map(|&v| ly[v as usize] as f32).collect();
    m.sz = lv.iter().map(|&v| lz[v as usize] as f32).collect();
    for (kk, a) in st.iter().enumerate() {
        if isi[kk] && a.tipe != 3 {
            m.num.insert(a.nama.clone(), std::mem::take(&mut val[kk]));
        }
    }
    for (kk, a) in st.iter().enumerate() {
        if isi[kk] && a.tipe == 3 {
            // satu nomor per teks, supaya jutaan blok tidak menyalin teksnya
            let c = std::mem::take(&mut kode[kk]);
            m.kat.insert(a.nama.clone(), buat_kategori(n, |j| kamus.get(&c[j]).map(|s| s.as_str().into())));
        }
    }
    let mut catatan: Vec<String> = vec![];
    for a in k.atribut.iter().filter(|a| a.kalkulasi && pakai(&a.nama)) {
        match Ekspresi::parse(&a.ekspresi, &k.atribut) {
            Err(e) => catatan.push(format!("{}: {e}", a.nama)),
            Ok(ex) => {
                let vals: Vec<Nilai> = (0..n)
                    .map(|j| {
                        ex.hitung(&|v: &str| {
                            if let Some(c) = m.num.get(v) {
                                Nilai::Angka(c[j] as f64)
                            } else if let Some(kt) = m.kat.get(v) {
                                kt.teks(j).map_or(Nilai::Kosong, |t| Nilai::Teks(t.into()))
                            } else {
                                Nilai::Null
                            }
                        })
                    })
                    .collect();
                if vals.iter().all(|v| matches!(v, Nilai::Angka(_))) {
                    m.num.insert(a.nama.clone(), vals.iter().map(|v| v.angka() as f32).collect());
                } else {
                    let kat = buat_kategori(n, |j| match &vals[j] {
                        Nilai::Kosong | Nilai::Null => None,
                        v => Some(v.teks().into()),
                    });
                    m.kat.insert(a.nama.clone(), kat);
                }
            }
        }
    }
    if let Some(p) = &opsi.atribut {
        m.num.retain(|k, _| p.contains(k));
        m.kat.retain(|k, _| p.contains(k));
    }
    if luar_topo > 0 {
        catatan.push(format!("{} blok di luar cakupan topografi tetap dimuat", js::ribuan(luar_topo)));
    }
    if k.rot != 0 {
        m.awas = Some("Model .mdl ini memakai rotasi; rotasi dari file .mdl belum dibaca (posisi blok belum diputar). Sementara: ekspor model dari Surpac ke CSV lalu import CSV dengan isian Rotasi model.".into());
    }
    m.hitung_batas();
    let mut per = [0usize; 32];
    lv.iter().for_each(|&v| per[v as usize] += 1);
    let mut lvl: Vec<usize> = (0..32).filter(|&v| per[v] > 0).collect();
    let maks_l = *lvl.last().unwrap();
    lvl.sort_by_key(|&v| std::cmp::Reverse(per[v]));
    m.ukuran = format!("{} m (sub-blok, {} ukuran)", lvl.iter().take(3).map(|&v| ukuran_teks(lx[v], ly[v], lz[v])).collect::<Vec<_>>().join(", "), lvl.len());
    let ekspresi: serde_json::Map<String, Value> = k.atribut.iter().filter(|a| a.kalkulasi && !a.ekspresi.is_empty()).map(|a| (a.nama.clone(), json!(a.ekspresi))).collect();
    let bawaan = |a: &AtributMdl| match &a.bawaan {
        NilaiBawaan::Angka(v) => js::nilai(*v),
        NilaiBawaan::Teks(s) => json!(s),
    };
    m.mdl = json!({
        "expr": ekspresi, "origin": js::larik(&o), "root": js::larik(&rt), "extent": js::larik(&k.extent), "levels": maks_l, "fL": terdalam, "rot": k.rot,
        "attrs": k.atribut.iter().map(|a| format!("{}{}", a.nama, if a.kalkulasi { " (kalkulasi)" } else { "" })).collect::<Vec<_>>(),
        "notes": catatan, "ms": waktu::sekarang() - t0, "nRead": n_baca, "flt": saring.join(" · "),
        "hraw": crate::model::ta("Uint8Array", &k.mentah), "nmA": k.nm.0, "nmB": k.nm.1,
        "st": st.iter().map(|a| json!({"name": a.nama, "type": a.tipe, "def": bawaan(a)})).collect::<Vec<_>>(),
        "maxL": maks_l, "drop": {"rl": n_z, "pit": n_pit, "topo": n_topo}, "topoOut": luar_topo, "file": k.berkas, "size": n_berkas, "over": 0, "hist": null
    });
    Ok(m)
}
