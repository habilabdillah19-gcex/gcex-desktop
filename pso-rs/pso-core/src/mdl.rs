//! Pembaca block model Surpac `.mdl` (Version 4.0) + konversi ke tabel beraturan (`MDLSA.readMDL`, `mdlKeTabel`).
use crate::ekspor::fmt_fixed;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Atr {
    pub name: String,
    pub calc: bool,
    pub expr: String,
    pub ty: i32,
}

#[derive(Debug, Clone)]
pub struct Header {
    pub name: String,
    pub origin: [f64; 3],
    pub root: [f64; 3],
    pub extent: [f64; 3],
    pub rot: i32,
    pub attrs: Vec<Atr>,
    pub stored: Vec<Atr>,
    pub data: usize,
}

type R<T> = Result<T, String>;
fn tampil(b: u8) -> bool { (32..127).contains(&b) }
fn latin1(u: &[u8]) -> String { u.iter().map(|&b| b as char).collect() }
fn i32_at(u: &[u8], p: usize) -> R<i32> { u.get(p..p + 4).map(|b| i32::from_be_bytes(b.try_into().unwrap())).ok_or_else(|| "header terpotong".to_string()) }
fn u32_at(u: &[u8], p: usize) -> R<u32> { u.get(p..p + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap())).ok_or_else(|| "header terpotong".to_string()) }
fn f64_at(u: &[u8], p: usize) -> R<f64> { u.get(p..p + 8).map(|b| f64::from_be_bytes(b.try_into().unwrap())).ok_or_else(|| "header terpotong".to_string()) }
fn str_at(u: &[u8], p: usize) -> R<(String, usize)> {
    let mut e = p;
    while e < u.len() && u[e] != 0 { e += 1; }
    if e >= u.len() { return Err("header terpotong".into()); }
    Ok((latin1(&u[p..e]), e + 1))
}
fn desk(u: &[u8], q: usize) -> R<Option<(String, usize)>> {
    let mut e = q;
    while e < u.len() && e - q < 128 && tampil(u[e]) { e += 1; }
    if e >= u.len() { return Err("header terpotong".into()); }
    Ok(if e - q < 128 && u[e] == 0 { Some((latin1(&u[q..e]), e + 1)) } else { None })
}

#[derive(Clone, Copy, PartialEq)]
enum W { N(usize), S(usize), Ds, D4, D8 }
fn cands(ty: i32) -> Vec<W> {
    use W::*;
    match ty {
        1 => vec![N(5), N(9), N(4), N(8), N(13), D4, D8],
        2 | 4 | 5 => vec![N(9), N(8), N(13), N(5), N(17), D8, D4],
        3 => vec![S(1), S(0), S(5), S(9), Ds],
        _ => vec![N(9), N(5), S(1), N(8), N(4), N(13), N(17), S(0), S(5), D8, D4, Ds],
    }
}
fn known(ty: i32) -> bool { (1..=5).contains(&ty) }

fn baca(u: &[u8], langkah: &mut usize, p: usize, i: usize, na: usize) -> R<Option<(usize, Vec<Atr>)>> {
    *langkah += 1;
    if *langkah > 20000 { return Ok(None); }
    let l = u.len();
    if i == na {
        let q = p + 4;
        if q + 8 > l { return Err("header terpotong".into()); }
        return Ok(if (u32_at(u, q)? & 31) <= 24 { Some((p, vec![])) } else { None });
    }
    let mut e = p;
    while e < l && e - p < 96 && tampil(u[e]) { e += 1; }
    if e >= l { return Err("header terpotong".into()); }
    if e == p || e - p >= 96 || u[e] != 0 { return Ok(None); }
    let nm = latin1(&u[p..e]);
    let mut q = e + 1;
    if q + 12 > l { return Err("header terpotong".into()); }
    let calc = i32_at(u, q)?;
    if calc != 0 && calc != 1 { return Ok(None); }
    q += 8;
    if calc == 1 {
        let x = str_at(u, q)?;
        for k in 0..2 {
            if let Some((pp, mut a)) = baca(u, langkah, x.1 + k, i + 1, na)? {
                a.insert(0, Atr { name: nm, calc: true, expr: x.0, ty: 0 });
                return Ok(Some((pp, a)));
            }
        }
        if let Some(xd) = desk(u, x.1)? {
            if !xd.0.is_empty() {
                if let Some((pp, mut a)) = baca(u, langkah, xd.1, i + 1, na)? {
                    a.insert(0, Atr { name: nm, calc: true, expr: x.0, ty: 0 });
                    return Ok(Some((pp, a)));
                }
            }
        }
        return Ok(None);
    }
    if q + 28 > l { return Err("header terpotong".into()); }
    let ty = i32_at(u, q)?;
    q += 4;
    for w in cands(ty) {
        if matches!(w, W::Ds | W::D4 | W::D8) {
            let vq;
            if w == W::Ds { vq = str_at(u, q)?.1; } else {
                if q + 8 > l { return Err("header terpotong".into()); }
                vq = q + if w == W::D4 { 4 } else { 8 };
            }
            let Some(ds) = desk(u, vq)? else { continue };
            if ds.0.is_empty() { continue; }
            if let Some((pp, mut a)) = baca(u, langkah, ds.1, i + 1, na)? {
                let t = if known(ty) { ty } else if w == W::Ds { 3 } else if w == W::D4 { 1 } else { 2 };
                a.insert(0, Atr { name: nm, calc: false, expr: String::new(), ty: t });
                return Ok(Some((pp, a)));
            }
            continue;
        }
        let (nq, v0, ukuran4);
        match w {
            W::S(n) => { let d = str_at(u, q)?; nq = d.1 + n; v0 = nq - n; ukuran4 = false; }
            W::N(n) => { ukuran4 = n == 5 || n == 4; if ukuran4 { i32_at(u, q)?; } else { f64_at(u, q)?; } nq = q + n; v0 = q + if ukuran4 { 4 } else { 8 }; }
            _ => unreachable!(),
        }
        if nq > l { return Err("header terpotong".into()); }
        if (v0..nq).any(|z| tampil(u[z])) { continue; }
        if let Some((pp, mut a)) = baca(u, langkah, nq, i + 1, na)? {
            let t = if known(ty) { ty } else if matches!(w, W::S(_)) { 3 } else if ukuran4 { 1 } else { 2 };
            a.insert(0, Atr { name: nm, calc: false, expr: String::new(), ty: t });
            return Ok(Some((pp, a)));
        }
    }
    Ok(None)
}

pub fn parse_header(u: &[u8], nama_berkas: &str) -> R<Header> {
    if u.len() < 19 || latin1(&u[..19]) != "### Block Model ###" { return Err(format!("{nama_berkas}: bukan file block model Surpac (.mdl).")); }
    let nl1 = u.iter().position(|&b| b == 10).ok_or("header terpotong")? + 1;
    let nl2 = u[nl1..].iter().position(|&b| b == 10).ok_or("header terpotong")? + nl1 + 1;
    let ver = latin1(&u[20..nl2 - 1]);
    let versi_ok = { let t = ver.trim_start_matches(|c: char| c != 'V'); t.starts_with("Version") && t[7..].trim_start().starts_with('4') };
    if !versi_ok { return Err(format!("{nama_berkas}: versi {ver} belum didukung (yang didukung: Version 4.0).")); }
    let mut p = nl2;
    if u.get(p) == Some(&0) { p += 1; }
    let nm = str_at(u, p)?;
    p = nm.1 + 1;
    if p + 12 + 72 + 8 > u.len() { return Err("header terpotong".into()); }
    p += 12;
    let mut d = [0f64; 9];
    for (i, x) in d.iter_mut().enumerate() { *x = f64_at(u, p + i * 8)?; }
    p += 72;
    let (rot, na) = (i32_at(u, p)?, i32_at(u, p + 4)?);
    p += 8;
    if !(na > 0 && na < 500) { return Err(format!("Header .mdl tidak dikenali (jumlah atribut {na}).")); }
    if !(d[3] > 0.0 && d[4] > 0.0 && d[5] > 0.0 && d[6] > 0.0) { return Err("Header .mdl tidak dikenali (ukuran model).".into()); }
    let mut langkah = 0;
    let Some((pp, attrs)) = baca(u, &mut langkah, p, 0, na as usize)? else {
        return Err("Daftar atribut .mdl tidak bisa dipastikan. Kirim file .mdl ini ke admin GC-Ex.".into());
    };
    let stored = attrs.iter().filter(|a| !a.calc).cloned().collect();
    Ok(Header { name: nm.0.trim_end_matches(".mdl").trim_end_matches(".MDL").to_string(), origin: [d[0], d[1], d[2]], root: [d[3], d[4], d[5]], extent: [d[6], d[7], d[8]], rot, attrs, stored, data: pp + 4 })
}

#[derive(Debug, Clone)]
pub enum Kolom { Num(Vec<f32>), Kat(Vec<Option<String>>) }

#[derive(Debug, Clone)]
pub struct Mdl {
    pub n: usize,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub sx: Vec<f32>,
    pub sy: Vec<f32>,
    pub sz: Vec<f32>,
    /// Kolom numerik (urutan: tersimpan lalu kalkulasi).
    pub num: Vec<(String, Vec<f32>)>,
    pub cat: Vec<(String, Vec<Option<String>>)>,
    pub over: bool,
    pub warn: String,
    pub header: Header,
}

/// Baca isi `.mdl` (tanpa filter). `max_n` = batas blok yang disimpan.
pub fn baca_mdl(u: &[u8], nama_berkas: &str, max_n: usize) -> R<Mdl> {
    let h = parse_header(u, nama_berkas)?;
    let (o, rt) = (h.origin, h.root);
    let (mut lx, mut ly, mut lz) = ([0f64; 32], [0f64; 32], [0f64; 32]);
    for l in 0..32 { let sc = 2f64.powi(-(l as i32)); lx[l] = rt[0] * sc; ly[l] = rt[1] * sc; lz[l] = rt[2] * sc; }
    let st = &h.stored;
    let (is_c, is_i): (Vec<bool>, Vec<bool>) = (st.iter().map(|a| a.ty == 3).collect(), st.iter().map(|a| a.ty == 1).collect());
    let (mut x, mut y, mut z, mut lv_v) = (Vec::new(), Vec::new(), Vec::new(), Vec::<u8>::new());
    let mut val: Vec<Vec<f64>> = vec![Vec::new(); st.len()];
    let mut dict: HashMap<i32, String> = HashMap::new();
    let (mut p, l, mut n_over) = (h.data, u.len(), 0usize);
    let mut n = 0usize;
    'rec: while p + 8 <= l {
        let (hi, lo) = (u32_at(u, p)?, u32_at(u, p + 4)?);
        if u[p + 4] == 255 && u[p + 5] == 255 && hi >= 0xffffff00 { break; }
        let mut q = p + 8;
        let fl = hi & 0x3fff;
        let (lv, dg, ix) = ((fl & 31) as usize, fl >> 5, hi >> 14);
        let (mut px, mut py, mut pz) = (0.0, 0.0, 0.0);
        for ll in 1..=lv {
            let dd = if ll <= 3 { (dg >> (3 * (ll - 1))) & 7 } else if ll <= 9 { (ix >> (3 * (ll - 4))) & 7 } else { lo.checked_shr(3 * (ll as u32 - 10)).unwrap_or(0) & 7 };
            if dd & 4 != 0 { px += lx[ll]; }
            if dd & 2 != 0 { py += ly[ll]; }
            if dd & 1 != 0 { pz += lz[ll]; }
        }
        let (cx, cy, cz) = (o[0] + px + lx[lv] / 2.0, o[1] + py + ly[lv] / 2.0, o[2] + pz + lz[lv] / 2.0);
        let keep = n < max_n;
        let mut baris: Vec<f64> = Vec::with_capacity(st.len());
        for k in 0..st.len() {
            if is_c[k] {
                if q + 4 > l { break 'rec; }
                let mut c = i32::from_be_bytes(u[q..q + 4].try_into().unwrap());
                q += 4;
                if c < 0 {
                    let mut e = q;
                    while e < l && u[e] != 0 { e += 1; }
                    if e >= l { break 'rec; }
                    dict.insert(-c, latin1(&u[q..e]));
                    q = e + 1;
                    c = -c;
                }
                baris.push(c as f64);
            } else if is_i[k] {
                if q + 4 > l { break 'rec; }
                baris.push(i32::from_be_bytes(u[q..q + 4].try_into().unwrap()) as f64);
                q += 4;
            } else {
                if q + 8 > l { break 'rec; }
                baris.push(f64::from_be_bytes(u[q..q + 8].try_into().unwrap()));
                q += 8;
            }
        }
        p = q;
        if keep {
            x.push(cx); y.push(cy); z.push(cz); lv_v.push(lv as u8);
            for (k, v) in baris.into_iter().enumerate() { val[k].push(v); }
            n += 1;
        } else { n_over += 1; }
    }
    let sx: Vec<f32> = lv_v.iter().map(|&v| lx[v as usize] as f32).collect();
    let sy: Vec<f32> = lv_v.iter().map(|&v| ly[v as usize] as f32).collect();
    let sz: Vec<f32> = lv_v.iter().map(|&v| lz[v as usize] as f32).collect();
    let mut m = Mdl { n, x, y, z, sx, sy, sz, num: vec![], cat: vec![], over: n_over > 0, warn: String::new(), header: h.clone() };
    for (k, a) in st.iter().enumerate() {
        if is_c[k] {
            // kategori diurutkan menurut teks, seperti mkCat (urutan tak memengaruhi nilai tabel)
            let kol: Vec<Option<String>> = val[k].iter().map(|&c| dict.get(&(c as i32)).cloned()).collect();
            m.cat.push((a.name.clone(), kol));
        } else {
            m.num.push((a.name.clone(), val[k].iter().map(|&v| v as f32).collect()));
        }
    }
    for a in h.attrs.iter().filter(|a| a.calc) {
        if let Ok(f) = crate::mdlexpr::kompilasi(&a.expr, &h.attrs) {
            let mut hasil: Vec<crate::mdlexpr::Nilai> = Vec::with_capacity(n);
            for j in 0..n {
                let ambil = |nm: &str| -> crate::mdlexpr::Nilai {
                    if let Some(c) = m.num.iter().find(|c| c.0 == nm) { crate::mdlexpr::Nilai::N(c.1[j] as f64) }
                    else if let Some(c) = m.cat.iter().find(|c| c.0 == nm) { c.1[j].clone().map_or(crate::mdlexpr::Nilai::Nul, crate::mdlexpr::Nilai::S) }
                    else { crate::mdlexpr::Nilai::Nul }
                };
                hasil.push(f.eval(&ambil));
            }
            if hasil.iter().all(|v| matches!(v, crate::mdlexpr::Nilai::N(_))) {
                m.num.push((a.name.clone(), hasil.iter().map(|v| if let crate::mdlexpr::Nilai::N(x) = v { *x as f32 } else { 0.0 }).collect()));
            } else {
                m.cat.push((a.name.clone(), hasil.iter().map(|v| match v { crate::mdlexpr::Nilai::Nul => None, v => Some(v.ke_teks()) }).collect()));
            }
        }
    }
    if h.rot != 0 { m.warn = "Model .mdl ini memakai rotasi; rotasi dari file .mdl belum dibaca (posisi blok belum diputar). Sementara: ekspor model dari Surpac ke CSV lalu import CSV dengan isian Rotasi model.".into(); }
    if n == 0 { return Err(format!("Tidak ada blok yang lolos filter (tanpa filter). Dari {} blok: 0 di luar RL, 0 di luar pit, 0 di atas topografi.", n + n_over)); }
    Ok(m)
}

pub struct TabelMdl { pub teks: String, pub n: usize, pub n_sumber: usize, pub blok: [f64; 3], pub sub: bool, pub atribut: Vec<String>, pub besar: usize, pub warn: String }

fn js_round(x: f64) -> f64 { (x + 0.5).floor() }
fn fm(v: f64) -> String {
    if !v.is_finite() { return String::new(); }
    let t: f64 = fmt_fixed(v, 5).parse().unwrap();
    if t == 0.0 { "0".into() } else { format!("{t}") }
}

/// `mdlKeTabel`: tabel CSV beraturan (x,y,z pusat blok + atribut numerik).
pub fn mdl_ke_tabel(u: &[u8], nama_berkas: &str, mdl_maks: usize) -> Result<TabelMdl, String> {
    let m = baca_mdl(u, nama_berkas, mdl_maks)?;
    if m.over { return Err(format!("Model {nama_berkas} memuat lebih dari {} blok. Potong dulu (filter RL / pit / topografi) di GC-Ex atau Surpac, atau ekspor ke CSV dengan ukuran blok lebih besar.", mdl_maks)); }
    let n = m.n;
    let nama: Vec<String> = m.num.iter().map(|c| c.0.clone()).collect();
    let r4 = |v: f64| js_round(v * 1e4) / 1e4;
    let mut kt: Vec<([f64; 3], usize)> = Vec::new();
    for i in 0..n {
        let k = [r4(m.sx[i] as f64), r4(m.sy[i] as f64), r4(m.sz[i] as f64)];
        match kt.iter_mut().find(|e| e.0 == k) { Some(e) => e.1 += 1, None => kt.push((k, 1)) }
    }
    let vol = |k: &[f64; 3]| ((1.0 * k[0]) * k[1]) * k[2];
    let mut ord: Vec<usize> = (0..kt.len()).collect();
    ord.sort_by(|&a, &b| (kt[b].1 as f64 * vol(&kt[b].0)).partial_cmp(&(kt[a].1 as f64 * vol(&kt[a].0))).unwrap_or(std::cmp::Ordering::Equal));
    let [bx, by, bz] = kt[ord[0]].0;
    let mut baris: Vec<String> = Vec::new();
    let mut besar = 0usize;
    let hdr = |a: &str| -> String { a.to_string() };
    let _ = hdr;
    if kt.len() == 1 {
        for i in 0..n {
            let mut r = format!("{},{},{}", fmt_fixed(m.x[i], 3), fmt_fixed(m.y[i], 3), fmt_fixed(m.z[i], 3));
            for c in &m.num { r += &format!(",{}", fm(c.1[i] as f64)); }
            baris.push(r);
        }
    } else {
        let (o, e) = (m.header.origin, m.header.extent);
        let ni = (e[0] / bx).ceil() as i64 + 2;
        let nj = (e[1] / by).ceil() as i64 + 2;
        let na = nama.len();
        let vb = bx * by * bz;
        let mut idx: HashMap<i64, usize> = HashMap::new();
        let mut acc: Vec<(i64, f64, Vec<f64>)> = Vec::new();
        let mut isi = |i: i64, j: i64, k: i64, w: f64, i0: usize, idx: &mut HashMap<i64, usize>, acc: &mut Vec<(i64, f64, Vec<f64>)>| {
            let key = i + ni * (j + nj * k);
            let ix = *idx.entry(key).or_insert_with(|| { acc.push((key, 0.0, vec![0.0; na])); acc.len() - 1 });
            acc[ix].1 += w;
            for a in 0..na { let v = m.num[a].1[i0] as f64; acc[ix].2[a] += (if v.is_finite() { v } else { 0.0 }) * w; }
        };
        for i in 0..n {
            let (sx, sy, sz) = (m.sx[i] as f64, m.sy[i] as f64, m.sz[i] as f64);
            if sx > bx * 1.0001 || sy > by * 1.0001 || sz > bz * 1.0001 {
                let i1 = ((m.x[i] - sx / 2.0 - o[0]) / bx + 1e-6).floor() as i64;
                let i2 = ((m.x[i] + sx / 2.0 - o[0]) / bx - 1e-6).ceil() as i64 - 1;
                let j1 = ((m.y[i] - sy / 2.0 - o[1]) / by + 1e-6).floor() as i64;
                let j2 = ((m.y[i] + sy / 2.0 - o[1]) / by - 1e-6).ceil() as i64 - 1;
                let k1 = ((m.z[i] - sz / 2.0 - o[2]) / bz + 1e-6).floor() as i64;
                let k2 = ((m.z[i] + sz / 2.0 - o[2]) / bz - 1e-6).ceil() as i64 - 1;
                if (i2 - i1 + 1) * (j2 - j1 + 1) * (k2 - k1 + 1) > 512 { besar += 1; continue; }
                for k in k1..=k2 { for j in j1..=j2 { for ii in i1..=i2 { isi(ii, j, k, vb, i, &mut idx, &mut acc); } } }
            } else {
                isi(((m.x[i] - o[0]) / bx).floor() as i64, ((m.y[i] - o[1]) / by).floor() as i64, ((m.z[i] - o[2]) / bz).floor() as i64, sx * sy * sz, i, &mut idx, &mut acc);
            }
        }
        for (key, w, v) in &acc {
            let (ii, jj, kk) = (key.rem_euclid(ni), (key.div_euclid(ni)).rem_euclid(nj), key.div_euclid(ni * nj));
            let mut r = format!("{},{},{}", fmt_fixed(o[0] + (ii as f64 + 0.5) * bx, 3), fmt_fixed(o[1] + (jj as f64 + 0.5) * by, 3), fmt_fixed(o[2] + (kk as f64 + 0.5) * bz, 3));
            for a in 0..na { r += &format!(",{}", fm(v[a] / w)); }
            baris.push(r);
        }
    }
    let teks = format!("{}\n{}\n", ["x".to_string(), "y".into(), "z".into()].into_iter().chain(nama.iter().cloned()).collect::<Vec<_>>().join(","), baris.join("\n"));
    Ok(TabelMdl { teks, n: baris.len(), n_sumber: n, blok: [bx, by, bz], sub: kt.len() > 1, atribut: nama, besar, warn: m.warn })
}
