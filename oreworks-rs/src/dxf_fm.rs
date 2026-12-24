//! Impor DXF pemetaan (`dxfRead`, `dxfGrades`, `fmDxfPlan`, `fmDxfApply`): garis per layer → vein / kontak /
//! jejak struktur / poligon, titik berlabel kadar → grab sample, titik ber-atribut DIP + DIP_AZI → titik struktur.

use crate::pemetaan::{fm_cum, fmk, jn, kunci, parse_float, pts};
use crate::struktur::Stp;
use serde_json::{json, Map, Value as J};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
pub enum Tipe {
    Garis,
    Titik,
    Teks,
    Ins,
}

#[derive(Debug, Clone)]
pub struct Ent {
    pub t: Tipe,
    pub lay: String,
    pub pts: Vec<[f64; 3]>,
    pub closed: bool,
    pub d3: bool,
    pub el: f64,
    pub text: String,
    pub att: Option<Vec<(String, String)>>,
    // INSERT
    name: String,
    x: f64,
    y: f64,
    z: f64,
    sx: f64,
    sy: f64,
    rot: f64,
}

impl Ent {
    fn baru(t: Tipe, lay: &str) -> Ent {
        Ent { t, lay: lay.to_string(), pts: vec![], closed: false, d3: false, el: f64::NAN, text: String::new(), att: None, name: String::new(), x: 0.0, y: 0.0, z: 0.0, sx: 1.0, sy: 1.0, rot: 0.0 }
    }
    pub fn atribut(&self, k: &str) -> Option<&str> {
        self.att.as_ref().and_then(|a| a.iter().find(|x| x.0 == k).map(|x| x.1.as_str()))
    }
}

#[derive(Default)]
struct Cur {
    t: String,
    lay: String,
    name: String,
    tag: String,
    text: String,
    fl: i64,
    has_att: bool,
    el: f64,
    sx: f64,
    sy: f64,
    rot: f64,
    x: f64,
    y: f64,
    z: f64,
    hz: bool,
    x2: f64,
    y2: f64,
    z2: f64,
    hz2: bool,
    px: Option<[f64; 2]>,
    pts: Vec<[f64; 2]>,
}

fn atau0(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 { 0.0 } else { x }
}

/// `n|0` JS
fn bit_or0(n: f64) -> i64 {
    if !n.is_finite() { 0 } else { (n.trunc() as i64) as i32 as i64 }
}

/// `dxfRead`: garis (LINE / LWPOLYLINE / POLYLINE) dan titik (POINT, INSERT ber-blok) dengan label teks terdekat
pub fn dxf_read(txt: &str) -> Vec<Ent> {
    let l: Vec<&str> = txt.split('\n').map(|s| s.strip_suffix('\r').unwrap_or(s)).collect();
    let mut blocks: HashMap<String, Vec<Ent>> = HashMap::new();
    let mut top: Vec<Ent> = Vec::new();
    let mut sec = String::new();
    let mut want_sec = false;
    let mut blk: Option<(String, Vec<Ent>)> = None;
    let mut cur: Option<Cur> = None;
    let mut poly: Option<Ent> = None;
    let mut ins: Option<Ent> = None;
    fn emit(e: Ent, blk: &mut Option<(String, Vec<Ent>)>, sec: &str, top: &mut Vec<Ent>) {
        if let Some(b) = blk.as_mut() {
            b.1.push(e);
        } else if sec == "ENTITIES" || sec.is_empty() {
            top.push(e);
        }
    }
    macro_rules! fin {
        () => {
            if let Some(e) = cur.take() {
                let z1 = if e.hz { e.z } else { f64::NAN };
                match e.t.as_str() {
                    "BLOCK" => {
                        if let Some(b) = blk.as_mut() {
                            b.0 = e.name.clone();
                        }
                    }
                    "VERTEX" => {
                        if let Some(p) = poly.as_mut() {
                            if e.x.is_finite() && e.y.is_finite() {
                                p.pts.push([e.x, e.y, z1]);
                            }
                        }
                    }
                    "POLYLINE" => {
                        let mut p = Ent::baru(Tipe::Garis, &e.lay);
                        p.closed = e.fl & 1 != 0;
                        p.d3 = e.fl & 8 != 0;
                        p.el = z1;
                        poly = Some(p);
                    }
                    "LWPOLYLINE" => {
                        let mut ps = e.pts.clone();
                        if let Some(px) = e.px {
                            ps.push(px);
                        }
                        if ps.len() > 1 {
                            let z = if e.el.is_finite() && e.el != 0.0 { e.el } else { f64::NAN };
                            let mut g = Ent::baru(Tipe::Garis, &e.lay);
                            g.pts = ps.iter().map(|p| [p[0], p[1], z]).collect();
                            g.closed = e.fl & 1 != 0;
                            emit(g, &mut blk, &sec, &mut top);
                        }
                    }
                    "LINE" => {
                        if e.x.is_finite() && e.x2.is_finite() {
                            let mut g = Ent::baru(Tipe::Garis, &e.lay);
                            g.pts = vec![[e.x, e.y, z1], [e.x2, e.y2, if e.hz2 { e.z2 } else { f64::NAN }]];
                            emit(g, &mut blk, &sec, &mut top);
                        }
                    }
                    "POINT" => {
                        if e.x.is_finite() && e.y.is_finite() {
                            let mut g = Ent::baru(Tipe::Titik, &e.lay);
                            g.pts = vec![[e.x, e.y, z1]];
                            emit(g, &mut blk, &sec, &mut top);
                        }
                    }
                    "TEXT" | "MTEXT" => {
                        let mut g = Ent::baru(Tipe::Teks, &e.lay);
                        g.text = e.text.clone();
                        g.pts = vec![[e.x, e.y, z1]];
                        emit(g, &mut blk, &sec, &mut top);
                    }
                    "INSERT" => {
                        let mut o = Ent::baru(Tipe::Ins, &e.lay);
                        o.name = e.name.clone();
                        o.x = atau0(e.x);
                        o.y = atau0(e.y);
                        o.z = if e.hz { e.z } else { 0.0 };
                        o.sx = if e.sx.is_finite() { e.sx } else { 1.0 };
                        o.sy = if e.sy.is_finite() { e.sy } else { 1.0 };
                        o.rot = atau0(e.rot);
                        o.att = Some(Vec::new());
                        if e.has_att {
                            ins = Some(o);
                        } else {
                            emit(o, &mut blk, &sec, &mut top);
                        }
                    }
                    "ATTRIB" => {
                        if let Some(i) = ins.as_mut() {
                            if !e.tag.is_empty() {
                                let a = i.att.get_or_insert_with(Vec::new);
                                let k = e.tag.to_uppercase();
                                match a.iter_mut().find(|x| x.0 == k) {
                                    Some(x) => x.1 = e.text.clone(),
                                    None => a.push((k, e.text.clone())),
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        };
    }
    const JENIS: [&str; 9] = ["POLYLINE", "VERTEX", "LWPOLYLINE", "LINE", "POINT", "TEXT", "MTEXT", "INSERT", "ATTRIB"];
    let mut i = 0;
    while i + 1 < l.len() {
        let c = l[i].trim();
        let v = l[i + 1].trim();
        i += 2;
        if c == "0" {
            fin!();
            match v {
                "SECTION" => {
                    want_sec = true;
                    continue;
                }
                "ENDSEC" => {
                    sec.clear();
                    continue;
                }
                "EOF" => break,
                "BLOCK" => {
                    blk = Some((String::new(), Vec::new()));
                    cur = Some(Cur { t: "BLOCK".into(), el: f64::NAN, sx: f64::NAN, sy: f64::NAN, rot: f64::NAN, x: f64::NAN, y: f64::NAN, z: f64::NAN, x2: f64::NAN, y2: f64::NAN, z2: f64::NAN, ..Default::default() });
                    continue;
                }
                "ENDBLK" => {
                    if let Some(mut b) = blk.take() {
                        if let Some(p) = poly.take() {
                            if p.pts.len() > 1 {
                                b.1.push(p);
                            }
                        }
                        blocks.insert(b.0, b.1);
                    }
                    continue;
                }
                "SEQEND" => {
                    if let Some(p) = poly.take() {
                        if p.pts.len() > 1 {
                            emit(p, &mut blk, &sec, &mut top);
                        }
                    } else if let Some(o) = ins.take() {
                        emit(o, &mut blk, &sec, &mut top);
                    }
                    continue;
                }
                _ => {}
            }
            if v != "VERTEX" {
                if let Some(p) = poly.take() {
                    if p.pts.len() > 1 {
                        emit(p, &mut blk, &sec, &mut top);
                    }
                }
            }
            if v != "ATTRIB" {
                if let Some(o) = ins.take() {
                    emit(o, &mut blk, &sec, &mut top);
                }
            }
            cur = JENIS.contains(&v).then(|| Cur { t: v.to_string(), el: f64::NAN, sx: f64::NAN, sy: f64::NAN, rot: f64::NAN, x: f64::NAN, y: f64::NAN, z: f64::NAN, x2: f64::NAN, y2: f64::NAN, z2: f64::NAN, ..Default::default() });
            continue;
        }
        if want_sec && c == "2" {
            sec = v.to_string();
            want_sec = false;
            continue;
        }
        let Some(e) = cur.as_mut() else { continue };
        let n = parse_float(v);
        match c {
            "8" => e.lay = v.to_string(),
            "2" => {
                if e.t == "BLOCK" || e.t == "INSERT" {
                    e.name = v.to_string();
                } else if e.t == "ATTRIB" {
                    e.tag = v.to_string();
                }
            }
            "1" => e.text = v.to_string(),
            "70" => e.fl = bit_or0(n),
            "66" => e.has_att = n == 1.0,
            "38" => e.el = n,
            "41" => e.sx = n,
            "42" => e.sy = n,
            "50" => e.rot = n,
            "10" => {
                if e.t == "LWPOLYLINE" {
                    if let Some(px) = e.px.take() {
                        e.pts.push(px);
                    }
                    e.px = Some([n, f64::NAN]);
                } else {
                    e.x = n;
                }
            }
            "20" => {
                if e.t == "LWPOLYLINE" {
                    if let Some(px) = e.px.as_mut() {
                        px[1] = n;
                    }
                } else {
                    e.y = n;
                }
            }
            "30" => {
                e.z = n;
                e.hz = true;
            }
            "11" => e.x2 = n,
            "21" => e.y2 = n,
            "31" => {
                e.z2 = n;
                e.hz2 = true;
            }
            _ => {}
        }
    }
    fin!();
    if let Some(p) = poly.take() {
        if p.pts.len() > 1 {
            emit(p, &mut blk, &sec, &mut top);
        }
    }
    if let Some(o) = ins.take() {
        emit(o, &mut blk, &sec, &mut top);
    }
    let label = |g: Vec<Ent>| -> Vec<Ent> {
        let tx: Vec<(f64, f64, String)> = g.iter().filter(|e| e.t == Tipe::Teks).map(|e| (e.pts[0][0], e.pts[0][1], e.text.clone())).collect();
        g.into_iter()
            .filter(|e| e.t != Tipe::Teks)
            .map(|mut p| {
                if p.t == Tipe::Titik {
                    let mut b: Option<&String> = None;
                    let mut bd = 1e18;
                    for t in &tx {
                        let dd = (t.0 - p.pts[0][0]).hypot(t.1 - p.pts[0][1]);
                        if dd < bd {
                            bd = dd;
                            b = Some(&t.2);
                        }
                    }
                    if let Some(b) = b {
                        if tx.len() == 1 || bd < 0.5 {
                            p.text = b.clone();
                        }
                    }
                }
                p
            })
            .collect()
    };
    let mut out: Vec<Ent> = Vec::new();
    let mut direct = Vec::new();
    for e in top {
        if e.t != Tipe::Ins {
            direct.push(e);
            continue;
        }
        let Some(b) = blocks.get(&e.name) else { continue };
        let (sn, cs) = (e.rot * std::f64::consts::PI / 180.0).sin_cos();
        let g: Vec<Ent> = b
            .iter()
            .map(|q| {
                let mut q = q.clone();
                q.att = e.att.clone();
                q.pts = q.pts.iter().map(|p| [e.x + (p[0] * e.sx * cs - p[1] * e.sy * sn), e.y + (p[0] * e.sx * sn + p[1] * e.sy * cs), if p[2].is_finite() { p[2] + e.z } else { f64::NAN }]).collect();
                q
            })
            .collect();
        out.extend(label(g));
    }
    out.extend(label(direct));
    for e in out.iter_mut() {
        if e.t == Tipe::Garis {
            if !e.d3 && e.el.is_finite() && e.el != 0.0 {
                for p in e.pts.iter_mut() {
                    if !p[2].is_finite() || p[2] == 0.0 {
                        p[2] = e.el;
                    }
                }
            }
            if e.pts.iter().all(|p| p[2] == 0.0) {
                e.pts.iter_mut().for_each(|p| p[2] = f64::NAN);
            }
            let n = e.pts.len();
            if n > 2 && (e.pts[0][0] - e.pts[n - 1][0]).hypot(e.pts[0][1] - e.pts[n - 1][1]) < 1e-6 {
                e.pts.pop();
                if e.pts.len() > 2 {
                    e.closed = true;
                }
            }
            let o = e.pts.clone();
            let z0 = |x: f64| if x.is_nan() || x == 0.0 { 0.0 } else { x };
            e.pts = o.iter().enumerate().filter(|(i, p)| *i == 0 || { let q = o[i - 1]; ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (z0(p[2]) - z0(q[2])).powi(2)).sqrt() > 1e-6 }).map(|x| *x.1).collect();
        } else if e.t == Tipe::Titik {
            if let Some(a) = &e.att {
                let g = |k: &str| a.iter().find(|x| x.0 == k).map(|x| x.1.clone()).filter(|s| !s.is_empty());
                let s = g("ELEVATION").or_else(|| g("ELEV")).or_else(|| g("Z")).unwrap_or_default();
                let el = parse_float(&s.replacen(',', ".", 1));
                if !e.pts[0][2].is_finite() && el.is_finite() {
                    e.pts[0][2] = el;
                }
            }
        }
    }
    out.into_iter().filter(|e| e.t == Tipe::Titik || (e.t != Tipe::Ins && e.pts.len() > 1)).collect()
}

/// `dxfGrades`: "Au: 1,5 ppm", "Cu 0.2%" … → {Au_ppm: 1.5, Cu_ppm: 2000}
pub fn dxf_grades(t: &str) -> Map<String, J> {
    static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)(?:^|[^A-Za-z])(Au|Ag|Cu|Pb|Zn|As|Sb)\s*[:=_]?\s*([<>]?)\s*_?\s*(\d+(?:[.,]\d+)?)\s*(%|ppm|ppb|g/t|gpt)?").unwrap());
    let mut v = Map::new();
    let s = format!(" {t}");
    for m in RE.captures_iter(&s) {
        let e = &m[1];
        let el = format!("{}{}", e[..1].to_uppercase(), e[1..].to_lowercase());
        let u = m.get(4).map(|x| x.as_str().to_lowercase()).unwrap_or_default();
        let mut x = parse_float(&m[3].replacen(',', ".", 1));
        if !x.is_finite() {
            continue;
        }
        if u == "%" {
            x *= 10000.0;
        } else if u == "ppb" {
            x /= 1000.0;
        }
        let r = parse_float(&crate::komposit::to_fixed_s(x, 4));
        v.insert(format!("{el}_ppm"), jn(r));
    }
    v
}

pub struct Grup {
    pub file: String,
    pub lay: String,
    pub ents: Vec<Ent>,
    pub len: f64,
    pub kind: String,
    pub guess: bool,
}

pub struct TitikDx {
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub v: Map<String, J>,
    pub tx: String,
    pub file: String,
    pub dup: bool,
}

pub struct StpDx {
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub dip: f64,
    pub dd: f64,
    pub file: String,
}

pub struct Rencana {
    pub files: Vec<String>,
    pub lines: Vec<Grup>,
    pub smp: Vec<TitikDx>,
    pub named: Vec<TitikDx>,
    pub stp: Vec<StpDx>,
    pub bad: Vec<String>,
    /// titik berelevasi untuk mengisi elevasi kosong (≤ 50 m)
    kz: Vec<[f64; 3]>,
}

fn bad_pt(p: &[f64; 3]) -> bool {
    !p[0].is_finite() || !p[1].is_finite() || (p[0].abs() > 1e4 && p[1].abs() < 1e3) || (p[1].abs() > 1e4 && p[0].abs() < 1e3) || (p[2].is_finite() && p[2].abs() > 2e4)
}

/// `isFinite(x)` lalu `+x` JS untuk nilai JSON (null → 0)
fn angka_js(v: Option<&J>) -> Option<f64> {
    match v? {
        J::Null => Some(0.0),
        J::Number(n) => n.as_f64(),
        J::Bool(b) => Some(*b as i32 as f64),
        J::String(s) => {
            let t = s.trim();
            if t.is_empty() { Some(0.0) } else { t.parse::<f64>().ok().filter(|x| x.is_finite()) }
        }
        _ => None,
    }
}

/// `fmDxfPlan`: `files` = (nama, entitas dxf_read); `fm` = bagian pemetaan; `collar` = titik collar lubang aktif (koordinat dunia)
pub fn rencana(files: Vec<(String, Vec<Ent>)>, fm: &J, collar: &[[f64; 3]]) -> Rencana {
    let mut p = Rencana { files: files.iter().map(|f| f.0.clone()).collect(), lines: vec![], smp: vec![], named: vec![], stp: vec![], bad: vec![], kz: vec![] };
    let re_v = regex::Regex::new(r"(?i)vein|(^|[_\-\s])(vn|qv|qz|qtz)|urat|quartz|kuarsa|rhodo|carb|crb").unwrap();
    let re_k = regex::Regex::new(r"(?i)kontak|contact|lith|batas").unwrap();
    let re_s = regex::Regex::new(r"(?i)fault|sesar|struk|joint|kekar|shear|patahan").unwrap();
    let mut gi: HashMap<String, usize> = HashMap::new();
    for (nama, ents) in &files {
        let mut nb = 0;
        for e in ents {
            if e.pts.iter().any(bad_pt) {
                nb += 1;
                continue;
            }
            if e.t == Tipe::Garis {
                let k = format!("{nama}|{}", e.lay);
                let i = *gi.entry(k).or_insert_with(|| {
                    let lay = if e.lay.is_empty() { "(tanpa layer)".to_string() } else { e.lay.clone() };
                    let kind = if re_v.is_match(&lay) { "vein" } else if re_k.is_match(&lay) { "kon" } else if re_s.is_match(&lay) { "sl" } else { "" };
                    p.lines.push(Grup { file: nama.clone(), lay, ents: vec![], len: 0.0, kind: kind.into(), guess: false });
                    p.lines.len() - 1
                });
                let g = &mut p.lines[i];
                for w in e.pts.windows(2) {
                    g.len += (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
                }
                g.ents.push(e.clone());
            } else {
                let q = e.pts[0];
                let a = |k: &str| e.atribut(k);
                let dip = parse_float(a("DIP").unwrap_or(""));
                let dd = parse_float(a("DIP_AZI").or_else(|| a("DIPDIR")).or_else(|| a("DIP_DIRECTION")).unwrap_or(""));
                let st = parse_float(a("STRIKE_AZI").or_else(|| a("STRIKE")).unwrap_or(""));
                if dip.is_finite() && (dd.is_finite() || st.is_finite()) {
                    p.stp.push(StpDx { e: q[0], n: q[1], z: q[2], dip, dd: if dd.is_finite() { dd } else { st + 90.0 }, file: nama.clone() });
                    continue;
                }
                let tx = if !e.text.is_empty() { e.text.clone() } else { e.lay.clone() };
                let v = dxf_grades(&tx);
                let t = TitikDx { e: q[0], n: q[1], z: q[2], v: v.clone(), tx, file: nama.clone(), dup: false };
                if !v.is_empty() {
                    p.smp.push(t);
                } else {
                    p.named.push(t);
                }
            }
        }
        if nb > 0 {
            p.bad.push(format!("{nama}: {nb} objek berkoordinat tidak wajar dilewati (Easting / Northing tidak sepasang, kemungkinan kolom Y dan Z tertukar saat ekspor)"));
        }
    }
    // garis tanpa nama jenis mengikuti jenis terbanyak di file yang sama
    for i in 0..p.lines.len() {
        if !p.lines[i].kind.is_empty() {
            continue;
        }
        let mut c: Vec<(String, usize)> = Vec::new();
        for q in p.lines.iter().filter(|q| q.file == p.lines[i].file && !q.kind.is_empty()) {
            match c.iter_mut().find(|x| x.0 == q.kind) {
                Some(x) => x.1 += q.ents.len(),
                None => c.push((q.kind.clone(), q.ents.len())),
            }
        }
        c.sort_by(|a, b| b.1.cmp(&a.1));
        let g = &mut p.lines[i];
        g.kind = if g.ents.iter().all(|e| e.closed) { "pol".into() } else { c.first().map(|x| x.0.clone()).unwrap_or_else(|| "vein".into()) };
        g.guess = true;
    }
    // titik kembar: yang berkadar menang atas yang hanya bernama
    let key = |q: &TitikDx| format!("{}|{}", crate::komposit::to_fixed_s(q.e, 2), crate::komposit::to_fixed_s(q.n, 2));
    let mut seen = HashSet::new();
    p.smp.retain(|q| seen.insert(format!("{}|{}", key(q), serde_json::to_string(&q.v).unwrap_or_default())));
    let sk: HashSet<String> = p.smp.iter().map(key).collect();
    let mut s2 = HashSet::new();
    p.named.retain(|q| {
        let k = key(q);
        !sk.contains(&k) && s2.insert(k)
    });
    // sampel yang sama dengan interval channel (≤ 2 m dari titik tengah, Au sama) atau grab yang sudah ada
    let els: Vec<String> = fm["els"].as_array().map(|a| a.iter().map(crate::pemetaan::js_str).collect()).unwrap_or_default();
    let ff = fm["F"].as_array().cloned().unwrap_or_default();
    let mut mids: Vec<(f64, f64, f64, bool)> = Vec::new();
    if let Some(auk) = crate::kanal::au_key(&els) {
        for f in &ff {
            let k = kunci(f);
            if k == "ch" && f["iv"].is_array() {
                let pp = pts(f);
                let c = fm_cum(&pp);
                for v in f["iv"].as_array().unwrap() {
                    let a = v["v"].get(&auk);
                    if a.is_some_and(|x| !x.is_null()) {
                        if let Some(a) = angka_js(a) {
                            let m = crate::bor::path_at(&pp, &c, (v["f"].as_f64().unwrap_or(f64::NAN) + v["t"].as_f64().unwrap_or(f64::NAN)) / 2.0);
                            mids.push((m[0], m[1], a, false));
                        }
                    }
                }
            } else if k == "grab" && f["a"]["v"].is_object() {
                if let Some(a) = angka_js(f["a"]["v"].get(&auk)) {
                    let q = pts(f)[0];
                    mids.push((q[0], q[1], a, true));
                }
            }
        }
    }
    for q in p.smp.iter_mut() {
        q.dup = match q.v.get("Au_ppm").and_then(|x| x.as_f64()) {
            Some(a) => mids.iter().any(|m| (m.0 - q.e).hypot(m.1 - q.n) <= if m.3 { 0.05 } else { 2.0 } && (m.2 - a).abs() <= 0.011),
            None => false,
        };
    }
    // elevasi yang diketahui: dari file ini, fitur pemetaan, collar
    for (_, ents) in &files {
        for e in ents {
            for q in &e.pts {
                if q[2].is_finite() && !bad_pt(q) {
                    p.kz.push(*q);
                }
            }
        }
    }
    for f in &ff {
        p.kz.extend(pts(f));
    }
    p.kz.extend_from_slice(collar);
    p
}

#[derive(Default, Debug)]
pub struct ZStat {
    pub topo: usize,
    pub near: usize,
    pub none: usize,
}

impl Rencana {
    /// `P.zOf`
    fn z_of(&self, e: f64, n: f64, topo: &dyn Fn(f64, f64) -> f64, zs: &mut ZStat) -> f64 {
        let t = topo(e, n);
        if t.is_finite() {
            zs.topo += 1;
            return t;
        }
        let (mut b, mut bd) = (f64::NAN, 50.0);
        for p in &self.kz {
            let dd = (p[0] - e).hypot(p[1] - n);
            if dd < bd {
                bd = dd;
                b = p[2];
            }
        }
        if b.is_finite() {
            zs.near += 1;
        } else {
            zs.none += 1;
        }
        b
    }
}

/// pilihan di daftar (`fmdx-s`, `fmdx-d`, `fmdx-n`, `fmdx-t`, `fmdx-k`)
pub struct Pilihan {
    pub sampel: bool,
    pub lewati_dup: bool,
    pub bernama: bool,
    pub stp: bool,
    pub kat: String,
}

impl Default for Pilihan {
    fn default() -> Self {
        Pilihan { sampel: true, lewati_dup: true, bernama: false, stp: true, kat: "vein".into() }
    }
}

#[derive(Default, Debug)]
pub struct Hasil {
    pub line: usize,
    pub pt: usize,
    pub stp: usize,
    pub noz: usize,
    pub dup_l: usize,
    pub jump: Vec<String>,
    pub zs: ZStat,
    /// semua titik yang diimpor (untuk arahkan kamera)
    pub zp: Vec<[f64; 3]>,
}

fn r3(x: f64) -> f64 {
    parse_float(&crate::komposit::to_fixed_s(x, 3))
}

fn bn(s: &str) -> String {
    match s.rfind('.') {
        Some(i) => s[..i].to_string(),
        None => s.to_string(),
    }
}

/// `fmNextNm`
pub fn nama_berikut(ff: &[J], k: &str) -> String {
    let pre = format!("{}-", fmk(k).4);
    let used: HashSet<String> = ff.iter().map(|f| crate::pemetaan::js_str(&f["nm"])).collect();
    let mut n = ff.iter().filter(|f| kunci(f) == k).count() + 1;
    loop {
        let nm = format!("{pre}{n:03}");
        n += 1;
        if !used.contains(&nm) {
            return nm;
        }
    }
}

/// `fmDxfApply`: ubah `fm` (bagian pemetaan) dan `stp` (titik struktur; `sid` = id berikutnya)
pub fn terapkan(p: &Rencana, pil: &Pilihan, fm: &mut J, stp: &mut Vec<Stp>, sid: &mut u64, topo: &dyn Fn(f64, f64) -> f64) -> Hasil {
    let mut r = Hasil::default();
    if !fm["F"].is_array() {
        fm["F"] = json!([]);
    }
    if !fm["els"].is_array() {
        fm["els"] = json!([]);
    }
    let mut id = fm.get("id").and_then(|v| v.as_i64()).unwrap_or(fm["F"].as_array().unwrap().len() as i64 + 1);
    let same = |a: &[[f64; 3]], b: &[[f64; 3]]| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.01);
    for g in &p.lines {
        if g.kind.is_empty() {
            continue;
        }
        for e in &g.ents {
            if g.kind == "pol" && e.pts.len() < 3 {
                continue;
            }
            let mut q: Vec<[f64; 3]> = e.pts.iter().map(|x| [r3(x[0]), r3(x[1]), if x[2].is_finite() { r3(x[2]) } else { f64::NAN }]).collect();
            for x in q.iter_mut() {
                if !x[2].is_finite() {
                    let z = p.z_of(x[0], x[1], topo, &mut r.zs);
                    x[2] = if z.is_finite() { r3(z) } else { f64::NAN };
                }
            }
            if q.iter().any(|x| !x[2].is_finite()) {
                let kn: Vec<usize> = (0..q.len()).filter(|&i| q[i][2].is_finite()).collect();
                if kn.is_empty() {
                    r.noz += 1;
                    continue;
                }
                for i in 0..q.len() {
                    if q[i][2].is_finite() {
                        continue;
                    }
                    let j = kn.iter().fold(kn[0], |b, &k| if k.abs_diff(i) < b.abs_diff(i) { k } else { b });
                    q[i][2] = q[j][2];
                }
            }
            let ff = fm["F"].as_array().unwrap();
            if ff.iter().any(|f| kunci(f) == g.kind && same(&pts(f), &q)) {
                r.dup_l += 1;
                continue;
            }
            for w in q.windows(2) {
                let dz = (w[1][2] - w[0][2]).abs();
                let dh = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
                if dz > 5.0 && dz / dh.max(0.01) > 2.75 {
                    r.jump.push(g.lay.clone());
                    break;
                }
            }
            let nm = nama_berikut(ff, &g.kind);
            let ket = format!("DXF {}", bn(&g.file));
            let a = if g.kind == "pol" {
                let l = &g.lay;
                let tipe = if regex::Regex::new(r"(?i)alt|arg|sil|prop|clay").unwrap().is_match(l) {
                    "Alterasi"
                } else if regex::Regex::new(r"(?i)ox|oks").unwrap().is_match(l) {
                    "Oksidasi"
                } else if regex::Regex::new(r"(?i)min|ore|bijih").unwrap().is_match(l) {
                    "Mineralisasi"
                } else {
                    "Litologi"
                };
                json!({"kode": l, "tipe": tipe, "ket": ket})
            } else {
                json!({"grup": g.lay, "ket": ket})
            };
            let mut f = json!({"id": id, "k": g.kind, "nm": nm, "pts": [], "on": true, "a": a});
            id += 1;
            crate::pemetaan::set_pts(&mut f, &q);
            fm["F"].as_array_mut().unwrap().push(f);
            r.line += 1;
            r.zp.extend_from_slice(&q);
        }
    }
    let add_pt = |q: &TitikDx, v: &Map<String, J>, fm: &mut J, r: &mut Hasil, id: &mut i64| {
        let mut z = q.z;
        if !z.is_finite() {
            z = p.z_of(q.e, q.n, topo, &mut r.zs);
        }
        if !z.is_finite() {
            r.noz += 1;
            return;
        }
        let nm = nama_berikut(fm["F"].as_array().unwrap(), "grab");
        let mut vv = Map::new();
        for (k, x) in v {
            let els = fm["els"].as_array_mut().unwrap();
            let kk = match els.iter().find(|e| crate::pemetaan::js_str(e).to_lowercase() == k.to_lowercase()) {
                Some(e) => crate::pemetaan::js_str(e),
                None => {
                    els.push(json!(k));
                    k.clone()
                }
            };
            vv.insert(kk, x.clone());
        }
        let pt = [r3(q.e), r3(q.n), r3(z)];
        let tx = q.tx.trim().to_string();
        let sid = if !vv.is_empty() { nm.clone() } else if tx.is_empty() { nm.clone() } else { tx.clone() };
        let mut f = json!({"id": *id, "k": "grab", "nm": nm, "pts": [], "on": true, "a": {"grup": bn(&q.file), "sid": sid, "v": vv, "ket": tx}});
        *id += 1;
        crate::pemetaan::set_pts(&mut f, &[pt]);
        fm["F"].as_array_mut().unwrap().push(f);
        r.pt += 1;
        r.zp.push(pt);
    };
    if pil.sampel {
        for q in &p.smp {
            if q.dup && pil.lewati_dup {
                continue;
            }
            add_pt(q, &q.v, fm, &mut r, &mut id);
        }
    }
    if pil.bernama {
        for q in &p.named {
            add_pt(q, &Map::new(), fm, &mut r, &mut id);
        }
    }
    fm["id"] = json!(id);
    if pil.stp {
        for q in &p.stp {
            let mut z = q.z;
            if !z.is_finite() {
                z = p.z_of(q.e, q.n, topo, &mut r.zs);
            }
            if !z.is_finite() {
                r.noz += 1;
                continue;
            }
            if stp.iter().any(|s| (s.e - q.e).hypot(s.n - q.n) < 0.05 && (s.dip - q.dip).abs() < 0.5) {
                continue;
            }
            let s = Stp { kat: pil.kat.clone(), jenis: crate::struktur::jenis_kat(&pil.kat)[0].into(), e: r3(q.e), n: r3(q.n), z: parse_float(&crate::komposit::to_fixed_s(z, 2)), dip: q.dip, dd: q.dd, tebal: None, ket: format!("DXF {}", bn(&q.file)), ..Default::default() };
            crate::struktur::tambah(stp, sid, s);
            r.stp += 1;
            r.zp.push([q.e, q.n, z]);
        }
    }
    r
}
