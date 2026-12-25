//! Edit Manual (a14 `MWOP`, a56 `putCut` / `smbJoin`, a20 Trim & Overcut) Pit Studio HTML: operasi pada daftar string pit.
//! Setiap operasi menerima daftar string + pilihan dan mengembalikan daftar baru, pilihan baru, dan label riwayat
//! (padanan `mwApply(L,label,sel)`). Permukaan dibangun ulang pemanggil (`pit_final::dari_string`).

use super::batas::{OldS, old_s};
use super::halus::{densify, rdp3};
use super::klip::{c_area, f1, hypot, js_round};
use super::kt::{self, KtM, KtS};
use super::{Konteks, Opsi, bangkit::Mesin};
use crate::clipper::{ClipType, Paths};
use crate::permukaan_pit::in_foot;
use crate::trim_topo::tr_split;
use std::collections::HashMap;

type P3 = [f64; 3];
type P2 = [f64; 2];

/// Tujuan proyeksi RL (`mwpm`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Proyeksi {
    Rl(f64),
    Topo,
    Pit,
}

/// Satu perintah Edit Manual beserta parameternya
#[derive(Clone, Debug)]
pub enum Op {
    /// `join` A + B (ujung terdekat)
    Sambung,
    /// `putCut`: hapus ruas `i` string `si`
    PutusRuas(usize, usize),
    /// `ekDo('brk')`: putus di titik (poligon dibuka, titik jadi kedua ujung)
    PutusTitik(usize, usize),
    /// `cut`: bagian di antara dua titik dihapus
    Potong([(usize, usize); 2]),
    /// `straight`: titik di antara dua titik dihapus
    Luruskan([(usize, usize); 2]),
    /// `close`
    Poligon,
    /// `reduce` toleransi m
    Kurangi(f64),
    /// `dens` jarak m
    Perapat(f64),
    /// `smooth` ± titik
    Haluskan(f64),
    /// `offset`: jarak, ΔRL, salinan
    Offset { d: f64, dz: f64, salin: bool },
    Proyeksi(Proyeksi),
    Balik,
    Hapus,
    Geser([f64; 3]),
    Salin([f64; 3]),
    /// `autofix`: celah maksimum
    Perbaiki(f64),
    /// a20 `trRun`: poligon gambar (atau string tertutup terpilih bila None), hapus bagian di luar, pertahankan string pemotong
    Trim { poligon: Option<Vec<P2>>, sisa_dalam: bool, simpan_pemotong: bool },
    /// a20 `ocRun`: toleransi, tambahkan string batas zona
    Overcut { tol: f64, batas: bool },
}

/// Data pendukung: topografi, permukaan pit sekarang, tapak, dan batas celah lepas (`mwtol`)
pub struct Lingkup<'a> {
    pub topo: Option<&'a dyn Fn(f64, f64) -> f64>,
    pub pit: Option<&'a dyn Fn(f64, f64) -> f64>,
    pub foot: &'a [Vec<P2>],
    pub ktm: &'a [KtM],
    pub tol: f64,
}

#[derive(Clone, Debug, Default)]
pub struct HasilManual {
    pub l: Vec<Vec<P3>>,
    /// indeks asal tiap string hasil (untuk mewariskan tipe crest / toe / jalan); `None` = string baru
    pub asal: Vec<Option<usize>>,
    pub sel: Vec<usize>,
    pub label: String,
    /// Overcut: string dipotong, dihapus, luas m², volume m³, string batas
    pub overcut: Option<(usize, usize, f64, f64, usize)>,
}

/// Ujung lepas `looseEnds(S,tol)`: (string, titik ujung, posisi, celah)
#[derive(Clone, Debug, PartialEq)]
pub struct UjungLepas {
    pub i: usize,
    pub j: usize,
    pub p: P3,
    pub d: f64,
}

fn ke_ruas(p: P3, a: P3, b: P3) -> (f64, f64) {
    let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
    let l2 = ex * ex + ey * ey;
    let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
    let t = 0f64.max(1f64.min(((p[0] - a[0]) * ex + (p[1] - a[1]) * ey) / l2));
    (hypot(p[0] - a[0] - ex * t, p[1] - a[1] - ey * t), t)
}

fn loose(s: &[OldS], tol: f64) -> Vec<UjungLepas> {
    let tol = if tol == 0.0 { 1.0 } else { tol };
    let kk = |x: f64, y: f64| ((x / 4.0).floor() as i64, (y / 4.0).floor() as i64);
    let mut h: HashMap<(i64, i64), Vec<(usize, usize)>> = HashMap::new();
    for (i, q) in s.iter().enumerate() {
        for (j, p) in q.pts.iter().enumerate() {
            h.entry(kk(p[0], p[1])).or_default().push((i, j));
        }
    }
    let mut o = Vec::new();
    for (i, q) in s.iter().enumerate() {
        if q.closed || q.pts.len() < 2 {
            continue;
        }
        let n = q.pts.len();
        for j in [0, n - 1] {
            let p = q.pts[j];
            let mut bd = 1e9f64;
            let (cx, cy) = kk(p[0], p[1]);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for &(i2, j2) in h.get(&(cx + dx, cy + dy)).map_or(&[][..], |v| v) {
                        if i2 == i && j2 == j {
                            continue;
                        }
                        let r = s[i2].pts[j2];
                        if (r[2] - p[2]).abs() > 0.6 {
                            continue;
                        }
                        if i2 == i && (j2.abs_diff(j) as f64) < 2f64.max(n as f64 / 2.0) {
                            continue;
                        }
                        bd = bd.min(hypot(r[0] - p[0], r[1] - p[1]));
                    }
                }
            }
            for (i2, r) in s.iter().enumerate() {
                if bd <= tol {
                    break;
                }
                if i2 == i {
                    continue;
                }
                for w in r.pts.windows(2) {
                    if (w[0][2] - p[2]).abs() > 0.6 && (w[1][2] - p[2]).abs() > 0.6 {
                        continue;
                    }
                    let (d, _) = ke_ruas(p, w[0], w[1]);
                    if d < bd {
                        bd = d;
                    }
                }
            }
            if bd > tol {
                o.push(UjungLepas { i, j, p, d: bd });
            }
        }
    }
    o
}

/// `looseEnds(mwS(),tol)`
pub fn ujung_lepas(l: &[Vec<P3>], tol: f64) -> Vec<UjungLepas> {
    loose(&old_s(l), tol)
}

/// `offOpen(P,d)`: offset garis terbuka ke kiri (+) / kanan (−), miter dibatasi 2×
fn off_open(p: &[P3], d: f64) -> Vec<P3> {
    let n = p.len();
    let ny = |l: f64| if l == 0.0 { 1.0 } else { l };
    (0..n)
        .map(|i| {
            let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
            let (tx, ty) = (b[0] - a[0], b[1] - a[1]);
            let l = ny(hypot(tx, ty));
            let (tx, ty) = (tx / l, ty / l);
            let (nx, nny) = (-ty, tx);
            let mut k = 1.0;
            if i > 0 && i < n - 1 {
                let u = [p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]];
                let l = ny(hypot(u[0], u[1]));
                let c = nx * (-u[1] / l) + nny * (u[0] / l);
                k = 1.0 / 0.5f64.max(c);
            }
            [p[i][0] + nx * d * k, p[i][1] + nny * d * k, p[i][2]]
        })
        .collect()
}

fn open_pts(s: &OldS) -> Vec<P3> {
    if s.closed { s.pts[..s.pts.len() - 1].to_vec() } else { s.pts.clone() }
}
fn close_it(mut p: Vec<P3>) -> Vec<P3> {
    p.push(p[0]);
    p
}
fn dd(p: P3, q: P3) -> f64 {
    hypot(p[0] - q[0], p[1] - q[1])
}
fn tanda(v: f64) -> &'static str {
    if v > 0.0 { "+" } else { "" }
}

/// `smbJoin(a,b)`: dua ujung yang DIKLIK disambung (string sama = ditutup menjadi poligon)
pub fn sambung_ujung(l: &[Vec<P3>], a: (usize, usize), b: (usize, usize), tol: f64) -> Result<HasilManual, String> {
    let s = old_s(l);
    let mut o: Vec<Vec<P3>> = s.iter().map(|q| q.pts.clone()).collect();
    let mut asal: Vec<Option<usize>> = (0..l.len()).map(Some).collect();
    if a.0 == b.0 {
        let p = &s[a.0].pts;
        if p.len() < 3 {
            return Err("String terlalu pendek untuk ditutup.".into());
        }
        let gap = dd(p[0], p[p.len() - 1]);
        o[a.0] = close_it(p.clone());
        return Ok(HasilManual { l: o, asal, sel: vec![a.0], label: format!("Sambung kembali kedua ujung (celah {} m) → poligon", f1(gap)), overcut: None });
    }
    let (mut pa, mut pb) = (s[a.0].pts.clone(), s[b.0].pts.clone());
    if a.1 == 0 {
        pa.reverse();
    }
    if b.1 != 0 {
        pb.reverse();
    }
    let gap = dd(pa[pa.len() - 1], pb[0]);
    if gap < 0.05 {
        pb.remove(0);
    }
    pa.extend(pb);
    let n = pa.len();
    let mut cl = "";
    if n > 3 && dd(pa[0], pa[n - 1]) <= tol {
        pa[n - 1] = pa[0];
        cl = " dan ditutup menjadi poligon";
    }
    o[a.0] = pa;
    o.remove(b.0);
    asal.remove(b.0);
    Ok(HasilManual { l: o, asal, sel: vec![if a.0 > b.0 { a.0 - 1 } else { a.0 }], label: format!("Sambung 2 string (celah {} m){cl}", f1(gap)), overcut: None })
}

/// `ocSplit(P,tol,KT)`: bagian string yang tidak berada di udara (di atas topo aktual + tol)
fn oc_split(p: &[P3], tol: f64, tz: &dyn Fn(f64, f64) -> f64, k: Option<&kt::Kt>) -> Vec<Vec<P3>> {
    let air = |p: P3| {
        if k.is_some_and(|k| k.kena(p)) {
            return true;
        }
        let t = tz(p[0], p[1]);
        t.is_finite() && p[2] > t + tol
    };
    let di = |a: P3, b: P3, m: f64| [a[0] + (b[0] - a[0]) * m, a[1] + (b[1] - a[1]) * m, a[2] + (b[2] - a[2]) * m];
    let edge = |a: P3, b: P3| {
        let (mut lo, mut hi) = (0.0, 1.0);
        let aa = air(a);
        for _ in 0..20 {
            let m = (lo + hi) / 2.0;
            if air(di(a, b, m)) == aa { lo = m } else { hi = m }
        }
        di(a, b, (lo + hi) / 2.0)
    };
    let d = densify(p, 1.0);
    let mut out = Vec::new();
    let mut cur: Vec<P3> = Vec::new();
    for i in 0..d.len() {
        let a = air(d[i]);
        if i > 0 && a != air(d[i - 1]) {
            let e = edge(d[i - 1], d[i]);
            if a {
                cur.push(e);
                if cur.len() > 1 {
                    out.push(std::mem::take(&mut cur));
                }
                cur.clear();
            } else {
                cur = vec![e];
            }
        }
        if !a {
            cur.push(d[i]);
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out.iter().map(|q| rdp3(q, 0.02)).collect()
}

/// Jalankan satu operasi (`MWOP[op]()`) pada string `l` dengan pilihan `sel`.
pub fn jalankan(pj: &serde_json::Value, l: &[Vec<P3>], sel: &[usize], op: &Op, lk: &Lingkup) -> Result<HasilManual, String> {
    let k = Konteks::dari_pit(pj)?;
    let ops = Opsi::default();
    let m = Mesin::new(&k, &ops);
    jalankan_m(&m, l, sel, op, lk)
}

fn jalankan_m(m: &Mesin, l: &[Vec<P3>], sel: &[usize], op: &Op, lk: &Lingkup) -> Result<HasilManual, String> {
    let kl = &m.kl;
    let s = m.old_s(l);
    let mut o: Vec<Vec<P3>> = s.iter().map(|q| q.pts.clone()).collect();
    let mut asal: Vec<Option<usize>> = (0..o.len()).map(Some).collect();
    let sel: Vec<usize> = sel.iter().copied().filter(|&i| i < s.len()).collect();
    let butuh = |n: usize| -> Result<(), String> {
        if sel.len() < n {
            return Err(if n == 2 { "Pilih dua string (klik, lalu Shift+klik string kedua)." } else { "Pilih satu string dulu." }.into());
        }
        Ok(())
    };
    let ok = |l, asal, sel, label: String| Ok(HasilManual { l, asal, sel, label, overcut: None });
    match op {
        Op::Sambung => {
            butuh(2)?;
            let (ia, ib) = (sel[0], sel[1]);
            if s[ia].closed || s[ib].closed {
                return Err("Sambung hanya untuk garis terbuka. Buka poligon dulu dengan Putus.".into());
            }
            let (mut a, mut b) = (s[ia].pts.clone(), s[ib].pts.clone());
            let (ea, eb) = (a[a.len() - 1], b[b.len() - 1]);
            let mut c = [(dd(ea, b[0]), 0), (dd(ea, eb), 1), (dd(a[0], b[0]), 2), (dd(a[0], eb), 3)];
            c.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
            let c = c[0];
            if c.1 == 1 || c.1 == 3 {
                b.reverse();
            }
            if c.1 >= 2 {
                a.reverse();
            }
            if dd(a[a.len() - 1], b[0]) < 0.05 {
                b.remove(0);
            }
            a.extend(b);
            let n = a.len();
            let mut cl = "";
            if n > 3 && dd(a[0], a[n - 1]) <= lk.tol {
                a[n - 1] = a[0];
                cl = " dan ditutup menjadi poligon";
            }
            o[ia] = a;
            o.remove(ib);
            asal.remove(ib);
            ok(o, asal, vec![if ia > ib { ia - 1 } else { ia }], format!("Sambung 2 string (celah {} m){cl}", f1(c.0)))
        }
        &Op::PutusRuas(si, i) => {
            if s[si].closed {
                let p = open_pts(&s[si]);
                let m = p.len();
                o[si] = (1..=m).map(|k| p[(i + k) % m]).collect();
                return ok(o, asal, vec![], format!("Putus poligon (ruas {})", i + 1));
            }
            let p = std::mem::take(&mut o[si]);
            let baru: Vec<Vec<P3>> = [&p[..=i], &p[i + 1..]].iter().filter(|q| q.len() >= 2).map(|q| q.to_vec()).collect();
            asal.splice(si..=si, baru.iter().map(|_| Some(si)));
            o.splice(si..=si, baru);
            ok(o, asal, vec![], format!("Putus garis (ruas {})", i + 1))
        }
        &Op::PutusTitik(si, vi) => {
            if s[si].closed {
                let p = open_pts(&s[si]);
                let n = p.len();
                o[si] = (0..=n).map(|q| p[(vi % n + q) % n]).collect();
                return ok(o, asal, vec![si], format!("Putus poligon di titik {}", vi + 1));
            }
            let p = o[si].clone();
            if vi == 0 || vi + 1 >= p.len() {
                return Err("Titik ujung — tidak ada yang diputus.".into());
            }
            o.splice(si..=si, [p[..=vi].to_vec(), p[vi..].to_vec()]);
            asal.splice(si..=si, [Some(si), Some(si)]);
            ok(o, asal, vec![si], format!("Putus garis di titik {}", vi + 1))
        }
        Op::Potong(pv) => {
            if pv[0].0 != pv[1].0 {
                return Err("Kedua titik harus pada string yang sama.".into());
            }
            let si = pv[0].0;
            let (i0, i1) = (pv[0].1.min(pv[1].1), pv[0].1.max(pv[1].1));
            if i1 == i0 {
                return Err("Pilih dua titik berbeda.".into());
            }
            if s[si].closed {
                let p = open_pts(&s[si]);
                let mut q = p[i1.min(p.len())..].to_vec();
                q.extend_from_slice(&p[..(i0 + 1).min(p.len())]);
                o[si] = q;
            } else {
                let p = &s[si].pts;
                o[si] = p[..=i0].to_vec();
                if i1 < p.len() - 1 {
                    o.push(p[i1..].to_vec());
                    asal.push(Some(si));
                }
                if o[si].len() < 2 {
                    o.remove(si);
                    asal.remove(si);
                }
            }
            ok(o, asal, vec![], format!("Potong string di antara titik {}–{}", i0 + 1, i1 + 1))
        }
        Op::Luruskan(pv) => {
            if pv[0].0 != pv[1].0 {
                return Err("Kedua titik harus pada string yang sama.".into());
            }
            let si = pv[0].0;
            let (i0, i1) = (pv[0].1.min(pv[1].1), pv[0].1.max(pv[1].1));
            if i1 - i0 < 2 {
                return Err("Tidak ada titik di antara kedua titik itu.".into());
            }
            let p = &s[si].pts;
            let mut q = p[..=i0].to_vec();
            q.extend_from_slice(&p[i1..]);
            if s[si].closed {
                let n = q.len();
                q[n - 1] = q[0];
            }
            o[si] = q;
            ok(o, asal, vec![si], format!("Luruskan titik {}–{} ({} titik dihapus)", i0 + 1, i1 + 1, i1 - i0 - 1))
        }
        Op::Poligon => {
            butuh(1)?;
            let mut n = 0;
            for &i in &sel {
                if s[i].closed || s[i].pts.len() < 3 {
                    continue;
                }
                o[i] = close_it(s[i].pts.clone());
                n += 1;
            }
            if n == 0 {
                return Err("String terpilih sudah poligon atau terlalu pendek.".into());
            }
            ok(o, asal, sel, format!("Jadikan poligon ({n} string)"))
        }
        &Op::Kurangi(tol) => {
            butuh(1)?;
            let tol = if tol == 0.0 || tol.is_nan() { 0.5 } else { tol };
            let (mut a, mut b) = (0, 0);
            for &i in &sel {
                let p = open_pts(&s[i]);
                a += p.len();
                let mut q = if s[i].closed {
                    let mut q = rdp3(&close_it(p.clone()), tol);
                    q.pop();
                    q
                } else {
                    rdp3(&p, tol)
                };
                if q.len() < if s[i].closed { 3 } else { 2 } {
                    q = p;
                }
                b += q.len();
                o[i] = if s[i].closed { close_it(q) } else { q };
            }
            ok(o, asal, sel, format!("Kurangi titik {a} → {b} (toleransi {} m)", f1(tol)))
        }
        &Op::Perapat(st) => {
            butuh(1)?;
            let st = if st == 0.0 || st.is_nan() { 2.0 } else { st };
            let (mut a, mut b) = (0, 0);
            for &i in &sel {
                a += s[i].pts.len();
                o[i] = densify(&s[i].pts, st);
                b += o[i].len();
            }
            ok(o, asal, sel, format!("Perapat titik {a} → {b} (jarak {} m)", f1(st)))
        }
        &Op::Haluskan(k) => {
            butuh(1)?;
            let k = 1f64.max(js_round(if k == 0.0 || k.is_nan() { 2.0 } else { k })) as i64;
            for &i in &sel {
                let p = open_pts(&s[i]);
                let n = p.len() as i64;
                let cl = s[i].closed;
                let q: Vec<P3> = (0..n)
                    .map(|j| {
                        let pj = p[j as usize];
                        if !cl && (j == 0 || j == n - 1) {
                            return pj;
                        }
                        let (mut x, mut y, mut c) = (0.0, 0.0, 0.0);
                        for d in -k..=k {
                            let mut m = j + d;
                            if cl {
                                m = (m + n) % n;
                                if m < 0 {
                                    continue;
                                }
                            } else if m < 0 || m >= n {
                                continue;
                            }
                            x += p[m as usize][0];
                            y += p[m as usize][1];
                            c += 1.0;
                        }
                        [x / c, y / c, pj[2]]
                    })
                    .collect();
                o[i] = if cl { close_it(q) } else { q };
            }
            ok(o, asal, sel, format!("Haluskan (±{k} titik)"))
        }
        &Op::Offset { d, dz, salin } => {
            butuh(1)?;
            if d == 0.0 || d.is_nan() {
                return Err("Isi jarak offset (+ keluar/kiri, − dalam/kanan).".into());
            }
            let mut add: Vec<(Vec<P3>, usize)> = Vec::new();
            for (ks, &i) in sel.iter().enumerate() {
                let q = &s[i];
                let mut out: Vec<Vec<P3>> = Vec::new();
                if q.closed {
                    let mut p = kl.to_c(&open_pts(q));
                    if c_area(&p) < 0.0 {
                        p.reverse();
                    }
                    for r in kl.c_off(&vec![p], d).iter().filter(|r| c_area(r).abs() > 0.5) {
                        let r2: Vec<P3> = kl
                            .ring_of(r)
                            .iter()
                            .map(|p| {
                                let (mut bz, mut bd) = (q.z, 1e18);
                                if !q.flat {
                                    for w in &q.pts {
                                        let e = hypot(w[0] - p[0], w[1] - p[1]);
                                        if e < bd {
                                            bd = e;
                                            bz = w[2];
                                        }
                                    }
                                }
                                [p[0], p[1], bz + dz]
                            })
                            .collect();
                        out.push(close_it(r2));
                    }
                } else {
                    out.push(off_open(&q.pts, d).iter().map(|p| [p[0], p[1], p[2] + dz]).collect());
                }
                if out.is_empty() {
                    return Err(format!("Offset {} m menghapus string {} (terlalu kecil untuk jarak itu).", f1(d), if ks > 0 { "B" } else { "A" }));
                }
                if salin {
                    add.extend(out.into_iter().map(|r| (r, i)));
                } else {
                    let mut it = out.into_iter();
                    o[i] = it.next().unwrap();
                    add.extend(it.map(|r| (r, i)));
                }
            }
            let n0 = o.len();
            let sl = if salin { (0..add.len()).map(|k| n0 + k).collect() } else { sel.clone() };
            for (r, i) in add {
                o.push(r);
                asal.push(Some(i));
            }
            let dzt = if dz != 0.0 { format!(" · RL {}{} m", tanda(dz), f1(dz)) } else { String::new() };
            ok(o, asal, sl, format!("Offset {} m{dzt}{}", f1(d), if salin { " (salinan)" } else { "" }))
        }
        &Op::Proyeksi(ke) => {
            butuh(1)?;
            if let Proyeksi::Rl(z) = ke {
                if !z.is_finite() {
                    return Err("Isi RL tujuan.".into());
                }
            }
            let (mut miss, mut n) = (0, 0);
            for &i in &sel {
                for p in o[i].iter_mut() {
                    n += 1;
                    let t = match ke {
                        Proyeksi::Rl(z) => {
                            p[2] = z;
                            continue;
                        }
                        Proyeksi::Topo => lk.topo.map_or(f64::NAN, |f| f(p[0], p[1])),
                        Proyeksi::Pit => lk.pit.map_or(f64::NAN, |f| f(p[0], p[1])),
                    };
                    if t.is_finite() {
                        p[2] = t;
                    } else {
                        miss += 1;
                    }
                }
            }
            let nm = match ke {
                Proyeksi::Rl(z) => format!("RL {}", f1(z)),
                Proyeksi::Topo => "topografi".into(),
                Proyeksi::Pit => "permukaan pit".into(),
            };
            let ms = if miss > 0 { format!(" ({miss}/{n} titik di luar data, RL tetap)") } else { String::new() };
            ok(o, asal, sel, format!("Project ke {nm}{ms}"))
        }
        Op::Balik => {
            butuh(1)?;
            for &i in &sel {
                o[i].reverse();
            }
            ok(o, asal, sel, "Balik arah string".into())
        }
        Op::Hapus => {
            butuh(1)?;
            let mut k = sel.clone();
            k.sort_unstable();
            k.dedup();
            let l2 = o.into_iter().enumerate().filter(|(i, _)| !k.contains(i)).map(|x| x.1).collect();
            asal.retain(|i| !k.contains(&i.unwrap()));
            ok(l2, asal, vec![], format!("Hapus {} string", k.len()))
        }
        Op::Geser(v) | Op::Salin(v) => {
            butuh(1)?;
            let salin = matches!(op, Op::Salin(_));
            if !salin && v == &[0.0; 3] {
                return Err("Isi geser E/N/RL.".into());
            }
            let n0 = o.len();
            for &i in &sel {
                let g = o[i].iter().map(|p| [p[0] + v[0], p[1] + v[1], p[2] + v[2]]).collect();
                if salin {
                    o.push(g);
                    asal.push(Some(i));
                } else {
                    o[i] = g;
                }
            }
            let g = format!("{}, {}, {}", f1(v[0]), f1(v[1]), f1(v[2]));
            if salin {
                let n = sel.len();
                ok(o, asal, (n0..n0 + n).collect(), format!("Salin string (geser {g})"))
            } else {
                ok(o, asal, sel, format!("Geser string ({g})"))
            }
        }
        &Op::Perbaiki(tol) => {
            let tol = if tol == 0.0 || tol.is_nan() { 3.0 } else { tol };
            let mut n = 0;
            for _ in 0..4 {
                let le = loose(&m.old_s(&o), lk.tol);
                let mut k = 0;
                for e in le {
                    if e.d > tol {
                        continue;
                    }
                    let p = o[e.i][e.j];
                    let mut b: Option<P3> = None;
                    let mut bd = tol;
                    for (i2, q) in o.iter().enumerate() {
                        if i2 == e.i {
                            continue;
                        }
                        for w in q.windows(2) {
                            let (a, c) = (w[0], w[1]);
                            if (a[2] - p[2]).abs() > 0.6 && (c[2] - p[2]).abs() > 0.6 {
                                continue;
                            }
                            let (d, t) = ke_ruas(p, a, c);
                            if d < bd {
                                bd = d;
                                b = Some([a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t, a[2] + (c[2] - a[2]) * t]);
                            }
                        }
                    }
                    let Some(b) = b else { continue };
                    let q = &mut o[e.i];
                    let m = q.len();
                    let (dx, dy) = (b[0] - q[e.j][0], b[1] - q[e.j][1]);
                    let km = 1.max(4.min(m / 2));
                    for r in 0..km {
                        let j = if e.j > 0 { m - 1 - r } else { r };
                        let f = 1.0 - r as f64 / km as f64;
                        q[j] = [q[j][0] + dx * f, q[j][1] + dy * f, q[j][2]];
                    }
                    q[e.j][2] = b[2];
                    k += 1;
                }
                n += k;
                if k == 0 {
                    break;
                }
            }
            if n == 0 {
                return Err(format!("Tidak ada ujung lepas dengan celah ≤ {} m — tidak ada yang putus.", f1(tol)));
            }
            ok(o, asal, sel, format!("Perbaiki sambungan otomatis ({n} ujung, celah ≤ {} m)", f1(tol)))
        }
        Op::Trim { poligon, sisa_dalam, simpan_pemotong } => {
            let ci = sel.iter().copied().find(|&i| s[i].closed);
            let (r, cut): (Vec<P2>, Option<usize>) = match (poligon, ci) {
                (Some(p), _) if p.len() >= 3 => (p.clone(), None),
                (_, Some(i)) => (open_pts(&s[i]).iter().map(|p| [p[0], p[1]]).collect(), Some(i)),
                _ => return Err("Pilih satu string poligon (tertutup) sebagai pemotong, atau gambar poligon dulu.".into()),
            };
            let (mut l2, mut a2) = (Vec::new(), Vec::new());
            let (mut n, mut ndel) = (0, 0);
            for (i, q) in s.iter().enumerate() {
                if Some(i) == cut {
                    if *simpan_pemotong {
                        l2.push(q.pts.clone());
                        a2.push(Some(i));
                    } else {
                        ndel += 1;
                    }
                    continue;
                }
                let mut pcs = tr_split(&q.pts, &r, *sisa_dalam);
                if pcs.len() == 1 && pcs[0].len() == q.pts.len() && pcs[0].iter().zip(&q.pts).all(|(p, k)| dd(*p, *k) < 1e-6) {
                    l2.push(q.pts.clone());
                    a2.push(Some(i));
                    continue;
                }
                if pcs.is_empty() {
                    ndel += 1;
                    continue;
                }
                n += 1;
                if q.closed && pcs.len() > 1 {
                    let b = &pcs[pcs.len() - 1];
                    if dd(pcs[0][0], b[b.len() - 1]) < 1e-6 {
                        let mut b = pcs.pop().unwrap();
                        b.extend_from_slice(&pcs[0][1..]);
                        pcs[0] = b;
                    }
                }
                for p in pcs {
                    l2.push(p);
                    a2.push(Some(i));
                }
            }
            ok(l2, a2, vec![], format!("Trim {} poligon ({n} string dipotong, {ndel} dihapus)", if *sisa_dalam { "di luar" } else { "di dalam" }))
        }
        &Op::Overcut { tol, batas } => {
            let Some(tz) = lk.topo else { return Err("Impor & tampilkan topografi aktual (asbuilt) dulu.".into()) };
            let tol = 0f64.max(if tol == 0.0 || tol.is_nan() { 0.3 } else { tol });
            let ks: Vec<KtS> = s.iter().map(|q| KtS { t: "old", flat: q.flat, closed: q.closed, z: q.z, pts: &q.pts }).collect();
            let kto = kt::kt_make(&ks, true, tz, lk.ktm);
            let (mut l2, mut a2) = (Vec::new(), Vec::new());
            let (mut ncut, mut ndel) = (0, 0);
            for (i, q) in s.iter().enumerate() {
                let pcs = oc_split(&q.pts, tol, tz, if q.flat { kto.as_ref() } else { None });
                if pcs.is_empty() {
                    ndel += 1;
                    continue;
                }
                let air = densify(&q.pts, 2.0).iter().any(|p| {
                    let t = tz(p[0], p[1]);
                    t.is_finite() && p[2] > t + tol
                });
                if !air {
                    l2.push(q.pts.clone());
                    a2.push(Some(i));
                    continue;
                }
                ncut += 1;
                for p in pcs {
                    l2.push(p);
                    a2.push(Some(i));
                }
            }
            // zona overcut: topo aktual lebih rendah dari permukaan desain
            let (mut a, mut v) = (0.0, 0.0);
            let c = 2.0;
            let mut cells: Paths = Vec::new();
            if let Some(gz) = lk.pit {
                let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
                for q in lk.foot.iter().flatten() {
                    x0 = x0.min(q[0]);
                    x1 = x1.max(q[0]);
                    y0 = y0.min(q[1]);
                    y1 = y1.max(q[1]);
                }
                let mut y = y0 + c / 2.0;
                while y < y1 {
                    let mut x = x0 + c / 2.0;
                    while x < x1 {
                        if in_foot(lk.foot, x, y) {
                            let (zd, zt) = (gz(x, y), tz(x, y));
                            if zd.is_finite() && zt.is_finite() && zt < zd - tol {
                                a += c * c;
                                v += (zd - zt) * c * c;
                                let h = c / 2.0;
                                cells.push(kl.to_c(&[[x - h, y - h], [x + h, y - h], [x + h, y + h], [x - h, y + h]]));
                            }
                        }
                        x += c;
                    }
                    y += c;
                }
            }
            let mut nb = 0;
            if batas && !cells.is_empty() {
                let u = kl.c_bool(&cells, &Vec::new(), ClipType::Union);
                let u = kl.c_off(&kl.c_off(&u, 1.5), -1.5);
                for r in u.iter().filter(|r| c_area(r).abs() >= 20.0) {
                    let p: Vec<P3> = kl
                        .ring_of(r)
                        .iter()
                        .map(|p| {
                            let t = tz(p[0], p[1]);
                            [p[0], p[1], if t.is_finite() { t } else { 0.0 }]
                        })
                        .collect();
                    l2.push(close_it(p));
                    a2.push(None);
                    nb += 1;
                }
            }
            Ok(HasilManual { l: l2, asal: a2, sel: vec![], label: format!("Potong overcut ({ncut} string dipotong, {ndel} dihapus)"), overcut: Some((ncut, ndel, a, v, nb)) })
        }
    }
}
