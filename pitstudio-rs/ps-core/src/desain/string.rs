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
    /// string jalan: `fin` (jalan final pinjaman; selalu false di Desain baru), `cap` (garis tutup ujung ruas)
    pub fin: bool,
    pub cap: bool,
    /// `bs` (ditandai strSmooth)
    pub bs: bool,
    /// string pit lama (`t: 'old'`, a6 oldS): `flat` (None = bukan string lama) dan `closed`
    pub old_flat: Option<bool>,
    pub old_closed: bool,
}

impl StrK {
    pub fn new(t: &'static str, z: f64, pts: Vec<[f64; 3]>) -> Self {
        StrK { t, z, pts, pts0: None, sm: false, fin: false, cap: false, bs: false, old_flat: None, old_closed: false }
    }
}

type P3 = [f64; 3];

/// `roadTidy(P0)` (a5): buang lipatan balik & simpul tepi jalan
fn road_tidy(m: &Mesin, p0: &[P3]) -> Vec<P3> {
    if m.op.no_rt || p0.len() < 4 {
        return p0.to_vec();
    }
    let mut p = p0.to_vec();
    let lw = 40usize;
    let ll = 10f64.max(3.0 * m.ramp_wg().0);
    for _pass in 0..12 {
        let mut ch = false;
        let mut i = 1usize;
        while i + 1 < p.len() {
            let a = [p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]];
            let b = [p[i + 1][0] - p[i][0], p[i + 1][1] - p[i][1]];
            let (la, lb) = (hypot(a[0], a[1]), hypot(b[0], b[1]));
            if la < 0.02 {
                p.remove(i);
                ch = true;
                continue;
            }
            if lb < 1e-9 {
                i += 1;
                continue;
            }
            if (a[0] * b[0] + a[1] * b[1]) / (la * lb) < -0.7 && la.min(lb) < 2.0 && p.len() > 3 {
                p.remove(i);
                ch = true;
                continue;
            }
            i += 1;
        }
        'outer: for i in 0..p.len().saturating_sub(3) {
            let mut j = i + 2;
            while j < (p.len() - 1).min(i + lw) {
                let mut l = 0.0;
                for k in i + 1..=j {
                    l += hypot(p[k][0] - p[k - 1][0], p[k][1] - p[k - 1][1]);
                }
                if l > ll {
                    j += 1;
                    continue;
                }
                let (a, q, u, v) = (p[i], p[i + 1], p[j], p[j + 1]);
                let d1 = [q[0] - a[0], q[1] - a[1]];
                let d2 = [v[0] - u[0], v[1] - u[1]];
                let den = d1[0] * d2[1] - d1[1] * d2[0];
                if den.abs() < 1e-9 {
                    j += 1;
                    continue;
                }
                let tt = ((u[0] - a[0]) * d2[1] - (u[1] - a[1]) * d2[0]) / den;
                let w = ((u[0] - a[0]) * d1[1] - (u[1] - a[1]) * d1[0]) / den;
                if tt > 1e-6 && tt < 1.0 - 1e-6 && w > 1e-6 && w < 1.0 - 1e-6 {
                    let x = [a[0] + d1[0] * tt, a[1] + d1[1] * tt, a[2] + (q[2] - a[2]) * tt];
                    p.splice(i + 1..j + 1, [x]);
                    ch = true;
                    break 'outer;
                }
                j += 1;
            }
        }
        if !ch {
            break;
        }
    }
    if p.len() >= 2 { p } else { p0.to_vec() }
}

/// `roadRevN(P)`: jumlah titik balik (> 120°)
fn road_rev_n(p: &[P3]) -> usize {
    let mut n = 0;
    for i in 1..p.len().saturating_sub(1) {
        let (ax, ay, bx, by) = (p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1], p[i + 1][0] - p[i][0], p[i + 1][1] - p[i][1]);
        let (la, lb) = (hypot(ax, ay), hypot(bx, by));
        if la > 1e-6 && lb > 1e-6 && (ax * bx + ay * by) / (la * lb) < -0.5 {
            n += 1;
        }
    }
    n
}

/// `roadMono(E,R)`: titik tepi E yang mundur terhadap tepi acuan R dibuang, lalu ekor walet
fn road_mono(m: &Mesin, e: &[P3], r: &[P3]) -> Vec<P3> {
    if m.op.no_mono || e.len() != r.len() || e.len() < 4 {
        return e.to_vec();
    }
    let n = e.len();
    let mut c = vec![0.0];
    for i in 1..n {
        c.push(c[i - 1] + hypot(r[i][0] - r[i - 1][0], r[i][1] - r[i - 1][1]));
    }
    let t: Vec<f64> = (0..n)
        .map(|i| {
            let (a, b) = (r[i.saturating_sub(1)], r[(i + 1).min(n - 1)]);
            let l = hypot(b[0] - a[0], b[1] - a[1]);
            let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
            c[i] + ((e[i][0] - r[i][0]) * (b[0] - a[0]) + (e[i][1] - r[i][1]) * (b[1] - a[1])) / l
        })
        .collect();
    let mut k = vec![0usize];
    for i in 1..n - 1 {
        if t[i] > t[*k.last().unwrap()] + 0.05 {
            k.push(i);
        }
    }
    while k.len() > 1 && t[*k.last().unwrap()] >= t[n - 1] - 0.05 {
        k.pop();
    }
    k.push(n - 1);
    let mut q: Vec<P3> = if k.len() >= 2 { k.iter().map(|&i| e[i]).collect() } else { e.to_vec() };
    let mut g = 0;
    while g < 200 && q.len() > 2 {
        let mut hit = None;
        for i in 1..q.len() - 1 {
            let (ax, ay, bx, by) = (q[i][0] - q[i - 1][0], q[i][1] - q[i - 1][1], q[i + 1][0] - q[i][0], q[i + 1][1] - q[i][1]);
            let (la, lb) = (hypot(ax, ay), hypot(bx, by));
            if la < 1e-6 || lb < 1e-6 || (ax * bx + ay * by) / (la * lb) < -0.7 {
                hit = Some(i);
                break;
            }
        }
        let Some(h) = hit else { break };
        q.remove(h);
        g += 1;
    }
    q
}

fn ar(q: &Paths) -> f64 {
    q.iter().fold(0.0, |t, r| t + c_area(r).abs())
}

/// `nestFix(B)` (a5:20) dibungkus a27:41 (nest3). Tanpa jalan: bagian pita jalan (RIB/RIB2) tidak berbuat apa-apa.
/// → (bench, `b._rib` pita jalan per bench untuk landasan di benchStrings)
fn nest_fix(m: &Mesin, b: &[BenchK]) -> (Vec<BenchK>, Vec<Option<Paths>>) {
    let kl = &m.kl;
    if m.op.no_nest2 || b.is_empty() {
        // JS mengembalikan B yang sama → nest3 (bila aktif) mengubah objek aslinya; di sini salinan dipakai hanya untuk string
        let mut o = b.to_vec();
        nest3(m, &mut o);
        let n = o.len();
        return (o, vec![None; n]);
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
            if !lo.crest.is_empty() && (lo.zc - o[i].zt).abs() < 1e-6 && lo.fa.is_none() {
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
    // pita jalan (RIB): toe dikurangi pita jalan, crest digabung dengannya (lebihan 5 cm). `landing` (landasan) dilewati: out kosong.
    let mut rib: Vec<Option<Paths>> = vec![None; o.len()];
    if !m.op.no_rib {
        for (bi, q) in o.iter_mut().enumerate() {
            let rb: Paths = q
                .roads
                .iter()
                .filter(|rd| rd.inn.len() >= 2 && rd.out.len() >= 2)
                .map(|rd| {
                    let mut v: Vec<[f64; 2]> = rd.inn.iter().map(|p| [p[0], p[1]]).collect();
                    v.extend(rd.out.iter().rev().map(|p| [p[0], p[1]]));
                    kl.to_c(&v)
                })
                .collect();
            if rb.is_empty() || q.toe.is_empty() {
                continue;
            }
            let k0 = kl.cor.get();
            kl.cor.set(Sudut::Miter);
            let r = kl.c_off(&c_clean(&kl.simplify(&rb), 0.0), 0.05);
            kl.cor.set(k0);
            if r.is_empty() {
                continue;
            }
            let t = kl.c_diff(&q.toe, &r);
            if !t.is_empty() && ar(&q.toe) - ar(&t) > 0.05 {
                q.toe = Rc::new(t);
            }
            if !q.crest.is_empty() {
                let c = kl.c_union(&q.crest, &r);
                if !c.is_empty() && ar(&c) - ar(&q.crest) > 0.05 {
                    q.crest = Rc::new(c);
                }
            }
            rib[bi] = Some(r);
        }
    }
    for i in 1..o.len() {
        if !rc_eq(&b[i - 1].crest, &b[i].toe) || o[i].toe.is_empty() {
            continue;
        }
        let mut x = o[i].toe.clone();
        if let Some(rb) = rib[i - 1].as_ref().filter(|r| !r.is_empty()) {
            x = Rc::new(kl.c_union(&x, rb));
        }
        if !x.is_empty() {
            o[i].toe = x.clone();
            o[i - 1].crest = x;
        }
    }
    // RIB2: komponen pita jalan bench bawah yang bersinggungan dengan toe bench atas (bila tidak berbagi poligon) digabung
    if !m.op.no_rib2 {
        for i in 1..o.len() {
            if rc_eq(&b[i - 1].crest, &b[i].toe) {
                continue;
            }
            let Some(rb) = rib[i - 1].as_ref().filter(|r| !r.is_empty()) else { continue };
            let tt = o[i].toe.clone();
            if tt.is_empty() {
                continue;
            }
            let near_t = kl.c_off(&tt, 0.3);
            let add: Paths = rb.iter().filter(|r| c_area(r) > 0.0 && ar(&kl.c_inter(&vec![(*r).clone()], &near_t)) > 0.3).cloned().collect();
            if add.is_empty() {
                continue;
            }
            let x = kl.c_union(&tt, &add);
            if !x.is_empty() && ar(&x) - ar(&tt) > 0.05 {
                let mut y = x;
                if !o[i].crest.is_empty() {
                    let k0 = kl.cor.get();
                    kl.cor.set(Sudut::Miter);
                    let lim = kl.c_off(&o[i].crest, -0.05);
                    kl.cor.set(k0);
                    y = kl.c_inter(&y, &lim);
                }
                o[i].toe = if !y.is_empty() { Rc::new(y) } else { tt };
            }
        }
    }
    for i in 0..o.len() {
        o[i].toe0 = Some(b[i].toe.clone());
    }
    nest3(m, &mut o);
    (o, rib)
}

/// a27:41 — crest bench bawah dijepit lagi ke toe bench atas (bila berkurang < 5 %)
fn nest3(m: &Mesin, o: &mut [BenchK]) {
    if m.op.no_nest3 || o.len() < 2 {
        return;
    }
    let kl = &m.kl;
    for i in 1..o.len() {
        let (b, lo) = (&o[i], &o[i - 1]);
        if b.toe.is_empty() || lo.crest.is_empty() || (lo.zc - b.zt).abs() > 1e-6 || lo.fa.is_some() || rc_eq(&lo.crest, &b.toe) {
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
pub(crate) fn bench_strings(m: &Mesin, b0: &mut [BenchK], floors: &[Lantai]) -> Vec<StrK> {
    bench_strings_k(m, b0, floors, &mut |_, _| {})
}

/// sama dengan `bench_strings`, dengan kait per tingkat rantai (uji paritas): "dasar", "sm", "dw", "dwf", "djf", "akhir"
pub(crate) fn bench_strings_k(m: &Mesin, b0: &mut [BenchK], floors: &[Lantai], kait: &mut dyn FnMut(&str, &[StrK])) -> Vec<StrK> {
    road_stubs(m, b0);
    let mut s = bench_strings0(m, b0, floors);
    kait("dasar", &s);
    if !m.op.no_sms {
        let ex = m.smx.borrow_mut().take().unwrap_or_default();
        if ex.is_empty() {
            super::halus::str_smooth(m, &mut s);
        } else {
            // strSmooth(S0, EX): EX ikut sebagai penghalang & titik sambung, tidak diubah
            let n = s.len();
            s.extend(ex);
            super::halus::str_smooth(m, &mut s);
            s.truncate(n);
        }
    }
    kait("sm", &s);
    if !m.op.no_dw {
        super::halus::dewiggle(m, &mut s);
    }
    // a23 pembungkus benchStrings (sesudah a21, sebelum a26): tepi jalan tengah
    if m.ter().is_some() {
        s.extend(m.ter_road());
    }
    // a26 benchStrings (sebelum dwFinal): tepi jalan penghubung dua lantai
    s.extend(m.lnk_jalan());
    kait("dw", &s);
    if !m.op.no_dwf {
        super::halus::dw_final(m, &mut s);
    }
    kait("dwf", &s);
    if !m.op.no_dj {
        super::halus::dj_final(m, &mut s);
    }
    kait("djf", &s);
    if !m.op.no_bermfix {
        super::halus::berm_fix(m, &mut s);
    }
    kait("akhir", &s);
    s
}

/// `benchStrings` a5:43 (tanpa jalan)
fn bench_strings0(m: &Mesin, b0: &[BenchK], floors: &[Lantai]) -> Vec<StrK> {
    let kl = &m.kl;
    let (b, ribs) = nest_fix(m, b0);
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
        let lantai = floors.iter().any(|f| (f.z - q.zt).abs() < 1e-6 && (rc_eq(&f.p, &q.toe) || q.toe0.as_ref().is_some_and(|t| rc_eq(&f.p, t)) || q.sp0.as_ref().is_some_and(|t| rc_eq(&f.p, t))));
        if !same && !lantai {
            for r in q.toe.iter() {
                s.push(StrK::new("toe", q.zt, kl.ring_pts(r, q.zt)));
            }
        }
        for rd in &q.roads {
            // landasan putar: lingkaran datar dikurangi pita lajur bench ini dan bench di atasnya (lajur sudah miring di dalam lingkaran)
            if rd.landing && rd.inn.len() > 3 {
                let mut rib: Paths = ribs[i].clone().unwrap_or_default();
                if let Some(up) = ribs.get(i + 1).and_then(|x| x.as_ref()).filter(|x| !x.is_empty()) {
                    rib = if !rib.is_empty() { kl.c_union(&rib, up) } else { up.clone() };
                }
                if !rib.is_empty() {
                    let ring: Vec<[f64; 2]> = rd.inn[..rd.inn.len() - 1].iter().map(|p| [p[0], p[1]]).collect();
                    let pad: Paths = kl.c_diff(&vec![kl.to_c(&ring)], &rib).into_iter().filter(|r| c_area(r).abs() > 4.0).collect();
                    let zl = rd.inn[0][2];
                    for r in &pad {
                        let mut k = StrK::new("road", q.zt, kl.ring_pts(r, zl));
                        k.fin = true;
                        s.push(k);
                    }
                    continue;
                }
            }
            let okp = rd.inn.len() == rd.out.len() && rd.inn.len() > 3 && !rd.fin;
            let (ri, ro) = if okp { (road_rev_n(&rd.inn), road_rev_n(&rd.out)) } else { (0, 0) };
            let mi = if okp && ri > ro { road_mono(m, &rd.inn, &rd.out) } else { rd.inn.clone() };
            let mo = if okp && ro > ri { road_mono(m, &rd.out, &rd.inn) } else { rd.out.clone() };
            let ei = if rd.inn.len() > 1 { Some(if rd.fin { rd.inn.clone() } else { road_tidy(m, &mi) }) } else { None };
            let eo = if rd.out.len() > 1 { Some(if rd.fin { rd.out.clone() } else { road_tidy(m, &mo) }) } else { None };
            for e in [&ei, &eo].into_iter().flatten() {
                let mut k = StrK::new("road", q.zt, e.clone());
                k.fin = rd.fin;
                s.push(k);
            }
            if let (Some(ei), Some(eo)) = (&ei, &eo) {
                if !rd.fin && !m.op.no_cap {
                    let w = m.ramp_wg().0;
                    for (p, r) in [(ei[0], eo[0]), (ei[ei.len() - 1], eo[eo.len() - 1])] {
                        let d = hypot(p[0] - r[0], p[1] - r[1]);
                        if d > 0.5 && d < 3.0 * w && (p[2] - r[2]).abs() < 0.3 {
                            let mut c = StrK::new("road", q.zt, vec![p, r]);
                            c.cap = true;
                            s.push(c);
                        }
                    }
                }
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
    // garis tutup yang menyilang string jalan lain pada RL berbeda dibuang
    if !m.op.no_cap {
        let o = |a: P3, b: P3, c: P3| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let sx = |p: P3, q: P3, u: P3, v: P3| o(p, q, u) * o(p, q, v) < -1e-9 && o(u, v, p) * o(u, v, q) < -1e-9;
        let rd: Vec<Vec<P3>> = s.iter().filter(|x| !x.cap).map(|x| x.pts.clone()).collect();
        let mut k = s.len();
        while k > 0 {
            k -= 1;
            if !s[k].cap {
                continue;
            }
            let (p, q) = (s[k].pts[0], s[k].pts[1]);
            let mut bad = false;
            'r: for r in &rd {
                for j in 1..r.len() {
                    let (u, v) = (r[j - 1], r[j]);
                    if ((u[2] + v[2]) / 2.0 - p[2]).abs() < 0.3 {
                        continue;
                    }
                    if sx(p, q, u, v) {
                        bad = true;
                        break 'r;
                    }
                }
            }
            if bad {
                s.remove(k);
            }
        }
    }
    for f in floors {
        let bb = b.iter().find(|q| (f.z - q.zt).abs() < 1e-6 && (q.toe0.as_ref().is_some_and(|t| rc_eq(t, &f.p)) || q.sp0.as_ref().is_some_and(|t| rc_eq(t, &f.p))) && !rc_eq(&q.toe, &f.p));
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

/// a17 `roadStubs(B)`: buang potongan jalan buntu pendek yang berakhir di bawah crest bench (mengubah `B[k].roads`)
pub(crate) fn road_stubs(m: &Mesin, b: &mut [BenchK]) -> usize {
    if m.op.no_stub || b.is_empty() {
        return 0;
    }
    let len = |p: &[P3]| (1..p.len()).fold(0.0, |s, i| s + hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]));
    let d2 = |a: P3, c: P3| hypot(a[0] - c[0], a[1] - c[1]);
    let mut n = 0;
    for k in 0..b.len() {
        if b[k].roads.is_empty() {
            continue;
        }
        let (zt, zc) = (b[k].zt, b[k].zc);
        let up = b.iter().position(|q| (q.zt - zc).abs() < 0.05);
        let lo = b.iter().position(|q| (q.zc - zt).abs() < 0.05);
        let rs = &b[k].roads;
        let mut keep = vec![true; rs.len()];
        for (ri, r) in rs.iter().enumerate() {
            if r.fin || r.inn.len() < 2 {
                continue;
            }
            let mut p = r.inn.clone();
            if p[0][2] > p[p.len() - 1][2] {
                p.reverse();
            }
            let (e, s) = (p[p.len() - 1], p[0]);
            if e[2] >= zc - 0.5 {
                continue;
            }
            let mut hi = vec![e];
            if !r.out.is_empty() {
                let o = &r.out;
                hi.push(if o[0][2] > o[o.len() - 1][2] { o[0] } else { o[o.len() - 1] });
            }
            let tw = rs.iter().enumerate().any(|(qi, q)| {
                if qi == ri || q.fin {
                    return false;
                }
                for l in [&q.inn, &q.out] {
                    if l.is_empty() {
                        continue;
                    }
                    for t in [l[0], l[l.len() - 1]] {
                        for h in &hi {
                            if (t[2] - h[2]).abs() < 1.0 && d2(t, *h) < 6.0 {
                                return true;
                            }
                        }
                    }
                }
                false
            });
            if tw {
                continue;
            }
            if len(&p) >= 15.0 {
                if len(&p) >= 80.0 {
                    continue;
                }
                let near = rs.iter().enumerate().any(|(qi, q)| qi != ri && !q.inn.is_empty() && [q.inn[0], q.inn[q.inn.len() - 1]].iter().any(|t| d2(*t, e) < 6.0));
                if near {
                    continue;
                }
                let tz = m.topo_z(e[0], e[1]);
                if tz.is_finite() && tz <= e[2] + 1.5 {
                    continue;
                }
                if m.op.no_stub2 {
                    continue;
                }
                let from_below = lo.is_some_and(|li| b[li].roads.iter().any(|q| !q.inn.is_empty() && d2(q.inn[q.inn.len() - 1], s) < 6.0));
                let sib = rs.iter().enumerate().any(|(qi, q)| qi != ri && !q.inn.is_empty() && d2(q.inn[0], s) < 6.0);
                if from_below && !sib {
                    continue;
                }
            }
            let cont = up.is_some_and(|ui| b[ui].roads.iter().any(|q| !q.inn.is_empty() && d2(q.inn[0], e) < 4.0));
            if cont {
                continue;
            }
            n += 1;
            keep[ri] = false;
        }
        if keep.iter().any(|x| !x) {
            let mut i = 0;
            b[k].roads.retain(|_| {
                i += 1;
                keep[i - 1]
            });
        }
    }
    n
}
