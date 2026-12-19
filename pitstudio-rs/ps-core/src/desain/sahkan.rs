//! Jaring pengaman penghalusan `smVerify` (a16, pembungkus `showResult`) dengan tolok ukur kerapian `__PS3.conn()`
//! (a11; pembungkus a20 `wvAll` tidak memengaruhi keputusan; pembungkus a27 menambah silang ketat stCross + stBerm).
//! Bila string halus membuat ujung jalan menggantung / silang beda RL / ruas tak dipatuhi permukaan bertambah, string halus
//! di dekat titik masalah dikembalikan ke asal (≤ 4 putaran), dan bila tetap lebih buruk semuanya dikembalikan.
//! `ktMake` (a92) selalu null di Desain baru (tidak ada string `old`).
use super::bangkit::Mesin;
use super::halus::densify;
use super::klip::{hypot, in_poly, js_round};
use crate::tin::js_hypot3;
use super::string::{StrK, foot_of};
use crate::js::r_fixed;
use crate::permukaan_pit::Permukaan;
use crate::tin_pit::TinPit;
use std::collections::{HashMap, HashSet};

type P3 = [f64; 3];

/// keluaran `__PS3.conn()` yang dipakai smVerify & uji paritas
#[derive(Clone, Debug, Default)]
pub struct Conn {
    pub ends: usize,
    pub lip: usize,
    pub sbe: usize,
    pub pair: usize,
    pub twin: usize,
    pub twin_edge: usize,
    pub dang: usize,
    pub cross: usize,
    pub cross_true: usize,
    pub cross_dz: usize,
    pub self_: usize,
    pub no_reason: usize,
    pub seg: usize,
    /// [x, y, z, keterangan, dz topo (NaN = null)]; tambahan ketat a27: [x, y, z, keterangan, NaN] (4 unsur di JS)
    pub xz: Vec<(f64, f64, f64, String, Option<f64>)>,
    /// [x, y, z, jenis, letak, panjang]
    pub nr: Vec<(f64, f64, f64, String, String, f64)>,
    /// ujung menggantung [x, y, z, d, dz, dxy, jenis]
    pub list: Vec<(f64, f64, f64, f64, Option<f64>, Option<f64>, Option<String>)>,
    pub x_strict: usize,
}

fn kunci2(x: f64, y: f64) -> (i64, i64) {
    ((x / 2.0).floor() as i64, (y / 2.0).floor() as i64)
}

/// `isRoad` (a11): di Desain baru string bertipe crest/toe/floor selalu flat & tertutup, jadi hanya tipe road yang lolos
fn is_road(s: &StrK) -> bool {
    !s.cap && s.t == "road"
}

/// `__PS3.conn()` (a11) + pembungkus ketat a27
pub(crate) fn conn(m: &Mesin, s: &[StrK], tin: Option<&TinPit>, foot: &[Vec<[f64; 2]>]) -> Conn {
    let ada = m.ada_topo();
    let tz = |x: f64, y: f64| m.topo_z(x, y);
    let d: Vec<Vec<P3>> = s.iter().map(|q| densify(&q.pts, 0.5)).collect();
    let mut h: HashMap<(i64, i64), Vec<(P3, usize)>> = HashMap::new();
    for (i, dd) in d.iter().enumerate() {
        if s[i].cap {
            continue;
        }
        for p in dd {
            h.entry(kunci2(p[0], p[1])).or_default().push((*p, i));
        }
    }
    let near_o = |p: P3, i: usize| -> (f64, Option<(P3, usize)>) {
        let (mut bd, mut bq) = (1e9f64, None);
        let (cx, cy) = kunci2(p[0], p[1]);
        for dx in -3..=3 {
            for dy in -3..=3 {
                let Some(a) = h.get(&(cx + dx, cy + dy)) else { continue };
                for q in a {
                    if q.1 == i {
                        continue;
                    }
                    let dd = js_hypot3(q.0[0] - p[0], q.0[1] - p[1], q.0[2] - p[2]);
                    if dd < bd {
                        bd = dd;
                        bq = Some(*q);
                    }
                }
            }
        }
        (bd, bq)
    };
    let ah = if ada { 0.5 } else { 0.0 };
    let air = |p: P3| {
        if ah == 0.0 {
            return false;
        }
        let t = tz(p[0], p[1]);
        t.is_finite() && p[2] > t + ah
    };
    let lip_f = |p: P3| {
        if !ada {
            return false;
        }
        let t = tz(p[0], p[1]);
        t.is_finite() && (p[2] - t).abs() < 1.0
    };
    let mut c = Conn::default();
    // ujung string jalan
    let mut re: Vec<(P3, usize)> = Vec::new();
    for (i, q) in s.iter().enumerate() {
        if is_road(q) && q.pts.len() > 1 {
            re.push((q.pts[0], i));
            re.push((q.pts[q.pts.len() - 1], i));
        }
    }
    let ztop = re.iter().fold(-1e9f64, |m, q| m.max(q.0[2]));
    let wr = m.ramp_wg().0;
    let near_e = |a: P3, b: P3| (a[2] - b[2]).abs() < 0.5 && hypot(a[0] - b[0], a[1] - b[1]) < 1.4 * wr;
    let mut pt: HashMap<usize, usize> = HashMap::new();
    for (i, q) in s.iter().enumerate() {
        if !is_road(q) || q.pts.len() < 2 {
            continue;
        }
        let (a0, a1) = (q.pts[0], q.pts[q.pts.len() - 1]);
        for (j, t) in s.iter().enumerate() {
            if j == i || !is_road(t) || t.pts.len() < 2 {
                continue;
            }
            let (b0, b1) = (t.pts[0], t.pts[t.pts.len() - 1]);
            if (near_e(a0, b0) && near_e(a1, b1)) || (near_e(a0, b1) && near_e(a1, b0)) {
                pt.insert(i, j);
            }
        }
    }
    let sb = |p: P3, i: usize| {
        re.iter().any(|q| {
            if q.1 == i || pt.get(&i) == Some(&q.1) || (q.0[2] - p[2]).abs() >= 0.5 {
                return false;
            }
            let dd = hypot(q.0[0] - p[0], q.0[1] - p[1]);
            dd <= 1.5 || (dd >= 0.5 * wr && dd <= 1.3 * wr)
        })
    };
    let f1x = |v: f64| r_fixed(v, 1);
    let f2x = |v: f64| r_fixed(v, 2);
    for (i, q) in s.iter().enumerate() {
        if !is_road(q) || q.pts.len() < 2 {
            continue;
        }
        let (e0, e1) = (q.pts[0], q.pts[q.pts.len() - 1]);
        if hypot(e0[0] - e1[0], e0[1] - e1[1]) < 0.01 {
            continue;
        }
        for p in [e0, e1] {
            c.ends += 1;
            let n = near_o(p, i);
            if n.0 > 0.5 && (lip_f(p) || p[2] >= ztop - 0.3) {
                c.lip += 1;
                continue;
            }
            if n.0 > 0.5 {
                if let Some(&j2) = pt.get(&i) {
                    let t = &s[j2];
                    let qq = [t.pts[0], t.pts[t.pts.len() - 1]].into_iter().find(|e| near_e(*e, p));
                    if let Some(qq) = qq {
                        if lip_f(qq) || lip_f([(p[0] + qq[0]) / 2.0, (p[1] + qq[1]) / 2.0, (p[2] + qq[2]) / 2.0]) {
                            c.lip += 1;
                            continue;
                        }
                        if (qq[2] - p[2]).abs() < 0.05 {
                            let n2 = near_o(qq, j2);
                            if n2.0 <= 0.5 && n2.1.is_some_and(|x| x.1 != i) {
                                c.pair += 1;
                                continue;
                            }
                        }
                    }
                }
            }
            if n.0 > 0.5 && sb(p, i) {
                c.sbe += 1;
                continue;
            }
            if n.0 > 0.5 {
                c.dang += 1;
                if c.list.len() < 40 {
                    c.list.push((
                        f1x(p[0]),
                        f1x(p[1]),
                        f2x(p[2]),
                        f2x(n.0.min(99.0)),
                        n.1.map(|x| f2x(x.0[2] - p[2])),
                        n.1.map(|x| f2x(hypot(x.0[0] - p[0], x.0[1] - p[1]))),
                        n.1.map(|x| s[x.1].t.to_string()),
                    ));
                }
            }
        }
    }
    // ruas string yang tidak menjadi sisi segitiga permukaan
    let tw = |p: P3, i: usize| {
        let (cx, cy) = kunci2(p[0], p[1]);
        for dx in -1..=1 {
            for dy in -1..=1 {
                let Some(a) = h.get(&(cx + dx, cy + dy)) else { continue };
                for q in a {
                    if q.1 == i || (q.0[2] - p[2]).abs() > 0.05 {
                        continue;
                    }
                    if hypot(q.0[0] - p[0], q.0[1] - p[1]) <= 0.4 {
                        return true;
                    }
                }
            }
        }
        false
    };
    let mut ms: Vec<(P3, P3, &str, usize)> = Vec::new();
    if let Some(tn) = tin {
        let (x, y, t) = (&tn.x, &tn.y, &tn.t);
        let kid = |a: f64, b: f64| (js_round(a * 100.0) as i64, js_round(b * 100.0) as i64);
        let mut id: HashMap<(i64, i64), usize> = HashMap::new();
        for i in 0..x.len() {
            id.insert(kid(x[i], y[i]), i);
        }
        let mut e: HashSet<(usize, usize)> = HashSet::new();
        let mut nb: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut k = 0;
        while k + 2 < t.len() {
            let (a, b, cc) = (t[k] as usize, t[k + 1] as usize, t[k + 2] as usize);
            for (u, v) in [(a, b), (b, cc), (cc, a)] {
                e.insert(if u < v { (u, v) } else { (v, u) });
                nb.entry(u).or_default().push(v);
                nb.entry(v).or_default().push(u);
            }
            k += 3;
        }
        let kosong: Vec<usize> = Vec::new();
        let via_mid = |a: usize, b: usize| -> bool {
            let aa = nb.get(&a).unwrap_or(&kosong);
            let bs: HashSet<usize> = nb.get(&b).unwrap_or(&kosong).iter().copied().collect();
            let (ax, ay, bx, by) = (x[a], y[a], x[b], y[b]);
            let l = hypot(bx - ax, by - ay);
            let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
            for &w in aa {
                if !bs.contains(&w) {
                    continue;
                }
                let tt = ((x[w] - ax) * (bx - ax) + (y[w] - ay) * (by - ay)) / (l * l);
                if tt <= 0.0 || tt >= 1.0 {
                    continue;
                }
                let dd = ((x[w] - ax) * (by - ay) - (y[w] - ay) * (bx - ax)).abs() / l;
                if dd < 0.08 {
                    return true;
                }
            }
            let (mut cur, mut tc) = (a, 0.0);
            for _g in 0..16 {
                let (mut bw, mut bt): (Option<usize>, f64) = (None, 2.0);
                for &w in nb.get(&cur).unwrap_or(&kosong) {
                    if w == b {
                        return true;
                    }
                    let tt = ((x[w] - ax) * (bx - ax) + (y[w] - ay) * (by - ay)) / (l * l);
                    if tt <= tc + 1e-9 || tt >= 1.0 {
                        continue;
                    }
                    let dd = ((x[w] - ax) * (by - ay) - (y[w] - ay) * (bx - ax)).abs() / l;
                    if dd < 0.1 && tt < bt {
                        bt = tt;
                        bw = Some(w);
                    }
                }
                let Some(w) = bw else { return false };
                cur = w;
                tc = bt;
            }
            false
        };
        for (si, q) in s.iter().enumerate() {
            let dd = densify(&q.pts, 2.0);
            for k in 1..dd.len() {
                let (Some(&a), Some(&b)) = (id.get(&kid(dd[k - 1][0], dd[k - 1][1])), id.get(&kid(dd[k][0], dd[k][1]))) else { continue };
                if a == b {
                    continue;
                }
                if air(dd[k - 1]) || air(dd[k]) {
                    continue;
                }
                c.seg += 1;
                if !e.contains(&if a < b { (a, b) } else { (b, a) }) && !via_mid(a, b) {
                    let (t0, t1) = (tw(dd[k - 1], si), tw(dd[k], si));
                    if t0 && t1 {
                        c.twin += 1;
                        continue;
                    }
                    if t0 || t1 {
                        c.twin_edge += 1;
                        continue;
                    }
                    c.cross += 1;
                    ms.push((dd[k - 1], dd[k], q.t, si));
                }
            }
        }
    }
    let o = |a: P3, b: P3, cc: P3| (b[0] - a[0]) * (cc[1] - a[1]) - (b[1] - a[1]) * (cc[0] - a[0]);
    let sx = |p: P3, q: P3, u: P3, v: P3| o(p, q, u) * o(p, q, v) < -1e-9 && o(u, v, p) * o(u, v, q) < -1e-9;
    let (mut xs, mut xz) = (0, 0);
    for mm in &ms {
        let (mut hit, mut hz): (Option<String>, bool) = (None, false);
        let (cx, cy) = kunci2(mm.0[0], mm.0[1]);
        {
            let dd = &d[mm.3];
            for k in 1..dd.len() {
                if (dd[k][0] - mm.0[0]).abs() > 4.0 || (dd[k][1] - mm.0[1]).abs() > 4.0 {
                    continue;
                }
                if hypot(dd[k][0] - mm.0[0], dd[k][1] - mm.0[1]) < 0.6
                    || hypot(dd[k - 1][0] - mm.1[0], dd[k - 1][1] - mm.1[1]) < 0.6
                    || hypot(dd[k][0] - mm.1[0], dd[k][1] - mm.1[1]) < 0.6
                    || hypot(dd[k - 1][0] - mm.0[0], dd[k - 1][1] - mm.0[1]) < 0.6
                {
                    continue;
                }
                if sx(mm.0, mm.1, dd[k - 1], dd[k]) {
                    hit = Some("diri".into());
                    hz = true;
                    c.self_ += 1;
                    break;
                }
            }
        }
        if hit.is_none() {
            'luar: for dx in -2..=2 {
                for dy in -2..=2 {
                    let Some(a) = h.get(&(cx + dx, cy + dy)) else { continue };
                    for q in a {
                        if q.1 == mm.3 {
                            continue;
                        }
                        let dd = &d[q.1];
                        for k in 1..dd.len() {
                            if (dd[k][0] - q.0[0]).abs() > 1.5 || (dd[k][1] - q.0[1]).abs() > 1.5 {
                                continue;
                            }
                            if air(dd[k - 1]) || air(dd[k]) {
                                continue;
                            }
                            if sx(mm.0, mm.1, dd[k - 1], dd[k]) {
                                hit = Some(s[q.1].t.to_string());
                                hz = (dd[k][2] - mm.0[2]).abs() > 0.3;
                                if hz {
                                    break 'luar;
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(ht) = hit {
            xs += 1;
            if hz {
                xz += 1;
                let k = format!("{}×{}{}", mm.2, ht, if hz { " (RL beda)" } else { " (RL sama)" });
                let tzz = if ada { tz(mm.0[0], mm.0[1]) } else { f64::NAN };
                if c.xz.len() < 60 {
                    c.xz.push((f1x(mm.0[0]), f1x(mm.0[1]), f1x(mm.0[2]), k, if tzz.is_finite() { Some(f1x(mm.0[2] - tzz)) } else { None }));
                }
            }
        } else {
            let (mx, my) = ((mm.0[0] + mm.1[0]) / 2.0, (mm.0[1] + mm.1[1]) / 2.0);
            let inf = foot.iter().any(|r| in_poly([mx, my], r));
            let nbf = |dx: f64, dy: f64| foot.iter().any(|r| in_poly([mx + dx, my + dy], r));
            let edge = inf && !(nbf(0.7, 0.0) && nbf(-0.7, 0.0) && nbf(0.0, 0.7) && nbf(0.0, -0.7));
            let kk = if !inf { "di luar tapak" } else if edge { "di tepi tapak" } else { "di dalam" };
            if c.nr.len() < 40 {
                c.nr.push((f1x(mm.0[0]), f1x(mm.0[1]), f1x(mm.0[2]), mm.2.to_string(), kk.into(), f2x(hypot(mm.1[0] - mm.0[0], mm.1[1] - mm.0[1]))));
            }
        }
    }
    c.cross_true = xs;
    c.cross_dz = xz;
    c.no_reason = c.cross - xs;
    // a27: silang ketat & berm negatif yang belum tercatat (> 3 m dari XZ lama; XZ lama sudah dipangkas 60)
    let mut x = super::ketat::st_cross(m, s);
    x.extend(super::ketat::st_berm(m, s));
    let extra: Vec<_> = x.into_iter().filter(|hh| !c.xz.iter().any(|q| hypot(q.0 - hh.x, q.1 - hh.y) < 3.0)).collect();
    c.cross_dz += extra.len();
    c.x_strict = extra.len();
    for hh in extra {
        c.xz.push((hh.x, hh.y, hh.z, hh.ket, None));
    }
    c
}

/// `smVerify()` atas string kerja showResult. `surf(S, foot)` = surfOf; mengembalikan (jumlah string dikembalikan,
/// daftar conn yang dihitung — untuk uji), dan mengganti `foot` / permukaan bila string berubah.
pub(crate) fn sm_verify(
    m: &Mesin,
    s: &mut [StrK],
    foot: &mut Vec<Vec<[f64; 2]>>,
    tin: &mut Option<Permukaan>,
    surf: &dyn Fn(&[StrK], &[Vec<[f64; 2]>]) -> Option<Permukaan>,
) -> (usize, Vec<Conn>) {
    let mut log = Vec::new();
    let sm: Vec<usize> = (0..s.len()).filter(|&i| s[i].sm && s[i].pts0.is_some()).collect();
    if sm.is_empty() {
        return (0, log);
    }
    // permukaan & tapak dari string asli
    let (mut tin_o, foot_o);
    {
        let so: Vec<StrK> = s.iter().filter(|q| q.bs).map(|q| StrK { pts: q.pts0.clone().unwrap_or_else(|| q.pts.clone()), ..q.clone() }).collect();
        foot_o = foot_of(m, &so);
        tin_o = None;
        if let Some(t) = surf(&so, &foot_o) {
            tin_o = Some(t);
        }
    }
    let foot_n = foot.clone();
    // swap(true)
    let mut simpan: Vec<Vec<P3>> = Vec::new();
    for &i in &sm {
        let p0 = s[i].pts0.clone().unwrap();
        simpan.push(std::mem::replace(&mut s[i].pts, p0));
    }
    let tin_o = tin_o.or_else(|| tin.clone());
    let c0 = conn(m, s, tin_o.as_ref().map(|q| &q.tin), &foot_o);
    log.push(c0.clone());
    for (k, &i) in sm.iter().enumerate() {
        s[i].pts = simpan[k].clone();
    }
    *foot = foot_n;
    let mut c1 = conn(m, s, tin.as_ref().map(|q| &q.tin), foot);
    log.push(c1.clone());
    let worse = |c: &Conn| c.dang > c0.dang || c.cross_dz > c0.cross_dz || c.no_reason > c0.no_reason;
    let mut back = 0;
    let mut it = 0;
    while it < 4 && worse(&c1) {
        let l: Vec<[f64; 2]> = c1.xz.iter().map(|q| [q.0, q.1]).chain(c1.nr.iter().map(|q| [q.0, q.1])).collect();
        let mut n = 0;
        for &i in &sm {
            if !s[i].sm {
                continue;
            }
            if l.iter().any(|q| s[i].pts.iter().any(|p| hypot(p[0] - q[0], p[1] - q[1]) < 4.0)) {
                s[i].pts = s[i].pts0.clone().unwrap();
                s[i].sm = false;
                n += 1;
            }
        }
        back += n;
        if n == 0 {
            break;
        }
        let sc: Vec<StrK> = s.iter().filter(|q| q.bs).cloned().collect();
        *foot = foot_of(m, &sc);
        if let Some(t) = surf(&sc, foot) {
            *tin = Some(t);
        }
        c1 = conn(m, s, tin.as_ref().map(|q| &q.tin), foot);
        log.push(c1.clone());
        it += 1;
    }
    if worse(&c1) {
        for &i in &sm {
            if s[i].sm {
                s[i].pts = s[i].pts0.clone().unwrap();
                s[i].sm = false;
                back += 1;
            }
        }
        *tin = tin_o;
        *foot = foot_o;
        c1 = conn(m, s, tin.as_ref().map(|q| &q.tin), foot);
        log.push(c1);
    }
    (back, log)
}

/// String uji (t, z, cap, titik)
pub type StrConn = (String, f64, bool, Vec<[f64; 3]>);

fn ke_strk(s: &[StrConn]) -> Vec<StrK> {
    s.iter()
        .map(|(t, z, cap, pts)| {
            let t: &'static str = match t.as_str() {
                "road" => "road",
                "crest" => "crest",
                "toe" => "toe",
                "floor" => "floor",
                x => panic!("tipe string {x}"),
            };
            let mut q = StrK::new(t, *z, pts.clone());
            q.cap = *cap;
            q
        })
        .collect()
}

/// Uji paritas: `conn()` atas string `s` & tapak `foot` dengan permukaan dari string/tapak `dasar` (seperti R.tin tetap).
pub fn uji_conn(k: &super::Konteks, dasar: &[StrConn], foot_dasar: &[Vec<[f64; 2]>], s: &[StrConn], foot: &[Vec<[f64; 2]>]) -> Conn {
    let op = super::Opsi::default();
    let m = Mesin::new(k, &op);
    let sd = ke_strk(dasar);
    let tz = |e: f64, n: f64| m.topo_z(e, n);
    let surf = crate::permukaan_pit::surf_of(sd.iter().map(|q| (q.t, q.pts.as_slice())), foot_dasar, 0.0, k.base.mode == "topo", m.ada_topo(), &tz, k.o).ok();
    conn(&m, &ke_strk(s), surf.as_ref().map(|p| &p.tin), foot)
}
