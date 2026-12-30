//! Jalan tambang (tahap 9) — port persis Pit Studio HTML 0.1.39 `web-src-ps/a9_ramp.js`: objek jalan `rm` (`rampsInit`,
//! `areaStart`), `legsFor`, `downRamp` (naik = desain dari dasar, turun = jalan ke dalam `rampInward`), `arcMiter`, `deLoop`,
//! `smoothRing`, `clipRoads`, `rampEnd`, `orientAll`. Pembungkus a92 `downRamp` (`__ROUNDDOWN`) tidak aktif (flag uji).
//!
//! Cabang yang TIDAK diport (tidak tercapai dari Desain baru / jalan ke dalam; bila tercapai → `Err("belum diport: …")`
//! supaya selisih tidak diam-diam): taji jalan bebas (`spur`, `zmaxR`/`zminR` dari Menu Edit / pushback), bibir otomatis mode topo (`autoLip`), titik sambung `pref`
//! (front bulanan Menu Edit), arah `dv`. Flag uji `window.__X` dianggap tidak di-set.
//! a19: pembungkus 1 (jalan bertemu, satu area) diport di `bench_step_j`; pembungkus 2 (gabung antar-area) menunggu tahap 8e.
use super::bangkit::{BenchK, Mesin, Prm};
use super::Poli;
use std::rc::Rc;
use super::klip::{self, Sudut, c_area, hypot, in_poly, ring_at, ring_cum, ring_near};
use crate::clipper::{self, ClipType, Paths};
use std::f64::consts::PI;

pub(crate) type P2 = [f64; 2];
pub(crate) type P3 = [f64; 3];

/// objek jalan `rm` (hanya kunci yang dipakai Desain baru). `None` = kunci tidak ada (undefined) / null.
#[derive(Clone, Debug)]
pub struct Ramp {
    pub ai: usize,
    pub ex: usize,
    pub z0: f64,
    pub nm: String,
    pub pt: Option<P2>,
    pub strike: Option<P2>,
    pub dir: f64,
    pub sb_end: bool,
    /// switchback manual (`rm.sbs`, bench demi bench): jarak dari titik awal ruas bench ini (m)
    pub sbs: Vec<f64>,
    pub on: bool,
    pub auto_lip: bool,
    pub z_e: f64,
    pub act: bool,
    /// `rm.first`: None = undefined, Some(false) sesudah bench pertama
    pub first: Option<bool>,
    pub free: bool,
    /// jalan lurus bebas (rpat free): titik awal `p0`, arah `v`, RL awal `zs`, `done` (sudah keluar ke permukaan)
    pub p0: Option<P2>,
    /// `rm.dv` (stgRamps): arah turun jalan final di pintu masuk → arah jalan ditentukan saat jalan mulai; `rm.toFin` (direncanakan ke jalan final)
    pub dv: Option<P2>,
    pub to_fin: bool,
    pub v: Option<P2>,
    pub zs: f64,
    pub done: bool,
    /// `straight`: jalan bebas saat turun dibuat menempel dinding (mode zig)
    pub straight: bool,
    /// `spur`: ramp lurus dari bibir ke dasar saat turun (a11 auLine); `zminR`: berhenti di RL itu
    pub spur: bool,
    pub zmin_r: f64,
    /// `zmaxR` (drop cut): jalan bebas naik berhenti di RL itu; `pref`: titik sambung jalan utama (front bulanan a12)
    pub zmax_r: f64,
    pub pref: Option<P2>,
    pub run: f64,
    pub ref_: Option<P2>,
    pub band_all: Option<Paths>,
    /// `rm.miss` (staging turun: jalan tidak bertemu ujung atas jalan final, m) dan `rm.adoptFin` (RL adopsi jalan final)
    pub miss: f64,
    pub adopt_fin: f64,
    pub band: Option<Paths>,
    /// `pt2` (ujung tepi luar jalan sebelumnya; dari downRamp berupa [x,y,z])
    pub pt2: Option<Vec<f64>>,
    pub sb_prev: bool,
    pub sb_o: Option<P2>,
    pub sb_v: Option<P2>,
    pub ended: bool,
    pub exit: Option<P3>,
    pub z_top0: f64,
    pub lip: Option<P3>,
    pub legs: Option<usize>,
    pub sbp: Option<Vec<P3>>,
    pub alt: Option<i32>,
    /// `rm.joined`: RL tempat jalan staging menyambung ke jalan pit final (on = false sesudahnya); NaN = tidak
    pub joined: f64,
}

impl Ramp {
    pub(crate) fn baru(nm: &str) -> Ramp {
        Ramp {
            ai: 0,
            ex: 0,
            z0: f64::NAN,
            nm: nm.into(),
            pt: None,
            strike: None,
            dir: 1.0,
            sb_end: false,
            sbs: Vec::new(),
            on: true,
            auto_lip: false,
            z_e: f64::NAN,
            act: false,
            first: None,
            free: false,
            dv: None,
            to_fin: false,
            p0: None,
            v: None,
            zs: f64::NAN,
            done: false,
            straight: false,
            spur: false,
            zmin_r: f64::NAN,
            zmax_r: f64::NAN,
            pref: None,
            run: f64::NAN,
            ref_: None,
            band_all: None,
            miss: 0.0,
            adopt_fin: f64::NAN,
            band: None,
            pt2: None,
            sb_prev: false,
            sb_o: None,
            sb_v: None,
            ended: false,
            exit: None,
            z_top0: f64::NAN,
            lip: None,
            legs: None,
            sbp: None,
            alt: None,
            joined: f64::NAN,
        }
    }
    /// `rm.run || 0`
    fn run0(&self) -> f64 {
        if self.run.is_nan() || self.run == 0.0 { 0.0 } else { self.run }
    }
}

/// badan jalan satu bench (`{in, out, tag}`; `in` = tepi luar, `out` = tepi dalam, berkoordinat [E,N,Z])
#[derive(Clone, Debug)]
pub struct Road {
    pub inn: Vec<P3>,
    pub out: Vec<P3>,
    pub tag: Option<String>,
    /// potongan string jalan pit final yang diadopsi staging (`{in, out: [], fin: true}`)
    pub fin: bool,
    /// `landing`: landasan datar di titik balik switchback antar bench (`{in: lingkaran, out: [], fin: true, landing: true}`)
    pub landing: bool,
}

/// keluaran `downRamp`
pub(crate) struct HasilDr {
    pub add: Paths,
    pub roads: Vec<Road>,
    pub warn: Vec<String>,
    pub rm: Ramp,
}

/// `ringFor(P,pt)` → cincin terdekat (r, c, n.s, n.d, d)
#[derive(Clone)]
pub(crate) struct RingR {
    pub r: Vec<P2>,
    pub c: Vec<f64>,
    pub s: f64,
    pub nd: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcP {
    pub p: P2,
    pub n: P2,
    pub t: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct Leg {
    pub s0: f64,
    pub len: f64,
    pub dir: f64,
    pub k: usize,
    pub d0: f64,
    pub u0: f64,
    pub u1: f64,
}

pub(crate) struct Legs {
    pub legs: Vec<Leg>,
    pub s: f64,
    pub d: f64,
    pub k: usize,
}

/// parameter jalan untuk `legsFor` (`rr` di downRamp)
pub(crate) struct RampLeg {
    pub strike: Option<P2>,
    pub win: f64,
    pub min_leg: f64,
    pub min_tail: f64,
    pub run: f64,
    pub sbs: Vec<f64>,
}

const COS_SB: f64 = 0.766_044_443_118_978; // Math.cos(40*Math.PI/180)

fn jmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}
fn jmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}
/// `x || d` untuk angka
fn or(x: f64, d: f64) -> f64 {
    if x == 0.0 || x.is_nan() { d } else { x }
}
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

pub(crate) fn tan_at(r: &[P2], c: &[f64], s: f64, w: f64) -> P2 {
    let w = or(w, 0.8);
    let a = ring_at(r, c, s - w).0;
    let b = ring_at(r, c, s + w).0;
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let l = or(hypot(x, y), 1.0);
    [x / l, y / l]
}

pub(crate) fn ring_arc(r: &[P2], c: &[f64], s0: f64, len: f64, dir: f64, step: f64) -> Vec<ArcP> {
    klip::ring_arc(r, c, s0, len, dir, step).into_iter().map(|(p, n, t)| ArcP { p, n, t }).collect()
}

/// `pcaDir(pts)`
pub(crate) fn pca_dir(pts: &[P2]) -> P2 {
    let (mut mx, mut my) = (0.0, 0.0);
    for p in pts {
        mx += p[0];
        my += p[1];
    }
    mx /= pts.len() as f64;
    my /= pts.len() as f64;
    let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
    for p in pts {
        let (x, y) = (p[0] - mx, p[1] - my);
        a += x * x;
        b += x * y;
        c += y * y;
    }
    let t = 0.5 * crate::jsmath::atan2(2.0 * b, a - c);
    [super::js_cos(t), super::js_sin(t)]
}

/// `orientAll(A)`: setiap cincin dibalik bila orientasinya negatif
pub(crate) fn orient_all(a: &Paths) -> Paths {
    a.iter()
        .map(|q| {
            let mut c = q.clone();
            if !clipper::orientation(&c) {
                c.reverse();
            }
            c
        })
        .collect()
}

/// `deLoop(P)` (hanya aktif saat jalan ke dalam, mode bersudut): simpul kecil dibuang di tempat, kembalikan indeks pertama
fn de_loop(p: &mut [P2], aktif: bool) -> i64 {
    let mut first: i64 = -1;
    if !aktif {
        return first;
    }
    let n = p.len();
    let mut i = 0usize;
    while n >= 2 && i < n - 2 {
        let (a, b) = (p[i], p[i + 1]);
        let mut j = (n - 2).min(i + 60);
        while j >= i + 2 {
            let (c, d) = (p[j], p[j + 1]);
            let r = [b[0] - a[0], b[1] - a[1]];
            let q = [d[0] - c[0], d[1] - c[1]];
            let den = r[0] * q[1] - r[1] * q[0];
            if den.abs() < 1e-9 {
                j -= 1;
                continue;
            }
            let t = ((c[0] - a[0]) * q[1] - (c[1] - a[1]) * q[0]) / den;
            let u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den;
            let er = 0.6 / or(hypot(r[0], r[1]), 1.0);
            let eq = 0.6 / or(hypot(q[0], q[1]), 1.0);
            if t < -er || t > 1.0 + er || u < -eq || u > 1.0 + eq {
                j -= 1;
                continue;
            }
            let x = [a[0] + r[0] * t, a[1] + r[1] * t];
            for pk in p.iter_mut().take(j + 1).skip(i + 1) {
                *pk = x;
            }
            if first < 0 {
                first = (i + 1) as i64;
            }
            i = j - 1;
            break;
        }
        i += 1;
    }
    first
}

impl<'a> Mesin<'a> {
    /// `rdJoin()`
    pub(crate) fn rd_join(&self) -> Sudut {
        if self.kl.cor.get() == Sudut::Miter && !self.rdtmp.get() { Sudut::Miter } else { Sudut::Round }
    }
    /// `RAMP()` → (W, g)
    pub(crate) fn ramp_wg(&self) -> (f64, f64) {
        (or(self.k.num("rW"), 12.0), jmax(0.02, or(self.k.num("rG"), 10.0) / 100.0))
    }
    /// `rp = o.rp || RAMP()` (benchStep / downRamp / a19)
    pub(crate) fn ramp_o(&self) -> (f64, f64) {
        self.rp_o.get().unwrap_or_else(|| self.ramp_wg())
    }
    /// `rRad()`
    fn r_rad(&self) -> f64 {
        jmax(3.0, or(self.k.num("rR"), self.ramp_wg().0))
    }
    /// `ringFor(P,pt)`
    pub(crate) fn ring_for(&self, p: &Paths, pt: P2) -> Option<RingR> {
        let mut best: Option<(RingR, f64)> = None;
        for path in p {
            if c_area(path) <= 0.0 {
                continue;
            }
            let r = self.kl.ring_of(path);
            let c = ring_cum(&r);
            let (s, nd) = ring_near(&r, &c, pt);
            let d = if in_poly(pt, &r) { nd * 0.5 } else { nd };
            if best.as_ref().is_none_or(|b| d < b.1) {
                best = Some((RingR { r, c, s, nd }, d));
            }
        }
        best.map(|b| b.0)
    }
    /// `smoothRing(P,r)`
    fn smooth_ring(&self, p: &Paths, r: f64) -> Paths {
        if !(r > 0.5) {
            return p.clone();
        }
        let kl = &self.kl;
        let c0 = kl.cor.get();
        kl.cor.set(self.rd_join());
        let s = kl.c_off(&kl.c_off(p, -r), r);
        kl.cor.set(c0);
        let s: Paths = s.into_iter().filter(|q| c_area(q).abs() > 4.0).collect();
        if s.is_empty() { p.clone() } else { s }
    }
    /// `arcMiter(arc,sg)`
    fn arc_miter(&self, arc: Vec<ArcP>, sg: f64) -> Vec<ArcP> {
        if self.rd_join() != Sudut::Miter || arc.len() < 2 {
            return arc;
        }
        let rdinw = self.rdinw.get();
        let mut o = vec![arc[0]];
        for i in 1..arc.len() {
            let (a, b) = (arc[i - 1], arc[i]);
            let c = a.n[0] * b.n[0] + a.n[1] * b.n[1];
            if c < 0.906 && c > -0.5 {
                let m = 10.0;
                let d0 = hypot(b.p[0] - a.p[0], b.p[1] - a.p[1]);
                let d1 = hypot(b.p[0] + sg * b.n[0] * m - a.p[0] - sg * a.n[0] * m, b.p[1] + sg * b.n[1] * m - a.p[1] - sg * a.n[1] * m);
                if d1 > d0 + 0.5 && (sg > 0.0 || !rdinw || ((b.p[0] - a.p[0]) * (b.n[0] - a.n[0]) + (b.p[1] - a.p[1]) * (b.n[1] - a.n[1])) * sg > 0.0) {
                    let t1 = [-a.n[1], a.n[0]];
                    let t2 = [-b.n[1], b.n[0]];
                    let den = t1[0] * t2[1] - t1[1] * t2[0];
                    if den.abs() > 1e-6 {
                        let u = ((b.p[0] - a.p[0]) * t2[1] - (b.p[1] - a.p[1]) * t2[0]) / den;
                        let cp = [a.p[0] + t1[0] * u, a.p[1] + t1[1] * u];
                        if hypot(cp[0] - a.p[0], cp[1] - a.p[1]) <= d0 + 1.0 && hypot(cp[0] - b.p[0], cp[1] - b.p[1]) <= d0 + 1.0 {
                            let k = 1.0 / (1.0 + c);
                            o.push(ArcP { p: cp, n: [(a.n[0] + b.n[0]) * k, (a.n[1] + b.n[1]) * k], t: (a.t + b.t) / 2.0 });
                        }
                    }
                }
            }
            o.push(b);
        }
        o
    }

    /// `legsFor(R,s0,dir,Lr0,ramp,mode,L0,null)` (tanpa batas pit final `okf`)
    pub(crate) fn legs_for(&self, rr: &RingR, s0: f64, dir: f64, lr0: f64, ramp: &RampLeg, zig: bool, l0: f64) -> Legs {
        let l0 = or(l0, 0.0);
        let lr = lr0 + l0;
        let mut legs: Vec<Leg> = Vec::new();
        let per = rr.c[rr.c.len() - 1];
        let (mut used, mut s, mut d, mut k) = (0.0f64, s0, dir, 0usize);
        let mut man: Vec<f64> = ramp.sbs.iter().copied().filter(|&x| x > 1.0 && x < lr - 1.0).collect();
        man.sort_by(f64::total_cmp);
        while used < lr - 1e-6 && legs.len() < 6 {
            let mut len = lr - used;
            if let Some(nm) = man.iter().find(|&&x| x > used + 1.0) {
                len = jmin(len, nm - used);
            }
            if zig && man.is_empty() {
                let rf = match ramp.strike {
                    Some(v) => v,
                    None => {
                        let t = tan_at(&rr.r, &rr.c, s, ramp.win);
                        [t[0] * d, t[1] * d]
                    }
                };
                let (mut al, mut sg) = (false, 1.0);
                let ml = jmax(3.0, or(ramp.min_leg, 0.0));
                let mut x = 0.0;
                while x < len {
                    let t = tan_at(&rr.r, &rr.c, s + d * x, ramp.win);
                    let t = [t[0] * d, t[1] * d];
                    let dt = t[0] * rf[0] + t[1] * rf[1];
                    if !al {
                        if dt.abs() > COS_SB + 0.08 {
                            al = true;
                            sg = sign(dt);
                        }
                    } else if dt * sg < COS_SB {
                        let rn = if k == 0 { or(ramp.run, 0.0) } else { 0.0 };
                        let mt = or(ramp.min_tail, 0.0);
                        if x + rn > ml && (mt == 0.0 || lr - used - (x - 1.0) >= mt) {
                            len = x - 1.0;
                        } else if mt != 0.0 && x + rn > ml {
                            let lt = lr - used - mt;
                            if lt > 1.0 && lt + rn > ml {
                                len = lt;
                            }
                        }
                        break;
                    }
                    x += 1.0;
                }
            }
            len = jmin(len, per * 0.92);
            legs.push(Leg { s0: s, len, dir: d, k, d0: used, u0: jmax(0.0, used - l0) / lr0, u1: jmax(0.0, used + len - l0) / lr0 });
            used += len;
            s += d * len;
            if used < lr - 1e-6 {
                d = -d;
                k += 1;
            }
        }
        Legs { legs, s, d, k }
    }

    /// `downRamp(st,rm,p,rp,mode,z,z0,up,oo)`; `p_st` = st.P. up: z = RL toe, z0 = RL crest (nama JS terbalik).
    /// `oo` = (zref, inward) atau None.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn down_ramp(&self, p_st: &Paths, rm0: &Ramp, p: &Prm, zig0: bool, z: f64, z0: f64, up: bool, oo: Option<(f64, bool)>) -> Result<HasilDr, String> {
        let mut out = HasilDr { add: Vec::new(), roads: Vec::new(), warn: Vec::new(), rm: rm0.clone() };
        let h = p.h;
        // lereng menurut azimut / zona dengan transisi: jarak muka bench berbeda di sepanjang dinding (`a` = terbesar, `af(q)` = di titik cincin)
        let az = self.az_aktif().then(|| self.az_profil(p_st, &self.az_acu(p_st), if up { z + 0.01 } else { z - 0.01 }, true, h, p.a));
        let a = az.as_ref().map_or(p.a, |f| f.iter().flat_map(|q| &q.v).fold(0.0, |m: f64, v| m.max(*v)));
        let af = |q: P2| az.as_ref().map_or(p.a, |f| super::azimut::nilai_di(f, q));
        let (w, g) = self.ramp_o();
        let sg = if up { 1.0 } else { -1.0 };
        let rm_in = rm0;
        let mut lr0 = h / g;
        let mut zs = z;
        let mut hs = h;
        if rm0.ended {
            return Ok(out);
        }
        if rm0.free {
            return Err("belum diport: jalan bebas (rpat free)".into());
        }
        let rmin = self.r_rad();
        let mut rm = rm0.clone();
        if rm.first == Some(false) && !rm.act {
            rm.act = true;
        }
        let kl = &self.kl;
        let pp: Paths = p_st.iter().filter(|q| c_area(q) > 4.0 * w * w).cloned().collect();
        let base_p: &Paths = if pp.is_empty() { p_st } else { &pp };
        let Some(pt) = rm.pt else { return Err("jalan tanpa titik awal".into()) };
        let Some(mut rr) = self.ring_for(base_p, pt) else {
            out.rm = rm;
            return Ok(out);
        };
        let mut rraw = rr.clone();
        if !up && !rm.z_top0.is_finite() {
            rm.z_top0 = z;
        }
        let za = self.a_top();
        if !rm.act && !up && self.ada_topo() {
            let cap = if za.is_finite() { za } else { 1e9 };
            let tzf = |q: P2| {
                let t = self.topo_z(q[0], q[1]);
                if t.is_finite() { t.min(cap) } else { f64::NAN }
            };
            let q: P2;
            let tz: f64;
            if rm.auto_lip {
                // bibir otomatis: titik keliling dengan rata-rata 5 titik topo terendah pada cincin terluas
                let mut best: Option<(Vec<P2>, Vec<f64>, f64, f64, f64)> = None;
                for path in base_p.iter() {
                    if c_area(path) <= 0.0 {
                        continue;
                    }
                    let r = self.kl.ring_of(path);
                    let c = klip::ring_cum(&r);
                    let per = c[c.len() - 1];
                    let n = jmax(8.0, (per / 3.0).ceil()) as usize;
                    let tt: Vec<f64> = (0..n).map(|i| tzf(ring_at(&r, &c, per * i as f64 / n as f64).0)).collect();
                    let (mut ms, mut mt, mut any) = (0.0, 1e18, false);
                    for i in 0..n {
                        let (mut sm, mut k) = (0.0, 0usize);
                        for j in -2i64..=2 {
                            let v = tt[((i as i64 + j) % n as i64 + n as i64) as usize % n];
                            if v.is_finite() {
                                sm += v;
                                k += 1;
                            }
                        }
                        if k > 0 && sm / (k as f64) < mt {
                            mt = sm / k as f64;
                            ms = per * i as f64 / n as f64;
                            any = true;
                        }
                    }
                    if !any {
                        continue;
                    }
                    let aa = c_area(path);
                    if best.as_ref().is_none_or(|b| aa > b.4) {
                        best = Some((r, c, ms, mt, aa));
                    }
                }
                // hanya cincin utama (terluas) yang menentukan
                let Some((r, c, s, t, _)) = best.filter(|b| b.3 > z0 + 0.75) else {
                    out.rm = rm;
                    return Ok(out);
                };
                let (mut s, mut t) = (s, t);
                if let Some(pf) = rm.pref {
                    // titik sambung: di antara titik bibir yang setara, pilih yang terdekat
                    let per = c[c.len() - 1];
                    let n = jmax(8.0, (per / 3.0).ceil());
                    let lim = jmax(t + 0.5, z + 0.3);
                    let mut bd = 1e18f64;
                    for i in 0..n as usize {
                        let sq = per * i as f64 / n;
                        let p = ring_at(&r, &c, sq).0;
                        let tq = tzf(p);
                        if !tq.is_finite() || tq > lim {
                            continue;
                        }
                        let dd = hypot(p[0] - pf[0], p[1] - pf[1]);
                        if dd < bd {
                            bd = dd;
                            s = sq;
                        }
                    }
                    let tt = tzf(ring_at(&r, &c, s).0);
                    if tt.is_finite() {
                        t = tt;
                    }
                }
                q = ring_at(&r, &c, s).0;
                tz = t;
                let (ns, nd) = klip::ring_near(&r, &c, q);
                rr = RingR { r, c, s: ns, nd };
                rraw = rr.clone();
            } else {
                if rm.z_e.is_finite() && z0 >= rm.z_e - 0.75 {
                    out.rm = rm;
                    return Ok(out);
                }
                q = ring_at(&rr.r, &rr.c, rr.s).0;
                let mut t0 = tzf(q);
                if rm.z_e.is_finite() {
                    t0 = jmin(if t0.is_finite() { t0 } else { rm.z_e }, rm.z_e);
                }
                if t0.is_finite() && t0 <= z0 + 0.75 {
                    rm.pt = Some(q);
                    out.rm = rm;
                    return Ok(out);
                }
                tz = t0;
            }
            if tz.is_finite() && tz < z - 0.3 {
                zs = jmax(z0 + 0.75, tz);
                hs = zs - z0;
                lr0 = hs / g;
            }
            if rm.z_top0 > z + 0.01 {
                out.warn.push(format!(
                    "ℹ Jalan {} masuk dari bibir pit RL {}. Bench di atasnya (s/d RL {}) terbuka ke lereng: akses langsung dari permukaan di sisi rendah, tanpa ramp.",
                    rm.nm,
                    klip::f1(zs),
                    klip::f1(rm.z_top0)
                ));
            }
            rm.pt = Some(q);
            rm.lip = Some([q[0], q[1], zs]);
        }
        if !rm.act
            && let Some(dv) = rm.dv
        {
            let t = tan_at(&rr.r, &rr.c, rr.s, 4.0);
            rm.dir = if t[0] * dv[0] + t[1] * dv[1] >= 0.0 { 1.0 } else { -1.0 };
            rm.dv = None;
        }
        let pt = rm.pt.unwrap();
        // switchback antar bench ("sb di ujung" bench sebelumnya): jalan berbalik arah dari samping ujung jalan lama, landasan datar di titik balik
        let sbk = rm.act && rm.sb_prev;
        if sbk {
            rm.pt2 = None;
        }
        let sd = |r: &RingR| if rm.act { jmax(0.0, jmin(3.0 * w, (if in_poly(pt, &r.r) { 1.0 } else { -1.0 }) * -sg * r.nd)) } else { 0.0 };
        let mut dl = sd(&rr);
        let mut ro = jmin(60.0, rmin + dl + a + w / 2.0);
        for _g in 0..5 {
            let mut ps = self.smooth_ring(base_p, ro);
            if up {
                let rc = if self.rd_join() == Sudut::Miter { dl + a + w + 1.0 } else { jmax(ro, dl + a + w + 1.0) };
                let c0 = kl.cor.get();
                kl.cor.set(Sudut::Round);
                let q: Paths = kl.c_off(&kl.c_off(&ps, rc), -rc).into_iter().filter(|q| c_area(q).abs() > 4.0).collect();
                kl.cor.set(c0);
                if !q.is_empty() {
                    ps = q;
                }
            }
            let r2 = self.ring_for(&ps, pt);
            if let Some(r2) = r2
                && r2.nd <= dl + ro * 0.3 + 3.0 + if up { 1.5 * w } else { 0.0 }
                && r2.c[r2.c.len() - 1] >= 0.6 * rraw.c[rraw.c.len() - 1]
            {
                rr = r2;
                break;
            }
            ro *= 0.5;
            if ro < 2.0 {
                break;
            }
        }
        dl = sd(&rr);
        let per = rr.c[rr.c.len() - 1];
        if !up && rm.act && rraw.nd > 2.0 * w {
            out.warn.push(format!("Jalan {} berakhir di RL {} (ujung jalan tidak lagi bersambung ke bench berikutnya).", rm.nm, klip::f1(z)));
            rm.ended = true;
            out.rm = rm;
            return Ok(out);
        }
        if !up && rm.act && rraw.c[rraw.c.len() - 1] < 1.5 * lr0 + 2.0 * w {
            out.warn.push(format!("Jalan {} berakhir di RL {} (dasar pit terlalu kecil untuk ruas jalan berikutnya).", rm.nm, klip::f1(z)));
            rm.ended = true;
            out.rm = rm;
            return Ok(out);
        }
        let mut s0 = rr.s;
        if let Some(band) = rm.band.as_ref().filter(|b| !b.is_empty() && !sbk) {
            let br: Vec<Vec<P2>> = kl.c_off(band, -1.0).iter().filter(|q| c_area(q) > 0.0).map(|q| kl.ring_of(q)).collect();
            for _x in 0..60 {
                let (ap, an, _) = ring_at(&rr.r, &rr.c, s0);
                let c = [ap[0] + sg * an[0] * (dl + w / 2.0), ap[1] + sg * an[1] * (dl + w / 2.0)];
                if !br.iter().any(|r| in_poly(c, r)) {
                    break;
                }
                s0 += rm.dir;
            }
        }
        if lr0 > per * 0.92 * 3.0 {
            out.warn.push(format!("Jalan {}: keliling bench {} m terlalu pendek.", rm.nm, klip::f1(per)));
        }
        let l0 = if rm.act { 0.0 } else { jmax(0.0, or(self.k.num("rL"), 0.0)) };
        let rleg = RampLeg { strike: rm.ref_, win: 8.0, min_leg: jmax(lr0, 3.0 * w), min_tail: 2.0 * w, run: rm.run, sbs: rm.sbs.clone() };
        let mut lring;
        let mut legs: Option<Legs> = None;
        let mut pl: Vec<Pl> = Vec::new();
        let mut zig = zig0;
        if !up && zig && kl.c_width(p_st) < 4.0 * w + or(self.pn_f(), 0.0) {
            zig = false;
        }
        let brb: Vec<Vec<P2>> = match rm.band_all.as_ref().filter(|b| !b.is_empty()) {
            Some(b) => kl.c_off(b, -1.5).iter().filter(|q| c_area(q) > 0.0).map(|q| kl.ring_of(q)).collect(),
            None => Vec::new(),
        };
        let miter = self.rd_join() == Sudut::Miter;
        let cv = !up && self.rdinw.get() && miter;
        for tries in 0..2 {
            lring = lr0;
            for _it in 0..4 {
                let lg_all = self.legs_for(&rr, s0, rm.dir, lring, &rleg, zig, l0);
                let mut npl: Vec<Pl> = Vec::new();
                let mut lc = 0.0;
                for lg in &lg_all.legs {
                    let mut arc = self.arc_miter(ring_arc(&rr.r, &rr.c, lg.s0, lg.len, lg.dir, 1.5), sg);
                    if arc.len() < 2 {
                        continue;
                    }
                    let k = lg.k as f64;
                    if cv {
                        let (mut sc, mut ks) = (0.0, 0usize);
                        for i2 in 1..arc.len() {
                            sc += hypot(arc[i2].p[0] - arc[i2 - 1].p[0], arc[i2].p[1] - arc[i2 - 1].p[1]);
                            if sc >= 3.0 {
                                ks = i2;
                                break;
                            }
                        }
                        for i2 in 0..ks {
                            if arc[i2].n[0] * arc[ks].n[0] + arc[i2].n[1] * arc[ks].n[1] < 0.966 {
                                arc[i2].n = arc[ks].n;
                            }
                        }
                    }
                    let mut e1: Vec<P2> = arc
                        .iter()
                        .map(|q| {
                            let u = jmin(1.0, jmax(0.0, (lg.d0 + lg.len * q.t - l0) / lring));
                            let m = dl + af(q.p) * (1.0 - hs / h + (hs / h) * u) + k * w;
                            [q.p[0] + sg * q.n[0] * m, q.p[1] + sg * q.n[1] * m]
                        })
                        .collect();
                    let mut e2: Vec<P2> = e1.iter().enumerate().map(|(i2, e)| [e[0] + sg * arc[i2].n[0] * w, e[1] + sg * arc[i2].n[1] * w]).collect();
                    let mut kc: i64 = -1;
                    if cv {
                        let n = arc.len();
                        let ext = 2.5 * w + a + 4.0;
                        let post: Vec<ArcP> = if !zig { ring_arc(&rr.r, &rr.c, lg.s0 + lg.dir * lg.len, ext, lg.dir, 1.5).into_iter().skip(1).collect() } else { Vec::new() };
                        let ue = jmin(1.0, jmax(0.0, (lg.d0 + lg.len - l0) / lring));
                        let me = dl + af(arc[arc.len() - 1].p) * (1.0 - hs / h + (hs / h) * ue) + k * w;
                        let mut f1: Vec<P2> = e1.clone();
                        f1.extend(post.iter().map(|q| [q.p[0] + sg * q.n[0] * me, q.p[1] + sg * q.n[1] * me]));
                        let mut f2: Vec<P2> = e2.clone();
                        f2.extend(post.iter().map(|q| [q.p[0] + sg * q.n[0] * (me + w), q.p[1] + sg * q.n[1] * (me + w)]));
                        let mut np = 0usize;
                        if rm.act && npl.is_empty() && !sbk {
                            let t = [-arc[0].n[1] * lg.dir, arc[0].n[0] * lg.dir];
                            let j = (n - 1).min(2);
                            let d = (arc[j].p[0] - arc[0].p[0]) * t[0] + (arc[j].p[1] - arc[0].p[1]) * t[1];
                            let f = if d >= 0.0 { 1.0 } else { -1.0 };
                            let p0 = pt;
                            let q0 = match &rm.pt2 {
                                Some(v) => [v[0], v[1]],
                                None => [p0[0] + sg * arc[0].n[0] * w, p0[1] + sg * arc[0].n[1] * w],
                            };
                            f1.insert(0, [p0[0] - t[0] * f * ext, p0[1] - t[1] * f * ext]);
                            f2.insert(0, [q0[0] - t[0] * f * ext, q0[1] - t[1] * f * ext]);
                            np = 1;
                        }
                        let r1 = f1.clone();
                        let r2 = f2.clone();
                        de_loop(&mut f1, true);
                        de_loop(&mut f2, true);
                        for i2 in 0..n {
                            let (x, y) = (f1[i2 + np], f2[i2 + np]);
                            if kc < 0 && (hypot(x[0] - r1[i2 + np][0], x[1] - r1[i2 + np][1]) > 1e-6 || hypot(y[0] - r2[i2 + np][0], y[1] - r2[i2 + np][1]) > 1e-6) {
                                kc = i2 as i64;
                            }
                            e1[i2] = x;
                            e2[i2] = y;
                        }
                    }
                    let e2d: Vec<P2> = e2.clone();
                    let mut bw: Option<Vec<f64>> = None;
                    let mut g0 = 0.0;
                    let mut gn: Option<P2> = None;
                    if rm.act && npl.is_empty() && !sbk {
                        let mut lb = jmin(25.0, lg.len / 2.0);
                        if miter {
                            let mut ac = 0.0;
                            for i2 in 1..arc.len() {
                                ac += hypot(arc[i2].p[0] - arc[i2 - 1].p[0], arc[i2].p[1] - arc[i2 - 1].p[1]);
                                if arc[i2].n[0] * arc[i2 - 1].n[0] + arc[i2].n[1] * arc[i2 - 1].n[1] < 0.906 {
                                    lb = jmax(8.0, jmin(lb, ac - 1.0));
                                    break;
                                }
                                if ac > lb {
                                    break;
                                }
                            }
                        }
                        let mut no_bl = false;
                        if kc >= 0 {
                            let mut sc = 0.0;
                            for i2 in 1..=(kc as usize) {
                                sc += hypot(arc[i2].p[0] - arc[i2 - 1].p[0], arc[i2].p[1] - arc[i2 - 1].p[1]);
                            }
                            if sc < lb + 1.0 {
                                lb = sc - 0.5;
                                if lb < 1.5 {
                                    no_bl = true;
                                }
                            }
                        }
                        let mut acc = 0.0;
                        let p0 = pt;
                        let q0: Option<P2> = rm.pt2.as_ref().map(|v| [v[0], v[1]]);
                        if !no_bl {
                            let mut bwv = vec![1.0; e1.len()];
                            for i2 in 0..e1.len() {
                                if i2 > 0 {
                                    acc += hypot(arc[i2].p[0] - arc[i2 - 1].p[0], arc[i2].p[1] - arc[i2 - 1].p[1]);
                                }
                                let t = jmin(1.0, acc / lb);
                                let wt = 0.5 - 0.5 * super::js_cos(PI * t);
                                bwv[i2] = wt;
                                if t >= 1.0 && gn.is_none() {
                                    let g = [sg * arc[i2].n[0], sg * arc[i2].n[1]];
                                    gn = Some(g);
                                    let qq = q0.unwrap_or([p0[0] + g[0] * w, p0[1] + g[1] * w]);
                                    g0 = jmax(0.0, jmin(3.0 * w, (e2d[i2][0] - qq[0]) * g[0] + (e2d[i2][1] - qq[1]) * g[1]));
                                }
                                e1[i2] = [p0[0] + (e1[i2][0] - p0[0]) * wt, p0[1] + (e1[i2][1] - p0[1]) * wt];
                                let (mut dx, mut dy) = (sg * arc[i2].n[0], sg * arc[i2].n[1]);
                                if let Some(q0) = q0 {
                                    let l0_ = or(hypot(q0[0] - p0[0], q0[1] - p0[1]), 1.0);
                                    dx = ((q0[0] - p0[0]) / l0_) * (1.0 - wt) + dx * wt;
                                    dy = ((q0[1] - p0[1]) / l0_) * (1.0 - wt) + dy * wt;
                                    let l = or(hypot(dx, dy), 1.0);
                                    dx /= l;
                                    dy /= l;
                                }
                                e2[i2] = [e1[i2][0] + dx * w, e1[i2][1] + dy * w];
                                if t >= 1.0 {
                                    break;
                                }
                            }
                            bw = Some(bwv);
                        }
                    }
                    let c: Vec<P2> = e1.iter().enumerate().map(|(i2, e)| [(e[0] + e2[i2][0]) / 2.0, (e[1] + e2[i2][1]) / 2.0]).collect();
                    let mut cl = vec![0.0];
                    if rm_in.pref.is_some() || (!up && self.k.base.mode == "topo") {
                        // panjang BERSIH pusat jalan: titik bergerigi / mundur tidak menambah panjang (front bulanan & batas topo)
                        let (mut kx, mut ky, mut bs) = (c[0][0], c[0][1], 0.0);
                        for i2 in 1..c.len() {
                            let d = hypot(c[i2][0] - kx, c[i2][1] - ky);
                            cl.push(jmax(cl[i2 - 1], bs + d));
                            if d >= 3.0 {
                                bs += d;
                                (kx, ky) = (c[i2][0], c[i2][1]);
                            }
                        }
                    } else {
                        for i2 in 1..c.len() {
                            cl.push(cl[i2 - 1] + hypot(c[i2][0] - c[i2 - 1][0], c[i2][1] - c[i2 - 1][1]));
                        }
                    }
                    let tot = cl[cl.len() - 1];
                    npl.push(Pl { lg: lg.clone(), arc, e1, e2, e2d, bw, g0, cl, c0: lc, s0x: f64::NAN });
                    lc += tot;
                }
                legs = Some(lg_all);
                pl = npl;
                let need = lr0 + l0;
                if lc >= need - jmin(1.0, 0.05 * lr0) || lc < 1.0 {
                    break;
                }
                lring *= need / lc;
            }
            let mut bad = false;
            if !brb.is_empty() {
                'luar: for o in &pl {
                    if zig && o.lg.k == 0 {
                        continue;
                    }
                    let mut i2 = 0;
                    while i2 < o.e1.len() && !bad {
                        let c = [(o.e1[i2][0] + o.e2[i2][0]) / 2.0, (o.e1[i2][1] + o.e2[i2][1]) / 2.0];
                        if hypot(c[0] - pt[0], c[1] - pt[1]) < 3.0 * w {
                            i2 += 2;
                            continue;
                        }
                        if brb.iter().any(|r| in_poly(c, r)) {
                            bad = true;
                        }
                        i2 += 2;
                    }
                    if bad {
                        break 'luar;
                    }
                }
            }
            let mut why: String = "tidak ada ruang tanpa menumpuk jalan di atasnya".into();
            let mut fold_bad = false;
            if !bad && !up && pl.iter().any(|o| o.lg.k >= 1) {
                let inn: Vec<Vec<P2>> = kl.c_off(p_st, 1.5).iter().filter(|q| c_area(q) > 0.0).map(|q| kl.ring_of(q)).collect();
                let (mut n_out, mut _n_all) = (0, 0);
                for o in &pl {
                    if o.lg.k < 1 {
                        continue;
                    }
                    for i2 in 0..o.e2.len() {
                        _n_all += 1;
                        if !inn.iter().any(|r| in_poly(o.e2[i2], r)) || !inn.iter().any(|r| in_poly(o.e1[i2], r)) {
                            n_out += 1;
                        }
                    }
                }
                if n_out > 1 {
                    bad = true;
                    why = "bench terlalu sempit untuk dua lajur jalan di tikungan balik (switchback)".into();
                }
            }
            if !bad {
                for o in &pl {
                    let mut ix = vec![0usize];
                    for i2 in 1..o.cl.len() {
                        if o.cl[i2] - o.cl[ix[ix.len() - 1]] >= 4.0 || i2 == o.cl.len() - 1 {
                            ix.push(i2);
                        }
                    }
                    let mut ta: Vec<(f64, f64)> = Vec::new();
                    let (mut turn, mut pa, mut rev, mut tot, mut sp, mut sn): (f64, Option<f64>, f64, f64, f64, f64) = (0.0, None, 0.0, 0.0, 0.0, 0.0);
                    for q in 0..ix.len() - 1 {
                        let (i2, j2) = (ix[q], ix[q + 1]);
                        let ax = o.e1[j2][0] - o.e1[i2][0];
                        let ay = o.e1[j2][1] - o.e1[i2][1];
                        let bx = o.e2[i2][0] - o.e1[i2][0];
                        let by = o.e2[i2][1] - o.e1[i2][1];
                        let cx = o.e2[j2][0] - o.e2[i2][0];
                        let cy = o.e2[j2][1] - o.e2[i2][1];
                        let lm = hypot(ax + cx, ay + cy) / 2.0;
                        tot += lm;
                        let sgn = (ax + cx) * by - (ay + cy) * bx;
                        if sgn > 0.0 {
                            sp += lm;
                        } else if sgn < 0.0 {
                            sn += lm;
                        }
                        if hypot(ax, ay) > 1.0 && hypot(cx, cy) > 1.0 && ax * cx + ay * cy < 0.0 {
                            rev += lm;
                        }
                        if lm > 1.0 {
                            let an = crate::jsmath::atan2(ay + cy, ax + cx);
                            if let Some(pa) = pa {
                                let mut da = an - pa;
                                while da > PI {
                                    da -= 2.0 * PI;
                                }
                                while da < -PI {
                                    da += 2.0 * PI;
                                }
                                turn += da.abs();
                                ta.push((da, lm));
                            }
                            pa = Some(an);
                        }
                    }
                    rev += jmin(sp, sn);
                    // tight (front bulanan; batas topo hanya saat lipatan ditolak): berbalik > 150° dalam ≤ 10 m pusat jalan
                    let mut tight = false;
                    if rm_in.pref.is_some() || (!up && self.k.base.mode == "topo" && (self.fold_on.get() || self.k.lipatan)) {
                        for q in 0..ta.len() {
                            let (mut sa, mut sl) = (0.0f64, 0.0);
                            for w in &ta[q..] {
                                sa += w.0;
                                sl += w.1;
                                if sl > 10.0 {
                                    break;
                                }
                                if sa.abs() > 2.6 {
                                    tight = true;
                                    break;
                                }
                            }
                            if tight {
                                break;
                            }
                        }
                    }
                    // fold2: hanya saat pembungkus FOLD a11 mencoba ulang
                    // (FOLD_ON) atau "Tolak lipatan jalan" (rFold)
                    let fold2 = (self.fold_on.get() || self.k.lipatan) && !up && rev > jmax(8.0, 0.15 * tot) && turn > 1.5 * PI;
                    if fold2 || tight {
                        fold_bad = true;
                    }
                    if rev > jmax(12.0, 0.35 * tot) || (zig && turn > 1.6 * PI) || tight || fold2 {
                        bad = true;
                        why = if tight { "ujung pit terlalu sempit untuk tikungan jalan (lebih tajam dari radius putar)" } else { "bench terlalu sempit / berliku untuk ruas jalan berikutnya" }.into();
                        break;
                    }
                }
                if !bad && !pl.is_empty() {
                    let lo = &pl[pl.len() - 1];
                    let lt = lo.c0 + lo.cl[lo.cl.len() - 1];
                    if lt < 0.85 * (lr0 + l0) {
                        bad = true;
                        why = "keliling bench terlalu pendek untuk ruas jalan berikutnya".into();
                    }
                }
            }
            if !bad {
                break;
            }
            if !zig {
                if rm_in.alt.is_none_or(|v| v == 0) {
                    let alt = if !rm_in.act {
                        let mut x = rm_in.clone();
                        x.dir = -x.dir;
                        x.alt = Some(1);
                        Some(x)
                    } else if fold_bad && !sbk && rm_in.pt2.is_some() {
                        let mut x = rm_in.clone();
                        let v = rm_in.pt2.as_ref().unwrap();
                        x.sb_prev = true;
                        x.pt = Some([v[0], v[1]]);
                        x.dir = -x.dir;
                        x.alt = Some(1);
                        Some(x)
                    } else {
                        None
                    };
                    if let Some(alt) = alt {
                        let mut r2 = self.down_ramp(p_st, &alt, p, zig0, z, z0, up, oo)?;
                        if !r2.rm.ended || !r2.roads.is_empty() {
                            r2.rm.alt = Some(0);
                            if rm_in.act && !r2.roads.is_empty() {
                                r2.warn.push(format!(
                                    "ℹ Jalan {} berbalik arah (switchback) di RL {} karena tikungan di depannya terlalu sempit untuk lebar jalan.",
                                    rm.nm,
                                    klip::f1(z)
                                ));
                            }
                            return Ok(r2);
                        }
                    }
                }
                out.warn.push(format!("Jalan {} berakhir di RL {} ({}).", rm.nm, klip::f1(z), why));
                rm.ended = true;
                rm.alt = Some(0);
                out.rm = rm;
                return Ok(out);
            }
            zig = false;
            let _ = tries;
        }
        let legs = legs.unwrap();
        let ltot = if pl.is_empty() { 1.0 } else { pl[pl.len() - 1].c0 + pl[pl.len() - 1].cl[pl[pl.len() - 1].cl.len() - 1] };
        let lgr = jmax(jmax(1.0, ltot - l0), 0.97 * lr0);
        let mut bku = 0.0;
        if let Some((zref, _)) = oo
            && rm_in.act
        {
            let pb = self.p_b(p, z);
            if self.is_berm(z, zref, &pb) {
                bku = or(pb.b, 0.0);
            }
        }
        let mut end: Option<P3> = None;
        let mut end2: Option<P3> = None;
        let mut sbp: Vec<P3> = Vec::new();
        let tag = rm.nm.clone();
        let mut band: Paths = Vec::new();
        if sbk
            && !pl.is_empty()
            && let Some(c0) = rm.sb_o
        {
            // landasan: lingkaran (bersudut: persegi searah jalan) datar di titik balik, mencakup ujung lajur lama & awal lajur baru
            let o = &pl[0];
            let c1 = [(o.e1[0][0] + o.e2[0][0]) / 2.0, (o.e1[0][1] + o.e2[0][1]) / 2.0];
            let cx = (c0[0] + c1[0]) / 2.0 + rm.sb_v.map_or(0.0, |v| v[0] * w * 0.35);
            let cy = (c0[1] + c1[1]) / 2.0 + rm.sb_v.map_or(0.0, |v| v[1] * w * 0.35);
            let r = jmax(w, hypot(c1[0] - c0[0], c1[1] - c0[1]) / 2.0 + w / 2.0);
            let miter = self.rd_join() == Sudut::Miter;
            let bentuk = |r: f64| -> Vec<P2> {
                let mut cir = Vec::new();
                if miter {
                    let v = rm.sb_v.unwrap_or([1.0, 0.0]);
                    let n = [-v[1], v[0]];
                    for (e, f) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        cir.push([cx + (v[0] * e + n[0] * f) * r, cy + (v[1] * e + n[1] * f) * r]);
                    }
                } else {
                    for i2 in 0..24 {
                        let t = (i2 as f64 / 24.0) * PI * 2.0;
                        cir.push([cx + crate::jsmath::cos(t) * r, cy + crate::jsmath::sin(t) * r]);
                    }
                }
                cir
            };
            out.add.push(kl.to_c(&bentuk(r)));
            // tepi landasan yang digambar ditarik masuk satu proyeksi muka bench (a + 0,3 m)
            let mut c2 = bentuk(jmax(0.75 * w, r - a - 0.3));
            c2.push(c2[0]);
            out.roads.push(Road { inn: c2.iter().map(|q| [q[0], q[1], z]).collect(), out: Vec::new(), tag: None, fin: true, landing: true });
            sbp.push([cx, cy, z]);
        }
        // naik: jalan selesai begitu badan jalan mencapai permukaan topografi
        let mut exit_at: Option<(usize, usize, P2, f64)> = None;
        if up && self.ada_topo() && !pl.is_empty() {
            let zf = |o: &Pl, i2: usize| z + h * jmin(1.0, jmax(0.0, (o.c0 + o.cl[i2] - l0) / lgr));
            'cari: for (li, o) in pl.iter().enumerate() {
                for i2 in 0..o.e1.len() {
                    let c = [(o.e1[i2][0] + o.e2[i2][0]) / 2.0, (o.e1[i2][1] + o.e2[i2][1]) / 2.0];
                    let tz = self.topo_z(c[0], c[1]);
                    if tz.is_finite() && zf(o, i2) >= tz - 0.25 {
                        exit_at = Some((li, i2, c, zf(o, i2)));
                        break 'cari;
                    }
                }
            }
            if let Some((li, i2, c, ze)) = exit_at {
                if li == 0 && i2 < 2 {
                    if rm.act {
                        out.warn.push(format!("ℹ Jalan {} keluar ke permukaan di RL {} (ujung atas jalan bertemu topografi).", rm.nm, klip::f1(ze)));
                    } else {
                        out.warn.push(format!(
                            "ℹ Jalan {} tidak diperlukan: titik awal jalan di lantai RL {} sudah di permukaan topografi (lantai terbuka ke lereng).",
                            rm.nm,
                            klip::f1(z)
                        ));
                    }
                    rm.ended = true;
                    rm.exit = Some([c[0], c[1], ze]);
                    out.rm = rm;
                    return Ok(out);
                }
                pl.truncate(li + 1);
                let o = &mut pl[li];
                let n = i2 + 1;
                o.arc.truncate(n);
                o.e1.truncate(n);
                o.e2.truncate(n);
                o.e2d.truncate(n);
                if let Some(b) = o.bw.as_mut() {
                    b.truncate(n);
                }
                o.cl.truncate(n);
                out.warn.push(format!("ℹ Jalan {} keluar ke permukaan di RL {} (ujung atas jalan bertemu topografi).", rm.nm, klip::f1(ze)));
            }
        }
        let npl = pl.len();
        for (oi, o) in pl.iter_mut().enumerate() {
            let k = o.lg.k as f64;
            let (c0, lg_dir) = (o.c0, o.lg.dir);
            let cl = o.cl.clone();
            let zz = |i2: usize| {
                if up { z + h * jmin(1.0, jmax(0.0, (c0 + cl[i2] - l0) / lgr)) } else { zs - hs * jmin(1.0, jmax(0.0, (c0 + cl[i2] - l0) / lgr)) }
            };
            let e1z: Vec<P3> = o.e1.iter().enumerate().map(|(i2, e)| [e[0], e[1], zz(i2)]).collect();
            let e2: Vec<P3> = o.e2.iter().enumerate().map(|(i2, e)| [e[0], e[1], zz(i2)]).collect();
            if bku > 0.0 {
                let (q, e) = (o.arc[0], o.e2[0]);
                o.s0x = (e[0] - q.p[0]) * sg * q.n[0] + (e[1] - q.p[1]) * sg * q.n[1] + bku + af(q.p) + 0.3;
            }
            let arc = &o.arc;
            let inn: Vec<P2> = o.e1.iter().enumerate().map(|(i2, e)| {
                let a = af(arc[i2].p);
                [e[0] - sg * arc[i2].n[0] * a * 0.6, e[1] - sg * arc[i2].n[1] * a * 0.6]
            }).collect();
            let mut outr: Vec<P2> = e2
                .iter()
                .enumerate()
                .map(|(i2, e)| {
                    let u = (z - zz(i2)).abs() / h;
                    let a = af(arc[i2].p);
                    let d = a * (1.0 - u) + 0.3;
                    if bku > 0.0 && o.s0x.is_finite() {
                        let q = arc[i2];
                        let se = (e[0] - q.p[0]) * sg * q.n[0] + (e[1] - q.p[1]) * sg * q.n[1] + d;
                        let srk = dl + a + (k + 1.0) * w + 0.3;
                        let tg = o.s0x + (srk - o.s0x) * u;
                        let wt = o.bw.as_ref().map(|b| b[i2]).unwrap_or(1.0);
                        let g = jmin(bku, or(o.g0, 0.0));
                        let cap = jmax(g * (1.0 - wt), (bku - g) * (1.0 - u)) + 0.25;
                        let ex = jmin(cap, jmax(0.0, tg - se));
                        return [e[0] + sg * q.n[0] * (d + ex), e[1] + sg * q.n[1] * (d + ex)];
                    }
                    [e[0] + sg * arc[i2].n[0] * d, e[1] + sg * arc[i2].n[1] * d]
                })
                .collect();
            outr.reverse();
            let mut bq: Vec<P2> = inn;
            bq.extend(outr);
            if !up && oo.is_some_and(|x| x.1) && !rm_in.act && oi == 0 && o.e1.len() > 2 {
                let e1 = &o.e1;
                let j = (e1.len() - 1).min(4);
                let (mut tx, mut ty) = (e1[j][0] - e1[0][0], e1[j][1] - e1[0][1]);
                let l = or(hypot(tx, ty), 1.0);
                let bk = af(o.arc[0].p) + 0.3;
                tx *= bk / l;
                ty *= bk / l;
                let (f, gq) = (bq[0], bq[bq.len() - 1]);
                bq.insert(0, [f[0] - tx, f[1] - ty]);
                bq.push([gq[0] - tx, gq[1] - ty]);
            }
            let bp = kl.to_c(&bq);
            out.add.push(bp.clone());
            band.push(bp);
            end = Some(e1z[e1z.len() - 1]);
            end2 = Some(e2[e2.len() - 1]);
            out.roads.push(Road { inn: e2, out: e1z, tag: Some(tag.clone()), fin: false, landing: false });
            if oi != npl - 1 {
                let q = o.arc[o.arc.len() - 1];
                let e = o.e1[o.e1.len() - 1];
                let cx = e[0] + sg * q.n[0] * w;
                let cy = e[1] + sg * q.n[1] * w;
                let t0 = [lg_dir * -q.n[1], lg_dir * q.n[0]];
                let mut cir: Vec<P2> = Vec::new();
                if self.rd_join() == Sudut::Miter {
                    let rr_ = w * 1.05;
                    for (e, f) in [(0.0, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 1.0)] {
                        cir.push([cx + (t0[0] * e + q.n[0] * f) * rr_, cy + (t0[1] * e + q.n[1] * f) * rr_]);
                    }
                } else {
                    for i2 in 0..=16 {
                        let t = -PI / 2.0 + (PI * i2 as f64) / 16.0;
                        let (ca, sa) = (super::js_cos(t), super::js_sin(t));
                        cir.push([cx + (t0[0] * ca + q.n[0] * sa) * w * 1.05, cy + (t0[1] * ca + q.n[1] * sa) * w * 1.05]);
                    }
                }
                out.add.push(kl.to_c(&cir));
                sbp.push([cx, cy, zz(o.e1.len() - 1)]);
            }
        }
        let mut rf = rm.ref_;
        if rf.is_none() && !pl.is_empty() {
            let t = tan_at(&rr.r, &rr.c, pl[0].lg.s0, 6.0);
            rf = Some([t[0] * pl[0].lg.dir, t[1] * pl[0].lg.dir]);
        }
        let run = match pl.last() {
            None => rm.run0(),
            Some(lo) if pl.len() > 1 => lo.cl[lo.cl.len() - 1],
            Some(lo) => rm.run0() + lo.cl[lo.cl.len() - 1],
        };
        let union = |x: &Paths| kl.c_bool(&orient_all(x), &Vec::new(), ClipType::Union);
        let ball = if !band.is_empty() {
            match rm.band_all.as_ref().filter(|b| !b.is_empty()) {
                Some(b) => kl.c_union(b, &orient_all(&band)),
                None => union(&band),
            }
        } else {
            rm.band_all.clone().unwrap_or_default()
        };
        let sb_v = match pl.last() {
            Some(lo) if lo.e1.len() >= 2 => {
                let (a1, a2) = (lo.e1[lo.e1.len() - 2], lo.e1[lo.e1.len() - 1]);
                let l = or(hypot(a2[0] - a1[0], a2[1] - a1[1]), 1.0);
                Some([(a2[0] - a1[0]) / l, (a2[1] - a1[1]) / l])
            }
            _ => None,
        };
        let mut nrm = rm.clone();
        nrm.run = run;
        nrm.band_all = Some(ball);
        nrm.band = if !band.is_empty() { Some(union(&band)) } else { rm.band.clone() };
        nrm.act = true;
        nrm.ref_ = rf;
        nrm.pt = match (end, end2) {
            (Some(_), Some(e2)) if rm.sb_end => Some([e2[0], e2[1]]),
            (Some(e), _) => Some([e[0], e[1]]),
            _ => rm.pt,
        };
        nrm.pt2 = end2.map(|v| v.to_vec());
        nrm.dir = legs.d * if rm.sb_end { -1.0 } else { 1.0 };
        nrm.sb_prev = rm.sb_end;
        nrm.sb_o = match (end, end2) {
            (Some(e), Some(e2)) => Some([(e[0] + e2[0]) / 2.0, (e[1] + e2[1]) / 2.0]),
            _ => None,
        };
        nrm.sb_v = sb_v;
        nrm.sb_end = false;
        nrm.sbs.clear();
        nrm.first = Some(false);
        nrm.legs = Some(pl.len());
        nrm.sbp = Some(sbp);
        if let Some((_, _, c, ze)) = exit_at {
            nrm.ended = true;
            nrm.exit = Some([c[0], c[1], ze]);
        }
        out.rm = nrm;
        Ok(out)
    }

    /// `clipRoads(roads,P)`: titik jalan di luar P (+0,5 m) dibuang; potongan ≤ 2 titik hilang
    pub(crate) fn clip_roads(&self, roads: &[Road], p: &Paths) -> Vec<Road> {
        if roads.is_empty() {
            return Vec::new();
        }
        let kl = &self.kl;
        let rings: Vec<Vec<P2>> = kl.c_off(p, 0.5).iter().filter(|r| c_area(r) > 0.0).map(|r| kl.ring_of(r)).collect();
        let inn = |q: &P3| rings.iter().any(|r| in_poly([q[0], q[1]], r));
        let mut o = Vec::new();
        for rd in roads {
            if rd.fin {
                o.push(rd.clone());
                continue;
            }
            let (mut a, mut b): (Vec<P3>, Vec<P3>) = (Vec::new(), Vec::new());
            for i in 0..rd.inn.len() {
                if inn(&rd.inn[i]) && inn(&rd.out[i]) {
                    a.push(rd.inn[i]);
                    b.push(rd.out[i]);
                } else {
                    if a.len() > 2 {
                        o.push(Road { inn: std::mem::take(&mut a), out: std::mem::take(&mut b), tag: None, fin: false, landing: false });
                    }
                    a.clear();
                    b.clear();
                }
            }
            if a.len() > 2 {
                o.push(Road { inn: a, out: b, tag: None, fin: false, landing: false });
            }
        }
        o
    }

    /// `rampEnd(roads,nr,toe,a,W,z0,warn)` (turun): ujung jalan harus dekat lantai bench ini
    pub(crate) fn ramp_end(&self, roads: &mut Vec<Road>, nr: &mut [Ramp], toe: &Paths, a: f64, w: f64, z0: f64, warn: &mut Vec<String>) {
        if !roads.iter().any(|r| r.tag.is_some()) {
            return;
        }
        let kl = &self.kl;
        let g: Vec<Vec<P2>> = kl.c_off(toe, a + 3.0 * w + 2.0).iter().filter(|r| c_area(r) > 0.0).map(|r| kl.ring_of(r)).collect();
        for rm in nr.iter_mut() {
            if !rm.act || rm.ended {
                continue;
            }
            let Some(last) = roads.iter().filter(|r| r.tag.as_deref() == Some(rm.nm.as_str())).last() else { continue };
            let q = last.out[last.out.len() - 1];
            if !g.iter().any(|r| in_poly([q[0], q[1]], r)) {
                // ruas jalan ini dibuang, jalan berakhir di ujungnya (rm.pt = q; z diabaikan, hanya [0], [1] yang dibaca)
                roads.retain(|r| r.tag.as_deref() != Some(rm.nm.as_str()));
                rm.ended = true;
                rm.pt = Some([q[0], q[1]]);
                warn.push(format!("Jalan {} berakhir di RL {} (lantai di bawahnya habis / terlalu sempit).", rm.nm, klip::f1(z0 + 0.0)));
            }
        }
    }

    /// `areaStart(BASE)` → (pt, strike)
    pub(crate) fn area_start(&self, base_p: &Paths, rs: Option<P2>, ar: &super::Base) -> Option<(P2, P2)> {
        let mut br: Option<&crate::clipper::Path> = None;
        let mut ba = 0.0;
        for r in base_p {
            let a = c_area(r).abs();
            if a > ba {
                ba = a;
                br = Some(r);
            }
        }
        let br = br?;
        let r = self.kl.ring_of(br);
        let b = &self.k.base;
        let mut q: Option<P2> = rs;
        if q.is_none() && b.mode == "topo" && self.ada_topo() {
            // atas→bawah: pintu masuk otomatis = bibir terendah batas pit (rata-rata 5 titik)
            let c0 = ring_cum(&r);
            let per = c0[c0.len() - 1];
            let n = jmax(8.0, (per / 3.0).ceil()) as usize;
            let tt: Vec<f64> = (0..n).map(|i| {
                let p = ring_at(&r, &c0, per * i as f64 / n as f64).0;
                self.topo_z(p[0], p[1])
            }).collect();
            let mut mt = 1e18;
            for i in 0..n {
                let (mut sm, mut k) = (0.0, 0usize);
                for j in -2i64..=2 {
                    let v = tt[((i as i64 + j) % n as i64 + n as i64) as usize % n];
                    if v.is_finite() {
                        sm += v;
                        k += 1;
                    }
                }
                if k > 0 && sm / (k as f64) < mt {
                    mt = sm / k as f64;
                    q = Some(ring_at(&r, &c0, per * i as f64 / n as f64).0);
                }
            }
        }
        let q: P2 = if let Some(q) = q {
            q
        } else if ar.kind == "line" {
            ar.src[0]
        } else {
            let (mut cx, mut cy) = (0.0, 0.0);
            for p in &r {
                cx += p[0];
                cy += p[1];
            }
            cx /= r.len() as f64;
            cy /= r.len() as f64;
            let mut bd = -1.0;
            let mut q = r[0];
            for p in &r {
                let d = hypot(p[0] - cx, p[1] - cy);
                if d > bd {
                    bd = d;
                    q = *p;
                }
            }
            q
        };
        let c = ring_cum(&r);
        let (s, _) = ring_near(&r, &c, q);
        let strike = if ar.kind == "line" { pca_dir(&ar.src) } else { pca_dir(&r) };
        Some((ring_at(&r, &c, s).0, strike))
    }

    /// `rampsInit()` untuk satu area (tanpa titik masuk tarikan `rs`/`rv`, tanpa jalan berikutnya `rx`)
    pub(crate) fn ramps_init(&self, base_p: &Paths) -> Vec<Ramp> {
        if !self.k.ron {
            return Vec::new();
        }
        let b = &self.k.base;
        let mut o = Vec::new();
        // a85: tiap area (tanpa noRamp) = jalan utama (rs/rv) + jalan berikutnya a.rx[] (maks 2; nama A2, A3 / B2, …)
        let multi = !b.extra.is_empty();
        let pas = if multi { self.area_pa() } else { Vec::new() };
        let mut one = |ai: usize, ar: &super::Base, base_p: &Paths, za: f64, rs: Option<P2>, rv: Option<P2>, nm: String, ex: usize, flip: bool| {
            let Some((pt, strike)) = self.area_start(base_p, rs, ar) else { return };
            let mut rm = Ramp::baru(&nm);
            rm.ex = ex;
            rm.ai = ai;
            rm.z0 = if b.mode == "bot" { za } else { f64::NAN };
            rm.pt = Some(pt);
            rm.strike = Some(strike);
            rm.dir = self.k.rdir;
            // pintu masuk terkunci (lockEntry): jalan mulai tepat di RL permukaan titik itu
            if let Some(q) = rs.filter(|_| b.lock_entry && self.ada_topo()) {
                rm.z_e = self.topo_z(q[0], q[1]);
            }
            rm.pref = b.pref;
            rm.auto_lip = b.mode == "topo" && rs.is_none() && rv.is_none();
            if let Some(v0) = rv {
                let l = hypot(v0[0], v0[1]);
                let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
                let v = [v0[0] / l, v0[1] / l];
                let (p, d) = self.dir_from_vec(base_p, rs.unwrap_or(pt), v);
                rm.pt = Some(p);
                rm.dir = d;
                rm.strike = Some(v);
                if self.k.rpat == "free" {
                    // drop cut (a12): jalan berhenti di RL lantai lama
                    rm.zmax_r = b.rzmax;
                    let p0 = self.free_start(base_p, rs.unwrap_or(pt));
                    rm.free = true;
                    rm.p0 = Some(p0);
                    rm.v = Some(v);
                    rm.zs = za;
                    rm.pt = Some(p0);
                }
            } else if self.k.rpat == "free" {
                rm.free = true;
                rm.p0 = Some(pt);
                rm.v = Some(strike);
                rm.zs = za;
            }
            if b.mode == "topo" && self.k.balik {
                rm.dir = -rm.dir;
            }
            if ex > 0 && flip {
                rm.dir = -rm.dir;
            }
            o.push(rm);
        };
        if !multi {
            one(0, b, base_p, self.area_z(), b.rs, b.rv, "A".into(), 0, false);
            for (k, x) in b.rx.iter().enumerate() {
                one(0, b, base_p, self.area_z(), Some(x.0), Some(x.1), format!("A{}", k + 2), k + 1, x.2);
            }
            return o;
        }
        for (i, a) in self.areas().into_iter().enumerate() {
            if a.no_ramp {
                continue;
            }
            let l = char::from(b'A' + i as u8).to_string();
            let za = self.area_z_of(a);
            one(i, a, &pas[i], za, a.rs, a.rv, l.clone(), 0, false);
            for (k, x) in a.rx.iter().enumerate() {
                one(i, a, &pas[i], za, Some(x.0), Some(x.1), format!("{l}{}", k + 2), k + 1, x.2);
            }
        }
        o
    }
    /// `freeStart(P,p)`: titik awal jalan lurus bebas di tepi lantai (di luar lantai → titik tepi terdekat)
    pub(crate) fn free_start(&self, p: &Paths, q: P2) -> P2 {
        let Some(r) = self.ring_for(p, q) else { return q };
        if in_poly(q, &r.r) {
            return q;
        }
        ring_at(&r.r, &r.c, r.s).0
    }
    /// `dirFromVec(P,pt,v)` → (titik, arah)
    pub(crate) fn dir_from_vec(&self, p: &Paths, pt: P2, v: P2) -> (P2, f64) {
        let Some(r) = self.ring_for(p, pt) else { return (pt, self.k.rdir) };
        let t = tan_at(&r.r, &r.c, r.s, 0.0);
        (ring_at(&r.r, &r.c, r.s).0, if t[0] * v[0] + t[1] * v[1] >= 0.0 { 1.0 } else { -1.0 })
    }
}

/// satu ruas jalan sementara (`pl` di downRamp)
#[derive(Clone)]
pub(crate) struct Pl {
    pub lg: Leg,
    pub arc: Vec<ArcP>,
    pub e1: Vec<P2>,
    pub e2: Vec<P2>,
    pub e2d: Vec<P2>,
    pub bw: Option<Vec<f64>>,
    pub g0: f64,
    pub cl: Vec<f64>,
    pub c0: f64,
    /// `o.S0`
    pub s0x: f64,
}

// ------------------------------------------------------------------ benchStep / genUp / genDown dengan jalan

/// keadaan langkah bench (`st`): up = naik, p = toe (naik) / crest (turun) pada RL z, k = bayangan jalan `K` (turun)
#[derive(Clone)]
pub(crate) struct St {
    pub up: bool,
    pub p: Poli,
    pub z: f64,
    pub k: Option<Poli>,
    /// `FC`: badan jalan final yang diadopsi bench sebelumnya (staging)
    pub fc: Option<Rc<Paths>>,
    /// `st.pend` (startSet multi-area): lantai area lebih tinggi, digabung saat RL-nya tercapai (naik)
    pub pend: Rc<Vec<super::bangkit::Lantai>>,
}

/// jepit ke cangkang (`clamp(P,z,kind)`; kind 'T' = toe → `true`)
pub(crate) type Jepit<'b> = &'b dyn Fn(&Poli, f64, bool) -> Poli;

/// opsi `o` benchStep / genUp / genDown yang dipakai Desain baru & jalan ke dalam
#[derive(Clone, Copy)]
pub(crate) struct OpsiBs<'b> {
    pub zref: f64,
    pub zmax: f64,
    pub zmin: f64,
    pub clamp: Option<Jepit<'b>>,
    pub inward: bool,
    pub no_k: bool,
    /// batas pit final staging (`FIN`) untuk adopsi jalan final (FA_); None di Desain baru / jalan ke dalam
    pub fin: Option<&'b super::batas::Fin>,
    /// `o.proj` (mode topo): proyeksi batas topo `ts.proj` — bagian crest yang di RL crest masih udara mengikuti proyeksi
    pub proj: Option<&'b super::topo::Proyeksi>,
}

pub(crate) struct HasilBs {
    pub bench: Option<BenchK>,
    pub next: Option<St>,
    pub ramps: Vec<Ramp>,
    pub warn: Vec<String>,
    pub stop: Option<&'static str>,
}

pub(crate) struct HasilGen {
    pub b: Vec<BenchK>,
    pub warn: Vec<String>,
    /// `B._rg` (tangga jalan diratakan): [e0, s0, gg%]
    pub rg: Vec<[f64; 3]>,
    pub floor: Option<(f64, Poli)>,
    pub ramps: Vec<Ramp>,
}

/// `w.replace(/RL [\d.]+/,'')`
fn hapus_rl(w: &str) -> String {
    let b = w.as_bytes();
    for i in 0..b.len() {
        if b[i..].starts_with(b"RL ") {
            let mut j = i + 3;
            while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'.') {
                j += 1;
            }
            if j > i + 3 {
                return format!("{}{}", &w[..i], &w[j..]);
            }
        }
    }
    w.to_string()
}
fn tambah_warn(warn: &mut Vec<String>, baru: &[String]) {
    for w in baru {
        let k = hapus_rl(w);
        if !warn.iter().any(|x| hapus_rl(x) == k) {
            warn.push(w.clone());
        }
    }
}

impl<'a> Mesin<'a> {
    /// `benchStep` dengan pembungkus a19 (jalan bertemu). Pembungkus kedua a19 (lubang area tambahan menyatu) hanya
    /// berlaku antar-area; di satu area semua jalan ber-`ai` sama dan jalan berikutnya ber-`ex` > 0 → selalu dilewati.
    pub(crate) fn bench_step_j(&self, st: &St, ramps: &[Ramp], o: &OpsiBs) -> Result<HasilBs, String> {
        // batas topo: tonjolan batuan membulat seperti proyeksinya; sudut tajam memanjang jadi taji di tiap bench
        let k0 = self.kl.cor.get();
        if o.proj.is_some_and(|p| !p.kotak) {
            self.kl.cor.set(klip::Sudut::Round);
        }
        let r = self.bench_step_j3(st, ramps, o);
        self.kl.cor.set(k0);
        r
    }
    fn bench_step_j3(&self, st: &St, ramps: &[Ramp], o: &OpsiBs) -> Result<HasilBs, String> {
        // a19 pembungkus 2 (terluar, memakai st.P sebelum pend digabung): jalan area yang lubangnya sudah menyatu dengan
        // pit area lain berhenti; yang diteruskan jalan area lebih dulu (bawaan, tanpa __JTOP)
        let mut rjw: Vec<String> = Vec::new();
        let r2v;
        let ramps = if st.up && ramps.len() > 1 && !st.p.is_empty() {
            let kl = &self.kl;
            let g: Vec<Vec<[f64; 2]>> = kl.c_off(&st.p, 2.0).iter().map(|r| kl.ring_of(r)).filter(|r| r.len() > 2).collect();
            let comp = |pt: P2| -> i64 {
                let (mut best, mut ba) = (-1i64, 1e18f64);
                for (i, r) in g.iter().enumerate() {
                    if crate::permukaan_pit::in_foot(std::slice::from_ref(r), pt[0], pt[1]) {
                        let a = c_area(&kl.to_c(r)).abs();
                        if a < ba {
                            ba = a;
                            best = i as i64;
                        }
                    }
                }
                best
            };
            let live: Vec<(usize, i64)> = ramps.iter().enumerate().map(|(i, m)| (i, if m.on && m.act && !m.ended && m.pt.is_some() { comp(m.pt.unwrap()) } else { -1 })).filter(|q| q.1 >= 0).collect();
            let mut r2: Vec<Ramp> = ramps.to_vec();
            let mut ch = false;
            for a in 0..live.len() {
                for b in a + 1..live.len() {
                    if live[a].1 != live[b].1 {
                        continue;
                    }
                    let (ma, mb) = (&ramps[live[a].0], &ramps[live[b].0]);
                    if ma.ai == mb.ai && (ma.ex > 0 || mb.ex > 0) {
                        continue;
                    }
                    let (old, young) = if ma.ai <= mb.ai { (live[a].0, live[b].0) } else { (live[b].0, live[a].0) };
                    if !r2[young].on {
                        continue;
                    }
                    r2[young] = ramps[young].clone();
                    r2[young].on = false;
                    r2[young].ended = true;
                    ch = true;
                    rjw.push(format!(
                        "ℹ Lubang area {} menyatu dengan pit area {} di RL {} — jalan {} berhenti di sana, jalan {} melayani pit gabungan.",
                        ramps[young].nm,
                        ramps[old].nm,
                        klip::f1(st.z),
                        ramps[young].nm,
                        ramps[old].nm
                    ));
                }
            }
            if ch {
                r2v = r2;
                &r2v[..]
            } else {
                ramps
            }
        } else {
            ramps
        };
        let mut r = self.bench_step_j1(st, ramps, o)?;
        r.warn.extend(rjw);
        Ok(r)
    }
    fn bench_step_j1(&self, st: &St, ramps: &[Ramp], o: &OpsiBs) -> Result<HasilBs, String> {
        // a9 benchStep: st.pend digabung ke P bila RL-nya ≤ st.z (naik)
        let st2;
        let st = if st.up && !st.pend.is_empty() {
            // P tetap objek yang sama bila tidak ada lantai yang digabung (nestFix membandingkan identitas B[i-1].crest === B[i].toe)
            let mut p: Poli = st.p.clone();
            let mut keep = Vec::new();
            for q in st.pend.iter() {
                if q.z <= st.z + 0.01 {
                    p = if p.is_empty() { q.p.clone() } else { Rc::new(self.kl.c_union(&p, &q.p)) };
                } else {
                    keep.push(super::bangkit::Lantai { z: q.z, p: q.p.clone() });
                }
            }
            st2 = St { up: st.up, p, z: st.z, k: st.k.clone(), fc: st.fc.clone(), pend: Rc::new(keep) };
            &st2
        } else {
            st
        };
        let mut r = self.bench_step_j0(st, ramps, o)?;
        if !st.up || r.ramps.len() < 2 {
            return Ok(r);
        }
        let w = or(self.ramp_o().0, 12.0);
        // daftar `act` memakai objek sebelum diubah (A/B dari r.ramps saat itu)
        let act: Vec<(usize, Ramp)> = r.ramps.iter().enumerate().filter(|(_, m)| m.on && m.act && !m.ended && !m.done && m.pt.is_some()).map(|(i, m)| (i, m.clone())).collect();
        for a in 0..act.len() {
            for b in a + 1..act.len() {
                let (ma, mb) = (&act[a].1, &act[b].1);
                if mb.ended || ma.ended || mb.done || ma.done {
                    continue;
                }
                let (pa, pb) = (ma.pt.unwrap(), mb.pt.unwrap());
                if hypot(pa[0] - pb[0], pa[1] - pb[1]) >= 0.5 * w {
                    continue;
                }
                // yang lebih muda = urutan belakang
                let q = &mut r.ramps[act[b].0];
                *q = mb.clone();
                q.on = false;
                q.ended = true;
                let h = or(self.prm_at(st.z + 0.01).h, 5.0);
                r.warn.push(format!("ℹ Jalan {} bertemu jalan {} di RL {} — diteruskan sebagai satu jalan.", mb.nm, ma.nm, crate::js::to_fixed(st.z + h, 1)));
            }
        }
        Ok(r)
    }
    /// cabang `rm.free` benchStep (naik): koridor lurus dari `p0` searah `v`, naik sesuai kemiringan; selesai saat
    /// badan jalan mencapai topografi (`__NOFREEX` tidak di-set). Taji (`spur`, dari bibir ke dasar) boleh berhenti di `zminR`; naik (drop cut) di `zmaxR`.
    #[allow(clippy::too_many_arguments)]
    fn free_road(&self, rm: &Ramp, up: bool, z0: f64, z1: f64, h: f64, add: &mut Paths, roads: &mut Vec<Road>, nr: &mut Vec<Ramp>, warn: &mut Vec<String>) {
        let (w, g) = self.ramp_o();
        let p = self.prm_at(if up { z0 + 0.01 } else { z1 - 0.01 });
        let v = rm.v.unwrap_or([1.0, 0.0]);
        let nv = [v[1], -v[0]];
        // dinding di sisi +nv menghadap −nv dan sebaliknya
        let zz = if up { z0 + 0.01 } else { z1 - 0.01 };
        let ta = [-1.0, 1.0].map(|s| crate::jsmath::tan(jmin(self.az_sudut(super::azimut::azimut([s * nv[0], s * nv[1]]), zz, p.aa), 88.9) * std::f64::consts::PI / 180.0));
        let p0 = rm.p0.unwrap_or([0.0, 0.0]);
        let lf = if rm.first == Some(false) { 0.0 } else { jmax(0.0, or(self.k.num("rL"), 0.0)) };
        let zs = rm.zs;
        let zr = |s: f64| zs + (if up { 1.0 } else { -1.0 }) * g * jmax(0.0, s - lf);
        let zx = if up { z0 } else { z1 };
        let s0 = jmax(0.0, (if up { z0 - zs } else { zs - z1 }) / g + if (zx - zs).abs() > 0.01 { lf } else { 0.0 });
        let zlo = if !up && rm.zmin_r.is_finite() { jmax(z0, rm.zmin_r) } else { z0 };
        let zcap = if up && rm.zmax_r.is_finite() { jmin(z1, rm.zmax_r) } else { z1 };
        let mut s1 = (if up { zcap - zs } else { zs - zlo }) / g + lf;
        let at = |s: f64| [p0[0] + v[0] * s, p0[1] + v[1] * s];
        let mut x_free = false;
        if up && self.ada_topo() && s1 > s0 + 0.5 {
            let mut s = jmax(s0, 0.5);
            while s <= s1 {
                let c = at(s);
                let tz = self.topo_z(c[0], c[1]);
                if tz.is_finite() && zr(s) >= tz - 0.25 {
                    s1 = s;
                    x_free = true;
                    break;
                }
                s += 1.0;
            }
        }
        if s1 > 0.5 && s1 > s0 + 0.5 && !rm.done {
            let sa = if s0 < 0.01 { -w / 2.0 } else { jmax(0.0, s0 - h / g) };
            let n = jmax(2.0, ((s1 - sa) / 2.0).ceil()) as usize;
            let (mut l, mut rr): (Vec<P2>, Vec<P2>) = (Vec::new(), Vec::new());
            for k in 0..=n {
                let s = sa + ((s1 - sa) * k as f64) / n as f64;
                let c = at(s);
                let ww = ta.map(|t| w / 2.0 + jmax(0.0, if up { z1 - zr(s) } else { zr(s) - z0 }) / t);
                l.push([c[0] + nv[0] * ww[0], c[1] + nv[1] * ww[0]]);
                rr.push([c[0] - nv[0] * ww[1], c[1] - nv[1] * ww[1]]);
            }
            rr.reverse();
            l.extend(rr);
            add.push(self.kl.to_c(&l));
            let (mut e1, mut e2): (Vec<P3>, Vec<P3>) = (Vec::new(), Vec::new());
            let m = jmax(2.0, ((s1 - s0) / 1.5).ceil()) as usize;
            for k in 0..=m {
                let s = s0 + ((s1 - s0) * k as f64) / m as f64;
                let c = at(s);
                e1.push([c[0] + (nv[0] * w) / 2.0, c[1] + (nv[1] * w) / 2.0, zr(s)]);
                e2.push([c[0] - (nv[0] * w) / 2.0, c[1] - (nv[1] * w) / 2.0, zr(s)]);
            }
            roads.push(Road { inn: e1, out: e2, tag: None, fin: false, landing: false });
            let ce = at(s1);
            let tz = self.topo_z(ce[0], ce[1]);
            let mut q = rm.clone();
            q.done = up && (x_free || (tz.is_finite() && zr(s1) > tz + 0.5) || (rm.zmax_r.is_finite() && z1 >= rm.zmax_r - 0.01));
            nr.push(q);
            if x_free {
                warn.push(format!("ℹ Jalan {} keluar ke permukaan di RL {} (ujung atas jalan bertemu topografi).", rm.nm, klip::f1(zr(s1))));
            }
        } else {
            nr.push(rm.clone());
        }
    }
    /// a9 `smBelow(P)`: mode Puncak pit — buang tonjolan & isi lekukan crest bench bawah (radius `psb`, maks 0,2 × lebar),
    /// lalu geser ke dalam secukupnya agar tidak keluar dari P; dipakai hanya bila kelilingnya berkurang > 1 %
    pub(crate) fn sm_below(&self, p: &Poli) -> Poli {
        if self.k.base.mode != "top" {
            return p.clone();
        }
        let kl = &self.kl;
        let mut r = if self.op.no_psb { 0.0 } else { jmax(0.0, or(self.k.num("psb"), 0.0)) };
        if r < 0.3 || p.is_empty() {
            return p.clone();
        }
        let w = kl.c_width(p);
        if w.is_finite() && w > 0.0 {
            r = jmin(r, 0.2 * w);
        }
        if r < 0.3 {
            return p.clone();
        }
        let k0 = kl.cor.get();
        kl.cor.set(Sudut::Round);
        let o = kl.c_off(&kl.c_off(p, -r), r);
        let c = if !o.is_empty() { kl.c_off(&kl.c_off(&o, r), -r) } else { Vec::new() };
        let q: Paths = if !c.is_empty() {
            let out = |d: f64| -> (Paths, f64) {
                let x = if d > 0.0 { kl.c_off(&c, -d) } else { c.clone() };
                if x.is_empty() {
                    return (x, 0.0);
                }
                let a = kl.c_diff(&x, p).iter().fold(0.0, |t, q| t + c_area(q).abs());
                (x, a)
            };
            let (mut lo, mut hi) = (0.0f64, jmax(1.0, r));
            let mut ok: Option<Paths> = None;
            let t = out(0.0);
            if t.1 < 1.0 {
                ok = Some(t.0);
            } else {
                for _ in 0..10 {
                    let m = (lo + hi) / 2.0;
                    let u = out(m);
                    if u.1 < 1.0 {
                        hi = m;
                        ok = Some(u.0);
                    } else {
                        lo = m;
                    }
                }
                if ok.is_none() {
                    let u = out(hi);
                    if u.1 < 1.0 {
                        ok = Some(u.0);
                    }
                }
            }
            match ok {
                Some(x) if !x.is_empty() => x,
                _ => o,
            }
        } else {
            o
        };
        kl.cor.set(k0);
        let a0 = p.iter().fold(0.0, |t, x| t + c_area(x).abs());
        let a1 = q.iter().fold(0.0, |t, x| t + c_area(x).abs());
        if q.is_empty() || a1 <= 0.6 * a0 {
            return p.clone();
        }
        let per = |r: &Paths| {
            let mut l = 0.0;
            for x in r {
                let g = kl.ring_of(x);
                for i in 0..g.len() {
                    let (a, b) = (g[i], g[(i + 1) % g.len()]);
                    l += hypot(b[0] - a[0], b[1] - a[1]);
                }
            }
            l
        };
        if per(p) > 1.01 * per(&q) { Rc::new(q) } else { p.clone() }
    }
    /// `benchStep(st,ramps,o)` (staging: adopsi jalan final FA_ saat naik tanpa jalan staging; tanpa `o.lim` / `o.brk` / `o.proj`)
    fn bench_step_j0(&self, st: &St, ramps: &[Ramp], o: &OpsiBs) -> Result<HasilBs, String> {
        let kl = &self.kl;
        let (up, z) = (st.up, st.z);
        let p = self.prm_at(if up { z + 0.01 } else { z - 0.01 });
        let (a, h) = (self.az_maks(if up { z + 0.01 } else { z - 0.01 }, &p).0, p.h);
        let (w, _) = self.ramp_o();
        let zig = self.mode_o.borrow().as_deref().unwrap_or(self.k.rpat.as_str()) == "zig"; // rpat: lurus + switchback (bawaan) / spiral
        let mut warn: Vec<String> = Vec::new();
        let (z0, z1) = if up { (z, z + h) } else { (z - h, z) };
        let main = self.off_s(&st.p, if up { 1.0 } else { -1.0 }, z, true, &p);
        if main.is_empty() {
            return Ok(HasilBs { bench: None, next: None, ramps: Vec::new(), warn, stop: Some("habis") });
        }
        let main = if !up { self.sm_below(&main) } else { main };
        let mut add: Paths = Vec::new();
        let mut roads: Vec<Road> = Vec::new();
        let mut nr: Vec<Ramp> = Vec::new();
        // adopsi jalan pit final (staging): jalan final yang berjarak < jarak tangkap dari staging dipakai apa adanya
        let fa = match (o.clamp, o.fin) {
            (Some(_), Some(f)) => f.road_adopt(self, &st.p, z0, z1, st.fc.as_deref()),
            _ => None,
        };
        let fa_c: Option<Paths> = fa.as_ref().map(|f| f.c.clone());
        let fa_i = fa.as_ref().map(|f| super::bangkit::FaInfo { hi: f.hi, dirv: f.dirv });
        if let Some(fa) = fa.as_ref() {
            add.extend(orient_all(&fa.c));
            for q in &fa.strs {
                roads.push(Road { inn: q.clone(), out: Vec::new(), tag: None, fin: true, landing: false });
            }
            warn.push(format!("Jalan pit final dipakai apa adanya (jarak < {} m dari staging) mulai RL {}.", self.k.snap_teks, klip::f1(z1)));
        }
        for rm in ramps {
            if !rm.on || (rm.z0.is_finite() && rm.z0 > z + 0.01) {
                nr.push(rm.clone());
                continue;
            }
            if let Some(fa) = fa.as_ref().filter(|f| !up && f.lo.is_some() && !rm.ended) {
                let mut rm = rm.clone();
                if st.fc.is_none()
                    && let Some(hi) = fa.hi
                {
                    let mut bad = 0.0;
                    if rm.act && rm.pt.is_some() {
                        let pt = rm.pt.unwrap();
                        let dj = hypot(pt[0] - hi[0], pt[1] - hi[1]);
                        if dj > 2.0 * w {
                            bad = dj;
                            warn.push(format!(
                                "⚠ Jalan {} (RL {}) tidak bertemu ujung atas jalan pit final — terpisah {} m. Balik arah jalan atau tarik pintu masuk ke arah jalan final.",
                                rm.nm,
                                klip::f1(z1),
                                klip::f1(dj)
                            ));
                        }
                    } else if !rm.act && self.ada_topo() {
                        // jalan staging belum mulai: jalan final hanya bisa jadi akses bila ujung atasnya sudah di permukaan
                        let th = self.topo_z(hi[0], hi[1]);
                        if th.is_finite() && th > hi[2] + 1.5 {
                            bad = th - hi[2];
                            warn.push(format!(
                                "⚠ Jalan {} tidak bertemu ujung atas jalan pit final — ujung atas jalan final di dalam staging (RL {}) masih {} m di bawah permukaan.",
                                rm.nm,
                                klip::f1(hi[2]),
                                klip::f1(bad)
                            ));
                        }
                    }
                    rm.miss = bad;
                }
                // bench ini memakai jalan final → jalan staging diteruskan dari ujung bawah jalan final
                let lo = fa.lo.unwrap();
                let (mut wp, mut o2) = (lo, fa.lo2);
                let pn = &st.p;
                if let Some(lo2) = fa.lo2
                    && let (Some(rn), Some(rmm)) = (self.ring_for(pn, [lo[0], lo[1]]), self.ring_for(pn, [lo2[0], lo2[1]]))
                {
                    let din = (if in_poly([lo[0], lo[1]], &rn.r) { 1.0 } else { -1.0 }) * rn.nd;
                    let dm = (if in_poly([lo2[0], lo2[1]], &rmm.r) { 1.0 } else { -1.0 }) * rmm.nd;
                    if dm < din {
                        wp = lo2;
                        o2 = Some(lo);
                    }
                }
                let mut dir = rm.dir;
                if let (Some(rw), Some(dv)) = (self.ring_for(pn, [wp[0], wp[1]]), fa.dirv) {
                    let tg = tan_at(&rw.r, &rw.c, rw.s, 4.0);
                    dir = if tg[0] * dv[0] + tg[1] * dv[1] >= 0.0 { 1.0 } else { -1.0 };
                }
                rm.act = true;
                rm.first = Some(false);
                rm.straight = rm.straight || rm.free;
                rm.free = false;
                rm.pt = Some([wp[0], wp[1]]);
                rm.pt2 = o2.map(|q| vec![q[0], q[1]]);
                rm.dir = dir;
                rm.ref_ = None;
                rm.run = 0.0;
                rm.band = Some(fa.c.clone());
                rm.band_all = Some(match rm.band_all.as_ref().filter(|b| !b.is_empty()) {
                    Some(b) => kl.c_union(b, &fa.c),
                    None => fa.c.clone(),
                });
                rm.adopt_fin = z0;
                nr.push(rm);
                continue;
            }
            let mut rmx;
            let mut rm = rm;
            if rm.free && !up && !rm.spur {
                // atas→bawah: jalan lurus memotong tengah pit membelah pit → menempel dinding (kaki lurus + switchback)
                rmx = rm.clone();
                rmx.free = false;
                rmx.straight = true;
                rmx.pt = rm.p0.or(rm.pt);
                rm = &rmx;
            }
            if rm.free {
                self.free_road(rm, up, z0, z1, h, &mut add, &mut roads, &mut nr, &mut warn);
                continue;
            }
            let zg = zig || rm.straight;
            let oo = Some((o.zref, o.inward));
            let d = if up { self.down_ramp(&st.p, rm, &p, zg, z0, z1, true, oo)? } else { self.down_ramp(&st.p, rm, &p, zg, z, z0, false, oo)? };
            add.extend(d.add);
            roads.extend(d.roads);
            nr.push(d.rm);
            warn.extend(d.warn);
        }
        // jalan staging yang naik bertemu badan jalan final yang diadopsi → berhenti (tersambung ke jalan final)
        let mut join_z = 1e9f64;
        if let (Some(fa), true) = (fa.as_ref(), up) {
            let w = self.ramp_o().0;
            let cz = kl.c_off(&fa.c, 2.0 * w);
            for rm in nr.iter_mut() {
                let Some(e) = rm.pt.filter(|_| rm.on) else { continue };
                let kotak = vec![kl.to_c(&[[e[0] - 1.0, e[1] - 1.0], [e[0] + 1.0, e[1] - 1.0], [e[0] + 1.0, e[1] + 1.0], [e[0] - 1.0, e[1] + 1.0]])];
                if !kl.c_inter(&cz, &kotak).is_empty() {
                    rm.on = false;
                    rm.joined = z0;
                    join_z = join_z.min(z0);
                }
            }
        }
        let psm = {
            let v = self.k.num("psm");
            if v.is_nan() { 0.0 } else { v }
        };
        if up {
            let mut crest: Poli = if !add.is_empty() { self.tidy(&Rc::new(kl.c_union(&main, &orient_all(&add)))) } else { main };
            crest = self.topo_fit(&crest, z1);
            crest = self.in_topo(&crest, z1, &mut warn);
            if crest.is_empty() {
                return Ok(HasilBs { bench: None, next: None, ramps: nr, warn, stop: Some("topo") });
            }
            if let Some(cl) = o.clamp {
                crest = cl(&crest, z1, false);
                if crest.is_empty() {
                    return Ok(HasilBs { bench: None, next: None, ramps: nr, warn, stop: Some("final") });
                }
            }
            let berm = self.is_berm(z1, o.zref, &self.p_b(&p, z1));
            let rd = self.clip_roads(&roads, &kl.c_off(&crest, jmax(1.0, psm) + 1.0));
            let mut nt = if berm { self.off_s(&crest, 1.0, z1, false, &p) } else { crest.clone() };
            if let Some(cl) = o.clamp
                && berm
            {
                nt = cl(&nt, z1, true);
            }
            let join = if join_z < 1e9 { join_z } else { f64::NAN };
            let bench = BenchK { zt: z0, zc: z1, toe: st.p.clone(), crest, berm, a: p.aa, toe0: None, sp0: None, roads: rd, join, fa: None };
            let fc = fa.map(|x| Rc::new(x.c));
            Ok(HasilBs { bench: Some(bench), next: Some(St { up, p: nt, z: z1, k: None, fc, pend: st.pend.clone() }), ramps: nr, warn, stop: None })
        } else {
            let (f, fa) = match self.f_o.get() {
                Some(x) => x,
                None => (self.pn_f(), jmax(0.0, or(self.k.num("pFA"), 0.0))),
            };
            let mut toe: Poli = if !add.is_empty() { self.tidy(&Rc::new(kl.c_diff(&main, &orient_all(&add)))) } else { main };
            if let Some(pr) = o.proj
                && self.ada_topo()
            {
                // bibir di bawah RL crest: galian di sana kurang dari satu bench, jadi kaki mengikuti proyeksi batas, bukan satu bench penuh
                let ta = self.topo_above(z1);
                let mut b = kl.c_inter(&kl.c_diff(&self.proj_at(pr, z0, true), &ta), &st.p);
                if !add.is_empty() {
                    b = kl.c_diff(&b, &orient_all(&add));
                }
                if let Some(kk) = st.k.as_ref().filter(|x| !x.is_empty()) {
                    b = kl.c_diff(&b, &kl.c_off(kk, a));
                }
                if !b.is_empty() {
                    toe = self.tidy(&Rc::new(kl.c_union(&toe, &b)));
                }
            }
            let brk = self.brk.borrow();
            let brk = brk.as_ref().filter(|b| !b.is_empty());
            if let Some(b) = brk {
                toe = Rc::new(kl.c_inter(&toe, b));
            }
            if o.proj.is_none() {
                toe = self.topo_fit(&toe, z0); // batas topo: proyeksinya sendiri yang mengikuti topografi
            }
            if let Some(cl) = o.clamp {
                toe = cl(&toe, z0, true);
                if !add.is_empty() {
                    toe = Rc::new(kl.c_diff(&toe, &orient_all(&add)));
                }
                if let Some(kk) = st.k.as_ref().filter(|x| !x.is_empty())
                    && !o.no_k
                {
                    toe = Rc::new(kl.c_diff(&toe, &kl.c_off(kk, a)));
                }
            }
            let mut keep: Paths = Vec::new();
            for r in toe.iter() {
                if c_area(r).abs() < 1.0 {
                    continue;
                }
                if (f <= 0.0 || !kl.c_off(&vec![r.clone()], -f / 2.0 + 0.01).is_empty()) && c_area(r).abs() >= fa {
                    keep.push(r.clone());
                }
            }
            if keep.is_empty() {
                return Ok(HasilBs { bench: None, next: None, ramps: nr, warn, stop: Some("lantai") });
            }
            self.ramp_end(&mut roads, &mut nr, &keep, a, w, z0, &mut warn);
            if keep.len() < toe.len() {
                warn.push(format!("RL {}: sebagian lantai lebih sempit dari {} m / luas < {} m² dihentikan.", klip::js_angka(z0), klip::js_angka(f), klip::js_angka(fa)));
            }
            let toe: Poli = Rc::new(keep);
            let berm = self.is_berm(z0, o.zref, &self.p_b(&p, z0));
            let mut kn: Paths = match st.k.as_ref().filter(|x| !x.is_empty()) {
                Some(kk) => kl.c_off(kk, a + if berm { self.p_b(&p, z0).b } else { 0.0 }),
                None => Vec::new(),
            };
            if !add.is_empty() {
                kn = if !kn.is_empty() { kl.c_union(&kn, &orient_all(&add)) } else { kl.c_bool(&orient_all(&add), &Vec::new(), ClipType::Union) };
            }
            let rd = self.clip_roads(&roads, &kl.c_off(&st.p, or(self.p_b(&p, z1 + 0.01).b, 0.0) + a + 3.0));
            let mut nc: Poli = if berm { self.off_s(&toe, -1.0, z0, false, &p) } else { toe.clone() };
            if let Some(cl) = o.clamp
                && berm
            {
                nc = cl(&nc, z0, false);
            }
            if let Some(pr) = o.proj {
                // proyeksi dari batas topo; bagian yang masih udara di RL ini (topo < RL) tidak punya berm: hanya mengikuti proyeksinya
                let sx = self.proj_at(pr, z0, false);
                if !sx.is_empty() {
                    let ta = self.topo_above(z0);
                    let mut udara = if ta.is_empty() { Vec::new() } else { kl.c_diff(&sx, &ta) };
                    if !kn.is_empty() {
                        udara = kl.c_diff(&udara, &kn);
                    }
                    if let Some(b) = brk {
                        udara = kl.c_inter(&udara, b);
                    }
                    nc = Rc::new(kl.c_union(&kl.c_inter(&sx, &nc), &udara));
                    if let Some(cl) = o.clamp {
                        nc = cl(&nc, z0, false);
                    }
                }
            }
            if !kn.is_empty() && !nc.is_empty() && o.clamp.is_some() && !o.no_k {
                nc = Rc::new(kl.c_diff(&nc, &kn));
            }
            if !nc.is_empty() && !st.p.is_empty() {
                nc = Rc::new(kl.c_inter(&nc, &st.p));
            }
            let mut stop = None;
            if nc.is_empty() || (f > 0.0 && kl.c_off(&nc, -f / 2.0 + 0.01).is_empty()) || nc.iter().fold(0.0, |s, r| s + jmax(0.0, c_area(r))) < fa {
                stop = Some("lantai");
            }
            let crest = match fa_c.as_ref() {
                Some(c) => self.tidy(&Rc::new(kl.c_union(&st.p, &orient_all(c)))),
                None => st.p.clone(),
            };
            let bench = BenchK { zt: z0, zc: z1, toe: toe.clone(), crest, berm, a: p.aa, toe0: None, sp0: None, roads: rd, join: f64::NAN, fa: fa_i };
            Ok(HasilBs { bench: Some(bench), next: Some(St { up, p: nc, z: z0, k: Some(Rc::new(kn)), fc: fa_c.map(Rc::new), pend: Default::default() }), ramps: nr, warn, stop })
        }
    }

    /// `genUp(P0,z0,o)` (inti, tanpa pembungkus a92 / a26) + regrade tangga jalan + potong taji
    /// `genDown` dengan pembungkus a27 (dnest): crest RL z dijepit ke toe RL z bench di atasnya (bila berkurang < 5 %)
    pub(crate) fn gen_down_dn(&self, c0: Poli, zc0: f64, ramps0: Vec<Ramp>, o: &OpsiBs, kait: &mut dyn FnMut(&St, &[Ramp], &HasilBs)) -> Result<HasilGen, String> {
        let mut r = self.gen_down_j(c0, zc0, ramps0, o, kait)?;
        if self.op.no_dnest || r.b.len() < 2 {
            return Ok(r);
        }
        let kl = &self.kl;
        let ar = |q: &Paths| q.iter().fold(0.0, |t, x| t + c_area(x).abs());
        for li in 0..r.b.len() {
            if r.b[li].crest.is_empty() || r.b[li].fa.is_some() {
                continue;
            }
            let zc = r.b[li].zc;
            let Some(ui) = (0..r.b.len()).find(|&u| u != li && !r.b[u].toe.is_empty() && (r.b[u].zt - zc).abs() < 1e-6) else { continue };
            if Rc::ptr_eq(&r.b[ui].toe, &r.b[li].crest) {
                continue;
            }
            let (crest, toe, zt) = (r.b[li].crest.clone(), r.b[ui].toe.clone(), r.b[ui].zt);
            let mut c = kl.c_inter(&crest, &toe);
            if self.ada_topo() {
                let ta = self.topo_above(zt);
                let air = if !ta.is_empty() { kl.c_diff(&crest, &ta) } else { (*crest).clone() };
                if !air.is_empty() {
                    c = if !c.is_empty() { kl.c_union(&c, &air) } else { air };
                }
            }
            let (a0, a1) = (ar(&crest), ar(&c));
            if !c.is_empty() && a0 - a1 > 0.05 && a0 - a1 < 0.05 * a0 {
                r.b[li].crest = Rc::new(c);
            }
        }
        Ok(r)
    }

    /// skor a92 genDown: benchStrings(B dibalik, floor)
    fn skor_a92_turun(&self, r: &mut HasilGen) -> f64 {
        if r.b.is_empty() {
            return 1e6;
        }
        let fl: Vec<super::bangkit::Lantai> = r.floor.iter().map(|(z, p)| super::bangkit::Lantai { z: *z, p: p.clone() }).collect();
        r.b.reverse(); // `r.B.slice().reverse()`: objek bench sama (roadStubs mengubah roads-nya)
        let s = super::string::bench_strings(self, &mut r.b, &fl);
        r.b.reverse();
        super::ketat::skor(self, &s) as f64
    }

    /// `genDown` terluar (a92): pengaman jalan bersudut untuk desain atas → bawah
    pub(crate) fn gen_down_a92(&self, c0: Poli, zc0: f64, ramps0: Vec<Ramp>, o: &OpsiBs, kait: &mut dyn FnMut(&St, &[Ramp], &HasilBs)) -> Result<(HasilGen, Option<(f64, f64)>), String> {
        if self.op.no_shfb || self.rdtmp.get() || self.rd_join() != Sudut::Miter || ramps0.is_empty() {
            return Ok((self.gen_down_dn(c0, zc0, ramps0, o, kait)?, None));
        }
        let (mut r1, e1) = match self.gen_down_dn(c0.clone(), zc0, ramps0.clone(), o, kait) {
            Ok(r) => (Some(r), None),
            Err(e) => (None, Some(e)),
        };
        let s1 = match r1.as_mut() {
            Some(r) => self.skor_a92_turun(r),
            None => 1e7,
        };
        if r1.is_some() && s1 == 0.0 {
            return Ok((r1.unwrap(), None));
        }
        self.rdtmp.set(true);
        let r2 = self.gen_down_dn(c0, zc0, ramps0, o, kait);
        self.rdtmp.set(false);
        let mut r2 = r2.ok();
        let s2 = match r2.as_mut() {
            Some(r) => self.skor_a92_turun(r),
            None => 1e7,
        };
        let shfb = Some((s1, s2));
        if let Some(mut r) = r2.take_if(|_| s2 < s1) {
            r.warn.push("ℹ Jalan dibulatkan dengan radius putar di desain ini: versi jalan bersudut tidak rapi di bentuk ini.".into());
            return Ok((r, shfb));
        }
        if let Some(r) = r1 {
            return Ok((r, shfb));
        }
        if let Some(e) = e1 {
            return Err(e);
        }
        r2.map(|r| (r, shfb)).ok_or_else(|| "genDown gagal".into())
    }

    /// `rampInward(ss, rOut, zmax)` (a5): cangkang simetris tanpa jalan, lalu jalan dibuat ke dalam dari crest teratas
    /// (genDown dijepit ke cangkang). `Ok(None)` = JS mengembalikan null; `Err` = JS melempar (pesannya dipakai runNew).
    #[allow(clippy::type_complexity)]
    pub(crate) fn ramp_inward(&self, p0: &Poli, z0: f64, floors: &[super::bangkit::Lantai], base_p: &Poli, r_out: &[BenchK], zmax: f64, kait: &mut dyn FnMut(&St, &[Ramp], &HasilBs)) -> Result<Option<(Vec<BenchK>, Vec<String>, Vec<super::bangkit::Lantai>, f64)>, String> {
        let kl = &self.kl;
        let o_up = OpsiBs { zref: z0, zmax, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
        let sh = self.gen_up_pol(p0.clone(), z0, Vec::new(), &o_up, kait)?;
        if sh.b.is_empty() {
            return Ok(None);
        }
        let mut sb: Vec<&BenchK> = sh.b.iter().collect();
        sb.sort_by(|a, b| a.zt.partial_cmp(&b.zt).unwrap_or(std::cmp::Ordering::Equal));
        let top = *sb.last().unwrap();
        let cg = Cangkang::baru(&sb.iter().map(|q| (q.zt, q.zc, q.toe.clone(), q.crest.clone())).collect::<Vec<_>>());
        let rs0 = self.ramps_init(base_p);
        let mut dr: Vec<Ramp> = Vec::new();
        for rm in &rs0 {
            let lain;
            let rb: &[BenchK] = if rs0.len() == 1 {
                r_out
            } else {
                lain = self.gen_up_a92(p0.clone(), z0, vec![rm.clone()], &o_up, kait)?.0.b;
                &lain
            };
            let mut hi: Option<P3> = None;
            for q in rb {
                for rd in &q.roads {
                    for l in [&rd.inn, &rd.out] {
                        if l.is_empty() {
                            continue;
                        }
                        for e in [l[0], l[l.len() - 1]] {
                            if hi.is_none_or(|h| e[2] > h[2]) {
                                hi = Some(e);
                            }
                        }
                    }
                }
            }
            let Some(hi) = hi else { continue };
            let mut r = rm.clone();
            r.z0 = f64::NAN;
            r.pt = Some([hi[0], hi[1]]);
            r.dir = -rm.dir;
            r.auto_lip = false;
            r.strike = None;
            r.z_e = f64::NAN;
            r.first = None;
            dr.push(r);
        }
        if dr.is_empty() {
            return Ok(None);
        }
        let jp = |p: &Poli, z: f64, t: bool| cg.jepit(kl, p, z, t);
        let o = OpsiBs { zref: z0, zmax: f64::NAN, zmin: z0, clamp: Some(&jp), inward: true, no_k: true, fin: None, proj: None };
        self.rdinw.set(true);
        let d = self.gen_down_a92(top.crest.clone(), top.zc, dr, &o, kait);
        self.rdinw.set(false);
        let d = d?.0;
        if d.b.is_empty() {
            return Err("tidak ada bench".into());
        }
        let b: Vec<BenchK> = d.b.iter().rev().cloned().collect();
        if !b.iter().any(|q| !q.roads.is_empty()) {
            return Err("jalan tidak terbentuk".into());
        }
        let zlow = b.iter().fold(1e9f64, |m, q| m.min(q.zt));
        if zlow > z0 + 0.01 {
            return Err(format!("lantai RL {} tidak tercapai (berhenti di RL {})", klip::f1(z0), klip::f1(zlow)));
        }
        let mut fl: Vec<super::bangkit::Lantai> = Vec::new();
        for f in floors {
            let p = match d.floor.as_ref() {
                Some(df) if (f.z - z0).abs() < 0.01 => df.1.clone(),
                _ => match b.iter().find(|q| (q.zt - f.z).abs() < 0.01) {
                    Some(q) => Rc::new(kl.c_inter(&f.p, &q.toe)),
                    None => f.p.clone(),
                },
            };
            if !p.is_empty() {
                fl.push(super::bangkit::Lantai { z: f.z, p });
            }
        }
        let a = |p: &Paths| p.iter().fold(0.0, |t, q| t + jmax(0.0, c_area(q)));
        let a0 = floors.iter().fold(0.0, |t, f| t + a(&f.p));
        let a1 = fl.iter().fold(0.0, |t, f| t + a(&f.p));
        let mut warn = d.warn.clone();
        let pct = if a0 > 0.0 { crate::js::to_fixed(100.0 * (a0 - a1) / a0, 0) } else { "0".into() };
        warn.insert(
            0,
            format!(
                "ℹ Jalan dibuat ke dalam: bentuk luar pit tetap simetris; lantai menyempit di bawah jalan — luas lantai {} m² (rancangan {} m², berkurang {pct}%).",
                crate::laporan_bm::id(a1, 0),
                crate::laporan_bm::id(a0, 0)
            ),
        );
        Ok(Some((b, warn, fl, z0)))
    }

    /// `genUp` dengan pembungkus a27 (pemoles cincin) — badan yang dipanggil pembungkus a92
    pub(crate) fn gen_up_pol(&self, p0: Poli, z0: f64, ramps0: Vec<Ramp>, o: &OpsiBs, kait: &mut dyn FnMut(&St, &[Ramp], &HasilBs)) -> Result<HasilGen, String> {
        let mut r = if self.lnk().is_some() {
            // a26: galian jalan penghubung digabung lewat clamp, dikembalikan sesudah taji jalan
            let c0 = o.clamp;
            let cl = |p: &Poli, z: f64, toe: bool| self.lnk_jepit(c0, p, z, toe);
            let mut r = self.gen_up_j(p0, z0, ramps0, &OpsiBs { clamp: Some(&cl), ..*o }, kait)?;
            self.lnk_pulih(&mut r.b);
            r
        } else {
            self.gen_up_j(p0, z0, ramps0, o, kait)?
        };
        self.polish(&mut r.b);
        Ok(r)
    }

    /// skor `sc(r)` a92: stCross + stBerm + stWave.ns dari benchStrings(r.B, null) (roadStubs mengubah r.B)
    pub(crate) fn skor_a92(&self, b: &mut [BenchK]) -> f64 {
        if b.is_empty() {
            return 1e6;
        }
        let s = super::string::bench_strings(self, b, &[]);
        super::ketat::skor(self, &s) as f64
    }

    /// `genUp` terluar (a92): bila jalan bersudut (Sudut Tajam), hasil diperiksa uji ketat; bila tidak bersih, dihitung ulang
    /// dengan jalan dibulatkan (RDTMP) dan yang skornya lebih kecil dipakai. Kembali juga (s1, s2) = `window.__SHFB`.
    pub(crate) fn gen_up_a92(&self, p0: Poli, z0: f64, ramps0: Vec<Ramp>, o: &OpsiBs, kait: &mut dyn FnMut(&St, &[Ramp], &HasilBs)) -> Result<(HasilGen, Option<(f64, f64)>), String> {
        if self.op.no_shfb || self.rdtmp.get() || self.rd_join() != Sudut::Miter || ramps0.is_empty() {
            return Ok((self.gen_up_pol(p0, z0, ramps0, o, kait)?, None));
        }
        let (mut r1, e1) = match self.gen_up_pol(p0.clone(), z0, ramps0.clone(), o, kait) {
            Ok(r) => (Some(r), None),
            Err(e) => (None, Some(e)),
        };
        let s1 = match r1.as_mut() {
            Some(r) => self.skor_a92(&mut r.b),
            None => 1e7,
        };
        if r1.is_some() && s1 == 0.0 {
            return Ok((r1.unwrap(), None));
        }
        self.rdtmp.set(true);
        let r2 = self.gen_up_pol(p0, z0, ramps0, o, kait);
        self.rdtmp.set(false);
        let mut r2 = r2.ok();
        let s2 = match r2.as_mut() {
            Some(r) => self.skor_a92(&mut r.b),
            None => 1e7,
        };
        let shfb = Some((s1, s2));
        if let Some(mut r) = r2.take_if(|_| s2 < s1) {
            let why = if s1 >= 1e5 { "gagal dibuat".to_string() } else { format!("{} masalah silang / gelombang", super::klip::js_angka(s1)) };
            r.warn.push(format!("ℹ Jalan dibulatkan dengan radius putar di desain ini: versi jalan bersudut tidak rapi di bentuk ini ({why})."));
            return Ok((r, shfb));
        }
        if let Some(r) = r1 {
            return Ok((r, shfb));
        }
        if let Some(e) = e1 {
            return Err(e);
        }
        r2.map(|r| (r, shfb)).ok_or_else(|| "genUp gagal".into())
    }

    pub(crate) fn gen_up_j(&self, p0: Poli, z0: f64, ramps0: Vec<Ramp>, o: &OpsiBs, kait: &mut dyn FnMut(&St, &[Ramp], &HasilBs)) -> Result<HasilGen, String> {
        let mut b: Vec<BenchK> = Vec::new();
        let mut warn: Vec<String> = Vec::new();
        let mut st = St { up: true, p: p0, z: z0, k: None, fc: None, pend: Rc::new(self.pend0.borrow().clone()) };
        let mut ramps = ramps0;
        for i in 0..150 {
            let r = self.bench_step_j(&st, &ramps, o)?;
            kait(&st, &ramps, &r);
            tambah_warn(&mut warn, &r.warn);
            if r.stop.is_some() {
                break;
            }
            let bench = r.bench.unwrap();
            let (zc, crest) = (bench.zc, bench.crest.clone());
            b.push(bench);
            if o.zmax.is_finite() && zc >= o.zmax - 1e-6 {
                break;
            }
            if self.ada_topo() {
                if self.crest_out(&crest, zc) {
                    break;
                }
            } else if i >= 9 {
                warn.push("Tanpa topografi dan tanpa batas RL atas: dibuat 10 bench.".into());
                break;
            }
            let nx = r.next.unwrap();
            if nx.p.is_empty() {
                break;
            }
            st = nx;
            ramps = r.ramps;
        }
        let (g, rg, rgx) = self.regrade(&mut b);
        let _ = g;
        self.spur(&mut b);
        for r in &rg {
            warn.push(format!("ℹ Tangga jalan RL {} → {} diratakan: dua ruas jalan diberi kemiringan menerus {}%.", klip::f1(r[0]), klip::f1(r[1]), klip::f1(r[2])));
        }
        let (_, gr) = self.ramp_wg();
        for r in &rgx {
            warn.push(format!(
                "⚠ Jalan berhenti di RL {}, {} m di bawah awal ruas berikutnya (RL {}): ruang bench tidak cukup untuk kemiringan {}%. Saran: naikkan kemiringan jalan ke {}% di langkah 3, pindahkan titik awal jalan, atau lebarkan pit di sisi jalan itu.",
                klip::f1(r[0]),
                klip::f1(r[3]),
                klip::f1(r[1]),
                klip::f1(gr * 100.0),
                klip::f1((r[2] * 10.0).ceil() / 10.0)
            ));
        }
        Ok(HasilGen { b, warn, rg, floor: None, ramps })
    }

    /// regrade (a9 genUp): tangga RL antar ruas jalan diratakan bila kemiringan menerusnya ≤ rencana
    fn regrade(&self, b: &mut [BenchK]) -> (f64, Vec<[f64; 3]>, Vec<[f64; 4]>) {
        let (_, g) = self.ramp_wg();
        let mut rg = Vec::new();
        let mut rgx = Vec::new();
        // indeks (bench, jalan) yang memenuhi syarat, berurutan
        let mut idx: Vec<(usize, usize)> = Vec::new();
        for (bi, bb) in b.iter().enumerate() {
            for (ri, rd) in bb.roads.iter().enumerate() {
                if rd.inn.len() > 1 && rd.inn.len() == rd.out.len() {
                    idx.push((bi, ri));
                }
            }
        }
        let cum = |i: &[P3], o: &[P3]| {
            let m: Vec<P2> = i.iter().zip(o).map(|(p, q)| [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]).collect();
            let mut c = vec![0.0];
            for k in 1..m.len() {
                c.push(c[k - 1] + hypot(m[k][0] - m[k - 1][0], m[k][1] - m[k - 1][1]));
            }
            c
        };
        let mid = |i: &[P3], o: &[P3], k: usize| [(i[k][0] + o[k][0]) / 2.0, (i[k][1] + o[k][1]) / 2.0];
        for k in 0..idx.len().saturating_sub(1) {
            let (ra, rc) = (idx[k], idx[k + 1]);
            let (ea, ma, ca, z0a) = {
                let a = &b[ra.0].roads[ra.1];
                (a.inn[a.inn.len() - 1], mid(&a.inn, &a.out, a.inn.len() - 1), cum(&a.inn, &a.out), a.inn[0][2])
            };
            let (sc, mc, cc, z1c) = {
                let c = &b[rc.0].roads[rc.1];
                (c.inn[0], mid(&c.inn, &c.out, 0), cum(&c.inn, &c.out), c.inn[c.inn.len() - 1][2])
            };
            let gap = hypot(mc[0] - ma[0], mc[1] - ma[1]);
            let dz = sc[2] - ea[2];
            let e0 = crate::js::r_fixed(ea[2], 2);
            let s0 = crate::js::r_fixed(sc[2], 2);
            if gap > 2.5 || dz <= 0.05 || dz > 1.5 {
                continue;
            }
            let (la, lc) = (ca[ca.len() - 1], cc[cc.len() - 1]);
            let lt = la + gap + lc;
            if lt < 1.0 {
                continue;
            }
            let gg = (z1c - z0a) / lt;
            if gg <= 0.0 {
                continue;
            }
            if gg > g + 0.001 {
                rgx.push([e0, s0, crate::js::r_fixed(gg * 100.0, 1), crate::js::r_fixed(dz, 2)]);
                continue;
            }
            {
                let a = &mut b[ra.0].roads[ra.1];
                for i in 0..a.inn.len() {
                    let zz = z0a + gg * ca[i];
                    a.inn[i][2] = zz;
                    a.out[i][2] = zz;
                }
            }
            {
                let c = &mut b[rc.0].roads[rc.1];
                for i in 0..c.inn.len() {
                    let zz = z0a + gg * (la + gap + cc[i]);
                    c.inn[i][2] = zz;
                    c.out[i][2] = zz;
                }
            }
            rg.push([e0, s0, crate::js::r_fixed(gg * 100.0, 1)]);
        }
        (g, rg, rgx)
    }

    /// taji jalan (a9 genUp): sisi badan jalan yang menjadi taji dibuat melandai
    fn spur(&self, b: &mut [BenchK]) {
        if b.len() <= 1 {
            return;
        }
        let kl = &self.kl;
        struct Q {
            rd: (usize, usize),
            k: usize,
            l: f64,
            z: f64,
            p: crate::clipper::Path,
            m: P2,
            n: P2,
        }
        let mut q: Vec<Q> = Vec::new();
        for (bi, bb) in b.iter().enumerate() {
            for (ri, rd) in bb.roads.iter().enumerate() {
                if rd.inn.len() < 2 || rd.inn.len() != rd.out.len() {
                    continue;
                }
                for k in 1..rd.inn.len() {
                    let (a0, a1, b1, b0) = (rd.inn[k - 1], rd.inn[k], rd.out[k], rd.out[k - 1]);
                    q.push(Q {
                        rd: (bi, ri),
                        k,
                        l: hypot(a1[0] - a0[0], a1[1] - a0[1]),
                        z: (a0[2] + a1[2] + b0[2] + b1[2]) / 4.0,
                        p: kl.to_c(&[[a0[0], a0[1]], [a1[0], a1[1]], [b1[0], b1[1]], [b0[0], b0[1]]]),
                        m: [(a0[0] + a1[0] + b0[0] + b1[0]) / 4.0, (a0[1] + a1[1] + b0[1] + b1[1]) / 4.0],
                        n: [(b0[0] + b1[0] - a0[0] - a1[0]) / 2.0, (b0[1] + b1[1] - a0[1] - a1[1]) / 2.0],
                    });
                }
            }
        }
        if !q.is_empty() {
            let rgs: Vec<(f64, Vec<Vec<P2>>)> = b.iter().map(|bb| (bb.zt, bb.toe.iter().map(|r| kl.ring_of(r)).collect())).collect();
            let low_at = |z: f64| {
                let mut best: Option<&(f64, Vec<Vec<P2>>)> = None;
                for g in &rgs {
                    if g.0 <= z - 0.5 && best.is_none_or(|bb| g.0 > bb.0) {
                        best = Some(g);
                    }
                }
                best
            };
            let in_r = |r: &[Vec<P2>], p: P2| {
                let mut c = false;
                for x in r {
                    if in_poly(p, x) {
                        c = !c;
                    }
                }
                c
            };
            let mut k = q.len();
            while k > 0 {
                k -= 1;
                let g = low_at(q[k].z);
                let Some(g) = g.filter(|g| !g.1.is_empty()) else {
                    q.remove(k);
                    continue;
                };
                let l = or(hypot(q[k].n[0], q[k].n[1]), 1.0);
                let (ux, uy) = (q[k].n[0] / l, q[k].n[1] / l);
                let d = l / 2.0 + 2.0;
                let pa = [q[k].m[0] + ux * d, q[k].m[1] + uy * d];
                let pb = [q[k].m[0] - ux * d, q[k].m[1] - uy * d];
                if !(in_r(&g.1, pa) && in_r(&g.1, pb)) {
                    q.remove(k);
                }
            }
        }
        if !q.is_empty() {
            let (wr, _) = self.ramp_wg();
            let mut keep: Vec<Q> = Vec::new();
            let mut i = 0;
            let n = q.len();
            let mut take: Vec<bool> = vec![false; n];
            while i < n {
                let mut j = i;
                let mut l = q[i].l;
                while j + 1 < n && q[j + 1].rd == q[i].rd && q[j + 1].k == q[j].k + 1 {
                    j += 1;
                    l += q[j].l;
                }
                if l >= wr {
                    for t in take.iter_mut().take(j + 1).skip(i) {
                        *t = true;
                    }
                }
                i = j + 1;
            }
            for (x, t) in q.into_iter().zip(take) {
                if t {
                    keep.push(x);
                }
            }
            q = keep;
        }
        if q.is_empty() {
            return;
        }
        let ar = |x: &Paths| x.iter().fold(0.0, |t, r| t + c_area(r).abs());
        let k0 = kl.cor.get();
        kl.cor.set(Sudut::Miter);
        let hm = 3.0 * self.prm_at(b[0].zt + 0.01).h;
        let fz = |z: f64| -> Paths {
            let mut g: Vec<(f64, f64, Paths)> = Vec::new();
            for x in &q {
                let hh = x.z - z;
                if hh <= 0.05 || hh > hm {
                    continue;
                }
                let d = proj_dist(hh, &self.prm_at(z + 0.01));
                let key = klip::js_round(d * 4.0);
                let p = orient_all(&vec![x.p.clone()]).remove(0);
                match g.iter_mut().find(|e| e.0 == key) {
                    Some(e) => e.2.push(p),
                    None => g.push((key, d, vec![p])),
                }
            }
            let mut u: Paths = Vec::new();
            for e in &g {
                let o = kl.c_off(&kl.c_bool(&e.2, &Vec::new(), ClipType::Union), e.1);
                u = if !u.is_empty() { kl.c_union(&u, &o) } else { o };
            }
            u
        };
        for i in 0..b.len() {
            let f = fz(b[i].zt);
            if !f.is_empty() && !b[i].toe.is_empty() {
                let t = spur_cut(kl, &b[i].toe, &f);
                if !t.is_empty() && ar(&b[i].toe) - ar(&t) > 0.5 {
                    let sh = i > 0 && Rc::ptr_eq(&b[i - 1].crest, &b[i].toe);
                    if b[i].sp0.is_none() {
                        b[i].sp0 = Some(b[i].toe.clone());
                    }
                    let t = Rc::new(t);
                    b[i].toe = t.clone();
                    if sh {
                        b[i - 1].crest = t;
                    }
                }
            }
            let tersambung = i + 1 < b.len() && Rc::ptr_eq(&b[i + 1].toe, &b[i].crest);
            if !b[i].crest.is_empty() && !tersambung {
                let fc = fz(b[i].zc);
                if !fc.is_empty() {
                    let c = spur_cut(kl, &b[i].crest, &fc);
                    if !c.is_empty() && ar(&b[i].crest) - ar(&c) > 0.5 {
                        b[i].crest = Rc::new(c);
                    }
                }
            }
        }
        kl.cor.set(k0);
    }

    /// `genDown(C0,zc0,o)` (inti, tanpa pembungkus a92)
    pub(crate) fn gen_down_j(&self, c0: Poli, zc0: f64, ramps0: Vec<Ramp>, o: &OpsiBs, kait: &mut dyn FnMut(&St, &[Ramp], &HasilBs)) -> Result<HasilGen, String> {
        // a23 pembungkus genDown: noAdopt, tanpa jalan, jepit = terClip(clamp lama)
        if self.ter().is_some() {
            self.ter_mulai(zc0);
            let c_lama = o.clamp;
            let jt = move |p: &Poli, z: f64, toe: bool| -> Poli {
                let q = match c_lama {
                    Some(c) => c(p, z, toe),
                    None => p.clone(),
                };
                self.ter_clip(&q, z, toe)
            };
            let o2 = OpsiBs { clamp: Some(&jt), fin: None, ..*o };
            let _ = ramps0;
            return self.gen_down_j0(c0, zc0, Vec::new(), &o2, kait);
        }
        self.gen_down_j0(c0, zc0, ramps0, o, kait)
    }
    fn gen_down_j0(&self, c0: Poli, zc0: f64, ramps0: Vec<Ramp>, o: &OpsiBs, kait: &mut dyn FnMut(&St, &[Ramp], &HasilBs)) -> Result<HasilGen, String> {
        let mut b: Vec<BenchK> = Vec::new();
        let mut warn: Vec<String> = Vec::new();
        let p0 = match o.clamp {
            Some(cl) => cl(&c0, zc0, false),
            None => c0,
        };
        let mut st = St { up: false, p: p0, z: zc0, k: None, fc: None, pend: Default::default() };
        let mut ramps = ramps0;
        let mut floor: Option<(f64, Poli)> = None;
        for _i in 0..150 {
            if o.zmin.is_finite() && st.z - self.prm_at(st.z - 0.01).h < o.zmin - 1e-6 {
                floor = Some((st.z, st.p.clone()));
                break;
            }
            let r = self.bench_step_j(&st, &ramps, o)?;
            kait(&st, &ramps, &r);
            tambah_warn(&mut warn, &r.warn);
            if r.stop.is_some() && r.bench.is_none() {
                floor = Some((st.z, st.p.clone()));
                if b.is_empty() {
                    warn.push("Poligon crest terlalu sempit untuk satu bench pun.".into());
                }
                break;
            }
            let bench = r.bench.unwrap();
            let stop = r.stop;
            let (zt, toe) = (bench.zt, bench.toe.clone());
            b.push(bench);
            if stop.is_some() {
                floor = Some((zt, toe));
                break;
            }
            st = r.next.unwrap();
            ramps = r.ramps;
        }
        if floor.is_none()
            && let Some(l) = b.last()
        {
            floor = Some((l.zt, l.toe.clone()));
        }
        if let Some(f) = floor.as_ref()
            && o.zmin.is_finite()
            && f.0 > o.zmin + 0.01
        {
            warn.push(format!(
                "RL bawah {} tidak tercapai — galian berhenti di lantai RL {} karena bench di bawahnya lebih sempit dari lantai minimum atau sudah di luar batas pit final.",
                klip::f1(o.zmin),
                klip::f1(f.0)
            ));
        }
        if self.ada_topo()
            && let Some(f) = floor.as_ref()
        {
            for rm in &ramps {
                if !rm.act && !rm.ended && !rm.free {
                    warn.push(format!(
                        "ℹ Jalan {} tidak diperlukan: lantai RL {} terbuka langsung ke permukaan (bibir pit di sisi rendah tidak lebih tinggi dari lantai) — alat masuk dari sisi rendah tanpa ramp.",
                        rm.nm,
                        klip::f1(f.0)
                    ));
                }
            }
        }
        Ok(HasilGen { b, warn, rg: Vec::new(), floor, ramps })
    }
}

/// `projDist(D,p)`
pub(crate) fn proj_dist(d: f64, p: &Prm) -> f64 {
    if d <= 0.0 {
        return 0.0;
    }
    let n = d / p.h;
    n * p.a + (n / jmax(1.0, p.n) + 1e-6).floor() * p.b
}

/// `spurCut(R,F)`
fn spur_cut(kl: &klip::Kl, r: &Paths, f: &Paths) -> Paths {
    let mut o: Paths = Vec::new();
    for x in r {
        let a0 = c_area(x).abs();
        if c_area(x) < 0.0 {
            o.push(x.clone());
            continue;
        }
        let t = kl.c_diff(&vec![x.clone()], f);
        let a1 = t.iter().fold(0.0, |u, q| u + if c_area(q) > 0.0 { c_area(q) } else { 0.0 });
        if a1 < 0.75 * a0 {
            o.push(x.clone());
        } else {
            o.extend(t);
        }
    }
    o
}

// ------------------------------------------------------------------ API uji paritas (dipakai tests/jalan_paritas.rs)

/// penanda global saat panggilan direkam: CORNER, RDTMP, RDINW
#[derive(Clone, Copy, Debug)]
pub struct Bendera {
    pub cor: Sudut,
    pub rdtmp: bool,
    pub rdinw: bool,
}

fn mesin<'a>(k: &'a super::Konteks, op: &'a super::Opsi, b: Bendera) -> Mesin<'a> {
    let m = Mesin::new(k, op);
    m.kl.cor.set(b.cor);
    m.rdtmp.set(b.rdtmp);
    m.rdinw.set(b.rdinw);
    m
}

/// keluaran downRamp untuk uji: (add, roads, warn, rm)
pub type KeluarDr = (Paths, Vec<Road>, Vec<String>, Ramp);

/// `downRamp` satu panggilan; `prm` = [H, A, B, N, a] objek `p`
#[allow(clippy::too_many_arguments)]
pub fn uji_down_ramp(k: &super::Konteks, b: Bendera, p_st: &Paths, rm: &Ramp, prm: [f64; 5], zig: bool, z: f64, z0: f64, up: bool, oo: Option<(f64, bool)>) -> Result<KeluarDr, String> {
    let op = super::Opsi::default();
    let m = mesin(k, &op, b);
    let p = Prm { h: prm[0], aa: prm[1], b: prm[2], n: prm[3], a: prm[4] };
    let r = m.down_ramp(p_st, rm, &p, zig, z, z0, up, oo)?;
    Ok((r.add, r.roads, r.warn, r.rm))
}

/// keluaran benchStep untuk uji
pub struct KeluarBs {
    pub stop: Option<&'static str>,
    pub warn: Vec<String>,
    pub ramps: Vec<Ramp>,
    /// (zt, zc, toe, crest, berm, A, roads)
    pub bench: Option<(f64, f64, Paths, Paths, bool, f64, Vec<Road>)>,
    /// (P, z, K)
    pub next: Option<(Paths, f64, Option<Paths>)>,
}

fn keluar_bs(r: HasilBs) -> KeluarBs {
    KeluarBs {
        stop: r.stop,
        warn: r.warn,
        ramps: r.ramps,
        bench: r.bench.map(|x| (x.zt, x.zc, (*x.toe).clone(), (*x.crest).clone(), x.berm, x.a, x.roads)),
        next: r.next.map(|x| ((*x.p).clone(), x.z, x.k.map(|k| (*k).clone()))),
    }
}

/// `benchStep` satu panggilan tanpa jepit (desain dari dasar)
#[allow(clippy::too_many_arguments)]
pub fn uji_bench_step(k: &super::Konteks, b: Bendera, up: bool, z: f64, p: &Paths, kk: Option<&Paths>, ramps: &[Ramp], zref: f64) -> Result<KeluarBs, String> {
    let op = super::Opsi::default();
    let m = mesin(k, &op, b);
    let st = St { up, p: Rc::new(p.clone()), z, k: kk.map(|x| Rc::new(x.clone())), fc: None, pend: Default::default() };
    let o = OpsiBs { zref, zmax: f64::NAN, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
    Ok(keluar_bs(m.bench_step_j(&st, ramps, &o)?))
}

/// keluaran genUp untuk uji: bench (zt, zc, toe, crest, berm, A, roads), warn, B._rg
pub type KeluarGen = (Vec<(f64, f64, Paths, Paths, bool, f64, Vec<Road>)>, Vec<String>, Vec<[f64; 3]>);

/// inti `genUp` dengan jalan dari `startSet` + `rampsInit` project (satu area, dari dasar); `jejak` menerima tiap langkah
pub fn uji_gen_up(k: &super::Konteks, b: Bendera, jejak: &mut dyn FnMut(&KeluarBs)) -> Result<KeluarGen, String> {
    let op = super::Opsi::default();
    let m = mesin(k, &op, b);
    let base_p = m.base_p();
    let z = m.area_z();
    let p0 = m.topo_fit(&base_p, z);
    let ramps = m.ramps_init(&base_p);
    let top = m.a_top();
    let o = OpsiBs { zref: z, zmax: if top.is_finite() { top } else { f64::NAN }, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
    let r = m.gen_up_j(p0, z, ramps, &o, &mut |_, _, h| {
        let x = KeluarBs {
            stop: h.stop,
            warn: h.warn.clone(),
            ramps: h.ramps.clone(),
            bench: h.bench.as_ref().map(|x| (x.zt, x.zc, (*x.toe).clone(), (*x.crest).clone(), x.berm, x.a, x.roads.clone())),
            next: h.next.as_ref().map(|x| ((*x.p).clone(), x.z, x.k.as_ref().map(|k| (**k).clone()))),
        };
        jejak(&x)
    })?;
    let mut bb = r.b;
    m.polish(&mut bb); // pembungkus a27:36
    // a92 (sudut Tajam, ada jalan) menskor tiap putaran dengan benchStrings → roadStubs mengubah roads B hasil itu
    if k.corner == Sudut::Miter && !op.no_shfb && bb.iter().any(|q| !q.roads.is_empty()) {
        super::string::road_stubs(&m, &mut bb);
    }
    Ok((bb.into_iter().map(|x| (x.zt, x.zc, (*x.toe).clone(), (*x.crest).clone(), x.berm, x.a, x.roads)).collect(), r.warn, r.rg))
}

/// string kerja untuk uji paritas benchStrings
#[derive(Clone, Debug)]
pub struct StrUji {
    pub t: String,
    pub z: f64,
    pub pts: Vec<P3>,
    pub pts0: Option<Vec<P3>>,
    pub sm: bool,
    pub fin: bool,
    pub cap: bool,
    pub bs: bool,
}

/// Uji: genUp (seperti `uji_gen_up`) lalu benchStrings(B, null) dengan kait per tingkat rantai pembungkus.
pub fn uji_bench_strings(k: &super::Konteks, b: Bendera, kait: &mut dyn FnMut(&str, &[StrUji])) -> Result<(Vec<super::ketat::Temuan>, Vec<super::ketat::Temuan>, super::ketat::Gelombang), String> {
    let op = super::Opsi::default();
    let m = mesin(k, &op, b);
    let base_p = m.base_p();
    let z = m.area_z();
    let p0 = m.topo_fit(&base_p, z);
    let ramps = m.ramps_init(&base_p);
    let top = m.a_top();
    let o = OpsiBs { zref: z, zmax: if top.is_finite() { top } else { f64::NAN }, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
    let r = m.gen_up_j(p0, z, ramps, &o, &mut |_, _, _| {})?;
    let mut bb = r.b;
    m.polish(&mut bb);
    m.rdtmp.set(false); // a92: sc() dipanggil sesudah RDTMP dikembalikan
    let s = super::string::bench_strings_k(&m, &mut bb, &[], &mut |nm, s| {
        let v: Vec<StrUji> = s.iter().map(|q| StrUji { t: q.t.to_string(), z: q.z, pts: q.pts.clone(), pts0: q.pts0.clone(), sm: q.sm, fin: q.fin, cap: q.cap, bs: q.bs }).collect();
        kait(nm, &v)
    });
    Ok((super::ketat::st_cross(&m, &s), super::ketat::st_berm(&m, &s), super::ketat::st_wave(&m, &s)))
}

/// Uji: genUp terluar (a92) dari project seperti startSet → (B, warn, (s1, s2) bila putaran kedua dijalankan)
pub fn uji_gen_up_a92(k: &super::Konteks, b: Bendera) -> Result<(Vec<(f64, f64, Paths, Paths, bool, f64, Vec<Road>)>, Vec<String>, Option<(f64, f64)>), String> {
    let op = super::Opsi::default();
    let m = mesin(k, &op, b);
    let base_p = m.base_p();
    let z = m.area_z();
    let p0 = m.topo_fit(&base_p, z);
    let ramps = m.ramps_init(&base_p);
    let top = m.a_top();
    let o = OpsiBs { zref: z, zmax: if top.is_finite() { top } else { f64::NAN }, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
    let (r, shfb) = m.gen_up_a92(p0, z, ramps, &o, &mut |_, _, _| {})?;
    Ok((r.b.into_iter().map(|x| (x.zt, x.zc, (*x.toe).clone(), (*x.crest).clone(), x.berm, x.a, x.roads)).collect(), r.warn, shfb))
}

/// cangkang rampInward → peta crest (RL crest) & toe (RL toe), kunci `Math.round(z*100)`, entri belakangan menimpa
pub(crate) struct Cangkang {
    cr: std::collections::HashMap<i64, Poli>,
    to: std::collections::HashMap<i64, Poli>,
}
impl Cangkang {
    pub(crate) fn baru(sb: &[(f64, f64, Poli, Poli)]) -> Self {
        let kz = |z: f64| klip::js_round(z * 100.0) as i64;
        let mut c = Cangkang { cr: Default::default(), to: Default::default() };
        for (zt, zc, toe, crest) in sb {
            c.cr.insert(kz(*zc), crest.clone());
            c.to.insert(kz(*zt), toe.clone());
        }
        c
    }
    /// `clamp(P,z,kind)`; `toe` = kind 'T'
    pub(crate) fn jepit(&self, kl: &klip::Kl, p: &Poli, z: f64, toe: bool) -> Poli {
        let r = (if toe { &self.to } else { &self.cr }).get(&(klip::js_round(z * 100.0) as i64));
        match r {
            Some(r) if !p.is_empty() => Rc::new(kl.c_inter(p, r)),
            _ => p.clone(),
        }
    }
}

/// `benchStep` satu panggilan dengan opsi lengkap (turun / jalan ke dalam): `cangkang` = bench cangkang (zt, zc, toe, crest)
#[allow(clippy::too_many_arguments)]
pub fn uji_bench_step_o(k: &super::Konteks, b: Bendera, up: bool, z: f64, p: &Paths, kk: Option<&Paths>, ramps: &[Ramp], zref: f64, zmax: f64, zmin: f64, inward: bool, no_k: bool, cangkang: Option<&[(f64, f64, Paths, Paths)]>) -> Result<KeluarBs, String> {
    let op = super::Opsi::default();
    let m = mesin(k, &op, b);
    let st = St { up, p: Rc::new(p.clone()), z, k: kk.map(|x| Rc::new(x.clone())), fc: None, pend: Default::default() };
    let cg = cangkang.map(|s| Cangkang::baru(&s.iter().map(|(a, b, c, d)| (*a, *b, Rc::new(c.clone()), Rc::new(d.clone()))).collect::<Vec<_>>()));
    let jp = |p: &Poli, z: f64, t: bool| cg.as_ref().unwrap().jepit(&m.kl, p, z, t);
    let o = OpsiBs { zref, zmax, zmin, clamp: if cg.is_some() { Some(&jp) } else { None }, inward, no_k, fin: None, proj: None };
    Ok(keluar_bs(m.bench_step_j(&st, ramps, &o)?))
}

/// hasil rampInward untuk uji: Ok(Some((B, warn))) / Ok(None) / Err(pesan)
pub type KeluarRi = Result<Option<(Vec<(f64, f64, Paths, Paths, bool, f64, Vec<Road>)>, Vec<String>)>, String>;

/// Uji: runNew cabang jalan sampai rampInward. `jejak` menerima tiap benchStep DI DALAM rampInward (+ penanda rdtmp, rdinw).
pub fn uji_ramp_inward(k: &super::Konteks, b: Bendera, jejak: &mut dyn FnMut(&KeluarBs, bool, bool)) -> Result<KeluarRi, String> {
    let op = super::Opsi::default();
    let m = mesin(k, &op, b);
    let base_p = m.base_p();
    let z = m.area_z();
    let p0 = m.topo_fit(&base_p, z);
    let floors = vec![super::bangkit::Lantai { z, p: p0.clone() }];
    let ramps = m.ramps_init(&base_p);
    let top = m.a_top();
    let zmax = if top.is_finite() { top } else { f64::NAN };
    let o = OpsiBs { zref: z, zmax, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
    let (r, _) = m.gen_up_a92(p0.clone(), z, ramps, &o, &mut |_, _, _| {})?;
    let res = m.ramp_inward(&p0, z, &floors, &base_p, &r.b, zmax, &mut |_, _, h| {
        let x = KeluarBs {
            stop: h.stop,
            warn: h.warn.clone(),
            ramps: h.ramps.clone(),
            bench: h.bench.as_ref().map(|x| (x.zt, x.zc, (*x.toe).clone(), (*x.crest).clone(), x.berm, x.a, x.roads.clone())),
            next: h.next.as_ref().map(|x| ((*x.p).clone(), x.z, x.k.as_ref().map(|k| (**k).clone()))),
        };
        jejak(&x, m.rdtmp.get(), m.rdinw.get())
    });
    Ok(res.map(|o| o.map(|(bb, w, _, _)| (bb.into_iter().map(|x| (x.zt, x.zc, (*x.toe).clone(), (*x.crest).clone(), x.berm, x.a, x.roads)).collect(), w))))
}
