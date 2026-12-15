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
}

/// Baca satu berkas `.str` / `.dxf` / `.txt` dengan pemeriksaan seperti versi HTML.
pub fn baca_permukaan(path: &Path) -> Result<Impor> {
    let nm = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let u = std::fs::read(path)?;
    let garis = str_read(&u, &nm)?;
    let (mut n, mut c) = (0usize, [0.0; 3]);
    for q in garis.iter().flatten() {
        n += 1;
        for k in 0..3 {
            c[k] += q[k];
        }
    }
    if n == 0 {
        bail!("tidak ada string ber-koordinat");
    }
    if n > MAKS_TITIK {
        bail!("terlalu rapat ({n} titik; batas {MAKS_TITIK}). Tipiskan dulu di versi HTML atau perangkat CAD");
    }
    Ok(Impor { nm, garis, n, pusat: [c[0] / n as f64, c[1] / n as f64, c[2] / n as f64] })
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
