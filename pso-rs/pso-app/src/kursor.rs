//! (Disalin dari `pitstudio-rs/ps-app/src/kursor.rs`.) Lintasan **kursor demo** yang terasa digerakkan tangan: profil kecepatan minimum-jerk (mulus, tanpa sentakan),
//! jalur sedikit melengkung, lama gerak menurut hukum Fitts (jauh / sasaran kecil = lebih lama), dan untuk gerak
//! jauh sedikit melewati sasaran lalu koreksi kecil. Semua acak memakai benih tetap → demo / video selalu sama.

/// pembangkit acak kecil (xorshift64*), deterministik
#[derive(Clone, Debug)]
pub struct Acak(u64);

impl Acak {
    pub fn baru(benih: u64) -> Acak {
        Acak(benih.max(1))
    }
    /// 0..1
    pub fn f(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn antara(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}

/// profil minimum-jerk 0..1 → 0..1 (kecepatan & percepatan nol di kedua ujung)
pub fn jerk(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (10.0 - 15.0 * t + 6.0 * t * t)
}

/// satu ruas gerak: kurva Bézier kuadrat a → b lewat titik kendali c, lama `ms`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ruas {
    pub a: [f64; 2],
    pub c: [f64; 2],
    pub b: [f64; 2],
    pub ms: f64,
}

impl Ruas {
    pub fn at(&self, u: f64) -> [f64; 2] {
        let s = jerk(u);
        let m = 1.0 - s;
        [0, 1].map(|i| m * m * self.a[i] + 2.0 * m * s * self.c[i] + s * s * self.b[i])
    }
}

/// lintasan = beberapa ruas berurutan
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lintasan {
    pub r: Vec<Ruas>,
}

impl Lintasan {
    pub fn lama(&self) -> f64 {
        self.r.iter().map(|r| r.ms).sum()
    }
    /// posisi pada waktu `t` ms sejak mulai
    pub fn at(&self, mut t: f64) -> [f64; 2] {
        for r in &self.r {
            if t <= r.ms {
                return r.at(if r.ms > 0.0 { t / r.ms } else { 1.0 });
            }
            t -= r.ms;
        }
        self.r.last().map(|r| r.b).unwrap_or([0.0; 2])
    }
}

fn jarak(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

/// ruas melengkung a → b (lengkung `k` × jarak, ke sisi acak)
fn ruas(a: [f64; 2], b: [f64; 2], ms: f64, k: f64, sisi: f64) -> Ruas {
    let d = jarak(a, b);
    let (ux, uy) = if d > 1e-9 { ((b[0] - a[0]) / d, (b[1] - a[1]) / d) } else { (0.0, 0.0) };
    // titik kendali sedikit lebih dekat ke awal: tangan berbelok di awal lalu lurus ke sasaran
    let m = [a[0] + (b[0] - a[0]) * 0.42, a[1] + (b[1] - a[1]) * 0.42];
    let c = [m[0] - uy * d * k * sisi, m[1] + ux * d * k * sisi];
    Ruas { a, c, b, ms }
}

/// rencana gerak dari `a` ke sasaran `b` selebar `w` px (hukum Fitts: 160 + 105·log2(1 + d/w) ms)
pub fn rencana(a: [f64; 2], b: [f64; 2], w: f64, r: &mut Acak) -> Lintasan {
    let d = jarak(a, b);
    if d < 1.5 {
        return Lintasan { r: vec![Ruas { a, c: a, b, ms: 60.0 }] };
    }
    let w = w.max(6.0);
    let ms = (160.0 + 105.0 * (1.0 + d / w).log2()) * r.antara(0.92, 1.1);
    let sisi = if r.f() < 0.5 { -1.0 } else { 1.0 };
    let k = r.antara(0.05, 0.12) * if d < 60.0 { 0.5 } else { 1.0 };
    if d < 220.0 {
        return Lintasan { r: vec![ruas(a, b, ms, k, sisi)] };
    }
    // gerak jauh: lewati sasaran sedikit (≤ 1,6 % jarak, maks 9 px, tegak lurus acak kecil), lalu koreksi
    let (ux, uy) = ((b[0] - a[0]) / d, (b[1] - a[1]) / d);
    let lebih = (d * r.antara(0.008, 0.016)).min(9.0);
    let samping = r.antara(-0.4, 0.4) * lebih;
    let o = [b[0] + ux * lebih - uy * samping, b[1] + uy * lebih + ux * samping];
    Lintasan { r: vec![ruas(a, o, ms * 0.9, k, sisi), ruas(o, b, r.antara(110.0, 150.0), 0.0, 1.0)] }
}

/// jalur seret mengikuti titik-titik `p` (garis / tarikan) dengan kecepatan tangan ~`v` px/s;
/// tiap ruas lurus, profil minimum-jerk per ruas agak dilunakkan (gerak tidak berhenti total di sudut)
pub fn jalur_seret(p: &[[f64; 2]], v: f64) -> Lintasan {
    let mut l = Lintasan::default();
    for w in p.windows(2) {
        let d = jarak(w[0], w[1]);
        let ms = (d / v.max(1.0) * 1000.0).max(70.0);
        l.r.push(Ruas { a: w[0], c: [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0], b: w[1], ms });
    }
    l
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn jerk_mulus_di_ujung() {
        assert_eq!(jerk(0.0), 0.0);
        assert_eq!(jerk(1.0), 1.0);
        assert!((jerk(0.5) - 0.5).abs() < 1e-12);
        // kecepatan ≈ 0 di ujung
        assert!(jerk(0.01) < 1e-4 && 1.0 - jerk(0.99) < 1e-4);
    }

    #[test]
    fn rencana_tiba_tepat_dan_deterministik() {
        let mut r = Acak::baru(7);
        let l = rencana([10.0, 20.0], [900.0, 500.0], 30.0, &mut r);
        let akhir = l.at(l.lama() + 1.0);
        assert!(jarak(akhir, [900.0, 500.0]) < 1e-9);
        assert_eq!(l.r.len(), 2, "gerak jauh: lewati sasaran lalu koreksi");
        // melewati sasaran ≤ 9 px searah gerak (+ simpangan samping kecil)
        assert!(jarak(l.r[0].b, [900.0, 500.0]) <= 9.0 * 1.08);
        // lama wajar (Fitts) 0,4–1,2 s
        assert!(l.lama() > 400.0 && l.lama() < 1200.0, "{}", l.lama());
        let mut r2 = Acak::baru(7);
        assert_eq!(l, rencana([10.0, 20.0], [900.0, 500.0], 30.0, &mut r2));
        // dekat: satu ruas, lebih singkat
        let mut r3 = Acak::baru(9);
        let p = rencana([100.0, 100.0], [140.0, 110.0], 20.0, &mut r3);
        assert_eq!(p.r.len(), 1);
        assert!(p.lama() < l.lama());
    }

    #[test]
    fn lintasan_tanpa_lompatan() {
        // langkah 1/60 s tidak pernah melompat lebih dari kecepatan puncak wajar (~ 1,9 × rata-rata)
        let mut r = Acak::baru(3);
        let l = rencana([0.0, 0.0], [1200.0, 300.0], 24.0, &mut r);
        let (n, lama) = (200, l.lama());
        let mut maks: f64 = 0.0;
        for i in 0..n {
            let (a, b) = (l.at(lama * i as f64 / n as f64), l.at(lama * (i + 1) as f64 / n as f64));
            maks = maks.max(jarak(a, b));
        }
        let rata = jarak([0.0, 0.0], [1200.0, 300.0]) / n as f64;
        assert!(maks < 2.3 * rata, "lompatan {maks} vs rata {rata}");
    }

    #[test]
    fn seret_melewati_semua_titik() {
        let p = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0]];
        let l = jalur_seret(&p, 400.0);
        assert_eq!(l.r.len(), 2);
        assert!(jarak(l.at(l.r[0].ms), [100.0, 0.0]) < 1e-9);
        assert!(jarak(l.at(l.lama()), [100.0, 50.0]) < 1e-9);
    }
}
