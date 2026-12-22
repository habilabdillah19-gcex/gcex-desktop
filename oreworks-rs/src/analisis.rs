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

/// `Math.hypot` tiga argumen
pub fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    (a * a + b * b + c * c).sqrt()
}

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
