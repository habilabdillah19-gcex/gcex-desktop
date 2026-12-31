//! Studio Implisit (HTML Ore Works 0.29+ / Geomodeller Vein GC-Ex): domain, flag interval bor, selubung (halo),
//! kontak HW / FW, string kontrol, lajur splay (string tertutup), titik masukan RBF, serap wireframe, tarik otomatis,
//! ekspor. Mesin permukaan / solid ada di [`crate::implisit_mesin`].
//!
//! Disimpan di blok `pemodelan` kunci `implisit` (`msSave` v2).
use crate::implisit_mesin::{self as mesin, Kontak, Param, Struk, Titik, P4};
use crate::model::Iv;
use crate::penampang::{Mode, Sayatan};
use indexmap::IndexMap;
use serde_json::{json, Map, Value as J};
use std::collections::{HashMap, HashSet};

pub const WARNA: [&str; 10] = ["#d81b60", "#1e88e5", "#43a047", "#fb8c00", "#8e24aa", "#00897b", "#6d4c41", "#3949ab", "#c0ca33", "#5e35b1"];

// ---------------- angka gaya JS ----------------

/// `+v` (Number): angka / string angka; selain itu NaN
pub fn num(v: Option<&J>) -> f64 {
    match v {
        Some(J::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(J::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
        Some(J::Bool(b)) => *b as i32 as f64,
        Some(J::Null) => 0.0,
        _ => f64::NAN,
    }
}

/// `+v||d`
pub fn num_or(v: Option<&J>, d: f64) -> f64 {
    let x = num(v);
    if x == 0.0 || x.is_nan() {
        d
    } else {
        x
    }
}

fn truthy(v: Option<&J>) -> bool {
    match v {
        None | Some(J::Null) => false,
        Some(J::Bool(b)) => *b,
        Some(J::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(J::String(s)) => !s.is_empty(),
        _ => true,
    }
}

fn id_of(v: Option<&J>) -> Option<i64> {
    match v {
        Some(J::Number(n)) => n.as_f64().map(|x| x as i64),
        Some(J::String(s)) => s.trim().parse::<f64>().ok().map(|x| x as i64),
        _ => None,
    }
}

/// urutan kunci objek JavaScript: kunci bilangan bulat (indeks array) menaik lebih dulu, lalu urutan sisip
pub fn kunci_js<'a, V>(m: &'a IndexMap<String, V>) -> Vec<&'a String> {
    let idx = |k: &str| -> Option<u32> {
        if k.is_empty() || (k.len() > 1 && k.starts_with('0')) || !k.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        k.parse::<u32>().ok().filter(|v| *v < u32::MAX)
    };
    let mut a: Vec<(&String, u32)> = m.keys().filter_map(|k| idx(k).map(|v| (k, v))).collect();
    a.sort_by_key(|x| x.1);
    let mut o: Vec<&String> = a.into_iter().map(|x| x.0).collect();
    o.extend(m.keys().filter(|k| idx(k).is_none()));
    o
}

/// `parseFloat(String(v).replace(',','.'))` berhingga
pub fn nilai(iv: &Iv, el: &str) -> Option<f64> {
    let s = match iv.v.get(el) {
        None | Some(J::Null) => return None,
        Some(J::String(s)) => s.clone(),
        Some(x) => x.to_string(),
    };
    crate::komposit::parse_float(&s.replacen(',', ".", 1)).filter(|x| x.is_finite())
}

pub fn teks_iv(iv: &Iv, kol: &str) -> String {
    match iv.v.get(kol) {
        None | Some(J::Null) => String::new(),
        Some(J::String(s)) => s.trim().to_string(),
        Some(x) => x.to_string().trim().to_string(),
    }
}

// ---------------- model ----------------

#[derive(Clone, Debug, PartialEq)]
pub struct Dom {
    pub id: i64,
    pub nm: String,
    pub col: String,
    pub par: Option<i64>,
    pub env: Option<i64>,
    pub env_o: Map<String, J>,
    pub p: Map<String, J>,
    pub vis: bool,
    pub eksak: Option<String>,
}

impl Dom {
    fn dari(j: &J) -> Dom {
        Dom {
            id: id_of(j.get("id")).unwrap_or(0),
            nm: j.get("nm").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            col: j.get("col").and_then(|v| v.as_str()).unwrap_or("#d81b60").to_string(),
            par: id_of(j.get("par")),
            env: id_of(j.get("env")),
            env_o: j.get("envO").and_then(|v| v.as_object()).cloned().unwrap_or_default(),
            p: j.get("p").and_then(|v| v.as_object()).cloned().unwrap_or_default(),
            // `vis:d.on!==false` lalu `vis` tersimpan menimpa
            vis: match j.get("vis") {
                Some(J::Bool(b)) => *b,
                _ => j.get("on") != Some(&J::Bool(false)),
            },
            eksak: j.get("eksak").and_then(|v| v.as_str()).map(String::from),
        }
    }
    fn json(&self) -> J {
        let mut o = Map::new();
        o.insert("id".into(), json!(self.id));
        o.insert("nm".into(), json!(self.nm));
        o.insert("col".into(), json!(self.col));
        o.insert("par".into(), json!(self.par));
        o.insert("env".into(), json!(self.env));
        if !self.env_o.is_empty() || self.env.is_some() {
            o.insert("envO".into(), J::Object(self.env_o.clone()));
        }
        o.insert("p".into(), J::Object(self.p.clone()));
        o.insert("vis".into(), json!(self.vis));
        if let Some(e) = &self.eksak {
            o.insert("eksak".into(), json!(e));
        }
        J::Object(o)
    }
    /// `imPar`
    pub fn param(&self) -> Param {
        let p = &self.p;
        let d = Param::default();
        let f = |k: &str, dv: f64| if p.contains_key(k) { num(p.get(k)) } else { dv };
        let b = |k: &str, dv: bool| match p.get(k) {
            None => dv,
            Some(v) => *v != J::Bool(false) && (k != "adp" || truthy(Some(v))),
        };
        let s = |k: &str, dv: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or(dv).to_string();
        Param {
            min_t: f("minT", d.min_t),
            pin_d: f("pinD", d.pin_d),
            aoi: match p.get("aoi") {
                None | Some(J::Null) => None,
                Some(J::String(s)) if s.trim().is_empty() => None,
                v => Some(num(v)),
            },
            res: f("res", d.res),
            smo: if matches!(p.get("smo"), None | Some(J::Null)) { 1.0 } else { num(p.get("smo")) },
            rob: b("rob", true),
            top: s("top", &d.top),
            ori: s("ori", &d.ori),
            dip: f("dip", d.dip),
            ddir: f("ddir", d.ddir),
            a_s: f("aS", d.a_s),
            a_d: f("aD", d.a_d),
            pitch: f("pitch", d.pitch),
            adp: truthy(p.get("adp")),
            adp_k: f("adpK", d.adp_k),
            join: b("join", true),
            join_d: if matches!(p.get("joinD"), None | Some(J::Null)) { 30.0 } else { num(p.get("joinD")) },
            src: s("src", &d.src),
            str_: b("str", true),
            str_r: f("strR", d.str_r),
            t_cap: match p.get("tCap") {
                None | Some(J::Null) => None,
                v => Some(num(v)),
            },
        }
    }
}

/// bidang string (`pl`)
#[derive(Clone, Debug, PartialEq)]
pub enum Bidang {
    V { az: f64, e: f64, n: f64, off: f64 },
    H { rl: f64 },
}

impl Bidang {
    fn dari(j: &J) -> Option<Bidang> {
        match j.get("m")?.as_str()? {
            "h" => Some(Bidang::H { rl: num(j.get("rl")) }),
            _ => Some(Bidang::V { az: num(j.get("az")), e: num(j.get("E")), n: num(j.get("N")), off: num(j.get("off")) }),
        }
    }
    fn json(&self) -> J {
        match self {
            Bidang::H { rl } => json!({"m": "h", "rl": rl}),
            Bidang::V { az, e, n, off } => json!({"m": "v", "az": az, "E": e, "N": n, "off": off}),
        }
    }
    /// `bidang(q)`
    pub fn dari_sayatan(q: &Sayatan) -> Bidang {
        match q.m {
            Mode::Level => Bidang::H { rl: q.rl },
            _ => Bidang::V { az: q.azd, e: q.e, n: q.n, off: q.off },
        }
    }
    /// `samaBidang`
    pub fn sama(&self, q: &Sayatan) -> bool {
        match (self, q.m) {
            (Bidang::H { rl }, Mode::Level) => (rl - q.rl).abs() < 0.01,
            (Bidang::V { az, e, n, off }, Mode::Vertikal) => {
                let da = (((az - q.azd) % 360.0 + 540.0) % 360.0 - 180.0).abs();
                if da > 0.01 && (da - 180.0).abs() > 0.01 {
                    return false;
                }
                let r = az.to_radians();
                let nr = [r.cos(), -r.sin()];
                let c = [e + nr[0] * off, n + nr[1] * off];
                q.dist(c[0], c[1], 0.0).abs() < 0.05
            }
            _ => false,
        }
    }
    /// sayatan untuk membuka string ini (`keBidang`)
    pub fn ke_sayatan(&self, q0: &Sayatan) -> Sayatan {
        let mut q = q0.clone();
        match self {
            Bidang::H { rl } => {
                q.m = Mode::Level;
                q.rl = *rl;
            }
            Bidang::V { az, e, n, off } => {
                q.m = Mode::Vertikal;
                q.azd = *az;
                q.e = *e;
                q.n = *n;
                q.off = *off;
            }
        }
        q.nm.clear();
        q
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StrK {
    pub id: i64,
    pub dom: i64,
    /// "HW" / "FW"
    pub role: String,
    pub name: String,
    pub pts: Vec<[f64; 3]>,
    pub vis: bool,
    pub pl: Option<Bidang>,
    pub src: Option<String>,
    pub ed: bool,
    pub auto: bool,
    pub tutup: bool,
}

impl StrK {
    fn dari(j: &J) -> StrK {
        StrK {
            id: id_of(j.get("id")).unwrap_or(0),
            dom: id_of(j.get("dom")).unwrap_or(0),
            role: j.get("role").and_then(|v| v.as_str()).unwrap_or("HW").to_string(),
            name: j.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            pts: j.get("pts").and_then(|v| v.as_array()).map(|a| a.iter().map(|p| [0, 1, 2].map(|i| num(p.get(i)))).collect()).unwrap_or_default(),
            vis: j.get("vis") != Some(&J::Bool(false)),
            pl: j.get("pl").and_then(Bidang::dari),
            src: j.get("src").and_then(|v| v.as_str()).map(String::from),
            ed: truthy(j.get("ed")),
            auto: truthy(j.get("auto")),
            tutup: truthy(j.get("tutup")),
        }
    }
    fn json(&self) -> J {
        let mut o = Map::new();
        o.insert("id".into(), json!(self.id));
        o.insert("dom".into(), json!(self.dom));
        o.insert("role".into(), json!(self.role));
        o.insert("name".into(), json!(self.name));
        o.insert("pts".into(), json!(self.pts));
        o.insert("vis".into(), json!(self.vis));
        if let Some(p) = &self.pl {
            o.insert("pl".into(), p.json());
        }
        if let Some(s) = &self.src {
            o.insert("src".into(), json!(s));
        }
        if self.ed {
            o.insert("ed".into(), json!(true));
        }
        if self.auto {
            o.insert("auto".into(), json!(true));
        }
        if self.tutup {
            o.insert("tutup".into(), json!(true));
        }
        J::Object(o)
    }
}

/// `IM.opt`
#[derive(Clone, Debug, PartialEq)]
pub struct Opsi {
    pub sg: f64,
    pub op: f64,
    pub auto: bool,
    pub uni: bool,
    pub el: String,
    pub cut: f64,
    pub min_l: f64,
    pub dil: f64,
    /// "all" / "slab"
    pub scope: String,
    pub keep: bool,
    pub live: bool,
    pub show_c: bool,
    pub str_merge: f64,
    pub lain: Map<String, J>,
}

impl Default for Opsi {
    fn default() -> Self {
        Opsi { sg: 2.6, op: 0.55, auto: true, uni: true, el: String::new(), cut: 0.5, min_l: 1.0, dil: 2.0, scope: "all".into(), keep: true, live: true, show_c: true, str_merge: 2.0, lain: Map::new() }
    }
}

impl Opsi {
    fn dari(j: Option<&J>) -> Opsi {
        let mut o = Opsi::default();
        let Some(m) = j.and_then(|v| v.as_object()) else { return o };
        for (k, v) in m {
            match k.as_str() {
                "sg" => o.sg = num(Some(v)),
                "op" => o.op = num(Some(v)),
                "auto" => o.auto = truthy(Some(v)),
                "uni" => o.uni = truthy(Some(v)),
                "el" => o.el = v.as_str().unwrap_or("").to_string(),
                "cut" => o.cut = num(Some(v)),
                "minL" => o.min_l = num(Some(v)),
                "dil" => o.dil = num(Some(v)),
                "scope" => o.scope = v.as_str().unwrap_or("all").to_string(),
                "keep" => o.keep = truthy(Some(v)),
                "live" => o.live = truthy(Some(v)),
                "showC" => o.show_c = truthy(Some(v)),
                "strMerge" => o.str_merge = num(Some(v)),
                _ => {
                    o.lain.insert(k.clone(), v.clone());
                }
            }
        }
        o
    }
    fn json(&self) -> J {
        let mut m = Map::new();
        for (k, v) in [
            ("sg", json!(self.sg)),
            ("op", json!(self.op)),
            ("auto", json!(self.auto)),
            ("uni", json!(self.uni)),
            ("el", json!(self.el)),
            ("cut", json!(self.cut)),
            ("minL", json!(self.min_l)),
            ("dil", json!(self.dil)),
            ("scope", json!(self.scope)),
            ("keep", json!(self.keep)),
            ("live", json!(self.live)),
            ("showC", json!(self.show_c)),
            ("strMerge", json!(self.str_merge)),
        ] {
            m.insert(k.into(), v);
        }
        for (k, v) in &self.lain {
            m.insert(k.clone(), v.clone());
        }
        J::Object(m)
    }
}

/// isi Studio Implisit (`IM`)
#[derive(Clone, Debug, PartialEq)]
pub struct Implisit {
    pub doms: Vec<Dom>,
    /// Hole_ID → [dari, sampai, domain]
    pub flags: IndexMap<String, Vec<[f64; 3]>>,
    /// selubung → Hole_ID → [dari, sampai]
    pub env_f: IndexMap<i64, IndexMap<String, Vec<[f64; 2]>>>,
    pub str: Vec<StrK>,
    pub opt: Opsi,
    pub nid: i64,
    pub sid: i64,
    pub act: Option<i64>,
    /// versi isi (naik tiap perubahan; tidak disimpan)
    pub ver: u64,
}

impl Default for Implisit {
    fn default() -> Self {
        Implisit { doms: Vec::new(), flags: IndexMap::new(), env_f: IndexMap::new(), str: Vec::new(), opt: Opsi::default(), nid: 1, sid: 1, act: None, ver: 0 }
    }
}

const ENVD: [(&str, f64); 4] = [("cut", 0.2), ("dil", 3.0), ("minL", 1.0), ("ext", 0.0)];

/// opsi selubung (`envO`)
#[derive(Clone, Debug, PartialEq)]
pub struct OpsiEnv {
    pub cut: f64,
    pub dil: f64,
    pub min_l: f64,
    pub ext: f64,
    pub iso: bool,
    pub bridge: bool,
}

pub fn env_o(d: &Dom) -> OpsiEnv {
    let o = &d.env_o;
    let f = |k: &str| o.get(k).map(|v| num(Some(v))).unwrap_or(ENVD.iter().find(|x| x.0 == k).unwrap().1);
    OpsiEnv { cut: f("cut"), dil: f("dil"), min_l: f("minL"), ext: f("ext"), iso: truthy(o.get("iso")), bridge: o.get("bridge").map(|v| truthy(Some(v))).unwrap_or(true) }
}

/// lubang aktif untuk Studio Implisit: lintasan absolut + kedalaman kumulatif
#[derive(Clone, Debug)]
pub struct Bor {
    pub p: Vec<[f64; 3]>,
    pub cum: Vec<f64>,
}

impl Bor {
    pub fn baru(p: Vec<[f64; 3]>) -> Bor {
        let cum = crate::ekspor::cum_p(&p);
        Bor { p, cum }
    }
    pub fn max_d(&self) -> f64 {
        *self.cum.last().unwrap_or(&0.0)
    }
    /// `holePos`
    pub fn pos(&self, d: f64) -> Option<[f64; 3]> {
        let (p, c) = (&self.p, &self.cum);
        for i in 0..c.len().saturating_sub(1) {
            if d <= c[i + 1] + 1e-9 {
                let f = if c[i + 1] > c[i] { (d - c[i]) / (c[i + 1] - c[i]) } else { 0.0 };
                return Some([0, 1, 2].map(|k| p[i][k] + (p[i + 1][k] - p[i][k]) * f));
            }
        }
        p.last().copied()
    }
}

/// data project yang dipakai (`activeHoles`, `asActive`, `geoActive`, `STP`, topografi)
pub struct Ctx<'a> {
    pub bor: IndexMap<String, Bor>,
    pub asy: Vec<(&'a str, &'a Vec<Iv>)>,
    pub geo: Vec<(&'a str, &'a Vec<Iv>)>,
    /// titik struktur menyala bukan linear: E, N, Z, dip, dip azimuth
    pub stp: Vec<[f64; 5]>,
    pub topo: mesin::Topo<'a>,
}

impl<'a> Ctx<'a> {
    pub fn lubang(&self, id: &str) -> Option<&Bor> {
        self.bor.get(id).filter(|b| b.p.len() >= 2)
    }
    pub fn pos(&self, id: &str, d: f64) -> Option<[f64; 3]> {
        let b = self.lubang(id)?;
        b.pos(d.min(b.max_d()))
    }
    pub fn asy_of(&self, id: &str) -> &[Iv] {
        self.asy.iter().find(|x| x.0 == id).map(|x| x.1.as_slice()).unwrap_or(&[])
    }
    pub fn geo_of(&self, id: &str) -> &[Iv] {
        self.geo.iter().find(|x| x.0 == id).map(|x| x.1.as_slice()).unwrap_or(&[])
    }
    /// `ivLubang`: interval satuan flag (batas assay ∪ log geologi; tanpa keduanya per 1 m)
    pub fn iv_lubang(&self, id: &str) -> Vec<[f64; 2]> {
        let Some(l) = self.lubang(id) else { return Vec::new() };
        let md = l.max_d();
        let r3 = |x: f64| (x * 1000.0).round() / 1000.0;
        let mut b: Vec<f64> = vec![0.0, r3(md)];
        let tambah = |x: f64, b: &mut Vec<f64>| {
            if !b.contains(&x) {
                b.push(x);
            }
        };
        for q in self.asy_of(id).iter().chain(self.geo_of(id).iter()) {
            tambah(r3(q.f), &mut b);
            tambah(r3(q.t.min(md)), &mut b);
        }
        if b.len() <= 2 {
            let mut d = 1.0;
            while d < md {
                tambah(d, &mut b);
                d += 1.0;
            }
        }
        let mut s: Vec<f64> = b.into_iter().filter(|x| *x >= 0.0 && *x <= md + 1e-6).collect();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        s.windows(2).filter(|w| w[1] - w[0] > 1e-4).map(|w| [w[0], w[1]]).collect()
    }
    /// kolom assay (`kolomAs`) dari daftar kolom dataset menyala
    pub fn kolom_as(acols: &[String]) -> Vec<String> {
        let re = regex::Regex::new(r"(?i)^(hole|bhid|from|to|dari|ke)").unwrap();
        let mut o: Vec<String> = Vec::new();
        for c in acols {
            if !o.contains(c) && !re.is_match(c) {
                o.push(c.clone());
            }
        }
        o
    }
    /// `kodeDi`: kode di kolom geologi + jumlahnya (terbanyak dulu)
    pub fn kode_di(&self, kol: &str) -> Vec<(String, usize)> {
        let mut n: IndexMap<String, usize> = IndexMap::new();
        for (_, iv) in &self.geo {
            for x in iv.iter() {
                let v = teks_iv(x, kol);
                if v.is_empty() {
                    continue;
                }
                *n.entry(v).or_insert(0) += 1;
            }
        }
        let mut o: Vec<(String, usize)> = n.into_iter().collect();
        o.sort_by(|a, b| b.1.cmp(&a.1));
        o
    }
}

/// run interval (Hole_ID, dari, sampai)
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub id: String,
    pub f: f64,
    pub t: f64,
}

/// `gabungRun`
pub fn gabung_run(r: &[Run], gap: f64) -> Vec<Run> {
    let mut s = r.to_vec();
    s.sort_by(|a, b| a.id.cmp(&b.id).then(a.f.partial_cmp(&b.f).unwrap()));
    let mut o: Vec<Run> = Vec::new();
    for x in s {
        if let Some(l) = o.last_mut() {
            if l.id == x.id && x.f - l.t <= gap {
                l.t = l.t.max(x.t);
                continue;
            }
        }
        o.push(x);
    }
    o
}

/// `runsKadar` (GC-Ex gmAutoRuns): run kadar ≥ cut, dilusi internal ≤ dil, panjang minimum
pub fn runs_kadar(iv: &[Iv], el: &str, cut: f64, dil: f64, min_l: f64) -> Vec<[f64; 2]> {
    let mut a: Vec<(f64, f64, Option<f64>)> = iv.iter().map(|q| (q.f, q.t, nilai(q, el))).filter(|a| a.1 > a.0).collect();
    a.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    let mut r: Vec<[f64; 3]> = Vec::new();
    for x in &a {
        let v = x.2.unwrap_or(0.0);
        if v < cut {
            continue;
        }
        let l2 = x.1 - x.0;
        match r.last_mut() {
            Some(p) if x.0 - p[1] < 0.01 => {
                p[1] = x.1;
                p[2] += v * l2;
            }
            _ => r.push([x.0, x.1, v * l2]),
        }
    }
    let wm = |f: f64, t: f64| a.iter().filter(|x| x.0 >= f - 1e-6 && x.1 <= t + 1e-6).map(|x| x.2.unwrap_or(0.0) * (x.1 - x.0)).sum::<f64>();
    let mut m: Vec<[f64; 3]> = Vec::new();
    for x in r {
        if let Some(p) = m.last_mut() {
            let gp = x[0] - p[1];
            if gp <= dil + 1e-6 {
                let mm = p[2] + wm(p[1], x[0]) + x[2];
                if mm / (x[1] - p[0]) >= cut {
                    p[1] = x[1];
                    p[2] = mm;
                    continue;
                }
            }
        }
        m.push(x);
    }
    m.into_iter().filter(|r| r[1] - r[0] >= min_l - 1e-6 || r[2] >= min_l * cut).map(|r| [r[0], r[1]]).collect()
}

/// `mergeIv`
pub fn merge_iv(l: &[[f64; 2]], tol: f64) -> Vec<[f64; 2]> {
    let mut s = l.to_vec();
    s.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
    let mut o: Vec<[f64; 2]> = Vec::new();
    for r in s {
        match o.last_mut() {
            Some(l) if r[0] <= l[1] + tol => l[1] = l[1].max(r[1]),
            _ => o.push(r),
        }
    }
    o
}

/// `subIv`: L dikurangi V
pub fn sub_iv(l: &[[f64; 2]], v: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for r in l {
        let mut p = vec![*r];
        for x in v {
            let mut nx = Vec::new();
            for q in &p {
                if x[1] <= q[0] || x[0] >= q[1] {
                    nx.push(*q);
                    continue;
                }
                if x[0] > q[0] {
                    nx.push([q[0], x[0]]);
                }
                if x[1] < q[1] {
                    nx.push([x[1], q[1]]);
                }
            }
            p = nx;
        }
        out.extend(p.into_iter().filter(|q| q[1] - q[0] > 1e-6));
    }
    out
}

/// hasil `lajurPoli`: pasangan per posisi sapuan
#[derive(Clone, Debug)]
struct Pasang {
    hi: f64,
    lo: f64,
    hw: [f64; 3],
    fw: [f64; 3],
}

/// `lajurPoli`: string tertutup = batas vein (splay / Y / Triple Y) → lajur (HW atas, FW bawah)
fn lajur_poli(s: &StrK) -> Option<(usize, Vec<Vec<Pasang>>)> {
    let mut p = s.pts.clone();
    if p.len() > 2 {
        let (a, b) = (p[0], p[p.len() - 1]);
        if mesin::hyp3([a[0] - b[0], a[1] - b[1], a[2] - b[2]]) < 1e-6 {
            p.pop();
        }
    }
    if p.len() < 3 {
        return None;
    }
    let n = p.len();
    let (c, cm) = mesin::kovarians(&p);
    let (val, vec) = mesin::eig3(&cm);
    let mut ix = [0usize, 1, 2];
    ix.sort_by(|x, y| val[*y].partial_cmp(&val[*x]).unwrap());
    let ax = vec[ix[0]];
    let mut by = vec[ix[1]];
    if by[2] < -1e-9 || (by[2].abs() <= 1e-9 && by[0] + by[1] < 0.0) {
        by = by.map(|v| -v);
    }
    let pr = |a: [f64; 3], q: &[f64; 3]| a[0] * (q[0] - c[0]) + a[1] * (q[1] - c[1]) + a[2] * (q[2] - c[2]);
    let xs: Vec<f64> = p.iter().map(|q| pr(ax, q)).collect();
    let ys: Vec<f64> = p.iter().map(|q| pr(by, q)).collect();
    let x0 = xs.iter().cloned().fold(f64::INFINITY, f64::min);
    let x1 = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let ns = 40usize.max(400usize.min(((x1 - x0) / 0.5).ceil() as usize));
    let h = (x1 - x0) / ns as f64;
    let mut s_: Vec<Vec<Pasang>> = Vec::new();
    for k in 0..ns {
        let mut x = x0 + (k as f64 + 0.5) * h;
        for _ in 0..3 {
            let mut cr: Vec<(f64, [f64; 3])> = Vec::new();
            for i in 0..n {
                let j = (i + 1) % n;
                let (xa, xb) = (xs[i], xs[j]);
                if (xa - x) * (xb - x) < 0.0 || (xa == x && xb != x) {
                    let t = (x - xa) / (xb - xa);
                    cr.push((ys[i] + (ys[j] - ys[i]) * t, [0, 1, 2].map(|m| p[i][m] + (p[j][m] - p[i][m]) * t)));
                }
            }
            if cr.len() % 2 == 0 {
                cr.sort_by(|u, v| v.0.partial_cmp(&u.0).unwrap());
                let mut iv = Vec::new();
                let mut m = 0;
                while m + 1 < cr.len() {
                    iv.push(Pasang { hi: cr[m].0, lo: cr[m + 1].0, hw: cr[m].1, fw: cr[m + 1].1 });
                    m += 2;
                }
                if !iv.is_empty() {
                    s_.push(iv);
                }
                break;
            }
            x += h * 1e-3;
        }
    }
    if s_.is_empty() {
        return None;
    }
    // jumlah lajur: pasangan terbanyak yang menempati ≥ 6 % sapuan
    let mut cnt: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    for iv in &s_ {
        *cnt.entry(iv.len()).or_insert(0) += 1;
    }
    let mut mm = 1;
    for (c, v) in &cnt {
        if *c > mm && *v as f64 >= 4f64.max(0.06 * s_.len() as f64) {
            mm = *c;
        }
    }
    for iv in s_.iter_mut() {
        while iv.len() > mm {
            let (mut j, mut gb) = (0, 1e18);
            for m in 0..iv.len() - 1 {
                let gp = iv[m].lo - iv[m + 1].hi;
                if gp < gb {
                    gb = gp;
                    j = m;
                }
            }
            let g = Pasang { hi: iv[j].hi, lo: iv[j + 1].lo, hw: iv[j].hw, fw: iv[j + 1].fw };
            iv.splice(j..j + 2, [g]);
        }
    }
    let (mut bs, mut bl) = (0usize, 0usize);
    let mut k = 0;
    while k < s_.len() {
        if s_[k].len() != mm {
            k += 1;
            continue;
        }
        let mut e = k;
        while e < s_.len() && s_[e].len() == mm {
            e += 1;
        }
        if e - k > bl {
            bl = e - k;
            bs = k;
        }
        k = e;
    }
    let r0 = bs + (bl >> 1);
    let mut l: Vec<std::collections::VecDeque<Pasang>> = (0..mm).map(|_| std::collections::VecDeque::new()).collect();
    for dir in [1i64, -1] {
        let mut last: Vec<Option<Pasang>> = s_[r0].iter().cloned().map(Some).collect();
        let mut k = r0 as i64 + if dir > 0 { 0 } else { -1 };
        while k >= 0 && (k as usize) < s_.len() {
            let iv = &s_[k as usize];
            last = last
                .iter()
                .map(|a| {
                    let a = a.as_ref()?;
                    let (mut b, mut bo): (Option<&Pasang>, f64) = (None, -1e18);
                    for q in iv {
                        let o = a.hi.min(q.hi) - a.lo.max(q.lo);
                        let sc = if o > 0.0 { o } else { o - 1e6 };
                        if sc > bo {
                            bo = sc;
                            b = Some(q);
                        }
                    }
                    if let Some(bb) = b {
                        if bo < 0.0 && -(bo + 1e6) > (a.hi - a.lo).max(bb.hi - bb.lo) {
                            return None;
                        }
                    }
                    b.cloned()
                })
                .collect();
            for (j, q) in last.iter().enumerate() {
                if let Some(q) = q {
                    if dir > 0 {
                        l[j].push_back(q.clone());
                    } else {
                        l[j].push_front(q.clone());
                    }
                }
            }
            k += dir;
        }
    }
    Some((mm, l.into_iter().map(|d| d.into_iter().collect()).collect()))
}

/// lajur domain (`lajurDom`): H, W, titik tengah
#[derive(Clone, Debug, Default)]
pub struct Lajur {
    pub h: Vec<P4>,
    pub w: Vec<P4>,
    pub mid: Vec<[f64; 3]>,
}

impl Implisit {
    pub fn dari(j: &J) -> Implisit {
        let doms: Vec<Dom> = j.get("doms").and_then(|v| v.as_array()).map(|a| a.iter().map(Dom::dari).collect()).unwrap_or_default();
        let mut flags = IndexMap::new();
        if let Some(m) = j.get("flags").and_then(|v| v.as_object()) {
            for (k, v) in m {
                let l: Vec<[f64; 3]> = v.as_array().map(|a| a.iter().map(|x| [num(x.get(0)), num(x.get(1)), num(x.get(2))]).collect()).unwrap_or_default();
                flags.insert(k.clone(), l);
            }
        }
        let mut env_f = IndexMap::new();
        if let Some(m) = j.get("envF").and_then(|v| v.as_object()) {
            for (k, v) in m {
                let Ok(e) = k.parse::<i64>() else { continue };
                let mut h = IndexMap::new();
                if let Some(o) = v.as_object() {
                    for (hk, l) in o {
                        h.insert(hk.clone(), l.as_array().map(|a| a.iter().map(|x| [num(x.get(0)), num(x.get(1))]).collect()).unwrap_or_default());
                    }
                }
                env_f.insert(e, h);
            }
        }
        let str_: Vec<StrK> = j.get("str").and_then(|v| v.as_array()).map(|a| a.iter().map(StrK::dari).collect()).unwrap_or_default();
        let nid = id_of(j.get("nid")).filter(|v| *v != 0).unwrap_or(doms.len() as i64 + 1);
        let sid = id_of(j.get("sid")).filter(|v| *v != 0).unwrap_or(str_.len() as i64 + 1);
        Implisit { act: id_of(j.get("act")), doms, flags, env_f, str: str_, opt: Opsi::dari(j.get("opt")), nid, sid, ver: 0 }
    }

    /// `msSave` blok implisit; None bila kosong
    pub fn json(&self) -> Option<J> {
        if self.doms.is_empty() && self.flags.is_empty() {
            return None;
        }
        let mut fl = Map::new();
        for k in kunci_js(&self.flags) {
            fl.insert(k.clone(), json!(self.flags[k].iter().map(|x| json!([x[0], x[1], x[2] as i64])).collect::<Vec<_>>()));
        }
        let mut ef = Map::new();
        let mut ek: Vec<&i64> = self.env_f.keys().collect();
        ek.sort();
        for k in ek {
            let mut h = Map::new();
            for hk in kunci_js(&self.env_f[k]) {
                h.insert(hk.clone(), json!(self.env_f[k][hk]));
            }
            ef.insert(k.to_string(), J::Object(h));
        }
        Some(json!({
            "v": 2,
            "doms": self.doms.iter().map(|d| d.json()).collect::<Vec<_>>(),
            "flags": fl,
            "envF": ef,
            "str": self.str.iter().map(|s| s.json()).collect::<Vec<_>>(),
            "opt": self.opt.json(),
            "nid": self.nid,
            "sid": self.sid,
            "act": self.act,
        }))
    }

    pub fn dom(&self, id: i64) -> Option<&Dom> {
        self.doms.iter().find(|d| d.id == id)
    }
    pub fn dom_mut(&mut self, id: i64) -> Option<&mut Dom> {
        self.doms.iter_mut().find(|d| d.id == id)
    }
    /// `isKid`
    pub fn is_kid(&self, d: &Dom) -> bool {
        match d.par {
            Some(p) if p != d.id && d.env.is_none() => self.dom(p).is_some_and(|x| x.par.is_none()),
            _ => false,
        }
    }
    /// `isEnv`
    pub fn is_env(&self, d: &Dom) -> bool {
        d.env.is_some_and(|e| self.dom(e).is_some())
    }
    pub fn kids(&self, id: i64) -> Vec<i64> {
        self.doms.iter().filter(|d| d.par == Some(id) && d.env.is_none()).map(|d| d.id).collect()
    }
    /// `grup`: domain + cabangnya
    pub fn grup(&self, id: i64) -> Vec<i64> {
        let mut o = vec![id];
        o.extend(self.kids(id));
        o
    }
    /// akar grup (induk vein dari cabang / selubung)
    pub fn akar(&self, d: &Dom) -> i64 {
        if let Some(e) = d.env.filter(|e| self.dom(*e).is_some()) {
            return e;
        }
        if self.is_kid(d) {
            return d.par.unwrap();
        }
        d.id
    }

    /// `domBaru`
    pub fn dom_baru(&mut self, nm: Option<String>) -> i64 {
        let id = self.nid;
        self.nid += 1;
        let col = WARNA[((id - 1).rem_euclid(WARNA.len() as i64)) as usize].to_string();
        self.doms.push(Dom { id, nm: nm.unwrap_or_else(|| format!("Vein_{id}")), col, par: None, env: None, env_o: Map::new(), p: Map::new(), vis: true, eksak: None });
        self.act = Some(id);
        self.ver += 1;
        id
    }

    /// `selubungBaru`: selubung (halo) untuk vein akar; Err = sudah ada
    pub fn selubung_baru(&mut self, vid: i64) -> Result<i64, String> {
        let v = self.dom(vid).ok_or("domain tidak ada")?.clone();
        let r = if self.is_kid(&v) { self.dom(v.par.unwrap()).unwrap().clone() } else { v };
        if self.doms.iter().any(|x| x.env == Some(r.id)) {
            return Err(format!("Selubung {} sudah ada.", r.nm));
        }
        let id = self.dom_baru(Some(format!("{}_halo", r.nm)));
        let d = self.dom_mut(id).unwrap();
        d.col = "#90a4ae".into();
        d.env = Some(r.id);
        d.p.insert("minT".into(), json!(0.5));
        Ok(id)
    }

    /// `hapusDom` (wireframe dibuang oleh pemanggil)
    pub fn hapus_dom(&mut self, id: i64) {
        for l in self.flags.values_mut() {
            l.retain(|f| f[2] as i64 != id);
        }
        self.flags.retain(|_, l| !l.is_empty());
        self.env_f.shift_remove(&id);
        self.str.retain(|s| s.dom != id);
        self.doms.retain(|d| d.id != id);
        for d in self.doms.iter_mut() {
            if d.par == Some(id) {
                d.par = None;
            }
            if d.env == Some(id) {
                d.env = None;
            }
        }
        self.act = self.doms.first().map(|d| d.id);
        self.ver += 1;
    }

    /// `flagSet`: did None = hapus
    pub fn flag_set(&mut self, id: &str, f: f64, t: f64, did: Option<i64>) {
        if t.is_nan() || f.is_nan() || t <= f {
            return;
        }
        let l = self.flags.get(id).cloned().unwrap_or_default();
        let mut o: Vec<[f64; 3]> = Vec::new();
        for x in l {
            if x[1] <= f || x[0] >= t {
                o.push(x);
                continue;
            }
            if x[0] < f {
                o.push([x[0], f, x[2]]);
            }
            if x[1] > t {
                o.push([t, x[1], x[2]]);
            }
        }
        if let Some(d) = did {
            o.push([f, t, d as f64]);
        }
        o.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
        let mut m: Vec<[f64; 3]> = Vec::new();
        for x in o {
            match m.last_mut() {
                Some(l) if l[2] == x[2] && (l[1] - x[0]).abs() < 1e-6 => l[1] = x[1],
                _ => m.push(x),
            }
        }
        if m.is_empty() {
            self.flags.shift_remove(id);
        } else {
            self.flags.insert(id.to_string(), m);
        }
        self.ver += 1;
    }

    /// `flagAt`
    pub fn flag_at(&self, id: &str, d: f64) -> Option<i64> {
        self.flags.get(id)?.iter().find(|x| x[0] <= d && d < x[1]).map(|x| x[2] as i64)
    }

    /// interval vein (grup akar selubung) di lubang (`veinIv`)
    fn vein_iv(&self, d: &Dom, h: &str) -> Vec<[f64; 2]> {
        let Some(e) = d.env else { return Vec::new() };
        let g: HashSet<i64> = self.grup(e).into_iter().collect();
        let l: Vec<[f64; 2]> = self.flags.get(h).map(|l| l.iter().filter(|f| g.contains(&(f[2] as i64))).map(|f| [f[0], f[1]]).collect()).unwrap_or_default();
        merge_iv(&l, 0.01)
    }

    /// `haloSet`
    pub fn halo_set(&mut self, eid: i64, h: &str, f: f64, t: f64, on: bool) {
        let Some(d) = self.dom(eid).cloned() else { return };
        let vi = self.vein_iv(&d, h);
        let s = self.env_f.entry(eid).or_default();
        let mut l = s.get(h).cloned().unwrap_or_default();
        l = sub_iv(&l, &[[f, t]]);
        if on {
            let mut a = l.clone();
            a.extend(sub_iv(&[[f, t]], &vi));
            l = merge_iv(&a, 1e-6);
        }
        if l.is_empty() {
            s.shift_remove(h);
        } else {
            s.insert(h.to_string(), l);
        }
        self.ver += 1;
    }

    /// `tandai`: flag / lepas interval untuk domain aktif (selubung → halo)
    pub fn tandai(&mut self, id: &str, f: f64, t: f64, on: bool) {
        let Some(d) = self.act.and_then(|a| self.dom(a)).cloned() else { return };
        if self.is_env(&d) {
            self.halo_set(d.id, id, f, t, on);
        } else {
            self.flag_set(id, f, t, if on { Some(d.id) } else { None });
        }
    }

    /// interval sudah ditandai domain aktif? (klik = toggle)
    pub fn tertandai(&self, id: &str, iv: [f64; 2], d0: f64) -> bool {
        let Some(d) = self.act.and_then(|a| self.dom(a)) else { return false };
        if self.is_env(d) {
            return self.env_f.get(&d.id).and_then(|m| m.get(id)).is_some_and(|l| l.iter().any(|f| f[0] <= d0 && d0 < f[1]));
        }
        self.flag_at(id, (iv[0] + iv[1]) / 2.0) == Some(d.id)
    }

    /// `usulKadar`: flag run kadar (cut-off, dilusi, panjang min) ke domain aktif; `slab` = Hole_ID dalam slab
    pub fn usul_kadar(&mut self, cx: &Ctx, el: &str, slab: Option<&HashSet<String>>) -> Result<String, String> {
        let d = self.act.and_then(|a| self.dom(a)).cloned().ok_or("Pilih domain aktif dulu.")?;
        if self.is_env(&d) {
            return Ok(self.usul_halo(cx, d.id, el));
        }
        if el.is_empty() {
            return Err("Belum ada kolom assay.".into());
        }
        let o = self.opt.clone();
        let (mut nr, mut len) = (0, 0.0);
        let mut nh: HashSet<String> = HashSet::new();
        let ids: Vec<String> = cx.bor.keys().filter(|i| slab.is_none_or(|s| s.contains(*i))).cloned().collect();
        for id in ids {
            let Some(l) = cx.lubang(&id) else { continue };
            let md = l.max_d();
            for r in runs_kadar(cx.asy_of(&id), el, nz(o.cut), nz(o.dil), nz(o.min_l)) {
                let mut p = vec![[r[0], r[1].min(md)]];
                if o.keep {
                    for f in self.flags.get(&id).cloned().unwrap_or_default() {
                        p = sub_iv(&p, &[[f[0], f[1]]]);
                    }
                }
                for q in p {
                    if q[1] - q[0] < 1e-6 {
                        continue;
                    }
                    self.flag_set(&id, q[0], q[1], Some(d.id));
                    nr += 1;
                    nh.insert(id.clone());
                    len += q[1] - q[0];
                }
            }
        }
        Ok(if nr > 0 {
            format!("{nr} interval diusulkan di {} lubang ({} m) ke {}. Periksa di penampang (Ctrl+Z urungkan).", nh.len(), fmt1(len), d.nm)
        } else {
            format!("Tidak ada interval yang memenuhi kriteria{}.", if slab.is_some() { " di slab aktif" } else { "" })
        })
    }

    /// `usulHalo`
    pub fn usul_halo(&mut self, cx: &Ctx, eid: i64, el: &str) -> String {
        let Some(d) = self.dom(eid).cloned() else { return String::new() };
        let o = env_o(&d);
        let mut s: IndexMap<String, Vec<[f64; 2]>> = IndexMap::new();
        let mut n = 0;
        for id in cx.bor.keys() {
            let Some(l) = cx.lubang(id) else { continue };
            let v = self.vein_iv(&d, id);
            if v.is_empty() && !o.iso {
                continue;
            }
            let md = l.max_d();
            let mut r: Vec<[f64; 2]> = runs_kadar(cx.asy_of(id), el, o.cut, o.dil, o.min_l).into_iter().map(|r| [r[0], r[1].min(md)]).collect();
            if !v.is_empty() {
                r.retain(|r| v.iter().any(|x| r[0] <= x[1] + o.dil + 0.01 && r[1] >= x[0] - o.dil - 0.01));
            }
            if o.ext > 0.0 && !v.is_empty() {
                let lo = v.iter().map(|x| x[0]).fold(f64::INFINITY, f64::min) - o.ext;
                let hi = v.iter().map(|x| x[1]).fold(f64::NEG_INFINITY, f64::max) + o.ext;
                r = r.into_iter().map(|q| [q[0].max(lo), q[1].min(hi)]).filter(|q| q[1] > q[0]).collect();
            }
            let h = sub_iv(&r, &v);
            if !h.is_empty() {
                n += h.len();
                s.insert(id.clone(), merge_iv(&h, 1e-6));
            }
        }
        self.env_f.insert(eid, s);
        self.ver += 1;
        format!("{n} interval halo diusulkan untuk selubung {} (COG {}).", d.nm, crate::fmt_id(o.cut, 2))
    }

    /// `flagKolom` (Vein System GC-Ex): kode kolom geologi → domain (nama kosong = lewati); jumlah interval
    pub fn flag_kolom(&mut self, cx: &Ctx, kol: &str, peta: &[(String, String)]) -> (usize, String) {
        let mut by: HashMap<String, i64> = HashMap::new();
        for (k, nm) in peta {
            if nm.is_empty() {
                continue;
            }
            let id = match self.doms.iter().find(|x| x.nm.to_lowercase() == nm.to_lowercase()) {
                Some(d) => d.id,
                None => self.dom_baru(Some(nm.clone())),
            };
            by.insert(k.clone(), id);
        }
        let mut n = 0;
        for (id, iv) in &cx.geo {
            if cx.lubang(id).is_none() {
                continue;
            }
            let mut by_d: IndexMap<i64, Vec<Run>> = IndexMap::new();
            for x in iv.iter() {
                let v = teks_iv(x, kol);
                if let Some(d) = by.get(&v) {
                    by_d.entry(*d).or_default().push(Run { id: id.to_string(), f: x.f, t: x.t });
                }
            }
            let mut ks: Vec<i64> = by_d.keys().copied().collect();
            ks.sort();
            for did in ks {
                for r in gabung_run(&by_d[&did], 0.01) {
                    self.flag_set(id, r.f, r.t, Some(did));
                    n += 1;
                }
            }
        }
        (n, format!("{n} interval di-flag dari kolom {kol} ke {} kode.", by.len()))
    }

    /// `flagCsv`: HoleID,From,To,Domain (flag + halo)
    pub fn flag_csv(&self) -> Option<String> {
        let mut r = vec!["HoleID,From,To,Domain".to_string()];
        let mut ks: Vec<&String> = self.flags.keys().collect();
        ks.sort();
        for id in ks {
            for f in &self.flags[id] {
                if let Some(d) = self.dom(f[2] as i64) {
                    r.push(format!("{id},{},{},{}", js_n(f[0]), js_n(f[1]), d.nm));
                }
            }
        }
        for e in self.doms.iter().filter(|d| self.is_env(d)) {
            if let Some(m) = self.env_f.get(&e.id) {
                for (h, l) in m {
                    for f in l {
                        r.push(format!("{h},{},{},{}", js_n(f[0]), js_n(f[1]), e.nm));
                    }
                }
            }
        }
        if r.len() < 2 {
            return None;
        }
        Some(r.join("\r\n") + "\r\n")
    }

    /// `flagImpor` tahap 1: baris valid (Hole, dari, sampai, domain)
    pub fn baca_flag_csv(t: &str) -> Result<Vec<(String, f64, f64, String)>, String> {
        let l: Vec<&str> = t.lines().filter(|x| !x.trim().is_empty()).collect();
        if l.len() < 2 {
            return Err("File kosong.".into());
        }
        let sp = |x: &str| -> Vec<String> {
            x.split([',', ';', '\t'])
                .map(|v| {
                    let v = v.trim();
                    let v = v.strip_prefix('"').unwrap_or(v);
                    v.strip_suffix('"').unwrap_or(v).to_string()
                })
                .collect()
        };
        let h: Vec<String> = sp(l[0]).iter().map(|v| v.to_uppercase().chars().filter(|c| !c.is_whitespace() && !"_()-".contains(*c)).collect()).collect();
        let fi = |a: &[&str]| h.iter().position(|x| a.contains(&x.as_str()));
        let (Some(ch), Some(cf), Some(ct), Some(cd)) = (
            fi(&["HOLEID", "HOLE", "BHID", "DHID"]),
            fi(&["FROM", "DEPTHFROM", "FROMM", "MFROM", "DARI"]),
            fi(&["TO", "DEPTHTO", "TOM", "MTO", "KE"]),
            fi(&["DOMAIN", "OREDOMAIN", "VEIN", "DOM"]),
        ) else {
            return Err("Kolom HoleID, From, To dan Domain tidak dikenali.".into());
        };
        let fnum = |s: Option<&String>| s.map(|x| num(Some(&J::String(x.clone())))).unwrap_or(f64::NAN);
        Ok(l[1..]
            .iter()
            .map(|x| sp(x))
            .filter_map(|r| {
                let hid = r.get(ch).filter(|v| !v.is_empty())?.clone();
                let d = r.get(cd).filter(|v| !v.is_empty())?.clone();
                let (f, t) = (fnum(r.get(cf)), fnum(r.get(ct)));
                (f.is_finite() && t.is_finite()).then_some((hid, f, t, d))
            })
            .collect())
    }

    /// `flagImpor` tahap 2: flag lubang dalam berkas diganti isi berkas
    pub fn impor_flag(&mut self, rows: &[(String, f64, f64, String)]) -> String {
        let hs: IndexMap<&str, ()> = rows.iter().map(|r| (r.0.as_str(), ())).collect();
        for h in hs.keys() {
            self.flags.shift_remove(*h);
        }
        let mut nd = 0;
        for (h, f, t, nm) in rows {
            let id = match self.doms.iter().find(|x| x.nm.to_lowercase() == nm.to_lowercase()) {
                Some(d) => d.id,
                None => {
                    nd += 1;
                    let re = regex::Regex::new(r"[\s,;]+").unwrap();
                    self.dom_baru(Some(re.replace_all(nm, "_").to_string()))
                }
            };
            self.flag_set(h, *f, *t, Some(id));
        }
        format!("{} interval diimpor{}.", rows.len(), if nd > 0 { format!(", {nd} domain baru") } else { String::new() })
    }

    /// `bentang`: vein = flag (gabung celah ≤ 3 m); selubung = vein ∪ halo (bridge: satu bentang)
    pub fn bentang(&self, cx: &Ctx, d: &Dom) -> Vec<Run> {
        let mut out = Vec::new();
        if self.is_env(d) {
            let o = env_o(d);
            let mut hs: Vec<String> = self.env_f.get(&d.id).map(|m| kunci_js(m).into_iter().cloned().collect()).unwrap_or_default();
            for h in kunci_js(&self.flags) {
                if !self.vein_iv(d, h).is_empty() && !hs.contains(h) {
                    hs.push(h.clone());
                }
            }
            for h in hs {
                if cx.lubang(&h).is_none() {
                    continue;
                }
                let mut a = self.vein_iv(d, &h);
                if let Some(l) = self.env_f.get(&d.id).and_then(|m| m.get(&h)) {
                    a.extend(l.iter().copied());
                }
                let mut l = merge_iv(&a, 0.01);
                if l.is_empty() {
                    continue;
                }
                if o.bridge {
                    l = vec![[l[0][0], l[l.len() - 1][1]]];
                }
                out.extend(l.into_iter().map(|r| Run { id: h.clone(), f: r[0], t: r[1] }));
            }
            return out;
        }
        for h in kunci_js(&self.flags) {
            if cx.lubang(h).is_none() {
                continue;
            }
            let r: Vec<Run> = self.flags[h].iter().filter(|f| f[2] as i64 == d.id).map(|f| Run { id: h.clone(), f: f[0], t: f[1] }).collect();
            out.extend(gabung_run(&r, 3.0));
        }
        out
    }

    /// `kontak` (GC-Ex gmContacts): HW = sisi atas bidang rata-rata titik tengah; (kontak, normal)
    pub fn kontak(&self, cx: &Ctx, d: &Dom) -> (Vec<Kontak>, Option<[f64; 3]>) {
        let mut p: Vec<(Run, [f64; 3], [f64; 3], [f64; 3])> = Vec::new();
        for r in self.bentang(cx, d) {
            let (Some(a), Some(b)) = (cx.pos(&r.id, r.f), cx.pos(&r.id, r.t)) else { continue };
            let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
            p.push((r, a, b, m));
        }
        let mut n = None;
        if p.len() >= 3 {
            let mut c = [0.0; 3];
            for q in &p {
                for i in 0..3 {
                    c[i] += q.3[i];
                }
            }
            c = c.map(|v| v / p.len() as f64);
            let mut cm = [[0.0; 3]; 3];
            for q in &p {
                let e = [q.3[0] - c[0], q.3[1] - c[1], q.3[2] - c[2]];
                for i in 0..3 {
                    for j in 0..3 {
                        cm[i][j] += e[i] * e[j];
                    }
                }
            }
            let (val, vec) = mesin::eig3(&cm);
            let mut k = 0;
            for i in 1..3 {
                if val[i] < val[k] {
                    k = i;
                }
            }
            let mut sv = val;
            sv.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if sv[1] > 1e-6 && sv[0] / sv[1] < 0.6 {
                let mut v = vec[k];
                if v[2] < 0.0 {
                    v = v.map(|x| -x);
                }
                n = Some(v);
            }
        }
        let l = p
            .into_iter()
            .map(|(r, a, b, _)| {
                let hw_a = match n {
                    Some(n) => n[0] * a[0] + n[1] * a[1] + n[2] * a[2] >= n[0] * b[0] + n[1] * b[1] + n[2] * b[2],
                    None => a[2] >= b[2],
                };
                Kontak { id: r.id, f: r.f, t: r.t, hw: if hw_a { a } else { b }, fw: if hw_a { b } else { a } }
            })
            .collect();
        (l, n)
    }

    /// `titik(d, P)`: string kontrol + kontak bor + titik sambung cabang + struktur
    pub fn titik(&self, cx: &Ctx, d: &Dom, p: &Param) -> Titik {
        let (mut h, mut w): (Vec<P4>, Vec<P4>) = (Vec::new(), Vec::new());
        let r = or(p.res, 2.0).max(0.5);
        let (k, _) = self.kontak(cx, d);
        let (mut nc, mut nsp, mut ns) = (0, 0, 0);
        if p.src != "con" {
            for s in &self.str {
                if s.dom != d.id || !s.vis || s.pts.is_empty() || s.tutup {
                    continue;
                }
                ns += 1;
                let l2 = if s.role == "FW" { &mut w } else { &mut h };
                let mut pts = s.pts.clone();
                if p.rob {
                    let (q, n) = mesin::despike(&pts);
                    if n > 0 {
                        pts = q;
                        nsp += n;
                    }
                }
                l2.push([pts[0][0], pts[0][1], pts[0][2], 0.0]);
                for i in 1..pts.len() {
                    let (a, b) = (pts[i - 1], pts[i]);
                    let n = 1usize.max((mesin::hyp3([b[0] - a[0], b[1] - a[1], b[2] - a[2]]) / r).ceil() as usize);
                    for j in 1..=n {
                        let t = j as f64 / n as f64;
                        l2.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, 0.0]);
                    }
                }
            }
        }
        if p.src != "str" {
            for c in &k {
                h.push([c.hw[0], c.hw[1], c.hw[2], 1.0]);
                w.push([c.fw[0], c.fw[1], c.fw[2], 1.0]);
                nc += 1;
            }
        }
        let (mut nj, mut nj_all) = (0, 0);
        if self.is_kid(d) && p.join && !h.is_empty() {
            let jd = p.join_d.max(0.0);
            let bh: HashSet<&str> = k.iter().map(|c| c.id.as_str()).collect();
            let b: Vec<P4> = h.iter().chain(w.iter()).copied().collect();
            let pm: Vec<[f64; 3]> = if k.len() >= 3 { k.iter().map(|c| [(c.hw[0] + c.fw[0]) / 2.0, (c.hw[1] + c.fw[1]) / 2.0, (c.hw[2] + c.fw[2]) / 2.0]).collect() } else { b.iter().map(|q| [q[0], q[1], q[2]]).collect() };
            let mut bp: Option<([f64; 3], [f64; 3])> = None;
            if pm.len() >= 3 {
                let (c0, cv) = mesin::kovarians(&pm);
                let (val, vec) = mesin::eig3(&cv);
                let mn = val.iter().cloned().fold(f64::INFINITY, f64::min);
                let im = val.iter().position(|v| *v == mn).unwrap();
                let mut srt = val;
                srt.sort_by(|a, b| a.partial_cmp(b).unwrap());
                if srt[1] > 4.0 * srt[0] + 1e-9 {
                    bp = Some((c0, vec[im]));
                }
            }
            let mut tb: Vec<f64> = k.iter().map(|c| mesin::hyp3([c.hw[0] - c.fw[0], c.hw[1] - c.fw[1], c.hw[2] - c.fw[2]])).collect();
            tb.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let tol = 3f64.max(2.0 * if tb.is_empty() { 1.0 } else { tb[tb.len() >> 1] });
            let mut cand: Vec<[f64; 4]> = Vec::new();
            if let Some(par) = d.par.and_then(|i| self.dom(i)) {
                for c in self.kontak(cx, par).0 {
                    if bh.contains(c.id.as_str()) {
                        continue;
                    }
                    let (mx, my, mz) = ((c.hw[0] + c.fw[0]) / 2.0, (c.hw[1] + c.fw[1]) / 2.0, (c.hw[2] + c.fw[2]) / 2.0);
                    let mut dm = 1e18f64;
                    for q in &b {
                        let e = (q[0] - mx).powi(2) + (q[1] - my).powi(2) + (q[2] - mz).powi(2);
                        if e < dm {
                            dm = e;
                        }
                    }
                    if dm.sqrt() > jd {
                        continue;
                    }
                    if let Some((c0, n)) = bp {
                        if ((mx - c0[0]) * n[0] + (my - c0[1]) * n[1] + (mz - c0[2]) * n[2]).abs() > tol {
                            continue;
                        }
                    }
                    cand.push([dm.sqrt(), mx, my, mz]);
                }
            }
            cand.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
            nj_all = cand.len();
            for e in cand.iter().take(4.min(2.max(nc))) {
                h.push([e[1], e[2], e[3], 2.0]);
                w.push([e[1], e[2], e[3], 2.0]);
                nj += 1;
            }
        }
        let mut st = Vec::new();
        if p.str_ {
            let r2 = or(p.str_r, 25.0);
            let b: Vec<P4> = h.iter().chain(w.iter()).copied().collect();
            let step = 1usize.max(b.len() / 2000);
            for q in &cx.stp {
                if !q[0].is_finite() || !q[2].is_finite() {
                    continue;
                }
                let mut dm = 1e18f64;
                let mut i = 0;
                while i < b.len() {
                    let x = b[i];
                    let e = (x[0] - q[0]).powi(2) + (x[1] - q[1]).powi(2) + (x[2] - q[2]).powi(2);
                    if e < dm {
                        dm = e;
                    }
                    i += step;
                }
                if dm.sqrt() > r2 {
                    continue;
                }
                let dr = std::f64::consts::PI / 180.0;
                let (de, az) = (q[3] * dr, q[4] * dr);
                st.push(Struk { c: [q[0], q[1], q[2]], n: [de.sin() * az.sin(), de.sin() * az.cos(), de.cos()] });
            }
        }
        Titik { h, w, nc, nj, nj_all, k, nsp, ns, st }
    }

    /// `lajurDom`: lajur dari string tertutup domain (None bila tidak ada)
    pub fn lajur_dom(&self, d: &Dom) -> Option<Vec<Lajur>> {
        let pg: Vec<(usize, Vec<Vec<Pasang>>)> = self.str.iter().filter(|s| s.dom == d.id && s.vis && s.tutup && s.pts.len() > 3).filter_map(lajur_poli).collect();
        if pg.is_empty() {
            return None;
        }
        let mg = pg.iter().map(|g| g.0).max().unwrap();
        let mut ln: Vec<Lajur> = (0..mg).map(|_| Lajur::default()).collect();
        for (m, l) in &pg {
            for (j, lj) in ln.iter_mut().enumerate() {
                for q in &l[j.min(m - 1)] {
                    lj.h.push([q.hw[0], q.hw[1], q.hw[2], 0.0]);
                    lj.w.push([q.fw[0], q.fw[1], q.fw[2], 0.0]);
                    lj.mid.push([(q.hw[0] + q.fw[0]) / 2.0, (q.hw[1] + q.fw[1]) / 2.0, (q.hw[2] + q.fw[2]) / 2.0]);
                }
            }
        }
        Some(ln)
    }

    /// `titikLajur`: titik per lajur (titik domain lain dibagi ke lajur terdekat); (per lajur, semua)
    pub fn titik_lajur(&self, cx: &Ctx, d: &Dom, p: &Param) -> Option<(Vec<Titik>, Titik)> {
        let ln = self.lajur_dom(d)?;
        let x0 = self.titik(cx, d, p);
        let nl = ln.len();
        let jar = |q: [f64; 3], j: usize| -> f64 {
            let a = &ln[j].mid;
            let st = 1usize.max(a.len() / 1500);
            let mut b = 1e18f64;
            let mut i = 0;
            while i < a.len() {
                let e = (a[i][0] - q[0]).powi(2) + (a[i][1] - q[1]).powi(2) + (a[i][2] - q[2]).powi(2);
                if e < b {
                    b = e;
                }
                i += st;
            }
            b.sqrt()
        };
        let ke_l = |q: [f64; 3]| -> Vec<usize> {
            if nl == 1 {
                return vec![0];
            }
            let d: Vec<f64> = (0..nl).map(|j| jar(q, j)).collect();
            let m = d.iter().cloned().fold(f64::INFINITY, f64::min);
            (0..nl).filter(|j| d[*j] <= m + 1.0).collect()
        };
        let mut xs: Vec<Titik> = ln
            .iter()
            .map(|l| Titik { h: l.h.clone(), w: l.w.clone(), nc: 0, nj: x0.nj, nj_all: x0.nj_all, nsp: x0.nsp, ns: x0.ns + 1, st: x0.st.clone(), k: Vec::new() })
            .collect();
        for q in &x0.h {
            for j in ke_l([q[0], q[1], q[2]]) {
                xs[j].h.push(*q);
            }
        }
        for q in &x0.w {
            for j in ke_l([q[0], q[1], q[2]]) {
                xs[j].w.push(*q);
            }
        }
        for c in &x0.k {
            let m = [(c.hw[0] + c.fw[0]) / 2.0, (c.hw[1] + c.fw[1]) / 2.0, (c.hw[2] + c.fw[2]) / 2.0];
            for j in ke_l(m) {
                xs[j].k.push(c.clone());
                xs[j].nc += 1;
            }
        }
        Some((xs, x0))
    }

    /// `simpanDigit`: string HW / FW (atau tertutup) dari titik 2D penampang
    pub fn simpan_digit(&mut self, q: &Sayatan, cur: &[[f64; 2]], role: &str, tutup: bool) -> bool {
        let Some(d) = self.act.and_then(|a| self.dom(a)).cloned() else { return false };
        if cur.len() < if tutup { 3 } else { 2 } {
            return false;
        }
        let rl = if tutup { "Y" } else { role };
        let n = self.str.iter().filter(|s| s.dom == d.id && if tutup { s.tutup } else { s.role == rl && !s.tutup }).count() + 1;
        let mut pts: Vec<[f64; 3]> = cur.iter().map(|p| ke_dunia(q, p[0], p[1]).map(r3)).collect();
        if tutup {
            pts.push(pts[0]);
        }
        let id = self.sid;
        self.sid += 1;
        self.str.push(StrK { id, dom: d.id, role: if tutup { "HW".into() } else { role.into() }, name: format!("{}_{rl}_{n:02}", d.nm), pts, vis: true, pl: Some(Bidang::dari_sayatan(q)), src: None, ed: true, auto: false, tutup });
        self.ver += 1;
        true
    }

    /// `tarikOtomatis` (GC-Ex gmDraft): kontak HW & FW domain aktif per penampang → string auto
    pub fn tarik_otomatis(&mut self, cx: &Ctx, q0: &Sayatan, semua: bool) -> String {
        let Some(d) = self.act.and_then(|a| self.dom(a)).cloned() else { return "Pilih domain aktif dulu.".into() };
        let (k, _) = self.kontak(cx, &d);
        if k.is_empty() {
            return format!("Domain {} belum punya interval flag.", d.nm);
        }
        let vert = q0.m != Mode::Level;
        let st = num_or(Some(&json!(q0.st)), 10.0).max(0.5);
        let mut l2 = Vec::new();
        if semua {
            let mut qa = q0.clone();
            qa.off = 0.0;
            let key = |c: &[f64; 3]| if vert { qa.dist(c[0], c[1], c[2]) } else { c[2] };
            let (mut lo, mut hi) = (1e18f64, -1e18f64);
            for c in &k {
                for p in [&c.hw, &c.fw] {
                    let v = key(p);
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
            let base = if vert { q0.off } else { q0.rl };
            let (a, b) = (((lo - base) / st).ceil() as i64, ((hi - base) / st).floor() as i64);
            for i in a..=b {
                l2.push(base + i as f64 * st);
            }
        } else {
            l2.push(if vert { q0.off } else { q0.rl });
        }
        let (mut made, mut rep, mut skip, mut sec) = (0, 0, 0, 0);
        for v in l2 {
            let mut q = q0.clone();
            if vert {
                q.off = v;
            } else {
                q.rl = v;
            }
            let (mut hw, mut fw) = (Vec::new(), Vec::new());
            for c in &k {
                let m = [(c.hw[0] + c.fw[0]) / 2.0, (c.hw[1] + c.fw[1]) / 2.0, (c.hw[2] + c.fw[2]) / 2.0];
                if q.dist(m[0], m[1], m[2]).abs() > q.t {
                    continue;
                }
                hw.push(q.proj(c.hw[0], c.hw[1], c.hw[2]));
                fw.push(q.proj(c.fw[0], c.fw[1], c.fw[2]));
            }
            if hw.len() < 2 {
                continue;
            }
            sec += 1;
            let a: Vec<[f64; 2]> = hw.iter().chain(fw.iter()).copied().collect();
            let nn = a.len() as f64;
            let (mx, my) = (a.iter().map(|p| p[0]).sum::<f64>() / nn, a.iter().map(|p| p[1]).sum::<f64>() / nn);
            let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
            for p in &a {
                let (dx, dy) = (p[0] - mx, p[1] - my);
                sxx += dx * dx;
                syy += dy * dy;
                sxy += dx * dy;
            }
            let an = 0.5 * (2.0 * sxy).atan2(sxx - syy);
            let (ux, uy) = (an.cos(), an.sin());
            let key = |p: &[f64; 2]| (p[0] - mx) * ux + (p[1] - my) * uy;
            let gab = or(self.opt.str_merge, 2.0);
            for (role, pp) in [("HW", &hw), ("FW", &fw)] {
                let mut s = pp.clone();
                s.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap());
                let mut m: Vec<[f64; 2]> = Vec::new();
                for p in s {
                    match m.last_mut() {
                        Some(l) if (key(&p) - key(l)).abs() < gab => {
                            l[0] = (l[0] + p[0]) / 2.0;
                            l[1] = (l[1] + p[1]) / 2.0;
                        }
                        _ => m.push(p),
                    }
                }
                let pts: Vec<[f64; 3]> = m.iter().map(|p| ke_dunia(&q, p[0], p[1]).map(r3)).collect();
                match self.str.iter_mut().find(|s| s.dom == d.id && s.role == role && s.pl.as_ref().is_some_and(|pl| pl.sama(&q))) {
                    Some(ex) => {
                        if ex.auto && !ex.ed {
                            ex.pts = pts;
                            rep += 1;
                        } else {
                            skip += 1;
                        }
                    }
                    None => {
                        let n = self.str.iter().filter(|s| s.dom == d.id && s.role == role).count() + 1;
                        let id = self.sid;
                        self.sid += 1;
                        self.str.push(StrK { id, dom: d.id, role: role.into(), name: format!("{}_{role}_{n:02}", d.nm), pts, vis: true, pl: Some(Bidang::dari_sayatan(&q)), src: None, ed: false, auto: true, tutup: false });
                        made += 1;
                    }
                }
            }
        }
        self.ver += 1;
        if made > 0 || rep > 0 {
            format!("{made} string baru, {rep} diperbarui{} · {sec} penampang dengan ≥ 2 kontak.", if skip > 0 { format!(", {skip} dilewati (sudah disunting)") } else { String::new() })
        } else {
            format!("Tidak ada penampang dengan ≥ 2 kontak domain {}{}.", d.nm, if semua { "" } else { " di slab ini (perlebar slab / geser penampang)" })
        }
    }

    /// `serap` (Mode B): flag interval di dalam wireframe + irisan per penampang → string HW / FW
    pub fn serap(&mut self, cx: &Ctx, wnm: &str, wv: &[f64], wt: &[u32], target: Option<i64>, keep: bool, step: f64) -> String {
        let did = match target.filter(|t| self.dom(*t).is_some()) {
            Some(t) => t,
            None => self.dom_baru(Some(crate::pemodelan::slug(&strip_ext(wnm)))),
        };
        let inn = mesin::DalamMesh::baru(wv, wt);
        let (mut n, mut len) = (0, 0.0);
        let mut nh: HashSet<String> = HashSet::new();
        let ids: Vec<String> = cx.bor.keys().cloned().collect();
        for id in &ids {
            if cx.lubang(id).is_none() {
                continue;
            }
            for iv in cx.iv_lubang(id) {
                let Some(m) = cx.pos(id, (iv[0] + iv[1]) / 2.0) else { continue };
                if !inn.di(m[0], m[1], m[2]) {
                    continue;
                }
                let fa = self.flag_at(id, (iv[0] + iv[1]) / 2.0);
                if keep && fa.is_some_and(|f| f != did) {
                    continue;
                }
                self.flag_set(id, iv[0], iv[1], Some(did));
                n += 1;
                nh.insert(id.clone());
                len += iv[1] - iv[0];
            }
        }
        // irisan per penampang tegak lurus jurus wireframe
        let nv = wv.len() / 3;
        let mut c = [0.0; 3];
        for i in 0..nv {
            for k in 0..3 {
                c[k] += wv[i * 3 + k];
            }
        }
        c = c.map(|x| x / nv as f64);
        let mut cm = [[0.0; 3]; 3];
        let mut i = 0;
        while i < nv {
            let e = [wv[i * 3] - c[0], wv[i * 3 + 1] - c[1], wv[i * 3 + 2] - c[2]];
            for a in 0..3 {
                for b in 0..3 {
                    cm[a][b] += e[a] * e[b];
                }
            }
            i += 1usize.max(nv / 5000);
        }
        let (val, vec) = mesin::eig3(&cm);
        let mut kmn = 0;
        for i in 1..3 {
            if val[i] < val[kmn] {
                kmn = i;
            }
        }
        let nrm = vec[kmn];
        let az = (nrm[0].atan2(nrm[1]).to_degrees() % 360.0 + 360.0) % 360.0;
        let step = step.max(2.0);
        let azr = az.to_radians();
        let nrs = [azr.cos(), -azr.sin()];
        let (mut o0, mut o1) = (1e18f64, -1e18f64);
        for i in 0..nv {
            let o = (wv[i * 3] - c[0]) * nrs[0] + (wv[i * 3 + 1] - c[1]) * nrs[1];
            o0 = o0.min(o);
            o1 = o1.max(o);
        }
        let srcn = format!("wf:{wnm}");
        self.str.retain(|s| !(s.dom == did && s.src.as_deref() == Some(srcn.as_str()) && !s.ed));
        let dnm = self.dom(did).unwrap().nm.clone();
        let (mut ns, mut nl) = (0, 0);
        let mut o = (o0 / step).ceil() * step + step / 2.0;
        while o < o1 {
            let q = Sayatan { m: Mode::Vertikal, e: c[0], n: c[1], azd: az, off: o, t: step / 2.0, len: 0.0, ..Default::default() };
            for lp in rangkai(&iris_mesh(wv, wt, &q)) {
                if !lp.1 || lp.0.len() < 4 {
                    continue;
                }
                let p = &lp.0;
                let np = p.len() as f64;
                let (mx, my) = (p.iter().map(|x| x[0]).sum::<f64>() / np, p.iter().map(|x| x[1]).sum::<f64>() / np);
                let (mut a, mut b, mut cc) = (0.0, 0.0, 0.0);
                for x in p {
                    let (dx, dy) = (x[0] - mx, x[1] - my);
                    a += dx * dx;
                    b += dx * dy;
                    cc += dy * dy;
                }
                let th = 0.5 * (2.0 * b).atan2(a - cc);
                let ax = [th.cos(), th.sin()];
                let sk = |x: &[f64; 2]| (x[0] - mx) * ax[0] + (x[1] - my) * ax[1];
                let (mut i0, mut i1) = (0, 0);
                for (i, x) in p.iter().enumerate() {
                    if sk(x) < sk(&p[i0]) {
                        i0 = i;
                    }
                    if sk(x) > sk(&p[i1]) {
                        i1 = i;
                    }
                }
                let sisi = |f: usize, t2: usize| {
                    let mut o2 = Vec::new();
                    let mut i = f;
                    loop {
                        o2.push(p[i]);
                        if i == t2 {
                            break;
                        }
                        i = (i + 1) % p.len();
                    }
                    o2
                };
                let sa = sisi(i0, i1);
                let mut sb = sisi(i1, i0);
                sb.reverse();
                let nn = [-ax[1], ax[0]];
                let up = if nn[1] >= 0.0 { nn } else { [-nn[0], -nn[1]] };
                let mean = |l: &[[f64; 2]]| l.iter().map(|x| (x[0] - mx) * up[0] + (x[1] - my) * up[1]).sum::<f64>() / l.len() as f64;
                let (hw, fw) = if mean(&sa) >= mean(&sb) { (sa, sb) } else { (sb, sa) };
                nl += 1;
                for (role, l3) in [("HW", hw), ("FW", fw)] {
                    if l3.len() < 2 {
                        continue;
                    }
                    let st2 = 1usize.max(l3.len() / 40);
                    let pts: Vec<[f64; 3]> = l3.iter().enumerate().filter(|(i, _)| i % st2 == 0 || *i == l3.len() - 1).map(|(_, x)| ke_dunia(&q, x[0], x[1]).map(r3)).collect();
                    let n = self.str.iter().filter(|s| s.dom == did && s.role == role).count() + 1;
                    let id = self.sid;
                    self.sid += 1;
                    self.str.push(StrK { id, dom: did, role: role.into(), name: format!("{dnm}_{role}_{n:02}"), pts, vis: true, pl: Some(Bidang::V { az, e: c[0], n: c[1], off: o }), src: Some(srcn.clone()), ed: false, auto: false, tutup: false });
                    ns += 1;
                }
            }
            o += step;
        }
        self.act = Some(did);
        self.ver += 1;
        format!(
            "Serap \"{wnm}\" → {dnm}: {n} interval di dalam ({} lubang, {} m) · {ns} string dari {nl} loop (penampang az {}°, tiap {} m) · volume wireframe {} m³.",
            nh.len(),
            fmt1(len),
            crate::fmt_id(az, 0),
            crate::fmt_id(step, 0),
            crate::fmt_id(mesin::vol_mesh(wv, wt), 0)
        )
    }

    /// `eksak` (Mode A): domain memakai wireframe apa adanya
    pub fn eksak(&mut self, wnm: &str, target: Option<i64>) -> i64 {
        let did = match target.filter(|t| self.dom(*t).is_some()) {
            Some(t) => t,
            None => self.dom_baru(Some(format!("{}_eksak", crate::pemodelan::slug(&strip_ext(wnm))))),
        };
        self.dom_mut(did).unwrap().eksak = Some(wnm.to_string());
        self.act = Some(did);
        self.ver += 1;
        did
    }

    /// urutan bangun (`urutBangun`): vein, cabang, selubung
    pub fn urut_bangun(&self, l: &[i64]) -> Vec<i64> {
        let mut o: Vec<(i32, i64)> = l
            .iter()
            .filter_map(|i| self.dom(*i))
            .map(|d| (if d.env.is_some() { 2 } else if self.is_kid(d) { 1 } else { 0 }, d.id))
            .collect();
        o.sort_by_key(|x| x.0);
        o.into_iter().map(|x| x.1).collect()
    }

    /// domain dalam grup bangun domain d (`bangunGrup`)
    pub fn anggota_grup(&self, id: i64) -> Vec<i64> {
        let Some(d) = self.dom(id) else { return Vec::new() };
        let r = self.akar(d);
        let g = self.grup(r);
        let l: Vec<i64> = self.doms.iter().filter(|x| x.id == r || x.par == Some(r) || x.env.is_some_and(|e| e == r || g.contains(&e))).map(|x| x.id).collect();
        self.urut_bangun(&l)
    }

    /// statistik domain (`statDom`): lubang · run · panjang · kadar rata-rata tertimbang
    pub fn stat_dom(&self, cx: &Ctx, d: &Dom, el: &str) -> (usize, usize, f64, Option<f64>) {
        let mut hs: HashSet<&str> = HashSet::new();
        let (mut n, mut l, mut m, mut lv) = (0, 0.0, 0.0, 0.0);
        let src: Vec<(&str, Vec<[f64; 2]>)> = if self.is_env(d) {
            self.env_f.get(&d.id).map(|e| e.iter().map(|(h, l)| (h.as_str(), l.clone())).collect()).unwrap_or_default()
        } else {
            self.flags.iter().map(|(h, l)| (h.as_str(), l.iter().filter(|f| f[2] as i64 == d.id).map(|f| [f[0], f[1]]).collect())).collect()
        };
        for (h, iv) in src {
            for f in iv {
                hs.insert(h);
                n += 1;
                l += f[1] - f[0];
                for q in cx.asy_of(h) {
                    let (a, b) = (q.f.max(f[0]), q.t.min(f[1]));
                    if b <= a {
                        continue;
                    }
                    if let Some(v) = nilai(q, el) {
                        m += v * (b - a);
                        lv += b - a;
                    }
                }
            }
        }
        (hs.len(), n, l, if lv > 0.0 { Some(m / lv) } else { None })
    }
}

fn strip_ext(s: &str) -> String {
    let re = regex::Regex::new(r"(?i)\.[a-z0-9]+$").unwrap();
    re.replace(s, "").to_string()
}

fn nz(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

fn or(x: f64, d: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        d
    } else {
        x
    }
}

fn r3(x: f64) -> f64 {
    mesin::js_round(x * 1000.0) / 1000.0
}

fn fmt1(x: f64) -> String {
    crate::fmt_id(x, 1)
}

/// angka seperti `String(n)` JS (untuk CSV)
pub fn js_n(x: f64) -> String {
    crate::bor::js_angka(x)
}

/// `keDunia`
pub fn ke_dunia(q: &Sayatan, x: f64, y: f64) -> [f64; 3] {
    match q.m {
        Mode::Level => [x, y, q.rl],
        _ => {
            let (u, nr) = (q.u(), q.nr());
            [q.e + u[0] * x + nr[0] * q.off, q.n + u[1] * x + nr[1] * q.off, y]
        }
    }
}

/// `irisMesh`: ruas irisan mesh × bidang penampang (koordinat 2D)
pub fn iris_mesh(v: &[f64], t: &[u32], q: &Sayatan) -> Vec<[[f64; 2]; 2]> {
    let dd: Vec<f64> = v.chunks(3).map(|p| q.dist(p[0], p[1], p[2])).collect();
    let mut s = Vec::new();
    for k in t.chunks(3) {
        let mut p: Vec<[f64; 2]> = Vec::new();
        for j in 0..3 {
            let (a, b) = (k[j] as usize, k[(j + 1) % 3] as usize);
            let (da, db) = (dd[a], dd[b]);
            if (da > 0.0) != (db > 0.0) {
                let f = da / (da - db);
                p.push(q.proj(v[a * 3] + (v[b * 3] - v[a * 3]) * f, v[a * 3 + 1] + (v[b * 3 + 1] - v[a * 3 + 1]) * f, v[a * 3 + 2] + (v[b * 3 + 2] - v[a * 3 + 2]) * f));
            }
        }
        if p.len() == 2 {
            s.push([p[0], p[1]]);
        }
    }
    s
}

/// `rangkai`: ruas → polyline / loop (titik, tertutup)
pub fn rangkai(s: &[[[f64; 2]; 2]]) -> Vec<(Vec<[f64; 2]>, bool)> {
    let k = |p: &[f64; 2]| (mesin::js_round(p[0] * 500.0) as i64, mesin::js_round(p[1] * 500.0) as i64);
    let mut m: HashMap<(i64, i64), Vec<(usize, usize)>> = HashMap::new();
    for (i, sg) in s.iter().enumerate() {
        for e in 0..2 {
            m.entry(k(&sg[e])).or_default().push((i, e));
        }
    }
    let mut pakai = vec![false; s.len()];
    let mut l = Vec::new();
    for i in 0..s.len() {
        if pakai[i] {
            continue;
        }
        pakai[i] = true;
        let mut p: std::collections::VecDeque<[f64; 2]> = [s[i][0], s[i][1]].into_iter().collect();
        let mut ujung = s[i][1];
        let mut tutup = false;
        for _ in 0..100000 {
            let Some(&(j, e)) = m.get(&k(&ujung)).and_then(|c| c.iter().find(|(j, _)| !pakai[*j])) else { break };
            pakai[j] = true;
            let nx = s[j][1 - e];
            if k(&nx) == k(&p[0]) {
                tutup = true;
                break;
            }
            p.push_back(nx);
            ujung = nx;
        }
        if !tutup {
            let mut a = p[0];
            for _ in 0..100000 {
                let Some(&(j, e)) = m.get(&k(&a)).and_then(|c| c.iter().find(|(j, _)| !pakai[*j])) else { break };
                pakai[j] = true;
                let nx = s[j][1 - e];
                p.push_front(nx);
                a = nx;
            }
        }
        l.push((p.into_iter().collect(), tutup));
    }
    l
}

// ---------------- ekspor ----------------

fn f3(v: f64) -> String {
    crate::komposit::to_fixed_s(v, 3)
}

/// `objTeks`
pub fn obj_teks(l: &[(String, &[f64], &[u32])]) -> String {
    let mut r = vec!["# Ore Works - Studio Implisit".to_string()];
    let mut o = 0;
    for (nm, v, t) in l {
        r.push(format!("o {}", crate::pemodelan::slug(nm)));
        for p in v.chunks(3) {
            r.push(format!("v {} {} {}", f3(p[0]), f3(p[1]), f3(p[2])));
        }
        for k in t.chunks(3) {
            r.push(format!("f {} {} {}", k[0] as usize + 1 + o, k[1] as usize + 1 + o, k[2] as usize + 1 + o));
        }
        o += v.len() / 3;
    }
    r.join("\r\n") + "\r\n"
}

fn dxf_kepala() -> Vec<String> {
    ["0", "SECTION", "2", "HEADER", "9", "$ACADVER", "1", "AC1009", "0", "ENDSEC", "0", "SECTION", "2", "ENTITIES"].iter().map(|s| s.to_string()).collect()
}

/// `dxfTeks`
pub fn dxf_teks(l: &[(String, &[f64], &[u32])]) -> String {
    let mut r = dxf_kepala();
    for (nm, v, t) in l {
        let ly = crate::pemodelan::slug(nm);
        let p = |k: u32| [v[k as usize * 3], v[k as usize * 3 + 1], v[k as usize * 3 + 2]];
        for k in t.chunks(3) {
            let (a, b, c) = (p(k[0]), p(k[1]), p(k[2]));
            r.extend(["0".into(), "3DFACE".into(), "8".into(), ly.clone()]);
            for (i, q) in [a, b, c, c].iter().enumerate() {
                for (j, x) in q.iter().enumerate() {
                    r.push(format!("{}{}", j + 1, i));
                    r.push(f3(*x));
                }
            }
        }
    }
    r.extend(["0", "ENDSEC", "0", "EOF"].iter().map(|s| s.to_string()));
    r.join("\r\n") + "\r\n"
}

/// `strDtm`: (.str, .dtm)
/// Semua solid sebagai pasangan `.str` + `.dtm`, satu pasang per solid seperti `ekspor` HTML: (nama berkas tanpa akhiran, STR, DTM).
pub fn str_dtm_semua(l: &[(String, Vec<f64>, Vec<u32>)], sdate: &str) -> Vec<(String, String, String)> {
    l.iter().map(|(nm, v, t)| { let (s, d) = str_dtm(nm, v, t, sdate); (crate::pemodelan::slug(nm).to_lowercase(), s, d) }).collect()
}

pub fn str_dtm(nm: &str, v: &[f64], t: &[u32], sdate: &str) -> (String, String) {
    let sn = crate::pemodelan::slug(nm).to_lowercase();
    let mut s = vec![format!("{sn},{sdate},,"), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into()];
    for p in v.chunks(3) {
        s.push(format!("1, {}, {}, {},", f3(p[1]), f3(p[0]), f3(p[2])));
    }
    s.push("0, 0.000, 0.000, 0.000,".into());
    s.push("0, 0.000, 0.000, 0.000, END".into());
    let tri: Vec<[u32; 3]> = t.chunks(3).map(|k| [k[0], k[1], k[2]]).collect();
    let key = |a: u32, b: u32| if a < b { (a, b) } else { (b, a) };
    let mut e: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (ti, a) in tri.iter().enumerate() {
        for (x, y) in [(a[0], a[1]), (a[1], a[2]), (a[2], a[0])] {
            e.entry(key(x, y)).or_default().push(ti);
        }
    }
    let mut d = vec![format!("{sn}.str,{sdate},,"), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into(), "OBJECT, 1,".into(), "TRISOLATION, 1, neighbours=yes,validated=true,closed=yes".into()];
    for (ti, a) in tri.iter().enumerate() {
        let nb: Vec<String> = [(a[0], a[1]), (a[1], a[2]), (a[2], a[0])].iter().map(|(x, y)| e[&key(*x, *y)].iter().find(|q| **q != ti).map(|q| q + 1).unwrap_or(0).to_string()).collect();
        d.push(format!("{}, {}, {}, {}, {},", ti + 1, a[0] + 1, a[1] + 1, a[2] + 1, nb.join(", ")));
    }
    d.push("END".into());
    (s.join("\r\n") + "\r\n", d.join("\r\n") + "\r\n")
}

/// `strEkspor`: string kontrol sebagai DXF polyline / Surpac STR (HW = 1, FW = 2)
pub fn str_ekspor(l: &[&StrK], dxf: bool) -> String {
    if dxf {
        let mut r = dxf_kepala();
        for s in l {
            let ly = crate::pemodelan::slug(&s.name);
            r.extend(["0", "POLYLINE", "8", &ly, "66", "1", "10", "0", "20", "0", "30", "0", "70", "8"].iter().map(|x| x.to_string()));
            for p in &s.pts {
                r.extend(["0".into(), "VERTEX".into(), "8".into(), ly.clone(), "10".into(), f3(p[0]), "20".into(), f3(p[1]), "30".into(), f3(p[2]), "70".into(), "32".into()]);
            }
            r.extend(["0", "SEQEND", "8", &ly].iter().map(|x| x.to_string()));
        }
        r.extend(["0", "ENDSEC", "0", "EOF"].iter().map(|s| s.to_string()));
        return r.join("\r\n") + "\r\n";
    }
    let mut r = vec!["string_hw_fw,,,".to_string(), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into()];
    for s in l {
        let no = if s.role == "HW" { 1 } else { 2 };
        for p in &s.pts {
            r.push(format!("{no}, {}, {}, {}, {}", f3(p[1]), f3(p[0]), f3(p[2]), s.name));
        }
        r.push("0, 0.000, 0.000, 0.000,".into());
    }
    r.push("0, 0.000, 0.000, 0.000, END".into());
    r.join("\r\n") + "\r\n"
}

/// bangun satu domain (non-eksak): lajur splay (masing-masing dibangun lalu disatukan CSG) atau titik biasa.
/// Hasil: (mesh v, t, statistik lajur pertama / tunggal, titik masukan)
pub fn bangun_dom(im: &Implisit, cx: &Ctx, d: &Dom) -> Result<(mesin::Hasil, Titik), String> {
    let p = d.param();
    if let Some((xs, x0)) = im.titik_lajur(cx, d, &p) {
        let mut p2 = p.clone();
        p2.pin_d = 0.0;
        let mut rl = Vec::new();
        for x in &xs {
            rl.push(mesin::bangun(&p2, x, cx.topo)?);
        }
        let mut r = rl[0].clone();
        if rl.len() > 1 {
            let (v, t, vol, nb) = union_mesh(&rl.iter().map(|h| (h.v.as_slice(), h.t.as_slice())).collect::<Vec<_>>()).ok_or("union lajur kosong")?;
            r.v = v;
            r.t = t;
            r.st.vol = vol;
            r.st.nlj = rl.len();
            r.st.nb_lj = nb;
            let inn = mesin::DalamMesh::baru(&r.v, &r.t);
            let (mut nin, mut nfl, mut lin, mut lfl) = (0, 0, 0.0, 0.0);
            for k in &x0.k {
                let l2 = k.t - k.f;
                nfl += 1;
                lfl += l2;
                if inn.di((k.hw[0] + k.fw[0]) / 2.0, (k.hw[1] + k.fw[1]) / 2.0, (k.hw[2] + k.fw[2]) / 2.0) {
                    nin += 1;
                    lin += l2;
                }
            }
            r.st.nin = nin;
            r.st.nfl = nfl;
            r.st.lin = lin;
            r.st.lfl = lfl;
        }
        return Ok((r, x0));
    }
    let x = im.titik(cx, d, &p);
    let r = mesin::bangun(&p, &x, cx.topo)?;
    Ok((r, x))
}

/// union beberapa mesh (CSG BSP, seperti Manifold `union` + `_pecah`): (v, t, volume, jumlah bagian)
pub fn union_mesh(l: &[(&[f64], &[u32])]) -> Option<(Vec<f64>, Vec<u32>, f64, usize)> {
    // `MFB._pusat`: geser ke rata-rata tiap verteks ke-5 dulu; boolean di koordinat proyek (E ~60 000)
    // kehilangan presisi → kulit berlubang, volume membengkak, solid pecah.
    let (mut c, mut n) = ([0.0f64; 3], 0.0);
    for (v, _) in l {
        for q in v.chunks(3).step_by(5) {
            for i in 0..3 {
                c[i] += q[i];
            }
            n += 1.0;
        }
    }
    if n > 0.0 {
        c = c.map(|x| x / n);
    }
    let mut it = l.iter().map(|(v, t)| crate::csg::Mesh { v: v.chunks(3).map(|p| [p[0] - c[0], p[1] - c[1], p[2] - c[2]]).collect(), t: t.chunks(3).map(|k| [k[0], k[1], k[2]]).collect() }.keluar());
    let mut u = it.next()?;
    for m in it {
        u = crate::csg::union(&u, &m);
    }
    let (mut b, _) = crate::csg::pecah(&u);
    // serpihan boolean BSP (tidak ada pada Manifold di HTML): cangkang terbalik (volume ≤ 0) dan cangkang
    // < 0,1 % bodi terbesar muncul di celah tipis antar-permukaan yang nyaris berimpit (batang bersama lajur Y)
    let maks = b.iter().map(|x| x.1).fold(0.0, f64::max);
    b.retain(|x| x.1 > 0.0 && x.1 >= 1e-3 * maks);
    if b.is_empty() {
        return None;
    }
    let (mut v, mut t, mut vol) = (Vec::new(), Vec::new(), 0.0);
    for (m, vv) in &b {
        let o = (v.len() / 3) as u32;
        v.extend(m.v.iter().flat_map(|p| [p[0] + c[0], p[1] + c[1], p[2] + c[2]]));
        t.extend(m.t.iter().flatten().map(|k| k + o));
        vol += vv;
    }
    Some((v, t, vol, b.len()))
}

// ---------------- tabel intercept (`itRows`) ----------------

/// satu baris tabel intercept
#[derive(Clone, Debug, PartialEq)]
pub struct ItRow {
    pub id: String,
    pub f: f64,
    pub t: f64,
    pub pj: f64,
    /// tebal sebenarnya (None: orientasi belum diketahui)
    pub tt: Option<f64>,
    pub avg1: Option<f64>,
    pub avg2: Option<f64>,
    pub gt: Option<f64>,
    pub waste: f64,
    pub pct_miss: f64,
    pub dom: String,
    /// None = tidak dihitung; Some(None) = belum ada solid
    pub pct_solid: Option<Option<f64>>,
}

fn fix1(x: f64) -> f64 {
    crate::komposit::to_fixed_s(x, 1).parse().unwrap_or(x)
}

/// `itTT`: tebal sebenarnya interval terhadap bidang (dip, dip dir)
pub fn it_tt(cx: &Ctx, id: &str, f: f64, t: f64, dip: f64, ddir: f64) -> Option<f64> {
    let (a, b) = (cx.pos(id, f)?, cx.pos(id, t)?);
    let (dp, dd) = (dip.to_radians(), ddir.to_radians());
    let n = [dp.sin() * dd.sin(), dp.sin() * dd.cos(), dp.cos()];
    let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let len = mesin::hyp3([dx, dy, dz]);
    Some(if len > 0.0 { (t - f) * (dx * n[0] + dy * n[1] + dz * n[2]).abs() / len } else { 0.0 })
}

/// `itHitung`: (jumlah kadar×panjang, panjang ber-assay, hilang, waste)
pub fn it_hitung(cx: &Ctx, id: &str, f: f64, t: f64, el: &str, cut: f64) -> (f64, f64, f64, f64) {
    let mut ivs: Vec<(f64, f64, Option<f64>)> = cx.asy_of(id).iter().map(|q| (q.f.max(f), q.t.min(t), nilai(q, el))).filter(|x| x.1 > x.0 + 1e-9).collect();
    ivs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let (mut sum, mut asy, mut miss, mut waste, mut cur) = (0.0, 0.0, 0.0, 0.0, f);
    for (a, b, v) in ivs {
        if a > cur + 1e-9 {
            miss += a - cur;
        }
        let l = b - a;
        match v {
            None => miss += l,
            Some(v) => {
                sum += v * l;
                asy += l;
                if v < cut {
                    waste += l;
                }
            }
        }
        cur = cur.max(b);
    }
    if cur < t - 1e-9 {
        miss += t - cur;
    }
    (sum, asy, miss, waste)
}

/// `itSolidPct`
pub fn it_solid_pct(cx: &Ctx, id: &str, f: f64, t: f64, m: &mesin::DalamMesh) -> Option<f64> {
    let n = 2usize.max(((t - f) / 1.0).ceil() as usize);
    let (mut ins, mut tot) = (0, 0);
    for i in 0..=n {
        let Some(p) = cx.pos(id, f + (t - f) * i as f64 / n as f64) else { continue };
        tot += 1;
        if m.di(p[0], p[1], p[2]) {
            ins += 1;
        }
    }
    (tot > 0).then(|| fix1(100.0 * ins as f64 / tot as f64))
}

impl Implisit {
    /// `itRows`: interval flag per lubang (urut Hole_ID → kedalaman). `ori(d)` = (dip, dip dir) domain bila diketahui;
    /// `solid` = Some(fn domain → mesh) bila kolom "% di dalam solid" dihitung.
    #[allow(clippy::too_many_arguments)]
    pub fn it_rows<'m>(&self, cx: &Ctx, filt: Option<i64>, e1: &str, e2: &str, cut: f64, ori: &dyn Fn(&Dom) -> Option<(f64, f64)>, solid: Option<&dyn Fn(i64) -> Option<mesin::DalamMesh<'m>>>) -> Vec<ItRow> {
        let mut out = Vec::new();
        let mut pc: HashMap<i64, Option<mesin::DalamMesh<'m>>> = HashMap::new();
        let mut ks: Vec<&String> = self.flags.keys().collect();
        ks.sort();
        for id in ks {
            let mut l = self.flags[id].clone();
            l.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
            for fl in l {
                let (f, t, did) = (fl[0], fl[1], fl[2] as i64);
                let Some(d) = self.dom(did) else { continue };
                if filt.is_some_and(|x| x != did) {
                    continue;
                }
                let pj = t - f;
                let tt = ori(d).and_then(|(dip, dd)| it_tt(cx, id, f, t, dip, dd));
                let h1 = it_hitung(cx, id, f, t, e1, cut);
                let avg1 = (h1.1 > 0.0).then(|| h1.0 / h1.1);
                let gt = match (avg1, tt) {
                    (Some(a), Some(t)) => Some(a * t),
                    _ => None,
                };
                let avg2 = if e2.is_empty() {
                    None
                } else {
                    let h2 = it_hitung(cx, id, f, t, e2, cut);
                    (h2.1 > 0.0).then(|| h2.0 / h2.1)
                };
                let pct_miss = if pj > 0.0 { fix1(100.0 * h1.2 / pj) } else { 0.0 };
                let pct_solid = solid.map(|s| {
                    let m = pc.entry(did).or_insert_with(|| s(did));
                    m.as_ref().and_then(|m| it_solid_pct(cx, id, f, t, m))
                });
                out.push(ItRow { id: id.clone(), f, t, pj, tt, avg1, avg2, gt, waste: h1.3, pct_miss, dom: d.nm.clone(), pct_solid });
            }
        }
        out
    }
}
