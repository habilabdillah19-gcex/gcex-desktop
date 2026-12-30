//! Permukaan TIN presisi — port Pit Studio HTML 0.1.39 `a43_presisi.js` (pxRapat / pxOfStrings / pxOfTin) dan GC-Ex
//! `web-src/tinz.js` (TINZ) di atas port Delaunator v5 (`web-src/delaunator.min.js`, predikat orient2d robust Shewchuk).
//! Z di (x, y) = interpolasi linear di dalam segitiga yang memuat titik itu; di luar segitiga = `None` (cara DTM Surpac).
//! Delaunator diport baris demi baris (bukan crate) agar segitiga — dan karena itu Z — identik dengan HTML.

use std::collections::HashMap;

// ---------------------------------------------------------------- Delaunator v5

const EPSILON: f64 = f64::EPSILON; // Math.pow(2, -52)

/// `orient2d` robust-predicates (JS): positif = searah jarum jam (kebalikan tanda Shewchuk asli).
fn orient(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> f64 {
    -robust::orient2d(robust::Coord { x: ax, y: ay }, robust::Coord { x: bx, y: by }, robust::Coord { x: cx, y: cy })
}
fn dist(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (dx, dy) = (ax - bx, ay - by);
    dx * dx + dy * dy
}
fn in_circle(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, px: f64, py: f64) -> bool {
    let (dx, dy, ex, ey, fx, fy) = (ax - px, ay - py, bx - px, by - py, cx - px, cy - py);
    let (ap, bp, cp) = (dx * dx + dy * dy, ex * ex + ey * ey, fx * fx + fy * fy);
    dx * (ey * cp - bp * fy) - dy * (ex * cp - bp * fx) + ap * (ex * fy - ey * fx) < 0.0
}
fn circumradius(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> f64 {
    let (dx, dy, ex, ey) = (bx - ax, by - ay, cx - ax, cy - ay);
    let (bl, cl) = (dx * dx + dy * dy, ex * ex + ey * ey);
    let d = 0.5 / (dx * ey - dy * ex);
    let (x, y) = ((ey * bl - dy * cl) * d, (dx * cl - ex * bl) * d);
    x * x + y * y
}
fn circumcenter(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> (f64, f64) {
    let (dx, dy, ex, ey) = (bx - ax, by - ay, cx - ax, cy - ay);
    let (bl, cl) = (dx * dx + dy * dy, ex * ex + ey * ey);
    let d = 0.5 / (dx * ey - dy * ex);
    (ax + (ey * bl - dy * cl) * d, ay + (dx * cl - ex * bl) * d)
}
fn quicksort(ids: &mut [u32], dists: &[f64], left: isize, right: isize) {
    if right - left <= 20 {
        for i in left + 1..=right {
            let temp = ids[i as usize];
            let td = dists[temp as usize];
            let mut j = i - 1;
            while j >= left && dists[ids[j as usize] as usize] > td {
                ids[(j + 1) as usize] = ids[j as usize];
                j -= 1;
            }
            ids[(j + 1) as usize] = temp;
        }
    } else {
        let median = (left + right) >> 1;
        let (mut i, mut j) = (left + 1, right);
        let d = |ids: &[u32], k: isize| dists[ids[k as usize] as usize];
        ids.swap(median as usize, i as usize);
        if d(ids, left) > d(ids, right) {
            ids.swap(left as usize, right as usize);
        }
        if d(ids, i) > d(ids, right) {
            ids.swap(i as usize, right as usize);
        }
        if d(ids, left) > d(ids, i) {
            ids.swap(left as usize, i as usize);
        }
        let temp = ids[i as usize];
        let td = dists[temp as usize];
        loop {
            loop {
                i += 1;
                if !(d(ids, i) < td) {
                    break;
                }
            }
            loop {
                j -= 1;
                if !(d(ids, j) > td) {
                    break;
                }
            }
            if j < i {
                break;
            }
            ids.swap(i as usize, j as usize);
        }
        ids[(left + 1) as usize] = ids[j as usize];
        ids[j as usize] = temp;
        if right - i + 1 >= j - left {
            quicksort(ids, dists, i, right);
            quicksort(ids, dists, left, j - 1);
        } else {
            quicksort(ids, dists, left, j - 1);
            quicksort(ids, dists, i, right);
        }
    }
}

pub struct Delaunay {
    pub triangles: Vec<u32>,
    pub halfedges: Vec<i32>,
}

struct Kerja<'a> {
    c: &'a [f64],
    tri: Vec<u32>,
    he: Vec<i32>,
    len: usize,
    hull_prev: Vec<u32>,
    hull_next: Vec<u32>,
    hull_tri: Vec<u32>,
    hull_hash: Vec<i32>,
    hash_size: usize,
    hull_start: u32,
    cx: f64,
    cy: f64,
    stack: [u32; 512],
}

impl Kerja<'_> {
    fn hash_key(&self, x: f64, y: f64) -> usize {
        let (dx, dy) = (x - self.cx, y - self.cy);
        let p = dx / (dx.abs() + dy.abs());
        let a = (if dy > 0.0 { 3.0 - p } else { 1.0 + p }) / 4.0;
        let k = (a * self.hash_size as f64).floor();
        // JS: NaN → kunci tak sah; hanya terjadi bila titik tepat di pusat lingkaran awal
        if k.is_finite() { (k as usize) % self.hash_size } else { 0 }
    }
    fn link(&mut self, a: usize, b: i32) {
        self.he[a] = b;
        if b != -1 {
            self.he[b as usize] = a as i32;
        }
    }
    fn add(&mut self, i0: u32, i1: u32, i2: u32, a: i32, b: i32, c: i32) -> usize {
        let t = self.len;
        self.tri[t] = i0;
        self.tri[t + 1] = i1;
        self.tri[t + 2] = i2;
        self.link(t, a);
        self.link(t + 1, b);
        self.link(t + 2, c);
        self.len += 3;
        t
    }
    fn legalize(&mut self, mut a: usize) -> usize {
        let (mut i, mut ar);
        i = 0usize;
        loop {
            let b = self.he[a];
            let a0 = a - a % 3;
            ar = a0 + (a + 2) % 3;
            if b == -1 {
                if i == 0 {
                    break;
                }
                i -= 1;
                a = self.stack[i] as usize;
                continue;
            }
            let b = b as usize;
            let b0 = b - b % 3;
            let al = a0 + (a + 1) % 3;
            let bl = b0 + (b + 2) % 3;
            let (p0, pr, pl, p1) = (self.tri[ar] as usize, self.tri[a] as usize, self.tri[al] as usize, self.tri[bl] as usize);
            let c = self.c;
            let illegal = in_circle(c[2 * p0], c[2 * p0 + 1], c[2 * pr], c[2 * pr + 1], c[2 * pl], c[2 * pl + 1], c[2 * p1], c[2 * p1 + 1]);
            if illegal {
                self.tri[a] = p1 as u32;
                self.tri[b] = p0 as u32;
                let hbl = self.he[bl];
                if hbl == -1 {
                    let mut e = self.hull_start;
                    loop {
                        if self.hull_tri[e as usize] as usize == bl {
                            self.hull_tri[e as usize] = a as u32;
                            break;
                        }
                        e = self.hull_prev[e as usize];
                        if e == self.hull_start {
                            break;
                        }
                    }
                }
                self.link(a, hbl);
                let har = self.he[ar];
                self.link(b, har);
                self.link(ar, bl as i32);
                let br = b0 + (b + 1) % 3;
                if i < self.stack.len() {
                    self.stack[i] = br as u32;
                    i += 1;
                }
            } else {
                if i == 0 {
                    break;
                }
                i -= 1;
                a = self.stack[i] as usize;
            }
        }
        ar
    }
}

/// Triangulasi Delaunay titik `c` = [x0, y0, x1, y1, …]; `None` bila semua titik segaris.
pub fn delaunay(c: &[f64]) -> Option<Delaunay> {
    let n = c.len() / 2;
    if n < 3 {
        return None;
    }
    let max_tri = (2 * n).saturating_sub(5);
    let hash_size = (n as f64).sqrt().ceil() as usize;
    let mut ids: Vec<u32> = (0..n as u32).collect();
    let mut dists = vec![0f64; n];
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for i in 0..n {
        let (x, y) = (c[2 * i], c[2 * i + 1]);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    // JS memakai perbandingan `<` / `>` (bukan Math.min) — sama untuk angka berhingga
    let (cx, cy) = ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0);
    let (mut i0, mut i1, mut i2) = (0usize, 0usize, 0usize);
    let mut md = f64::INFINITY;
    for i in 0..n {
        let d = dist(cx, cy, c[2 * i], c[2 * i + 1]);
        if d < md {
            i0 = i;
            md = d;
        }
    }
    let (i0x, i0y) = (c[2 * i0], c[2 * i0 + 1]);
    md = f64::INFINITY;
    for i in 0..n {
        if i == i0 {
            continue;
        }
        let d = dist(i0x, i0y, c[2 * i], c[2 * i + 1]);
        if d < md && d > 0.0 {
            i1 = i;
            md = d;
        }
    }
    let (mut i1x, mut i1y) = (c[2 * i1], c[2 * i1 + 1]);
    let mut min_r = f64::INFINITY;
    for i in 0..n {
        if i == i0 || i == i1 {
            continue;
        }
        let r = circumradius(i0x, i0y, i1x, i1y, c[2 * i], c[2 * i + 1]);
        if r < min_r {
            i2 = i;
            min_r = r;
        }
    }
    let (mut i2x, mut i2y) = (c[2 * i2], c[2 * i2 + 1]);
    if min_r == f64::INFINITY {
        return None; // semua titik segaris: tanpa segitiga
    }
    if orient(i0x, i0y, i1x, i1y, i2x, i2y) < 0.0 {
        std::mem::swap(&mut i1, &mut i2);
        std::mem::swap(&mut i1x, &mut i2x);
        std::mem::swap(&mut i1y, &mut i2y);
    }
    let (ccx, ccy) = circumcenter(i0x, i0y, i1x, i1y, i2x, i2y);
    for i in 0..n {
        dists[i] = dist(c[2 * i], c[2 * i + 1], ccx, ccy);
    }
    quicksort(&mut ids, &dists, 0, n as isize - 1);
    let mut k = Kerja {
        c,
        tri: vec![0; 3 * max_tri],
        he: vec![0; 3 * max_tri],
        len: 0,
        hull_prev: vec![0; n],
        hull_next: vec![0; n],
        hull_tri: vec![0; n],
        hull_hash: vec![-1; hash_size],
        hash_size,
        hull_start: i0 as u32,
        cx: ccx,
        cy: ccy,
        stack: [0; 512],
    };
    let (i0u, i1u, i2u) = (i0 as u32, i1 as u32, i2 as u32);
    k.hull_next[i0] = i1u;
    k.hull_prev[i2] = i1u;
    k.hull_next[i1] = i2u;
    k.hull_prev[i0] = i2u;
    k.hull_next[i2] = i0u;
    k.hull_prev[i1] = i0u;
    k.hull_tri[i0] = 0;
    k.hull_tri[i1] = 1;
    k.hull_tri[i2] = 2;
    let h = k.hash_key(i0x, i0y);
    k.hull_hash[h] = i0 as i32;
    let h = k.hash_key(i1x, i1y);
    k.hull_hash[h] = i1 as i32;
    let h = k.hash_key(i2x, i2y);
    k.hull_hash[h] = i2 as i32;
    k.add(i0u, i1u, i2u, -1, -1, -1);
    let (mut xp, mut yp) = (0.0, 0.0);
    for kk in 0..n {
        let i = ids[kk] as usize;
        let (x, y) = (c[2 * i], c[2 * i + 1]);
        if kk > 0 && (x - xp).abs() <= EPSILON && (y - yp).abs() <= EPSILON {
            continue;
        }
        xp = x;
        yp = y;
        if i == i0 || i == i1 || i == i2 {
            continue;
        }
        let mut start: i32 = 0;
        let key = k.hash_key(x, y);
        for j in 0..hash_size {
            start = k.hull_hash[(key + j) % hash_size];
            if start != -1 && start as u32 != k.hull_next[start as usize] {
                break;
            }
        }
        if start < 0 {
            continue;
        }
        let start = k.hull_prev[start as usize];
        let mut e = start;
        let mut putus = false;
        loop {
            let q = k.hull_next[e as usize];
            if !(orient(x, y, c[2 * e as usize], c[2 * e as usize + 1], c[2 * q as usize], c[2 * q as usize + 1]) >= 0.0) {
                break;
            }
            e = q;
            if e == start {
                putus = true;
                break;
            }
        }
        if putus {
            continue; // titik kemungkinan rangkap
        }
        let ht = k.hull_tri[e as usize] as i32;
        let t = k.add(e, i as u32, k.hull_next[e as usize], -1, -1, ht);
        let l = k.legalize(t + 2);
        k.hull_tri[i] = l as u32;
        k.hull_tri[e as usize] = t as u32;
        let mut nn = k.hull_next[e as usize];
        loop {
            let q = k.hull_next[nn as usize];
            if !(orient(x, y, c[2 * nn as usize], c[2 * nn as usize + 1], c[2 * q as usize], c[2 * q as usize + 1]) < 0.0) {
                break;
            }
            let (hi, hn) = (k.hull_tri[i] as i32, k.hull_tri[nn as usize] as i32);
            let t = k.add(nn, i as u32, q, hi, -1, hn);
            let l = k.legalize(t + 2);
            k.hull_tri[i] = l as u32;
            k.hull_next[nn as usize] = nn;
            nn = q;
        }
        if e == start {
            loop {
                let q = k.hull_prev[e as usize];
                if !(orient(x, y, c[2 * q as usize], c[2 * q as usize + 1], c[2 * e as usize], c[2 * e as usize + 1]) < 0.0) {
                    break;
                }
                let (he_, hq) = (k.hull_tri[e as usize] as i32, k.hull_tri[q as usize] as i32);
                let t = k.add(q, i as u32, e, -1, he_, hq);
                k.legalize(t + 2);
                k.hull_tri[q as usize] = t as u32;
                k.hull_next[e as usize] = e;
                e = q;
            }
        }
        k.hull_start = e;
        k.hull_prev[i] = e;
        k.hull_next[e as usize] = i as u32;
        k.hull_prev[nn as usize] = i as u32;
        k.hull_next[i] = nn;
        let h = k.hash_key(x, y);
        k.hull_hash[h] = i as i32;
        let h = k.hash_key(c[2 * e as usize], c[2 * e as usize + 1]);
        k.hull_hash[h] = e as i32;
    }
    let len = k.len;
    k.tri.truncate(len);
    k.he.truncate(len);
    Some(Delaunay { triangles: k.tri, halfedges: k.he })
}

// ---------------------------------------------------------------- TINZ

/// `Math.hypot` V8 (dua argumen, penjumlahan terkompensasi) — agar ambang segitiga panjang identik dengan HTML.
pub fn js_hypot(a: f64, b: f64) -> f64 {
    let (a, b) = (a.abs(), b.abs());
    let m = a.max(b);
    if m == 0.0 {
        return 0.0;
    }
    if m.is_infinite() {
        return f64::INFINITY;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for v in [a, b] {
        let n = v / m;
        let s = n * n - comp;
        let p = sum + s;
        comp = (p - sum) - s;
        sum = p;
    }
    sum.sqrt() * m
}

/// `Math.hypot(a,b,c)` V8 (tiga argumen, urutan penjumlahan sama)
pub fn js_hypot3(a: f64, b: f64, c: f64) -> f64 {
    let (a, b, c) = (a.abs(), b.abs(), c.abs());
    let m = a.max(b).max(c);
    if m == 0.0 {
        return 0.0;
    }
    if m.is_infinite() {
        return f64::INFINITY;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for v in [a, b, c] {
        let n = v / m;
        let s = n * n - comp;
        let p = sum + s;
        comp = (p - sum) - s;
        sum = p;
    }
    sum.sqrt() * m
}

/// Permukaan TIN dengan indeks grid (CSR) untuk mencari segitiga.
pub struct Tin {
    ox: f64,
    oy: f64,
    c: Vec<f64>,
    z: Vec<f64>,
    t: Vec<u32>,
    x0: f64,
    y0: f64,
    cs: f64,
    gx: usize,
    gy: usize,
    cnt: Vec<u32>,
    lst: Vec<u32>,
    pub nt: usize,
    pub n: usize,
    /// segitiga yang dibuang (tepi panjang); kosong = tidak ada
    buang: Vec<bool>,
}

impl Tin {
    /// Segitiga yang dipakai (tanpa yang dibuang), sudut dalam koordinat dunia.
    pub fn segitiga(&self) -> impl Iterator<Item = [[f64; 3]; 3]> + '_ {
        (0..self.t.len() / 3).filter(|&q| !self.buang.get(q).copied().unwrap_or(false)).map(move |q| {
            [0, 1, 2].map(|k| {
                let i = self.t[3 * q + k] as usize;
                [self.c[2 * i] + self.ox, self.c[2 * i + 1] + self.oy, self.z[i]]
            })
        })
    }

    /// Z di (x, y) atau `None` di luar segitiga.
    pub fn z(&self, x: f64, y: f64) -> Option<f64> {
        let (px, py) = (x - self.ox, y - self.oy);
        let ii = ((px - self.x0) / self.cs).floor();
        let jj = ((py - self.y0) / self.cs).floor();
        if !(ii >= 0.0 && jj >= 0.0 && ii < self.gx as f64 && jj < self.gy as f64) {
            return None;
        }
        let cell = jj as usize * self.gx + ii as usize;
        let c = &self.c;
        for s in self.cnt[cell]..self.cnt[cell + 1] {
            let tt = self.lst[s as usize] as usize;
            let (a, b, cc) = (self.t[3 * tt] as usize, self.t[3 * tt + 1] as usize, self.t[3 * tt + 2] as usize);
            let (ax, ay, bx, by, cx, cy) = (c[2 * a], c[2 * a + 1], c[2 * b], c[2 * b + 1], c[2 * cc], c[2 * cc + 1]);
            let den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
            if den.abs() < 1e-12 {
                continue;
            }
            let wa = ((by - cy) * (px - cx) + (cx - bx) * (py - cy)) / den;
            let wb = ((cy - ay) * (px - cx) + (ax - cx) * (py - cy)) / den;
            let wc = 1.0 - wa - wb;
            let e = -1e-9;
            if wa >= e && wb >= e && wc >= e {
                return Some(wa * self.z[a] + wb * self.z[b] + wc * self.z[cc]);
            }
        }
        None
    }
}

/// Bangun indeks dari titik relatif `c`, segitiga `t`, dan tanda segitiga yang dibuang.
fn indeks(ox: f64, oy: f64, c: Vec<f64>, z: Vec<f64>, t: Vec<u32>, skip: Option<Vec<bool>>) -> Option<Tin> {
    let n = c.len() / 2;
    let nt = t.len() / 3;
    if nt == 0 {
        return None;
    }
    let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for i in 0..n {
        let (xx, yy) = (c[2 * i], c[2 * i + 1]);
        if xx < x0 {
            x0 = xx;
        }
        if xx > x1 {
            x1 = xx;
        }
        if yy < y0 {
            y0 = yy;
        }
        if yy > y1 {
            y1 = yy;
        }
    }
    let mut cs = (((x1 - x0) * (y1 - y0)).max(1.0) / nt as f64).sqrt() * 1.5;
    cs = cs.max(0.5);
    let (mut gx, mut gy);
    loop {
        gx = ((x1 - x0) / cs).floor() as usize + 1;
        gy = ((y1 - y0) / cs).floor() as usize + 1;
        if (gx * gy) as f64 <= 4e6 {
            break;
        }
        cs *= 1.5;
    }
    let mut tb = vec![0i64; 4 * nt];
    let mut cnt = vec![0u32; gx * gy + 1];
    for q in 0..nt {
        if skip.as_ref().is_some_and(|s| s[q]) {
            tb[4 * q] = 1;
            tb[4 * q + 1] = 0;
            continue;
        }
        let (a, b, cc) = (t[3 * q] as usize, t[3 * q + 1] as usize, t[3 * q + 2] as usize);
        let mnx = c[2 * a].min(c[2 * b]).min(c[2 * cc]);
        let mxx = c[2 * a].max(c[2 * b]).max(c[2 * cc]);
        let mny = c[2 * a + 1].min(c[2 * b + 1]).min(c[2 * cc + 1]);
        let mxy = c[2 * a + 1].max(c[2 * b + 1]).max(c[2 * cc + 1]);
        let (i0, i1, j0, j1) =
            (((mnx - x0) / cs).floor() as i64, ((mxx - x0) / cs).floor() as i64, ((mny - y0) / cs).floor() as i64, ((mxy - y0) / cs).floor() as i64);
        tb[4 * q..4 * q + 4].copy_from_slice(&[i0, i1, j0, j1]);
        for ci in i0..=i1 {
            for cj in j0..=j1 {
                cnt[cj as usize * gx + ci as usize + 1] += 1;
            }
        }
    }
    for i in 1..=gx * gy {
        cnt[i] += cnt[i - 1];
    }
    let mut lst = vec![0u32; cnt[gx * gy] as usize];
    let mut pos: Vec<u32> = cnt[..gx * gy].to_vec();
    for q in 0..nt {
        for ci in tb[4 * q]..=tb[4 * q + 1] {
            for cj in tb[4 * q + 2]..=tb[4 * q + 3] {
                let k = cj as usize * gx + ci as usize;
                lst[pos[k] as usize] = q as u32;
                pos[k] += 1;
            }
        }
    }
    Some(Tin { ox, oy, c, z, t, x0, y0, cs, gx, gy, cnt, lst, nt, n, buang: skip.unwrap_or_default() })
}

/// `TINZ(P, {faktor, tepi, lantai})`: `lantai` = batas panjang sisi paling kecil (m). Titik ditriangulasi Delaunay (titik < 1 mm disatukan, Z rata-rata).
pub fn tinz(p: &[[f64; 3]], faktor: f64, tepi: bool, lantai: f64) -> Option<Tin> {
    let (mut x, mut y, mut z, mut k) = (Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new());
    let mut m: HashMap<(i64, i64), usize> = HashMap::new();
    let bulat = |v: f64| (v * 1000.0 + 0.5).floor() as i64; // Math.round
    for q in p {
        if !q.iter().all(|v| v.is_finite()) {
            continue;
        }
        let key = (bulat(q[0]), bulat(q[1]));
        if let Some(&j) = m.get(&key) {
            z[j] += q[2];
            k[j] += 1.0;
            continue;
        }
        m.insert(key, x.len());
        x.push(q[0]);
        y.push(q[1]);
        z.push(q[2]);
        k.push(1.0);
    }
    for i in 0..z.len() {
        z[i] /= k[i];
    }
    let n = x.len();
    if n < 3 {
        return None;
    }
    let (ox, oy) = (x[0], y[0]);
    let mut c = vec![0f64; 2 * n];
    for i in 0..n {
        c[2 * i] = x[i] - ox;
        c[2 * i + 1] = y[i] - oy;
    }
    let d = delaunay(&c)?;
    let t = d.triangles;
    let nt = t.len() / 3;
    if nt == 0 {
        return None;
    }
    let mut skip = None;
    if faktor > 0.0 {
        let mut mx = vec![0f64; nt];
        for q in 0..nt {
            let (p1, p2, p3) = (t[3 * q] as usize, t[3 * q + 1] as usize, t[3 * q + 2] as usize);
            let l1 = js_hypot(c[2 * p1] - c[2 * p2], c[2 * p1 + 1] - c[2 * p2 + 1]);
            let l2 = js_hypot(c[2 * p2] - c[2 * p3], c[2 * p2 + 1] - c[2 * p3 + 1]);
            let l3 = js_hypot(c[2 * p3] - c[2 * p1], c[2 * p3 + 1] - c[2 * p1 + 1]);
            mx[q] = l1.max(l2).max(l3);
        }
        let mut srt = mx.clone();
        srt.sort_by(|a, b| a.total_cmp(b));
        let lim = (faktor * srt[srt.len() >> 1]).max(lantai);
        let mut sk: Vec<bool> = mx.iter().map(|&v| v > lim).collect();
        if tepi {
            let h = &d.halfedges;
            let mut sk2 = vec![false; nt];
            let mut qq = Vec::new();
            for e in 0..h.len() {
                if h[e] < 0 {
                    let t3 = e / 3;
                    if sk[t3] && !sk2[t3] {
                        sk2[t3] = true;
                        qq.push(t3);
                    }
                }
            }
            while let Some(t4) = qq.pop() {
                for k3 in 0..3 {
                    let o2 = h[3 * t4 + k3];
                    if o2 < 0 {
                        continue;
                    }
                    let t3 = o2 as usize / 3;
                    if sk[t3] && !sk2[t3] {
                        sk2[t3] = true;
                        qq.push(t3);
                    }
                }
            }
            sk = sk2;
        }
        skip = Some(sk);
    }
    indeks(ox, oy, c, z, t, skip)
}

/// `TINZ(null, {tri})`: segitiga TIN asli (desain buatan Pit Studio), tanpa triangulasi ulang.
pub fn tinz_tri(x: &[f64], y: &[f64], z: &[f64], tri: &[u32]) -> Option<Tin> {
    let n = x.len();
    if n < 3 {
        return None;
    }
    let (ox, oy) = (x[0], y[0]);
    let mut c = vec![0f64; 2 * n];
    for i in 0..n {
        c[2 * i] = x[i] - ox;
        c[2 * i + 1] = y[i] - oy;
    }
    let nt = tri.len() / 3;
    indeks(ox, oy, c, z.to_vec(), tri[..3 * nt].to_vec(), None)
}

/// `tinTepi`: segitiga bersisi > `mx` yang tersambung ke tepi luar TIN lewat segitiga panjang lain (lantai pit lebar di tengah tidak ikut).
pub fn tepi_panjang(t: &[u32], h: &[i32], x: &[f64], y: &[f64], mx: f64) -> Vec<bool> {
    let panjang = |q: usize| {
        let d = |a: usize, b: usize| js_hypot(x[t[3 * q + a] as usize] - x[t[3 * q + b] as usize], y[t[3 * q + a] as usize] - y[t[3 * q + b] as usize]);
        d(0, 1).max(d(1, 2)).max(d(2, 0)) > mx
    };
    let mut b = vec![false; t.len() / 3];
    let mut antre: Vec<usize> = (0..h.len()).filter(|&e| h[e] < 0).map(|e| e / 3).collect();
    while let Some(q) = antre.pop() {
        if !b[q] && panjang(q) {
            b[q] = true;
            antre.extend((0..3).filter_map(|k| (h[3 * q + k] >= 0).then_some(h[3 * q + k] as usize / 3)));
        }
    }
    b
}

/// `strRapat`: ruas string > `step` m dipecah; titik asli tetap.
pub fn str_rapat(l: &[Vec<[f64; 3]>], step: f64) -> Vec<Vec<[f64; 3]>> {
    l.iter()
        .map(|g| {
            let mut o: Vec<[f64; 3]> = Vec::with_capacity(g.len());
            for (i, q) in g.iter().enumerate() {
                if i > 0 {
                    let p = g[i - 1];
                    let m = (js_hypot(q[0] - p[0], q[1] - p[1]) / step).ceil() as i64;
                    for k in 1..m {
                        let t = k as f64 / m as f64;
                        o.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t]);
                    }
                }
                o.push(*q);
            }
            o
        })
        .collect()
}

/// `pxRapat`: titik string dirapatkan tiap `step` m sepanjang string (titik ber-NaN dilewati).
pub fn rapat(l: &[Vec<[f64; 3]>], step: f64) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for g in l {
        let mut p: Option<[f64; 3]> = None;
        for q in g {
            if q.iter().any(|v| v.is_nan()) {
                continue;
            }
            if let Some(p) = p {
                let d = js_hypot(q[0] - p[0], q[1] - p[1]);
                let m = (d / step).ceil() as i64;
                for k in 1..m {
                    let t = k as f64 / m as f64;
                    out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t]);
                }
            }
            out.push(*q);
            p = Some(*q);
        }
    }
    out
}

/// `pxOfStrings`: permukaan dari string (topografi / pit final impor) — dirapatkan 2 m, segitiga panjang (> 8 × median, paling sedikit 30 m)
/// di tepi dibuang. Tanpa batas 30 m, kontur as-built yang titiknya sangat rapat kehilangan hampir seluruh permukaannya.
pub fn dari_string(l: &[Vec<[f64; 3]>]) -> Option<Tin> {
    if l.is_empty() {
        return None;
    }
    tinz(&rapat(l, 2.0), 8.0, true, 30.0)
}

/// topografi untuk tampilan & RL di 3D: Delaunay penuh seperti `tinFrom(L,0)` HTML, segitiga panjang tidak dibuang
pub fn topografi(l: &[Vec<[f64; 3]>]) -> Option<Tin> {
    let a = l.iter().flatten().next()?;
    let t = crate::tin_pit::tin_from(l, 0.0, false, *a).ok()?;
    tinz_tri(&t.x, &t.y, &t.z, &t.t)
}

#[test]
fn topografi_tanpa_lubang() {
    // kontur berbentuk L: lekukannya hanya tertutup segitiga panjang
    let l = vec![vec![[0.0, 0.0, 10.0], [200.0, 0.0, 10.0], [200.0, 10.0, 12.0], [10.0, 10.0, 12.0], [10.0, 200.0, 14.0], [0.0, 200.0, 14.0], [0.0, 0.0, 10.0]]];
    assert!(dari_string(&l).unwrap().z(90.0, 90.0).is_none_or(f64::is_nan));
    let z = topografi(&l).unwrap().z(90.0, 90.0).unwrap();
    assert!((12.0..14.0).contains(&z), "{z}");
}
