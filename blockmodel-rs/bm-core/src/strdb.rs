//! String digitasi dan dig block (`DG.S`, disimpan di `work.dg`). Titik relatif terhadap offset project; bidang yang tidak
//! dikenal di sini tersimpan apa adanya.
use crate::json;
use crate::js;
use crate::poligon::P2;
use crate::setelan::angka;
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct Garis {
    pub no: i64,
    /// material / keterangan
    pub ket: String,
    pub tutup: bool,
    pub titik: Vec<[f64; 3]>,
    pub warna: String,
    pub tampil: bool,
    pub id: String,
    /// flitch pemilik dig block: RL atas, RL bawah
    pub db: Option<[f64; 2]>,
    pub otomatis: bool,
    pub manual: bool,
    /// garis ganda milik string `induk`
    pub induk: Option<String>,
    /// tujuan yang diisi tangan; kosong = ikut aturan
    pub tujuan: String,
    pub flag: String,
    pub flag_warna: Option<String>,
    pub flag_no: Option<i64>,
    /// bidang digitasi (`dgPlane`)
    pub bidang: Value,
    lain: Map<String, Value>,
}
const MILIK: [&str; 18] = ["no", "d", "closed", "pts", "pl", "col", "vis", "id", "db", "auto", "manual", "inner", "parent", "dest", "fl", "fcol", "fsn", "_"];

impl Garis {
    pub fn baru(no: i64, ket: String, tutup: bool, titik: Vec<[f64; 3]>, warna: String, id: String, bidang: Value) -> Garis {
        Garis { no, ket, tutup, titik, warna, tampil: true, id, db: None, otomatis: false, manual: false, induk: None, tujuan: String::new(), flag: String::new(), flag_warna: None, flag_no: None, bidang, lain: Map::new() }
    }
    pub fn dari(v: &Value) -> Option<Garis> {
        let o = v.as_object()?;
        let t = |k: &str| json::teks(v, k).to_string();
        let ya = |k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
        let titik = o.get("pts")?.as_array()?.iter().map(|p| [0, 1, 2].map(|k| p.get(k).and_then(Value::as_f64).unwrap_or(if k == 2 { 0.0 } else { f64::NAN }))).filter(|p| p[0].is_finite() && p[1].is_finite()).collect();
        let db = o.get("db").and_then(|d| Some([d["top"].as_f64()?, d["bot"].as_f64()?]));
        Some(Garis {
            no: angka(o.get("no")).unwrap_or(1.0) as i64,
            ket: t("d"),
            tutup: ya("closed"),
            titik,
            warna: Some(t("col")).filter(|c| !c.is_empty()).unwrap_or("#e8590c".into()),
            tampil: o.get("vis").and_then(Value::as_bool).unwrap_or(true),
            id: t("id"),
            db,
            otomatis: ya("auto"),
            manual: ya("manual"),
            induk: ya("inner").then(|| t("parent")),
            tujuan: t("dest"),
            flag: t("fl"),
            flag_warna: Some(t("fcol")).filter(|c| !c.is_empty()),
            flag_no: angka(o.get("fsn")).map(|n| n as i64),
            bidang: o.get("pl").cloned().unwrap_or(Value::Null),
            lain: o.iter().filter(|(k, _)| !MILIK.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect(),
        })
    }
    pub fn ke(&self) -> Value {
        let titik: Vec<Value> = self.titik.iter().map(|p| js::larik(p).into()).collect();
        let mut v = json!({"no": self.no, "d": self.ket, "closed": self.tutup, "pts": titik, "pl": self.bidang, "col": self.warna, "vis": self.tampil});
        let o = v.as_object_mut().unwrap();
        let mut isi = |k: &str, ada: bool, v: Value| {
            if ada {
                o.insert(k.into(), v);
            }
        };
        isi("id", !self.id.is_empty(), json!(self.id));
        if let Some(b) = self.db {
            isi("db", true, json!({"top": js::nilai(b[0]), "bot": js::nilai(b[1]), "zs": js::nilai(crate::flitch::tengah(b))}));
        }
        isi("auto", self.otomatis, json!(true));
        isi("manual", self.manual, json!(true));
        isi("inner", self.induk.is_some(), json!(true));
        isi("parent", self.induk.is_some(), json!(self.induk));
        isi("dest", !self.tujuan.is_empty(), json!(self.tujuan));
        isi("fl", !self.flag.is_empty(), json!(self.flag));
        isi("fcol", self.flag_warna.is_some(), json!(self.flag_warna));
        isi("fsn", self.flag_no.is_some(), json!(self.flag_no));
        o.extend(self.lain.clone());
        v
    }
    /// `lyKey`: kunci nama & tanda cetak
    pub fn kunci(&self) -> String {
        if self.id.is_empty() { format!("{}|{}", self.no, self.ket) } else { self.id.clone() }
    }
    pub fn datar(&self) -> bool {
        self.bidang["m"].as_str().is_none_or(|m| m == "H")
    }
    pub fn cincin(&self, off: P2) -> Vec<P2> {
        self.titik.iter().map(|q| [q[0] + off[0], q[1] + off[1]]).collect()
    }
    pub fn panjang(&self) -> f64 {
        self.titik.windows(2).map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt()).sum()
    }
    /// luas di bidang digitasinya; `None` = garis terbuka
    pub fn luas(&self) -> Option<f64> {
        if !self.tutup {
            return None;
        }
        let v3 = |k: &str| -> Option<[f64; 3]> { Some([0, 1, 2].map(|i| self.bidang[k][i].as_f64().unwrap_or(0.0))).filter(|_| self.bidang[k].is_array()) };
        let q: Vec<P2> = match (self.datar(), v3("c"), v3("u"), v3("w")) {
            (false, Some(c), Some(u), Some(w)) => {
                let d = |p: &[f64; 3], a: [f64; 3]| (p[0] - c[0]) * a[0] + (p[1] - c[1]) * a[1] + (p[2] - c[2]) * a[2];
                self.titik.iter().map(|p| [d(p, u), d(p, w)]).collect()
            }
            _ => self.titik.iter().map(|p| [p[0], p[1]]).collect(),
        };
        Some(crate::poligon::luas(&q))
    }
    /// `dbTag`: jadikan milik flitch, titiknya di RL bawah
    pub fn tandai(&mut self, b: [f64; 2]) {
        self.db = Some(b);
        self.titik.iter_mut().for_each(|q| q[2] = b[1]);
    }
    pub fn milik(&self, b: [f64; 2]) -> bool {
        self.db.is_some_and(|d| sama(d, b))
    }
    /// `lyPolys` + `dbPick`: poligon yang dihitung di flitch `b`
    pub fn di_flitch(&self, b: [f64; 2]) -> bool {
        if !self.tutup || self.titik.len() < 3 || self.induk.is_some() {
            return false;
        }
        match self.db {
            Some(d) => sama(d, b),
            None => self.datar() && self.titik[0][2] >= b[1] - 1e-6 && self.titik[0][2] <= b[0] + 1e-6,
        }
    }
    /// titik berurutan yang berimpit dibuang
    pub fn rapikan(&mut self) {
        let sama = |a: &[f64; 3], b: &[f64; 3]| crate::tin::js_hypot(a[0] - b[0], a[1] - b[1]) <= 1e-6;
        self.titik.dedup_by(|b, a| sama(a, b));
        if self.tutup && self.titik.len() > 2 && sama(&self.titik[0], &self.titik[self.titik.len() - 1]) {
            self.titik.pop();
        }
    }
}
pub fn sama(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
}
pub fn dari_json(v: Option<&Value>) -> Vec<Garis> {
    v.and_then(Value::as_array).into_iter().flatten().filter_map(Garis::dari).collect()
}
pub fn ke_json(l: &[Garis]) -> Value {
    l.iter().map(Garis::ke).collect()
}
/// `INNERZ.samakan`: garis ganda sejajar elevasi induknya (median)
pub fn samakan_elevasi(l: &mut [Garis]) {
    let z: std::collections::HashMap<String, f64> = l
        .iter()
        .filter(|s| s.induk.is_none() && !s.id.is_empty() && !s.titik.is_empty())
        .map(|s| {
            let mut z: Vec<f64> = s.titik.iter().map(|q| q[2]).collect();
            z.sort_by(f64::total_cmp);
            (s.id.clone(), z[z.len() / 2])
        })
        .collect();
    for s in l.iter_mut() {
        if let Some(z) = s.induk.as_ref().and_then(|i| z.get(i)) {
            s.titik.iter_mut().filter(|q| (q[2] - z).abs() >= 1e-6).for_each(|q| q[2] = *z);
        }
    }
}
