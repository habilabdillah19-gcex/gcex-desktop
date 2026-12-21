//! a92 Pit Studio HTML 0.1.39 — garis tutup kontur pada pit impor / pit hasil Edit pit: `ktDeep`, `ktTopoLine`, `ktRuns`,
//! `ktMouthSegs` (tali mulut jalan), `KTM` (tali mulut jalan yang sudah digeser runResize) dan `ktMake` (predikat: titik
//! string `old` pada garis tutup tidak ikut triangulasi permukaan). String tidak diubah.

use super::halus::densify;
use super::klip::{hypot, js_round};
use std::collections::{HashMap, HashSet};

type P3 = [f64; 3];

/// string untuk penilaian a92 (objek string JS: t, flat, closed, z, pts)
pub struct KtS<'a> {
    pub t: &'a str,
    pub flat: bool,
    pub closed: bool,
    pub z: f64,
    pub pts: &'a [P3],
}

/// `KTM`: tali mulut jalan yang digeser alat edit (a, b, RL)
#[derive(Clone, Debug, PartialEq)]
pub struct KtM {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub z: f64,
}

/// `ktmAdd(a,b,z)` (maks. 300 terakhir)
pub fn ktm_add(ktm: &mut Vec<KtM>, a: [f64; 2], b: [f64; 2], z: f64) {
    ktm.push(KtM { a, b, z });
    if ktm.len() > 300 {
        let n = ktm.len() - 300;
        ktm.drain(0..n);
    }
}

/// `ktDeep(S)`: pit memang punya string datar lama yang jelas di bawah topo
fn kt_deep(s: &[KtS], tz: &dyn Fn(f64, f64) -> f64) -> bool {
    let (mut n, mut d) = (0usize, 0usize);
    for q in s {
        if q.t != "old" || !q.flat {
            continue;
        }
        let mut i = 0;
        while i < q.pts.len() {
            let p = q.pts[i];
            let z = tz(p[0], p[1]);
            if z.is_finite() {
                n += 1;
                if p[2] < z - 1.0 {
                    d += 1;
                }
            }
            i += 4;
        }
    }
    n > 20 && d as f64 >= 0.15 * n as f64
}

fn kt_topo_line(s: &KtS, ktd: bool, tz: &dyn Fn(f64, f64) -> f64) -> bool {
    if !ktd || s.t != "old" || s.flat || !s.closed || s.pts.len() < 4 {
        return false;
    }
    let (mut a, mut b) = (1e9f64, -1e9f64);
    for p in s.pts {
        let z = tz(p[0], p[1]);
        if !z.is_finite() || (p[2] - z).abs() > 0.08 {
            return false;
        }
        a = a.min(p[2]);
        b = b.max(p[2]);
    }
    b - a > 0.5
}

/// `ktRuns(s)`: potongan garis tutup kontur pada string (None = bukan kandidat)
fn kt_runs(s: &KtS, ktd: bool, tz: &dyn Fn(f64, f64) -> f64) -> Option<Vec<Vec<P3>>> {
    if s.t == "old" && !s.flat && s.closed {
        return Some(if kt_topo_line(s, ktd, tz) { vec![densify(s.pts, 1.0)] } else { Vec::new() });
    }
    if s.t != "old" || !s.flat || !s.closed || s.pts.len() < 8 {
        return None;
    }
    let p = s.pts;
    let n = p.len();
    let dz = |q: P3| -> f64 {
        let z = tz(q[0], q[1]);
        if z.is_finite() { q[2] - z } else { f64::NAN }
    };
    let mut g = vec![false; n];
    let mut deep = 0usize;
    for k in 0..n {
        let e = dz(p[k]);
        if e.abs() < 0.3 {
            g[k] = true;
        } else if e < -1.0 {
            deep += 1;
        }
    }
    let mut r: Vec<Vec<P3>> = Vec::new();
    if deep as f64 >= 0.15 * n as f64 {
        let mut k = 0;
        while k < n {
            if !g[k] {
                k += 1;
                continue;
            }
            let mut e = k;
            while e + 1 < n && g[e + 1] {
                e += 1;
            }
            if e > k {
                let q = densify(&p[k..=e], 1.0);
                let l = q.len() - 1;
                let mut ok = l >= 8;
                let mut m = 1;
                while ok && m + 1 < q.len() {
                    let v = dz(q[m]);
                    if !(v.abs() < 2.5) {
                        ok = false;
                    }
                    m += 1;
                }
                if ok {
                    r.push(q[1..q.len() - 1].to_vec());
                }
            }
            k = e + 1;
        }
        let og = |q: P3| -> bool {
            let z = tz(q[0], q[1]);
            z.is_finite() && q[2] <= z + 0.25 && q[2] >= z - 2.0
        };
        let mut sp: Vec<f64> = (1..n).map(|i| hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1])).collect();
        sp.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let dense = sp[sp.len() >> 1] <= 2.2;
        if dense {
            for i in 1..n {
                let (a, b) = (p[i - 1], p[i]);
                if hypot(b[0] - a[0], b[1] - a[1]) < 6.0 || !og(a) || !og(b) {
                    continue;
                }
                let q = densify(&[a, b], 1.0);
                if q.len() > 4 {
                    r.push(q[1..q.len() - 1].to_vec());
                }
            }
        }
    }
    Some(r)
}

/// `ktMouthSegs(S)`: indeks string → titik akhir ruas tali mulut jalan (ruas ≥ 8 m diapit ruas ≤ 3 m pada cincin datar rapat
/// yang memotong string jalan lama)
pub fn kt_mouth_segs(s: &[KtS]) -> HashMap<usize, HashSet<usize>> {
    let mut m: HashMap<usize, HashSet<usize>> = HashMap::new();
    struct Rd<'a> {
        p: &'a [P3],
        x0: f64,
        x1: f64,
        y0: f64,
        y1: f64,
    }
    let mut rd: Vec<Rd> = Vec::new();
    for q in s {
        if q.t != "old" || q.flat || q.pts.len() < 2 {
            continue;
        }
        let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        for p in q.pts {
            x0 = x0.min(p[0]);
            x1 = x1.max(p[0]);
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
        rd.push(Rd { p: q.pts, x0, x1, y0, y1 });
    }
    if rd.is_empty() {
        return m;
    }
    let x = |a: P3, b: P3, c: P3, d: P3| -> bool {
        let r = [b[0] - a[0], b[1] - a[1]];
        let q = [d[0] - c[0], d[1] - c[1]];
        let den = r[0] * q[1] - r[1] * q[0];
        if den.abs() < 1e-12 {
            return false;
        }
        let t = ((c[0] - a[0]) * q[1] - (c[1] - a[1]) * q[0]) / den;
        let u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den;
        t > 0.02 && t < 0.98 && (0.0..=1.0).contains(&u)
    };
    for (si, q) in s.iter().enumerate() {
        if q.t != "old" || !q.flat || !q.closed || q.pts.len() < 12 {
            continue;
        }
        let p = q.pts;
        let mm = p.len() - 1;
        let sp: Vec<f64> = (1..=mm).map(|i| hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1])).collect();
        let mut so = sp.clone();
        so.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if so[so.len() >> 1] > 2.2 {
            continue;
        }
        for i in 1..=mm {
            if sp[i - 1] < 8.0 || sp[(i + mm - 2) % mm] > 3.0 || sp[i % mm] > 3.0 {
                continue;
            }
            let (a, b) = (p[i - 1], p[i]);
            let mut hit = false;
            for r in &rd {
                if a[0].max(b[0]) < r.x0 || a[0].min(b[0]) > r.x1 || a[1].max(b[1]) < r.y0 || a[1].min(b[1]) > r.y1 {
                    continue;
                }
                for k in 1..r.p.len() {
                    if x(a, b, r.p[k - 1], r.p[k]) {
                        hit = true;
                        break;
                    }
                }
                if hit {
                    break;
                }
            }
            if hit {
                m.entry(si).or_default().insert(i);
            }
        }
    }
    m
}

/// hasil `ktMake`: grid 2 m berisi ruas garis tutup (a, b, toleransi)
pub struct Kt {
    g: HashMap<(i64, i64), Vec<(P3, P3, f64)>>,
}

impl Kt {
    /// titik `p` berada pada garis tutup (RL ±0,05, jarak < toleransi)
    pub fn kena(&self, p: P3) -> bool {
        let Some(q) = self.g.get(&((p[0] / 2.0).floor() as i64, (p[1] / 2.0).floor() as i64)) else { return false };
        for &(a, b, tl) in q {
            let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
            let l = vx * vx + vy * vy;
            let mut t = if l != 0.0 { ((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / l } else { 0.0 };
            t = 0f64.max(1f64.min(t));
            if (a[2] + (b[2] - a[2]) * t - p[2]).abs() > 0.05 {
                continue;
            }
            if hypot(p[0] - a[0] - t * vx, p[1] - a[1] - t * vy) < tl {
                return true;
            }
        }
        false
    }
}

/// `ktMake(S)` (None = tidak ada garis tutup, atau tanpa topografi)
pub fn kt_make(s: &[KtS], ada_topo: bool, tz: &dyn Fn(f64, f64) -> f64, ktm: &[KtM]) -> Option<Kt> {
    if !ada_topo {
        return None;
    }
    // KTD global: hanya diperbarui bila S.length > 3 (pemanggil selalu memberi seluruh pit)
    let ktd = s.len() > 3 && kt_deep(s, tz);
    const CS: f64 = 2.0;
    let mut g: HashMap<(i64, i64), Vec<(P3, P3, f64)>> = HashMap::new();
    let mut any = false;
    let mo = if s.len() > 3 { kt_mouth_segs(s) } else { HashMap::new() };
    for (si, q) in s.iter().enumerate() {
        let mut r = kt_runs(q, ktd, tz);
        if let Some(h) = mo.get(&si) {
            let mut rr = r.unwrap_or_default();
            let mut ii: Vec<usize> = h.iter().copied().collect();
            ii.sort_unstable();
            for i in ii {
                let d = densify(&[q.pts[i - 1], q.pts[i]], 1.0);
                if d.len() > 4 {
                    rr.push(d[1..d.len() - 1].to_vec());
                }
            }
            r = Some(rr);
        }
        let Some(r) = r else { continue };
        for pp in &r {
            for i in 1..pp.len() {
                let (a, b) = (pp[i - 1], pp[i]);
                any = true;
                let x0 = (a[0].min(b[0]) / CS).floor() as i64;
                let x1 = (a[0].max(b[0]) / CS).floor() as i64;
                let y0 = (a[1].min(b[1]) / CS).floor() as i64;
                let y1 = (a[1].max(b[1]) / CS).floor() as i64;
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        g.entry((x, y)).or_default().push((a, b, 0.05));
                    }
                }
            }
        }
    }
    if !ktm.is_empty() {
        let mut vh: HashSet<(i64, i64, i64)> = HashSet::new();
        for q in s {
            if q.t != "old" || !q.flat {
                continue;
            }
            let zk = js_round(q.z * 10.0) as i64;
            for p in q.pts {
                vh.insert((js_round(p[0]) as i64, js_round(p[1]) as i64, zk));
            }
        }
        let has = |p: [f64; 2], z: f64| -> bool {
            let zk = js_round(z * 10.0) as i64;
            let (x, y) = (js_round(p[0]) as i64, js_round(p[1]) as i64);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if vh.contains(&(x + dx, y + dy, zk)) {
                        return true;
                    }
                }
            }
            false
        };
        for m in ktm {
            if !has(m.a, m.z) || !has(m.b, m.z) {
                continue;
            }
            let p = densify(&[[m.a[0], m.a[1], m.z], [m.b[0], m.b[1], m.z]], 1.0);
            if p.len() < 5 {
                continue;
            }
            for i in 2..p.len() - 1 {
                let (a, b) = (p[i - 1], p[i]);
                any = true;
                let x0 = ((a[0].min(b[0]) - 0.5) / CS).floor() as i64;
                let x1 = ((a[0].max(b[0]) + 0.5) / CS).floor() as i64;
                let y0 = ((a[1].min(b[1]) - 0.5) / CS).floor() as i64;
                let y1 = ((a[1].max(b[1]) + 0.5) / CS).floor() as i64;
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        g.entry((x, y)).or_default().push((a, b, 0.5));
                    }
                }
            }
        }
    }
    if any { Some(Kt { g }) } else { None }
}
