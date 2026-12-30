//! Model as-mined: poligon yang sudah digali, sampel channel / bor grade control, titik pick-up lantai & atap, dan setelannya.
//! Di project letaknya sama dengan HTML: `bx.ui.am` (setelan), `bx.ui.am.reg` (register), `bx.ui.amData` (data).
//! Hasil hitungan per flitch tidak ikut disimpan, hanya ringkasan per poligon (`st`).
pub mod atap;
pub mod blok3d;
pub mod cetak;
pub mod hitung;
pub mod impor;
pub mod kunci;
pub mod periode;
pub mod register;
pub mod sampel;

use crate::js;
use crate::model::Model;
use crate::pilih::Atur;
use crate::poligon::{P2, batas, luas};
use crate::setelan::angka;
use crate::tin::js_hypot;
use indexmap::IndexMap;
use sampel::Set;
use serde_json::{Map, Value, json};

pub(crate) fn teks(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(v) => v.as_f64().map_or(String::new(), js::angka),
        None => String::new(),
    }
}
/// `''` untuk isian kosong
fn isian(v: Option<f64>) -> Value {
    v.map_or(json!(""), js::nilai)
}
fn nan(v: Option<&Value>) -> f64 {
    angka(v).unwrap_or(f64::NAN)
}

// ---------------------------------------------------------------- setelan
/// Parameter estimasi (`amU`)
#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    /// estimasi ulang penuh; bawaan = memperbarui kadar model GC
    pub penuh: bool,
    pub attr: String,
    pub komposit: f64,
    pub radius: f64,
    pub min: f64,
    pub maks: f64,
    pub c0: f64,
    pub c1: f64,
    pub a: f64,
    pub nd: f64,
    pub top_cut: Option<f64>,
    /// dip negatif = ke bawah
    pub dip_neg: bool,
    pub periode: String,
}
impl Param {
    pub fn dari(v: Option<&Value>, u: &Atur, m: &Model) -> Param {
        let z = Value::Null;
        let v = v.unwrap_or(&z);
        let f = |k: &str, d: f64| match v.get(k) {
            None => d,
            x => nan(x),
        };
        let attr = teks(v.get("attr"));
        let attr = if m.num.contains_key(&attr) { attr } else { Some(u.utama(m)).filter(|a| !a.is_empty()).map(str::to_string).or_else(|| m.num.keys().next().cloned()).unwrap_or_default() };
        Param {
            penuh: v["mode"] == "full",
            attr,
            komposit: f("comp", 1.0),
            radius: f("R", 15.0),
            min: f("minS", 1.0),
            maks: f("maxS", 12.0),
            c0: f("c0", 0.2),
            c1: f("c1", 0.8),
            a: f("a", 15.0),
            nd: f("nd", 2.0),
            top_cut: angka(v.get("tc")),
            dip_neg: v.get("dipNeg").is_none_or(|x| x != false),
            periode: teks(v.get("period")),
        }
    }
    fn catat(&self, o: &mut Map<String, Value>) {
        o.insert("mode".into(), json!(if self.penuh { "full" } else { "upd" }));
        o.insert("attr".into(), json!(self.attr));
        for (k, v) in [("comp", self.komposit), ("R", self.radius), ("minS", self.min), ("maxS", self.maks), ("c0", self.c0), ("c1", self.c1), ("a", self.a), ("nd", self.nd)] {
            o.insert(k.into(), js::nilai(v));
        }
        o.insert("tc".into(), isian(self.top_cut));
        o.insert("dipNeg".into(), json!(self.dip_neg));
        o.insert("period".into(), json!(self.periode));
    }
}

/// Akhiran oksidasi kode ore: sulfida, transisi, oksida
pub const OKSIDASI: [&str; 3] = ["SF", "TR", "OX"];
/// akhiran oksidasi di ujung kode ore; kosong bila tidak ada
fn akhiran(ore: &str) -> &'static str {
    let besar = ore.to_uppercase();
    OKSIDASI.into_iter().find(|a| besar.ends_with(a)).unwrap_or("")
}
/// Kelas kadar as-mined (`cls`): kode, batas, nomor string, warna
#[derive(Debug, Clone, PartialEq)]
pub struct Kelas {
    pub kode: String,
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    pub no: i64,
    pub warna: String,
    /// syarat tambahan dari rumus block model, mis. PO hanya bila `sxs > 0.6`
    pub syarat: Option<Syarat>,
}
/// nilai block model disimpan 32 bit: 0,8 terbaca 0,80000001
const TOL: f64 = 1e-6;
/// atribut, pembanding, batas
pub type Syarat = (String, String, f64);
impl Kelas {
    fn dari(v: &Value) -> Kelas {
        Kelas { kode: teks(v.get("m")), lo: angka(v.get("lo")), hi: angka(v.get("hi")), no: angka(v.get("n")).unwrap_or(1.0) as i64, warna: teks(v.get("c")), syarat: v["sy"].as_array().filter(|a| a.len() == 3).map(|a| (teks(a.first()), teks(a.get(1)), nan(a.get(2)))) }
    }
    fn ke(&self) -> Value {
        let mut o = json!({"m": self.kode, "lo": isian(self.lo), "hi": isian(self.hi), "n": self.no, "c": self.warna});
        if let Some((a, p, v)) = &self.syarat {
            o["sy"] = json!([a, p, v]);
        }
        o
    }
    fn terpenuhi(&self, rata: &IndexMap<String, f64>) -> bool {
        self.syarat.as_ref().is_none_or(|(a, p, b)| rata.get(a).is_some_and(|v| match p.as_str() {
            ">" => *v > b + TOL,
            ">=" => *v >= b - TOL,
            "<" => *v < b - TOL,
            _ => *v <= b + TOL,
        }))
    }
}
/// Aturan tujuan (`dst`): pola kode ore (`*` = apa saja), kode tujuan, lokasi, jenis lokasi
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tujuan {
    pub pola: String,
    pub kode: String,
    pub lokasi: String,
    pub jenis: String,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Atap {
    /// RL atas flitch apa adanya
    Flitch,
    /// satu elevasi per poligon
    Rata,
    /// permukaan titik pick-up
    PickUp,
    /// permukaan yang sudah dimuat di menu Model
    Dtm,
}
impl Atap {
    pub const SEMUA: [(Atap, &str, &str); 4] = [
        (Atap::PickUp, "pickup", "Permukaan pick-up (TIN, Surpac)"),
        (Atap::Rata, "flat", "Rata per poligon (satu elevasi)"),
        (Atap::Flitch, "flitch", "RL atas flitch (nominal, lama)"),
        (Atap::Dtm, "dtm", "Atap dari permukaan / DTM (menu Model)"),
    ];
    pub fn kode(self) -> &'static str {
        Atap::SEMUA.iter().find(|a| a.0 == self).unwrap().1
    }
}

/// Setelan register, lantai, dan atap (`amR`)
#[derive(Debug, Clone, PartialEq)]
pub struct Register {
    pub pit: String,
    pub tanggal: String,
    pub shift: String,
    pub blok: String,
    pub templat: String,
    pub otomatis: bool,
    /// pemisah CSV titik koma dan desimal koma
    pub sep_id: bool,
    pub ly_pit: bool,
    pub ly_topo: bool,
    pub ly_blok: bool,
    pub kelas: Vec<Kelas>,
    pub waste: Kelas,
    pub batas_sulfida: f64,
    /// di atas batas ini sampai `batas_sulfida` = transisi; `None` = project versi lama yang belum disesuaikan
    pub batas_transisi: Option<f64>,
    pub tujuan: Vec<Tujuan>,
    pub sulfida: String,
    pub ag: String,
    pub sumber_kelas: String,
    /// kelas sudah pernah dicocokkan dengan aturan block model
    pub kelas_cek: i64,
    // ---- lantai
    pub lantai_pickup: bool,
    /// `true` = flitch boundary impor menurut elevasinya
    pub flitch_dari_z: bool,
    pub fl_bawah: Option<f64>,
    pub fl_atas: Option<f64>,
    pub fl_jarak: Option<f64>,
    pub fl_kode: String,
    // ---- atap
    pub atap: Atap,
    pub rf_atas: Option<f64>,
    pub rf_bawah: Option<f64>,
    pub rf_jarak: Option<f64>,
    pub rf_kode: String,
    pub rf_rerata: bool,
    pub rf_model: String,
    /// warna nomor string di luar tabel kelas (`snc`)
    pub warna_nomor: IndexMap<i64, String>,
    // ---- kirim ke Excel
    pub xl_perbarui: bool,
    pub xl_berkas: String,
    pub xl_sheet: String,
    /// layout memuat semua flitch
    pub ly_semua: bool,
    lain: Map<String, Value>,
}
fn kelas_bawaan() -> Vec<Kelas> {
    [("MO", 0.3, Some(0.5), 13, "#ffd43b"), ("LG", 0.5, Some(1.0), 14, "#4caf50"), ("HG", 1.0, None, 17, "#ff1a1a")]
        .map(|(k, lo, hi, no, w)| Kelas { kode: k.into(), lo: Some(lo), hi, no, warna: w.into(), syarat: None })
        .into()
}
fn tujuan_bawaan() -> Vec<Tujuan> {
    [("HG*", "ROM", "ROM Pad", "ROM Bin"), ("LGSF", "SPL", "Stockpile LG", "Stockpile"), ("MOSF", "SPL", "Stockpile LG", "Stockpile"), ("WS*", "WD", "Waste Dump", "Dump"), ("*OX", "SPO", "Stockpile Oksida", "Stockpile")]
        .map(|(p, k, l, j)| Tujuan { pola: p.into(), kode: k.into(), lokasi: l.into(), jenis: j.into() })
        .into()
}
const KUNCI_REG: [&str; 39] = [
    "pit", "date", "shift", "block", "tpl", "auto", "sep", "lyPit", "lyTopo", "lyBlk", "cls", "ws", "sxsThr", "sxsLo", "oks", "dst", "sxs", "ag", "clsSrc", "clsCek", "floor", "roof", "bndZ", "sdef", "flDn", "flUp", "flBuf", "flCode", "rfUp", "rfDn", "rfBuf",
    "rfCode", "rfStat", "rfModel", "snc", "xlMode", "xlPath", "xlSheet", "lyAll",
];
impl Register {
    /// `ada_poligon` = project sudah punya poligon as-mined: yang belum pernah menyimpan pilihan lantai / atap tetap memakai rumus lama
    pub fn dari(v: Option<&Value>, m: &Model, sulfida_dig: &str, ada_poligon: bool, hari: &str) -> Register {
        let z = Value::Null;
        let v = v.unwrap_or(&z);
        let t = |k: &str, d: &str| v.get(k).map_or(d.to_string(), |x| teks(Some(x)));
        let ya = |k: &str, d: bool| v.get(k).map_or(d, |x| x == true);
        let lama = v.get("sdef").is_none() && ada_poligon;
        let pilih = |k: &str, l: &str, b: &str| t(k, if v.get("sdef").is_some() || lama { l } else { b });
        let kolom = |re: &str| {
            let re = regex::Regex::new(re).unwrap();
            m.num.keys().find(|a| re.is_match(a)).cloned().unwrap_or_default()
        };
        Register {
            pit: t("pit", ""),
            tanggal: t("date", hari),
            shift: t("shift", "DS"),
            blok: t("block", ""),
            templat: t("tpl", "{PIT}_{RL}_{BLOCK}_{DDMM}{SHIFT}_{ORE}_{DEST}"),
            otomatis: ya("auto", true),
            sep_id: t("sep", "id") == "id",
            ly_pit: ya("lyPit", false),
            ly_topo: ya("lyTopo", false),
            ly_blok: ya("lyBlk", true),
            kelas: v["cls"].as_array().map_or_else(kelas_bawaan, |l| l.iter().map(Kelas::dari).collect()),
            waste: v.get("ws").map_or(Kelas { kode: "WS".into(), lo: None, hi: None, no: 1, warna: "#9aa3ad".into(), syarat: None }, Kelas::dari),
            batas_sulfida: angka(v.get("sxsThr")).filter(|x| *x != 0.0).unwrap_or(0.8),
            batas_transisi: angka(v.get("sxsLo")),
            tujuan: v["dst"].as_array().map_or_else(tujuan_bawaan, |l| l.iter().map(|q| Tujuan { pola: teks(q.get("o")), kode: teks(q.get("d")), lokasi: teks(q.get("l")), jenis: teks(q.get("j")) }).collect()),
            sulfida: v.get("sxs").map_or_else(|| if let Some(k) = impor::kolom_oksidasi(m) { k } else if sulfida_dig.is_empty() { kolom("(?i)^s(x|ulph?|ulf)?s$|^sxs|^s_?ox|^stot$|^s$") } else { sulfida_dig.into() }, |x| teks(Some(x))),
            ag: v.get("ag").map_or_else(|| kolom("(?i)^ag"), |x| teks(Some(x))),
            sumber_kelas: t("clsSrc", ""),
            kelas_cek: angka(v.get("clsCek")).unwrap_or(0.0) as i64,
            lantai_pickup: pilih("floor", "flitch", "pickup") == "pickup",
            flitch_dari_z: pilih("bndZ", "active", "auto") == "auto",
            fl_bawah: angka(v.get("flDn")),
            fl_atas: angka(v.get("flUp")),
            fl_jarak: angka(v.get("flBuf")),
            fl_kode: t("flCode", "").trim().into(),
            atap: Atap::SEMUA.iter().find(|a| a.1 == pilih("roof", "flitch", "pickup")).map_or(Atap::Flitch, |a| a.0),
            rf_atas: angka(v.get("rfUp")),
            rf_bawah: angka(v.get("rfDn")),
            rf_jarak: angka(v.get("rfBuf")),
            rf_kode: t("rfCode", "").trim().into(),
            rf_rerata: t("rfStat", "") == "mean",
            rf_model: t("rfModel", ""),
            warna_nomor: v["snc"].as_object().into_iter().flatten().filter_map(|(k, c)| Some((k.parse().ok()?, teks(Some(c))))).collect(),
            xl_perbarui: t("xlMode", "") == "update",
            xl_berkas: t("xlPath", ""),
            xl_sheet: t("xlSheet", ""),
            ly_semua: v["lyAll"] == true,
            lain: v.as_object().into_iter().flatten().filter(|(k, _)| !KUNCI_REG.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect(),
        }
    }
    pub fn ke(&self) -> Value {
        let mut o = self.lain.clone();
        let mut p = |k: &str, v: Value| {
            o.insert(k.into(), v);
        };
        for (k, v) in [("pit", &self.pit), ("date", &self.tanggal), ("shift", &self.shift), ("block", &self.blok), ("tpl", &self.templat), ("sxs", &self.sulfida), ("ag", &self.ag)] {
            p(k, json!(v));
        }
        for (k, v) in [("auto", self.otomatis), ("lyPit", self.ly_pit), ("lyTopo", self.ly_topo), ("lyBlk", self.ly_blok)] {
            p(k, json!(v));
        }
        p("sep", json!(if self.sep_id { "id" } else { "en" }));
        p("cls", self.kelas.iter().map(Kelas::ke).collect());
        p("ws", json!({"m": self.waste.kode, "n": self.waste.no, "c": self.waste.warna}));
        p("sxsThr", js::nilai(self.batas_sulfida));
        if let Some(b) = self.batas_transisi {
            p("sxsLo", js::nilai(b));
            p("oks", json!(1));
        }
        p("dst", self.tujuan.iter().map(|q| json!({"o": q.pola, "d": q.kode, "l": q.lokasi, "j": q.jenis})).collect());
        p("sdef", json!("surpac"));
        p("floor", json!(if self.lantai_pickup { "pickup" } else { "flitch" }));
        p("bndZ", json!(if self.flitch_dari_z { "auto" } else { "active" }));
        p("roof", json!(self.atap.kode()));
        for (k, v) in [("flDn", self.fl_bawah), ("flUp", self.fl_atas), ("flBuf", self.fl_jarak), ("rfUp", self.rf_atas), ("rfDn", self.rf_bawah), ("rfBuf", self.rf_jarak)] {
            if v.is_some() {
                p(k, isian(v));
            }
        }
        for (k, v) in [("flCode", &self.fl_kode), ("rfCode", &self.rf_kode), ("rfModel", &self.rf_model), ("clsSrc", &self.sumber_kelas)] {
            if !v.is_empty() {
                p(k, json!(v));
            }
        }
        if self.rf_rerata {
            p("rfStat", json!("mean"));
        }
        if self.kelas_cek > 0 {
            p("clsCek", json!(self.kelas_cek));
        }
        if !self.warna_nomor.is_empty() {
            p("snc", Value::Object(self.warna_nomor.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()));
        }
        if self.xl_perbarui {
            p("xlMode", json!("update"));
        }
        for (k, v) in [("xlPath", &self.xl_berkas), ("xlSheet", &self.xl_sheet)] {
            if !v.is_empty() {
                p(k, json!(v));
            }
        }
        if self.ly_semua {
            p("lyAll", json!(true));
        }
        Value::Object(o)
    }
    /// `amCls`: kelas dengan batas bawah tertinggi yang memuat `v`. `rata` = rata-rata atribut syarat (`Stat::syarat`)
    pub fn kelas_untuk(&self, v: f64, rata: &IndexMap<String, f64>) -> Option<&Kelas> {
        let mut r: Option<&Kelas> = None;
        for q in &self.kelas {
            let Some(lo) = q.lo else { continue };
            if v >= lo && q.hi.is_none_or(|h| v < h) && q.terpenuhi(rata) && r.is_none_or(|b| lo > b.lo.unwrap()) {
                r = Some(q);
            }
        }
        r
    }
    /// Kode ore otomatis: kelas + OX / TR / SF
    pub fn kode_otomatis(&self, s: Option<&Stat>) -> String {
        let Some(s) = s else { return "??".into() };
        let (g, sx) = if s.n > 0 { (s.ga, s.sx) } else { (f64::NAN, f64::NAN) };
        let ox = if !sx.is_finite() {
            ""
        } else if sx > self.batas_sulfida + TOL {
            "SF"
        } else if self.batas_transisi.is_some_and(|b| sx >= b - TOL) {
            "TR"
        } else {
            "OX"
        };
        let c = if g.is_finite() { self.kelas_untuk(g, &s.syarat) } else { None };
        format!("{}{ox}", c.map_or(&self.waste.kode, |c| &c.kode))
    }
    /// Kode ore satu poligon (isian pemakai didahulukan), akhiran oksidasinya, dan tujuannya
    pub fn kode_ore(&self, x: &Poligon) -> (String, &'static str, Option<Tujuan>) {
        let ore = if x.ore.trim().is_empty() { self.kode_otomatis(x.st.as_ref()) } else { x.ore.trim().to_string() };
        let akhir = akhiran(&ore);
        let t = if !x.tujuan.is_empty() {
            Some(self.tujuan.iter().find(|t| t.kode == x.tujuan).cloned().unwrap_or_else(|| Tujuan { kode: x.tujuan.clone(), lokasi: x.tujuan.clone(), ..Default::default() }))
        } else {
            x.st.as_ref().and_then(|_| self.tujuan_untuk(&ore)).cloned()
        };
        (ore, akhir, t)
    }
    /// `amClsByM`
    pub fn kelas_kode(&self, k: &str) -> Option<&Kelas> {
        let k = k.to_uppercase();
        self.kelas.iter().find(|q| q.kode.to_uppercase() == k).or_else(|| (self.waste.kode.to_uppercase() == k).then_some(&self.waste))
    }
    /// `amDst`
    pub fn tujuan_untuk(&self, ore: &str) -> Option<&Tujuan> {
        self.tujuan.iter().find(|t| !t.pola.is_empty() && cocok(&t.pola, ore))
    }
}
/// `amPat`: `*` = apa saja
fn cocok(pola: &str, s: &str) -> bool {
    let (pola, s) = (pola.to_uppercase(), s.to_uppercase());
    let mut l: Vec<&str> = pola.split('*').collect();
    let akhir = l.pop().unwrap();
    if l.is_empty() {
        return s == akhir;
    }
    let mut sisa = s.as_str();
    for (i, p) in l.into_iter().enumerate() {
        match sisa.find(p) {
            Some(k) if i > 0 || k == 0 => sisa = &sisa[k + p.len()..],
            _ => return false,
        }
    }
    sisa.ends_with(akhir)
}

#[test]
fn pola_tujuan() {
    for (p, s, ya) in [("HG*", "HGSF", true), ("HG*", "LHGSF", false), ("*OX", "LGOX", true), ("*OX", "OXSF", false), ("lgsf", "LGSF", true), ("LGSF", "LGSFX", false), ("H*S*F", "HGSOF", true), ("*", "", true), ("AB*BA", "ABA", false), ("", "", true)] {
        assert_eq!(cocok(p, s), ya, "{p} {s}");
    }
}

// ---------------------------------------------------------------- poligon
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatZ {
    pub n: usize,
    pub min: f64,
    pub maks: f64,
    pub med: f64,
}
pub(crate) fn median(z: &[f64]) -> f64 {
    let n = z.len();
    if n % 2 == 1 { z[(n - 1) / 2] } else { (z[n / 2 - 1] + z[n / 2]) / 2.0 }
}
impl StatZ {
    /// `amZStat`
    pub fn dari(p: &[[f64; 3]]) -> Option<StatZ> {
        let mut z: Vec<f64> = p.iter().filter(|q| q[2].is_finite() && !(q[2] == 0.0 && q[0] == 0.0)).map(|q| q[2]).collect();
        if z.is_empty() {
            return None;
        }
        z.sort_by(f64::total_cmp);
        Some(StatZ { n: z.len(), min: z[0], maks: z[z.len() - 1], med: median(&z) })
    }
}
/// Lantai yang dipakai hitungan; `None` di `med` = titik kurang dari 3, lantai = RL bawah nominal
#[derive(Debug, Clone, PartialEq)]
pub struct Lantai {
    pub n: usize,
    pub med: Option<[f64; 3]>,
}
/// Hasil hitungan satu poligon (`x.st`)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stat {
    pub lantai: Option<Lantai>,
    pub elemen: Vec<String>,
    pub el: IndexMap<String, f64>,
    pub elw: IndexMap<String, f64>,
    pub n: usize,
    pub ne: usize,
    pub v: f64,
    pub t: f64,
    pub tu: f64,
    pub surpac: bool,
    /// setelan SG, lantai, dan atap saat dihitung; berbeda dari sekarang = hasil kedaluwarsa
    pub kunci: String,
    pub sg: f64,
    pub ga: f64,
    pub go: f64,
    pub ag: f64,
    pub sx: f64,
    /// rata-rata atribut yang menjadi syarat kelas
    pub syarat: IndexMap<String, f64>,
    pub attr: String,
    pub attr_ag: String,
    pub attr_sx: String,
    pub penuh: bool,
    pub waktu: String,
}
impl Stat {
    fn dari(v: &Value) -> Option<Stat> {
        v.is_object().then(|| {
            let f = |k: &str| nan(v.get(k));
            let peta = |k: &str| v[k].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), nan(Some(v)))).collect();
            let fl = &v["fl"];
            Stat {
                lantai: fl.is_object().then(|| Lantai { n: nan(fl.get("n")).max(0.0) as usize, med: (fl.get("none").is_none()).then(|| ["med", "min", "max"].map(|k| nan(fl.get(k)))) }),
                elemen: v["elA"].as_array().into_iter().flatten().map(|a| teks(Some(a))).collect(),
                el: peta("el"),
                elw: peta("elw"),
                n: f("n").max(0.0) as usize,
                ne: f("ne").max(0.0) as usize,
                v: f("v"),
                t: f("t"),
                tu: f("tu"),
                surpac: v["cm"] == "surpac",
                kunci: teks(v.get("key")),
                sg: f("sgM"),
                ga: f("gA"),
                go: f("gO"),
                ag: f("ag"),
                sx: f("sx"),
                syarat: peta("sy"),
                attr: teks(v.get("attr")),
                attr_ag: teks(v.get("agA")),
                attr_sx: teks(v.get("sxA")),
                penuh: v["mode"] == "full",
                waktu: teks(v.get("at")),
            }
        })
    }
    pub fn ke(&self) -> Value {
        let peta = |m: &IndexMap<String, f64>| Value::Object(m.iter().map(|(k, v)| (k.clone(), js::nilai(*v))).collect());
        let fl = self.lantai.as_ref().map_or(Value::Null, |l| match l.med {
            Some([med, a, b]) => json!({"n": l.n, "med": med, "min": a, "max": b}),
            None => json!({"n": l.n, "none": 1}),
        });
        let mut o = json!({"fl": fl, "el": peta(&self.el), "elw": peta(&self.elw), "elA": self.elemen, "n": self.n, "ne": self.ne});
        for (k, v) in [("v", self.v), ("t", self.t), ("tu", self.tu)] {
            o[k] = js::nilai(v);
        }
        o["cm"] = json!(if self.surpac { "surpac" } else { "clip" });
        o["key"] = json!(self.kunci);
        for (k, v) in [("sgM", self.sg), ("gA", self.ga), ("gO", self.go), ("ag", self.ag), ("sx", self.sx)] {
            o[k] = js::nilai(v);
        }
        if !self.syarat.is_empty() {
            o["sy"] = peta(&self.syarat);
        }
        for (k, v) in [("attr", &self.attr), ("agA", &self.attr_ag), ("sxA", &self.attr_sx)] {
            o[k] = json!(v);
        }
        o["mode"] = json!(if self.penuh { "full" } else { "upd" });
        o["at"] = json!(self.waktu);
        o
    }
}

/// Satu poligon as-mined beserta isian registernya. Titik dalam koordinat lapangan.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Poligon {
    pub id: String,
    pub nama: String,
    pub b: [f64; 2],
    pub zs: Option<StatZ>,
    pub titik: Vec<P2>,
    pub aktif: bool,
    pub pit: String,
    pub blok: String,
    pub tanggal: String,
    pub shift: String,
    pub sumber: String,
    /// kosong = menurut kadar
    pub ore: String,
    pub tujuan: String,
    pub kode: String,
    pub no: Option<i64>,
    pub warna: String,
    /// densitas pengganti
    pub dens: Option<f64>,
    pub ket: String,
    pub cetak: bool,
    pub st: Option<Stat>,
    /// tampalan dengan poligon terkunci yang tidak dikurangkan
    pub tampal: String,
    /// kode, ore, dan tujuan saat poligonnya dikunci
    pub beku: Option<Beku>,
    lain: Map<String, Value>,
}
/// Isian laporan yang dibekukan bersama kuncinya: mengganti templat kode, batas kelas, atau aturan tujuan tidak mengubah yang sudah
/// dilaporkan.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Beku {
    pub kode: String,
    pub ore: String,
    pub tujuan: String,
    pub lokasi: String,
    pub jenis_lokasi: String,
    pub no: i64,
}
impl Beku {
    fn dari(v: &Value) -> Option<Beku> {
        let t = |k: &str| teks(v.get(k));
        let b = Beku { kode: t("code"), ore: t("ore"), tujuan: t("dest"), lokasi: t("lok"), jenis_lokasi: t("jl"), no: angka(v.get("sid")).unwrap_or(0.0) as i64 };
        (!b.kode.is_empty()).then_some(b)
    }
    fn ke(&self) -> Value {
        json!({"code": self.kode, "ore": self.ore, "dest": self.tujuan, "lok": self.lokasi, "jl": self.jenis_lokasi, "sid": self.no})
    }
}
const KUNCI_POL: [&str; 24] =
    ["bk", "id", "name", "top", "bot", "zs", "pts", "on", "pit", "blk", "date", "shift", "src", "ore", "dest", "code", "sid", "col", "dens", "ket", "print", "st", "tampal", "key"];
impl Poligon {
    pub fn dari(v: &Value) -> Option<Poligon> {
        let t = |k: &str| teks(v.get(k));
        let titik: Vec<P2> = v["pts"].as_array()?.iter().filter_map(|q| Some([angka(q.get(0))?, angka(q.get(1))?])).collect();
        let zs = &v["zs"];
        (titik.len() >= 3).then(|| Poligon {
            id: t("id"),
            nama: t("name"),
            b: [nan(v.get("top")), nan(v.get("bot"))],
            zs: zs.is_object().then(|| StatZ { n: nan(zs.get("n")) as usize, min: nan(zs.get("min")), maks: nan(zs.get("max")), med: nan(zs.get("med")) }),
            titik,
            aktif: v["on"] == true,
            pit: t("pit"),
            blok: t("blk"),
            tanggal: t("date"),
            shift: t("shift"),
            sumber: t("src"),
            ore: t("ore"),
            tujuan: t("dest"),
            kode: t("code"),
            no: angka(v.get("sid")).map(|n| n as i64).filter(|n| *n > 0),
            warna: t("col"),
            dens: angka(v.get("dens")).filter(|d| *d > 0.0),
            ket: t("ket"),
            cetak: v["print"] != false,
            st: Stat::dari(&v["st"]),
            tampal: t("tampal"),
            beku: Beku::dari(&v["bk"]),
            lain: v.as_object().unwrap().iter().filter(|(k, _)| !KUNCI_POL.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect(),
        })
    }
    /// Dua desimal, untuk mengenali poligon yang sama
    fn kunci(&self) -> String {
        self.titik.iter().map(|q| format!("{},{}", js::to_fixed(q[0], 2), js::to_fixed(q[1], 2))).collect::<Vec<_>>().join(";")
    }
    pub fn ke(&self) -> Value {
        let mut o = json!({"id": self.id, "name": self.nama, "top": js::nilai(self.b[0]), "bot": js::nilai(self.b[1]),
            "zs": self.zs.map_or(Value::Null, |z| json!({"n": z.n, "min": z.min, "max": z.maks, "med": z.med})), "pts": self.titik, "key": self.kunci(), "on": self.aktif,
            "pit": self.pit, "blk": self.blok, "date": self.tanggal, "shift": self.shift, "src": self.sumber, "ore": self.ore, "dest": self.tujuan, "code": self.kode,
            "sid": self.no.map_or(json!(""), |n| json!(n)), "dens": isian(self.dens), "ket": self.ket, "print": self.cetak, "st": self.st.as_ref().map_or(Value::Null, Stat::ke)});
        for (k, v) in [("col", &self.warna), ("tampal", &self.tampal)] {
            if !v.is_empty() {
                o[k] = json!(v);
            }
        }
        if let Some(b) = &self.beku {
            o["bk"] = b.ke();
        }
        o.as_object_mut().unwrap().extend(self.lain.clone());
        o
    }
    pub fn di_flitch(&self, b: [f64; 2]) -> bool {
        (self.b[0] - b[0]).abs() < 1e-6 && (self.b[1] - b[1]).abs() < 1e-6
    }
    pub fn luas(&self) -> f64 {
        luas(&self.titik)
    }
    pub fn batas(&self) -> [f64; 4] {
        batas(&self.titik)
    }
    /// `YYYY-MM-DD|DS`
    pub fn hari_shift(&self) -> String {
        format!("{}|{}", self.tanggal, self.shift)
    }
}

/// Titik pick-up survey; Z kosong = NaN
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Titik {
    pub p: [f64; 3],
    pub id: String,
    pub kode: String,
    pub berkas: String,
}
impl Titik {
    pub(crate) fn dari(v: &Value) -> Option<Titik> {
        Some(Titik { p: [angka(v.get("x"))?, angka(v.get("y"))?, nan(v.get("z"))], id: teks(v.get("id")), kode: teks(v.get("c")), berkas: teks(v.get("f")) })
    }
    pub(crate) fn ke(&self) -> Value {
        json!({"x": self.p[0], "y": self.p[1], "z": js::nilai(self.p[2]), "id": self.id, "c": self.kode, "f": self.berkas})
    }
}

/// Kunci satu tanggal-shift: poligon di `ids` sudah dilaporkan dan tidak berubah lagi
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kunci {
    /// ISO
    pub waktu: String,
    pub ids: Vec<String>,
    pub n: usize,
    pub ton: f64,
    pub lewat: String,
}

/// `amData`
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Data {
    pub channel: Set,
    pub bor: Set,
    pub poligon: Vec<Poligon>,
    pub lantai: Vec<Titik>,
    pub atap: Vec<Titik>,
    /// jarak tampil titik pick-up dari flitch
    pub toleransi: Option<f64>,
    pub semua_rl: bool,
    pub label: bool,
    pub tampil_lantai: bool,
    pub tampil_atap: bool,
    pub snap: bool,
    pub kunci: IndexMap<String, Kunci>,
    pub riwayat_kunci: Vec<Value>,
    lain: Map<String, Value>,
}
const KUNCI_DATA: [&str; 12] = ["sets", "bnd", "pts", "ptsR", "pTol", "pAll", "plab", "vF", "vR", "snap", "lock", "lockLog"];
impl Data {
    pub fn dari(v: Option<&Value>) -> Data {
        let z = Value::Null;
        let v = v.unwrap_or(&z);
        let titik = |k: &str| v[k].as_array().into_iter().flatten().filter_map(Titik::dari).collect();
        Data {
            channel: Set::dari(&v["sets"]["ch"]),
            bor: Set::dari(&v["sets"]["gc"]),
            poligon: v["bnd"].as_array().into_iter().flatten().filter_map(Poligon::dari).collect(),
            lantai: titik("pts"),
            atap: titik("ptsR"),
            toleransi: angka(v.get("pTol")),
            semua_rl: v["pAll"] == true,
            label: v["plab"] == true,
            tampil_lantai: v["vF"] != false,
            tampil_atap: v["vR"] != false,
            snap: v["snap"] != false,
            kunci: v["lock"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, q)| (k.clone(), Kunci { waktu: teks(q.get("t")), ids: q["ids"].as_array().into_iter().flatten().map(|x| teks(Some(x))).collect(), n: angka(q.get("n")).unwrap_or(0.0) as usize, ton: angka(q.get("ton")).unwrap_or(0.0), lewat: teks(q.get("via")) }))
                .collect(),
            riwayat_kunci: v["lockLog"].as_array().cloned().unwrap_or_default(),
            lain: v.as_object().into_iter().flatten().filter(|(k, _)| !KUNCI_DATA.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect(),
        }
    }
    pub fn ke(&self) -> Value {
        let mut sets = Map::new();
        for (k, s) in [("ch", &self.channel), ("gc", &self.bor)] {
            if *s != Set::default() {
                sets.insert(k.into(), s.ke());
            }
        }
        let mut o = json!({"sets": sets, "bnd": self.poligon.iter().map(Poligon::ke).collect::<Vec<_>>()});
        for (k, l) in [("pts", &self.lantai), ("ptsR", &self.atap)] {
            if !l.is_empty() {
                o[k] = l.iter().map(Titik::ke).collect();
            }
        }
        if let Some(t) = self.toleransi {
            o["pTol"] = js::nilai(t);
        }
        for (k, v, d) in [("pAll", self.semua_rl, false), ("plab", self.label, false), ("vF", self.tampil_lantai, true), ("vR", self.tampil_atap, true), ("snap", self.snap, true)] {
            if v != d {
                o[k] = json!(v);
            }
        }
        if !self.kunci.is_empty() {
            let q = |k: &Kunci| {
                let mut o = json!({"t": k.waktu, "ids": k.ids, "n": k.n, "ton": js::nilai(k.ton)});
                if !k.lewat.is_empty() {
                    o["via"] = json!(k.lewat);
                }
                o
            };
            o["lock"] = Value::Object(self.kunci.iter().map(|(k, v)| (k.clone(), q(v))).collect());
        }
        if !self.riwayat_kunci.is_empty() {
            o["lockLog"] = json!(self.riwayat_kunci);
        }
        o.as_object_mut().unwrap().extend(self.lain.clone());
        o
    }
    pub fn di_flitch(&self, b: [f64; 2]) -> impl Iterator<Item = &Poligon> {
        self.poligon.iter().filter(move |x| x.di_flitch(b))
    }
    pub fn terkunci(&self, x: &Poligon) -> bool {
        self.kunci.get(&x.hari_shift()).is_some_and(|k| k.ids.contains(&x.id))
    }
    /// Semua flitch yang punya poligon, dari atas ke bawah
    pub fn flitch(&self) -> Vec<[f64; 2]> {
        let mut o: Vec<[f64; 2]> = vec![];
        for x in &self.poligon {
            if !o.iter().any(|b| x.di_flitch(*b)) {
                o.push(x.b);
            }
        }
        o.sort_by(|a, b| b[0].total_cmp(&a[0]).then(b[1].total_cmp(&a[1])));
        o
    }
    /// Titik lantai yang tampil di flitch `b` (`amPtsNear`)
    pub fn lantai_dekat(&self, b: [f64; 2]) -> Vec<&Titik> {
        let t = self.toleransi.unwrap_or(3.0).max(0.0);
        self.lantai.iter().filter(|q| self.semua_rl || !q.p[2].is_finite() || (q.p[2] >= b[1] - t && q.p[2] <= b[0] + t)).collect()
    }
    /// Titik atap milik flitch `b` (`AMN.roofNear`): menurut RL di nama berkasnya, atau menurut elevasinya
    pub fn atap_dekat(&self, b: [f64; 2]) -> Vec<&Titik> {
        let t = self.toleransi.unwrap_or(3.0).max(0.0);
        let mut n = impor::NamaBerkas::default();
        self.atap
            .iter()
            .filter(|q| {
                self.semua_rl
                    || match n.flitch(&q.berkas) {
                        Some(f) => (f[0] - b[0]).abs() < 1e-3 && (f[1] - b[1]).abs() < 1e-3,
                        None => q.p[2].is_finite() && q.p[2] >= b[1] && q.p[2] <= b[0] + t,
                    }
            })
            .collect()
    }
}

/// `amFlitchOfZ`: flitch (kisi sama dengan `b`) yang RL bawahnya terdekat dengan `z`
pub fn flitch_dari_z(z: f64, b: [f64; 2]) -> [f64; 2] {
    let fh = b[0] - b[1];
    if !(fh > 0.0) || !z.is_finite() {
        return b;
    }
    let k = crate::flitch::bulat((b[1] - z) / fh);
    b.map(|v| js::r_fixed(v - k * fh, 4))
}
/// `amDistPoly`: jarak ke garis tepi
pub(crate) fn jarak_tepi(p: &[P2], x: f64, y: f64) -> f64 {
    let mut d = f64::INFINITY;
    for (i, a) in p.iter().enumerate() {
        let b = p[(i + 1) % p.len()];
        let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
        let l = vx * vx + vy * vy;
        let t = if l > 0.0 { ((x - a[0]) * vx + (y - a[1]) * vy) / l } else { 0.0 };
        let t = if t < 0.0 {
            0.0
        } else if t > 1.0 {
            1.0
        } else {
            t
        };
        let (dx, dy) = (a[0] + t * vx - x, a[1] + t * vy - y);
        d = d.min((dx * dx + dy * dy).sqrt());
    }
    d
}

/// Isian yang dibawa berkas pick-up: flitch, tanggal, pit, nama berkas
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bawaan {
    pub b: Option<[f64; 2]>,
    pub tanggal: String,
    pub pit: String,
    pub sumber: String,
}

/// Semua keadaan as-mined satu project, tanpa hasil hitungan per sel.
#[derive(Debug, Clone, PartialEq)]
pub struct AsMined {
    pub par: Param,
    pub reg: Register,
    pub data: Data,
    am_lain: Map<String, Value>,
}
impl AsMined {
    pub fn dari(u: &Atur, m: &Model, sulfida_dig: &str, hari: &str) -> AsMined {
        let am = u.lain().get("am");
        let data = Data::dari(u.lain().get("amData"));
        let par = Param::dari(am, u, m);
        let mut reg = Register::dari(am.and_then(|a| a.get("reg")), m, sulfida_dig, !data.poligon.is_empty(), hari);
        let mut data = data;
        if reg.batas_transisi.is_none() {
            // sekali per project: kode ore yang sudah dilaporkan dibekukan dulu, baru aturannya diperbarui
            let l: Vec<_> = data.poligon.iter().map(|x| (data.terkunci(x) && x.st.is_some()).then(|| reg.kode_ore(x))).collect();
            for (x, k) in data.poligon.iter_mut().zip(l) {
                if let Some((ore, _, t)) = k {
                    (x.ore, x.tujuan) = (ore, t.map_or(x.tujuan.clone(), |t| t.kode));
                }
            }
            reg.batas_transisi = Some(0.6);
            // dulu kolom sulfur dig block yang dipakai, walau rumus OX / SF block model memakai kolom lain
            if let Some(k) = impor::kolom_oksidasi(m)
                && (reg.sulfida == sulfida_dig || reg.sulfida.eq_ignore_ascii_case("sxs"))
            {
                reg.sulfida = k;
            }
            impor::lengkapi_syarat(m, &par.attr, &mut reg);
            impor::lengkapi_tujuan(&mut reg);
        }
        // sekali per project: kelas yang masih persis bawaan aplikasi disamakan dengan aturan block model
        if reg.kelas_cek == 0 {
            reg.kelas_cek = 1;
            if reg.kelas.iter().map(|q| (&q.kode, q.lo, q.hi)).eq(kelas_bawaan().iter().map(|q| (&q.kode, q.lo, q.hi))) {
                impor::pakai_kelas_model(m, &par.attr, &mut reg, &mut data);
            }
        }
        let lain = am.and_then(Value::as_object).into_iter().flatten().filter(|(k, _)| k.as_str() != "reg").map(|(k, v)| (k.clone(), v.clone())).collect();
        AsMined { par, reg, data, am_lain: lain }
    }
    pub fn catat(&self, u: &mut Atur) {
        let mut o = self.am_lain.clone();
        self.par.catat(&mut o);
        o.insert("reg".into(), self.reg.ke());
        u.lain_mut().insert("am".into(), Value::Object(o));
        u.lain_mut().insert("amData".into(), self.data.ke());
    }
    /// `amBndAdd`: poligon baru di flitch `b`, atau flitch menurut nama berkas / elevasinya. Hasil: nomor poligon; `None` = kurang dari 3 titik atau sudah ada.
    pub fn tambah(&mut self, p: &[[f64; 3]], nama: &str, bw: &Bawaan, b: [f64; 2], id: String) -> Option<usize> {
        let zs = StatZ::dari(p);
        let b = match (bw.b.filter(|b| b[0] > b[1]), zs) {
            (Some(b), _) => b,
            (None, Some(z)) if self.reg.flitch_dari_z && !(z.min == 0.0 && z.maks == 0.0) => flitch_dari_z(z.med, b),
            _ => b,
        };
        let mut titik: Vec<P2> = p.iter().map(|q| [q[0], q[1]]).collect();
        let (a, z) = (*titik.first()?, *titik.last()?);
        if titik.len() > 3 && js_hypot(a[0] - z[0], a[1] - z[1]) < 0.05 {
            titik.pop();
        }
        if titik.len() < 3 {
            return None;
        }
        let atau = |v: &str, d: &str| if v.is_empty() { d.to_string() } else { v.to_string() };
        let r = &self.reg;
        let x = Poligon {
            id,
            nama: nama.into(),
            b,
            zs,
            titik,
            aktif: true,
            pit: atau(&bw.pit, &r.pit),
            blok: r.blok.clone(),
            tanggal: atau(&bw.tanggal, &r.tanggal),
            shift: r.shift.clone(),
            sumber: bw.sumber.clone(),
            cetak: true,
            lain: Map::from_iter([("open".to_string(), json!(false))]),
            ..Default::default()
        };
        let k = x.kunci();
        if self.data.poligon.iter().any(|q| q.di_flitch(b) && q.kunci() == k) {
            return None;
        }
        self.data.poligon.push(x);
        Some(self.data.poligon.len() - 1)
    }
}
