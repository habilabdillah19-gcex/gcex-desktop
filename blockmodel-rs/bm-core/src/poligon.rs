//! Geometri poligon dig block: luas, potong persegi, titik di dalam, geser ke dalam, haluskan undakan, morfologi grid, dan
//! garis batas bersama antar poligon (tanpa celah / tumpang tindih).
use crate::tin::js_hypot as hypot;
use std::collections::{HashMap, HashSet};

pub type P2 = [f64; 2];

/// `lyIn` (ganjil-genap)
pub fn dalam(p: &[P2], x: f64, y: f64) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        if ((p[i][1] > y) != (p[j][1] > y)) && x < (p[j][0] - p[i][0]) * (y - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0] {
            c = !c;
        }
        j = i;
    }
    c
}
/// `lyOnEdge`
pub fn di_garis(p: &[P2], x: f64, y: f64) -> bool {
    (0..p.len()).any(|i| {
        let (a, b) = (p[(i + p.len() - 1) % p.len()], p[i]);
        let cr = (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
        cr.abs() <= 1e-6 * hypot(b[0] - a[0], b[1] - a[1]).max(1.0) && x >= a[0].min(b[0]) - 1e-6 && x <= a[0].max(b[0]) + 1e-6 && y >= a[1].min(b[1]) - 1e-6 && y <= a[1].max(b[1]) + 1e-6
    })
}
/// `lyArea`
pub fn luas(p: &[P2]) -> f64 {
    let n = p.len();
    ((0..n).fold(0.0, |a, i| {
        let j = (i + n - 1) % n;
        a + (p[j][0] + p[i][0]) * (p[j][1] - p[i][1])
    }) / 2.0)
        .abs()
}
/// `lyBB`: x0 x1 y0 y1
pub fn batas(p: &[P2]) -> [f64; 4] {
    p.iter().fold([1e18, -1e18, 1e18, -1e18], |b, p| [b[0].min(p[0]), b[1].max(p[0]), b[2].min(p[1]), b[3].max(p[1])])
}
/// `lyClip`: luas poligon di dalam persegi x0 x1 y0 y1
pub fn potong(p: &[P2], r: [f64; 4]) -> f64 {
    let o = potongan(p, r);
    if o.len() > 2 { luas(&o) } else { 0.0 }
}
/// Bagian poligon di dalam persegi x0 x1 y0 y1
pub fn potongan(p: &[P2], r: [f64; 4]) -> Vec<P2> {
    let mut o = p.to_vec();
    let mut n = Vec::with_capacity(p.len() + 4);
    for (a, v, s) in [(0, r[0], 1.0), (0, r[1], -1.0), (1, r[2], 1.0), (1, r[3], -1.0)] {
        n.clear();
        for i in 0..o.len() {
            let (p, q) = (o[i], o[(i + 1) % o.len()]);
            let (pi, qi) = ((p[a] - v) * s >= 0.0, (q[a] - v) * s >= 0.0);
            if pi {
                n.push(p);
            }
            if pi != qi {
                let t = (v - p[a]) / (q[a] - p[a]);
                n.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
            }
        }
        std::mem::swap(&mut o, &mut n);
        if o.is_empty() {
            break;
        }
    }
    o
}
/// `dbSegX`: dua ruas berpotongan di dalam
fn silang(a: P2, b: P2, c: P2, d: P2) -> bool {
    let o = |p: P2, q: P2, r: P2| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    o(a, b, c) * o(a, b, d) < -1e-12 && o(c, d, a) * o(c, d, b) < -1e-12
}
fn menyilang(o: &[P2]) -> bool {
    let n = o.len();
    (0..n).any(|i| (i + 2..n).any(|j| !(i == 0 && j == n - 1) && silang(o[i], o[(i + 1) % n], o[j], o[(j + 1) % n])))
}
fn putaran(p: &[P2]) -> f64 {
    (0..p.len()).fold(0.0, |s, i| {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        s + (a[0] * b[1] - b[0] * a[1])
    })
}
fn segaris(a: P2, b: P2, c: P2) -> f64 {
    (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
}
fn sebelah(p: &[P2], i: usize) -> (P2, P2, P2) {
    let n = p.len();
    (p[(i + n - 1) % n], p[i], p[(i + 1) % n])
}

/// `dbDP` (Douglas-Peucker)
pub fn sederhana(p: &[P2], tol: f64) -> Vec<P2> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut simpan = vec![false; p.len()];
    simpan[0] = true;
    simpan[p.len() - 1] = true;
    let mut st = vec![(0, p.len() - 1)];
    while let Some((r0, r1)) = st.pop() {
        let (a, b) = (p[r0], p[r1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = hypot(dx, dy);
        let (mut bi, mut bd) = (None, tol);
        for (i, p) in p.iter().enumerate().take(r1).skip(r0 + 1) {
            let d = if l != 0.0 { ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / l } else { hypot(p[0] - a[0], p[1] - a[1]) };
            if d > bd {
                bd = d;
                bi = Some(i);
            }
        }
        if let Some(i) = bi {
            simpan[i] = true;
            st.push((r0, i));
            st.push((i, r1));
        }
    }
    p.iter().zip(simpan).filter(|(_, s)| *s).map(|(p, _)| *p).collect()
}
/// Sisi ≥ `lg` tetap; sisi pendek diganti titik tengahnya. `true` = titik yang tidak boleh dibuang.
fn undakan(ruas: impl Iterator<Item = [P2; 2]>, lg: f64) -> Vec<(P2, bool)> {
    let mut p = vec![];
    for [a, b] in ruas {
        if hypot(b[0] - a[0], b[1] - a[1]) >= lg - 1e-9 {
            p.push((a, true));
            p.push((b, true));
        } else {
            p.push(([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], false));
        }
    }
    p
}
fn tanpa_ganda(p: Vec<(P2, bool)>) -> Vec<(P2, bool)> {
    let mut q: Vec<(P2, bool)> = vec![];
    for (p, k) in p {
        match q.last_mut() {
            Some((l, kl)) if hypot(l[0] - p[0], l[1] - p[1]) < 1e-9 => *kl |= k,
            _ => q.push((p, k)),
        }
    }
    q
}
/// `dbChamfer`: haluskan anak tangga poligon tertutup; `lm` = panjang sisi yang dipertahankan (m)
pub fn haluskan(v: &[P2], s0: f64, lm: f64) -> Vec<P2> {
    let n = v.len();
    if n < 4 || !(lm > 0.0) {
        return v.to_vec();
    }
    let mut q = tanpa_ganda(undakan((0..n).map(|i| [v[i], v[(i + 1) % n]]), lm / s0));
    if q.len() > 1 {
        let (a, b) = (q[0], q[q.len() - 1]);
        if hypot(a.0[0] - b.0[0], a.0[1] - b.0[1]) < 1e-9 {
            q[0].1 |= b.1;
            q.pop();
        }
    }
    let m = q.len();
    let mut pin: Vec<usize> = (0..m).filter(|&i| q[i].1).collect();
    if pin.is_empty() {
        let (mut bi, mut bd) = (0, -1.0);
        for i in 1..m {
            let d = hypot(q[i].0[0] - q[0].0[0], q[i].0[1] - q[0].0[1]);
            if d > bd {
                bd = d;
                bi = i;
            }
        }
        pin = vec![0, bi];
    }
    let (mut out, tol) = (vec![], 0.3 / s0);
    for k in 0..pin.len() {
        let (s1, e1) = (pin[k], pin[(k + 1) % pin.len()]);
        let mut ch = vec![];
        if pin.len() == 1 {
            ch.extend((0..=m).map(|j| q[(s1 + j) % m].0));
        } else {
            let mut j = s1;
            loop {
                ch.push(q[j].0);
                if j == e1 && ch.len() > 1 {
                    break;
                }
                j = (j + 1) % m;
                if ch.len() > m + 1 {
                    break;
                }
            }
        }
        let mut dp = sederhana(&ch, tol);
        dp.pop();
        out.extend(dp);
    }
    let o2: Vec<P2> = (0..out.len()).filter(|&i| { let (a, b, c) = sebelah(&out, i); segaris(a, b, c).abs() > 1e-9 }).map(|i| out[i]).collect();
    if o2.len() < 3 || menyilang(&o2) { v.to_vec() } else { o2 }
}
/// `dbSmoothOpen`: sama, untuk garis terbuka
fn haluskan_terbuka(q: &[P2], s0: f64, lm: f64) -> Vec<P2> {
    let n = q.len();
    if n < 3 || !(lm > 0.0) {
        return q.to_vec();
    }
    let mut p = vec![(q[0], true)];
    p.extend(undakan(q.windows(2).map(|w| [w[0], w[1]]), lm / s0));
    p.push((q[n - 1], true));
    let q = tanpa_ganda(p);
    let titik: Vec<P2> = q.iter().map(|q| q.0).collect();
    let (mut out, mut last) = (vec![], 0);
    for i in (1..q.len()).filter(|&i| q[i].1) {
        let dp = sederhana(&titik[last..=i], 0.3 / s0);
        out.extend_from_slice(&dp[!out.is_empty() as usize..]);
        last = i;
    }
    out
}

/// `dbOffset`: geser poligon ke dalam sejauh `d`; `None` = terlalu sempit
pub fn geser(p: &[P2], d: f64) -> Option<Vec<P2>> {
    let sama = |a: P2, b: P2| hypot(a[0] - b[0], a[1] - b[1]) <= 1e-6;
    let mut q: Vec<P2> = vec![];
    for &p in p {
        if q.last().is_none_or(|l| !sama(*l, p)) {
            q.push(p);
        }
    }
    if q.len() > 2 && hypot(q[0][0] - q[q.len() - 1][0], q[0][1] - q[q.len() - 1][1]) < 1e-6 {
        q.pop();
    }
    let p = q;
    let n = p.len();
    if n < 3 {
        return None;
    }
    let sa = putaran(&p);
    let sg = if sa > 0.0 { 1.0 } else { -1.0 };
    let mut l: Vec<(P2, P2)> = vec![];
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let h = hypot(dx, dy);
        if h < 1e-9 {
            continue;
        }
        let (nx, ny) = (-dy / h * sg, dx / h * sg);
        l.push(([a[0] + nx * d, a[1] + ny * d], [dx / h, dy / h]));
    }
    let x = |a: &(P2, P2), b: &(P2, P2)| {
        let c = a.1[0] * b.1[1] - a.1[1] * b.1[0];
        if c.abs() < 1e-9 {
            return [(a.0[0] + b.0[0]) / 2.0, (a.0[1] + b.0[1]) / 2.0];
        }
        let t = ((b.0[0] - a.0[0]) * b.1[1] - (b.0[1] - a.0[1]) * b.1[0]) / c;
        [a.0[0] + a.1[0] * t, a.0[1] + a.1[1] * t]
    };
    let sudut = |l: &[(P2, P2)]| -> Vec<P2> { (0..l.len()).map(|i| x(&l[(i + l.len() - 1) % l.len()], &l[i])).collect() };
    for _ in 0..500 {
        if l.len() < 3 {
            break;
        }
        let v = sudut(&l);
        let buruk = (0..l.len()).find(|&i| {
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            (b[0] - a[0]) * l[i].1[0] + (b[1] - a[1]) * l[i].1[1] <= 1e-9
        });
        match buruk {
            Some(i) => {
                l.remove(i);
            }
            None => break,
        }
    }
    if l.len() < 3 {
        return None;
    }
    let out = sudut(&l);
    let s2 = putaran(&out);
    (!(s2 * sa <= 0.0 || s2.abs() < 1e-6) && out.iter().all(|q| dalam(&p, q[0], q[1])) && !menyilang(&out)).then_some(out)
}

/// `GCO.lebarMin`: lebar terkecil poligon (rotating calipers pada convex hull)
pub fn lebar_min(p: &[P2]) -> f64 {
    let mut s = p.to_vec();
    s.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap().then(a[1].partial_cmp(&b[1]).unwrap()));
    if s.len() < 3 {
        return 0.0;
    }
    let cr = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let rantai = |it: &mut dyn Iterator<Item = &P2>| {
        let mut l: Vec<P2> = vec![];
        for &q in it {
            while l.len() >= 2 && cr(l[l.len() - 2], l[l.len() - 1], q) <= 0.0 {
                l.pop();
            }
            l.push(q);
        }
        l.pop();
        l
    };
    let mut h = rantai(&mut s.iter());
    h.extend(rantai(&mut s.iter().rev()));
    if h.len() < 3 {
        return 0.0;
    }
    let mut best = f64::INFINITY;
    for i in 0..h.len() {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = hypot(dx, dy);
        if l >= 1e-9 {
            best = best.min(h.iter().map(|q| ((q[0] - a[0]) * dy - (q[1] - a[1]) * dx).abs() / l).fold(0.0, f64::max));
        }
    }
    if best.is_finite() { best } else { 0.0 }
}
/// Pecah poligon di titik yang dilalui dua kali. Lubang dig block otomatis disambung ke garis luar dengan jembatan selebar nol,
/// jadi hasilnya garis luar + tiap lubang (`lepasJembatan`).
fn lepas_jembatan(p: &[P2]) -> Vec<Vec<P2>> {
    let sama = |a: P2, b: P2| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9;
    let (mut o, mut t) = (vec![], Vec::<P2>::new());
    for &q in p.iter().chain(p.first()) {
        if let Some(k) = t.iter().position(|a| sama(*a, q)) {
            let l = t.split_off(k);
            if l.len() > 2 {
                o.push(l);
            }
        }
        t.push(q);
    }
    if t.len() > 2 {
        o.push(t);
    }
    o
}
/// `potongSendiri`: banyaknya garis poligon yang saling memotong. Jembatan ke lubang bukan potongan; lubang yang menembus garis
/// luar dan bagian yang arah putarnya salah (angka delapan) tetap dihitung.
pub fn potong_sendiri(p: &[P2]) -> usize {
    if p.len() < 4 {
        return 0;
    }
    let sg = |p: P2, q: P2, r: P2| {
        let v = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        if v > 1e-9 { 1 } else if v < -1e-9 { -1 } else { 0 }
    };
    let kena = |a, b, c, d| sg(a, b, c) != sg(a, b, d) && sg(c, d, a) != sg(c, d, b);
    let l = lepas_jembatan(p);
    let sendiri = |p: &Vec<P2>| {
        let n = p.len();
        (0..n).map(|i| (i + 1..n).filter(|&j| (j + 1) % n != i && (i + 1) % n != j && kena(p[i], p[(i + 1) % n], p[j], p[(j + 1) % n])).count()).sum::<usize>()
    };
    let mut c: usize = l.iter().map(sendiri).sum();
    if l.len() < 2 {
        return c;
    }
    let sisi = |r: &[P2]| -> Vec<(P2, P2)> { (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).collect() };
    let tepi = |r: &[P2], q: P2| {
        sisi(r).into_iter().any(|(a, b)| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let d = dx * dx + dy * dy;
            let t = if d != 0.0 { (((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / d).clamp(0.0, 1.0) } else { 0.0 };
            hypot(q[0] - a[0] - t * dx, q[1] - a[1] - t * dy) < 1e-7
        })
    };
    // titik dan tengah sisi `q` yang jatuh di dalam dan di luar `r`
    let isi = |r: &[P2], q: &[P2]| {
        let (mut d, mut u) = (0, 0);
        for (a, b) in sisi(q) {
            for z in [a, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]] {
                if !tepi(r, z) {
                    if dalam(r, z[0], z[1]) { d += 1 } else { u += 1 }
                }
            }
        }
        (d, u)
    };
    let mut di_dalam = vec![0; l.len()];
    for i in 0..l.len() {
        for j in i + 1..l.len() {
            let silang = |(a, b): (P2, P2), (p, q): (P2, P2)| sg(a, b, p) * sg(a, b, q) < 0 && sg(p, q, a) * sg(p, q, b) < 0;
            let mut x = sisi(&l[i]).into_iter().map(|s| sisi(&l[j]).into_iter().filter(|t| silang(s, *t)).count()).sum();
            let (u, v) = (isi(&l[i], &l[j]), isi(&l[j], &l[i]));
            if x == 0 && ((u.0 > 0 && u.1 > 0) || (v.0 > 0 && v.1 > 0) || u == (0, 0)) {
                x = 1;
            }
            c += x;
            if u.0 > 0 && u.1 == 0 {
                di_dalam[j] += 1;
            } else if v.0 > 0 && v.1 == 0 {
                di_dalam[i] += 1;
            }
        }
    }
    if c == 0 {
        let luas: Vec<f64> = l.iter().map(|r| sisi(r).iter().map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum()).collect();
        let besar = luas.iter().fold(luas[0], |m, v| if v.abs() > m.abs() { *v } else { m });
        c = luas.iter().zip(&di_dalam).filter(|(v, d)| (**v > 0.0) != ((besar > 0.0) == (**d % 2 == 0))).count();
    }
    c
}
/// Titik berat poligon; poligon tanpa luas = rata-rata titiknya.
pub fn pusat(r: &[P2]) -> Option<P2> {
    if r.len() < 3 {
        return None;
    }
    let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
    for i in 0..r.len() {
        let (p, q) = (r[i], r[(i + 1) % r.len()]);
        let f = p[0] * q[1] - q[0] * p[1];
        a += f;
        cx += (p[0] + q[0]) * f;
        cy += (p[1] + q[1]) * f;
    }
    if a.abs() < 1e-9 {
        let s = r.iter().fold([0.0, 0.0], |s, q| [s[0] + q[0], s[1] + q[1]]);
        return Some(s.map(|v| v / r.len() as f64));
    }
    Some([cx / (3.0 * a), cy / (3.0 * a)])
}

// ---------------------------------------------------------------- morfologi grid
/// Topeng W × H; 1 = terisi.
#[derive(Debug, Clone, PartialEq)]
pub struct Topeng {
    pub w: usize,
    pub h: usize,
    pub m: Vec<u8>,
}
/// jumlah kumulatif: banyaknya sel terisi di dalam persegi
struct Jumlah(usize, usize, Vec<i32>);
impl Jumlah {
    fn n(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> i32 {
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(self.0 as i64 - 1), y1.min(self.1 as i64 - 1));
        if x1 < x0 || y1 < y0 {
            return 0;
        }
        let i = |x: i64, y: i64| self.2[y as usize * (self.0 + 1) + x as usize];
        i(x1 + 1, y1 + 1) - i(x1 + 1, y0) - i(x0, y1 + 1) + i(x0, y0)
    }
}
impl Topeng {
    pub fn kosong(w: usize, h: usize) -> Topeng {
        Topeng { w, h, m: vec![0; w * h] }
    }
    fn jumlah(&self) -> Jumlah {
        let w = self.w + 1;
        let mut i = vec![0i32; w * (self.h + 1)];
        for y in 0..self.h {
            let mut r = 0;
            for x in 0..self.w {
                r += self.m[y * self.w + x] as i32;
                i[(y + 1) * w + x + 1] = i[y * w + x + 1] + r;
            }
        }
        Jumlah(self.w, self.h, i)
    }
    fn peta(&self, f: impl Fn(i64, i64) -> bool) -> Topeng {
        let m = (0..self.h).flat_map(|y| (0..self.w).map(move |x| (x as i64, y as i64))).map(|(x, y)| f(x, y) as u8).collect();
        Topeng { w: self.w, h: self.h, m }
    }
    /// `dbDil`: perluas dengan persegi k × k
    pub fn perluas(&self, k: usize) -> Topeng {
        let (a, b) = (((k - 1) / 2) as i64, (k - 1 - (k - 1) / 2) as i64);
        let i = self.jumlah();
        self.peta(|x, y| i.n(x - b, y - b, x + a, y + a) > 0)
    }
    /// `dbEro`: susutkan dengan persegi k × k
    pub fn susutkan(&self, k: usize) -> Topeng {
        let (a, b) = (((k - 1) / 2) as i64, (k - 1 - (k - 1) / 2) as i64);
        let i = self.jumlah();
        let (w, h) = (self.w as i64, self.h as i64);
        self.peta(|x, y| x - a >= 0 && y - a >= 0 && x + b < w && y + b < h && i.n(x - a, y - a, x + b, y + b) == (k * k) as i32)
    }
    /// `dbFillHoles`: lubang yang tidak tersambung ke tepi diisi
    pub fn isi_lubang(&self) -> (Topeng, usize) {
        let (w, h) = (self.w, self.h);
        let mut luar = vec![false; w * h];
        let mut st: Vec<usize> = (0..w).flat_map(|x| [x, (h - 1) * w + x]).chain((0..h).flat_map(|y| [y * w, y * w + w - 1])).collect();
        while let Some(i) = st.pop() {
            if luar[i] || self.m[i] != 0 {
                continue;
            }
            luar[i] = true;
            let (x, y) = (i % w, i / w);
            if x > 0 {
                st.push(i - 1);
            }
            if x < w - 1 {
                st.push(i + 1);
            }
            if y > 0 {
                st.push(i - w);
            }
            if y < h - 1 {
                st.push(i + w);
            }
        }
        let n = (0..w * h).filter(|&i| self.m[i] == 0 && !luar[i]).count();
        (Topeng { w, h, m: luar.iter().map(|l| !l as u8).collect() }, n)
    }
    /// `dbDropSmall`: kelompok (8 arah) di bawah `min` sel dibuang; hasil = sel terbuang
    pub fn buang_kecil(&mut self, min: f64) -> usize {
        let (w, h) = (self.w, self.h);
        let mut lihat = vec![false; w * h];
        let mut buang = 0;
        for i0 in 0..w * h {
            if self.m[i0] == 0 || lihat[i0] {
                continue;
            }
            let (mut st, mut isi) = (vec![i0], vec![]);
            lihat[i0] = true;
            while let Some(i) = st.pop() {
                isi.push(i);
                let (x, y) = (i % w, i / w);
                for yy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                    for xx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                        let j = yy * w + xx;
                        if self.m[j] != 0 && !lihat[j] {
                            lihat[j] = true;
                            st.push(j);
                        }
                    }
                }
            }
            if (isi.len() as f64) < min {
                isi.iter().for_each(|&j| self.m[j] = 0);
                buang += isi.len();
            }
        }
        buang
    }
    /// `dbMinWidth`: bagian lebih sempit dari `k` sel diperlebar atau dibuang; hasil kedua = banyaknya sel sempit
    pub fn lebar_min(&self, k: usize, perlebar: bool) -> (Topeng, usize) {
        let op = self.susutkan(k).perluas(k);
        let (mut o, mut sempit, jm) = (op.clone(), 0, self.jumlah());
        let (w, h, ki) = (self.w as i64, self.h as i64, k as i64);
        for i in 0..self.m.len() {
            if self.m[i] == 0 || op.m[i] != 0 {
                continue;
            }
            sempit += 1;
            if !perlebar {
                continue;
            }
            let (x, y) = ((i % self.w) as i64, (i / self.w) as i64);
            let (mut letak, mut bc) = (None, -1);
            for v in y - ki + 1..=y {
                for u in x - ki + 1..=x {
                    if u < 0 || v < 0 || u + ki > w || v + ki > h {
                        continue;
                    }
                    let c = jm.n(u, v, u + ki - 1, v + ki - 1);
                    if c > bc {
                        bc = c;
                        letak = Some((u as usize, v as usize));
                    }
                }
            }
            if let Some((u, v)) = letak {
                for q in v..v + k {
                    o.m[q * self.w + u..q * self.w + u + k].fill(1);
                }
            }
        }
        (o, sempit)
    }
}

/// Label daerah per sel (0 = kosong) dan kelas tiap label.
pub struct Label {
    pub w: usize,
    pub h: usize,
    pub sel: Vec<i32>,
    pub kelas: Vec<usize>,
}
impl Label {
    pub fn baru(w: usize, h: usize) -> Label {
        Label { w, h, sel: vec![0; w * h], kelas: vec![0] }
    }
    /// `dbLabel`: kelompok 4 arah di topeng diberi label baru; di bawah `min` sel diabaikan
    pub fn tambah(&mut self, t: &Topeng, c: usize, min: f64) {
        let (w, h) = (self.w, self.h);
        for i0 in 0..w * h {
            if t.m[i0] == 0 || self.sel[i0] != 0 {
                continue;
            }
            let id = self.kelas.len() as i32;
            let (mut st, mut isi) = (vec![i0], vec![]);
            self.sel[i0] = id;
            while let Some(i) = st.pop() {
                isi.push(i);
                let (x, y) = (i % w, i / w);
                let sebelah = [(x > 0).then(|| i - 1), (x + 1 < w).then_some(i + 1), (y > 0).then(|| i - w), (y + 1 < h).then_some(i + w)];
                for j in sebelah.into_iter().flatten() {
                    if t.m[j] != 0 && self.sel[j] == 0 {
                        self.sel[j] = id;
                        st.push(j);
                    }
                }
            }
            if (isi.len() as f64) < min {
                isi.iter().for_each(|&j| self.sel[j] = -1);
            } else {
                self.kelas.push(c);
            }
        }
        self.sel.iter_mut().filter(|s| **s < 0).for_each(|s| *s = 0);
    }
    /// Label di bawah `min` sel masuk ke tetangga dengan sisi bersama terpanjang, mulai dari yang terkecil. Yang tanpa tetangga
    /// dihapus; hasilnya banyaknya sel yang dihapus.
    pub fn gabung_kecil(&mut self, min: f64) -> usize {
        let (w, h) = (self.w, self.h);
        let mut n = vec![0usize; self.kelas.len()];
        let mut sisi = vec![std::collections::BTreeMap::<usize, usize>::new(); self.kelas.len()];
        for i in 0..w * h {
            let a = self.sel[i] as usize;
            n[a] += 1;
            for j in [(i % w + 1 < w).then_some(i + 1), (i / w + 1 < h).then_some(i + w)].into_iter().flatten() {
                let b = self.sel[j] as usize;
                if a != b && a > 0 && b > 0 {
                    *sisi[a].entry(b).or_default() += 1;
                    *sisi[b].entry(a).or_default() += 1;
                }
            }
        }
        let mut ke: Vec<usize> = (0..n.len()).collect();
        let mut dihapus = 0;
        while let Some(a) = (1..n.len()).filter(|&a| ke[a] == a && (n[a] as f64) < min).min_by_key(|&a| n[a]) {
            let b = sisi[a].iter().max_by_key(|s| s.1).map_or(0, |s| *s.0);
            ke[a] = b;
            if b == 0 {
                dihapus += n[a];
                continue;
            }
            n[b] += n[a];
            for (c, p) in std::mem::take(&mut sisi[a]) {
                sisi[c].remove(&a);
                if c != b {
                    *sisi[b].entry(c).or_default() += p;
                    *sisi[c].entry(b).or_default() += p;
                }
            }
        }
        for s in &mut self.sel {
            while ke[*s as usize] != *s as usize {
                *s = ke[*s as usize] as i32;
            }
        }
        dihapus
    }
}

type Titik = [i64; 2];
/// urutan teks "x,y" seperti kunci objek JavaScript
fn kunci(p: Titik) -> String {
    format!("{},{}", p[0], p[1])
}
fn f(p: Titik) -> P2 {
    [p[0] as f64, p[1] as f64]
}
/// `dbRingsAll`: semua cincin sebuah topeng; luas > 0 = luar, < 0 = lubang. `simpul` = sudut yang tidak boleh hilang.
pub fn cincin(w: usize, h: usize, ada: impl Fn(i64, i64) -> bool, simpul: &HashSet<Titik>) -> Vec<(Vec<Titik>, f64)> {
    let mut e: HashMap<Titik, Vec<Titik>> = HashMap::new();
    let mut urut = vec![];
    let mut tambah = |a: Titik, b: Titik| {
        e.entry(a).or_insert_with(|| {
            urut.push(a);
            vec![]
        })
        .push(b);
    };
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            if !ada(x, y) {
                continue;
            }
            if !ada(x, y - 1) {
                tambah([x, y], [x + 1, y]);
            }
            if !ada(x + 1, y) {
                tambah([x + 1, y], [x + 1, y + 1]);
            }
            if !ada(x, y + 1) {
                tambah([x + 1, y + 1], [x, y + 1]);
            }
            if !ada(x - 1, y) {
                tambah([x, y + 1], [x, y]);
            }
        }
    }
    let mut out = vec![];
    for p in urut {
        while let Some(l) = e.get_mut(&p).filter(|l| !l.is_empty()) {
            let (mut kini, mut lama, mut loop_) = (l.remove(0), p, vec![p]);
            while kini != p {
                loop_.push(kini);
                let Some(nx) = e.get_mut(&kini).filter(|n| !n.is_empty()) else { break };
                let (dx, dy) = (kini[0] - lama[0], kini[1] - lama[1]);
                let pilih = if nx.len() > 1 { nx.iter().position(|q| dx * (q[1] - kini[1]) - dy * (q[0] - kini[0]) > 0).unwrap_or(0) } else { 0 };
                lama = kini;
                kini = nx.remove(pilih);
            }
            let n = loop_.len();
            let sp: Vec<Titik> = (0..n).filter(|&t| segaris(f(loop_[(t + n - 1) % n]), f(loop_[t]), f(loop_[(t + 1) % n])) != 0.0 || simpul.contains(&loop_[t])).map(|t| loop_[t]).collect();
            if sp.len() >= 3 {
                let a = putaran(&sp.iter().map(|p| f(*p)).collect::<Vec<_>>());
                out.push((sp, a / 2.0));
            }
        }
    }
    out
}

/// Poligon hasil, koordinat sel; `lubang` = banyaknya lubang yang disambung ke garis luar.
#[derive(Debug, Clone, PartialEq)]
pub struct Bentuk {
    pub kelas: usize,
    pub p: Vec<P2>,
    pub luas: f64,
    pub lubang: usize,
}
/// `dbTopo`: garis batas antar daerah dihaluskan sekali lalu dipakai bersama, jadi poligon bersebelahan tetap berimpit.
/// Garis yang membuat daerah ≥ `min` sel menyusut di bawah `min` tidak dihaluskan.
pub fn topologi(l: &Label, s0: f64, lm: f64, min: f64) -> Vec<Bentuk> {
    let (w, h) = (l.w as i64, l.h as i64);
    let sel = |x: i64, y: i64| if x >= 0 && y >= 0 && x < w && y < h { l.sel[(y * w + x) as usize] } else { 0 };
    let mut simpul = HashSet::new();
    for y in 0..=h {
        for x in 0..=w {
            let (a, b, c, d) = (sel(x - 1, y - 1), sel(x, y - 1), sel(x - 1, y), sel(x, y));
            let mut u = [a, b, c, d];
            u.sort_unstable();
            let nu = 1 + u.windows(2).filter(|w| w[0] != w[1]).count();
            if nu >= 3 || (nu == 2 && a == d && b == c && a != b) {
                simpul.insert([x, y]);
            }
        }
    }
    let mut cc: Vec<(usize, Vec<(Vec<Titik>, f64)>)> = vec![];
    // kotak pembatas tiap label supaya cincinnya tidak memindai seluruh grid
    let mut kotak = vec![[i64::MAX, i64::MAX, -1, -1]; l.kelas.len()];
    for (i, &v) in l.sel.iter().enumerate() {
        let (x, y, k) = (i as i64 % w, i as i64 / w, &mut kotak[v as usize]);
        *k = [k[0].min(x), k[1].min(y), k[2].max(x), k[3].max(y)];
    }
    for id in 1..l.kelas.len() {
        let k = kotak[id];
        if k[2] < 0 {
            continue;
        }
        let geser: HashSet<Titik> = simpul.iter().filter(|p| p[0] >= k[0] && p[1] >= k[1] && p[0] <= k[2] + 1 && p[1] <= k[3] + 1).map(|p| [p[0] - k[0], p[1] - k[1]]).collect();
        let mut r = cincin((k[2] - k[0] + 1) as usize, (k[3] - k[1] + 1) as usize, |x, y| x >= 0 && y >= 0 && sel(x + k[0], y + k[1]) == id as i32, &geser);
        r.iter_mut().flat_map(|r| &mut r.0).for_each(|p| *p = [p[0] + k[0], p[1] + k[1]]);
        cc.push((id, r));
    }
    let mut mentah: HashSet<Vec<Titik>> = HashSet::new();
    let mut hasil = vec![];
    for _ in 0..5 {
        let mut halus = Halus { simpul: &simpul, mentah: &mentah, cache: HashMap::new(), s0, lm };
        let (mut out, mut gagal) = (vec![], vec![]);
        for (id, r) in &cc {
            let lubang: Vec<&Vec<Titik>> = r.iter().filter(|r| r.1 < 0.0).map(|r| &r.0).collect();
            let luas_lubang: Vec<f64> = r.iter().filter(|r| r.1 < 0.0).map(|r| r.1).collect();
            for (luar, a) in r.iter().filter(|r| r.1 > 0.0) {
                let mut pakai = vec![];
                let lf: Vec<P2> = luar.iter().map(|p| f(*p)).collect();
                let mut p = bersih(halus.cincin(luar, &mut pakai));
                let mut ok = tunggal(&p);
                let (mut total, mut n) = (*a, 0);
                for (q, la) in lubang.iter().zip(&luas_lubang) {
                    let (a0, a1) = (f(q[0]), f(q[1]));
                    if !(dalam(&lf, a0[0], a0[1]) || dalam(&lf, (a0[0] + a1[0]) / 2.0, (a0[1] + a1[1]) / 2.0)) {
                        continue;
                    }
                    n += 1;
                    total += la;
                    let b = bersih(halus.cincin(q, &mut pakai));
                    ok &= tunggal(&b);
                    let (mut bi, mut bj, mut bd) = (0, 0, 1e18);
                    for (i, u) in p.iter().enumerate() {
                        for (j, v) in b.iter().enumerate() {
                            let d = (u[0] - v[0]) * (u[0] - v[0]) + (u[1] - v[1]) * (u[1] - v[1]);
                            if d < bd {
                                (bd, bi, bj) = (d, i, j);
                            }
                        }
                    }
                    let sambung: Vec<P2> = b[bj..].iter().chain(&b[..bj]).copied().chain([b[bj], p[bi]]).collect();
                    p.splice(bi + 1..bi + 1, sambung);
                }
                if !ok || (total >= min && luas(&p) < min - 1e-9) {
                    gagal.extend(pakai);
                }
                out.push(Bentuk { kelas: l.kelas[*id], p, luas: total, lubang: n });
            }
        }
        hasil = out;
        if gagal.is_empty() {
            break;
        }
        mentah.extend(gagal);
    }
    hasil
}
struct Halus<'a> {
    simpul: &'a HashSet<Titik>,
    /// garis yang gagal dihaluskan tanpa menyilang: dipakai apa adanya
    mentah: &'a HashSet<Vec<Titik>>,
    cache: HashMap<Vec<Titik>, Vec<P2>>,
    s0: f64,
    lm: f64,
}
impl Halus<'_> {
    fn ambil(&mut self, k: Vec<Titik>, pakai: &mut Vec<Vec<Titik>>, tutup: bool) -> Vec<P2> {
        let p: Vec<P2> = k.iter().map(|p| f(*p)).collect();
        // penanda garis tertutup supaya tidak tertukar dengan garis terbuka bertitik sama
        let mut nama = k;
        if tutup {
            nama.push([-1, -1]);
        }
        pakai.push(nama.clone());
        if self.mentah.contains(&nama) || self.lm == 0.0 {
            return p;
        }
        let (s0, lm) = (self.s0, self.lm);
        self.cache.entry(nama).or_insert_with(|| if tutup { haluskan(&p, s0, lm) } else { haluskan_terbuka(&p, s0, lm) }).clone()
    }
    fn busur(&mut self, s: &[Titik], pakai: &mut Vec<Vec<Titik>>) -> Vec<P2> {
        let n = s.len();
        let maju = if s[0] != s[n - 1] { kunci(s[0]) < kunci(s[n - 1]) } else { kunci(s[1]) <= kunci(s[n - 2]) };
        let mut k = s.to_vec();
        if !maju {
            k.reverse();
        }
        let mut r = self.ambil(k, pakai, false);
        if !maju {
            r.reverse();
        }
        r
    }
    fn cincin(&mut self, v: &[Titik], pakai: &mut Vec<Vec<Titik>>) -> Vec<P2> {
        let n = v.len();
        let ni: Vec<usize> = (0..n).filter(|&i| self.simpul.contains(&v[i])).collect();
        if ni.is_empty() {
            let cw = putaran(&v.iter().map(|p| f(*p)).collect::<Vec<_>>()) < 0.0;
            let mut k = v.to_vec();
            if cw {
                k.reverse();
            }
            let mi = (0..n).min_by_key(|&i| kunci(k[i])).unwrap();
            k.rotate_left(mi);
            if self.lm == 0.0 {
                return v.iter().map(|p| f(*p)).collect();
            }
            let mut nama = k.clone();
            nama.push([-1, -1]);
            if self.mentah.contains(&nama) {
                pakai.push(nama);
                return v.iter().map(|p| f(*p)).collect();
            }
            let mut r = self.ambil(k, pakai, true);
            if cw {
                r.reverse();
            }
            return r;
        }
        let mut p = vec![];
        for k in 0..ni.len() {
            let (s1, e1) = (ni[k], ni[(k + 1) % ni.len()]);
            let (mut s, mut j) = (vec![v[s1]], s1);
            loop {
                j = (j + 1) % n;
                s.push(v[j]);
                if j == e1 {
                    break;
                }
            }
            let mut b = self.busur(&s, pakai);
            b.pop();
            p.extend(b);
        }
        p
    }
}
fn bersih(p: Vec<P2>) -> Vec<P2> {
    (0..p.len())
        .filter(|&i| {
            let (a, b, c) = sebelah(&p, i);
            segaris(a, b, c).abs() > 1e-9 || a == c
        })
        .map(|i| p[i])
        .collect()
}
fn tunggal(p: &[P2]) -> bool {
    p.len() >= 3 && !menyilang(p)
}
