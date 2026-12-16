//! String bench: `benchStrings` (a5:43) dengan `nestFix` (a5:20 + pembungkus a27:41; a27:49 hanya bila `__RIBSL`) dan
//! rantai pembungkusnya (a17 roadStubs → a16 strSmooth → a21 dewiggle → a26 dwFinal → a27 djFinal → a27 bermFix), serta `footOf`.
use super::bangkit::{BenchK, Lantai, Mesin, rc_eq};
use super::klip::{Sudut, c_area, c_clean, hypot};
use crate::clipper::{ClipType, Paths};
use std::rc::Rc;

/// string kerja (objek string JS): `pts0`/`sm` diisi strSmooth
#[derive(Clone, Debug)]
pub(crate) struct StrK {
    pub t: &'static str,
    pub z: f64,
    pub pts: Vec<[f64; 3]>,
    pub pts0: Option<Vec<[f64; 3]>>,
    pub sm: bool,
}

impl StrK {
    pub fn new(t: &'static str, z: f64, pts: Vec<[f64; 3]>) -> Self {
        StrK { t, z, pts, pts0: None, sm: false }
    }
}

fn ar(q: &Paths) -> f64 {
    q.iter().fold(0.0, |t, r| t + c_area(r).abs())
}

/// `nestFix(B)` (a5:20) dibungkus a27:41 (nest3). Tanpa jalan: bagian pita jalan (RIB/RIB2) tidak berbuat apa-apa.
fn nest_fix(m: &Mesin, b: &[BenchK]) -> Vec<BenchK> {
    let kl = &m.kl;
    if m.op.no_nest2 || b.is_empty() {
        // JS mengembalikan B yang sama → nest3 (bila aktif) mengubah objek aslinya; di sini salinan dipakai hanya untuk string
        let mut o = b.to_vec();
        nest3(m, &mut o);
        return o;
    }
    let mut o = b.to_vec();
    for i in (0..o.len()).rev() {
        if o[i].crest.is_empty() || o[i].toe.is_empty() {
            continue;
        }
        {
            let k0 = kl.cor.get();
            kl.cor.set(Sudut::Miter);
            let lim = kl.c_off(&o[i].crest, -0.05);
            kl.cor.set(k0);
            let t = kl.c_inter(&o[i].toe, &lim);
            if !t.is_empty() && ar(&o[i].toe) - ar(&t) > 0.05 {
                o[i].toe = Rc::new(t);
            }
        }
        if i > 0 {
            let lo = &o[i - 1];
            if !lo.crest.is_empty() && (lo.zc - o[i].zt).abs() < 1e-6 {
                let mut c = kl.c_inter(&lo.crest, &o[i].toe);
                if m.ada_topo() {
                    let ta = m.topo_above(o[i].zt);
                    let air = if !ta.is_empty() { kl.c_diff(&lo.crest, &ta) } else { (*lo.crest).clone() };
                    if !air.is_empty() {
                        c = if !c.is_empty() { kl.c_union(&c, &air) } else { air };
                    }
                }
                if !c.is_empty() && ar(&lo.crest) - ar(&c) > 0.05 {
                    o[i - 1].crest = Rc::new(c);
                }
            }
        }
    }
    // pita jalan (RIB): tanpa jalan → dilewati
    for i in 1..o.len() {
        if !rc_eq(&b[i - 1].crest, &b[i].toe) || o[i].toe.is_empty() {
            continue;
        }
        let x = o[i].toe.clone();
        o[i - 1].crest = x;
    }
    // RIB2: tanpa jalan → dilewati
    for i in 0..o.len() {
        o[i].toe0 = Some(b[i].toe.clone());
    }
    nest3(m, &mut o);
    o
}

/// a27:41 — crest bench bawah dijepit lagi ke toe bench atas (bila berkurang < 5 %)
fn nest3(m: &Mesin, o: &mut [BenchK]) {
    if m.op.no_nest3 || o.len() < 2 {
        return;
    }
    let kl = &m.kl;
    for i in 1..o.len() {
        let (b, lo) = (&o[i], &o[i - 1]);
        if b.toe.is_empty() || lo.crest.is_empty() || (lo.zc - b.zt).abs() > 1e-6 || rc_eq(&lo.crest, &b.toe) {
            continue;
        }
        let mut c = kl.c_inter(&lo.crest, &b.toe);
        if m.ada_topo() {
            let ta = m.topo_above(b.zt);
            let air = if !ta.is_empty() { kl.c_diff(&lo.crest, &ta) } else { (*lo.crest).clone() };
            if !air.is_empty() {
                c = if !c.is_empty() { kl.c_union(&c, &air) } else { air };
            }
        }
        let (a0, a1) = (ar(&lo.crest), ar(&c));
        if !c.is_empty() && a0 - a1 > 0.05 && a0 - a1 < 0.05 * a0 {
            o[i - 1].crest = Rc::new(c);
        }
    }
}

/// `benchStrings(B,floor)` lengkap dengan rantai pembungkusnya
pub(crate) fn bench_strings(m: &Mesin, b0: &[BenchK], floors: &[Lantai]) -> Vec<StrK> {
    // a17 roadStubs: tanpa jalan tidak membuang apa pun
    let mut s = bench_strings0(m, b0, floors);
    if !m.op.no_sms {
        super::halus::str_smooth(m, &mut s);
    }
    if !m.op.no_dw {
        super::halus::dewiggle(m, &mut s);
    }
    if !m.op.no_dwf {
        super::halus::dw_final(m, &mut s);
    }
    if !m.op.no_dj {
        super::halus::dj_final(m, &mut s);
    }
    if !m.op.no_bermfix {
        super::halus::berm_fix(m, &mut s);
    }
    s
}

/// `benchStrings` a5:43 (tanpa jalan)
fn bench_strings0(m: &Mesin, b0: &[BenchK], floors: &[Lantai]) -> Vec<StrK> {
    let kl = &m.kl;
    let b = nest_fix(m, b0);
    let mut s: Vec<StrK> = Vec::new();
    for i in 0..b.len() {
        let q = &b[i];
        for r in q.crest.iter() {
            s.push(StrK::new("crest", q.zc, kl.ring_pts(r, q.zc)));
        }
        let mut same = i > 0 && (b[i - 1].zc - q.zt).abs() < 1e-6 && !b[i - 1].berm && rc_eq(&b[i - 1].crest, &q.toe);
        if !same && i > 0 && !m.op.no_dedup && (b[i - 1].zc - q.zt).abs() < 1e-6 && !b[i - 1].berm && !b[i - 1].crest.is_empty() && !q.toe.is_empty() {
            let x = kl.c_bool(&b[i - 1].crest, &q.toe, ClipType::Xor);
            let (ax, a0) = (ar(&x), ar(&q.toe));
            if ax < 2f64.max(0.002 * a0) {
                same = true;
            }
        }
        let lantai = floors.iter().any(|f| (f.z - q.zt).abs() < 1e-6 && (rc_eq(&f.p, &q.toe) || q.toe0.as_ref().is_some_and(|t| rc_eq(&f.p, t))));
        if !same && !lantai {
            for r in q.toe.iter() {
                s.push(StrK::new("toe", q.zt, kl.ring_pts(r, q.zt)));
            }
        }
    }
    if !m.op.no_despike {
        for q in s.iter_mut() {
            if !matches!(q.t, "crest" | "toe" | "floor") || q.pts.len() < 5 {
                continue;
            }
            let p = &q.pts;
            let cl = hypot(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) < 1e-6;
            if !cl {
                continue;
            }
            let mut r: Vec<[f64; 3]> = p[..p.len() - 1].to_vec();
            let mut g = 0;
            while g < 400 && r.len() > 3 {
                let mut hit: Option<usize> = None;
                let n = r.len();
                for i in 0..n {
                    let (a0, b0, c0) = (r[(i + n - 1) % n], r[i], r[(i + 1) % n]);
                    let (ax, ay, bx, by) = (b0[0] - a0[0], b0[1] - a0[1], c0[0] - b0[0], c0[1] - b0[1]);
                    let (la, lb) = (hypot(ax, ay), hypot(bx, by));
                    if la < 1e-4 || lb < 1e-4 {
                        hit = Some(i);
                        break;
                    }
                    if (ax * bx + ay * by) / (la * lb) < -0.97 {
                        let w = (ax * by - ay * bx).abs() / la.max(lb);
                        if w < 0.3 {
                            hit = Some(i);
                            break;
                        }
                    }
                }
                let Some(h) = hit else { break };
                r.remove(h);
                g += 1;
            }
            if r.len() >= 3 && r.len() < q.pts.len() - 1 {
                let a = r[0];
                r.push(a);
                q.pts = r;
            }
        }
    }
    for f in floors {
        let bb = b.iter().find(|q| (f.z - q.zt).abs() < 1e-6 && q.toe0.as_ref().is_some_and(|t| rc_eq(t, &f.p)) && !rc_eq(&q.toe, &f.p));
        let src = bb.map_or(&f.p, |q| &q.toe);
        for r in src.iter() {
            s.push(StrK::new("floor", f.z, kl.ring_pts(r, f.z)));
        }
    }
    s
}

/// `footOf(S)`: gabungan cincin tertutup crest/toe/floor → cincin dunia
pub(crate) fn foot_of(m: &Mesin, s: &[StrK]) -> Vec<Vec<[f64; 2]>> {
    let kl = &m.kl;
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
    // ktFootRings & koridor tepi jalan terbuka: hanya string 'old' (pit impor) — tidak ada di Desain baru
    u.iter().map(|r| kl.ring_of(r)).collect()
}
