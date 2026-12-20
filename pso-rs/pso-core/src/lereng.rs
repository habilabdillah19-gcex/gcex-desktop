//! Pola lereng: sektor azimut, kerucut (cakram) per selisih level, dan busur precedence minimal.
use crate::model::Grid;
use crate::param::Param;

#[derive(Debug, Clone, Copy)]
pub struct Sektor {
    pub az: f64,
    pub sudut: f64,
}

fn rad(d: f64) -> f64 {
    d * std::f64::consts::PI / 180.0
}

/// `parseSektor`: None bila modeLereng != "sektor".
pub fn parse_sektor(p: &Param) -> Result<Option<Vec<Sektor>>, String> {
    if p.mode_lereng != "sektor" {
        return Ok(None);
    }
    let galat = || "Format sektor lereng harus \"azimut:sudut\", sudut antara 0 dan 90 derajat.".to_string();
    let mut s = Vec::new();
    for t in p.sektor.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let mut it = t.split(':');
        let a: f64 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(f64::NAN);
        let b: f64 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(f64::NAN);
        s.push(Sektor { az: ((a % 360.0) + 360.0) % 360.0, sudut: b });
    }
    if s.is_empty() || s.iter().any(|o| !o.az.is_finite() || !(o.sudut > 0.0 && o.sudut < 90.0)) {
        return Err(galat());
    }
    s.sort_by(|a, b| a.az.partial_cmp(&b.az).unwrap());
    Ok(Some(s))
}

pub fn sudut_di(p: &Param, sek: &Option<Vec<Sektor>>, az: f64) -> f64 {
    let Some(sek) = sek else { return p.sudut };
    if sek.len() == 1 {
        return sek[0].sudut;
    }
    for i in 0..sek.len() {
        let (a, b) = (sek[i], sek[(i + 1) % sek.len()]);
        let mut span = (b.az - a.az + 360.0) % 360.0;
        if span == 0.0 {
            span = 360.0;
        }
        let d = (az - a.az + 360.0) % 360.0;
        if d <= span {
            return a.sudut + (b.sudut - a.sudut) * d / span;
        }
    }
    sek[0].sudut
}

fn sudut_min(p: &Param, sek: &Option<Vec<Sektor>>) -> f64 {
    match sek {
        Some(s) => s.iter().map(|o| o.sudut).fold(f64::INFINITY, f64::min),
        None => p.sudut,
    }
}

/// Offset kolom (di, dj) yang masuk kerucut lereng pada selisih `m` level.
pub fn cakram(g: &Grid, p: &Param, sek: &Option<Vec<Sektor>>, m: i32) -> Vec<(i32, i32)> {
    let min_s = sudut_min(p, sek);
    let mz = m as f64 * g.dz;
    let r = (mz / rad(min_s).tan() / g.dx.min(g.dy)).ceil() as i32 + 1;
    let mut out = Vec::new();
    for dj in -r..=r {
        for di in -r..=r {
            if di == 0 && dj == 0 {
                out.push((0, 0));
                continue;
            }
            let (hx, hy) = (di as f64 * g.dx, dj as f64 * g.dy);
            let az = (hx.atan2(hy) * 180.0 / std::f64::consts::PI + 360.0) % 360.0;
            if hx.hypot(hy) <= mz / rad(sudut_di(p, sek, az)).tan() + 1e-6 {
                out.push((di, dj));
            }
        }
    }
    out
}

/// Pola busur precedence minimal sampai `levelPola` level: (di, dj, m).
pub fn pola_precedence(g: &Grid, p: &Param, sek: &Option<Vec<Sektor>>) -> Vec<(i32, i32, i32)> {
    let mm = (p.level_pola.round() as i32).max(1);
    let min_s = sudut_min(p, sek);
    let r = ((mm as f64 * g.dz / rad(min_s).tan() / g.dx.min(g.dy)).ceil() as i32) + 1;
    let (w, c) = (2 * r + 1, r);
    let wu = w as usize;
    let mut pp: Vec<Vec<u8>> = vec![vec![]; mm as usize + 1];
    let mut a: Vec<Vec<u8>> = vec![vec![]; mm as usize + 1];
    let mut re: Vec<Vec<u8>> = vec![vec![]; mm as usize + 1];
    let mut busur = Vec::new();
    for m in 1..=mm {
        let mut gm = vec![0u8; wu * wu];
        for (di, dj) in cakram(g, p, sek, m) {
            if di.abs() <= r && dj.abs() <= r {
                gm[((di + c) + w * (dj + c)) as usize] = 1;
            }
        }
        pp[m as usize] = gm;
    }
    let daftar = |g: &Vec<u8>| -> Vec<(i32, i32)> {
        (0..g.len()).filter(|&q| g[q] != 0).map(|q| (q as i32 % w - c, q as i32 / w - c)).collect()
    };
    for m in 1..=mm {
        let mut imp = vec![0u8; wu * wu];
        for k in 1..m {
            let la = daftar(&a[k as usize]);
            let lb = daftar(&re[(m - k) as usize]);
            for &(a1, a2) in &la {
                for &(b1, b2) in &lb {
                    let (u, v) = (a1 + b1, a2 + b2);
                    if u.abs() <= r && v.abs() <= r {
                        imp[((u + c) + w * (v + c)) as usize] = 1;
                    }
                }
            }
        }
        let mut am = vec![0u8; wu * wu];
        let mut rem = imp.clone();
        for q in 0..wu * wu {
            if pp[m as usize][q] != 0 && imp[q] == 0 {
                am[q] = 1;
                rem[q] = 1;
                busur.push((q as i32 % w - c, q as i32 / w - c, m));
            }
        }
        a[m as usize] = am;
        re[m as usize] = rem;
    }
    busur
}
