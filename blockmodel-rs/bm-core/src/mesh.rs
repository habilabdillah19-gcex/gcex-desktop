//! Permukaan dan wireframe segitiga: Leapfrog `.msh`, Surpac `.dtm` + `.str`, `.obj`, DXF 3DFACE / polyface
//! (`readMsh`, `readDtm`, `readObj`, `readDxfMesh`, `SA.readMeshes`).
use crate::berkas::{self, P3, dxf_angka, dxf_entitas, ekstensi, pangkal, teks_utf8};
use crate::js;
use crate::tin::js_hypot;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub nama: String,
    pub v: Vec<P3>,
    pub t: Vec<[u32; 3]>,
    /// segitiga DTM yang merujuk titik di luar file string, dibuang
    pub buang: usize,
}

/// Nama dan isi berkas.
pub type Berkas = (String, Vec<u8>);

fn cari(u: &[u8], pola: &[u8]) -> Option<usize> {
    u.windows(pola.len()).position(|w| w == pola)
}

pub fn baca_msh(u: &[u8], nama: &str) -> Result<Mesh, String> {
    let kepala = &u[..u.len().min(4096)];
    if !kepala.starts_with(b"%ARANZ") {
        return Err(format!("{nama}: bukan mesh Leapfrog (ARANZ)"));
    }
    let bi = cari(kepala, b"[binary]").ok_or_else(|| format!("{nama}: blok [binary] tidak ditemukan"))?;
    let ii = cari(kepala, b"[index]").map_or(0, |i| i + 7).min(bi);
    let daftar = String::from_utf8_lossy(&kepala[ii..bi]).into_owned();
    let rusak = || format!("{nama}: format biner mesh tidak dikenali");
    let mut o = bi + 8;
    let be = u.get(o..o + 2) == Some(&[0x00, 0xf0]);
    let f8 = |o: usize| u.get(o..o + 8).map(|b| { let b = b.try_into().unwrap(); if be { f64::from_be_bytes(b) } else { f64::from_le_bytes(b) } }).ok_or_else(rusak);
    let i4 = |o: usize| u.get(o..o + 4).map(|b| { let b = b.try_into().unwrap(); if be { i32::from_be_bytes(b) } else { i32::from_le_bytes(b) } }).ok_or_else(rusak);
    o += 4;
    if (f8(o)? - 1.23456789).abs() > 1e-6 {
        return Err(rusak());
    }
    o += 8;
    let (mut v, mut t): (Option<Vec<P3>>, Option<Vec<[i64; 3]>>) = (None, None);
    for l in daftar.split(';') {
        let a: Vec<&str> = l.split_whitespace().collect();
        let (nc, n) = match a[..] {
            [_, _, n] => (1, n),
            [_, _, c, n, ..] => (c.parse().map_err(|_| rusak())?, n),
            _ => continue,
        };
        let n: usize = n.parse().map_err(|_| rusak())?;
        let sz = if a[1].to_lowercase().starts_with("double") { 8 } else { 4 };
        let (nm, panjang) = (a[0].to_lowercase(), nc * n * sz);
        if o + panjang > u.len() {
            return Err(rusak());
        }
        if nm.starts_with("loc") && sz == 8 && nc == 3 {
            v = Some((0..n).map(|i| Ok([f8(o + i * 24)?, f8(o + i * 24 + 8)?, f8(o + i * 24 + 16)?])).collect::<Result<_, String>>()?);
        } else if nm.starts_with("tri") && nc == 3 {
            let g = |j: usize| if sz == 4 { i4(o + j * 4).map(i64::from) } else { f8(o + j * 8).map(|x| x as i64) };
            t = Some((0..n).map(|i| Ok([g(3 * i)?, g(3 * i + 1)?, g(3 * i + 2)?])).collect::<Result<_, String>>()?);
        }
        o += panjang;
    }
    let (Some(v), Some(mut t)) = (v, t) else { return Err(format!("{nama}: data Location / Tri tidak ditemukan")) };
    let nv = v.len() as i64;
    let (mn, mx) = t.iter().flatten().fold((i64::MAX, i64::MIN), |(a, b), &k| (a.min(k), b.max(k)));
    if mn >= 1 && mx == nv {
        t.iter_mut().flatten().for_each(|k| *k -= 1);
    } else if mx >= nv || mn < 0 {
        return Err(format!("{nama}: indeks segitiga di luar jumlah titik"));
    }
    Ok(Mesh { nama: pangkal(nama).into(), v, t: t.into_iter().map(|s| s.map(|k| k as u32)).collect(), buang: 0 })
}

/// Segitiga DTM biner, indeks titik mulai 0.
fn dtm_biner(u: &[u8]) -> Result<Vec<[usize; 3]>, String> {
    let nol = |mut o: usize| {
        while u.get(o) == Some(&0) {
            o += 1;
        }
        o
    };
    let end = |i: &usize| u[*i..].starts_with(b"END");
    // "END" penutup daftar titik batas; sesudahnya record objek 01 / trisolasi 02
    let awal = (1..u.len().saturating_sub(3)).find(|i| end(i) && u[i - 1] == 0 && matches!(u.get(nol(i + 3)), Some(1 | 2)));
    let Some(awal) = awal.or_else(|| (0..u.len().saturating_sub(3).min(4096)).find(end)) else { return Ok(vec![]) };
    let i4 = |o: usize| u.get(o..o + 4).map(|b| i32::from_be_bytes(b.try_into().unwrap()));
    let (mut o, mut t, mut tetangga, mut rs) = (nol(awal + 3), vec![], false, 0);
    while let Some(&jenis) = u.get(o) {
        match jenis {
            1 => o = nol(o + 9),
            2 => {
                let a = (o + 5).min(u.len());
                let p = u[a..].iter().take_while(|b| **b != 0).count();
                let s: String = String::from_utf8_lossy(&u[a..a + p]).to_lowercase().split_whitespace().collect();
                tetangga = s.contains("neighbours=yes");
                (o, rs) = (nol(a + p), 0);
            }
            3 => {
                if rs == 0 {
                    let id = i4(o + 1);
                    rs = [if tetangga { 33 } else { 21 }, 33, 21, 29, 25, 37, 41]
                        .into_iter()
                        .find(|c| match u.get(o + c) {
                            None | Some(255 | 1 | 2) => true,
                            Some(3) => i4(o + c + 1) == id.map(|x| x.wrapping_add(1)),
                            _ => false,
                        })
                        .ok_or("struktur record segitiga DTM biner tidak dikenali")?;
                }
                match [5, 9, 13].map(|k| i4(o + k)) {
                    [Some(a), Some(b), Some(c)] if a >= 1 && b >= 1 && c >= 1 => t.push([a, b, c].map(|k| k as usize - 1)),
                    _ => return Err(format!("indeks titik DTM biner tidak valid (record di byte {o})")),
                }
                o += rs;
            }
            0 | 255 => break,
            x => return Err(format!("record DTM biner tidak dikenali (tipe {x} di byte {o})")),
        }
    }
    Ok(t)
}

pub fn baca_dtm(u: &[u8], nama: &str, strs: &[Berkas], yx: bool) -> Result<Mesh, String> {
    let nl = u.iter().take(2000).position(|b| *b == 10).unwrap_or(u.len().min(2000));
    let kepala = String::from_utf8_lossy(&u[..nl]).into_owned();
    let rujuk = kepala.split(',').next().unwrap_or("").trim();
    let biner = u.iter().take(nl + 400).skip(nl + 1).any(|b| *b == 0);
    let mut t: Vec<[usize; 3]> = if biner {
        dtm_biner(u)?
    } else {
        String::from_utf8_lossy(u)
            .lines()
            .skip(1)
            .filter_map(|l| {
                let a: Vec<&str> = l.split(',').map(str::trim).collect();
                if a.len() < 4 || a[0].is_empty() || !a[0].bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                let k = [1, 2, 3].map(|i| js::number(a[i]));
                k.iter().all(|x| *x > 0.0).then(|| k.map(|x| x as usize - 1))
            })
            .collect()
    };
    if t.is_empty() {
        return Err(format!("{nama}: tidak ada segitiga di file DTM"));
    }
    let tanpa = |n: &str| n.strip_suffix(".str").unwrap_or(n).to_string();
    let low = tanpa(&rujuk.to_lowercase());
    let cocok = strs.iter().find(|s| !low.is_empty() && tanpa(s.0.to_lowercase().rsplit(['\\', '/']).next().unwrap()).ends_with(&low));
    let Some(s) = cocok.or(strs.first().filter(|_| low.is_empty() && strs.len() == 1)) else {
        let ada = if strs.is_empty() { String::new() } else { format!("; file yang dipilih ({}) bukan pasangannya", strs.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(", ")) };
        let n = if rujuk.is_empty() { "*.str" } else { rujuk };
        return Err(format!("{nama}: titik DTM ini tersimpan di file string \"{n}\"{ada}. Pilih file \"{n}\" bersama file .dtm ini (nama file jangan diubah)."));
    };
    let segs = berkas::baca_str(&s.1, yx)?;
    let p: Vec<P3> = segs.iter().flat_map(|g| g.p.iter().copied()).collect();
    // Surpac ikut menghitung record pemisah string: dua penomoran dicoba, dipilih yang konsisten
    let mut ps: Vec<Option<usize>> = vec![];
    let mut n = 0;
    for g in &segs {
        ps.extend((n..n + g.p.len()).map(Some));
        n += g.p.len();
        ps.push(None);
    }
    let polos = |k: usize| (k < p.len()).then_some(k);
    let pisah = |k: usize| ps.get(k).copied().flatten();
    let batas = t.len() / 200;
    let rusak = |f: &dyn Fn(usize) -> Option<usize>| t.iter().filter(|s| s.iter().any(|&k| f(k).is_none())).count();
    let (bp, bs) = (rusak(&polos), rusak(&pisah));
    let median = |f: &dyn Fn(usize) -> Option<usize>| {
        let mut l: Vec<f64> = t.iter().step_by((t.len() / 3000).max(1)).filter_map(|s| Some((p[f(s[0])?], p[f(s[1])?]))).map(|(a, b)| js_hypot(a[0] - b[0], a[1] - b[1])).collect();
        l.sort_by(f64::total_cmp);
        l.get(l.len() / 2).copied().unwrap_or(f64::INFINITY)
    };
    if bp > batas && bs > batas {
        let mx = t.iter().flatten().max().unwrap() + 1;
        return Err(format!("{nama}: DTM merujuk titik ke-{} tetapi {} hanya berisi {} titik ({} record termasuk pemisah string): file string tidak cocok.", js::ribuan(mx), s.0, js::ribuan(p.len()), js::ribuan(ps.len())));
    }
    let pakai_pisah = bs <= batas && (bp > batas || segs.len() > 1 && median(&pisah) < median(&polos));
    let n0 = t.len();
    let f: &dyn Fn(usize) -> Option<usize> = if pakai_pisah { &pisah } else { &polos };
    let t2: Vec<[u32; 3]> = t.drain(..).filter_map(|s| Some([f(s[0])? as u32, f(s[1])? as u32, f(s[2])? as u32])).collect();
    Ok(Mesh { nama: pangkal(nama).into(), buang: n0 - t2.len(), v: p, t: t2 })
}

pub fn baca_obj(u: &[u8], nama: &str) -> Result<Mesh, String> {
    let (mut v, mut t): (Vec<P3>, Vec<[u32; 3]>) = (vec![], vec![]);
    for l in teks_utf8(u).lines() {
        let a: Vec<&str> = l.split_whitespace().collect();
        if a.len() < 4 {
            continue;
        }
        if a[0] == "v" {
            v.push([1, 2, 3].map(|k| js::number(a[k])));
        } else if a[0] == "f" {
            let ix: Vec<i64> = a[1..].iter().filter_map(|s| s.split('/').next()?.parse::<i64>().ok()).map(|k| if k < 0 { v.len() as i64 + k } else { k - 1 }).collect();
            t.extend((1..ix.len().saturating_sub(1)).map(|j| [ix[0], ix[j], ix[j + 1]].map(|k| k as u32)));
        }
    }
    if t.is_empty() {
        return Err(format!("{nama}: tidak ada face di file OBJ"));
    }
    if t.iter().flatten().any(|&k| k as usize >= v.len()) {
        return Err(format!("{nama}: indeks segitiga di luar jumlah titik"));
    }
    Ok(Mesh { nama: pangkal(nama).into(), v, t, buang: 0 })
}

pub fn baca_dxf(u: &[u8], nama: &str) -> Result<Mesh, String> {
    let (mut v, mut t): (Vec<P3>, Vec<[u32; 3]>) = (vec![], vec![]);
    let mut no: HashMap<[u64; 3], u32> = HashMap::new();
    let mut id = |p: P3| {
        *no.entry(p.map(|x| (x + 0.0).to_bits())).or_insert_with(|| {
            v.push(p);
            v.len() as u32 - 1
        })
    };
    let mut poli: Option<Vec<u32>> = None;
    dxf_entitas(&teks_utf8(u), |e, g| {
        let q = |k: i64| [10, 20, 30].map(|c| dxf_angka(g, c + k));
        let fl = dxf_angka(g, 70) as i64;
        match (e, &mut poli) {
            ("3DFACE", _) => {
                let [a, b, c, d] = [0, 1, 2, 3].map(|k| id(q(k)));
                t.push([a, b, c]);
                if d != c && d != a {
                    t.push([a, c, d]);
                }
            }
            ("POLYLINE", p) => *p = (fl & 64 != 0).then(Vec::new),
            ("VERTEX", Some(p)) if fl & 128 != 0 && fl & 64 == 0 => {
                let ix: Vec<usize> = [71, 72, 73, 74].map(|c| dxf_angka(g, c).abs() as usize).into_iter().filter(|k| *k > 0).collect();
                for j in 1..ix.len().saturating_sub(1) {
                    if let (Some(&a), Some(&b), Some(&c)) = (p.get(ix[0] - 1), p.get(ix[j] - 1), p.get(ix[j + 1] - 1)) {
                        t.push([a, b, c]);
                    }
                }
            }
            ("VERTEX", Some(p)) => p.push(id(q(0))),
            ("SEQEND", p) => *p = None,
            _ => {}
        }
    });
    if t.is_empty() {
        return Err(format!("{nama}: tidak ada 3DFACE / polyface mesh di DXF"));
    }
    Ok(Mesh { nama: pangkal(nama).into(), v, t, buang: 0 })
}

/// Semua berkas yang dipilih sekaligus; `.str` hanya pasangan `.dtm`. Hasil kedua: berkas yang dilewati.
pub fn baca(f: &[Berkas], yx: bool) -> Result<(Vec<Mesh>, Vec<String>), String> {
    let strs: Vec<Berkas> = f.iter().filter(|x| ekstensi(&x.0) == "str").cloned().collect();
    let (mut o, mut lewat) = (vec![], vec![]);
    for (n, u) in f {
        match ekstensi(n).as_str() {
            "msh" => o.push(baca_msh(u, n)?),
            "dtm" => o.push(baca_dtm(u, n, &strs, yx)?),
            "obj" => o.push(baca_obj(u, n)?),
            "dxf" => o.push(baca_dxf(u, n)?),
            "str" => {}
            _ => lewat.push(format!("{n}: format tidak dikenali")),
        }
    }
    if o.is_empty() {
        return Err(if strs.is_empty() { format!("Tidak ada model terbaca. {}", lewat.join("; ")) } else { "File .str saja tidak membentuk solid: pilih juga file .dtm-nya.".into() });
    }
    Ok((o, lewat))
}
