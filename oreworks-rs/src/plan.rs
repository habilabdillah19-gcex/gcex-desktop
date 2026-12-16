//! Plan bor (panel **Plan bor** HTML: `PLAN`, `plParse`, `plExport`, `plEnd`, `plName`, `plNextId`, `plInitDef`,
//! `plLineMk`, `plGridMk`, `plSum2`). Disimpan di bagian `plan` = `[{nm, on, col, hd, rows, edited}]`.
use crate::bor::{csv_read, js_angka};
use crate::model::Lubang;
use regex::Regex;
use serde_json::{json, Map, Value as J};
use std::sync::LazyLock;

/// `PPAL`: warna plan berurutan
pub const PPAL: [&str; 6] = ["#ff6d00", "#00b8d4", "#c51162", "#64dd17", "#6200ea", "#ffd600"];
/// `PLDEF`: header plan baru
pub const PLDEF: [&str; 12] = ["Drillhole Name", "Easting", "Northing", "Elevation", "Azimuth", "Dip", "Lift Rate", "Drift Rate", "Distance", "Extension", "Target Depth", "Comment"];

/// `PLRX`: (kunci, pola header)
static PLRX: LazyLock<[(&'static str, Regex); 7]> = LazyLock::new(|| {
    let r = |s: &str| Regex::new(s).unwrap();
    [
        ("id", r(r"(?i)^(drillhole[ _]?name|hole_?id|holeid|bhid|dhid|hole|name|nama)$")),
        ("E", r(r"(?i)^(easting|east|x|e)$")),
        ("N", r(r"(?i)^(northing|north|y|n)$")),
        ("Z", r(r"(?i)^(elevation|elev|rl|z)$")),
        ("az", r(r"(?i)^(azimuth|azi|az|bearing)$")),
        ("dip", r(r"(?i)^(dip|incl|inclination)$")),
        ("dep", r(r"(?i)^(target[ _]?depth|depth|length|eoh|total[ _]?depth|panjang)$")),
    ]
});

/// indeks kolom tiap kunci `PLRX` di header (`-1` = tidak ada)
fn kolom(hd: &[String]) -> [Option<usize>; 7] {
    let mut k = [None; 7];
    for (j, (_, re)) in PLRX.iter().enumerate() {
        k[j] = hd.iter().position(|h| re.is_match(js_trim(h)));
    }
    k
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// Satu titik plan (`{id, E, N, Z, az, dip, dep, x}`); kunci lain di berkas dipertahankan.
#[derive(Debug, Clone, PartialEq)]
pub struct Baris {
    pub id: String,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub az: f64,
    pub dip: f64,
    pub dep: f64,
    /// kolom lain (Lift Rate, Distance, Comment, …) sebagai teks
    pub x: Vec<(String, String)>,
    /// objek asli di berkas (urutan & kunci lain seperti `_d`)
    pub mentah: Option<Map<String, J>>,
}

pub fn angka(v: Option<&J>) -> f64 {
    match v {
        Some(J::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(J::String(s)) => crate::saring::js_angka(s),
        _ => 0.0,
    }
}

/// angka seperti `JSON.stringify` (bilangan bulat tanpa `.0`, NaN → null)
pub fn jn(x: f64) -> J {
    if !x.is_finite() {
        J::Null
    } else if x.fract() == 0.0 && x.abs() < 9.0e15 {
        J::from(x as i64)
    } else {
        json!(x)
    }
}

pub fn teks(v: &J) -> String {
    match v {
        J::String(s) => s.clone(),
        J::Null => String::new(),
        J::Number(n) => js_angka(n.as_f64().unwrap_or(f64::NAN)),
        x => x.to_string(),
    }
}

impl Baris {
    pub fn dari_json(j: &J) -> Baris {
        let o = j.as_object();
        let g = |k: &str| o.and_then(|o| o.get(k));
        Baris {
            id: g("id").map(teks).unwrap_or_default(),
            e: angka(g("E")),
            n: angka(g("N")),
            z: angka(g("Z")),
            az: angka(g("az")),
            dip: angka(g("dip")),
            dep: angka(g("dep")),
            x: g("x").and_then(|x| x.as_object()).map(|m| m.iter().map(|(k, v)| (k.clone(), teks(v))).collect()).unwrap_or_default(),
            mentah: o.cloned(),
        }
    }

    pub fn json(&self) -> J {
        let mut o = self.mentah.clone().unwrap_or_default();
        let x: Map<String, J> = self.x.iter().map(|(k, v)| (k.clone(), J::String(v.clone()))).collect();
        for (k, v) in [("id", J::String(self.id.clone())), ("E", jn(self.e)), ("N", jn(self.n)), ("Z", jn(self.z)), ("az", jn(self.az)), ("dip", jn(self.dip)), ("dep", jn(self.dep)), ("x", J::Object(x))] {
            o.insert(k.into(), v);
        }
        J::Object(o)
    }

    pub fn x_get(&self, k: &str) -> Option<&str> {
        self.x.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }

    /// `plEnd`: ujung lubang rencana (E, N, RL)
    pub fn ujung(&self) -> [f64; 3] {
        let inc = self.dip.abs().to_radians();
        let az = self.az.to_radians();
        [self.e + self.dep * inc.cos() * az.sin(), self.n + self.dep * inc.cos() * az.cos(), self.z - self.dep * inc.sin()]
    }
}

/// Satu plan bor.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub nm: String,
    pub on: bool,
    pub col: String,
    pub hd: Vec<String>,
    pub rows: Vec<Baris>,
    /// `edited` (None = tidak ada di berkas / plan hasil impor)
    pub edited: Option<bool>,
}

impl Plan {
    pub fn dari_json(j: &J) -> Plan {
        Plan {
            nm: j.get("nm").map(teks).unwrap_or_default(),
            on: j.get("on").and_then(|v| v.as_bool()).unwrap_or(true),
            col: j.get("col").and_then(|v| v.as_str()).unwrap_or(PPAL[0]).into(),
            hd: j.get("hd").and_then(|v| v.as_array()).map(|a| a.iter().map(teks).collect()).unwrap_or_default(),
            rows: j.get("rows").and_then(|v| v.as_array()).map(|a| a.iter().map(Baris::dari_json).collect()).unwrap_or_default(),
            edited: j.get("edited").and_then(|v| v.as_bool()),
        }
    }

    /// objek `prjState.plan[i]`: `{nm, on, col, hd, rows, edited}` (edited tidak ditulis bila undefined)
    pub fn json(&self) -> J {
        let mut o = Map::new();
        o.insert("nm".into(), self.nm.clone().into());
        o.insert("on".into(), self.on.into());
        o.insert("col".into(), self.col.clone().into());
        o.insert("hd".into(), self.hd.clone().into());
        o.insert("rows".into(), J::Array(self.rows.iter().map(Baris::json).collect()));
        if let Some(e) = self.edited {
            o.insert("edited".into(), e.into());
        }
        J::Object(o)
    }

    /// Plan baru kosong (`plnew` / `plAct`)
    pub fn baru(nm: String, n_plan: usize) -> Plan {
        Plan { nm, on: true, col: PPAL[n_plan % PPAL.len()].into(), hd: PLDEF.iter().map(|s| s.to_string()).collect(), rows: Vec::new(), edited: Some(true) }
    }

    /// total kedalaman rencana
    pub fn total(&self) -> f64 {
        self.rows.iter().map(|r| r.dep).sum()
    }

    /// `plExport`: CSV (header asli atau `PLDEF`), CRLF, elevasi dibulatkan bila `bulat`.
    pub fn ekspor_csv(&self, bulat: bool) -> String {
        let hd: Vec<String> = if self.hd.is_empty() { PLDEF.iter().map(|s| s.to_string()).collect() } else { self.hd.clone() };
        let k = kolom(&hd);
        let f = |s: String| if s.contains(['"', ',', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s };
        let tiga = |x: f64| js_angka(format!("{x:.3}").parse::<f64>().unwrap_or(x));
        let mut out = vec![hd.join(",")];
        for r in &self.rows {
            let sel: Vec<String> = (0..hd.len())
                .map(|i| match k.iter().position(|c| *c == Some(i)) {
                    Some(0) => f(r.id.clone()),
                    Some(3) if bulat => f(js_angka((r.z + 0.5).floor())),
                    Some(j) => f(tiga([0.0, r.e, r.n, r.z, r.az, r.dip, r.dep][j])),
                    None => f(r.x_get(&hd[i]).unwrap_or("").to_string()),
                })
                .collect();
            out.push(sel.join(","));
        }
        out.join("\r\n") + "\r\n"
    }

    /// nama berkas ekspor (`p.nm` tanpa ekstensi + `_edit` bila disunting)
    pub fn nama_ekspor(&self) -> String {
        let re = Regex::new(r"\.[^.]+$").unwrap();
        format!("{}{}.csv", re.replace(&self.nm, ""), if self.edited == Some(true) { "_edit" } else { "" })
    }
}

/// Daftar plan dari bagian `plan`.
pub fn daftar_dari(v: &J) -> Vec<Plan> {
    v.as_array().map(|a| a.iter().map(Plan::dari_json).collect()).unwrap_or_default()
}

pub fn daftar_json(p: &[Plan]) -> J {
    J::Array(p.iter().map(Plan::json).collect())
}

/// `plParse`: CSV rencana bor → (header, baris). Galat bila kolom wajib tidak ditemukan.
pub fn baca_csv(txt: &str, nm: &str) -> Result<(Vec<String>, Vec<Baris>), String> {
    let c = csv_read(txt);
    let k = kolom(&c.hd0);
    let miss: Vec<&str> = PLRX.iter().zip(&k).filter(|(_, i)| i.is_none()).map(|((n, _), _)| *n).collect();
    if !miss.is_empty() {
        return Err(format!("{nm}: kolom tidak ditemukan ({})", miss.join(", ")));
    }
    let k: Vec<usize> = k.iter().map(|i| i.unwrap()).collect();
    let num = |v: Option<&String>| {
        let x = crate::saring::js_angka(v.map(String::as_str).unwrap_or(""));
        if x.is_finite() {
            x
        } else {
            0.0
        }
    };
    let rows = c
        .rows
        .iter()
        .filter(|r| r.get(k[0]).is_some_and(|s| !s.is_empty()))
        .map(|r| Baris {
            id: r[k[0]].clone(),
            e: num(r.get(k[1])),
            n: num(r.get(k[2])),
            z: num(r.get(k[3])),
            az: num(r.get(k[4])),
            dip: num(r.get(k[5])),
            dep: num(r.get(k[6])),
            x: c.hd0.iter().enumerate().filter(|(i, _)| !k.contains(i)).map(|(i, h)| (h.clone(), r.get(i).cloned().unwrap_or_default())).collect(),
            mentah: None,
        })
        .collect();
    Ok((c.hd0.clone(), rows))
}

/// `plNextId`: angka di akhir Hole ID + 1 (lebar dipertahankan)
pub fn id_berikut(id: &str) -> String {
    let re = Regex::new(r"^(.*?)(\d+)$").unwrap();
    match re.captures(id) {
        Some(m) => {
            let w = m[2].len();
            let n: u128 = m[2].parse().unwrap_or(0);
            format!("{}{:0w$}", &m[1], n + 1)
        }
        None => format!("{}_1", if id.is_empty() { "PLAN" } else { id }),
    }
}

/// `plName(s)`: format nama `{BENCH}_{NO}` dengan nomor berlebar `pad`.
pub fn nama_titik(fmt: &str, bench: &str, s: i64, pad: usize) -> String {
    let f = if fmt.is_empty() { "{BENCH}_{NO}" } else { fmt };
    let mut n = s.to_string();
    while n.chars().count() < pad {
        n.insert(0, '0');
    }
    let t = f.replace("{BENCH}", bench).replace("{NO}", &n);
    let t = Regex::new(r"([_\-\s])[_\-\s]+").unwrap().replace_all(&t, "$1").into_owned();
    Regex::new(r"^[_\-\s]+|[_\-\s]+$").unwrap().replace_all(&t, "").into_owned()
}

/// nomor di akhir Hole ID (`+String(id).split(/[_-]/).pop()`), bila angka
pub fn nomor_akhir(id: &str) -> Option<f64> {
    let l = id.rsplit(['_', '-']).next().unwrap_or("");
    let t = l.trim();
    if t.is_empty() {
        return Some(0.0);
    }
    t.parse::<f64>().ok().filter(|x| x.is_finite())
}

/// Nilai bawaan parameter titik dari lubang GC aktif (`plInitDef`).
#[derive(Debug, Clone, PartialEq)]
pub struct Bawaan {
    pub az: f64,
    pub dip: f64,
    pub td: f64,
    pub rl: f64,
    /// lebar nomor urut Hole ID yang paling umum (`PT.pad`)
    pub pad: usize,
}

fn median(a: &mut [f64]) -> f64 {
    if a.is_empty() {
        return f64::NAN;
    }
    a.sort_by(f64::total_cmp);
    let m = a.len() / 2;
    if a.len() % 2 == 1 {
        a[m]
    } else {
        (a[m - 1] + a[m]) / 2.0
    }
}

fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// `plInitDef`: `hs` = lubang aktif, koordinat relatif origin (meter); `o` = origin.
pub fn bawaan<'a>(hs: impl Iterator<Item = &'a Lubang>, o: [f64; 3]) -> Bawaan {
    let (mut az, mut dp, mut td, mut rl) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut lens: std::collections::BTreeMap<usize, usize> = Default::default();
    for h in hs {
        if h.src != "GC" || h.p.len() < 2 {
            continue;
        }
        let (a, b) = (h.p[0], h.p[1]);
        let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let l = (dx * dx + dy * dy + dz * dz).sqrt();
        let l = if l == 0.0 { 1.0 } else { l };
        let d = (-dz / l).asin().to_degrees();
        if d < 89.0 {
            az.push((dx.atan2(dy).to_degrees() + 360.0) % 360.0);
            dp.push(d);
        }
        td.push(h.kedalaman());
        rl.push(a[2] + o[2]);
        let last = h.id.rsplit(['_', '-']).next().unwrap_or("");
        if !last.is_empty() && last.bytes().all(|c| c.is_ascii_digit()) {
            *lens.entry(last.len()).or_default() += 1;
        }
    }
    // kunci angka objek JS berurutan naik; `>` ketat → panjang terkecil menang bila seri
    let (mut pad, mut bn) = (2usize, 0usize);
    for (k, v) in &lens {
        if *v > bn || bn == 0 {
            bn = *v;
            pad = *k;
        }
    }
    let az_m = if az.is_empty() {
        0.0
    } else {
        let mut c: std::collections::BTreeMap<i64, usize> = Default::default();
        for a in &az {
            *c.entry((js_round(a / 5.0) * 5.0) as i64 % 360).or_default() += 1;
        }
        let mx = c.values().max().copied().unwrap_or(0);
        c.iter().find(|(_, v)| **v == mx).map(|(k, _)| *k as f64).unwrap_or(0.0)
    };
    Bawaan {
        az: az_m,
        dip: if dp.is_empty() { 60.0 } else { js_round(median(&mut dp)) },
        td: if td.is_empty() { 20.0 } else { js_round(median(&mut td)) },
        rl: if rl.is_empty() { js_round(o[2]) } else { js_round(median(&mut rl)) },
        pad,
    }
}

/// `plLineMk`: titik tiap `su` m sepanjang a → b (satu titik bila < 1 m).
pub fn titik_garis(a: [f64; 2], b: [f64; 2], su: f64) -> Vec<[f64; 2]> {
    let lh = (b[0] - a[0]).hypot(b[1] - a[1]);
    let su = su.max(0.5);
    if lh < 1.0 {
        return vec![a];
    }
    let n = (lh / su + 1e-6).floor() as usize;
    (0..=n)
        .map(|i| {
            let t = i as f64 * su / lh;
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        })
        .collect()
}

/// `plIn`: titik di dalam poligon (E, N)
pub fn di_dalam(p: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        if (p[i][1] > y) != (p[j][1] > y) && x < (p[j][0] - p[i][0]) * (y - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// `plGridMk`: grid titik di dalam poligon, baris searah azimuth, opsi zigzag; urut per baris lalu sepanjang baris.
pub fn titik_grid(p: &[[f64; 2]], az: f64, su: f64, sv: f64, zigzag: bool) -> Vec<[f64; 2]> {
    if p.len() < 3 {
        return Vec::new();
    }
    let a = az.to_radians();
    let v = [a.sin(), a.cos()];
    let u = [a.cos(), -a.sin()];
    let o = p[0];
    let (su, sv) = (su.max(0.5), sv.max(0.5));
    let (mut u0, mut u1, mut v0, mut v1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for q in p {
        let uu = (q[0] - o[0]) * u[0] + (q[1] - o[1]) * u[1];
        let vv = (q[0] - o[0]) * v[0] + (q[1] - o[1]) * v[1];
        u0 = u0.min(uu);
        u1 = u1.max(uu);
        v0 = v0.min(vv);
        v1 = v1.max(vv);
    }
    let mut pts: Vec<(i64, f64, f64, f64)> = Vec::new();
    for j in (v0 / sv).floor() as i64..=(v1 / sv).ceil() as i64 {
        let off = if zigzag && j.abs() % 2 == 1 { su / 2.0 } else { 0.0 };
        for i in ((u0 - off) / su).floor() as i64..=((u1 - off) / su).ceil() as i64 {
            let uu = i as f64 * su + off;
            let vv = j as f64 * sv;
            let x = o[0] + uu * u[0] + vv * v[0];
            let y = o[1] + uu * u[1] + vv * v[1];
            if di_dalam(p, x, y) {
                pts.push((j, uu, x, y));
            }
        }
    }
    pts.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.into_iter().map(|q| [q.2, q.3]).collect()
}

/// `plSum2` / kolom "Jrk lama": jarak datar ke collar lubang lama terdekat dan Hole_ID-nya.
pub fn terdekat(cols: &[(String, f64, f64)], e: f64, n: f64) -> Option<(f64, String)> {
    let mut b: Option<(f64, &str)> = None;
    for (id, x, y) in cols {
        let d = (x - e).hypot(y - n);
        if b.is_none_or(|q| d < q.0) {
            b = Some((d, id));
        }
    }
    b.map(|(d, id)| (d, id.to_string()))
}
