//! Rainbow Contour (a93 `rbCalc` Pit Studio HTML): peta warna selisih elevasi dua permukaan A − B, dikelompokkan per rentang
//! (interval tetap atau kelas sendiri), lengkap dengan luas & volume per kelas dan total positif / negatif.
//! Permukaan diberikan sebagai fungsi z(x, y) (NaN = tidak ada) plus kotak batas grid-nya, seperti `rbSurf` di HTML.

/// Pengaturan (`RB` di HTML).
#[derive(Debug, Clone)]
pub struct Opsi {
    /// `true` = kelas sendiri (`mode:'cus'`), `false` = interval tetap.
    pub kelas_sendiri: bool,
    /// interval kelas (m), minimum 0,01
    pub step: f64,
    /// selisih |d| < tol tidak diwarnai
    pub tol: f64,
    /// ukuran sel (m); ≤ 0 = otomatis (sisi terpanjang / 600, dibulatkan ke atas)
    pub cell: f64,
    /// batas kelas sendiri sebagai teks ("-5, 0; 10 25"), dipisah spasi / koma / titik koma; koma desimal boleh
    pub batas: String,
    /// warna sendiri per indeks kelas (kelas sendiri saja)
    pub warna: Vec<(i64, [u8; 3])>,
}

impl Default for Opsi {
    fn default() -> Self {
        Opsi { kelas_sendiri: false, step: 5.0, tol: 0.1, cell: 0.0, batas: String::new(), warna: Vec::new() }
    }
}

#[derive(Debug, Clone)]
pub struct Kelas {
    pub k: i64,
    pub n: usize,
    /// batas bawah / atas (±∞ untuk kelas ujung kelas sendiri)
    pub lo: f64,
    pub hi: f64,
    pub area: f64,
    pub vol: f64,
    pub rgb: [u8; 3],
}

#[derive(Debug, Clone)]
pub struct Hasil {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub cell: f64,
    pub nx: usize,
    pub ny: usize,
    pub lo: f64,
    pub hi: f64,
    pub zt: f64,
    pub k0: i64,
    pub k1: i64,
    /// kelas, urut dari tertinggi
    pub kelas: Vec<Kelas>,
    pub vp: f64,
    pub vn: f64,
    pub ap: f64,
    pub an: f64,
    /// [i0, j0, i1, j1] sel berwarna
    pub bb: [i64; 4],
    /// selisih per sel (Float32 seperti HTML), baris j = dari utara (y1) ke selatan; NaN = kosong
    pub d: Vec<f32>,
    /// batas kelas sendiri (menaik), kosong untuk interval tetap
    pub br: Vec<f64>,
}

impl Hasil {
    /// Indeks kelas untuk sebuah selisih (`kOf`).
    pub fn kelas_dari(&self, d: f64, step: f64) -> i64 {
        k_of(&self.br, step, d)
    }
    /// Warna sel q (None = kosong).
    pub fn warna_sel(&self, q: usize, step: f64) -> Option<[u8; 3]> {
        let d = self.d[q] as f64;
        if d.is_nan() {
            return None;
        }
        let k = self.kelas_dari(d, step);
        self.kelas.iter().find(|c| c.k == k).map(|c| c.rgb)
    }
}

fn k_of(br: &[f64], step: f64, d: f64) -> i64 {
    if br.is_empty() {
        (d / step).floor() as i64
    } else {
        br.iter().take_while(|&&b| d >= b).count() as i64
    }
}

/// `rbCol(t)`: hsl((1−t)·240°, 90 %, 50 %) → RGB 0..255 (THREE.Color setStyle 'hsl(…)', hue dibulatkan ke derajat).
pub fn warna_pelangi(t: f64) -> [u8; 3] {
    let h = js_round((1.0 - t) * 240.0);
    hsl(h / 360.0, 0.9, 0.5)
}

fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

fn hsl(h: f64, s: f64, l: f64) -> [u8; 3] {
    let h = h.rem_euclid(1.0);
    let hue = |p: f64, q: f64, mut t: f64| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            return p + (q - p) * 6.0 * t;
        }
        if t < 0.5 {
            return q;
        }
        if t < 2.0 / 3.0 {
            return p + (q - p) * 6.0 * (2.0 / 3.0 - t);
        }
        p
    };
    let (r, g, b) = if s == 0.0 {
        (l, l, l)
    } else {
        let p = if l <= 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let q = 2.0 * l - p;
        (hue(q, p, h + 1.0 / 3.0), hue(q, p, h), hue(q, p, h - 1.0 / 3.0))
    };
    [js_round(r * 255.0) as u8, js_round(g * 255.0) as u8, js_round(b * 255.0) as u8]
}

/// Batas kelas sendiri dari teks (`/[\s,;]+/`), unik dan menaik.
pub fn baca_batas(t: &str) -> Vec<f64> {
    let mut v: Vec<f64> = t
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.dedup();
    v
}

/// `rbCalc`. `ka` / `kb` = kotak grid [x0, y0, x1, y1] permukaan A / B.
pub fn hitung(za: &dyn Fn(f64, f64) -> f64, ka: [f64; 4], zb: &dyn Fn(f64, f64) -> f64, kb: [f64; 4], o: &Opsi) -> Result<Hasil, String> {
    let (x0, y0, x1, y1) = (ka[0].max(kb[0]), ka[1].max(kb[1]), ka[2].min(kb[2]), ka[3].min(kb[3]));
    if !(x1 > x0 && y1 > y0) {
        return Err("Kedua permukaan tidak bertumpang-tindih.".into());
    }
    let step = if o.step > 0.0 { o.step.max(0.01) } else { 5.0 };
    let tol = o.tol.max(0.0);
    let cell = if o.cell > 0.0 { o.cell } else { ((x1 - x0).max(y1 - y0) / 600.0).ceil().max(1.0) };
    let nx = (((x1 - x0) / cell).floor() as usize).max(1);
    let ny = (((y1 - y0) / cell).floor() as usize).max(1);
    let br = if o.kelas_sendiri {
        let b = baca_batas(&o.batas);
        if b.is_empty() {
            return Err("Isi batas kelas, mis. -10, -5, 0, 5, 10.".into());
        }
        b
    } else {
        Vec::new()
    };
    let mut d = vec![f32::NAN; nx * ny];
    let (mut lo, mut hi, mut zt) = (1e18f64, -1e18f64, -1e18f64);
    let (mut n, mut i0, mut i1, mut j0, mut j1) = (0usize, 1_000_000_000i64, -1i64, 1_000_000_000i64, -1i64);
    // (k, n, v) dalam urutan sisip (Map JS)
    let mut kk: Vec<(i64, usize, f64)> = Vec::new();
    for j in 0..ny {
        let y = y1 - (j as f64 + 0.5) * cell;
        for i in 0..nx {
            let x = x0 + (i as f64 + 0.5) * cell;
            let (a, b) = (za(x, y), zb(x, y));
            let mut v = f64::NAN;
            if !a.is_nan() && !b.is_nan() {
                v = a - b;
                if v.abs() < tol {
                    v = f64::NAN;
                } else {
                    n += 1;
                    let (ii, jj) = (i as i64, j as i64);
                    i0 = i0.min(ii);
                    i1 = i1.max(ii);
                    j0 = j0.min(jj);
                    j1 = j1.max(jj);
                    lo = lo.min(v);
                    hi = hi.max(v);
                    zt = zt.max(a.max(b));
                    let k = k_of(&br, step, v);
                    match kk.iter_mut().find(|c| c.0 == k) {
                        Some(c) => {
                            c.1 += 1;
                            c.2 += v;
                        }
                        None => kk.push((k, 1, v)),
                    }
                }
            }
            d[j * nx + i] = v as f32;
        }
    }
    if n == 0 {
        return Err(format!("Tidak ada selisih ≥ {tol} m di area tumpang-tindih kedua permukaan."));
    }
    let cus = !br.is_empty();
    let (k0, k1) = if cus { (0, br.len() as i64) } else { ((lo / step).floor() as i64, (hi / step).floor() as i64) };
    if cus {
        for k in k0..=k1 {
            if !kk.iter().any(|c| c.0 == k) {
                kk.push((k, 0, 0.0));
            }
        }
    }
    kk.sort_by(|p, q| q.0.cmp(&p.0));
    let e_lo = |c: i64| -> f64 {
        if cus {
            if c <= 0 {
                f64::NEG_INFINITY
            } else if c > br.len() as i64 {
                f64::INFINITY
            } else {
                br[c as usize - 1]
            }
        } else {
            (k0 + c) as f64 * step
        }
    };
    let a2 = cell * cell;
    let kelas = kk
        .iter()
        .map(|&(k, nn, v)| {
            let rgb = o.warna.iter().find(|w| cus && w.0 == k).map(|w| w.1).unwrap_or_else(|| {
                warna_pelangi(if k1 > k0 { (k - k0) as f64 / (k1 - k0) as f64 } else { 0.5 })
            });
            Kelas { k, n: nn, lo: e_lo(k - k0), hi: e_lo(k - k0 + 1), area: nn as f64 * a2, vol: v * a2, rgb }
        })
        .collect();
    let (mut vp, mut vn, mut ap, mut an) = (0.0, 0.0, 0.0, 0.0);
    for &q in &d {
        let q = q as f64;
        if q.is_nan() {
            continue;
        }
        if q > 0.0 {
            vp += q * a2;
            ap += a2;
        } else {
            vn += q * a2;
            an += a2;
        }
    }
    Ok(Hasil {
        x0,
        y0: y1 - ny as f64 * cell,
        x1: x0 + nx as f64 * cell,
        y1,
        cell,
        nx,
        ny,
        lo,
        hi,
        zt,
        k0,
        k1,
        kelas,
        vp,
        vn,
        ap,
        an,
        bb: [i0, j0, i1, j1],
        d,
        br,
    })
}
