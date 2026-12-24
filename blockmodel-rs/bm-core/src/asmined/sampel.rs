//! Sampel channel dan bor grade control: baca CSV collar / assay / survey, Ganti / Upsert / Append, lintasan, dan komposit.
use super::{Param, teks};
use crate::js::{self, parse_float};
use crate::jsmath::{cos, sin};
use crate::lembar::urut_kunci;
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// `amParse`: pemisah menurut baris pertama, tanda kutip dibuang
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TabelCsv {
    pub h: Vec<String>,
    pub r: Vec<Vec<String>>,
}
impl TabelCsv {
    pub fn baca(t: &str) -> TabelCsv {
        let t = t.strip_prefix('\u{feff}').unwrap_or(t);
        let mut l = t.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).filter(|l| !l.trim().is_empty()).peekable();
        let Some(a) = l.peek() else { return TabelCsv::default() };
        let mut pisah = (0, ',');
        for c in [',', ';', '\t'] {
            let n = a.matches(c).count() + 1;
            if n > pisah.0 {
                pisah = (n, c);
            }
        }
        let mut b = l.map(|l| {
            let (mut o, mut kutip) = (vec![String::new()], false);
            for c in l.chars() {
                if c == '"' {
                    kutip = !kutip;
                } else if c == pisah.1 && !kutip {
                    o.push(String::new());
                } else {
                    o.last_mut().unwrap().push(c);
                }
            }
            o.into_iter().map(|s| s.trim().to_string()).collect::<Vec<_>>()
        });
        TabelCsv { h: b.next().unwrap(), r: b.collect() }
    }
    fn dari(v: &Value) -> Option<TabelCsv> {
        let baris = |v: &Value| v.as_array().into_iter().flatten().map(|x| teks(Some(x))).collect::<Vec<_>>();
        v.is_object().then(|| TabelCsv { h: baris(&v["h"]), r: v["r"].as_array().into_iter().flatten().map(baris).collect() })
    }
    fn ke(&self) -> Value {
        json!({"h": self.h, "r": self.r})
    }
}
/// `amNum`: koma desimal diterima
pub fn angka(v: Option<&String>) -> f64 {
    v.map_or(f64::NAN, |v| if v.is_empty() { f64::NAN } else { parse_float(&v.replacen(',', ".", 1)) })
}
pub(super) fn kolom(h: &[String], re: &Regex) -> Option<usize> {
    h.iter().position(|c| re.is_match(c))
}
macro_rules! pola {
    ($($n:ident = $p:literal;)*) => { $(pub(super) static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!("(?i)^(", $p, ")$")).unwrap());)* };
}
pola! {
    ID = "hole|bhid|hole_?id|holeid|id|channel|ch_?id";
    ID_SURVEY = "hole|bhid|hole_?id|holeid|id|channel";
    CX = "x|east|easting|e|xcollar|x_collar";
    CY = "y|north|northing|n|ycollar|y_collar";
    CZ = "z|rl|elev|elevation|zcollar|z_collar";
    AZ = "az|azi|azimuth|bearing|brg";
    AZ_SURVEY = "az|azi|azimuth|bearing";
    DIP = "dip|incl|inclination";
    DALAM = "depth|max_?depth|eoh|length|td|total_?depth";
    DARI = "from|dari|depth_?from|mfrom";
    KE = "to|sampai|ke|depth_?to|mto";
    DI = "depth|at|distance|dist";
    DI_UPSERT = "depth|at|kedalaman|dist";
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Isi {
    Collar,
    Assay,
    Survey,
}
impl Isi {
    pub const SEMUA: [Isi; 3] = [Isi::Collar, Isi::Assay, Isi::Survey];
    pub fn kunci(self) -> &'static str {
        ["col", "asy", "sur"][self as usize]
    }
    pub fn label(self) -> &'static str {
        ["Collar", "Assay", "Survey"][self as usize]
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Cara {
    #[default]
    Ganti,
    Upsert,
    Append,
}
impl Cara {
    pub const SEMUA: [(Cara, &str, &str); 3] = [
        (Cara::Ganti, "Ganti", "Berkas baru menggantikan seluruh data jenis itu"),
        (Cara::Upsert, "Upsert", "Yang sama diperbarui (collar per HoleID, assay per interval From-To; interval lama yang tumpang tindih diganti), yang baru ditambahkan; data lain tetap"),
        (Cara::Append, "Append", "Baris baru ditambahkan; baris kembar dilewati"),
    ];
    pub fn kode(self) -> &'static str {
        ["ganti", "upsert", "append"][self as usize]
    }
}

/// Satu jenis data sampel
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Set {
    pub tabel: [Option<TabelCsv>; 3],
    pub berkas: [String; 3],
    /// kolom kadar; kosong = dicari
    pub kadar: String,
    pub cara: Option<Cara>,
    pub riwayat: Vec<Value>,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Perubahan {
    pub baru: usize,
    pub ubah: usize,
    pub lewat: usize,
    pub hapus: usize,
}
impl Set {
    pub(super) fn dari(v: &Value) -> Set {
        let cara = teks(v.get("mode"));
        Set {
            tabel: Isi::SEMUA.map(|k| TabelCsv::dari(&v[k.kunci()])),
            berkas: Isi::SEMUA.map(|k| teks(v["fn"].get(k.kunci()))),
            kadar: teks(v.get("gcol")),
            cara: Cara::SEMUA.iter().find(|c| c.0.kode() == cara).map(|c| c.0),
            riwayat: v["log"].as_array().cloned().unwrap_or_default(),
        }
    }
    pub(super) fn ke(&self) -> Value {
        let mut o = Map::new();
        let mut f = Map::new();
        for k in Isi::SEMUA {
            if let Some(t) = &self.tabel[k as usize] {
                o.insert(k.kunci().into(), t.ke());
            }
            if !self.berkas[k as usize].is_empty() {
                f.insert(k.kunci().into(), json!(self.berkas[k as usize]));
            }
        }
        o.insert("fn".into(), Value::Object(f));
        if !self.kadar.is_empty() {
            o.insert("gcol".into(), json!(self.kadar));
        }
        if let Some(c) = self.cara {
            o.insert("mode".into(), json!(c.kode()));
        }
        if !self.riwayat.is_empty() {
            o.insert("log".into(), json!(self.riwayat));
        }
        Value::Object(o)
    }
    /// `amUpMode`: bawaan upsert bila sudah ada data
    pub fn cara(&self) -> Cara {
        self.cara.unwrap_or(if self.tabel[0].is_some() || self.tabel[1].is_some() { Cara::Upsert } else { Cara::Ganti })
    }
    /// Impor satu berkas CSV; `jam` = "YYYY-MM-DD HH:MM" untuk riwayat. Hasil: ringkasan yang ditampilkan.
    pub fn impor(&mut self, k: Isi, nama: &str, isi: &str, jam: &str) -> Result<String, String> {
        let t = TabelCsv::baca(isi);
        if t.h.is_empty() {
            return Err(format!("{nama}: file kosong"));
        }
        let i = k as usize;
        let (cara, st) = match (self.cara(), self.tabel[i].take_if(|o| !o.h.is_empty())) {
            (c, Some(o)) if c != Cara::Ganti => {
                let (g, st) = gabung(&o, &t, k, c);
                self.tabel[i] = Some(g);
                (c, st)
            }
            _ => {
                let st = Perubahan { baru: t.r.len(), ..Default::default() };
                self.tabel[i] = Some(t);
                (Cara::Ganti, st)
            }
        };
        let f = &mut self.berkas[i];
        *f = if cara == Cara::Ganti || f.is_empty() {
            nama.into()
        } else {
            let l: Vec<&str> = f.split(" + ").collect();
            format!("{} + {nama}", l[l.len().saturating_sub(2)..].join(" + "))
        };
        let n = self.tabel[i].as_ref().unwrap().r.len();
        self.riwayat.push(json!({"t": jam, "k": k.label(), "f": nama, "m": cara.kode(), "a": st.baru, "u": st.ubah, "s": st.lewat, "n": n}));
        let lebih = self.riwayat.len().saturating_sub(40);
        self.riwayat.drain(..lebih);
        let mut o = format!("{} {}: {} baru", k.label(), if cara == Cara::Ganti { "diganti" } else { cara.kode() }, st.baru);
        if st.ubah > 0 {
            o += &format!(", {} diperbarui", st.ubah);
        }
        if st.lewat > 0 {
            o += &format!(", {} kembar dilewati", st.lewat);
        }
        Ok(format!("{o} · total {n} baris"))
    }
}

/// `amUpMerge`: kolom dicocokkan menurut nama, kolom baru ditambahkan
pub fn gabung(o: &TabelCsv, t: &TabelCsv, jenis: Isi, cara: Cara) -> (TabelCsv, Perubahan) {
    let rendah = |s: &String| s.trim().to_lowercase();
    let mut h = o.h.clone();
    let mut kecil: Vec<String> = h.iter().map(rendah).collect();
    let peta: Vec<usize> = t
        .h
        .iter()
        .map(|c| {
            let k = rendah(c);
            kecil.iter().position(|x| *x == k).unwrap_or_else(|| {
                h.push(c.clone());
                kecil.push(k);
                h.len() - 1
            })
        })
        .collect();
    let lama: Vec<Vec<String>> = o
        .r
        .iter()
        .map(|r| {
            let mut r = r.clone();
            r.resize(r.len().max(h.len()), String::new());
            r
        })
        .collect();
    let baru: Vec<Vec<String>> = t
        .r
        .iter()
        .map(|r| {
            let mut b = vec![String::new(); h.len()];
            r.iter().zip(&peta).for_each(|(v, &j)| b[j] = v.clone());
            b
        })
        .collect();
    let id = kolom(&h, &ID).unwrap_or(0);
    let kunci_kol: Vec<Option<usize>> = match jenis {
        Isi::Assay => vec![Some(id), kolom(&h, &DARI), kolom(&h, &KE)],
        Isi::Survey => vec![Some(id), kolom(&h, &DI_UPSERT)],
        Isi::Collar => vec![Some(id)],
    };
    // "12.0" = "12"
    let rapi = |v: &str| {
        let v = v.trim().to_uppercase();
        let u = v.trim_end_matches('0');
        if u.len() < v.len() && u.ends_with('.') { u[..u.len() - 1].to_string() } else { v }
    };
    let kunci = |r: &Vec<String>| kunci_kol.iter().map(|k| k.map_or(String::new(), |k| rapi(&r[k]))).collect::<Vec<_>>().join("|");
    let lubang = |r: &Vec<String>| r[id].trim().to_uppercase();
    let mut st = Perubahan::default();
    if cara == Cara::Upsert {
        if let (Isi::Assay, [_, Some(f), Some(k)]) = (jenis, &kunci_kol[..]) {
            let ruas = |r: &Vec<String>| [angka(r.get(*f)), angka(r.get(*k))];
            let mut per: HashMap<String, Vec<[f64; 2]>> = HashMap::new();
            baru.iter().for_each(|r| per.entry(lubang(r)).or_default().push(ruas(r)));
            let ada: HashSet<String> = lama.iter().map(kunci).collect();
            let n0 = lama.len();
            let mut r: Vec<Vec<String>> = lama
                .into_iter()
                .filter(|r| {
                    let [a, b] = ruas(r);
                    !per.get(&lubang(r)).is_some_and(|l| l.iter().any(|q| a < q[1] - 1e-6 && b > q[0] + 1e-6))
                })
                .collect();
            st.hapus = n0 - r.len();
            st.ubah = baru.iter().filter(|r| ada.contains(&kunci(r))).count();
            st.baru = baru.len() - st.ubah;
            st.hapus = st.hapus.saturating_sub(st.ubah);
            r.extend(baru);
            r.sort_by(|x, y| {
                x[id].encode_utf16().cmp(y[id].encode_utf16()).then_with(|| {
                    let d = ruas(x)[0] - ruas(y)[0];
                    if d < 0.0 { std::cmp::Ordering::Less } else if d > 0.0 { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal }
                })
            });
            return (TabelCsv { h, r }, st);
        }
        let mut letak: HashMap<String, usize> = lama.iter().enumerate().map(|(i, r)| (kunci(r), i)).collect();
        let mut r = lama;
        for b in baru {
            let k = kunci(&b);
            match letak.get(&k) {
                Some(&i) => {
                    r[i] = b;
                    st.ubah += 1;
                }
                None => {
                    letak.insert(k, r.len());
                    r.push(b);
                    st.baru += 1;
                }
            }
        }
        return (TabelCsv { h, r }, st);
    }
    let mut lihat: HashSet<String> = lama.iter().map(kunci).collect();
    let mut r = lama;
    for b in baru {
        if lihat.insert(kunci(&b)) {
            r.push(b);
            st.baru += 1;
        } else {
            st.lewat += 1;
        }
    }
    (TabelCsv { h, r }, st)
}

/// Satu lubang / channel dengan lintasannya: kedalaman, X, Y, Z
#[derive(Debug, Clone, PartialEq)]
pub struct Lubang {
    pub id: String,
    pub channel: bool,
    pub lintas: Vec<[f64; 4]>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Komposit {
    pub p: [f64; 3],
    pub g: f64,
    pub id: String,
    pub channel: bool,
    pub dari: f64,
    pub ke: f64,
    pub panjang: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sampel {
    pub lubang: Vec<Lubang>,
    pub komposit: Vec<Komposit>,
    /// keterangan per jenis: channel, bor; `true` = peringatan
    pub info: [(String, bool); 2],
}
struct Isian {
    p: [f64; 3],
    az: f64,
    dip: f64,
    dalam: f64,
    sv: Vec<[f64; 3]>,
    iv: Vec<[f64; 3]>,
}

/// `amBuild`: susun lubang dan komposit dari kedua jenis data. Kolom kadar yang belum dipilih diisi di sini.
pub fn susun(d: &mut super::Data, u: &Param) -> Sampel {
    let mut s = Sampel::default();
    satu(&mut d.channel, true, u, &mut s);
    satu(&mut d.bor, false, u, &mut s);
    s
}
fn satu(q: &mut Set, channel: bool, u: &Param, s: &mut Sampel) {
    let k = !channel as usize;
    let (c, a) = match (&q.tabel[0], &q.tabel[1]) {
        (Some(c), Some(a)) => (c, a),
        (None, None) => return,
        (c, _) => {
            s.info[k] = (format!("menunggu file {}", if c.is_none() { "collar" } else { "assay" }), false);
            return;
        }
    };
    let id = kolom(&c.h, &ID).unwrap_or(0);
    let (Some(x), Some(y), Some(z)) = (kolom(&c.h, &CX), kolom(&c.h, &CY), kolom(&c.h, &CZ)) else {
        s.info[k] = (format!("kolom X/Y/Z collar tidak dikenali ({})", c.h.join(", ")), true);
        return;
    };
    let (az, dip, dalam) = (kolom(&c.h, &AZ), kolom(&c.h, &DIP), kolom(&c.h, &DALAM));
    let aid = kolom(&a.h, &ID).unwrap_or(0);
    let (Some(f), Some(t)) = (kolom(&a.h, &DARI), kolom(&a.h, &KE)) else {
        s.info[k] = ("kolom From/To assay tidak dikenali".into(), true);
        return;
    };
    let g = a.h.iter().position(|h| *h == q.kadar).or_else(|| {
        let g = a
            .h
            .iter()
            .position(|h| h.to_lowercase().starts_with("au"))
            .or_else(|| (0..a.h.len()).find(|i| ![aid, f, t].contains(i) && a.r.iter().any(|r| angka(r.get(*i)).is_finite())));
        q.kadar = g.map_or(String::new(), |g| a.h[g].clone());
        g
    });
    let nama = |r: &Vec<String>, i: usize| r.get(i).map_or("", |v| v.trim()).to_string();
    let mut h: IndexMap<String, Isian> = IndexMap::new();
    for r in &c.r {
        let n = nama(r, id);
        let p = [x, y, z].map(|i| angka(r.get(i)));
        if n.is_empty() || p.iter().any(|v| !v.is_finite()) {
            continue;
        }
        let isi = |i: Option<usize>, d: f64| i.map(|i| angka(r.get(i))).filter(|v| v.is_finite()).unwrap_or(d);
        let tegak = if channel {
            0.0
        } else if u.dip_neg {
            -90.0
        } else {
            90.0
        };
        h.insert(n, Isian { p, az: isi(az, 0.0), dip: isi(dip, tegak), dalam: isi(dalam, f64::NAN), sv: vec![], iv: vec![] });
    }
    if let Some(v) = &q.tabel[2]
        && let (Some(d), Some(az), Some(dip)) = (kolom(&v.h, &DI), kolom(&v.h, &AZ_SURVEY), kolom(&v.h, &DIP))
    {
        let id = kolom(&v.h, &ID_SURVEY).unwrap_or(0);
        for r in &v.r {
            let b = [d, az, dip].map(|i| angka(r.get(i)));
            if let Some(h) = h.get_mut(&nama(r, id)).filter(|_| b.iter().all(|v| v.is_finite())) {
                h.sv.push(b);
            }
        }
    }
    for r in &a.r {
        let (f, t) = (angka(r.get(f)), angka(r.get(t)));
        if let Some(h) = h.get_mut(&nama(r, aid)).filter(|_| t > f) {
            h.iv.push([f, t, g.map_or(f64::NAN, |g| angka(r.get(g)))]);
        }
    }
    urut_kunci(&mut h);
    let cl = (if u.komposit != 0.0 && !u.komposit.is_nan() { u.komposit } else { 1.0 }).max(0.05);
    let (nl, nk) = (s.lubang.len(), s.komposit.len());
    for (n, mut h) in h.into_iter().filter(|h| !h.1.iv.is_empty()) {
        h.iv.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
        let md = h.iv[h.iv.len() - 1][1];
        if !(h.dalam >= md) {
            h.dalam = md;
        }
        if h.sv.is_empty() {
            h.sv = vec![[0.0, h.az, h.dip]];
        }
        h.sv.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
        if h.sv[0][0] > 0.0 {
            h.sv.insert(0, [0.0, h.sv[0][1], h.sv[0][2]]);
        }
        let mut p = vec![[0.0, h.p[0], h.p[1], h.p[2]]];
        for (i, v) in h.sv.iter().enumerate() {
            let d1 = h.sv.get(i + 1).map_or(h.dalam.max(v[0]) + 1e-9, |b| b[0]);
            let (a, d) = (v[1] * std::f64::consts::PI / 180.0, (if u.dip_neg { v[2] } else { -v[2] }) * std::f64::consts::PI / 180.0);
            let (q, l) = (p[p.len() - 1], d1 - v[0]);
            p.push([d1, q[1] + cos(d) * sin(a) * l, q[2] + cos(d) * cos(a) * l, q[3] + sin(d) * l]);
        }
        let mut c0 = 0.0;
        while c0 < md - 1e-9 {
            let c1 = (c0 + cl).min(md);
            let (mut sl, mut sg) = (0.0, 0.0);
            for v in h.iv.iter().filter(|v| v[2].is_finite()) {
                let o = c1.min(v[1]) - f64::max(c0, v[0]);
                if o > 1e-9 {
                    sl += o;
                    sg += o * v[2];
                }
            }
            if sl >= 0.5 * cl - 1e-9 {
                let mut g = sg / sl;
                if let Some(t) = u.top_cut.filter(|t| *t > 0.0 && g > *t) {
                    g = t;
                }
                s.komposit.push(Komposit { p: di(&p, (c0 + c1) / 2.0), g, id: n.clone(), channel, dari: c0, ke: c1, panjang: sl });
            }
            c0 += cl;
        }
        s.lubang.push(Lubang { id: n, channel, lintas: p });
    }
    s.info[k] = (format!("{} {} · {} komposit {} m", s.lubang.len() - nl, if channel { "channel" } else { "lubang" }, s.komposit.len() - nk, js::angka(cl)), false);
}
fn di(p: &[[f64; 4]], d: f64) -> [f64; 3] {
    let j = (1..p.len()).find(|&j| d <= p[j][0]).unwrap_or(p.len() - 1);
    let (a, b) = (p[j - 1], p[j]);
    let t = (d - a[0]) / (b[0] - a[0]).max(1e-9);
    [1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * t)
}
