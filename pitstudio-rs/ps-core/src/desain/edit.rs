//! Edit pit jadi (tahap 8f) — port a6 Pit Studio HTML 0.1.39: `estOld` (perkiraan parameter pit lama), `edFloor`, `oldSec`,
//! `rampMeasure` (ukur jalan lama: kemiringan, lebar, pola, arah turun), `cutBelow`, `runDeepen` (Perdalam: bench baru di bawah
//! lantai lama; bila lantai baru tidak muat → pushback dinding lama sampai menyatu dengan desain lama; jalan meniru jalan lama).
//! Pit lama = string `L` (hasil Desain baru / impor) dibaca `oldS`.

use super::bangkit::{BenchK, Lantai, Mesin};
use super::batas::{OldS, old_s};
use super::jalan::{OpsiBs, Ramp, St};
use super::klip::{self, c_area, c_clean, hypot, in_poly, ring_cum, ring_near};
use super::string::{self, StrK};
use super::{Konteks, Opsi, Poli};
use crate::clipper::Paths;
use std::rc::Rc;

type P3 = [f64; 3];

/// `median(a)` (urut naik, elemen ke-⌊n/2⌋)
fn median(a: &[f64]) -> f64 {
    if a.is_empty() {
        return f64::NAN;
    }
    let mut v = a.to_vec();
    v.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    v[v.len() >> 1]
}

#[derive(Clone, Debug)]
pub struct Est {
    pub h: f64,
    pub a: f64,
    pub b: f64,
    pub n: f64,
    pub berms: Vec<f64>,
    pub zref: f64,
}

/// `estOld(S)`
pub(crate) fn est_old(s: &[OldS]) -> Est {
    let mut keys: Vec<f64> = Vec::new();
    let mut by: Vec<Vec<&OldS>> = Vec::new();
    for q in s.iter().filter(|q| q.flat && q.closed && q.area > 20.0) {
        let k = klip::js_round(q.z * 10.0) / 10.0;
        match keys.iter().position(|&x| x == k) {
            Some(i) => by[i].push(q),
            None => {
                keys.push(k);
                by.push(vec![q]);
            }
        }
    }
    let mut lv = keys.clone();
    lv.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let g = |z: f64| -> Vec<&OldS> { by[keys.iter().position(|&x| x == z).unwrap()].clone() };
    let mut dz = Vec::new();
    for i in 1..lv.len() {
        dz.push(crate::js::to_fixed(lv[i] - lv[i - 1], 2).parse::<f64>().unwrap());
    }
    let h = median(&dz.iter().copied().filter(|&d| d > 1.0).collect::<Vec<_>>());
    let ring = |q: &OldS| -> Vec<[f64; 2]> { q.pts.iter().map(|p| [p[0], p[1]]).collect() };
    let (mut berms, mut bw) = (Vec::new(), Vec::new());
    for &z in &lv {
        let mut gg = g(z);
        if gg.len() < 2 {
            continue;
        }
        gg.sort_by(|a, b| a.area.partial_cmp(&b.area).unwrap());
        let (sm, bg) = (gg[0], gg[gg.len() - 1]);
        if bg.area - sm.area < 20.0 {
            continue;
        }
        berms.push(z);
        let r = ring(bg);
        let c = ring_cum(&r);
        let ds: Vec<f64> = sm.pts.iter().step_by(3).map(|p| ring_near(&r, &c, [p[0], p[1]]).1).collect();
        bw.push(median(&ds));
    }
    let mut fa = Vec::new();
    for i in 1..lv.len() {
        let mut lo = g(lv[i - 1]);
        let mut hi = g(lv[i]);
        hi.sort_by(|a, b| a.area.partial_cmp(&b.area).unwrap());
        lo.sort_by(|a, b| b.area.partial_cmp(&a.area).unwrap());
        let (cr, to) = (hi[0], lo[0]);
        let r = ring(to);
        let c = ring_cum(&r);
        let ds: Vec<f64> = cr.pts.iter().step_by(4).map(|p| ring_near(&r, &c, [p[0], p[1]]).1).collect();
        let a = median(&ds);
        if a > 0.05 {
            fa.push(crate::jsmath::atan2(lv[i] - lv[i - 1], a) * 180.0 / std::f64::consts::PI);
        }
    }
    let bd: Vec<f64> = (1..berms.len()).map(|i| berms[i] - berms[i - 1]).collect();
    let n = if h.is_finite() && !bd.is_empty() { 1f64.max(klip::js_round(median(&bd) / h)) } else { f64::NAN };
    let zref = if !berms.is_empty() {
        berms[0]
    } else if !lv.is_empty() {
        lv[0]
    } else {
        f64::NAN
    };
    Est { h, a: median(&fa), b: median(&bw), n, berms, zref }
}

/// `edFloor()`: string datar tertutup murni terendah
pub(crate) fn ed_floor(s: &[OldS]) -> Option<(f64, Vec<usize>)> {
    let mut zf = 1e9f64;
    for q in s {
        if q.flat && q.closed && q.pure {
            zf = zf.min(q.z);
        }
    }
    if zf > 1e8 {
        return None;
    }
    Some((zf, (0..s.len()).filter(|&i| s[i].flat && s[i].closed && s[i].pure && (s[i].z - zf).abs() < 0.05).collect()))
}

/// `cutBelow(s,z)`: potong string di bawah RL z (titik potong diinterpolasi)
pub(crate) fn cut_below(pts: &[P3], z: f64) -> Vec<Vec<P3>> {
    let mut out = Vec::new();
    let mut cur: Vec<P3> = Vec::new();
    for i in 0..pts.len() {
        let p = pts[i];
        if p[2] >= z - 0.01 {
            if cur.is_empty() && i > 0 {
                let a = pts[i - 1];
                if a[2] < z {
                    let t = (z - a[2]) / (p[2] - a[2]);
                    cur.push([a[0] + (p[0] - a[0]) * t, a[1] + (p[1] - a[1]) * t, z]);
                }
            }
            cur.push(p);
        } else if !cur.is_empty() {
            let a = pts[i - 1];
            let t = (z - a[2]) / (p[2] - a[2]);
            cur.push([a[0] + (p[0] - a[0]) * t, a[1] + (p[1] - a[1]) * t, z]);
            if cur.len() > 1 {
                out.push(std::mem::take(&mut cur));
            }
            cur.clear();
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

/// hasil `rampMeasure`
#[derive(Clone, Debug)]
pub struct Ukur {
    pub g: f64,
    pub w: f64,
    pub mode: &'static str,
    pub v: [f64; 2],
}

/// `rampMeasure(sel, au)` dengan sel = {z, pts: []} (bukan anggota S)
pub(crate) fn ramp_measure(s: &[OldS], z: f64, au: [f64; 2]) -> Option<Ukur> {
    let mut e_l: Vec<&Vec<P3>> = Vec::new();
    for q in s {
        if q.pure || q.closed {
            continue;
        }
        let pts: Vec<&P3> = q.pts.iter().filter(|p| p[2] <= z + 0.05).collect();
        if pts.len() < 3 {
            continue;
        }
        let mut near = 1e9f64;
        for p in &pts {
            near = near.min(hypot(p[0] - au[0], p[1] - au[1]));
        }
        if near > 40.0 {
            continue;
        }
        e_l.push(&q.pts);
    }
    if e_l.is_empty() {
        return None;
    }
    let pcs: Vec<Vec<P3>> = s
        .iter()
        .filter(|q| !q.pure && !q.closed && q.pts.len() > 1)
        .map(|q| {
            let mut p = q.pts.clone();
            if p[0][2] < p[p.len() - 1][2] {
                p.reverse();
            }
            p
        })
        .filter(|p| p[0][2] <= z + 0.05)
        .collect();
    let mut e = e_l[0].clone();
    if e[0][2] < e[e.len() - 1][2] {
        e.reverse();
    }
    let mut used = vec![false; pcs.len()];
    let mut guard = 0;
    loop {
        guard += 1;
        if guard > 200 {
            break;
        }
        let end = e[e.len() - 1];
        let (mut bi, mut bd) = (usize::MAX, 8.0);
        for (i, p) in pcs.iter().enumerate() {
            if used[i] {
                continue;
            }
            let d = hypot(p[0][0] - end[0], p[0][1] - end[1]) + (p[0][2] - end[2]).abs() * 2.0;
            if d < bd && p[0][2] <= end[2] + 0.1 {
                bd = d;
                bi = i;
            }
        }
        if bi == usize::MAX {
            break;
        }
        used[bi] = true;
        e.extend_from_slice(&pcs[bi][1..]);
    }
    guard = 0;
    loop {
        guard += 1;
        if guard > 200 {
            break;
        }
        let st0 = e[0];
        let (mut bi, mut bd) = (usize::MAX, 8.0);
        for (i, p) in pcs.iter().enumerate() {
            if used[i] {
                continue;
            }
            let q = p[p.len() - 1];
            let d = hypot(q[0] - st0[0], q[1] - st0[1]) + (q[2] - st0[2]).abs() * 2.0;
            if d < bd && q[2] >= st0[2] - 0.1 {
                bd = d;
                bi = i;
            }
        }
        if bi == usize::MAX {
            break;
        }
        used[bi] = true;
        let mut n = pcs[bi][..pcs[bi].len() - 1].to_vec();
        n.extend_from_slice(&e);
        e = n;
    }
    // (h, l, flat)
    let mut hd: Vec<(f64, f64, bool)> = Vec::new();
    for i in 1..e.len() {
        let (a, b) = (e[i - 1], e[i]);
        let l = hypot(b[0] - a[0], b[1] - a[1]);
        if l < 0.3 {
            continue;
        }
        hd.push((crate::jsmath::atan2(b[1] - a[1], b[0] - a[0]), l, (b[2] - a[2]).abs() < 0.02 * l));
    }
    let sl: Vec<&(f64, f64, bool)> = hd.iter().filter(|x| !x.2).collect();
    let (mut sl_l, mut slz) = (0.0, 0.0);
    for i in 1..e.len() {
        let (a, b) = (e[i - 1], e[i]);
        let l = hypot(b[0] - a[0], b[1] - a[1]);
        let d = (b[2] - a[2]).abs();
        if d > 0.02 * l {
            sl_l += l;
            slz += d;
        }
    }
    let g = if sl_l > 5.0 { slz / sl_l } else { f64::NAN };
    let mut w = f64::NAN;
    if e_l.len() > 1 {
        let mut ds = Vec::new();
        for p in e_l[1] {
            let mut m = 1e9f64;
            for i in 1..e.len() {
                let (a, b) = (e[i - 1], e[i]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l2 = dx * dx + dy * dy;
                let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
                let t = 0f64.max(1f64.min(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2));
                m = m.min(hypot(p[0] - a[0] - dx * t, p[1] - a[1] - dy * t));
            }
            ds.push(m);
        }
        ds.sort_by(|x, y| x.partial_cmp(y).unwrap());
        w = ds[ds.len() >> 1];
    }
    let (mut g2, mut w2) = (f64::NAN, f64::NAN);
    {
        let mut gs = Vec::new();
        for q in &pcs {
            let mut l = 0.0;
            for i in 1..q.len() {
                l += hypot(q[i][0] - q[i - 1][0], q[i][1] - q[i - 1][1]);
            }
            let d = q[0][2] - q[q.len() - 1][2];
            if l > 8.0 && d > 0.5 {
                gs.push(d / l);
            }
        }
        if !gs.is_empty() {
            gs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            g2 = gs[gs.len() >> 1];
        }
        let mut ws = Vec::new();
        for (i, q) in pcs.iter().enumerate() {
            if q[0][2] - q[q.len() - 1][2] < 0.5 {
                continue;
            }
            let st = 1usize.max(q.len() / 12);
            let mut k = 0;
            while k < q.len() {
                let a = q[k];
                let mut m = 1e9f64;
                for (j, r) in pcs.iter().enumerate() {
                    if j == i {
                        continue;
                    }
                    for t in 1..r.len() {
                        let (b0, b1) = (r[t - 1], r[t]);
                        if b0[2].min(b1[2]) > a[2] + 0.4 || b0[2].max(b1[2]) < a[2] - 0.4 {
                            continue;
                        }
                        let dz = b1[2] - b0[2];
                        let u = if dz.abs() > 1e-6 { 0f64.max(1f64.min((a[2] - b0[2]) / dz)) } else { 0.5 };
                        let x = b0[0] + (b1[0] - b0[0]) * u;
                        let y = b0[1] + (b1[1] - b0[1]) * u;
                        let d = hypot(x - a[0], y - a[1]);
                        if d > 2.0 && d < m {
                            m = d;
                        }
                    }
                }
                if m < 60.0 {
                    ws.push(m);
                }
                k += st;
            }
        }
        if ws.len() > 3 {
            ws.sort_by(|a, b| a.partial_cmp(b).unwrap());
            w2 = ws[ws.len() >> 1];
        }
    }
    let pi = std::f64::consts::PI;
    let (mut rev, mut turn) = (false, 0.0);
    for i in 1..sl.len() {
        let mut d = sl[i].0 - sl[i - 1].0;
        while d > pi {
            d -= 2.0 * pi;
        }
        while d < -pi {
            d += 2.0 * pi;
        }
        if d.abs() > 2.2 {
            rev = true;
        }
        turn += d;
    }
    let mode = if rev {
        "zig"
    } else if turn.abs() > 1.6 {
        "spiral"
    } else {
        "free"
    };
    let v = {
        let (mut bi, mut bd) = (0usize, 1e9f64);
        for (i, p) in e.iter().enumerate() {
            let d = hypot(p[0] - au[0], p[1] - au[1]);
            if d < bd {
                bd = d;
                bi = i;
            }
        }
        let a = e[bi.saturating_sub(2)];
        let b = e[(e.len() - 1).min(bi + 2)];
        let (mut dx, mut dy) = (b[0] - a[0], b[1] - a[1]);
        if b[2] > a[2] {
            dx = -dx;
            dy = -dy;
        }
        let l = hypot(dx, dy);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        [dx / l, dy / l]
    };
    Some(Ukur { g: if g2.is_finite() { g2 } else { g }, w: if w2.is_finite() { w2 } else { w }, mode, v })
}

/// hasil Perdalam
pub struct HasilEdit {
    /// string keluaran: (t, z, pts, flat, closed) — flat/closed hanya bermakna untuk `old`
    pub s: Vec<(String, f64, Vec<P3>, bool, bool)>,
    pub foot: Vec<Vec<[f64; 2]>>,
    pub zmin: f64,
    pub n: usize,
    pub n_baru: usize,
    pub up: usize,
    pub delta: f64,
    pub zstop: f64,
    pub ms: Option<Ukur>,
    pub mode: String,
    pub rp: (f64, f64),
    pub warn: Vec<String>,
    pub est: Est,
    /// panjang jalan baru (m)
    pub rl: f64,
    /// Push Back / Shrinkage: luas lantai baru & lama (m²)
    pub a_f: f64,
    pub a_f0: f64,
    /// Perdalam sump: catatan switchback
    pub sump_sb: String,
    /// a52: tinggi bench di bawah lantai lama yang disesuaikan supaya tepat sampai RL target
    pub h2: Option<f64>,
}

/// Jarak terjauh ujung tepi jalan bawah ke ujung tepi jalan atas di RL `z` (m), dari string (jenis, titik); None = salah satunya tidak ada.
/// 0 = jalan menyambung penuh.
pub fn celah_jalan<'b>(s: impl Iterator<Item = (&'b str, &'b [P3])>, z: f64) -> Option<f64> {
    let (mut a, mut b): (Vec<P3>, Vec<P3>) = Default::default();
    for (t, p) in s {
        let (p0, p1) = (p[0], p[p.len() - 1]);
        if (t != "road" && t != "old") || (p0[2] - p1[2]).abs() < 0.5 {
            continue;
        }
        for (u, v) in [(p0, p1), (p1, p0)] {
            if (u[2] - z).abs() < 0.05 {
                if v[2] > z { a.push(u) } else { b.push(u) }
            }
        }
    }
    let d = |p: &P3, l: &[P3]| l.iter().map(|q| hypot(p[0] - q[0], p[1] - q[1])).fold(f64::MAX, f64::min);
    (!a.is_empty() && !b.is_empty()).then(|| b.iter().map(|p| d(p, &a)).fold(0.0, f64::max))
}
/// ujung tepi satunya dari jalan lama yang ujung bawahnya `b` (jarak ± lebar jalan, RL sama)
fn ujung2(s: &[OldS], b: P3, w: f64) -> Option<[f64; 2]> {
    let mut best: Option<(f64, [f64; 2])> = None;
    for q in s.iter().filter(|q| !q.pure && !q.closed) {
        for p in &q.pts {
            let d = (hypot(p[0] - b[0], p[1] - b[1]) - w).abs();
            if (p[2] - b[2]).abs() < 0.05 && d < 0.25 * w && best.is_none_or(|x| d < x.0) {
                best = Some((d, [p[0], p[1]]));
            }
        }
    }
    best.map(|x| x.1)
}
/// ruas pertama mulai tepat dari dua ujung tepi `p` (menempel dinding) dan `q`
fn sambung(mut r: Ramp, p: Option<[f64; 2]>, q: Option<[f64; 2]>, naik: bool) -> Ramp {
    if let (Some(p), Some(q)) = (p, q) {
        if r.free {
            // jalan lurus bebas: naik = koridor dari titik tengah; turun = dibuat menempel dinding dari `p0`
            r.p0 = Some(if naik { [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0] } else { p });
        }
        r.pt = Some(p);
        r.pt2 = Some(q.to_vec());
    }
    r
}

impl<'a> Mesin<'a> {
    /// `oldSec(S,z,kind)`
    fn old_sec(&self, s: &[OldS], z: f64, toe: bool) -> Paths {
        let kl = &self.kl;
        let l: Vec<&OldS> = s.iter().filter(|q| q.flat && q.pure && q.closed && (q.z - z).abs() < 0.05).collect();
        let (mut t, mut cc): (Paths, Paths) = (Vec::new(), Vec::new());
        for q in &l {
            let p = c_clean(&kl.simplify(&vec![kl.to_c(&q.pts[..q.pts.len() - 1])]), 0.0);
            let inner = l.iter().any(|r| !std::ptr::eq(*r, *q) && r.area < q.area - 5.0 && in_poly([r.pts[0][0], r.pts[0][1]], &q.pts));
            if inner {
                t = if t.is_empty() { p } else { kl.c_union(&t, &p) };
            } else {
                cc = if cc.is_empty() { p } else { kl.c_union(&cc, &p) };
            }
        }
        if t.is_empty() {
            t = cc.clone();
        }
        if cc.is_empty() {
            cc = t.clone();
        }
        if toe { t } else { cc }
    }

    /// Sambungan jalan lama → jalan baru di RL lantai lama. `cn` = lantai lama (sudah dilebarkan), `cd` = garis dinding bawah,
    /// `b`, `b2` = ujung bawah kedua tepi jalan lama, `v` = arah turun, `w` = lebar jalan, `dl` = lebar pendorongan. Jalan atas berada di luar garis `cn`,
    /// jalan bawah di dalam garis `cd`: garis di depan ujung jalan atas digeser ke tepi luarnya, lalu kembali halus.
    /// Hasil: (cn, cd, titik awal jalan atas, titik awal jalan bawah, dinding ikut berubah).
    fn sambung_jalan(&self, cn: &Paths, cd: &Paths, b: [f64; 2], b2: Option<[f64; 2]>, v: [f64; 2], w: f64, dl: f64, bm: f64) -> Option<(Paths, Paths, [f64; 2], [f64; 2], bool)> {
        let kl = &self.kl;
        let rr = self.ring_for(cn, b)?;
        let (r, c) = (&rr.r, &rr.c);
        let pj = c[c.len() - 1];
        // titik awal jalan atas: titik garis lantai terdekat; sudut undakan (lantai sudah melebar di depan ujung jalan) didahulukan
        let mut best: Option<(f64, f64, f64, [f64; 2], [f64; 2], f64, f64)> = None;
        if let (true, Some(x)) = (dl <= 0.05, b2) {
            // dinding tetap: ujung jalan lama yang asli; tepi luar = yang lebih jauh dari dalam lantai
            let ke = |p: [f64; 2]| {
                let (s, d) = klip::ring_near(r, c, p);
                (s, if in_poly(p, r) { -d } else { d })
            };
            let (p, x) = if ke(x).1 + 0.5 < ke(b).1 { (x, b) } else { (b, x) };
            let (sx, w0) = ke(x);
            let t = super::jalan::tan_at(r, c, sx, 3.0);
            if w0 <= 0.5 {
                best = Some((0.0, if t[0] * v[0] + t[1] * v[1] >= 0.0 { 1.0 } else { -1.0 }, w0, p, x, sx, 0.0));
            }
        }
        let m = if best.is_some() { -1 } else { (dl * 1.5 + w).ceil() as i64 };
        for i in -m..=m {
            let s = rr.s + i as f64;
            let p = klip::ring_at(r, c, s).0;
            for dd in [1.0, -1.0] {
                // dd = arah turun sepanjang garis; jalan atas menyusuri arah sebaliknya
                let q = klip::ring_at(r, c, s - dd * 3.0).0;
                let l = hypot(q[0] - p[0], q[1] - p[1]);
                if l < 2.0 {
                    continue;
                }
                let u = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
                if -(u[0] * v[0] + u[1] * v[1]) < 0.7 {
                    continue;
                }
                let n = [-dd * u[1], dd * u[0]];
                let x = [p[0] + n[0] * w, p[1] + n[1] * w];
                let (sx, nd) = klip::ring_near(r, c, x);
                let w0 = if in_poly(x, r) { -nd } else { nd };
                let k = hypot(p[0] - b[0], p[1] - b[1]) + 2.0 * w0.abs();
                if best.as_ref().is_none_or(|q| k < q.0 - 1e-6) {
                    best = Some((k, dd, w0, p, x, sx, s));
                }
            }
        }
        let (_, dd, w0, p0, x, s1, _) = best?;
        let a = w0 + bm;
        let lt = (4.0 * a.abs()).max(2.0 * w).min(pj / 3.0);
        let n = (lt / 1.5).ceil() as usize;
        let (mut o1, mut o2, mut i1, mut i2) = (vec![x], vec![x], Vec::new(), Vec::new());
        for i in 0..=n {
            let s = s1 + dd * lt * i as f64 / n as f64;
            let p = klip::ring_at(r, c, s).0;
            let t = super::jalan::tan_at(r, c, s, 3.0);
            let nn = [t[1], -t[0]];
            let k = -bm + a * (1.0 + crate::jsmath::cos(std::f64::consts::PI * i as f64 / n as f64)) / 2.0;
            let g = |d: f64| [p[0] + nn[0] * d, p[1] + nn[1] * d];
            if i > 0 {
                o1.push(g(k.max(0.0)));
                o2.push(g(k));
            }
            i1.push(g(-2.0));
            i2.push(g(-bm - 2.0));
        }
        let pita = |mut o: Vec<[f64; 2]>, i: Vec<[f64; 2]>| {
            o.extend(i.into_iter().rev());
            kl.simplify(&vec![kl.to_c(&o)])
        };
        let ubah = w0 > 0.5;
        let cn2 = if ubah { kl.c_union(cn, &pita(o1, i1)) } else { cn.clone() };
        let cd2 = kl.c_union(cd, &pita(o2, i2));
        Some((cn2, cd2, p0, x, ubah))
    }

    /// `runDeepen(f, zt)`; `sz` = poligon sump (`ED.dzone`), `edzr` = jalan ke sump, `edzf` = lantai minimum sump
    pub(crate) fn run_deepen(&self, s: &[OldS], zref: f64, zt: f64, sz: Option<&Paths>, edzr: bool, edzf: f64) -> Result<HasilEdit, String> {
        let kl = &self.kl;
        let (z, fl) = ed_floor(s).ok_or("Lantai pit tidak ditemukan (string datar tertutup terendah).")?;
        if !zt.is_finite() || zt >= z - 0.5 {
            return Err(format!("RL lantai baru harus lebih rendah dari RL {}.", klip::f1(z)));
        }
        let h2 = self.bagi_rata(z, zt);
        self.h_bawah.set(h2.map(|h| (z, h)));
        let mut c: Paths = Vec::new();
        for &i in &fl {
            let q = &s[i];
            let p = c_clean(&kl.simplify(&vec![kl.to_c(&q.pts[..q.pts.len() - 1])]), 0.0);
            c = if c.is_empty() { p } else { kl.c_union(&c, &p) };
        }
        // sump: perdalam hanya di dalam poligon; lantai lama tetap, tanpa pushback
        if let Some(sz) = sz {
            c = kl.c_inter(&c, sz).into_iter().filter(|r| c_area(r).abs() > 1.0).collect();
            if c.is_empty() {
                return Err(format!("Poligon sump tidak memotong lantai RL {}.", klip::f1(z)));
            }
        }
        self.az_pasang(&c);
        let p0 = self.prm_at(z - 0.01);
        let (a0, bm0) = self.az_maks(z - 0.01, &p0);
        let n = ((z - zt) / p0.h - 1e-6).ceil();
        let f = self.pn_f();
        let rpw = self.ramp_wg().0;
        let want_r = sz.is_none() || edzr;
        // lantai lama tepat di RL berm (irama berm pit lama): sisakan berm di sana, dinding baru tidak menyambung ke dinding lama
        let b0 = sz.is_none() && self.is_berm(z, zref, &self.p_b(&p0, z));
        let need = f + 2.0 * n * a0 + if want_r { rpw } else { 0.0 } + (n / 1f64.max(p0.n)).floor() * 2.0 * bm0 + if b0 { 2.0 * bm0 } else { 0.0 };
        let wd = kl.c_width(&c);
        let delta = if sz.is_some() { 0.0 } else { 0f64.max((need - wd) / 2.0) };
        let cn: Paths = if delta > 0.05 { kl.c_off(&c, delta) } else { c.clone() };
        let cn_p: Poli = Rc::new(cn.clone());
        let cd_p: Poli = if b0 { self.off_s(&cn_p, -1.0, z, false, &p0) } else { cn_p.clone() };
        let mut up_b: Vec<BenchK> = Vec::new();
        let mut zstop = z;
        // ujung bawah jalan lama
        let mut best: Option<P3> = None;
        for q in s {
            if q.pure || q.closed {
                continue;
            }
            for p in &q.pts {
                if (p[2] - z).abs() < 2.0 && best.is_none_or(|b| p[2] < b[2]) {
                    best = Some(*p);
                }
            }
        }
        let (mut w, mut g) = self.ramp_wg();
        let mut mode: Option<&'static str> = None;
        let mut v: Option<[f64; 2]> = None;
        let mut ms = None;
        if let Some(b) = best {
            ms = ramp_measure(s, z + 80.0, [b[0], b[1]]);
            if let Some(m) = &ms {
                if m.g.is_finite() && m.g > 0.02 && m.g < 0.3 {
                    g = m.g;
                }
                if m.w.is_finite() && m.w > 4.0 && m.w < 40.0 {
                    w = m.w;
                }
                mode = Some(m.mode);
                v = Some(m.v);
            }
        }
        self.rp_o.set(Some((w, g)));
        *self.mode_o.borrow_mut() = Some(mode.unwrap_or(self.k.rpat.as_str()).to_string());
        // jalan lama dan jalan baru bertemu di RL lantai lama
        let sb = match (sz, best, v) {
            (None, Some(b), Some(vv)) => self.sambung_jalan(&cn, &cd_p, [b[0], b[1]], ujung2(s, b, w), vv, w, delta, if b0 { p0.b } else { 0.0 }),
            _ => None,
        };
        let naik = delta > 0.05 || sb.as_ref().is_some_and(|q| q.4);
        let (cn, cn_p, cd_p, p_atas, p_bawah) = match sb {
            Some((a, b, p, q, _)) => (a.clone(), Rc::new(a) as Poli, Rc::new(b) as Poli, Some(p), Some(q)),
            None => (cn, cn_p, cd_p, None, None),
        };
        let (p_atas, p_bawah) = match (p_atas, p_bawah, v) {
            (Some(p), Some(q), Some(vv)) if naik && mode == Some("free") => {
                // muka ujung jalan lurus tegak lurus arahnya
                let c = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
                let sg = if (p[0] - q[0]) * vv[1] - (p[1] - q[1]) * vv[0] >= 0.0 { w / 2.0 } else { -w / 2.0 };
                (Some([c[0] + vv[1] * sg, c[1] - vv[0] * sg]), Some([c[0] - vv[1] * sg, c[1] + vv[0] * sg]))
            }
            _ => (p_atas, p_bawah),
        };
        let mk = |c: &Paths, pt: [f64; 2], vv: [f64; 2], zs: f64| -> Ramp {
            let (p, d) = self.dir_from_vec(c, pt, vv);
            let mut r = Ramp::baru("A");
            r.ai = 0;
            r.pt = Some(p);
            r.strike = Some(vv);
            r.dir = d;
            r.sb_end = false;
            r.on = true;
            r.first = Some(false);
            if mode == Some("free") {
                r.free = true;
                r.p0 = Some(p);
                r.v = Some(vv);
                r.zs = zs;
            }
            r
        };
        let hasil = (|| -> Result<HasilEdit, String> {
            if naik {
                let mut st = St { up: true, p: cn_p.clone(), z, k: None, fc: None, pend: Default::default() };
                let mut rr: Vec<Ramp> = match (best, v) {
                    (Some(b), Some(vv)) => vec![sambung(mk(&cn, p_atas.unwrap_or([b[0], b[1]]), [-vv[0], -vv[1]], z), p_atas, p_bawah, true)],
                    _ => Vec::new(),
                };
                let o = OpsiBs { zref, zmax: f64::NAN, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
                for _ in 0..120 {
                    let r = self.bench_step_j(&st, &rr, &o)?;
                    if r.stop.is_some() {
                        break;
                    }
                    let Some(mut bench) = r.bench else { break };
                    let zc = bench.zc;
                    let oc = self.old_sec(s, zc, false);
                    let cr: Paths = if !oc.is_empty() { kl.c_union(&bench.crest, &oc) } else { (*bench.crest).clone() };
                    let a0: f64 = cr.iter().map(|q| c_area(q).abs()).sum();
                    let a1: f64 = oc.iter().map(|q| c_area(q).abs()).sum();
                    bench.crest = Rc::new(cr.clone());
                    up_b.push(bench);
                    zstop = zc;
                    if !oc.is_empty() && a0 - a1 < 3.0 {
                        break;
                    }
                    if oc.is_empty() && self.crest_out(&cr, zc) {
                        break;
                    }
                    let ot = self.old_sec(s, zc, true);
                    let Some(nx) = r.next else { break };
                    let mut nt: Paths = (*nx.p).clone();
                    if !ot.is_empty() {
                        nt = kl.c_union(&nt, &ot);
                    }
                    st = St { up: true, p: Rc::new(nt), z: zc, k: None, fc: None, pend: Default::default() };
                    rr = r.ramps;
                }
            }
            let mut ramps: Vec<Ramp> = match (want_r, best, v) {
                (true, Some(b), Some(vv)) => vec![sambung(mk(&cd_p, p_bawah.unwrap_or([b[0], b[1]]), vv, z), p_bawah, p_atas, false)],
                _ => Vec::new(),
            };
            if let (Some(_), true, Some(b)) = (sz, want_r, best) {
                let rings: Vec<Vec<[f64; 2]>> = c.iter().map(|r| kl.ring_of(r)).collect();
                if !rings.iter().any(|r| in_poly([b[0], b[1]], r)) {
                    // jalan sump mulai dari titik dinding sump terdekat ke ujung jalan lama
                    let mut q: Option<[f64; 2]> = None;
                    let mut dq = 1e18;
                    for r in &rings {
                        for p in r {
                            let d = hypot(p[0] - b[0], p[1] - b[1]);
                            if d < dq {
                                dq = d;
                                q = Some(*p);
                            }
                        }
                    }
                    if let Some(q) = q {
                        let r0 = &rings[0];
                        let n = r0.len() as f64;
                        let cx = r0.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
                        ramps = vec![mk(&cn, q, [cx[0] - q[0], cx[1] - q[1]], z)];
                    }
                }
            }
            let mut mode_s: String = mode.unwrap_or(self.k.rpat.as_str()).to_string();
            if sz.is_some() && !ramps.is_empty() {
                // jalan sump mengitari dinding sump (spiral)
                mode_s = "spiral".into();
                let d0 = Ramp::baru("A");
                ramps[0].free = false;
                ramps[0].p0 = None;
                ramps[0].v = None;
                ramps[0].zs = d0.zs;
            }
            let o = OpsiBs { zref, zmax: f64::NAN, zmin: zt, clamp: None, inward: false, no_k: false, fin: None, proj: None };
            // roundRoad: meneruskan jalan lama → bentuk tikungan bulat (RDTMP) tanpa pembanding a92
            let gd = |m: &str, rr: Vec<Ramp>| {
                *self.mode_o.borrow_mut() = Some(m.to_string());
                if sz.is_some() {
                    self.f_o.set(Some((edzf, 0.0)));
                }
                let k0 = self.rdtmp.get();
                self.rdtmp.set(true);
                let d = self.gen_down_dn(cd_p.clone(), z, rr, &o, &mut |_, _, _| {});
                self.rdtmp.set(k0);
                self.f_o.set(None);
                d
            };
            let mut d = gd(&mode_s, ramps.clone())?;
            let mut sump_sb = String::new();
            if sz.is_some() && !ramps.is_empty() && mode_s == "spiral" {
                // spiral mentok → coba switchback, ambil yang lebih dalam
                let ok = |b: &[BenchK]| -> (f64, bool) {
                    if b.is_empty() {
                        return (1e9, false);
                    }
                    let zf = b.iter().map(|x| x.zt).fold(f64::INFINITY, f64::min);
                    let zr = b.iter().filter(|x| !x.roads.is_empty()).map(|x| x.zt).fold(f64::INFINITY, f64::min);
                    (zf, zr.is_finite() && zr <= zf + 0.1)
                };
                let a = ok(&d.b);
                if a.0 > zt + 0.01 || !a.1 {
                    let mut r1 = ramps[0].clone();
                    r1.sb_end = false;
                    if let Ok(d2) = gd("zig", vec![r1]) {
                        let bb = ok(&d2.b);
                        if bb.0 < a.0 - 0.01 || ((bb.0 - a.0).abs() < 0.01 && bb.1 && !a.1) {
                            d = d2;
                            mode_s = "zig".into();
                            sump_sb = format!("Jalan sump mengitari dinding tidak muat sampai RL {} — dipakai switchback (menyusuri dinding lalu berbalik). ", klip::f1(zt));
                        }
                    }
                }
            }
            let mut b: Vec<BenchK> = d.b.clone();
            b.reverse();
            if b.is_empty() {
                return Err(d.warn.first().cloned().unwrap_or_else(|| "tidak ada bench yang bisa dibuat".into()));
            }
            let floors: Vec<Lantai> = d.floor.iter().map(|(z, p)| Lantai { z: *z, p: p.clone() }).collect();
            let mut ns: Vec<StrK> = string::bench_strings(self, &mut b, &floors);
            if !up_b.is_empty() {
                let us = string::bench_strings(self, &mut up_b, &[]);
                ns.extend(us.into_iter().filter(|q| b0 || !(q.t == "toe" && (q.z - z).abs() < 0.01)));
            } else if b0 {
                // lantai lama menjadi kaki dinding lama (tepi luar berm)
                for q in cn.iter() {
                    let mut r: Vec<P3> = kl.ring_of(q).iter().map(|p| [p[0], p[1], z]).collect();
                    r.push(r[0]);
                    ns.push(StrK::new("toe", z, r));
                }
            }
            // string lama: buang lantai lama & string datar di zona pushback; jalan lama di zona pushback dipotong
            let mut keep: Vec<StrK> = Vec::new();
            for (i, q) in s.iter().enumerate() {
                if fl.contains(&i) && sz.is_none() {
                    continue;
                }
                if q.flat && q.pure {
                    if !up_b.is_empty() && q.z < zstop - 0.05 {
                        continue;
                    }
                    if !up_b.is_empty() && (q.z - zstop).abs() < 0.05 {
                        let crs = &up_b[up_b.len() - 1].crest;
                        let inside = q.pts.iter().all(|p| crs.iter().any(|r| in_poly([p[0], p[1]], &kl.ring_of(r))));
                        if inside && q.area < 1e9 {
                            continue;
                        }
                    }
                    keep.push(old_k(q));
                } else if !up_b.is_empty() {
                    for p in cut_below(&q.pts, zstop) {
                        let mut k = StrK::new("old", q.z, p);
                        k.old_flat = Some(false);
                        k.old_closed = false;
                        keep.push(k);
                    }
                } else {
                    keep.push(old_k(q));
                }
            }
            let mut all = keep;
            all.extend(ns.iter().cloned());
            let fs: Vec<StrK> = all.iter().filter(|q| q.t != "old" || q.old_closed).cloned().collect();
            let foot = self.foot_of_old(&fs)?;
            let mut zmin = 1e9f64;
            for q in &ns {
                for p in &q.pts {
                    zmin = zmin.min(p[2]);
                }
            }
            let mut rl = 0.0;
            for bb in &b {
                for r in &bb.roads {
                    for i in 1..r.inn.len() {
                        rl += hypot(r.inn[i][0] - r.inn[i - 1][0], r.inn[i][1] - r.inn[i - 1][1]);
                    }
                }
            }
            Ok(HasilEdit {
                h2,
                s: all.iter().map(|q| (q.t.to_string(), q.z, q.pts.clone(), q.old_flat == Some(true), q.old_closed)).collect(),
                foot,
                zmin,
                n: b.len() + up_b.len(),
                n_baru: b.len(),
                up: up_b.len(),
                delta,
                zstop,
                ms: ms.clone(),
                mode: if mode.is_some() || sz.is_some() { mode_s.clone() } else { String::new() },
                rp: (w, g),
                warn: d.warn.clone(),
                est: est_old(s),
                rl,
                a_f: 0.0,
                a_f0: 0.0,
                sump_sb,
            })
        })();
        self.rp_o.set(None);
        *self.mode_o.borrow_mut() = None;
        hasil
    }
}

fn old_k(q: &OldS) -> StrK {
    let mut k = StrK::new("old", q.z, q.pts.clone());
    k.old_flat = Some(q.flat);
    k.old_closed = q.closed;
    k
}

/// Perdalam pit lama `l` (string 3D) sampai RL `zt`, parameter & topografi dari project `pj`.
pub fn perdalam(pj: &serde_json::Value, l: &[Vec<P3>], zt: f64) -> Result<HasilEdit, String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let s = m.old_s(l);
    let est = est_old(&s);
    m.berm0.set(!est.berms.is_empty());
    m.run_deepen(&s, est.zref, zt, None, false, 0.0)
}

/// Perdalam hanya di dalam poligon sump `zona` (cincin dunia): lantai lama tetap, tanpa pushback; `jalan` = jalan ke sump,
/// `lantai_min` = lebar lantai minimum sump (FA 0).
pub fn perdalam_sump(pj: &serde_json::Value, l: &[Vec<P3>], zt: f64, zona: &[Vec<[f64; 2]>], jalan: bool, lantai_min: f64) -> Result<HasilEdit, String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let s = m.old_s(l);
    let est = est_old(&s);
    m.berm0.set(!est.berms.is_empty());
    let sz: Paths = zona.iter().map(|r| m.kl.to_c(r)).collect();
    m.run_deepen(&s, est.zref, zt, Some(&sz), jalan, lantai_min)
}

/// Uji paritas: S (oldS) dan estOld dari L.
pub fn uji_old(pj: &serde_json::Value, l: &[Vec<P3>]) -> Result<(Vec<(f64, bool, bool, bool, f64, Vec<P3>)>, Est), String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let s = Mesin::new(&k, &op).old_s(l);
    let e = est_old(&s);
    Ok((s.into_iter().map(|q| (q.z, q.flat, q.pure, q.closed, q.area, q.pts)).collect(), e))
}

/// Uji paritas: `ktFootRings(oldS(l))`.
pub fn uji_foot_rings(pj: &serde_json::Value, l: &[Vec<P3>]) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let s = m.old_s(l);
    let tb: Vec<(f64, &[P3])> = s.iter().filter(|q| q.flat).map(|q| (q.z, &q.pts[..])).collect();
    Ok(super::kt::kt_foot_rings(&tb, &|e, n| m.topo_z(e, n)))
}

/// Uji paritas: rampMeasure di ujung bawah jalan lama dekat lantai.
pub fn uji_ukur(l: &[Vec<P3>]) -> Option<Ukur> {
    let s = old_s(l);
    let (z, _) = ed_floor(&s)?;
    let mut best: Option<P3> = None;
    for q in &s {
        if q.pure || q.closed {
            continue;
        }
        for p in &q.pts {
            if (p[2] - z).abs() < 2.0 && best.is_none_or(|b| p[2] < b[2]) {
                best = Some(*p);
            }
        }
    }
    let b = best?;
    ramp_measure(&s, z + 80.0, [b[0], b[1]])
}


impl<'a> Mesin<'a> {
    /// `footOf(S)` a5 lengkap untuk string `old`: cincin tertutup crest/toe/floor/old, ktFootRings (a92; belum diport → galat
    /// bila ada kandidatnya), koridor 6 m tepi jalan lama terbuka + potongan berbentuk U (≤ 25 m antar ujung)
    pub(crate) fn foot_of_old(&self, s: &[StrK]) -> Result<Vec<Vec<[f64; 2]>>, String> {
        let kl = &self.kl;
        let mut u: Paths = Vec::new();
        for q in s {
            if !matches!(q.t, "crest" | "toe" | "floor" | "old") || q.pts.len() < 4 {
                continue;
            }
            let (a, b) = (q.pts[0], q.pts[q.pts.len() - 1]);
            if hypot(a[0] - b[0], a[1] - b[1]) > 0.5 {
                continue;
            }
            let c = vec![kl.to_c(&q.pts)];
            u = if !u.is_empty() { kl.c_union(&u, &c) } else { c_clean(&kl.simplify(&c), 0.0) };
        }
        let tb: Vec<(f64, &[P3])> = s.iter().filter(|q| q.t == "old" && q.old_flat == Some(true)).map(|q| (q.z, &q.pts[..])).collect();
        u = self.foot_terbuka(u, &tb);
        if !u.is_empty() {
            for q in s {
                if q.t != "old" || q.old_flat != Some(false) || q.pts.len() < 2 {
                    continue;
                }
                let (a, b) = (q.pts[0], q.pts[q.pts.len() - 1]);
                let d = hypot(a[0] - b[0], a[1] - b[1]);
                if d <= 0.5 {
                    continue;
                }
                let p2: Vec<[f64; 2]> = q.pts.iter().map(|p| [p[0], p[1]]).collect();
                let k0 = kl.cor.get();
                kl.cor.set(klip::Sudut::Miter);
                let qq = kl.c_line_buf(&p2, 6.0);
                kl.cor.set(k0);
                if !qq.is_empty() {
                    u = kl.c_union(&u, &qq);
                }
                if q.pts.len() >= 4 && d <= 25.0 {
                    let p2c = c_clean(&kl.simplify(&vec![kl.to_c(&p2)]), 20.0);
                    if !p2c.is_empty() {
                        u = kl.c_union(&u, &p2c);
                    }
                }
            }
        }
        Ok(u.iter().map(|r| kl.ring_of(r)).collect())
    }
}


/// titik potong jalan lama dengan RL `z` (`autoRamp` / `edRoadBelow`): kandidat (titik, arah turun, indeks string)
fn potong_jalan(s: &[OldS], sel: usize, z: f64, no_flat: bool) -> Vec<([f64; 2], [f64; 2], usize)> {
    let mut cand = Vec::new();
    for (j, q) in s.iter().enumerate() {
        if j == sel || q.pure || (no_flat && q.flat) {
            continue;
        }
        for i in 1..q.pts.len() {
            let (a, b) = (q.pts[i - 1], q.pts[i]);
            if (a[2] - z) * (b[2] - z) <= 0.0 && a[2] != b[2] {
                let t = (z - a[2]) / (b[2] - a[2]);
                let (lo, hi) = if a[2] < b[2] { (a, b) } else { (b, a) };
                cand.push(([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], [lo[0] - hi[0], lo[1] - hi[1]], j));
            }
        }
    }
    cand
}

/// cincin CCW dari string tertutup (tanpa titik penutup) + kumulatif panjang
fn cincin_ccw(pts: &[P3]) -> (Vec<[f64; 2]>, Vec<f64>) {
    let mut r: Vec<[f64; 2]> = pts[..pts.len() - 1].iter().map(|p| [p[0], p[1]]).collect();
    let mut ar = 0.0;
    for i in 0..r.len() {
        let (p, q) = (r[i], r[(i + 1) % r.len()]);
        ar += p[0] * q[1] - q[0] * p[1];
    }
    if ar < 0.0 {
        r.reverse();
    }
    let c = ring_cum(&r);
    (r, c)
}

fn pasangan(cand: &[([f64; 2], [f64; 2], usize)]) -> [f64; 2] {
    let k0 = &cand[0];
    let mut k1 = k0;
    for q in &cand[1..] {
        let d = hypot(q.0[0] - k0.0[0], q.0[1] - k0.0[1]);
        if q.2 != k0.2 && d > 2.0 && d < 40.0 {
            k1 = q;
            break;
        }
    }
    [(k0.0[0] + k1.0[0]) / 2.0, (k0.0[1] + k1.0[1]) / 2.0]
}

fn arah(r: &[[f64; 2]], c: &[f64], p: [f64; 2], dn: [f64; 2]) -> f64 {
    let (s, _) = ring_near(r, c, p);
    let (_, n, _) = klip::ring_at(r, c, s);
    let tg = [-n[1], n[0]];
    if tg[0] * dn[0] + tg[1] * dn[1] >= 0.0 { 1.0 } else { -1.0 }
}

/// `autoRamp(sel)`: jalan lama memotong RL string terpilih → (titik, dir)
pub(crate) fn auto_ramp(s: &[OldS], sel: usize, pts: &[P3]) -> Option<([f64; 2], f64)> {
    let z = s[sel].z;
    let mut cand = potong_jalan(s, sel, z, false);
    if cand.is_empty() {
        return None;
    }
    let (r, c) = cincin_ccw(pts);
    cand.sort_by(|a, b| ring_near(&r, &c, a.0).1.partial_cmp(&ring_near(&r, &c, b.0).1).unwrap_or(std::cmp::Ordering::Equal));
    let p = pasangan(&cand);
    if ring_near(&r, &c, p).1 > 30.0 {
        return None;
    }
    Some((p, arah(&r, &c, p, cand[0].1)))
}

/// `edRoadBelow(sel)`: jalan lama yang mulai di bawah string terpilih → (titik, dir, RL awal)
pub(crate) fn ed_road_below(s: &[OldS], sel: usize, z: f64, pts: &[P3]) -> Option<([f64; 2], f64, f64)> {
    let mut zt = -1e9f64;
    for (j, q) in s.iter().enumerate() {
        if j == sel || q.pure || q.flat {
            continue;
        }
        let (mut a, mut b) = (1e9f64, -1e9f64);
        for p in &q.pts {
            a = a.min(p[2]);
            b = b.max(p[2]);
        }
        if b - a < 1.0 {
            continue;
        }
        for p in &q.pts {
            if p[2] < z - 0.2 && p[2] > zt {
                zt = p[2];
            }
        }
    }
    if zt < -1e8 {
        return None;
    }
    let cand = potong_jalan(s, sel, zt - 0.4, true);
    if cand.is_empty() {
        return None;
    }
    let (r, c) = cincin_ccw(pts);
    let p = pasangan(&cand);
    Some((p, arah(&r, &c, p, cand[0].1), zt))
}

/// pilihan jalan `runEdit`: `auto` = autoRamp saat string dipilih, `er_on` (#erOn), `keep` (#ekeep), `adp` (#eadp)
#[derive(Clone, Copy, Default)]
pub struct JalanEd {
    pub auto: Option<([f64; 2], f64)>,
    pub er_on: bool,
    pub keep: bool,
    pub adp: bool,
}

/// hasil `runEdit` (bentuk ulang bench di bawah string terpilih)
pub struct HasilBentuk {
    /// (t, z, pts, flat, closed) seperti `HasilEdit.s`
    pub s: Vec<(String, f64, Vec<P3>, bool, bool)>,
    pub foot: Vec<Vec<[f64; 2]>>,
    pub zmin: f64,
    /// jumlah bench baru (bawah + atas)
    pub n: usize,
    pub up: usize,
    pub warn: Vec<String>,
}

impl<'a> Mesin<'a> {
    /// `runEdit()` tanpa jalan (erOn mati, tidak ada jalan lama di bawah string): `sel` = indeks string datar tertutup di `s`,
    /// `pts` = titik baru string itu (`orig` = titik asal), `toe` = jenis string (ety), `eup` = bench di atas ikut dibangun ulang.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn run_edit(&self, s: &[OldS], sel: usize, pts: &[P3], orig: &[P3], toe: bool, eup: bool, zref: f64, ed_zmin: f64, j: &JalanEd) -> Result<HasilBentuk, String> {
        let kl = &self.kl;
        let ss = &s[sel];
        if !ss.closed || !ss.flat {
            return Err("String terpilih adalah string terbuka/jalan — hanya bisa diedit bebas. Pilih string bench tertutup untuk membentuk ulang bench di bawahnya.".into());
        }
        let z = ss.z;
        let p = self.prm_at(z - 0.01);
        let u = &pts[..pts.len() - 1];
        let c0 = || c_clean(&kl.simplify(&vec![kl.to_c(u)]), 0.0);
        let mut c = c0();
        self.az_pasang(&c);
        if toe {
            c = kl.c_off(&c, -p.b);
        }
        if c.is_empty() {
            return Err("string terlalu kecil".into());
        }
        // jalan: lanjutkan jalan lama yang memotong RL ini (autoRamp) atau yang mulai di bawahnya (edRoadBelow)
        let mut start: Option<[f64; 2]> = None;
        let mut dir = self.k.rdir;
        if j.er_on {
            if let Some((p, _)) = j.auto {
                start = Some(p);
                dir = j.auto.unwrap().1;
            }
        }
        let mut low = None;
        if start.is_none() && j.keep {
            low = ed_road_below(s, sel, z, pts);
            if let Some((p, d, _)) = low {
                start = Some(p);
                dir = d;
            }
        }
        let (mut w, mut g) = self.ramp_wg();
        let mut mode: Option<&'static str> = None;
        let mut ms = None;
        if let (Some(_), Some((ap, _)), true) = (start, j.auto, j.adp) {
            ms = ramp_measure(s, z, ap);
            if let Some(m) = &ms {
                if m.g.is_finite() && m.g > 0.02 && m.g < 0.3 {
                    g = m.g;
                }
                if m.w.is_finite() && m.w > 4.0 && m.w < 40.0 {
                    w = m.w;
                }
                mode = Some(m.mode);
            }
        }
        let ramps: Vec<Ramp> = match start {
            Some(p) => {
                let mut r = Ramp::baru("A");
                r.ai = 0;
                r.pt = Some(p);
                r.strike = ms.as_ref().map(|m: &Ukur| m.v);
                r.dir = dir;
                r.sb_end = false;
                r.on = true;
                r.first = Some(false);
                if let Some((_, _, zl)) = low {
                    r.z_e = zl;
                    r.first = None;
                }
                if let (Some("free"), Some(m)) = (mode, &ms) {
                    r.free = true;
                    r.p0 = Some(p);
                    r.v = Some(m.v);
                    r.zs = z;
                }
                vec![r]
            }
            None => Vec::new(),
        };
        let o = OpsiBs { zref, zmax: f64::NAN, zmin: ed_zmin, clamp: None, inward: false, no_k: false, fin: None, proj: None };
        let k0 = self.rdtmp.get();
        self.rdtmp.set(true);
        self.rp_o.set(Some((w, g)));
        *self.mode_o.borrow_mut() = mode.map(|m| m.to_string());
        let d = self.gen_down_dn(Rc::new(c), z, ramps, &o, &mut |_, _, _| {});
        self.rdtmp.set(k0);
        self.rp_o.set(None);
        *self.mode_o.borrow_mut() = None;
        let d = d?;
        let sel_ring: Vec<[f64; 2]> = pts.iter().map(|p| [p[0], p[1]]).collect();
        let orig_ring: Vec<[f64; 2]> = orig.iter().map(|p| [p[0], p[1]]).collect();
        let mut keep: Vec<StrK> = Vec::new();
        let mut ups: Vec<StrK> = Vec::new();
        let mut bup: Vec<BenchK> = Vec::new();
        if eup {
            let pu = self.prm_at(z + 0.01);
            let mut t0: Poli = Rc::new(c0());
            if !toe && self.is_berm(z, zref, &self.p_b(&pu, z)) {
                t0 = self.off_s(&t0, 1.0, z, false, &pu);
            }
            let mut ztop = -1e9f64;
            for q in s {
                if q.flat {
                    ztop = ztop.max(q.z);
                }
            }
            let ou = OpsiBs { zref, zmax: ztop, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
            let (u, _) = self.gen_up_a92(t0, z, Vec::new(), &ou, &mut |_, _, _| {})?;
            bup = u.b;
            ups = string::bench_strings(self, &mut bup, &[]).into_iter().filter(|q| !(q.t == "toe" && (q.z - z).abs() < 0.01)).collect();
        }
        let frac_in = |q: &[P3], rings: &[Vec<[f64; 2]>]| {
            let n = q.iter().filter(|p| rings.iter().any(|r| in_poly([p[0], p[1]], r))).count();
            n as f64 / (q.len().max(1)) as f64
        };
        let mut sel_r = vec![sel_ring.clone(), orig_ring.clone()];
        for r in kl.c_off(&c0(), 8.0) {
            if c_area(&r) > 0.0 {
                sel_r.push(kl.ring_of(&r));
            }
        }
        let rings_of = |q: &Paths| -> Vec<Vec<[f64; 2]>> { q.iter().filter(|r| c_area(r) > 0.0).map(|r| kl.ring_of(r)).collect() };
        let up_at = |zz: f64| -> Option<Vec<Vec<[f64; 2]>>> {
            let b = bup.iter().find(|b| (b.zc - zz).abs() < 0.05).or_else(|| bup.iter().find(|b| (b.zt - zz).abs() < 0.05))?;
            Some(if (b.zc - zz).abs() < 0.05 { rings_of(&b.crest) } else { rings_of(&b.toe) })
        };
        let up_top: Vec<Vec<[f64; 2]>> = bup.last().map(|b| rings_of(&b.crest)).unwrap_or_default();
        if eup && !toe {
            keep.push(StrK::new("crest", z, pts.to_vec()));
        }
        for (j, q) in s.iter().enumerate() {
            if j == sel {
                if toe {
                    keep.push(StrK::new("toe", z, pts.to_vec()));
                }
                continue;
            }
            if q.flat {
                if q.z > z + 0.2 {
                    if !eup {
                        keep.push(old_k(q));
                    } else {
                        let r = up_at(q.z);
                        if r.is_none_or(|r| frac_in(&q.pts, &r) < 0.5) {
                            keep.push(old_k(q));
                        }
                    }
                } else if (q.z - z).abs() <= 0.2 {
                    let f = [q.pts[0][0], q.pts[0][1]];
                    if !(in_poly(f, &sel_ring) || in_poly(f, &orig_ring)) || q.area > ss.area + 20.0 {
                        keep.push(old_k(q));
                    }
                } else if frac_in(&q.pts, &sel_r) < 0.5 {
                    keep.push(old_k(q));
                }
                continue;
            }
            let (mut zmn, mut zmx) = (1e9f64, -1e9f64);
            for p in &q.pts {
                zmn = zmn.min(p[2]);
                zmx = zmx.max(p[2]);
            }
            let in_top = !up_top.is_empty() && frac_in(&q.pts, &up_top) > 0.5;
            let in_sel = frac_in(&q.pts, &sel_r) > 0.0 || in_top;
            if !in_sel {
                keep.push(old_k(q));
                continue;
            }
            if eup && zmn > z - 0.05 && in_top {
                continue;
            }
            if eup && zmx > z + 0.05 && in_top {
                continue;
            }
            for pp in cut_below(&q.pts, z) {
                let mut k = StrK::new("old", q.z, pp);
                k.old_flat = Some(false);
                k.old_closed = false;
                keep.push(k);
            }
        }
        let mut b: Vec<BenchK> = d.b.clone();
        b.reverse();
        let floors: Vec<Lantai> = d.floor.iter().map(|(z, p)| Lantai { z: *z, p: p.clone() }).collect();
        let mut ns: Vec<StrK> = string::bench_strings(self, &mut b, &floors);
        ns.extend(ups);
        let mut all = keep;
        all.extend(ns.iter().cloned());
        let fs: Vec<StrK> = all.iter().filter(|q| q.t != "old" || q.old_closed).cloned().collect();
        let foot = self.foot_of_old(&fs)?;
        let mut zmin = 1e9f64;
        for q in &ns {
            for p in &q.pts {
                zmin = zmin.min(p[2]);
            }
        }
        Ok(HasilBentuk {
            s: all.iter().map(|q| (q.t.to_string(), q.z, q.pts.clone(), q.old_flat == Some(true), q.old_closed)).collect(),
            foot,
            zmin: zmin.min(z),
            n: b.len() + bup.len(),
            up: bup.len(),
            warn: d.warn,
        })
    }
}

/// Bentuk ulang bench di bawah string datar tertutup `sel` dari pit lama `l` (runEdit tanpa jalan).
#[allow(clippy::too_many_arguments)]
pub fn bentuk_ulang(pj: &serde_json::Value, l: &[Vec<P3>], sel: usize, pts: &[P3], toe: bool, eup: bool, keep: bool, adp: bool) -> Result<HasilBentuk, String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let s = m.old_s(l);
    let est = est_old(&s);
    m.berm0.set(!est.berms.is_empty());
    let orig = s.get(sel).ok_or("indeks string di luar jangkauan")?.pts.clone();
    let mut zmin = 1e9f64;
    for q in &s {
        for p in &q.pts {
            zmin = zmin.min(p[2]);
        }
    }
    let au = auto_ramp(&s, sel, &orig);
    let j = JalanEd { auto: au, er_on: au.is_some(), keep, adp };
    m.run_edit(&s, sel, pts, &orig, toe, eup, est.zref, zmin, &j)
}

/// Daftar string datar tertutup pit lama untuk dipilih (indeks, RL, luas, jenis toe menurut aturan `edClick`).
pub fn daftar_bench(l: &[Vec<P3>]) -> Vec<(usize, f64, f64, bool)> {
    let s = old_s(l);
    let mut v: Vec<(usize, f64, f64, bool)> = (0..s.len())
        .filter(|&i| s[i].flat && s[i].closed)
        .map(|i| {
            let q = &s[i];
            let toe = s.iter().enumerate().any(|(j, r)| j != i && r.flat && r.closed && (r.z - q.z).abs() < 0.2 && r.area < q.area - 20.0);
            (i, q.z, q.area, toe)
        })
        .collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(b.2.partial_cmp(&a.2).unwrap()));
    v
}

/// Bentuk ulang dengan string terpilih digeser horizontal sejauh `d` m (+ keluar, − ke dalam) — padanan menyeret titik.
pub fn bentuk_ulang_geser(pj: &serde_json::Value, l: &[Vec<P3>], sel: usize, d: f64, toe: bool, eup: bool) -> Result<HasilBentuk, String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let s = m.old_s(l);
    let q = s.get(sel).ok_or("indeks string di luar jangkauan")?;
    let kl = &m.kl;
    let c = kl.c_off(&c_clean(&kl.simplify(&vec![kl.to_c(&q.pts[..q.pts.len() - 1])]), 0.0), d);
    let r = c.iter().max_by(|a, b| c_area(a).abs().partial_cmp(&c_area(b).abs()).unwrap()).ok_or("string hilang setelah digeser")?;
    let mut pts: Vec<P3> = kl.ring_of(r).iter().map(|p| [p[0], p[1], q.z]).collect();
    pts.push(pts[0]);
    let est = est_old(&s);
    m.berm0.set(!est.berms.is_empty());
    let zmin = s.iter().flat_map(|q| q.pts.iter()).fold(1e9f64, |a, p| a.min(p[2]));
    let au = auto_ramp(&s, sel, &q.pts);
    let j = JalanEd { auto: au, er_on: au.is_some(), keep: true, adp: true };
    m.run_edit(&s, sel, &pts, &q.pts, toe, eup, est.zref, zmin, &j)
}

/// Uji paritas: `autoRamp` string `sel` pit lama `l`.
pub fn uji_auto(l: &[Vec<P3>], sel: usize) -> Option<([f64; 2], f64)> {
    let s = old_s(l);
    auto_ramp(&s, sel, &s[sel].pts)
}

/// `belahPita(l)`: jalan yang disimpan sebagai pita tertutup (ekspor "Tutup string") dibelah kembali menjadi dua tepi jalan.
/// Dipilih pasangan sisi ujung (terendah, tertinggi) dengan lebar paling seragam; bukan pita = tidak diubah.
fn belah_pita(l: &[P3]) -> Vec<Vec<P3>> {
    let utuh = || vec![l.to_vec()];
    let Some(n) = l.len().checked_sub(1).filter(|n| *n >= 6) else { return utuh() };
    if hypot(l[0][0] - l[n][0], l[0][1] - l[n][1]) > 0.01 || (l[0][2] - l[n][2]).abs() > 0.01 {
        return utuh();
    }
    let (mut a, mut b) = (1e9f64, -1e9f64);
    let mut c = vec![0.0];
    let mut by: std::collections::HashMap<i64, usize> = Default::default();
    for i in 0..n {
        let (p, q) = (l[i], l[i + 1]);
        (a, b) = (a.min(p[2]), b.max(p[2]));
        *by.entry(super::klip::js_round(p[2] * 10.0) as i64).or_default() += 1;
        c.push(c[i] + hypot(q[0] - p[0], q[1] - p[1]));
    }
    if b - a < 2.0 || by.values().max().is_some_and(|m| 2 * m > n) {
        return utuh();
    }
    let (pj, t) = (c[n], ((b - a) / 4.0).min(3.0));
    let z = |i: usize| (l[i][2] + l[i + 1][2]) / 2.0;
    let di = |s: f64| {
        let s = s.rem_euclid(pj);
        let u = c.partition_point(|x| *x <= s).clamp(1, n) - 1;
        let d = c[u + 1] - c[u];
        let f = if d > 0.0 { (s - c[u]) / d } else { 0.0 };
        [l[u][0] + f * (l[u + 1][0] - l[u][0]), l[u][1] + f * (l[u + 1][1] - l[u][1])]
    };
    let mut best: Option<(f64, usize, usize)> = None;
    for i in (0..n).filter(|&i| z(i) < a + t) {
        for j in (0..n).filter(|&j| z(j) > b - t) {
            let na = (j + n - i) % n;
            if na < 3 || n - na < 3 {
                continue;
            }
            let (la, lb) = ((c[j] - c[i + 1]).rem_euclid(pj), (c[i] - c[j + 1]).rem_euclid(pj));
            let (mut d, mut d2) = (0.0, 0.0);
            for k in 0..=16 {
                let f = k as f64 / 16.0;
                let (p, q) = (di(c[i + 1] + la * f), di(c[i] - lb * f));
                let h = hypot(p[0] - q[0], p[1] - q[1]);
                d += h;
                d2 += h * h;
            }
            d /= 17.0;
            let s = (d2 / 17.0 - d * d).max(0.0).sqrt();
            if s < 0.3 * d && d < 40.0 && d < 1.5 * la.min(lb) && best.is_none_or(|b| s < b.0) {
                best = Some((s, i, j));
            }
        }
    }
    let Some((_, i, j)) = best else { return utuh() };
    let na = (j + n - i) % n;
    vec![(1..=na).map(|k| l[(i + k) % n]).collect(), (0..n - na).map(|k| l[(i + n - k) % n]).collect()]
}

/// Pit dari string hasil Edit titik (seperti `edLoad` + Perbarui permukaan): string `l` dibaca `oldS`, tapak `footOf`.
pub fn dari_l(pj: &serde_json::Value, l: &[Vec<P3>]) -> Result<HasilEdit, String> {
    let l = &l.iter().flat_map(|q| belah_pita(q)).collect::<Vec<_>>()[..];
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let s = m.old_s(l);
    let all: Vec<StrK> = s.iter().map(old_k).collect();
    let foot = m.foot_of_old(&all)?;
    if foot.is_empty() {
        return Err("tidak ada string tertutup (crest/toe)".into());
    }
    let zmin = l.iter().flatten().fold(1e9f64, |a, p| a.min(p[2]));
    Ok(HasilEdit {
        h2: None,
        s: all.iter().map(|q| (q.t.to_string(), q.z, q.pts.clone(), q.old_flat == Some(true), q.old_closed)).collect(),
        foot,
        zmin,
        n: 0,
        n_baru: 0,
        up: 0,
        delta: 0.0,
        zstop: zmin,
        ms: None,
        mode: String::new(),
        rp: (0.0, 0.0),
        warn: Vec::new(),
        est: est_old(&s),
        rl: 0.0,
        a_f: 0.0,
        a_f0: 0.0,
        sump_sb: String::new(),
    })
}
