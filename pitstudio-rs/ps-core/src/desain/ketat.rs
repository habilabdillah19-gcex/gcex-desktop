//! a27 tolok ukur ketat: `stCross` (silang ruas penuh beda RL > 0,5 m), `stBerm` (berm negatif > 0,3 m) dan `stWave`
//! (gelombang lama untuk jalan + tangga halus skala 0,5 m), dengan `stPieces` (bagian string di bawah topografi).
//! Dipakai skor pembungkus a92 (jalan bersudut vs bulat) dan pemeriksaan kerapian.
use super::bangkit::Mesin;
use super::halus::{densify, st_fine, wv_string_x};
use super::klip::{f1, hypot, in_poly};
use super::string::StrK;
use crate::ekspor_pit::{Lingkungan, cut_pieces};
use crate::js::r_fixed;
use indexmap::IndexMap;
use std::collections::HashSet;

type P3 = [f64; 3];

/// temuan: [x, y, z, keterangan] (x, y = `+toFixed(1)`)
#[derive(Clone, Debug, PartialEq)]
pub struct Temuan {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ket: String,
}

/// keluaran `stWave`
#[derive(Clone, Debug, PartialEq)]
pub struct Gelombang {
    pub ns: usize,
    pub ne: usize,
    pub x: Option<P3>,
}

fn potong(m: &Mesin, s: &StrK) -> Vec<Vec<P3>> {
    let tz = |x: f64, y: f64| m.topo_z(x, y);
    let lk = Lingkungan { topo_z: Some(&tz), potong: true, tutup: true, kait: !m.op.no_hook };
    let q = super::Str { t: s.t.to_string(), z: s.z, pts: s.pts.clone() };
    cut_pieces(&q, true, &lk).pcs
}

fn jenis(t: &str) -> bool {
    matches!(t, "crest" | "toe" | "floor" | "road")
}

/// `stPieces(S)` → (indeks string, potongan)
fn st_pieces(m: &Mesin, s: &[StrK]) -> Vec<(usize, Vec<P3>)> {
    let mut o = Vec::new();
    for (si, q) in s.iter().enumerate() {
        if q.pts.len() < 2 || !jenis(q.t) {
            continue;
        }
        let pcs = if m.ada_topo() { potong(m, q) } else { vec![q.pts.clone()] };
        for p in pcs {
            if p.len() >= 2 {
                o.push((si, p));
            }
        }
    }
    o
}

/// `stCross(S)`
pub(crate) fn st_cross(m: &Mesin, s: &[StrK]) -> Vec<Temuan> {
    let pc = st_pieces(m, s);
    let cs = 5.0;
    let mut g: IndexMap<(i64, i64), Vec<usize>> = IndexMap::new();
    let mut segs: Vec<(usize, usize, P3, P3)> = Vec::new();
    for (pi, (_, p)) in pc.iter().enumerate() {
        for i in 1..p.len() {
            let (a, b) = (p[i - 1], p[i]);
            if hypot(b[0] - a[0], b[1] - a[1]) < 1e-6 {
                continue;
            }
            let k = segs.len();
            segs.push((pi, i, a, b));
            let x0 = (a[0].min(b[0]) / cs).floor() as i64;
            let x1 = (a[0].max(b[0]) / cs).floor() as i64;
            let y0 = (a[1].min(b[1]) / cs).floor() as i64;
            let y1 = (a[1].max(b[1]) / cs).floor() as i64;
            for x in x0..=x1 {
                for y in y0..=y1 {
                    g.entry((x, y)).or_default().push(k);
                }
            }
        }
    }
    let f = |p: P3, q: P3, r: P3| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    let mut hits: Vec<Temuan> = Vec::new();
    for l in g.values() {
        for u in 0..l.len() {
            for v in u + 1..l.len() {
                let (ka, kb) = (l[u], l[v]);
                let kk = if ka < kb { (ka, kb) } else { (kb, ka) };
                if !seen.insert(kk) {
                    continue;
                }
                let (sa, sb) = (&segs[ka], &segs[kb]);
                if sa.0 == sb.0 && (sa.1 as i64 - sb.1 as i64).abs() <= 1 {
                    continue;
                }
                let (a, b, c, d) = (sa.2, sa.3, sb.2, sb.3);
                let (d1, d2, d3, d4) = (f(c, d, a), f(c, d, b), f(a, b, c), f(a, b, d));
                if !(d1 * d2 < 0.0 && d3 * d4 < 0.0) {
                    continue;
                }
                let t = d1 / (d1 - d2);
                let ss = d3 / (d3 - d4);
                let la = hypot(b[0] - a[0], b[1] - a[1]);
                let lc = hypot(d[0] - c[0], d[1] - c[1]);
                if (t * la < 0.05 || (1.0 - t) * la < 0.05) && (ss * lc < 0.05 || (1.0 - ss) * lc < 0.05) {
                    continue;
                }
                let za = a[2] + (b[2] - a[2]) * t;
                let zc = c[2] + (d[2] - c[2]) * ss;
                if (za - zc).abs() <= 0.5 {
                    continue;
                }
                let x = a[0] + (b[0] - a[0]) * t;
                let y = a[1] + (b[1] - a[1]) * t;
                let (ta, tb) = (s[pc[sa.0].0].t, s[pc[sb.0].0].t);
                hits.push(Temuan { x: r_fixed(x, 1), y: r_fixed(y, 1), z: r_fixed(za, 1), ket: format!("{ta}×{tb} (ketat, RL {}/{})", f1(za), f1(zc)) });
            }
        }
    }
    let mut cl: Vec<Temuan> = Vec::new();
    for h in hits {
        if !cl.iter().any(|q| hypot(q.x - h.x, q.y - h.y) < 3.0) {
            cl.push(h);
        }
    }
    cl
}

fn d_seg(p: [f64; 2], a: P3, b: P3) -> f64 {
    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
    let l = vx * vx + vy * vy;
    let t = if l != 0.0 { ((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / l } else { 0.0 };
    let t = t.min(1.0).max(0.0);
    hypot(p[0] - a[0] - t * vx, p[1] - a[1] - t * vy)
}

fn tertutup(p: &[P3]) -> bool {
    hypot(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) < 1e-6
}

/// `stBerm(S)`
pub(crate) fn st_berm(m: &Mesin, s: &[StrK]) -> Vec<Temuan> {
    let mut out: Vec<Temuan> = Vec::new();
    let mut zs: IndexMap<i64, (Vec<usize>, Vec<usize>)> = IndexMap::new();
    for (i, q) in s.iter().enumerate() {
        if q.pts.len() < 4 || (q.t != "crest" && q.t != "toe") {
            continue;
        }
        let e = zs.entry(super::klip::js_round(q.z * 10.0) as i64).or_default();
        if q.t == "crest" { e.0.push(i) } else { e.1.push(i) }
    }
    for (c, t) in zs.values() {
        let cc: Vec<&StrK> = c.iter().map(|&i| &s[i]).filter(|q| tertutup(&q.pts)).collect();
        if cc.is_empty() {
            continue;
        }
        for &ti in t {
            let tq = &s[ti];
            let pcs = if m.ada_topo() { potong(m, tq) } else { vec![tq.pts.clone()] };
            let rd: Vec<&StrK> = s.iter().filter(|r| r.t == "road" && r.pts.len() > 1 && r.pts.iter().any(|q| (q[2] - tq.z).abs() < 1.2)).collect();
            let near_road = |p: [f64; 2]| {
                for r in &rd {
                    for i in 1..r.pts.len() {
                        let (a, b) = (r.pts[i - 1], r.pts[i]);
                        if ((a[2] + b[2]) / 2.0 - tq.z).abs() > 1.2 {
                            continue;
                        }
                        if d_seg(p, a, b) < 1.0 {
                            return true;
                        }
                    }
                }
                false
            };
            for pp in &pcs {
                for p in densify(pp, 1.0) {
                    let q2 = [p[0], p[1]];
                    let mut ins = false;
                    for c in &cc {
                        if in_poly(q2, &c.pts) {
                            ins = !ins;
                        }
                    }
                    if !ins {
                        continue;
                    }
                    let mut dm = 1e9f64;
                    for c in &cc {
                        for i in 1..c.pts.len() {
                            dm = dm.min(d_seg(q2, c.pts[i - 1], c.pts[i]));
                        }
                    }
                    if dm > 0.3 && !near_road(q2) && !out.iter().any(|q| hypot(q.x - p[0], q.y - p[1]) < 3.0) {
                        out.push(Temuan { x: r_fixed(p[0], 1), y: r_fixed(p[1], 1), z: tq.z, ket: format!("toe di dalam crest (berm negatif {} m)", f1(dm)) });
                    }
                }
            }
        }
    }
    out
}

/// `stWave(S)`
pub(crate) fn st_wave(m: &Mesin, s: &[StrK]) -> Gelombang {
    let (mut ns, mut ne) = (0, 0);
    let mut x: Option<P3> = None;
    for q in s {
        if q.pts.len() < 4 || !jenis(q.t) {
            continue;
        }
        let p0 = &q.pts;
        let cl0 = tertutup(p0);
        let mut pc: Vec<(Vec<P3>, bool)> = vec![(p0.clone(), cl0)];
        if m.ada_topo() {
            let c = potong(m, q);
            if !(c.len() == 1 && c[0].len() >= p0.len() && cl0) {
                pc = c.into_iter().map(|v| (v, false)).collect();
            }
        }
        let mut n = 0;
        let mut xx: Option<P3> = None;
        for (p, closed) in &pc {
            if p.len() < 4 {
                continue;
            }
            let r1 = if q.t == "road" { wv_string_x(p, *closed) } else { (0, None) };
            let r2 = st_fine(p, *closed);
            if r1.0 > 0 {
                n += r1.0;
                xx = xx.or(r1.1);
            }
            if r2.0 > 0 {
                n += r2.0;
                xx = xx.or(r2.3);
            }
        }
        if n > 0 {
            ns += 1;
            ne += n;
            if x.is_none() {
                if let Some(v) = xx {
                    x = Some([v[0], v[1], q.z]);
                }
            }
        }
    }
    Gelombang { ns, ne, x }
}

/// `wvAll(S)` a20: string crest / toe / lantai yang bergelombang atau keriting, hanya bagian yang terlihat (di bawah topografi)
pub(crate) fn wv_all(m: &Mesin, s: &[StrK]) -> Gelombang {
    let mut g = Gelombang { ns: 0, ne: 0, x: None };
    for q in s.iter().filter(|q| q.pts.len() >= 4 && q.t != "road") {
        let cl0 = tertutup(&q.pts);
        let mut pc: Vec<(Vec<P3>, bool)> = vec![(q.pts.clone(), cl0)];
        if m.ada_topo() {
            let c = potong(m, q);
            if !(c.len() == 1 && c[0].len() >= q.pts.len() && cl0) {
                pc = c.into_iter().map(|v| (v, false)).collect();
            }
        }
        let (mut n, mut xx) = (0, None);
        for (p, closed) in &pc {
            let r = wv_string_x(p, *closed);
            if r.0 > 0 {
                n += r.0;
                xx = xx.or(r.1);
            }
        }
        if n > 0 {
            g.ns += 1;
            g.ne += n;
            g.x = g.x.or(xx);
        }
    }
    g
}

/// skor a92 `sc(r)`: stCross + stBerm + stWave.ns
pub(crate) fn skor(m: &Mesin, s: &[StrK]) -> usize {
    st_cross(m, s).len() + st_berm(m, s).len() + st_wave(m, s).ns
}
