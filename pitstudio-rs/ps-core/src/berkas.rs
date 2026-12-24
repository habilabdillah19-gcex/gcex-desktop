//! Pembaca berkas string Surpac `.str` (teks & biner) dan `.dxf` — port Pit Studio HTML 0.1.39.
//!
//! * [`baca_str`]       = `strRead` (a1_core: `topoBin` lalu `topoParse`): segmen titik `[x, y, z]`, nomor string dibuang
//!   (cukup untuk topografi). Segmen baru hanya di record nomor 0.
//! * [`baca_str_rinci`] = `strReadRinci` (a109): nomor string dan deskripsi D1…Dn ikut disimpan (desain bulanan: string 8 =
//!   batas desain). Segmen baru di record nomor 0 ATAU saat nomor string berganti.
//! * [`baca_garis`]     = `readFileL`: [`baca_str`] + saringan titik wajar + pesan galat yang sama.
//!
//! Konversi angka meniru JavaScript (`Number(s)` / `parseInt(s,10)`) agar hasilnya identik dengan HTML.

/// Satu string Surpac dengan nomor dan deskripsi per titik.
#[derive(Debug, Clone, PartialEq)]
pub struct StringSurpac {
    pub sn: i64,
    pub p: Vec<[f64; 3]>,
    /// deskripsi per titik (D1, D2, …; kolom kosong di ujung dibuang)
    pub d: Vec<Vec<String>>,
}

/// `Number(s)` JavaScript untuk teks satu kolom.
pub fn js_number(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let lo = t.to_ascii_lowercase();
    if let Some(h) = lo.strip_prefix("0x") {
        return i64::from_str_radix(h, 16).map_or(f64::NAN, |v| v as f64);
    }
    if lo.contains("inf") || lo.contains("nan") || t.contains('_') {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// `parseInt(s, 10)` JavaScript: bilangan bulat di awal teks; `None` = NaN.
pub fn js_parse_int(s: &str) -> Option<i64> {
    let t = s.trim_start();
    let (neg, r) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let dig: String = r.chars().take_while(|c| c.is_ascii_digit()).collect();
    if dig.is_empty() {
        return None;
    }
    let v: i64 = dig.parse().unwrap_or(i64::MAX);
    Some(if neg { -v } else { v })
}

/// `TextDecoder('utf-8')`: urutan rusak → U+FFFD, BOM di awal dibuang.
fn utf8(buf: &[u8]) -> String {
    let s = String::from_utf8_lossy(buf);
    s.strip_prefix('\u{feff}').map_or_else(|| s.to_string(), |t| t.to_string())
}

/// `TextDecoder('latin1')` di browser = windows-1252.
pub(crate) fn cp1252(b: u8) -> char {
    const T: [u16; 32] = [
        0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C,
        0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
    ];
    if (0x80..0xA0).contains(&b) { char::from_u32(T[(b - 0x80) as usize] as u32).unwrap_or('\u{fffd}') } else { b as char }
}

fn baris(teks: &str) -> Vec<&str> {
    // /\r?\n/
    teks.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect()
}

/// DXF: LWPOLYLINE / POLYLINE (+VERTEX) / LINE / POINT → segmen titik (cabang DXF `topoParse`).
fn dxf(teks: &str) -> Vec<Vec<[f64; 3]>> {
    let t: Vec<&str> = baris(teks).into_iter().map(|s| s.trim()).collect();
    let (mut l, mut cur): (Vec<Vec<[f64; 3]>>, Vec<[f64; 3]>) = (Vec::new(), Vec::new());
    let (mut ent, mut el, mut inv): (String, f64, bool) = (String::new(), 0.0, false);
    let mut pt: Option<[f64; 3]> = None;
    let flush = |l: &mut Vec<Vec<[f64; 3]>>, cur: &mut Vec<[f64; 3]>| {
        if !cur.is_empty() {
            l.push(std::mem::take(cur));
        }
    };
    let mut i = 0;
    while i + 1 < t.len() {
        let (c, v) = (t[i], t[i + 1]);
        i += 2;
        if c == "0" {
            if let Some(q) = pt.take() {
                cur.push(q);
            }
            if matches!(v, "LWPOLYLINE" | "POLYLINE" | "LINE" | "POINT") {
                flush(&mut l, &mut cur);
                ent = v.to_string();
                el = 0.0;
                inv = false;
            } else if v == "VERTEX" {
                inv = true;
            } else if (v == "SEQEND" || ent == "LWPOLYLINE" || ent == "LINE" || ent == "POINT") && (ent != "POLYLINE" || v == "SEQEND") {
                flush(&mut l, &mut cur);
                ent = if v == "SEQEND" {
                    String::new()
                } else if ent == "POLYLINE" {
                    ent
                } else {
                    String::new()
                };
            }
            continue;
        }
        if ent.is_empty() {
            continue;
        }
        if c == "38" {
            el = js_number(v);
        }
        // kepala POLYLINE (10/20/30) hanya titik semu + elevasi, bukan vertex
        if ent == "POLYLINE" && !inv {
            if c == "30" {
                let z = js_number(v);
                el = if z.is_nan() { 0.0 } else { z };
            }
            continue;
        }
        if c == "10" || c == "11" {
            if let Some(q) = pt.take() {
                cur.push(q);
            }
            pt = Some([js_number(v), 0.0, el]);
        }
        if c == "20" || c == "21" {
            if let Some(q) = pt.as_mut() {
                q[1] = js_number(v);
            }
        }
        if c == "30" || c == "31" {
            if let Some(q) = pt.as_mut() {
                let z = js_number(v);
                q[2] = if z.is_nan() || z == 0.0 { el } else { z };
            }
        }
    }
    if let Some(q) = pt {
        cur.push(q);
    }
    flush(&mut l, &mut cur);
    l
}

/// 3DFACE → cincin segitiga / segi empat tertutup (a52): DXF permukaan hasil ekspor Pit Studio / Surpac sebagai topografi.
fn wajah(teks: &str) -> Vec<Vec<[f64; 3]>> {
    let t = baris(teks);
    let mut l = Vec::new();
    if !t.iter().skip(1).any(|s| s.trim() == "3DFACE") {
        return l;
    }
    let mut f: Option<[Option<[f64; 3]>; 4]> = None;
    let mut taruh = |f: &mut Option<[Option<[f64; 3]>; 4]>| {
        let Some(f) = f.take() else { return };
        let mut p: Vec<[f64; 3]> = f.into_iter().flatten().filter(|q| q.iter().all(|v| v.is_finite())).collect();
        if p.len() < 3 {
            return;
        }
        if p.len() == 4 && crate::tin::js_hypot3(p[3][0] - p[2][0], p[3][1] - p[2][1], p[3][2] - p[2][2]) < 1e-6 {
            p.pop();
        }
        p.push(p[0]);
        l.push(p);
    };
    for q in t.chunks_exact(2) {
        let (c, v) = (q[0].trim(), q[1].trim());
        if c == "0" {
            taruh(&mut f);
            if v == "3DFACE" {
                f = Some([Some([f64::NAN; 3]), Some([f64::NAN; 3]), Some([f64::NAN; 3]), None]);
            }
            continue;
        }
        let (Some(f), Ok(c)) = (&mut f, c.parse::<usize>()) else { continue };
        if (10..40).contains(&c) && c % 10 < 4 {
            f[c % 10].get_or_insert([f64::NAN; 3])[c / 10 - 1] = js_number(v);
        }
    }
    taruh(&mut f);
    l
}

fn adalah_dxf(nama: &str, teks: &str) -> bool {
    if nama.to_ascii_lowercase().ends_with(".dxf") {
        return true;
    }
    // /^\s*0\s*[\r\n]+\s*SECTION/i
    let s = teks.trim_start();
    let Some(r) = s.strip_prefix('0') else { return false };
    let r = r.trim_start_matches([' ', '\t', '\u{b}', '\u{c}']);
    if !r.starts_with(['\r', '\n']) {
        return false;
    }
    r.trim_start().to_ascii_uppercase().starts_with("SECTION")
}

/// `topoParse`: teks Surpac (`sn, Y, X, Z, …`) atau DXF.
fn parse_teks(teks: &str, nama: &str) -> Vec<Vec<[f64; 3]>> {
    if adalah_dxf(nama, teks) {
        let mut l = dxf(teks);
        l.extend(wajah(teks));
        return l;
    }
    let (mut l, mut cur): (Vec<Vec<[f64; 3]>>, Vec<[f64; 3]>) = (Vec::new(), Vec::new());
    for s in baris(teks).into_iter().skip(2) {
        let f: Vec<&str> = s.split(',').collect();
        if f.len() < 4 {
            continue;
        }
        let id = js_number(f[0]);
        if id == 0.0 || id.is_nan() {
            if !cur.is_empty() {
                l.push(std::mem::take(&mut cur));
            }
            continue;
        }
        let (y, x, z) = (js_number(f[1]), js_number(f[2]), js_number(f[3]));
        if x.is_finite() && y.is_finite() && z.is_finite() {
            cur.push([x, y, z]);
        }
    }
    if !cur.is_empty() {
        l.push(cur);
    }
    l
}

/// Satu record biner: (nomor string, [Y, X, Z], awal & akhir teks deskripsi, panjang record).
struct Rec {
    sn: i32,
    v: [f64; 3],
    t0: usize,
    t1: usize,
    n: usize,
}

fn rec(u: &[u8], p: usize, le: bool) -> Option<Rec> {
    if p + 29 > u.len() {
        return None;
    }
    let i32_ = |a: usize| {
        let b: [u8; 4] = u[a..a + 4].try_into().unwrap();
        if le { i32::from_le_bytes(b) } else { i32::from_be_bytes(b) }
    };
    let f64_ = |a: usize| {
        let b: [u8; 8] = u[a..a + 8].try_into().unwrap();
        if le { f64::from_le_bytes(b) } else { f64::from_be_bytes(b) }
    };
    let sn = i32_(p);
    if sn < 0 || sn as f64 > 1e7 {
        return None;
    }
    let v = [f64_(p + 4), f64_(p + 12), f64_(p + 20)];
    for q in v {
        if !q.is_finite() || q.abs() > 1e9 || (q != 0.0 && q.abs() < 1e-6) {
            return None;
        }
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
    Some(Rec { sn, v, t0: p + 28, t1: e, n: e - p + 1 })
}

/// Deteksi `.str` biner (seperti `topoBin`): `None` = bukan biner; `Some(None)` = tampak biner tetapi tidak dikenali;
/// `Some(Some((awal, little_endian)))` = siap dibaca.
fn deteksi_biner(u: &[u8]) -> Option<Option<(usize, bool)>> {
    let (mut nl, mut h) = (0, 0);
    while h < u.len() && nl < 2 {
        if u[h] == 10 {
            nl += 1;
        }
        h += 1;
    }
    if nl < 2 {
        return None;
    }
    let nol = u[h..u.len().min(h + 400)].iter().filter(|&&b| b == 0).count();
    if nol < 20 {
        return None;
    }
    let mut best: Option<(usize, bool, usize)> = None;
    for le in [false, true] {
        for s in h..h + 16 {
            let (mut p, mut n) = (s, 0usize);
            while n < 3000 {
                let Some(r) = rec(u, p, le) else { break };
                n += 1;
                p += r.n;
            }
            if best.is_none_or(|b| n > b.2) {
                best = Some((s, le, n));
            }
        }
    }
    match best {
        Some((s, le, n)) if n >= 2 => Some(Some((s, le))),
        _ => Some(None),
    }
}

/// `strRead`: `.str` biner / teks Surpac, atau `.dxf`. Galat bila tampak biner tetapi formatnya tidak dikenali.
pub fn baca_str(buf: &[u8], nama: &str) -> Result<Vec<Vec<[f64; 3]>>, String> {
    match deteksi_biner(buf) {
        Some(None) => Err("format .str biner tidak dikenali".into()),
        Some(Some((s, le))) => {
            let (mut l, mut cur) = (Vec::new(), Vec::new());
            let mut p = s;
            while let Some(r) = rec(buf, p, le) {
                p += r.n;
                if r.sn == 0 {
                    if !cur.is_empty() {
                        l.push(std::mem::take(&mut cur));
                    }
                } else {
                    cur.push([r.v[1], r.v[0], r.v[2]]);
                }
            }
            if !cur.is_empty() {
                l.push(cur);
            }
            Ok(l)
        }
        None => Ok(parse_teks(&utf8(buf), nama)),
    }
}

fn rapikan_desk(mut d: Vec<String>, buang_depan_kosong: bool) -> Vec<String> {
    while d.last().is_some_and(|s| s.is_empty()) {
        d.pop();
    }
    if buang_depan_kosong && d.first().is_some_and(|s| s.is_empty()) {
        d.remove(0);
    }
    d
}

/// `strReadRinci`: nomor string + deskripsi, teks maupun biner (record panjang berubah-ubah). DXF: sn = 1.
pub fn baca_str_rinci(buf: &[u8], nama: &str) -> Result<Vec<StringSurpac>, String> {
    if nama.to_ascii_lowercase().ends_with(".dxf") {
        return Ok(baca_str(buf, nama)?.into_iter().map(|p| StringSurpac { sn: 1, d: vec![Vec::new(); p.len()], p }).collect());
    }
    let mut out: Vec<StringSurpac> = Vec::new();
    let mut cur: Option<StringSurpac> = None;
    let tutup = |out: &mut Vec<StringSurpac>, cur: &mut Option<StringSurpac>| {
        if let Some(c) = cur.take() {
            if !c.p.is_empty() {
                out.push(c);
            }
        }
    };
    if let Some(Some((s, le))) = deteksi_biner(buf) {
        let mut p = s;
        while let Some(r) = rec(buf, p, le) {
            p += r.n;
            if r.sn == 0 {
                tutup(&mut out, &mut cur);
                continue;
            }
            let sn = r.sn as i64;
            if cur.as_ref().is_some_and(|c| c.sn != sn) {
                tutup(&mut out, &mut cur);
            }
            // TextDecoder('latin1') = windows-1252 pada browser; deskripsi Surpac praktis ASCII
            let t: String = buf[r.t0..r.t1].iter().map(|&b| cp1252(b)).collect();
            let d = if t.is_empty() { Vec::new() } else { t.split(',').map(|x| x.trim().to_string()).collect() };
            let c = cur.get_or_insert_with(|| StringSurpac { sn, p: Vec::new(), d: Vec::new() });
            c.p.push([r.v[1], r.v[0], r.v[2]]);
            c.d.push(rapikan_desk(d, true));
        }
        tutup(&mut out, &mut cur);
        return Ok(out);
    }
    let teks = utf8(buf);
    for s in baris(&teks).into_iter().skip(2) {
        let f: Vec<&str> = s.split(',').collect();
        if f.len() < 4 {
            continue;
        }
        let Some(sn) = js_parse_int(f[0]) else { continue };
        if sn < 0 {
            continue;
        }
        if sn == 0 {
            tutup(&mut out, &mut cur);
            continue;
        }
        let (y, x, z) = (js_number(f[1]), js_number(f[2]), js_number(f[3]));
        if !(x.is_finite() && y.is_finite() && z.is_finite()) {
            continue;
        }
        let d = rapikan_desk(f[4..].iter().map(|v| v.trim().to_string()).collect(), false);
        if cur.as_ref().is_some_and(|c| c.sn != sn) {
            tutup(&mut out, &mut cur);
        }
        let c = cur.get_or_insert_with(|| StringSurpac { sn, p: Vec::new(), d: Vec::new() });
        c.p.push([x, y, z]);
        c.d.push(d);
    }
    tutup(&mut out, &mut cur);
    Ok(out)
}

/// `ptWajar`: angka berhingga, |E|, |N| ≤ 100 juta m, |RL| ≤ 1 juta m.
pub fn titik_wajar(p: &[f64; 3]) -> bool {
    p.iter().all(|v| v.is_finite()) && p[0].abs() <= 1e8 && p[1].abs() <= 1e8 && p[2].abs() <= 1e6
}

/// `readFileL`: string berkoordinat wajar + jumlah titik tidak wajar yang dilewati (untuk peringatan).
pub fn baca_garis(buf: &[u8], nama: &str) -> Result<(Vec<Vec<[f64; 3]>>, usize), String> {
    let mut bad = 0;
    let l: Vec<Vec<[f64; 3]>> = baca_str(buf, nama)?
        .into_iter()
        .map(|l| {
            l.into_iter()
                .filter(|p| {
                    let ok = titik_wajar(p);
                    if !ok && p.iter().all(|v| v.is_finite()) {
                        bad += 1;
                    }
                    ok
                })
                .collect::<Vec<_>>()
        })
        .filter(|l| !l.is_empty())
        .collect();
    if l.is_empty() {
        return Err(if bad > 0 {
            format!("{bad} titik berkoordinat tidak wajar (di luar ±100 juta m) dan tidak ada titik lain — periksa urutan kolom / satuan")
        } else {
            "tidak ada string berkoordinat".into()
        });
    }
    Ok((l, bad))
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn angka_js() {
        assert_eq!(js_number(" 12.5 "), 12.5);
        assert_eq!(js_number(""), 0.0);
        assert!(js_number("abc").is_nan() && js_number("inf").is_nan() && js_number("NaN").is_nan());
        assert_eq!(js_number("1e3"), 1000.0);
        assert_eq!(js_parse_int(" 8abc"), Some(8));
        assert_eq!(js_parse_int("1.9"), Some(1));
        assert_eq!(js_parse_int("x"), None);
    }

    #[test]
    fn teks_dan_rinci() {
        let t = b"nama,01-Dec-26,,\r\n0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000\r\n1, 100, 200, 10, crest, B1\r\n1, 101, 201, 11\r\n8, 102, 202, 12, batas,\r\n0, 0, 0, 0,\r\n0, 0, 0, 0, END\r\n";
        let l = baca_str(t, "a.str").unwrap();
        assert_eq!(l, vec![vec![[200.0, 100.0, 10.0], [201.0, 101.0, 11.0], [202.0, 102.0, 12.0]]]);
        let r = baca_str_rinci(t, "a.str").unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!((r[0].sn, r[0].p.len(), r[0].d[0].clone()), (1, 2, vec!["crest".to_string(), "B1".to_string()]));
        assert_eq!((r[1].sn, r[1].d[0].clone()), (8, vec!["batas".to_string()]));
    }
}
