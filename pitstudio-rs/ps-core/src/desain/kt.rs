//! a92 Pit Studio HTML 0.1.39 — garis tutup kontur pada pit impor / pit hasil Edit pit: `ktDeep`, `ktTopoLine`, `ktRuns`,
//! `ktMouthSegs` (tali mulut jalan), `KTM` (tali mulut jalan yang sudah digeser runResize) dan `ktMake` (predikat: titik
//! string `old` pada garis tutup tidak ikut triangulasi permukaan), `ktRestore` (cincin dipulihkan saat impor) dan
//! `ktFootRings` (tapak bench terbuka).

use super::batas::OldS;
use super::halus::densify;
use super::klip::{Kl, hypot, in_poly, js_round};
use crate::ekspor_pit::{Lingkungan, xc_topo_path};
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

// ---------- pemulihan garis tutup saat impor (`ktIdx`, `ktRestore`) & tapak bench terbuka (`ktFootRings`) ----------

/// `ktIdx(s)`: rentang indeks titik [i, j] garis tutup (titik temu cincin dengan topo)
fn kt_idx(s: &OldS, tz: &dyn Fn(f64, f64) -> f64) -> Vec<(usize, usize)> {
    if !s.flat || !s.closed || s.pts.len() < 8 {
        return Vec::new();
    }
    let p = &s.pts;
    let n = p.len();
    let e: Vec<f64> = p
        .iter()
        .map(|q| {
            let z = tz(q[0], q[1]);
            if z.is_finite() { q[2] - z } else { f64::NAN }
        })
        .collect();
    let deep = e.iter().filter(|e| !(e.abs() < 0.3) && **e < -1.0).count();
    if (deep as f64) < 0.15 * n as f64 {
        return Vec::new();
    }
    let g = |k: usize| e[k].abs() < 0.3;
    let sp = |m: usize| hypot(p[m][0] - p[m - 1][0], p[m][1] - p[m - 1][1]);
    let mut o: Vec<(usize, usize)> = Vec::new();
    let mut k = 0;
    while k < n {
        if !g(k) {
            k += 1;
            continue;
        }
        let mut a = k;
        while a + 1 < n && g(a + 1) {
            a += 1;
        }
        if a > k {
            let mut l = 0.0;
            for m in k + 1..=a {
                l += sp(m);
            }
            if l >= 8.0 {
                o.push((k, a));
            }
        }
        k = a + 1;
    }
    let og = |k: usize| e[k] <= 0.25 && e[k] >= -2.0;
    for i in 1..n {
        if sp(i) < 6.0 || !og(i - 1) || !og(i) {
            continue;
        }
        if !o.iter().any(|q| q.0 <= i - 1 && q.1 >= i) {
            o.push((i - 1, i));
        }
    }
    o.sort_by_key(|q| q.0);
    o
}

/// `prep(s)`: cincin 2D + panjang kumulatif
struct Cincin {
    r: Vec<[f64; 2]>,
    c: Vec<f64>,
    l: f64,
}
impl Cincin {
    fn dari(r: Vec<[f64; 2]>) -> Self {
        let mut c = vec![0.0];
        for i in 0..r.len() {
            let (p, q) = (r[i], r[(i + 1) % r.len()]);
            c.push(c[i] + hypot(q[0] - p[0], q[1] - p[1]));
        }
        Cincin { l: c[r.len()], r, c }
    }
    fn dari_pts(p: &[P3]) -> Self {
        Self::dari(p[..p.len() - 1].iter().map(|q| [q[0], q[1]]).collect())
    }
    /// jarak dan panjang busur titik terdekat
    fn proj(&self, p: P3) -> (f64, f64) {
        let (mut bd, mut bt) = (1e18, 0.0);
        let m = self.r.len();
        for i in 0..m {
            let (a, b) = (self.r[i], self.r[(i + 1) % m]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
            let t = 0f64.max(1f64.min(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2));
            let d = hypot(p[0] - a[0] - dx * t, p[1] - a[1] - dy * t);
            if d < bd {
                bd = d;
                bt = self.c[i] + l2.sqrt() * t;
            }
        }
        (bd, bt)
    }
    fn at(&self, t: f64) -> [f64; 2] {
        let t = ((t % self.l) + self.l) % self.l;
        let m = self.r.len();
        let (mut lo, mut hi) = (0, m);
        while hi - lo > 1 {
            let mid = (lo + hi) >> 1;
            if self.c[mid] <= t { lo = mid } else { hi = mid }
        }
        let (a, b) = (self.r[lo], self.r[(lo + 1) % m]);
        let l = self.c[lo + 1] - self.c[lo];
        let l = if l == 0.0 { 1e-9 } else { l };
        let u = (t - self.c[lo]) / l;
        [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
    }
}

/// `ktRestore(S)`: bagian cincin bench yang hilang di udara (ditutup kontur / tali lurus saat diekspor) digambar lagi sejajar
/// cincin utuh tepat di bawahnya. Dijalankan setiap `oldS` di HTML. → jumlah garis tutup yang dipulihkan.
pub(crate) fn kt_restore(kl: &Kl, s: &mut [OldS], tz: &dyn Fn(f64, f64) -> f64) -> usize {
    let mut f: Vec<usize> = (0..s.len()).filter(|&i| s[i].flat && s[i].closed && s[i].pts.len() >= 8).collect();
    f.sort_by(|&a, &b| s[a].z.partial_cmp(&s[b].z).unwrap().then(s[a].area.partial_cmp(&s[b].area).unwrap()));
    let mut nfix = 0;
    let mut done: Vec<usize> = Vec::new();
    for si in f {
        let ii = kt_idx(&s[si], tz);
        if ii.is_empty() {
            done.push(si);
            continue;
        }
        let q = &s[si];
        let refi = done.iter().rev().copied().find(|&k| {
            let r = &s[k];
            !(r.z > q.z + 0.05 || ((r.z - q.z).abs() < 0.05 && r.area >= q.area) || q.z - r.z > 30.0)
                && kt_idx(r, tz).is_empty()
                && Cincin::dari_pts(&r.pts).proj(q.pts[ii[0].0]).0 <= 40.0
        });
        done.push(si);
        let Some(refi) = refi else { continue };
        let rp = &s[refi].pts;
        let rr = Cincin::dari_pts(rp);
        let p = &q.pts;
        let sd = |v: P3| {
            let d = rr.proj(v).0;
            if in_poly([v[0], v[1]], rp) { -d } else { d }
        };
        let mut np: Vec<P3> = Vec::new();
        let (mut pos, mut fixed) = (0, 0);
        for (i, j) in ii {
            for k in pos..=i {
                np.push(p[k]);
            }
            pos = j;
            let (a, b) = (sd(p[i]), sd(p[j]));
            let dm = (a + b) / 2.0;
            let mut r2: Option<Cincin> = None;
            if (a - b).abs() <= 6.0 {
                let rc = vec![kl.to_c(&rp[..rp.len() - 1])];
                let o = if dm.abs() < 0.05 { rc } else { kl.c_off(&rc, dm) };
                let mut bd = 1e18;
                for r in o.iter().map(|r| kl.ring_of(r)).filter(|r| r.len() >= 3) {
                    let q = Cincin::dari(r);
                    let e = q.proj(p[i]).0 + q.proj(p[j]).0;
                    if e < bd {
                        bd = e;
                        r2 = Some(q);
                    }
                }
                if bd > 12.0 {
                    r2 = None;
                }
            }
            let (mut seg, mut air): (Vec<P3>, usize) = (Vec::new(), 0);
            if let Some(r2) = &r2 {
                let (ta, tb) = (r2.proj(p[i]).1, r2.proj(p[j]).1);
                let fw = ((tb - ta) % r2.l + r2.l) % r2.l;
                let mut lc = 0.0;
                for m in i + 1..=j {
                    lc += hypot(p[m][0] - p[m - 1][0], p[m][1] - p[m - 1][1]);
                }
                let build = |len: f64| {
                    let n = 2f64.max((len.abs() / 2.0).ceil());
                    let (a0, b0) = (r2.at(ta), r2.at(tb));
                    let ea = [p[i][0] - a0[0], p[i][1] - a0[1]];
                    let eb = [p[j][0] - b0[0], p[j][1] - b0[1]];
                    let bl = 12f64.min(len.abs() / 2.0);
                    let (mut seg, mut air) = (Vec::new(), 0usize);
                    let mut m = 1.0;
                    while m < n {
                        let u = m / n;
                        let c = r2.at(ta + len * u);
                        let (la, lb) = (len.abs() * u, len.abs() * (1.0 - u));
                        let wa = if la < bl { 1.0 - la / bl } else { 0.0 };
                        let wb = if lb < bl { 1.0 - lb / bl } else { 0.0 };
                        let x = [c[0] + ea[0] * wa + eb[0] * wb, c[1] + ea[1] * wa + eb[1] * wb, q.z];
                        let z = tz(x[0], x[1]);
                        if !z.is_finite() || x[2] > z + 0.05 {
                            air += 1;
                        }
                        seg.push(x);
                        m += 1.0;
                    }
                    let f = if seg.is_empty() { 0.0 } else { air as f64 / seg.len() as f64 };
                    (seg, air, len, f)
                };
                let mut c: Vec<_> = [build(fw), build(fw - r2.l)].into_iter().filter(|c| c.2.abs() <= 3.0 * lc + 20.0).collect();
                c.sort_by(|x, y| y.3.partial_cmp(&x.3).unwrap());
                if let Some(c) = c.into_iter().next() {
                    seg = c.0;
                    air = c.1;
                }
            }
            if seg.len() < 2 || (air as f64) < 0.7 * seg.len() as f64 || a.abs() > 80.0 || b.abs() > 80.0 {
                for k in i + 1..j {
                    np.push(p[k]);
                }
                continue;
            }
            np.extend(seg);
            fixed += 1;
        }
        np.extend_from_slice(&p[pos..]);
        if fixed > 0 && np.len() >= 8 {
            let n = np.len();
            np[n - 1] = np[0];
            let mut a = 0.0;
            for i in 0..n - 1 {
                a += np[i][0] * np[i + 1][1] - np[i + 1][0] * np[i][1];
            }
            s[si].area = (a / 2.0).abs();
            s[si].pts = np;
            nfix += fixed;
        }
    }
    nfix
}

/// `ktFootRings(S)`: potongan bench datar terbuka (≥ 8 m) pada RL yang sama dirangkai dan celahnya ditutup mengikuti kontur topo
/// → poligon tapak tambahan. `s` = (RL, titik) string `old` datar.
pub(crate) fn kt_foot_rings(s: &[(f64, &[P3])], tz: &dyn Fn(f64, f64) -> f64) -> Vec<Vec<[f64; 2]>> {
    let mut g: Vec<(i64, Vec<Vec<[f64; 2]>>)> = Vec::new();
    for &(z, p) in s {
        if p.len() < 3 {
            continue;
        }
        let (a, b) = (p[0], p[p.len() - 1]);
        if hypot(a[0] - b[0], a[1] - b[1]) <= 0.5 {
            continue;
        }
        let mut l = 0.0;
        for i in 1..p.len() {
            l += hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]);
        }
        if l < 8.0 {
            continue;
        }
        let k = js_round(z * 10.0) as i64;
        let v = p.iter().map(|q| [q[0], q[1]]).collect();
        match g.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1.push(v),
            None => g.push((k, vec![v])),
        }
    }
    let lk = Lingkungan { topo_z: Some(tz), potong: true, tutup: true, kait: true };
    let join = |a: [f64; 2], b: [f64; 2], z: f64| -> Vec<[f64; 2]> {
        xc_topo_path([a[0], a[1], z], [b[0], b[1], z], z, &lk).unwrap_or_default().iter().map(|q| [q[0], q[1]]).collect()
    };
    let dd = |a: [f64; 2], b: [f64; 2]| hypot(a[0] - b[0], a[1] - b[1]);
    let mut out = Vec::new();
    for (k, p) in &g {
        let z = *k as f64 / 10.0;
        let mut used = vec![false; p.len()];
        for i in 0..p.len() {
            if used[i] {
                continue;
            }
            used[i] = true;
            let mut r = p[i].clone();
            // potongan yang menempel di kepala rantai (< 1 m) disambung dulu
            for _ in 0..p.len() {
                let mut hit: Option<(usize, bool)> = None;
                for (j, q) in p.iter().enumerate() {
                    if used[j] {
                        continue;
                    }
                    if dd(r[0], q[q.len() - 1]) < 1.0 {
                        hit = Some((j, false));
                        break;
                    }
                    if dd(r[0], q[0]) < 1.0 {
                        hit = Some((j, true));
                        break;
                    }
                }
                let Some((j, rev)) = hit else { break };
                used[j] = true;
                let mut n = p[j].clone();
                if rev {
                    n.reverse();
                }
                n.pop();
                n.extend(r);
                r = n;
            }
            for _ in 0..p.len() + 1 {
                let e = r[r.len() - 1];
                let mut bj: Option<(usize, bool)> = None;
                let mut bd = dd(e, r[0]);
                for (j, q) in p.iter().enumerate() {
                    if used[j] {
                        continue;
                    }
                    let (d0, d1) = (dd(e, q[0]), dd(e, q[q.len() - 1]));
                    if d0 < bd {
                        bd = d0;
                        bj = Some((j, false));
                    }
                    if d1 < bd {
                        bd = d1;
                        bj = Some((j, true));
                    }
                }
                let Some((j, rev)) = bj else {
                    let q = join(e, r[0], z);
                    r.extend(q);
                    break;
                };
                used[j] = true;
                let mut n = p[j].clone();
                if rev {
                    n.reverse();
                }
                r.extend(join(e, n[0], z));
                r.extend(n);
            }
            if r.len() >= 4 {
                let mut a = 0.0;
                for m in 0..r.len() {
                    let (p, q) = (r[m], r[(m + 1) % r.len()]);
                    a += p[0] * q[1] - q[0] * p[1];
                }
                if a.abs() / 2.0 > 20.0 {
                    out.push(r);
                }
            }
        }
    }
    out
}
