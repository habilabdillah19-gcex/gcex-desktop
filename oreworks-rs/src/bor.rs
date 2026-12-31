//! Impor dataset bor dari CSV (collar / survey / assay / geologi): port baris per baris dari
//! `csvRead`, `dsKind`, `desurvey`, `pathAt`, `cumOf`, `dlNum` dan `dsBuild` versi HTML.
//!
//! Hasil `ds_build` berbentuk JSON yang sama dengan objek dataset HTML
//! (`{nm,mode,on,holes,hi,info,used,warn,geo,gcols,ael,acols,dlx,_sid,_vert}`), termasuk urutan
//! kunci objek JavaScript (kunci berupa bilangan bulat didahulukan, urut naik).

use regex::Regex;
use serde_json::{json, Map, Value as J};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// Spasi menurut `String.prototype.trim` JavaScript (WhiteSpace + LineTerminator).
fn js_ws(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

pub(crate) fn js_trim(s: &str) -> &str {
    s.trim_matches(js_ws)
}

/// `parseFloat` JavaScript: awalan desimal terpanjang setelah spasi depan.
pub(crate) fn parse_float(s: &str) -> f64 {
    let s = s.trim_start_matches(js_ws);
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    if s[i..].starts_with("Infinity") {
        return if b.first() == Some(&b'-') { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    let d0 = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut ada = i > d0;
    if i < b.len() && b[i] == b'.' {
        let j = i + 1;
        let mut k = j;
        while k < b.len() && b[k].is_ascii_digit() {
            k += 1;
        }
        if k > j || ada {
            ada |= k > j;
            i = k;
        }
    }
    if !ada {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut k = i + 1;
        if k < b.len() && (b[k] == b'+' || b[k] == b'-') {
            k += 1;
        }
        let e0 = k;
        while k < b.len() && b[k].is_ascii_digit() {
            k += 1;
        }
        if k > e0 {
            i = k;
        }
    }
    s[..i].parse::<f64>().unwrap_or(f64::NAN)
}

/// `String(x)` untuk angka JavaScript.
pub fn js_angka(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return "0".into();
    }
    let a = x.abs();
    if (1e-6..1e21).contains(&a) {
        format!("{x}")
    } else {
        let s = format!("{x:e}");
        match s.split_once('e') {
            Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
            _ => s,
        }
    }
}

/// Objek JavaScript berurutan: kunci indeks larik (bilangan bulat < 2³²−1, bentuk kanonik)
/// lebih dulu urut naik, sisanya urut sisip; menulis ulang kunci tidak memindahkan posisinya.
#[derive(Debug, Clone, Default)]
pub struct JsObj<T> {
    kunci: Vec<String>,
    isi: HashMap<String, T>,
}

fn indeks_larik(k: &str) -> Option<u64> {
    if k.is_empty() || (k.len() > 1 && k.starts_with('0')) || !k.bytes().all(|c| c.is_ascii_digit()) || k.len() > 10 {
        return None;
    }
    k.parse::<u64>().ok().filter(|&n| n < 4_294_967_295)
}

impl<T> JsObj<T> {
    pub fn new() -> Self {
        JsObj { kunci: Vec::new(), isi: HashMap::new() }
    }
    pub fn set(&mut self, k: &str, v: T) {
        if self.isi.insert(k.to_string(), v).is_none() {
            self.kunci.push(k.to_string());
        }
    }
    pub fn get(&self, k: &str) -> Option<&T> {
        self.isi.get(k)
    }
    pub fn get_mut(&mut self, k: &str) -> Option<&mut T> {
        self.isi.get_mut(k)
    }
    pub fn atau_baru(&mut self, k: &str, f: impl FnOnce() -> T) -> &mut T {
        if !self.isi.contains_key(k) {
            self.set(k, f());
        }
        self.isi.get_mut(k).unwrap()
    }
    pub fn len(&self) -> usize {
        self.kunci.len()
    }
    pub fn is_empty(&self) -> bool {
        self.kunci.is_empty()
    }
    /// `Object.keys` dalam urutan JavaScript.
    pub fn keys(&self) -> Vec<&str> {
        let mut ix: Vec<(u64, &str)> = self.kunci.iter().filter_map(|k| indeks_larik(k).map(|n| (n, k.as_str()))).collect();
        ix.sort_by_key(|q| q.0);
        let mut o: Vec<&str> = ix.into_iter().map(|q| q.1).collect();
        o.extend(self.kunci.iter().filter(|k| indeks_larik(k).is_none()).map(|k| k.as_str()));
        o
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, &T)> {
        self.keys().into_iter().map(move |k| (k, &self.isi[k]))
    }
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.isi.values_mut()
    }
    pub fn ke_json(&self, f: impl Fn(&T) -> J) -> J {
        J::Object(self.iter().map(|(k, v)| (k.to_string(), f(v))).collect::<Map<_, _>>())
    }
}

#[derive(Debug, Clone)]
pub struct Csv {
    pub sep: char,
    pub hd0: Vec<String>,
    pub hd: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// `csvRead`: pemisah = yang paling banyak membelah baris pertama (`,` `;` tab).
pub fn csv_read(txt: &str) -> Csv {
    let t = txt.strip_prefix('\u{feff}').unwrap_or(txt);
    let ln: Vec<&str> = t.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).filter(|s| !js_trim(s).is_empty()).collect();
    if ln.is_empty() {
        return Csv { sep: ',', hd0: vec![], hd: vec![], rows: vec![] };
    }
    let mut sep = (',', ln[0].split(',').count());
    for c in [';', '\t'] {
        let n = ln[0].split(c).count();
        if n > sep.1 {
            sep = (c, n);
        }
    }
    let sep = sep.0;
    let cl = |s: &str| -> String {
        let s = js_trim(s);
        let s = s.strip_prefix('"').unwrap_or(s);
        let s = s.strip_suffix('"').unwrap_or(s);
        js_trim(s).to_string()
    };
    let hd0: Vec<String> = ln[0].split(sep).map(cl).collect();
    let hd = ln[0].split(sep).map(|s| cl(s).to_lowercase()).collect();
    let rows = ln[1..].iter().map(|l| l.split(sep).map(cl).collect()).collect();
    Csv { sep, hd0, hd, rows }
}

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap()
}

/// `RX` versi HTML (dipakai pada header huruf kecil).
pub struct Rx {
    pub id: Regex,
    pub x: Regex,
    pub y: Regex,
    pub z: Regex,
    pub dep: Regex,
    pub sd: Regex,
    pub dip: Regex,
    pub az: Regex,
    pub fr: Regex,
    pub to: Regex,
    pub au: Regex,
}

pub static RX: LazyLock<Rx> = LazyLock::new(|| Rx {
    id: re(r"^(hole_?id|holeid|bhid|dhid|hole|hole_?no|id)$"),
    x: re(r"^(x|east|easting|e|x_?coord)$"),
    y: re(r"^(y|north|northing|n|y_?coord)$"),
    z: re(r"^(z|rl|elev|elevation|rl_?collar|collar_?rl)$"),
    dep: re(r"^(total_?depth|max_?depth|maxdepth|eoh|td|depth|length|final_?depth)$"),
    sd: re(r"^(depth|at|dist|distance|survey_?depth)$"),
    dip: re(r"^(dip|incl|inclination)$"),
    az: re(r"^(azi|azimuth|azim|brg|bearing|az)$"),
    fr: re(r"^(from|depth_?from|mfrom|from_?m)$"),
    to: re(r"^(to|depth_?to|mto|to_?m)$"),
    au: re(r"^au([_\s(]|$)"),
});

struct Re2 {
    pu: [Regex; 3],
    kp: Regex,
    spasi_titik: Regex,
    sid: Regex,
    kosong: Regex,
    ch: Regex,
    gc: Regex,
    eks: Regex,
    id_eks: Regex,
    tk_pu: Regex,
    tk_id: Regex,
    tk_bs: Regex,
    au_lain: Regex,
    lt: Regex,
    gt: Regex,
}

static R2: LazyLock<Re2> = LazyLock::new(|| Re2 {
    pu: [re(r"(?i)purpose|tujuan"), re(r"(?i)jenis"), re(r"(?i)^(hole_?)?(type|tipe)$")],
    kp: re(r"^(drill(ing)?_?)?(campaign|kampanye|program|phase|fase|tahap)$"),
    spasi_titik: re(r"[\s.]+"),
    sid: re(r"^(sample_?id|sample|sampel|sid|no_?sampel|kode_?sampel|sample_?no)$"),
    kosong: re(r"(?i)^\s*(-|–|na|n/a|nd|ns)?\s*$"),
    ch: re(r"(?i)^(ch|chan|tr|trench|parit|tc|grab)"),
    gc: re(r"(?i)^(gc|grade)"),
    eks: re(r"(?i)^(ex|eks|res|def|inf)"),
    id_eks: re(r"(?i)^(PDH|MDH|DDH|EXP|EX)"),
    tk_pu: re(r"(?i)^(ch|chan|tr|trench|parit|tc|grab|gc|grade|ex|eks|res|def|inf)"),
    tk_id: re(r"(?i)^(PDH|MDH|DDH|EXP|EX|GC)"),
    tk_bs: re(r"_\d{3,4}_"),
    au_lain: re(r"(?i)au|gold|ppm|g/?t"),
    lt: re(r"^[<≤]=?\s*"),
    gt: re(r"^>=?\s*"),
});

fn ci(hd: &[String], r: &Regex) -> Option<usize> {
    hd.iter().position(|h| r.is_match(h))
}

/// `dsKind`: assay (From & To), collar (X & Y), survey (Dip & Azimuth), atau kosong.
pub fn ds_kind(hd: &[String]) -> &'static str {
    let rx = &*RX;
    if ci(hd, &rx.fr).is_some() && ci(hd, &rx.to).is_some() {
        "assay"
    } else if ci(hd, &rx.x).is_some() && ci(hd, &rx.y).is_some() {
        "collar"
    } else if ci(hd, &rx.dip).is_some() && ci(hd, &rx.az).is_some() {
        "survey"
    } else {
        ""
    }
}

/// Kolom wajib tiap slot (`SLREQ` HTML).
pub fn slot_wajib(kind: &str) -> &'static [(&'static str, &'static str)] {
    match kind {
        "collar" => &[("id", "Hole_ID"), ("x", "Easting/X"), ("y", "Northing/Y"), ("z", "RL/Z")],
        "survey" => &[("id", "Hole_ID"), ("dip", "Dip"), ("az", "Azimuth")],
        _ => &[("id", "Hole_ID"), ("fr", "From"), ("to", "To")],
    }
}

fn rx_dari(k: &str) -> &'static Regex {
    let rx = &*RX;
    match k {
        "id" => &rx.id,
        "x" => &rx.x,
        "y" => &rx.y,
        "z" => &rx.z,
        "dip" => &rx.dip,
        "az" => &rx.az,
        "fr" => &rx.fr,
        _ => &rx.to,
    }
}

/// Pemeriksaan slot saat berkas dipilih (HTML `dsf-*.onchange`): kolom Au bawaan & pesan galat.
pub fn cek_slot(kind: &str, c: &Csv) -> (Option<usize>, String) {
    let mut miss: Vec<&str> = slot_wajib(kind).iter().filter(|q| ci(&c.hd, rx_dari(q.0)).is_none()).map(|q| q.1).collect();
    let mut au = None;
    if kind == "assay" {
        au = ci(&c.hd, &RX.au).or_else(|| c.hd.iter().enumerate().position(|(i, h)| i > 2 && R2.au_lain.is_match(h)));
        if au.is_none() {
            miss.push("kolom Au (pilih manual)");
        }
    }
    let err = if !miss.is_empty() && !(kind == "assay" && miss.len() == 1 && au.is_none() && c.hd0.len() > 3) {
        format!("Kolom tidak ditemukan: {}", miss.join(", "))
    } else {
        String::new()
    };
    if kind == "assay" && au.is_none() && err.is_empty() {
        au = Some(3.min(c.hd0.len() - 1));
    }
    (au, err)
}

/// Nama dataset bawaan dari nama berkas (HTML: buang ekstensi & kata collar/survey/assay/geologi).
pub fn nama_bawaan(berkas: &str, n_dataset: usize) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)[_ -]*(collar|survey|assay|geolog[iy]|geology)[_ -]*"));
    static EKS: LazyLock<Regex> = LazyLock::new(|| re(r"\.[^.]+$"));
    let s = R.replace_all(&EKS.replace(berkas, ""), " ").trim().to_string();
    if s.is_empty() {
        format!("Dataset {}", n_dataset + 1)
    } else {
        s
    }
}

pub type Titik = [f64; 3];

pub(crate) fn path_at(pts: &[Titik], cum: &[f64], d: f64) -> Titik {
    if d <= 0.0 {
        return pts[0];
    }
    for k in 1..pts.len() {
        if d <= cum[k] || k == pts.len() - 1 {
            let l = cum[k] - cum[k - 1];
            let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
            let t = ((d - cum[k - 1]) / l).max(0.0).min(1.0);
            let (a, b) = (pts[k - 1], pts[k]);
            return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
        }
    }
    pts[pts.len() - 1]
}

fn cum_of(pts: &[Titik]) -> Vec<f64> {
    let mut c = vec![0.0];
    for k in 1..pts.len() {
        let (a, b) = (pts[k - 1], pts[k]);
        c.push(c[k - 1] + hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2]));
    }
    c
}

/// `Math.hypot` tiga argumen (V8: diskalakan dengan nilai terbesar, jumlah Kahan).
pub fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    let (a, b, c) = (a.abs(), b.abs(), c.abs());
    let m = a.max(b).max(c);
    if m == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for x in [a, b, c] {
        let r = x / m;
        let s = r * r - comp;
        let p = sum + s;
        comp = (p - sum) - s;
        sum = p;
    }
    sum.sqrt() * m
}

/// `Math.hypot` dua argumen (V8)
pub fn hypot2(a: f64, b: f64) -> f64 {
    let (a, b) = (a.abs(), b.abs());
    let m = a.max(b);
    if m == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0.0f64, 0.0f64);
    for x in [a, b] {
        let r = x / m;
        let s = r * r - comp;
        let p = sum + s;
        comp = (p - sum) - s;
        sum = p;
    }
    sum.sqrt() * m
}

#[derive(Debug, Clone, Copy)]
pub struct Survey {
    pub d: f64,
    pub dip: f64,
    pub az: f64,
}

#[derive(Debug, Clone)]
pub struct Collar {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub d: f64,
    pub dip: f64,
    pub az: f64,
    pub pu: String,
    pub kn: String,
    pub cx: Option<JsObj<String>>,
}

/// `desurvey(…, mc)` versi HTML, minimum curvature: tiap selang antar-titik survey = busur lingkaran di antara arah
/// lubang di kedua ujungnya (standar Surpac / Datamine). Arah di atas survey pertama / di bawah survey terakhir = arah
/// survey itu; di antara dua survey = interpolasi vektor arah.
pub fn desurvey_mc(c: &Collar, st: &[Survey], max_d: f64) -> Vec<Titik> {
    let s: Vec<Survey> = if st.is_empty() {
        vec![Survey { d: 0.0, dip: if c.dip.is_finite() { c.dip } else { 90.0 }, az: if c.az.is_finite() { c.az } else { 0.0 } }]
    } else {
        let mut s = st.to_vec();
        s.sort_by(|a, b| a.d.partial_cmp(&b.d).unwrap_or(std::cmp::Ordering::Equal));
        s
    };
    let mut br = vec![0.0];
    br.extend(s.iter().map(|q| q.d).filter(|&d| d > 0.0 && d < max_d));
    br.push(max_d);
    let vec = |q: &Survey| -> Titik {
        let inc = q.dip.abs() * std::f64::consts::PI / 180.0;
        let az = q.az * std::f64::consts::PI / 180.0;
        [inc.cos() * az.sin(), inc.cos() * az.cos(), -inc.sin()]
    };
    let dir = |d: f64| -> Titik {
        let n = s.len() - 1;
        if d <= s[0].d {
            return vec(&s[0]);
        }
        if d >= s[n].d {
            return vec(&s[n]);
        }
        let mut i = 0;
        while s[i + 1].d < d {
            i += 1;
        }
        let (u, w) = (vec(&s[i]), vec(&s[i + 1]));
        let sel = s[i + 1].d - s[i].d;
        let t = (d - s[i].d) / if sel == 0.0 { 1.0 } else { sel };
        let v = [0, 1, 2].map(|j| u[j] + (w[j] - u[j]) * t);
        let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if m > 1e-12 {
            v.map(|x| x / m)
        } else {
            u
        }
    };
    let mut pts = vec![[c.x, c.y, c.z]];
    for k in 0..br.len() - 1 {
        let (a, b) = (br[k], br[k + 1]);
        if b <= a {
            continue;
        }
        let (u, w) = (dir(a), dir(b));
        let be = (u[0] * w[0] + u[1] * w[1] + u[2] * w[2]).clamp(-1.0, 1.0).acos();
        let rf = if be > 1e-7 { 2.0 / be * (be / 2.0).tan() } else { 1.0 };
        let h = (b - a) / 2.0 * rf;
        let p = pts[pts.len() - 1];
        pts.push([p[0] + h * (u[0] + w[0]), p[1] + h * (u[1] + w[1]), p[2] + h * (u[2] + w[2])]);
    }
    pts
}

/// `desurvey` versi HTML (tangent, cara lama): tiap selang antar-titik survey memakai survey terdekat di atas titik tengahnya.
pub fn desurvey(c: &Collar, st: &[Survey], max_d: f64) -> Vec<Titik> {
    let s: Vec<Survey> = if st.is_empty() {
        vec![Survey { d: 0.0, dip: if c.dip.is_finite() { c.dip } else { 90.0 }, az: if c.az.is_finite() { c.az } else { 0.0 } }]
    } else {
        let mut s = st.to_vec();
        s.sort_by(|a, b| a.d.partial_cmp(&b.d).unwrap_or(std::cmp::Ordering::Equal));
        s
    };
    let mut br = vec![0.0];
    br.extend(s.iter().map(|q| q.d).filter(|&d| d > 0.0 && d < max_d));
    br.push(max_d);
    let mut pts = vec![[c.x, c.y, c.z]];
    for k in 0..br.len() - 1 {
        let (a, b) = (br[k], br[k + 1]);
        if b <= a {
            continue;
        }
        let mid = (a + b) / 2.0;
        let mut o = s[0];
        for q in &s {
            if q.d <= mid {
                o = *q;
            }
        }
        let inc = o.dip.abs() * std::f64::consts::PI / 180.0;
        let az = o.az * std::f64::consts::PI / 180.0;
        let l = b - a;
        let p = pts[pts.len() - 1];
        pts.push([p[0] + l * inc.cos() * az.sin(), p[1] + l * inc.cos() * az.cos(), p[2] - l * inc.sin()]);
    }
    pts
}

#[derive(Default)]
struct Dls {
    n: usize,
    dl: JsObj<f64>,
    /// nilai negatif yang dibaca sebagai kode tanpa assay (jumlah, dan jumlah per kolom)
    nk: usize,
    kode: JsObj<usize>,
}

fn num(s: Option<&str>, sep: char) -> f64 {
    let Some(s) = s else { return f64::NAN };
    let s = js_trim(s);
    let v = if sep != ',' { parse_float(&s.replacen(',', ".", 1)) } else { parse_float(s) };
    if v.is_finite() {
        v
    } else {
        f64::NAN
    }
}

/// `dlNum`: "<x" / "≤x" / nilai negatif = di bawah batas deteksi → x (dicatat), ">x" → x, ≤ −90 → kosong.
/// Negatif yang besarnya melebihi kadar positif terkecil kolom (`mp`), mis. −1 di kolom Au berisi 0,01 = kode tanpa assay.
/// `f` = faktor untuk nilai di bawah batas deteksi (1 = nilai DL, 0,5 = separuh DL); `dlx` tetap mencatat DL penuh.
fn dl_num(v: Option<&str>, sep: char, st: Option<&mut Dls>, col: Option<&str>, mp: f64, f: f64) -> f64 {
    let s0 = js_trim(v.unwrap_or(""));
    if s0.is_empty() {
        return f64::NAN;
    }
    let mut lt = false;
    let s: String = if s0.starts_with(['<', '≤']) {
        lt = true;
        R2.lt.replace(s0, "").into_owned()
    } else if s0.starts_with('>') {
        R2.gt.replace(s0, "").into_owned()
    } else {
        s0.to_string()
    };
    let mut x = num(Some(&s), sep);
    if !x.is_finite() {
        return f64::NAN;
    }
    if x < 0.0 {
        if x <= -90.0 {
            return f64::NAN;
        }
        if -x > mp {
            if let Some(st) = st {
                st.nk += 1;
                if let Some(col) = col {
                    let lama = st.kode.get(col).copied().unwrap_or(0);
                    st.kode.set(col, lama + 1);
                }
            }
            return f64::NAN;
        }
        x = -x;
        lt = true;
    }
    if lt {
        if let Some(st) = st {
            st.n += 1;
            if let Some(col) = col {
                let lama = st.dl.get(col).copied();
                if !matches!(lama, Some(l) if l >= x) {
                    st.dl.set(col, x);
                }
            }
        }
        return x * f;
    }
    x
}

/// Satu tabel yang diimpor; `kind` = "collar" | "survey" | "assay" | "geo" | "" (dideteksi).
pub struct Berkas {
    pub name: String,
    pub txt: String,
    pub kind: String,
    pub au: Option<usize>,
    /// tabel yang sudah diurai & dipetakan (`vgFile` → `vgMapped`); `None` = urai `txt`
    pub tb: Option<Csv>,
}

/// Lubang yang sudah ada di project (untuk mode upsert/append): lintasan absolut & kadar per segmen.
pub struct Lama {
    pub pts: Vec<Titik>,
    pub au: Vec<Option<f64>>,
    pub src: String,
    pub kp: Option<String>,
}

struct Interval {
    f: f64,
    t: f64,
    au: f64,
}

struct IntervalV {
    f: f64,
    t: f64,
    v: J,
}

/// `dsBuild`. `origin` = titik acuan project bila sudah ada; `None` = project kosong
/// (titik acuan dihitung dari rata-rata collar, seperti `OSETF`). Mengembalikan objek dataset
/// HTML dan titik acuan yang dipakai.
pub fn ds_build(files: &[Berkas], nm: &str, mode: &str, kind: &str, origin: Option<Titik>, prev: &HashMap<String, Lama>) -> (J, Titik) {
    ds_build_opsi(files, nm, mode, kind, origin, prev, OpsiBor::default())
}

/// Pilihan dialog impor data bor. Bawaan (`false`, `false`) = perilaku lama: nilai DL dan desurvey tangent.
#[derive(Debug, Clone, Copy, Default)]
pub struct OpsiBor {
    /// nilai di bawah batas deteksi dibaca ½ nilai DL
    pub separuh: bool,
    /// desurvey minimum curvature
    pub mc: bool,
}

/// `ds_build` dengan pilihan impor (`OpsiBor`).
pub fn ds_build_opsi(files: &[Berkas], nm: &str, mode: &str, kind: &str, origin: Option<Titik>, prev: &HashMap<String, Lama>, opsi: OpsiBor) -> (J, Titik) {
    let separuh = opsi.separuh;
    let f_dl = if separuh { 0.5 } else { 1.0 };
    let rx = &*RX;
    let r2 = &*R2;
    let mut c_: JsObj<Collar> = JsObj::new();
    let mut s_: JsObj<Vec<Survey>> = JsObj::new();
    let mut a_: JsObj<Vec<Interval>> = JsObj::new();
    let mut ge: JsObj<Vec<IntervalV>> = JsObj::new();
    let mut ae: JsObj<Vec<IntervalV>> = JsObj::new();
    let mut sid: JsObj<Vec<J>> = JsObj::new();
    let (mut used, mut warn, mut no_geo_id, mut vert_id) = (Vec::<String>::new(), Vec::<String>::new(), Vec::<String>::new(), Vec::<String>::new());
    let mut dls = Dls::default();
    let (mut gcols, mut acols): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let mut flt: HashMap<String, bool> = HashMap::new();
    let ch_maybe = |id: &str, c_: &JsObj<Collar>, s_: &JsObj<Vec<Survey>>, flt: &mut HashMap<String, bool>| -> bool {
        if kind == "CH" {
            return true;
        }
        if kind != "auto" {
            return false;
        }
        if let Some(&v) = flt.get(id) {
            return v;
        }
        let v = match c_.get(id) {
            None => true,
            Some(c) => {
                r2.ch.is_match(&c.pu)
                    || match s_.get(id).filter(|s| !s.is_empty()) {
                        Some(s) => s.iter().all(|q| q.dip.abs() <= 15.0),
                        None => c.dip.is_finite() && c.dip.abs() <= 15.0,
                    }
            }
        };
        flt.insert(id.to_string(), v);
        v
    };
    for f in files {
        let Csv { sep, hd0, hd, rows } = match &f.tb {
            Some(t) => t.clone(),
            None => csv_read(&f.txt),
        };
        let k = if f.kind.is_empty() { ds_kind(&hd).to_string() } else { f.kind.clone() };
        let iid = ci(&hd, &rx.id);
        let (true, Some(iid)) = (!k.is_empty(), iid) else {
            warn.push(format!("{}: kolom Hole_ID/koordinat/From-To tidak dikenali", f.name));
            continue;
        };
        let sel = |r: &Vec<String>, i: Option<usize>| -> Option<String> { i.and_then(|i| r.get(i).cloned()) };
        let n = |r: &Vec<String>, i: Option<usize>| num(sel(r, i).as_deref(), sep);
        let id_of = |r: &Vec<String>| r.get(iid).filter(|s| !s.is_empty()).cloned();
        if k == "collar" {
            let (ix, iy, iz, idp, idi, iaz) = (ci(&hd, &rx.x), ci(&hd, &rx.y), ci(&hd, &rx.z), ci(&hd, &rx.dep), ci(&hd, &rx.dip), ci(&hd, &rx.az));
            if iz.is_none() {
                warn.push(format!("{}: kolom RL/Z tidak ada", f.name));
                continue;
            }
            let mut bad = 0;
            let ipu = r2.pu.iter().find_map(|re| hd.iter().position(|h| re.is_match(h)));
            let ikp = hd.iter().position(|h| r2.kp.is_match(&r2.spasi_titik.replace_all(h, "_")));
            let pakai = [Some(iid), ix, iy, iz, idp, idi, iaz];
            let icx: Vec<usize> = (0..hd.len()).filter(|&i| !pakai.contains(&Some(i)) && !hd0[i].is_empty()).take(16).collect();
            for r in &rows {
                let Some(id) = id_of(r) else { continue };
                let (x, y, z) = (n(r, ix), n(r, iy), n(r, iz));
                if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                    bad += 1;
                    continue;
                }
                let teks = |i: Option<usize>| i.map(|i| js_trim(r.get(i).map(|s| s.as_str()).unwrap_or("")).to_string()).unwrap_or_default();
                let cx = (!icx.is_empty()).then(|| {
                    let mut o = JsObj::new();
                    for &i in &icx {
                        let v = js_trim(r.get(i).map(|s| s.as_str()).unwrap_or("")).to_string();
                        if !v.is_empty() {
                            o.set(&hd0[i], v);
                        }
                    }
                    o
                });
                c_.set(
                    &id,
                    Collar {
                        x,
                        y,
                        z,
                        d: if idp.is_some() { n(r, idp) } else { f64::NAN },
                        dip: if idi.is_some() { n(r, idi) } else { f64::NAN },
                        az: if iaz.is_some() { n(r, iaz) } else { f64::NAN },
                        pu: teks(ipu),
                        kn: teks(ikp),
                        cx,
                    },
                );
            }
            used.push(format!("{} → collar", f.name));
            if bad > 0 {
                warn.push(format!("{}: {bad} baris tanpa koordinat dilewati", f.name));
            }
        } else if k == "survey" {
            let (isd, idi, iaz) = (ci(&hd, &rx.sd), ci(&hd, &rx.dip), ci(&hd, &rx.az));
            for r in &rows {
                let Some(id) = id_of(r) else { continue };
                let (dip, az) = (n(r, idi), n(r, iaz));
                if !dip.is_finite() || !az.is_finite() {
                    continue;
                }
                let d = if isd.is_some() && n(r, isd).is_finite() { n(r, isd) } else { 0.0 };
                s_.atau_baru(&id, Vec::new).push(Survey { d, dip, az });
            }
            used.push(format!("{} → survey", f.name));
        } else if k == "geo" {
            let (ifr, ito) = (ci(&hd, &rx.fr), ci(&hd, &rx.to));
            let (Some(ifr), Some(ito)) = (ifr, ito) else {
                warn.push(format!("{}: kolom From/To tidak ditemukan", f.name));
                continue;
            };
            let cols: Vec<usize> = (0..hd.len()).filter(|&i| i != iid && i != ifr && i != ito && !hd0[i].is_empty()).collect();
            gcols = cols.iter().map(|&i| hd0[i].clone()).collect();
            for r in &rows {
                let Some(id) = id_of(r) else { continue };
                let (a, b) = (n(r, Some(ifr)), n(r, Some(ito)));
                if !a.is_finite() || !b.is_finite() || b <= a {
                    continue;
                }
                let mut v = JsObj::new();
                for &i in &cols {
                    if let Some(x) = r.get(i).filter(|s| !s.is_empty()) {
                        v.set(&hd0[i], J::String(x.clone()));
                    }
                }
                ge.atau_baru(&id, Vec::new).push(IntervalV { f: a, t: b, v: v.ke_json(|x| x.clone()) });
            }
            used.push(format!("{} → geologi ({} lubang, kolom: {})", f.name, ge.len(), gcols.join(", ")));
        } else {
            let (ifr, ito) = (ci(&hd, &rx.fr), ci(&hd, &rx.to));
            let iau = f.au.or_else(|| ci(&hd, &rx.au));
            let Some(iau) = iau else {
                warn.push(format!("{}: kolom Au tidak ditemukan", f.name));
                continue;
            };
            let isid = hd.iter().position(|h| r2.sid.is_match(&r2.spasi_titik.replace_all(h, "_")));
            let ec: Vec<usize> = (0..hd.len())
                .filter(|&i| Some(i) != Some(iid) && Some(i) != ifr && Some(i) != ito && !hd0[i].is_empty())
                .filter(|&i| {
                    let (mut nn, mut kk) = (0usize, 0usize);
                    for r in &rows {
                        let Some(v) = r.get(i) else { continue };
                        if r2.kosong.is_match(v) {
                            continue;
                        }
                        kk += 1;
                        if dl_num(Some(v), sep, None, None, f64::INFINITY, 1.0).is_finite() {
                            nn += 1;
                        }
                        if kk >= 400 {
                            break;
                        }
                    }
                    kk > 0 && nn as f64 / kk as f64 >= 0.6
                })
                .collect();
            acols = ec.iter().map(|&i| hd0[i].clone()).collect();
            let nama_au = hd0.get(iau).cloned();
            let mp: Vec<f64> = (0..hd.len())
                .map(|i| {
                    let mut m = f64::INFINITY;
                    if i == iau || ec.contains(&i) {
                        for r in &rows {
                            let x = num(r.get(i).map(|s| s.as_str()), sep);
                            if x > 0.0 && x < m {
                                m = x;
                            }
                        }
                    }
                    m
                })
                .collect();
            for r in &rows {
                let Some(id) = id_of(r) else { continue };
                let (a, b) = (n(r, ifr), n(r, ito));
                if !a.is_finite() || !b.is_finite() || b <= a {
                    continue;
                }
                let st = if ec.contains(&iau) { None } else { Some(&mut dls) };
                let au = dl_num(r.get(iau).map(|s| s.as_str()), sep, st, nama_au.as_deref(), mp.get(iau).copied().unwrap_or(f64::INFINITY), f_dl);
                a_.atau_baru(&id, Vec::new).push(Interval { f: a, t: b, au });
                let mut v = JsObj::new();
                for &i in &ec {
                    let x = dl_num(r.get(i).map(|s| s.as_str()), sep, Some(&mut dls), Some(&hd0[i]), mp[i], f_dl);
                    if x.is_finite() {
                        v.set(&hd0[i], x);
                    }
                }
                ae.atau_baru(&id, Vec::new).push(IntervalV { f: a, t: b, v: v.ke_json(|x| json!(x)) });
                if let Some(s) = isid.and_then(|i| r.get(i)).filter(|s| !s.is_empty()) {
                    if ch_maybe(&id, &c_, &s_, &mut flt) {
                        sid.atau_baru(&id, Vec::new).push(json!([a, b, js_trim(s)]));
                    }
                }
            }
            used.push(format!("{} → assay (Au: {}; {} kolom elemen)", f.name, nama_au.unwrap_or_else(|| "undefined".into()), acols.len()));
        }
    }
    // OSETF: project kosong → titik acuan = rata-rata collar (Math.round)
    let o: Titik = match origin {
        Some(o) => o,
        None if !c_.is_empty() => {
            let (mut x, mut y, mut z) = (0.0, 0.0, 0.0);
            for (_, c) in c_.iter() {
                x += c.x;
                y += c.y;
                z += c.z;
            }
            let n = c_.len() as f64;
            [(x / n + 0.5).floor(), (y / n + 0.5).floor(), (z / n + 0.5).floor()]
        }
        None => [0.0; 3],
    };
    let rel = |q: Titik| -> [f64; 3] { [(q[0] - o[0]) * 10.0, (q[1] - o[1]) * 10.0, (q[2] - o[2]) * 10.0] };
    let mut ids: Vec<String> = Vec::new();
    {
        let mut ada = HashSet::new();
        for k in c_.keys().into_iter().chain(s_.keys()).chain(a_.keys()) {
            if ada.insert(k.to_string()) {
                ids.push(k.to_string());
            }
        }
    }
    let (mut holes, mut hi) = (Vec::<J>::new(), JsObj::<J>::new());
    let (mut no_geo, mut vert, mut merged, mut skipped) = (0, 0, 0, 0);
    for id in &ids {
        if mode == "append" && prev.contains_key(id) {
            skipped += 1;
            continue;
        }
        let mut as_: Vec<&Interval> = a_.get(id).map(|v| v.iter().collect()).unwrap_or_default();
        as_.sort_by(|a, b| a.f.partial_cmp(&b.f).unwrap_or(std::cmp::Ordering::Equal));
        let old = prev.get(id);
        let (pts, max_d, old_seg): (Vec<Titik>, f64, Option<(Vec<f64>, &Vec<Option<f64>>)>);
        if let Some(c) = c_.get(id) {
            let st: &[Survey] = s_.get(id).map(|v| v.as_slice()).unwrap_or(&[]);
            if st.is_empty() && !c.dip.is_finite() {
                vert += 1;
                vert_id.push(id.clone());
            }
            let mut m = if c.d.is_finite() { c.d } else { 0.0 };
            for q in st {
                m = js_max(m, q.d);
            }
            for q in &as_ {
                m = js_max(m, q.t);
            }
            max_d = js_max(m, 1.0);
            pts = if opsi.mc { desurvey_mc(c, st, max_d) } else { desurvey(c, st, max_d) };
            old_seg = None;
        } else if let Some(old) = old {
            pts = old.pts.clone();
            let cu = cum_of(&pts);
            max_d = cu[cu.len() - 1];
            old_seg = Some((cu, &old.au));
            merged += 1;
        } else {
            no_geo += 1;
            no_geo_id.push(id.clone());
            continue;
        }
        let cum = cum_of(&pts);
        let mut nd: Vec<f64> = vec![0.0];
        let tambah = |d: f64, nd: &mut Vec<f64>| {
            if !nd.contains(&d) {
                nd.push(d);
            }
        };
        tambah(max_d, &mut nd);
        for q in &as_ {
            if q.f < max_d {
                tambah(q.f, &mut nd);
            }
            if q.t < max_d {
                tambah(q.t, &mut nd);
            }
        }
        if let Some((cu, _)) = &old_seg {
            for &d in cu {
                tambah(d.min(max_d), &mut nd);
            }
        }
        nd.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let (mut p, mut au, mut hs) = (Vec::<f64>::new(), Vec::<J>::new(), Vec::<J>::new());
        for i in 0..nd.len() {
            p.extend(rel(path_at(&pts, &cum, nd[i])));
            if i == nd.len() - 1 {
                break;
            }
            let mid = (nd[i] + nd[i + 1]) / 2.0;
            // v: None = null (tanpa assay, isFinite(null) benar di JS), Some(x)
            let mut v: Option<f64> = None;
            for s in &as_ {
                if s.f <= mid && mid < s.t {
                    v = Some(s.au);
                }
            }
            if v.is_none() {
                if let Some((cu, oau)) = &old_seg {
                    for k in 0..cu.len().saturating_sub(1) {
                        if cu[k] <= mid && mid <= cu[k + 1] {
                            v = oau.get(k).copied().flatten();
                            break;
                        }
                    }
                }
            }
            let v = v.map(|x| if x.is_finite() { x } else { 0.0 });
            au.push(v.map_or(J::Null, |x| json!(x)));
            if let Some(x) = v {
                if x >= 0.5 && as_.is_empty() {
                    hs.push(json!({"p": rel(path_at(&pts, &cum, mid)), "au": x}));
                }
            }
        }
        for s in &as_ {
            if s.au >= 0.5 && s.f < max_d {
                hs.push(json!({"p": rel(path_at(&pts, &cum, (s.f + s.t.min(max_d)) / 2.0)), "au": s.au}));
            }
        }
        let c = c_.get(id);
        let pu = c.map(|c| c.pu.as_str()).unwrap_or("");
        let flat = c.is_some_and(|c| match s_.get(id).filter(|s| !s.is_empty()) {
            Some(s) => s.iter().all(|q| q.dip.abs() <= 15.0),
            None => c.dip.is_finite() && c.dip.abs() <= 15.0,
        });
        let src = if kind != "auto" {
            kind.to_string()
        } else if r2.ch.is_match(pu) {
            "CH".into()
        } else if r2.gc.is_match(pu) {
            "GC".into()
        } else if r2.eks.is_match(pu) {
            "EKS".into()
        } else if flat {
            "CH".into()
        } else if let Some(old) = old {
            old.src.clone()
        } else if r2.id_eks.is_match(id) {
            "EKS".into()
        } else {
            "GC".into()
        };
        let mut h = Map::new();
        h.insert("id".into(), json!(id));
        h.insert("src".into(), json!(src));
        h.insert("p".into(), json!(p));
        h.insert("au".into(), J::Array(au));
        if let Some(kp) = old.and_then(|o| o.kp.clone()).filter(|k| !k.is_empty()) {
            h.insert("kp".into(), json!(kp));
        }
        if let Some(cx) = c.and_then(|c| c.cx.as_ref()) {
            h.insert("cx".into(), cx.ke_json(|v| json!(v)));
        }
        if let Some(kn) = c.map(|c| c.kn.clone()).filter(|k| !k.is_empty()) {
            h.insert("kn".into(), json!(kn));
        }
        if kind == "auto" && old.is_none() && !flat && !r2.tk_pu.is_match(pu) && !r2.tk_id.is_match(id) && !r2.tk_bs.is_match(id) {
            h.insert("tk".into(), json!(true));
        }
        holes.push(J::Object(h));
        if !hs.is_empty() {
            hi.set(id, J::Array(hs));
        }
    }
    if no_geo > 0 {
        let daftar = no_geo_id.iter().take(12).cloned().collect::<Vec<_>>().join(", ");
        warn.push(format!(
            "{no_geo} Hole_ID tanpa collar dan tidak ada di data lama → dilewati: {daftar}{} (periksa penulisan Hole_ID antar tabel)",
            if no_geo_id.len() > 12 { ", …" } else { "" }
        ));
    }
    if vert > 0 {
        warn.push(format!("{vert} lubang tanpa survey → dianggap vertikal"));
    }
    if skipped > 0 {
        warn.push(format!("{skipped} Hole_ID sudah ada → dilewati (Append)"));
    }
    if dls.n > 0 {
        let rinci = if dls.dl.is_empty() { String::new() } else { format!(": {}", dls.dl.iter().map(|(k, v)| format!("{k} {}", js_angka(*v))).collect::<Vec<_>>().join(", ")) };
        used.push(if separuh {
            format!("{} nilai di bawah batas deteksi (\"<x\" atau negatif) dibaca sebagai ½ nilai DL{rinci}", crate::fmt_ribu(dls.n))
        } else {
            format!("{} nilai di bawah batas deteksi (\"<x\" atau negatif) dibaca sebagai nilai DL{rinci}", crate::fmt_ribu(dls.n))
        });
    }
    if dls.nk > 0 {
        warn.push(format!(
            "{} nilai negatif di atas kadar terkecil kolomnya dibaca sebagai kode tanpa assay: {}",
            crate::fmt_ribu(dls.nk),
            dls.kode.iter().map(|(k, v)| format!("{k} {}", crate::fmt_ribu(*v))).collect::<Vec<_>>().join(", ")
        ));
    }
    let info = format!("{}{} lubang ber-assay", if merged > 0 { format!("{merged} lubang lama diperbarui assay-nya · ") } else { String::new() }, a_.len());
    for v in ge.values_mut() {
        v.sort_by(|a, b| a.f.partial_cmp(&b.f).unwrap_or(std::cmp::Ordering::Equal));
    }
    for v in ae.values_mut() {
        v.sort_by(|a, b| a.f.partial_cmp(&b.f).unwrap_or(std::cmp::Ordering::Equal));
    }
    let ng = ge.len();
    let iv = |v: &Vec<IntervalV>| J::Array(v.iter().map(|q| json!({"f": q.f, "t": q.t, "v": q.v})).collect());
    let d = json!({
        "nm": nm, "mode": mode, "on": true, "holes": holes, "hi": hi.ke_json(|v| v.clone()),
        "info": format!("{info}{}", if ng > 0 { format!(" · geologi {ng} lubang") } else { String::new() }),
        "used": used, "warn": warn, "geo": ge.ke_json(iv), "gcols": gcols, "ael": ae.ke_json(iv), "acols": acols,
        "dlx": dls.dl.ke_json(|v| json!(v)), "_sid": sid.ke_json(|v| J::Array(v.clone())), "_vert": vert_id,
    });
    (d, o)
}

/// Hasil `rapikan`: objek dataset seperti yang disimpan HTML (`prjState`) + pesan untuk pengguna.
pub struct Rapi {
    pub simpan: J,
    /// kampanye baru (objek `KP.list` HTML) dari kolom Campaign
    pub kp_baru: Vec<J>,
    /// channel / trench → fitur Pemetaan (`dsChToFm`)
    pub kanal: Option<crate::kanal::ChFm>,
    pub pesan: Vec<String>,
    pub peringatan: Vec<String>,
    pub n_lubang: usize,
    pub n_geo: usize,
    /// Hole_ID yang tidak dikenali kampanyenya (`KP.akhir`) → tombol "Pindahkan ke…"
    pub tak: Vec<String>,
}

/// Langkah sesudah `dsBuild` di tombol "Proses dataset" HTML: kampanye (`kpImpor`), lalu
/// channel / trench (src CH) ke Pemetaan (`dsChToFm`, hasilnya di `Rapi::kanal`; aturan
/// collar-tanpa-survey ikut seperti HTML), lalu objek dataset dengan kunci seperti `prjState`.
pub fn rapikan(mut d: J, kp: &mut KpKonteks, fm: &FmKonteks) -> Rapi {
    let ambil = |d: &mut J, k: &str| d.as_object_mut().and_then(|o| o.remove(k)).unwrap_or(J::Null);
    let strs = |v: J| -> Vec<String> { v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default() };
    let mut pesan = strs(ambil(&mut d, "used"));
    let mut peringatan = strs(ambil(&mut d, "warn"));
    let vert: HashSet<String> = strs(ambil(&mut d, "_vert")).into_iter().collect();
    let sid = ambil(&mut d, "_sid");
    let mut holes: Vec<J> = ambil(&mut d, "holes").as_array().cloned().unwrap_or_default();
    let buang = |d: &mut J, id: &str| {
        for k in ["geo", "ael", "hi"] {
            if let Some(o) = d.get_mut(k).and_then(|v| v.as_object_mut()) {
                o.remove(id);
            }
        }
    };
    let id_of = |h: &J| h.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    // kpImpor dijalankan HTML sebelum dsChToFm
    let (pesan_kp, kp_baru, tak) = kp_impor(&mut holes, kp);
    let ch: Vec<String> = holes.iter().filter(|h| h.get("src").and_then(|v| v.as_str()) == Some("CH")).map(id_of).collect();
    let mut kanal = None;
    if !ch.is_empty() {
        let hch: Vec<J> = holes.iter().filter(|h| h.get("src").and_then(|v| v.as_str()) == Some("CH")).cloned().collect();
        let c = crate::kanal::ch_ke_fm(&d, &hch, &sid, &fm.els, &fm.ada, fm.o);
        pesan.push(format!(
            "{} channel / trench masuk ke Pemetaan sebagai Channel sampling ({} baru{}, {} interval) dan ke Data bor sebagai sumber Channel sampling. Daftarnya ada di panel Data › Pemetaan.",
            c.n_baru + c.n_ubah,
            c.n_baru,
            if c.n_ubah > 0 { format!(", {} diperbarui", c.n_ubah) } else { String::new() },
            crate::fmt_ribu(c.n_iv)
        ));
        kanal = Some(c);
        for id in &ch {
            buang(&mut d, id);
        }
        holes.retain(|h| h.get("src").and_then(|v| v.as_str()) != Some("CH"));
        let rm: Vec<String> = holes.iter().map(id_of).filter(|id| vert.contains(id)).collect();
        if !rm.is_empty() && ch.len() >= holes.len() {
            holes.retain(|h| !vert.contains(&id_of(h)));
            for id in &rm {
                buang(&mut d, id);
            }
            peringatan.retain(|x| !x.contains("tanpa survey → dianggap vertikal"));
            peringatan.push(format!(
                "{} collar tanpa survey tidak dimasukkan (arahnya tidak diketahui): {}{}",
                rm.len(),
                rm.iter().take(12).cloned().collect::<Vec<_>>().join(", "),
                if rm.len() > 12 { ", …" } else { "" }
            ));
        }
    }
    let n_lubang = holes.len();
    let n_geo = d.get("geo").and_then(|g| g.as_object()).map_or(0, |g| g.len());
    let mut o = Map::new();
    for k in ["nm", "mode", "on", "dlx"] {
        o.insert(k.into(), ambil(&mut d, k));
    }
    o.insert("holes".into(), J::Array(holes));
    for k in ["hi", "info", "geo", "gcols", "ael", "acols"] {
        o.insert(k.into(), ambil(&mut d, k));
    }
    // `vgAttach`: kategori kolom geologi & tabel mentah (editor tabel) ikut disimpan bila ada
    for k in ["gcat", "raw"] {
        if let Some(v) = d.as_object_mut().and_then(|m| m.remove(k)) {
            o.insert(k.into(), v);
        }
    }
    if n_lubang > 0 {
        pesan.push(pesan_kp);
    }
    Rapi { simpan: J::Object(o), kp_baru, kanal, pesan, peringatan, n_lubang, n_geo, tak }
}

/// Pemetaan project yang dipakai `dsChToFm`.
pub struct FmKonteks {
    /// `FM.els`
    pub els: Vec<String>,
    /// nama channel yang sudah ada di Pemetaan
    pub ada: HashSet<String>,
    /// titik acuan project (sesudah impor)
    pub o: Titik,
}

/// Kampanye project yang dipakai `kpImpor`.
pub struct KpKonteks {
    /// (id, nm, jenis, turunan) seluruh `KP.list`, urut
    pub list: Vec<(String, String, String, bool)>,
    /// aturan awalan Hole ID (`KP.atur`): (aw, id kampanye)
    pub atur: Vec<(String, String)>,
    pub n: u64,
    /// kampanye pilihan di panel impor (None = Otomatis)
    pub pil: Option<String>,
}

const PAL: [&str; 12] = ["#1e88e5", "#e53935", "#43a047", "#fb8c00", "#8e24aa", "#00acc1", "#6d4c41", "#d81b60", "#7cb342", "#3949ab", "#f4511e", "#546e7a"];

/// `kpImpor`: kampanye pilihan → kolom Campaign (membuat kampanye baru) → aturan awalan →
/// kampanye lama lubang; selain itu kampanye dasar GC / Eksplorasi. `kn` / `tk` dibuang.
/// Mengembalikan pesan (tanpa HTML) dan objek kampanye baru.
pub fn kp_impor(holes: &mut [J], kp: &mut KpKonteks) -> (String, Vec<J>, Vec<String>) {
    let mut baru_list: Vec<J> = Vec::new();
    let mut cnt: JsObj<usize> = JsObj::new();
    let mut tak: Vec<String> = Vec::new();
    let get = |kp: &KpKonteks, id: &str| kp.list.iter().position(|c| c.0 == id);
    let p0 = kp.pil.as_deref().filter(|p| *p != "auto").and_then(|p| get(kp, p));
    for h in holes.iter_mut() {
        let o = h.as_object_mut().unwrap();
        let s = |o: &Map<String, J>, k: &str| o.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let (id, src, kn, hkp) = (s(o, "id"), s(o, "src"), s(o, "kn"), s(o, "kp"));
        let mut c = p0;
        if c.is_none() && !kn.is_empty() {
            // baru(nm, jenis)
            let nm = js_trim(&kn).to_string();
            if !nm.is_empty() {
                let ada = kp.list.iter().position(|q| !q.3 && q.1.to_lowercase() == nm.to_lowercase());
                c = Some(ada.unwrap_or_else(|| {
                    let jenis = if src == "EKS" { "EKS" } else { "GC" };
                    let nid = format!("k{}", kp.n);
                    kp.n += 1;
                    let col = PAL[(kp.list.len() - 1) % PAL.len()];
                    baru_list.push(json!({"id": nid, "nm": nm, "jenis": jenis, "col": col, "on": true}));
                    kp.list.push((nid, nm.clone(), jenis.into(), false));
                    kp.list.len() - 1
                }));
            }
        }
        if c.is_none() {
            let up = id.to_uppercase();
            c = kp.atur.iter().find(|(aw, k)| !aw.is_empty() && up.starts_with(&aw.to_uppercase()) && get(kp, k).is_some()).and_then(|(_, k)| get(kp, k));
        }
        if c.is_none() && !hkp.is_empty() {
            c = get(kp, &hkp).filter(|&i| !kp.list[i].3);
        }
        let nm_c = match c {
            Some(i) => {
                let (cid, cnm, cjenis, _) = &kp.list[i];
                o.insert("kp".into(), json!(cid));
                if src != "CH" {
                    o.insert("src".into(), json!(if cjenis == "EKS" { "EKS" } else { "GC" }));
                }
                cnm.clone()
            }
            None => {
                if o.get("tk").is_some_and(|v| v.as_bool() == Some(true)) {
                    tak.push(id.clone());
                }
                // dasar(h)
                let d = (!hkp.is_empty()).then(|| get(kp, &hkp)).flatten().filter(|&i| !kp.list[i].3).or_else(|| get(kp, if src == "EKS" { "eks" } else { "gc" }));
                d.map(|i| kp.list[i].1.clone()).unwrap_or_else(|| if src == "EKS" { "Eksplorasi".into() } else { "GC".into() })
            }
        };
        o.remove("kn");
        o.remove("tk");
        *cnt.atau_baru(&nm_c, || 0) += 1;
    }
    let mut m = format!("Kampanye: {}", cnt.iter().map(|(k, v)| format!("{k} {}", crate::fmt_ribu(*v))).collect::<Vec<_>>().join(" · "));
    if !tak.is_empty() {
        m += &format!(
            " · {} lubang tidak dikenali kampanyenya (mis. {}) → masuk GC.",
            crate::fmt_ribu(tak.len()),
            tak.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
        );
    }
    (m, baru_list, tak)
}

/// `Math.max` dua argumen (NaN menular).
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn parse_float_seperti_js() {
        for (s, v) in [("12abc", 12.0), (" 1e3", 1000.0), ("1e", 1.0), (".5", 0.5), ("5.", 5.0), ("-.5e-1x", -0.05), ("+3", 3.0)] {
            assert_eq!(parse_float(s), v, "{s}");
        }
        for s in ["", ".", "abc", "-", "e5"] {
            assert!(parse_float(s).is_nan(), "{s}");
        }
        assert_eq!(parse_float("-Infinityx"), f64::NEG_INFINITY);
    }

    #[test]
    fn urutan_kunci_js() {
        let mut o = JsObj::new();
        for k in ["b", "10", "a", "2", "01", "b"] {
            o.set(k, 0);
        }
        assert_eq!(o.keys(), vec!["2", "10", "b", "a", "01"]);
    }

    #[test]
    fn angka_js() {
        assert_eq!(js_angka(0.005), "0.005");
        assert_eq!(js_angka(1.0), "1");
        assert_eq!(js_angka(1e-7), "1e-7");
        assert_eq!(js_angka(1e21), "1e+21");
    }

    #[test]
    fn desurvey_tegak_dan_miring() {
        let c = Collar { x: 100.0, y: 200.0, z: 50.0, d: 10.0, dip: f64::NAN, az: f64::NAN, pu: String::new(), kn: String::new(), cx: None };
        let p = desurvey(&c, &[], 10.0);
        assert_eq!(p, vec![[100.0, 200.0, 50.0], [100.0, 200.0 + 10.0 * (std::f64::consts::FRAC_PI_2).cos(), 40.0]]);
        let p = desurvey(&c, &[Survey { d: 0.0, dip: -60.0, az: 90.0 }], 10.0);
        assert!((p[1][0] - 105.0).abs() < 1e-9 && (p[1][2] - (50.0 - 10.0 * 3f64.sqrt() / 2.0)).abs() < 1e-9);
    }
}
