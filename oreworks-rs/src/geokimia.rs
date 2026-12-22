//! Dashboard geokimia (HTML `gdData`, `gdStats`, `gdSpear`, `gdRatios`, `gdPV`, `gdBench`, `gdGroup`, `gdScatter`,
//! `gdSum`, `gdOxHoles`, `gdOxFill`, `gdOxCsv`, `gdDist`): sampel assay dataset bor aktif dengan posisi tengah
//! sampel, domain intercept, kolom geologi, zona oksidasi; statistik tertimbang panjang sampel.
use crate::analisis::{js_number, LubangA};
use serde_json::Value as J;
use std::collections::HashMap;

/// satu sampel (`C.S[i]`)
#[derive(Clone, Debug)]
pub struct Sampel {
    pub id: String,
    /// "CH" / "GC" / "EXP"
    pub src: &'static str,
    pub f: f64,
    pub t: f64,
    pub l: f64,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    /// kedalaman vertikal di bawah topografi (tanpa topografi: RL collar)
    pub dt: f64,
    /// nilai per unsur (indeks = `DataGd::nama`), NaN = tidak ada
    pub v: Vec<f64>,
    /// nilai kolom geologi (indeks = `DataGd::gcols`), Null = tidak ada
    pub g: Vec<J>,
    pub dom: String,
    pub bench: Option<i64>,
    pub ox: &'static str,
    pub oxz: bool,
}

/// batas oksidasi satu lubang (`gdOxHoles`)
#[derive(Clone, Debug)]
pub struct OxLubang {
    pub id: String,
    pub src: &'static str,
    pub n: usize,
    pub bo: f64,
    pub no_ox: bool,
    pub ts: Option<f64>,
    pub e: f64,
    pub nn: f64,
    pub cz: f64,
    pub pb: [f64; 3],
    pub pt: Option<[f64; 3]>,
    pub pe: [f64; 3],
    pub surf: f64,
    pub dbo: f64,
    pub dts: Option<f64>,
}

/// lubang masukan
pub struct LubangGd<'a> {
    pub h: &'a LubangA,
    /// dataset lubang ini adalah dataset pemetaan (channel)
    pub fm: bool,
}

/// pengaturan oksidasi (`GD.oxSrc/oxCol/oxA/oxB/oxFill`)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParamOx {
    /// "", "sxs", "ts"
    pub src: String,
    pub col: String,
    pub a: Option<f64>,
    pub b: Option<f64>,
    pub fill: bool,
}

impl ParamOx {
    pub fn oa(&self) -> f64 {
        self.a.unwrap_or(match self.src.as_str() {
            "sxs" | "ts" => 0.6,
            _ => f64::NAN,
        })
    }
    pub fn ob(&self) -> f64 {
        self.b.unwrap_or(match self.src.as_str() {
            "sxs" | "ts" => 0.8,
            _ => f64::NAN,
        })
    }
}

/// `OXRE[src]`
pub fn ox_re(src: &str, e: &str) -> bool {
    let l = e.to_lowercase();
    match src {
        "sxs" => {
            regex_ok(r"^s(x|c)s$|^sxs|^scis", &l)
        }
        "ts" => regex_ok(r"^(s[_ ]?tot|stot|tot(al)?[_ ]?s(ul(ph|f)(ur|ide)?)?($|[_ (])|ts($|[_ (])|s[_ ]?total)", &l),
        _ => false,
    }
}

fn regex_ok(p: &str, s: &str) -> bool {
    regex::Regex::new(p).map(|r| r.is_match(s)).unwrap_or(false)
}

/// `C` (gdData)
#[derive(Clone, Debug, Default)]
pub struct DataGd {
    pub s: Vec<Sampel>,
    /// semua nama unsur (urutan ditemukan)
    pub nama: Vec<String>,
    /// unsur numerik terurut (Au dulu, lalu jumlah nilai terbanyak) → indeks `nama`
    pub el: Vec<usize>,
    pub gcols: Vec<String>,
    /// kolom litologi / alterasi / vein ("" = tidak ada)
    pub g_lith: String,
    pub g_alt: String,
    pub g_vein: String,
    /// kolom oksidasi terpakai (indeks `nama`)
    pub sx: Option<usize>,
    pub dl: Vec<f64>,
    pub dlc: Vec<f64>,
    pub ox: Vec<OxLubang>,
    pub benches: Vec<i64>,
    pub doms: Vec<String>,
}

impl DataGd {
    pub fn idx(&self, e: &str) -> Option<usize> {
        self.nama.iter().position(|x| x == e)
    }
    pub fn el_nama(&self) -> Vec<String> {
        self.el.iter().map(|&i| self.nama[i].clone()).collect()
    }
    pub fn g_kolom(&self, k: &str) -> &str {
        match k {
            "lith" => &self.g_lith,
            "alt" => &self.g_alt,
            "vein" => &self.g_vein,
            _ => "",
        }
    }
}

fn pos_at(p: &[[f64; 3]], cum: &[f64], d: f64, o: [f64; 3]) -> [f64; 3] {
    let mut k = 1;
    while k < cum.len() - 1 && cum[k] < d {
        k += 1;
    }
    let dd = cum[k] - cum[k - 1];
    let t = ((d - cum[k - 1]) / if dd != 0.0 { dd } else { 1.0 }).clamp(0.0, 1.0);
    let t = if t.is_nan() { 0.0 } else { t };
    [0, 1, 2].map(|j| (p[k - 1][j] + (p[k][j] - p[k - 1][j]) * t) / 10.0 + o[j])
}

fn bench_dari(id: &str) -> Option<i64> {
    let b = id.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'_' {
            let mut j = i + 1;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let n = j - i - 1;
            if (3..=4).contains(&n) && j < b.len() && b[j] == b'_' {
                return id[i + 1..j].parse().ok();
            }
        }
        i += 1;
    }
    None
}

fn is_num(e: &str) -> bool {
    !regex_ok(r"moist|lab|batch|ref|stat|qt_pct|recov", &e.to_lowercase())
}

pub fn kolom_au(e: &str) -> bool {
    e.len() >= 2 && e[..2].eq_ignore_ascii_case("au")
}

/// `gdData`. `assay` / `geo` = interval aktif per Hole_ID; `ic` = intercept domain per Hole_ID (`anIcp`);
/// `gcat` = kategori kolom geologi dataset aktif (urutan dataset); `dlx` = DL tercatat per unsur (dataset aktif);
/// `topo(E,N)` = RL topografi (NaN bila di luar).
#[allow(clippy::too_many_arguments)]
pub fn data(
    holes: &[LubangGd],
    assay: &HashMap<&str, &Vec<crate::model::Iv>>,
    geo: &HashMap<&str, &Vec<crate::model::Iv>>,
    ic: &HashMap<String, Vec<crate::analisis::Icp>>,
    gcat: &[(String, String)],
    dlx: &[(String, f64)],
    o: [f64; 3],
    topo: &dyn Fn(f64, f64) -> f64,
    px: &ParamOx,
) -> DataGd {
    let mut c = DataGd::default();
    let mut ecnt: Vec<usize> = Vec::new();
    let mut nidx: HashMap<String, usize> = HashMap::new();
    let mut hm: HashMap<String, (usize, Vec<f64>)> = HashMap::new();
    struct Tmp {
        g: Option<serde_json::Map<String, J>>,
    }
    let mut gtmp: Vec<Tmp> = Vec::new();
    let surf = |e: f64, n: f64, cz: f64| {
        let t = topo(e, n);
        if t.is_finite() { t } else { cz }
    };
    for (hi, lg) in holes.iter().enumerate() {
        let h = lg.h;
        let p = &h.p;
        let cum = h.cum();
        if cum.len() < 2 {
            continue;
        }
        let tot = cum[cum.len() - 1];
        let src: &'static str = if lg.fm || h.src == "CH" { "CH" } else if h.src == "GC" { "GC" } else { "EXP" };
        let bench = bench_dari(&h.id);
        let mut ivs: Vec<(f64, f64, Vec<(String, f64)>)> = Vec::new();
        match assay.get(h.id.as_str()).filter(|v| !v.is_empty()) {
            Some(v) => {
                for q in v.iter() {
                    ivs.push((q.f, q.t, q.v.iter().map(|(k, x)| (k.clone(), js_number(x))).collect()));
                }
            }
            None => {
                for i in 0..cum.len() - 1 {
                    if let Some(&a) = h.v.get(i).filter(|a| a.is_finite()) {
                        ivs.push((cum[i], cum[i + 1], vec![("Au".into(), a)]));
                    }
                }
            }
        }
        let gv = geo.get(h.id.as_str());
        let icl = ic.get(&h.id);
        let cz = p[0][2] / 10.0 + o[2];
        hm.insert(h.id.clone(), (hi, cum.clone()));
        for (f, t, vv) in ivs {
            if !(t > f) {
                continue;
            }
            let md = (f + t) / 2.0;
            if md > tot + 0.01 {
                continue;
            }
            let [e, n, z] = pos_at(p, &cum, md, o);
            let mut v: Vec<f64> = vec![f64::NAN; c.nama.len()];
            for (k, x) in vv {
                if x.is_finite() {
                    let i = *nidx.entry(k.clone()).or_insert_with(|| {
                        c.nama.push(k.clone());
                        ecnt.push(0);
                        c.nama.len() - 1
                    });
                    if v.len() <= i {
                        v.resize(i + 1, f64::NAN);
                    }
                    v[i] = x;
                    ecnt[i] += 1;
                }
            }
            let mut g = None;
            if let Some(gv) = gv {
                for r in gv.iter() {
                    if r.f <= md && md < r.t {
                        for k in r.v.keys() {
                            if !c.gcols.contains(k) {
                                c.gcols.push(k.clone());
                            }
                        }
                        g = Some(r.v.clone());
                        break;
                    }
                }
            }
            let mut dom = String::new();
            if let Some(l) = icl {
                for r in l {
                    if r.f <= md && md < r.t {
                        dom = r.d.clone();
                        break;
                    }
                }
            }
            gtmp.push(Tmp { g });
            c.s.push(Sampel { id: h.id.clone(), src, f, t, l: t - f, e, n, z, dt: surf(e, n, cz) - z, v, g: Vec::new(), dom, bench, ox: "", oxz: false });
        }
    }
    let nn = c.nama.len();
    for (q, t) in c.s.iter_mut().zip(gtmp) {
        q.v.resize(nn, f64::NAN);
        q.g = c.gcols.iter().map(|k| t.g.as_ref().and_then(|m| m.get(k)).cloned().unwrap_or(J::Null)).collect();
    }
    let mut el: Vec<usize> = (0..nn).filter(|&i| is_num(&c.nama[i])).collect();
    el.sort_by(|&a, &b| (kolom_au(&c.nama[b]) as i32 - kolom_au(&c.nama[a]) as i32).cmp(&0).then(ecnt[b].cmp(&ecnt[a])));
    c.el = el;
    let fc = |re: &str| c.gcols.iter().find(|k| regex_ok(re, &k.to_lowercase())).cloned().unwrap_or_default();
    let gk = |cat: &str| gcat.iter().find(|(k, v)| v == cat && c.gcols.contains(k)).map(|x| x.0.clone()).unwrap_or_default();
    let or = |a: String, b: String| if a.is_empty() { b } else { a };
    c.g_lith = or(gk("lith"), fc(r"^lith|^litho|^rock"));
    c.g_alt = or(gk("alt"), if c.gcols.iter().any(|k| k == "Alt") { "Alt".into() } else { fc(r"^alt|alter") });
    c.g_vein = or(gk("vein"), fc(r"vein"));
    c.sx = if !px.src.is_empty() { c.el.iter().copied().find(|&i| c.nama[i] == px.col) } else { None };
    let (oa, ob) = (px.oa(), px.ob());
    for q in c.s.iter_mut() {
        let x = c.sx.map(|i| q.v[i]).unwrap_or(f64::NAN);
        q.ox = if x.is_finite() {
            if x < oa { "Oksida" } else if x <= ob { "Transisi" } else { "Sulfida" }
        } else {
            ""
        };
    }
    if c.sx.is_some() {
        c.ox = ox_lubang(&c.s, holes, &hm, o, &surf);
        if px.fill {
            ox_isi(&mut c.s, &c.ox);
        }
    }
    c.dl = vec![f64::NAN; nn];
    c.dlc = vec![f64::NEG_INFINITY; nn];
    for &e in &c.el {
        let mut ex = 0.0f64;
        for (k, x) in dlx {
            if k == &c.nama[e] && *x > ex {
                ex = *x;
            }
        }
        let mut m = f64::INFINITY;
        for q in &c.s {
            let x = q.v[e];
            if x > 0.0 && x < m {
                m = x;
            }
        }
        let (mut k, mut n) = (0usize, 0usize);
        for q in &c.s {
            let x = q.v[e];
            if x.is_nan() {
                continue;
            }
            n += 1;
            if x <= m {
                k += 1;
            }
        }
        c.dl[e] = if ex > 0.0 { ex.max(if m.is_finite() { m } else { 0.0 }) } else { m };
        c.dlc[e] = if ex > 0.0 || (n > 0 && k as f64 >= (3.0f64).max(0.01 * n as f64)) { c.dl[e] } else { f64::NEG_INFINITY };
    }
    let mut b: Vec<i64> = c.s.iter().filter_map(|q| q.bench).collect();
    b.sort_by(|a, b| b.cmp(a));
    b.dedup();
    c.benches = b;
    let mut d: Vec<String> = c.s.iter().map(|q| q.dom.clone()).filter(|d| !d.is_empty()).collect();
    d.sort();
    d.dedup();
    c.doms = d;
    c
}

fn ox_lubang(s: &[Sampel], holes: &[LubangGd], hm: &HashMap<String, (usize, Vec<f64>)>, o: [f64; 3], surf: &dyn Fn(f64, f64, f64) -> f64) -> Vec<OxLubang> {
    let mut urut: Vec<&str> = Vec::new();
    let mut by: HashMap<&str, Vec<&Sampel>> = HashMap::new();
    for q in s {
        if q.ox.is_empty() || q.oxz {
            continue;
        }
        by.entry(q.id.as_str())
            .or_insert_with(|| {
                urut.push(q.id.as_str());
                Vec::new()
            })
            .push(q);
    }
    let mut out = Vec::new();
    for id in urut {
        let mut l = by[id].clone();
        l.sort_by(|a, b| a.f.partial_cmp(&b.f).unwrap_or(std::cmp::Ordering::Equal));
        if l.len() < 2 {
            continue;
        }
        let Some((hi, cum)) = hm.get(id) else { continue };
        let h = holes[*hi].h;
        let mut bo = l[0].f;
        let mut no_ox = true;
        let mut run = 0;
        for q in &l {
            if q.ox == "Oksida" {
                bo = q.t;
                no_ox = false;
                run = 0;
            } else {
                run += 1;
                if run >= 2 {
                    break;
                }
            }
        }
        let mut ts = None;
        for i in 0..l.len() - 1 {
            if l[i].ox == "Sulfida" && l[i + 1].ox == "Sulfida" && l[i].f >= bo - 1e-6 {
                ts = Some(l[i].f);
                break;
            }
        }
        let cz = h.p[0][2] / 10.0 + o[2];
        let pb = pos_at(&h.p, cum, bo, o);
        let pt = ts.map(|t| pos_at(&h.p, cum, t, o));
        let pe = pos_at(&h.p, cum, l[l.len() - 1].t, o);
        let sf = surf(pb[0], pb[1], cz);
        out.push(OxLubang {
            id: id.to_string(),
            src: holes_src(l[0]),
            n: l.len(),
            bo,
            no_ox,
            ts,
            e: h.p[0][0] / 10.0 + o[0],
            nn: h.p[0][1] / 10.0 + o[1],
            cz,
            pb,
            pt,
            pe,
            surf: sf,
            dbo: sf - pb[2],
            dts: pt.map(|p| surf(p[0], p[1], cz) - p[2]),
        });
    }
    out
}

fn holes_src(q: &Sampel) -> &'static str {
    q.src
}

/// `gdOxFill`
fn ox_isi(s: &mut [Sampel], ox: &[OxLubang]) {
    let m: HashMap<&str, &OxLubang> = ox.iter().map(|o| (o.id.as_str(), o)).collect();
    for q in s.iter_mut() {
        if !q.ox.is_empty() {
            continue;
        }
        let Some(o) = m.get(q.id.as_str()) else { continue };
        let md = (q.f + q.t) / 2.0;
        if md <= o.bo && !o.no_ox {
            q.ox = "Oksida";
            q.oxz = true;
        } else if o.ts.is_some_and(|t| md >= t) {
            q.ox = "Sulfida";
            q.oxz = true;
        } else if o.ts.is_some() && md > o.bo {
            q.ox = "Transisi";
            q.oxz = true;
        }
    }
}

/// pengaturan tampilan dashboard (`GD`)
#[derive(Clone, Debug, PartialEq)]
pub struct Gd {
    pub src: String,
    pub grp: String,
    pub dom: String,
    pub bench: String,
    pub log: bool,
    pub w: bool,
    pub dl: bool,
    pub cdl: bool,
    pub stat: String,
    pub dist: String,
    pub pv_e: Option<Vec<String>>,
    pub pv_r: Option<Vec<String>>,
    pub pv_b: f64,
    pub pv_s: String,
    pub pv_dt: bool,
    pub bm: String,
    pub b_el: String,
    pub x_el: String,
    pub k_el: String,
    pub k_grp: String,
    pub sx: String,
    pub sy: String,
    pub sc: String,
    pub sum_by: String,
    pub sum_el: String,
    pub sum_v: String,
    pub ox_ax: String,
    /// rasio sendiri (`GD.cr`)
    pub cr: Vec<Rasio>,
}

impl Default for Gd {
    fn default() -> Self {
        let s = |x: &str| x.to_string();
        Gd {
            src: s("all"),
            grp: String::new(),
            dom: String::new(),
            bench: String::new(),
            log: true,
            w: true,
            dl: true,
            cdl: false,
            stat: s("box"),
            dist: s("prob"),
            pv_e: None,
            pv_r: None,
            pv_b: 5.0,
            pv_s: s("mean"),
            pv_dt: false,
            bm: s("id"),
            b_el: String::new(),
            x_el: String::new(),
            k_el: String::new(),
            k_grp: String::new(),
            sx: String::new(),
            sy: String::new(),
            sc: String::new(),
            sum_by: s("dom"),
            sum_el: String::new(),
            sum_v: s("med"),
            ox_ax: s("auto"),
            cr: Vec::new(),
        }
    }
}

impl Gd {
    /// pilihan bawaan seperti awal `gdRender`; mengembalikan daftar kelompok GK
    pub fn rapikan(&mut self, c: &DataGd) -> Vec<&'static str> {
        let el = c.el_nama();
        let au = el.iter().find(|e| kolom_au(e)).or(el.first()).cloned().unwrap_or_default();
        for k in [&mut self.b_el, &mut self.k_el, &mut self.sum_el, &mut self.sx] {
            if !el.contains(k) {
                *k = au.clone();
            }
        }
        if !el.contains(&self.sy) {
            self.sy = el.iter().find(|e| **e != self.sx).cloned().unwrap_or(au.clone());
        }
        if !el.contains(&self.x_el) {
            self.x_el = au.clone();
        }
        let gk: Vec<&'static str> = ["vein", "lith", "alt", "ox", "dom"]
            .into_iter()
            .filter(|k| match *k {
                "ox" => c.sx.is_some(),
                "dom" => !c.doms.is_empty(),
                k => !c.g_kolom(k).is_empty(),
            })
            .collect();
        if !gk.contains(&self.grp.as_str()) {
            self.grp = gk.first().copied().unwrap_or("ox").into();
        }
        if !gk.contains(&self.k_grp.as_str()) {
            self.k_grp = self.grp.clone();
        }
        if !gk.contains(&self.sc.as_str()) {
            self.sc = if gk.contains(&"alt") { "alt".into() } else { self.grp.clone() };
        }
        if self.pv_e.is_none() {
            self.pv_e = Some(el.iter().take(4).cloned().collect());
        }
        if let Some(p) = self.pv_e.as_mut() {
            p.retain(|e| el.contains(e));
        }
        if self.pv_r.is_none() {
            self.pv_r = Some(rasio(&el, &self.cr).iter().take(2).map(|r| r.k.clone()).collect());
        }
        gk
    }
}

/// `gdGrpVal`
pub fn grp_val(q: &Sampel, k: &str, c: &DataGd) -> String {
    if k == "ox" {
        return if q.ox.is_empty() { "Tanpa data".into() } else { q.ox.into() };
    }
    if k == "dom" {
        return if q.dom.is_empty() { "Di luar domain".into() } else { q.dom.clone() };
    }
    let col = match c.g_kolom(k) {
        "" => k,
        x => x,
    };
    let v = c.gcols.iter().position(|x| x == col).map(|i| &q.g[i]).unwrap_or(&J::Null);
    match v {
        J::Null => "(kosong)".into(),
        J::String(s) if s.is_empty() || s == "0" || s == "-" => "(kosong)".into(),
        J::Number(n) if n.as_f64() == Some(0.0) => "(kosong)".into(),
        J::String(s) => s.clone(),
        J::Number(n) => crate::bor::js_angka(n.as_f64().unwrap_or(f64::NAN)),
        J::Bool(b) => b.to_string(),
        x => x.to_string(),
    }
}

/// `gdGrpNm`
pub fn grp_nm(k: &str, c: &DataGd, fill: bool) -> String {
    if k == "ox" && fill {
        return format!("Oksidasi ({} + batas lubang)", c.sx.map(|i| c.nama[i].as_str()).unwrap_or("S"));
    }
    let b = |t: &str, col: &str| if col.is_empty() { t.to_string() } else { format!("{t} ({col})") };
    match k {
        "lith" => b("Litologi", &c.g_lith),
        "alt" => b("Alterasi", &c.g_alt),
        "vein" => b("Vein type", &c.g_vein),
        "ox" => "Oksidasi (SxS)".into(),
        "dom" => "Domain".into(),
        k => k.into(),
    }
}

/// `gdFilt` → indeks sampel
pub fn saring(c: &DataGd, g: &Gd) -> Vec<usize> {
    (0..c.s.len())
        .filter(|&i| {
            let q = &c.s[i];
            (g.src == "all" || if g.src == "GCEXP" { q.src != "CH" } else { q.src == g.src })
                && (g.dom.is_empty() || q.dom == g.dom)
                && (g.bench.is_empty() || q.bench.map(|b| b.to_string()).unwrap_or("null".into()) == g.bench)
        })
        .collect()
}

/// `gdVals` → (nilai, bobot, indeks sampel)
pub fn nilai(c: &DataGd, r: &[usize], e: usize, g: &Gd) -> Vec<(f64, f64, usize)> {
    let mut out = Vec::new();
    for &i in r {
        let x = c.s[i].v[e];
        if !x.is_finite() {
            continue;
        }
        if !g.dl && x <= c.dl[e] {
            continue;
        }
        out.push((x, if g.w { c.s[i].l } else { 1.0 }, i));
    }
    out
}

/// `gdStats` (versi cepat 0.7)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stat {
    pub n: usize,
    pub l: f64,
    pub min: f64,
    pub p025: f64,
    pub p25: f64,
    pub med: f64,
    pub p75: f64,
    pub p975: f64,
    pub max: f64,
    pub mean: f64,
    pub sd: f64,
    pub cv: f64,
}

impl Stat {
    pub fn ambil(&self, k: &str) -> f64 {
        match k {
            "min" => self.min,
            "p025" => self.p025,
            "p25" => self.p25,
            "med" => self.med,
            "p75" => self.p75,
            "p975" => self.p975,
            "max" => self.max,
            "mean" => self.mean,
            "sd" => self.sd,
            "cv" => self.cv,
            _ => f64::NAN,
        }
    }
}

pub fn stat(a: &[(f64, f64)]) -> Option<Stat> {
    let n = a.len();
    if n == 0 {
        return None;
    }
    let w0 = a[0].1;
    let (mut w, mut sw, mut eq) = (0.0, 0.0, true);
    for r in a {
        w += r.1;
        sw += r.0 * r.1;
        if r.1 != w0 {
            eq = false;
        }
    }
    let w = if w != 0.0 { w } else { 1.0 };
    let mean = sw / w;
    let mut ss = 0.0;
    for r in a {
        let d = r.0 - mean;
        ss += r.1 * d * d;
    }
    let sd = (ss / w).sqrt();
    let mut v: Vec<f64> = a.iter().map(|r| r.0).collect();
    let q: Box<dyn Fn(f64) -> f64> = if eq {
        v.sort_by(|x, y| x.total_cmp(y));
        let v2 = v.clone();
        Box::new(move |p: f64| v2[((p * n as f64 - 1e-9).ceil() as i64 - 1).clamp(0, n as i64 - 1) as usize])
    } else {
        let mut s: Vec<(f64, f64)> = a.to_vec();
        s.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut cq = vec![0.0; n];
        let mut acc = 0.0;
        for i in 0..n {
            acc += s[i].1;
            cq[i] = acc / w;
            v[i] = s[i].0;
        }
        let v2 = v.clone();
        Box::new(move |p: f64| {
            let (mut lo, mut hi) = (0usize, n - 1);
            while lo < hi {
                let m = (lo + hi) >> 1;
                if cq[m] >= p { hi = m } else { lo = m + 1 }
            }
            v2[lo]
        })
    };
    Some(Stat {
        n,
        l: w,
        min: v[0],
        p025: q(0.025),
        p25: q(0.25),
        med: q(0.5),
        p75: q(0.75),
        p975: q(0.975),
        max: v[n - 1],
        mean,
        sd,
        cv: if mean != 0.0 { sd / mean } else { f64::NAN },
    })
}

pub fn stat_v(v: &[(f64, f64, usize)]) -> Option<Stat> {
    stat(&v.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>())
}

/// `gdSpear` (Spearman; min 8 pasangan) → (r, n)
pub fn spearman(c: &DataGd, r: &[usize], a: usize, b: usize, pakai_dl: bool) -> (f64, usize) {
    let (da, db) = if pakai_dl { (c.dlc[a], c.dlc[b]) } else { (f64::NEG_INFINITY, f64::NEG_INFINITY) };
    let n0 = c.s.len();
    let mut m = vec![false; n0];
    for &i in r {
        m[i] = true;
    }
    let urut = |e: usize| {
        let mut ix: Vec<usize> = (0..n0).filter(|&i| c.s[i].v[e].is_finite()).collect();
        ix.sort_by(|&p, &q| c.s[p].v[e].partial_cmp(&c.s[q].v[e]).unwrap_or(std::cmp::Ordering::Equal));
        ix
    };
    let oa = urut(a);
    let mut ok = vec![false; n0];
    let mut n = 0;
    for &i in &oa {
        let (u, w) = (c.s[i].v[a], c.s[i].v[b]);
        if m[i] && w.is_finite() && u > da && w > db {
            ok[i] = true;
            n += 1;
        }
    }
    if n < 8 {
        return (f64::NAN, n);
    }
    if a == b {
        return (1.0, n);
    }
    let rank = |o: &[usize], e: usize| {
        let mut rk = vec![0.0; n0];
        let vi: Vec<usize> = o.iter().copied().filter(|&i| ok[i]).collect();
        let mut i = 0;
        while i < n {
            let mut j = i;
            let x = c.s[vi[i]].v[e];
            while j + 1 < n && c.s[vi[j + 1]].v[e] == x {
                j += 1;
            }
            let rr = (i + j) as f64 / 2.0;
            for t in i..=j {
                rk[vi[t]] = rr;
            }
            i = j + 1;
        }
        (rk, vi)
    };
    let (ra, vi) = rank(&oa, a);
    let (rb, _) = rank(&urut(b), b);
    let mx = (n as f64 - 1.0) / 2.0;
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for &i in &vi {
        let (dx, dy) = (ra[i] - mx, rb[i] - mx);
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    let d = sxx * syy;
    (sxy / (if d != 0.0 { d } else { 1.0 }).sqrt(), n)
}

/// rasio unsur (`gdRatios`)
#[derive(Clone, Debug, PartialEq)]
pub struct Rasio {
    pub k: String,
    pub num: Vec<String>,
    pub den: Option<String>,
    pub dens: Option<Vec<String>>,
}

pub fn rasio(el: &[String], cr: &[Rasio]) -> Vec<Rasio> {
    let f = |re: &str| el.iter().find(|e| regex_ok(re, &e.to_lowercase())).cloned();
    let (au, ag, cu, pb, zn, as_) = (f("^au"), f("^ag"), f("^cu"), f("^pb"), f("^zn"), f("^as(_|$)"));
    let mut out = Vec::new();
    let mut add = |k: &str, num: Vec<&Option<String>>, den: &Option<String>| {
        if num.iter().all(|x| x.is_some()) && den.is_some() {
            out.push(Rasio { k: k.into(), num: num.iter().map(|x| (*x).clone().unwrap()).collect(), den: den.clone(), dens: None });
        }
    };
    add("Ag/Au", vec![&ag], &au);
    add("Cu/Au", vec![&cu], &au);
    add("Zn/Pb", vec![&zn], &pb);
    add("(Pb+Zn)/Au", vec![&pb, &zn], &au);
    add("Cu/Zn", vec![&cu], &zn);
    add("As/Au", vec![&as_], &au);
    out.extend(cr.iter().cloned());
    out.into_iter().filter(|r| r.den.is_some() || r.dens.is_some()).collect()
}

/// `gdRV`
pub fn rasio_v(q: &Sampel, r: &Rasio, c: &DataGd) -> f64 {
    let v = |e: &str| c.idx(e).map(|i| q.v[i]).unwrap_or(f64::NAN);
    let mut a = 0.0;
    for e in &r.num {
        let x = v(e);
        if !x.is_finite() {
            return f64::NAN;
        }
        a += x;
    }
    if let Some(ds) = &r.dens {
        let mut b = 0.0;
        for e in ds {
            let x = v(e);
            if !x.is_finite() {
                return f64::NAN;
            }
            b += x;
        }
        return if b > 0.0 { a / b } else { f64::NAN };
    }
    let b = r.den.as_deref().map(v).unwrap_or(f64::NAN);
    if b > 0.0 && b.is_finite() { a / b } else { f64::NAN }
}

/// `gdSer`
pub fn seri(q: &Sampel, k: &str, rt: &[Rasio], c: &DataGd) -> f64 {
    match rt.iter().find(|r| r.k == k) {
        Some(r) => rasio_v(q, r, c),
        None => c.idx(k).map(|i| q.v[i]).unwrap_or(f64::NAN),
    }
}

/// satu seri profil vertikal dashboard: (nilai, tengah pita, n) per pita
pub struct SeriPv {
    pub k: String,
    pub rasio: bool,
    pub pts: Vec<(f64, f64, usize)>,
}

/// `gdPV` → (pita terurut, seri)
pub fn pv(c: &DataGd, r: &[usize], g: &Gd, rt: &[Rasio]) -> (Vec<f64>, Vec<SeriPv>) {
    let bw = if g.pv_b > 0.0 { g.pv_b } else { 5.0 };
    let mut ser: Vec<String> = g.pv_e.clone().unwrap_or_default();
    for k in g.pv_r.clone().unwrap_or_default() {
        if rt.iter().any(|x| x.k == k) {
            ser.push(k);
        }
    }
    let mut b: Vec<(f64, Vec<usize>)> = Vec::new();
    let mut bi: HashMap<u64, usize> = HashMap::new();
    for &i in r {
        let q = &c.s[i];
        let zz = if g.pv_dt { -q.dt } else { q.z };
        if !zz.is_finite() {
            continue;
        }
        let k = (zz / bw).floor() * bw;
        let j = *bi.entry(k.to_bits()).or_insert_with(|| {
            b.push((k, Vec::new()));
            b.len() - 1
        });
        b[j].1.push(i);
    }
    b.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
    let out = ser
        .iter()
        .map(|k| {
            let mut pts = Vec::new();
            for (z, l) in &b {
                let vv: Vec<(f64, f64)> = l
                    .iter()
                    .filter_map(|&i| {
                        let x = seri(&c.s[i], k, rt, c);
                        x.is_finite().then(|| (x, if g.w { c.s[i].l } else { 1.0 }))
                    })
                    .collect();
                if vv.len() >= 2 {
                    let st = stat(&vv).unwrap();
                    pts.push((if g.pv_s == "med" { st.med } else { st.mean }, z + bw / 2.0, vv.len()));
                }
            }
            SeriPv { k: k.clone(), rasio: rt.iter().any(|r| &r.k == k), pts }
        })
        .collect();
    (b.iter().map(|x| x.0).collect(), out)
}

/// `gdBench` → (baris [bench, rata2, n], auto 5 m, ukuran bench)
pub fn bench(c: &DataGd, r: &[usize], g: &Gd, rt: &[Rasio]) -> (Vec<(f64, f64, usize)>, bool, f64) {
    let auto = g.bm == "id" && !r.iter().any(|&i| c.s[i].bench.is_some());
    let bs = if auto { 5.0 } else if g.bm == "id" { 0.0 } else { g.bm.parse().unwrap_or(0.0) };
    let mut m: Vec<(f64, Vec<usize>)> = Vec::new();
    let mut ix: HashMap<u64, usize> = HashMap::new();
    for &i in r {
        let q = &c.s[i];
        let b = if bs != 0.0 { Some((q.z / bs).floor() * bs) } else { q.bench.map(|b| b as f64) };
        let Some(b) = b else { continue };
        let j = *ix.entry(b.to_bits()).or_insert_with(|| {
            m.push((b, Vec::new()));
            m.len() - 1
        });
        m[j].1.push(i);
    }
    m.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());
    let rows = m
        .iter()
        .map(|(b, l)| {
            let vv: Vec<(f64, f64)> = l
                .iter()
                .filter_map(|&i| {
                    let x = seri(&c.s[i], &g.b_el, rt, c);
                    x.is_finite().then(|| (x, if g.w { c.s[i].l } else { 1.0 }))
                })
                .collect();
            (*b, stat(&vv).map(|s| s.mean).unwrap_or(f64::NAN), l.len())
        })
        .collect();
    (rows, auto, bs)
}

/// `gdGroup` → (kelompok, statistik), maks 10
pub fn kelompok(c: &DataGd, r: &[usize], g: &Gd) -> Vec<(String, Stat)> {
    let Some(e) = c.idx(&g.k_el) else { return Vec::new() };
    let mut gs: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    for &i in r {
        let q = &c.s[i];
        let x = q.v[e];
        if !x.is_finite() || (!g.dl && x <= c.dl[e]) {
            continue;
        }
        let k = grp_val(q, &g.k_grp, c);
        let w = if g.w { q.l } else { 1.0 };
        match gs.iter_mut().find(|y| y.0 == k) {
            Some(y) => y.1.push((x, w)),
            None => gs.push((k, vec![(x, w)])),
        }
    }
    gs.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    gs.truncate(10);
    if g.k_grp == "ox" {
        let o = ["Oksida", "Transisi", "Sulfida", "Tanpa data"];
        let ix = |s: &str| o.iter().position(|x| *x == s).map(|x| x as i64).unwrap_or(-1);
        gs.sort_by_key(|a| ix(&a.0));
    }
    gs.into_iter().map(|(k, v)| (k, stat(&v).unwrap())).collect()
}

/// `gdScatter` → (titik [x, y, kelompok], nama kelompok, r Spearman)
pub fn sebar(c: &DataGd, r: &[usize], g: &Gd) -> (Vec<(f64, f64, usize)>, Vec<String>, f64) {
    let (Some(a), Some(b)) = (c.idx(&g.sx), c.idx(&g.sy)) else { return (Vec::new(), Vec::new(), f64::NAN) };
    let mut p = Vec::new();
    let mut gs: Vec<String> = Vec::new();
    for &i in r {
        let q = &c.s[i];
        let (x, y) = (q.v[a], q.v[b]);
        if !x.is_finite() || !y.is_finite() {
            continue;
        }
        let k = grp_val(q, &g.sc, c);
        let j = match gs.iter().position(|x| *x == k) {
            Some(j) => j,
            None => {
                gs.push(k);
                gs.len() - 1
            }
        };
        p.push((x, y, j));
    }
    let rr = spearman(c, r, a, b, false).0;
    (p, gs, rr)
}

/// median biasa (`med` di gdSum / gdOx)
pub fn median(a: &[f64]) -> f64 {
    let mut s: Vec<f64> = a.iter().copied().filter(|x| x.is_finite()).collect();
    s.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let m = s.len() >> 1;
    if s.is_empty() {
        f64::NAN
    } else if s.len() % 2 == 1 {
        s[m]
    } else {
        (s[m - 1] + s[m]) / 2.0
    }
}

/// `gdSum` → (kategori, seri [judul, warna, nilai]); None bila per domain tanpa intercept
pub fn ringkas(c: &DataGd, r: &[usize], g: &Gd, x: &[crate::analisis::Intercept]) -> Option<(Vec<String>, Vec<(String, u32, Vec<f64>)>, f64)> {
    let med = g.sum_v == "med";
    if g.sum_by == "dom" {
        if x.is_empty() {
            return None;
        }
        let mut doms: Vec<String> = Vec::new();
        for q in x {
            if !doms.contains(&q.d) {
                doms.push(q.d.clone());
            }
        }
        let ag = |d: &str, f: &dyn Fn(&crate::analisis::Intercept) -> f64| {
            let i: Vec<&crate::analisis::Intercept> = x.iter().filter(|q| q.d == d).collect();
            if med {
                median(&i.iter().map(|q| f(q)).collect::<Vec<_>>())
            } else {
                let w: f64 = i.iter().map(|q| q.l).sum();
                i.iter().map(|q| f(q) * q.l).sum::<f64>() / if w != 0.0 { w } else { 1.0 }
            }
        };
        let ser = vec![
            ("Tebal sebenarnya (m)".to_string(), 0x1f6feb, doms.iter().map(|d| ag(d, &|q| q.tt)).collect()),
            ("Au intercept".to_string(), 0xeb6834, doms.iter().map(|d| ag(d, &|q| q.au)).collect()),
            ("GT (g/t·m)".to_string(), 0x1baf7a, doms.iter().map(|d| ag(d, &|q| q.gt)).collect()),
            ("Jumlah intercept".to_string(), 0x8a92a3, doms.iter().map(|d| x.iter().filter(|q| &q.d == d).count() as f64).collect()),
        ];
        return Some((doms, ser, f64::NAN));
    }
    let mut gs: Vec<(String, Vec<usize>)> = Vec::new();
    for &i in r {
        let k = grp_val(&c.s[i], &g.sum_by, c);
        match gs.iter_mut().find(|x| x.0 == k) {
            Some(x) => x.1.push(i),
            None => gs.push((k, vec![i])),
        }
    }
    let mut ord: Vec<usize> = (0..gs.len()).collect();
    ord.sort_by(|&a, &b| gs[b].1.len().cmp(&gs[a].1.len()));
    ord.truncate(12);
    let e = c.idx(&g.sum_el);
    let cut = if kolom_au(&g.sum_el) {
        0.5
    } else {
        e.and_then(|e| stat_v(&nilai(c, r, e, g))).map(|s| s.p75).unwrap_or(f64::NAN)
    };
    let cats: Vec<String> = ord.iter().map(|&i| gs[i].0.clone()).collect();
    let vals = |i: usize| e.map(|e| nilai(c, &gs[i].1, e, g)).unwrap_or_default();
    let ser = vec![
        ("Panjang sampel (m)".to_string(), 0x1f6feb, ord.iter().map(|&i| gs[i].1.iter().map(|&j| c.s[j].l).sum()).collect()),
        (
            format!("{} {}", g.sum_el, if med { "median" } else { "rata2" }),
            0xeb6834,
            ord.iter().map(|&i| stat_v(&vals(i)).map(|s| if med { s.med } else { s.mean }).unwrap_or(f64::NAN)).collect(),
        ),
        (
            format!("% sampel ≥ {}", gd_f(cut, None)),
            0x1baf7a,
            ord.iter()
                .map(|&i| {
                    let v = vals(i);
                    if v.is_empty() { f64::NAN } else { v.iter().filter(|x| x.0 >= cut).count() as f64 / v.len() as f64 * 100.0 }
                })
                .collect(),
        ),
        (
            "Jumlah lubang".to_string(),
            0x8a92a3,
            ord.iter()
                .map(|&i| {
                    let mut ids: Vec<&str> = gs[i].1.iter().map(|&j| c.s[j].id.as_str()).collect();
                    ids.sort();
                    ids.dedup();
                    ids.len() as f64
                })
                .collect(),
        ),
    ];
    Some((cats, ser, cut))
}

/// `gdF`: angka ringkas id-ID
pub fn gd_f(v: f64, d: Option<usize>) -> String {
    if !v.is_finite() {
        return "–".into();
    }
    let a = v.abs();
    let x = match d {
        Some(d) => crate::saring::js_angka(&crate::komposit::to_fixed_s(v, d)),
        None if a >= 100.0 => js_round(v),
        None if a >= 10.0 => crate::saring::js_angka(&crate::komposit::to_fixed_s(v, 1)),
        None if a >= 1.0 => crate::saring::js_angka(&crate::komposit::to_fixed_s(v, 2)),
        None => crate::saring::js_angka(&to_precision(v, 2)),
    };
    crate::analisis::ogf(x, 3)
}

fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// `format!("{:.*e}", p - 1, v)` tetapi seri tepat (…5000) dibulatkan menjauhi nol seperti JS
/// (spesifikasi `toPrecision`: "bila ada dua n, pilih n yang lebih besar"); Rust membulatkan seri ke genap.
fn js_bulat_e(v: f64, p: usize) -> String {
    let s = format!("{:.*e}", p - 1, v);
    // ekspansi desimal f64 selalu berhingga (≤ 767 angka): cek seri secara eksak
    let l = format!("{:.*e}", p + 800, v.abs());
    let (ml, el) = l.split_once('e').unwrap();
    let dig: Vec<u8> = ml.bytes().filter(|c| c.is_ascii_digit()).map(|c| c - b'0').collect();
    if dig[p] != 5 || dig[p + 1..].iter().any(|&d| d != 0) {
        return s;
    }
    let mut d: Vec<u8> = dig[..p].to_vec();
    let mut e: i32 = el.parse().unwrap();
    let mut i = p;
    loop {
        if i == 0 {
            d.insert(0, 1);
            d.pop();
            e += 1;
            break;
        }
        i -= 1;
        if d[i] == 9 {
            d[i] = 0;
        } else {
            d[i] += 1;
            break;
        }
    }
    let ds: String = d.iter().map(|x| (b'0' + x) as char).collect();
    let m = if p > 1 { format!("{}.{}", &ds[..1], &ds[1..]) } else { ds };
    format!("{}{m}e{e}", if v < 0.0 { "-" } else { "" })
}

/// `Number.prototype.toPrecision(p)` untuk |v| < 1e21 (format desimal / eksponen seperti JS)
pub fn to_precision(v: f64, p: usize) -> String {
    if v == 0.0 {
        return if p > 1 { format!("0.{}", "0".repeat(p - 1)) } else { "0".into() };
    }
    let s = js_bulat_e(v, p);
    let (m, e) = s.split_once('e').unwrap();
    let e: i32 = e.parse().unwrap();
    if e < -6 || e >= p as i32 {
        let m = m.to_string();
        return format!("{m}e{}{}", if e < 0 { "-" } else { "+" }, e.abs());
    }
    let neg = m.starts_with('-');
    let dig: String = m.chars().filter(|c| c.is_ascii_digit()).collect();
    let r = if e >= 0 {
        let k = e as usize + 1;
        if k >= dig.len() { dig.clone() } else { format!("{}.{}", &dig[..k], &dig[k..]) }
    } else {
        format!("0.{}{}", "0".repeat((-e - 1) as usize), dig)
    };
    if neg { format!("-{r}") } else { r }
}

/// `gdUnit`
pub fn satuan(e: &str) -> &'static str {
    let l = e.to_lowercase();
    if l.starts_with("au") {
        "g/t"
    } else if l.contains("pct") || l.contains('%') {
        "%"
    } else if l.contains("ppm") {
        "ppm"
    } else if l.contains("ppb") {
        "ppb"
    } else if regex_ok(r"^s(x|c)s|^sxs", &l) {
        "%"
    } else {
        ""
    }
}

/// `gdNm`
pub fn nama_unsur(e: &str) -> String {
    let u = satuan(e);
    let l = e.to_lowercase();
    let berunit = (l.contains("ppm") || l.contains("ppb") || l.contains("pct") || l.contains('%')) && !l.starts_with("au");
    if !u.is_empty() && !berunit { format!("{e} ({u})") } else { e.to_string() }
}

/// `gdCol`
pub fn warna_unsur(e: &str) -> u32 {
    let k = e.split(['_', ' ', '\t', '(']).next().unwrap_or("");
    let k = {
        let mut end = e.len();
        for (i, ch) in e.char_indices() {
            if ch == '_' || ch.is_whitespace() || ch == '(' {
                end = i;
                break;
            }
        }
        let _ = k;
        &e[..end]
    };
    match k {
        "Au" => 0x1f6feb,
        "Ag" => 0xeb6834,
        "Cu" => 0x1baf7a,
        "Pb" => 0xe87ba4,
        "Zn" => 0x6250d6,
        "SxS" => 0xeda100,
        "As" => 0x8c564b,
        "S" => 0x17becf,
        _ => {
            let mut h: u32 = 0;
            for c in e.encode_utf16() {
                h = h.wrapping_mul(31).wrapping_add(c as u32);
            }
            GDP[(h as usize) % GDP.len()]
        }
    }
}

pub const GDP: [u32; 10] = [0x1f6feb, 0xeb6834, 0x1baf7a, 0x6250d6, 0xe87ba4, 0xeda100, 0x17becf, 0x8c564b, 0x7f7f7f, 0xbcbd22];

/// `gdRange`
pub fn rentang(vs: &[f64], log: bool) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &v in vs {
        if v.is_finite() && (!log || v > 0.0) {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    if !lo.is_finite() {
        return (if log { 0.01 } else { 0.0 }, 1.0);
    }
    if log {
        let a = 10f64.powf((lo.log10() + 1e-9).floor());
        let b = 10f64.powf((hi.log10() - 1e-9).ceil());
        return (a, if b != 0.0 && b.is_finite() { b } else { lo * 10.0 });
    }
    let mut pad = (hi - lo) * 0.06;
    if pad == 0.0 {
        pad = hi.abs() * 0.1;
    }
    if pad == 0.0 {
        pad = 1.0;
    }
    (if lo >= 0.0 && lo - pad < 0.0 { 0.0 } else { lo - pad }, hi + pad)
}

/// `gdScale`
pub fn skala(lo: f64, hi: f64, a: f64, b: f64, log: bool) -> impl Fn(f64) -> f64 + use<> {
    let (l0, l1, lo2) = if log {
        let lo = lo.max(1e-6);
        let hi = hi.max(lo * 1.0001);
        (lo.log10(), hi.log10(), lo)
    } else {
        (lo, hi, lo)
    };
    let _ = lo2;
    move |v: f64| {
        if log {
            let d = l1 - l0;
            a + (v.max(1e-9).log10() - l0) / (if d != 0.0 { d } else { 1.0 }) * (b - a)
        } else {
            let d = l1 - l0;
            a + (v - l0) / (if d != 0.0 { d } else { 1.0 }) * (b - a)
        }
    }
}

/// `gdTicks`
pub fn tik(lo: f64, hi: f64, log: bool, n: usize) -> Vec<f64> {
    if log {
        let mut t = Vec::new();
        let k0 = lo.max(1e-6).log10().floor() as i32;
        let k1 = hi.max(1e-6).log10().ceil() as i32;
        for k in k0..=k1 {
            let v = 10f64.powi(k);
            if v >= lo * 0.999 && v <= hi * 1.001 {
                t.push(v);
            }
        }
        if t.len() < 2 {
            return vec![lo, hi];
        }
        return t;
    }
    let n = if n == 0 { 4 } else { n } as f64;
    let mut q = (hi - lo) / n;
    if q == 0.0 || !q.is_finite() {
        q = 1.0;
    }
    let st = 10f64.powf(q.log10().floor());
    let m = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().find(|f| (hi - lo) / (st * f) <= n).unwrap_or(10.0);
    let step = st * m;
    let mut t = Vec::new();
    let mut v = (lo / step).ceil() * step;
    while v <= hi + step * 1e-6 && t.len() < 200 {
        t.push(crate::saring::js_angka(&to_precision(v, 10)));
        v += step;
    }
    t
}

/// kuantil normal baku (`zq` di gdDist)
pub fn zq(p: f64) -> f64 {
    let p = p.clamp(1e-6, 1.0 - 1e-6);
    let a = [-39.6968, 220.946, -275.929, 138.358, -30.6648, 2.50663];
    let b = [-54.4761, 161.586, -155.699, 66.8013, -13.2806];
    let c = [-0.00778489, -0.322396, -2.40076, -2.54973, 4.37466, 2.93816];
    let d = [0.00778470, 0.322467, 2.44513, 3.75441];
    let pl = 0.02425;
    if p < pl {
        let q = (-2.0 * p.ln()).sqrt();
        return (((((c[0] * q + c[1]) * q + c[2]) * q + c[3]) * q + c[4]) * q + c[5]) / ((((d[0] * q + d[1]) * q + d[2]) * q + d[3]) * q + 1.0);
    }
    if p > 1.0 - pl {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        return -(((((c[0] * q + c[1]) * q + c[2]) * q + c[3]) * q + c[4]) * q + c[5]) / ((((d[0] * q + d[1]) * q + d[2]) * q + d[3]) * q + 1.0);
    }
    let q = p - 0.5;
    let r = q * q;
    (((((a[0] * r + a[1]) * r + a[2]) * r + a[3]) * r + a[4]) * r + a[5]) * q / (((((b[0] * r + b[1]) * r + b[2]) * r + b[3]) * r + b[4]) * r + 1.0)
}

/// titik probability plot (`gdDist` mode prob): (z, nilai)
pub fn prob(vs: &[(f64, f64, usize)]) -> Vec<(f64, f64)> {
    let mut s: Vec<(f64, f64)> = vs.iter().map(|x| (x.0, x.1)).collect();
    s.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let w: f64 = s.iter().map(|r| r.1).sum();
    let step = (s.len() / 500).max(1);
    let mut acc = 0.0;
    let mut pts = Vec::new();
    for (i, r) in s.iter().enumerate() {
        acc += r.1;
        if i % step == 0 || i == s.len() - 1 {
            pts.push((zq((acc - r.1 / 2.0) / w), r.0));
        }
    }
    pts
}

/// CSV statistik (`gd-csv`, tanpa BOM)
pub fn csv_stat(st: &[(String, Stat)]) -> String {
    let js = crate::bor::js_angka;
    let mut l = vec!["Unsur,n,Panjang_m,Min,P2.5,P25,Median,Rata2,P75,P97.5,Maks,SD,CV".to_string()];
    for (e, s) in st {
        l.push(
            [
                e.clone(),
                s.n.to_string(),
                crate::komposit::to_fixed_s(s.l, 2),
                js(s.min),
                js(s.p025),
                js(s.p25),
                js(s.med),
                js(crate::saring::js_angka(&to_precision(s.mean, 6))),
                js(s.p75),
                js(s.p975),
                js(s.max),
                js(crate::saring::js_angka(&to_precision(s.sd, 6))),
                js(crate::saring::js_angka(&crate::komposit::to_fixed_s(s.cv, 3))),
            ]
            .join(","),
        );
    }
    l.join("\r\n") + "\r\n"
}

/// CSV batas oksidasi per lubang (`gdOxCsv`, tanpa BOM)
pub fn csv_ox(ox: &[OxLubang]) -> String {
    let f = |v: Option<f64>| v.filter(|x| x.is_finite()).map(|x| crate::komposit::to_fixed_s(x, 2)).unwrap_or_default();
    let mut l = vec!["Hole_ID,Sumber,E,N,RL_collar,n_sampel_S,Dasar_oksida_m,RL_dasar_oksida,Kedalaman_vertikal_dasar_oksida,Puncak_sulfida_m,RL_puncak_sulfida,Kedalaman_vertikal_puncak_sulfida,Tebal_transisi_m,Catatan".to_string()];
    for o in ox {
        l.push(
            [
                o.id.clone(),
                o.src.to_string(),
                f(Some(o.e)),
                f(Some(o.nn)),
                f(Some(o.cz)),
                o.n.to_string(),
                f(Some(o.bo)),
                f(Some(o.pb[2])),
                f(Some(o.dbo)),
                f(o.ts),
                o.pt.map(|p| f(Some(p[2]))).unwrap_or_default(),
                f(o.dts),
                o.ts.map(|t| f(Some(t - o.bo))).unwrap_or_default(),
                if o.no_ox { "tanpa oksida di sampel SxS".into() } else if o.ts.is_none() { "sulfida belum tercapai".into() } else { String::new() },
            ]
            .join(","),
        );
    }
    l.join("\r\n") + "\r\n"
}

#[cfg(test)]
mod uji_presisi {
    use super::to_precision;

    /// regresi: seri tepat dibulatkan ke atas seperti JS (dulu ke genap: 16.5 → "16")
    #[test]
    fn to_precision_seri_seperti_js() {
        // acuan: node -e 'console.log((16.5).toPrecision(2), (0.125).toPrecision(2), (2.5).toPrecision(1), (1.005).toPrecision(3))'
        assert_eq!(to_precision(16.5, 2), "17");
        assert_eq!(to_precision(0.125, 2), "0.13");
        assert_eq!(to_precision(2.5, 1), "3");
        assert_eq!(to_precision(1.005, 3), "1.00");
        assert_eq!(to_precision(-16.5, 2), "-17");
        assert_eq!(to_precision(9.5, 1), "1e+1");
        assert_eq!(to_precision(99.5, 2), "1.0e+2");
        assert_eq!(to_precision(0.5477225575, 3), "0.548");
    }
}
