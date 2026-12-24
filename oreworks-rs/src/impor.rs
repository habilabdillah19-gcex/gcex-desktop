//! Impor permukaan (topografi / desain pit), port langsung dari Ore Works HTML:
//! `strRead(buf,nm) = topoBin(buf) || topoParse(teks,nm)`.
//!
//! - `topo_bin`   : Surpac `.str` biner (rekaman int32 nomor string + 3 × f64 Y,X,Z + teks diakhiri 0)
//! - `topo_parse` : DXF (LWPOLYLINE, POLYLINE/VERTEX, LINE, POINT; elevasi 38/30) atau `.str` teks
//!   (`id,Y,X,Z,...`; id 0 = akhir string; dua baris pertama = kepala).
//!
//! Keluaran: daftar string, tiap titik `[E, N, RL]` (koordinat dunia).

use anyhow::{bail, Result};
use std::path::Path;

pub type Garis = Vec<Vec<[f64; 3]>>;

/// Batas titik per berkas seperti versi HTML (jalur berkas < 20 MB).
pub const MAKS_TITIK: usize = 800_000;

/// `Number(s)` JavaScript untuk teks yang sudah di-trim: kosong = 0, tak terbaca = NaN.
fn num(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ => t.parse::<f64>().ok().filter(|_| !t.ends_with(['f', 'F', 'd', 'D']) && !t.contains("inf") && !t.contains("nan")).unwrap_or(f64::NAN),
    }
}

/// `x || d` JavaScript untuk angka: 0 dan NaN dianggap salah.
fn atau(x: f64, d: f64) -> f64 {
    if x == 0.0 || x.is_nan() { d } else { x }
}

/// Port `topoParse(txt, nm)`.
pub fn topo_parse(txt: &str, nm: &str) -> Garis {
    let mut l: Garis = Vec::new();
    let mut cur: Vec<[f64; 3]> = Vec::new();
    let dxf = nm.to_ascii_lowercase().ends_with(".dxf") || {
        // /^\s*0\s*[\r\n]+\s*SECTION/i
        let s = txt.trim_start();
        s.strip_prefix('0').map(|r| {
            let r = r.trim_start_matches([' ', '\t', '\u{0b}', '\u{0c}']);
            r.starts_with(['\r', '\n']) && r.trim_start().get(..7).is_some_and(|x| x.eq_ignore_ascii_case("SECTION"))
        }) == Some(true)
    };
    if dxf {
        let t: Vec<&str> = txt.split('\n').map(|s| s.strip_suffix('\r').unwrap_or(s).trim()).collect();
        let (mut ent, mut el, mut pt, mut in_v): (&str, f64, Option<[f64; 3]>, bool) = ("", 0.0, None, false);
        let flush = |l: &mut Garis, cur: &mut Vec<[f64; 3]>| {
            if !cur.is_empty() {
                l.push(std::mem::take(cur));
            }
        };
        let mut i = 0;
        while i + 1 < t.len() {
            let (c, v) = (t[i], t[i + 1]);
            i += 2;
            if c == "0" {
                if let Some(p) = pt.take() {
                    cur.push(p);
                }
                if matches!(v, "LWPOLYLINE" | "POLYLINE" | "LINE" | "POINT") {
                    flush(&mut l, &mut cur);
                    ent = match v {
                        "LWPOLYLINE" => "LWPOLYLINE",
                        "POLYLINE" => "POLYLINE",
                        "LINE" => "LINE",
                        _ => "POINT",
                    };
                    el = 0.0;
                    in_v = false;
                } else if v == "VERTEX" {
                    in_v = true;
                } else if (v == "SEQEND" || ent == "LWPOLYLINE" || ent == "LINE" || ent == "POINT") && (ent != "POLYLINE" || v == "SEQEND") {
                    flush(&mut l, &mut cur);
                    ent = if v == "SEQEND" { "" } else if ent == "POLYLINE" { ent } else { "" };
                }
                continue;
            }
            if ent.is_empty() {
                continue;
            }
            if c == "38" {
                el = num(v);
            }
            if ent == "POLYLINE" && !in_v {
                if c == "30" {
                    el = atau(num(v), 0.0);
                }
                continue;
            }
            if c == "10" || c == "11" {
                if let Some(p) = pt.take() {
                    cur.push(p);
                }
                pt = Some([num(v), 0.0, el]);
            }
            if c == "20" || c == "21" {
                if let Some(p) = pt.as_mut() {
                    p[1] = num(v);
                }
            }
            if c == "30" || c == "31" {
                if let Some(p) = pt.as_mut() {
                    p[2] = atau(num(v), el);
                }
            }
        }
        if let Some(p) = pt {
            cur.push(p);
        }
        flush(&mut l, &mut cur);
    } else {
        for s in txt.split('\n').map(|s| s.strip_suffix('\r').unwrap_or(s)).skip(2) {
            let f: Vec<&str> = s.split(',').collect();
            if f.len() < 4 {
                continue;
            }
            let id = num(f[0]);
            if id == 0.0 || id.is_nan() {
                if !cur.is_empty() {
                    l.push(std::mem::take(&mut cur));
                }
                continue;
            }
            let (y, x, z) = (num(f[1]), num(f[2]), num(f[3]));
            if x.is_finite() && y.is_finite() && z.is_finite() {
                cur.push([x, y, z]);
            }
        }
        if !cur.is_empty() {
            l.push(cur);
        }
    }
    l
}

/// Port `topoBin(buf)`: `Ok(None)` = bukan `.str` biner (lanjut ke teks).
pub fn topo_bin(u: &[u8]) -> Result<Option<Garis>> {
    let (mut nl, mut h) = (0, 0);
    while h < u.len() && nl < 2 {
        if u[h] == 10 {
            nl += 1;
        }
        h += 1;
    }
    if nl < 2 {
        return Ok(None);
    }
    let z = u[h..u.len().min(h + 400)].iter().filter(|&&b| b == 0).count();
    if z < 20 {
        return Ok(None);
    }
    let f64_ = |p: usize, le: bool| {
        let b: [u8; 8] = u[p..p + 8].try_into().unwrap();
        if le { f64::from_le_bytes(b) } else { f64::from_be_bytes(b) }
    };
    let rec = |p: usize, le: bool| -> Option<(i32, [f64; 3], usize)> {
        if p + 29 > u.len() {
            return None;
        }
        let b: [u8; 4] = u[p..p + 4].try_into().unwrap();
        let sn = if le { i32::from_le_bytes(b) } else { i32::from_be_bytes(b) };
        if sn < 0 || sn as f64 > 1e7 {
            return None;
        }
        let v = [f64_(p + 4, le), f64_(p + 12, le), f64_(p + 20, le)];
        if v.iter().any(|q| !q.is_finite() || q.abs() > 1e9 || (*q != 0.0 && q.abs() < 1e-6)) {
            return None;
        }
        if sn > 0 && v[0] == 0.0 && v[1] == 0.0 {
            return None;
        }
        let mut e = p + 28;
        let lim = u.len().min(p + 28 + 1024);
        while e < lim && u[e] != 0 {
            e += 1;
        }
        if e >= lim {
            return None;
        }
        Some((sn, v, e - p + 1))
    };
    let mut best: Option<(usize, bool, usize)> = None;
    for le in [false, true] {
        for s in h..h + 16 {
            let (mut p, mut n) = (s, 0);
            while n < 3000 {
                match rec(p, le) {
                    Some(r) => {
                        n += 1;
                        p += r.2;
                    }
                    None => break,
                }
            }
            if best.is_none_or(|b| n > b.2) {
                best = Some((s, le, n));
            }
        }
    }
    let Some((s, le, n)) = best else { bail!("format .str biner tidak dikenali") };
    if n < 2 {
        bail!("format .str biner tidak dikenali");
    }
    let (mut l, mut cur, mut p): (Garis, Vec<[f64; 3]>, usize) = (Vec::new(), Vec::new(), s);
    while let Some((sn, v, k)) = rec(p, le) {
        p += k;
        if sn == 0 {
            if !cur.is_empty() {
                l.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push([v[1], v[0], v[2]]);
        }
    }
    if !cur.is_empty() {
        l.push(cur);
    }
    Ok(Some(l))
}

/// Port `strRead(buf, nm)`.
pub fn str_read(u: &[u8], nm: &str) -> Result<Garis> {
    if let Some(l) = topo_bin(u)? {
        return Ok(l);
    }
    Ok(topo_parse(&String::from_utf8_lossy(u), nm))
}

/// Hasil impor satu berkas permukaan.
pub struct Impor {
    pub nm: String,
    pub garis: Garis,
    pub n: usize,
    /// rata-rata (E, N, RL), untuk origin project baru dan peringatan jarak
    pub pusat: [f64; 3],
    /// keterangan impor berkas besar (seperti pesan `sfBig` HTML); kosong untuk jalur biasa
    pub ket: String,
    /// hasil aturan bawaan `sfBuild` (lihat `kontur::terapkan_bawaan`): `maxE`, `maxEm`, `kt`
    pub max_e: f64,
    pub max_em: Option<String>,
    pub kt: Option<serde_json::Value>,
}

impl Impor {
    /// Terapkan aturan bawaan `sfBuild` untuk jenis permukaan ini (origin = titik acuan project).
    pub fn bawaan(&mut self, pit: bool, origin: [f64; 3]) {
        use crate::model::{JenisPermukaan, Permukaan};
        let mut s = Permukaan {
            nm: String::new(),
            jenis: if pit { JenisPermukaan::Pit } else { JenisPermukaan::Topo },
            on: true,
            warna: [0; 3],
            opasitas: 1.0,
            warna_elev: false,
            max_e: 0.0,
            max_em: None,
            kt: None,
            tri: None,
            garis: std::mem::take(&mut self.garis),
            baru: None,
        };
        crate::kontur::terapkan_bawaan(&mut s, origin);
        self.garis = s.garis;
        self.max_e = s.max_e;
        self.max_em = s.max_em;
        self.kt = s.kt;
    }
}

fn pusat(garis: &Garis) -> (usize, [f64; 3]) {
    let (mut n, mut c) = (0usize, [0.0; 3]);
    for q in garis.iter().flatten() {
        n += 1;
        for k in 0..3 {
            c[k] += q[k];
        }
    }
    (n, if n == 0 { c } else { c.map(|x| x / n as f64) })
}

/// Baca satu berkas `.str` / `.dxf` / `.txt` dengan pemeriksaan seperti versi HTML.
pub fn baca_permukaan(path: &Path) -> Result<Impor> {
    let nm = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let u = std::fs::read(path)?;
    let garis = str_read(&u, &nm)?;
    let (n, c) = pusat(&garis);
    if n == 0 {
        bail!("tidak ada string ber-koordinat");
    }
    if n > MAKS_TITIK {
        bail!("terlalu rapat ({n} titik; batas {MAKS_TITIK}). Tipiskan dulu di versi HTML atau perangkat CAD");
    }
    Ok(Impor { nm, garis, n, pusat: c, ket: String::new(), max_e: 0.0, max_em: None, kt: None })
}

/// Pilihan "File besar" panel Topografi HTML (`sfcrop`, `sfbuf`, `sfmax`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AturBesar {
    /// "auto" (≥ 20 MB dipotong ke area data bor), "bor" (selalu), "all" (seluruh isi)
    pub mode: &'static str,
    pub penyangga: f64,
    pub maks: f64,
}

impl Default for AturBesar {
    fn default() -> Self {
        AturBesar { mode: "auto", penyangga: 100.0, maks: 600_000.0 }
    }
}

pub const BATAS_BESAR: u64 = 20_000_000;

fn bukan_mesh(p: &Path) -> bool {
    !matches!(p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(), Some("dtm" | "msh" | "obj"))
}

/// `sfBig`: apakah sekumpulan berkas dibaca lewat jalur bertahap.
pub fn perlu_aliran(fs: &[std::path::PathBuf], a: &AturBesar) -> bool {
    a.mode == "bor" || fs.iter().any(|f| bukan_mesh(f) && std::fs::metadata(f).map(|m| m.len() >= BATAS_BESAR).unwrap_or(false))
}

/// `Math.round(v).toLocaleString('id-ID')`
fn ribu(v: f64) -> String {
    crate::fmt_ribu((v + 0.5).floor() as usize)
}

/// Jalur bertahap `sfBig` untuk satu berkas. `kotak_bor` = `sfBorBox(0)` (tanpa penyangga), `None`
/// bila belum ada data bor. `jenis` = nama jenis permukaan untuk pesan ("Topografi" / "Desain pit").
pub fn baca_permukaan_besar(path: &Path, a: &AturBesar, kotak_bor: Option<[f64; 4]>, jenis: &str) -> Result<Impor> {
    let nm = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let t0 = std::time::Instant::now();
    let ukuran = std::fs::metadata(path)?.len();
    let buf = if a.penyangga.is_finite() { a.penyangga.max(0.0) } else { 0.0 };
    let cap = (if a.maks.is_finite() && a.maks != 0.0 { a.maks } else { 600_000.0 }).clamp(20_000.0, 790_000.0) as usize;
    let crop = a.mode == "bor" || (a.mode == "auto" && ukuran >= BATAS_BESAR);
    let kotak = if crop { kotak_bor.map(|b| [b[0] - buf, b[1] + buf, b[2] - buf, b[3] + buf]) } else { None };
    let Some(r) = topo_stream(path, kotak, cap)? else {
        let mut im = baca_permukaan(path)?;
        im.ket = format!("{nm} → {jenis}: {} titik", crate::fmt_ribu(im.n));
        return Ok(im);
    };
    if r.dipakai == 0 {
        if r.dibaca > 0 {
            bail!("tidak ada titik di area data bor (cek sistem koordinat, atau pilih \"Seluruh isi file\")");
        }
        bail!("tidak ada string ber-koordinat");
    }
    let (n, c) = pusat(&r.garis);
    let mut ket = format!("{nm} → {jenis}: {} titik dibaca", ribu(r.dibaca as f64));
    if kotak.is_some() {
        ket += &format!(" · {} di area data bor (+{} m)", ribu(r.di_area as f64), crate::bor::js_angka(buf));
    } else if crop {
        ket += " · belum ada data bor, jadi seluruh file dipakai (impor data bor dulu agar dipotong ke areanya)";
    }
    ket += &format!(" · dipakai {}", ribu(r.dipakai as f64));
    if r.tol != 0.0 {
        let t = crate::bor::js_angka(format!("{:.2}", r.tol).parse::<f64>().unwrap_or(r.tol)).replace('.', ",");
        ket += &format!(" (jarak antartitik ≥ {t} m sepanjang string)");
    }
    ket += &format!(" · {:.0} detik", t0.elapsed().as_secs_f64());
    Ok(Impor { nm, garis: r.garis, n, pusat: c, ket, max_e: 0.0, max_em: None, kt: None })
}

/// Hasil `topoStream`: string, jumlah titik dibaca / di area / dipakai, jarak penjarangan.
#[derive(Debug, Clone)]
pub struct Aliran {
    pub garis: Garis,
    pub dibaca: usize,
    pub di_area: usize,
    pub dipakai: usize,
    pub tol: f64,
    pub dxf: bool,
    pub biner: bool,
}

/// Pengumpul titik `topoStream`: potong ke kotak, jarangkan sepanjang string bila melebihi batas.
struct Kumpul {
    kotak: Option<[f64; 4]>,
    cap: usize,
    tol: f64,
    kept: usize,
    read: usize,
    inbox: usize,
    l: Garis,
    cur: Vec<[f64; 3]>,
    skip: Option<[f64; 3]>,
}

fn jarangkan(s: &[[f64; 3]], t: f64) -> Vec<[f64; 3]> {
    if s.len() < 3 {
        return s.to_vec();
    }
    let mut o = vec![s[0]];
    let mut l = s[0];
    for q in &s[1..s.len() - 1] {
        if (q[0] - l[0]).hypot(q[1] - l[1]) >= t {
            o.push(*q);
            l = *q;
        }
    }
    o.push(s[s.len() - 1]);
    o
}

impl Kumpul {
    fn flush(&mut self) {
        if let Some(q) = self.skip.take() {
            self.cur.push(q);
            self.kept += 1;
        }
        if !self.cur.is_empty() {
            self.l.push(std::mem::take(&mut self.cur));
        }
    }
    fn rethin(&mut self) {
        while self.kept > self.cap {
            self.tol = if self.tol != 0.0 { self.tol * 1.6 } else { 0.5 };
            let mut k = 0;
            for s in self.l.iter_mut() {
                *s = jarangkan(s, self.tol);
                k += s.len();
            }
            self.cur = jarangkan(&self.cur, self.tol);
            self.kept = k + self.cur.len();
        }
    }
    fn add(&mut self, x: f64, y: f64, z: f64) {
        self.read += 1;
        if !(x.is_finite() && y.is_finite() && z.is_finite()) {
            return;
        }
        if let Some(b) = self.kotak {
            if x < b[0] || x > b[1] || y < b[2] || y > b[3] {
                self.flush();
                return;
            }
        }
        self.inbox += 1;
        if self.tol > 0.0 {
            if let Some(l) = self.cur.last() {
                if (x - l[0]).hypot(y - l[1]) < self.tol {
                    self.skip = Some([x, y, z]);
                    return;
                }
            }
        }
        self.skip = None;
        self.cur.push([x, y, z]);
        self.kept += 1;
        if self.kept > self.cap {
            self.rethin();
        }
    }
    fn selesai(mut self, dxf: bool, biner: bool) -> Aliran {
        self.flush();
        let garis: Garis = self.l.into_iter().filter(|s| !s.is_empty()).collect();
        let dipakai = garis.iter().map(Vec::len).sum();
        Aliran { garis, dibaca: self.read, di_area: self.inbox, dipakai, tol: self.tol, dxf, biner }
    }
}

const POTONG: usize = 8 << 20;

/// Port `topoBinStream`: `.str` biner dibaca per potongan 8 MB. `None` = bukan format biner.
fn aliran_biner(f: &mut std::fs::File, ukuran: u64, k: &mut Kumpul) -> Result<Option<()>> {
    use std::io::{Read, Seek, SeekFrom};
    let baca = |f: &mut std::fs::File, pos: u64, n: usize| -> Result<Vec<u8>> {
        f.seek(SeekFrom::Start(pos))?;
        let mut v = Vec::with_capacity(n);
        f.take(n as u64).read_to_end(&mut v)?;
        Ok(v)
    };
    let hd = baca(f, 0, (ukuran as usize).min(1 << 20))?;
    let (mut nl, mut h) = (0, 0);
    while h < hd.len() && nl < 2 {
        if hd[h] == 10 {
            nl += 1;
        }
        h += 1;
    }
    if nl < 2 {
        return Ok(None);
    }
    let rec = |u: &[u8], p: usize, le: bool| -> Option<(i32, [f64; 3], usize)> {
        if p + 29 > u.len() {
            return None;
        }
        let i4: [u8; 4] = u[p..p + 4].try_into().unwrap();
        let sn = if le { i32::from_le_bytes(i4) } else { i32::from_be_bytes(i4) };
        if sn < 0 || sn as f64 > 1e7 {
            return None;
        }
        let f8 = |q: usize| {
            let b: [u8; 8] = u[q..q + 8].try_into().unwrap();
            if le { f64::from_le_bytes(b) } else { f64::from_be_bytes(b) }
        };
        let v = [f8(p + 4), f8(p + 12), f8(p + 20)];
        if v.iter().any(|q| !q.is_finite() || q.abs() > 1e9 || (*q != 0.0 && q.abs() < 1e-6)) {
            return None;
        }
        if sn > 0 && v[0] == 0.0 && v[1] == 0.0 {
            return None;
        }
        let mut e = p + 28;
        let lim = u.len().min(p + 28 + 1024);
        while e < lim && u[e] != 0 {
            e += 1;
        }
        if e >= lim {
            return None;
        }
        Some((sn, v, e - p + 1))
    };
    let mut best: Option<(usize, bool, usize)> = None;
    for le in [false, true] {
        for s in h..h + 16 {
            let (mut p, mut n) = (s, 0);
            while n < 3000 {
                match rec(&hd, p, le) {
                    Some(r) => {
                        n += 1;
                        p += r.2;
                    }
                    None => break,
                }
            }
            if best.is_none_or(|b| n > b.2) {
                best = Some((s, le, n));
            }
        }
    }
    let Some((s, le, n)) = best else { bail!("format .str biner tidak dikenali") };
    if n < 2 {
        bail!("format .str biner tidak dikenali");
    }
    let mut pos = s as u64;
    loop {
        let u = baca(f, pos, POTONG)?;
        if u.len() < 29 {
            break;
        }
        let akhir = pos + u.len() as u64 >= ukuran;
        let lim = if akhir { u.len() } else { u.len() - 1100 };
        let (mut p, mut stop) = (0usize, false);
        while p < lim {
            let Some(r) = rec(&u, p, le) else {
                stop = true;
                break;
            };
            p += r.2;
            if r.0 == 0 {
                k.flush();
            } else {
                k.add(r.1[1], r.1[0], r.1[2]);
            }
        }
        if p == 0 {
            break;
        }
        pos += p as u64;
        if stop || akhir {
            break;
        }
    }
    Ok(Some(()))
}

/// Port `topoStream(file, {box, cap})`: berkas topografi besar dibaca bertahap; titik di luar
/// `kotak` = [E min, E maks, N min, N maks] dilewati (string diputus), dan bila titik yang
/// tersimpan melebihi `cap`, titik sepanjang string dijarangkan (jarak 0,5 m × 1,6ⁿ).
/// `None` = `.str` biner tanpa kepala (HTML lalu memakai `strRead`).
pub fn topo_stream(path: &Path, kotak: Option<[f64; 4]>, cap: usize) -> Result<Option<Aliran>> {
    use std::io::{BufRead, Read};
    let nm = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut f = std::fs::File::open(path)?;
    let ukuran = f.metadata()?.len();
    let mut k = Kumpul { kotak, cap: cap.max(20000), tol: 0.0, kept: 0, read: 0, inbox: 0, l: Vec::new(), cur: Vec::new(), skip: None };
    let mut head = Vec::new();
    (&mut f).take(4096).read_to_end(&mut head)?;
    if head.iter().filter(|&&c| c == 0).count() > 20 {
        return Ok(aliran_biner(&mut f, ukuran, &mut k)?.map(|_| k.selesai(false, true)));
    }
    let dxf = nm.to_ascii_lowercase().ends_with(".dxf") || {
        let t = String::from_utf8_lossy(&head);
        let t = t.trim_start_matches('\u{feff}').trim_start();
        t.starts_with('0') && {
            let r = t[1..].trim_start_matches([' ', '\t']);
            r.starts_with(['\r', '\n']) && r.trim_start().get(..7).is_some_and(|w| w.eq_ignore_ascii_case("SECTION"))
        }
    };
    let f = std::fs::File::open(path)?;
    let mut rd = std::io::BufReader::with_capacity(1 << 20, f);
    // DXF: pasangan kode / nilai
    let (mut ent, mut el, mut pt, mut code, mut in_v): (String, f64, Option<[f64; 3]>, Option<String>, bool) = (String::new(), 0.0, None, None, false);
    let dx = |k: &mut Kumpul, c: &str, v: &str, ent: &mut String, el: &mut f64, pt: &mut Option<[f64; 3]>, in_v: &mut bool| {
        if c == "0" {
            if let Some(q) = pt.take() {
                k.add(q[0], q[1], q[2]);
            }
            if matches!(v, "LWPOLYLINE" | "POLYLINE" | "LINE" | "POINT") {
                k.flush();
                *ent = v.to_string();
                *el = 0.0;
                *in_v = false;
            } else if v == "VERTEX" {
                *in_v = true;
            } else if (v == "SEQEND" || matches!(ent.as_str(), "LWPOLYLINE" | "LINE" | "POINT")) && (ent != "POLYLINE" || v == "SEQEND") {
                k.flush();
                ent.clear();
            }
            return;
        }
        if ent.is_empty() {
            return;
        }
        if c == "38" {
            *el = num(v);
        }
        if ent == "POLYLINE" && !*in_v {
            if c == "30" {
                *el = atau(num(v), 0.0);
            }
            return;
        }
        if c == "10" || c == "11" {
            if let Some(q) = pt.take() {
                k.add(q[0], q[1], q[2]);
            }
            *pt = Some([num(v), 0.0, *el]);
        }
        if c == "20" || c == "21" {
            if let Some(q) = pt.as_mut() {
                q[1] = num(v);
            }
        }
        if c == "30" || c == "31" {
            if let Some(q) = pt.as_mut() {
                q[2] = atau(num(v), *el);
            }
        }
    };
    let str_baris = |k: &mut Kumpul, s: &str| {
        let Some(c1) = s.find(',') else { return };
        let id = num(&s[..c1]);
        if id == 0.0 || id.is_nan() {
            k.flush();
            return;
        }
        let Some(c2) = s[c1 + 1..].find(',').map(|i| i + c1 + 1) else { return };
        let Some(c3) = s[c2 + 1..].find(',').map(|i| i + c2 + 1) else { return };
        let c4 = s[c3 + 1..].find(',').map(|i| i + c3 + 1).unwrap_or(s.len());
        k.add(num(&s[c2 + 1..c3]), num(&s[c1 + 1..c2]), num(&s[c3 + 1..c4]));
    };
    let mut buf = Vec::new();
    let mut ln = 0usize;
    let mut pertama = true;
    loop {
        buf.clear();
        if rd.read_until(b'\n', &mut buf)? == 0 {
            break;
        }
        let utuh = buf.last() == Some(&b'\n');
        if utuh {
            buf.pop();
        }
        let s = String::from_utf8_lossy(&buf);
        // TextDecoder membuang BOM di awal berkas
        let s = if std::mem::take(&mut pertama) { std::borrow::Cow::Owned(s.trim_start_matches('\u{feff}').to_string()) } else { s };
        if !utuh {
            // sisa tanpa akhir baris (`carry` HTML)
            if dxf {
                if let Some(c) = code.take() {
                    dx(&mut k, &c, s.trim(), &mut ent, &mut el, &mut pt, &mut in_v);
                }
            } else {
                let f: Vec<&str> = s.split(',').collect();
                if f.len() >= 4 && num(f[0]) != 0.0 && !num(f[0]).is_nan() {
                    k.add(num(f[2]), num(f[1]), num(f[3]));
                }
            }
            break;
        }
        if dxf {
            let t = s.trim();
            match code.take() {
                None => code = Some(t.to_string()),
                Some(c) => dx(&mut k, &c, t, &mut ent, &mut el, &mut pt, &mut in_v),
            }
        } else {
            ln += 1;
            if ln <= 2 {
                continue;
            }
            str_baris(&mut k, &s);
        }
    }
    if dxf {
        if let Some(q) = pt.take() {
            k.add(q[0], q[1], q[2]);
        }
    }
    Ok(Some(k.selesai(dxf, false)))
}

/// `OSETF`: origin project kosong = rata-rata titik, dibulatkan (Math.round).
pub fn origin_dari(pusat: [f64; 3]) -> [f64; 3] {
    // Math.round: setengah dibulatkan ke atas (ke +∞)
    pusat.map(|x| (x + 0.5).floor())
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn str_teks() {
        let t = "nama,1,2\n0, 0.000, 0.000, 0.000,\n1, 9000100.5, 550200.25, 301.5, a\n1,9000101,550201,302\n0, 0, 0, 0, END\n2, 9000110, 550210, 305\n2,x,550211,306\n";
        let l = topo_parse(t, "a.str");
        assert_eq!(l, vec![vec![[550200.25, 9000100.5, 301.5], [550201.0, 9000101.0, 302.0]], vec![[550210.0, 9000110.0, 305.0]]]);
    }

    #[test]
    fn dxf_entitas() {
        let d = "0\nSECTION\n2\nENTITIES\n0\nLWPOLYLINE\n8\nL\n38\n250\n10\n1\n20\n2\n10\n3\n20\n4\n0\nPOLYLINE\n8\nL\n30\n260\n0\nVERTEX\n10\n5\n20\n6\n30\n0\n0\nVERTEX\n10\n7\n20\n8\n30\n270\n0\nSEQEND\n0\nLINE\n10\n1\n20\n1\n30\n5\n11\n2\n21\n2\n31\n6\n0\nPOINT\n10\n9\n20\n9\n30\n9\n0\nENDSEC\n0\nEOF\n";
        let l = topo_parse(d, "x.txt");
        assert_eq!(
            l,
            vec![
                vec![[1.0, 2.0, 250.0], [3.0, 4.0, 250.0]],
                vec![[5.0, 6.0, 260.0], [7.0, 8.0, 270.0]],
                vec![[1.0, 1.0, 5.0], [2.0, 2.0, 6.0]],
                vec![[9.0, 9.0, 9.0]],
            ]
        );
    }

    fn biner(le: bool) -> Vec<u8> {
        let mut u = b"nama,1,2\n0,0,0,0\n".to_vec();
        let mut rec = |sn: i32, y: f64, x: f64, z: f64, t: &str| {
            u.extend(if le { sn.to_le_bytes() } else { sn.to_be_bytes() });
            for v in [y, x, z] {
                u.extend(if le { v.to_le_bytes() } else { v.to_be_bytes() });
            }
            u.extend(t.as_bytes());
            u.push(0);
        };
        rec(0, 0.0, 0.0, 0.0, "");
        for i in 0..20 {
            rec(1, 9000000.0 + i as f64, 550000.0 + i as f64 * 2.0, 300.0, "");
        }
        rec(0, 0.0, 0.0, 0.0, "");
        for i in 0..5 {
            rec(3, 9000500.0, 550500.0 + i as f64, 310.5, "d");
        }
        rec(0, 0.0, 0.0, 0.0, "END");
        u
    }

    #[test]
    fn str_biner_dua_endian() {
        for le in [false, true] {
            let l = topo_bin(&biner(le)).unwrap().expect("dikenali sebagai biner");
            assert_eq!(l.len(), 2);
            assert_eq!(l[0].len(), 20);
            assert_eq!(l[0][3], [550006.0, 9000003.0, 300.0]);
            assert_eq!(l[1], vec![[550500.0, 9000500.0, 310.5], [550501.0, 9000500.0, 310.5], [550502.0, 9000500.0, 310.5], [550503.0, 9000500.0, 310.5], [550504.0, 9000500.0, 310.5]]);
        }
        assert!(topo_bin(b"a\nb\nc,1,2,3\n").unwrap().is_none(), "teks bukan biner");
    }

    #[test]
    fn origin_seperti_math_round() {
        assert_eq!(origin_dari([2.5, -2.5, 3.49]), [3.0, -2.0, 3.0]);
    }
}
