//! Triangulasi Delaunay — port baris per baris Delaunator v5 (mapbox, ISC) yang tertanam di
//! Ore Works HTML, termasuk predikat `orient2d` robust (robust-predicates, Shewchuk), agar urutan
//! segitiga dan halfedge sama persis dengan versi HTML (segitiga tersimpan `tri`, kontur, dll.).

pub const EMPTY: usize = usize::MAX;

const EPSILON: f64 = 1.1102230246251565e-16;
const SPLITTER: f64 = 134217729.0;
const RESULTERRBOUND: f64 = (3.0 + 8.0 * EPSILON) * EPSILON;
const CCWERRBOUND_A: f64 = 3.3306690738754716e-16;
const CCWERRBOUND_B: f64 = 2.2204460492503146e-16;
const CCWERRBOUND_C: f64 = 1.1093356479670487e-31;

fn ambil(a: &[f64], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(f64::NAN)
}

/// `fast_expansion_sum_zeroelim`
fn sum(elen: usize, e: &[f64], flen: usize, f: &[f64], h: &mut [f64]) -> usize {
    let (mut q, mut qnew, mut hh, mut bvirt);
    let mut enow = e[0];
    let mut fnow = f[0];
    let (mut ei, mut fi) = (0usize, 0usize);
    if (fnow > enow) == (fnow > -enow) {
        q = enow;
        ei += 1;
        enow = ambil(e, ei);
    } else {
        q = fnow;
        fi += 1;
        fnow = ambil(f, fi);
    }
    let mut hi = 0usize;
    if ei < elen && fi < flen {
        if (fnow > enow) == (fnow > -enow) {
            qnew = enow + q;
            hh = q - (qnew - enow);
            ei += 1;
            enow = ambil(e, ei);
        } else {
            qnew = fnow + q;
            hh = q - (qnew - fnow);
            fi += 1;
            fnow = ambil(f, fi);
        }
        q = qnew;
        if hh != 0.0 {
            h[hi] = hh;
            hi += 1;
        }
        while ei < elen && fi < flen {
            if (fnow > enow) == (fnow > -enow) {
                qnew = q + enow;
                bvirt = qnew - q;
                hh = q - (qnew - bvirt) + (enow - bvirt);
                ei += 1;
                enow = ambil(e, ei);
            } else {
                qnew = q + fnow;
                bvirt = qnew - q;
                hh = q - (qnew - bvirt) + (fnow - bvirt);
                fi += 1;
                fnow = ambil(f, fi);
            }
            q = qnew;
            if hh != 0.0 {
                h[hi] = hh;
                hi += 1;
            }
        }
    }
    while ei < elen {
        qnew = q + enow;
        bvirt = qnew - q;
        hh = q - (qnew - bvirt) + (enow - bvirt);
        ei += 1;
        enow = ambil(e, ei);
        q = qnew;
        if hh != 0.0 {
            h[hi] = hh;
            hi += 1;
        }
    }
    while fi < flen {
        qnew = q + fnow;
        bvirt = qnew - q;
        hh = q - (qnew - bvirt) + (fnow - bvirt);
        fi += 1;
        fnow = ambil(f, fi);
        q = qnew;
        if hh != 0.0 {
            h[hi] = hh;
            hi += 1;
        }
    }
    if q != 0.0 || hi == 0 {
        h[hi] = q;
        hi += 1;
    }
    hi
}

/// `Two_Product` (dengan split): (x·y, galat)
fn dua_kali(x: f64, y: f64) -> (f64, f64) {
    let m = x * y;
    let c = SPLITTER * x;
    let xhi = c - (c - x);
    let xlo = x - xhi;
    let c = SPLITTER * y;
    let yhi = c - (c - y);
    let ylo = y - yhi;
    (m, xlo * ylo - (m - xhi * yhi - xlo * yhi - xhi * ylo))
}

/// `Two_Two_Diff` (s1, s0) − (t1, t0)
fn dua_dua_kurang(s1: f64, s0: f64, t1: f64, t0: f64) -> [f64; 4] {
    let mut u = [0.0; 4];
    let mut i = s0 - t0;
    let mut bvirt = s0 - i;
    u[0] = s0 - (i + bvirt) + (bvirt - t0);
    let j = s1 + i;
    bvirt = j - s1;
    let z = s1 - (j - bvirt) + (i - bvirt);
    i = z - t1;
    bvirt = z - i;
    u[1] = z - (i + bvirt) + (bvirt - t1);
    let u3 = j + i;
    bvirt = u3 - j;
    u[2] = j - (u3 - bvirt) + (i - bvirt);
    u[3] = u3;
    u
}

fn orient2d_adapt(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, detsum: f64) -> f64 {
    let acx = ax - cx;
    let bcx = bx - cx;
    let acy = ay - cy;
    let bcy = by - cy;
    let (s1, s0) = dua_kali(acx, bcy);
    let (t1, t0) = dua_kali(acy, bcx);
    let b = dua_dua_kurang(s1, s0, t1, t0);
    let mut det = b.iter().skip(1).fold(b[0], |a, &x| a + x);
    let mut errbound = CCWERRBOUND_B * detsum;
    if det >= errbound || -det >= errbound {
        return det;
    }
    let mut bvirt = ax - acx;
    let acxtail = ax - (acx + bvirt) + (bvirt - cx);
    bvirt = bx - bcx;
    let bcxtail = bx - (bcx + bvirt) + (bvirt - cx);
    bvirt = ay - acy;
    let acytail = ay - (acy + bvirt) + (bvirt - cy);
    bvirt = by - bcy;
    let bcytail = by - (bcy + bvirt) + (bvirt - cy);
    if acxtail == 0.0 && acytail == 0.0 && bcxtail == 0.0 && bcytail == 0.0 {
        return det;
    }
    errbound = CCWERRBOUND_C * detsum + RESULTERRBOUND * det.abs();
    det += acx * bcytail + bcy * acxtail - (acy * bcxtail + bcx * acytail);
    if det >= errbound || -det >= errbound {
        return det;
    }
    let (mut c1, mut c2, mut d) = ([0.0; 8], [0.0; 12], [0.0; 16]);
    let (s1, s0) = dua_kali(acxtail, bcy);
    let (t1, t0) = dua_kali(acytail, bcx);
    let u = dua_dua_kurang(s1, s0, t1, t0);
    let c1len = sum(4, &b, 4, &u, &mut c1);
    let (s1, s0) = dua_kali(acx, bcytail);
    let (t1, t0) = dua_kali(acy, bcxtail);
    let u = dua_dua_kurang(s1, s0, t1, t0);
    let c2len = sum(c1len, &c1, 4, &u, &mut c2);
    let (s1, s0) = dua_kali(acxtail, bcytail);
    let (t1, t0) = dua_kali(acytail, bcxtail);
    let u = dua_dua_kurang(s1, s0, t1, t0);
    let dlen = sum(c2len, &c2, 4, &u, &mut d);
    d[dlen - 1]
}

/// `orient2d` robust-predicates (tanda seperti versi JS yang dipakai Delaunator).
pub fn orient2d(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> f64 {
    let detleft = (ay - cy) * (bx - cx);
    let detright = (ax - cx) * (by - cy);
    let det = detleft - detright;
    let detsum = (detleft + detright).abs();
    if det.abs() >= CCWERRBOUND_A * detsum {
        det
    } else {
        -orient2d_adapt(ax, ay, bx, by, cx, cy, detsum)
    }
}

fn dist(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = ax - bx;
    let dy = ay - by;
    dx * dx + dy * dy
}

fn in_circle(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, px: f64, py: f64) -> bool {
    let dx = ax - px;
    let dy = ay - py;
    let ex = bx - px;
    let ey = by - py;
    let fx = cx - px;
    let fy = cy - py;
    let ap = dx * dx + dy * dy;
    let bp = ex * ex + ey * ey;
    let cp = fx * fx + fy * fy;
    dx * (ey * cp - bp * fy) - dy * (ex * cp - bp * fx) + ap * (ex * fy - ey * fx) < 0.0
}

fn circumradius(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> f64 {
    let dx = bx - ax;
    let dy = by - ay;
    let ex = cx - ax;
    let ey = cy - ay;
    let bl = dx * dx + dy * dy;
    let cl = ex * ex + ey * ey;
    let d = 0.5 / (dx * ey - dy * ex);
    let x = (ey * bl - dy * cl) * d;
    let y = (dx * cl - ex * bl) * d;
    x * x + y * y
}

fn circumcenter(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> (f64, f64) {
    let dx = bx - ax;
    let dy = by - ay;
    let ex = cx - ax;
    let ey = cy - ay;
    let bl = dx * dx + dy * dy;
    let cl = ex * ex + ey * ey;
    let d = 0.5 / (dx * ey - dy * ex);
    (ax + (ey * bl - dy * cl) * d, ay + (dx * cl - ex * bl) * d)
}

fn swap(a: &mut [u32], i: usize, j: usize) {
    a.swap(i, j);
}

fn quicksort(ids: &mut [u32], dists: &[f64], left: isize, right: isize) {
    let d = |ids: &[u32], k: isize| dists[ids[k as usize] as usize];
    if right - left <= 20 {
        for i in left + 1..=right {
            let temp = ids[i as usize];
            let temp_dist = dists[temp as usize];
            let mut j = i - 1;
            while j >= left && d(ids, j) > temp_dist {
                ids[(j + 1) as usize] = ids[j as usize];
                j -= 1;
            }
            ids[(j + 1) as usize] = temp;
        }
    } else {
        let median = (left + right) >> 1;
        let mut i = left + 1;
        let mut j = right;
        swap(ids, median as usize, i as usize);
        if d(ids, left) > d(ids, right) {
            swap(ids, left as usize, right as usize);
        }
        if d(ids, i) > d(ids, right) {
            swap(ids, i as usize, right as usize);
        }
        if d(ids, left) > d(ids, i) {
            swap(ids, left as usize, i as usize);
        }
        let temp = ids[i as usize];
        let temp_dist = dists[temp as usize];
        loop {
            loop {
                i += 1;
                if d(ids, i) >= temp_dist {
                    break;
                }
            }
            loop {
                j -= 1;
                if d(ids, j) <= temp_dist {
                    break;
                }
            }
            if j < i {
                break;
            }
            swap(ids, i as usize, j as usize);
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

pub struct Triangulasi {
    pub triangles: Vec<usize>,
    /// `EMPTY` = tanpa tetangga
    pub halfedges: Vec<usize>,
    pub hull: Vec<usize>,
}

struct D<'a> {
    c: &'a [f64],
    tri: Vec<u32>,
    he: Vec<i32>,
    hash_size: usize,
    hull_prev: Vec<u32>,
    hull_next: Vec<u32>,
    hull_tri: Vec<u32>,
    hull_hash: Vec<i32>,
    len: usize,
    cx: f64,
    cy: f64,
    hull_start: u32,
    stack: [u32; 512],
}

impl D<'_> {
    fn hash_key(&self, x: f64, y: f64) -> Option<usize> {
        let dx = x - self.cx;
        let dy = y - self.cy;
        let p = dx / (dx.abs() + dy.abs());
        let a = (if dy > 0.0 { 3.0 - p } else { 1.0 + p }) / 4.0;
        let k = (a * self.hash_size as f64).floor();
        if k.is_nan() {
            return None;
        }
        Some((k as i64).rem_euclid(self.hash_size as i64) as usize)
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
        let mut i = 0usize;
        let mut ar;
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
            let p0 = self.tri[ar] as usize;
            let pr = self.tri[a] as usize;
            let pl = self.tri[al] as usize;
            let p1 = self.tri[bl] as usize;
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

/// `new Delaunator(coords)` (coords = x0, y0, x1, y1, …).
pub fn triangulasi(coords: &[f64]) -> Triangulasi {
    let n = coords.len() >> 1;
    let max_tri = (2 * n).saturating_sub(5);
    let mut d = D {
        c: coords,
        tri: vec![0; 3 * max_tri],
        he: vec![0; 3 * max_tri],
        hash_size: (n as f64).sqrt().ceil() as usize,
        hull_prev: vec![0; n],
        hull_next: vec![0; n],
        hull_tri: vec![0; n],
        hull_hash: vec![0; (n as f64).sqrt().ceil() as usize],
        len: 0,
        cx: 0.0,
        cy: 0.0,
        hull_start: 0,
        stack: [0; 512],
    };
    let mut ids: Vec<u32> = (0..n as u32).collect();
    let mut dists = vec![0.0f64; n];
    let x = |i: usize| coords[2 * i];
    let y = |i: usize| coords[2 * i + 1];
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for i in 0..n {
        let (xx, yy) = (x(i), y(i));
        if xx < min_x {
            min_x = xx;
        }
        if yy < min_y {
            min_y = yy;
        }
        if xx > max_x {
            max_x = xx;
        }
        if yy > max_y {
            max_y = yy;
        }
    }
    let kosong = |hull: Vec<usize>| Triangulasi { triangles: Vec::new(), halfedges: Vec::new(), hull };
    if n == 0 {
        return kosong(Vec::new());
    }
    let cx = (min_x + max_x) / 2.0;
    let cy = (min_y + max_y) / 2.0;
    let (mut i0, mut i1, mut i2) = (0usize, 0usize, 0usize);
    let mut md = f64::INFINITY;
    for i in 0..n {
        let dd = dist(cx, cy, x(i), y(i));
        if dd < md {
            i0 = i;
            md = dd;
        }
    }
    let (i0x, i0y) = (x(i0), y(i0));
    md = f64::INFINITY;
    for i in 0..n {
        if i == i0 {
            continue;
        }
        let dd = dist(i0x, i0y, x(i), y(i));
        if dd < md && dd > 0.0 {
            i1 = i;
            md = dd;
        }
    }
    let (mut i1x, mut i1y) = (x(i1), y(i1));
    let mut min_r = f64::INFINITY;
    for i in 0..n {
        if i == i0 || i == i1 {
            continue;
        }
        let r = circumradius(i0x, i0y, i1x, i1y, x(i), y(i));
        if r < min_r {
            i2 = i;
            min_r = r;
        }
    }
    let (mut i2x, mut i2y) = (x(i2), y(i2));
    if min_r == f64::INFINITY {
        // semua titik segaris: hanya hull terurut
        for i in 0..n {
            let a = x(i) - x(0);
            dists[i] = if a != 0.0 && !a.is_nan() { a } else { y(i) - y(0) };
        }
        quicksort(&mut ids, &dists, 0, n as isize - 1);
        let mut hull = Vec::new();
        let mut d0 = f64::NEG_INFINITY;
        for &id in &ids {
            if dists[id as usize] > d0 {
                hull.push(id as usize);
                d0 = dists[id as usize];
            }
        }
        return kosong(hull);
    }
    if orient2d(i0x, i0y, i1x, i1y, i2x, i2y) < 0.0 {
        std::mem::swap(&mut i1, &mut i2);
        std::mem::swap(&mut i1x, &mut i2x);
        std::mem::swap(&mut i1y, &mut i2y);
    }
    let (ccx, ccy) = circumcenter(i0x, i0y, i1x, i1y, i2x, i2y);
    d.cx = ccx;
    d.cy = ccy;
    for i in 0..n {
        dists[i] = dist(x(i), y(i), ccx, ccy);
    }
    quicksort(&mut ids, &dists, 0, n as isize - 1);
    d.hull_start = i0 as u32;
    let mut hull_size = 3usize;
    d.hull_next[i0] = i1 as u32;
    d.hull_prev[i2] = i1 as u32;
    d.hull_next[i1] = i2 as u32;
    d.hull_prev[i0] = i2 as u32;
    d.hull_next[i2] = i0 as u32;
    d.hull_prev[i1] = i0 as u32;
    d.hull_tri[i0] = 0;
    d.hull_tri[i1] = 1;
    d.hull_tri[i2] = 2;
    d.hull_hash.fill(-1);
    for (i, px, py) in [(i0, i0x, i0y), (i1, i1x, i1y), (i2, i2x, i2y)] {
        if let Some(k) = d.hash_key(px, py) {
            d.hull_hash[k] = i as i32;
        }
    }
    d.len = 0;
    d.add(i0 as u32, i1 as u32, i2 as u32, -1, -1, -1);
    let (mut xp, mut yp) = (0.0f64, 0.0f64);
    let eps = 2f64.powi(-52);
    for k in 0..ids.len() {
        let i = ids[k] as usize;
        let (xx, yy) = (x(i), y(i));
        if k > 0 && (xx - xp).abs() <= eps && (yy - yp).abs() <= eps {
            continue;
        }
        xp = xx;
        yp = yy;
        if i == i0 || i == i1 || i == i2 {
            continue;
        }
        // cari tepi hull yang terlihat (hash sudut semu)
        let mut start: i64 = -1;
        if let Some(key) = d.hash_key(xx, yy) {
            for j in 0..d.hash_size {
                start = d.hull_hash[(key + j) % d.hash_size] as i64;
                if start != -1 && start != d.hull_next[start as usize] as i64 {
                    break;
                }
            }
        }
        if start < 0 {
            continue;
        }
        let start = d.hull_prev[start as usize] as usize;
        let mut e = start;
        let mut q;
        loop {
            q = d.hull_next[e] as usize;
            if orient2d(xx, yy, x(e), y(e), x(q), y(q)) >= 0.0 {
                e = q;
                if e == start {
                    e = usize::MAX;
                    break;
                }
            } else {
                break;
            }
        }
        if e == usize::MAX {
            continue;
        }
        let mut t = d.add(e as u32, i as u32, d.hull_next[e], -1, -1, d.hull_tri[e] as i32);
        let l = d.legalize(t + 2);
        d.hull_tri[i] = l as u32;
        d.hull_tri[e] = t as u32;
        hull_size += 1;
        let mut nn = d.hull_next[e] as usize;
        loop {
            q = d.hull_next[nn] as usize;
            if orient2d(xx, yy, x(nn), y(nn), x(q), y(q)) < 0.0 {
                t = d.add(nn as u32, i as u32, q as u32, d.hull_tri[i] as i32, -1, d.hull_tri[nn] as i32);
                let l = d.legalize(t + 2);
                d.hull_tri[i] = l as u32;
                d.hull_next[nn] = nn as u32;
                hull_size -= 1;
                nn = q;
            } else {
                break;
            }
        }
        if e == start {
            loop {
                q = d.hull_prev[e] as usize;
                if orient2d(xx, yy, x(q), y(q), x(e), y(e)) < 0.0 {
                    t = d.add(q as u32, i as u32, e as u32, -1, d.hull_tri[e] as i32, d.hull_tri[q] as i32);
                    d.legalize(t + 2);
                    d.hull_tri[q] = t as u32;
                    d.hull_next[e] = e as u32;
                    hull_size -= 1;
                    e = q;
                } else {
                    break;
                }
            }
        }
        d.hull_start = e as u32;
        d.hull_prev[i] = e as u32;
        d.hull_next[e] = i as u32;
        d.hull_prev[nn] = i as u32;
        d.hull_next[i] = nn as u32;
        if let Some(k) = d.hash_key(xx, yy) {
            d.hull_hash[k] = i as i32;
        }
        if let Some(k) = d.hash_key(x(e), y(e)) {
            d.hull_hash[k] = e as i32;
        }
    }
    let mut hull = Vec::with_capacity(hull_size);
    let mut s = d.hull_start;
    for _ in 0..hull_size {
        hull.push(s as usize);
        s = d.hull_next[s as usize];
    }
    let len = d.len;
    Triangulasi {
        triangles: d.tri[..len].iter().map(|&v| v as usize).collect(),
        halfedges: d.he[..len].iter().map(|&v| if v < 0 { EMPTY } else { v as usize }).collect(),
        hull,
    }
}
