//! Alat bantu digitasi bentuk awal (a3_digit Pit Studio HTML 0.1.39): `angAt`, kunci sudut `dgaLock`, sudut minimum `dgaMin`,
//! potong sudut lancip `chamferPts`, snap ke string topografi `topoSnap` (indeks sel 10 m) dan ke segmen string desain
//! `dgaSnap`. Ketinggian titik baru dari `topoZ` (NaN = tidak ada topo → RL titik asal).
use std::collections::HashMap;

type P3 = [f64; 3];

fn hypot(a: f64, b: f64) -> f64 {
    crate::tin::js_hypot(a, b)
}

/// `angAt(a,b,c)`: sudut di b antara ba dan bc (0–180°)
pub fn ang_at(a: &[f64], b: &[f64], c: &[f64]) -> f64 {
    let (ux, uy, vx, vy) = (a[0] - b[0], a[1] - b[1], c[0] - b[0], c[1] - b[1]);
    let l = hypot(ux, uy) * hypot(vx, vy);
    if l < 1e-9 {
        return 180.0;
    }
    crate::jsmath::acos(((ux * vx + uy * vy) / l).min(1.0).max(-1.0)) * 180.0 / std::f64::consts::PI
}

/// `dgaMin(p)`: titik baru diputar agar sudut di titik terakhir ≥ `min` derajat
pub fn dga_min(pts: &[P3], p: P3, min: f64, tz: &dyn Fn(f64, f64) -> f64) -> P3 {
    if pts.len() < 2 || !(min > 0.0) {
        return p;
    }
    let (a, b) = (pts[pts.len() - 1], pts[pts.len() - 2]);
    let th = ang_at(&b, &a, &p);
    if th >= min - 1e-6 {
        return p;
    }
    let base = crate::jsmath::atan2(b[1] - a[1], b[0] - a[0]);
    let cur = crate::jsmath::atan2(p[1] - a[1], p[0] - a[0]);
    let pi = std::f64::consts::PI;
    let mut d = cur - base;
    while d > pi {
        d -= 2.0 * pi;
    }
    while d < -pi {
        d += 2.0 * pi;
    }
    let t = base + if d >= 0.0 { 1.0 } else { -1.0 } * min * pi / 180.0;
    let l = 0.5f64.max(hypot(p[0] - a[0], p[1] - a[1]));
    let (x, y) = (a[0] + crate::jsmath::cos(t) * l, a[1] + crate::jsmath::sin(t) * l);
    let z = tz(x, y);
    [x, y, if z.is_finite() { z } else { p[2] }]
}

/// `dgaLock(p)`: arah ruas baru dikunci kelipatan `step` derajat terhadap ruas sebelumnya (utara bila belum ada)
pub fn dga_lock(pts: &[P3], p: P3, step: f64, tz: &dyn Fn(f64, f64) -> f64) -> P3 {
    let Some(a) = pts.last().copied() else { return p };
    let mut rf = 0.0;
    if pts.len() > 1 {
        let b = pts[pts.len() - 2];
        rf = crate::jsmath::atan2(a[0] - b[0], a[1] - b[1]);
    }
    let st = (if step == 0.0 || step.is_nan() { 90.0 } else { step }) * std::f64::consts::PI / 180.0;
    let th = crate::jsmath::atan2(p[0] - a[0], p[1] - a[1]);
    let t2 = rf + crate::desain::klip::js_round((th - rf) / st) * st;
    let (ux, uy) = (crate::jsmath::sin(t2), crate::jsmath::cos(t2));
    let l = 0.5f64.max((p[0] - a[0]) * ux + (p[1] - a[1]) * uy);
    let (x, y) = (a[0] + ux * l, a[1] + uy * l);
    let z = tz(x, y);
    [x, y, if z.is_finite() { z } else { p[2] }]
}

/// `chamferPts(P,minDeg,cut,closed)`: sudut lebih lancip dari minimum dipotong jadi dua sudut (maks 4 lintasan)
pub fn chamfer_pts(p: &[P3], min_deg: f64, cut: f64, closed: bool, tz: &dyn Fn(f64, f64) -> f64) -> Vec<P3> {
    let mut r: Vec<P3> = p.to_vec();
    for _ in 0..4 {
        let mut ch = false;
        let n = r.len();
        let mut o: Vec<P3> = Vec::new();
        for i in 0..n {
            let b = r[i];
            if !closed && (i == 0 || i == n - 1) {
                o.push(b);
                continue;
            }
            let (a, c) = (r[(i + n - 1) % n], r[(i + 1) % n]);
            if ang_at(&a, &b, &c) >= min_deg - 0.5 {
                o.push(b);
                continue;
            }
            let la = hypot(a[0] - b[0], a[1] - b[1]);
            let lc = hypot(c[0] - b[0], c[1] - b[1]);
            let d = cut.min(0.45 * la).min(0.45 * lc);
            if d < 0.5 {
                o.push(b);
                continue;
            }
            let z = |q: [f64; 2]| {
                let t = tz(q[0], q[1]);
                if t.is_finite() { t } else { b[2] }
            };
            let p1 = [b[0] + (a[0] - b[0]) / la * d, b[1] + (a[1] - b[1]) / la * d];
            let p2 = [b[0] + (c[0] - b[0]) / lc * d, b[1] + (c[1] - b[1]) / lc * d];
            o.push([p1[0], p1[1], z(p1)]);
            o.push([p2[0], p2[1], z(p2)]);
            ch = true;
        }
        r = o;
        if !ch {
            break;
        }
    }
    r
}

/// segmen [x0, y0, x1, y1, z0]
type Seg = [f64; 5];

/// `topoIdx(s)`: segmen string topo per sel 10 m (segmen yang melintasi > 64 sel dilewati)
pub struct IdxTopo {
    m: HashMap<(i64, i64), Vec<Seg>>,
}

impl IdxTopo {
    pub fn baru(l: &[Vec<P3>]) -> Self {
        let c = 10.0;
        let mut m: HashMap<(i64, i64), Vec<Seg>> = HashMap::new();
        for s in l {
            for i in 0..s.len().saturating_sub(1) {
                let (a, b) = (s[i], s[i + 1]);
                let x0 = (a[0].min(b[0]) / c).floor() as i64;
                let x1 = (a[0].max(b[0]) / c).floor() as i64;
                let y0 = (a[1].min(b[1]) / c).floor() as i64;
                let y1 = (a[1].max(b[1]) / c).floor() as i64;
                if (x1 - x0) * (y1 - y0) > 64 {
                    continue;
                }
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        m.entry((x, y)).or_default().push([a[0], a[1], b[0], b[1], a[2]]);
                    }
                }
            }
        }
        IdxTopo { m }
    }
}

/// satu segmen: ujung (jarak × 0,7, diutamakan) lalu titik proyeksi; `best` diperbarui bila lebih dekat
fn uji_seg(g: &[f64], e: f64, n: f64, bd: &mut f64) -> Option<([f64; 2], bool)> {
    let mut best = None;
    for q in [[g[0], g[1]], [g[2], g[3]]] {
        let d = hypot(q[0] - e, q[1] - n) * 0.7;
        if d < *bd {
            *bd = d;
            best = Some((q, true));
        }
    }
    let (dx, dy) = (g[2] - g[0], g[3] - g[1]);
    let l2 = dx * dx + dy * dy;
    let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
    let t = (((e - g[0]) * dx + (n - g[1]) * dy) / l2).min(1.0).max(0.0);
    let (px, py) = (g[0] + dx * t, g[1] + dy * t);
    let d = hypot(px - e, py - n);
    if d < *bd {
        *bd = d;
        best = Some(([px, py], false));
    }
    best
}

/// `topoSnap(E,N,tol)` → (E, N, RL ujung awal segmen, ujung?)
pub fn topo_snap(idx: &[IdxTopo], e: f64, n: f64, tol: f64) -> Option<(f64, f64, f64, bool)> {
    let mut best = None;
    let mut bd = tol;
    let c = 10.0;
    for s in idx {
        let (cx, cy) = ((e / c).floor() as i64, (n / c).floor() as i64);
        let r = (tol / c).ceil() as i64;
        for x in cx - r..=cx + r {
            for y in cy - r..=cy + r {
                let Some(v) = s.m.get(&(x, y)) else { continue };
                for g in v {
                    if let Some((q, uj)) = uji_seg(g, e, n, &mut bd) {
                        best = Some((q[0], q[1], g[4], uj));
                    }
                }
            }
        }
    }
    best
}

/// `dgaSnap(E,N,tol)`: snap ke segmen string desain [x0, y0, x1, y1]
pub fn dga_snap(l: &[[f64; 4]], e: f64, n: f64, tol: f64) -> Option<[f64; 2]> {
    let mut best = None;
    let mut bd = tol;
    for g in l {
        if let Some((q, _)) = uji_seg(g, e, n, &mut bd) {
            best = Some(q);
        }
    }
    best
}

/// Impor bentuk awal dari berkas (`#plf` a3 HTML): dari semua string berkas dipilih yang terbesar — string tertutup
/// (> 3 titik, ujung ≤ 0,5 m) dinilai luasnya, string terbuka panjangnya × 0,001. Tertutup → `poly` (titik penutup dibuang),
/// terbuka → `line` (garis urat). Hasil: (jenis, titik EN, RL rata-rata titik).
pub fn pilih_batas(l: &[Vec<[f64; 3]>]) -> Option<(&'static str, Vec<[f64; 2]>, f64)> {
    let mut best: Option<(&Vec<[f64; 3]>, bool)> = None;
    let mut ba = -1.0;
    for s in l {
        if s.len() < 2 {
            continue;
        }
        let n = s.len();
        let cl = n > 3 && crate::tin::js_hypot(s[0][0] - s[n - 1][0], s[0][1] - s[n - 1][1]) < 0.5;
        let mut a = 0.0;
        if cl {
            for i in 0..n {
                let (p, q) = (s[i], s[(i + 1) % n]);
                a += p[0] * q[1] - q[0] * p[1];
            }
            a = (a / 2.0).abs();
        } else {
            for i in 1..n {
                a += crate::tin::js_hypot(s[i][0] - s[i - 1][0], s[i][1] - s[i - 1][1]);
            }
            a *= 0.001;
        }
        if a > ba {
            ba = a;
            best = Some((s, cl));
        }
    }
    let (s, cl) = best?;
    let zm = s.iter().map(|p| p[2]).sum::<f64>() / s.len() as f64;
    let src = if cl { &s[..s.len() - 1] } else { &s[..] };
    Some((if cl { "poly" } else { "line" }, src.iter().map(|p| [p[0], p[1]]).collect(), zm))
}

#[cfg(test)]
mod uji_batas {
    use super::pilih_batas;

    #[test]
    fn poligon_terbesar_menang_dari_garis() {
        let kotak = |d: f64, z: f64| vec![[0.0, 0.0, z], [d, 0.0, z], [d, d, z], [0.0, d, z], [0.0, 0.0, z]];
        let garis = vec![[0.0, 0.0, 300.0], [5000.0, 0.0, 300.0]]; // 5 km × 0,001 = 5 < luas 100
        let (k, src, zm) = pilih_batas(&[garis.clone(), kotak(5.0, 200.0), kotak(10.0, 250.0)]).unwrap();
        assert_eq!((k, src.len(), zm), ("poly", 4, 250.0));
        // garis panjang mengalahkan poligon kecil (luas 1 < 200 km × 0,001)
        let jauh = vec![[0.0, 0.0, 100.0], [200_000.0, 0.0, 100.0]];
        assert_eq!(pilih_batas(&[kotak(1.0, 0.0), jauh]).unwrap().0, "line");
        // string 3 titik dengan ujung bertemu tetap terbuka (HTML: tertutup butuh > 3 titik)
        let seg = vec![[0.0, 0.0, 0.0], [9.0, 9.0, 0.0], [0.0, 0.1, 0.0]];
        assert_eq!(pilih_batas(&[seg]).unwrap().0, "line");
        assert!(pilih_batas(&[vec![[1.0, 1.0, 1.0]]]).is_none());
    }
}
