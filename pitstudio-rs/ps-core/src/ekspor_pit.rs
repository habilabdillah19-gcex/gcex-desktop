//! Ekspor hasil desain pit — port persis Pit Studio HTML 0.1.39: `a7_out.js` (`cutPieces`, tombol .csv volume, `dxfHead`)
//! + `a51_xclose.js` (string tertutup: `xcRing`, `xcTopoPath`, `xcStrings`, tombol .str / .dxf) + pembungkus `cutPieces`
//! a15 (string jalan luar `xr` tidak dipotong — belum ada di native) dan a21 (`hookTrim`), serta `dayOf` (a9_ramp.js,
//! garis potong topografi; penghalusan a16 diberikan pemanggil). Teks keluaran identik byte demi byte dengan HTML.

use crate::clipper::{self, ClipType, IntPoint};
use crate::desain::Str;
use crate::desain::klip::{Kl, Sudut, c_area, c_clean, hypot};
use crate::js::{r_fixed, to_fixed};
use crate::permukaan_pit::{BarisVolume, densify};
use crate::tin_pit::{Grid, grid_z};
use indexmap::IndexMap;
use std::collections::{HashMap, HashSet};

/// Lingkungan ekspor: topografi (`topoZ`, `None` = tidak ada topografi aktif) dan opsi jendela Ekspor.
pub struct Lingkungan<'a> {
    pub topo_z: Option<&'a dyn Fn(f64, f64) -> f64>,
    /// "Potong string di topografi" (`#xcut`, bawaan menyala)
    pub potong: bool,
    /// "Tutup string" (`#xclose`, bawaan menyala)
    pub tutup: bool,
    /// a21 `hookTrim` aktif (flag uji HTML `__NOHOOK` mematikan)
    pub kait: bool,
}

impl Lingkungan<'_> {
    fn tz(&self, x: f64, y: f64) -> f64 {
        self.topo_z.map_or(f64::NAN, |f| f(x, y))
    }
}

/// String keluaran `xcStrings`.
#[derive(Clone, Debug, PartialEq)]
pub struct StrX {
    pub t: String,
    pub z: f64,
    pub pts: Vec<[f64; 3]>,
    pub closed: bool,
}

/// Potongan `cutPieces`: `utuh` = JS mengembalikan `[s.pts]` (objek asal, dipakai uji identitas `pcs[0]===s.pts`).
pub struct Potongan {
    pub pcs: Vec<Vec<[f64; 3]>>,
    pub utuh: bool,
}

/// `cutPieces(s, force)` dasar (a7) → a15 → a21.
pub fn cut_pieces(s: &Str, force: bool, lk: &Lingkungan) -> Potongan {
    let ada_topo = lk.topo_z.is_some();
    // jalan luar (a15 `s.xr`) sengaja di atas / di bawah tanah: selalu utuh
    let xr = matches!(s.t.as_str(), "xroad" | "xcut" | "xfill");
    if xr || !(force || lk.potong) || !ada_topo {
        return Potongan { pcs: vec![s.pts.clone()], utuh: true };
    }
    let d = densify(&s.pts, 1.0);
    let mut o: Vec<(usize, Vec<[f64; 3]>)> = Vec::new(); // (indeks awal di d, potongan)
    let mut cur: Vec<[f64; 3]> = Vec::new();
    let mut c0 = 0;
    for (i, p) in d.iter().enumerate() {
        let tz = lk.tz(p[0], p[1]);
        if !tz.is_finite() || p[2] <= tz + 0.05 {
            if cur.is_empty() {
                c0 = i;
            }
            cur.push(*p);
        } else {
            if cur.len() > 1 {
                o.push((c0, std::mem::take(&mut cur)));
            }
            cur.clear();
        }
    }
    if cur.len() > 1 {
        o.push((c0, cur));
    }
    if o.len() > 1 && s.pts.len() > 3 {
        let a = o[0].1[0];
        let last = o.last().unwrap();
        let b = last.1[last.1.len() - 1];
        // `d[0]===o[0][0]`: potongan pertama dimulai di titik pertama
        if hypot(a[0] - b[0], a[1] - b[1]) < 1.01 && o[0].0 == 0 {
            let (_, mut tail) = o.pop().unwrap();
            tail.extend_from_slice(&o[0].1);
            o[0].1 = tail;
        }
    }
    let mut pcs: Vec<Vec<[f64; 3]>> = o.into_iter().map(|x| x.1).collect();
    // a21: kait kecil di ujung potongan dibuang
    if lk.kait && !pcs.is_empty() {
        let n = s.pts.len();
        let closed = n > 3 && hypot(s.pts[0][0] - s.pts[n - 1][0], s.pts[0][1] - s.pts[n - 1][1]) < 1e-6;
        pcs = pcs.into_iter().map(|pc| if closed && pc.len() >= n { pc } else { hook_trim(pc) }).collect();
    }
    Potongan { pcs, utuh: false }
}

/// `hookTrim(pc)` (a21): ujung potongan yang berbelok > 45° pada 3 m terakhir dipangkas (maks. 8 kali tiap ujung).
pub fn hook_trim(pc: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
    if pc.len() < 6 {
        return pc;
    }
    let len = |a: &[f64; 3], b: &[f64; 3]| hypot(b[0] - a[0], b[1] - a[1]);
    let dir = |p: &[[f64; 3]], i0: usize, i1: usize| [p[i1][0] - p[i0][0], p[i1][1] - p[i0][1]];
    let ang = |u: [f64; 2], v: [f64; 2]| {
        let (a, b) = (hypot(u[0], u[1]), hypot(v[0], v[1]));
        if a < 1e-6 || b < 1e-6 {
            return 0.0;
        }
        crate::jsmath::acos((-1f64).max(1f64.min((u[0] * v[0] + u[1] * v[1]) / (a * b)))) * 180.0 / std::f64::consts::PI
    };
    let cut = |p: &[[f64; 3]]| -> Vec<[f64; 3]> {
        let mut n = p.len();
        let mut guard = 0;
        while guard < 8 && n > 5 {
            let (mut s, mut k) = (0.0, n - 1);
            while k > 0 && s < 3.0 {
                s += len(&p[k - 1], &p[k]);
                k -= 1;
            }
            let (mut s2, mut j) = (0.0, k);
            while j > 0 && s2 < 6.0 {
                s2 += len(&p[j - 1], &p[j]);
                j -= 1;
            }
            if j == k {
                break;
            }
            let a = ang(dir(p, j, k), dir(p, k, n - 1));
            if a > 45.0 {
                n = k + 1;
            } else {
                break;
            }
            guard += 1;
        }
        p[..n].to_vec()
    };
    let q = cut(&pc);
    let mut r: Vec<[f64; 3]> = q.into_iter().rev().collect();
    r = cut(&r);
    r.reverse();
    if r.len() >= 2 { r } else { pc }
}

/// `xcRing(s)`
fn xc_ring(p: &[[f64; 3]]) -> bool {
    p.len() >= 3 && hypot(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) < 1.0
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Rusuk {
    H(usize, usize),
    V(usize, usize),
}

/// `xcTopoPath(A, B, z)`: lintasan kontur topografi RL z dari A ke B (tanpa A, B); `None` bila tidak ada.
pub fn xc_topo_path(a: [f64; 3], b: [f64; 3], z: f64, lk: &Lingkungan) -> Option<Vec<[f64; 3]>> {
    let d = hypot(a[0] - b[0], a[1] - b[1]);
    if d < 0.05 {
        return Some(Vec::new());
    }
    let pad = 15f64.max(0.6 * d);
    let (x0, x1) = (a[0].min(b[0]) - pad, a[0].max(b[0]) + pad);
    let (y0, y1) = (a[1].min(b[1]) - pad, a[1].max(b[1]) + pad);
    let mut st = 1.0;
    while (x1 - x0) / st * (y1 - y0) / st > 250000.0 {
        st *= 1.5;
    }
    let nx = ((x1 - x0) / st).ceil() as usize + 1;
    let ny = ((y1 - y0) / st).ceil() as usize + 1;
    let mut f = vec![0f64; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            let t = lk.tz(x0 + i as f64 * st, y0 + j as f64 * st);
            f[j * nx + i] = if t.is_finite() { t - z } else { f64::NAN };
        }
    }
    // marching squares; titik potong diberi kunci rusuk agar segmen tersambung tepat
    let mut pt: IndexMap<Rusuk, [f64; 2]> = IndexMap::new();
    let mut adj: HashMap<Rusuk, Vec<Rusuk>> = HashMap::new();
    let tanda = |a: f64, b: f64| !(a.is_nan() || b.is_nan() || (a > 0.0) == (b > 0.0));
    for j in 0..ny - 1 {
        for i in 0..nx - 1 {
            let mut e: Vec<Rusuk> = Vec::with_capacity(4);
            for (k, ii, jj) in [(0u8, i, j), (1, i + 1, j), (0, i, j + 1), (1, i, j)] {
                if k == 0 {
                    let (fa, fb) = (f[jj * nx + ii], f[jj * nx + ii + 1]);
                    if tanda(fa, fb) {
                        let key = Rusuk::H(ii, jj);
                        let t = fa / (fa - fb);
                        pt.entry(key).or_insert([x0 + (ii as f64 + t) * st, y0 + jj as f64 * st]);
                        e.push(key);
                    }
                } else {
                    let (fa, fb) = (f[jj * nx + ii], f[(jj + 1) * nx + ii]);
                    if tanda(fa, fb) {
                        let key = Rusuk::V(ii, jj);
                        let t = fa / (fa - fb);
                        pt.entry(key).or_insert([x0 + ii as f64 * st, y0 + (jj as f64 + t) * st]);
                        e.push(key);
                    }
                }
            }
            let mut link = |p: Rusuk, q: Rusuk| {
                adj.entry(p).or_default().push(q);
                adj.entry(q).or_default().push(p);
            };
            if e.len() == 2 {
                link(e[0], e[1]);
            } else if e.len() == 4 {
                link(e[0], e[1]);
                link(e[2], e[3]);
            }
        }
    }
    if pt.is_empty() {
        return None;
    }
    let (mut ka, mut kb) = (None, None);
    let (mut da, mut db) = (1e18, 1e18);
    for (k, p) in &pt {
        let (u, v) = (hypot(p[0] - a[0], p[1] - a[1]), hypot(p[0] - b[0], p[1] - b[1]));
        if u < da {
            da = u;
            ka = Some(*k);
        }
        if v < db {
            db = v;
            kb = Some(*k);
        }
    }
    let tol = 3f64.max(2.5 * st);
    if da > tol || db > tol {
        return None;
    }
    let (ka, kb) = (ka.unwrap(), kb.unwrap());
    // BFS sepanjang kontur dari ka ke kb
    let mut prev: HashMap<Rusuk, Option<Rusuk>> = HashMap::from([(ka, None)]);
    let mut q = vec![ka];
    let mut found = false;
    let mut h = 0;
    while h < q.len() {
        let k = q[h];
        if k == kb {
            found = true;
            break;
        }
        if let Some(ns) = adj.get(&k) {
            for &n in ns {
                if let std::collections::hash_map::Entry::Vacant(v) = prev.entry(n) {
                    v.insert(Some(k));
                    q.push(n);
                }
            }
        }
        h += 1;
    }
    if !found {
        return None;
    }
    let mut path: Vec<[f64; 2]> = Vec::new();
    let mut k = Some(kb);
    while let Some(kk) = k {
        path.push(pt[&kk]);
        k = prev[&kk];
    }
    path.reverse();
    let mut l = 0.0;
    for i in 1..path.len() {
        l += hypot(path[i][0] - path[i - 1][0], path[i][1] - path[i - 1][1]);
    }
    if l > (4.0 * d).max(d + 80.0) {
        return None;
    }
    Some(path.into_iter().map(|p| [p[0], p[1], z]).collect())
}

/// `xcStrings(r)`: S + potong topo (day) → string ekspor (bench tertutup mengikuti kontur, jalan jadi pita).
pub fn xc_strings(s: &[Str], day: &[Str], lk: &Lingkungan) -> Vec<StrX> {
    let mut out: Vec<StrX> = Vec::new();
    let cut = lk.potong && lk.topo_z.is_some();
    let all: Vec<&Str> = s.iter().chain(day.iter()).collect();
    let sx = |t: &str, z: f64, pts: Vec<[f64; 3]>, closed: bool| StrX { t: t.to_string(), z, pts, closed };
    if !lk.tutup {
        for q in &all {
            let pcs = if q.t == "day" { vec![q.pts.clone()] } else { cut_pieces(q, false, lk).pcs };
            for pc in pcs {
                out.push(sx(&q.t, q.z, pc, false));
            }
        }
        return out;
    }
    // jalan: pasangkan tepi A–B
    let roads: Vec<&Str> = all.iter().copied().filter(|q| q.t == "road" && q.pts.len() > 1).collect();
    let mut used: HashSet<usize> = HashSet::new();
    let mut ribs: Vec<(usize, usize)> = Vec::new();
    for ai in 0..roads.len() {
        if used.contains(&ai) {
            continue;
        }
        let a = &roads[ai].pts;
        if a.len() < 4 {
            continue;
        }
        let (mut best, mut bd) = (usize::MAX, 1e18);
        for bi in ai + 1..roads.len() {
            if used.contains(&bi) {
                continue;
            }
            let b = &roads[bi].pts;
            if b.len() < 4 {
                continue;
            }
            let d0 = hypot(a[0][0] - b[0][0], a[0][1] - b[0][1]);
            let (la, lb) = (a[a.len() - 1], b[b.len() - 1]);
            let d1 = hypot(la[0] - lb[0], la[1] - lb[1]);
            let dz = (a[0][2] - b[0][2]).abs() + (la[2] - lb[2]).abs();
            if d0 < 30.0 && d1 < 30.0 && dz < 3.0 && d0 + d1 < bd {
                bd = d0 + d1;
                best = bi;
            }
        }
        if best != usize::MAX {
            used.insert(ai);
            used.insert(best);
            ribs.push((ai, best));
            let mut p = a.clone();
            p.extend(roads[best].pts.iter().rev());
            out.push(sx("road", roads[ai].z, p, true));
        }
    }
    // garis penutup ujung jalan (kedua ujungnya di ujung pita) → sudah menjadi sisi pita
    let near_end = |p: [f64; 3]| {
        ribs.iter().any(|&(ra, rb)| {
            let (a, b) = (&roads[ra].pts, &roads[rb].pts);
            [a[0], b[0], a[a.len() - 1], b[b.len() - 1]].iter().any(|q| hypot(q[0] - p[0], q[1] - p[1]) < 1.0)
        })
    };
    for (i, q) in roads.iter().enumerate() {
        if used.contains(&i) {
            continue;
        }
        let p = &q.pts;
        if near_end(p[0]) && near_end(p[p.len() - 1]) {
            continue;
        }
        out.push(sx("road", q.z, p.clone(), false));
    }
    for q in &all {
        if q.t == "road" {
            continue;
        }
        if q.t == "day" {
            if q.pts.len() >= 3 {
                out.push(sx("day", q.z, q.pts.clone(), true));
            }
            continue;
        }
        if matches!(q.t.as_str(), "xroad" | "xcut" | "xfill") {
            out.push(sx(&q.t, q.z, q.pts.clone(), false));
            continue;
        }
        let z = q.z;
        let ring = xc_ring(&q.pts);
        let whole = !cut
            || q.pts.iter().all(|p| {
                let t = lk.tz(p[0], p[1]);
                !t.is_finite() || p[2] <= t + 0.05
            });
        if ring && whole {
            out.push(sx(&q.t, q.z, q.pts.clone(), true));
            continue;
        }
        let (pcs, utuh) = if cut && !whole {
            let c = cut_pieces(q, false, lk);
            (c.pcs, c.utuh)
        } else {
            (vec![q.pts.clone()], true)
        };
        let pcs: Vec<Vec<[f64; 3]>> = pcs.into_iter().filter(|p| p.len() > 1).collect();
        if pcs.is_empty() {
            continue;
        }
        if !z.is_finite() {
            for pc in pcs {
                out.push(sx(&q.t, q.z, pc, false));
            }
            continue;
        }
        if ring && pcs.len() == 1 && utuh {
            out.push(sx(&q.t, z, q.pts.clone(), true));
            continue;
        }
        let mut r: Vec<[f64; 3]> = Vec::new();
        for i in 0..pcs.len() {
            let (pc, nx) = (&pcs[i], &pcs[(i + 1) % pcs.len()]);
            r.extend_from_slice(pc);
            let (a, b) = (pc[pc.len() - 1], nx[0]);
            if let Some(p) = xc_topo_path(a, b, z, lk) {
                r.extend(p);
            }
        }
        out.push(sx(&q.t, z, r, true));
    }
    out
}

fn kode(t: &str) -> u32 {
    match t {
        "crest" => 1,
        "toe" => 2,
        "road" => 3,
        "floor" => 4,
        "day" => 5,
        "xroad" => 6,
        "xcut" => 7,
        "xfill" => 8,
        "old" => 9,
        _ => 9,
    }
}
fn nama_t(t: &str) -> &'static str {
    match t {
        "crest" => "crest",
        "toe" => "toe",
        "road" => "jalan",
        "floor" => "lantai",
        "day" => "potong_topo",
        "old" => "pit_lama",
        "xroad" => "jalan_luar",
        "xcut" => "crest_potong",
        "xfill" => "kaki_timbunan",
        _ => "undefined",
    }
}
fn lapis(t: &str) -> &'static str {
    match t {
        "crest" => "CREST",
        "toe" => "TOE",
        "road" => "JALAN",
        "floor" => "LANTAI",
        "day" => "POTONG_TOPO",
        "old" => "PIT_LAMA",
        "xroad" => "JALAN_LUAR",
        "xcut" => "CREST_POTONG",
        "xfill" => "KAKI_TIMBUNAN",
        _ => "PIT",
    }
}

/// `pjName()`: nama project untuk berkas (karakter selain huruf/angka/_/- → _), `_staging` di mode staging.
pub fn pj_name(nama: &str, staging: bool) -> String {
    let mut o = String::new();
    let mut dalam = false;
    for c in nama.trim().chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            o.push(c);
            dalam = false;
        } else if !dalam {
            o.push('_');
            dalam = true;
        }
    }
    let n = if nama.trim().is_empty() {
        "pit".to_string()
    } else if o.is_empty() {
        "pit".to_string()
    } else {
        o
    };
    if staging { format!("{n}_staging") } else { n }
}

/// Teks .str Surpac (tombol "String pit Surpac (.str)"). `tgl` = `new Date().toLocaleDateString('en-GB')` (dd/mm/yyyy).
pub fn tulis_str(pj: &str, tgl: &str, xs: &[StrX]) -> String {
    let mut l: Vec<String> = vec![format!("{pj},{tgl},,ssi_styles:survey.ssi"), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into()];
    for o in xs {
        let mut p = o.pts.clone();
        if o.closed && p.len() > 2 {
            let (a, b) = (p[0], p[p.len() - 1]);
            if hypot(a[0] - b[0], a[1] - b[1]) > 1e-4 || (a[2] - b[2]).abs() > 1e-4 {
                p.push(a);
            }
        }
        let c = kode(&o.t);
        let zt = if o.t == "day" { "0.0".to_string() } else { to_fixed(o.z, 1) };
        for q in &p {
            l.push(format!("{c}, {}, {}, {}, {}, {zt}", to_fixed(q[1], 3), to_fixed(q[0], 3), to_fixed(q[2], 3), nama_t(&o.t)));
        }
        l.push("0, 0.000, 0.000, 0.000,".into());
    }
    l.push("0, 0.000, 0.000, 0.000, END".into());
    l.join("\r\n") + "\r\n"
}

/// `dxfHead()`
pub fn dxf_head() -> String {
    "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n".into()
}

/// Teks .dxf string (POLYLINE 3D; 70 = 9 tertutup / 8 terbuka).
pub fn tulis_dxf(xs: &[StrX]) -> String {
    let mut d = dxf_head();
    for o in xs {
        let mut p: &[[f64; 3]] = &o.pts;
        if o.closed && p.len() > 3 {
            let (a, b) = (p[0], p[p.len() - 1]);
            if hypot(a[0] - b[0], a[1] - b[1]) < 1e-4 {
                p = &p[..p.len() - 1];
            }
        }
        let ly = lapis(&o.t);
        d += &format!("0\nPOLYLINE\n8\n{ly}\n66\n1\n70\n{}\n10\n0\n20\n0\n30\n0\n", if o.closed { 9 } else { 8 });
        for q in p {
            d += &format!("0\nVERTEX\n8\n{ly}\n10\n{}\n20\n{}\n30\n{}\n70\n32\n", to_fixed(q[0], 3), to_fixed(q[1], 3), to_fixed(q[2], 3));
        }
        d += &format!("0\nSEQEND\n8\n{ly}\n");
    }
    d + "0\nENDSEC\n0\nEOF\n"
}

/// Angka seperti `String(x)` JavaScript (rentang wajar).
fn js_str(x: f64) -> String {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 1e21 { format!("{}", x as i64) } else { format!("{x}") }
}

/// Teks .csv volume per bench (dari atas ke bawah, kumulatif). `h a b n` = parameter umum (`PN()`).
pub fn tulis_csv(rows: &[BarisVolume], tot: f64, h: f64, a: f64, b: f64, n: f64) -> String {
    let mut l: Vec<String> = vec!["RL_bawah;RL_atas;Volume_m3;Kumulatif_dari_atas_m3".into()];
    let mut c = 0.0;
    for q in rows.iter().rev() {
        c += q.v;
        l.push([to_fixed(q.lo, 1), to_fixed(q.hi, 1), to_fixed(q.v, 0), to_fixed(c, 0)].join(";"));
    }
    l.push(format!("Total;;{};", to_fixed(tot, 0)));
    l.push(String::new());
    l.push(format!("Parameter;Tinggi bench {} m;Muka {}°;Berm {} m tiap {} bench", js_str(h), js_str(a), js_str(b), js_str(n)));
    l.join("\r\n")
}

/// `dayOf(R0)` (a9) tanpa penghalusan: garis potong permukaan pit dengan topografi (sel 1 m, dirapikan, Z = topografi).
/// `halus` = pembungkus a16 (`smLine` σ = max(2, pss)): bila diberikan dan menghasilkan garis, titiknya dirapatkan 2 m
/// dan Z diambil ulang dari topografi.
pub fn day_of(foot: &[Vec<[f64; 2]>], g: &Grid, o: [f64; 3], lk: &Lingkungan, halus: Option<&dyn Fn(&[[f64; 3]]) -> Option<Vec<[f64; 3]>>>) -> Vec<Str> {
    if lk.topo_z.is_none() {
        return Vec::new();
    }
    let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for r in foot {
        for p in r {
            x0 = x0.min(p[0]);
            x1 = x1.max(p[0]);
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
    }
    let kl = Kl { o, cor: std::cell::Cell::new(Sudut::Miter), ujung_bulat: true };
    let c = 1.0;
    let mut rs: Vec<Vec<IntPoint>> = Vec::new();
    let mut y = y0;
    while y < y1 {
        let mut xs: Option<f64> = None;
        let mut x = x0;
        while x <= x1 + c {
            let mut ok = false;
            if x <= x1 {
                let zp = grid_z(g, x + c / 2.0, y + c / 2.0);
                let zt = lk.tz(x + c / 2.0, y + c / 2.0);
                ok = zp.is_finite() && zt.is_finite() && zp < zt - 0.05;
            }
            if ok && xs.is_none() {
                xs = Some(x);
            } else if !ok {
                if let Some(s) = xs {
                    rs.push(kl.to_c(&[[s, y], [x, y], [x, y + c], [s, y + c]]));
                    xs = None;
                }
            }
            x += c;
        }
        y += c;
    }
    if rs.is_empty() {
        return Vec::new();
    }
    let mut u = kl.c_bool(&rs, &Vec::new(), ClipType::Union);
    kl.cor.set(Sudut::Round);
    u = kl.c_off(&kl.c_off(&u, 1.5), -1.5);
    u = kl.c_off(&kl.c_off(&u, -1.5), 1.5);
    kl.cor.set(Sudut::Miter);
    u = c_clean(&clipper::clean_polygons(&u, 0.25 * 100.0), 20.0);
    let mut out = Vec::new();
    for r in &u {
        if c_area(r) <= 0.0 {
            continue;
        }
        let ring = kl.ring_of(r);
        let mut cl: Vec<[f64; 3]> = ring.iter().map(|p| [p[0], p[1], 0.0]).collect();
        cl.push([ring[0][0], ring[0][1], 0.0]);
        let zt = |p: [f64; 3]| {
            let t = lk.tz(p[0], p[1]);
            [p[0], p[1], if t.is_finite() { r_fixed(t, 3) } else { 0.0 }]
        };
        let mut pts: Vec<[f64; 3]> = densify(&cl, 2.0).into_iter().map(zt).collect();
        if let Some(h) = halus {
            if let Some(zz) = h(&pts) {
                pts = densify(&zz, 2.0)
                    .into_iter()
                    .map(|p| {
                        let t = lk.tz(p[0], p[1]);
                        [p[0], p[1], if t.is_finite() { r_fixed(t, 3) } else { p[2] }]
                    })
                    .collect();
            }
        }
        out.push(Str { t: "day".into(), z: f64::NAN, pts });
    }
    out
}

/// `cutTopo(foot, tin)` (a5) untuk satu topografi: segitiga topo dipotong di permukaan pit (`gridZ(pit.G) + 0.02`) di
/// dalam kotak tapak ±1 m; di luar kotak / di luar grid pit topo dipertahankan. Hasilnya = `s.show` / `s.Tshow`.
pub fn potong_topo_oleh_pit(topo: &crate::tin_pit::TinPit, foot: &[Vec<[f64; 2]>], pit: &Grid) -> crate::permukaan_pit::Potong {
    potong_mesh_oleh_pit(&topo.x, &topo.y, &topo.z, &topo.t, foot, pit)
}

/// `potong_topo_oleh_pit` untuk mesh apa pun (topografi / permukaan pit yang sudah terpotong).
pub fn potong_mesh_oleh_pit(x: &[f64], y: &[f64], z: &[f64], t: &[u32], foot: &[Vec<[f64; 2]>], pit: &Grid) -> crate::permukaan_pit::Potong {
    let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for r in foot {
        for p in r {
            x0 = x0.min(p[0]);
            x1 = x1.max(p[0]);
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
    }
    crate::permukaan_pit::split_tris(x, y, z, t, &|i| {
        let (xi, yi) = (x[i], y[i]);
        if xi < x0 - 1.0 || xi > x1 + 1.0 || yi < y0 - 1.0 || yi > y1 + 1.0 {
            return -1.0;
        }
        let pz = grid_z(pit, xi, yi);
        if pz.is_finite() { z[i] - pz - 0.02 } else { -1.0 }
    })
}

/// Teks .dxf permukaan akhir (tombol `xsrf`, a7): 3DFACE lapis PIT (mesh pit terpotong topo = `pitMesh`) lalu
/// TOPO (topo yang tampil, terpotong pit). Permukaan jalan luar (a15 `xrFaces`) ditambahkan pemanggil (`PitFinal::teks_dxf_permukaan`).
pub fn tulis_dxf_permukaan(pit: &crate::permukaan_pit::Potong, topo: &[&crate::permukaan_pit::Potong]) -> String {
    let mut d = dxf_head();
    let mut face = |ly: &str, s: &crate::permukaan_pit::Potong| {
        for q in s.t.chunks_exact(3) {
            d += "0\n3DFACE\n8\n";
            d += ly;
            d += "\n";
            for (k, &i) in [q[0], q[1], q[2], q[2]].iter().enumerate() {
                let i = i as usize;
                d += &format!("{}\n{}\n{}\n{}\n{}\n{}\n", 10 + k, to_fixed(s.x[i], 3), 20 + k, to_fixed(s.y[i], 3), 30 + k, to_fixed(s.z[i], 3));
            }
        }
    };
    face("PIT", pit);
    for s in topo {
        face("TOPO", s);
    }
    d + "0\nENDSEC\n0\nEOF\n"
}
