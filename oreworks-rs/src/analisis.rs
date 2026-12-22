//! Analisis (HTML `ogCalc`, `anIcp`, `anRun`, `wfInside`): intercept domain wireframe / kolom geologi sepanjang
//! lubang, geometri bijih per intercept (tebal sebenarnya, GT, jarak sepanjang strike), zona gabungan
//! (pertemuan vein) dan ringkasan per domain.
use std::collections::HashMap;

/// Lubang untuk analisis: titik lintasan dalam desimeter relatif origin (seperti `h.p` HTML),
/// nilai unsur aktif per segmen (`UEV`).
#[derive(Clone, Debug)]
pub struct LubangA {
    pub id: String,
    pub src: String,
    pub p: Vec<[f64; 3]>,
    pub v: Vec<f64>,
}

impl LubangA {
    /// dari model: `p` meter relatif → desimeter
    pub fn dari(h: &crate::model::Lubang, v: Vec<f64>) -> LubangA {
        LubangA { id: h.id.clone(), src: h.src.clone(), p: h.p.iter().map(|q| q.map(|x| x * 10.0)).collect(), v }
    }
    /// `cumP`
    pub fn cum(&self) -> Vec<f64> {
        let mut c = vec![0.0];
        for w in self.p.windows(2) {
            let d = hypot3(w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]) / 10.0;
            c.push(c[c.len() - 1] + d);
        }
        c
    }
}

pub use crate::bor::{hypot2, hypot3};

/// Wireframe domain (verteks absolut) + indeks grid (`wfIndex`).
pub struct WfDom {
    pub dom: String,
    pub v: Vec<f64>,
    pub t: Vec<u32>,
    ix: Option<Ix>,
}

struct Ix {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    cs: f64,
    nx: i64,
    g: HashMap<i64, Vec<usize>>,
}

impl WfDom {
    pub fn baru(dom: String, v: Vec<f64>, t: Vec<u32>) -> WfDom {
        let mut w = WfDom { dom, v, t, ix: None };
        w.ix = Some(w.indeks());
        w
    }
    fn indeks(&self) -> Ix {
        let (v, t) = (&self.v, &self.t);
        let (mut x0, mut y0, mut x1, mut y1) = (1e18f64, 1e18f64, -1e18f64, -1e18f64);
        for i in (0..v.len()).step_by(3) {
            x0 = x0.min(v[i]);
            x1 = x1.max(v[i]);
            y0 = y0.min(v[i + 1]);
            y1 = y1.max(v[i + 1]);
        }
        let cs = (((x1 - x0) * (y1 - y0) / ((t.len() / 3) as f64).max(1.0)).sqrt() * 2.0).max(2.0);
        let nx = ((x1 - x0) / cs).ceil() as i64 + 1;
        let mut g: HashMap<i64, Vec<usize>> = HashMap::new();
        for k in (0..t.len()).step_by(3) {
            let (a, b, c) = (t[k] as usize * 3, t[k + 1] as usize * 3, t[k + 2] as usize * 3);
            let i0 = ((v[a].min(v[b]).min(v[c]) - x0) / cs).floor() as i64;
            let i1 = ((v[a].max(v[b]).max(v[c]) - x0) / cs).floor() as i64;
            let j0 = ((v[a + 1].min(v[b + 1]).min(v[c + 1]) - y0) / cs).floor() as i64;
            let j1 = ((v[a + 1].max(v[b + 1]).max(v[c + 1]) - y0) / cs).floor() as i64;
            for i in i0..=i1 {
                for j in j0..=j1 {
                    g.entry(j * nx + i).or_default().push(k);
                }
            }
        }
        Ix { x0, y0, x1, y1, cs, nx, g }
    }
    /// `wfInside`: jumlah segitiga di atas titik ganjil
    pub fn di_dalam(&self, e: f64, n: f64, z: f64) -> bool {
        let ix = self.ix.as_ref().unwrap();
        if e < ix.x0 || e > ix.x1 || n < ix.y0 || n > ix.y1 {
            return false;
        }
        let k = ((n - ix.y0) / ix.cs).floor() as i64 * ix.nx + ((e - ix.x0) / ix.cs).floor() as i64;
        let Some(l) = ix.g.get(&k) else { return false };
        let (v, t) = (&self.v, &self.t);
        let mut c = 0;
        for &q in l {
            let (a, b, cc) = (t[q] as usize * 3, t[q + 1] as usize * 3, t[q + 2] as usize * 3);
            let det = (v[b + 1] - v[cc + 1]) * (v[a] - v[cc]) + (v[cc] - v[b]) * (v[a + 1] - v[cc + 1]);
            if det.abs() < 1e-12 {
                continue;
            }
            let l1 = ((v[b + 1] - v[cc + 1]) * (e - v[cc]) + (v[cc] - v[b]) * (n - v[cc + 1])) / det;
            let l2 = ((v[cc + 1] - v[a + 1]) * (e - v[cc]) + (v[a] - v[cc]) * (n - v[cc + 1])) / det;
            let l3 = 1.0 - l1 - l2;
            if l1 < 0.0 || l2 < 0.0 || l3 < 0.0 {
                continue;
            }
            if l1 * v[a + 2] + l2 * v[b + 2] + l3 * v[cc + 2] > z {
                c += 1;
            }
        }
        c & 1 == 1
    }
}

/// Satu intercept domain sepanjang lubang (`{d, f, t}`).
#[derive(Clone, Debug, PartialEq)]
pub struct Icp {
    pub d: String,
    pub f: f64,
    pub t: f64,
}

/// `anIcp0` sumber "wf": sampel tiap ≤ 1 m sepanjang lubang, di dalam wireframe = intercept.
/// Urutan keluaran = urutan lubang (seperti `Map` HTML).
pub fn icp_wf(holes: &[LubangA], wf: &[WfDom], origin: [f64; 3]) -> Vec<(String, Vec<Icp>)> {
    let mut out: Vec<(String, Vec<Icp>)> = Vec::new();
    if wf.is_empty() {
        return out;
    }
    for h in holes {
        let p = &h.p;
        let cum = h.cum();
        let mut l: Vec<Icp> = Vec::new();
        for m in wf {
            let mut st: Option<(f64, f64)> = None;
            let nseg = p.len().saturating_sub(1);
            for i in 0..nseg {
                let l0 = cum[i + 1] - cum[i];
                let ns = (l0 / 1.0).ceil().max(1.0) as usize;
                for s in 0..ns {
                    let t = (s as f64 + 0.5) / ns as f64;
                    let e = (p[i][0] + (p[i + 1][0] - p[i][0]) * t) / 10.0 + origin[0];
                    let n = (p[i][1] + (p[i + 1][1] - p[i][1]) * t) / 10.0 + origin[1];
                    let z = (p[i][2] + (p[i + 1][2] - p[i][2]) * t) / 10.0 + origin[2];
                    let f = cum[i] + l0 * s as f64 / ns as f64;
                    let g = cum[i] + l0 * (s + 1) as f64 / ns as f64;
                    if m.di_dalam(e, n, z) {
                        match st.as_mut() {
                            Some(x) => x.1 = g,
                            None => st = Some((f, g)),
                        }
                    } else if let Some((a, b)) = st.take() {
                        l.push(Icp { d: m.dom.clone(), f: a, t: b });
                    }
                }
            }
            if let Some((a, b)) = st {
                l.push(Icp { d: m.dom.clone(), f: a, t: b });
            }
        }
        if !l.is_empty() {
            out.push((h.id.clone(), l));
        }
    }
    out
}

/// Interval geologi satu lubang: (from, to, nilai kolom)
pub type GeoIv = Vec<(f64, f64, String)>;

/// `anIcp` bagian kolom geologi: lubang yang kolomnya terisi memakai domain logging (menggantikan sumber lain);
/// interval berurutan bernilai sama (celah ≤ 0,5 m) digabung. Mengembalikan jumlah lubang.
pub fn icp_geo(out: &mut Vec<(String, Vec<Icp>)>, ada: &dyn Fn(&str) -> bool, geo: &[(String, GeoIv)], abaikan: &str) -> usize {
    let ig: std::collections::HashSet<String> = abaikan.split([';', ',']).map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty()).collect();
    let mut n = 0;
    for (id, iv) in geo {
        if !ada(id) {
            continue;
        }
        let mut l: Vec<Icp> = Vec::new();
        let mut cur: Option<usize> = None;
        for (f, t, v) in iv {
            let v = v.trim();
            if v.is_empty() || ig.contains(&v.to_uppercase()) {
                cur = None;
                continue;
            }
            match cur {
                Some(c) if l[c].d == v && f - l[c].t <= 0.5 => l[c].t = l[c].t.max(*t),
                _ => {
                    l.push(Icp { d: v.to_string(), f: *f, t: *t });
                    cur = Some(l.len() - 1);
                }
            }
        }
        if !l.is_empty() {
            match out.iter_mut().find(|x| &x.0 == id) {
                Some(x) => x.1 = l,
                None => out.push((id.clone(), l)),
            }
            n += 1;
        }
    }
    n
}

/// Satu intercept hasil `ogCalc` (`OG.X`).
#[derive(Clone, Debug)]
pub struct Intercept {
    pub id: String,
    pub d: String,
    pub f: f64,
    pub t: f64,
    pub l: f64,
    pub au: f64,
    pub src: String,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub u: [f64; 3],
    /// tebal sebenarnya
    pub tt: f64,
    pub gt: f64,
    /// jarak sepanjang strike dari pusat
    pub s: f64,
}

/// Zona gabungan intercept sepanjang lubang (`OG.zones`, pertemuan vein).
#[derive(Clone, Debug)]
pub struct Zona {
    pub id: String,
    pub f: f64,
    pub t: f64,
    pub nd: usize,
    pub doms: String,
    pub gt: f64,
    pub l: f64,
    pub au: f64,
}

#[derive(Clone, Debug, Default)]
pub struct HasilOg {
    pub x: Vec<Intercept>,
    pub zones: Vec<Zona>,
    /// domain urut jumlah intercept terbanyak
    pub doms: Vec<String>,
    pub ce: f64,
    pub cn: f64,
}

fn tertimbang(h: &LubangA, cum: &[f64], f: f64, t: f64) -> (f64, f64) {
    let (mut g, mut ln) = (0.0, 0.0);
    for i in 0..cum.len() - 1 {
        let (a, b) = (f.max(cum[i]), t.min(cum[i + 1]));
        if b > a {
            let v = h.v.get(i).copied().unwrap_or(f64::NAN);
            g += (if v.is_nan() { 0.0 } else { v }) * (b - a);
            ln += b - a;
        }
    }
    (g, ln)
}

/// `ogCalc`: `az` strike (derajat), `gap` jarak gabung zona, `hanya_gc` = centang "hanya GC".
pub fn og_calc(holes: &[LubangA], ic: &[(String, Vec<Icp>)], origin: [f64; 3], az: f64, gap: f64, hanya_gc: bool) -> HasilOg {
    let idx: HashMap<&str, &LubangA> = holes.iter().map(|h| (h.id.as_str(), h)).collect();
    let az = az.to_radians();
    let mut x: Vec<Intercept> = Vec::new();
    struct Zs<'a> {
        id: String,
        f: f64,
        t: f64,
        d: std::collections::BTreeSet<String>,
        h: &'a LubangA,
        cum: Vec<f64>,
    }
    let mut zs: Vec<Zs> = Vec::new();
    for (id, list) in ic {
        let Some(h) = idx.get(id.as_str()).copied() else { continue };
        if hanya_gc && h.src != "GC" {
            continue;
        }
        let p = &h.p;
        let cum = h.cum();
        let mut list = list.clone();
        list.sort_by(|a, b| a.f.partial_cmp(&b.f).unwrap_or(std::cmp::Ordering::Equal));
        for q in &list {
            let mut k = 1;
            let md = (q.f + q.t) / 2.0;
            while k < cum.len() - 1 && cum[k] < md {
                k += 1;
            }
            let den = cum[k] - cum[k - 1];
            let tt = (md - cum[k - 1]) / if den == 0.0 { 1.0 } else { den };
            let (a, b) = (p[k - 1], p[k]);
            let dl0 = hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
            let dl = if dl0 == 0.0 { 1.0 } else { dl0 };
            let (g, ln) = tertimbang(h, &cum, q.f, q.t);
            x.push(Intercept {
                id: id.clone(),
                d: q.d.clone(),
                f: q.f,
                t: q.t,
                l: q.t - q.f,
                au: if ln != 0.0 { g / ln } else { 0.0 },
                src: h.src.clone(),
                e: (a[0] + (b[0] - a[0]) * tt) / 10.0 + origin[0],
                n: (a[1] + (b[1] - a[1]) * tt) / 10.0 + origin[1],
                z: (a[2] + (b[2] - a[2]) * tt) / 10.0 + origin[2],
                u: [(b[0] - a[0]) / dl, (b[1] - a[1]) / dl, (b[2] - a[2]) / dl],
                tt: 0.0,
                gt: 0.0,
                s: 0.0,
            });
        }
        let mut cur: Option<Zs> = None;
        for q in &list {
            match cur.as_mut() {
                Some(c) if q.f - c.t <= gap => {
                    c.t = c.t.max(q.t);
                    c.d.insert(q.d.clone());
                }
                _ => {
                    if let Some(c) = cur.take() {
                        zs.push(c);
                    }
                    cur = Some(Zs { id: id.clone(), f: q.f, t: q.t, d: [q.d.clone()].into(), h, cum: cum.clone() });
                }
            }
        }
        if let Some(c) = cur {
            zs.push(c);
        }
    }
    // per domain: normal bidang (eig terkecil, ≥ 4 intercept) → tebal sebenarnya
    let mut urut: Vec<String> = Vec::new();
    let mut by: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, q) in x.iter().enumerate() {
        if !by.contains_key(&q.d) {
            urut.push(q.d.clone());
        }
        by.entry(q.d.clone()).or_default().push(i);
    }
    for d in &urut {
        let ii = &by[d];
        let mut nrm = [0.0, 0.0, 1.0];
        if ii.len() >= 4 {
            let mut c = [0.0; 3];
            for &i in ii {
                c[0] += x[i].e;
                c[1] += x[i].n;
                c[2] += x[i].z;
            }
            for v in c.iter_mut() {
                *v /= ii.len() as f64;
            }
            let mut c3 = [[0.0; 3]; 3];
            for &i in ii {
                let v = [x[i].e - c[0], x[i].n - c[1], x[i].z - c[2]];
                for a in 0..3 {
                    for b in 0..3 {
                        c3[a][b] += v[a] * v[b];
                    }
                }
            }
            let (val, vec) = crate::struktur::eig3(c3);
            let mn = val.iter().cloned().fold(f64::INFINITY, f64::min);
            let k = val.iter().position(|&v| v == mn).unwrap_or(0);
            nrm = vec[k];
        }
        for &i in ii {
            let q = &mut x[i];
            q.tt = q.l * (q.u[0] * nrm[0] + q.u[1] * nrm[1] + q.u[2] * nrm[2]).abs().max(0.15);
            q.gt = q.au * q.tt;
        }
    }
    let (ce, cn) = if x.is_empty() { (origin[0], origin[1]) } else { (x.iter().map(|q| q.e).sum::<f64>() / x.len() as f64, x.iter().map(|q| q.n).sum::<f64>() / x.len() as f64) };
    for q in x.iter_mut() {
        q.s = (q.e - ce) * az.sin() + (q.n - cn) * az.cos();
    }
    let zones = zs
        .iter()
        .map(|z| {
            let (g, l2) = tertimbang(z.h, &z.cum, z.f, z.t);
            Zona { id: z.id.clone(), f: z.f, t: z.t, nd: z.d.len(), doms: z.d.iter().cloned().collect::<Vec<_>>().join(" + "), gt: g, l: l2, au: if l2 != 0.0 { g / l2 } else { 0.0 } }
        })
        .collect();
    // urut jumlah intercept menurun (sort stabil seperti Array.sort)
    let mut doms = urut.clone();
    doms.sort_by(|a, b| by[b].len().cmp(&by[a].len()));
    HasilOg { x, zones, doms, ce, cn }
}

/// `med` (ogDraw): kosong = NaN; genap = rata-rata dua tengah
pub fn med(a: &[f64]) -> f64 {
    if a.is_empty() {
        return f64::NAN;
    }
    let mut s = a.to_vec();
    s.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let m = s.len() >> 1;
    if s.len() % 2 == 1 { s[m] } else { (s[m - 1] + s[m]) / 2.0 }
}

/// baris tab Ringkasan: (domain, intercept, lubang, T med, au med, GT med, % GT ≥ cut, RL min, RL maks, panjang strike)
pub fn ringkasan(h: &HasilOg, cut: f64) -> Vec<(String, [f64; 9])> {
    h.doms
        .iter()
        .map(|d| {
            let i: Vec<&Intercept> = h.x.iter().filter(|q| &q.d == d).collect();
            let lub: std::collections::HashSet<&str> = i.iter().map(|q| q.id.as_str()).collect();
            let v = |f: &dyn Fn(&Intercept) -> f64| i.iter().map(|q| f(q)).collect::<Vec<f64>>();
            let z = v(&|q| q.z);
            let s = v(&|q| q.s);
            (
                d.clone(),
                [
                    i.len() as f64,
                    lub.len() as f64,
                    med(&v(&|q| q.tt)),
                    med(&v(&|q| q.au)),
                    med(&v(&|q| q.gt)),
                    i.iter().filter(|q| q.gt >= cut).count() as f64 / i.len() as f64 * 100.0,
                    z.iter().cloned().fold(f64::INFINITY, f64::min),
                    z.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                    s.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - s.iter().cloned().fold(f64::INFINITY, f64::min),
                ],
            )
        })
        .collect()
}

/// tab Domain (`osTable('dom')`): (domain, intercept, lubang, total panjang), urut jumlah intercept
pub fn tabel_domain(ic: &[(String, Vec<Icp>)]) -> Vec<(String, usize, usize, f64)> {
    let mut urut: Vec<(String, usize, std::collections::HashSet<String>, f64)> = Vec::new();
    for (id, l) in ic {
        for q in l {
            let i = match urut.iter().position(|b| b.0 == q.d) {
                Some(i) => i,
                None => {
                    urut.push((q.d.clone(), 0, Default::default(), 0.0));
                    urut.len() - 1
                }
            };
            urut[i].1 += 1;
            urut[i].2.insert(id.clone());
            urut[i].3 += q.t - q.f;
        }
    }
    urut.sort_by(|a, b| b.1.cmp(&a.1));
    urut.into_iter().map(|(d, n, h, l)| (d, n, h.len(), l)).collect()
}

/// Bin profil strike (`pr`): (s tengah, n, GT med, T med, au med, RL min, RL maks)
pub fn profil_strike(i: &[&Intercept], bw: f64) -> Vec<[f64; 7]> {
    let mut bins: std::collections::BTreeMap<i64, Vec<&Intercept>> = Default::default();
    for q in i {
        bins.entry((q.s / bw).floor() as i64).or_default().push(q);
    }
    bins.iter()
        .map(|(k, g)| {
            let v = |f: &dyn Fn(&Intercept) -> f64| g.iter().map(|q| f(q)).collect::<Vec<f64>>();
            [
                (*k as f64 + 0.5) * bw,
                g.len() as f64,
                med(&v(&|q| q.gt)),
                med(&v(&|q| q.tt)),
                med(&v(&|q| q.au)),
                g.iter().map(|q| q.z).fold(f64::INFINITY, f64::min),
                g.iter().map(|q| q.z).fold(f64::NEG_INFINITY, f64::max),
            ]
        })
        .collect()
}

/// `ogcsv`: Intercept_ore_geometry.csv (CRLF, tanpa baris akhir)
pub fn csv_intercept(x: &[Intercept]) -> String {
    let f = crate::komposit::to_fixed_s;
    let mut l = vec!["Hole_ID,Domain,From,To,Panjang,Tebal_sebenarnya,Au,GT,Easting,Northing,RL,Jarak_strike,Sumber".to_string()];
    for q in x {
        l.push([q.id.clone(), q.d.clone(), f(q.f, 2), f(q.t, 2), f(q.l, 2), f(q.tt, 2), f(q.au, 3), f(q.gt, 3), f(q.e, 2), f(q.n, 2), f(q.z, 2), f(q.s, 1), q.src.clone()].join(","));
    }
    l.join("\r\n")
}

/// `scNice`
pub fn sc_nice(r: f64) -> f64 {
    let p = 10f64.powf((r / 6.0).log10().floor());
    let m = r / 6.0 / p;
    p * if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    }
}

/// `ogf`: `toLocaleString('id-ID', {maximumFractionDigits: d})`, bukan angka = "–"
pub fn ogf(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return "–".into();
    }
    let s = crate::komposit::angka_id(v, d);
    let s = if s.contains(',') { s.trim_end_matches('0').trim_end_matches(',').to_string() } else { s };
    if s == "-0" { "0".into() } else { s }
}

/// Titik pertemuan ≥ 2 vein (`anRun` → `AN.jun`): posisi tengah zona (meter relatif origin), GT, Hole_ID, info.
#[derive(Clone, Debug)]
pub struct Jun {
    pub p: [f64; 3],
    pub gt: f64,
    pub id: String,
    pub info: String,
}

/// `anRun` bagian pertemuan vein: zona gabungan (jarak ≤ `gap`) dengan ≥ 2 domain dan GT (Au bawaan) ≥ `gmin`
pub fn jun(holes: &[LubangA], ic: &[(String, Vec<Icp>)], gap: f64, gmin: f64) -> Vec<Jun> {
    let idx: HashMap<&str, &LubangA> = holes.iter().map(|h| (h.id.as_str(), h)).collect();
    let mut out = Vec::new();
    for (id, list) in ic {
        let Some(h) = idx.get(id.as_str()).copied() else { continue };
        let cum = h.cum();
        let mut list = list.clone();
        list.sort_by(|a, b| a.f.partial_cmp(&b.f).unwrap_or(std::cmp::Ordering::Equal));
        let mut zs: Vec<(f64, f64, std::collections::BTreeSet<String>)> = Vec::new();
        for q in &list {
            match zs.last_mut() {
                Some(c) if q.f - c.1 <= gap => {
                    c.1 = c.1.max(q.t);
                    c.2.insert(q.d.clone());
                }
                _ => zs.push((q.f, q.t, [q.d.clone()].into())),
            }
        }
        for (f, t, d) in zs {
            if d.len() < 2 {
                continue;
            }
            let (g, _) = tertimbang(h, &cum, f, t);
            if g < gmin {
                continue;
            }
            let md = (f + t) / 2.0;
            let mut k = 1;
            while k < cum.len() - 1 && cum[k] < md {
                k += 1;
            }
            let den = cum[k] - cum[k - 1];
            let tt = (md - cum[k - 1]) / if den == 0.0 { 1.0 } else { den };
            let (a, b) = (h.p[k - 1], h.p[k]);
            let p = [0, 1, 2].map(|j| (a[j] + (b[j] - a[j]) * tt) / 10.0);
            out.push(Jun { p, gt: crate::komposit::to_fixed_s(g, 2).parse().unwrap_or(g), id: id.clone(), info: format!("{} · {}–{} m", d.iter().cloned().collect::<Vec<_>>().join(" + "), crate::komposit::to_fixed_s(f, 1), crate::komposit::to_fixed_s(t, 1)) });
        }
    }
    out
}

/// warna titik pertemuan (∝ GT terhadap persentil 90)
pub fn warna_jun(gt: &[f64]) -> Vec<[f32; 3]> {
    let mut gs = gt.to_vec();
    gs.sort_by(|a, b| a.total_cmp(b));
    let q9 = gs.get((gs.len() as f64 * 0.9).floor() as usize).copied().filter(|v| *v != 0.0 && !v.is_nan()).unwrap_or(1.0);
    gt.iter().map(|v| {
        let t = (v / q9).min(1.0) as f32;
        [0.88 - 0.3 * t, 0.25, 0.98 - 0.4 * t]
    }).collect()
}

/// statistik dasar GC per bin (`utStat`): "med" | "p25" | "min"
pub fn ut_stat(a: &[f64], mode: &str) -> f64 {
    if a.is_empty() {
        return f64::NAN;
    }
    let mut s = a.to_vec();
    s.sort_by(|x, y| x.total_cmp(y));
    match mode {
        "min" => s[0],
        "p25" => s[((s.len() - 1) as f64 * 0.25).floor() as usize],
        _ => {
            let k = s.len() >> 1;
            if s.len() % 2 == 1 { s[k] } else { (s[k - 1] + s[k]) / 2.0 }
        }
    }
}

/// Parameter zona belum teruji GC (`ustk`, `udip`, `urlt`, `ubin`, `umin`, `ustat`).
#[derive(Clone, Debug, PartialEq)]
pub struct ParamUt {
    pub az: f64,
    pub dip: f64,
    pub rlt: f64,
    pub bw: f64,
    pub mn: usize,
    pub stat: String,
}

impl Default for ParamUt {
    fn default() -> Self {
        ParamUt { az: 0.0, dip: 90.0, rlt: 0.0, bw: 25.0, mn: 3, stat: "med".into() }
    }
}

/// `anRun` bagian zona belum teruji: lembar dari dasar GC per bin strike turun ke RL target.
/// `dasar` = titik akhir lubang GC (absolut). Hasil: verteks (absolut, pasangan atas–bawah per bin), indeks segitiga, jumlah bin.
pub fn ut_lembar(dasar: &[[f64; 3]], u: &ParamUt) -> (Vec<[f64; 3]>, Vec<u32>, usize) {
    let (mut pos, mut idx, mut nb) = (Vec::new(), Vec::new(), 0);
    if dasar.is_empty() {
        return (pos, idx, nb);
    }
    let az = u.az.to_radians();
    let dip = (if u.dip != 0.0 { u.dip } else { 90.0 }).to_radians();
    let bw = if u.bw != 0.0 { u.bw } else { 25.0 };
    let mn = if u.mn != 0 { u.mn } else { 3 };
    let (uu, dd) = ([az.sin(), az.cos()], [az.cos(), -az.sin()]);
    let n = dasar.len() as f64;
    let cx = dasar.iter().map(|b| b[0]).sum::<f64>() / n;
    let cy = dasar.iter().map(|b| b[1]).sum::<f64>() / n;
    let mut bins: std::collections::BTreeMap<i64, Vec<[f64; 3]>> = Default::default();
    for b in dasar {
        let s = (b[0] - cx) * uu[0] + (b[1] - cy) * uu[1];
        bins.entry((s / bw).floor() as i64).or_default().push(*b);
    }
    let med_atas = |mut a: Vec<f64>| {
        a.sort_by(|x, y| x.total_cmp(y));
        a[a.len() >> 1]
    };
    let mut prev: Option<i64> = None;
    for (k, g) in &bins {
        if g.len() < mn {
            prev = None;
            continue;
        }
        let e = med_atas(g.iter().map(|b| b[0]).collect());
        let nn = med_atas(g.iter().map(|b| b[1]).collect());
        let zb = ut_stat(&g.iter().map(|b| b[2]).collect::<Vec<_>>(), &u.stat);
        if !(zb > u.rlt) {
            prev = None;
            continue;
        }
        let h2 = (zb - u.rlt) / dip.tan();
        let a = pos.len() as u32;
        pos.push([e, nn, zb]);
        pos.push([e + dd[0] * h2, nn + dd[1] * h2, u.rlt]);
        if prev.is_some_and(|p| k - p == 1) {
            idx.extend([a - 2, a, a + 1, a - 2, a + 1, a - 1]);
        }
        prev = Some(*k);
        nb += 1;
    }
    (pos, idx, nb)
}

/// `utDraw`: jarak strike & RL dasar tiap lubang GC, dan statistik per bin (s tengah, RL dasar, n)
pub fn ut_profil(dasar: &[[f64; 3]], u: &ParamUt) -> (Vec<[f64; 2]>, Vec<[f64; 3]>, f64, f64) {
    if dasar.is_empty() {
        return (Vec::new(), Vec::new(), 0.0, 0.0);
    }
    let az = u.az.to_radians();
    let bw = if u.bw != 0.0 { u.bw } else { 25.0 };
    let mn = if u.mn != 0 { u.mn } else { 3 };
    let n = dasar.len() as f64;
    let cx = dasar.iter().map(|b| b[0]).sum::<f64>() / n;
    let cy = dasar.iter().map(|b| b[1]).sum::<f64>() / n;
    let s: Vec<[f64; 2]> = dasar.iter().map(|b| [(b[0] - cx) * az.sin() + (b[1] - cy) * az.cos(), b[2]]).collect();
    let mut bins: std::collections::BTreeMap<i64, Vec<f64>> = Default::default();
    for q in &s {
        bins.entry((q[0] / bw).floor() as i64).or_default().push(q[1]);
    }
    let r = bins.iter().filter(|(_, z)| z.len() >= mn).map(|(k, z)| [(*k as f64 + 0.5) * bw, ut_stat(z, &u.stat), z.len() as f64]).collect();
    (s, r, cx, cy)
}

/// Lapisan 3D analisis untuk renderer (Konteks): titik pertemuan vein & lembar belum teruji
#[derive(Clone, Debug, Default)]
pub struct Lapis {
    pub jun: Vec<Jun>,
    /// verteks absolut + indeks lembar belum teruji
    pub ut: (Vec<[f64; 3]>, Vec<u32>),
    pub env: std::sync::Arc<Vec<Env>>,
    pub sig: u64,
    pub sig_env: u64,
    /// opasitas envelope (slider lapisan)
    pub op_env: f32,
    /// titik dasar oksida & puncak sulfida per lubang (absolut, dari Dashboard geokimia)
    pub oxb: Vec<[f64; 3]>,
    pub oxs: Vec<[f64; 3]>,
    pub sig_ox: u64,
    /// Potensi terbuka: hasil, parameter (ukuran simbol / zona teratas), zona yang sudah di-plan
    pub op: Option<std::sync::Arc<crate::potensi::HasilOp>>,
    pub op_p: crate::potensi::ParamOp,
    pub op_plan: Vec<bool>,
    pub sig_op: u64,
    /// skala warna envelope (`UCL` lo, hi) — unsur aktif
    pub env_skala: Option<(f64, f64)>,
}

/// `oxSurf`: titik (7 px) + permukaan Delaunay (sisi ≤ 3 × median sisi), opasitas 0,5
pub fn mesh_ox(p: &[[f64; 3]], col: u32, origin: [f64; 3]) -> Vec<crate::scene::MeshCpu> {
    use crate::scene::{MeshCpu, Topologi, Vertex};
    let c = [(col >> 16) as f32 / 255.0, ((col >> 8) & 255) as f32 / 255.0, (col & 255) as f32 / 255.0];
    let rel = |q: &[f64; 3]| [(q[0] - origin[0]) as f32, (q[1] - origin[1]) as f32, (q[2] - origin[2]) as f32];
    let mut out = Vec::new();
    if p.is_empty() {
        return out;
    }
    let mut m = MeshCpu::baru(Topologi::Titik, false);
    m.ukuran_titik = 7.0;
    for q in p {
        m.v.push(Vertex { pos: rel(q), col: [c[0], c[1], c[2], 1.0] });
    }
    m.hitung_batas();
    out.push(m);
    if p.len() >= 3 {
        let xy: Vec<f64> = p.iter().flat_map(|q| [q[0] - origin[0], q[1] - origin[1]]).collect();
        let t = crate::delaunay::triangulasi(&xy).triangles;
        let el = |a: usize, b: usize| hypot2(p[a][0] - p[b][0], p[a][1] - p[b][1]);
        let mut ed = Vec::with_capacity(t.len());
        for k in t.chunks(3) {
            ed.extend([el(k[0], k[1]), el(k[1], k[2]), el(k[2], k[0])]);
        }
        let mut se = ed.clone();
        se.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let md = se.get(se.len() >> 1).copied().filter(|x| *x != 0.0).unwrap_or(1.0);
        let mx = 3.0 * md;
        let mut m = MeshCpu::baru(Topologi::Segitiga, true);
        for q in p {
            m.v.push(Vertex { pos: rel(q), col: [c[0], c[1], c[2], 0.5] });
        }
        for (j, k) in t.chunks(3).enumerate() {
            if ed[j * 3].max(ed[j * 3 + 1]).max(ed[j * 3 + 2]) <= mx {
                m.i.extend(k.iter().map(|&x| x as u32));
            }
        }
        if !m.i.is_empty() {
            m.hitung_batas();
            out.push(m);
        }
    }
    out
}

/// mesh titik pertemuan ≥ 2 vein (ukuran 7 px, warna ∝ GT)
pub fn mesh_jun(l: &Lapis) -> crate::scene::MeshCpu {
    use crate::scene::{MeshCpu, Topologi, Vertex};
    let mut m = MeshCpu::baru(Topologi::Titik, false);
    m.ukuran_titik = 7.0;
    let c = warna_jun(&l.jun.iter().map(|j| j.gt).collect::<Vec<_>>());
    for (j, c) in l.jun.iter().zip(c) {
        m.v.push(Vertex { pos: j.p.map(|x| x as f32), col: [c[0], c[1], c[2], 1.0] });
    }
    m.hitung_batas();
    m
}

/// mesh lembar zona belum teruji GC (kuning, opasitas 0,38, tanpa cahaya)
pub fn mesh_ut(l: &Lapis, origin: [f64; 3]) -> crate::scene::MeshCpu {
    use crate::scene::{MeshCpu, Topologi, Vertex};
    let mut m = MeshCpu::baru(Topologi::Segitiga, true);
    m.datar = true;
    for p in &l.ut.0 {
        m.v.push(Vertex { pos: [(p[0] - origin[0]) as f32, (p[1] - origin[1]) as f32, (p[2] - origin[2]) as f32], col: [1.0, 0xd4 as f32 / 255.0, 0x3b as f32 / 255.0, 0.38] });
    }
    m.i = l.ut.1.clone();
    m.hitung_batas();
    m
}

/// `rbfFit`: RBF linear (φ = r) + polinom derajat 1, beberapa ruas kanan sekaligus (Gauss-Jordan, pivot parsial)
pub fn rbf_fit(x: &[f64], y: &[f64], r: &[&[f64]], lam: f64) -> Vec<Vec<f64>> {
    let n = x.len();
    let nn = n + 3;
    let w = nn + r.len();
    let mut a: Vec<Vec<f64>> = vec![vec![0.0; w]; nn];
    for i in 0..n {
        for j in 0..n {
            a[i][j] = hypot2(x[i] - x[j], y[i] - y[j]) + if i == j { lam } else { 0.0 };
        }
        a[i][n] = 1.0;
        a[i][n + 1] = x[i];
        a[i][n + 2] = y[i];
        a[n][i] = 1.0;
        a[n + 1][i] = x[i];
        a[n + 2][i] = y[i];
        for (k, v) in r.iter().enumerate() {
            a[i][nn + k] = v[i];
        }
    }
    for c in 0..nn {
        let mut p = c;
        for rr in c + 1..nn {
            if a[rr][c].abs() > a[p][c].abs() {
                p = rr;
            }
        }
        if a[p][c].abs() < 1e-12 {
            continue;
        }
        a.swap(c, p);
        for rr in 0..nn {
            if rr == c {
                continue;
            }
            let f = a[rr][c] / a[c][c];
            if f == 0.0 || f.is_nan() {
                continue;
            }
            for k in c..w {
                a[rr][k] -= f * a[c][k];
            }
        }
    }
    (0..r.len()).map(|k| (0..nn).map(|i| if a[i][i].abs() < 1e-12 { 0.0 } else { a[i][nn + k] / a[i][i] }).collect()).collect()
}

/// `rbfEv`
pub fn rbf_ev(w: &[f64], xs: &[f64], ys: &[f64], x: f64, y: f64) -> f64 {
    let n = xs.len();
    let mut s = w[n] + w[n + 1] * x + w[n + 2] * y;
    for i in 0..n {
        s += w[i] * hypot2(x - xs[i], y - ys[i]);
    }
    s
}

/// Parameter envelope (`egt`, `egr`, `erg`, `emn`).
#[derive(Clone, Debug, PartialEq)]
pub struct ParamEnv {
    pub gt: f64,
    pub grid: f64,
    pub jangkau: f64,
    pub min: f64,
}

impl Default for ParamEnv {
    fn default() -> Self {
        ParamEnv { gt: 0.6, grid: 4.0, jangkau: 50.0, min: 8.0 }
    }
}

/// Lembar envelope satu domain (`D.env[dom]`): posisi desimeter relatif origin, segitiga, kadar per verteks.
#[derive(Clone, Debug, Default)]
pub struct Env {
    pub dom: String,
    pub p: Vec<f64>,
    pub t: Vec<u32>,
    pub au: Vec<f64>,
    pub n: usize,
}

/// `envRun`: envelope adaptif per domain — bidang tengah RBF ± ½ tebal sebenarnya, dibatasi GT ≥ cut-off dan
/// jangkauan dari intercept, tepi tertutup membulat (lensa).
pub fn env_run(holes: &[LubangA], ic: &[(String, Vec<Icp>)], pe: &ParamEnv) -> Vec<Env> {
    let idx: HashMap<&str, &LubangA> = holes.iter().map(|h| (h.id.as_str(), h)).collect();
    let gtm = pe.gt;
    let gr = (if pe.grid != 0.0 && !pe.grid.is_nan() { pe.grid } else { 4.0 }).max(1.0);
    let rg = if pe.jangkau != 0.0 && !pe.jangkau.is_nan() { pe.jangkau } else { 30.0 };
    let mn = (if pe.min != 0.0 && !pe.min.is_nan() { pe.min } else { 8.0 }).max(4.0);
    struct Q {
        m: [f64; 3],
        u: [f64; 3],
        l: f64,
        au: f64,
    }
    let mut urut: Vec<(String, Vec<Q>)> = Vec::new();
    for (id, list) in ic {
        let Some(h) = idx.get(id.as_str()).copied() else { continue };
        let p = &h.p;
        let cum = h.cum();
        for x in list {
            let mut k = 1;
            let md = (x.f + x.t) / 2.0;
            while k < cum.len() - 1 && cum[k] < md {
                k += 1;
            }
            let den = cum[k] - cum[k - 1];
            let t = (md - cum[k - 1]) / if den == 0.0 { 1.0 } else { den };
            let (a, b) = (p[k - 1], p[k]);
            let dl0 = hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
            let dl = if dl0 == 0.0 { 1.0 } else { dl0 };
            let (g, ln) = tertimbang(h, &cum, x.f, x.t);
            let q = Q { m: [0, 1, 2].map(|j| (a[j] + (b[j] - a[j]) * t) / 10.0), u: [0, 1, 2].map(|j| (b[j] - a[j]) / dl), l: x.t - x.f, au: if ln != 0.0 { g / ln } else { 0.0 } };
            match urut.iter_mut().find(|e| e.0 == x.d) {
                Some(e) => e.1.push(q),
                None => urut.push((x.d.clone(), vec![q])),
            }
        }
    }
    let dot = |a: &[f64; 3], b: &[f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut out = Vec::new();
    for (dom, ii) in &urut {
        if (ii.len() as f64) < mn {
            continue;
        }
        let mut c = [0.0; 3];
        for q in ii {
            for j in 0..3 {
                c[j] += q.m[j];
            }
        }
        for v in c.iter_mut() {
            *v /= ii.len() as f64;
        }
        let mut c3 = [[0.0; 3]; 3];
        for q in ii {
            let d = [q.m[0] - c[0], q.m[1] - c[1], q.m[2] - c[2]];
            for i in 0..3 {
                for j in 0..3 {
                    c3[i][j] += d[i] * d[j];
                }
            }
        }
        let (val, vec) = crate::struktur::eig3(c3);
        let mnv = val.iter().cloned().fold(f64::INFINITY, f64::min);
        let n = vec[val.iter().position(|&v| v == mnv).unwrap_or(0)];
        let mut es = [-n[1], n[0], 0.0];
        let ns = hypot2(es[0], es[1]);
        es = if ns < 1e-6 { [1.0, 0.0, 0.0] } else { [es[0] / ns, es[1] / ns, 0.0] };
        let ed = [n[1] * es[2] - n[2] * es[1], n[2] * es[0] - n[0] * es[2], n[0] * es[1] - n[1] * es[0]];
        let (mut xs, mut ys, mut ws, mut ts, mut as_) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for q in ii {
            let d = [q.m[0] - c[0], q.m[1] - c[1], q.m[2] - c[2]];
            xs.push(dot(&d, &es));
            ys.push(dot(&d, &ed));
            ws.push(dot(&d, &n));
            ts.push(q.l * dot(&q.u, &n).abs().max(0.15));
            as_.push(q.au);
        }
        let w = rbf_fit(&xs, &ys, &[&ws, &ts, &as_], 0.5);
        let (ww_, wt, wa) = (&w[0], &w[1], &w[2]);
        let mm = |v: &[f64]| v.iter().cloned().fold([f64::INFINITY, f64::NEG_INFINITY], |m, x| [m[0].min(x), m[1].max(x)]);
        let (bx, by) = (mm(&xs), mm(&ys));
        let (x0, x1, y0, y1) = (bx[0] - rg - gr, bx[1] + rg + gr, by[0] - rg - gr, by[1] + rg + gr);
        let nx = ((x1 - x0) / gr).ceil() as usize + 1;
        let ny = ((y1 - y0) / gr).ceil() as usize + 1;
        if nx * ny > 250000 {
            continue;
        }
        let nn = nx * ny;
        let (mut f, mut tt, mut aa, mut wv) = (vec![0.0; nn], vec![0.0; nn], vec![0.0; nn], vec![0.0; nn]);
        for j in 0..ny {
            for i in 0..nx {
                let (x, y, id) = (x0 + i as f64 * gr, y0 + j as f64 * gr, j * nx + i);
                let mut dm = 1e18f64;
                for k in 0..xs.len() {
                    let dd = (x - xs[k]).powi(2) + (y - ys[k]).powi(2);
                    if dd < dm {
                        dm = dd;
                    }
                }
                let fr = 1.0 - dm.sqrt() / rg;
                if fr <= -(0.5 + 2.0 * gr / rg) {
                    f[id] = fr;
                    continue;
                }
                let t = rbf_ev(wt, &xs, &ys, x, y).max(0.1);
                let a = rbf_ev(wa, &xs, &ys, x, y).max(0.0);
                tt[id] = t;
                aa[id] = a;
                wv[id] = rbf_ev(ww_, &xs, &ys, x, y);
                f[id] = (if gtm > 0.0 { a * t / gtm - 1.0 } else { 1.0 }).min(fr);
            }
        }
        let s2 = std::f64::consts::SQRT_2;
        let nb: [(i64, i64, f64); 4] = [(1, 0, gr), (0, 1, gr), (1, 1, gr * s2), (-1, 1, gr * s2)];
        let mut di = vec![1e18f64; nn];
        let (nxi, nyi) = (nx as i64, ny as i64);
        for j in 0..nyi {
            for i in 0..nxi {
                let id = (j * nxi + i) as usize;
                if f[id] <= 0.0 {
                    continue;
                }
                for &(dx, dy, dl) in &nb {
                    for sg in [1i64, -1] {
                        let (ii2, jj) = (i + dx * sg, j + dy * sg);
                        if ii2 < 0 || jj < 0 || ii2 >= nxi || jj >= nyi {
                            continue;
                        }
                        let f2 = f[(jj * nxi + ii2) as usize];
                        if f2 <= 0.0 {
                            let r = f[id] / (f[id] - f2);
                            if r * dl < di[id] {
                                di[id] = r * dl;
                            }
                        }
                    }
                }
            }
        }
        for pass in 0..2 {
            for q in 0..nn {
                let id = if pass == 1 { nn - 1 - q } else { q };
                let (i, j) = ((id % nx) as i64, (id / nx) as i64);
                if f[id] <= 0.0 {
                    continue;
                }
                for &(dx, dy, dl) in &nb {
                    for sg in [1i64, -1] {
                        let (ii2, jj) = (i + dx * sg, j + dy * sg);
                        if ii2 < 0 || jj < 0 || ii2 >= nxi || jj >= nyi {
                            continue;
                        }
                        let k2 = (jj * nxi + ii2) as usize;
                        if f[k2] > 0.0 && di[k2] + dl < di[id] {
                            di[id] = di[k2] + dl;
                        }
                    }
                }
            }
        }
        let wt_ = (2.0 * gr).max(rg / 4.0);
        let prof = |d: f64| {
            let u = (d / wt_).min(1.0);
            (1.0 - (1.0 - u) * (1.0 - u)).max(0.0).sqrt()
        };
        let mut pos: Vec<f64> = Vec::new();
        let mut au: Vec<f64> = Vec::new();
        let mut tri: Vec<u32> = Vec::new();
        let mut vn: Vec<i64> = vec![-1; nn];
        let mut ve: HashMap<(usize, usize), u32> = HashMap::new();
        let titik = |pos: &mut Vec<f64>, au: &mut Vec<f64>, x: f64, y: f64, w: f64, t: f64, a: f64| -> u32 {
            let b = [c[0] + es[0] * x + ed[0] * y, c[1] + es[1] * x + ed[1] * y, c[2] + es[2] * x + ed[2] * y];
            let r0 = (pos.len() / 3) as u32;
            let os: &[f64] = if t > 0.0 { &[w + t / 2.0, w - t / 2.0] } else { &[w] };
            for o in os {
                pos.extend([(b[0] + n[0] * o) * 10.0, (b[1] + n[1] * o) * 10.0, (b[2] + n[2] * o) * 10.0]);
                au.push(crate::komposit::to_fixed_s(a, 3).parse().unwrap_or(a));
            }
            r0
        };
        for j in 0..ny - 1 {
            for i in 0..nx - 1 {
                let p00 = j * nx + i;
                let (p10, p01) = (p00 + 1, p00 + nx);
                let p11 = p01 + 1;
                for t3 in [[p00, p10, p11], [p00, p11, p01]] {
                    if t3.iter().all(|&v| f[v] <= 0.0) {
                        continue;
                    }
                    // (simpul?, indeks simpul / tepi p, q)
                    let mut poly: Vec<(bool, usize, usize)> = Vec::new();
                    for k in 0..3 {
                        let (p, q) = (t3[k], t3[(k + 1) % 3]);
                        if f[p] > 0.0 {
                            poly.push((true, p, 0));
                        }
                        if (f[p] > 0.0) != (f[q] > 0.0) {
                            poly.push((false, p, q));
                        }
                    }
                    if poly.len() < 3 {
                        continue;
                    }
                    // (top, batas?, simpul)
                    let mut vv: Vec<(u32, bool, usize)> = Vec::new();
                    for &(nd, p, q) in &poly {
                        if nd {
                            if vn[p] < 0 {
                                let (ii2, jj) = (p % nx, p / nx);
                                vn[p] = titik(&mut pos, &mut au, x0 + ii2 as f64 * gr, y0 + jj as f64 * gr, wv[p], tt[p] * prof(di[p]), aa[p]) as i64;
                            }
                            vv.push((vn[p] as u32, false, p));
                        } else {
                            let key = (p.min(q), p.max(q));
                            let v = match ve.get(&key) {
                                Some(&v) => v,
                                None => {
                                    let (fp, fq) = (f[p], f[q]);
                                    let r = fp / (fp - fq);
                                    let (ip, jp, iq, jq) = ((p % nx) as f64, (p / nx) as f64, (q % nx) as f64, (q / nx) as f64);
                                    let x = x0 + (ip + (iq - ip) * r) * gr;
                                    let y = y0 + (jp + (jq - jp) * r) * gr;
                                    let v = titik(&mut pos, &mut au, x, y, wv[p] * (1.0 - r) + wv[q] * r, 0.0, aa[if fp > 0.0 { p } else { q }]);
                                    ve.insert(key, v);
                                    v
                                }
                            };
                            vv.push((v, true, 0));
                        }
                    }
                    let bot = |o: &(u32, bool, usize)| if o.1 { o.0 } else if tt[o.2] * prof(di[o.2]) > 0.0 { o.0 + 1 } else { o.0 };
                    for k in 1..vv.len() - 1 {
                        tri.extend([vv[0].0, vv[k].0, vv[k + 1].0]);
                        tri.extend([bot(&vv[0]), bot(&vv[k + 1]), bot(&vv[k])]);
                    }
                }
            }
        }
        if !tri.is_empty() {
            out.push(Env { dom: dom.clone(), p: pos, t: tri, au, n: ii.len() });
        }
    }
    out
}

/// mesh envelope (warna kadar `UCOL`, opasitas dari slider)
pub fn mesh_env(l: &Lapis) -> Vec<crate::scene::MeshCpu> {
    use crate::scene::{MeshCpu, Topologi, Vertex};
    l.env
        .iter()
        .map(|e| {
            let mut m = MeshCpu::baru(Topologi::Segitiga, l.op_env < 1.0);
            for (k, a) in e.au.iter().enumerate() {
                let (lo, hi) = l.env_skala.unwrap_or((0.1, 3.0));
                let c = crate::warna::col_r(a.max(lo), lo, hi);
                m.v.push(Vertex { pos: [(e.p[k * 3] / 10.0) as f32, (e.p[k * 3 + 1] / 10.0) as f32, (e.p[k * 3 + 2] / 10.0) as f32], col: [c[0], c[1], c[2], l.op_env] });
            }
            m.i = e.t.clone();
            m.hitung_batas();
            m
        })
        .collect()
}

/// tabel tab Envelope: (domain, titik lembar, segitiga, kadar min, median, maks, RL min, RL maks)
pub fn tabel_env(env: &[Env], origin: [f64; 3]) -> Vec<(String, usize, usize, [f64; 5])> {
    env.iter()
        .map(|e| {
            let z: Vec<f64> = e.p.chunks(3).map(|q| q[2] / 10.0 + origin[2]).collect();
            let mm = |v: &[f64]| v.iter().cloned().fold([f64::INFINITY, f64::NEG_INFINITY], |m, x| [m[0].min(x), m[1].max(x)]);
            let (a, zz) = (mm(&e.au), mm(&z));
            (e.dom.clone(), e.au.len(), e.t.len() / 3, [a[0], med(&e.au), a[1], zz[0], zz[1]])
        })
        .collect()
}

/// `Number(v)` JS untuk nilai JSON (null → 0, "" → 0, teks bukan angka → NaN)
pub fn js_number(v: &serde_json::Value) -> f64 {
    use serde_json::Value as J;
    match v {
        J::Null => 0.0,
        J::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        J::Bool(b) => *b as i32 as f64,
        J::String(s) => {
            let t = s.trim();
            if t.is_empty() { 0.0 } else { crate::saring::js_angka(t) }
        }
        _ => f64::NAN,
    }
}

/// Satu panel profil vertikal (`PVC[i]`): `el` unsur, `rat` rasio a/b, `sum` jumlah a+b, `cat` % kode geologi.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelPv {
    pub t: String,
    pub a: String,
    pub b: String,
    pub col: String,
    pub c: Vec<String>,
}

impl PanelPv {
    pub fn el(a: &str) -> PanelPv {
        PanelPv { t: "el".into(), a: a.into(), b: String::new(), col: String::new(), c: Vec::new() }
    }
    /// `pvLbl`
    pub fn label(&self) -> String {
        match self.t.as_str() {
            "el" => self.a.clone(),
            "rat" => format!("{} / {}", self.a, self.b),
            "sum" => format!("{} + {}", self.a, self.b),
            _ => format!("% {} ({})", if self.c.is_empty() { "?".to_string() } else { self.c.join("+") }, self.col),
        }
    }
}

/// `/^au([_\s(]|$)/i`
pub fn kolom_au(c: &str) -> bool {
    let l = c.to_lowercase();
    l.starts_with("au") && l[2..].chars().next().is_none_or(|x| x == '_' || x == '(' || x.is_whitespace())
}

/// `pvCodes`: kode kolom geologi urut total panjang (40 teratas)
pub fn pv_codes(geo: &[(&str, &Vec<crate::model::Iv>)], col: &str) -> Vec<String> {
    let mut c: Vec<(String, f64)> = Vec::new();
    for (_, iv) in geo {
        for q in iv.iter() {
            let v = q.v.get(col).map(crate::ekspor::js_str).unwrap_or_default();
            let v = v.trim();
            if v.is_empty() {
                continue;
            }
            match c.iter_mut().find(|x| x.0 == v) {
                Some(x) => x.1 += q.t - q.f,
                None => c.push((v.to_string(), q.t - q.f)),
            }
        }
    }
    c.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    c.into_iter().take(40).map(|x| x.0).collect()
}

/// `pvDef`: panel bawaan (Au, Ag/Au, Pb+Zn, Cu, % kode vein)
pub fn pv_def(els: &[String], gcols: &[String], lith: Option<&str>, geo: &[(&str, &Vec<crate::model::Iv>)]) -> Vec<PanelPv> {
    let cari = |p: &str| els.iter().find(|e| e.to_lowercase().starts_with(p)).cloned();
    let mut s = vec![PanelPv::el("Au")];
    if let Some(ag) = cari("ag") {
        s.push(PanelPv { t: "rat".into(), a: ag, b: "Au".into(), col: String::new(), c: Vec::new() });
    }
    if let (Some(pb), Some(zn)) = (cari("pb"), cari("zn")) {
        s.push(PanelPv { t: "sum".into(), a: pb, b: zn, col: String::new(), c: Vec::new() });
    }
    if let Some(cu) = cari("cu") {
        s.push(PanelPv::el(&cu));
    }
    if !gcols.is_empty() {
        static RG: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)lith|litho|geol").unwrap());
        static RV: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)^(q|mv|rv|v)[a-z]*n$|vein|vbx|qvn|qcx").unwrap());
        let col = lith.filter(|c| !c.is_empty()).map(String::from).or_else(|| gcols.iter().find(|c| RG.is_match(c)).cloned()).unwrap_or_else(|| gcols[0].clone());
        let c: Vec<String> = pv_codes(geo, &col).into_iter().filter(|k| RV.is_match(k)).take(6).collect();
        s.push(PanelPv { t: "cat".into(), a: String::new(), b: String::new(), col, c });
    }
    s.truncate(6);
    s
}

/// Hasil `pvCalc`: pita (indeks k), jumlah sampel per pita, nilai per panel × pita.
#[derive(Clone, Debug, Default)]
pub struct HasilPv {
    pub k: Vec<i64>,
    pub n: Vec<usize>,
    pub v: Vec<Vec<f64>>,
    pub bw: f64,
    pub ns: usize,
    pub dt: bool,
}

/// `pvCalc`. `dom`: "*" = semua domain (di dalam intercept), "" = semua sampel, lain = satu domain.
/// `topo` (mode kedalaman dari topografi): RL topografi di (E, N), NaN = di luar → RL collar.
#[allow(clippy::too_many_arguments)]
pub fn pv_calc(
    holes: &[LubangA],
    ic: &[(String, Vec<Icp>)],
    assay: &HashMap<&str, &Vec<crate::model::Iv>>,
    geo: &HashMap<&str, &Vec<crate::model::Iv>>,
    s: &[PanelPv],
    dom: &str,
    bw: f64,
    mn: f64,
    origin: [f64; 3],
    topo: Option<&dyn Fn(f64, f64) -> f64>,
) -> HasilPv {
    let bw = (if bw != 0.0 && !bw.is_nan() { bw } else { 10.0 }).max(1.0);
    let icm: HashMap<&str, &Vec<Icp>> = ic.iter().map(|(a, b)| (a.as_str(), b)).collect();
    // pita → (n, [q0..q3] per panel)
    let mut bb: std::collections::BTreeMap<i64, (usize, Vec<[f64; 4]>)> = Default::default();
    let mut ns = 0;
    for h in holes {
        let p = &h.p;
        let cum = h.cum();
        if cum.len() < 2 {
            continue;
        }
        let tot = cum[cum.len() - 1];
        let iv: Option<Vec<&Icp>> = if dom.is_empty() {
            None
        } else {
            let l: Vec<&Icp> = icm.get(h.id.as_str()).map(|l| l.iter().filter(|q| dom == "*" || q.d == dom).collect()).unwrap_or_default();
            if l.is_empty() {
                continue;
            }
            Some(l)
        };
        let z_at = |md: f64| {
            let mut k = 1;
            while k < cum.len() - 1 && cum[k] < md {
                k += 1;
            }
            let den = cum[k] - cum[k - 1];
            let t = (md - cum[k - 1]) / if den == 0.0 { 1.0 } else { den };
            (p[k - 1][2] + (p[k][2] - p[k - 1][2]) * t.clamp(0.0, 1.0)) / 10.0 + origin[2]
        };
        let pos_at = |md: f64| {
            let mut k = 1;
            while k < cum.len() - 1 && cum[k] < md {
                k += 1;
            }
            let den = cum[k] - cum[k - 1];
            let t = ((md - cum[k - 1]) / if den == 0.0 { 1.0 } else { den }).clamp(0.0, 1.0);
            [0, 1, 2].map(|j| (p[k - 1][j] + (p[k][j] - p[k - 1][j]) * t) / 10.0 + origin[j])
        };
        // sampel: (f, t, v assay?, au mentah)
        let mut smp: Vec<(f64, f64, Option<&serde_json::Map<String, serde_json::Value>>, f64)> = Vec::new();
        match assay.get(h.id.as_str()) {
            Some(a) if !a.is_empty() => {
                for q in a.iter() {
                    let au = q.v.iter().find(|(k, _)| kolom_au(k)).map(|(_, v)| js_number(v)).unwrap_or(f64::NAN);
                    smp.push((q.f, q.t, Some(&q.v), au));
                }
            }
            _ => {
                for i in 0..cum.len() - 1 {
                    let a = h.v.get(i).copied().unwrap_or(f64::NAN);
                    if !a.is_finite() {
                        continue;
                    }
                    smp.push((cum[i], cum[i + 1], None, a));
                }
            }
        }
        let g = geo.get(h.id.as_str());
        for (f, t, v, au) in smp {
            let md = (f + t) / 2.0;
            let l = t - f;
            if !(l > 0.0) || md > tot + 0.5 {
                continue;
            }
            if let Some(iv) = &iv {
                if !iv.iter().any(|q| md >= q.f && md <= q.t) {
                    continue;
                }
            }
            let zz = match topo {
                Some(tf) => {
                    let q = pos_at(md);
                    let tz = tf(q[0], q[1]);
                    q[2] - if tz.is_finite() { tz } else { p[0][2] / 10.0 + origin[2] }
                }
                None => z_at(md),
            };
            let k = (zz / bw).floor() as i64;
            let b = bb.entry(k).or_insert_with(|| (0, vec![[0.0; 4]; s.len()]));
            b.0 += 1;
            ns += 1;
            let val = |e: &str| -> f64 {
                if e == "Au" {
                    au
                } else {
                    v.map(|m| m.get(e).map(js_number).unwrap_or(f64::NAN)).unwrap_or(f64::NAN)
                }
            };
            for (j, sp) in s.iter().enumerate() {
                let q = &mut b.1[j];
                if sp.t == "cat" {
                    let Some(g) = g else { continue };
                    let Some(r) = g.iter().find(|r| md >= r.f && md < r.t) else { continue };
                    let c = r.v.get(&sp.col).map(crate::ekspor::js_str).unwrap_or_default();
                    let c = c.trim();
                    if c.is_empty() {
                        continue;
                    }
                    q[1] += l;
                    if sp.c.iter().any(|x| x == c) {
                        q[0] += l;
                    }
                    continue;
                }
                let xa = val(&sp.a);
                if xa.is_finite() {
                    q[0] += xa * l;
                    q[1] += l;
                }
                if sp.t != "el" {
                    let yb = val(&sp.b);
                    if yb.is_finite() {
                        q[2] += yb * l;
                        q[3] += l;
                    }
                }
            }
        }
    }
    let mn = (if mn != 0.0 && !mn.is_nan() { mn } else { 2.0 }).max(1.0);
    let ks: Vec<i64> = bb.iter().filter(|(_, b)| b.0 as f64 >= mn).map(|(k, _)| *k).collect();
    let v = s
        .iter()
        .enumerate()
        .map(|(j, sp)| {
            ks.iter()
                .map(|k| {
                    let q = bb[k].1[j];
                    match sp.t.as_str() {
                        "el" => if q[1] > 0.0 { q[0] / q[1] } else { f64::NAN },
                        "rat" => if q[3] > 0.0 && q[2] > 0.0 && q[1] > 0.0 { (q[0] / q[1]) / (q[2] / q[3]) } else { f64::NAN },
                        "sum" => if q[1] > 0.0 && q[3] > 0.0 { q[0] / q[1] + q[2] / q[3] } else { f64::NAN },
                        _ => if q[1] > 0.0 { 100.0 * q[0] / q[1] } else { f64::NAN },
                    }
                })
                .collect()
        })
        .collect();
    HasilPv { n: ks.iter().map(|k| bb[k].0).collect(), k: ks, v, bw, ns, dt: topo.is_some() }
}

/// `pvcsv`: Profil_vertikal.csv (BOM ditambahkan penulis, CRLF + baris akhir)
pub fn csv_pv(r: &HasilPv, s: &[PanelPv]) -> String {
    let q = |v: &str| if v.contains([',', '"', ';', '\n']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.to_string() };
    let mut l = vec![format!("{},n,{}", if r.dt { "Kedalaman_dari,Kedalaman_sampai" } else { "RL_dari,RL_sampai" }, s.iter().map(|x| q(&x.label())).collect::<Vec<_>>().join(","))];
    let f = crate::bor::js_angka;
    for (i, k) in r.k.iter().enumerate() {
        let k = *k as f64;
        let (a, b) = if r.dt { (-(k + 1.0) * r.bw, -k * r.bw) } else { (k * r.bw, (k + 1.0) * r.bw) };
        let mut row = vec![f(a), f(b), r.n[i].to_string()];
        for j in 0..s.len() {
            let v = r.v.get(j).and_then(|v| v.get(i)).copied().unwrap_or(f64::NAN);
            row.push(if v.is_finite() { crate::komposit::to_fixed_s(v, 4) } else { String::new() });
        }
        l.push(row.join(","));
    }
    l.join("\r\n") + "\r\n"
}
