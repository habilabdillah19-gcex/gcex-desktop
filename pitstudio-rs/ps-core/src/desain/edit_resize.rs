//! Edit pit → Push Back / Shrinkage (tahap 8f) — port a6 `runResize(kind,d)` Pit Studio HTML 0.1.39 + Kuas Dinding (a14 pdApply, `ED.brush`):
//! semua string pit lama digeser horizontal oleh SATU medan geser (normal keluar dari lantai yang dibulatkan, dihaluskan di ruang),
//! opsional dibatasi poligon zona (transisi max(2d, 20) m). Push Back menambah bench ke atas bila crest teratas masuk ke batuan.
//! Tali mulut jalan yang ikut digeser dicatat ke `ktm` (a92 KTM) → dikecualikan dari triangulasi permukaan (`kt::kt_make`).

use super::bangkit::Mesin;
use super::batas::{OldS, foot_old};
use super::edit::{HasilEdit, est_old, ed_floor, ramp_measure};
use super::halus::{densify, wv_string_x};
use super::kt::{self, KtM, KtS};
use super::jalan::{OpsiBs, Ramp, St};
use super::klip::{self, Sudut, c_area, c_clean, hypot, in_poly};
use super::string::{self, StrK};
use super::{Konteks, Opsi};
use crate::clipper::{ClipType, Paths};
use crate::jsmath;
use crate::permukaan_pit::surf_of_kt;
use std::collections::HashMap;
use std::rc::Rc;

type P3 = [f64; 3];
type P2 = [f64; 2];

/// string kerja runResize (objek NS JS)
#[derive(Clone, Debug)]
struct Ns {
    t: &'static str,
    z: f64,
    pts: Vec<P3>,
    flat: bool,
    pure: bool,
    closed: bool,
    area: f64,
}

fn ring_area(p: &[P3]) -> f64 {
    let mut a = 0.0;
    for i in 0..p.len().saturating_sub(1) {
        a += p[i][0] * p[i + 1][1] - p[i + 1][0] * p[i][1];
    }
    (a / 2.0).abs()
}

fn seg_d(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
    let t = 0f64.max(1f64.min(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2));
    hypot(p[0] - a[0] - dx * t, p[1] - a[1] - dy * t)
}

/// `near(R,p)`: titik terdekat pada cincin-cincin R
fn near(r: &[Vec<P2>], p: P2) -> Option<P2> {
    let mut bd = 1e18;
    let mut q = None;
    for rr in r {
        let n = rr.len();
        for i in 0..n {
            let (a, b) = (rr[i], rr[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
            let t = 0f64.max(1f64.min(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2));
            let (x, y) = (a[0] + dx * t, a[1] + dy * t);
            let e = hypot(p[0] - x, p[1] - y);
            if e < bd {
                bd = e;
                q = Some([x, y]);
            }
        }
    }
    q
}

/// `nearSeg(P,p,cl)` (2b)
fn near_seg(pp: &[P3], p: P3, cl: bool) -> (f64, Option<P2>) {
    let (mut bd, mut bq) = (1e18, None);
    let m = pp.len();
    let k = if cl { m } else { m.saturating_sub(1) };
    for i in 0..k {
        let (a, b) = (pp[i], pp[(i + 1) % m]);
        if ((a[2] + b[2]) / 2.0 - p[2]).abs() > 0.6 && (a[2] - p[2]).abs() > 0.6 {
            continue;
        }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dy * dy;
        let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
        let t = 0f64.max(1f64.min(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2));
        let (x, y) = (a[0] + dx * t, a[1] + dy * t);
        let e = hypot(p[0] - x, p[1] - y);
        if e < bd {
            bd = e;
            bq = Some([x, y]);
        }
    }
    (bd, bq)
}

fn lkk(p: P3) -> (i64, i64) {
    (klip::js_round(p[0] * 10.0) as i64, klip::js_round(p[1] * 10.0) as i64)
}

impl<'a> Mesin<'a> {
    /// `tinSec(ED.base.tin,z)`: penampang permukaan pit lama pada RL z (sel grid dengan Z ≤ z) — untuk desain bertali terbuka
    fn penampang(&self, s: &[OldS], z: f64, ktm: &[KtM]) -> Result<Paths, String> {
        let kl = &self.kl;
        let tz = |e: f64, n: f64| self.topo_z(e, n);
        let foot: Vec<Vec<P2>> = foot_old(self, s).iter().map(|r| kl.ring_of(r)).collect();
        let ks: Vec<KtS> = s.iter().map(|q| KtS { t: "old", flat: q.flat, closed: q.closed, z: q.z, pts: &q.pts }).collect();
        let kt = kt::kt_make(&ks, self.ada_topo(), &tz, ktm);
        let ktf = kt.as_ref().map(|k| move |p: P3| k.kena(p));
        let g = surf_of_kt(s.iter().map(|q| ("old", q.pts.as_slice())), &foot, 0.0, false, self.ada_topo(), &tz, self.k.o, ktf.as_ref().map(|f| f as &dyn Fn(P3) -> bool))?.g;
        let mut r: Paths = Vec::new();
        for j in 0..g.ny {
            let mut i0: Option<usize> = None;
            for i in 0..=g.nx {
                let ok = i < g.nx && (g.z[j * g.nx + i] as f64) <= z + 0.1;
                match i0 {
                    None if ok => i0 = Some(i),
                    Some(a) if !ok => {
                        let (x0, x1) = (g.x0 + (a as f64 - 0.5) * g.cell, g.x0 + (i as f64 - 0.5) * g.cell);
                        let y0 = g.y0 + (j as f64 - 0.5) * g.cell;
                        r.push(kl.to_c(&[[x0, y0], [x1, y0], [x1, y0 + g.cell], [x0, y0 + g.cell]]));
                        i0 = None;
                    }
                    _ => {}
                }
            }
        }
        if r.is_empty() {
            return Ok(r);
        }
        let u = kl.c_bool(&r, &Vec::new(), ClipType::Union);
        Ok(kl.c_off(&kl.c_off(&u, 1.0), -1.0).into_iter().filter(|r| c_area(r).abs() > 20.0).collect())
    }

    /// `runResize(kind,d)`: `push` true = Push Back, false = Shrinkage; `zona` = poligon batas (ED.dzone) atau None (seluruh pit)
    pub(crate) fn run_resize(&self, s: &[OldS], push: bool, d: f64, zona: Option<&[Vec<P2>]>, kuas: Option<(&[P2], f64)>, ktm: &mut Vec<KtM>) -> Result<HasilEdit, String> {
        let kl = &self.kl;
        let (fz, fl, terbuka) = match ed_floor(s) {
            Some((z, f)) => (z, f, false),
            None => {
                // desain terbuka (mis. staging Surpac): lantai = string datar terendah, cincin acuan = penampang permukaan
                let zf = s.iter().filter(|q| q.flat).fold(1e9f64, |a, q| a.min(q.z));
                if zf > 1e8 {
                    return Err("Tidak ada string bench datar.".into());
                }
                (zf, Vec::new(), true)
            }
        };
        let est = est_old(s);
        let zref = est.zref;
        self.berm0.set(!est.berms.is_empty());
        let sg = if push { 1.0 } else { -1.0 };
        let f_min = self.pn_f();
        let flat_c: Vec<usize> = (0..s.len()).filter(|&i| s[i].flat && s[i].closed && s[i].pts.len() > 3).collect();
        let mut lv: Vec<f64> = s.iter().filter(|q| q.flat).map(|q| klip::js_round(q.z * 100.0) / 100.0).collect();
        lv.sort_by(|a, b| a.partial_cmp(b).unwrap());
        lv.dedup();
        let w0 = self.ramp_wg().0;
        // cincin acuan: lantai yang dibulatkan
        let mut ref_p: Paths = Vec::new();
        for &i in &fl {
            let q = &s[i];
            ref_p.push(kl.to_c(&q.pts[..q.pts.len() - 1]));
        }
        ref_p = if terbuka { self.penampang(s, fz + 0.5, ktm)? } else { kl.c_bool(&ref_p, &Vec::new(), ClipType::Union) };
        if terbuka && ref_p.is_empty() {
            return Err(format!("Permukaan pit terbuka tidak punya bidang pada RL {} — periksa string lantai (RL terendah).", klip::f1(fz)));
        }
        {
            let c0 = kl.cor.get();
            kl.cor.set(Sudut::Round);
            let rr = w0.max(d + 5.0);
            let a0 = kl.c_off(&kl.c_off(&ref_p, rr), -rr);
            let ro = (rr * 0.5).min(7.5);
            let a0 = kl.c_off(&kl.c_off(&a0, -ro), ro);
            kl.cor.set(c0);
            if !a0.is_empty() {
                ref_p = a0;
            }
        }
        let rf: Vec<Vec<P2>> = ref_p.iter().filter(|r| c_area(r) > 0.0).map(|r| kl.ring_of(r)).collect();
        let mut zr: Option<Vec<Vec<P2>>> = zona.filter(|z| !z.is_empty()).map(|z| z.iter().map(|r| kl.ring_of(&kl.to_c(r))).collect());
        let mut tt = (2.0 * d).max(20.0);
        // Kuas Dinding: lingkaran di titik sapuan yang diproyeksikan ke tepi lantai (acuan kolom), transisi ½ jari-jari
        if let Some((titik, r)) = kuas.filter(|_| !rf.is_empty()) {
            let c: Paths = titik
                .iter()
                .filter_map(|p| near(&rf, *p))
                .map(|q| {
                    let l: Vec<P2> = (0..24)
                        .map(|k| {
                            let t = k as f64 / 24.0 * 2.0 * std::f64::consts::PI;
                            [q[0] + r * jsmath::cos(t), q[1] + r * jsmath::sin(t)]
                        })
                        .collect();
                    kl.to_c(&l)
                })
                .collect();
            if c.is_empty() {
                return Err("Sapuan kuas tidak mengenai dinding pit.".into());
            }
            zr = Some(kl.c_bool(&c, &Vec::new(), ClipType::Union).iter().filter(|r| c_area(r) > 0.0).map(|r| kl.ring_of(r)).collect());
            tt = 8f64.max(0.5 * r);
        }
        let w = |p: P2| -> f64 {
            let Some(zr) = &zr else { return 1.0 };
            if zr.iter().any(|r| in_poly(p, r)) {
                return 1.0;
            }
            let mut m = 1e9f64;
            for r in zr {
                for i in 0..r.len() {
                    m = m.min(seg_d(p, r[i], r[(i + 1) % r.len()]));
                }
            }
            0f64.max(1.0 - m / tt)
        };
        let vec_ = |p: P2| -> P2 {
            if rf.is_empty() {
                return [0.0, 0.0];
            }
            let q = near(&rf, p).unwrap();
            let (mut dx, mut dy) = (p[0] - q[0], p[1] - q[1]);
            let mut l = hypot(dx, dy);
            let inside = rf.iter().any(|r| in_poly(p, r));
            if l < 0.5 {
                let mut bd = 1e18;
                let mut nn = [0.0, 0.0];
                for r in &rf {
                    for k in 0..r.len() {
                        let (a, b) = (r[k], r[(k + 1) % r.len()]);
                        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
                        let l2 = ex * ex + ey * ey;
                        let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
                        let t = 0f64.max(1f64.min(((p[0] - a[0]) * ex + (p[1] - a[1]) * ey) / l2));
                        let e = hypot(p[0] - a[0] - ex * t, p[1] - a[1] - ey * t);
                        if e < bd {
                            bd = e;
                            let ll = l2.sqrt();
                            nn = [ey / ll, -ex / ll];
                        }
                    }
                }
                let mut ar = 0.0;
                for r in &rf {
                    for k in 0..r.len() {
                        let (a, b) = (r[k], r[(k + 1) % r.len()]);
                        ar += a[0] * b[1] - b[0] * a[1];
                    }
                }
                if ar < 0.0 {
                    nn = [-nn[0], -nn[1]];
                }
                dx = nn[0];
                dy = nn[1];
                l = 1.0;
            } else if inside {
                dx = -dx;
                dy = -dy;
            }
            let ww = w(q) * sg * d / l;
            [dx * ww, dy * ww]
        };
        const SO: [[f64; 2]; 9] = [[0.0, 0.0], [5.0, 0.0], [-5.0, 0.0], [0.0, 5.0], [0.0, -5.0], [3.5, 3.5], [-3.5, 3.5], [3.5, -3.5], [-3.5, -3.5]];
        let vec_s = |p: P2| -> P2 {
            let mut sc = 1.0;
            if let Some(q) = near(&rf, p) {
                sc = 1f64.max(6f64.min(0.3 * hypot(p[0] - q[0], p[1] - q[1]) / 5.0));
            }
            let (mut x, mut y) = (0.0, 0.0);
            for o in SO {
                let v = vec_([p[0] + o[0] * sc, p[1] + o[1] * sc]);
                x += v[0];
                y += v[1];
            }
            [x / 9.0, y / 9.0]
        };
        let vz = |p: P2| -> bool {
            let v = vec_s(p);
            hypot(v[0], v[1]) < 1e-6
        };
        let smooth = |v: &[P2]| -> Vec<P2> {
            let n = v.len() as i64;
            (0..n)
                .map(|i| {
                    let (mut x, mut y) = (0.0, 0.0);
                    for k in -4..=4 {
                        let j = ((i + k) % n + n) % n;
                        x += v[j as usize][0];
                        y += v[j as usize][1];
                    }
                    [x / 9.0, y / 9.0]
                })
                .collect()
        };
        let ks: Vec<KtS> = s.iter().map(|q| KtS { t: "old", flat: q.flat, closed: q.closed, z: q.z, pts: &q.pts }).collect();
        let mou = kt::kt_mouth_segs(&ks);
        let mut ns: Vec<Ns> = Vec::new();
        let mut moved = vec![false; s.len()];
        for &si in &flat_c {
            let q = &s[si];
            let t = if fl.contains(&si) { "floor" } else { "old" };
            let src = &q.pts[..q.pts.len() - 1];
            let m = src.len();
            let still: Vec<bool> = src.iter().map(|p| vz([p[0], p[1]])).collect();
            let mut dense: Vec<P3> = Vec::new();
            for i in 0..m {
                let (a, b) = (src[i], src[(i + 1) % m]);
                if (still[i] && still[(i + 1) % m]) || mou.get(&si).is_some_and(|h| h.contains(&(i + 1))) {
                    dense.push([a[0], a[1], q.z]);
                    continue;
                }
                let mut dq = densify(&[[a[0], a[1], q.z], [b[0], b[1], q.z]], 2.0);
                dq.pop();
                dense.extend(dq);
            }
            let v: Vec<P2> = dense.iter().map(|p| vec_s([p[0], p[1]])).collect();
            // tali mulut jalan ikut digeser → dicatat supaya tetap dikenali sebagai tali (a92 KTM)
            if let Some(h) = mou.get(&si) {
                let mut ii: Vec<usize> = h.iter().copied().collect();
                ii.sort_unstable();
                for i1 in ii {
                    let (a, b) = (q.pts[i1 - 1], q.pts[i1]);
                    let (va, vb) = (vec_s([a[0], a[1]]), vec_s([b[0], b[1]]));
                    kt::ktm_add(ktm, [a[0] + va[0], a[1] + va[1]], [b[0] + vb[0], b[1] + vb[1]], q.z);
                }
            }
            let mv = v.iter().fold(0f64, |a, x| a.max(hypot(x[0], x[1])));
            moved[si] = true;
            if mv < 0.01 {
                ns.push(Ns { t, z: q.z, pts: q.pts.clone(), flat: true, pure: true, closed: true, area: q.area });
                continue;
            }
            let raw: Vec<P2> = dense.iter().zip(&v).map(|(p, x)| [p[0] + x[0], p[1] + x[1]]).collect();
            let q0 = vec![kl.to_c(&raw)];
            let a0 = c_area(&q0[0]).abs();
            let qq = c_clean(&kl.simplify(&q0), 0.0);
            if qq.len() == 1 && (c_area(&qq[0]).abs() - a0).abs() <= 0.5 && qq[0].len() as f64 >= 0.98 * raw.len() as f64 - 2.0 {
                let mut p3: Vec<P3> = raw.iter().map(|p| [p[0], p[1], q.z]).collect();
                p3.push(p3[0]);
                ns.push(Ns { t, z: q.z, pts: p3, flat: true, pure: true, closed: true, area: a0 });
                continue;
            }
            let td = self.tidy(&Rc::new(qq));
            for r in td.iter().filter(|r| c_area(r).abs() > 1.0) {
                ns.push(Ns { t, z: q.z, pts: kl.ring_pts(r, q.z), flat: true, pure: true, closed: true, area: c_area(r).abs() });
            }
        }
        // shrinkage melebihi lebar lantai setempat
        if !push {
            let fr: Vec<usize> = flat_c.iter().copied().filter(|i| fl.contains(i)).collect();
            if !fr.is_empty() {
                let pre: Vec<(f64, Vec<P3>, Vec<P2>)> = fr
                    .iter()
                    .map(|&i| {
                        let q = &s[i];
                        let mut src: Vec<P3> = q.pts[..q.pts.len() - 1].iter().map(|p| [p[0], p[1], q.z]).collect();
                        src.push(src[0]);
                        let mut dn = densify(&src, 2.0);
                        dn.pop();
                        let v = smooth(&dn.iter().map(|p| vec_([p[0], p[1]])).collect::<Vec<_>>());
                        (q.z, dn, v)
                    })
                    .collect();
                let ar = |k: f64| -> f64 {
                    let mut a = 0.0;
                    for (_, dn, v) in &pre {
                        let pts: Vec<P2> = dn.iter().zip(v).map(|(p, x)| [p[0] + x[0] * k, p[1] + x[1] * k]).collect();
                        let qq = c_clean(&kl.simplify(&vec![kl.to_c(&pts)]), 0.0);
                        let td = self.tidy(&Rc::new(qq));
                        for r in td.iter().filter(|r| c_area(r).abs() > 1.0) {
                            a += c_area(r).abs();
                        }
                    }
                    a
                };
                let st = 0.5f64.max(d / 40.0);
                let mut am = ar(0.0);
                let mut dm = 0.0;
                let mut x = st;
                while x <= d + 1e-6 {
                    let a = ar(x / d);
                    if a < am - 0.5 {
                        am = a;
                        dm = x;
                    }
                    x += st;
                }
                if dm < d - 1f64.max(0.1 * d) {
                    let rec = 0.5f64.max((dm * 0.9 * 2.0).floor() / 2.0);
                    if kuas.is_some() {
                        return Err(format!("Sapuan tarik {} m terlalu kuat untuk bentuk lantai di bawah kuas: lantai di bagian tersempit tidak muat ditarik sejauh itu (lantai terkecil tercapai pada ±{} m).\n\nSaran: kekuatan per sapuan {} m, lalu sapukan lagi bila perlu, atau perkecil jari-jari kuas supaya tidak mengenai ujung lantai yang sempit.", klip::f1(d), klip::f1(dm), klip::f1(rec)));
                    }
                    return Err(format!("Shrinkage {} m terlalu besar untuk bentuk lantai di dalam poligon: lantai di bagian tersempit tidak muat digeser sejauh itu, sehingga string lantai saling menumpuk dan pit justru tidak menyempit (lantai terkecil tercapai pada ±{} m).\n\nSaran: pakai shrinkage {} m. Bila perlu lebih sempit, klik Jadikan dasar lalu ulangi shrinkage dengan jarak yang sama, atau perkecil poligon batas supaya tidak mencakup ujung lantai yang sempit.", klip::f1(d), klip::f1(dm), klip::f1(rec)));
                }
            }
        }
        // lantai minimum
        let fl_ns: Vec<usize> = (0..ns.len()).filter(|&i| (ns[i].z - fz).abs() < 0.05).collect();
        if fl_ns.is_empty() && !terbuka {
            return Err("Lantai habis — jarak terlalu besar.".into());
        }
        if !push && f_min > 0.0 && !fl_ns.is_empty() {
            let fp: Paths = fl_ns.iter().map(|&i| kl.to_c(&ns[i].pts[..ns[i].pts.len() - 1])).collect();
            if kl.c_off(&fp, -f_min / 2.0 + 0.01).is_empty() {
                return Err(format!("Lantai baru lebih sempit dari lantai minimum {} m — kurangi jarak.", f_min));
            }
        }
        let a_f: f64 = fl_ns.iter().map(|&i| ns[i].area).sum();
        let a_f0: f64 = fl.iter().map(|&i| s[i].area).sum();
        // 2. string jalan / miring / terbuka
        struct Ek {
            x: f64,
            y: f64,
            z: f64,
            n: usize,
            sx: f64,
            sy: f64,
            v: P2,
        }
        let mut ek: Vec<Ek> = Vec::new();
        for (si, q) in s.iter().enumerate() {
            if moved[si] || q.pts.len() < 2 {
                continue;
            }
            for p in [q.pts[0], q.pts[q.pts.len() - 1]] {
                let c = match ek.iter().position(|e| (e.z - p[2]).abs() < 0.6 && hypot(e.x - p[0], e.y - p[1]) < 1.0) {
                    Some(i) => i,
                    None => {
                        ek.push(Ek { x: p[0], y: p[1], z: p[2], n: 0, sx: 0.0, sy: 0.0, v: [0.0, 0.0] });
                        ek.len() - 1
                    }
                };
                ek[c].sx += p[0];
                ek[c].sy += p[1];
                ek[c].n += 1;
            }
        }
        for c in ek.iter_mut() {
            c.v = vec_([c.sx / c.n as f64, c.sy / c.n as f64]);
        }
        let end_v = |p: P3| -> Option<P2> {
            let c = ek.iter().find(|e| (e.z - p[2]).abs() < 0.6 && hypot(e.x - p[0], e.y - p[1]) < 1.0)?;
            if c.n > 1 { Some(c.v) } else { None }
        };
        let mut pair: Vec<(usize, usize)> = Vec::new();
        let mut pair_of: HashMap<usize, usize> = HashMap::new();
        for (si, q) in s.iter().enumerate() {
            if moved[si] {
                continue;
            }
            let n = q.pts.len();
            let cl0 = q.closed && hypot(q.pts[0][0] - q.pts[n - 1][0], q.pts[0][1] - q.pts[n - 1][1]) < 0.5;
            let mut vs: Vec<P2> = q.pts.iter().map(|p| vec_s([p[0], p[1]])).collect();
            if !cl0 && !ek.is_empty() {
                let (e0, e1) = (end_v(q.pts[0]), end_v(q.pts[n - 1]));
                if e0.is_some() || e1.is_some() {
                    vs = vs
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            let mut r = *v;
                            let t0 = 1f64.min(i as f64 / 4.0);
                            let t1 = 1f64.min((n - 1 - i) as f64 / 4.0);
                            if let Some(e) = e0 {
                                if t0 < 1.0 {
                                    r = [e[0] * (1.0 - t0) + r[0] * t0, e[1] * (1.0 - t0) + r[1] * t0];
                                }
                            }
                            if let Some(e) = e1 {
                                if t1 < 1.0 {
                                    r = [e[0] * (1.0 - t1) + r[0] * t1, e[1] * (1.0 - t1) + r[1] * t1];
                                }
                            }
                            r
                        })
                        .collect();
                }
            }
            let mut np: Vec<P3> = q.pts.iter().zip(&vs).map(|(p, v)| [p[0] + v[0], p[1] + v[1], p[2]]).collect();
            if q.closed && np.len() > 2 {
                let (a, b) = (q.pts[0], q.pts[n - 1]);
                if hypot(a[0] - b[0], a[1] - b[1]) < 0.5 {
                    let l = np.len() - 1;
                    np[l] = np[0];
                }
            }
            ns.push(Ns { t: "old", z: q.z, pts: np, flat: q.flat, pure: q.pure, closed: q.closed, area: q.area });
            pair.push((si, ns.len() - 1));
            pair_of.insert(si, ns.len() - 1);
        }
        // 2b. ujung potongan yang menempel ke string lain dikunci ke posisi baru pasangannya
        for &(s0, s1) in &pair {
            let q0 = &s[s0];
            if q0.closed || q0.pts.len() < 2 {
                continue;
            }
            let m = q0.pts.len();
            for e in [0, m - 1] {
                let p = q0.pts[e];
                let mut best: Option<(f64, usize)> = None;
                for (oi, o) in s.iter().enumerate() {
                    if oi == s0 {
                        continue;
                    }
                    let (dd, _) = near_seg(&o.pts, p, o.closed);
                    if dd < 1.0 && best.is_none_or(|b| dd < b.0) {
                        best = Some((dd, oi));
                    }
                }
                let Some((_, bo)) = best else { continue };
                let vp = vec_([p[0], p[1]]);
                let tp = [p[0] + vp[0], p[1] + vp[1], p[2]];
                let cand: Vec<usize> = if moved[bo] {
                    (0..ns.len()).filter(|&i| ns[i].pure && (ns[i].z - s[bo].z).abs() < 0.05).collect()
                } else {
                    pair_of.get(&bo).copied().into_iter().collect()
                };
                let mut tg: Option<(f64, P2)> = None;
                for c in cand {
                    let (dd, q) = near_seg(&ns[c].pts, tp, ns[c].closed);
                    if let Some(q) = q {
                        if dd < 4.0 && tg.is_none_or(|t| dd < t.0) {
                            tg = Some((dd, q));
                        }
                    }
                }
                let Some((_, tq)) = tg else { continue };
                let sp = &mut ns[s1].pts;
                let (dx, dy) = (tq[0] - sp[e][0], tq[1] - sp[e][1]);
                let km = 1usize.max(5usize.min(m / 2));
                for k in 0..km {
                    let i = if e != 0 { m - 1 - k } else { k };
                    let f = 1.0 - k as f64 / km as f64;
                    sp[i] = [sp[i][0] + dx * f, sp[i][1] + dy * f, sp[i][2]];
                }
            }
        }
        // 2c. gelombang kecil sisa geser: dihaluskan setempat
        let mut lk: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (qi, q) in ns.iter().enumerate() {
            for p in &q.pts {
                let v = lk.entry(lkk(*p)).or_default();
                if !v.contains(&qi) {
                    v.push(qi);
                }
            }
        }
        let wv_relax = |ns: &mut Vec<Ns>, qi: usize| -> usize {
            let q = &ns[qi];
            if q.pts.len() < 6 {
                return 0;
            }
            let n = q.pts.len();
            let cl = n > 3 && hypot(q.pts[0][0] - q.pts[n - 1][0], q.pts[0][1] - q.pts[n - 1][1]) < 1e-6;
            let mut r = wv_string_x(&q.pts, cl);
            if r.0 == 0 {
                return 0;
            }
            let mut pp = q.pts.clone();
            let n0 = r.0;
            let mut it = 0;
            while it < 8 && r.0 > 0 {
                let Some(xx) = r.1 else { break };
                let m = if cl { pp.len() - 1 } else { pp.len() };
                for _ in 0..(3 + 2 * it) {
                    let mut nn = pp.clone();
                    for i in 0..m {
                        if !cl && (i == 0 || i == m - 1) {
                            continue;
                        }
                        let p = pp[i];
                        if hypot(p[0] - xx[0], p[1] - xx[1]) > 8.0 {
                            continue;
                        }
                        let (a, b) = (pp[(i + m - 1) % m], pp[(i + 1) % m]);
                        nn[i][0] = 0.25 * a[0] + 0.5 * p[0] + 0.25 * b[0];
                        nn[i][1] = 0.25 * a[1] + 0.5 * p[1] + 0.25 * b[1];
                    }
                    if cl {
                        let l = nn.len() - 1;
                        nn[l] = nn[0];
                    }
                    pp = nn;
                }
                r = wv_string_x(&pp, cl);
                it += 1;
            }
            if r.0 < n0 {
                let o = std::mem::replace(&mut ns[qi].pts, pp.clone());
                if ns[qi].closed && ns[qi].flat {
                    ns[qi].area = ring_area(&pp);
                }
                for i in 0..o.len() {
                    let Some(v) = lk.get(&lkk(o[i])) else { continue };
                    if v.len() < 2 || ((o[i][0] - pp[i][0]).abs() < 1e-9 && (o[i][1] - pp[i][1]).abs() < 1e-9) {
                        continue;
                    }
                    for &oi in v {
                        if oi == qi {
                            continue;
                        }
                        for wpt in ns[oi].pts.iter_mut() {
                            if (wpt[0] - o[i][0]).abs() < 0.06 && (wpt[1] - o[i][1]).abs() < 0.06 && (wpt[2] - o[i][2]).abs() < 0.6 {
                                *wpt = [pp[i][0], pp[i][1], wpt[2]];
                            }
                        }
                    }
                }
            }
            r.0
        };
        for qi in 0..ns.len() {
            {
                let q = &ns[qi];
                if !q.flat || !q.closed || !q.pure || q.pts.len() < 8 {
                    continue;
                }
            }
            let mut w0 = wv_string_x(&ns[qi].pts, true).0;
            if w0 == 0 {
                continue;
            }
            if ns[qi].t != "floor" {
                w0 = wv_relax(&mut ns, qi);
                if w0 == 0 {
                    continue;
                }
            }
            let q = &ns[qi];
            let c = vec![kl.to_c(&q.pts[..q.pts.len() - 1])];
            let a0 = c_area(&c[0]).abs();
            let k0 = kl.cor.get();
            kl.cor.set(Sudut::Miter);
            let mut best: Option<(usize, f64, Vec<P3>, f64)> = None;
            for r in [2.0, 3.0, 4.0, 6.0] {
                for ord in [1.0, -1.0] {
                    let a = kl.c_off(&kl.c_off(&c, ord * r), -ord * r);
                    let a = kl.c_off(&kl.c_off(&a, -ord * r), ord * r);
                    let mut a: Paths = a.into_iter().filter(|x| c_area(x) > 0.0).collect();
                    a.sort_by(|x, y| c_area(y).partial_cmp(&c_area(x)).unwrap());
                    if a.is_empty() {
                        continue;
                    }
                    let a1 = c_area(&a[0]).abs();
                    if (a1 - a0).abs() > 0.015 * a0 {
                        continue;
                    }
                    let p = kl.ring_pts(&a[0], q.z);
                    let w1 = wv_string_x(&p, true).0;
                    if w1 < w0 && best.as_ref().is_none_or(|b| w1 < b.0 || (w1 == b.0 && (a1 - a0).abs() < b.1)) {
                        best = Some((w1, (a1 - a0).abs(), p, a1));
                    }
                }
                if best.as_ref().is_some_and(|b| b.0 == 0) {
                    break;
                }
            }
            kl.cor.set(k0);
            if let Some((_, _, p, a)) = best {
                ns[qi].pts = p;
                ns[qi].area = a;
            }
        }
        for qi in 0..ns.len() {
            if ns[qi].t == "floor" {
                continue;
            }
            wv_relax(&mut ns, qi);
        }
        // 3. Push Back: bench tambahan ke atas bila crest teratas kini di dalam batuan
        let mut up: Vec<super::bangkit::BenchK> = Vec::new();
        let mut rl = 0.0;
        let mut ms = None;
        let (mut rw, mut rg) = self.ramp_wg();
        let mut mode = self.k.rpat.clone();
        if push && self.ada_topo() && !lv.is_empty() {
            let zt = lv[lv.len() - 1];
            let tc: Paths = ns.iter().filter(|q| q.closed && (q.z - zt).abs() < 0.05).map(|q| kl.to_c(&q.pts[..q.pts.len() - 1])).collect();
            if !tc.is_empty() && !self.crest_out(&tc, zt) {
                let mut best: Option<P3> = None;
                for q in &ns {
                    if q.pure || q.closed {
                        continue;
                    }
                    for p in &q.pts {
                        if best.is_none_or(|b| p[2] > b[2]) {
                            best = Some(*p);
                        }
                    }
                }
                let mut v: Option<P2> = None;
                if let Some(b) = best {
                    ms = ramp_measure(s, zt + 80.0, [b[0], b[1]]);
                    if let Some(m) = &ms {
                        if m.g.is_finite() && m.g > 0.02 && m.g < 0.3 {
                            rg = m.g;
                        }
                        if m.w.is_finite() && m.w > 4.0 && m.w < 40.0 {
                            rw = m.w;
                        }
                        mode = m.mode.to_string();
                        v = Some(m.v);
                    }
                }
                let tcp: super::Poli = Rc::new(tc);
                self.az_pasang(&tcp);
                let mut rk: Vec<Ramp> = Vec::new();
                if let (Some(b), Some(vv)) = (best, v) {
                    if (b[2] - zt).abs() < 1.5 {
                        let (pt, dir) = self.dir_from_vec(&tcp, [b[0], b[1]], vv);
                        let mut r = Ramp::baru("A");
                        r.ai = 0;
                        r.pt = Some(pt);
                        r.strike = Some(vv);
                        r.dir = dir;
                        r.sb_end = false;
                        r.on = true;
                        r.first = Some(false);
                        rk.push(r);
                    }
                }
                self.rp_o.set(Some((rw, rg)));
                *self.mode_o.borrow_mut() = Some(mode.clone());
                let o = OpsiBs { zref, zmax: f64::NAN, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
                let mut st = St { up: true, p: tcp, z: zt, k: None, fc: None, pend: Default::default() };
                let hasil = (|| -> Result<(), String> {
                    for _ in 0..60 {
                        let r = self.bench_step_j(&st, &rk, &o)?;
                        let Some(bench) = r.bench else { break };
                        let stop = r.stop.is_some() || self.crest_out(&bench.crest, bench.zc);
                        up.push(bench);
                        if stop {
                            break;
                        }
                        let Some(nx) = r.next else { break };
                        st = nx;
                        rk = r.ramps;
                    }
                    Ok(())
                })();
                self.rp_o.set(None);
                *self.mode_o.borrow_mut() = None;
                hasil?;
                if !up.is_empty() {
                    for q in string::bench_strings(self, &mut up, &[]) {
                        if !(q.t == "toe" && (q.z - zt).abs() < 0.05) {
                            ns.push(Ns { t: q.t, z: q.z, pts: q.pts, flat: false, pure: false, closed: false, area: 0.0 });
                        }
                    }
                    for b in &up {
                        for r in &b.roads {
                            for i in 1..r.inn.len() {
                                rl += hypot(r.inn[i][0] - r.inn[i - 1][0], r.inn[i][1] - r.inn[i - 1][1]);
                            }
                        }
                    }
                }
            }
        }
        let fs: Vec<StrK> = ns
            .iter()
            .filter(|q| terbuka || q.closed)
            .map(|q| {
                let mut k = StrK::new(q.t, q.z, q.pts.clone());
                k.old_flat = Some(q.flat);
                k.old_closed = q.closed;
                k
            })
            .collect();
        let foot = self.foot_of_old(&fs)?;
        let mut zmin = 1e9f64;
        for q in &ns {
            for p in &q.pts {
                zmin = zmin.min(p[2]);
            }
        }
        Ok(HasilEdit {
            h2: None,
            s: ns.iter().map(|q| (q.t.to_string(), q.z, q.pts.clone(), q.flat, q.closed)).collect(),
            foot,
            zmin,
            n: up.len(),
            n_baru: 0,
            up: up.len(),
            delta: d,
            zstop: fz,
            ms,
            mode,
            rp: (rw, rg),
            warn: if terbuka && push { vec!["Pit terbuka: bench tambahan di atas crest lama tidak dibuat otomatis. Periksa crest teratas terhadap topografi.".into()] } else { Vec::new() },
            est,
            rl,
            a_f,
            a_f0,
            sump_sb: String::new(),
        })
    }
}

/// Push Back (`push` = true) / Shrinkage pit lama `l` sejauh `d` m, opsional hanya di dalam poligon `zona`.
/// `ktm` = catatan tali mulut jalan sesi (a92 KTM), bertambah tiap pemanggilan (juga bila gagal sesudah cincin digeser).
pub fn ubah_ukuran(pj: &serde_json::Value, l: &[Vec<P3>], push: bool, d: f64, zona: Option<&[Vec<P2>]>, ktm: &mut Vec<KtM>) -> Result<HasilEdit, String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let s = m.old_s(l);
    m.run_resize(&s, push, d, zona, None, ktm)
}

/// Kuas Dinding (a14 `pdApply`): sapuan kuas `titik` berjari-jari `r` m mendorong (`push`) / menarik dinding sejauh `d` m.
/// Batas bawah nilai seperti HTML: d ≥ 0,5 m, r ≥ 3 m; sapuan dirapatkan 2 m.
pub fn sapu_kuas(pj: &serde_json::Value, l: &[Vec<P3>], push: bool, d: f64, r: f64, titik: &[P2], ktm: &mut Vec<KtM>) -> Result<HasilEdit, String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let s = m.old_s(l);
    let p: Vec<P3> = titik.iter().map(|p| [p[0], p[1], 0.0]).collect();
    let p: Vec<P2> = densify(&p, 2.0).iter().map(|p| [p[0], p[1]]).collect();
    m.run_resize(&s, push, d.max(0.5), None, Some((&p, r.max(3.0))), ktm)
}
