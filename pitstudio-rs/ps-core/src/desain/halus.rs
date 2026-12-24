//! Perapian string sesudah `benchStrings` (lapis pembungkus HTML, urutan dalam ke luar):
//! a16 `strSmooth` (Gaussian per RL + pengaman silang), a21 `dewiggle`+`microClean`, a26 `dwFinal`, a27 `djFinal` (dejog), a27 `bermFix`.
//! Fungsi bantu: `densify` (a5), `rdp3`/`rdpL` (a14/a12), `wvString` (a20), `dwPairs`/`dwCross` (a21), `dwRot`/`dwSel` (a26), `stFine` (a27).
use super::bangkit::Mesin;
use super::klip::{hypot, in_poly, js_exp};
use super::string::StrK;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

type P3 = [f64; 3];

/// `Math.sign`
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
/// `v||d` untuk angka
fn or(v: f64, d: f64) -> f64 {
    if v == 0.0 || v.is_nan() { d } else { v }
}
fn jmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}
fn jmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}
fn tertutup(p: &[P3], tol: f64) -> bool {
    hypot(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) < tol
}

/// `densify(pts,step)` (a5)
pub(crate) fn densify(pts: &[P3], step: f64) -> Vec<P3> {
    let mut o = vec![pts[0]];
    for i in 1..pts.len() {
        let (a, b) = (pts[i - 1], pts[i]);
        let d = hypot(b[0] - a[0], b[1] - a[1]);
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

/// `rdpL(P,tol)` (a12) = `rdp3` (a14): Douglas–Peucker bertumpuk (jarak ke ruas terjepit)
pub(crate) fn rdp3(p: &[P3], tol: f64) -> Vec<P3> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut keep = vec![false; p.len()];
    keep[0] = true;
    keep[p.len() - 1] = true;
    let mut st = vec![(0usize, p.len() - 1)];
    let t2 = tol * tol;
    while let Some((i0, i1)) = st.pop() {
        if i1 - i0 < 2 {
            continue;
        }
        let (a, b) = (p[i0], p[i1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = or(dx * dx + dy * dy, 1.0);
        let (mut m, mut mi) = (-1.0, 0usize);
        for i in i0 + 1..i1 {
            let t = 0f64.max(1f64.min(((p[i][0] - a[0]) * dx + (p[i][1] - a[1]) * dy) / l2));
            let (ex, ey) = (p[i][0] - a[0] - t * dx, p[i][1] - a[1] - t * dy);
            let d = ex * ex + ey * ey;
            if d > m {
                m = d;
                mi = i;
            }
        }
        if m > t2 {
            keep[mi] = true;
            st.push((i0, mi));
            st.push((mi, i1));
        }
    }
    p.iter().zip(&keep).filter(|(_, k)| **k).map(|(q, _)| *q).collect()
}

// ------------------------------------------------------------------ a16 strSmooth

fn sm_arc(p: &[P3]) -> Vec<f64> {
    let mut s = vec![0.0];
    for i in 1..p.len() {
        s.push(s[i - 1] + hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]));
    }
    s
}
fn sm_at(p: &[P3], s: &[f64], t: f64) -> [f64; 2] {
    if t <= 0.0 {
        return [p[0][0], p[0][1]];
    }
    let n = p.len();
    if t >= s[n - 1] {
        return [p[n - 1][0], p[n - 1][1]];
    }
    let (mut lo, mut hi) = (0usize, n - 1);
    while hi - lo > 1 {
        let m = (lo + hi) >> 1;
        if s[m] <= t {
            lo = m;
        } else {
            hi = m;
        }
    }
    let d = or(s[hi] - s[lo], 1.0);
    let u = (t - s[lo]) / d;
    [p[lo][0] + (p[hi][0] - p[lo][0]) * u, p[lo][1] + (p[hi][1] - p[lo][1]) * u]
}
fn sm_ang(a: [f64; 2], b: [f64; 2]) -> f64 {
    let (la, lb) = (hypot(a[0], a[1]), hypot(b[0], b[1]));
    if la < 1e-6 || lb < 1e-6 {
        return 0.0;
    }
    crate::jsmath::acos(jmax(-1.0, jmin(1.0, (a[0] * b[0] + a[1] * b[1]) / (la * lb)))) * 180.0 / PI
}
/// `smCorners`: sudut nyata (tajam pada skala 4 m dan 8 m)
fn sm_corners(p: &[P3], s: &[f64], closed: bool) -> Vec<bool> {
    let n = p.len();
    let l = s[n - 1];
    let mut ang = vec![0.0f64; n];
    let at = |t: f64| {
        let t = if closed { ((t % l) + l) % l } else { t };
        sm_at(p, s, t)
    };
    for i in 0..n {
        let si = s[i];
        if !closed && (si < 2.0 || si > l - 2.0) {
            continue;
        }
        let (m4, p4, m8, p8) = (at(si - 4.0), at(si + 4.0), at(si - 8.0), at(si + 8.0));
        let a4 = sm_ang([p[i][0] - m4[0], p[i][1] - m4[1]], [p4[0] - p[i][0], p4[1] - p[i][1]]);
        let a8 = sm_ang([p[i][0] - m8[0], p[i][1] - m8[1]], [p8[0] - p[i][0], p8[1] - p[i][1]]);
        if a4 > 40.0 && a8 > 28.0 {
            let v1 = [p[i][0] - m4[0], p[i][1] - m4[1]];
            let v2 = [p4[0] - p[i][0], p4[1] - p[i][1]];
            ang[i] = a4 * if v1[0] * v2[1] - v1[1] * v2[0] >= 0.0 { 1.0 } else { -1.0 };
        }
    }
    let mut pin = vec![false; n];
    let aa = |i: usize| ang[i].abs();
    for i in 0..n {
        if ang[i] == 0.0 {
            continue;
        }
        let mut mx = true;
        let mut j = i as i64 - 1;
        while j >= 0 && s[i] - s[j as usize] <= 3.0 {
            if aa(j as usize) > aa(i) {
                mx = false;
                break;
            }
            j -= 1;
        }
        if mx {
            let mut j = i + 1;
            while j < n && s[j] - s[i] <= 3.0 {
                if aa(j) >= aa(i) {
                    mx = false;
                    break;
                }
                j += 1;
            }
        }
        if mx {
            pin[i] = true;
        }
    }
    let ids: Vec<usize> = (0..n).filter(|&i| pin[i]).collect();
    let mut q = 0;
    while q + 1 < ids.len() {
        let (i, j) = (ids[q], ids[q + 1]);
        if !(s[j] - s[i] > 8.0 || sign(ang[i]) == sign(ang[j])) {
            let (a0, b0) = (at(s[i] - 6.0), at(s[j] + 6.0));
            let d = sm_ang([p[i][0] - a0[0], p[i][1] - a0[1]], [b0[0] - p[j][0], b0[1] - p[j][1]]);
            if d < 20.0 {
                pin[i] = false;
                pin[j] = false;
                q += 1;
            }
        }
        q += 1;
    }
    pin
}
fn gauss(d: f64, sig: f64, ds: f64) -> f64 {
    js_exp(-0.5 * (d / sig) * (d / sig)) * ds
}
/// `smPiece`: Gaussian ruas terbuka P[a..b] dengan pantulan ganjil di ujung + koreksi linier ke sasaran TA/TB
#[allow(clippy::too_many_arguments)]
fn sm_piece(p: &[P3], s: &[f64], a: usize, b: usize, sig: f64, out: &mut [[f64; 2]], ta: [f64; 2], tb: [f64; 2]) {
    let w = 3.0 * sig;
    let (pa, pb, sa, sb) = (p[a], p[b], s[a], s[b]);
    let mut j0 = a;
    for i in a + 1..b {
        let si = s[i];
        let (mut wx, mut wy, mut ws) = (0.0, 0.0, 0.0);
        let mut add = |x: f64, y: f64, d: f64, ds: f64| {
            let g = gauss(d, sig, ds);
            wx += g * x;
            wy += g * y;
            ws += g;
        };
        while j0 < b && s[j0] < si - w {
            j0 += 1;
        }
        let mut j = a.max(j0.saturating_sub(1));
        if j0 == 0 {
            j = a.max(0);
        }
        while j <= b {
            let d = s[j] - si;
            if d > w {
                break;
            }
            let ds = or(((if j < b { s[j + 1] } else { s[j] }) - (if j > a { s[j - 1] } else { s[j] })) / 2.0, 0.5);
            add(p[j][0], p[j][1], d, ds);
            j += 1;
        }
        if si - sa < w {
            for j in a + 1..=b {
                let d = (sa - (s[j] - sa)) - si;
                if d < -w {
                    break;
                }
                add(2.0 * pa[0] - p[j][0], 2.0 * pa[1] - p[j][1], d, or(((if j < b { s[j + 1] } else { s[j] }) - s[j - 1]) / 2.0, 0.5));
            }
        }
        if sb - si < w {
            let mut j = b as i64 - 1;
            while j >= a as i64 {
                let ju = j as usize;
                let d = (sb + (sb - s[ju])) - si;
                if d > w {
                    break;
                }
                add(2.0 * pb[0] - p[ju][0], 2.0 * pb[1] - p[ju][1], d, or((s[ju + 1] - (if ju > a { s[ju - 1] } else { s[ju] })) / 2.0, 0.5));
                j -= 1;
            }
        }
        if ws > 0.0 {
            let u = (si - sa) / or(sb - sa, 1.0);
            let cx = (1.0 - u) * (ta[0] - pa[0]) + u * (tb[0] - pb[0]);
            let cy = (1.0 - u) * (ta[1] - pa[1]) + u * (tb[1] - pb[1]);
            out[i] = [wx / ws + cx, wy / ws + cy];
        }
    }
}

struct Garis {
    z: Vec<P3>,
    p: Vec<P3>,
    r: Vec<[f64; 4]>,
}

/// Hanya untuk uji paritas: cincin tanpa titik tetap ikut runtuh menjadi 2 titik seperti `smLine` HTML (MIGRASI.md).
pub static CINCIN_RUNTUH_SEPERTI_HTML: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `smLine(pts,sig,pinT,closed,noCor)`
fn sm_line(pts: &[P3], sig: f64, pin_t: &dyn Fn(f64, f64) -> Option<[f64; 2]>, closed: bool, no_cor: bool) -> Option<Garis> {
    if pts.len() < 4 {
        return None;
    }
    let mut p = densify(pts, 1.0);
    if closed && tertutup(&p, 1e-6) {
        p.pop();
    }
    if p.len() < 8 {
        return None;
    }
    if closed {
        let a = p[0];
        p.push(a);
    }
    let s = sm_arc(&p);
    let m = p.len();
    let cor = if no_cor { vec![false; m] } else { sm_corners(&p, &s, closed) };
    let mut tg: Vec<Option<[f64; 2]>> = vec![None; m];
    for i in 0..m {
        if cor[i] {
            tg[i] = Some([p[i][0], p[i][1]]);
        } else if let Some(t) = pin_t(p[i][0], p[i][1]) {
            tg[i] = Some(t);
        }
    }
    if !closed {
        if tg[0].is_none() {
            tg[0] = Some([p[0][0], p[0][1]]);
        }
        if tg[m - 1].is_none() {
            tg[m - 1] = Some([p[m - 1][0], p[m - 1][1]]);
        }
    } else {
        tg[m - 1] = tg[0];
    }
    let mut out: Vec<[f64; 2]> = (0..m).map(|i| tg[i].unwrap_or([p[i][0], p[i][1]])).collect();
    let idx: Vec<usize> = (0..m).filter(|&i| tg[i].is_some()).collect();
    if closed && idx.is_empty() {
        let l = s[m - 1];
        let w = 3.0 * sig;
        for i in 0..m - 1 {
            let (mut wx, mut wy, mut ws) = (0.0, 0.0, 0.0);
            for k in [-1.0, 0.0, 1.0] {
                for j in 0..m - 1 {
                    let d = s[j] + k * l - s[i];
                    if d.abs() > w {
                        continue;
                    }
                    let ds = or((s[j + 1] - s[j.saturating_sub(1)]) / 2.0, 0.5);
                    let g = gauss(d, sig, ds);
                    wx += g * p[j][0];
                    wy += g * p[j][1];
                    ws += g;
                }
            }
            if ws > 0.0 {
                out[i] = [wx / ws, wy / ws];
            }
        }
        out[m - 1] = out[0];
    } else if closed {
        let r = idx[0];
        let mut p2: Vec<P3> = p[r..m - 1].to_vec();
        p2.extend_from_slice(&p[..r + 1]);
        let s2 = sm_arc(&p2);
        let t2: Vec<Option<[f64; 2]>> = (0..p2.len()).map(|i| tg[(i + r) % (m - 1)]).collect();
        let mut o2: Vec<[f64; 2]> = (0..p2.len()).map(|i| t2[i].unwrap_or([p2[i][0], p2[i][1]])).collect();
        let mut a = 0;
        for i in 1..p2.len() {
            if let Some(ti) = t2[i] {
                if i - a > 2 {
                    sm_piece(&p2, &s2, a, i, sig, &mut o2, t2[a].unwrap(), ti);
                }
                a = i;
            }
        }
        for i in 0..p2.len() {
            out[(i + r) % (m - 1)] = o2[i];
        }
        out[m - 1] = out[0];
    } else {
        let mut a = 0;
        for i in 1..m {
            if let Some(ti) = tg[i] {
                if i - a > 2 {
                    sm_piece(&p, &s, a, i, sig, &mut out, tg[a].unwrap(), ti);
                }
                a = i;
            }
        }
    }
    let mut moved = 0.0f64;
    let mut r: Vec<[f64; 4]> = Vec::with_capacity(m);
    for i in 0..m {
        let (mut dx, mut dy) = (out[i][0] - p[i][0], out[i][1] - p[i][1]);
        let d = hypot(dx, dy);
        if tg[i].is_none() && d > sig {
            dx *= sig / d;
            dy *= sig / d;
        }
        moved = jmax(moved, hypot(dx, dy));
        r.push([p[i][0] + dx, p[i][1] + dy, p[i][2], if tg[i].is_some() { 1.0 } else { 0.0 }]);
    }
    if moved < 0.05 {
        return None;
    }
    let mut keep = vec![false; m];
    keep[0] = true;
    keep[m - 1] = true;
    for i in 0..m {
        if r[i][3] != 0.0 && cor[i] {
            keep[i] = true;
        }
    }
    // cincin tanpa titik tetap: ruas awal → akhir panjangnya nol, jadi RDP perlu titik terjauh sebagai pembagi kedua
    // (di HTML semua titik dianggap segaris dan cincinnya hilang)
    if closed && !keep[1..m - 1].contains(&true) && !CINCIN_RUNTUH_SEPERTI_HTML.load(std::sync::atomic::Ordering::Relaxed) {
        let d = |i: usize| hypot(r[i][0] - r[0][0], r[i][1] - r[0][1]);
        keep[(1..m - 1).fold(1, |a, i| if d(i) > d(a) { i } else { a })] = true;
    }
    fn rdp(r: &[[f64; 4]], keep: &mut [bool], a: usize, b: usize) {
        if b - a < 2 {
            return;
        }
        let (ax, ay, bx, by) = (r[a][0], r[a][1], r[b][0], r[b][1]);
        let l = or(hypot(bx - ax, by - ay), 1e-9);
        let (mut dm, mut k) = (0.0, 0usize);
        for i in a + 1..b {
            let d = ((bx - ax) * (ay - r[i][1]) - (ax - r[i][0]) * (by - ay)).abs() / l;
            if d > dm {
                dm = d;
                k = i;
            }
        }
        if dm > 0.03 {
            keep[k] = true;
            rdp(r, keep, a, k);
            rdp(r, keep, k, b);
        }
    }
    let mut a = 0;
    for i in 1..m {
        if keep[i] {
            rdp(&r, &mut keep, a, i);
            a = i;
        }
    }
    let mut z: Vec<P3> = (0..m).filter(|&i| keep[i]).map(|i| [r[i][0], r[i][1], r[i][2]]).collect();
    if closed {
        let n = z.len();
        z[n - 1] = z[0];
    }
    Some(Garis { z, p, r })
}

/// `smIndex(S)`: indeks ruas grid 4 m (urutan sisip dipertahankan)
struct Indeks {
    m: HashMap<(i64, i64), Vec<(usize, usize)>>,
}
impl Indeks {
    fn new(s: &[&[P3]]) -> Self {
        let c = 4.0;
        let mut m: HashMap<(i64, i64), Vec<(usize, usize)>> = HashMap::new();
        for (k, p) in s.iter().enumerate() {
            for i in 1..p.len() {
                let (a, b) = (p[i - 1], p[i]);
                let i0 = (a[0].min(b[0]) / c).floor() as i64;
                let i1 = (a[0].max(b[0]) / c).floor() as i64;
                let j0 = (a[1].min(b[1]) / c).floor() as i64;
                let j1 = (a[1].max(b[1]) / c).floor() as i64;
                for x in i0..=i1 {
                    for y in j0..=j1 {
                        m.entry((x, y)).or_default().push((k, i));
                    }
                }
            }
        }
        Indeks { m }
    }
    fn near(&self, x: f64, y: f64, r: f64) -> Vec<(usize, usize)> {
        let c = 4.0;
        let mut o = Vec::new();
        let (i0, i1, j0, j1) = (((x - r) / c).floor() as i64, ((x + r) / c).floor() as i64, ((y - r) / c).floor() as i64, ((y + r) / c).floor() as i64);
        for i in i0..=i1 {
            for j in j0..=j1 {
                if let Some(l) = self.m.get(&(i, j)) {
                    o.extend_from_slice(l);
                }
            }
        }
        o
    }
}

/// `smSegX(a,b,c,d,strict)`
fn sm_seg_x(a: P3, b: P3, c: P3, d: P3, strict: bool) -> bool {
    let (r0, r1, q0, q1) = (b[0] - a[0], b[1] - a[1], d[0] - c[0], d[1] - c[1]);
    let den = r0 * q1 - r1 * q0;
    if den.abs() < 1e-12 {
        return false;
    }
    let t = ((c[0] - a[0]) * q1 - (c[1] - a[1]) * q0) / den;
    let u = ((c[0] - a[0]) * r1 - (c[1] - a[1]) * r0) / den;
    if !(t > 1e-6 && t < 1.0 - 1e-6 && u > 1e-6 && u < 1.0 - 1e-6) {
        return false;
    }
    if strict {
        return true;
    }
    let (la, lq) = (hypot(r0, r1), hypot(q0, q1));
    let sn = den.abs() / or(la * lq, 1.0);
    if sn < 0.34 {
        let (p1, p2, s1, s2) = if la < lq { (a, b, c, d) } else { (c, d, a, b) };
        let ld = |p: P3| ((s2[0] - s1[0]) * (s1[1] - p[1]) - (s1[0] - p[0]) * (s2[1] - s1[1])).abs() / or(hypot(s2[0] - s1[0], s2[1] - s1[1]), 1.0);
        if ld(p1) < 0.5 && ld(p2) < 0.5 {
            return false;
        }
    }
    true
}
pub(crate) fn sm_dist(p: [f64; 2], a: P3, b: P3) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 { ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l } else { 0.0 };
    let t = 0f64.max(1f64.min(t));
    hypot(a[0] + dx * t - p[0], a[1] + dy * t - p[1])
}

/// pandangan string untuk smCross (t, z, titik)
#[derive(Clone, Copy)]
struct Sv<'a> {
    t: &'a str,
    z: f64,
    pts: &'a [P3],
}
fn ring_t(t: &str) -> bool {
    matches!(t, "crest" | "toe" | "floor")
}

/// `smCross(P,k,S,IX,flt=null,vis,L)`: silang dengan string lain + silang diri
fn sm_cross(
    p: &[P3],
    k: Option<usize>,
    s: &[Sv],
    ix: &Indeks,
    vis: Option<&dyn Fn(usize, P3, P3, P3, P3) -> bool>,
    mut l: Option<&mut Vec<(usize, f64, f64)>>,
) -> usize {
    let mut n = 0;
    let at = |a: P3, b: P3, c: P3, d: P3| {
        let (r0, r1, q0, q1) = (b[0] - a[0], b[1] - a[1], d[0] - c[0], d[1] - c[1]);
        let den = r0 * q1 - r1 * q0;
        let t = ((c[0] - a[0]) * q1 - (c[1] - a[1]) * q0) / den;
        (a[0] + r0 * t, a[1] + r1 * t)
    };
    let mut seen: HashSet<(usize, usize, usize)> = HashSet::new();
    let sk = k.map(|k| s[k]);
    for i in 1..p.len() {
        let (a, b) = (p[i - 1], p[i]);
        let (mx, my) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
        let r = hypot(b[0] - a[0], b[1] - a[1]) / 2.0 + 0.01;
        for (k2, j) in ix.near(mx, my, r) {
            if Some(k2) == k {
                continue;
            }
            if !seen.insert((i, k2, j)) {
                continue;
            }
            let s2 = s[k2];
            let q = s2.pts;
            let loose = sk.is_some_and(|sk| !sk.t.is_empty() && (s2.z - sk.z).abs() < 0.01 && ring_t(s2.t) && ring_t(sk.t));
            if sm_seg_x(a, b, q[j - 1], q[j], !loose) {
                if let Some(v) = vis
                    && !v(k2, a, b, q[j - 1], q[j])
                {
                    continue;
                }
                n += 1;
                if let Some(l) = l.as_deref_mut() {
                    let (x, y) = at(a, b, q[j - 1], q[j]);
                    l.push((k2, x, y));
                }
            }
        }
    }
    // silang diri (grid lokal 4 m; satu pasangan bisa terhitung di beberapa sel — seperti JS)
    let c = 4.0;
    let mut g: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for i in 1..p.len() {
        let (a, b) = (p[i - 1], p[i]);
        let i0 = (a[0].min(b[0]) / c).floor() as i64;
        let i1 = (a[0].max(b[0]) / c).floor() as i64;
        let j0 = (a[1].min(b[1]) / c).floor() as i64;
        let j1 = (a[1].max(b[1]) / c).floor() as i64;
        for x in i0..=i1 {
            for y in j0..=j1 {
                let lst = g.entry((x, y)).or_default();
                for &j in lst.iter() {
                    if j.abs_diff(i) > 1 && !(i == p.len() - 1 && j == 1) && sm_seg_x(p[j - 1], p[j], a, b, false) {
                        n += 1;
                    }
                }
                lst.push(i);
            }
        }
    }
    n
}

/// peta titik rapat asal → posisi baru (`PI` di strSmooth), sel 1 m
struct Geser {
    m: HashMap<(i64, i64), Vec<(P3, [f64; 4])>>,
}
impl Geser {
    fn add(&mut self, p: P3, q: [f64; 4]) {
        self.m.entry((p[0].floor() as i64, p[1].floor() as i64)).or_default().push((p, q));
    }
    fn get(&self, x: f64, y: f64, r: f64) -> Option<[f64; 2]> {
        let mut b = None;
        let mut bd = r;
        for i in (x - r).floor() as i64..=(x + r).floor() as i64 {
            for j in (y - r).floor() as i64..=(y + r).floor() as i64 {
                if let Some(l) = self.m.get(&(i, j)) {
                    for (p, q) in l {
                        let d = hypot(p[0] - x, p[1] - y);
                        if d < bd {
                            bd = d;
                            b = Some([q[0] - p[0], q[1] - p[1]]);
                        }
                    }
                }
            }
        }
        b
    }
}

fn is_open(p: &[P3]) -> bool {
    p.len() > 1 && hypot(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) > 1e-6
}

/// `smSig()`
fn sm_sig(m: &Mesin) -> f64 {
    let v = m.k.num("pss");
    if v.is_finite() && v > 0.0 { v } else { 0.0 }
}

/// a16 pembungkus `xrBuild1`: crest potongan / kaki timbunan Hauling Road dihaluskan (ujung tetap), z ke topografi
pub(crate) fn halus_hauling(m: &Mesin, p: &[P3]) -> Option<Vec<P3>> {
    let sig = sm_sig(m);
    if sig == 0.0 {
        return None;
    }
    let r = sm_line(p, 6f64.max(2.0 * sig), &|_, _| None, false, true)?;
    Some(
        densify(&r.z, 1.0)
            .into_iter()
            .map(|p| {
                let t = m.topo_z(p[0], p[1]);
                [p[0], p[1], if t.is_finite() { t } else { p[2] }]
            })
            .collect(),
    )
}

/// a16 `strSmooth(S0)` (tanpa EX: Desain baru tidak meminjam jalan final)
pub(crate) fn str_smooth(m: &Mesin, s: &mut [StrK]) {
    let sig = sm_sig(m);
    if sig == 0.0 || s.is_empty() {
        return;
    }
    for q in s.iter_mut() {
        q.bs = true; // JS menandai di akhir; tidak ada yang membacanya di antara
    }
    let is_ring = |t: &str, n: usize| ring_t(t) && n >= 5;
    let zk = |z: f64| super::klip::js_round(z * 100.0) as i64;
    // titik sambungan = ujung string terbuka
    let mut jp: Vec<P3> = Vec::new();
    for q in s.iter() {
        let p = &q.pts;
        if p.len() < 2 {
            continue;
        }
        if hypot(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) > 1e-6 {
            jp.push(p[0]);
            jp.push(p[p.len() - 1]);
        }
    }
    let jv: Vec<[P3; 2]> = jp.iter().map(|p| [*p, *p]).collect();
    let ji = Indeks::new(&jv.iter().map(|x| &x[..]).collect::<Vec<_>>());
    let mut grp: Vec<(i64, Vec<usize>)> = Vec::new();
    for (k, q) in s.iter().enumerate() {
        if !is_ring(q.t, q.pts.len()) {
            continue;
        }
        let g = zk(q.z);
        match grp.iter_mut().find(|x| x.0 == g) {
            Some(x) => x.1.push(k),
            None => grp.push((g, vec![k])),
        }
    }
    let ada_topo = m.ada_topo();
    for (g, ks) in grp {
        // pandangan S saat ini (vis memakai S hidup)
        let cur: Vec<(String, f64, Vec<P3>)> = s.iter().map(|q| (q.t.to_string(), q.z, q.pts.clone())).collect();
        let sv: Vec<Sv> = cur.iter().map(|(t, z, p)| Sv { t, z: *z, pts: p }).collect();
        let ix = Indeks::new(&sv.iter().map(|x| x.pts).collect::<Vec<_>>());
        let vis = |k2: usize, a: P3, b: P3, c: P3, d: P3| -> bool {
            let s2 = sv[k2];
            if zk(s2.z) == g || is_open(s2.pts) || !is_ring(s2.t, s2.pts.len()) {
                return true;
            }
            if !ada_topo {
                return true;
            }
            let (r0, r1, q0, q1) = (b[0] - a[0], b[1] - a[1], d[0] - c[0], d[1] - c[1]);
            let den = r0 * q1 - r1 * q0;
            let t = ((c[0] - a[0]) * q1 - (c[1] - a[1]) * q0) / den;
            let (x, y) = (a[0] + r0 * t, a[1] + r1 * t);
            let tz = m.topo_z(x, y);
            if !tz.is_finite() {
                return false;
            }
            g as f64 / 100.0 <= tz + 0.05 && s2.z <= tz + 0.05
        };
        let mut l0: Vec<(usize, f64, f64)> = Vec::new();
        let mut c0 = 0;
        for &k in &ks {
            c0 += sm_cross(sv[k].pts, Some(k), &sv, &ix, Some(&vis), Some(&mut l0));
        }
        for f in [1.0, 0.5, 0.25] {
            let mut new: Vec<(usize, Vec<P3>)> = Vec::new();
            let mut pi = Geser { m: HashMap::new() };
            for &k in &ks {
                let p = sv[k].pts;
                let closed = hypot(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) < 1e-6;
                let r = {
                    let pin_t = |x: f64, y: f64| -> Option<[f64; 2]> {
                        for (k2, _) in ji.near(x, y, 0.4) {
                            let q = jp[k2];
                            if hypot(q[0] - x, q[1] - y) < 0.4 {
                                return Some([x, y]);
                            }
                        }
                        if let Some(q) = pi.get(x, y, 1.5) {
                            return Some([x + q[0], y + q[1]]);
                        }
                        for (k2, j) in ix.near(x, y, 1.0) {
                            if k2 == k || ks.contains(&k2) {
                                continue;
                            }
                            let q = sv[k2].pts;
                            let r = if is_open(q) { 1.0 } else { 0.15 };
                            if sm_dist([x, y], q[j - 1], q[j]) < r {
                                return Some([x, y]);
                            }
                        }
                        None
                    };
                    sm_line(p, sig * f, &pin_t, closed, false)
                };
                let Some(r) = r else { continue };
                for i in 0..r.p.len() {
                    pi.add(r.p[i], r.r[i]);
                }
                new.push((k, r.z));
            }
            if new.is_empty() {
                break;
            }
            let s2: Vec<Sv> = sv
                .iter()
                .enumerate()
                .map(|(k, q)| match new.iter().find(|x| x.0 == k) {
                    Some((_, z)) => Sv { t: q.t, z: q.z, pts: z },
                    None => *q,
                })
                .collect();
            let ix2 = Indeks::new(&s2.iter().map(|x| x.pts).collect::<Vec<_>>());
            let mut l1: Vec<(usize, f64, f64)> = Vec::new();
            let mut c1 = 0;
            for &k in &ks {
                c1 += sm_cross(s2[k].pts, Some(k), &s2, &ix2, Some(&vis), Some(&mut l1));
            }
            let fresh = l1.iter().filter(|q| !l0.iter().any(|o| o.0 == q.0 && hypot(o.1 - q.1, o.2 - q.2) <= 3.0)).count();
            if c1 <= c0 && fresh == 0 {
                for (k, z) in new {
                    let old = std::mem::replace(&mut s[k].pts, z);
                    s[k].pts0 = Some(old);
                    s[k].sm = true;
                }
                break;
            }
        }
    }
}

// ------------------------------------------------------------------ a20 / a21 / a26 / a27

/// fungsi `at(t)` bersama wvString / dwPairs / stFine
pub(crate) struct Busur {
    q: Vec<P3>,
    s: Vec<f64>,
    l: f64,
    closed: bool,
}
impl Busur {
    fn new(p: &[P3], step: f64, closed: bool, min_n: usize) -> Option<Busur> {
        let mut q = densify(p, step);
        if closed && q.len() > 3 && tertutup(&q, 1e-6) {
            q.pop();
        }
        let n = q.len();
        if n < min_n {
            return None;
        }
        let mut s = vec![0.0];
        for i in 1..n {
            s.push(s[i - 1] + hypot(q[i][0] - q[i - 1][0], q[i][1] - q[i - 1][1]));
        }
        let l = s[n - 1] + if closed { hypot(q[0][0] - q[n - 1][0], q[0][1] - q[n - 1][1]) } else { 0.0 };
        Some(Busur { q, s, l, closed })
    }
    fn at(&self, t: f64) -> [f64; 2] {
        let n = self.q.len();
        let t = if self.closed { ((t % self.l) + self.l) % self.l } else { jmax(0.0, jmin(self.s[n - 1], t)) };
        let (mut lo, mut hi) = (0usize, n - 1);
        if t >= self.s[n - 1] {
            return [self.q[n - 1][0], self.q[n - 1][1]];
        }
        while hi - lo > 1 {
            let m = (lo + hi) >> 1;
            if self.s[m] <= t {
                lo = m;
            } else {
                hi = m;
            }
        }
        let u = (t - self.s[lo]) / or(self.s[hi] - self.s[lo], 1.0);
        [self.q[lo][0] + (self.q[hi][0] - self.q[lo][0]) * u, self.q[lo][1] + (self.q[hi][1] - self.q[lo][1]) * u]
    }
    /// sudut belok (°) di s dengan langkah h (wvString / dwPairs `ang`)
    fn ang(&self, s: f64, h: f64) -> f64 {
        let (a, b, c) = (self.at(s - h), self.at(s), self.at(s + h));
        let (v1, v2) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        let (l1, l2) = (hypot(v1[0], v1[1]), hypot(v2[0], v2[1]));
        if l1 < 1e-6 || l2 < 1e-6 {
            return 0.0;
        }
        crate::jsmath::atan2(v1[0] * v2[1] - v1[1] * v2[0], v1[0] * v2[0] + v1[1] * v2[1]) * 180.0 / PI
    }
}

struct Puncak {
    s: f64,
    a: f64,
    i: usize,
}
/// puncak lokal (`K = T.filter(...)`)
fn puncak(t: &[Puncak], r: f64) -> Vec<usize> {
    (0..t.len()).filter(|&k| !t.iter().enumerate().any(|(m, u)| m != k && (u.s - t[k].s).abs() <= r && u.a.abs() > t[k].a.abs())).collect()
}

/// `wvString(P,closed).n` (a20): gelombang + simpul
fn wv_string(p: &[P3], closed: bool) -> usize {
    wv_string_x(p, closed).0
}
/// `wvString(P,closed)` → (n, x)
pub(crate) fn wv_string_x(p: &[P3], closed: bool) -> (usize, Option<P3>) {
    if p.len() < 4 {
        return (0, None);
    }
    let Some(bs) = Busur::new(p, 1.0, closed, 8) else { return (0, None) };
    let mut x: Option<P3> = None;
    let n = bs.q.len();
    let mut t = Vec::new();
    for i in 0..n {
        let s = bs.s[i];
        if !closed && (s < 4.0 || s > bs.s[n - 1] - 4.0) {
            continue;
        }
        let a = bs.ang(s, 3.0);
        if a.abs() > 25.0 {
            t.push(Puncak { s, a, i });
        }
    }
    let k = puncak(&t, 2.0);
    let mut cnt = 0;
    let mut q = 0;
    while q + 1 < k.len() {
        let (a, b) = (&t[k[q]], &t[k[q + 1]]);
        if !(b.s - a.s > 6.0 || sign(a.a) == sign(b.a)) {
            let (p0, p1, p2, p3) = (bs.at(a.s - 6.0), bs.at(a.s), bs.at(b.s), bs.at(b.s + 6.0));
            let (v1, v2) = ([p1[0] - p0[0], p1[1] - p0[1]], [p3[0] - p2[0], p3[1] - p2[1]]);
            let d = crate::jsmath::atan2(v1[0] * v2[1] - v1[1] * v2[0], v1[0] * v2[0] + v1[1] * v2[1]).abs() * 180.0 / PI;
            if d < 20.0 {
                cnt += 1;
                if x.is_none() {
                    x = Some(bs.q[a.i]);
                }
                q += 1;
            }
        }
        q += 1;
    }
    let loops = sm_cross(p, None, &[], &Indeks { m: HashMap::new() }, None, None);
    if loops > 0 && x.is_none() {
        x = Some(p[0]);
    }
    (cnt + loops, x)
}

/// `dwPairs(P,closed)`: pasangan gelombang [s0, s1]
fn dw_pairs(p: &[P3], closed: bool) -> Option<(Vec<[f64; 2]>, Busur)> {
    if p.len() < 5 {
        return None;
    }
    let bs = Busur::new(p, 1.0, closed, 8)?;
    let n = bs.q.len();
    let mut t = Vec::new();
    for i in 0..n {
        let s = bs.s[i];
        if !closed && (s < 3.0 || s > bs.s[n - 1] - 3.0) {
            continue;
        }
        let a = bs.ang(s, 3.0);
        if a.abs() > 25.0 {
            t.push(Puncak { s, a, i });
        }
    }
    let k = puncak(&t, 2.0);
    let mut out = Vec::new();
    let mut q = 0;
    while q + 1 < k.len() {
        let (a, b) = (&t[k[q]], &t[k[q + 1]]);
        if !(b.s - a.s > 6.0 || sign(a.a) == sign(b.a)) {
            let (p0, p1, p2, p3) = (bs.at(a.s - 6.0), bs.at(a.s), bs.at(b.s), bs.at(b.s + 6.0));
            let (v1, v2) = ([p1[0] - p0[0], p1[1] - p0[1]], [p3[0] - p2[0], p3[1] - p2[1]]);
            let d = crate::jsmath::atan2(v1[0] * v2[1] - v1[1] * v2[0], v1[0] * v2[0] + v1[1] * v2[1]).abs() * 180.0 / PI;
            if d < 20.0 {
                out.push([a.s - 4.0, b.s + 4.0]);
                q += 1;
            }
        }
        q += 1;
    }
    Some((out, bs))
}

/// ganti bagian [a,b] (jarak busur) dengan tali busur — badan bersama dewiggle / dwSel / dejog
fn ganti_tali(keep: &mut Vec<[f64; 4]>, bs: &Busur, a: f64, b: f64, z: f64) {
    let (pa, pb) = (bs.at(a), bs.at(b));
    keep.retain(|q| q[3] < a || q[3] > b);
    let k = keep.iter().position(|q| q[3] > b).unwrap_or(keep.len());
    keep.splice(k..k, [[pa[0], pa[1], z, a], [pb[0], pb[1], z, b]]);
}
fn tutup_rdp(keep: &[[f64; 4]], closed: bool, tol: f64) -> Vec<P3> {
    let mut o: Vec<P3> = keep.iter().map(|q| [q[0], q[1], q[2]]).collect();
    if closed {
        let a = o[0];
        o.push(a);
    }
    rdp3(&o, tol)
}

/// `dewiggle(P,closed)` (a21)
fn dewiggle1(p: &[P3], closed: bool) -> Option<Vec<P3>> {
    let (pairs, bs) = dw_pairs(p, closed)?;
    if pairs.is_empty() {
        return None;
    }
    let z = p[0][2];
    let mut keep: Vec<[f64; 4]> = bs.q.iter().enumerate().map(|(i, q)| [q[0], q[1], z, bs.s[i]]).collect();
    for [a, b] in pairs {
        if a < 0.0 || (!closed && b > bs.s[bs.s.len() - 1]) {
            continue;
        }
        ganti_tali(&mut keep, &bs, a, b, z);
    }
    Some(tutup_rdp(&keep, closed, 0.05))
}
/// `dwSel(P,closed,j)` (a26): hanya pasangan ke-j
fn dw_sel(p: &[P3], closed: bool, j: usize) -> Option<Vec<P3>> {
    let (pairs, bs) = dw_pairs(p, closed)?;
    let [a, b] = *pairs.get(j)?;
    let z = p[0][2];
    let mut keep: Vec<[f64; 4]> = bs.q.iter().enumerate().map(|(i, q)| [q[0], q[1], z, bs.s[i]]).collect();
    if a < 0.0 || (!closed && b > bs.s[bs.s.len() - 1]) {
        return None;
    }
    ganti_tali(&mut keep, &bs, a, b, z);
    Some(tutup_rdp(&keep, closed, 0.05))
}
/// `dwRot(P,k)`: putar titik awal cincin
fn dw_rot(p: &[P3], k: i64) -> Vec<P3> {
    let q = &p[..p.len() - 1];
    let n = q.len() as i64;
    let k = (((k % n) + n) % n) as usize;
    let mut r: Vec<P3> = q[k..].to_vec();
    r.extend_from_slice(&q[..k]);
    let a = r[0];
    r.push(a);
    r
}
/// `microClean(P)` (a21): titik rapat < 0,2 m dan simpul kecil
fn micro_clean(p: &[P3]) -> Vec<P3> {
    let mut o = vec![p[0]];
    for i in 1..p.len() {
        let q = o[o.len() - 1];
        if hypot(p[i][0] - q[0], p[i][1] - q[1]) >= 0.2 || i == p.len() - 1 {
            o.push(p[i]);
        }
    }
    let f = |p: P3, q: P3, r: P3| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let x = |a: P3, b: P3, c: P3, d: P3| f(a, b, c) * f(a, b, d) < 0.0 && f(c, d, a) * f(c, d, b) < 0.0;
    for _ in 0..20 {
        let mut hit = false;
        let mut i = 0;
        while i + 1 < o.len() && !hit {
            let mut j = i + 2;
            while j <= (i + 6).min(o.len().saturating_sub(2)) {
                if x(o[i], o[i + 1], o[j], o[j + 1]) {
                    o.drain(i + 1..i + 1 + (j - i));
                    hit = true;
                    break;
                }
                j += 1;
            }
            i += 1;
        }
        if !hit {
            break;
        }
    }
    o
}

/// `dwCross(o,self,S)` (a21): ruas baru menambah silang dengan string RL lain (yang tampak di bawah topo)?
fn dw_cross(m: &Mesin, o: &[P3], self_z: f64, self_pts: &[P3], s: &[StrK]) -> bool {
    let fx = |p: P3, q: P3, r: P3| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let x = |a: P3, b: P3, c: P3, d: P3| fx(a, b, c) * fx(a, b, d) < 0.0 && fx(c, d, a) * fx(c, d, b) < 0.0;
    let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for p in o {
        x0 = jmin(x0, p[0]);
        x1 = jmax(x1, p[0]);
        y0 = jmin(y0, p[1]);
        y1 = jmax(y1, p[1]);
    }
    let cnt = |q: &[P3]| -> usize {
        let mut n = 0;
        for st in s {
            if st.pts.len() < 2 || (st.z - self_z).abs() < 0.05 {
                continue;
            }
            let p = &st.pts;
            for j in 1..p.len() {
                let (c, d) = (p[j - 1], p[j]);
                if c[0].max(d[0]) < x0 || c[0].min(d[0]) > x1 || c[1].max(d[1]) < y0 || c[1].min(d[1]) > y1 {
                    continue;
                }
                for i in 1..q.len() {
                    if x(q[i - 1], q[i], c, d) {
                        let (a, b) = (q[i - 1], q[i]);
                        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
                        let cs = (u[0] * v[0] + u[1] * v[1]).abs() / or(hypot(u[0], u[1]) * hypot(v[0], v[1]), 1.0);
                        if cs < 0.94 {
                            let t = fx(c, d, a) / (fx(c, d, a) - fx(c, d, b));
                            let (xx, yy) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
                            let za = a[2] + (b[2] - a[2]) * t;
                            let tz = if m.ada_topo() { m.topo_z(xx, yy) } else { f64::NAN };
                            let zc = jmax(c[2], d[2]);
                            let tq = fx(a, b, c) / (fx(a, b, c) - fx(a, b, d));
                            let zq = c[2] + (d[2] - c[2]) * tq;
                            if (zq - za).abs() < 1.0 {
                                continue;
                            }
                            if !tz.is_finite() || (za <= tz + 0.3 && zc <= tz + 0.3) {
                                n += 1;
                            }
                        }
                    }
                }
            }
        }
        n
    };
    cnt(o) > cnt(self_pts)
}

fn datar(p: &[P3]) -> bool {
    p.iter().all(|q| (q[2] - p[0][2]).abs() < 0.05)
}

/// a21:68 pembungkus benchStrings: microClean + dewiggle per string crest/toe/floor
pub(crate) fn dewiggle(m: &Mesin, s: &mut [StrK]) {
    for k in 0..s.len() {
        if s[k].pts.len() < 5 || !ring_t(s[k].t) {
            continue;
        }
        {
            let cl0 = tertutup(&s[k].pts, 1e-6);
            let mut mc = micro_clean(&s[k].pts);
            if mc.len() >= 4 {
                if cl0 {
                    let n = mc.len();
                    mc[n - 1] = mc[0];
                }
                s[k].pts = mc;
            }
            if let Some(p0) = &s[k].pts0 {
                let mut m0 = micro_clean(p0);
                if m0.len() >= 4 {
                    if cl0 {
                        let n = m0.len();
                        m0[n - 1] = m0[0];
                    }
                    s[k].pts0 = Some(m0);
                }
            }
        }
        let p = s[k].pts.clone();
        let cl = tertutup(&p, 1e-6);
        if !datar(&p) {
            continue;
        }
        if let Some(o) = dewiggle1(&p, cl)
            && o.len() >= if cl { 4 } else { 2 }
            && !dw_cross(m, &o, s[k].z, &p, s)
        {
            s[k].pts = o;
        }
        if let Some(p0) = s[k].pts0.clone()
            && p0.len() >= 5
            && let Some(o0) = dewiggle1(&p0, cl)
            && o0.len() >= if cl { 4 } else { 2 }
        {
            s[k].pts0 = Some(o0);
        }
    }
}

/// a26 `dwFinal(S)`: dewiggle diulang (≤ 10×), dengan cincin diputar & satu pasang saja
pub(crate) fn dw_final(m: &Mesin, s: &mut [StrK]) {
    for k in 0..s.len() {
        if s[k].pts.len() < 5 || !ring_t(s[k].t) {
            continue;
        }
        let p0 = s[k].pts.clone();
        if !datar(&p0) {
            continue;
        }
        let cl = tertutup(&p0, 1e-6);
        let mut w = wv_string(&p0, cl);
        if w == 0 {
            continue;
        }
        let mut p = p0.clone();
        let mut ubah = false;
        let mut it = 0;
        while it < 10 && w > 0 {
            let mut best: Option<Vec<P3>> = None;
            let mut bw = w;
            let mut cands: Vec<Vec<P3>> = Vec::new();
            if let Some(d) = dewiggle1(&p, cl) {
                cands.push(d);
            }
            if cl {
                let r = dw_rot(&p, ((p.len() - 1) / 2) as i64);
                if let Some(d2) = dewiggle1(&r, true) {
                    cands.push(d2);
                }
            }
            if let Some((pairs, _)) = dw_pairs(&p, cl) {
                for j in 0..pairs.len().min(12) {
                    if let Some(d1) = dw_sel(&p, cl, j) {
                        cands.push(d1);
                    }
                }
            }
            for c in cands {
                if c.len() < if cl { 4 } else { 2 } {
                    continue;
                }
                let cw = wv_string(&c, cl);
                if cw < bw && !dw_cross(m, &c, s[k].z, &p, s) {
                    best = Some(c);
                    bw = cw;
                }
            }
            let Some(b) = best else { break };
            p = b;
            w = bw;
            ubah = true;
            it += 1;
        }
        if ubah {
            s[k].pts = p;
        }
    }
}

/// `stFine(P,closed,PR)` (a27): tangga / kait kecil skala 0,5 m → (jumlah, pasangan, busur)
pub(crate) fn st_fine(p: &[P3], closed: bool) -> (usize, Vec<[f64; 2]>, Option<Busur>, Option<P3>) {
    if p.len() < 4 {
        return (0, Vec::new(), None, None);
    }
    let Some(bs) = Busur::new(p, 0.5, closed, 10) else { return (0, Vec::new(), None, None) };
    let mut x: Option<P3> = None;
    let n = bs.q.len();
    let hd = |s0: f64, s1: f64| {
        let (a, b) = (bs.at(s0), bs.at(s1));
        crate::jsmath::atan2(b[1] - a[1], b[0] - a[0])
    };
    let da = |x: f64, y: f64| {
        let mut d = (y - x) * 180.0 / PI;
        while d > 180.0 {
            d -= 360.0;
        }
        while d < -180.0 {
            d += 360.0;
        }
        d
    };
    let mut t = Vec::new();
    for i in 0..n {
        let s = bs.s[i];
        if !closed && (s < 2.0 || s > bs.s[n - 1] - 2.0) {
            continue;
        }
        let a = da(hd(s - 1.0, s), hd(s, s + 1.0));
        if a.abs() > 30.0 {
            t.push(Puncak { s, a, i });
        }
    }
    let k = puncak(&t, 0.75);
    let mut cnt = 0;
    let mut pr = Vec::new();
    let mut q = 0;
    while q + 1 < k.len() {
        let (a, b) = (&t[k[q]], &t[k[q + 1]]);
        if !(b.s - a.s > 3.0 || sign(a.a) == sign(b.a)) {
            let d = da(hd(a.s - 3.0, a.s), hd(b.s, b.s + 3.0)).abs();
            if d < 20.0 {
                cnt += 1;
                if x.is_none() {
                    x = Some(bs.q[a.i]);
                }
                pr.push([a.s, b.s]);
                q += 1;
            }
        }
        q += 1;
    }
    (cnt, pr, Some(bs), x)
}
/// `dejog(P,closed)` (a27)
fn dejog(p: &[P3], closed: bool) -> Option<Vec<P3>> {
    let (_, pr, bs, _) = st_fine(p, closed);
    if pr.is_empty() {
        return None;
    }
    let bs = bs?;
    let z = p[0][2];
    let mut q: Vec<[f64; 4]> = bs.q.iter().enumerate().map(|(i, x)| [x[0], x[1], z, bs.s[i]]).collect();
    for [sa, sb] in pr {
        let (a, b) = (sa - 1.0, sb + 1.0);
        if !closed && (a < 0.0 || b > bs.s[bs.s.len() - 1]) {
            continue;
        }
        if closed && (a < 0.0 || b > bs.l) {
            continue;
        }
        ganti_tali(&mut q, &bs, a, b, z);
    }
    Some(tutup_rdp(&q, closed, 0.03))
}
/// a27 `djFinal(S)`
pub(crate) fn dj_final(m: &Mesin, s: &mut [StrK]) {
    for k in 0..s.len() {
        if s[k].pts.len() < 5 || !ring_t(s[k].t) {
            continue;
        }
        let p0 = s[k].pts.clone();
        if !datar(&p0) {
            continue;
        }
        let cl = tertutup(&p0, 1e-6);
        let mut p = p0.clone();
        let mut ubah = false;
        for _ in 0..3 {
            let w = st_fine(&p, cl).0;
            if w == 0 {
                break;
            }
            let mut d = dejog(&p, cl);
            if (d.is_none() || st_fine(d.as_ref().unwrap(), cl).0 >= w) && cl {
                let r = dw_rot(&p, ((p.len() - 1) / 2) as i64);
                let d2 = dejog(&r, true);
                if let Some(d2) = d2
                    && (d.is_none() || st_fine(&d2, true).0 < st_fine(d.as_ref().unwrap(), true).0)
                {
                    d = Some(d2);
                }
            }
            let Some(dd) = d else { break };
            if st_fine(&dd, cl).0 >= w || wv_string(&dd, cl) > wv_string(&p, cl) || dw_cross(m, &dd, s[k].z, &p, s) {
                break;
            }
            p = dd;
            ubah = true;
        }
        if ubah {
            s[k].pts = p;
        }
    }
}

/// a27 `bermFix(S)`: titik toe di dalam crest RL sama didorong ke garis crest (berm negatif → 0)
pub(crate) fn berm_fix(_m: &Mesin, s: &mut [StrK]) {
    let mut zs: Vec<(i64, Vec<usize>, Vec<usize>)> = Vec::new();
    for (k, q) in s.iter().enumerate() {
        if q.pts.len() < 4 || (q.t != "crest" && q.t != "toe") {
            continue;
        }
        let key = super::klip::js_round(q.z * 10.0) as i64;
        let g = match zs.iter().position(|x| x.0 == key) {
            Some(i) => i,
            None => {
                zs.push((key, Vec::new(), Vec::new()));
                zs.len() - 1
            }
        };
        if q.t == "crest" {
            zs[g].1.push(k);
        } else {
            zs[g].2.push(k);
        }
    }
    let near = |p: P3, a: P3, b: P3| {
        let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
        let l = vx * vx + vy * vy;
        let t = if l != 0.0 { ((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / l } else { 0.0 };
        let t = 0f64.max(1f64.min(t));
        [a[0] + t * vx, a[1] + t * vy]
    };
    for (_, cs, ts) in zs {
        let c: Vec<usize> = cs.into_iter().filter(|&i| tertutup(&s[i].pts, 1e-6)).collect();
        if c.is_empty() {
            continue;
        }
        for t in ts {
            let cl = tertutup(&s[t].pts, 1e-6);
            let mut hit = false;
            let d = densify(&s[t].pts, 1.0);
            let mut o: Vec<P3> = Vec::with_capacity(d.len());
            for p in d {
                let mut ins = false;
                for &ci in &c {
                    if in_poly([p[0], p[1]], &s[ci].pts) {
                        ins = !ins;
                    }
                }
                if !ins {
                    o.push(p);
                    continue;
                }
                let mut best = [0.0; 2];
                let mut bd = 1e9;
                for &ci in &c {
                    let cp = &s[ci].pts;
                    for i in 1..cp.len() {
                        let q = near(p, cp[i - 1], cp[i]);
                        let dd = hypot(q[0] - p[0], q[1] - p[1]);
                        if dd < bd {
                            bd = dd;
                            best = q;
                        }
                    }
                }
                if bd < 0.05 || bd > 3.0 {
                    o.push(p);
                    continue;
                }
                hit = true;
                o.push([best[0], best[1], p[2]]);
            }
            if !hit {
                continue;
            }
            if cl {
                let n = o.len();
                o[n - 1] = o[0];
            }
            s[t].pts = rdp3(&o, 0.02);
        }
    }
}

/// a16 pembungkus `dayOf`: garis potong topografi dihaluskan `smLine(pts, max(2, pss), null, true, true)`; hasil
/// (`r.Z`) dipadatkan & diproyeksikan ulang oleh pemanggil (`ekspor_pit::day_of`). `pss` ≤ 0 / bukan angka = tanpa
/// penghalusan (`None`). Cincin yang di HTML runtuh tetap utuh (`CINCIN_RUNTUH_SEPERTI_HTML`).
pub fn halus_day(pts: &[P3], pss: f64) -> Option<Vec<P3>> {
    if !(pss.is_finite() && pss > 0.0) {
        return None;
    }
    sm_line(pts, pss.max(2.0), &|_, _| None, true, true).map(|g| g.z)
}
