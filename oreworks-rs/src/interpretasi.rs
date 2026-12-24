//! Interpretasi struktur (HTML `siRun`, `mwP`, `siRel`, `siStp`, `stpSupport`, `stLogPts`): usulan bidang
//! struktur dari geometri intercept (ujung ore, pergeseran bidang tengah domain, domain sejajar), kelompok log
//! sesar di data geologi, dan pengukuran struktur lapangan; hubungan struktur – kadar (Mann-Whitney).
use crate::analisis::{hypot2, hypot3, med, ogf, Intercept};
use crate::struktur::{dir_n, st_dirs, st_fit, Stp};
use std::collections::HashMap;

/// parameter (`sicut`, `sidrop`, `sioff`, `sip`, `sisg`, `simb`, `sicap`, `sishow`, `sirad`, `simin`, `sidn`)
#[derive(Clone, Debug, PartialEq)]
pub struct ParamSi {
    pub cut: f64,
    pub drop: f64,
    pub off: f64,
    pub p: f64,
    pub sg: f64,
    pub mb: f64,
    pub cap: f64,
    pub lemah: bool,
    pub rad: f64,
    pub min: f64,
    pub dn: f64,
}

impl Default for ParamSi {
    fn default() -> Self {
        ParamSi { cut: 0.6, drop: 0.25, off: 15.0, p: 0.05, sg: 2.0, mb: 3.0, cap: 3.0, lemah: false, rad: 20.0, min: 8.0, dn: 10.0 }
    }
}

/// satu usulan (objek `U[i]` HTML; kunci tambahan untuk panah pergeseran)
#[derive(Clone, Debug, Default)]
pub struct Usul {
    pub nm: String,
    pub src: &'static str,
    pub kat: Option<&'static str>,
    pub dom: String,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub strike: f64,
    pub dip: f64,
    pub l: f64,
    pub h: f64,
    pub col: &'static str,
    pub ev: String,
    pub sbv: f64,
    pub sz: f64,
    pub lemah: bool,
    /// pergeseran: dw, dwLo, dwHi, dwP, nn, zlo, zhi, ux, uy
    pub geser: Option<Geser>,
    pub plan: Option<(f64, f64)>,
    pub key: String,
}

#[derive(Clone, Debug, Default)]
pub struct Geser {
    pub dw: f64,
    pub dw_lo: f64,
    pub dw_hi: f64,
    pub dw_p: f64,
    pub nn: [f64; 3],
    pub zlo: f64,
    pub zhi: f64,
    pub ux: f64,
    pub uy: f64,
}

/// bidang domain (`planes`)
#[derive(Clone, Debug)]
pub struct BidangDom {
    pub dom: String,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub strike: f64,
    pub dip: f64,
    pub l: f64,
    pub h: f64,
}

/// baris tabel vein lapangan vs domain (`__SIV`)
#[derive(Clone, Debug)]
pub struct VeinDom {
    pub stp: usize,
    pub dom: Option<String>,
    pub dn: f64,
    pub ang: f64,
}

/// titik log sesar: (E, N, Z, label "Hole_ID KODE")
pub type TitikLog = ([f64; 3], String);

/// `stLogPts` (tanpa log bawaan deck): titik tengah interval geologi berkode sesar
pub fn titik_log(holes: &[crate::analisis::LubangA], geo: &[(&str, &Vec<crate::model::Iv>)], col: &str, codes: &str, o: [f64; 3]) -> Vec<TitikLog> {
    let mut out = Vec::new();
    if col.is_empty() {
        return out;
    }
    let c: std::collections::HashSet<String> = codes.split([';', ',', ' ', '\t', '\n', '\r']).map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty()).collect();
    let hm: HashMap<&str, &crate::analisis::LubangA> = holes.iter().map(|h| (h.id.as_str(), h)).collect();
    for (id, iv) in geo {
        let Some(h) = hm.get(id) else { continue };
        let cum = h.cum();
        if cum.len() < 2 {
            continue;
        }
        let p = &h.p;
        for q in iv.iter() {
            let v = match q.v.get(col) {
                None | Some(serde_json::Value::Null) => String::new(),
                Some(serde_json::Value::String(t)) => t.clone(),
                Some(serde_json::Value::Number(x)) => crate::bor::js_angka(x.as_f64().unwrap_or(f64::NAN)),
                Some(x) => x.to_string(),
            }
            .trim()
            .to_uppercase();
            if v.is_empty() || !c.contains(&v) {
                continue;
            }
            let md = (q.f + q.t) / 2.0;
            let mut k = 1;
            while k < cum.len() - 1 && cum[k] < md {
                k += 1;
            }
            let dd = cum[k] - cum[k - 1];
            let t = (md - cum[k - 1]) / if dd != 0.0 { dd } else { 1.0 };
            let x = [0, 1, 2].map(|j| (p[k - 1][j] + (p[k][j] - p[k - 1][j]) * t) / 10.0 + o[j]);
            out.push((x, format!("{} {v}", h.id)));
        }
    }
    out
}

/// `mwP`: p dua sisi uji Mann-Whitney (aproksimasi normal, koreksi ties)
pub fn mw_p(a: &[f64], b: &[f64]) -> f64 {
    let (n1, n2) = (a.len(), b.len());
    if n1 < 3 || n2 < 3 {
        return f64::NAN;
    }
    let mut all: Vec<(f64, u8)> = a.iter().map(|&v| (v, 0)).chain(b.iter().map(|&v| (v, 1))).collect();
    all.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
    let (mut r1, mut tt) = (0.0, 0.0);
    let mut i = 0;
    while i < all.len() {
        let mut j = i;
        while j + 1 < all.len() && all[j + 1].0 == all[i].0 {
            j += 1;
        }
        let tg = (j - i + 1) as f64;
        let rk = (i + j) as f64 / 2.0 + 1.0;
        tt += tg * tg * tg - tg;
        for k in i..=j {
            if all[k].1 == 0 {
                r1 += rk;
            }
        }
        i = j + 1;
    }
    let (n1f, n2f) = (n1 as f64, n2 as f64);
    let nn = n1f + n2f;
    let u1 = r1 - n1f * (n1f + 1.0) / 2.0;
    let mu = n1f * n2f / 2.0;
    let v0 = n1f * n2f / 12.0 * ((nn + 1.0) - tt / (nn * (nn - 1.0)));
    let sd = v0.sqrt();
    let sd = if sd != 0.0 && !sd.is_nan() { sd } else { 1e-9 };
    let z = (u1 - mu).abs() / sd;
    let t = 1.0 / (1.0 + 0.2316419 * z);
    let pd = (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() * (t * (0.319381530 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429)))));
    2.0 * pd
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `stpN`
pub fn stp_n(p: &Stp) -> [f64; 3] {
    st_dirs(p.dd - 90.0, p.dip).2
}

/// `stpAng`
pub fn stp_ang(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot(a, b).abs().min(1.0).acos() * 180.0 / std::f64::consts::PI
}

/// bidang sederhana (E,N,Z, strike, dip, L, H, kategori)
#[derive(Clone, Copy, Debug)]
pub struct Bidang<'a> {
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub strike: f64,
    pub dip: f64,
    pub l: f64,
    pub h: f64,
    pub kat: &'a str,
}

/// `stpSupport`: indeks titik struktur lapangan yang mendukung bidang
pub fn stp_dukung(s: &Bidang, stp: &[Stp], dmax: f64, amax: f64) -> Vec<usize> {
    let (u, d, n) = st_dirs(s.strike, s.dip);
    let mut out = Vec::new();
    for (i, p) in stp.iter().enumerate() {
        if !p.on || p.lin() || p.kat != s.kat {
            continue;
        }
        let v = [p.e - s.e, p.n - s.n, p.z - s.z];
        let (dn, du, dd) = (dot(v, n).abs(), dot(v, u).abs(), dot(v, d).abs());
        if dn <= dmax && du <= s.l / 2.0 + dmax && dd <= s.h / 2.0 + dmax && stp_ang(n, stp_n(p)) <= amax {
            out.push(i);
        }
    }
    out
}

fn fx(v: f64, d: usize) -> String {
    crate::komposit::to_fixed_s(v, d)
}

/// `siRun` (tanpa penggabungan ke daftar struktur): usulan, bidang domain, tabel vein lapangan.
/// `segs` = titik tengah segmen semua lubang aktif (absolut); `az` = azimut strike Analisis (°); `bw` = bin (m).
#[allow(clippy::too_many_arguments)]
pub fn si_run(x: &[Intercept], ce: f64, cn: f64, segs: &[[f64; 3]], az: f64, bw: f64, ps: &ParamSi, lp: &[TitikLog], stp: &[Stp]) -> (Vec<Usul>, Vec<BidangDom>, Vec<VeinDom>) {
    let mut u_: Vec<Usul> = Vec::new();
    let mut by_d: Vec<(String, Vec<&Intercept>)> = Vec::new();
    for q in x {
        match by_d.iter_mut().find(|b| b.0 == q.d) {
            Some(b) => b.1.push(q),
            None => by_d.push((q.d.clone(), vec![q])),
        }
    }
    let r = std::f64::consts::PI / 180.0;
    let ua = [(az * r).sin(), (az * r).cos()];
    let mut planes: Vec<BidangDom> = Vec::new();
    for (d, ii) in &by_d {
        if ii.len() < 15 {
            continue;
        }
        let pl = st_fit(&ii.iter().map(|q| [q.e, q.n, q.z]).collect::<Vec<_>>(), 0.0, 0.0);
        planes.push(BidangDom { dom: d.clone(), e: pl.e, n: pl.n, z: pl.z, strike: pl.strike, dip: pl.dip, l: pl.l, h: pl.h });
        let (_, _, n) = st_dirs(pl.strike, pl.dip);
        let mut cov: HashMap<i64, usize> = HashMap::new();
        for p2 in segs {
            if ((p2[0] - pl.e) * n[0] + (p2[1] - pl.n) * n[1] + (p2[2] - pl.z) * n[2]).abs() > 15.0 {
                continue;
            }
            let s = (p2[0] - ce) * (az * r).sin() + (p2[1] - cn) * (az * r).cos();
            *cov.entry((s / bw).floor() as i64).or_insert(0) += 1;
        }
        let mut bins: HashMap<i64, Vec<&Intercept>> = HashMap::new();
        for q in ii {
            bins.entry((q.s / bw).floor() as i64).or_default().push(q);
        }
        let mut ks: Vec<i64> = bins.keys().copied().collect();
        ks.sort();
        let zr = [ii.iter().map(|q| q.z).fold(f64::INFINITY, f64::min), ii.iter().map(|q| q.z).fold(f64::NEG_INFINITY, f64::max)];
        let medf = |b: &[&Intercept], f: &dyn Fn(&Intercept) -> f64| med(&b.iter().map(|q| f(q)).collect::<Vec<_>>());
        let cv = |k: i64| cov.get(&k).copied().unwrap_or(0);
        let term = |k: i64, dir: i64, u_: &mut Vec<Usul>| {
            let b = &bins[&k];
            let gm = medf(b, &|q| q.gt);
            if b.len() < 3 || gm < ps.cut {
                return;
            }
            let (k1, k2) = (k + dir, k + 2 * dir);
            let lo = |kk: i64| cv(kk) >= 5 && bins.get(&kk).is_none_or(|b| medf(b, &|q| q.gt) < ps.drop * gm);
            if !(lo(k1) && (lo(k2) || cv(k2) == 0)) {
                return;
            }
            let sb = (if dir > 0 { k + 1 } else { k }) as f64 * bw;
            let (em, nm, sm) = (medf(b, &|q| q.e), medf(b, &|q| q.n), medf(b, &|q| q.s));
            u_.push(Usul {
                nm: format!("Ujung {d} ke {} ({}{} m)", dir_n(if dir > 0 { az } else { az + 180.0 }), if sb >= 0.0 { "+" } else { "" }, fx(sb, 0)),
                src: "usul_end",
                e: em + ua[0] * (sb - sm),
                n: nm + ua[1] * (sb - sm),
                z: (zr[0] + zr[1]) / 2.0,
                strike: (pl.strike + 90.0) % 360.0,
                dip: 90.0,
                l: 60.0,
                h: zr[1] - zr[0] + 40.0,
                col: "#7e57c2",
                ev: format!("GT {} lalu turun < {}% padahal ada {} sampel bor", ogf(gm, 2), crate::struktur::js_round(ps.drop * 100.0), cv(k1)),
                ..Default::default()
            });
        };
        let okb: Vec<i64> = ks.iter().copied().filter(|k| bins[k].len() >= 3 && medf(&bins[k], &|q| q.gt) >= ps.cut).collect();
        if !okb.is_empty() {
            term(okb[okb.len() - 1], 1, &mut u_);
            term(okb[0], -1, &mut u_);
        }
        let pr = |e: f64, nn: f64, z: f64| (e - pl.e) * n[0] + (nn - pl.n) * n[1] + (z - pl.z) * n[2];
        let k3: Vec<i64> = ks.iter().copied().filter(|k| bins[k].len() >= 3).collect();
        let w: Vec<(i64, f64, &Vec<&Intercept>)> = k3.iter().map(|k| (*k, medf(&bins[k], &|q| pr(q.e, q.n, q.z)), &bins[k])).collect();
        let wl: Vec<(i64, f64, f64)> = k3
            .iter()
            .map(|k| {
                let (mut lo, mut hi) = (Vec::new(), Vec::new());
                for q in &bins[k] {
                    let a = pr(q.e - q.u[0] * q.l / 20.0, q.n - q.u[1] * q.l / 20.0, q.z - q.u[2] * q.l / 20.0);
                    let b = pr(q.e + q.u[0] * q.l / 20.0, q.n + q.u[1] * q.l / 20.0, q.z + q.u[2] * q.l / 20.0);
                    lo.push(a.min(b));
                    hi.push(a.max(b));
                }
                (*k, med(&lo), med(&hi))
            })
            .collect();
        for i in 0..w.len().saturating_sub(1) {
            if w[i + 1].0 - w[i].0 > 2 {
                continue;
            }
            let dw = w[i + 1].1 - w[i].1;
            let (dwl, dwh) = (wl[i + 1].1 - wl[i].1, wl[i + 1].2 - wl[i].2);
            if dw.abs() < ps.off {
                continue;
            }
            let b: Vec<&Intercept> = w[i].2.iter().chain(w[i + 1].2.iter()).copied().collect();
            let sb = w[i + 1].0 as f64 * bw;
            let sm = medf(&b, &|q| q.s);
            let e = medf(&b, &|q| q.e) + ua[0] * (sb - sm);
            let nn = medf(&b, &|q| q.n) + ua[1] * (sb - sm);
            let hdir = dir_n(((n[0].atan2(n[1]) * 180.0 / std::f64::consts::PI) + if dw > 0.0 { 0.0 } else { 180.0 } + 360.0) % 360.0);
            let hm = |bb: &[&Intercept]| {
                let mut by: Vec<(&str, Vec<f64>)> = Vec::new();
                for q in bb {
                    let rr = pr(q.e, q.n, q.z);
                    match by.iter_mut().find(|x| x.0 == q.id) {
                        Some(x) => x.1.push(rr),
                        None => by.push((q.id.as_str(), vec![rr])),
                    }
                }
                by.into_iter().map(|x| med(&x.1)).collect::<Vec<f64>>()
            };
            let (s1, s2) = (hm(w[i].2), hm(w[i + 1].2));
            let sgm = |v: &[f64]| {
                let m = med(v);
                1.4826 * med(&v.iter().map(|x| (x - m).abs()).collect::<Vec<_>>()) / (v.len() as f64).sqrt()
            };
            let se = hypot2(sgm(&s1), sgm(&s2)).max(0.1);
            let zs = dw.abs() / se;
            let n_ok = s1.len() as f64 >= ps.mb && s2.len() as f64 >= ps.mb;
            let pv = if n_ok { mw_p(&s1, &s2) } else { 1.0 };
            let pass = n_ok && pv <= ps.p && zs >= ps.sg;
            if !pass && !ps.lemah {
                continue;
            }
            let hh = hypot2(n[0], n[1]);
            let hh = if hh != 0.0 { hh } else { 1.0 };
            u_.push(Usul {
                nm: format!("{}Pergeseran {d} {} m ke {hdir} ({}{} m)", if pass { "" } else { "[lemah] " }, fx(dw.abs(), 0), if sb >= 0.0 { "+" } else { "" }, fx(sb, 0)),
                src: "usul_off",
                dom: d.clone(),
                sbv: sb,
                sz: zs,
                lemah: !pass,
                e,
                n: nn,
                z: (zr[0] + zr[1]) / 2.0,
                strike: (pl.strike + 90.0) % 360.0,
                dip: 90.0,
                l: 60.0,
                h: zr[1] - zr[0] + 40.0,
                col: "#26a69a",
                ev: format!("bidang tengah bergeser {} m antar bin {} m · p={} · {} σ", fx(dw.abs(), 1), crate::bor::js_angka(bw), fx(pv, 3), fx(zs, 1)),
                geser: Some(Geser { dw, dw_lo: dwl, dw_hi: dwh, dw_p: dw.abs() / hh, nn: n, zlo: zr[0], zhi: zr[1], ux: dw.signum() * n[0] / hh, uy: dw.signum() * n[1] / hh }),
                ..Default::default()
            });
        }
    }
    // kelompok log sesar
    if !lp.is_empty() {
        let rr = ps.rad;
        let kunci = |p: &[f64; 3]| ((p[0] / rr).floor() as i64, (p[1] / rr).floor() as i64, (p[2] / rr).floor() as i64);
        let mut g: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
        for (i, p) in lp.iter().enumerate() {
            g.entry(kunci(&p.0)).or_default().push(i);
        }
        let mut used = vec![false; lp.len()];
        for i in 0..lp.len() {
            if used[i] {
                continue;
            }
            let mut cl = Vec::new();
            let mut st = vec![i];
            used[i] = true;
            while let Some(j) = st.pop() {
                cl.push(j);
                let p = lp[j].0;
                let (kx, ky, kz) = kunci(&p);
                for a in -1..=1 {
                    for b in -1..=1 {
                        for c in -1..=1 {
                            if let Some(l2) = g.get(&(kx + a, ky + b, kz + c)) {
                                for &m in l2 {
                                    if !used[m] && hypot3(lp[m].0[0] - p[0], lp[m].0[1] - p[1], lp[m].0[2] - p[2]) <= rr {
                                        used[m] = true;
                                        st.push(m);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if (cl.len() as f64) < ps.min {
                continue;
            }
            let pts: Vec<[f64; 3]> = cl.iter().map(|&j| lp[j].0).collect();
            let f = st_fit(&pts, 20.0, 20.0);
            let mut holes: Vec<String> = Vec::new();
            for &j in &cl {
                let h = lp[j].1.split(' ').next().unwrap_or("").to_string();
                if !holes.contains(&h) {
                    holes.push(h);
                }
            }
            if f.w2 < 4.0 || holes.len() < 3 {
                continue;
            }
            let re = regex::Regex::new(r"^-?\d+_-?\d+$").unwrap();
            let hl: Vec<&str> = holes.iter().filter(|h| !re.is_match(h)).take(4).map(|s| s.as_str()).collect();
            u_.push(Usul {
                nm: format!("Sesar dari log ({} titik, ±{} lubang)", pts.len(), holes.len()),
                src: "usul_log",
                e: f.e,
                n: f.n,
                z: f.z,
                strike: f.strike,
                dip: f.dip,
                l: f.l,
                h: f.h,
                plan: Some((f.plan, f.w2)),
                col: "#1565c0",
                ev: format!("kerataan {} · {}", if f.plan < 0.15 { "baik" } else if f.plan < 0.4 { "sedang" } else { "lemah" }, if hl.is_empty() { "log sesar bawaan".to_string() } else { hl.join(", ") }),
                ..Default::default()
            });
        }
    }
    // domain sejajar
    let ndom = |d: &str| by_d.iter().find(|b| b.0 == d).map(|b| b.1.len()).unwrap_or(0);
    for i in 0..planes.len() {
        for j in i + 1..planes.len() {
            let (a, b) = (&planes[i], &planes[j]);
            let na = st_dirs(a.strike, a.dip).2;
            let nb = st_dirs(b.strike, b.dip).2;
            let ang = dot(na, nb).abs().min(1.0).acos() * 180.0 / std::f64::consts::PI;
            if ang > 15.0 {
                continue;
            }
            let sep = (b.e - a.e) * na[0] + (b.n - a.n) * na[1] + (b.z - a.z) * na[2];
            if sep.abs() < 5.0 || sep.abs() > 40.0 {
                continue;
            }
            let (sm, ot) = if ndom(&a.dom) < ndom(&b.dom) { (a, b) } else { (b, a) };
            let dir = dir_n(((na[0].atan2(na[1]) * 180.0 / std::f64::consts::PI) + if sep > 0.0 { 0.0 } else { 180.0 } + 360.0) % 360.0);
            u_.push(Usul {
                nm: format!("Struktur paralel {} ↔ {} ({} m ke {dir})", ot.dom, sm.dom, fx(sep.abs(), 0)),
                src: "usul_par",
                e: sm.e,
                n: sm.n,
                z: sm.z,
                strike: sm.strike,
                dip: sm.dip,
                l: sm.l + 20.0,
                h: sm.h + 20.0,
                col: "#43a047",
                ev: format!("bidang domain sejajar (beda {}°), jarak {} m", fx(ang, 0), fx(sep.abs(), 1)),
                ..Default::default()
            });
        }
    }
    // batasi usulan pergeseran per domain
    {
        let mut doms: Vec<String> = Vec::new();
        for u in &u_ {
            if u.src == "usul_off" && !doms.contains(&u.dom) {
                doms.push(u.dom.clone());
            }
        }
        for dm in doms {
            let mut arr: Vec<usize> = (0..u_.len()).filter(|&i| u_[i].src == "usul_off" && u_[i].dom == dm).collect();
            arr.sort_by(|&a, &b| u_[b].sz.partial_cmp(&u_[a].sz).unwrap_or(std::cmp::Ordering::Equal));
            let mut keep: Vec<usize> = Vec::new();
            for i in arr {
                if keep.len() as f64 >= ps.cap {
                    break;
                }
                if keep.iter().any(|&k| (u_[k].sbv - u_[i].sbv).abs() <= bw * 1.5) {
                    continue;
                }
                keep.push(i);
            }
            let mut j = 0;
            u_.retain(|u| {
                let ok = !(u.src == "usul_off" && u.dom == dm) || keep.contains(&j);
                j += 1;
                ok
            });
        }
    }
    let siv = si_stp(&mut u_, ps.rad, &planes, stp);
    for u in u_.iter_mut() {
        u.key = format!("{}|{}|{}|{}", u.src, crate::bor::js_angka(crate::struktur::js_round(u.e / 25.0)), crate::bor::js_angka(crate::struktur::js_round(u.n / 25.0)), crate::bor::js_angka(crate::struktur::js_round(u.z / 25.0)));
        u.strike = crate::komposit::to_fixed(u.strike, 1);
        u.dip = crate::komposit::to_fixed(u.dip, 1);
        u.l = crate::komposit::to_fixed(u.l, 1);
        u.h = crate::komposit::to_fixed(u.h, 1);
    }
    (u_, planes, siv)
}

/// `siStp`: usulan dari pengukuran sesar & vein lapangan; tambahan bukti dukungan pengukuran
fn si_stp(u_: &mut Vec<Usul>, rr: f64, planes: &[BidangDom], stp: &[Stp]) -> Vec<VeinDom> {
    let flt = regex::Regex::new(r"(?i)sesar|shear|breksi sesar|fault").unwrap();
    let f: Vec<usize> = (0..stp.len()).filter(|&i| stp[i].on && !stp[i].lin() && stp[i].kat == "geologi" && flt.is_match(&stp[i].jenis)).collect();
    let mut used = vec![false; stp.len()];
    let r0 = rr.max(30.0);
    for &pi in &f {
        if used[pi] {
            continue;
        }
        let p = &stp[pi];
        let mut cl = vec![pi];
        used[pi] = true;
        let mut k = 0;
        while k < cl.len() {
            let c = &stp[cl[k]];
            for &qi in &f {
                let q = &stp[qi];
                if !used[qi] && hypot3(q.e - c.e, q.n - c.n, q.z - c.z) <= r0 && stp_ang(stp_n(p), stp_n(q)) <= 20.0 {
                    used[qi] = true;
                    cl.push(qi);
                }
            }
            k += 1;
        }
        let n0 = stp_n(p);
        let (mut nx, mut ny, mut nz) = (0.0, 0.0, 0.0);
        for &qi in &cl {
            let mut m = stp_n(&stp[qi]);
            if dot(m, n0) < 0.0 {
                m = m.map(|v| -v);
            }
            nx += m[0];
            ny += m[1];
            nz += m[2];
        }
        let nl = hypot3(nx, ny, nz);
        nx /= nl;
        ny /= nl;
        nz /= nl;
        if nz < 0.0 {
            nx = -nx;
            ny = -ny;
            nz = -nz;
        }
        let dip = nz.min(1.0).acos() * 180.0 / std::f64::consts::PI;
        let dd = (nx.atan2(ny) * 180.0 / std::f64::consts::PI + 360.0) % 360.0;
        let nc = cl.len() as f64;
        let e = cl.iter().map(|&i| stp[i].e).sum::<f64>() / nc;
        let nn = cl.iter().map(|&i| stp[i].n).sum::<f64>() / nc;
        let z = cl.iter().map(|&i| stp[i].z).sum::<f64>() / nc;
        let spr = cl.iter().map(|&i| hypot2(stp[i].e - e, stp[i].n - nn)).fold(0.0, f64::max);
        u_.push(Usul {
            nm: if cl.len() > 1 { format!("Sesar terukur ({} pengukuran)", cl.len()) } else { format!("Sesar terukur {}", p.nm) },
            src: "usul_stp",
            kat: Some("geologi"),
            e,
            n: nn,
            z: z - 30.0,
            strike: (dd + 270.0) % 360.0,
            dip,
            l: (2.0 * spr + 40.0).max(60.0),
            h: 80.0,
            col: "#d32f2f",
            ev: format!("pengukuran lapangan: {}{}", cl.iter().take(5).map(|&i| format!("{} {}", stp[i].nm, stp[i].fmt())).collect::<Vec<_>>().join(", "), if cl.len() > 5 { ", …" } else { "" }),
            ..Default::default()
        });
    }
    let v: Vec<usize> = (0..stp.len()).filter(|&i| stp[i].on && !stp[i].lin() && stp[i].kat == "vein").collect();
    let siv: Vec<VeinDom> = v
        .iter()
        .map(|&i| {
            let p = &stp[i];
            let mut best: Option<VeinDom> = None;
            for pl in planes {
                let n = st_dirs(pl.strike, pl.dip).2;
                let dn = ((p.e - pl.e) * n[0] + (p.n - pl.n) * n[1] + (p.z - pl.z) * n[2]).abs();
                if best.as_ref().is_none_or(|b| dn < b.dn) {
                    best = Some(VeinDom { stp: i, dom: Some(pl.dom.clone()), dn, ang: stp_ang(n, stp_n(p)) });
                }
            }
            best.unwrap_or(VeinDom { stp: i, dom: None, dn: f64::NAN, ang: f64::NAN })
        })
        .collect();
    let far: Vec<usize> = (0..siv.len()).filter(|&k| siv[k].dom.is_none() || siv[k].dn > 30.0).collect();
    let mut used_v = vec![false; siv.len()];
    for &k in &far {
        if used_v[k] {
            continue;
        }
        let r = &siv[k];
        let p = &stp[r.stp];
        let cl: Vec<usize> = far.iter().copied().filter(|&o| !used_v[o] && hypot2(stp[siv[o].stp].e - p.e, stp[siv[o].stp].n - p.n) <= 40.0 && stp_ang(stp_n(&stp[siv[o].stp]), stp_n(p)) <= 25.0).collect();
        for &o in &cl {
            used_v[o] = true;
        }
        u_.push(Usul {
            nm: format!("Vein terukur di luar domain{}", if cl.len() > 1 { format!(" ({} titik)", cl.len()) } else { format!(" {}", p.nm) }),
            src: "usul_vein",
            kat: Some("vein"),
            e: p.e,
            n: p.n,
            z: p.z - 20.0,
            strike: (p.dd + 270.0) % 360.0,
            dip: p.dip,
            l: 50.0,
            h: 50.0,
            col: "#f9a825",
            ev: format!(
                "singkapan {} · domain terdekat {}",
                cl.iter()
                    .take(4)
                    .map(|&o| {
                        let q = &stp[siv[o].stp];
                        format!("{} {}{}", q.nm, q.fmt(), q.tebal.map(|t| format!(" tebal {} m", crate::bor::js_angka(t))).unwrap_or_default())
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
                match &r.dom {
                    Some(d) => format!("{d} {} m", fx(r.dn, 0)),
                    None => "tidak ada".into(),
                }
            ),
            ..Default::default()
        });
    }
    for u in u_.iter_mut() {
        if u.src == "usul_stp" || u.src == "usul_vein" {
            continue;
        }
        let kat = u.kat.unwrap_or(if u.src == "usul_par" { "vein" } else { "geologi" });
        let b = Bidang { e: u.e, n: u.n, z: u.z, strike: u.strike, dip: u.dip, l: u.l, h: u.h, kat };
        let sp = stp_dukung(&b, stp, 25.0, 25.0);
        if !sp.is_empty() {
            u.ev = format!("{} · didukung {} pengukuran lapangan ({})", u.ev, sp.len(), sp.iter().take(3).map(|&i| stp[i].nm.clone()).collect::<Vec<_>>().join(", "));
        }
    }
    siv
}

/// `siRel`: (n dekat, GT median dekat, GT median jauh, p Mann-Whitney) untuk satu bidang
pub fn si_rel(b: &Bidang, x: &[Intercept], dn: f64) -> (usize, f64, f64, f64) {
    let (u, d, n) = st_dirs(b.strike, b.dip);
    let (mut near, mut far) = (Vec::new(), Vec::new());
    for q in x {
        let v = [q.e - b.e, q.n - b.n, q.z - b.z];
        let (a, bb, w) = (dot(v, u), dot(v, d), dot(v, n).abs());
        let inside = a.abs() <= b.l / 2.0 + dn && bb.abs() <= b.h / 2.0 + dn;
        if inside && w <= dn {
            near.push(q.gt);
        } else if !inside || w > 2.0 * dn {
            far.push(q.gt);
        }
    }
    (near.len(), med(&near), med(&far), mw_p(&near, &far))
}
