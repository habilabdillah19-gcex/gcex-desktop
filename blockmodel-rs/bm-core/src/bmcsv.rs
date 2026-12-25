//! Import block model CSV / TXT (`SA.readBMcsv`, `SA.buildBM`, `bxInfer`, rotasi `bmrot.js`).
use crate::js;
use crate::model::{Model, Rotasi, buat_kategori, norm_bearing, ukuran_teks};
use indexmap::IndexMap;
use serde_json::{Value, json};
use std::collections::HashSet;

const X: &str = "EASTING|EAST|X|X_COLLAR|E|EAST_M|TIMUR|XCOLLAR|XC|X_CENTRE|XCENTRE|CENTROID_X|XCENT|XCOORD|MIDX";
const Y: &str = "NORTHING|NORTH|Y|Y_COLLAR|N|NORTH_M|UTARA|YCOLLAR|YC|Y_CENTRE|YCENTRE|CENTROID_Y|YCENT|YCOORD|MIDY";
const Z: &str = "RL|ELEVATION|ELEV|Z|Z_COLLAR|RL_COLLAR|COLLAR_RL|ELEVASI|ZCOLLAR|ZC|Z_CENTRE|ZCENTRE|CENTROID_Z|ZCENT|ZCOORD|MIDZ";
const SX: &str = "SIZE_X|SIZEX|XINC|DX|X_SIZE|XSIZE|BLOCKSIZEX|XDIM|DIMX|X_INC|XLEN|_DX";
const SY: &str = "SIZE_Y|SIZEY|YINC|DY|Y_SIZE|YSIZE|BLOCKSIZEY|YDIM|DIMY|Y_INC|YLEN|_DY";
const SZ: &str = "SIZE_Z|SIZEZ|ZINC|DZ|Z_SIZE|ZSIZE|BLOCKSIZEZ|ZDIM|DIMZ|Z_INC|ZLEN|_DZ";
const BUKAN_ATRIBUT: &str = "CLASSIFICATION_NO|IJK|INDEX|ID|BLOCK_ID";

pub fn norm(h: &str) -> String {
    h.trim().to_uppercase().chars().filter(|c| !c.is_whitespace() && !"_-.()[]/".contains(*c)).collect()
}
pub fn cari(h: &[String], alias: &str) -> Option<usize> {
    let hs: Vec<String> = h.iter().map(|t| norm(t)).collect();
    alias.split('|').find_map(|a| hs.iter().position(|t| *t == norm(a)))
}

/// `numV`: koma desimal diterima; `<x` (di bawah batas deteksi) dibaca setengahnya.
pub fn angka(v: &str) -> Option<f64> {
    let s = v.trim().replacen(',', ".", 1);
    let (kurang, s) = match s.as_bytes().first() {
        None => return None,
        Some(b'<') => (true, s[1..].trim()),
        Some(b'>') => (false, s[1..].trim()),
        _ => (false, s.as_str()),
    };
    if js::awal_angka(s) != Some(s.len()) {
        return None;
    }
    let x: f64 = s.parse().ok()?;
    Some(if kurang { x / 2.0 } else { x })
}

#[derive(Debug, Clone, Default)]
pub struct Kolom {
    pub angka: bool,
    pub teks: bool,
    pub ragam: usize,
    pub pakai: bool,
}

/// Berkas CSV yang sudah dibaca. Sel menunjuk ke `teks`, jadi jutaan baris tidak menjadi jutaan string.
pub struct Tabel {
    teks: String,
    /// awal tiap sel, `lebar` sel per baris; `u32::MAX` = sel tidak ada
    sel: Vec<(usize, u32)>,
    lebar: usize,
    pub judul: Vec<String>,
    pub n: usize,
    pub info: Vec<Kolom>,
    /// tebakan kolom x y z sx sy sz
    pub peta: [Option<usize>; 6],
    pub berkas: String,
    pub ukuran: u64,
}

impl Tabel {
    pub fn sel(&self, baris: usize, kol: usize) -> &str {
        match self.sel.get(baris * self.lebar + kol) {
            Some(&(a, p)) if kol < self.lebar && p != u32::MAX => &self.teks[a..a + p as usize],
            _ => "",
        }
    }

    pub fn baca(b: &[u8], berkas: &str) -> Result<Tabel, String> {
        if berkas.to_lowercase().ends_with(".mdl") || b.iter().take(4096).any(|&c| c == 0) {
            return Err(format!("{berkas}: bukan teks CSV."));
        }
        let mut t = String::from_utf8_lossy(b).into_owned();
        if t.starts_with('\u{feff}') {
            t.drain(..3);
        }
        let awal = t.split('\n').next().unwrap_or("");
        let mut pisah = b',';
        let mut byk = 0;
        for c in [b',', b';', b'\t', b'|'] {
            let n = awal.bytes().filter(|&x| x == c).count() + 1;
            if n > byk {
                (byk, pisah) = (n, c);
            }
        }
        // sel bertanda petik dibersihkan ke ekor teks supaya semua sel tetap berupa potongan teks
        let mut ekor = String::new();
        let dasar = t.len();
        let by = t.as_bytes();
        let mut baris: Vec<(usize, usize)> = vec![];
        let mut sel: Vec<(usize, u32)> = vec![];
        let mut i = 0;
        while i < by.len() {
            let mulai = sel.len();
            loop {
                if by.get(i) == Some(&b'"') {
                    let a = ekor.len();
                    i += 1;
                    let mut p = i;
                    loop {
                        while p < by.len() && by[p] != b'"' {
                            p += 1;
                        }
                        ekor.push_str(&t[i..p]);
                        if by.get(p + 1) == Some(&b'"') {
                            ekor.push('"');
                            p += 2;
                            i = p;
                        } else {
                            i = (p + 1).min(by.len());
                            break;
                        }
                    }
                    while i < by.len() && by[i] != pisah && by[i] != b'\n' {
                        if by[i] != b'\r' {
                            ekor.push(by[i] as char);
                        }
                        i += 1;
                    }
                    sel.push((dasar + a, (ekor.len() - a) as u32));
                } else {
                    let a = i;
                    while i < by.len() && by[i] != pisah && by[i] != b'\n' {
                        i += 1;
                    }
                    let e = if i > a && by[i - 1] == b'\r' && by.get(i) != Some(&pisah) { i - 1 } else { i };
                    sel.push((a, (e - a) as u32));
                }
                if by.get(i) == Some(&pisah) {
                    i += 1;
                } else {
                    i += 1;
                    break;
                }
            }
            baris.push((mulai, sel.len() - mulai));
        }
        t.push_str(&ekor);
        let teks = |s: (usize, u32)| &t[s.0..s.0 + s.1 as usize];
        let isi = |b: &(usize, usize)| &sel[b.0..b.0 + b.1];
        let hi = baris
            .iter()
            .position(|b| b.1 >= 3 && isi(b).iter().any(|&s| !teks(s).trim().is_empty() && angka(teks(s)).is_none()))
            .ok_or("baris header tidak ditemukan")?;
        let judul: Vec<String> = isi(&baris[hi]).iter().map(|&s| teks(s).trim().to_string()).collect();
        let lebar = judul.len();
        let mut rapi = vec![];
        let mut n = 0;
        for b in baris[hi + 1..].iter().filter(|b| b.1 >= 3 && sel[b.0].1 > 0) {
            n += 1;
            rapi.extend(isi(b).iter().copied().chain(std::iter::repeat((0, u32::MAX))).take(lebar));
        }
        if n == 0 {
            return Err("tidak ada baris data".into());
        }
        drop((sel, baris));
        let mut r = Tabel { teks: t, sel: rapi, lebar, judul, n, info: vec![], peta: [None; 6], berkas: berkas.into(), ukuran: b.len() as u64 };
        let langkah = if n > 60000 { 3 } else { 1 };
        r.info = (0..lebar)
            .map(|c| {
                let (mut na, mut nt, mut u) = (0usize, 0usize, HashSet::new());
                for i in (0..n).step_by(langkah) {
                    let s = r.sel(i, c).trim();
                    if s.is_empty() {
                    } else if angka(s).is_some() {
                        na += 1;
                    } else {
                        nt += 1;
                        if u.len() < 3000 {
                            u.insert(s);
                        }
                    }
                }
                let (a, t) = (na > 0 && na >= nt * 9, nt > 0 && nt * 9 > na);
                let pakai = (a || (t && u.len() <= 2000)) && !BUKAN_ATRIBUT.split('|').any(|k| norm(k) == norm(&r.judul[c]) && !norm(k).is_empty());
                Kolom { angka: a, teks: t, ragam: u.len(), pakai }
            })
            .collect();
        let h = &r.judul;
        r.peta = [cari(h, X).or(Some(0)), cari(h, Y).or(Some(1)), cari(h, Z).or(Some(2)), cari(h, SX), cari(h, SY), cari(h, SZ)];
        Ok(r)
    }

    /// `bxInfer`: jarak terkecil antar nilai koordinat, dari semua baris.
    pub fn jarak(&self, kol: usize) -> f64 {
        let mut v: Vec<f64> = (0..self.n)
            .map(|i| js::parse_float(&self.sel(i, kol).replacen(',', ".", 1)))
            .filter(|x| x.is_finite())
            .map(|x| (x * 1000.0 + 0.5).floor() / 1000.0)
            .collect();
        v.sort_unstable_by(f64::total_cmp);
        let d = v.windows(2).map(|w| w[1] - w[0]).filter(|&q| q > 1e-6).fold(f64::INFINITY, f64::min);
        if d.is_finite() { d } else { 1.0 }
    }
    /// Atribut yang tercentang bawaan
    pub fn atribut_bawaan(&self) -> Vec<usize> {
        (0..self.lebar).filter(|i| self.info[*i].pakai && !self.peta.contains(&Some(*i))).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IsianRotasi {
    pub b: f64,
    /// koordinat file lokal, diputar terhadap titik putar (kosong = sudut minimum model)
    pub lokal: bool,
    pub px: Option<f64>,
    pub py: Option<f64>,
}

const SUMBU: [&str; 3] = ["sxv", "syv", "szv"];
#[derive(Debug, Clone, PartialEq)]
pub struct Atur {
    pub nama: String,
    /// kolom x y z sx sy sz; ukuran tanpa kolom = dari jarak antar blok
    pub kol: [Option<usize>; 6],
    /// ukuran blok tetap untuk sumbu tanpa kolom ukuran; kosong = `Tabel::jarak`
    pub ukuran: [Option<f64>; 3],
    pub sudut_minimum: bool,
    pub atribut: Vec<usize>,
    pub rot: Option<IsianRotasi>,
}
impl Atur {
    pub fn bawaan(t: &Tabel) -> Atur {
        let nama = t.berkas.rsplit_once('.').map_or(t.berkas.as_str(), |x| x.0).to_string();
        Atur { nama, kol: t.peta, ukuran: [None; 3], sudut_minimum: false, atribut: t.atribut_bawaan(), rot: None }
    }
    /// `m.src.cfg`
    fn ke_json(&self, ukuran: [f64; 3]) -> Value {
        let k = |i: usize| self.kol[i].map_or(-1, |c| c as i64);
        let u = |i: usize| if self.kol[3 + i].is_some() { Value::Null } else { js::nilai(ukuran[i]) };
        let rot = self.rot.as_ref().map(|r| json!({"b": js::nilai(r.b), "mode": if r.lokal { "lokal" } else { "dunia" }, "px": r.px.map(js::nilai), "py": r.py.map(js::nilai)}));
        let mut v = json!({"x": k(0), "y": k(1), "z": k(2), "sx": k(3), "sy": k(4), "sz": k(5), "sxv": u(0), "syv": u(1), "szv": u(2),
            "org": if self.sudut_minimum { "m" } else { "c" }, "rot": rot, "att": self.atribut, "name": self.nama});
        // ukuran isian pengguna dibedakan dari hasil hitungan (kunci ini tidak ada di HTML)
        if self.ukuran != [None; 3] {
            v["isian"] = json!(self.ukuran.map(|u| u.is_some()));
        }
        v
    }
    /// Ukuran hasil hitungan tidak dibaca: `bangun` menghitungnya lagi dari file.
    pub fn dari_json(v: &Value) -> Atur {
        let k = |n: &str| v[n].as_i64().filter(|c| *c >= 0).map(|c| c as usize);
        let r = &v["rot"];
        Atur {
            nama: v["name"].as_str().unwrap_or("Block model").into(),
            kol: ["x", "y", "z", "sx", "sy", "sz"].map(k),
            ukuran: std::array::from_fn(|i| (v["isian"][i] == true).then(|| v[SUMBU[i]].as_f64()).flatten().filter(|u| *u > 0.0)),
            sudut_minimum: v["org"] == "m",
            atribut: v["att"].as_array().into_iter().flatten().filter_map(|c| c.as_u64().map(|c| c as usize)).collect(),
            rot: r["b"].as_f64().map(|b| IsianRotasi { b, lokal: r["mode"] == "lokal", px: r["px"].as_f64(), py: r["py"].as_f64() }),
        }
    }
}

/// Baca ulang dengan pilihan tercatat. Ukuran tercatat yang berbeda dari hasil hitungan sekarang disebut di peringatan model.
pub fn bangun_ulang(t: &Tabel, cfg: &Value) -> Result<Model, String> {
    let mut m = bangun(t, &Atur::dari_json(cfg))?;
    let beda: Vec<(f64, f64, usize)> = (0..3).filter_map(|i| Some((cfg[SUMBU[i]].as_f64().filter(|u| *u > 0.0)?, m.src["cfg"][SUMBU[i]].as_f64()?, i))).filter(|(l, b, _)| (l - b).abs() > 1e-6).collect();
    if !beda.is_empty() {
        let tulis = |f: fn(&(f64, f64, usize)) -> f64| beda.iter().map(|x| format!("{} {}", ["X", "Y", "Z"][x.2], js::angka(f(x)))).collect::<Vec<_>>().join(", ");
        m.tambah_awas(&format!(
            "Ukuran blok dikoreksi dari {} m menjadi {} m: versi sebelum 0.24.126 salah membaca CSV tanpa kolom ukuran. Hitung ulang laporan volume dan tonase yang dibuat dari model ini.",
            tulis(|x| x.0),
            tulis(|x| x.1)
        ));
    }
    Ok(m)
}

/// `SA.buildBM`
pub fn bangun(t: &Tabel, a: &Atur) -> Result<Model, String> {
    let n = t.n;
    if a.kol.iter().flatten().chain(&a.atribut).any(|&c| c >= t.lebar) || a.kol[..3].contains(&None) {
        return Err("kolom X/Y/Z tidak dikenali (periksa pemetaan kolom)".into());
    }
    let isi = |i: usize, c: usize| angka(t.sel(i, c)).unwrap_or(f64::NAN);
    let tetap: [f64; 3] = std::array::from_fn(|k| if a.kol[3 + k].is_some() { f64::NAN } else { a.ukuran[k].unwrap_or_else(|| t.jarak(a.kol[k].unwrap())) });
    let mut m = Model { nama: a.nama.clone(), n, ..Default::default() };
    let mut sah = 0usize;
    for i in 0..n {
        let s: [f64; 3] = std::array::from_fn(|k| a.kol[3 + k].map_or(tetap[k], |c| isi(i, c)));
        let geser = |k: usize| if a.sudut_minimum { s[k] / 2.0 } else { 0.0 };
        let p: [f64; 3] = std::array::from_fn(|k| isi(i, a.kol[k].unwrap()) + geser(k));
        sah += (p.iter().all(|v| v.is_finite()) && s.iter().all(|v| *v > 0.0)) as usize;
        m.x.push(p[0]);
        m.y.push(p[1]);
        m.z.push(p[2]);
        m.sx.push(s[0] as f32);
        m.sy.push(s[1] as f32);
        m.sz.push(s[2] as f32);
    }
    if (sah as f64) < n as f64 * 0.5 {
        return Err("Koordinat / ukuran blok tidak valid pada sebagian besar baris: cek pemetaan kolom.".into());
    }
    if let Some(r) = &a.rot {
        putar(&mut m, r);
    }
    for &c in &a.atribut {
        let nm = if t.judul[c].is_empty() { format!("Kolom {}", c + 1) } else { t.judul[c].clone() };
        if t.info[c].angka {
            m.num.insert(nm, (0..n).map(|i| isi(i, c) as f32).collect());
        } else {
            m.kat.insert(nm, buat_kategori(n, |i| Some(t.sel(i, c).trim().into())));
        }
    }
    m.hitung_batas();
    let mut uk: IndexMap<[u32; 3], usize> = IndexMap::new();
    for i in (0..n).filter(|&i| m.sx[i] > 0.0) {
        *uk.entry([m.sx[i], m.sy[i], m.sz[i]].map(f32::to_bits)).or_default() += 1;
    }
    let mut uk: Vec<_> = uk.into_iter().collect();
    uk.sort_by_key(|u| std::cmp::Reverse(u.1));
    let f = |b: u32| f32::from_bits(b) as f64;
    m.ukuran = uk.iter().take(3).map(|(u, _)| ukuran_teks(f(u[0]), f(u[1]), f(u[2]))).collect::<Vec<_>>().join(", ") + " m" + if uk.len() > 1 { " (sub-blok)" } else { "" };
    m.src = json!({"kind": "csv", "name": t.berkas, "size": t.ukuran, "cfg": a.ke_json(tetap)});
    Ok(m)
}

/// `BMR.terapkan`
fn putar(m: &mut Model, r: &IsianRotasi) {
    let b = norm_bearing(r.b);
    if !b.is_finite() || (b - 90.0).abs() < 1e-9 {
        return;
    }
    let mut q = Rotasi::baru(b);
    if r.lokal {
        let [px, py] = match (r.px, r.py) {
            (Some(x), Some(y)) => [x, y],
            _ => (0..m.n).fold([f64::INFINITY; 2], |p, i| [p[0].min(m.x[i] - m.sx[i] as f64 / 2.0), p[1].min(m.y[i] - m.sy[i] as f64 / 2.0)]),
        };
        for i in 0..m.n {
            let (dx, dy) = (m.x[i] - px, m.y[i] - py);
            m.x[i] = px + dx * q.ex[0] + dy * q.ey[0];
            m.y[i] = py + dx * q.ex[1] + dy * q.ey[1];
        }
        q.putar = Some([px, py]);
    }
    m.rot = Some(q);
}
