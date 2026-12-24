//! Peta level (HTML `ptCompute`, `ptMid`, `ptCls`): interpolasi kadar anisotropik (IDW, 16 tetangga) di irisan
//! horizontal RL ± tebal, arsir alterasi dominan, titik tembus lubang bor, garis tengah domain.
use crate::analisis::{Icp, LubangA};
use std::collections::HashMap;

/// `PTC`: warna 5 kelas kadar
pub const PTC: [u32; 5] = [0x5c6bc0, 0xffd54f, 0xff9800, 0xe53935, 0xc2185b];
/// warna arsir alterasi (`ACOL`)
pub const ACOL: [u32; 8] = [0x1b5e20, 0x4a148c, 0x004d40, 0x3e2723, 0x0d47a1, 0x880e4f, 0x33691e, 0x263238];

#[derive(Clone, Debug, PartialEq)]
pub struct ParamPt {
    pub rl: f64,
    pub t: f64,
    /// "anom" | "dom"
    pub mode: String,
    pub rat: f64,
    /// arah anisotropi (°); None = strike tab Belum teruji
    pub az: Option<f64>,
    pub rng: f64,
    pub mask: f64,
    /// kolom alterasi ("" = tanpa)
    pub alt: String,
    /// dominan minimum (%)
    pub amin: f64,
    pub res: f64,
}

impl Default for ParamPt {
    fn default() -> Self {
        ParamPt { rl: f64::NAN, t: 5.0, mode: "anom".into(), rat: 4.0, az: None, rng: 40.0, mask: 25.0, alt: String::new(), amin: 50.0, res: 1.5 }
    }
}

/// `ptCls`: 4 batas kelas (urut); selain itu bawaan 0,4 / 0,5 / 1 / 3
pub fn kelas(s: &str) -> [f64; 4] {
    let mut c: Vec<f64> = s.split([';', ',', ' ', '\t', '\n']).filter(|x| !x.is_empty()).map(crate::saring::js_angka).filter(|v| v.is_finite()).collect();
    c.sort_by(|a, b| a.total_cmp(b));
    if c.len() == 4 { [c[0], c[1], c[2], c[3]] } else { [0.4, 0.5, 1.0, 3.0] }
}

pub fn kelas_i(v: f64, c: &[f64; 4]) -> usize {
    if v < c[0] {
        0
    } else if v < c[1] {
        1
    } else if v < c[2] {
        2
    } else if v < c[3] {
        3
    } else {
        4
    }
}

#[derive(Clone, Debug)]
pub struct SampelPt {
    pub e: f64,
    pub n: f64,
    pub au: f64,
    pub dom: Option<String>,
    pub alt: Option<String>,
    pub src: String,
    pub id: String,
}

/// titik tembus lubang: k = "x" (menembus RL) | "end" (berakhir di irisan)
#[derive(Clone, Debug)]
pub struct TembusPt {
    pub id: String,
    pub src: String,
    pub e: f64,
    pub n: f64,
    pub k: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct HasilPt {
    pub kosong: bool,
    pub rl: f64,
    pub t: f64,
    pub mode: String,
    pub rat: f64,
    pub az: f64,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub res: f64,
    pub nx: usize,
    pub ny: usize,
    /// kadar interpolasi (f32 seperti `Float32Array`), baris j = N naik
    pub v: Vec<f32>,
    /// indeks kategori alterasi dominan (ke `cats`)
    pub a: Vec<Option<u16>>,
    /// kategori alterasi urut jumlah sel terbanyak
    pub cats: Vec<String>,
    pub s: Vec<SampelPt>,
    pub h: Vec<TembusPt>,
    pub n: usize,
}

fn or(v: f64, d: f64) -> f64 {
    if v != 0.0 && !v.is_nan() { v } else { d }
}

fn js_teks(v: &serde_json::Value) -> String {
    crate::ekspor::js_str(v)
}

/// `ptCompute` (tanpa potongan wireframe / kontur / plan; itu disusun pemanggil).
/// `ut_az` = strike tab Belum teruji (`ustk`), `ic` = intercept domain per lubang (mode "dom"),
/// `geo` = interval geologi aktif per lubang (kolom alterasi).
pub fn hitung_pt(holes: &[LubangA], ic: &HashMap<&str, &Vec<Icp>>, geo: &HashMap<&str, &Vec<crate::model::Iv>>, p: &ParamPt, ut_az: f64, o: [f64; 3]) -> HasilPt {
    let rl = p.rl;
    let t = 0.1f64.max(or(p.t, 5.0));
    let rat = 1f64.max(or(p.rat, 1.0));
    let rng = 2f64.max(or(p.rng, 40.0));
    let mask = 1f64.max(or(p.mask, 25.0));
    let amin = or(p.amin, 50.0) / 100.0;
    let dom_mode = p.mode == "dom";
    let azd = (p.az.filter(|v| v.is_finite()).unwrap_or(or(ut_az, 0.0)) % 360.0 + 360.0) % 360.0;
    let az = azd * std::f64::consts::PI / 180.0;
    let u = [az.sin(), az.cos()];
    let w = [az.cos(), -az.sin()];
    let mut s: Vec<SampelPt> = Vec::new();
    let mut hh: Vec<TembusPt> = Vec::new();
    for h in holes {
        let pp = &h.p;
        let n = pp.len();
        if n == 0 {
            continue;
        }
        let cum = h.cum();
        let icl = if dom_mode { ic.get(h.id.as_str()) } else { None };
        let ivl = if p.alt.is_empty() { None } else { geo.get(h.id.as_str()) };
        let mut pr = false;
        for i in 0..n.saturating_sub(1) {
            let za = pp[i][2] / 10.0 + o[2];
            let zb = pp[i + 1][2] / 10.0 + o[2];
            if za != zb && (za - rl) * (zb - rl) <= 0.0 && !pr {
                let f = (rl - za) / (zb - za);
                hh.push(TembusPt { id: h.id.clone(), src: h.src.clone(), e: (pp[i][0] + (pp[i + 1][0] - pp[i][0]) * f) / 10.0 + o[0], n: (pp[i][1] + (pp[i + 1][1] - pp[i][1]) * f) / 10.0 + o[1], k: "x" });
                pr = true;
            }
            let zm = (za + zb) / 2.0;
            if (zm - rl).abs() > t {
                continue;
            }
            let md = (cum[i] + cum[i + 1]) / 2.0;
            let mut dom = None;
            if let Some(l) = icl {
                for q in l.iter() {
                    if q.f <= md && md < q.t {
                        dom = Some(q.d.clone());
                        break;
                    }
                }
            }
            let mut alt = None;
            if let Some(l) = ivl {
                for q in l.iter() {
                    if q.f <= md && md < q.t {
                        let v = q.v.get(&p.alt).map(js_teks).unwrap_or_default().trim().to_string();
                        alt = if !v.is_empty() && v != "0" && v != "-" { Some(v) } else { None };
                        break;
                    }
                }
            }
            let au = h.v.get(i).copied().filter(|v| !v.is_nan() && *v != 0.0).unwrap_or(0.0);
            s.push(SampelPt { e: (pp[i][0] + pp[i + 1][0]) / 20.0 + o[0], n: (pp[i][1] + pp[i + 1][1]) / 20.0 + o[1], au, dom, alt, src: h.src.clone(), id: h.id.clone() });
        }
        if !pr {
            let ze = pp[n - 1][2] / 10.0 + o[2];
            if (ze - rl).abs() <= t {
                hh.push(TembusPt { id: h.id.clone(), src: h.src.clone(), e: pp[n - 1][0] / 10.0 + o[0], n: pp[n - 1][1] / 10.0 + o[1], k: "end" });
            }
        }
    }
    if s.is_empty() && hh.is_empty() {
        return HasilPt { kosong: true, rl, t, ..Default::default() };
    }
    let (mut es, mut ns): (Vec<f64>, Vec<f64>) = if !s.is_empty() { (s.iter().map(|q| q.e).collect(), s.iter().map(|q| q.n).collect()) } else { (hh.iter().map(|q| q.e).collect(), hh.iter().map(|q| q.n).collect()) };
    es.sort_by(|a, b| a.total_cmp(b));
    ns.sort_by(|a, b| a.total_cmp(b));
    let pq = |a: &[f64], f: f64| a[((f * a.len() as f64).floor().max(0.0) as usize).min(a.len() - 1)];
    let (x0, x1, y0, y1) = (pq(&es, 0.005) - 40.0, pq(&es, 0.995) + 40.0, pq(&ns, 0.005) - 40.0, pq(&ns, 0.995) + 40.0);
    let mut res = 0.5f64.max(or(p.res, 1.5));
    while (x1 - x0) / res * (y1 - y0) / res > 250000.0 {
        res *= 1.25;
    }
    let nx = ((x1 - x0) / res).ceil() as usize;
    let ny = ((y1 - y0) / res).ceil() as usize;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let tr = |e: f64, n: f64| [(e - cx) * u[0] + (n - cy) * u[1], ((e - cx) * w[0] + (n - cy) * w[1]) * rat];
    let g: Vec<&SampelPt> = if dom_mode { s.iter().filter(|q| q.dom.is_some()).collect() } else { s.iter().collect() };
    let mut aus: Vec<f64> = g.iter().map(|q| q.au).collect();
    aus.sort_by(|a, b| a.total_cmp(b));
    let cap = if aus.is_empty() { 0.0 } else { pq(&aus, 0.995) };
    let bs = rng / 2.0;
    let tp: Vec<[f64; 2]> = g.iter().map(|q| tr(q.e, q.n)).collect();
    let mut b2: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, q) in tp.iter().enumerate() {
        b2.entry(((q[0] / bs).floor() as i64, (q[1] / bs).floor() as i64)).or_default().push(i);
    }
    let mut v = vec![f32::NAN; nx * ny];
    let mut a: Vec<Option<String>> = vec![None; nx * ny];
    let mut cnt: Vec<(String, usize)> = Vec::new();
    let (r2, m2) = (rng * rng, mask * mask);
    let nb = (rng / bs).ceil() as i64;
    let mut nn: Vec<(f64, usize)> = Vec::with_capacity(16);
    for j in 0..ny {
        for i in 0..nx {
            let e = x0 + (i as f64 + 0.5) * res;
            let n = y0 + (j as f64 + 0.5) * res;
            let q = tr(e, n);
            let (gx, gy) = ((q[0] / bs).floor() as i64, (q[1] / bs).floor() as i64);
            nn.clear();
            for da in -nb..=nb {
                for db in -nb..=nb {
                    let Some(l2) = b2.get(&(gx + da, gy + db)) else { continue };
                    for &k in l2 {
                        let d2 = (tp[k][0] - q[0]).powi(2) + (tp[k][1] - q[1]).powi(2);
                        if d2 > r2 {
                            continue;
                        }
                        if nn.len() < 16 {
                            nn.push((d2, k));
                            if nn.len() == 16 {
                                nn.sort_by(|p, q| q.0.total_cmp(&p.0));
                            }
                        } else if d2 < nn[0].0 {
                            nn[0] = (d2, k);
                            nn.sort_by(|p, q| q.0.total_cmp(&p.0));
                        }
                    }
                }
            }
            if nn.is_empty() {
                continue;
            }
            let dmin = nn.iter().map(|z| z.0).fold(f64::INFINITY, f64::min);
            if dmin > m2 {
                continue;
            }
            let (mut sw, mut sv, mut aw) = (0.0, 0.0, 0.0);
            let mut ac: Vec<(&str, f64)> = Vec::new();
            for &(d2, k) in &nn {
                let wt = 1.0 / (d2 + 0.25);
                sw += wt;
                let au = g[k].au;
                sv += wt * au.min(if cap != 0.0 && !cap.is_nan() { cap } else { au });
                if let Some(al) = &g[k].alt {
                    match ac.iter_mut().find(|x| x.0 == al) {
                        Some(x) => x.1 += wt,
                        None => ac.push((al, wt)),
                    }
                    aw += wt;
                }
            }
            v[j * nx + i] = (sv / sw) as f32;
            if aw != 0.0 {
                let (mut bc, mut bv) = (None, 0.0);
                for (c, x) in &ac {
                    if *x > bv {
                        bv = *x;
                        bc = Some(*c);
                    }
                }
                if let Some(c) = bc {
                    if bv / sw >= amin {
                        a[j * nx + i] = Some(c.to_string());
                        match cnt.iter_mut().find(|x| x.0 == c) {
                            Some(x) => x.1 += 1,
                            None => cnt.push((c.to_string(), 1)),
                        }
                    }
                }
            }
        }
    }
    cnt.sort_by(|a, b| b.1.cmp(&a.1));
    let cats: Vec<String> = cnt.into_iter().map(|x| x.0).collect();
    let ai: Vec<Option<u16>> = a.into_iter().map(|x| x.and_then(|c| cats.iter().position(|k| *k == c).map(|i| i as u16))).collect();
    let n = g.len();
    HasilPt { kosong: false, rl, t, mode: p.mode.clone(), rat, az: crate::komposit::to_fixed(azd, 1), x0, y0, x1, y1, res, nx, ny, v, a: ai, cats, s, h: hh, n }
}

/// garis tengah satu domain (`ptMid`)
#[derive(Clone, Debug)]
pub struct GarisTengah {
    pub nm: String,
    pub gaya: usize,
    pub pts: Vec<[f64; 2]>,
    pub len: f64,
}

/// `ptMid`: potongan per nama → komponen terhubung → garis tengah sepanjang sumbu utama (80 bin)
pub fn garis_tengah(cuts: &[([f64; 2], [f64; 2], usize)], nama: &dyn Fn(usize) -> String) -> Vec<GarisTengah> {
    let mut by: Vec<(String, usize, Vec<usize>)> = Vec::new();
    for (i, c) in cuts.iter().enumerate() {
        let nm = nama(c.2);
        match by.iter_mut().find(|b| b.0 == nm) {
            Some(b) => b.2.push(i),
            None => by.push((nm, c.2, vec![i])),
        }
    }
    let key = |p: [f64; 2]| ((p[0] * 200.0).round() as i64, (p[1] * 200.0).round() as i64);
    let mut out = Vec::new();
    for (nm, gy, seg) in by {
        let mut adj: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (i, &s) in seg.iter().enumerate() {
            for p in [cuts[s].0, cuts[s].1] {
                adj.entry(key(p)).or_default().push(i);
            }
        }
        let mut seen = vec![false; seg.len()];
        for i in 0..seg.len() {
            if seen[i] {
                continue;
            }
            let mut comp = Vec::new();
            let mut st = vec![i];
            seen[i] = true;
            while let Some(j) = st.pop() {
                comp.push(j);
                for p in [cuts[seg[j]].0, cuts[seg[j]].1] {
                    for &n in &adj[&key(p)] {
                        if !seen[n] {
                            seen[n] = true;
                            st.push(n);
                        }
                    }
                }
            }
            let mut pp: Vec<[f64; 2]> = Vec::new();
            for &j in &comp {
                let (a, b) = (cuts[seg[j]].0, cuts[seg[j]].1);
                let l2 = crate::analisis::hypot2(b[0] - a[0], b[1] - a[1]);
                let n = 1f64.max(l2.ceil()) as usize;
                for k in 0..=n {
                    let f = k as f64 / n as f64;
                    pp.push([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]);
                }
            }
            let nf = pp.len() as f64;
            let (mx, my) = (pp.iter().map(|p| p[0]).sum::<f64>() / nf, pp.iter().map(|p| p[1]).sum::<f64>() / nf);
            let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
            for p in &pp {
                let (dx, dy) = (p[0] - mx, p[1] - my);
                sxx += dx * dx;
                syy += dy * dy;
                sxy += dx * dy;
            }
            let th = 0.5 * (2.0 * sxy).atan2(sxx - syy);
            let ax = [th.cos(), th.sin()];
            let bx = [-ax[1], ax[0]];
            let aa: Vec<[f64; 2]> = pp.iter().map(|p| [(p[0] - mx) * ax[0] + (p[1] - my) * ax[1], (p[0] - mx) * bx[0] + (p[1] - my) * bx[1]]).collect();
            let a0 = aa.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min);
            let a1 = aa.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max);
            let bw = 1f64.max((a1 - a0) / 80.0);
            let nb = ((a1 - a0) / bw).ceil() as usize + 1;
            let (mut lo, mut hi) = (vec![f64::INFINITY; nb], vec![f64::NEG_INFINITY; nb]);
            for q in &aa {
                let k = (((q[0] - a0) / bw).floor() as usize).min(nb - 1);
                lo[k] = lo[k].min(q[1]);
                hi[k] = hi[k].max(q[1]);
            }
            let mut pts = Vec::new();
            for k in 0..nb {
                if lo[k] == f64::INFINITY {
                    continue;
                }
                let a = a0 + (k as f64 + 0.5) * bw;
                let b = (lo[k] + hi[k]) / 2.0;
                pts.push([mx + ax[0] * a + bx[0] * b, my + ax[1] * a + bx[1] * b]);
            }
            if pts.len() == 1 {
                pts.push([pts[0][0] + ax[0] * 0.5, pts[0][1] + ax[1] * 0.5]);
            }
            if !pts.is_empty() {
                out.push(GarisTengah { nm: nm.clone(), gaya: gy, pts, len: a1 - a0 });
            }
        }
    }
    out
}
