//! Pembungkus Clipper Pit Studio (a1_core.js baris 98-122): `toC`, `cArea`, `cClean`, `cOff`, `cBool`, `cUnion`/`cInter`/`cDiff`,
//! `cLineBuf`, `cWidth`, `ringOf`/`ringCum`/`ringNear`/`ringAt`/`ringArc`, `inPoly`, plus pembantu angka JS.
use crate::clipper::{self, ClipType, ClipperOffset, EndType, IntPoint, JoinType, Path, Paths, PolyFillType};
use std::cell::Cell;

/// skala koordinat Clipper (`CS`): 1 satuan = 1 cm
pub const CS: f64 = 100.0;

/// `CORNER`: sudut bench tajam (miter) atau bulat (round)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sudut {
    Miter,
    Round,
}

/// `Math.round` JS (setengah ke atas, tepat — bukan floor(x+0.5) yang keliru di 0.49999999999999994)
pub fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 { f + 1.0 } else { f }
}

/// `Math.exp` Chromium yang merekam kunci: dibulatkan BENAR (diuji 30 000 sampel = exp presisi tinggi dibulatkan),
/// berbeda dari fdlibm (`libm::exp`, ±10 % sampel selisih 1 ulp) dan glibc. Dihitung dalam double-double
/// (galat relatif ≈ 2⁻⁹⁶) lalu dibulatkan sekali ke f64 → sama dengan hasil dibulatkan benar kecuali kasus amat dekat titik tengah.
pub fn js_exp(x: f64) -> f64 {
    if !x.is_finite() || !(-700.0..=700.0).contains(&x) {
        return libm::exp(x);
    }
    // a·b tepat sebagai (hi, lo)
    fn kali(a: f64, b: f64) -> (f64, f64) {
        let p = a * b;
        (p, a.mul_add(b, -p))
    }
    fn tambah(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
        let s = a.0 + b.0;
        let v = s - a.0;
        let e = (a.0 - (s - v)) + (b.0 - v) + a.1 + b.1;
        let h = s + e;
        (h, e - (h - s))
    }
    fn kali_dd(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
        let (p, e) = kali(a.0, b.0);
        let e = e + (a.0 * b.1 + a.1 * b.0);
        let h = p + e;
        (h, e - (h - p))
    }
    const LN2: (f64, f64) = (std::f64::consts::LN_2, 2.319_046_813_846_299_6e-17);
    let k = (x / LN2.0).round();
    // r = x − k·ln2 (double-double), |r| ≤ ½ln2
    let (p, e) = kali(k, LN2.0);
    let r = tambah((x, 0.0), (-p, -e));
    let r = tambah(r, (-k * LN2.1, 0.0));
    // exp(r/256) dengan deret Taylor, lalu dikuadratkan 8×
    let r = (r.0 / 256.0, r.1 / 256.0);
    let mut s = (1.0, 0.0);
    let mut t = (1.0, 0.0);
    for n in 1..=12 {
        t = kali_dd(t, r);
        // t / n dalam double-double (sisa pembagian dihitung tepat dengan fma)
        let q = t.0 / n as f64;
        let sisa = (-q).mul_add(n as f64, t.0);
        t = (q, (sisa + t.1) / n as f64);
        s = tambah(s, t);
    }
    for _ in 0..8 {
        s = kali_dd(s, s);
    }
    let v = s.0 + s.1;
    v * 2f64.powi(k as i32)
}

/// `Math.hypot(a,b)` V8
pub fn hypot(a: f64, b: f64) -> f64 {
    crate::tin::js_hypot(a, b)
}

/// `+teks` JavaScript (Number(teks)): kosong → 0, tidak sah → NaN
pub fn js_num(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    if t.chars().any(|c| !(c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))) {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// `parseFloat(teks)`: awalan angka terpanjang
pub fn js_parse_float(s: &str) -> f64 {
    let t = s.trim_start();
    let b = t.as_bytes();
    let mut best = f64::NAN;
    for e in 1..=b.len() {
        if let Ok(v) = t[..e].parse::<f64>()
            && t[..e].chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
        {
            best = v;
        }
    }
    if best.is_nan() && t.starts_with("Infinity") {
        return f64::INFINITY;
    }
    best
}

/// `String(x)` JavaScript untuk angka
pub fn js_angka(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    let a = x.abs();
    if x == 0.0 {
        "0".into()
    } else if a >= 1e21 || a < 1e-6 {
        let t = format!("{x:e}");
        let (m, e) = t.split_once('e').unwrap();
        if e.starts_with('-') { format!("{m}e{e}") } else { format!("{m}e+{e}") }
    } else {
        format!("{x}")
    }
}

/// `f1(v)` = `(+v).toFixed(1)` (seri biner tepat seperti x.25 / x.75 dibulatkan menjauhi nol seperti JS, lihat `js::to_fixed`).
pub fn f1(v: f64) -> String {
    crate::js::to_fixed(v, 1)
}

/// Mesin pembungkus Clipper: titik acuan `O` dan `CORNER` (Cell; diubah / dipulihkan persis seperti JS).
pub struct Kl {
    pub o: [f64; 3],
    pub cor: Cell<Sudut>,
    /// ujung garis urat dibulatkan (`#vrnd`)
    pub ujung_bulat: bool,
}

fn ok(r: Result<Paths, clipper::ClipperError>) -> Paths {
    // di JS galat Clipper melempar eksepsi; pada data wajar tidak terjadi
    r.unwrap_or_default()
}

impl Kl {
    /// `toC(pts)`
    pub fn to_c<P: AsRef<[f64]>>(&self, pts: &[P]) -> Path {
        pts.iter()
            .map(|p| {
                let p = p.as_ref();
                IntPoint { x: js_round((p[0] - self.o[0]) * CS) as i64, y: js_round((p[1] - self.o[1]) * CS) as i64 }
            })
            .collect()
    }
    /// titik dunia dari titik Clipper (`q.X/CS+O[0]`)
    pub fn w(&self, q: &IntPoint) -> [f64; 2] {
        [q.x as f64 / CS + self.o[0], q.y as f64 / CS + self.o[1]]
    }
    /// `ringPts(path,z)`: titik dunia + titik awal diulang
    pub fn ring_pts(&self, path: &Path, z: f64) -> Vec<[f64; 3]> {
        let mut r: Vec<[f64; 3]> = path.iter().map(|q| [q.x as f64 / CS + self.o[0], q.y as f64 / CS + self.o[1], z]).collect();
        if let Some(&a) = r.first() {
            r.push(a);
        }
        r
    }
    /// `ringOf(path)`: cincin dunia berlawanan jarum jam
    pub fn ring_of(&self, path: &Path) -> Vec<[f64; 2]> {
        let mut r: Vec<[f64; 2]> = path.iter().map(|q| self.w(q)).collect();
        let mut a = 0.0;
        let n = r.len();
        for i in 0..n {
            let (p, q) = (r[i], r[(i + 1) % n]);
            a += p[0] * q[1] - q[0] * p[1];
        }
        if a < 0.0 {
            r.reverse();
        }
        r
    }
    pub(crate) fn cincin_luar(&self, p: &Paths) -> Vec<Vec<[f64; 2]>> {
        p.iter().filter(|r| c_area(r) > 0.0).map(|r| self.ring_of(r)).collect()
    }
    /// `cOff(P,d)`: offset poligon (jtMiter / jtRound menurut CORNER), CleanPolygons 2 cm, buang luas ≤ 1 m²
    pub fn c_off(&self, p: &Paths, d: f64) -> Paths {
        if p.is_empty() {
            return Vec::new();
        }
        let mut co = ClipperOffset::new(2.5, 0.08 * CS);
        co.add_paths(p, if self.cor.get() == Sudut::Miter { JoinType::Miter } else { JoinType::Round }, EndType::ClosedPolygon);
        let out = ok(co.execute(d * CS));
        c_clean(&clipper::clean_polygons(&out, 0.02 * CS), 0.0)
    }
    /// `cBool(A,B,type)` (NonZero) + cClean
    pub fn c_bool(&self, a: &Paths, b: &Paths, ct: ClipType) -> Paths {
        c_clean(&ok(clipper::execute(ct, a, b, PolyFillType::NonZero, PolyFillType::NonZero)), 0.0)
    }
    pub fn c_union(&self, a: &Paths, b: &Paths) -> Paths {
        self.c_bool(a, b, ClipType::Union)
    }
    pub fn c_inter(&self, a: &Paths, b: &Paths) -> Paths {
        self.c_bool(a, b, ClipType::Intersection)
    }
    pub fn c_diff(&self, a: &Paths, b: &Paths) -> Paths {
        self.c_bool(a, b, ClipType::Difference)
    }
    /// `cLineBuf(pts,w)` dibungkus a21:25: buffer garis terbuka selebar w; bila CORNER tajam, pojok ujung urat dibulatkan
    /// (opening bulat r = min(w/2 − 0,05, w/2); `vrnd` bawaan tercentang)
    pub fn c_line_buf<P: AsRef<[f64]>>(&self, pts: &[P], w: f64) -> Paths {
        let mut co = ClipperOffset::new(2.5, 0.08 * CS);
        let m = self.cor.get() == Sudut::Miter;
        co.add_path(&self.to_c(pts), if m { JoinType::Miter } else { JoinType::Round }, if m { EndType::OpenSquare } else { EndType::OpenRound });
        let p = c_clean(&ok(co.execute(w / 2.0 * CS)), 0.0);
        if !m || p.is_empty() || !self.ujung_bulat {
            return p;
        }
        let r = (w / 2.0 - 0.05).min(w / 2.0);
        if !(r > 0.5) {
            return p;
        }
        let k0 = self.cor.get();
        self.cor.set(Sudut::Round);
        let q = self.c_off(&self.c_off(&p, -r), r);
        self.cor.set(k0);
        let q = c_clean(&q, 0.0);
        if q.is_empty() { p } else { q }
    }
    /// `cWidth(P)`: lebar minimum perkiraan (offset ke dalam sampai habis, 14 kali bagi dua)
    pub fn c_width(&self, p: &Paths) -> f64 {
        let (mut lo, mut hi) = (0.0f64, 500.0f64);
        for _ in 0..14 {
            let m = (lo + hi) / 2.0;
            if !self.c_off(p, -m).is_empty() {
                lo = m;
            } else {
                hi = m;
            }
        }
        lo * 2.0
    }
    /// `SimplifyPolygons(P, NonZero)`
    pub fn simplify(&self, p: &Paths) -> Paths {
        ok(clipper::simplify_polygons(p, PolyFillType::NonZero))
    }
}

/// `cArea(p)` (m², bertanda)
pub fn c_area(p: &Path) -> f64 {
    clipper::area(p) / (CS * CS)
}

/// `cClean(P,minA)`: buang cincin dengan luas bertanda ≤ minA (0 → 1 m², seperti `minA||1`)
pub fn c_clean(p: &Paths, min_a: f64) -> Paths {
    let m = if min_a == 0.0 || min_a.is_nan() { 1.0 } else { min_a };
    p.iter().filter(|r| c_area(r) > m).cloned().collect()
}

/// `ringCum(r)`: panjang kumulatif (termasuk sisi penutup)
pub fn ring_cum(r: &[[f64; 2]]) -> Vec<f64> {
    let mut c = vec![0.0];
    let n = r.len();
    for i in 0..n {
        let (p, q) = (r[i], r[(i + 1) % n]);
        c.push(c[i] + hypot(q[0] - p[0], q[1] - p[1]));
    }
    c
}

/// `ringNear(r,c,p)` → (s, d)
pub fn ring_near(r: &[[f64; 2]], c: &[f64], p: [f64; 2]) -> (f64, f64) {
    let (mut best, mut bs) = (1e18, 0.0);
    let n = r.len();
    for i in 0..n {
        let (a, b) = (r[i], r[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dy * dy;
        let l2 = if l2 == 0.0 { 1e-12 } else { l2 };
        let t = 0f64.max(1f64.min(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2));
        let (x, y) = (a[0] + dx * t, a[1] + dy * t);
        let d = hypot(p[0] - x, p[1] - y);
        if d < best {
            best = d;
            bs = c[i] + t * (c[i + 1] - c[i]);
        }
    }
    (bs, best)
}

/// `ringAt(r,c,s)` → (titik, normal, indeks)
pub fn ring_at(r: &[[f64; 2]], c: &[f64], s: f64) -> ([f64; 2], [f64; 2], usize) {
    let p = c[c.len() - 1];
    let s = ((s % p) + p) % p;
    let mut i = 0;
    while i < r.len() - 1 && c[i + 1] < s {
        i += 1;
    }
    let (a, b) = (r[i], r[(i + 1) % r.len()]);
    let l = c[i + 1] - c[i];
    let l = if l == 0.0 { 1e-9 } else { l };
    let t = (s - c[i]) / l;
    let (dx, dy) = ((b[0] - a[0]) / l, (b[1] - a[1]) / l);
    ([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], [dy, -dx], i)
}

/// `ringArc(r,c,s0,len,dir,step)`: contoh titik sepanjang busur + normal keluar (dipakai jalan; diport demi kelengkapan)
pub fn ring_arc(r: &[[f64; 2]], c: &[f64], s0: f64, len: f64, dir: f64, step: f64) -> Vec<([f64; 2], [f64; 2], f64)> {
    let p = c[c.len() - 1];
    let st = if step == 0.0 || step.is_nan() { 1.0 } else { step };
    let m = 2f64.max((len / st).ceil()) as usize;
    let mut tt: Vec<f64> = (0..=m).map(|k| k as f64 / m as f64).collect();
    if len > 1e-6 {
        for &ci in &c[..c.len() - 1] {
            for w in [-1.0, 0.0, 1.0] {
                let sv = ci + w * p;
                let t = (sv - s0) * dir / len;
                if t > 1e-4 && t < 1.0 - 1e-4 {
                    tt.push(t);
                }
            }
        }
        tt.sort_by(|a, b| a.partial_cmp(b).unwrap());
    }
    let mut o = Vec::new();
    for t in tt {
        let s = s0 + dir * len * t;
        let (ap, an, _) = ring_at(r, c, s);
        let (_, bn, _) = ring_at(r, c, s + 0.6);
        let (_, cn, _) = ring_at(r, c, s - 0.6);
        let nx = bn[0] + cn[0] + 2.0 * an[0];
        let ny = bn[1] + cn[1] + 2.0 * an[1];
        let l = hypot(nx, ny);
        let l = if l == 0.0 { 1.0 } else { l };
        o.push((ap, [nx / l, ny / l], t));
    }
    o
}

/// `inPoly(p,r)` (ganjil-genap)
pub fn in_poly<P: AsRef<[f64]>>(p: [f64; 2], r: &[P]) -> bool {
    let mut c = false;
    let n = r.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (r[i].as_ref(), r[j].as_ref());
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}
