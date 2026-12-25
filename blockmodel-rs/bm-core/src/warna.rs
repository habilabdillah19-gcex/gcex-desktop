//! Satu nomor string = satu warna, seperti Surpac: gaya string .ssi, nomor yang mengikuti warna, dan warna DXF (ACI).
use crate::js;
use crate::pilih::rgb;
use crate::setelan::Setelan;
use crate::strdb::Garis;
use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const NAMA: [(&str, &str); 57] = [
    ("white", "#ffffff"), ("black", "#000000"), ("red", "#ff0000"), ("green", "#00ff00"), ("blue", "#0000ff"),
    ("yellow", "#ffff00"), ("cyan", "#00ffff"), ("magenta", "#ff00ff"), ("fuchsia", "#ff00ff"), ("grey", "#808080"),
    ("gray", "#808080"), ("light grey", "#d3d3d3"), ("light gray", "#d3d3d3"), ("dark grey", "#555555"), ("dark gray", "#555555"),
    ("silver", "#c0c0c0"), ("light silver", "#d8d8d8"), ("orange", "#ffa500"), ("red orange", "#ff5349"), ("orange yellow", "#f8d568"),
    ("yellow orange", "#ffae42"), ("gold", "#ffd700"), ("peach", "#ffcba4"), ("apricot", "#fbceb1"), ("brown", "#a52a2a"),
    ("burnt sienna", "#e97451"), ("raw sienna", "#d68a59"), ("forest green", "#228b22"), ("light green", "#90ee90"), ("dark green", "#006400"),
    ("aquamarine", "#7fffd4"), ("blue green", "#0d98ba"), ("pink", "#ffc0cb"), ("purple", "#800080"), ("violet", "#ee82ee"),
    ("navy", "#000080"), ("navy blue", "#000080"), ("maroon", "#800000"), ("olive", "#808000"), ("teal", "#008080"),
    ("lime", "#00ff00"), ("tan", "#d2b48c"), ("khaki", "#f0e68c"), ("salmon", "#fa8072"), ("coral", "#ff7f50"),
    ("turquoise", "#40e0d0"), ("sky blue", "#87ceeb"), ("light blue", "#add8e6"), ("dark blue", "#00008b"), ("indigo", "#4b0082"),
    ("lavender", "#e6e6fa"), ("chocolate", "#d2691e"), ("crimson", "#dc143c"), ("sea green", "#2e8b57"), ("spring green", "#00ff7f"),
    ("yellow green", "#9acd32"), ("orchid", "#da70d6"),
];

/// Warna di .ssi: "r=0.349 g=1.0 b=0.349" atau nama warna Surpac.
fn warna(s: &str) -> Option<String> {
    let s = s.trim().to_lowercase();
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| regex::Regex::new(r"^r\s*=\s*([\d.]+)\s+g\s*=\s*([\d.]+)\s+b\s*=\s*([\d.]+)").unwrap());
    if let Some(m) = r.captures(&s) {
        let v = [1, 2, 3].map(|i| crate::flitch::bulat(js::number(&m[i]) * 255.0).clamp(0.0, 255.0) as u8);
        return Some(crate::pilih::hex(v));
    }
    NAMA.iter().find(|n| n.0 == s).map(|n| n.1.into())
}
fn ke_ssi(hex: &str) -> String {
    let [r, g, b] = rgb(hex).map(|v| js::angka(js::r_fixed(v as f64 / 255.0, 3)));
    format!("r={r} g={g} b={b}")
}
fn jarak2(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]) * (a[0] - b[0]) * 0.3 + (a[1] - b[1]) * (a[1] - b[1]) * 0.59 + (a[2] - b[2]) * (a[2] - b[2]) * 0.11
}
fn jarak(a: &str, b: &str) -> f64 {
    jarak2(rgb(a).map(f64::from), rgb(b).map(f64::from)).sqrt()
}

/// Gaya string Surpac: warna tiap nomor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Gaya {
    pub bawaan: Option<String>,
    pub nomor: BTreeMap<i64, String>,
    /// awal, akhir, langkah, warna
    pub rentang: Vec<(i64, i64, i64, String)>,
    baris: Vec<String>,
}
/// Isi file .ssi: gaya string, atau skema warna rentang kadar.
#[derive(Debug, Clone, PartialEq)]
pub enum Ssi {
    Gaya(Gaya),
    Rentang(Vec<f64>, Vec<String>),
}
/// Judul bagian, mis. "STRINGS:"
fn bagian(l: &str) -> Option<&str> {
    let t = l.trim_end();
    t.strip_suffix(':').filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_uppercase())).map(|_| t)
}
fn kunci(l: &str) -> &str {
    l.split_once('=').map_or("", |x| x.0).trim()
}
pub fn baca(t: &str) -> Option<Ssi> {
    let baris: Vec<String> = t.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
    if baris.iter().any(|l| l.trim_end().ends_with("~range")) {
        let (mut batas, mut w) = (vec![], vec![]);
        for (a, b) in baris.iter().filter_map(|l| l.split_once('~')) {
            if b.trim().eq_ignore_ascii_case("range") {
                batas = a.split(';').map(js::number).filter(|v| v.is_finite()).collect();
            } else if b.contains("->") {
                w.push(warna(a).unwrap_or("#999999".into()));
            }
        }
        return (batas.len() >= 2).then_some(Ssi::Rentang(batas, w));
    }
    let (mut g, mut kini) = (Gaya::default(), "");
    for l in &baris {
        if let Some(b) = bagian(l) {
            kini = b;
            continue;
        }
        let Some((k, isi)) = l.split_once('=').filter(|_| kini == "STRINGS:") else { continue };
        let k = k.trim();
        let w = isi.split_once("HGS_color=lines=text=edges=markers=").and_then(|x| warna(x.1.split(',').next().unwrap()));
        let Some(w) = w else { continue };
        if k == "default" {
            g.bawaan = Some(w);
        } else if let Ok(n) = k.parse::<i64>() {
            g.nomor.insert(n, w);
        } else if let [Ok(a), Ok(b), Ok(s)] = k.split(',').map(|x| x.trim().parse::<i64>()).collect::<Vec<_>>()[..]
            && s > 0
        {
            g.rentang.push((a, b, s, w));
        }
    }
    g.baris = baris;
    (g.bawaan.is_some() || !g.nomor.is_empty() || !g.rentang.is_empty()).then_some(Ssi::Gaya(g))
}
/// Kelas warna block model dari skema rentang (`imporRentang`)
pub fn kelas_rentang(batas: &[f64], w: &[String]) -> Vec<crate::pilih::Kelas> {
    let n = batas.len() - 1;
    (0..n)
        .map(|i| crate::pilih::Kelas {
            lo: Some(batas[i]).filter(|v| i > 0 || *v > 0.0),
            hi: Some(batas[i + 1]).filter(|v| i + 1 < n || *v < 999.0),
            col: w.get(i).cloned().unwrap_or("#999999".into()),
        })
        .collect()
}

const EKOR: &str = ",HGS_line_pattern=|--->,HGS_color=faces=(diffuse=%C,specular=white,gloss=5,transmission=black),HGS_edge_pattern=---,HGS_face_pattern=solid,HGS_line_weight=1,HGS_edge_weight=1,HGS_marker_symbol=+,HGS_marker_size=0.5,HGS_text_font=name=Default|size=0.02 sru|slant=0,HGS_text_path=1 0 0";
const TRI: &str = "default=ssi_label=,HGS_color=lines=text=edges=markers=blue,HGS_line_pattern=|-->,HGS_color=faces=(diffuse=light green,specular=white,gloss=5),HGS_edge_pattern=---,HGS_face_pattern=solid,HGS_line_weight=1,HGS_edge_weight=1,HGS_marker_symbol=+,HGS_marker_size=0.5";
fn baris_gaya(k: &str, label: &str, w: &str) -> String {
    format!("{k}=ssi_label={label},HGS_color=lines=text=edges=markers={w}{}", EKOR.replace("%C", w))
}
/// Gaya bawaan Surpac: 1–9, lalu berulang tiap 10 sampai 99.
pub fn bawaan() -> &'static Gaya {
    static G: OnceLock<Gaya> = OnceLock::new();
    G.get_or_init(|| {
        let w = ["white", "blue", "r=0.0 g=0.6 b=0.8", "r=0.478 g=0.819 b=0.478", "r=0.349 g=1.0 b=0.349", "yellow", "r=1.0 g=0.6 b=0.2", "red", "r=1.0 g=0.4 b=1.0"];
        let n = ["white", "blue", "blue green", "light green", "green", "yellow", "orange", "red", "pink"];
        let mut l = vec!["STRINGS:".into(), baris_gaya("default", "yellow line", "yellow")];
        l.extend((0..9).map(|i| baris_gaya(&(i + 1).to_string(), &format!("{} line", n[i]), w[i])));
        l.extend((0..9).map(|i| baris_gaya(&format!("{}, 99, 10", 10 + i), "", w[i])));
        let Some(Ssi::Gaya(g)) = baca(&l.join("\r\n")) else { unreachable!() };
        g
    })
}
impl Gaya {
    pub fn warna(&self, n: i64) -> Option<&str> {
        if n <= 0 {
            return None;
        }
        let r = || self.rentang.iter().find(|r| n >= r.0 && n <= r.1 && (n - r.0) % r.2 == 0).map(|r| &r.3);
        self.nomor.get(&n).or_else(r).or(self.bawaan.as_ref()).map(String::as_str)
    }
    /// Isi .ssi pasangan file .str: nomor yang dipakai ditulis satu per satu, sisa gaya dipertahankan.
    pub fn tulis(&self, m: &BTreeMap<i64, String>) -> String {
        let mut milik: Vec<String> = m.iter().map(|(n, w)| baris_gaya(&n.to_string(), "", &ke_ssi(w))).collect();
        let (mut o, mut kini) = (Vec::<String>::new(), "");
        for l in &self.baris {
            if let Some(b) = bagian(l) {
                kini = b;
                o.push(l.clone());
                continue;
            }
            let (k, str_) = (kunci(l), kini == "STRINGS:");
            if str_ && !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) && k.parse().is_ok_and(|n| m.contains_key(&n)) {
                continue;
            }
            o.push(l.clone());
            if str_ && k == "default" {
                o.append(&mut milik);
            }
        }
        if let Some(j) = o.iter().position(|l| l == "STRINGS:") {
            o.splice(j + 1..j + 1, milik);
        }
        if !o.iter().any(|l| l == "TRIOBJECTS:") {
            o.extend(["TRIOBJECTS:".into(), TRI.into()]);
        }
        o.join("\r\n").trim_end_matches("\r\n").to_string() + "\r\n"
    }
    /// Palet pilihan cepat
    pub fn palet(&self) -> Vec<String> {
        let mut o = vec![];
        for w in (10..=99).chain(1..=9).filter_map(|n| self.warna(n)) {
            if !o.iter().any(|x| x == w) {
                o.push(w.to_string());
            }
        }
        o
    }
    /// `nomorWarna`: nomor yang warnanya paling mirip; nomor yang dipakai baris lain dengan warna berbeda dilewati
    pub fn nomor_untuk(&self, c: &str, lain: &[(i64, String)]) -> Option<(i64, String)> {
        let mut r = None;
        let mut bd = 1e9;
        for n in 1..=99 {
            let Some(w) = self.warna(n) else { continue };
            if lain.iter().any(|o| o.0 == n && o.1.to_lowercase() != w) {
                continue;
            }
            let d = jarak(c, w) + if n >= 10 { 0.0 } else { 0.5 } + n as f64 * 0.001;
            if d < bd {
                bd = d;
                r = Some((n, w.to_string()));
            }
        }
        r
    }
    /// `dekat`: nomor kosong yang warnanya mirip
    fn dekat(&self, c: &str, asal: i64, pakai: &mut BTreeSet<i64>) -> Option<i64> {
        let (mut r, mut bd) = (None, 60.0);
        for n in (1..=99).filter(|n| !pakai.contains(n)) {
            let Some(w) = self.warna(n) else { continue };
            let d = jarak(c, w) + (n - asal).abs() as f64 * 0.01;
            if d < bd {
                bd = d;
                r = Some(n);
            }
        }
        pakai.extend(r);
        r
    }
}

/// Warna ACI AutoCAD terdekat (1–255)
pub fn aci(c: &str) -> i64 {
    static P: OnceLock<Vec<[u8; 3]>> = OnceLock::new();
    let p = P.get_or_init(|| {
        let mut p = vec![[0; 3], [255, 0, 0], [255, 255, 0], [0, 255, 0], [0, 255, 255], [0, 0, 255], [255, 0, 255], [255; 3], [128; 3], [192; 3]];
        for i in 10..250 {
            let (h, k) = (((i - 10) / 10 * 15) as f64, i % 10);
            let (v, s) = ([1.0, 0.8, 0.6, 0.5, 0.3][k / 2], if k % 2 == 0 { 1.0 } else { 0.5 });
            let c = v * s;
            let (x, m) = (c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs()), v - c);
            let q = [[c, x, 0.0], [x, c, 0.0], [0.0, c, x], [0.0, x, c], [x, 0.0, c], [c, 0.0, x]][(h / 60.0) as usize];
            p.push(q.map(|q| crate::flitch::bulat((q + m) * 255.0) as u8));
        }
        p.extend([51, 91, 132, 173, 214, 255].map(|g| [g; 3]));
        p
    });
    let q = rgb(c);
    if q.iter().all(|v| *v > 235) {
        return 7;
    }
    let (mut r, mut bd) = (7, 1e9);
    for (i, w) in p.iter().enumerate().skip(1).filter(|x| x.0 != 7) {
        let d = jarak2(w.map(f64::from), q.map(f64::from));
        if d < bd {
            (r, bd) = (i as i64, d);
        }
    }
    r
}

impl Setelan {
    pub(crate) fn situs(&self) -> Option<Gaya> {
        match baca(&self.ssi.as_ref()?.1) {
            Some(Ssi::Gaya(g)) => Some(g),
            _ => None,
        }
    }
    /// Gaya situs yang diimport, atau bawaan Surpac
    pub fn gaya(&self) -> Gaya {
        self.situs().unwrap_or_else(|| bawaan().clone())
    }
    /// `SWN.dig`: daftar nomor → warna
    pub fn daftar_nomor(&self) -> BTreeMap<i64, String> {
        let mut m = BTreeMap::new();
        let mut t = |n: i64, c: &str| {
            if n > 0 && !c.is_empty() {
                m.entry(n).or_insert_with(|| c.trim().to_lowercase());
            }
        };
        self.bahan_semua().iter().for_each(|q| t(q.1, &q.2));
        self.flag.iter().for_each(|q| t(q.no.unwrap_or(0), &q.warna));
        self.warna_nomor.iter().for_each(|(n, c)| t(*n, c));
        self.situs().iter().flat_map(|g| &g.nomor).for_each(|(n, c)| t(*n, c));
        m
    }
    /// `setDig`: warna sebuah nomor diganti di semua tabel yang memakainya
    pub fn setel_nomor(&mut self, n: i64, c: &str) {
        if n <= 0 {
            return;
        }
        let mut kena = false;
        let mut pas = |q: i64, w: &mut String| {
            if q == n {
                *w = c.into();
                kena = true;
            }
        };
        self.kelas.iter_mut().for_each(|q| pas(q.no, &mut q.warna));
        self.nomor.values_mut().for_each(|q| pas(q.0, &mut q.1));
        self.flag.iter_mut().for_each(|q| pas(q.no.unwrap_or(0), &mut q.warna));
        if !kena || self.warna_nomor.contains_key(&n) {
            self.warna_nomor.insert(n, c.into());
        }
    }
    /// pasangan nomor-warna di baris lain; `lewat` = (jenis, nomor baris) yang sedang diubah
    fn lain_baris(&self, lewat: (u8, usize)) -> Vec<(i64, String)> {
        let k = self.kelas.iter().enumerate().map(|(i, q)| ((0, i), (q.no, q.warna.clone())));
        let n = self.nomor.values().enumerate().map(|(i, q)| ((1, i), q.clone()));
        let f = self.flag.iter().enumerate().filter_map(|(i, q)| Some(((2, i), (q.no?, q.warna.clone()))));
        k.chain(n).chain(f).filter(|x| x.0 != lewat).map(|x| x.1).collect()
    }
    /// Pilih warna: nomor string mengikuti (palet Surpac)
    pub fn warna_kelas(&mut self, i: usize, c: &str) {
        let (n, w) = self.gaya().nomor_untuk(c, &self.lain_baris((0, i))).unwrap_or((self.kelas[i].no, c.into()));
        (self.kelas[i].no, self.kelas[i].warna) = (n, w);
    }
    /// Ketik nomor: warna mengikuti
    pub fn nomor_kelas(&mut self, i: usize, n: i64) {
        self.kelas[i].no = n.max(1);
        if let Some(w) = self.gaya().warna(n.max(1)) {
            self.kelas[i].warna = w.into();
        }
    }
    pub fn warna_bahan(&mut self, bahan: &str, c: &str) {
        let k = bahan.to_uppercase();
        let i = self.nomor.get_index_of(&k).unwrap_or(usize::MAX);
        let r = self.gaya().nomor_untuk(c, &self.lain_baris((1, i))).unwrap_or((self.nomor_warna(&k).0, c.into()));
        self.nomor.insert(k, r);
    }
    pub fn nomor_bahan(&mut self, bahan: &str, n: i64) {
        let (k, n) = (bahan.to_uppercase(), n.max(1));
        let w = self.gaya().warna(n).map_or_else(|| self.nomor_warna(&k).1, Into::into);
        self.nomor.insert(k, (n, w));
    }
    pub fn warna_flag(&mut self, i: usize, c: &str) {
        let r = self.gaya().nomor_untuk(c, &self.lain_baris((2, i)));
        let q = &mut self.flag[i];
        q.warna = c.into();
        if let Some((n, w)) = r {
            (q.no, q.warna) = (Some(n), w);
        }
    }
    pub fn nomor_flag(&mut self, i: usize, n: Option<i64>) {
        self.flag[i].no = n.map(|n| n.max(1));
        if let Some(w) = n.filter(|n| *n > 0 && !self.ganda_kadar).and_then(|n| self.gaya().warna(n).map(String::from)) {
            self.flag[i].warna = w;
        }
    }
    /// `imporSitus`: gaya string situs dipakai; warna kelas dan string mengikuti nomornya. Hasil = banyaknya warna yang berubah.
    pub fn impor_situs(&mut self, nama: String, isi: String, l: &mut [Garis]) -> Result<usize, String> {
        let g = match baca(&isi) {
            Some(Ssi::Gaya(g)) => g,
            Some(_) => return Err("Ini skema warna rentang kadar, bukan gaya string. Import lewat Block Model › Warna & kelas kadar.".into()),
            None => return Err("File ini bukan gaya string Surpac (bagian STRINGS: tidak ditemukan).".into()),
        };
        self.ssi = Some((nama, isi));
        let mut n = 0;
        let mut pas = |no: i64, w: &mut String| {
            if let Some(c) = g.warna(no).filter(|c| w.to_lowercase() != *c) {
                *w = c.into();
                n += 1;
            }
        };
        self.kelas.iter_mut().for_each(|q| pas(q.no, &mut q.warna));
        self.nomor.values_mut().for_each(|q| pas(q.0, &mut q.1));
        self.flag.iter_mut().for_each(|q| pas(q.no.unwrap_or(0), &mut q.warna));
        l.iter_mut().filter(|s| !(s.induk.is_some() && s.flag_warna.is_some() && s.flag_no.is_none())).for_each(|s| pas(s.no, &mut s.warna));
        Ok(n)
    }
}

/// `dbStrSet` warna: semua string bernomor sama ikut
pub fn ubah_warna(s: &mut Setelan, l: &mut [Garis], i: usize, c: &str) {
    let no = l[i].no;
    if l[i].induk.is_none() && no > 0 {
        s.setel_nomor(no, c);
        for (_, q) in l.iter_mut().enumerate().filter(|(k, q)| *k != i && q.no == no) {
            if q.induk.is_none() || (q.flag_warna.is_none() && q.flag_no.is_none()) {
                q.warna = c.into();
            }
        }
    }
    crate::digblock::setel_kelas(l, i, None, Some(c.into()), None);
}
/// `dbStrSet` nomor: warna mengikuti nomor yang sudah terdaftar
pub fn ubah_nomor(s: &mut Setelan, l: &mut [Garis], i: usize, n: i64) {
    crate::digblock::setel_kelas(l, i, Some(n), None, None);
    if l[i].induk.is_none() {
        match s.daftar_nomor().get(&l[i].no) {
            Some(c) if l[i].warna.to_lowercase() != *c => crate::digblock::setel_kelas(l, i, None, Some(c.clone()), None),
            None => s.setel_nomor(l[i].no, &l[i].warna.clone()),
            _ => {}
        }
    }
}
/// `SWN.cek`: nomor yang dipakai lebih dari satu warna, dengan jumlah pemakaiannya
pub fn bentrok(l: &[Garis], pakai: &[usize]) -> BTreeMap<i64, IndexMap<String, usize>> {
    let mut m = BTreeMap::<i64, IndexMap<String, usize>>::new();
    for q in pakai.iter().map(|&i| &l[i]).filter(|q| q.no > 0) {
        *m.entry(q.no).or_default().entry(q.warna.trim().to_lowercase()).or_default() += 1;
    }
    m.retain(|_, w| w.len() > 1);
    m
}
/// Inti `SWN.perbaiki`: `asal` = nomor dan warna (huruf kecil) tiap string; `k` = nomor yang bentrok. Hasil: nomor baru per
/// string, dan nomor yang harus didaftarkan bersama warnanya.
pub(crate) fn pisahkan(asal: &[(i64, String)], k: &BTreeMap<i64, IndexMap<String, usize>>, reg: &BTreeMap<i64, String>, g: &Gaya) -> (Vec<Option<i64>>, Vec<(i64, String)>) {
    let mut reg = reg.clone();
    let mut dipakai: BTreeSet<i64> = asal.iter().map(|a| a.0).chain(reg.keys().copied()).collect();
    let mut balik = std::collections::HashMap::<String, i64>::new();
    for (n, c) in &reg {
        balik.entry(c.clone()).or_insert(*n);
    }
    let (mut baru, mut ganti, mut daftar) = (std::collections::HashMap::<String, i64>::new(), vec![None; asal.len()], vec![]);
    for (n, w) in k {
        let mut cs: Vec<&String> = w.keys().collect();
        let tetap = match reg.get(n).filter(|c| cs.contains(c)) {
            Some(c) => c.clone(),
            None => {
                cs.sort_by_key(|c| std::cmp::Reverse(w[*c]));
                cs[0].clone()
            }
        };
        for c in cs.into_iter().filter(|c| **c != tetap) {
            let t = match balik.get(c).filter(|t| !k.contains_key(t)) {
                Some(t) => *t,
                None => *baru.entry(c.clone()).or_insert_with(|| {
                    g.dekat(c, *n, &mut dipakai).unwrap_or_else(|| {
                        let t = dipakai.last().copied().unwrap_or(0).max(0) + 1;
                        dipakai.insert(t);
                        t
                    })
                }),
            };
            if !reg.contains_key(&t) {
                daftar.push((t, c.clone()));
                reg.insert(t, c.clone());
            }
            for (o, _) in ganti.iter_mut().zip(asal).filter(|(_, a)| a.0 == *n && a.1 == *c) {
                *o = Some(t);
            }
        }
    }
    (ganti, daftar)
}
/// `SWN.perbaiki`: warna yang berbeda diberi nomor sendiri. Hasil = banyaknya string yang berubah nomor.
pub fn perbaiki(s: &mut Setelan, l: &mut [Garis], pakai: &[usize]) -> usize {
    let asal: Vec<(i64, String)> = pakai.iter().map(|&i| (l[i].no, l[i].warna.trim().to_lowercase())).collect();
    let (ganti, daftar) = pisahkan(&asal, &bentrok(l, pakai), &s.daftar_nomor(), &s.gaya());
    daftar.iter().for_each(|(n, c)| s.setel_nomor(*n, c));
    let mut ubah = 0;
    for (&i, t) in pakai.iter().zip(ganti) {
        let Some(t) = t.filter(|_| l[i].flag_no.is_none()) else { continue };
        l[i].no = t;
        let id = l[i].id.clone();
        l.iter_mut().filter(|q| q.induk.as_ref() == Some(&id) && q.flag_no.is_none() && q.flag_warna.is_none()).for_each(|q| q.no = t);
        ubah += 1;
    }
    ubah
}
