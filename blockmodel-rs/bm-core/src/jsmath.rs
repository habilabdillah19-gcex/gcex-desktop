//! Math.sin / cos / tan / atan2 / acos / atan seperti Chromium (V8 fdlibm-port):
//! hasilnya **dibulatkan benar** (diuji: 0 selisih dari 15 000+ sampel terhadap mpmath 200-bit, lihat
//! `data/jsmath/trig_k.json.gz`). libm Rust kadang meleset 1 ulp → jejak jalan (strike PCA) berbeda.
//!
//! Cara: hitung dalam double-double (±106 bit) lalu bulatkan sekali.
//! - sin/cos/tan: reduksi Cody–Waite x − k·π/2 (π/2 dipecah empat suku, hasil kali tepat via FMA),
//!   deret Taylor double-double untuk |r| ≤ π/4.
//! - atan2/acos/atan: tebakan libm θ₀ lalu koreksi tepat θ = θ₀ + atan((y·cosθ₀ − x·sinθ₀)/(x·cosθ₀ + y·sinθ₀)),
//!   dengan sin/cos θ₀ double-double; acos(v) = atan2(√((1−v)(1+v)), v) dengan akar double-double.

use std::sync::OnceLock;

type Dd = (f64, f64);

#[inline]
fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}
#[inline]
fn quick(a: f64, b: f64) -> Dd {
    let s = a + b;
    (s, b - (s - a))
}
#[inline]
fn two_prod(a: f64, b: f64) -> Dd {
    let p = a * b;
    (p, a.mul_add(b, -p))
}
#[inline]
fn add(a: Dd, b: Dd) -> Dd {
    let (s, e) = two_sum(a.0, b.0);
    let (t, f) = two_sum(a.1, b.1);
    let (s, e) = quick(s, e + t);
    quick(s, e + f)
}
#[inline]
fn neg(a: Dd) -> Dd {
    (-a.0, -a.1)
}
#[inline]
fn mul(a: Dd, b: Dd) -> Dd {
    let (p, e) = two_prod(a.0, b.0);
    quick(p, e + (a.0 * b.1 + a.1 * b.0))
}
#[inline]
fn mul_d(a: Dd, b: f64) -> Dd {
    let (p, e) = two_prod(a.0, b);
    quick(p, e + a.1 * b)
}
fn div_d(a: Dd, b: f64) -> Dd {
    let q1 = a.0 / b;
    let (p, e) = two_prod(q1, b);
    let r = (a.0 - p - e + a.1) / b;
    quick(q1, r)
}
fn div(a: Dd, b: Dd) -> Dd {
    let q1 = a.0 / b.0;
    let r = add(a, neg(mul_d(b, q1)));
    let q2 = r.0 / b.0;
    let r = add(r, neg(mul_d(b, q2)));
    let q3 = r.0 / b.0;
    add(quick(q1, q2), (q3, 0.0))
}
fn sqrt_dd(a: Dd) -> Dd {
    if a.0 <= 0.0 {
        return (0.0, 0.0);
    }
    let s = a.0.sqrt();
    let r = add(a, neg(two_prod(s, s)));
    quick(s, r.0 / (2.0 * s))
}

/// 1/n! (n = 0..=31) dalam double-double.
fn faktorial_balik() -> &'static [Dd; 32] {
    static T: OnceLock<[Dd; 32]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [(0.0, 0.0); 32];
        t[0] = (1.0, 0.0);
        for n in 1..32 {
            t[n] = div_d(t[n - 1], n as f64);
        }
        t
    })
}

const P1: f64 = 1.5707963267948966;
const P2: f64 = 6.123233995736766e-17;
const P3: f64 = -1.4973849048591698e-33;
const P4: f64 = 5.562271104316826e-50;

/// (sin x, cos x) double-double, x berhingga, |x| < 2^40.
fn sincos_dd(x: f64) -> (Dd, Dd) {
    let k = (x * std::f64::consts::FRAC_2_PI).round();
    let mut r: Dd = (x, 0.0);
    r = add(r, neg(two_prod(k, P1)));
    r = add(r, neg(two_prod(k, P2)));
    r = add(r, neg(two_prod(k, P3)));
    r = add(r, (-k * P4, 0.0));
    let f = faktorial_balik();
    let r2 = mul(r, r);
    // sin r = r · Σ (−1)^n r^{2n}/(2n+1)!,  cos r = Σ (−1)^n r^{2n}/(2n)!
    let tanda = |n: usize, v: Dd| if n % 2 == 1 { neg(v) } else { v };
    let mut s = tanda(14, f[29]);
    let mut c = tanda(15, f[30]);
    for n in (0..14).rev() {
        s = add(mul(s, r2), tanda(n, f[2 * n + 1]));
    }
    for n in (0..15).rev() {
        c = add(mul(c, r2), tanda(n, f[2 * n]));
    }
    let s = mul(s, r);
    match (k as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, neg(s)),
        2 => (neg(s), neg(c)),
        _ => (neg(c), s),
    }
}

#[inline]
fn bulat(a: Dd) -> f64 {
    a.0 + a.1
}

fn biasa(x: f64) -> bool {
    x.is_finite() && x.abs() < 1.0e12
}

pub fn sin(x: f64) -> f64 {
    if x == 0.0 || !biasa(x) {
        return libm::sin(x);
    }
    bulat(sincos_dd(x).0)
}

pub fn cos(x: f64) -> f64 {
    if !biasa(x) {
        return libm::cos(x);
    }
    bulat(sincos_dd(x).1)
}

pub fn tan(x: f64) -> f64 {
    if x == 0.0 || !biasa(x) {
        return libm::tan(x);
    }
    let (s, c) = sincos_dd(x);
    bulat(div(s, c))
}

/// atan2 dengan y double-double; θ₀ = tebakan (≤ beberapa ulp).
fn atan2_kor(y: Dd, x: f64, t0: f64) -> f64 {
    let (s, c) = sincos_dd(t0);
    let num = add(mul(y, c), neg(mul_d(s, x)));
    let den = x * bulat(c) + y.0 * bulat(s);
    let d = bulat(num) / den;
    let d = d - d * d * d / 3.0;
    bulat(two_sum(t0, d))
}

pub fn atan2(y: f64, x: f64) -> f64 {
    if y == 0.0 || x == 0.0 || !y.is_finite() || !x.is_finite() {
        return libm::atan2(y, x);
    }
    atan2_kor((y, 0.0), x, libm::atan2(y, x))
}

pub fn atan(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return libm::atan(v);
    }
    atan2_kor((v, 0.0), 1.0, libm::atan(v))
}

pub fn acos(v: f64) -> f64 {
    if !(v > -1.0 && v < 1.0) {
        return libm::acos(v);
    }
    let y = sqrt_dd(mul(two_sum(1.0, -v), two_sum(1.0, v)));
    atan2_kor(y, v, libm::acos(v))
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn titik_dasar() {
        assert_eq!(sin(0.0), 0.0);
        assert!(sin(-0.0).is_sign_negative());
        assert_eq!(cos(0.0), 1.0);
        assert_eq!(acos(1.0), 0.0);
        assert_eq!(acos(-1.0), std::f64::consts::PI);
        assert_eq!(acos(0.0), std::f64::consts::FRAC_PI_2);
        assert_eq!(atan2(1.0, 1.0), std::f64::consts::FRAC_PI_4);
        assert_eq!(cos(40.0 * std::f64::consts::PI / 180.0), 0.766044443118978);
        assert!(sin(f64::NAN).is_nan());
    }
}
