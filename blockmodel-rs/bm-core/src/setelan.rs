//! Setelan flitch, dig block, flag, dan tujuan. Di project letaknya sama dengan HTML: di dalam setelan block model (`bx.ui`,
//! `dbU`) dan `bx.ui.lay` (`lyU`). Bidang yang tidak dikenal di sini tidak diubah.
use crate::js;
use crate::model::Model;
use crate::pilih::Atur;
use indexmap::IndexMap;
use serde_json::{Map, Value, json};

/// Angka dari JSON; HTML kadang menyimpannya sebagai teks isian.
pub(crate) fn angka(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::String(s) => Some(js::parse_float(s)),
        v => v.as_f64(),
    }
    .filter(|v| v.is_finite())
}
fn teks(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        v => v.as_f64().map(js::angka),
    }
}
/// `''` untuk isian kosong, seperti HTML
fn isian(v: Option<f64>) -> Value {
    v.map_or(json!(""), js::nilai)
}

/// Satu baris tabel kelas kadar. Tanpa batas bawah = kelas manual: hanya jadi tombol, tidak dipakai dig block otomatis.
#[derive(Debug, Clone, PartialEq)]
pub struct Kelas {
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    /// batas unsur kedua (`Setelan::attr_kelas2`); kosong = tidak dibatasi
    pub lo2: Option<f64>,
    pub hi2: Option<f64>,
    pub no: i64,
    pub warna: String,
    pub bahan: String,
}

/// Aturan flag: komposit poligon melewati batas, atau ≥ 50% tonasenya berkode tertentu.
#[derive(Debug, Clone, PartialEq)]
pub struct Flag {
    pub nama: String,
    pub kategori: bool,
    pub attr: String,
    /// `>` atau `>=`
    pub op: String,
    pub batas: Option<f64>,
    pub kode: String,
    pub aktif: bool,
    /// kosong = belum dipilih, digambar hitam
    pub warna: String,
    /// nomor string garis ganda; kosong = ikut garis asli
    pub no: Option<i64>,
}
impl Flag {
    fn dari(v: &Value) -> Flag {
        Flag {
            nama: teks(v.get("n")).unwrap_or_default(),
            kategori: v["k"] == "cat",
            attr: teks(v.get("a")).unwrap_or_default(),
            op: teks(v.get("op")).filter(|o| o == ">=").unwrap_or(">".into()),
            batas: angka(v.get("c")),
            kode: teks(v.get("codes")).unwrap_or_default(),
            aktif: v["on"] != false,
            warna: teks(v.get("col")).unwrap_or_default(),
            no: angka(v.get("sn")).map(|n| n as i64).filter(|n| *n > 0),
        }
    }
    fn ke(&self) -> Value {
        let mut o = json!({"n": self.nama, "k": if self.kategori { "cat" } else { "num" }, "a": self.attr});
        if self.kategori {
            o["codes"] = json!(self.kode);
        } else {
            o["op"] = json!(self.op);
            o["c"] = self.batas.map_or(Value::Null, js::nilai);
        }
        o["on"] = json!(self.aktif);
        if !self.warna.is_empty() {
            o["col"] = json!(self.warna);
        }
        o["sn"] = self.no.map_or(json!(""), |n| json!(n));
        o
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sempit {
    Perlebar,
    Buang,
    Biarkan,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sulfida {
    Semua,
    Ya,
    Tidak,
}
/// Aturan tujuan: dibaca dari atas, yang cocok pertama dipakai.
#[derive(Debug, Clone, PartialEq)]
pub struct Tujuan {
    pub bahan: String,
    pub flag: Sulfida,
    pub tujuan: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Setelan {
    // ---- flitch (`lay`)
    pub tinggi: f64,
    pub atas: Option<f64>,
    pub bawah: Option<f64>,
    /// `false` = blok dari bidang tengah flitch saja
    pub komposit: bool,
    /// `true` = blok utuh bila titik tengahnya di dalam (cara Surpac); `false` = dipotong tepat di garis
    pub surpac: bool,
    /// atribut kadar pilihan; kosong = otomatis
    pub kadar: String,
    pub lolos_saja: bool,
    pub tanggal: String,
    pub shift: String,
    pub zona: String,
    pub templat: String,
    pub tujuan: String,
    pub aturan: Vec<Tujuan>,
    pub nama: IndexMap<String, String>,
    pub cetak: IndexMap<String, bool>,
    // ---- dig block
    pub lebar: f64,
    pub sempit: Sempit,
    pub isi_lubang: bool,
    pub tutup_celah: bool,
    pub bahan: String,
    pub luas_min: f64,
    pub kelas: Vec<Kelas>,
    /// atribut penentu kelas; kosong = sama dengan atribut kadar
    pub attr_kelas: String,
    /// unsur kedua untuk kelas, mis. Zn; kosong = tidak dipakai. Hanya ada di native.
    pub attr_kelas2: String,
    pub satu_tubuh: bool,
    pub gabung: f64,
    pub waste: bool,
    pub waste_kadar: f64,
    pub waste_sg: Option<f64>,
    pub halus: f64,
    /// tabel nomor & warna lama per bahan (`sn`)
    pub nomor: IndexMap<String, (i64, String)>,
    pub ganda: bool,
    pub geser: f64,
    pub flag: Vec<Flag>,
    /// garis ganda sewarna kelas kadarnya, bukan warna flag
    pub ganda_kadar: bool,
    pub snap: bool,
    pub keterangan_str: bool,
    pub saring: bool,
    /// nomor string → warna di luar tabel kelas (`snc`)
    pub warna_nomor: IndexMap<i64, String>,
    /// gaya string Surpac situs (.ssi): nama file dan isinya
    pub ssi: Option<(String, String)>,
    /// sertakan .ssi saat ekspor STR
    pub ssi_ikut: bool,
}

fn kelas(v: &Value) -> Kelas {
    Kelas {
        lo: angka(v.get("lo")),
        hi: angka(v.get("hi")),
        lo2: angka(v.get("lo2")),
        hi2: angka(v.get("hi2")),
        no: angka(v.get("n")).map_or(1, |n| (n as i64).max(1)),
        warna: teks(v.get("c")).filter(|c| !c.is_empty()).unwrap_or("#ffd400".into()),
        bahan: teks(v.get("m")).unwrap_or_default(),
    }
}
fn kelas_json(k: &Kelas) -> Value {
    let mut o = json!({"lo": isian(k.lo), "hi": isian(k.hi), "n": k.no, "c": k.warna, "m": k.bahan});
    for (n, v) in [("lo2", k.lo2), ("hi2", k.hi2)].into_iter().filter(|q| q.1.is_some()) {
        o[n] = isian(v);
    }
    o
}
fn nomor(v: &Value) -> IndexMap<String, (i64, String)> {
    v.as_object().into_iter().flatten().map(|(k, o)| (k.clone(), (angka(o.get("n")).map_or(1, |n| (n as i64).max(1)), teks(o.get("c")).unwrap_or("#ffd400".into())))).collect()
}
fn nomor_json(n: &IndexMap<String, (i64, String)>) -> Value {
    n.iter().map(|(k, (n, c))| (k.clone(), json!({"n": n, "c": c}))).collect::<Map<_, _>>().into()
}
fn tujuan(v: &Value) -> Tujuan {
    let flag = match v["sf"].as_str() {
        Some("yes") => Sulfida::Ya,
        Some("no") => Sulfida::Tidak,
        _ => Sulfida::Semua,
    };
    Tujuan { bahan: teks(v.get("m")).unwrap_or_default(), flag, tujuan: teks(v.get("d")).unwrap_or_default() }
}
fn tujuan_json(t: &Tujuan) -> Value {
    json!({"m": t.bahan, "sf": match t.flag { Sulfida::Semua => "any", Sulfida::Ya => "yes", Sulfida::Tidak => "no" }, "d": t.tujuan})
}
fn daftar<T>(v: Option<&Value>, f: impl Fn(&Value) -> T) -> Option<Vec<T>> {
    v.and_then(Value::as_array).map(|l| l.iter().map(f).collect())
}

const KODE_SULFIDA: &str = "SF,SULFIDE,SULPHIDE,SUL";
/// `/^s(x|ulph?|ulf)?s$|^sxs|^s_?ox|^sulf/i`
fn mirip_sulfida(a: &str) -> bool {
    let l = a.to_lowercase();
    ["ss", "sxs", "suls", "sulps", "sulphs", "sulfs"].contains(&l.as_str()) || ["sxs", "sox", "s_ox", "sulf"].iter().any(|p| l.starts_with(p))
}
/// `afRules`: aturan bawaan dari setelan sulfida versi lama
fn flag_bawaan(o: &Map<String, Value>, m: &Model) -> Vec<Flag> {
    let kode = teks(o.get("sfCodes")).unwrap_or(KODE_SULFIDA.into());
    let k = kode_besar(&kode);
    let ada = |a: &String| m.kat[a].kamus.iter().any(|d| k.contains(&d.to_uppercase()));
    let kat = teks(o.get("sfAttr")).or_else(|| m.kat.keys().find(|a| ada(a)).cloned()).unwrap_or_default();
    let num = teks(o.get("sxsAttr")).or_else(|| m.num.keys().find(|a| mirip_sulfida(a)).cloned()).unwrap_or_default();
    let mut f = vec![];
    if !num.is_empty() {
        let c = angka(o.get("sxsThr")).filter(|c| *c != 0.0).unwrap_or(0.8);
        f.push(Flag { batas: Some(c), ..Flag::dari(&json!({"n": "Ore Sulfide", "k": "num", "a": num})) });
    }
    if !kat.is_empty() {
        f.push(Flag::dari(&json!({"n": "Ore Sulfide (kode)", "k": "cat", "a": kat, "codes": kode})));
    }
    f
}
/// Kode dipisah koma, huruf besar.
pub fn kode_besar(k: &str) -> Vec<String> {
    k.to_uppercase().split(',').map(|x| x.trim().to_string()).collect()
}

impl Setelan {
    pub fn dari(u: &Atur, m: &Model) -> Setelan {
        let o = u.lain();
        let kosong = Map::new();
        let l = o.get("lay").and_then(Value::as_object).unwrap_or(&kosong);
        let ya = |o: &Map<String, Value>, k: &str, b: bool| o.get(k).map_or(b, |v| v.as_bool().unwrap_or(!v.is_null() && *v != json!(0) && *v != json!("")));
        let f = |k: &str, b: f64| if o.contains_key(k) { angka(o.get(k)).unwrap_or(0.0) } else { b };
        let t = |o: &Map<String, Value>, k: &str, b: &str| teks(o.get(k)).unwrap_or(b.into());
        Setelan {
            tinggi: angka(l.get("fh")).filter(|v| *v != 0.0).unwrap_or(1.5),
            atas: angka(l.get("top")),
            bawah: angka(l.get("bot")),
            komposit: l.get("flMode").is_none_or(|v| v != "mid"),
            surpac: l.get("calcM").is_none_or(|v| v != "clip"),
            kadar: t(l, "gAttr", ""),
            lolos_saja: ya(l, "onlyPass", false),
            tanggal: teks(l.get("date")).unwrap_or_else(|| crate::waktu::ringkas(crate::waktu::sekarang())),
            shift: t(l, "shift", "D"),
            zona: t(l, "zone", ""),
            templat: t(l, "nameT", "{DATE}{SHIFT}_{ZONE}_{MAT}_{TOP}-{BOT}_{DEST}_{NO}"),
            tujuan: t(l, "dest", "R418"),
            aturan: daftar(l.get("destR"), tujuan).unwrap_or_else(|| [("LG", "no", "S340"), ("LG", "yes", "S370"), ("HG", "any", "R418")].iter().map(|(m, sf, d)| tujuan(&json!({"m": m, "sf": sf, "d": d}))).collect()),
            nama: l.get("nm").and_then(Value::as_object).into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), teks(Some(v)).filter(|s| !s.is_empty())?))).collect(),
            cetak: l.get("sel").and_then(Value::as_object).into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_bool()?))).collect(),
            lebar: f("mmw", 1.5),
            sempit: match o.get("mmwMode").and_then(Value::as_str) {
                Some("drop") => Sempit::Buang,
                Some("off") => Sempit::Biarkan,
                _ => Sempit::Perlebar,
            },
            isi_lubang: ya(o, "dbFill", true),
            tutup_celah: ya(o, "dbClose", true),
            bahan: t(o, "dbMat", "ORE"),
            luas_min: f("dbMin", 5.0),
            kelas: daftar(o.get("rules"), kelas).unwrap_or_else(|| vec![kelas(&json!({"lo": 0.4, "hi": 1, "n": 14, "c": "#7ee04a", "m": "LG"})), kelas(&json!({"lo": 1, "n": 17, "c": "#ff1a1a", "m": "HG"}))]),
            attr_kelas: t(o, "rAttr", ""),
            attr_kelas2: t(o, "rAttr2", ""),
            satu_tubuh: o.get("dbMode").is_none_or(|v| v == "body"),
            gabung: f("bodyGap", 3.0),
            waste: ya(o, "wOn", true),
            waste_kadar: f("wG", 0.0),
            waste_sg: angka(o.get("wSG")).filter(|v| *v > 0.0),
            halus: f("chamf", 3.0),
            nomor: nomor(o.get("sn").unwrap_or(&json!({"HG": {"n": 17, "c": "#ff1a1a"}, "LG": {"n": 14, "c": "#7ee04a"}}))),
            ganda: ya(o, "sfOn", true),
            geser: Some(f("sfOff", 0.5)).filter(|v| *v != 0.0).unwrap_or(0.5),
            flag: daftar(o.get("af"), Flag::dari).unwrap_or_else(|| flag_bawaan(o, m)),
            ganda_kadar: o.get("sfCol").is_some_and(|v| v == "kadar"),
            snap: ya(o, "snap", true),
            keterangan_str: ya(o, "strD", false),
            saring: ya(o, "catHide", false),
            warna_nomor: o.get("snc").and_then(Value::as_object).into_iter().flatten().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?.to_string()))).collect(),
            ssi: teks(o.get("ssiTxt")).filter(|t| !t.is_empty()).map(|t| (teks(o.get("ssiNama")).unwrap_or("styles.ssi".into()), t)),
            ssi_ikut: o.get("ssiOut").is_none_or(|v| v != false),
        }
    }
    pub fn catat(&self, u: &mut Atur) {
        let o = u.lain_mut();
        let mut l = o.get("lay").and_then(Value::as_object).cloned().unwrap_or_default();
        for (k, v) in [
            ("fh", js::nilai(self.tinggi)),
            ("top", isian(self.atas)),
            ("bot", isian(self.bawah)),
            ("flMode", json!(if self.komposit { "comp" } else { "mid" })),
            ("calcM", json!(if self.surpac { "surpac" } else { "clip" })),
            ("gAttr", json!(self.kadar)),
            ("onlyPass", json!(self.lolos_saja)),
            ("date", json!(self.tanggal)),
            ("shift", json!(self.shift)),
            ("zone", json!(self.zona)),
            ("nameT", json!(self.templat)),
            ("dest", json!(self.tujuan)),
            ("destR", self.aturan.iter().map(tujuan_json).collect()),
            ("nm", json!(self.nama)),
            ("sel", json!(self.cetak)),
        ] {
            l.insert(k.into(), v);
        }
        for (k, v) in [
            ("mmw", js::nilai(self.lebar)),
            ("mmwMode", json!(match self.sempit { Sempit::Perlebar => "grow", Sempit::Buang => "drop", Sempit::Biarkan => "off" })),
            ("dbFill", json!(self.isi_lubang)),
            ("dbClose", json!(self.tutup_celah)),
            ("dbMat", json!(self.bahan)),
            ("dbMin", js::nilai(self.luas_min)),
            ("rules", self.kelas.iter().map(kelas_json).collect()),
            ("rAttr", json!(self.attr_kelas)),
            ("dbMode", json!(if self.satu_tubuh { "body" } else { "cls" })),
            ("bodyGap", js::nilai(self.gabung)),
            ("wOn", json!(self.waste)),
            ("wG", js::nilai(self.waste_kadar)),
            ("wSG", isian(self.waste_sg)),
            ("chamf", js::nilai(self.halus)),
            ("sn", nomor_json(&self.nomor)),
            ("sfOn", json!(self.ganda)),
            ("sfOff", js::nilai(self.geser)),
            ("af", self.flag.iter().map(Flag::ke).collect()),
            ("sfCol", json!(if self.ganda_kadar { "kadar" } else { "flag" })),
            ("snap", json!(self.snap)),
            ("strD", json!(self.keterangan_str)),
            ("catHide", json!(self.saring)),
            ("ssiOut", json!(self.ssi_ikut)),
            ("lay", Value::Object(l)),
        ] {
            o.insert(k.into(), v);
        }
        for (k, v) in [
            ("rAttr2", (!self.attr_kelas2.is_empty()).then(|| json!(self.attr_kelas2))),
            ("snc", (!self.warna_nomor.is_empty()).then(|| self.warna_nomor.iter().map(|(n, c)| (n.to_string(), json!(c))).collect::<Map<_, _>>().into())),
            ("ssiNama", self.ssi.as_ref().map(|s| json!(s.0))),
            ("ssiTxt", self.ssi.as_ref().map(|s| json!(s.1))),
        ] {
            match v {
                Some(v) => drop(o.insert(k.into(), v)),
                None => drop(o.shift_remove(k)),
            }
        }
    }

    /// `lyBench`: [RL atas, RL bawah]. `say` = [posisi, tebal] sayatan, dipakai bila RL belum diisi.
    pub fn bangku(&self, say: [f64; 2]) -> [f64; 2] {
        let h = self.tinggi.max(0.01);
        let a = self.atas.unwrap_or_else(|| self.bawah.map_or(say[0] + say[1] / 2.0, |b| b + h));
        let b = self.bawah.unwrap_or(a - h);
        [a.max(b), a.min(b)]
    }
    /// Kelas dengan batas bawah tertinggi yang memuat `v` (`dbRule`) dan, bila unsur kedua dipakai, `v2`. Tanpa nilai unsur kedua
    /// dianggap di bawah batasnya.
    pub fn kelas_untuk(&self, v: f64, v2: f64) -> Option<usize> {
        let dua = !self.attr_kelas2.is_empty();
        let urut = |k: &Kelas| (k.lo.unwrap(), k.lo2.filter(|_| dua).unwrap_or(f64::NEG_INFINITY));
        let mut r: Option<usize> = None;
        for (i, k) in self.kelas.iter().enumerate() {
            if let Some(lo) = k.lo
                && v >= lo
                && k.hi.is_none_or(|h| v < h)
                && (!dua || k.lo2.is_none_or(|l| v2 >= l) && !k.hi2.is_some_and(|h| v2 >= h))
                && r.is_none_or(|j| urut(k) > urut(&self.kelas[j]))
            {
                r = Some(i);
            }
        }
        r
    }
    /// `dbSN`: nomor string dan warna untuk sebuah bahan
    pub fn nomor_warna(&self, bahan: &str) -> (i64, String) {
        let k = bahan.to_uppercase();
        let t = |k: &str| self.nomor.get(k).cloned();
        if let Some(r) = self.kelas.iter().find(|r| r.bahan.to_uppercase() == k) {
            return (r.no, r.warna.clone());
        }
        t(&k)
            .or_else(|| (k.contains("HG") || k.contains("HIGH")).then(|| t("HG").unwrap_or((17, "#ff1a1a".into()))))
            .or_else(|| (k.contains("LG") || k.contains("LOW")).then(|| t("LG").unwrap_or((14, "#7ee04a".into()))))
            .unwrap_or((1, "#ffd400".into()))
    }
    /// `dbKelas`: semua bahan yang bisa dipilih (tabel kelas, lalu tabel nomor lama)
    pub fn bahan_semua(&self) -> Vec<(String, i64, String)> {
        let mut r: Vec<(String, i64, String)> = vec![];
        let dari_kelas = self.kelas.iter().map(|q| (q.bahan.trim().to_string(), q.no, q.warna.clone()));
        for q in dari_kelas.chain(self.nomor.iter().map(|(k, (n, c))| (k.clone(), *n, c.clone()))) {
            if !q.0.is_empty() && !r.iter().any(|p| p.0.to_uppercase() == q.0.to_uppercase()) {
                r.push(q);
            }
        }
        r
    }
    /// `dbRDel`
    pub fn hapus_kelas(&mut self, i: usize) {
        if self.kelas.len() <= 1 {
            return;
        }
        let b = self.kelas.remove(i).bahan.trim().to_uppercase();
        if !b.is_empty() && !self.kelas.iter().any(|k| k.bahan.trim().to_uppercase() == b) {
            self.nomor.retain(|k, _| k.to_uppercase() != b);
        }
    }
    /// `dbRAdd`
    pub fn tambah_kelas(&mut self) {
        let a = self.kelas.last();
        let lo = a.map_or(0.4, |a| a.hi.unwrap_or(a.lo.unwrap_or(0.0) + 1.0));
        self.kelas.push(Kelas { lo: Some(lo), hi: None, lo2: None, hi2: None, no: a.map_or(1, |a| a.no + 1), warna: "#9c36b5".into(), bahan: format!("K{}", self.kelas.len() + 1) });
    }
    /// `afAdd`
    pub fn tambah_flag(&mut self, m: &Model) {
        let awalan = ["zn", "cu", "s", "as", "pb"];
        let a = m.num.keys().find(|a| awalan.iter().any(|p| a.to_lowercase().starts_with(p))).or(m.num.keys().next());
        let v = json!({"n": format!("Flag {}", self.flag.len() + 1), "k": "num", "a": a, "op": ">", "c": 0});
        self.flag.push(Flag::dari(&v));
    }

    /// Standar kelas komputer ini (`gcex_bm_kelas_std`)
    pub fn ke_standar(&self, tanggal: &str) -> Value {
        self.dengan_kedua(json!({"rules": self.kelas.iter().map(kelas_json).collect::<Vec<_>>(), "sn": nomor_json(&self.nomor), "t": tanggal}))
    }
    fn dengan_kedua(&self, mut v: Value) -> Value {
        if !self.attr_kelas2.is_empty() {
            v["rAttr2"] = json!(self.attr_kelas2);
        }
        v
    }
    pub fn pakai_standar(&mut self, v: &Value) -> bool {
        let Some(k) = daftar(v.get("rules"), kelas).filter(|k| !k.is_empty()) else { return false };
        self.kelas = k;
        self.attr_kelas2 = teks(v.get("rAttr2")).unwrap_or_default();
        self.nomor = nomor(&v["sn"]);
        true
    }
    /// Isi preset (`gcops_bm.js` ambil)
    pub fn ke_preset(&self) -> Value {
        self.dengan_kedua(json!({"rules": self.kelas.iter().map(kelas_json).collect::<Vec<_>>(), "rAttr": self.attr_kelas, "mmw": js::nilai(self.lebar),
            "mmwMode": match self.sempit { Sempit::Perlebar => "grow", Sempit::Buang => "drop", Sempit::Biarkan => "off" },
            "dbMin": js::nilai(self.luas_min), "dbMat": self.bahan, "sfOn": self.ganda, "sfOff": js::nilai(self.geser),
            "destR": self.aturan.iter().map(tujuan_json).collect::<Vec<_>>(), "dest": self.tujuan}))
    }
    pub fn pakai_preset(&mut self, u: &Atur, m: &Model, p: &Value) {
        let mut v = u.clone();
        self.catat(&mut v);
        if p.get("rules").is_some() {
            v.lain_mut().shift_remove("rAttr2");
        }
        for k in ["rules", "rAttr", "rAttr2", "mmw", "mmwMode", "dbMin", "dbMat", "sfOn", "sfOff"] {
            if let Some(x) = p.get(k) {
                v.lain_mut().insert(k.into(), x.clone());
            }
        }
        for k in ["destR", "dest"] {
            if let Some(x) = p.get(k) {
                v.lain_mut()["lay"][k] = x.clone();
            }
        }
        *self = Setelan::dari(&v, m);
    }
}
