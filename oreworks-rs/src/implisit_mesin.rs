//! Mesin Studio Implisit (port GC-Ex `imBuild`, HTML Ore Works 0.29+): bidang rata-rata HW / FW, RBF thin-plate
//! teregularisasi per permukaan, selubung (hull) per kelompok strike, pinch-out, struktur (dip / dip azimuth),
//! potong topografi, mesh tertutup + validasi (interval di dalam solid, ekstrapolasi, RMS kontak).
//!
//! Titik masukan `[x, y, z, f]`: f = 0 string kontrol, 1 kontak bor, 2 titik sambung cabang.
use indexmap::IndexMap;

pub type P4 = [f64; 4];

/// `eig3`: Jacobi 3×3 simetris → (nilai, vektor kolom)
pub fn eig3(c: &[[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut a = *c;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..50 {
        let (mut p, mut q, mut mx) = (0usize, 1usize, a[0][1].abs());
        if a[0][2].abs() > mx {
            mx = a[0][2].abs();
            p = 0;
            q = 2;
        }
        if a[1][2].abs() > mx {
            mx = a[1][2].abs();
            p = 1;
            q = 2;
        }
        if mx < 1e-12 {
            break;
        }
        let th = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
        let t = (if th >= 0.0 { 1.0 } else { -1.0 }) / (th.abs() + (th * th + 1.0).sqrt());
        let c = 1.0 / (t * t + 1.0).sqrt();
        let s = t * c;
        for k in 0..3 {
            let (akp, akq) = (a[k][p], a[k][q]);
            a[k][p] = c * akp - s * akq;
            a[k][q] = s * akp + c * akq;
        }
        for k in 0..3 {
            let (apk, aqk) = (a[p][k], a[q][k]);
            a[p][k] = c * apk - s * aqk;
            a[q][k] = s * apk + c * aqk;
        }
        for row in v.iter_mut() {
            let (vkp, vkq) = (row[p], row[q]);
            row[p] = c * vkp - s * vkq;
            row[q] = s * vkp + c * vkq;
        }
    }
    let vec = [0, 1, 2].map(|j| [v[0][j], v[1][j], v[2][j]]);
    ([a[0][0], a[1][1], a[2][2]], vec)
}

/// kovarians titik terhadap pusatnya
pub fn kovarians(p: &[[f64; 3]]) -> ([f64; 3], [[f64; 3]; 3]) {
    let n = p.len().max(1) as f64;
    let c = [0, 1, 2].map(|i| p.iter().map(|q| q[i]).sum::<f64>() / n);
    let mut m = [[0.0; 3]; 3];
    for q in p {
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += (q[i] - c[i]) * (q[j] - c[j]);
            }
        }
    }
    (c, m)
}

/// `imDespike`: buang titik runcing (sudut < 60°) di string; (titik, jumlah dibuang)
pub fn despike(p: &[[f64; 3]]) -> (Vec<[f64; 3]>, usize) {
    let mut o = Vec::new();
    let mut n = 0;
    for i in 0..p.len() {
        if i > 0 && i < p.len() - 1 {
            let (a, v, b) = (p[i - 1], p[i], p[i + 1]);
            let u = [a[0] - v[0], a[1] - v[1], a[2] - v[2]];
            let w = [b[0] - v[0], b[1] - v[1], b[2] - v[2]];
            let (lu, lw) = (hyp3(u), hyp3(w));
            if lu > 1e-6 && lw > 1e-6 && (u[0] * w[0] + u[1] * w[1] + u[2] * w[2]) / (lu * lw) > 0.5 {
                n += 1;
                continue;
            }
        }
        o.push(p[i]);
    }
    (o, n)
}

pub fn hyp3(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// bidang kerja (`imFrame`): pusat c, normal n (HW di sisi +n), u mendatar, v ke atas
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kerangka {
    pub c: [f64; 3],
    pub n: [f64; 3],
    pub u: [f64; 3],
    pub v: [f64; 3],
}

impl Kerangka {
    pub fn loc(&self, p: &P4) -> P4 {
        let e = [p[0] - self.c[0], p[1] - self.c[1], p[2] - self.c[2]];
        let d = |a: [f64; 3]| a[0] * e[0] + a[1] * e[1] + a[2] * e[2];
        [d(self.u), d(self.v), d(self.n), p[3]]
    }
    pub fn xyz(&self, s: f64, d: f64, w: f64) -> [f64; 3] {
        let c = self.c;
        [0, 1, 2].map(|i| c[i] + self.u[i] * s + self.v[i] * d + self.n[i] * w)
    }
}

/// parameter bangun (`IMDEF` + `d.p`)
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub min_t: f64,
    pub pin_d: f64,
    /// None = otomatis (`aoi` null / '')
    pub aoi: Option<f64>,
    pub res: f64,
    pub smo: f64,
    pub rob: bool,
    pub top: String,
    pub ori: String,
    pub dip: f64,
    pub ddir: f64,
    pub a_s: f64,
    pub a_d: f64,
    pub pitch: f64,
    pub adp: bool,
    pub adp_k: f64,
    pub join: bool,
    pub join_d: f64,
    pub src: String,
    pub str_: bool,
    pub str_r: f64,
    /// None = otomatis; Some(0) = tanpa batas
    pub t_cap: Option<f64>,
}

impl Default for Param {
    fn default() -> Self {
        Param {
            min_t: 1.0,
            pin_d: 5.0,
            aoi: None,
            res: 2.0,
            smo: 1.0,
            rob: true,
            top: "topo".into(),
            ori: "auto".into(),
            dip: 60.0,
            ddir: 0.0,
            a_s: 50.0,
            a_d: 50.0,
            pitch: 0.0,
            adp: false,
            adp_k: 4.0,
            join: true,
            join_d: 30.0,
            src: "both".into(),
            str_: true,
            str_r: 25.0,
            t_cap: None,
        }
    }
}

/// `+x||d`
fn or(x: f64, d: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        d
    } else {
        x
    }
}

pub fn frame(h: &[P4], w: &[P4], p: &Param) -> Kerangka {
    let a: Vec<[f64; 3]> = h.iter().chain(w.iter()).map(|q| [q[0], q[1], q[2]]).collect();
    let n = a.len() as f64;
    let mut c = [0.0; 3];
    for q in &a {
        for i in 0..3 {
            c[i] += q[i];
        }
    }
    c = c.map(|v| v / n);
    let mut cm = [[0.0; 3]; 3];
    for q in &a {
        let e = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
        for i in 0..3 {
            for j in 0..3 {
                cm[i][j] += e[i] * e[j];
            }
        }
    }
    let (val, vec) = eig3(&cm);
    let dot = |v: [f64; 3], q: &P4| v[0] * (q[0] - c[0]) + v[1] * (q[1] - c[1]) + v[2] * (q[2] - c[2]);
    let mean = |v: [f64; 3], l: &[P4]| l.iter().map(|q| dot(v, q)).sum::<f64>() / l.len() as f64;
    let mut best = -1.0;
    let mut nr = [0.0, 0.0, 1.0];
    for k in 0..3 {
        let v = vec[k];
        let sep = mean(v, h) - mean(v, w);
        let sc = sep.abs() / (val[k] / n).max(1e-6).sqrt();
        if sc > best {
            best = sc;
            nr = if sep >= 0.0 { v } else { v.map(|x| -x) };
        }
    }
    if p.ori == "man" && p.dip.is_finite() && p.ddir.is_finite() {
        let dr = std::f64::consts::PI / 180.0;
        let de = p.dip.clamp(0.5, 90.0) * dr;
        let az = p.ddir * dr;
        let m0 = [de.sin() * az.sin(), de.sin() * az.cos(), de.cos()];
        nr = if mean(m0, h) - mean(m0, w) >= 0.0 { m0 } else { m0.map(|x| -x) };
    }
    let l = hyp3(nr);
    nr = nr.map(|x| x / l);
    let mut u = [-nr[1], nr[0], 0.0];
    let lu = u[0].hypot(u[1]);
    u = if lu < 1e-6 { [1.0, 0.0, 0.0] } else { [u[0] / lu, u[1] / lu, 0.0] };
    let mut v2 = [nr[1] * u[2] - nr[2] * u[1], nr[2] * u[0] - nr[0] * u[2], nr[0] * u[1] - nr[1] * u[0]];
    if v2[2] < 0.0 {
        v2 = v2.map(|x| -x);
        u = u.map(|x| -x);
    }
    Kerangka { c, n: nr, u, v: v2 }
}

fn fl(x: f64) -> i64 {
    x.floor() as i64
}

/// `imThin`: rata-rata per sel grid (kontak didahulukan) sampai ≤ max titik
pub fn thin(q: &[P4], mut cs: f64, max: usize) -> Vec<P4> {
    let mut out = q.to_vec();
    for _ in 0..30 {
        let mut m: IndexMap<(i64, i64), [f64; 8]> = IndexMap::new();
        for p in q {
            let e = m.entry((fl(p[0] / cs), fl(p[1] / cs))).or_insert([0.0; 8]);
            let o = if p[3] != 0.0 { 4 } else { 0 };
            e[o] += p[0];
            e[o + 1] += p[1];
            e[o + 2] += p[2];
            e[o + 3] += 1.0;
        }
        out = m
            .values()
            .map(|e| {
                let o = if e[7] != 0.0 { 4 } else { 0 };
                [e[o] / e[o + 3], e[o + 1] / e[o + 3], e[o + 2] / e[o + 3], if e[7] != 0.0 { 1.0 } else { 0.0 }]
            })
            .collect();
        if out.len() <= max {
            return out;
        }
        cs *= 1.35;
    }
    out
}

/// `imSolve`: eliminasi Gauss pivot parsial (A m×m baris-mayor; diubah di tempat)
pub fn solve(a: &mut [f64], b: &mut [f64], m: usize) -> Option<Vec<f64>> {
    for k in 0..m {
        let mut p = k;
        let mut mx = a[k * m + k].abs();
        for i in k + 1..m {
            let v = a[i * m + k].abs();
            if v > mx {
                mx = v;
                p = i;
            }
        }
        if mx < 1e-10 {
            return None;
        }
        if p != k {
            for j in k..m {
                a.swap(k * m + j, p * m + j);
            }
            b.swap(k, p);
        }
        let rk = k * m;
        let pk = a[rk + k];
        for i in k + 1..m {
            let ri = i * m;
            let f = a[ri + k] / pk;
            if f == 0.0 {
                continue;
            }
            for j in k..m {
                a[ri + j] -= f * a[rk + j];
            }
            b[i] -= f * b[k];
        }
    }
    let mut x = vec![0.0; m];
    for k in (0..m).rev() {
        let mut s = b[k];
        for j in k + 1..m {
            s -= a[k * m + j] * x[j];
        }
        x[k] = s / a[k * m + k];
    }
    Some(x)
}

/// RBF thin-plate 2D (`imTps`)
#[derive(Clone, Debug)]
pub struct Tps {
    w: Vec<f64>,
    x: Vec<f64>,
    y: Vec<f64>,
    ps: bool,
    pd: bool,
    // normalisasi (`imTpsR`)
    cx: f64,
    cy: f64,
    l: f64,
}

impl Tps {
    pub fn ev(&self, x: f64, y: f64) -> f64 {
        let (x, y) = ((x - self.cx) / self.l, (y - self.cy) / self.l);
        let n = self.x.len();
        let mut s = self.w[n];
        let mut c = n + 1;
        if self.ps {
            s += self.w[c] * x;
            c += 1;
        }
        if self.pd {
            s += self.w[c] * y;
        }
        for i in 0..n {
            let (dx, dy) = (x - self.x[i], y - self.y[i]);
            let r2 = dx * dx + dy * dy;
            if r2 > 0.0 {
                s += self.w[i] * 0.5 * r2 * r2.ln();
            }
        }
        s
    }
}

fn tps(p: &[P4], lam: &[f64]) -> Option<Tps> {
    let n = p.len();
    let (mut s0, mut s1, mut d0, mut d1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for q in p {
        s0 = s0.min(q[0]);
        s1 = s1.max(q[0]);
        d0 = d0.min(q[1]);
        d1 = d1.max(q[1]);
    }
    let ps = s1 - s0 > 1e-3 * (s1.abs() + s0.abs() + 1e-9) && s1 - s0 > 1e-6;
    let pd = d1 - d0 > 1e-3 * (d1.abs() + d0.abs() + 1e-9) && d1 - d0 > 1e-6;
    let np = 1 + ps as usize + pd as usize;
    let m = n + np;
    let mut a = vec![0.0; m * m];
    let mut b = vec![0.0; m];
    let x: Vec<f64> = p.iter().map(|q| q[0]).collect();
    let y: Vec<f64> = p.iter().map(|q| q[1]).collect();
    for i in 0..n {
        b[i] = p[i][2];
    }
    for i in 0..n {
        let ri = i * m;
        for j in i + 1..n {
            let (dx, dy) = (x[i] - x[j], y[i] - y[j]);
            let r2 = dx * dx + dy * dy;
            let k = if r2 > 0.0 { 0.5 * r2 * r2.ln() } else { 0.0 };
            a[ri + j] = k;
            a[j * m + i] = k;
        }
        a[ri + i] = lam[i];
        let mut c = n;
        a[ri + c] = 1.0;
        a[c * m + i] = 1.0;
        c += 1;
        if ps {
            a[ri + c] = x[i];
            a[c * m + i] = x[i];
            c += 1;
        }
        if pd {
            a[ri + c] = y[i];
            a[c * m + i] = y[i];
        }
    }
    let w = solve(&mut a, &mut b, m)?;
    Some(Tps { w, x, y, ps, pd, cx: 0.0, cy: 0.0, l: 1.0 })
}

pub const IMSMO: [f64; 4] = [0.0, 3e-4, 2e-3, 1e-2];

/// `imTpsR`: TPS ternormalisasi; kontak diregularisasi 100× lebih lemah
pub fn tps_r(p: &[P4], lev: f64) -> Option<Tps> {
    let (mut s0, mut s1, mut d0, mut d1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for q in p {
        s0 = s0.min(q[0]);
        s1 = s1.max(q[0]);
        d0 = d0.min(q[1]);
        d1 = d1.max(q[1]);
    }
    let (cx, cy) = ((s0 + s1) / 2.0, (d0 + d1) / 2.0);
    let l2 = 1f64.max(s1 - s0).max(d1 - d0);
    let li = (lev as i64).clamp(0, 3) as usize;
    let lb = IMSMO[li];
    let q: Vec<P4> = p.iter().map(|q| [(q[0] - cx) / l2, (q[1] - cy) / l2, q[2], q[3]]).collect();
    let lam: Vec<f64> = q.iter().map(|q| if q[3] != 0.0 { lb * 0.01 } else { lb }).collect();
    let mut f = tps(&q, &lam)?;
    f.cx = cx;
    f.cy = cy;
    f.l = l2;
    Some(f)
}

/// `imHull`: hull cembung (monotone chain)
pub fn hull(q: &[P4]) -> Vec<[f64; 2]> {
    let mut p: Vec<[f64; 2]> = q.iter().map(|q| [q[0], q[1]]).collect();
    p.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap().then(a[1].partial_cmp(&b[1]).unwrap()));
    if p.len() < 3 {
        return p;
    }
    let cr = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let (mut l, mut u): (Vec<[f64; 2]>, Vec<[f64; 2]>) = (Vec::new(), Vec::new());
    for &q in &p {
        while l.len() >= 2 && cr(l[l.len() - 2], l[l.len() - 1], q) <= 0.0 {
            l.pop();
        }
        l.push(q);
    }
    for &q in p.iter().rev() {
        while u.len() >= 2 && cr(u[u.len() - 2], u[u.len() - 1], q) <= 0.0 {
            u.pop();
        }
        u.push(q);
    }
    l.pop();
    u.pop();
    l.extend(u);
    l
}

/// `imHullD`: rentang d hull pada s
pub fn hull_d(h: &[[f64; 2]], s: f64) -> [f64; 2] {
    let (mut lo, mut hi) = (1e18f64, -1e18f64);
    let n = h.len();
    if n == 0 {
        return [0.0, 0.0];
    }
    let (mut s0, mut s1) = (1e18f64, -1e18f64);
    for p in h {
        s0 = s0.min(p[0]);
        s1 = s1.max(p[0]);
    }
    let s = s0.max(s1.min(s));
    for i in 0..n {
        let (a, b) = (h[i], h[(i + 1) % n]);
        if (a[0] - s).abs() < 1e-6 {
            lo = lo.min(a[1]);
            hi = hi.max(a[1]);
        }
        if (a[0] - s) * (b[0] - s) < 0.0 {
            let t = (s - a[0]) / (b[0] - a[0]);
            let d = a[1] + (b[1] - a[1]) * t;
            lo = lo.min(d);
            hi = hi.max(d);
        }
    }
    if lo > hi {
        for p in h {
            lo = lo.min(p[1]);
            hi = hi.max(p[1]);
        }
    }
    [lo, hi]
}

pub fn hull_w(h: &[[f64; 2]], s: f64, r: f64) -> [f64; 2] {
    let e = hull_d(h, s);
    if r.is_nan() || r <= 0.0 {
        return e;
    }
    let (a, b) = (hull_d(h, s - r), hull_d(h, s + r));
    let mut lo = e[0].min(a[0]).min(b[0]);
    let mut hi = e[1].max(a[1]).max(b[1]);
    for p in h {
        if p[0] >= s - r && p[0] <= s + r {
            lo = lo.min(p[1]);
            hi = hi.max(p[1]);
        }
    }
    [lo, hi]
}

#[derive(Clone, Debug)]
struct Kol {
    s: f64,
    e: [f64; 2],
    da: f64,
    db: f64,
    tp: bool,
}

fn env_smooth(c: &mut [Kol], r: i64) {
    let n = c.len() as i64;
    if n < 3 || r < 1 {
        return;
    }
    let sg = r as f64 / 2.0;
    let w: Vec<f64> = (-r..=r).map(|k| (-(k * k) as f64 / (2.0 * sg * sg)).exp()).collect();
    let f = |key: bool, c: &[Kol]| -> Vec<f64> {
        (0..n)
            .map(|i| {
                let (mut a, mut b) = (0.0, 0.0);
                for k in -r..=r {
                    let j = (i + k).clamp(0, n - 1) as usize;
                    a += w[(k + r) as usize] * if key { c[j].db } else { c[j].da };
                    b += w[(k + r) as usize];
                }
                a / b
            })
            .collect()
    };
    let lo = f(false, c);
    let hi = f(true, c);
    for (i, k) in c.iter_mut().enumerate() {
        k.da = k.da.min(lo[i]);
        if !k.tp {
            k.db = k.db.max(hi[i]);
        }
    }
}

/// `imGroups`: kelompok titik sepanjang strike (celah > 2 × aoi memisah)
fn groups(a: &[P4], aoi: f64) -> Vec<Vec<P4>> {
    let mut s = a.to_vec();
    s.sort_by(|x, y| x[0].partial_cmp(&y[0]).unwrap());
    let mut g = Vec::new();
    let mut cur: Vec<P4> = Vec::new();
    for q in s {
        if let Some(l) = cur.last() {
            if q[0] - l[0] > 2.0 * aoi {
                g.push(std::mem::take(&mut cur));
            }
        }
        cur.push(q);
    }
    if !cur.is_empty() {
        g.push(cur);
    }
    g
}

fn adp_nodes(a0: f64, a1: f64, d: &[f64], h0: f64, k: f64) -> Vec<f64> {
    let k = or(k, 4.0).max(1.0);
    let n = d.len();
    let near = |x: f64| -> f64 {
        if n == 0 {
            return 1e9;
        }
        let (mut lo, mut hi) = (0usize, n - 1);
        while hi - lo > 1 {
            let m = (lo + hi) >> 1;
            if d[m] < x {
                lo = m;
            } else {
                hi = m;
            }
        }
        (x - d[lo]).abs().min((x - d[hi]).abs())
    };
    let mut o = vec![a0];
    let mut x = a0;
    let mut gg = 0;
    while x < a1 - 1e-9 && gg < 200000 {
        gg += 1;
        let h = h0 * k.min(1.0 + near(x) / (3.0 * h0));
        x += h;
        if x > a1 - 0.3 * h {
            x = a1;
        }
        o.push(x);
    }
    if *o.last().unwrap() != a1 {
        o.push(a1);
    }
    while o.len() < 3 {
        let mut e = vec![o[0]];
        for i in 1..o.len() {
            e.push((o[i - 1] + o[i]) / 2.0);
            e.push(o[i]);
        }
        o = e;
    }
    o
}

fn smax(t: f64, mn: f64) -> f64 {
    let k = 0.25;
    let x = (t - mn) / k;
    mn + if x > 30.0 { t - mn } else { k * x.exp().ln_1p() }
}

/// `imAniso`: transform anisotropi (strike / dip, pitch)
#[derive(Clone, Copy, Debug)]
struct Aniso {
    gm: f64,
    a_s: f64,
    a_d: f64,
    c: f64,
    sn: f64,
}
impl Aniso {
    fn dari(p: &Param) -> Option<Aniso> {
        let a_s = or(p.a_s, 1.0).max(0.1);
        let a_d = or(p.a_d, 1.0).max(0.1);
        if (a_s - a_d).abs() < 1e-9 {
            return None;
        }
        let pr = p.pitch * std::f64::consts::PI / 180.0;
        Some(Aniso { gm: (a_s * a_d).sqrt(), a_s, a_d, c: pr.cos(), sn: pr.sin() })
    }
    fn tr(&self, s: f64, d: f64) -> [f64; 2] {
        let a = self.c * s + self.sn * d;
        let b = -self.sn * s + self.c * d;
        [a * self.gm / self.a_s, b * self.gm / self.a_d]
    }
}

/// `imNearC`: buang titik string dalam radius rc dari kontak bor (hierarki kontak)
fn near_c(q: &[P4], rc: f64) -> (Vec<P4>, usize) {
    let c: Vec<&P4> = q.iter().filter(|p| p[3] != 0.0).collect();
    if c.is_empty() {
        return (q.to_vec(), 0);
    }
    let mut g: std::collections::HashMap<(i64, i64), Vec<&P4>> = std::collections::HashMap::new();
    for p in &c {
        g.entry((fl(p[0] / rc), fl(p[1] / rc))).or_default().push(p);
    }
    let mut n = 0;
    let r = q
        .iter()
        .filter(|p| {
            if p[3] != 0.0 {
                return true;
            }
            let (gx, gy) = (fl(p[0] / rc), fl(p[1] / rc));
            for a in -1..=1 {
                for b in -1..=1 {
                    if let Some(l) = g.get(&(gx + a, gy + b)) {
                        for c in l {
                            if (c[0] - p[0]).hypot(c[1] - p[1]) < rc {
                                n += 1;
                                return false;
                            }
                        }
                    }
                }
            }
            true
        })
        .copied()
        .collect();
    (r, n)
}

/// kontak bor terpakai (`X.K.L`)
#[derive(Clone, Debug, PartialEq)]
pub struct Kontak {
    pub id: String,
    pub f: f64,
    pub t: f64,
    pub hw: [f64; 3],
    pub fw: [f64; 3],
}

/// struktur (`X.ST`): pusat + normal
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Struk {
    pub c: [f64; 3],
    pub n: [f64; 3],
}

/// titik masukan (`titik(d, P)`)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Titik {
    pub h: Vec<P4>,
    pub w: Vec<P4>,
    pub nc: usize,
    pub nj: usize,
    pub nj_all: usize,
    pub k: Vec<Kontak>,
    pub nsp: usize,
    pub ns: usize,
    pub st: Vec<Struk>,
}

/// statistik hasil (`R.st`)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stat {
    pub vol: f64,
    pub area: f64,
    pub tav: f64,
    pub tmin: f64,
    pub tmax: f64,
    pub n_h: usize,
    pub n_w: usize,
    pub n_ht: usize,
    pub n_wt: usize,
    pub nc: usize,
    pub rms: f64,
    pub emax: f64,
    pub nst: usize,
    pub nstx: usize,
    pub nsp: usize,
    pub ns: usize,
    pub nj_all: usize,
    pub nj: usize,
    pub t_cap: f64,
    pub t_obs: f64,
    pub nin: usize,
    pub nfl: usize,
    pub lin: f64,
    pub lfl: f64,
    pub nab: usize,
    pub lab: f64,
    pub far15: f64,
    pub far30: f64,
    pub nnc: usize,
    pub dip: f64,
    pub ddir: f64,
    pub s_ext: f64,
    pub ngr: usize,
    pub aoi: f64,
    pub aoi_a: Option<f64>,
    pub res: f64,
    pub nu: usize,
    pub nvv: usize,
    pub nnode: usize,
    pub clamp: usize,
    pub ms: f64,
    /// union lajur splay
    pub nlj: usize,
    pub nb_lj: usize,
}

/// hasil bangun (`R`)
#[derive(Clone, Debug)]
pub struct Hasil {
    pub v: Vec<f64>,
    pub t: Vec<u32>,
    pub fr: Kerangka,
    pub st: Stat,
    /// kolom selubung per kelompok [s, da, db]
    pub kol: Vec<Vec<[f64; 3]>>,
    /// [s, d, bobot volume, tebal] per node
    pub far: Vec<[f64; 4]>,
}

/// permukaan topografi (z di E, N)
pub type Topo<'a> = Option<&'a dyn Fn(f64, f64) -> Option<f64>>;

/// `imBuild`
pub fn bangun(p: &Param, x: &Titik, topo: Topo) -> Result<Hasil, String> {
    let t0 = std::time::Instant::now();
    if x.h.len() < 3 || x.w.len() < 3 {
        return Err(format!("titik HW / FW kurang (perlu ≥ 3 masing-masing; ada {} HW, {} FW)", x.h.len(), x.w.len()));
    }
    let fr = frame(&x.h, &x.w, p);
    let mut qh: Vec<P4> = x.h.iter().map(|q| fr.loc(q)).collect();
    let mut qw: Vec<P4> = x.w.iter().map(|q| fr.loc(q)).collect();
    let res0 = or(p.res, 2.0).max(0.5);
    let cs = (res0 * 0.75).max(0.5);
    let mut nnc = 0;
    if p.rob {
        let rc = 3f64.max(1.5 * res0);
        let a1 = near_c(&qh, rc);
        let a2 = near_c(&qw, rc);
        qh = a1.0;
        qw = a2.0;
        nnc = a1.1 + a2.1;
    }
    let th = thin(&qh, cs, 650);
    let tw = thin(&qw, cs, 650);
    let lev = p.smo;
    let tr = Aniso::dari(p);
    let mp = |l: &[P4]| -> Vec<P4> {
        match tr {
            Some(t) => l.iter().map(|q| {
                let a = t.tr(q[0], q[1]);
                [a[0], a[1], q[2], q[3]]
            })
            .collect(),
            None => l.to_vec(),
        }
    };
    let (mut gh, mut gw) = match (tps_r(&mp(&th), lev), tps_r(&mp(&tw), lev)) {
        (Some(a), Some(b)) => (a, b),
        _ => return Err("sistem RBF singular (titik segaris / terlalu sedikit)".into()),
    };
    let ev = |g: &Tps, s: f64, d: f64| match tr {
        Some(t) => {
            let a = t.tr(s, d);
            g.ev(a[0], a[1])
        }
        None => g.ev(s, d),
    };
    // struktur: titik-semu kemiringan di sekitar lokasi struktur
    let (mut nst, mut nstx) = (0, 0);
    if !x.st.is_empty() {
        let hh = 2f64.max(2.0 * res0);
        let (mut add_h, mut add_w) = (Vec::new(), Vec::new());
        for o in &x.st {
            let q = fr.loc(&[o.c[0], o.c[1], o.c[2], 0.0]);
            let d3 = |a: [f64; 3]| o.n[0] * a[0] + o.n[1] * a[1] + o.n[2] * a[2];
            let (ns, nd, nw) = (d3(fr.u), d3(fr.v), d3(fr.n));
            if nw.abs() < 0.25 {
                nstx += 1;
                continue;
            }
            let (gs, gd) = (-ns / nw, -nd / nw);
            nst += 1;
            for (add, g) in [(&mut add_h, &gh), (&mut add_w, &gw)] {
                let w0 = ev(g, q[0], q[1]);
                for o2 in [[0.0, 0.0], [hh, 0.0], [-hh, 0.0], [0.0, hh], [0.0, -hh]] {
                    add.push([q[0] + o2[0], q[1] + o2[1], w0 + o2[0] * gs + o2[1] * gd, 0.0]);
                }
            }
        }
        if nst > 0 {
            let mut a = th.clone();
            a.extend(add_h);
            let mut b = tw.clone();
            b.extend(add_w);
            if let (Some(g1), Some(g2)) = (tps_r(&mp(&a), lev), tps_r(&mp(&b), lev)) {
                gh = g1;
                gw = g2;
            }
        }
    }
    let f_h = |s: f64, d: f64| ev(&gh, s, d);
    let f_w = |s: f64, d: f64| ev(&gw, s, d);
    let mut aoi_a = None;
    if p.aoi.is_none() {
        let mut sv: Vec<f64> = qh.iter().filter(|q| q[3] == 1.0).map(|q| q[0]).collect();
        sv.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut cl2: Vec<f64> = Vec::new();
        for x in sv {
            if cl2.is_empty() || x - cl2[cl2.len() - 1] > 3.0 {
                cl2.push(x);
            }
        }
        let mut gp: Vec<f64> = cl2.windows(2).map(|w| w[1] - w[0]).collect();
        gp.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let sp = if gp.is_empty() { 20.0 } else { gp[gp.len() / 2] };
        aoi_a = Some(js_round(10f64.max(0.55 * sp) * 10.0) / 10.0);
    }
    let pd = p.pin_d.max(0.0);
    let aoi = aoi_a.unwrap_or_else(|| p.aoi.unwrap_or(0.0).max(0.0));
    let min_t = p.min_t.max(0.0);
    let tap = |x: f64| if x >= 1.0 { 0.0 } else { 1.0 - x * x };
    let (mut pdb, mut pdt) = (pd, pd);
    let tz_grow = p.top == "topo" && topo.is_some();
    let tz = |x: f64, y: f64| topo.and_then(|f| f(x, y)).filter(|z| z.is_finite());
    let mut nclamp = 0;
    let mut cl = |mut q: [f64; 3]| {
        if let Some(z) = tz(q[0], q[1]) {
            if q[2] > z {
                q[2] = z;
                nclamp += 1;
            }
        }
        q
    };
    if x.nj > 0 {
        let (mut dlo, mut dhi) = (1e18f64, -1e18f64);
        for q in qh.iter().chain(qw.iter()) {
            if q[3] != 2.0 {
                dlo = dlo.min(q[1]);
                dhi = dhi.max(q[1]);
            }
        }
        for q in qh.iter().chain(qw.iter()) {
            if q[3] == 2.0 {
                if q[1] < dlo - 1.0 {
                    pdb = 0.0;
                }
                if q[1] > dhi + 1.0 {
                    pdt = 0.0;
                }
            }
        }
    }
    let (mut t_obs, mut n_obs) = (0f64, 0);
    for c in &x.k {
        let a = fr.loc(&[c.hw[0], c.hw[1], c.hw[2], 1.0]);
        let b = fr.loc(&[c.fw[0], c.fw[1], c.fw[2], 1.0]);
        t_obs = t_obs.max((a[2] - b[2]).abs());
        n_obs += 1;
    }
    let t_cap_v = match p.t_cap {
        Some(t) if t > 0.0 => t,
        Some(t) if t == 0.0 => f64::INFINITY,
        _ if n_obs >= 3 => (1.5 * t_obs).max(2.0 * min_t).max(2.0),
        _ => f64::INFINITY,
    };
    let a: Vec<P4> = qh.iter().chain(qw.iter()).copied().collect();
    let gr = groups(&a, aoi.max(res0));
    let (mut smin, mut smax_) = (1e18f64, -1e18f64);
    for q in &a {
        smin = smin.min(q[0]);
        smax_ = smax_.max(q[0]);
    }
    let mut vx: Vec<[f64; 3]> = Vec::new();
    let (mut ti_, mut tj, mut tk): (Vec<u32>, Vec<u32>, Vec<u32>) = (Vec::new(), Vec::new(), Vec::new());
    let mut tb: Vec<[u32; 3]> = Vec::new();
    let mut tc: Vec<[u32; 3]> = Vec::new();
    let mut kol_all = Vec::new();
    let mut far = Vec::new();
    let (mut tmin, mut tmax, mut tsum, mut ncore, mut area, mut nu_t, mut nv_t) = (1e18f64, 0f64, 0f64, 0usize, 0f64, 0usize, 0usize);
    let mut res = res0;
    let mid_at = |s: f64, d: f64| (f_h(s, d) + f_w(s, d)) / 2.0;
    let fv2 = fr.v[2];
    let top_d = |s: f64, hi: f64, res: f64| -> Option<f64> {
        if !tz_grow {
            return None;
        }
        let mut dd = hi;
        let mut ok = false;
        let vz = 0.15f64.max(fv2);
        for _ in 0..12 {
            let q = fr.xyz(s, dd, mid_at(s, dd));
            let Some(z) = tz(q[0], q[1]) else { break };
            ok = true;
            if q[2] >= z {
                break;
            }
            dd += res.max((z - q[2]) / vz);
            if dd - hi > 600.0 {
                break;
            }
        }
        if ok {
            Some(hi.max(dd) + res)
        } else {
            None
        }
    };
    for g in &gr {
        let hh = hull(g);
        let (mut g0, mut g1) = (1e18f64, -1e18f64);
        for q in g {
            g0 = g0.min(q[0]);
            g1 = g1.max(q[0]);
        }
        let (mut s0, mut s1) = (g0 - aoi, g1 + aoi);
        if s1 - s0 < res0 {
            let cm = (s0 + s1) / 2.0;
            s0 = cm - res0 / 2.0;
            s1 = cm + res0 / 2.0;
        }
        let adp = p.adp;
        let adk = or(p.adp_k, 4.0).max(1.0);
        let srt = |i: usize| {
            let mut v: Vec<f64> = g.iter().map(|q| q[i]).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            v
        };
        let (ds_, dd_) = if adp { (srt(0), srt(1)) } else { (Vec::new(), Vec::new()) };
        res = res0;
        let mut nu = 3usize.max(((s1 - s0) / res).ceil() as usize + 1);
        let hw = res0.max(aoi.min(25.0));
        let mk = |nu: &mut usize, res: f64| -> (Vec<Kol>, f64, Option<Vec<f64>>) {
            let sn = if adp {
                let v = adp_nodes(s0, s1, &ds_, res, adk);
                *nu = v.len();
                Some(v)
            } else {
                None
            };
            let mut cols = Vec::with_capacity(*nu);
            let mut dmx = 0f64;
            for i in 0..*nu {
                let s = match &sn {
                    Some(v) => v[i],
                    None => s0 + (s1 - s0) * i as f64 / (*nu - 1) as f64,
                };
                let e = hull_w(&hh, s, hw);
                let tp = top_d(s, e[1], res);
                let da = e[0] - pdb;
                let db = tp.unwrap_or(e[1] + pdt);
                cols.push(Kol { s, e, da, db, tp: tp.is_some() });
                dmx = dmx.max(db - da);
            }
            (cols, dmx, sn)
        };
        let rr = |nu: usize| -> i64 { 1i64.max(js_round(res0.max(aoi.min(20.0)) / ((s1 - s0) / (nu - 1) as f64)) as i64) };
        let (mut cols, mut dmx, _) = mk(&mut nu, res);
        env_smooth(&mut cols, rr(nu));
        let mk_u = |cols: &[Kol], dmx: f64, res: f64| -> (usize, Option<Vec<f64>>) {
            if !adp {
                return (3usize.max((dmx / res).ceil() as usize + 1), None);
            }
            let (mut d0, mut d1) = (1e18f64, -1e18f64);
            for c in cols {
                d0 = d0.min(c.da);
                d1 = d1.max(c.db);
            }
            let l2 = 1e-6f64.max(d1 - d0);
            let un: Vec<f64> = adp_nodes(d0, d1, &dd_, res, adk).iter().map(|v| (v - d0) / l2).collect();
            (un.len(), Some(un))
        };
        let (mut nv, mut un) = mk_u(&cols, dmx, res);
        while nu * nv > 60000 {
            res *= 1.25;
            nu = 3usize.max(((s1 - s0) / res).ceil() as usize + 1);
            let r = mk(&mut nu, res);
            cols = r.0;
            dmx = r.1;
            env_smooth(&mut cols, rr(nu));
            let u = mk_u(&cols, dmx, res);
            nv = u.0;
            un = u.1;
        }
        nu_t += nu;
        nv_t = nv_t.max(nv);
        kol_all.push(cols.iter().map(|c| [c.s, c.da, c.db]).collect::<Vec<_>>());
        let ds = (s1 - s0) / (nu - 1) as f64;
        let nn = nu * nv;
        let mut ti = vec![0u32; nn];
        let mut bi = vec![0u32; nn];
        let ws = |i: usize| if !adp { ds } else { (cols[(nu - 1).min(i + 1)].s - cols[i.saturating_sub(1)].s) / 2.0 };
        let wd = |c: &Kol, j: usize| match &un {
            None => (c.db - c.da) / (nv - 1) as f64,
            Some(u) => (c.db - c.da) * (u[(nv - 1).min(j + 1)] - u[j.saturating_sub(1)]) / 2.0,
        };
        for i in 0..nu {
            let c2 = &cols[i];
            let s = c2.s;
            let ins = s >= g0 - 1e-6 && s <= g1 + 1e-6;
            let wsi = ws(i);
            for j in 0..nv {
                let fj = match &un {
                    Some(u) => u[j],
                    None => j as f64 / (nv - 1) as f64,
                };
                let dd = c2.da + (c2.db - c2.da) * fj;
                let e = c2.e;
                let bd = j == 0 || j == nv - 1;
                let ed = if dd < e[0] - 1e-6 {
                    if pdb > 0.0 {
                        (e[0] - dd) / pdb
                    } else {
                        1.0
                    }
                } else if !c2.tp && dd > e[1] + 1e-6 {
                    if pdt > 0.0 {
                        (dd - e[1]) / pdt
                    } else {
                        1.0
                    }
                } else {
                    0.0
                };
                let f = if bd { 0.0 } else { tap(ed.min(1.0)) };
                let (h, w) = (f_h(s, dd), f_w(s, dd));
                let mid = (h + w) / 2.0;
                let t = smax(h - w, min_t).min(t_cap_v) * f;
                let k = i * nv + j;
                let wdj = if un.is_some() { wd(c2, j) } else { (c2.db - c2.da) / (nv - 1) as f64 };
                if ins && ed == 0.0 && !bd && dd <= e[1] + 1e-6 {
                    ncore += 1;
                    tsum += t;
                    tmin = tmin.min(t);
                    tmax = tmax.max(t);
                    area += if adp { wsi * wdj } else { ds * wdj };
                }
                if !bd && t > 0.0 {
                    far.push([s, dd, if adp { t * wsi * wdj } else { t * ds * wdj }, t]);
                }
                let q = cl(fr.xyz(s, dd, mid + t / 2.0));
                ti[k] = vx.len() as u32;
                vx.push(q);
                if bd {
                    bi[k] = ti[k];
                } else {
                    let q = cl(fr.xyz(s, dd, mid - t / 2.0));
                    bi[k] = vx.len() as u32;
                    vx.push(q);
                }
            }
        }
        for i in 0..nu - 1 {
            for j in 0..nv - 1 {
                let (a, b, c, e) = (i * nv + j, (i + 1) * nv + j, (i + 1) * nv + j + 1, i * nv + j + 1);
                ti_.extend([ti[a], ti[a]]);
                tj.extend([ti[b], ti[c]]);
                tk.extend([ti[c], ti[e]]);
            }
        }
        for i in 0..nu - 1 {
            for j in 0..nv - 1 {
                let (a, b, c, e) = (i * nv + j, (i + 1) * nv + j, (i + 1) * nv + j + 1, i * nv + j + 1);
                tb.push([bi[a], bi[c], bi[b]]);
                tb.push([bi[a], bi[e], bi[c]]);
            }
        }
        for ii in [0, nu - 1] {
            for j in 0..nv - 1 {
                let k0 = ii * nv + j;
                let k1 = k0 + 1;
                let (t0_, t1_, b0, b1) = (ti[k0], ti[k1], bi[k0], bi[k1]);
                let ff = if ii == 0 { [[t0_, t1_, b1], [t0_, b1, b0]] } else { [[t0_, b1, t1_], [t0_, b0, b1]] };
                for t in ff {
                    if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
                        tc.push(t);
                    }
                }
            }
        }
    }
    for t in tb.iter().chain(tc.iter()) {
        ti_.push(t[0]);
        tj.push(t[1]);
        tk.push(t[2]);
    }
    let nt = ti_.len();
    let (mut j_, mut k_) = (tj, tk);
    let c = fr.c;
    let mut vol = 0.0;
    for t2 in 0..nt {
        let (a1, b1, c1) = (vx[ti_[t2] as usize], vx[j_[t2] as usize], vx[k_[t2] as usize]);
        let (ax, ay, az) = (a1[0] - c[0], a1[1] - c[1], a1[2] - c[2]);
        let (bx, by, bz) = (b1[0] - c[0], b1[1] - c[1], b1[2] - c[2]);
        let (qx, qy, qz) = (c1[0] - c[0], c1[1] - c[1], c1[2] - c[2]);
        vol += (ax * (by * qz - bz * qy) - ay * (bx * qz - bz * qx) + az * (bx * qy - by * qx)) / 6.0;
    }
    if vol < 0.0 {
        vol = -vol;
        std::mem::swap(&mut j_, &mut k_);
    }
    let (mut se, mut ne, mut emax) = (0.0, 0usize, 0f64);
    for (r, g) in [(&qh, &gh), (&qw, &gw)] {
        for q in r.iter() {
            if q[3] != 1.0 {
                continue;
            }
            let e2 = ev(g, q[0], q[1]) - q[2];
            se += e2 * e2;
            ne += 1;
            emax = emax.max(e2.abs());
        }
    }
    let v: Vec<f64> = vx.iter().flatten().copied().collect();
    let mut t = Vec::with_capacity(nt * 3);
    for i in 0..nt {
        t.extend([ti_[i], j_[i], k_[i]]);
    }
    // validasi interval domain
    let inn = DalamMesh::baru(&v, &t);
    let (mut nin, mut nfl, mut lin, mut lfl, mut nab, mut lab) = (0, 0, 0.0, 0.0, 0, 0.0);
    for c in &x.k {
        let m = [(c.hw[0] + c.fw[0]) / 2.0, (c.hw[1] + c.fw[1]) / 2.0, (c.hw[2] + c.fw[2]) / 2.0];
        let l2 = c.t - c.f;
        nfl += 1;
        lfl += l2;
        if inn.di(m[0], m[1], m[2]) {
            nin += 1;
            lin += l2;
        } else if let Some(zt) = tz(m[0], m[1]) {
            if m[2] > zt {
                nab += 1;
                lab += l2;
            }
        }
    }
    // ekstrapolasi
    let (mut far15, mut far30, mut v_tot) = (0.0, 0.0, 0.0);
    {
        let mut c2: Vec<&P4> = qh.iter().filter(|q| q[3] == 1.0).collect();
        if c2.is_empty() {
            c2 = qh.iter().collect();
        }
        let cz = 10.0;
        let mut gd: std::collections::HashMap<(i64, i64), Vec<&P4>> = std::collections::HashMap::new();
        for q in &c2 {
            gd.entry((fl(q[0] / cz), fl(q[1] / cz))).or_default().push(q);
        }
        let dmin = |s: f64, dd: f64| -> f64 {
            let (i0, j0) = (fl(s / cz), fl(dd / cz));
            let mut best = 1e18f64;
            for r in 0..12i64 {
                for i in i0 - r..=i0 + r {
                    for j in j0 - r..=j0 + r {
                        if (i - i0).abs().max((j - j0).abs()) != r {
                            continue;
                        }
                        if let Some(l3) = gd.get(&(i, j)) {
                            for q in l3 {
                                let e = (q[0] - s).powi(2) + (q[1] - dd).powi(2);
                                if e < best {
                                    best = e;
                                }
                            }
                        }
                    }
                }
                if best < 1e18 && best.sqrt() <= r as f64 * cz {
                    break;
                }
            }
            best.sqrt()
        };
        for c in &far {
            let w = c[2];
            v_tot += w;
            let dm = dmin(c[0], c[1]);
            if dm > 15.0 {
                far15 += w;
            }
            if dm > 30.0 {
                far30 += w;
            }
        }
    }
    let dip = fr.n[2].abs().min(1.0).acos().to_degrees();
    let mut dd2 = fr.n[0].atan2(fr.n[1]).to_degrees();
    if fr.n[2] < 0.0 {
        dd2 += 180.0;
    }
    dd2 = (dd2 + 360.0) % 360.0;
    let nnode = vx.len();
    let st = Stat {
        vol,
        area,
        tav: if ncore > 0 { tsum / ncore as f64 } else { 0.0 },
        tmin: if ncore > 0 { tmin } else { 0.0 },
        tmax,
        n_h: x.h.len(),
        n_w: x.w.len(),
        n_ht: th.len(),
        n_wt: tw.len(),
        nc: x.nc,
        rms: if ne > 0 { (se / ne as f64).sqrt() } else { 0.0 },
        emax,
        nst,
        nstx,
        nsp: x.nsp,
        ns: x.ns,
        nj_all: x.nj_all,
        nj: x.nj,
        t_cap: if t_cap_v.is_finite() { t_cap_v } else { 0.0 },
        t_obs,
        nin,
        nfl,
        lin,
        lfl,
        nab,
        lab,
        far15: if v_tot > 0.0 { far15 / v_tot } else { 0.0 },
        far30: if v_tot > 0.0 { far30 / v_tot } else { 0.0 },
        nnc,
        dip,
        ddir: dd2,
        s_ext: smax_ - smin,
        ngr: gr.len(),
        aoi,
        aoi_a,
        res,
        nu: nu_t,
        nvv: nv_t,
        nnode,
        clamp: nclamp,
        ms: t0.elapsed().as_secs_f64() * 1000.0,
        nlj: 0,
        nb_lj: 0,
    };
    Ok(Hasil { v, t, fr, st, kol: kol_all, far })
}

/// `Math.round` JS (setengah ke atas)
pub fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// `dalamMesh`: uji titik di dalam mesh (sinar +z, grid xy 2 m)
pub struct DalamMesh<'a> {
    v: &'a [f64],
    t: &'a [u32],
    x0: f64,
    y0: f64,
    c: std::collections::HashMap<(i64, i64), Vec<usize>>,
}

impl<'a> DalamMesh<'a> {
    pub fn baru(v: &'a [f64], t: &'a [u32]) -> DalamMesh<'a> {
        let g2 = 2.0;
        let (mut x0, mut y0) = (1e18f64, 1e18f64);
        for p in v.chunks(3) {
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
        }
        let mut c: std::collections::HashMap<(i64, i64), Vec<usize>> = std::collections::HashMap::new();
        for k in (0..t.len()).step_by(3) {
            let (mut a0, mut a1, mut b0, mut b1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
            for j in 0..3 {
                let p = t[k + j] as usize * 3;
                a0 = a0.min(v[p]);
                a1 = a1.max(v[p]);
                b0 = b0.min(v[p + 1]);
                b1 = b1.max(v[p + 1]);
            }
            for a in fl((a0 - x0) / g2)..=fl((a1 - x0) / g2) {
                for b in fl((b0 - y0) / g2)..=fl((b1 - y0) / g2) {
                    c.entry((a, b)).or_default().push(k);
                }
            }
        }
        DalamMesh { v, t, x0, y0, c }
    }
    pub fn di(&self, x: f64, y: f64, z: f64) -> bool {
        let (x, y) = (x + 1.37e-4, y + 2.71e-4);
        let Some(l) = self.c.get(&(fl((x - self.x0) / 2.0), fl((y - self.y0) / 2.0))) else { return false };
        let (v, t) = (self.v, self.t);
        let mut n = 0;
        for &k in l {
            let (a, b, c) = (t[k] as usize * 3, t[k + 1] as usize * 3, t[k + 2] as usize * 3);
            let d = (v[b + 1] - v[c + 1]) * (v[a] - v[c]) + (v[c] - v[b]) * (v[a + 1] - v[c + 1]);
            if d.abs() < 1e-12 {
                continue;
            }
            let l1 = ((v[b + 1] - v[c + 1]) * (x - v[c]) + (v[c] - v[b]) * (y - v[c + 1])) / d;
            let l2 = ((v[c + 1] - v[a + 1]) * (x - v[c]) + (v[a] - v[c]) * (y - v[c + 1])) / d;
            let l3 = 1.0 - l1 - l2;
            if l1 < 0.0 || l2 < 0.0 || l3 < 0.0 {
                continue;
            }
            if l1 * v[a + 2] + l2 * v[b + 2] + l3 * v[c + 2] > z {
                n += 1;
            }
        }
        n % 2 == 1
    }
}

/// `volMesh` (dipusatkan di verteks pertama: koordinat UTM besar tidak kehilangan presisi seperti versi HTML)
pub fn vol_mesh(v: &[f64], t: &[u32]) -> f64 {
    if v.len() < 3 {
        return 0.0;
    }
    let o = [v[0], v[1], v[2]];
    let q = |k: u32, i: usize| v[k as usize * 3 + i] - o[i];
    let mut s = 0.0;
    for k in t.chunks(3) {
        let (a, b, c) = (k[0], k[1], k[2]);
        s += q(a, 0) * (q(b, 1) * q(c, 2) - q(b, 2) * q(c, 1)) - q(a, 1) * (q(b, 0) * q(c, 2) - q(b, 2) * q(c, 0)) + q(a, 2) * (q(b, 0) * q(c, 1) - q(b, 1) * q(c, 0));
    }
    (s / 6.0).abs()
}
