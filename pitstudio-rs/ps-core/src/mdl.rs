//! Pembaca block model Surpac `.mdl` Version 4.0 — port pembaca GC-Ex yang dipakai Pit Studio HTML 0.1.39
//! (`SA.mdlParseHead`, `mdlAttrs` di web-src/mdlattr.js, `SA.readMDL`, `SA.mdlExpr` di web-src/gcex_base.html).
//!
//! * Blok octree: level 0 = blok akar (`root`), level l = akar × 2^-l. Blok INDUK (level kecil, mis. 48 × 48 × 24 m) disimpan
//!   apa adanya; pemecahan ke sub-blok minimum dilakukan saat menghitung laporan / cadangan (tahap 5), bukan saat membaca.
//! * Nilai atribut angka disimpan `f32` seperti `Float32Array` di HTML (agar tonase identik), kategori sebagai kode + kamus
//!   terurut, atribut kalkulasi `IIF(...)` dievaluasi dengan aturan JavaScript.
//! * Saringan opsional: rentang RL dan kotak XY, keduanya menurut LUAS blok (blok induk yang hanya sebagian di dalam kotak
//!   tetap dibaca — HTML menyaring kotak menurut pusat blok, lihat umpan balik Mine Design Accuracy).

use indexmap::IndexMap;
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
    /// level sub-blok minimum yang ditetapkan di header (0 = tidak diketahui)
    pub level_sub: u8,
}

#[derive(Debug, Clone)]
pub struct Kategori {
    /// kode per blok (65535 = kosong), menunjuk ke `kamus` yang terurut
    pub kode: Vec<u16>,
    pub kamus: Vec<String>,
    pub jumlah: Vec<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct OpsiMdl {
    pub z_min: Option<f64>,
    pub z_maks: Option<f64>,
    /// [x0, x1, y0, y1]
    pub kotak: Option<[f64; 4]>,
}

#[derive(Debug, Clone)]
pub struct ModelBlok {
    pub kepala: KepalaMdl,
    pub n: usize,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub lv: Vec<u8>,
    pub sx: Vec<f32>,
    pub sy: Vec<f32>,
    pub sz: Vec<f32>,
    pub num: IndexMap<String, Vec<f32>>,
    pub kat: IndexMap<String, Kategori>,
    pub level_maks: u8,
    /// level sub-blok minimum model: header, atau blok terkecil di SELURUH berkas (juga yang tidak lolos saringan); 0 = tanpa kepala berkas
    pub level_sub: u8,
    pub n_baca: usize,
    pub catatan: Vec<String>,
    pub peringatan: Option<String>,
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
        self.0[a..b].iter().map(|&c| crate::berkas::cp1252(c)).collect()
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
    let (nm, np) = b.str0(p)?;
    p = np + 1;
    if p + 12 + 72 + 8 > l {
        return Err(Gagal::Kurang);
    }
    // tiga bilangan bulat: 1, level blok pengguna, level sub-blok minimum (terbaca di model nyata: 1, 11, 12)
    let (l1, l2) = (b.i32(p + 4), b.i32(p + 8));
    let level_sub = if (1..=l2).contains(&l1) && l2 <= 24 { l2 as u8 } else { 0 };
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
    Ok(KepalaMdl { nama, origin: [d[0], d[1], d[2]], root: [d[3], d[4], d[5]], extent: [d[6], d[7], d[8]], rot, atribut, data: p, level_sub })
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
            Ok(k) => return Ok(k),
            Err(Gagal::Galat(e)) => return Err(e),
            Err(Gagal::Kurang) if len < n => len = n.min(len * 8),
            Err(Gagal::Kurang) => return Err(format!("{nama_berkas}: header .mdl terpotong.")),
        }
    }
}

/// Perkiraan dari header + ukuran berkas: (jumlah blok paling banyak, byte memori hasil baca tanpa saringan).
pub fn perkiraan(k: &KepalaMdl, ukuran: u64) -> (usize, u64) {
    let rekam = panjang_rekam(k);
    let n = (ukuran as usize).saturating_sub(k.data) / rekam;
    // x,y,z f64 + lv + sx,sy,sz f32, lalu per atribut: angka 4 byte, kategori 4 (kode baca) + 2, kalkulasi 4
    let per: usize = 37 + k.atribut.iter().map(|a| if !a.kalkulasi && a.tipe == 3 { 6 } else { 4 }).sum::<usize>();
    (n, n as u64 * per as u64)
}

/// panjang record blok terpendek (teks kategori pertama kali muncul menambah sedikit)
fn panjang_rekam(k: &KepalaMdl) -> usize {
    8 + k.atribut.iter().filter(|a| !a.kalkulasi).map(|a| if a.tipe == 3 || a.tipe == 1 { 4 } else { 8 }).sum::<usize>()
}

fn cukup<T>(v: &mut Vec<T>, tambah: usize) -> Result<(), String> {
    v.try_reserve(tambah).map_err(|_| "Memori komputer tidak cukup untuk block model ini. Muat per jendela (batasi area XY / rentang RL).".to_string())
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
            Nilai::Teks(s) => crate::berkas::js_number(s),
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
            Nilai::Angka(v) => js_angka_teks(*v),
            Nilai::Teks(s) => s.clone(),
            Nilai::Bool(b) => b.to_string(),
            Nilai::Kosong => "undefined".into(),
            Nilai::Null => "null".into(),
        }
    }
}

fn js_angka_teks(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    if (1e-6..1e21).contains(&a) {
        format!("{v}")
    } else {
        let s = format!("{v:e}");
        let (m, e) = s.split_once('e').unwrap();
        let e: i32 = e.parse().unwrap();
        format!("{m}e{}{}", if e >= 0 { "+" } else { "-" }, e.abs())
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
const AKHIR_PIAS: usize = 32 << 20;

/// Baca seluruh block model (dengan saringan opsional). `prog(persen, blok_disimpan, blok_dibaca)`.
pub fn baca_mdl(f: &mut (impl Read + std::io::Seek), nama_berkas: &str, opsi: &OpsiMdl, prog: &mut dyn FnMut(u32, usize, usize)) -> Result<ModelBlok, String> {
    let k = baca_kepala(f, nama_berkas)?;
    let n_berkas = f.seek(std::io::SeekFrom::End(0)).map_err(|e| e.to_string())? as usize;
    f.seek(std::io::SeekFrom::Start(k.data as u64)).map_err(|e| e.to_string())?;
    let st: Vec<&AtributMdl> = k.atribut.iter().filter(|a| !a.kalkulasi).collect();
    let (o, rt) = (k.origin, k.root);
    let (mut lx, mut ly, mut lz) = ([0f64; 32], [0f64; 32], [0f64; 32]);
    for l in 0..32 {
        let sc = 2f64.powi(-(l as i32));
        lx[l] = rt[0] * sc;
        ly[l] = rt[1] * sc;
        lz[l] = rt[2] * sc;
    }
    let (z_lo, z_hi) = (opsi.z_min.unwrap_or(f64::NEG_INFINITY), opsi.z_maks.unwrap_or(f64::INFINITY));
    let (mut x, mut y, mut z, mut lv) = (Vec::new(), Vec::new(), Vec::new(), Vec::<u8>::new());
    let mut val: Vec<Vec<f32>> = vec![Vec::new(); st.len()];
    let mut kode: Vec<Vec<i32>> = vec![Vec::new(); st.len()];
    let mut kamus: std::collections::HashMap<i32, String> = Default::default();
    let (mut n_baca, mut level_maks, mut level_sub, mut selesai) = (0usize, 0u8, k.level_sub, false);
    let (mut off, mut ch) = (k.data, AKHIR_PIAS);
    let rekam = panjang_rekam(&k);
    let penuh = opsi.kotak.is_none() && opsi.z_min.is_none() && opsi.z_maks.is_none();
    while off < n_berkas && !selesai {
        let end = n_berkas.min(off + ch);
        f.seek(std::io::SeekFrom::Start(off as u64)).map_err(|e| e.to_string())?;
        // tanpa saringan: sekali pesan untuk seluruh berkas (tanpa gandakan-salin); tersaring: per pias
        let tambah = if penuh { (n_berkas - off) / rekam } else { (end - off) / rekam };
        cukup(&mut x, tambah)?;
        cukup(&mut y, tambah)?;
        cukup(&mut z, tambah)?;
        cukup(&mut lv, tambah)?;
        for (kk, a) in st.iter().enumerate() {
            if a.tipe == 3 {
                cukup(&mut kode[kk], tambah)?;
            } else {
                cukup(&mut val[kk], tambah)?;
            }
        }
        let mut buf = vec![0u8; end - off];
        f.read_exact(&mut buf).map_err(|e| e.to_string())?;
        let u = &buf[..];
        let b = Buf(u);
        let l = u.len();
        let mut p = 0usize;
        'rec: while p + 8 <= l {
            let s0 = p;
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
                    (ix >> ((3 * (l2 - 4)) & 31)) & 7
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
            let (hx, hy, hz) = (lx[lvl] / 2.0, ly[lvl] / 2.0, lz[lvl] / 2.0);
            let (cx, cy, cz) = (o[0] + xx + hx, o[1] + yy + hy, o[2] + zz + hz);
            let mut simpan = !(cz + hz <= z_lo || cz - hz >= z_hi);
            if let (true, Some(kt)) = (simpan, opsi.kotak) {
                simpan = !(cx + hx < kt[0] || cx - hx > kt[1] || cy + hy < kt[2] || cy - hy > kt[3]);
            }
            let mut nilai: Vec<(f32, i32)> = Vec::with_capacity(st.len());
            for a in &st {
                if a.tipe == 3 {
                    if q + 4 > l {
                        p = s0;
                        break 'rec;
                    }
                    let mut c = b.i32(q);
                    q += 4;
                    if c < 0 {
                        let mut e = q;
                        while e < l && u[e] != 0 {
                            e += 1;
                        }
                        if e >= l {
                            p = s0;
                            break 'rec;
                        }
                        kamus.insert(-c, b.latin1(q, e));
                        q = e + 1;
                        c = -c;
                    }
                    nilai.push((0.0, c));
                } else if a.tipe == 1 {
                    if q + 4 > l {
                        p = s0;
                        break 'rec;
                    }
                    nilai.push((b.i32(q) as f32, 0));
                    q += 4;
                } else {
                    if q + 8 > l {
                        p = s0;
                        break 'rec;
                    }
                    nilai.push((b.f64(q) as f32, 0));
                    q += 8;
                }
            }
            p = q;
            n_baca += 1;
            level_sub = level_sub.max(lvl as u8);
            if simpan {
                x.push(cx);
                y.push(cy);
                z.push(cz);
                lv.push(lvl as u8);
                level_maks = level_maks.max(lvl as u8);
                for (kk, (v, c)) in nilai.into_iter().enumerate() {
                    if st[kk].tipe == 3 {
                        kode[kk].push(c);
                    } else {
                        val[kk].push(v);
                    }
                }
            }
        }
        if end >= n_berkas && p < l && !selesai {
            if l - p >= 8 {
                return Err("File .mdl terpotong atau rusak di akhir file.".into());
            }
            break;
        }
        if p == 0 && !selesai {
            ch *= 2;
            continue;
        }
        off += p;
        prog(((off as f64 / n_berkas.max(1) as f64) * 100.0).round() as u32, x.len(), n_baca);
    }
    prog(100, x.len(), n_baca);
    let n = x.len();
    let mut m = ModelBlok {
        sx: lv.iter().map(|&v| lx[v as usize] as f32).collect(),
        sy: lv.iter().map(|&v| ly[v as usize] as f32).collect(),
        sz: lv.iter().map(|&v| lz[v as usize] as f32).collect(),
        kepala: k.clone(),
        n,
        x,
        y,
        z,
        lv,
        num: IndexMap::new(),
        kat: IndexMap::new(),
        level_maks,
        level_sub,
        n_baca,
        catatan: Vec::new(),
        peringatan: None,
    };
    for (kk, a) in st.iter().enumerate() {
        if a.tipe != 3 {
            m.num.insert(a.nama.clone(), std::mem::take(&mut val[kk]));
        }
    }
    for (kk, a) in st.iter().enumerate() {
        if a.tipe == 3 {
            let c = &kode[kk];
            let kat = buat_kategori(n, |j| kamus.get(&c[j]).cloned());
            m.kat.insert(a.nama.clone(), kat);
        }
    }
    // atribut kalkulasi
    for a in k.atribut.iter().filter(|a| a.kalkulasi) {
        match Ekspresi::parse(&a.ekspresi, &k.atribut) {
            Err(e) => m.catatan.push(format!("{}: {e}", a.nama)),
            Ok(ex) => {
                // dihitung per blok langsung ke larik hasil (tanpa larik `Nilai` antara: ±32 byte per blok)
                let hitung = |j: usize| {
                    ex.hitung(&|v: &str| {
                        if let Some(c) = m.num.get(v) {
                            Nilai::Angka(c[j] as f64)
                        } else if let Some(kt) = m.kat.get(v) {
                            let c = kt.kode[j];
                            if c == 65535 { Nilai::Kosong } else { Nilai::Teks(kt.kamus[c as usize].clone()) }
                        } else {
                            // JS: r[vn] = null
                            Nilai::Null
                        }
                    })
                };
                if (0..n).all(|j| matches!(hitung(j), Nilai::Angka(_))) {
                    let v: Vec<f32> = (0..n).map(|j| hitung(j).angka() as f32).collect();
                    m.num.insert(a.nama.clone(), v);
                } else {
                    let kat = buat_kategori(n, |j| match hitung(j) {
                        Nilai::Kosong | Nilai::Null => None,
                        v => Some(v.teks()),
                    });
                    m.kat.insert(a.nama.clone(), kat);
                }
            }
        }
    }
    if k.rot != 0 {
        m.peringatan = Some("Model .mdl ini memakai rotasi; rotasi dari file .mdl belum dibaca (posisi blok belum diputar).".into());
    }
    if n == 0 {
        return Err(format!("Tidak ada blok yang lolos filter. Dari {n_baca} blok yang dibaca."));
    }
    Ok(m)
}

/// `mkCat`: kode per blok + kamus terurut (urutan UTF-16 seperti `<` JavaScript); kosong / '' = 65535.
fn buat_kategori(n: usize, get: impl Fn(usize) -> Option<String>) -> Kategori {
    let (mut d, mut dl, mut cn): (std::collections::HashMap<String, u16>, Vec<String>, Vec<usize>) = Default::default();
    let mut c = vec![0u16; n];
    for (j, cj) in c.iter_mut().enumerate() {
        match get(j) {
            None => *cj = 65535,
            Some(s) if s.is_empty() => *cj = 65535,
            Some(s) => {
                let k = *d.entry(s.clone()).or_insert_with(|| {
                    dl.push(s);
                    cn.push(0);
                    (dl.len() - 1) as u16
                });
                *cj = k;
                cn[k as usize] += 1;
            }
        }
    }
    let mut ord: Vec<usize> = (0..dl.len()).collect();
    ord.sort_by(|&a, &b| dl[a].encode_utf16().cmp(dl[b].encode_utf16()));
    let mut re = vec![0u16; dl.len()];
    for (q, &o) in ord.iter().enumerate() {
        re[o] = q as u16;
    }
    for v in c.iter_mut() {
        if *v != 65535 {
            *v = re[*v as usize];
        }
    }
    Kategori { kode: c, kamus: ord.iter().map(|&o| dl[o].clone()).collect(), jumlah: ord.iter().map(|&o| cn[o]).collect() }
}

impl ModelBlok {
    /// Model dari larik (mis. jendela block model yang diekspor dari HTML untuk uji paritas); tanpa kepala berkas.
    pub fn dari_larik(x: Vec<f64>, y: Vec<f64>, z: Vec<f64>, sx: Vec<f32>, sy: Vec<f32>, sz: Vec<f32>, num: IndexMap<String, Vec<f32>>) -> ModelBlok {
        let n = x.len();
        ModelBlok {
            kepala: KepalaMdl { nama: String::new(), origin: [0.0; 3], root: [0.0; 3], extent: [0.0; 3], rot: 0, atribut: Vec::new(), data: 0, level_sub: 0 },
            n,
            x,
            y,
            z,
            lv: vec![0; n],
            sx,
            sy,
            sz,
            num,
            kat: IndexMap::new(),
            level_maks: 0,
            level_sub: 0,
            n_baca: n,
            catatan: Vec::new(),
            peringatan: None,
        }
    }

    /// Salinan berisi blok `idx` saja (urutan dipertahankan).
    pub fn pilih(&self, idx: &[usize]) -> ModelBlok {
        let f64v = |v: &[f64]| idx.iter().map(|&i| v[i]).collect::<Vec<f64>>();
        let f32v = |v: &[f32]| idx.iter().map(|&i| v[i]).collect::<Vec<f32>>();
        ModelBlok {
            kepala: self.kepala.clone(),
            n: idx.len(),
            x: f64v(&self.x),
            y: f64v(&self.y),
            z: f64v(&self.z),
            lv: idx.iter().map(|&i| self.lv[i]).collect(),
            sx: f32v(&self.sx),
            sy: f32v(&self.sy),
            sz: f32v(&self.sz),
            num: self.num.iter().map(|(k, v)| (k.clone(), f32v(v))).collect(),
            kat: self.kat.clone(),
            level_maks: self.level_maks,
            level_sub: self.level_sub,
            n_baca: self.n_baca,
            catatan: self.catatan.clone(),
            peringatan: self.peringatan.clone(),
        }
    }

    /// `gtSubMin`: ukuran sub-blok minimum per sumbu (dasar pemecahan blok induk) — dari model, bukan dari blok yang kebetulan termuat
    pub fn sub_min(&self) -> [f64; 3] {
        if self.level_sub > 0 && self.kepala.root[0] > 0.0 {
            return self.kepala.root.map(|r| (r * 2f64.powi(-(self.level_sub as i32))) as f32 as f64);
        }
        let f = |v: &[f32]| v.iter().fold(f32::INFINITY, |a, &b| a.min(b)) as f64;
        [f(&self.sx), f(&self.sy), f(&self.sz)]
    }
}
