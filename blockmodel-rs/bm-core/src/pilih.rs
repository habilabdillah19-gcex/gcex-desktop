//! Pewarnaan, filter, pemilihan blok, penyederhanaan 3D, dan statistik (bagian `BX` di gcex_base.html).
//! Keadaannya (`work.bxui`) disimpan apa adanya sebagai JSON; bidang milik fitur lain tidak hilang.
use crate::elemen;
use crate::js;
use crate::model::{KOSONG, Model};
use crate::satuan::SatuanPengguna;
use crate::sayatan::Slab;
use indexmap::IndexMap;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

pub const WARNA_KELAS: [&str; 10] = ["#2166ac", "#4daf4a", "#ffd92f", "#fc8d59", "#d7301f", "#7a0177", "#1b1b1b", "#35978f", "#bf812d", "#8073ac"];
pub const WARNA_KATEGORI: [&str; 12] = ["#e8590c", "#2f9e44", "#1971c2", "#c2255c", "#f08c00", "#7048e8", "#0c8599", "#5c940d", "#862e9c", "#495057", "#d6336c", "#364fc7"];

pub fn rgb(h: &str) -> [u8; 3] {
    let v = u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0xcccccc);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}
pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kelas {
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    pub col: String,
}
impl Kelas {
    pub fn label(&self) -> String {
        match (self.lo, self.hi) {
            (None, h) => format!("< {}", h.map_or("null".into(), js::angka)),
            (Some(l), None) => format!("≥ {}", js::angka(l)),
            (Some(l), Some(h)) => format!("{} – {}", js::angka(l), js::angka(h)),
        }
    }
    pub fn memuat(&self, v: f64) -> bool {
        self.lo.is_none_or(|l| v >= l) && self.hi.is_none_or(|h| v < h)
    }
}
fn susun(batas: &[f64]) -> Vec<Kelas> {
    (0..=batas.len()).map(|k| Kelas { lo: (k > 0).then(|| batas[k - 1]), hi: batas.get(k).copied(), col: WARNA_KELAS[k % 10].into() }).collect()
}
/// `bxCls(a)`: kelas milik atribut `a`, atau kuantilnya bila belum pernah diatur
pub fn kelas_atribut(m: &Model, u: &Atur, a: &str) -> Vec<Kelas> {
    u.kelas.get(a).cloned().unwrap_or_else(|| m.num.get(a).map_or(vec![], |v| kuantil(v)))
}
/// `bxCls`: batas = kuantil 50 / 75 / 90 / 97 %, dua angka penting
fn kuantil(a: &[f32]) -> Vec<Kelas> {
    let mut v: Vec<f64> = a.iter().step_by((a.len() / 20000).max(1)).filter(|v| v.is_finite()).map(|&v| v as f64).collect();
    v.sort_by(f64::total_cmp);
    let mut b: Vec<f64> = vec![];
    for p in [0.5, 0.75, 0.9, 0.97] {
        let q = if v.is_empty() { 0.0 } else { js::r_precision(v[(p * (v.len() - 1) as f64).floor() as usize], 2) };
        if !b.contains(&q) {
            b.push(q);
        }
    }
    susun(&b)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Atur {
    pub attr: String,
    pub kelas: IndexMap<String, Vec<Kelas>>,
    pub kat_warna: IndexMap<String, IndexMap<String, String>>,
    pub kat_tampil: IndexMap<String, IndexMap<String, bool>>,
    pub f_attr: String,
    /// `ge` ≥, `lt` <
    pub f_op: String,
    /// teks isian; kosong = tanpa cut-off
    pub f_nilai: String,
    pub op: f64,
    pub sg: f64,
    pub sg_kol: String,
    /// blok yang boleh tampil dan dihitung menurut batas permukaan / hasil reporting; tidak disimpan di project
    pub topeng: Option<std::sync::Arc<Vec<bool>>>,
    lain: Map<String, Value>,
}

fn au(m: &Model) -> Option<&String> {
    m.num.keys().find(|n| n.to_uppercase().starts_with("AU"))
}
fn nama_sg(n: &str) -> bool {
    let l = n.to_lowercase();
    let kata = |s: &str| s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    ["density", "dens", "bd", "bulkdensity", "bulk_density"].contains(&l.as_str())
        || l.strip_prefix("sg").is_some_and(|r| r.bytes().all(|c| c.is_ascii_digit()) || (kata(r) && r.strip_prefix('_').unwrap_or(r).len() <= 4))
}

impl Atur {
    /// `bxDefUI`
    pub fn bawaan(m: &Model) -> Atur {
        let pilihan = au(m).or(m.num.keys().next()).cloned();
        let besar = m.n > 300_000 && pilihan.is_some();
        let sg = m.num.iter().filter(|(n, _)| m.mdl.is_object() && nama_sg(n)).find(|(_, a)| {
            let mut v: Vec<f32> = a.iter().step_by((m.n / 400).max(1)).copied().filter(|v| v.is_finite() && *v > 0.0).collect();
            v.sort_by(f32::total_cmp);
            v.len() >= 5 && (1.2..=5.0).contains(&(v[v.len() / 2] as f64))
        });
        let sg_kol = sg.map_or(String::new(), |s| s.0.clone());
        let lain = json!({"disp": "cube", "max": 40000, "sgAuto": sg_kol, "grad": false, "olMode": "all", "olMin": 2, "olDesc": "ORE", "olSrc": "slab"});
        Atur {
            attr: pilihan.clone().or(m.kat.keys().next().cloned()).unwrap_or_default(),
            kelas: IndexMap::new(),
            kat_warna: IndexMap::new(),
            kat_tampil: IndexMap::new(),
            f_attr: if besar { pilihan.unwrap() } else { String::new() },
            f_op: "ge".into(),
            f_nilai: if besar { "0.01".into() } else { String::new() },
            op: 0.85,
            sg: 2.6,
            sg_kol,
            topeng: None,
            lain: lain.as_object().unwrap().clone(),
        }
    }
    /// Keadaan tersimpan, disesuaikan dengan atribut yang memang ada di model.
    pub fn dari_json(v: &Value, m: &Model) -> Atur {
        let mut u = Atur::bawaan(m);
        let Some(o) = v.as_object() else { return u };
        let teks = |k: &str| o.get(k).and_then(|v| v.as_str().map(Into::into).or(v.as_f64().map(js::angka)));
        let ada = |a: &String| m.num.contains_key(a) || m.kat.contains_key(a);
        if let Some(a) = teks("attr").filter(ada) {
            u.attr = a;
        }
        u.f_attr = teks("fAttr").filter(|a| m.num.contains_key(a)).unwrap_or_default();
        u.sg_kol = teks("sgCol").filter(|a| m.num.contains_key(a)).unwrap_or_default();
        u.f_op = teks("fOp").unwrap_or("ge".into());
        u.f_nilai = teks("fVal").unwrap_or_default();
        u.op = o.get("op").and_then(Value::as_f64).unwrap_or(u.op);
        u.sg = o.get("sg").and_then(Value::as_f64).unwrap_or(u.sg);
        for (a, l) in o.get("cls").and_then(Value::as_object).into_iter().flatten() {
            let l: Vec<Kelas> = l.as_array().into_iter().flatten().map(|c| Kelas { lo: c["lo"].as_f64(), hi: c["hi"].as_f64(), col: c["col"].as_str().unwrap_or("#cccccc").into() }).collect();
            if !l.is_empty() {
                u.kelas.insert(a.clone(), l);
            }
        }
        for (a, l) in o.get("catCol").and_then(Value::as_object).into_iter().flatten() {
            u.kat_warna.insert(a.clone(), l.as_object().into_iter().flatten().filter_map(|(k, c)| Some((k.clone(), c.as_str()?.into()))).collect());
        }
        for (a, l) in o.get("catOn").and_then(Value::as_object).into_iter().flatten() {
            u.kat_tampil.insert(a.clone(), l.as_object().into_iter().flatten().filter_map(|(k, c)| Some((k.clone(), c.as_bool()?))).collect());
        }
        const MILIK: [&str; 10] = ["attr", "cls", "catCol", "catOn", "fAttr", "fOp", "fVal", "op", "sg", "sgCol"];
        for (k, v) in o.iter().filter(|(k, _)| !MILIK.contains(&k.as_str())) {
            u.lain.insert(k.clone(), v.clone());
        }
        u
    }
    pub fn ke_json(&self) -> Value {
        let kelas: Map<String, Value> =
            self.kelas.iter().map(|(a, l)| (a.clone(), l.iter().map(|c| json!({"lo": c.lo.map(js::nilai), "hi": c.hi.map(js::nilai), "col": c.col})).collect())).collect();
        let mut o = self.lain.clone();
        for (k, v) in [
            ("attr", json!(self.attr)),
            ("cls", kelas.into()),
            ("catCol", json!(self.kat_warna)),
            ("catOn", json!(self.kat_tampil)),
            ("fAttr", json!(self.f_attr)),
            ("fOp", json!(self.f_op)),
            ("fVal", json!(self.f_nilai)),
            ("op", js::nilai(self.op)),
            ("sg", js::nilai(self.sg)),
            ("sgCol", json!(self.sg_kol)),
        ] {
            o.insert(k.into(), v);
        }
        Value::Object(o)
    }

    /// Kelas dan warna kategori atribut aktif dibuat bila belum ada. Dipanggil sesudah atribut berganti.
    pub fn siapkan(&mut self, m: &Model) {
        if let Some(k) = m.kat.get(&self.attr) {
            let w = self.kat_warna.entry(self.attr.clone()).or_default();
            for (i, d) in k.kamus.iter().enumerate() {
                w.entry(d.clone()).or_insert_with(|| WARNA_KATEGORI[i % 12].into());
            }
        } else if let Some(a) = m.num.get(&self.attr) {
            self.kelas.entry(self.attr.clone()).or_insert_with(|| kuantil(a));
        }
    }
    pub fn kelas_aktif(&self) -> &[Kelas] {
        self.kelas.get(&self.attr).map_or(&[], Vec::as_slice)
    }
    fn kelas_mut(&mut self) -> &mut Vec<Kelas> {
        self.kelas.entry(self.attr.clone()).or_default()
    }
    pub fn setel_batas(&mut self, k: usize, atas: bool, v: f64) {
        let l = self.kelas_mut();
        if atas {
            l[k].hi = Some(v);
            if k + 1 < l.len() {
                l[k + 1].lo = Some(v);
            }
        } else {
            l[k].lo = Some(v);
            if k > 0 {
                l[k - 1].hi = Some(v);
            }
        }
    }
    pub fn setel_warna(&mut self, k: usize, c: String) {
        self.kelas_mut()[k].col = c;
    }
    pub fn tambah_kelas(&mut self) {
        let l = self.kelas_mut();
        let Some(a) = l.last_mut() else { return };
        let v = a.lo.map_or(1.0, |x| js::r_precision(x * 2.0, 2));
        a.hi = Some(v);
        let col = WARNA_KELAS[l.len() % 10].into();
        l.push(Kelas { lo: Some(v), hi: None, col });
    }
    pub fn hapus_kelas(&mut self, k: usize) {
        let l = self.kelas_mut();
        if l.len() < 2 {
            return;
        }
        if k == 0 {
            l[1].lo = None;
        } else {
            l[k - 1].hi = l.get(k + 1).and_then(|c| c.lo);
        }
        l.remove(k);
    }
    pub fn kelas_kuantil(&mut self, m: &Model) {
        self.kelas.shift_remove(&self.attr);
        self.siapkan(m);
    }
    /// "0.3, 0.5, 1, 2"; `false` = tidak ada angka
    pub fn kelas_batas(&mut self, t: &str) -> bool {
        let mut b: Vec<f64> = t.split([';', ',', ' ']).map(js::parse_float).filter(|v| v.is_finite()).collect();
        b.sort_by(f64::total_cmp);
        if b.is_empty() {
            return false;
        }
        *self.kelas_mut() = susun(&b);
        true
    }
    pub fn kategori_tampil(&self, d: &str) -> bool {
        self.kat_tampil.get(&self.attr).and_then(|o| o.get(d)).copied().unwrap_or(true)
    }
    pub fn setel_kategori(&mut self, d: &str, on: bool) {
        self.kat_tampil.entry(self.attr.clone()).or_default().insert(d.into(), on);
    }
    pub fn setel_warna_kategori(&mut self, d: &str, c: String) {
        self.kat_warna.entry(self.attr.clone()).or_default().insert(d.into(), c);
    }
    /// label dan warna kelas ke-`k`
    pub fn info(&self, m: &Model, k: usize) -> (String, [u8; 3]) {
        if let Some(c) = m.kat.get(&self.attr) {
            let d = &c.kamus[k];
            let w = self.kat_warna.get(&self.attr).and_then(|w| w.get(d)).map_or(WARNA_KATEGORI[k % 12], String::as_str);
            return (d.clone(), rgb(w));
        }
        self.kelas_aktif().get(k).map_or(("?".into(), [0xcc; 3]), |c| (c.label(), rgb(&c.col)))
    }
    /// Satuan elemen yang diubah pengguna
    pub fn satuan(&self) -> SatuanPengguna {
        self.lain.get("rptU").and_then(Value::as_object).into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.into()))).collect()
    }
    pub fn setel_satuan(&mut self, a: &str, s: &str) {
        let o = self.lain.entry("rptU").or_insert_with(|| serde_json::json!({}));
        if !o.is_object() {
            *o = serde_json::json!({});
        }
        o[a] = s.into();
    }
    /// `elSel`: elemen laporan tercentang; milik model lain tanpa satu pun kolom yang cocok kembali ke bawaan
    pub fn centang(&self, m: &Model) -> Vec<String> {
        let ada = self.lain.get("rptEl").and_then(Value::as_array).map(|l| l.iter().filter_map(|a| a.as_str().map(Into::into)).collect::<Vec<String>>());
        let c = elemen::calon(m, &self.sg_kol);
        let sama = self.lain.get("rptElM").is_some_and(|n| *n == m.nama);
        ada.filter(|l| sama || l.iter().any(|a| c.contains(&a.as_str()))).unwrap_or_else(|| elemen::bawaan(m, &self.sg_kol, self.utama(m)))
    }
    /// `lyGradeAttr`: atribut kadar untuk tonase dig block
    pub fn utama<'a>(&self, m: &'a Model) -> &'a str {
        let ada = |a: &str| m.num.get_key_value(a).map(|x| x.0);
        let pilihan = self.lain.get("lay").and_then(|l| l["gAttr"].as_str()).and_then(ada);
        pilihan.or_else(|| ada(&self.attr)).or_else(|| au(m)).or(m.num.keys().next()).map_or("", String::as_str)
    }
    /// `bxStatPrim`: atribut kadar untuk ringkasan per kelas
    pub fn utama_stat(&self, m: &Model) -> String {
        if !m.kat.contains_key(&self.attr) { self.attr.clone() } else { m.num.get_key_value(&self.f_attr).map(|x| x.0).or_else(|| au(m)).cloned().unwrap_or_default() }
    }
    /// SG tiap blok (`bxSGv`)
    pub fn sg_blok<'a>(&self, m: &'a Model) -> impl Fn(usize) -> f64 + use<'a> {
        let (a, kosong, tetap) = (m.num.get(&self.sg_kol), self.sg_kosong(m), self.sg);
        move |i| match a {
            Some(a) => Some(a[i] as f64).filter(|s| s.is_finite() && *s > 0.0).unwrap_or(kosong),
            None => tetap,
        }
    }
    /// `bxPass`: lolos cut-off dan kategorinya tampil
    pub fn lolos<'a>(&self, m: &'a Model) -> impl Fn(usize) -> bool + use<'a> {
        let ambang = js::number(&self.f_nilai);
        let saring = m.num.get(&self.f_attr).filter(|_| !self.f_nilai.is_empty() && self.f_op != "none");
        let (lt, ge) = (self.f_op == "lt", self.f_op == "ge");
        let kat = m.kat.get(&self.attr).map(|c| (c, c.kamus.iter().map(|d| self.kategori_tampil(d)).collect::<Vec<bool>>()));
        let topeng = self.topeng.clone().filter(|t| t.len() == m.n);
        move |i| {
            if topeng.as_ref().is_some_and(|t| !t[i]) {
                return false;
            }
            let v = saring.map(|a| a[i] as f64);
            !v.is_some_and(|v| !v.is_finite() || (ge && !(v >= ambang)) || (lt && !(v < ambang))) && kat.as_ref().is_none_or(|(c, t)| t.get(c.kode[i] as usize).copied().unwrap_or(false))
        }
    }
    /// Setelan yang tidak dimiliki modul ini (`lay`, `rules`, `af`, …)
    pub fn lain(&self) -> &Map<String, Value> {
        &self.lain
    }
    pub fn lain_mut(&mut self) -> &mut Map<String, Value> {
        &mut self.lain
    }
    pub fn setel_centang(&mut self, m: &Model, l: Vec<String>) {
        self.lain.insert("rptEl".into(), json!(l));
        self.lain.insert("rptElM".into(), json!(m.nama));
    }
    /// `sgZero`: `mdl` = nilai bawaan atribut di file .mdl (seperti Surpac), `zero`, `rep` = SG pengganti
    pub fn sg_cara(&self) -> &str {
        self.lain.get("sgZero").and_then(Value::as_str).filter(|c| ["zero", "rep"].contains(c)).unwrap_or("mdl")
    }
    pub fn sg_pengganti(&self) -> f64 {
        let v = self.lain.get("sgRep").and_then(|v| v.as_f64().or_else(|| v.as_str().map(js::parse_float)));
        v.filter(|r| *r > 0.0).unwrap_or(self.sg)
    }
    pub fn setel_sg_cara(&mut self, c: &str) {
        self.lain.insert("sgZero".into(), json!(c));
    }
    pub fn setel_sg_pengganti(&mut self, v: f64) {
        self.lain.insert("sgRep".into(), js::nilai(v));
    }
    /// `subMode`: `` = otomatis, `header`, `berkas`, `isi`
    pub fn sub_cara(&self) -> &str {
        self.lain.get("subMode").and_then(Value::as_str).unwrap_or("")
    }
    pub fn setel_sub_cara(&mut self, c: &str) {
        self.lain.insert("subMode".into(), json!(c));
    }
    /// `subMin`: ukuran sub-blok minimum isian pemakai
    pub fn sub_isian(&self) -> Option<[f64; 3]> {
        let l: Vec<f64> = self.lain.get("subMin")?.as_array()?.iter().map(|v| v.as_f64().or_else(|| v.as_str().map(js::number)).unwrap_or(0.0)).collect();
        <[f64; 3]>::try_from(l).ok().filter(|l| l.iter().all(|v| *v > 0.0 && v.is_finite()))
    }
    pub fn setel_sub_isian(&mut self, s: [f64; 3]) {
        self.lain.insert("subMin".into(), json!(s.map(js::nilai)));
    }
    /// `bxSGeff`: SG blok yang kolom SG-nya ≤ 0 atau kosong
    pub fn sg_kosong(&self, m: &Model) -> f64 {
        match self.sg_cara() {
            "zero" => 0.0,
            "rep" => self.sg_pengganti(),
            _ => {
                let st = m.mdl["st"].as_array().and_then(|l| l.iter().find(|a| a["name"] == self.sg_kol.as_str()));
                st.and_then(|a| a["def"].as_f64()).filter(|d| *d > 0.0).unwrap_or(0.0)
            }
        }
    }
    pub fn n_kelas(&self, m: &Model) -> usize {
        m.kat.get(&self.attr).map_or(self.kelas_aktif().len(), |c| c.kamus.len())
    }
}

/// Indeks Z per 0,25 m: sayatan datar pada model besar tidak memindai semua blok (`bxZix`).
pub struct IndeksZ {
    z0: f64,
    awal: Vec<u32>,
    urut: Vec<u32>,
    maks: f64,
}
const Q: f64 = 0.25;
impl IndeksZ {
    pub fn baru(m: &Model) -> Option<IndeksZ> {
        if m.n < 200_000 {
            return None;
        }
        let bawah = |i: usize| m.z[i] - m.sz[i] as f64 / 2.0;
        let (mut z0, mut z1, mut maks) = (f64::INFINITY, f64::NEG_INFINITY, 0f64);
        for i in 0..m.n {
            z0 = z0.min(bawah(i));
            z1 = z1.max(bawah(i));
            maks = maks.max(m.sz[i] as f64);
        }
        if !(z1 - z0 < 1e6) {
            return None;
        }
        let nb = ((z1 - z0) / Q).ceil() as usize + 1;
        let kotak = |i: usize| ((bawah(i) - z0) / Q) as usize;
        let mut awal = vec![0u32; nb + 1];
        (0..m.n).for_each(|i| awal[kotak(i) + 1] += 1);
        (0..nb).for_each(|b| awal[b + 1] += awal[b]);
        let mut pos = awal.clone();
        let mut urut = vec![0u32; m.n];
        for i in 0..m.n {
            let p = &mut pos[kotak(i)];
            urut[*p as usize] = i as u32;
            *p += 1;
        }
        Some(IndeksZ { z0, awal, urut, maks })
    }
    pub fn calon(&self, lo: f64, hi: f64) -> Vec<u32> {
        let nb = self.awal.len() as f64 - 1.0;
        let b0 = (((lo - self.maks - self.z0) / Q).floor() - 1.0).max(0.0);
        let b1 = (((hi - self.z0) / Q).floor() + 1.0).min(nb - 1.0);
        if b1 < b0 {
            return vec![];
        }
        let mut v = self.urut[self.awal[b0 as usize] as usize..self.awal[b1 as usize + 1] as usize].to_vec();
        v.sort_unstable();
        v
    }
}

/// Blok terpilih beserta kelasnya, urut nomor blok.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pilihan {
    pub idx: Vec<u32>,
    pub kelas: Vec<u32>,
}

/// `bxSel`: lolos cut-off / kategori, menyentuh semua slab, dan masuk salah satu kelas. `u` harus sudah `siapkan`.
pub fn pilih(m: &Model, u: &Atur, zix: Option<&IndeksZ>, off: [f64; 2], k: &[Slab]) -> Pilihan {
    let ambang = js::number(&u.f_nilai);
    let saring = m.num.get(&u.f_attr).filter(|_| !u.f_nilai.is_empty() && u.f_op != "none");
    let (lt, ge) = (u.f_op == "lt", u.f_op == "ge");
    let kat = m.kat.get(&u.attr);
    let tampil: Vec<bool> = kat.map_or(vec![], |c| c.kamus.iter().map(|d| u.kategori_tampil(d)).collect());
    let nilai = m.num.get(&u.attr);
    let kl = u.kelas_aktif();
    // setengah lebar blok terhadap normal slab, dihitung per blok karena ukurannya bisa berbeda
    let w: Vec<[f64; 3]> = k
        .iter()
        .map(|q| match &m.rot {
            Some(r) => [(q.n[0] * r.ex[0] + q.n[1] * r.ex[1]).abs(), (q.n[0] * r.ey[0] + q.n[1] * r.ey[1]).abs(), q.n[2].abs()],
            None => q.n.map(f64::abs),
        })
        .collect();
    let kena = |i: usize| {
        let c = [m.x[i] - off[0], m.y[i] - off[1], m.z[i]];
        k.iter().zip(&w).all(|(q, w)| {
            let d = q.jarak(c);
            let r = (m.sx[i] as f64 * w[0] + m.sy[i] as f64 * w[1] + m.sz[i] as f64 * w[2]) / 2.0;
            !((if q.lo == q.hi { d + r <= q.lo + 1e-9 } else { d + r < q.lo }) || d - r > q.hi)
        })
    };
    let topeng = u.topeng.as_deref().filter(|t| t.len() == m.n);
    let kelas = |i: usize| -> Option<u32> {
        if topeng.is_some_and(|t| !t[i]) {
            return None;
        }
        if let Some(a) = saring {
            let v = a[i] as f64;
            if !v.is_finite() || (ge && !(v >= ambang)) || (lt && !(v < ambang)) {
                return None;
            }
        }
        let c = match kat {
            Some(c) => (c.kode[i] != KOSONG && tampil[c.kode[i] as usize]).then_some(c.kode[i] as u32),
            None => {
                let v = nilai?[i] as f64;
                if v.is_finite() { kl.iter().position(|c| c.memuat(v)).map(|p| p as u32) } else { None }
            }
        };
        c.filter(|_| kena(i))
    };
    let calon = zix.and_then(|z| {
        let q = k.iter().find(|q| q.n[2].abs() > 0.9999)?;
        let (a, b) = (q.c[2] + q.n[2] * q.lo, q.c[2] + q.n[2] * q.hi);
        Some(z.calon(a.min(b) - 1e-6, a.max(b) + 1e-6))
    });
    let mut r = Pilihan::default();
    let mut coba = |i: usize| {
        if let Some(c) = kelas(i) {
            r.idx.push(i as u32);
            r.kelas.push(c);
        }
    };
    match calon {
        Some(c) => c.into_iter().for_each(|i| coba(i as usize)),
        None => (0..m.n).for_each(coba),
    }
    r
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Baris {
    pub kelas: usize,
    pub n: usize,
    pub vol: f64,
    pub ton: f64,
    /// per elemen: Σ kadar × ton, dan ton yang berkadar
    pub el: Vec<[f64; 2]>,
}
impl Baris {
    /// kadar tertimbang ton elemen ke-`k`; NaN = tidak ada blok berkadar
    pub fn kadar(&self, k: usize) -> f64 {
        let [s, w] = self.el[k];
        if w != 0.0 { s / w } else { f64::NAN }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Statistik {
    pub elemen: Vec<String>,
    pub kelas: Vec<Baris>,
    pub total: Baris,
}

/// `bxStats`: volume, tonase, dan kadar tiap elemen laporan per kelas
pub fn statistik(m: &Model, u: &Atur, p: &Pilihan) -> Statistik {
    let utama = u.utama_stat(m);
    let elemen = elemen::daftar(m, &u.sg_kol, &utama, &u.centang(m));
    let kadar: Vec<&Vec<f32>> = elemen.iter().map(|e| &m.num[e]).collect();
    let sg = u.sg_blok(m);
    let mut b = vec![Baris { el: vec![[0.0; 2]; elemen.len()], ..Default::default() }; u.n_kelas(m)];
    for (&i, &k) in p.idx.iter().zip(&p.kelas) {
        let i = i as usize;
        let v = m.volume(i);
        let t = v * sg(i);
        let r = &mut b[k as usize];
        r.n += 1;
        r.vol += v;
        r.ton += t;
        for (e, a) in r.el.iter_mut().zip(&kadar) {
            let g = a[i] as f64;
            if g.is_finite() {
                e[0] += g * t;
                e[1] += t;
            }
        }
    }
    b.iter_mut().enumerate().for_each(|(k, r)| r.kelas = k);
    b.retain(|r| r.n > 0);
    jumlah(elemen, b)
}
/// Total ringkasan kelas.
pub fn jumlah(elemen: Vec<String>, b: Vec<Baris>) -> Statistik {
    // total dijumlah dari kadar kelas × tonnya, seperti `elAgg`
    let mut t = Baris { el: vec![[0.0; 2]; elemen.len()], ..Default::default() };
    for r in &b {
        t.n += r.n;
        t.vol += r.vol;
        t.ton += r.ton;
        for k in 0..elemen.len() {
            let (g, w) = (r.kadar(k), r.el[k][1]);
            if g.is_finite() && w > 0.0 {
                t.el[k][0] += g * w;
                t.el[k][1] += w;
            }
        }
    }
    Statistik { elemen, kelas: b, total: t }
}

/// Satu kubus untuk layar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kubus {
    pub p: [f64; 3],
    pub u: [f64; 3],
    pub kelas: u32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Sederhana {
    pub sel: [f64; 3],
    pub tampil: usize,
    pub asli: usize,
}

/// Kubus yang digambar di 3D. Bila blok melebihi `batas`, blok digabung ke sel yang lebih besar, berwarna kelas dengan volume
/// terbanyak; statistik tetap memakai blok asli. Pada model terotasi posisinya di kerangka model terhadap (ext[0], ext[2]).
pub fn kubus(m: &Model, p: &Pilihan, batas: usize) -> (Vec<Kubus>, Option<Sederhana>) {
    let titik = |i: usize| match &m.rot {
        Some(r) => {
            let (dx, dy) = (m.x[i] - m.ext[0], m.y[i] - m.ext[2]);
            [dx * r.ex[0] + dy * r.ex[1], dx * r.ey[0] + dy * r.ey[1], m.z[i]]
        }
        None => [m.x[i], m.y[i], m.z[i]],
    };
    let sisi = |i: usize| [m.sx[i] as f64, m.sy[i] as f64, m.sz[i] as f64];
    let n = p.idx.len();
    if n <= batas {
        return (p.idx.iter().zip(&p.kelas).map(|(&i, &kelas)| Kubus { p: titik(i as usize), u: sisi(i as usize), kelas }).collect(), None);
    }
    let asal = match m.rot {
        // batas kerangka model = nilai terkecil semua blok, bukan hanya yang terpilih
        Some(_) => (0..m.n).fold([1e18, 1e18, m.ext[4]], |a, i| {
            let t = titik(i);
            [f64::min(a[0], t[0]), f64::min(a[1], t[1]), a[2]]
        }),
        None => [m.ext[0], m.ext[2], m.ext[4]],
    };
    let st = (n / 20000).max(1);
    let (mut mx, mut vol) = ([0f64; 3], 0f64);
    for &i in p.idx.iter().step_by(st) {
        let s = sisi(i as usize);
        (0..3).for_each(|k| mx[k] = mx[k].max(s[k]));
        vol += s[0] * s[1] * s[2];
    }
    vol *= n as f64 / n.div_ceil(st) as f64;
    mx = mx.map(|v| if v > 0.0 { v } else { 1.0 });
    let mut f = 1.0;
    while f < 4096.0 && vol / (mx[0] * mx[1] * mx[2] * f * f * f) > batas as f64 {
        f *= 2.0;
    }
    let nk = p.kelas.iter().max().map_or(0, |k| *k as usize + 1);
    for _ in 0..14 {
        let u = mx.map(|v| v * f);
        let mut sel: IndexMap<[i32; 3], HashMap<u32, f64>> = IndexMap::new();
        let mut lebih = false;
        for (&i, &k) in p.idx.iter().zip(&p.kelas) {
            let t = titik(i as usize);
            let s: [i32; 3] = std::array::from_fn(|q| ((t[q] - asal[q]) / u[q]).floor() as i32);
            if sel.len() >= batas && !sel.contains_key(&s) {
                lebih = true;
                break;
            }
            *sel.entry(s).or_default().entry(k).or_default() += m.volume(i as usize);
        }
        if !lebih {
            let r: Vec<Kubus> = sel
                .iter()
                .map(|(s, w)| {
                    let mut terbaik = (0, -1.0);
                    for k in 0..nk as u32 {
                        if let Some(&v) = w.get(&k).filter(|v| **v > terbaik.1) {
                            terbaik = (k, v);
                        }
                    }
                    Kubus { p: std::array::from_fn(|q| asal[q] + (s[q] as f64 + 0.5) * u[q]), u, kelas: terbaik.0 }
                })
                .collect();
            let tampil = r.len();
            return (r, Some(Sederhana { sel: u, tampil, asli: n }));
        }
        f *= 2.0;
    }
    (vec![], Some(Sederhana { sel: mx.map(|v| v * f), tampil: 0, asli: n }))
}
