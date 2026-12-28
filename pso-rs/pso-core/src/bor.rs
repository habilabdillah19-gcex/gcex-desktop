//! Data bor: collar / survey / assay → lubang, sampel (dengan komposit) dan intercept (`muatBor`, `desurvey`, `komposit`, `intercept`).
use crate::tabel::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct BorPar {
    pub kolom_kadar: String,
    pub konvensi_dip: String,
    pub komposit: String,
    pub panjang_komposit: f64,
    pub sisa_komposit: f64,
    pub vein_aktif: bool,
    pub cutoff_vein: f64,
}

#[derive(Debug, Clone)]
pub struct Lubang {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// lubang eksplorasi (set "EXP"), selain itu grade control
    pub exp: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BorHasil {
    pub lubang: Vec<Lubang>,
    /// x,y,z,kadar per sampel (komposit bila diminta).
    pub sampel: Vec<f64>,
    /// x,y,z,kadar,panjang,dir_x,dir_y per intercept.
    pub intercept: Vec<f64>,
    pub n_interval: usize,
    pub tanpa_collar: usize,
}

pub fn arah_vektor(az: f64, dip: f64, konv: &str) -> [f64; 3] {
    let a = az * std::f64::consts::PI / 180.0;
    let d = (if konv == "posBawah" { -dip } else { dip }) * std::f64::consts::PI / 180.0;
    [a.sin() * d.cos(), a.cos() * d.cos(), d.sin()]
}

#[derive(Clone)]
pub struct Stasiun {
    pub md: f64,
    pub v: [f64; 3],
}

/// Jejak lubang dengan minimum curvature; `pos(md)` memberi koordinat.
pub struct Desurvey {
    st: Vec<Stasiun>,
    p: Vec<[f64; 3]>,
}

pub fn desurvey(st: Vec<Stasiun>, x: f64, y: f64, z: f64) -> Desurvey {
    let mut p = vec![[x, y, z]];
    for i in 1..st.len() {
        let (a, b) = (st[i - 1].v, st[i].v);
        let dm = st[i].md - st[i - 1].md;
        let c = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
        let be = c.acos();
        let rf = if be > 1e-9 { 2.0 / be * (be / 2.0).tan() } else { 1.0 };
        let q = p[i - 1];
        p.push([q[0] + dm / 2.0 * (a[0] + b[0]) * rf, q[1] + dm / 2.0 * (a[1] + b[1]) * rf, q[2] + dm / 2.0 * (a[2] + b[2]) * rf]);
    }
    Desurvey { st, p }
}

impl Desurvey {
    pub fn pos(&self, md: f64) -> [f64; 3] {
        let st = &self.st;
        let mut i = 1;
        while i < st.len() && st[i].md < md {
            i += 1;
        }
        if i >= st.len() {
            let l = st.len() - 1;
            let (v, dm) = (st[l].v, md - st[l].md);
            return [self.p[l][0] + v[0] * dm, self.p[l][1] + v[1] * dm, self.p[l][2] + v[2] * dm];
        }
        let d = st[i].md - st[i - 1].md;
        let t = (md - st[i - 1].md) / if d == 0.0 || d.is_nan() { 1.0 } else { d };
        let f = |k: usize| self.p[i - 1][k] + (self.p[i][k] - self.p[i - 1][k]) * t;
        [f(0), f(1), f(2)]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Iv {
    pub a: f64,
    pub b: f64,
    pub g: f64,
}
#[derive(Debug, Clone, Copy)]
pub struct Ic {
    pub a: f64,
    pub b: f64,
    pub l: f64,
    pub g: f64,
}

fn urut_a(iv: &[Iv]) -> Vec<Iv> {
    let mut v = iv.to_vec();
    v.sort_by(|x, y| x.a.partial_cmp(&y.a).unwrap_or(std::cmp::Ordering::Equal));
    v
}

/// Komposit downhole panjang tetap (kadar tertimbang panjang tersampel).
pub fn komposit(iv: &[Iv], lc: f64, min_frak: f64) -> Vec<Ic> {
    let iv = urut_a(iv);
    if iv.is_empty() {
        return vec![];
    }
    let a0 = iv[0].a;
    let b1 = iv.iter().map(|x| x.b).fold(f64::NEG_INFINITY, f64::max);
    let mut out = Vec::new();
    let mut s = a0;
    while s < b1 - 1e-9 {
        let e = (s + lc).min(b1);
        let (mut l, mut g) = (0.0, 0.0);
        for x in &iv {
            let o = e.min(x.b) - s.max(x.a);
            if o > 0.0 {
                l += o;
                g += o * x.g;
            }
        }
        if l > 0.0 && l >= min_frak * lc - 1e-9 {
            out.push(Ic { a: s, b: e, g: g / l, l });
        }
        s += lc;
    }
    out
}

/// Intercept = rangkaian interval bersambung dengan kadar ≥ cut-off.
pub fn intercept(iv: &[Iv], cut: f64) -> Vec<Ic> {
    let iv = urut_a(iv);
    struct C { a: f64, b: f64, l: f64, g: f64 }
    let mut out: Vec<C> = Vec::new();
    let mut ada = false;
    for x in &iv {
        if x.g < cut {
            ada = false;
            continue;
        }
        if ada && x.a - out.last().unwrap().b <= 0.01 {
            let c = out.last_mut().unwrap();
            c.b = x.b;
            c.l += x.b - x.a;
            c.g += (x.b - x.a) * x.g;
        } else {
            out.push(C { a: x.a, b: x.b, l: x.b - x.a, g: (x.b - x.a) * x.g });
            ada = true;
        }
    }
    out.into_iter().map(|c| Ic { a: c.a, b: c.b, l: c.l, g: c.g / c.l }).collect()
}

/// Urutan kunci objek JS: kunci indeks bulat naik dulu, lalu kunci lain menurut urutan penyisipan.
fn urutan_js(kunci: &[String]) -> Vec<usize> {
    let indeks = |k: &str| -> Option<u64> {
        if k.is_empty() || (k.len() > 1 && k.starts_with('0')) || !k.bytes().all(|b| b.is_ascii_digit()) { return None; }
        k.parse::<u64>().ok().filter(|&v| v < 4294967295)
    };
    let mut a: Vec<(u64, usize)> = Vec::new();
    let mut b: Vec<usize> = Vec::new();
    for (i, k) in kunci.iter().enumerate() {
        match indeks(k) { Some(v) => a.push((v, i)), None => b.push(i) }
    }
    a.sort();
    a.into_iter().map(|x| x.1).chain(b).collect()
}

/// `muatBor`: None bila collar dan assay kosong. `survey` boleh None.
pub fn muat_bor(nama: &str, collar: Option<&str>, survey: Option<&str>, assay: Option<&str>, p: &BorPar) -> Result<Option<BorHasil>, String> {
    if collar.is_none() && assay.is_none() {
        return Ok(None);
    }
    let (Some(collar), Some(assay)) = (collar, assay) else {
        return Err(format!("Bor {nama}: collar dan assay wajib dipilih bersama (survey boleh kosong)."));
    };
    let (ck, cb) = baca_tabel(collar);
    let (ak, ab) = baca_tabel(assay);
    let ci = cari_kolom(&ck, re_id, Some("HOLEID"), &format!("Collar {nama}"))? as usize;
    let cx = cari_kolom(&ck, re_x, Some("X/EAST"), &format!("Collar {nama}"))? as usize;
    let cy = cari_kolom(&ck, re_y, Some("Y/NORTH"), &format!("Collar {nama}"))? as usize;
    let cz = cari_kolom(&ck, re_z, Some("Z/RL"), &format!("Collar {nama}"))? as usize;
    let caz = cari_kolom(&ck, re_az, None, "")?;
    let cdp = cari_kolom(&ck, re_dip, None, "")?;
    let ai = cari_kolom(&ak, re_id, Some("HOLEID"), &format!("Assay {nama}"))? as usize;
    let af = cari_kolom(&ak, re_dari, Some("FROM"), &format!("Assay {nama}"))? as usize;
    let at = cari_kolom(&ak, re_ke, Some("TO"), &format!("Assay {nama}"))? as usize;
    let kk = p.kolom_kadar.trim().to_lowercase();
    let Some(ag) = ak.iter().position(|k| k.trim().to_lowercase() == kk) else {
        return Err(format!("Assay {nama}: kolom kadar \"{}\" tidak ada (judul kolom: {}).", p.kolom_kadar, ak.join(", ")));
    };
    let cel = |r: &Vec<String>, i: usize| -> f64 { r.get(i).map_or(f64::NAN, |s| parse_float(s)) };
    // survey: id → stasiun (urutan penyisipan dicatat)
    let mut sur: HashMap<String, Vec<Stasiun>> = HashMap::new();
    if let Some(s) = survey {
        let (sk, sb) = baca_tabel(s);
        let si = cari_kolom(&sk, re_id, Some("HOLEID"), &format!("Survey {nama}"))? as usize;
        let sa = cari_kolom(&sk, re_at, Some("DEPTH/AT"), &format!("Survey {nama}"))? as usize;
        let saz = cari_kolom(&sk, re_az, Some("AZIMUTH"), &format!("Survey {nama}"))? as usize;
        let sd = cari_kolom(&sk, re_dip, Some("DIP"), &format!("Survey {nama}"))? as usize;
        for r in &sb {
            let (md, az, dp) = (cel(r, sa), cel(r, saz), cel(r, sd));
            if !(md + az + dp).is_finite() { continue; }
            sur.entry(r[si].clone()).or_default().push(Stasiun { md, v: arah_vektor(az, dp, &p.konvensi_dip) });
        }
    }
    let mut lubang: HashMap<String, Desurvey> = HashMap::new();
    let mut daftar = Vec::new();
    for r in &cb {
        let (x, y, z) = (cel(r, cx), cel(r, cy), cel(r, cz));
        if !(x + y + z).is_finite() { continue; }
        let mut st = sur.get(&r[ci]).cloned().unwrap_or_default();
        st.sort_by(|a, b| a.md.partial_cmp(&b.md).unwrap_or(std::cmp::Ordering::Equal));
        if st.is_empty() {
            let az = if caz >= 0 { cel(r, caz as usize) } else { 0.0 };
            let dp = if cdp >= 0 { cel(r, cdp as usize) } else { f64::NAN };
            st = vec![Stasiun { md: 0.0, v: if (az + dp).is_finite() { arah_vektor(az, dp, &p.konvensi_dip) } else { [0.0, 0.0, -1.0] } }];
        }
        if st[0].md > 0.0 {
            let v = st[0].v;
            st.insert(0, Stasiun { md: 0.0, v });
        }
        lubang.insert(r[ci].clone(), desurvey(st, x, y, z));
        daftar.push(Lubang { id: r[ci].clone(), x, y, z, exp: nama == "EXP" });
    }
    let mut per_kunci: Vec<String> = Vec::new();
    let mut per: HashMap<String, Vec<Iv>> = HashMap::new();
    let (mut tanpa, mut n_int) = (0usize, 0usize);
    for r in &ab {
        if !lubang.contains_key(&r[ai]) { tanpa += 1; continue; }
        let (a, b) = (cel(r, af), cel(r, at));
        if !(a + b).is_finite() || b <= a { continue; }
        let mut g = parse_float(&r[ag]);
        if !g.is_finite() { continue; }
        if g < 0.0 { g = 0.0; }
        if !per.contains_key(&r[ai]) { per_kunci.push(r[ai].clone()); }
        per.entry(r[ai].clone()).or_default().push(Iv { a, b, g });
        n_int += 1;
    }
    let mut h = BorHasil { lubang: daftar, n_interval: n_int, tanpa_collar: tanpa, ..Default::default() };
    for ix in urutan_js(&per_kunci) {
        let id = &per_kunci[ix];
        let f = &lubang[id];
        let l: Vec<Ic> = if p.komposit == "panjang" { komposit(&per[id], p.panjang_komposit, p.sisa_komposit / 100.0) } else { per[id].iter().map(|v| Ic { a: v.a, b: v.b, l: v.b - v.a, g: v.g }).collect() };
        for s in &l {
            let q = f.pos((s.a + s.b) / 2.0);
            h.sampel.extend_from_slice(&[q[0], q[1], q[2], s.g]);
        }
        if p.vein_aktif {
            for s in intercept(&per[id], p.cutoff_vein) {
                let (q, u, w) = (f.pos((s.a + s.b) / 2.0), f.pos(s.a), f.pos(s.b));
                let d = [w[0] - u[0], w[1] - u[1], w[2] - u[2]];
                let n = { let v = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); if v == 0.0 || v.is_nan() { 1.0 } else { v } };
                h.intercept.extend_from_slice(&[q[0], q[1], q[2], s.g, s.l, d[0] / n, d[1] / n]);
            }
        }
    }
    Ok(Some(h))
}
