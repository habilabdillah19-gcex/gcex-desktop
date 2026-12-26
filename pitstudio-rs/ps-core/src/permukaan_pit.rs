//! Permukaan & volume pit desain — port persis Pit Studio HTML 0.1.39 `a5_gen.js`: `densify`, `inPoly`/`inFoot`,
//! `surfOf` (string bench → TIN bergaris patah di dalam tapak), `splitTris` (potong segitiga di garis topografi, dipakai
//! `pitMesh`) dan `volOf` (volume galian per bench, sel grid). Fungsi topografi (`topoZ`) diberikan pemanggil sebagai
//! closure supaya pembungkus HTML (batas RL atas `capZ`, permukaan kerja) bisa ditambahkan tanpa mengubah modul ini.

use crate::tin::js_hypot;
use crate::tin_pit::{Grid, TinPit, grid_of, grid_z, tin_from};
use std::collections::HashMap;

/// `densify(pts, step)`: sisipkan titik tiap ≤ `step` m (Z ikut linear).
pub fn densify(pts: &[[f64; 3]], step: f64) -> Vec<[f64; 3]> {
    let mut o = Vec::with_capacity(pts.len());
    if pts.is_empty() {
        return o;
    }
    o.push(pts[0]);
    for i in 1..pts.len() {
        let (a, b) = (pts[i - 1], pts[i]);
        let d = js_hypot(b[0] - a[0], b[1] - a[1]);
        let n = (d / step).ceil();
        let mut k = 1.0;
        while k <= n {
            let t = k / n;
            o.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
            k += 1.0;
        }
    }
    o
}

/// `inPoly(p, r)`: uji titik dalam cincin (genap–ganjil).
pub fn in_poly(p: [f64; 2], r: &[[f64; 2]]) -> bool {
    let mut c = false;
    if r.is_empty() {
        return c;
    }
    let mut j = r.len() - 1;
    for i in 0..r.len() {
        let (a, b) = (r[i], r[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// `inFoot(F, E, N)`: di dalam salah satu cincin tapak.
pub fn in_foot(f: &[Vec<[f64; 2]>], e: f64, n: f64) -> bool {
    f.iter().any(|r| in_poly([e, n], r))
}

/// Permukaan pit: TIN + grid 1 m (`tin.G`).
#[derive(Clone)]
pub struct Permukaan {
    pub tin: TinPit,
    pub g: Grid,
}

fn sel2(v: f64) -> i64 {
    (v * 2.0).floor() as i64
}

/// `surfOf(S, foot, maxE, air)` tanpa garis tutup kontur (string desain baru: crest / toe / floor / road); string `old`
/// (pit impor / Edit pit) memakai `surf_of_kt` dengan predikat `desain::kt::kt_make`.
/// `topo_z` hanya dipakai bila `air` dan ada topografi (`ada_topo`).
pub fn surf_of<'a>(
    s: impl IntoIterator<Item = (&'a str, &'a [[f64; 3]])>,
    foot: &[Vec<[f64; 2]>],
    max_e: f64,
    air: bool,
    ada_topo: bool,
    topo_z: &dyn Fn(f64, f64) -> f64,
    o: [f64; 3],
) -> Result<Permukaan, String> {
    surf_of_kt(s, foot, max_e, air, ada_topo, topo_z, o, None)
}

/// `surfOf` dengan predikat garis tutup kontur a92 `ktMake` (titik string `old` yang kena tidak ikut triangulasi)
#[allow(clippy::too_many_arguments)]
pub fn surf_of_kt<'a>(
    s: impl IntoIterator<Item = (&'a str, &'a [[f64; 3]])>,
    foot: &[Vec<[f64; 2]>],
    max_e: f64,
    air: bool,
    ada_topo: bool,
    topo_z: &dyn Fn(f64, f64) -> f64,
    o: [f64; 3],
    kt: Option<&dyn Fn([f64; 3]) -> bool>,
) -> Result<Permukaan, String> {
    let ah = if air && ada_topo { 2.0 } else { 0.0 };
    let mut l: Vec<Vec<[f64; 3]>> = Vec::new();
    let mut hh: HashMap<(i64, i64), Vec<[f64; 3]>> = HashMap::new();
    let twin = |hh: &HashMap<(i64, i64), Vec<[f64; 3]>>, p: [f64; 3]| -> Option<[f64; 3]> {
        let (cx, cy) = (sel2(p[0]), sel2(p[1]));
        let mut bq = None;
        let mut bd = 0.4;
        for dx in -1..=1 {
            for dy in -1..=1 {
                let Some(a) = hh.get(&(cx + dx, cy + dy)) else { continue };
                for q in a {
                    if (q[2] - p[2]).abs() > 0.05 {
                        continue;
                    }
                    let d = js_hypot(q[0] - p[0], q[1] - p[1]);
                    if d < bd {
                        bd = d;
                        bq = Some(*q);
                    }
                }
            }
        }
        bq
    };
    for (t, pts) in s {
        let d = densify(pts, 2.0);
        let flat = matches!(t, "crest" | "toe" | "floor");
        let tw: Option<Vec<Option<[f64; 3]>>> = if flat { Some(d.iter().map(|p| twin(&hh, *p)).collect()) } else { None };
        let mut cur: Vec<[f64; 3]> = Vec::new();
        macro_rules! flush {
            () => {{
                if cur.len() > 1 {
                    l.push(std::mem::take(&mut cur));
                }
                cur.clear();
            }};
        }
        for i in 0..d.len() {
            let p = d[i];
            if let Some(k) = kt {
                if t == "old" && k(p) {
                    flush!();
                    continue;
                }
            }
            let mut air_p = false;
            if ah > 0.0 {
                let tz = topo_z(p[0], p[1]);
                air_p = tz.is_finite() && p[2] > tz + ah;
            }
            if air_p {
                if ah > 0.0 && !flat {
                    if !cur.is_empty() {
                        l.push(std::mem::take(&mut cur));
                    }
                    cur.clear();
                } else {
                    flush!();
                }
                continue;
            }
            if let Some(tw) = &tw {
                if let Some(q) = tw[i] {
                    // titik rangkap: tutup potongan berjalan tepat di titik kembarannya, lalu lewati
                    if !cur.is_empty() {
                        cur.push(q);
                        flush!();
                    }
                    continue;
                }
                if i > 0 && cur.is_empty() {
                    if let Some(q) = tw[i - 1] {
                        cur.push(q);
                    }
                }
            }
            cur.push(p);
        }
        if flat {
            flush!();
        } else if !cur.is_empty() {
            l.push(cur);
        }
        if flat {
            for p in densify(pts, 0.5) {
                hh.entry((sel2(p[0]), sel2(p[1]))).or_default().push(p);
            }
        }
    }
    let mut tin = tin_from(&l, max_e, true, o)?;
    let mut t2 = Vec::with_capacity(tin.t.len());
    for q in tin.t.chunks_exact(3) {
        let (a, b, c) = (q[0] as usize, q[1] as usize, q[2] as usize);
        let cx = (tin.x[a] + tin.x[b] + tin.x[c]) / 3.0;
        let cy = (tin.y[a] + tin.y[b] + tin.y[c]) / 3.0;
        if in_foot(foot, cx, cy) {
            t2.extend_from_slice(q);
        }
    }
    tin.t = t2;
    let g = grid_of(&tin, Some(1.0));
    Ok(Permukaan { tin, g })
}

/// Hasil `splitTris`: titik lama + titik potong baru, segitiga yang tersisa (bagian `d ≤ 0`).
#[derive(Clone)]
pub struct Potong {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub t: Vec<u32>,
}

/// `splitTris(X, Y, Z, T, dfn)`: segitiga dipotong pada `dfn = 0`; bagian `dfn ≤ 0` dipertahankan.
pub fn split_tris(x: &[f64], y: &[f64], z: &[f64], t: &[u32], dfn: &dyn Fn(usize) -> f64) -> Potong {
    let n0 = x.len();
    let mut d = vec![f64::NAN; n0];
    let (mut nxs, mut nys, mut nzs) = (Vec::new(), Vec::new(), Vec::new());
    let mut e: HashMap<u64, u32> = HashMap::new();
    let mut out: Vec<u32> = Vec::new();
    let dd = |i: usize, d: &mut Vec<f64>| -> f64 {
        if i >= n0 {
            return 0.0;
        }
        let mut v = d[i];
        if v.is_nan() {
            v = dfn(i);
            if v.is_nan() {
                v = -1.0;
            }
            d[i] = v;
        }
        v
    };
    for q in t.chunks_exact(3) {
        let v = [q[0] as usize, q[1] as usize, q[2] as usize];
        let dv = [dd(v[0], &mut d), dd(v[1], &mut d), dd(v[2], &mut d)];
        let neg = dv.map(|w| w <= 0.0);
        let c = neg.iter().filter(|b| **b).count();
        if c == 3 {
            out.extend_from_slice(q);
            continue;
        }
        if c == 0 {
            continue;
        }
        let mut mid = |a: usize, b: usize, d: &mut Vec<f64>| -> u32 {
            let k = if a < b { a as u64 * 4194304 + b as u64 } else { b as u64 * 4194304 + a as u64 };
            if let Some(&r) = e.get(&k) {
                return r;
            }
            let (da, db) = (dd(a, d), dd(b, d));
            let tt = da / (da - db);
            nxs.push(x[a] + (x[b] - x[a]) * tt);
            nys.push(y[a] + (y[b] - y[a]) * tt);
            nzs.push(z[a] + (z[b] - z[a]) * tt);
            let r = (n0 + nxs.len() - 1) as u32;
            e.insert(k, r);
            r
        };
        for r in 0..3 {
            let (a, b, cc) = (v[r], v[(r + 1) % 3], v[(r + 2) % 3]);
            if c == 1 && neg[r] {
                let m1 = mid(a, b, &mut d);
                let m2 = mid(a, cc, &mut d);
                out.extend_from_slice(&[a as u32, m1, m2]);
                break;
            }
            if c == 2 && !neg[(r + 2) % 3] {
                let m1 = mid(b, cc, &mut d);
                let m2 = mid(a, cc, &mut d);
                out.extend_from_slice(&[a as u32, b as u32, m1, a as u32, m1, m2]);
                break;
            }
        }
    }
    let cat = |a: &[f64], b: &[f64]| -> Vec<f64> { a.iter().chain(b).copied().collect() };
    Potong { x: cat(x, &nxs), y: cat(y, &nys), z: cat(z, &nzs), t: out }
}

/// Segitiga yang mungkin dipotong `dfn = 0` dibelah sampai sisi ≤ `sisi` m, supaya garis potongnya tepat: `split_tris`
/// menganggap jarak ke permukaan lain linear, padahal di bibir pit bisa puluhan meter dalam satu segitiga topografi.
pub fn perhalus(m: &Potong, sisi: f64, maks: f64, dfn: &dyn Fn(f64, f64, f64) -> Option<f64>) -> Potong {
    let (mut x, mut y, mut z) = (m.x.clone(), m.y.clone(), m.z.clone());
    let mut tengah: HashMap<(u32, u32), u32> = HashMap::new();
    let mut out = Vec::with_capacity(m.t.len());
    let mut st: Vec<[u32; 3]> = m.t.chunks_exact(3).rev().map(|q| [q[0], q[1], q[2]]).collect();
    while let Some(q) = st.pop() {
        let p = q.map(|i| [x[i as usize], y[i as usize], z[i as usize]]);
        let l = |a: usize, b: usize| (p[a][0] - p[b][0]).hypot(p[a][1] - p[b][1]);
        let k = (0..3).max_by(|&a, &b| l(a, (a + 1) % 3).total_cmp(&l(b, (b + 1) % 3))).unwrap_or(0);
        let c = |a: usize, b: usize| [0, 1, 2].map(|j| (p[a][j] + p[b][j]) / 2.0);
        // None = di luar daerah yang mungkin terpotong
        let v: Vec<Option<bool>> = p.into_iter().chain([c(0, 1), c(1, 2), c(2, 0)]).map(|w| dfn(w[0], w[1], w[2]).map(|d| d <= 0.0)).collect();
        let pj = l(k, (k + 1) % 3);
        let campur = v.iter().any(|w| *w != v[0]);
        if pj <= sisi || v.iter().all(Option::is_none) || (!campur && pj <= maks) {
            out.extend_from_slice(&q);
            continue;
        }
        let (a, b, o) = (q[k], q[(k + 1) % 3], q[(k + 2) % 3]);
        let t = *tengah.entry((a.min(b), a.max(b))).or_insert_with(|| {
            let g = c(k, (k + 1) % 3);
            x.push(g[0]);
            y.push(g[1]);
            z.push(g[2]);
            x.len() as u32 - 1
        });
        st.push([t, b, o]);
        st.push([a, t, o]);
    }
    Potong { x, y, z, t: out }
}

/// Bagian pit di bawah topografi (`pitMesh`): tanpa topografi permukaan dipakai utuh.
pub fn potong_topo(tin: &TinPit, ada_topo: bool, topo_z: &dyn Fn(f64, f64) -> f64) -> Potong {
    if !ada_topo {
        return Potong { x: tin.x.clone(), y: tin.y.clone(), z: tin.z.clone(), t: tin.t.clone() };
    }
    split_tris(&tin.x, &tin.y, &tin.z, &tin.t, &|i| {
        let tz = topo_z(tin.x[i], tin.y[i]);
        if tz.is_finite() { tin.z[i] - tz - 0.02 } else { -1.0 }
    })
}

/// Volume per rentang RL bench.
#[derive(Clone, Debug, PartialEq)]
pub struct BarisVolume {
    pub lo: f64,
    pub hi: f64,
    pub v: f64,
}

/// Hasil `volOf`.
#[derive(Clone, Debug, Default)]
pub struct Volume {
    pub tot: f64,
    pub area: f64,
    pub cell: f64,
    pub rows: Vec<BarisVolume>,
}

/// `volOf(R0)`: galian = topografi (dibatasi `cap` bila ada) − permukaan pit, sel grid di dalam tapak.
/// `zmin` = RL lantai hasil (`RES.zmin`), `h` = tinggi bench (`PN().H`).
pub fn vol_of(foot: &[Vec<[f64; 2]>], g: &Grid, zmin: f64, h: f64, topo_z: &dyn Fn(f64, f64) -> f64, cap: Option<&dyn Fn(f64, f64) -> f64>) -> Volume {
    let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for r in foot {
        for p in r {
            x0 = x0.min(p[0]);
            x1 = x1.max(p[0]);
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
    }
    let cell = 0.5f64.max((((x1 - x0) * (y1 - y0) / 600000.0).sqrt() * 2.0).ceil() / 2.0);
    let mut out = Volume { cell, ..Default::default() };
    let zb = zmin; // generator selalu memberi zmin berhingga
    let mut bins: Vec<(i64, f64)> = Vec::new(); // urutan sisip seperti Map JS; diurutkan di akhir
    let mut idx: HashMap<i64, usize> = HashMap::new();
    let mut y = y0 + cell / 2.0;
    while y < y1 {
        let mut x = x0 + cell / 2.0;
        while x < x1 {
            if in_foot(foot, x, y) {
                let zp = grid_z(g, x, y);
                if zp.is_finite() {
                    out.area += cell * cell;
                    let mut zt = topo_z(x, y);
                    if let Some(cf) = cap {
                        if zt.is_finite() {
                            let c = cf(x, y);
                            if c.is_finite() {
                                zt = zt.min(c);
                            }
                        }
                    }
                    if zt.is_finite() && zt > zp {
                        out.tot += (zt - zp) * cell * cell;
                        let mut k = ((zp - zb) / h).floor() as i64;
                        loop {
                            let lo = zb + k as f64 * h;
                            let hi = lo + h;
                            if lo >= zt {
                                break;
                            }
                            let ov = hi.min(zt) - lo.max(zp);
                            if ov > 0.0 {
                                let j = *idx.entry(k).or_insert_with(|| {
                                    bins.push((k, 0.0));
                                    bins.len() - 1
                                });
                                bins[j].1 += ov * cell * cell;
                            }
                            k += 1;
                        }
                    }
                }
            }
            x += cell;
        }
        y += cell;
    }
    bins.sort_by_key(|b| b.0);
    out.rows = bins.into_iter().map(|(k, v)| BarisVolume { lo: zb + k as f64 * h, hi: zb + (k + 1) as f64 * h, v }).collect();
    out
}
