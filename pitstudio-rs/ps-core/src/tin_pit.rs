//! TIN desain Pit Studio — port persis HTML 0.1.39 `a1_core.js`: `tinFrom` (Delaunator + garis patah `tinConstrain`),
//! `gridOf` (grid Z Float32 per sel), `gridZ` (interpolasi bilinear) dan `topoZ` (RL terendah dari topografi aktif).
//! Dipakai generator pit (topografi = `tinFrom(L,0)`), permukaan pit (`surfOf` = `tinFrom(L,maxE,true)` + `gridOf(tin,1)`)
//! dan volume. Berbeda dengan `tin.rs` (TINZ presisi untuk laporan): di sini titik ganda (pembulatan 1 cm) TIDAK dirata-rata,
//! yang pertama menang, persis seperti HTML.

use crate::tin::delaunay;
use std::collections::{HashMap, VecDeque};

/// Hasil `tinFrom`: titik dunia (X, Y, Z), indeks segitiga, RL min/maks.
#[derive(Clone, Debug)]
pub struct TinPit {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub t: Vec<u32>,
    pub z0: f64,
    pub z1: f64,
}

/// Hasil `gridOf`: grid Z (Float32Array di JS → f32), NaN = di luar TIN.
#[derive(Clone, Debug)]
pub struct Grid {
    pub x0: f64,
    pub y0: f64,
    pub cell: f64,
    pub nx: usize,
    pub ny: usize,
    pub z: Vec<f32>,
}

/// `Math.round` JS (setengah ke atas; tepat juga untuk 0.49999999999999994, tidak seperti floor(x + 0.5)).
fn js_round(v: f64) -> f64 {
    let f = v.floor();
    if v - f >= 0.5 { f + 1.0 } else { f }
}

/// `tinFrom(L, maxE, brk)`. `o` = titik acuan project (`O`): Delaunay dihitung pada koordinat relatif O.
/// Galat "titik terlalu sedikit" bila < 3 titik unik (sama dengan HTML).
pub fn tin_from(l: &[Vec<[f64; 3]>], max_e: f64, brk: bool, o: [f64; 3]) -> Result<TinPit, String> {
    tin_from_tepi(l, max_e, brk, o, false)
}

/// Permukaan desain impor (`finFromL` 0.1.54): `tinFrom(strRapat(L, 10), 30, false, true)`.
pub fn tin_desain_impor(l: &[Vec<[f64; 3]>], o: [f64; 3]) -> Result<TinPit, String> {
    tin_from_tepi(&crate::tin::str_rapat(l, 10.0), 30.0, false, o, true)
}

fn tin_from_tepi(l: &[Vec<[f64; 3]>], max_e: f64, brk: bool, o: [f64; 3], tepi: bool) -> Result<TinPit, String> {
    let mut key: HashMap<(i64, i64), u32> = HashMap::new();
    let (mut x, mut y, mut z, mut ce) = (Vec::new(), Vec::new(), Vec::new(), Vec::<u32>::new());
    for s in l {
        let mut pi: i64 = -1;
        for q in s {
            // kunci JS: Math.round(x*100)+'_'+Math.round(y*100) (teks; NaN → "NaN" — titik NaN tidak terjadi di sini)
            let k = (js_round(q[0] * 100.0) as i64, js_round(q[1] * 100.0) as i64);
            let i = *key.entry(k).or_insert_with(|| {
                x.push(q[0]);
                y.push(q[1]);
                z.push(q[2]);
                (x.len() - 1) as u32
            });
            if pi >= 0 && pi != i as i64 {
                ce.push(pi as u32);
                ce.push(i);
            }
            pi = i as i64;
        }
    }
    let n = x.len();
    if n < 3 {
        return Err("titik terlalu sedikit".into());
    }
    let mut c = vec![0f64; n * 2];
    for i in 0..n {
        c[i * 2] = x[i] - o[0];
        c[i * 2 + 1] = y[i] - o[1];
    }
    let (mut tri, mut he) = match delaunay(&c) {
        Some(d) => (d.triangles, d.halfedges),
        None => (Vec::new(), Vec::new()),
    };
    if brk {
        tin_constrain(&mut tri, &mut he, &c, &ce);
    }
    let mut t = Vec::with_capacity(tri.len());
    let buang = if tepi { crate::tin::tepi_panjang(&tri, &he, &x, &y, max_e) } else { Vec::new() };
    for (qi, q) in tri.chunks_exact(3).enumerate() {
        if tepi {
            if buang[qi] {
                continue;
            }
        } else if max_e > 0.0 {
            let mut m = 0f64;
            for (a, b) in [(q[0], q[1]), (q[1], q[2]), (q[2], q[0])] {
                let (a, b) = (a as usize, b as usize);
                m = m.max(crate::tin::js_hypot(x[a] - x[b], y[a] - y[b]));
            }
            if m > max_e {
                continue;
            }
        }
        t.extend_from_slice(q);
    }
    let (mut z0, mut z1) = (1e9, -1e9);
    for &v in &z {
        if v < z0 {
            z0 = v;
        }
        if v > z1 {
            z1 = v;
        }
    }
    Ok(TinPit { x, y, z, t, z0, z1 })
}

/// `tinConstrain(D, c, CE)`: tiap ruas string dipaksa menjadi sisi segitiga dengan membalik sisi yang memotongnya.
fn tin_constrain(tri: &mut [u32], he: &mut [i32], c: &[f64], ce: &[u32]) {
    let n = c.len() / 2;
    let mut k = Cdt { tri, he, c, ine: vec![-1; n] };
    for e in 0..k.tri.len() as i64 {
        let p = k.tri[nx(e) as usize] as usize;
        if k.he[e as usize] == -1 || k.ine[p] == -1 {
            k.ine[p] = e;
        }
    }
    for q in ce.chunks_exact(2) {
        k.enforce(q[0] as i64, q[1] as i64, 0);
    }
}

fn nx(e: i64) -> i64 {
    if e % 3 == 2 { e - 2 } else { e + 1 }
}
fn pv(e: i64) -> i64 {
    if e % 3 == 0 { e + 2 } else { e - 1 }
}

struct Cdt<'a> {
    tri: &'a mut [u32],
    he: &'a mut [i32],
    c: &'a [f64],
    ine: Vec<i64>,
}

impl Cdt<'_> {
    fn t(&self, e: i64) -> i64 {
        self.tri[e as usize] as i64
    }
    fn h(&self, e: i64) -> i64 {
        self.he[e as usize] as i64
    }
    fn or(&self, a: i64, b: i64, p: i64) -> f64 {
        let c = self.c;
        let (a, b, p) = (a as usize, b as usize, p as usize);
        (c[b * 2] - c[a * 2]) * (c[p * 2 + 1] - c[a * 2 + 1]) - (c[b * 2 + 1] - c[a * 2 + 1]) * (c[p * 2] - c[a * 2])
    }
    fn cross(&self, a: i64, b: i64, u: i64, v: i64) -> bool {
        let (o1, o2, o3, o4) = (self.or(a, b, u), self.or(a, b, v), self.or(u, v, a), self.or(u, v, b));
        ((o1 > 0.0 && o2 < 0.0) || (o1 < 0.0 && o2 > 0.0)) && ((o3 > 0.0 && o4 < 0.0) || (o3 < 0.0 && o4 > 0.0))
    }
    /// `around(p, cb)`: kunjungi sisi keluar titik p; berhenti saat cb memberi nilai.
    fn around(&mut self, p: i64, cb: &mut dyn FnMut(&Self, i64) -> Option<i64>) -> i64 {
        let st = self.ine[p as usize];
        if st < 0 {
            return -1;
        }
        let mut e = st;
        let mut g = 0;
        loop {
            if let Some(r) = cb(self, e) {
                return r;
            }
            e = self.h(nx(e));
            if !(e != -1 && e != st && {
                g += 1;
                g < 500
            }) {
                break;
            }
        }
        if e == -1 {
            e = st;
            g = 0;
            loop {
                g += 1;
                if g >= 500 {
                    break;
                }
                let o = self.h(e);
                if o == -1 {
                    break;
                }
                e = pv(o);
                if e == st {
                    break;
                }
                if let Some(r) = cb(self, e) {
                    return r;
                }
            }
        }
        -1
    }
    fn find(&mut self, u: i64, v: i64) -> i64 {
        self.around(u, &mut |k, e| {
            if k.t(pv(e)) == v {
                return Some(nx(e));
            }
            if k.t(e) == v && k.h(e) != -1 {
                return Some(k.h(e));
            }
            None
        })
    }
    fn link(&mut self, a: i64, b: i64) {
        self.he[a as usize] = b as i32;
        if b != -1 {
            self.he[b as usize] = a as i32;
        }
    }
    fn fix(&mut self, t: i64) {
        for e in t..t + 3 {
            let p = self.t(nx(e)) as usize;
            let ip = self.ine[p];
            if self.h(e) == -1 || ip == -1 || self.t(nx(ip)) != p as i64 || self.h(ip) != -1 {
                self.ine[p] = e;
            }
        }
    }
    fn flip(&mut self, a: i64) {
        let b = self.h(a);
        let a0 = a - a % 3;
        let ar = a0 + (a + 2) % 3;
        let b0 = b - b % 3;
        let bl = b0 + (b + 2) % 3;
        let (p0, p1) = (self.t(ar), self.t(bl));
        self.tri[a as usize] = p1 as u32;
        self.tri[b as usize] = p0 as u32;
        let hbl = self.h(bl);
        self.link(a, hbl);
        let har = self.h(ar);
        self.link(b, har);
        self.link(ar, bl);
        let qs = [self.t(a0), self.t(a0 + 1), self.t(a0 + 2), self.t(b0), self.t(b0 + 1), self.t(b0 + 2)];
        for q in qs {
            self.ine[q as usize] = -1;
        }
        self.fix(a0);
        self.fix(b0);
    }
    fn enforce(&mut self, a: i64, b: i64, dep: u32) {
        if a == b || dep > 8 {
            return;
        }
        if self.find(a, b) >= 0 {
            return;
        }
        // sisi pertama yang dipotong ruas A→B, atau titik yang tepat berada di garis
        let (mut e0, mut mid) = (-1i64, -1i64);
        self.around(a, &mut |k, e| {
            let (x, y) = (k.t(e), k.t(pv(e)));
            if x == b || y == b {
                e0 = -2;
                return Some(1);
            }
            for w in [x, y] {
                if k.or(a, b, w).abs() < 1e-7 {
                    let c = k.c;
                    let (au, bu, wu) = (a as usize, b as usize, w as usize);
                    let d = (c[wu * 2] - c[au * 2]) * (c[bu * 2] - c[au * 2]) + (c[wu * 2 + 1] - c[au * 2 + 1]) * (c[bu * 2 + 1] - c[au * 2 + 1]);
                    let (dx, dy) = (c[bu * 2] - c[au * 2], c[bu * 2 + 1] - c[au * 2 + 1]);
                    let l2 = dx * dx + dy * dy;
                    if d > 0.0 && d < l2 {
                        mid = w;
                        return Some(1);
                    }
                }
            }
            if k.cross(a, b, y, x) {
                e0 = pv(e);
                return Some(1);
            }
            None
        });
        if e0 == -2 {
            return;
        }
        if mid >= 0 {
            self.enforce(a, mid, dep + 1);
            self.enforce(mid, b, dep + 1);
            return;
        }
        if e0 < 0 {
            return;
        }
        let mut q: VecDeque<(i64, i64)> = VecDeque::new();
        let mut e = e0;
        let mut g = 0;
        loop {
            g += 1;
            if g >= 4000 {
                break;
            }
            q.push_back((self.t(e), self.t(nx(e))));
            let o = self.h(e);
            if o == -1 {
                return;
            }
            let w = self.t(pv(o));
            if w == b {
                break;
            }
            let s = self.or(a, b, w);
            if s.abs() < 1e-7 {
                // garis melewati titik w: pecah di w
                self.enforce(a, w, dep + 1);
                self.enforce(w, b, dep + 1);
                return;
            }
            let su = self.or(a, b, self.t(nx(o)));
            e = if (su > 0.0) == (s > 0.0) { pv(o) } else { nx(o) };
        }
        let mut it = 0usize;
        let lim = q.len() * 60 + 60;
        while !q.is_empty() && {
            it += 1;
            it < lim
        } {
            let (u, v) = q.pop_front().unwrap();
            let h = self.find(u, v);
            if h < 0 {
                continue;
            }
            let hb = self.h(h);
            if hb == -1 {
                continue;
            }
            let (p0, p1) = (self.t(pv(h)), self.t(pv(hb)));
            if !self.cross(p0, p1, u, v) {
                q.push_back((u, v));
                continue;
            }
            self.flip(h);
            if p0 != a && p0 != b && p1 != a && p1 != b && self.cross(a, b, p0, p1) {
                q.push_back((p0, p1));
            }
        }
    }
}

/// `gridOf(tin, cellWanted)`: Z tiap simpul grid (interpolasi dalam segitiga), Float32.
pub fn grid_of(t: &TinPit, cell_wanted: Option<f64>) -> Grid {
    let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for i in 0..t.x.len() {
        if t.x[i] < x0 {
            x0 = t.x[i];
        }
        if t.x[i] > x1 {
            x1 = t.x[i];
        }
        if t.y[i] < y0 {
            y0 = t.y[i];
        }
        if t.y[i] > y1 {
            y1 = t.y[i];
        }
    }
    let cell = match cell_wanted {
        Some(c) if c != 0.0 && !c.is_nan() => c,
        _ => 1f64.max(((x1 - x0).max(y1 - y0) / 800.0).ceil()),
    };
    let nx = ((x1 - x0) / cell).floor() as usize + 2;
    let ny = ((y1 - y0) / cell).floor() as usize + 2;
    let mut gz = vec![f32::NAN; nx * ny];
    for q in t.t.chunks_exact(3) {
        let (a, b, c) = (q[0] as usize, q[1] as usize, q[2] as usize);
        let (ax, ay) = ((t.x[a] - x0) / cell, (t.y[a] - y0) / cell);
        let (bx, by) = ((t.x[b] - x0) / cell, (t.y[b] - y0) / cell);
        let (cx, cy) = ((t.x[c] - x0) / cell, (t.y[c] - y0) / cell);
        let det = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
        if det == 0.0 || det.is_nan() {
            continue;
        }
        let i0 = 0f64.max(ax.min(bx).min(cx).ceil()) as i64;
        let i1 = ((nx - 1) as f64).min(ax.max(bx).max(cx).floor()) as i64;
        let j0 = 0f64.max(ay.min(by).min(cy).ceil()) as i64;
        let j1 = ((ny - 1) as f64).min(ay.max(by).max(cy).floor()) as i64;
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (fi, fj) = (i as f64, j as f64);
                let l1 = ((by - cy) * (fi - cx) + (cx - bx) * (fj - cy)) / det;
                let l2 = ((cy - ay) * (fi - cx) + (ax - cx) * (fj - cy)) / det;
                let l3 = 1.0 - l1 - l2;
                if l1 >= -1e-6 && l2 >= -1e-6 && l3 >= -1e-6 {
                    gz[j as usize * nx + i as usize] = (l1 * t.z[a] + l2 * t.z[b] + l3 * t.z[c]) as f32;
                }
            }
        }
    }
    Grid { x0, y0, cell, nx, ny, z: gz }
}

/// `gridZ(Gd, E, N)`: bilinear dari simpul yang ada; NaN di luar.
pub fn grid_z(g: &Grid, e: f64, n: f64) -> f64 {
    let fx = (e - g.x0) / g.cell;
    let fy = (n - g.y0) / g.cell;
    let (i, j) = (fx.floor(), fy.floor());
    if !(i >= 0.0 && j >= 0.0 && i < (g.nx - 1) as f64 && j < (g.ny - 1) as f64) {
        return f64::NAN;
    }
    let (tx, ty) = (fx - i, fy - j);
    let (i, j) = (i as usize, j as usize);
    let (mut s, mut w) = (0f64, 0f64);
    for (di, dj, k) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
        let z = g.z[(j + dj) * g.nx + i + di] as f64;
        if !z.is_nan() {
            s += z * k;
            w += k;
        }
    }
    if w > 1e-9 { s / w } else { f64::NAN }
}

/// `topoZ(E, N)` tanpa permukaan kerja (WS) dan tanpa batas RL atas (CAPG): RL terendah dari grid topografi aktif.
pub fn topo_z(grids: &[&Grid], e: f64, n: f64) -> f64 {
    let mut m = f64::NAN;
    for g in grids {
        let z = grid_z(g, e, n);
        if !z.is_nan() && !(m <= z) {
            m = z;
        }
    }
    m
}
