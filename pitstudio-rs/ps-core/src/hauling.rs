//! a15 Pit Studio HTML — Hauling Road (jalan luar poligon pit) dengan potong / timbun: jalur Lurus (titik belok), Berkelok
//! (Dijkstra berarah 16 di raster topografi, 3 denda kemiringan), Zigzag (switchback geometris), Spiral; profil RL ≤ grade,
//! pelebaran tikungan, lereng potong bertingkat + timbunan, volume, string, permukaan 3DFACE. Trig = `jsmath` (V8).

use crate::clipper::Paths;
use crate::desain::bangkit::Mesin;
use crate::desain::halus::{densify, rdp3};
use crate::desain::klip::{f1, hypot, js_round};
use crate::jsmath;
use crate::permukaan_pit::in_foot;
use std::f64::consts::PI;

type P3 = [f64; 3];
type P2 = [f64; 2];
/// titik alinyemen: E, N, 0, penanda ruas tikungan
type Q4 = [f64; 4];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Pola {
    Lurus,
    #[default]
    Berkelok,
    Zigzag,
    Spiral,
}

/// Isian jendela Hauling Road; NaN = kosong (bawaan).
#[derive(Clone, Debug)]
pub struct Masukan {
    /// true = titik awal klik sendiri, false = dari ujung atas jalan pit
    pub bebas: bool,
    pub awal: Option<P2>,
    pub tujuan: Option<P2>,
    pub belok: Vec<P2>,
    pub pola: Pola,
    pub rl_awal: f64,
    pub rl_akhir: f64,
    /// grade %, lebar m, grade tikungan %, pelebaran tikungan m
    pub grade: f64,
    pub lebar: f64,
    pub grade_tikung: f64,
    pub pelebaran: f64,
    pub jari: f64,
    pub lintasan: f64,
    pub lereng_potong: f64,
    pub lereng_timbun: f64,
    /// "Jangan lewati desain pit"
    pub hindari: bool,
}

impl Default for Masukan {
    fn default() -> Self {
        Masukan {
            bebas: false,
            awal: None,
            tujuan: None,
            belok: Vec::new(),
            pola: Pola::Berkelok,
            rl_awal: f64::NAN,
            rl_akhir: f64::NAN,
            grade: f64::NAN,
            lebar: f64::NAN,
            grade_tikung: 0.0,
            pelebaran: f64::NAN,
            jari: 15.0,
            lintasan: 150.0,
            lereng_potong: 70.0,
            lereng_timbun: 37.0,
            hindari: true,
        }
    }
}

/// Pit yang sedang tampil (`curR()`): titik awal, tapak, permukaan, string.
pub struct Acuan<'a> {
    /// `xrStart(R)`
    pub awal: Option<(P3, &'static str)>,
    pub foot: &'a [Vec<P2>],
    pub grid: Option<&'a crate::tin_pit::Grid>,
    pub s: Vec<&'a [P3]>,
}

/// Permukaan jalan: segitiga + jenis (0 badan, 1 potong, 2 timbun)
#[derive(Clone, Debug, Default)]
pub struct Permukaan {
    pub p: Vec<P3>,
    pub t: Vec<[u32; 3]>,
    pub k: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Jalan {
    pub st: P3,
    pub asal: &'static str,
    pub tg: P2,
    pub otomatis: bool,
    pub q: Vec<Q4>,
    pub zz: Vec<f64>,
    pub tt: Vec<f64>,
    pub l: f64,
    pub gmax: f64,
    pub vc: f64,
    pub vf: f64,
    pub dc_m: f64,
    pub df_m: f64,
    pub berm: usize,
    /// selisih RL ujung jalan terhadap RL tujuan
    pub selisih: f64,
    pub ze: f64,
    pub zs: f64,
    /// RL tujuan tercapai
    pub capai: bool,
    pub need: f64,
    pub lf: f64,
    pub gh: f64,
    pub e_max: f64,
    pub balik: usize,
    pub jari: f64,
    pub pola: Pola,
    pub label: String,
    /// (tipe xroad / xcut / xfill, RL rata-rata, titik)
    pub s: Vec<(&'static str, f64, Vec<P3>)>,
    pub surf: Option<Permukaan>,
    pub g: f64,
    pub w: f64,
    pub bebas: bool,
    hit: Option<String>,
}

#[derive(Clone, Copy, Default)]
struct Ops {
    k: f64,
    dir0: f64,
    pbuf: f64,
}

/// `+v||b`
fn atau(v: f64, b: f64) -> f64 {
    if v.is_nan() || v == 0.0 { b } else { v }
}
fn d2(a: &[f64], b: &[f64]) -> f64 {
    hypot(a[0] - b[0], a[1] - b[1])
}
fn lipat(mut d: f64) -> f64 {
    while d > PI {
        d -= 2.0 * PI;
    }
    while d < -PI {
        d += 2.0 * PI;
    }
    d
}

/// `xrFillet(P,i,r)`
fn fillet(p: &[Q4], i: usize, r: f64) -> Vec<P2> {
    let (a, v, b) = (p[i - 1], p[i], p[i + 1]);
    let (mut ax, mut ay, mut bx, mut by) = (a[0] - v[0], a[1] - v[1], b[0] - v[0], b[1] - v[1]);
    let (la, lb) = (hypot(ax, ay), hypot(bx, by));
    if la < 1e-6 || lb < 1e-6 {
        return vec![[v[0], v[1]]];
    }
    ax /= la;
    ay /= la;
    bx /= lb;
    by /= lb;
    let cs = (-1f64).max(1f64.min(ax * bx + ay * by));
    let th = jsmath::acos(cs);
    if th > PI * 0.97 {
        return vec![[v[0], v[1]]];
    }
    let turn = PI - th;
    let mut t = r * jsmath::tan(turn / 2.0);
    t = t.min(0.45 * la).min(0.45 * lb);
    let rr = t / jsmath::tan(turn / 2.0);
    let p1 = [v[0] + ax * t, v[1] + ay * t];
    let p2 = [v[0] + bx * t, v[1] + by * t];
    let (bxs, bys) = (ax + bx, ay + by);
    let bl = atau(hypot(bxs, bys), 1.0);
    let dc = rr / jsmath::sin(th / 2.0);
    let c = [v[0] + bxs / bl * dc, v[1] + bys / bl * dc];
    let a1 = jsmath::atan2(p1[1] - c[1], p1[0] - c[0]);
    let a2 = jsmath::atan2(p2[1] - c[1], p2[0] - c[0]);
    let da = lipat(a2 - a1);
    let m = 2f64.max((da.abs() / 0.15).ceil());
    (0..=m as usize)
        .map(|k| {
            let q = a1 + da * k as f64 / m;
            [c[0] + rr * jsmath::cos(q), c[1] + rr * jsmath::sin(q)]
        })
        .collect()
}

/// `xrDens(P,step)`
fn dens(p: &[Q4], step: f64) -> Vec<Q4> {
    let mut o = Vec::new();
    for w in p.windows(2) {
        let (a, b) = (w[0], w[1]);
        let m = 1f64.max((d2(&b, &a) / step).ceil());
        for k in 0..m as usize {
            let t = k as f64 / m;
            o.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, 0.0, a[3]]);
        }
    }
    let z = p[p.len() - 1];
    o.push([z[0], z[1], 0.0, 0.0]);
    o
}

/// `xrDeloop(P)`
fn deloop(p: Vec<P3>) -> Vec<P3> {
    if p.len() < 4 {
        return p;
    }
    let x = |a: P3, b: P3, c: P3, d: P3| -> Option<f64> {
        let (r, q) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
        let den = r[0] * q[1] - r[1] * q[0];
        if den.abs() < 1e-12 {
            return None;
        }
        let t = ((c[0] - a[0]) * q[1] - (c[1] - a[1]) * q[0]) / den;
        let u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den;
        (t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0).then_some(t)
    };
    let mut q = p;
    let (mut it, mut i) = (0, 0usize);
    while i + 3 < q.len() && it < 500 {
        let mut j = q.len() - 2;
        while j > i + 1 {
            if let Some(t) = x(q[i], q[i + 1], q[j], q[j + 1]) {
                let c = [q[i][0] + (q[i + 1][0] - q[i][0]) * t, q[i][1] + (q[i + 1][1] - q[i][1]) * t, (q[i][2] + q[j + 1][2]) / 2.0];
                q.splice(i + 1..j + 1, [c]);
                it += 1;
                break;
            }
            j -= 1;
        }
        i += 1;
    }
    q
}

/// `xrSurf(SL,SR)`
fn surf(sl: &[Vec<P3>], sr: &[Vec<P3>]) -> Option<Permukaan> {
    let n = sl.len();
    if n < 2 {
        return None;
    }
    let ml = sl.iter().map(|s| s.len()).max().unwrap_or(1).max(1);
    let mr = sr.iter().map(|s| s.len()).max().unwrap_or(1).max(1);
    let cols = ml + mr;
    let mut o = Permukaan::default();
    let mut kind: Vec<Vec<u8>> = Vec::with_capacity(n);
    for i in 0..n {
        let mut l = sl[i].clone();
        let mut r = sr[i].clone();
        l.resize(ml, sl[i][sl[i].len() - 1]);
        r.resize(mr, sr[i][sr[i].len() - 1]);
        l.reverse();
        l.extend(r);
        kind.push((0..cols).map(|j| if j == ml - 1 { 0 } else if l[j][2] > l[ml - 1][2] + 0.05 || l[j][2] > l[ml][2] + 0.05 { 1 } else { 2 }).collect());
        o.p.extend(l);
    }
    let ar = |p: &[P3], a: usize, b: usize, c: usize| ((p[b][0] - p[a][0]) * (p[c][1] - p[a][1]) - (p[c][0] - p[a][0]) * (p[b][1] - p[a][1])).abs() + (p[b][2] - p[a][2]).abs() + (p[c][2] - p[a][2]).abs();
    for i in 0..n - 1 {
        for j in 0..cols - 1 {
            let a = i * cols + j;
            let (b, c, d) = (a + 1, a + cols + 1, a + cols);
            let k = if j == ml - 1 { 0 } else if j < ml - 1 { kind[i][j] } else { kind[i][j + 1] };
            for (x, y) in [(b, c), (c, d)] {
                if ar(&o.p, a, x, y) > 1e-6 {
                    o.t.push([a as u32, x as u32, y as u32]);
                    o.k.push(k);
                }
            }
        }
    }
    Some(o)
}

const DV: [[i64; 2]; 16] = [[1, 0], [2, 1], [1, 1], [1, 2], [0, 1], [-1, 2], [-1, 1], [-2, 1], [-1, 0], [-2, -1], [-1, -1], [-1, -2], [0, -1], [1, -2], [1, -1], [2, -1]];

struct Ras {
    x0: f64,
    y0: f64,
    c: f64,
    nx: usize,
    ny: usize,
    t: Vec<f32>,
    ok: Vec<bool>,
    dalam: Vec<bool>,
}
impl Ras {
    fn idx(&self, x: f64, y: f64) -> Option<usize> {
        let (i, j) = (js_round((x - self.x0) / self.c), js_round((y - self.y0) / self.c));
        (i >= 0.0 && j >= 0.0 && i < self.nx as f64 && j < self.ny as f64).then(|| j as usize * self.nx + i as usize)
    }
    /// pencari jalur berarah: keadaan = (sel, arah 16), tiap langkah belok ≤ 1 arah
    fn dijk(&self, a0: usize, a1: usize, g: f64, kk: f64, bebas: bool) -> Option<Vec<P3>> {
        const ND: usize = 16;
        let mut d = vec![f64::INFINITY; self.t.len() * ND];
        let mut p = vec![-1i32; self.t.len() * ND];
        let (mut hk, mut hd): (Vec<usize>, Vec<f64>) = (Vec::new(), Vec::new());
        fn push(hk: &mut Vec<usize>, hd: &mut Vec<f64>, d: f64, k: usize) {
            let mut i = hk.len();
            hk.push(k);
            hd.push(d);
            while i > 0 {
                let p = (i - 1) >> 1;
                if hd[p] <= d {
                    break;
                }
                hk[i] = hk[p];
                hd[i] = hd[p];
                i = p;
            }
            hk[i] = k;
            hd[i] = d;
        }
        fn pop(hk: &mut Vec<usize>, hd: &mut Vec<f64>) -> (f64, usize) {
            let (k0, d0) = (hk[0], hd[0]);
            let (k, d) = (hk.pop().unwrap(), hd.pop().unwrap());
            let n = hk.len();
            if n > 0 {
                let mut i = 0;
                loop {
                    let mut l = 2 * i + 1;
                    if l >= n {
                        break;
                    }
                    if l + 1 < n && hd[l + 1] < hd[l] {
                        l += 1;
                    }
                    if hd[l] >= d {
                        break;
                    }
                    hk[i] = hk[l];
                    hd[i] = hd[l];
                    i = l;
                }
                hk[i] = k;
                hd[i] = d;
            }
            (d0, k0)
        }
        for h in 0..ND {
            d[a0 * ND + h] = 0.0;
            push(&mut hk, &mut hd, 0.0, a0 * ND + h);
        }
        let c = self.c;
        let mut goal = None;
        while !hk.is_empty() {
            let (dd, st) = pop(&mut hk, &mut hd);
            if dd > d[st] {
                continue;
            }
            let (k, h) = (st / ND, st % ND);
            if k == a1 {
                goal = Some(st);
                break;
            }
            let (i, j) = ((k % self.nx) as i64, (k / self.nx) as i64);
            for dh in [ND - 1, 0, 1] {
                let h2 = (h + dh) % ND;
                let v = DV[h2];
                let (ii, jj) = (i + v[0], j + v[1]);
                if ii < 0 || jj < 0 || ii >= self.nx as i64 || jj >= self.ny as i64 {
                    continue;
                }
                let q = jj as usize * self.nx + ii as usize;
                if !self.ok[q] {
                    continue;
                }
                let l = c * hypot(v[0] as f64, v[1] as f64);
                let ex = 0f64.max((self.t[q] as f64 - self.t[k] as f64).abs() / l - g);
                let nd = dd + l * (1.0 + kk * ex / g) * (if self.dalam[q] { if bebas { 4.0 } else { 2.0 } } else { 1.0 }) + (if dh != 0 { 0.3 * c } else { 0.0 });
                let s2 = q * ND + h2;
                if nd < d[s2] {
                    d[s2] = nd;
                    p[s2] = st as i32;
                    push(&mut hk, &mut hd, nd, s2);
                }
            }
        }
        let mut s = goal? as i32;
        let mut pc = Vec::new();
        while s >= 0 {
            let k = s as usize / ND;
            pc.push([self.x0 + (k % self.nx) as f64 * c, self.y0 + (k / self.nx) as f64 * c, 0.0]);
            s = p[s as usize];
        }
        pc.reverse();
        Some(pc)
    }
}

struct Sb {
    q: Vec<Q4>,
    n: usize,
    r: f64,
    a: f64,
    lab: String,
}

/// Mesin Hauling Road untuk satu project + pit acuan.
pub(crate) struct Hauling<'a, 'b> {
    pub(crate) m: &'a Mesin<'b>,
    pub r: Option<Acuan<'a>>,
    /// tapak desain pit yang tidak boleh dilewati (`xrPitF`): (nama, tapak, tapak pit acuan ini?)
    pub pit: Vec<(String, &'a [Vec<P2>], bool)>,
}

impl Hauling<'_, '_> {
    fn tz(&self, x: f64, y: f64) -> f64 {
        self.m.topo_z(x, y)
    }

    /// `gZ`: tanah, atau permukaan pit di dalam tapak pit acuan
    fn gz(&self, x: f64, y: f64) -> f64 {
        let mut t = self.tz(x, y);
        if let Some(r) = &self.r
            && !r.foot.is_empty()
            && in_foot(r.foot, x, y)
        {
            let zp = r.grid.map_or(f64::NAN, |g| crate::tin_pit::grid_z(g, x, y));
            if zp.is_finite() && !(t < zp) {
                t = zp;
            }
        }
        t
    }

    /// `xrSpiral`
    fn spiral(&self, s: P3, t: P2, need: f64, w: f64, dir: f64, jari: f64) -> Result<(Vec<Q4>, String), String> {
        let d = hypot(t[0] - s[0], t[1] - s[1]);
        let mut re = (2.0 * w).max(atau(jari, 15.0));
        if d < 2.2 * re {
            re = d / 2.2;
        }
        if re < w {
            return Err(format!("Titik awal terlalu dekat dengan tujuan untuk spiral (jarak minimal ±{} m).", nf0(2.2 * w)));
        }
        let (ux, uy) = ((t[0] - s[0]) / d, (t[1] - s[1]) / d);
        let c = [t[0] - ux * re, t[1] - uy * re];
        let r0 = d - re;
        let a0 = jsmath::atan2(s[1] - c[1], s[0] - c[0]);
        let (mut k, mut th) = (0, PI);
        let lof = |th: f64| th * (r0 + re) / 2.0;
        while lof(th) < 1.05 * need && k < 12 {
            k += 1;
            th = PI + 2.0 * PI * k as f64;
        }
        let gap = (r0 - re) / (th / (2.0 * PI));
        if k > 0 && gap < w + 6.0 {
            return Err(format!("Spiral terlalu rapat (jarak antar-putaran {} m < lebar jalan + 6 m). Jauhkan titik awal dari tujuan, atau pakai Zigzag / Berkelok.", f1(gap)));
        }
        let n = 16f64.max((lof(th) / 2.0).ceil());
        let mut q: Vec<Q4> = (0..=n as usize)
            .map(|i| {
                let t = i as f64 / n;
                let th = a0 + dir * th * t;
                let r = r0 + (re - r0) * t;
                [c[0] + r * jsmath::cos(th), c[1] + r * jsmath::sin(th), 0.0, 0.0]
            })
            .collect();
        let e = q.len() - 1;
        q[0] = [s[0], s[1], 0.0, 0.0];
        q[e] = [t[0], t[1], 0.0, 0.0];
        if q.iter().any(|q| !self.tz(q[0], q[1]).is_finite()) {
            return Err("Spiral keluar dari data topografi — geser titik.".into());
        }
        let lab = format!(
            "{} · {}, jari-jari {} → {} m",
            if dir > 0.0 { "Berlawanan jarum jam" } else { "Searah jarum jam" },
            if k > 0 { format!("{k} putaran penuh + ½") } else { "½ putaran".into() },
            nf0(r0),
            nf0(re)
        );
        Ok((q, lab))
    }

    /// `xrSBgeom`: lintasan lurus sejajar kontur disambung tikungan setengah lingkaran
    fn zigzag(&self, s: P3, t: P2, need: f64, w: f64, q: f64, dir0: f64, u: &Masukan) -> Result<Sb, String> {
        let r = (w * 1.0).max(atau(u.jari, 15.0));
        let amax = (4.0 * r).max(atau(u.lintasan, 150.0));
        let (mx, my) = ((s[0] + t[0]) / 2.0, (s[1] + t[1]) / 2.0);
        let (mut gx, mut gy) = (f64::NAN, f64::NAN);
        {
            let rad = 60f64.max(0.6 * hypot(t[0] - s[0], t[1] - s[1]));
            let st = rad / 8.0;
            let (mut n, mut sx, mut sy, mut sz, mut sxx, mut syy, mut sxy, mut sxz, mut syz) = (0.0f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            let mut dx = -rad;
            while dx <= rad {
                let mut dy = -rad;
                while dy <= rad {
                    if !(dx * dx + dy * dy > rad * rad) {
                        let z = self.tz(mx + dx, my + dy);
                        if z.is_finite() {
                            n += 1.0;
                            sx += dx;
                            sy += dy;
                            sz += z;
                            sxx += dx * dx;
                            syy += dy * dy;
                            sxy += dx * dy;
                            sxz += dx * z;
                            syz += dy * z;
                        }
                    }
                    dy += st;
                }
                dx += st;
            }
            if n > 6.0 {
                let a11 = sxx - sx * sx / n;
                let a22 = syy - sy * sy / n;
                let a12 = sxy - sx * sy / n;
                let b1 = sxz - sx * sz / n;
                let b2 = syz - sy * sz / n;
                let det = a11 * a22 - a12 * a12;
                if det.abs() > 1e-9 {
                    gx = (b1 * a22 - b2 * a12) / det;
                    gy = (a11 * b2 - a12 * b1) / det;
                }
            }
        }
        let (cx, cy) = (t[0] - s[0], t[1] - s[1]);
        let c = atau(hypot(cx, cy), 1.0);
        let (mut ux, mut uy) = if gx.is_finite() && gy.is_finite() && hypot(gx, gy) > 0.03 {
            let gl = hypot(gx, gy);
            (gx / gl, gy / gl)
        } else {
            (cx / c, cy / c)
        };
        // T[2] di HTML tidak ada (tujuan = [E,N]) → 0
        if ux * cx + uy * cy < 0.0 || ((ux * cx + uy * cy).abs() < 1e-6 && 0.0 < s[2]) {
            ux = -ux;
            uy = -uy;
        }
        let (ex, ey) = (-uy, ux);
        let to_w = |s: f64, t: f64| -> Q4 { [mx + ex * s + ux * t, my + ey * s + uy * t, 0.0, 0.0] };
        let ss = (s[0] - mx) * ex + (s[1] - my) * ey;
        let st = (t[0] - mx) * ex + (t[1] - my) * ey;
        let ts = (s[0] - mx) * ux + (s[1] - my) * uy;
        let tt = (t[0] - mx) * ux + (t[1] - my) * uy;
        let dt = tt - ts;
        let arc = |p: &mut Vec<Q4>, sb: f64, t0: f64, dir: f64, rh: f64| {
            if let Some(l) = p.last_mut() {
                l[3] = 1.0;
            }
            for j in 1..16 {
                let q = PI * j as f64 / 16.0;
                let mut w = to_w(sb + dir * rh * jsmath::sin(q), t0 + rh - rh * jsmath::cos(q));
                w[3] = 1.0;
                p.push(w);
            }
        };
        let len = |z: &[Q4]| {
            let mut l = 0.0;
            for i in 1..z.len() {
                l += d2(&z[i], &z[i - 1]) * (if z[i - 1][3] != 0.0 { q } else { 1.0 });
            }
            l
        };
        let build_a = |n: usize, e: f64| -> (Vec<Q4>, f64, f64) {
            let d = dt / (n as f64 - 1.0);
            let rh = d / 2.0;
            let (sl, sr) = (ss.min(st) - e, ss.max(st) + e);
            let mut p: Vec<Q4> = vec![[s[0], s[1], 0.0, 0.0]];
            let mut dir = dir0;
            for k in 0..n {
                let tk = ts + d * k as f64;
                let sb = if k == n - 1 { st } else if dir > 0.0 { sr } else { sl };
                p.push(to_w(sb, tk));
                if k < n - 1 {
                    arc(&mut p, sb, tk, dir, rh);
                    p.push(to_w(sb, tk + d));
                }
                dir = -dir;
            }
            let e = p.len() - 1;
            p[e] = [t[0], t[1], 0.0, 0.0];
            let l = len(&p);
            (p, l, rh)
        };
        let build_b = |n: usize, a: f64| -> (Vec<Q4>, f64, f64) {
            let (tc, s0) = ((ts + tt) / 2.0, (ss + st) / 2.0);
            let mut p: Vec<Q4> = vec![[s[0], s[1], 0.0, 0.0]];
            let mut dir = dir0;
            for k in 0..n {
                let tk = tc - (n as f64 - 1.0) * r + 2.0 * r * k as f64;
                let (sa, sb) = (s0 - dir * a / 2.0, s0 + dir * a / 2.0);
                if k == 0 {
                    p.push(to_w(sa, tk));
                }
                p.push(to_w(sb, tk));
                if k < n - 1 {
                    arc(&mut p, sb, tk, dir, r);
                    p.push(to_w(sb, tk + 2.0 * r));
                }
                dir = -dir;
            }
            p.push([t[0], t[1], 0.0, 0.0]);
            let q4 = |v: Vec<P2>, flag: f64| v.into_iter().map(move |q| [q[0], q[1], 0.0, flag]);
            let mut z = vec![p[0]];
            // titik yang dikembalikan utuh oleh xrFillet (sudut hampir lurus) membawa penanda aslinya
            let utuh = |i: usize, f: &Vec<P2>| if f.len() == 1 { p[i][3] } else { 0.0 };
            let f1 = fillet(&p, 1, r);
            let u1 = utuh(1, &f1);
            z.extend(q4(f1, u1));
            let m = p.len() - 2;
            z.extend_from_slice(&p[2.min(m)..m]);
            let f2 = fillet(&p, m, r);
            let u2 = utuh(m, &f2);
            z.extend(q4(f2, u2));
            z.push(p[p.len() - 1]);
            let l = len(&z);
            (z, l, r)
        };
        let want = (need * 1.1).max(hypot(t[0] - s[0], t[1] - s[1]) * 1.05);
        let mut res: Option<(Vec<Q4>, f64, usize, f64)> = None;
        if dt >= 2.0 * r {
            let mut n = 2;
            while n as f64 <= 1.0 + (dt / (2.0 * r)).floor() && res.is_none() {
                let (mut lo, mut hi) = (0.0, 0f64.max((amax - (ss - st).abs()) / 2.0));
                if !(build_a(n, hi).1 < want) {
                    for _ in 0..30 {
                        let m = (lo + hi) / 2.0;
                        if build_a(n, m).1 < want { lo = m } else { hi = m }
                    }
                    let b = build_a(n, hi);
                    res = Some((b.0, b.2, n, (ss - st).abs() + 2.0 * hi));
                }
                n += 1;
            }
        }
        let mut n = 2;
        while res.is_none() && n <= 30 {
            let (mut lo, mut hi) = (2.0 * r, amax);
            if !(build_b(n, hi).1 < want && n < 30) {
                for _ in 0..30 {
                    let m = (lo + hi) / 2.0;
                    if build_b(n, m).1 < want { lo = m } else { hi = m }
                }
                let b = build_b(n, hi);
                res = Some((b.0, b.2, n, hi));
            }
            n += 1;
        }
        let (q, rh, n, a) = res.ok_or("Jalan tidak bisa dibuat.")?;
        for p in &q {
            if !self.tz(p[0], p[1]).is_finite() {
                return Err("Switchback keluar dari data topografi — geser titik atau ubah panjang lintasan maks.".into());
            }
            if let Some(r) = &self.r
                && !r.foot.is_empty()
                && in_foot(r.foot, p[0], p[1])
            {
                return Err("Switchback masuk tapak pit — geser titik, ubah panjang lintasan maks, atau pakai varian belok sebaliknya.".into());
            }
        }
        let lab = format!("{} · {} tikungan, lintasan {} m", if dir0 > 0.0 { "Belok kanan dulu" } else { "Belok kiri dulu" }, n - 1, js_round(a));
        Ok(Sb { q, n, r: rh, a, lab })
    }

    /// `xrBuild1(o)`
    fn satu(&self, u: &Masukan, o: Ops) -> Result<Jalan, String> {
        let m = self.m;
        let bebas = u.bebas;
        if !m.ada_topo() {
            return Err("Impor topografi dulu.".into());
        }
        if !bebas && self.r.is_none() {
            return Err("Belum ada desain pit untuk titik awal \"dari ujung jalan pit\". Pilih Titik awal \"klik sendiri\", atau buat pit dulu.".into());
        }
        let (st, asal): (P3, &'static str) = if bebas {
            let a = u.awal.ok_or("Klik titik awal dulu (Titik awal: klik sendiri).")?;
            let t0 = self.gz(a[0], a[1]);
            if !u.rl_awal.is_finite() && !t0.is_finite() {
                return Err("Titik awal di luar data topografi.".into());
            }
            if u.rl_awal.is_finite() { ([a[0], a[1], u.rl_awal], "titik awal klik (RL ditentukan)") } else { ([a[0], a[1], t0], "titik awal klik") }
        } else {
            self.r.as_ref().and_then(|r| r.awal).ok_or("Tidak ada jalan atau bibir pit untuk titik awal.")?
        };
        let rp = m.ramp_wg();
        let g = 0.02f64.max(if u.grade.is_finite() && u.grade > 0.0 { u.grade / 100.0 } else { rp.1 });
        let w = if u.lebar.is_finite() && u.lebar > 0.0 { u.lebar } else { rp.0 };
        let gh = g.min(if u.grade_tikung.is_finite() && u.grade_tikung >= 0.0 { u.grade_tikung / 100.0 } else { 0.0 });
        let ac = atau(u.lereng_potong, 70.0) * PI / 180.0;
        let af = atau(u.lereng_timbun, 37.0) * PI / 180.0;
        let kosong: &[Vec<P2>] = &[];
        let foot = self.r.as_ref().map_or(kosong, |r| r.foot);
        let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        {
            let mut ext = |q: &[f64]| {
                x0 = x0.min(q[0]);
                x1 = x1.max(q[0]);
                y0 = y0.min(q[1]);
                y1 = y1.max(q[1]);
            };
            if !bebas && let Some(r) = &self.r {
                for s in &r.s {
                    for q in *s {
                        ext(q);
                    }
                }
            }
            ext(&st);
            if let Some(t) = &u.tujuan {
                ext(t);
            }
        }
        let mg = 300f64.max(match u.tujuan {
            Some(t) if bebas => 0.5 * hypot(t[0] - st[0], t[1] - st[1]),
            _ => 0.0,
        });
        x0 -= mg;
        y0 -= mg;
        x1 += mg;
        y1 += mg;
        let mut c = 5.0;
        while ((x1 - x0) / c) * ((y1 - y0) / c) > 200000.0 {
            c += 1.0;
        }
        let (nx, ny) = (((x1 - x0) / c).ceil() as usize + 1, ((y1 - y0) / c).ceil() as usize + 1);
        let mut ras = Ras { x0, y0, c, nx, ny, t: Vec::with_capacity(nx * ny), ok: Vec::with_capacity(nx * ny), dalam: Vec::with_capacity(nx * ny) };
        for j in 0..ny {
            for i in 0..nx {
                let (x, y) = (x0 + i as f64 * c, y0 + j as f64 * c);
                let t = self.gz(x, y);
                ras.dalam.push(!foot.is_empty() && in_foot(foot, x, y));
                ras.t.push(if t.is_finite() { t as f32 } else { f32::NAN });
                ras.ok.push(t.is_finite());
            }
        }
        // tapak desain pit (+ ½ lebar jalan + 2 m) tertutup; zona keluar di titik awal tetap terbuka
        let pf: Vec<&(String, &[Vec<P2>], bool)> = if u.hindari { self.pit.iter().filter(|f| bebas || !f.2).collect() } else { Vec::new() };
        let pb: Vec<Vec<Vec<P2>>> = pf
            .iter()
            .map(|f| {
                let p: Paths = f.1.iter().map(|r| m.kl.to_c(r)).collect();
                m.kl.c_off(&p, w / 2.0 + 2.0 + o.pbuf).iter().map(|r| m.kl.ring_of(r)).collect()
            })
            .collect();
        let open_r = if bebas { 0.0 } else { w / 2.0 + 8.0 };
        let pit_at = |x: f64, y: f64| pb.iter().position(|b| in_foot(b, x, y)).map(|i| pf[i].0.as_str());
        if !pf.is_empty() {
            if bebas && let Some(h) = pit_at(st[0], st[1]) {
                return Err(format!("Titik awal berada di dalam / di tepi desain {h}. Jalan tidak boleh memotong pit: pindahkan titik awal ke luar pit."));
            }
            for j in 0..ny {
                for i in 0..nx {
                    let k = j * nx + i;
                    if !ras.ok[k] {
                        continue;
                    }
                    let (x, y) = (x0 + i as f64 * c, y0 + j as f64 * c);
                    if open_r > 0.0 && hypot(x - st[0], y - st[1]) <= open_r {
                        continue;
                    }
                    if pit_at(x, y).is_some() {
                        ras.ok[k] = false;
                    }
                }
            }
        }
        let s0 = ras.idx(st[0], st[1]).ok_or("Titik awal di luar data topografi.")?;
        {
            let r = (10.0 / c).ceil() as i64;
            let (i0, j0) = ((s0 % nx) as i64, (s0 / nx) as i64);
            for dj in -r..=r {
                for di in -r..=r {
                    let (ii, jj) = (i0 + di, j0 + dj);
                    if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                        continue;
                    }
                    let k = jj as usize * nx + ii as usize;
                    if ras.t[k].is_finite() && hypot(di as f64, dj as f64) * c <= 10.0 {
                        ras.ok[k] = true;
                    }
                }
            }
        }
        let otomatis = u.tujuan.is_none();
        let tg = match u.tujuan {
            Some(t) => t,
            None => {
                let mut lo: Option<(f32, f64, f64)> = None;
                for j in 0..ny {
                    for i in 0..nx {
                        let k = j * nx + i;
                        if !ras.ok[k] || ras.dalam[k] {
                            continue;
                        }
                        let (x, y) = (x0 + i as f64 * c, y0 + j as f64 * c);
                        if hypot(x - st[0], y - st[1]) < 40.0 {
                            continue;
                        }
                        if lo.is_none_or(|l| ras.t[k] < l.0) {
                            lo = Some((ras.t[k], x, y));
                        }
                    }
                }
                let l = lo.ok_or("Tidak ada titik tujuan di sekitar pit.")?;
                [l.1, l.2]
            }
        };
        if let Some(h) = pit_at(tg[0], tg[1]) {
            return Err(format!("Titik tujuan berada di dalam / di tepi desain {h}. Jalan tidak boleh memotong pit: pindahkan titik tujuan ke luar pit."));
        }
        let s1 = ras.idx(tg[0], tg[1]).filter(|&k| ras.ok[k] && !ras.dalam[k]).ok_or("Titik tujuan di luar data topografi atau di dalam tapak pit.")?;
        let need0 = || (atau_fin(u.rl_akhir, self.gz(tg[0], tg[1])) - st[2]).abs() / g;
        let (mut n_leg, mut rr) = (0usize, 0.0);
        let mut label;
        let q: Vec<Q4> = match u.pola {
            Pola::Lurus if u.belok.is_empty() => {
                label = "Lurus".to_string();
                densify(&[[st[0], st[1], 0.0], [tg[0], tg[1], 0.0]], 2.0).into_iter().map(|p| [p[0], p[1], 0.0, 0.0]).collect()
            }
            Pola::Lurus => {
                let mut p: Vec<Q4> = vec![[st[0], st[1], 0.0, 0.0]];
                for v in &u.belok {
                    if !self.tz(v[0], v[1]).is_finite() {
                        return Err("Titik belok di luar data topografi.".into());
                    }
                    p.push([v[0], v[1], 0.0, 0.0]);
                }
                p.push([tg[0], tg[1], 0.0, 0.0]);
                rr = w.max(atau(u.jari, 15.0));
                let fl = if rr < 25f64.max(2.0 * w) { 1.0 } else { 0.0 };
                let mut l = vec![p[0]];
                for i in 1..p.len() - 1 {
                    let a = fillet(&p, i, rr);
                    let n = a.len();
                    l.extend(a.iter().enumerate().map(|(k, q)| [q[0], q[1], 0.0, if k + 1 < n { fl } else { 0.0 }]));
                }
                l.push(p[p.len() - 1]);
                label = format!("Lurus · {} titik belok, jari-jari {} m", u.belok.len(), nf0(rr));
                dens(&l, 2.0)
            }
            Pola::Spiral => {
                let (q, l) = self.spiral(st, tg, need0(), w, o.dir0, u.jari)?;
                label = l;
                q
            }
            Pola::Zigzag => {
                let s = self.zigzag(st, tg, need0(), w, gh / g, o.dir0, u)?;
                let _ = s.a;
                label = s.lab;
                n_leg = s.n;
                rr = s.r;
                dens(&s.q, 2.0)
            }
            Pola::Berkelok => {
                let mut path = ras.dijk(s0, s1, g, o.k, bebas).ok_or("Tidak ada jalur dari titik awal ke titik tujuan.")?;
                path[0] = [st[0], st[1], 0.0];
                let mut q = rdp3(&path, 0.8);
                for _ in 0..3 {
                    if q.len() < 3 {
                        break;
                    }
                    let mut z = vec![q[0]];
                    for w in q.windows(2) {
                        let (a, b) = (w[0], w[1]);
                        z.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25, 0.0]);
                        z.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75, 0.0]);
                    }
                    z.push(q[q.len() - 1]);
                    q = z;
                }
                let mut q: Vec<Q4> = densify(&q, 2.0).into_iter().map(|p| [p[0], p[1], 0.0, 0.0]).collect();
                let rf = 25f64.max(2.0 * w);
                let n = q.len();
                let hd: Vec<f64> = q.windows(2).map(|w| jsmath::atan2(w[1][1] - w[0][1], w[1][0] - w[0][0])).collect();
                for i in 0..n - 1 {
                    let (a, b) = (i.saturating_sub(3), (n - 2).min(i + 3));
                    let da = lipat(hd[b] - hd[a]);
                    let l = atau(d2(&q[b + 1], &q[a]), 1.0);
                    q[i][3] = if da.abs() > 1e-3 && l / da.abs() < rf { 1.0 } else { 0.0 };
                }
                label = if o.k == 8.0 { "Terpendek" } else if o.k == 20.0 { "Seimbang" } else if o.k == 40.0 { "Potong-timbun kecil" } else { "" }.to_string();
                q
            }
        };
        if label.is_empty() {
            label = format!("K {}", o.k);
        }
        // profil
        let n = q.len();
        let mut tt: Vec<f64> = q.iter().map(|q| self.tz(q[0], q[1])).collect();
        for i in 0..n {
            if !tt[i].is_finite() {
                tt[i] = if i > 0 { tt[i - 1] } else { st[2] };
            }
        }
        let mut zz = vec![0.0; n];
        zz[0] = st[2];
        let (mut lt, mut gmax) = (0.0, 0f64);
        let mut ss = vec![0.0; n];
        let (mut gs, mut cg, mut lf) = (vec![0.0; n], vec![0.0; n], 0.0);
        for i in 1..n {
            ss[i] = ss[i - 1] + d2(&q[i], &q[i - 1]);
        }
        for i in 1..n {
            let ds = ss[i] - ss[i - 1];
            let gi = if q[i - 1][3] != 0.0 { gh } else { g };
            gs[i] = gi;
            cg[i] = cg[i - 1] + gi * ds;
            if q[i - 1][3] != 0.0 {
                lf += ds;
            }
        }
        let gt = cg[n - 1];
        let ze = atau_fin(u.rl_akhir, tt[n - 1]);
        let zs = st[2];
        let tie = (ze - zs).abs() <= gt + 0.01;
        let need = (ze - zs).abs() / g + lf * (1.0 - gh / g);
        for i in 1..n {
            let ds = ss[i] - ss[i - 1];
            let gi = gs[i];
            lt += ds;
            let mut v = (zz[i - 1] + gi * ds).min((zz[i - 1] - gi * ds).max(tt[i]));
            if matches!(u.pola, Pola::Zigzag | Pola::Spiral) && tie {
                v = if ze > zs { v.max(zz[i - 1]) } else { v.min(zz[i - 1]) };
            }
            if tie {
                let lo = (zs - cg[i]).max(ze - (gt - cg[i]));
                let hi = (zs + cg[i]).min(ze + (gt - cg[i]));
                v = hi.min(lo.max(v));
            } else {
                // RL tujuan tak terkejar: grade diutamakan, RL akhir yang menyesuaikan
                v = zs + (if ze > zs { 1.0 } else { -1.0 }) * cg[i];
            }
            zz[i] = v;
            if ds > 0.1 {
                gmax = gmax.max((zz[i] - zz[i - 1]).abs() / ds);
            }
        }
        // pelebaran tikungan sisi dalam, transisi 15 m
        let mut ex = vec![0f64; n];
        let mut sg = vec![0i8; n];
        {
            let mut raw = vec![0f64; n];
            for i in 0..n {
                if q[i.saturating_sub(1)][3] == 0.0 && q[i][3] == 0.0 {
                    continue;
                }
                let (a, b) = (i.saturating_sub(4), (n - 1).min(i + 4));
                if b - a < 2 {
                    continue;
                }
                let h1 = jsmath::atan2(q[a + 1][1] - q[a][1], q[a + 1][0] - q[a][0]);
                let h2 = jsmath::atan2(q[b][1] - q[b - 1][1], q[b][0] - q[b - 1][0]);
                let da = lipat(h2 - h1);
                let ls = ss[b] - ss[a];
                let rc = if da.abs() > 1e-3 { ls / da.abs() } else { 1e9 };
                sg[i] = if da > 0.0 { 1 } else { -1 };
                let e = if u.pelebaran.is_finite() && u.pelebaran >= 0.0 { u.pelebaran } else { (w / 2.0).min(49.0 / rc.max(5.0)) };
                raw[i] = 0f64.max(e.min(rc - w / 2.0 - 2.0));
            }
            const TR: f64 = 15.0;
            for i in 0..n {
                if raw[i] == 0.0 {
                    continue;
                }
                for j in (0..=i).rev() {
                    if ss[i] - ss[j] > TR {
                        break;
                    }
                    let v = raw[i] * (1.0 - (ss[i] - ss[j]) / TR);
                    if v > ex[j] {
                        ex[j] = v;
                        sg[j] = sg[i];
                    }
                }
                for j in i..n {
                    if ss[j] - ss[i] > TR {
                        break;
                    }
                    let v = raw[i] * (1.0 - (ss[j] - ss[i]) / TR);
                    if v > ex[j] {
                        ex[j] = v;
                        sg[j] = sg[i];
                    }
                }
            }
        }
        let e_max = ex.iter().fold(0f64, |a, &b| a.max(b));
        let hw = |i: usize, sd: i8| w / 2.0 + if sg[i] == sd { ex[i] } else { 0.0 };
        let singgung = |i: usize| {
            let (a, b) = (q[i.saturating_sub(1)], q[(n - 1).min(i + 1)]);
            let (tx, ty) = (b[0] - a[0], b[1] - a[1]);
            (tx, ty, atau(hypot(tx, ty), 1.0))
        };
        // potong / timbun
        let (tc, tf) = (jsmath::tan(ac), jsmath::tan(af));
        let hs: Vec<Vec<f64>> = [1i8, -1]
            .iter()
            .map(|&sd| {
                let raw: Vec<f64> = (0..n)
                    .map(|i| {
                        let (tx, ty, l) = singgung(i);
                        let e = q[i][0] - ty / l * hw(i, sd) * sd as f64;
                        let y = q[i][1] + tx / l * hw(i, sd) * sd as f64;
                        let te = self.tz(e, y);
                        (if te.is_finite() { te } else { tt[i] }) - zz[i]
                    })
                    .collect();
                (0..n)
                    .map(|i| {
                        let (mut a, mut k) = (0.0, 0.0);
                        for m in i.saturating_sub(3)..=(i + 3).min(n - 1) {
                            a += raw[m];
                            k += 1.0;
                        }
                        a / k
                    })
                    .collect()
            })
            .collect();
        let (mut vc, mut vf, mut dc_m, mut df_m, mut br) = (0.0, 0.0, 0f64, 0f64, 0usize);
        let mut e: [Vec<P3>; 2] = Default::default();
        let mut dl: [Vec<(P3, i8)>; 2] = Default::default();
        let mut sec: [Vec<Vec<P3>>; 2] = Default::default();
        for i in 0..n {
            let (tx, ty, l) = singgung(i);
            let (tx, ty) = (tx / l, ty / l);
            let (nxv, nyv) = (-ty, tx);
            let z = zz[i];
            let ds = if i > 0 { d2(&q[i], &q[i - 1]) } else { 0.0 };
            let dc = tt[i] - z;
            if dc > 0.0 {
                vc += ds * (dc * (w + ex[i]) + dc * dc / tc);
                dc_m = dc_m.max(dc);
            } else {
                vf += ds * (-dc * (w + ex[i]) + dc * dc / tf);
                df_m = df_m.max(-dc);
            }
            for (k, sd) in [(0usize, 1i8), (1, -1)] {
                let sf = sd as f64;
                let (ex_, ey) = (q[i][0] + nxv * hw(i, sd) * sf, q[i][1] + nyv * hw(i, sd) * sf);
                e[k].push([ex_, ey, z]);
                let h = hs[k][i];
                let luar = |o: f64, z: f64| -> P3 { [ex_ + nxv * o * sf, ey + nyv * o * sf, z] };
                let mut s = vec![[ex_, ey, z]];
                let (off, zd);
                if h > 0.2 {
                    let p = m.prm_at(z + h * 0.5);
                    let hh = if p.h > 0.0 { p.h } else { 1e9 };
                    let b = atau(p.b, 0.0);
                    let (mut rem, mut o_, mut cz, mut nb) = (h, 0.0, z, 0);
                    while rem > 1e-6 {
                        let dh = hh.min(rem);
                        o_ += dh / tc;
                        cz += dh;
                        rem -= dh;
                        s.push(luar(o_, cz));
                        if rem > 1e-6 && b > 0.0 {
                            o_ += b;
                            nb += 1;
                            s.push(luar(o_, cz));
                        }
                    }
                    br = br.max(nb);
                    off = o_;
                    zd = z + h;
                } else if h < -0.2 {
                    off = -h / tf;
                    zd = z + h;
                    s.push(luar(off, zd));
                } else {
                    off = 0.0;
                    zd = z;
                }
                sec[k].push(s);
                dl[k].push((luar(off, zd), if h > 0.2 { 1 } else if h < -0.2 { -1 } else { 0 }));
            }
        }
        let zr = zz.iter().fold(0.0, |a, b| a + b) / n as f64;
        let hit = if pf.is_empty() {
            None
        } else {
            let chk = |p: &mut dyn Iterator<Item = P3>| -> Option<String> {
                for q in p {
                    if open_r > 0.0 && d2(&q, &st) <= open_r {
                        continue;
                    }
                    if let Some(f) = pf.iter().find(|f| in_foot(f.1, q[0], q[1])) {
                        return Some(f.0.clone());
                    }
                }
                None
            };
            chk(&mut e[0].iter().copied()).or_else(|| chk(&mut e[1].iter().copied())).or_else(|| chk(&mut dl[0].iter().map(|d| d.0))).or_else(|| chk(&mut dl[1].iter().map(|d| d.0)))
        };
        let surf = surf(&sec[0], &sec[1]);
        let [e0, e1] = e;
        let mut strs = vec![("xroad", zr, e0), ("xroad", zr, e1)];
        for d in &dl {
            let mut i = 0;
            while i < n {
                let k = d[i].1;
                let mut j = i;
                while j < n && d[j].1 == k {
                    j += 1;
                }
                if k != 0 {
                    let c = deloop(d[i..j].iter().map(|q| q.0).collect());
                    if c.len() > 1 {
                        let z = c.iter().fold(0.0, |a, q| a + q[2]) / c.len() as f64;
                        let c = crate::desain::halus::halus_hauling(m, &c).unwrap_or(c);
                        strs.push((if k > 0 { "xcut" } else { "xfill" }, z, c));
                    }
                }
                i = j;
            }
        }
        Ok(Jalan {
            st,
            asal,
            tg,
            otomatis,
            selisih: zz[n - 1] - ze,
            q,
            zz,
            tt,
            l: lt,
            gmax,
            vc,
            vf,
            dc_m,
            df_m,
            berm: br,
            ze,
            zs,
            capai: tie,
            need,
            lf,
            gh,
            e_max,
            balik: if u.pola == Pola::Zigzag { n_leg.saturating_sub(1) } else { 0 },
            jari: rr,
            pola: u.pola,
            label,
            s: strs,
            surf,
            g,
            w,
            bebas,
            hit,
        })
    }

    /// `xrBuild`: semua varian + indeks rekomendasi (potong + timbun terkecil yang mencapai RL tujuan, panjang ≤ 1,3 × terpendek)
    pub fn buat(&self, u: &Masukan) -> Result<(Vec<Jalan>, usize), String> {
        let ops: Vec<Ops> = match u.pola {
            Pola::Lurus => vec![Ops { dir0: 1.0, ..Default::default() }],
            Pola::Spiral | Pola::Zigzag => [1.0, -1.0].iter().map(|&d| Ops { dir0: d, ..Default::default() }).collect(),
            Pola::Berkelok => [8.0, 20.0, 40.0].iter().map(|&k| Ops { k, dir0: 1.0, pbuf: 0.0 }).collect(),
        };
        let (mut v, mut galat, mut hits): (Vec<Jalan>, Option<String>, Vec<String>) = (Vec::new(), None, Vec::new());
        for op in ops {
            let mut r = None;
            let pbs: &[f64] = if u.pola == Pola::Berkelok { &[0.0, 10.0, 25.0, 45.0] } else { &[0.0] };
            for &pb in pbs {
                match self.satu(u, Ops { pbuf: pb, ..op }) {
                    Ok(j) => {
                        let bersih = j.hit.is_none();
                        r = Some(j);
                        if bersih {
                            break;
                        }
                    }
                    Err(g) => {
                        r = None;
                        galat.get_or_insert(g);
                        break;
                    }
                }
            }
            let Some(r) = r else { continue };
            if let Some(h) = r.hit {
                hits.push(h);
                continue;
            }
            if !v.iter().any(|x| (x.l - r.l).abs() < 5.0 && (x.vc + x.vf - r.vc - r.vf).abs() < 200.0) {
                v.push(r);
            }
        }
        if v.is_empty() {
            return Err(match hits.first() {
                Some(h) => format!(
                    "Jalan {} memotong / melangkahi desain {h} (tepi jalan atau lereng potong-timbun masuk tapak pit). {}",
                    match u.pola {
                        Pola::Lurus => "lurus",
                        Pola::Zigzag => "zigzag",
                        Pola::Spiral => "spiral",
                        Pola::Berkelok => "berkelok",
                    },
                    if u.pola == Pola::Lurus { "Tambah / geser titik belok supaya jalan lewat di luar pit, atau pilih pola Berkelok (otomatis menghindari pit)." } else { "Pilih pola Berkelok (otomatis menghindari pit), geser titik, atau ubah parameter." }
                ),
                None => galat.unwrap_or_else(|| "Jalan tidak bisa dibuat.".into()),
            });
        }
        let ada = v.iter().any(|x| x.capai);
        let sah = |x: &Jalan| !ada || x.capai;
        let lm = v.iter().filter(|x| sah(x)).fold(f64::INFINITY, |a, x| a.min(x.l));
        let mut best = v.iter().position(sah).unwrap_or(0);
        for i in 0..v.len() {
            if sah(&v[i]) && v[i].l <= 1.3 * lm && v[i].vc + v[i].vf < v[best].vc + v[best].vf {
                best = i;
            }
        }
        Ok((v, best))
    }
}

fn atau_fin(v: f64, b: f64) -> f64 {
    if v.is_finite() { v } else { b }
}
fn nf0(v: f64) -> String {
    crate::desain::bangkit::nf0(v)
}

/// `xrViaAdd`: titik belok baru disisipkan di ruas yang paling sedikit menambah panjang
pub fn sisip_belok(v: &mut Vec<P2>, awal: Option<P2>, tujuan: Option<P2>, p: P2) {
    let (Some(s), Some(t)) = (awal, tujuan) else {
        v.push(p);
        return;
    };
    let seq: Vec<P2> = std::iter::once(s).chain(v.iter().copied()).chain([t]).collect();
    let (mut bi, mut bc) = (0, 1e18);
    for i in 0..seq.len() - 1 {
        let c = d2(&seq[i], &p) + d2(&p, &seq[i + 1]) - d2(&seq[i], &seq[i + 1]);
        if c < bc {
            bc = c;
            bi = i;
        }
    }
    v.insert(bi, p);
}

/// `xrDxf`: 3DFACE permukaan jalan, layer JALAN_LUAR_BADAN / _POTONG / _TIMBUN
pub fn dxf_wajah(s: &Permukaan) -> String {
    use crate::js::to_fixed;
    use std::fmt::Write;
    let mut o = String::new();
    for (t, &k) in s.t.iter().zip(&s.k) {
        let _ = write!(o, "0\n3DFACE\n8\n{}\n", ["JALAN_LUAR_BADAN", "JALAN_LUAR_POTONG", "JALAN_LUAR_TIMBUN"][k as usize]);
        for (i, v) in [t[0], t[1], t[2], t[2]].iter().enumerate() {
            let p = s.p[*v as usize];
            let _ = write!(o, "{}\n{}\n{}\n{}\n{}\n{}\n", 10 + i, to_fixed(p[0], 3), 20 + i, to_fixed(p[1], 3), 30 + i, to_fixed(p[2], 3));
        }
    }
    o
}

/// Titik awal `xrStart(R)`: ujung atas jalan pit; tanpa jalan = titik crest teratas dengan tanah terendah
pub fn titik_awal(jalan: &[(Vec<P3>, Vec<P3>)], s: &[crate::desain::Str], tz: &dyn Fn(f64, f64) -> f64) -> Option<(P3, &'static str)> {
    let mut best: Option<P3> = None;
    for (inn, out) in jalan {
        if out.len() != inn.len() {
            continue;
        }
        for (a, b) in inn.iter().zip(out) {
            let p = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
            if best.is_none_or(|q| p[2] > q[2]) {
                best = Some(p);
            }
        }
    }
    if let Some(p) = best {
        return Some((p, "ujung atas jalan pit"));
    }
    let mut top: Option<&crate::desain::Str> = None;
    for q in s.iter().filter(|q| q.t == "crest") {
        if top.is_none_or(|t| q.z > t.z) {
            top = Some(q);
        }
    }
    let top = top?;
    let mut lo: Option<(f64, P3)> = None;
    for q in &top.pts {
        let t = tz(q[0], q[1]);
        if t.is_finite() && lo.is_none_or(|l| t < l.0) {
            lo = Some((t, *q));
        }
    }
    lo.map(|(t, q)| ([q[0], q[1], t.min(top.z)], "bibir pit terendah"))
}
