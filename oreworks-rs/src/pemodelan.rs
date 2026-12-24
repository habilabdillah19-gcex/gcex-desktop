//! Pemodelan string penampang (HTML "Ore Works 0.11.0 · pemodelan string penampang (gaya Micromine)"):
//! string poligon tertutup per penampang (kerangka model: `o` = geser / RL, `p` = [jarak, RL] atau [E, N]),
//! disambung antar-penampang (pecahan keliling, titik ikat), ujung runcing / datar / diteruskan, orientasi & volume,
//! ujung otomatis cabang (`msAutoUjung`), ekspor OBJ / DXF / STR+DTM / string DXF. Bagian project `pemodelan`.
use serde_json::{json, Map, Value as J};

/// palet solid baru (`PAL`)
pub const PAL: [&str; 8] = ["#d81b60", "#1e88e5", "#43a047", "#fb8c00", "#8e24aa", "#00897b", "#6d4c41", "#3949ab"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrM {
    pub o: f64,
    pub pts: Vec<[f64; 2]>,
    /// titik ikat (indeks titik)
    pub a: Option<usize>,
    /// kunci lain dari berkas (dipertahankan)
    pub lain: Map<String, J>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CapAuto {
    pub e: i32,
    pub d: f64,
    pub c: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelS {
    pub id: i64,
    pub nm: String,
    pub col: String,
    pub cap: String,
    pub capd: f64,
    /// ujung per sisi (0 = o terkecil, 1 = o terbesar); None = ikut `cap` / `capd`
    pub cap_e: [Option<String>; 2],
    pub capd_e: [Option<f64>; 2],
    /// ujung cabang diatur manual
    pub cap_m: bool,
    pub cap_auto: Option<CapAuto>,
    pub den: f64,
    pub on: bool,
    /// "v" (vertikal) / "h" (level); None = belum ada string
    pub m: Option<String>,
    pub az: f64,
    pub e: f64,
    pub n: f64,
    pub s: Vec<StrM>,
    pub par: Option<i64>,
    pub clip_topo: bool,
    /// {sid, side}
    pub clip_pl: Option<J>,
}

impl Default for ModelS {
    fn default() -> Self {
        ModelS {
            id: 1,
            nm: String::new(),
            col: PAL[0].into(),
            cap: "titik".into(),
            capd: 0.0,
            cap_e: [None, None],
            capd_e: [None, None],
            cap_m: false,
            cap_auto: None,
            den: 2.6,
            on: true,
            m: None,
            az: 0.0,
            e: 0.0,
            n: 0.0,
            s: Vec::new(),
            par: None,
            clip_topo: false,
            clip_pl: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pemodelan {
    pub l: Vec<ModelS>,
    pub cur: Option<i64>,
    /// kunci lain blok `pemodelan` (`implisit`, `strata`, …) dibawa utuh agar tidak hilang saat disimpan
    pub lain: serde_json::Map<String, J>,
}

fn angka(v: Option<&J>) -> Option<f64> {
    match v? {
        J::Number(n) => n.as_f64(),
        J::String(s) if s.trim().is_empty() => None,
        J::String(s) => Some(crate::saring::js_angka(s)),
        J::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}
fn teks(v: Option<&J>) -> Option<String> {
    match v? {
        J::String(s) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}
fn num(v: f64) -> J {
    crate::pemetaan::jn(v)
}

impl StrM {
    pub fn dari(j: &J) -> StrM {
        let mut lain = j.as_object().cloned().unwrap_or_default();
        let o = angka(lain.remove("o").as_ref()).unwrap_or(0.0);
        let pts = lain.remove("pts").and_then(|p| p.as_array().cloned()).unwrap_or_default().iter().filter_map(|q| Some([angka(q.get(0))?, angka(q.get(1))?])).collect();
        let a = angka(lain.remove("a").as_ref()).filter(|x| *x >= 0.0).map(|x| x as usize);
        StrM { o, pts, a, lain }
    }
    pub fn json(&self) -> J {
        let mut m = Map::new();
        m.insert("o".into(), num(self.o));
        m.insert("pts".into(), J::Array(self.pts.iter().map(|p| json!([num(p[0]), num(p[1])])).collect()));
        if let Some(a) = self.a {
            m.insert("a".into(), json!(a));
        }
        for (k, v) in &self.lain {
            m.insert(k.clone(), v.clone());
        }
        J::Object(m)
    }
}

impl ModelS {
    /// `msRestore` (bawaan cap 'titik', capd 0, den 2.6, on true)
    pub fn dari(j: &J) -> ModelS {
        let g = |k: &str| j.get(k);
        let mut m = ModelS { id: angka(g("id")).unwrap_or(1.0) as i64, nm: teks(g("nm")).unwrap_or_default(), ..Default::default() };
        if let Some(c) = teks(g("col")) {
            m.col = c;
        }
        if let Some(c) = teks(g("cap")) {
            m.cap = c;
        }
        m.capd = angka(g("capd")).unwrap_or(0.0);
        for e in 0..2 {
            m.cap_e[e] = teks(g(&format!("cap{e}")));
            m.capd_e[e] = angka(g(&format!("capd{e}")));
        }
        m.cap_m = g("capM").and_then(|v| v.as_bool()).unwrap_or(false);
        m.den = angka(g("den")).unwrap_or(2.6);
        m.on = g("on").and_then(|v| v.as_bool()).unwrap_or(true);
        m.m = teks(g("m"));
        m.az = angka(g("az")).unwrap_or(0.0);
        m.e = angka(g("E")).unwrap_or(0.0);
        m.n = angka(g("N")).unwrap_or(0.0);
        m.s = g("S").and_then(|v| v.as_array()).map(|a| a.iter().map(StrM::dari).collect()).unwrap_or_default();
        m.par = angka(g("par")).filter(|x| *x != 0.0).map(|x| x as i64);
        m.clip_topo = g("clipTopo").and_then(|v| v.as_bool()).unwrap_or(false);
        m.clip_pl = g("clipPl").filter(|v| v.is_object()).cloned();
        m
    }
    /// `msSave` (urutan kunci seperti HTML; undefined dilewati)
    pub fn json(&self) -> J {
        let mut o = Map::new();
        o.insert("id".into(), json!(self.id));
        o.insert("nm".into(), json!(self.nm));
        o.insert("col".into(), json!(self.col));
        o.insert("cap".into(), json!(self.cap));
        o.insert("capd".into(), num(self.capd));
        for e in 0..2 {
            if let Some(c) = &self.cap_e[e] {
                o.insert(format!("cap{e}"), json!(c));
            }
            if let Some(d) = self.capd_e[e] {
                o.insert(format!("capd{e}"), num(d));
            }
        }
        // urutan HTML: cap, capd, cap0, capd0, cap1, capd1, capM, ...
        let mut r = Map::new();
        for k in ["id", "nm", "col", "cap", "capd", "cap0", "capd0", "cap1", "capd1"] {
            if let Some(v) = o.remove(k) {
                r.insert(k.into(), v);
            }
        }
        if self.cap_m {
            r.insert("capM".into(), json!(true));
        }
        r.insert("den".into(), num(self.den));
        r.insert("on".into(), json!(self.on));
        if let Some(m) = &self.m {
            r.insert("m".into(), json!(m));
            if m == "v" {
                r.insert("az".into(), num(self.az));
                r.insert("E".into(), num(self.e));
                r.insert("N".into(), num(self.n));
            }
        }
        r.insert("S".into(), J::Array(self.s.iter().map(|s| s.json()).collect()));
        if let Some(p) = self.par {
            r.insert("par".into(), json!(p));
        }
        if self.clip_topo {
            r.insert("clipTopo".into(), json!(true));
        }
        if let Some(c) = &self.clip_pl {
            r.insert("clipPl".into(), c.clone());
        }
        J::Object(r)
    }
    /// `capOf`
    pub fn cap_of(&self, e: usize) -> &str {
        self.cap_e[e].as_deref().filter(|c| !c.is_empty()).unwrap_or(if self.cap.is_empty() { "titik" } else { &self.cap })
    }
}

impl Pemodelan {
    pub fn dari(j: &J) -> Pemodelan {
        let l: Vec<ModelS> = j.get("L").and_then(|v| v.as_array()).map(|a| a.iter().map(ModelS::dari).collect()).unwrap_or_default();
        let cur = angka(j.get("cur")).map(|x| x as i64).filter(|c| l.iter().any(|m| m.id == *c)).or(l.first().map(|m| m.id));
        let lain = j.as_object().map(|o| o.iter().filter(|(k, _)| *k != "L" && *k != "cur").map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
        Pemodelan { l, cur, lain }
    }
    /// `msSave`: None bila kosong (bagian tidak ditulis)
    pub fn json(&self) -> Option<J> {
        let mut o = serde_json::Map::new();
        if !self.l.is_empty() {
            o.insert("L".into(), J::Array(self.l.iter().map(|m| m.json()).collect()));
            o.insert("cur".into(), json!(self.cur));
        }
        for (k, v) in &self.lain {
            if !v.is_null() {
                o.insert(k.clone(), v.clone());
            }
        }
        if o.is_empty() {
            return None;
        }
        Some(J::Object(o))
    }
    pub fn id_baru(&self) -> i64 {
        self.l.iter().map(|m| m.id + 1).max().unwrap_or(1).max(1)
    }
    pub fn cari(&self, id: i64) -> Option<&ModelS> {
        self.l.iter().find(|m| m.id == id)
    }
}

// ---------------- kerangka ----------------

/// `azV`: (u, nr)
pub fn az_v(az: f64) -> ([f64; 2], [f64; 2]) {
    let r = az * std::f64::consts::PI / 180.0;
    ([r.sin(), r.cos()], [r.cos(), -r.sin()])
}

/// `w3`: titik model → dunia (E, N, RL)
pub fn w3(m: &ModelS, o: f64, p: [f64; 2]) -> [f64; 3] {
    if m.m.as_deref() == Some("h") {
        return [p[0], p[1], o];
    }
    let (u, nr) = az_v(m.az);
    [m.e + nr[0] * o + u[0] * p[0], m.n + nr[1] * o + u[1] * p[0], p[1]]
}

// ---------------- geometri 2D ----------------

pub fn area(p: &[[f64; 2]]) -> f64 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let (x, y) = (p[i], p[(i + 1) % p.len()]);
        a += x[0] * y[1] - y[0] * x[1];
    }
    a / 2.0
}

pub fn cent(p: &[[f64; 2]]) -> [f64; 2] {
    let (mut a, mut x, mut y) = (0.0, 0.0, 0.0);
    for i in 0..p.len() {
        let (s, t) = (p[i], p[(i + 1) % p.len()]);
        let c = s[0] * t[1] - t[0] * s[1];
        a += c;
        x += (s[0] + t[0]) * c;
        y += (s[1] + t[1]) * c;
    }
    if a.abs() < 1e-12 {
        let (sx, sy) = p.iter().fold((0.0, 0.0), |q, r| (q.0 + r[0], q.1 + r[1]));
        return [sx / p.len() as f64, sy / p.len() as f64];
    }
    [x / (3.0 * a), y / (3.0 * a)]
}

/// `selfX`: poligon memotong dirinya sendiri
pub fn self_x(p: &[[f64; 2]]) -> bool {
    let n = p.len();
    let o = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let x = |a, b, c, d| o(a, b, c) * o(a, b, d) < 0.0 && o(c, d, a) * o(c, d, b) < 0.0;
    for i in 0..n {
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            if x(p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]) {
                return true;
            }
        }
    }
    false
}

type Tri = [u32; 3];

/// `link`: sambung dua string (pecahan keliling)
fn link(a: &[[f64; 2]], b: &[[f64; 2]], ia: &[u32], ib: &[u32], t: &mut Vec<Tri>, ai: Option<usize>, bj: Option<usize>) {
    let (n, m) = (a.len(), b.len());
    let (ca, cb) = (cent(a), cent(b));
    let chain = |t: &mut Vec<Tri>, ka: &[([f64; 2], u32)], kb: &[([f64; 2], u32)]| {
        let per = |k: &[([f64; 2], u32)]| {
            let mut v = vec![0.0];
            for i in 1..k.len() {
                let (p, q) = (k[i - 1].0, k[i].0);
                v.push(v[i - 1] + crate::analisis::hypot2(q[0] - p[0], q[1] - p[1]));
            }
            let l = *v.last().unwrap();
            let l = if l == 0.0 { 1.0 } else { l };
            v.iter().map(|x| x / l).collect::<Vec<f64>>()
        };
        let (ta, tb) = (per(ka), per(kb));
        let (mut i, mut j) = (0, 0);
        let (na, nb) = (ka.len() - 1, kb.len() - 1);
        while i < na || j < nb {
            let ad = i < na && (j >= nb || ta[i + 1] <= tb[j + 1]);
            if ad {
                t.push([ka[i].1, ka[i + 1].1, kb[j].1]);
                i += 1;
            } else {
                t.push([ka[i].1, kb[j + 1].1, kb[j].1]);
                j += 1;
            }
        }
    };
    let seq = |p: &[[f64; 2]], ix: &[u32], s: usize, e: usize, nn: usize| {
        let mut o = Vec::new();
        let mut k = s;
        loop {
            o.push((p[k], ix[k]));
            if k == e {
                break;
            }
            k = (k + 1) % nn;
        }
        o
    };
    let putar = |p: &[[f64; 2]], ix: &[u32], s: usize, nn: usize| {
        let mut o = seq(p, ix, s, (s + nn - 1) % nn, nn);
        o.push((p[s], ix[s]));
        o
    };
    if let (Some(ai), Some(bj)) = (ai, bj) {
        chain(t, &putar(a, ia, ai, n), &putar(b, ib, bj, m));
        return;
    }
    let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
    for (p, c) in [(a, ca), (b, cb)] {
        for q in p {
            let (x, y) = (q[0] - c[0], q[1] - c[1]);
            sxx += x * x;
            sxy += x * y;
            syy += y * y;
        }
    }
    let th = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let ax = [th.cos(), th.sin()];
    let an = (sxx - syy).abs() + sxy.abs();
    let elong = an / (sxx + syy + 1e-12);
    let ext = |p: &[[f64; 2]], c: [f64; 2], sg: f64| {
        let (mut bi, mut bv) = (0, -1e18);
        for (k, q) in p.iter().enumerate() {
            let v = sg * ((q[0] - c[0]) * ax[0] + (q[1] - c[1]) * ax[1]);
            if v > bv {
                bv = v;
                bi = k;
            }
        }
        bi
    };
    if elong < 0.15 {
        let (mut best, mut i0, mut j0) = (1e18, 0, 0);
        for i in 0..n {
            for j in 0..m {
                let dx = (a[i][0] - ca[0]) - (b[j][0] - cb[0]);
                let dy = (a[i][1] - ca[1]) - (b[j][1] - cb[1]);
                let d = dx * dx + dy * dy;
                if d < best {
                    best = d;
                    i0 = i;
                    j0 = j;
                }
            }
        }
        chain(t, &putar(a, ia, i0, n), &putar(b, ib, j0, m));
        return;
    }
    let (a0, a1, b0, b1) = (ext(a, ca, 1.0), ext(a, ca, -1.0), ext(b, cb, 1.0), ext(b, cb, -1.0));
    if a0 == a1 || b0 == b1 {
        chain(t, &putar(a, ia, a0, n), &putar(b, ib, b0, m));
        return;
    }
    chain(t, &seq(a, ia, a0, a1, n), &seq(b, ib, b0, b1, m));
    chain(t, &seq(a, ia, a1, a0, n), &seq(b, ib, b1, b0, m));
}

/// `orient`: arah segitiga seragam (BFS per sisi), hitung sisi terbuka / ganda, volume (positif)
pub fn orient(t: &mut [Tri], v: &[[f64; 3]]) -> (f64, usize, usize) {
    use std::collections::HashMap;
    let key = |a: u32, b: u32| if a < b { (a, b) } else { (b, a) };
    // urutan sisi seperti Map JS (sisipan pertama)
    let mut urut: Vec<(u32, u32)> = Vec::new();
    let mut e: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (k, tr) in t.iter().enumerate() {
        for s in 0..3 {
            let kk = key(tr[s], tr[(s + 1) % 3]);
            e.entry(kk).or_insert_with(|| {
                urut.push(kk);
                Vec::new()
            });
            e.get_mut(&kk).unwrap().push(k);
        }
    }
    let mut seen = vec![false; t.len()];
    let has = |tr: &Tri, u: u32, w: u32| (0..3).any(|s| tr[s] == u && tr[(s + 1) % 3] == w);
    for s in 0..t.len() {
        if seen[s] {
            continue;
        }
        seen[s] = true;
        let mut st = vec![s];
        while let Some(k) = st.pop() {
            let tr = t[k];
            for s2 in 0..3 {
                let (u, w) = (tr[s2], tr[(s2 + 1) % 3]);
                for &n2 in &e[&key(u, w)] {
                    if seen[n2] {
                        continue;
                    }
                    seen[n2] = true;
                    if has(&t[n2], u, w) {
                        t[n2] = [t[n2][0], t[n2][2], t[n2][1]];
                    }
                    st.push(n2);
                }
            }
        }
    }
    let (mut open, mut nm) = (0, 0);
    for kk in &urut {
        let l = e[kk].len();
        if l == 1 {
            open += 1;
        } else if l > 2 {
            nm += 1;
        }
    }
    let c0 = v.first().copied().unwrap_or([0.0; 3]);
    let mut vol = 0.0;
    for tr in t.iter() {
        let (p, q, r) = (v[tr[0] as usize], v[tr[1] as usize], v[tr[2] as usize]);
        let a = [p[0] - c0[0], p[1] - c0[1], p[2] - c0[2]];
        let b = [q[0] - c0[0], q[1] - c0[1], q[2] - c0[2]];
        let c = [r[0] - c0[0], r[1] - c0[1], r[2] - c0[2]];
        vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
    }
    if vol < 0.0 {
        for tr in t.iter_mut() {
            *tr = [tr[0], tr[2], tr[1]];
        }
        vol = -vol;
    }
    (vol, open, nm)
}

/// `THREE.ShapeUtils.triangulateShape(P, [])`
pub fn triangulasi_datar(p: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let mut q: Vec<[f64; 2]> = p.to_vec();
    if q.len() > 2 && q[0] == q[q.len() - 1] {
        q.pop();
    }
    let data: Vec<f64> = q.iter().flat_map(|x| [x[0], x[1]]).collect();
    let t = earcutr::earcut(&data, &[], 2).unwrap_or_default();
    t.chunks(3).filter(|c| c.len() == 3).map(|c| [c[0], c[1], c[2]]).collect()
}

/// hasil `solid()`
#[derive(Clone, Debug, Default)]
pub struct Solid {
    pub v: Vec<[f64; 3]>,
    pub t: Vec<Tri>,
    pub vol: f64,
    pub open: usize,
    pub nm: usize,
    pub ns: usize,
}

impl Solid {
    pub fn nt(&self) -> usize {
        self.t.len()
    }
}

/// string valid (≥ 3 titik) berurut `o`
fn urut_s(m: &ModelS) -> Vec<&StrM> {
    let mut s: Vec<&StrM> = m.s.iter().filter(|s| s.pts.len() >= 3).collect();
    s.sort_by(|a, b| a.o.partial_cmp(&b.o).unwrap_or(std::cmp::Ordering::Equal));
    s
}

/// `solid(M)` — `induk`: solid induk untuk ujung otomatis cabang (`msAutoUjung`; mengubah cap model)
pub fn solid(m: &mut ModelS, induk: Option<&ModelS>) -> Option<Solid> {
    if urut_s(m).is_empty() {
        return None;
    }
    if m.par.is_some() && !m.cap_m {
        if let Some(p) = induk {
            auto_ujung(m, p);
        }
    }
    solid_dasar(m)
}

/// `solid` tanpa ujung otomatis
pub fn solid_dasar(m: &ModelS) -> Option<Solid> {
    let s = urut_s(m);
    if s.is_empty() {
        return None;
    }
    let mut v: Vec<[f64; 3]> = Vec::new();
    let mut t: Vec<Tri> = Vec::new();
    let mut ix: Vec<Vec<u32>> = Vec::new();
    let mut pp: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut aa: Vec<Option<usize>> = Vec::new();
    for st in &s {
        let mut p = st.pts.clone();
        let mut a = st.a.filter(|a| *a < p.len());
        if area(&p) < 0.0 {
            p.reverse();
            a = a.map(|a| p.len() - 1 - a);
        }
        ix.push(
            p.iter()
                .map(|q| {
                    v.push(w3(m, st.o, *q));
                    (v.len() - 1) as u32
                })
                .collect(),
        );
        pp.push(p);
        aa.push(a);
    }
    for k in 0..s.len().saturating_sub(1) {
        link(&pp[k], &pp[k + 1], &ix[k], &ix[k + 1], &mut t, aa[k], aa[k + 1]);
    }
    let gap = |k: usize| if s.len() > 1 { (s[k + 1].o - s[k].o).abs() / 2.0 } else { 5.0 };
    let uj = |e: usize| {
        let c = m.cap_of(e).to_string();
        let d = m.capd_e[e].unwrap_or(m.capd);
        let d = if d.is_nan() { 0.0 } else { d };
        (c, d)
    };
    let (u0, u1) = (uj(0), uj(1));
    let d0 = if u0.1 > 0.0 { u0.1 } else { gap(0) };
    let d1 = if u1.1 > 0.0 { u1.1 } else { gap(s.len().saturating_sub(2)) };
    let cap = |v: &mut Vec<[f64; 3]>, t: &mut Vec<Tri>, k: usize, dir: f64, d: f64, c: &str| {
        let (p, ix, o) = (&pp[k], &ix[k], s[k].o);
        let datar = |t: &mut Vec<Tri>, p: &[[f64; 2]], ix: &[u32]| {
            for tr in triangulasi_datar(p) {
                t.push([ix[tr[0]], ix[tr[1]], ix[tr[2]]]);
            }
        };
        if c == "datar" {
            datar(t, p, ix);
            return;
        }
        if c == "terus" {
            let j: Vec<u32> = p
                .iter()
                .map(|q| {
                    v.push(w3(m, o + dir * d, *q));
                    (v.len() - 1) as u32
                })
                .collect();
            link(p, p, ix, &j, t, aa[k], aa[k]);
            datar(t, p, &j);
            return;
        }
        let cc = cent(p);
        v.push(w3(m, o + dir * d, cc));
        let ap = (v.len() - 1) as u32;
        for i in 0..ix.len() {
            t.push([ap, ix[i], ix[(i + 1) % ix.len()]]);
        }
    };
    let last = s.len() - 1;
    cap(&mut v, &mut t, 0, -1.0, d0, &u0.0);
    cap(&mut v, &mut t, last, 1.0, d1, &u1.0);
    let (vol, open, nm) = orient(&mut t, &v);
    Some(Solid { v, t, vol, open, nm, ns: s.len() })
}

/// `sinar`: jarak t (> 1e-6) perpotongan sinar o + t·d dengan segitiga, berurut
fn sinar(o: [f64; 3], d: [f64; 3], v: &[[f64; 3]], t: &[Tri]) -> Vec<f64> {
    let mut h = Vec::new();
    for tr in t {
        let (a, b, c) = (v[tr[0] as usize], v[tr[1] as usize], v[tr[2] as usize]);
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let p = [d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0]];
        let det = e1[0] * p[0] + e1[1] * p[1] + e1[2] * p[2];
        if det.abs() < 1e-12 {
            continue;
        }
        let iv = 1.0 / det;
        let s = [o[0] - a[0], o[1] - a[1], o[2] - a[2]];
        let u = (s[0] * p[0] + s[1] * p[1] + s[2] * p[2]) * iv;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let qq = [s[1] * e1[2] - s[2] * e1[1], s[2] * e1[0] - s[0] * e1[2], s[0] * e1[1] - s[1] * e1[0]];
        let vv = (d[0] * qq[0] + d[1] * qq[1] + d[2] * qq[2]) * iv;
        if vv < 0.0 || u + vv > 1.0 {
            continue;
        }
        let tt = (e2[0] * qq[0] + e2[1] * qq[1] + e2[2] * qq[2]) * iv;
        if tt > 1e-6 {
            h.push(tt);
        }
    }
    h.sort_by(|a, b| a.partial_cmp(b).unwrap());
    h
}

fn median(mut a: Vec<f64>) -> f64 {
    a.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let n = a.len();
    if n == 0 {
        0.0
    } else if n % 2 == 1 {
        a[(n - 1) / 2]
    } else {
        (a[n / 2 - 1] + a[n / 2]) / 2.0
    }
}

/// `kerapatan`: (spasi median antar-string, tebal median string = 2·luas / keliling); None bila < 2 string
pub fn kerapatan(m: &ModelS) -> Option<(f64, f64)> {
    let s = urut_s(m);
    if s.len() < 2 {
        return None;
    }
    let gp: Vec<f64> = s.windows(2).map(|w| (w[1].o - w[0].o).abs()).collect();
    let tb: Vec<f64> = s
        .iter()
        .map(|s| {
            let a = area(&s.pts).abs();
            let n = s.pts.len();
            let p: f64 = (0..n).map(|i| {
                let (a, b) = (s.pts[i], s.pts[(i + 1) % n]);
                (b[0] - a[0]).hypot(b[1] - a[1])
            }).sum();
            if p > 0.0 { 2.0 * a / p } else { 0.0 }
        })
        .collect();
    Some((median(gp), median(tb)))
}

/// `perpanjang`: ujung cabang yang terpisah dari induk diteruskan 5 m lagi ke arah induk.
/// Mengembalikan nama cabang yang diubah.
pub fn perpanjang(l: &mut [ModelS], induk: i64, pisah: &[String]) -> Vec<String> {
    let Some(p) = l.iter().find(|x| x.id == induk).cloned() else { return vec![] };
    let mut nm = Vec::new();
    for k in l.iter_mut().filter(|k| k.par == Some(induk) && pisah.contains(&k.nm)) {
        let (n, gap_awal, gap_akhir) = {
            let s = urut_s(k);
            let n = s.len();
            let g = |i: usize, j: usize| if n > 1 { (s[i].o - s[j].o).abs() / 2.0 } else { 5.0 };
            (n, g(1.min(n.saturating_sub(1)), 0), g(n.saturating_sub(1), n.saturating_sub(2)))
        };
        if k.cap_auto.is_none() && n > 0 {
            auto_ujung(k, &p);
        }
        let e = k.cap_auto.as_ref().map(|a| a.e.max(0) as usize).unwrap_or(0);
        let cur = k.capd_e[e].unwrap_or(k.capd);
        let gap = if e == 1 { gap_akhir } else { gap_awal };
        k.cap_e[e] = Some("terus".into());
        k.capd_e[e] = Some((((if cur > 0.0 { cur } else { gap }) + 5.0) * 10.0).round() / 10.0);
        k.cap_m = true;
        nm.push(k.nm.clone());
    }
    nm
}

/// intercept miring di penampang (`miring`): lubang yang menembus string solid aktif dengan sudut lancip
#[derive(Clone, Debug, PartialEq)]
pub struct Miring {
    pub a: [f64; 2],
    pub b: [f64; 2],
    /// faktor lebar tampak / tebal sebenarnya (≥ 1,5; maks 9,9)
    pub f: f64,
    pub id: String,
    /// tebal sebenarnya (m)
    pub tb: f64,
}

fn dalam_poli(p: &[[f64; 2]], x: f64, y: f64, buf: f64) -> bool {
    let n = p.len();
    let mut ins = false;
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (p[i], p[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            ins = !ins;
        }
        j = i;
    }
    if ins {
        return true;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (p[j], p[i]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dy * dy;
        let l2 = if l2 == 0.0 { 1.0 } else { l2 };
        let t = (((x - a[0]) * dx + (y - a[1]) * dy) / l2).clamp(0.0, 1.0);
        if (a[0] + dx * t - x).hypot(a[1] + dy * t - y) <= buf {
            return true;
        }
        j = i;
    }
    false
}

/// sumbu utama poligon (PCA); None bila terlalu kecil
fn sumbu(p: &[[f64; 2]]) -> Option<[f64; 2]> {
    let n = p.len() as f64;
    let (mx, my) = p.iter().fold((0.0, 0.0), |q, r| (q.0 + r[0], q.1 + r[1]));
    let (mx, my) = (mx / n, my / n);
    let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
    for r in p {
        let (dx, dy) = (r[0] - mx, r[1] - my);
        a += dx * dx;
        b += dx * dy;
        c += dy * dy;
    }
    if a + c < 4.0 {
        return None;
    }
    let th = 0.5 * (2.0 * b).atan2(a - c);
    Some([th.cos(), th.sin()])
}

/// `miring(q)`: string solid di penampang ini (atau bayangan terdekat), segmen bor 3D di slab (`Kumpulan::seg3`)
pub fn miring(m: &ModelS, q: &Sayatan, seg3: &[(String, usize, [f64; 3], [f64; 3])]) -> Vec<Miring> {
    let mut out = Vec::new();
    if m.s.is_empty() || !sama_kerangka(m, q) {
        return out;
    }
    let oc = cur_o(m, q);
    let s = match str_di(m, q) {
        Some(i) => &m.s[i],
        None => match bayangan(m, q).into_iter().map(|i| &m.s[i]).reduce(|a, b| if (a.o - oc).abs() <= (b.o - oc).abs() { a } else { b }) {
            Some(s) => s,
            None => return out,
        },
    };
    if s.pts.len() < 3 {
        return out;
    }
    let sh = a_sh(m, q);
    let pl: Vec<[f64; 2]> = s.pts.iter().map(|p| [p[0] - sh, p[1]]).collect();
    let Some(t2) = sumbu(&pl) else { return out };
    let v = q.m == Mode::Vertikal;
    let (u, nr) = (q.u(), q.nr());
    let pn = if v { [nr[0], nr[1], 0.0] } else { [0.0, 0.0, 1.0] };
    let t3 = if v { [t2[0] * u[0], t2[0] * u[1], t2[1]] } else { [t2[0], t2[1], 0.0] };
    let n = [t3[1] * pn[2] - t3[2] * pn[1], t3[2] * pn[0] - t3[0] * pn[2], t3[0] * pn[1] - t3[1] * pn[0]];
    let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if nl < 1e-9 {
        return out;
    }
    let n = [n[0] / nl, n[1] / nl, n[2] / nl];
    let lh = if v && q.len > 0.0 { q.len / 2.0 } else { f64::INFINITY };
    // deret segmen bersambung di dalam poligon: (id, indeks terakhir, A, B)
    let mut r: Vec<(String, usize, [f64; 3], [f64; 3])> = Vec::new();
    let mut aktif = false;
    for (id, si, a, b) in seg3 {
        let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
        if q.dist(mid[0], mid[1], mid[2]).abs() > q.t {
            aktif = false;
            continue;
        }
        let pm = q.proj(mid[0], mid[1], mid[2]);
        if pm[0].abs() > lh || !dalam_poli(&pl, pm[0], pm[1], 0.5) {
            aktif = false;
            continue;
        }
        match r.last_mut() {
            Some(c) if aktif && c.0 == *id && c.1 + 1 == *si => {
                c.1 = *si;
                c.3 = *b;
            }
            _ => r.push((id.clone(), *si, *a, *b)),
        }
        aktif = true;
    }
    for (id, _, a, b) in r {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if len < 0.5 {
            continue;
        }
        let f = 1.0 / ((d[0] * n[0] + d[1] * n[1] + d[2] * n[2]) / len).abs().max(0.05);
        if f >= 1.5 {
            out.push(Miring { a: q.proj(a[0], a[1], a[2]), b: q.proj(b[0], b[1], b[2]), f: f.min(9.9), id, tb: len / f });
        }
    }
    out
}

/// `msAutoUjung`: ujung cabang terdekat ke induk = diteruskan sampai menembus induk (+2 m), lainnya runcing
pub fn auto_ujung(m: &mut ModelS, p: &ModelS) {
    let r = {
        let mut pc = p.clone();
        // induk tanpa ujung otomatis (induk bukan cabang)
        pc.par = None;
        match solid_dasar(&pc) {
            Some(r) => r,
            None => return,
        }
    };
    let s: Vec<StrM> = urut_s(m).into_iter().cloned().collect();
    if s.is_empty() {
        return;
    }
    let h3 = crate::analisis::hypot3;
    for k in 0..s.len() - 1 {
        let a0 = w3(m, s[k].o, cent(&s[k].pts));
        let b0 = w3(m, s[k + 1].o, cent(&s[k + 1].pts));
        let dd = [b0[0] - a0[0], b0[1] - a0[1], b0[2] - a0[2]];
        let ln = h3(dd[0], dd[1], dd[2]);
        if ln < 1e-6 {
            continue;
        }
        if sinar(a0, [dd[0] / ln, dd[1] / ln, dd[2] / ln], &r.v, &r.t).iter().any(|t| *t < ln) {
            m.cap_e = [Some("titik".into()), Some("titik".into())];
            m.capd_e = [None, None];
            m.cap_auto = Some(CapAuto { e: -1, d: 0.0, c: "silang".into() });
            return;
        }
    }
    // (di dalam, h pertama, jarak verteks terdekat, skor)
    let ee: Vec<(bool, Option<f64>, f64, f64)> = (0..2)
        .map(|e| {
            let st = if e == 1 { &s[s.len() - 1] } else { &s[0] };
            let c = cent(&st.pts);
            let p0 = w3(m, st.o, c);
            let p1 = w3(m, st.o + if e == 1 { 1.0 } else { -1.0 }, c);
            let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let h = sinar(p0, d, &r.v, &r.t);
            let mut nr = 1e18f64;
            for q in &r.v {
                let x = h3(q[0] - p0[0], q[1] - p0[1], q[2] - p0[2]);
                if x < nr {
                    nr = x;
                }
            }
            let di = h.len() % 2 == 1;
            let skor = if di { -1.0 } else { h.first().copied().unwrap_or(nr * 1.5) };
            (di, h.first().copied(), nr, skor)
        })
        .collect();
    let e = if ee[0].3 <= ee[1].3 { 0 } else { 1 };
    let o = 1 - e;
    let q = ee[e];
    let sp = if s.len() > 1 { (s[if e == 1 { s.len() - 1 } else { 1 }].o - s[if e == 1 { s.len() - 2 } else { 0 }].o).abs() } else { 20.0 };
    let (c, d): (String, Option<f64>) = if q.0 {
        ("datar".into(), None)
    } else if q.3 > 25f64.max(1.5 * sp) {
        (if m.cap.is_empty() { "titik".into() } else { m.cap.clone() }, None)
    } else {
        ("terus".into(), Some(((q.1.unwrap_or(q.2) + 2.0) * 10.0).round() / 10.0))
    };
    m.cap_e[e] = Some(c.clone());
    m.capd_e[e] = d;
    m.cap_e[o] = Some("titik".into());
    m.capd_e[o] = None;
    m.cap_auto = Some(CapAuto { e: e as i32, d: d.unwrap_or(0.0), c });
}

// ---------------- ekspor ----------------

/// `slug`
pub fn slug(s: &str) -> String {
    let s = if s.is_empty() { "solid" } else { s };
    let mut o = String::new();
    let mut lompat = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            o.push(c);
            lompat = false;
        } else if !lompat {
            o.push('_');
            lompat = true;
        }
    }
    o
}

fn f3(v: f64) -> String {
    crate::komposit::to_fixed_s(v, 3)
}

fn crlf(r: &[String]) -> String {
    r.join("\r\n") + "\r\n"
}

pub fn obj(m: &ModelS, r: &Solid) -> String {
    let mut o = vec![format!("# Ore Works - {} (string penampang)", m.nm), format!("o {}", slug(&m.nm))];
    for q in &r.v {
        o.push(format!("v {} {} {}", f3(q[0]), f3(q[1]), f3(q[2])));
    }
    for t in &r.t {
        o.push(format!("f {} {} {}", t[0] + 1, t[1] + 1, t[2] + 1));
    }
    crlf(&o)
}

fn dxf_head() -> Vec<String> {
    ["0", "SECTION", "2", "HEADER", "9", "$ACADVER", "1", "AC1009", "0", "ENDSEC", "0", "SECTION", "2", "ENTITIES"].iter().map(|s| s.to_string()).collect()
}

pub fn dxf(m: &ModelS, r: &Solid) -> String {
    let mut o = dxf_head();
    let ly = slug(&m.nm);
    for t in &r.t {
        let (a, b, c) = (r.v[t[0] as usize], r.v[t[1] as usize], r.v[t[2] as usize]);
        for (k, v) in [
            ("0", "3DFACE".to_string()),
            ("8", ly.clone()),
            ("10", f3(a[0])),
            ("20", f3(a[1])),
            ("30", f3(a[2])),
            ("11", f3(b[0])),
            ("21", f3(b[1])),
            ("31", f3(b[2])),
            ("12", f3(c[0])),
            ("22", f3(c[1])),
            ("32", f3(c[2])),
            ("13", f3(c[0])),
            ("23", f3(c[1])),
            ("33", f3(c[2])),
        ] {
            o.push(k.into());
            o.push(v);
        }
    }
    o.extend(["0", "ENDSEC", "0", "EOF"].iter().map(|s| s.to_string()));
    crlf(&o)
}

/// string penampang sebagai polyline 3D
pub fn dxf_string(m: &ModelS) -> String {
    let mut o = dxf_head();
    let ly = format!("{}_STRING", slug(&m.nm));
    let mut s: Vec<&StrM> = m.s.iter().collect();
    s.sort_by(|a, b| a.o.partial_cmp(&b.o).unwrap_or(std::cmp::Ordering::Equal));
    for st in s {
        o.extend(["0", "POLYLINE", "8", &ly, "66", "1", "10", "0", "20", "0", "30", "0", "70", "9"].iter().map(|s| s.to_string()));
        for p in &st.pts {
            let w = w3(m, st.o, *p);
            o.extend(["0".into(), "VERTEX".into(), "8".into(), ly.clone(), "10".into(), f3(w[0]), "20".into(), f3(w[1]), "30".into(), f3(w[2]), "70".into(), "32".into()]);
        }
        o.extend(["0", "SEQEND", "8", &ly].iter().map(|s| s.to_string()));
    }
    o.extend(["0", "ENDSEC", "0", "EOF"].iter().map(|s| s.to_string()));
    crlf(&o)
}

/// Surpac .str + .dtm (`sdate` = "22-Dec-26")
pub fn str_dtm(m: &ModelS, r: &Solid, sdate: &str) -> (String, String) {
    let sn = slug(&m.nm).to_lowercase();
    let mut s = vec![format!("{sn},{sdate},,"), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into()];
    for q in &r.v {
        s.push(format!("1, {}, {}, {},", f3(q[1]), f3(q[0]), f3(q[2])));
    }
    s.push("0, 0.000, 0.000, 0.000,".into());
    s.push("0, 0.000, 0.000, 0.000, END".into());
    use std::collections::HashMap;
    let key = |a: u32, b: u32| if a < b { (a, b) } else { (b, a) };
    let mut e: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (ti, a) in r.t.iter().enumerate() {
        for (x, y) in [(a[0], a[1]), (a[1], a[2]), (a[2], a[0])] {
            e.entry(key(x, y)).or_default().push(ti);
        }
    }
    let mut d = vec![
        format!("{sn}.str,{sdate},,"),
        "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into(),
        "OBJECT, 1,".into(),
        format!("TRISOLATION, 1, neighbours=yes,validated=true,closed={}", if r.open > 0 || r.nm > 0 { "no" } else { "yes" }),
    ];
    for (ti, a) in r.t.iter().enumerate() {
        let nb: Vec<String> = [(a[0], a[1]), (a[1], a[2]), (a[2], a[0])].iter().map(|(x, y)| e[&key(*x, *y)].iter().find(|q| **q != ti).map(|q| q + 1).unwrap_or(0).to_string()).collect();
        d.push(format!("{}, {}, {}, {}, {},", ti + 1, a[0] + 1, a[1] + 1, a[2] + 1, nb.join(", ")));
    }
    d.push("END".into());
    (crlf(&s), crlf(&d))
}

/// `sdate`: "22-Dec-26"
pub fn sdate(tahun: i32, bulan: u32, hari: u32) -> String {
    const B: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{:02}-{}-{:02}", hari, B[(bulan as usize + 11) % 12], tahun.rem_euclid(100))
}

// ---------------- boolean (tahap 2: cabang → induk, potong topografi, potong bidang struktur) ----------------

/// hasil boolean solid induk
#[derive(Clone, Debug, Default)]
pub struct HasilBool {
    /// verteks absolut + segitiga (semua bagian digabung, besar dulu)
    pub v: Vec<[f64; 3]>,
    pub t: Vec<[u32; 3]>,
    pub vol: f64,
    /// jumlah bagian terhubung (0 = hasil kosong)
    pub nb: usize,
    /// keterangan (`M.bst`)
    pub bst: String,
    /// cabang yang menjadi bagian terpisah dari induk (`msBagian`)
    pub pisah: Vec<String>,
}

/// `msBoolNeed`
pub fn bool_perlu(m: &ModelS, semua: &[ModelS]) -> bool {
    m.par.is_none() && (semua.iter().any(|k| k.par == Some(m.id) && k.id != m.id && !k.s.is_empty()) || m.clip_topo || m.clip_pl.as_ref().and_then(|c| c.get("sid")).is_some_and(|s| !s.is_null() && s != ""))
}

/// bidang potong (`plOf`): normal satuan ke atas, titik, nama
pub fn bidang_potong(q: &[[f64; 3]; 4], p: [f64; 3], nm: &str) -> Option<([f64; 3], [f64; 3], String)> {
    let a = [q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]];
    let b = [q[3][0] - q[0][0], q[3][1] - q[0][1], q[3][2] - q[0][2]];
    let mut n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let l = crate::analisis::hypot3(n[0], n[1], n[2]);
    if l < 1e-9 {
        return None;
    }
    n = n.map(|v| v / l);
    if n[2] < -1e-6 || (n[2].abs() < 1e-6 && n[0] < 0.0) {
        n = n.map(|v| -v);
    }
    Some((n, p, nm.to_string()))
}

/// `topoFlat`: badan di bawah topografi (TIN diekstrusi ke bawah sampai min(z) − 200) di sekitar bbox (± 60 m)
pub fn badan_topo(tin: &crate::tin::Tin, bb: [f64; 5]) -> Option<crate::csg::Mesh> {
    let m = 60.0;
    let (xx, yy, zz) = (&tin.x, &tin.y, &tin.z);
    let mut keep: Vec<[usize; 3]> = Vec::new();
    for c in tin.t.chunks(3) {
        let (a, b, d) = (c[0] as usize, c[1] as usize, c[2] as usize);
        let x0 = xx[a].min(xx[b]).min(xx[d]);
        let x1 = xx[a].max(xx[b]).max(xx[d]);
        let y0 = yy[a].min(yy[b]).min(yy[d]);
        let y1 = yy[a].max(yy[b]).max(yy[d]);
        if x1 < bb[0] - m || x0 > bb[1] + m || y1 < bb[2] - m || y0 > bb[3] + m {
            continue;
        }
        keep.push([a, b, d]);
    }
    if keep.is_empty() {
        return None;
    }
    use std::collections::HashMap;
    let mut map: HashMap<usize, u32> = HashMap::new();
    let mut v: Vec<[f64; 3]> = Vec::new();
    let mut zmin = 1e18f64;
    let mut tri: Vec<[u32; 3]> = Vec::new();
    for k in &keep {
        let mut q = [0u32; 3];
        for i in 0..3 {
            q[i] = *map.entry(k[i]).or_insert_with(|| {
                v.push([xx[k[i]], yy[k[i]], zz[k[i]]]);
                zmin = zmin.min(zz[k[i]]);
                (v.len() - 1) as u32
            });
        }
        let (a, b, c) = (v[q[0] as usize], v[q[1] as usize], v[q[2] as usize]);
        let cr = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if cr.abs() < 1e-9 {
            continue;
        }
        tri.push(if cr > 0.0 { q } else { [q[0], q[2], q[1]] });
    }
    let zb = zmin.min(bb[4]) - 200.0;
    let n0 = v.len() as u32;
    for i in 0..n0 as usize {
        v.push([v[i][0], v[i][1], zb]);
    }
    let mut e: HashMap<(u32, u32), u32> = HashMap::new();
    for t in &tri {
        for s in 0..3 {
            *e.entry((t[s], t[(s + 1) % 3])).or_default() += 1;
        }
    }
    let mut t2: Vec<[u32; 3]> = Vec::new();
    for t in &tri {
        t2.push(*t);
        t2.push([t[0] + n0, t[2] + n0, t[1] + n0]);
        for s in 0..3 {
            let (a, b) = (t[s], t[(s + 1) % 3]);
            if !e.contains_key(&(b, a)) {
                t2.push([b, a, a + n0]);
                t2.push([b, a + n0, b + n0]);
            }
        }
    }
    Some(crate::csg::Mesh { v, t: t2 })
}

/// `MFB._pusat`: rata-rata tiap verteks ke-5
fn pusat(l: &[&Solid]) -> [f64; 3] {
    let (mut c, mut n) = ([0.0; 3], 0.0);
    for m in l {
        for q in m.v.iter().step_by(5) {
            for i in 0..3 {
                c[i] += q[i];
            }
            n += 1.0;
        }
    }
    if n > 0.0 { c.map(|v| v / n) } else { c }
}

/// `run(M)`: union induk + cabang, potong topografi / bidang. `kids` = solid cabang (sudah dibangun, ujung otomatis),
/// `topo` = TIN topografi aktif pertama (bila clipTopo), `bidang` = bidang struktur (n satuan ke atas, titik, nama)
pub fn bool_run(m: &ModelS, induk: &Solid, kids: &[(String, Solid)], topo: Option<&crate::tin::Tin>, bidang: Option<([f64; 3], [f64; 3], String)>) -> HasilBool {
    use crate::csg::{self, Mesh};
    let mut l: Vec<(&str, &Solid)> = vec![(m.nm.as_str(), induk)];
    l.extend(kids.iter().map(|(n, s)| (n.as_str(), s)));
    let c = pusat(&l.iter().map(|x| x.1).collect::<Vec<_>>());
    let ke = |s: &Solid| Mesh { v: s.v.iter().map(|p| [p[0] - c[0], p[1] - c[1], p[2] - c[2]]).collect(), t: s.t.clone() }.keluar();
    let ms: Vec<Mesh> = l.iter().map(|x| ke(x.1)).collect();
    let mut u = ms[0].clone();
    for x in &ms[1..] {
        u = csg::union(&u, x);
    }
    let mut info: Vec<String> = Vec::new();
    if l.len() > 1 {
        info.push(format!("union {} solid", l.len()));
    }
    let mut bb: [f64; 5] = [1e18, -1e18, 1e18, -1e18, 1e18];
    for x in &l {
        for p in &x.1.v {
            bb[0] = bb[0].min(p[0]);
            bb[1] = bb[1].max(p[0]);
            bb[2] = bb[2].min(p[1]);
            bb[3] = bb[3].max(p[1]);
            bb[4] = bb[4].min(p[2]);
        }
    }
    if m.clip_topo {
        match topo.and_then(|t| badan_topo(t, bb)) {
            None => info.push("topografi aktif tidak ada / tidak menutupi solid".into()),
            Some(tf) => {
                let t = tf.geser([-c[0], -c[1], -c[2]]).keluar();
                u = csg::intersect(&u, &t);
                info.push("dipotong topografi".into());
            }
        }
    }
    let sid = m.clip_pl.as_ref().and_then(|c| c.get("sid")).filter(|s| !s.is_null() && *s != "");
    if sid.is_some() {
        match bidang {
            None => info.push("bidang struktur tidak ditemukan".into()),
            Some((n, p, nm)) => {
                let atas = m.clip_pl.as_ref().and_then(|c| c.get("side")).and_then(|s| s.as_str()) == Some("atas");
                let sg = if atas { 1.0 } else { -1.0 };
                let n = n.map(|v| v * sg);
                let off = n[0] * (p[0] - c[0]) + n[1] * (p[1] - c[1]) + n[2] * (p[2] - c[2]);
                u = csg::potong_bidang(&u, n, off);
                info.push(format!("dipotong bidang {nm} (sisi {})", if sg > 0.0 { "atas" } else { "bawah" }));
            }
        }
    }
    let (bodies, buang) = csg::pecah(&u);
    if bodies.is_empty() {
        return HasilBool { bst: format!("{} → hasil kosong", info.join(" · ")), ..Default::default() };
    }
    let mut h = HasilBool::default();
    for (b, vol) in &bodies {
        let o = h.v.len() as u32;
        h.v.extend(b.v.iter().map(|p| [p[0] + c[0], p[1] + c[1], p[2] + c[2]]));
        h.t.extend(b.t.iter().map(|t| [t[0] + o, t[1] + o, t[2] + o]));
        h.vol += vol;
    }
    h.nb = bodies.len();
    if bodies.len() > 1 && l.len() > 1 {
        h.pisah = bagian(&l, &bodies, c);
    }
    h.bst = format!("{} · {} bagian{}", info.join(" · "), bodies.len(), if buang > 0 { format!(" ({buang} serpihan dibuang)") } else { String::new() });
    h
}

/// `msBagian`: cabang yang mayoritas titiknya paling dekat ke bagian lain dari bagian induk
fn bagian(l: &[(&str, &Solid)], b: &[(crate::csg::Mesh, f64)], c: [f64; 3]) -> Vec<String> {
    let near = |x: f64, y: f64, z: f64| {
        let (mut bk, mut bd) = (0, 1e18);
        for (k, (m, _)) in b.iter().enumerate() {
            let st = 1usize.max(m.v.len() / 4000);
            for q in m.v.iter().step_by(st) {
                let (dx, dy, dz) = (q[0] + c[0] - x, q[1] + c[1] - y, q[2] + c[2] - z);
                let d = dx * dx + dy * dy + dz * dz;
                if d < bd {
                    bd = d;
                    bk = k;
                }
            }
        }
        bk
    };
    let own: Vec<usize> = l
        .iter()
        .map(|(_, f)| {
            let st = 1usize.max(f.v.len() / 40);
            let mut cnt = vec![0usize; b.len()];
            for q in f.v.iter().step_by(st) {
                cnt[near(q[0], q[1], q[2])] += 1;
            }
            let mx = *cnt.iter().max().unwrap();
            cnt.iter().position(|x| *x == mx).unwrap()
        })
        .collect();
    l.iter().enumerate().filter(|(i, _)| *i > 0 && own[*i] != own[0]).map(|(_, x)| x.0.to_string()).collect()
}

// ---------------- kerangka penampang aktif (`sameFrame`, `curO`, `aSh`, `strHere`, `ghosts`) ----------------
use crate::penampang::{Mode, Sayatan};

fn mode_q(q: &Sayatan) -> &'static str {
    if q.m == Mode::Level { "h" } else { "v" }
}

/// penampang sejajar dengan kerangka solid
pub fn sama_kerangka(m: &ModelS, q: &Sayatan) -> bool {
    if m.s.is_empty() {
        return true;
    }
    if m.m.as_deref() != Some(mode_q(q)) {
        return false;
    }
    if q.m == Mode::Level {
        return true;
    }
    ((((m.az - q.azd) % 360.0) + 540.0) % 360.0 - 180.0).abs() < 0.01
}
/// `o` penampang aktif di kerangka solid
pub fn cur_o(m: &ModelS, q: &Sayatan) -> f64 {
    if q.m == Mode::Level {
        return q.rl;
    }
    let (_, nr) = az_v(m.az);
    let qr = q.nr();
    let (cx, cy) = (q.e + qr[0] * q.off, q.n + qr[1] * q.off);
    (cx - m.e) * nr[0] + (cy - m.n) * nr[1]
}
/// geser sepanjang garis penampang (koordinat x kanvas → x model = x + aSh)
pub fn a_sh(m: &ModelS, q: &Sayatan) -> f64 {
    if q.m == Mode::Level {
        return 0.0;
    }
    let (u, _) = az_v(m.az);
    (q.e - m.e) * u[0] + (q.n - m.n) * u[1]
}
pub fn tol_o(q: &Sayatan) -> f64 {
    0.05f64.max(if q.t != 0.0 { q.t } else { 1.0 } * 0.5)
}
/// indeks string solid di penampang aktif
pub fn str_di(m: &ModelS, q: &Sayatan) -> Option<usize> {
    if !sama_kerangka(m, q) || m.s.is_empty() {
        return None;
    }
    let oc = cur_o(m, q);
    let (mut bi, mut bd) = (0, 1e18);
    for (i, s) in m.s.iter().enumerate() {
        let d = (s.o - oc).abs();
        if d < bd {
            bd = d;
            bi = i;
        }
    }
    (bd <= tol_o(q)).then_some(bi)
}
/// string tetangga terdekat di kiri & kanan penampang aktif (bayangan)
pub fn bayangan(m: &ModelS, q: &Sayatan) -> Vec<usize> {
    if !sama_kerangka(m, q) {
        return vec![];
    }
    let (oc, t) = (cur_o(m, q), tol_o(q));
    let (mut lo, mut hi): (Option<usize>, Option<usize>) = (None, None);
    for (i, s) in m.s.iter().enumerate() {
        if s.o < oc - t && lo.is_none_or(|j| s.o > m.s[j].o) {
            lo = Some(i);
        }
        if s.o > oc + t && hi.is_none_or(|j| s.o < m.s[j].o) {
            hi = Some(i);
        }
    }
    [lo, hi].into_iter().flatten().collect()
}
/// `setFrame`: kerangka solid dari penampang aktif (string pertama)
pub fn pasang_kerangka(m: &mut ModelS, q: &Sayatan) {
    m.m = Some(mode_q(q).into());
    if q.m == Mode::Vertikal {
        m.az = q.azd;
        m.e = q.e;
        m.n = q.n;
    }
}
/// penampang yang menampilkan string `s` (`goSec`)
pub fn sayatan_string(m: &ModelS, s: &StrM, q: &Sayatan) -> Sayatan {
    let mut r = q.clone();
    if m.m.as_deref() == Some("h") {
        r.m = Mode::Level;
        r.rl = s.o;
    } else {
        r.m = Mode::Vertikal;
        r.azd = (m.az * 1000.0).round() / 1000.0;
        r.e = (m.e * 1000.0).round() / 1000.0;
        r.n = (m.n * 1000.0).round() / 1000.0;
        r.off = s.o;
    }
    r.nm.clear();
    r
}
/// model baru (`newModel`)
pub fn model_baru(l: &Pemodelan, nm: Option<String>) -> ModelS {
    ModelS { id: l.id_baru(), nm: nm.unwrap_or_else(|| format!("Solid {}", l.l.len() + 1)), col: PAL[l.l.len() % PAL.len()].into(), ..Default::default() }
}


/// nama solid cabang berikutnya (`cabangBaru`): induk + "-" + huruf urut (A, B, …)
pub fn nama_cabang(l: &[ModelS], root: &ModelS) -> String {
    let n = l.iter().filter(|m| m.par == Some(root.id)).count();
    format!("{}-{}", root.nm, (b'A' + (n % 26) as u8) as char)
}

/// string sumber untuk alat Salin: bayangan di sisi arah langkah terakhir (`arah` > 0 = datang dari o lebih kecil)
pub fn pilih_salin(m: &ModelS, q: &Sayatan, arah: f64) -> Option<usize> {
    let gh = bayangan(m, q);
    let oc = cur_o(m, q);
    match gh.len() {
        0 => None,
        1 => Some(gh[0]),
        _ => {
            let (a, b) = (gh[0], gh[1]);
            Some(if arah > 0.0 { if m.s[a].o < oc { a } else { b } } else if m.s[a].o > oc { a } else { b })
        }
    }
}

/// ukur (`ukurTeks`): (jarak, Δmendatar, Δtegak, kemiringan °, sudut di titik 2 °)
pub fn ukur(p: &[[f64; 2]]) -> Option<(f64, f64, f64, f64, Option<f64>)> {
    if p.len() < 2 {
        return None;
    }
    let (a, b) = (p[0], p[1]);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let dip = dy.abs().atan2(dx.abs()).to_degrees();
    let ang = p.get(2).map(|c| {
        let (v1, v2) = ([a[0] - b[0], a[1] - b[1]], [c[0] - b[0], c[1] - b[1]]);
        let l = v1[0].hypot(v1[1]) * v2[0].hypot(v2[1]);
        ((v1[0] * v2[0] + v1[1] * v2[1]) / if l > 0.0 { l } else { 1.0 }).clamp(-1.0, 1.0).acos().to_degrees()
    });
    Some((dx.hypot(dy), dx.abs(), dy.abs(), dip, ang))
}

#[cfg(test)]
mod uji_kerangka {
    use super::*;

    #[test]
    fn kerangka_string_penampang() {
        let q = Sayatan { m: Mode::Vertikal, e: 1000.0, n: 2000.0, azd: 90.0, off: 0.0, t: 5.0, ..Default::default() };
        let mut m = ModelS::default();
        assert!(sama_kerangka(&m, &q));
        pasang_kerangka(&mut m, &q);
        m.s = vec![StrM { o: 0.0, pts: vec![[0.0, 0.0]; 3], ..Default::default() }, StrM { o: 10.0, ..Default::default() }, StrM { o: -10.0, ..Default::default() }];
        assert_eq!(str_di(&m, &q), Some(0));
        // geser 10 m ke arah nr (az 90 → nr = (0, −1)): string kedua
        let mut q2 = q.clone();
        q2.off = 10.0;
        assert!((cur_o(&m, &q2) - 10.0).abs() < 1e-9);
        assert_eq!(str_di(&m, &q2), Some(1));
        q2.off = 5.0;
        assert_eq!(str_di(&m, &q2), None);
        assert_eq!(bayangan(&m, &q2), vec![0, 1]);
        // pusat bergeser sepanjang garis: aSh
        let mut q3 = q.clone();
        q3.e = 1030.0;
        assert!((a_sh(&m, &q3) - 30.0).abs() < 1e-9);
        // azimut beda → tidak sejajar; level tidak sejajar dengan vertikal
        q3.azd = 45.0;
        assert!(!sama_kerangka(&m, &q3));
        assert!(!sama_kerangka(&m, &Sayatan { m: Mode::Level, ..q.clone() }));
        let r = sayatan_string(&m, &m.s[1], &q3);
        assert_eq!((r.azd, r.e, r.off), (90.0, 1000.0, 10.0));
    }

    #[test]
    fn studio_cabang_salin_ukur() {
        let q = Sayatan { m: Mode::Vertikal, e: 1000.0, n: 2000.0, azd: 90.0, off: 5.0, t: 5.0, ..Default::default() };
        let root = ModelS { id: 1, nm: "Vein".into(), ..Default::default() };
        let mut l = vec![root.clone()];
        assert_eq!(nama_cabang(&l, &root), "Vein-A");
        l.push(ModelS { id: 2, nm: "Vein-A".into(), par: Some(1), ..Default::default() });
        assert_eq!(nama_cabang(&l, &root), "Vein-B");
        // salin: string di o=0 dan o=10, posisi kini o=5 → maju (+) ambil 0, mundur (−) ambil 10
        let mut m = ModelS::default();
        pasang_kerangka(&mut m, &Sayatan { off: 0.0, ..q.clone() });
        m.s = vec![StrM { o: 10.0, ..Default::default() }, StrM { o: 0.0, ..Default::default() }];
        assert_eq!(m.s[pilih_salin(&m, &q, 1.0).unwrap()].o, 0.0);
        assert_eq!(m.s[pilih_salin(&m, &q, -1.0).unwrap()].o, 10.0);
        // ukur: 3-4-5, sudut siku
        let (d, dx, dy, dip, an) = ukur(&[[0.0, 0.0], [3.0, 4.0], [3.0 + 4.0, 4.0 - 3.0]]).unwrap();
        assert!((d - 5.0).abs() < 1e-12 && dx == 3.0 && dy == 4.0);
        assert!((dip - 53.130102).abs() < 1e-5);
        assert!((an.unwrap() - 90.0).abs() < 1e-9);
        assert!(ukur(&[[0.0, 0.0]]).is_none());
    }
}

/// nama ujung solid (`namaUjung`): (singkat, keterangan)
pub fn nama_ujung(m: &ModelS, e: usize) -> (String, String) {
    const ARAH: [&str; 8] = ["utara", "timur laut", "timur", "tenggara", "selatan", "barat daya", "barat", "barat laut"];
    const SING: [&str; 8] = ["U", "TL", "T", "TG", "S", "BD", "B", "BL"];
    match m.m.as_deref() {
        _ if m.s.is_empty() => (if e == 1 { "akhir" } else { "awal" }.into(), if e == 1 { "Ujung string terakhir" } else { "Ujung string pertama" }.into()),
        None => (if e == 1 { "akhir" } else { "awal" }.into(), if e == 1 { "Ujung string terakhir" } else { "Ujung string pertama" }.into()),
        Some("h") => (if e == 1 { "atas" } else { "bawah" }.into(), if e == 1 { "Ujung atas: string Level (RL) tertinggi" } else { "Ujung bawah: string Level (RL) terendah" }.into()),
        _ => {
            let a = ((m.az + if e == 1 { 90.0 } else { 270.0 }) % 360.0 + 360.0) % 360.0;
            let k = ((a / 45.0).round() as usize) % 8;
            (SING[k].into(), format!("Ujung {}: string penampang paling {}", ARAH[k], ARAH[k]))
        }
    }
}

#[cfg(test)]
mod uji_info_solid {
    use super::*;

    fn kotak(o: f64, x0: f64, x1: f64, y0: f64, y1: f64) -> StrM {
        StrM { o, pts: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]], ..Default::default() }
    }

    #[test]
    fn kerapatan_spasi_dan_tebal_median() {
        let mut m = ModelS::default();
        m.s = vec![kotak(0.0, 0.0, 10.0, 0.0, 2.0)];
        assert_eq!(kerapatan(&m), None);
        m.s.push(kotak(20.0, 0.0, 10.0, 0.0, 2.0));
        m.s.push(kotak(60.0, 0.0, 10.0, 0.0, 4.0));
        let (sp, tb) = kerapatan(&m).unwrap();
        // spasi 20 & 40 → median 30; tebal 2·20/24, 2·20/24, 2·40/28 → median 1,667
        assert!((sp - 30.0).abs() < 1e-9);
        assert!((tb - 40.0 / 24.0).abs() < 1e-9);
    }

    #[test]
    fn perpanjang_cabang_terpisah() {
        let mut p = ModelS { id: 1, nm: "QV".into(), m: Some("v".into()), az: 90.0, ..Default::default() };
        p.s = vec![kotak(0.0, -20.0, 20.0, 90.0, 100.0), kotak(20.0, -20.0, 20.0, 90.0, 100.0)];
        let mut k = ModelS { id: 2, nm: "QVB".into(), par: Some(1), m: Some("v".into()), az: 90.0, ..Default::default() };
        k.s = vec![kotak(40.0, -5.0, 5.0, 50.0, 52.0), kotak(50.0, -5.0, 5.0, 50.0, 52.0)];
        let lain = ModelS { id: 3, nm: "Lain".into(), ..Default::default() };
        let mut l = vec![p, k, lain];
        assert!(perpanjang(&mut l, 1, &["Tidak ada".into()]).is_empty());
        assert_eq!(perpanjang(&mut l, 1, &["QVB".into()]), vec!["QVB".to_string()]);
        let k = &l[1];
        let e = k.cap_auto.as_ref().unwrap().e.max(0) as usize;
        assert_eq!(k.cap_e[e].as_deref(), Some("terus"));
        assert!(k.cap_m);
        let d1 = k.capd_e[e].unwrap();
        // kedua kali: +5 m lagi dari nilai sekarang
        perpanjang(&mut l, 1, &["QVB".into()]);
        assert!((l[1].capd_e[e].unwrap() - (d1 + 5.0)).abs() < 1e-9);
    }

    #[test]
    fn miring_lubang_landai_memotong_vein_datar() {
        let q = Sayatan { m: Mode::Vertikal, e: 1000.0, n: 2000.0, azd: 90.0, off: 0.0, t: 5.0, ..Default::default() };
        let mut m = ModelS::default();
        pasang_kerangka(&mut m, &q);
        m.s = vec![kotak(0.0, -20.0, 20.0, 98.0, 102.0)];
        let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
        let mut seg = Vec::new();
        // lubang landai 30° di bidang sayatan, segmen 1 m
        for i in 0..40 {
            let a = [985.0 + c * i as f64, 2000.0, 110.0 - s * i as f64];
            let b = [985.0 + c * (i + 1) as f64, 2000.0, 110.0 - s * (i + 1) as f64];
            seg.push(("LANDAI".to_string(), i, a, b));
        }
        // lubang tegak: tidak miring (f = 1)
        for i in 0..20 {
            seg.push(("TEGAK".to_string(), i, [1005.0, 2000.0, 110.0 - i as f64], [1005.0, 2000.0, 109.0 - i as f64]));
        }
        let r = miring(&m, &q, &seg);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, "LANDAI");
        assert!((r[0].f - 2.0).abs() < 1e-6, "f = {}", r[0].f);
        // titik tengah z = 110 − 0,5·(i + 0,5) di 97,5..102,5 (buffer 0,5): i = 15..24 → 10 m → tebal 5
        assert!((r[0].tb - 5.0).abs() < 1e-6, "tb = {}", r[0].tb);
        // penampang lain kerangka: kosong
        let q2 = Sayatan { azd: 0.0, ..q.clone() };
        assert!(miring(&m, &q2, &seg).is_empty());
    }
}
