//! Pembaca garis dan titik: Surpac `.str` (teks / biner), DXF ASCII, CSV / XYZ (`bigline.js`: readStrS, readDxfS, readXyzS).
use crate::bmcsv::{angka, cari};
use crate::js;

pub type P3 = [f64; 3];

pub const TIMUR: &str = "EASTING|EAST|X|X_COLLAR|E|EAST_M|TIMUR|XCOLLAR";
pub const UTARA: &str = "NORTHING|NORTH|Y|Y_COLLAR|N|NORTH_M|UTARA|YCOLLAR";
pub const ELEV: &str = "RL|ELEVATION|ELEV|Z|Z_COLLAR|RL_COLLAR|COLLAR_RL|ELEVASI|ZCOLLAR";

/// Satu string; `sn` = nomor string Surpac bila ada.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ruas {
    pub sn: Option<f64>,
    pub p: Vec<P3>,
}

pub fn ekstensi(nama: &str) -> String {
    nama.rsplit('.').next().unwrap_or("").to_lowercase()
}
/// Nama tanpa ekstensi.
pub fn pangkal(nama: &str) -> &str {
    nama.rsplit_once('.').map_or(nama, |x| if x.0.is_empty() { nama } else { x.0 })
}
pub fn teks_utf8(b: &[u8]) -> String {
    let t = String::from_utf8_lossy(b);
    t.strip_prefix('\u{feff}').unwrap_or(&t).to_string()
}
fn baris(t: &str) -> impl Iterator<Item = &str> {
    t.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l))
}
/// `RXN`: angka desimal utuh
fn rxn(s: &str) -> Option<f64> {
    (js::awal_angka(s) == Some(s.len())).then(|| s.parse().unwrap_or(f64::NAN))
}
/// `parseInt(s, 10)`
fn parse_int(s: &str) -> Option<i64> {
    let s = s.trim_start();
    let a = s.starts_with(['+', '-']) as usize;
    let n = s[a..].bytes().take_while(u8::is_ascii_digit).count();
    (n > 0).then(|| s[..a + n].parse().unwrap_or(i64::MAX))
}

#[derive(Default)]
struct Kumpul {
    l: Vec<Ruas>,
    cur: Vec<P3>,
    csn: Option<f64>,
}
impl Kumpul {
    fn tutup(&mut self) {
        if !self.cur.is_empty() {
            self.l.push(Ruas { sn: self.csn, p: std::mem::take(&mut self.cur) });
        }
    }
}

/// `yx` = kolom Y, X, Z (standar Surpac)
pub fn baca_str(u: &[u8], yx: bool) -> Result<Vec<Ruas>, String> {
    let ds = u.iter().enumerate().filter(|x| *x.1 == 10).nth(1).map(|x| x.0 + 1).filter(|&d| d < u.len()).ok_or("format STR tidak dikenali")?;
    if u[ds].is_ascii_digit() || b" -\r\n\t+.".contains(&u[ds]) {
        return Ok(str_teks(&teks_utf8(u), yx));
    }
    let n = u.len();
    let end = (ds..=n.saturating_sub(3)).rev().take_while(|k| n - k <= 64).find(|&k| &u[k..k + 3] == b"END").unwrap_or(n);
    Ok(str_biner(u, ds, end, yx).unwrap_or_else(|| str_tetap(u, ds, end, yx)))
}

fn str_teks(t: &str, yx: bool) -> Vec<Ruas> {
    let mut k = Kumpul::default();
    let mut prev: Option<String> = None;
    for l in baris(t) {
        let ln = l.replace('\t', " ");
        let ln = ln.trim();
        if ln.is_empty() {
            continue;
        }
        let a: Vec<&str> = if ln.contains(',') { ln.split(',').map(str::trim).collect() } else { ln.split_whitespace().collect() };
        let v: Vec<Option<f64>> = a.iter().take(4).map(|s| rxn(s)).collect();
        let (sn, [mut x, mut y, z]) = match v[..] {
            [Some(_), Some(x), Some(y), Some(z)] => (a[0].to_string(), [x, y, z]),
            [Some(x), Some(y), Some(z)] if a.len() == 3 => ("1".to_string(), [x, y, z]),
            _ => continue,
        };
        if yx {
            std::mem::swap(&mut x, &mut y);
        }
        if x == 0.0 && y == 0.0 && z == 0.0 {
            k.tutup();
            prev = None;
            continue;
        }
        if prev.as_ref().is_some_and(|p| *p != sn) {
            k.tutup();
        }
        k.csn = Some(js::number(&sn));
        prev = Some(sn);
        k.cur.push([x, y, z]);
    }
    k.tutup();
    k.l
}

fn f64_be(u: &[u8], o: usize) -> f64 {
    f64::from_be_bytes(u[o..o + 8].try_into().unwrap())
}
fn wajar(v: f64) -> bool {
    v.is_finite() && v.abs() < 1e8
}
/// Rekaman 29 byte di `p` masuk akal (`sane`).
fn waras(u: &[u8], p: usize) -> bool {
    let [y, x, z] = [5, 13, 21].map(|k| f64_be(u, p + k));
    (x == 0.0 && y == 0.0 && z == 0.0) || (wajar(x) && wajar(y) && z.abs() < 1e6 && (x.abs() > 1e-3 || y.abs() > 1e-3))
}
fn cetak(b: u8) -> bool {
    (32..=126).contains(&b)
}
fn rekam(k: &mut Kumpul, pn: &mut Option<u32>, u: &[u8], p: usize, yx: bool) -> bool {
    let no = u32::from_be_bytes(u[p + 1..p + 5].try_into().unwrap());
    let [mut y, mut x, z] = [5, 13, 21].map(|o| f64_be(u, p + o));
    if !yx {
        std::mem::swap(&mut x, &mut y);
    }
    if x == 0.0 && y == 0.0 && z == 0.0 {
        k.tutup();
        *pn = None;
        return true;
    }
    if pn.is_some_and(|q| q != no) {
        k.tutup();
    }
    *pn = Some(no);
    k.csn = Some(no as f64);
    k.cur.push([x, y, z]);
    wajar(x) && wajar(y) && z.abs() < 1e6
}

/// Rekaman 29 byte diikuti deskripsi teks berpanjang bebas. `None` = bukan pola ini.
fn str_biner(u: &[u8], ds: usize, end: usize, yx: bool) -> Option<Vec<Ruas>> {
    let batas = end.min(ds + 4096);
    let awal = (ds..=ds + 16).take_while(|k| k + 58 <= batas).find(|&k| {
        if u[k] != 0 || !waras(u, k) {
            return false;
        }
        let nx = k + 29 + u[k + 29..batas].iter().take_while(|b| cetak(**b)).count();
        nx + 29 > batas || (u[nx] == 0 && waras(u, nx))
    })?;
    let mut k = Kumpul::default();
    let (mut p, mut pn, mut tot, mut rusak) = (awal, None, 0usize, 0usize);
    while p + 29 <= end {
        if u[p..p + 29].iter().all(|b| *b == 0) {
            k.tutup();
            pn = None;
            p += 29;
            continue;
        }
        if u[p] != 0 {
            p += 1;
            rusak += 1;
            continue;
        }
        tot += 1;
        if wajar(f64_be(u, p + 5)) && wajar(f64_be(u, p + 13)) && f64_be(u, p + 21).abs() < 1e6 {
            rekam(&mut k, &mut pn, u, p, yx);
        } else {
            rusak += 1;
        }
        p += 29;
        p += u[p..end].iter().take_while(|b| cetak(**b)).count();
    }
    if tot > 0 && rusak as f64 > tot as f64 / 2.0 {
        return None;
    }
    k.tutup();
    Some(k.l)
}

/// Cadangan: rekaman tetap 29 + 8 byte per kolom deskripsi biner; panjangnya ditebak dari kewajaran koordinat.
fn str_tetap(u: &[u8], ds: usize, end: usize, yx: bool) -> Vec<Ruas> {
    let (mut rl, mut baik) = (29, -1.0f64);
    let contoh = end.min(ds + 8_388_608);
    for rs in (29..=29 + 8 * 12).step_by(8) {
        let o0 = ds + (end - ds) % rs;
        let nr = contoh.saturating_sub(o0) / rs;
        let st = (nr / 3000).max(1);
        let (g, t) = (0..nr).step_by(st).fold((0, 0), |(g, t), q| (g + waras(u, o0 + q * rs) as usize, t + 1));
        let sc = if t > 0 { g as f64 / t as f64 } else { 0.0 };
        if sc > baik + 1e-9 {
            (baik, rl) = (sc, rs);
        }
        if sc == 1.0 {
            break;
        }
    }
    let mut k = Kumpul::default();
    let mut pn = None;
    let mut o = ds + (end - ds) % rl;
    while o + rl <= end {
        rekam(&mut k, &mut pn, u, o, yx);
        o += rl;
    }
    k.tutup();
    k.l
}

/// Entitas DXF: jenis dan pasangan (kode, isi), hanya bagian ENTITIES.
pub fn dxf_entitas(t: &str, mut f: impl FnMut(&str, &[(i64, &str)])) {
    let mut l = baris(t);
    let (mut di, mut ent, mut g) = (false, None::<&str>, vec![]);
    while let (Some(c), Some(v)) = (l.next(), l.next()) {
        let v = v.trim();
        let Some(c) = parse_int(c) else { continue };
        if c == 0 {
            if v == "SECTION" && ent.is_none() {
                continue;
            }
            if let Some(e) = ent.take() {
                f(e, &g);
                g.clear();
            }
            if v == "ENDSEC" {
                di = false;
            } else if di {
                ent = Some(v);
            }
        } else if c == 2 && v == "ENTITIES" && ent.is_none() {
            di = true;
        } else if ent.is_some() {
            g.push((c, v));
        }
    }
    if let Some(e) = ent {
        f(e, &g);
    }
}
pub fn dxf_angka(g: &[(i64, &str)], c: i64) -> f64 {
    g.iter().find(|x| x.0 == c).map_or(0.0, |x| js::number(x.1))
}

pub fn baca_dxf(u: &[u8]) -> Result<Vec<Ruas>, String> {
    let t = teks_utf8(u);
    if baris(&t).next().is_some_and(|l| l.contains("AutoCAD Binary DXF")) {
        return Err("DXF binary belum didukung; simpan sebagai DXF ASCII".into());
    }
    let mut o: Vec<Ruas> = vec![];
    let mut poli: Option<(Vec<P3>, bool)> = None;
    let mut tambah = |p: Vec<P3>| {
        if !p.is_empty() {
            o.push(Ruas { sn: None, p });
        }
    };
    dxf_entitas(&t, |e, g| {
        let q = |k: i64| [10, 20, 30].map(|c| dxf_angka(g, c + k));
        match e {
            "LINE" => tambah(vec![q(0), q(1)]),
            "POINT" => tambah(vec![q(0)]),
            "3DFACE" => {
                let mut p = vec![q(0), q(1), q(2), q(3)];
                if p[3] == p[2] {
                    p.pop();
                }
                p.push(p[0]);
                tambah(p);
            }
            "LWPOLYLINE" => {
                let z = dxf_angka(g, 38);
                let (mut p, mut cx) = (vec![], None);
                for (c, v) in g {
                    match c {
                        10 => cx = Some(js::number(v)),
                        20 => p.extend(cx.take().map(|x| [x, js::number(v), z])),
                        _ => {}
                    }
                }
                if dxf_angka(g, 70) as i64 & 1 == 1 && !p.is_empty() {
                    p.push(p[0]);
                }
                tambah(p);
            }
            "POLYLINE" => poli = Some((vec![], dxf_angka(g, 70) as i64 & 1 == 1)),
            "VERTEX" => {
                let fl = dxf_angka(g, 70) as i64;
                if let Some(p) = poli.as_mut().filter(|_| fl & 128 == 0 || fl & 64 != 0) {
                    p.0.push(q(0));
                }
            }
            "SEQEND" => {
                if let Some((mut p, tutup)) = poli.take() {
                    if tutup && !p.is_empty() {
                        p.push(p[0]);
                    }
                    tambah(p);
                }
            }
            _ => {}
        }
    });
    Ok(o)
}

/// `parseDelim`: pemisah dari baris pertama, tanda petik, sel kosong menjadi "".
pub fn tabel(t: &str) -> Vec<Vec<String>> {
    let t = t.strip_prefix('\u{feff}').unwrap_or(t);
    let awal = baris(t).next().unwrap_or("");
    let awal: String = awal.chars().take(4000).collect();
    let mut pisah = ',';
    let mut byk = 0;
    for d in [',', ';', '\t', '|'] {
        let n = awal.matches(d).count() + 1;
        if n > byk {
            (byk, pisah) = (n, d);
        }
    }
    let (mut o, mut r, mut c, mut petik) = (vec![], vec![], String::new(), false);
    let mut it = t.chars().peekable();
    let sel = |c: &mut String| std::mem::take(c).trim().to_string();
    while let Some(ch) = it.next() {
        if petik {
            if ch != '"' {
                c.push(ch);
            } else if it.peek() == Some(&'"') {
                it.next();
                c.push('"');
            } else {
                petik = false;
            }
        } else if ch == '"' {
            petik = true;
        } else if ch == pisah {
            r.push(sel(&mut c));
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' && it.peek() == Some(&'\n') {
                it.next();
            }
            r.push(sel(&mut c));
            o.push(std::mem::take(&mut r));
        } else {
            c.push(ch);
        }
    }
    if !c.is_empty() || !r.is_empty() {
        r.push(sel(&mut c));
        o.push(r);
    }
    o
}
/// Kolom yang isinya angka.
pub fn kolom_angka(r: &[String]) -> Vec<usize> {
    r.iter().enumerate().filter(|x| angka(x.1).is_some()).map(|x| x.0).collect()
}

pub fn baca_xyz(u: &[u8]) -> Result<Vec<Ruas>, String> {
    let b = tabel(&teks_utf8(u));
    let kosong = vec![];
    let h = b.first().unwrap_or(&kosong);
    let mut mulai = 1;
    let k = match (cari(h, TIMUR), cari(h, UTARA), cari(h, ELEV)) {
        (Some(x), Some(y), Some(z)) => vec![x, y, z],
        _ => {
            let n = kolom_angka(h);
            if n.len() >= 3 {
                mulai = 0;
                n
            } else {
                kolom_angka(b.get(1).unwrap_or(&kosong))
            }
        }
    };
    let &[x, y, z, ..] = &k[..] else { return Err("kolom X, Y, Z tidak ditemukan".into()) };
    let g = |r: &Vec<String>, i: usize| r.get(i).and_then(|v| angka(v));
    Ok(b.iter().skip(mulai).filter_map(|r| Some(Ruas { sn: None, p: vec![[g(r, x)?, g(r, y)?, g(r, z)?]] })).collect())
}

/// Menurut ekstensi: `.str`, `.dxf`, selain itu titik CSV / XYZ.
pub fn baca_garis(u: &[u8], nama: &str, yx: bool) -> Result<Vec<Ruas>, String> {
    match ekstensi(nama).as_str() {
        "str" => baca_str(u, yx),
        "dxf" => baca_dxf(u),
        _ => baca_xyz(u),
    }
}
