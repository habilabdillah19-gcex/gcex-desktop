//! Skema formulir parameter (diekspor dari HTML `SKEMA` oleh tools/ekspor_skema.py ke data/skema.json): grup, butir, nilai bawaan,
//! syarat tampil (`tampil`, ekspresi JS sederhana) dan opsi pilihan.
use serde::Deserialize;
use serde_json::{json, Map, Value};

#[derive(Debug, Clone, Deserialize)]
pub struct Butir {
    pub id: String,
    #[serde(default)]
    pub label: String,
    pub tipe: String,
    #[serde(default)]
    pub def: Value,
    #[serde(default)]
    pub isi: String,
    #[serde(default)]
    pub opsi: Vec<[String; 2]>,
    #[serde(default, rename = "opsiPer")]
    pub opsi_per: Option<std::collections::BTreeMap<String, Vec<[String; 2]>>>,
    pub tampil: Option<String>,
    pub min: Option<f64>,
    pub maks: Option<f64>,
    pub langkah: Option<f64>,
    #[serde(default)]
    pub satuan: String,
    #[serde(default)]
    pub terima: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Grup {
    pub grup: String,
    #[serde(default)]
    pub buka: bool,
    pub item: Vec<Butir>,
}

pub fn muat() -> Vec<Grup> { serde_json::from_str(include_str!("../data/skema.json")).expect("skema.json") }

/// Grup yang membuat model kotor bila berubah (`GRUP_MODEL`).
pub const GRUP_MODEL: [&str; 8] = ["Sumber & grid block model", "Block model (CSV / .mdl)", "Data bor & wireframe", "Estimasi kadar", "Vein konseptual", "Block model konseptual", "Topografi", "Pit eksisting"];

impl Butir {
    /// Opsi efektif (menurut `p.sumber` bila opsi bergantung pada sumber data).
    pub fn opsi_untuk(&self, p: &Map<String, Value>) -> Vec<[String; 2]> {
        if let Some(per) = &self.opsi_per {
            let s = p.get("sumber").and_then(|v| v.as_str()).unwrap_or("sintetis");
            if let Some(o) = per.get(s) { return o.clone(); }
            return per.values().next().cloned().unwrap_or_default();
        }
        self.opsi.clone()
    }
    pub fn terlihat(&self, p: &Map<String, Value>) -> bool { self.tampil.as_deref().is_none_or(|e| eval_tampil(e, p)) }
}

/// Nilai bawaan seluruh butir (objek `nilai` HTML), termasuk `peta`.
pub fn nilai_bawaan(sk: &[Grup]) -> Map<String, Value> {
    let mut m = Map::new();
    for g in sk { for it in &g.item { if !it.def.is_null() { m.insert(it.id.clone(), it.def.clone()); } } }
    m.insert("peta".into(), json!({ "x": "0", "y": "1", "z": "2", "kadar": "3", "dens": "", "frac": "" }));
    m
}

// ---- evaluator ekspresi: p.x, 'teks', angka, ===, !==, &&, ||, !, ( ) ----
#[derive(Debug, Clone, PartialEq)]
enum Tok { Id(String), Str(String), Num(f64), Op(&'static str), Kiri, Kanan }

fn lex(s: &str) -> Vec<Tok> {
    let b: Vec<char> = s.chars().collect();
    let (mut i, mut o) = (0, Vec::new());
    while i < b.len() {
        let c = b[i];
        if c.is_whitespace() { i += 1; }
        else if c == '(' { o.push(Tok::Kiri); i += 1; }
        else if c == ')' { o.push(Tok::Kanan); i += 1; }
        else if c == '\'' || c == '"' { let q = c; i += 1; let mut t = String::new(); while i < b.len() && b[i] != q { t.push(b[i]); i += 1; } i += 1; o.push(Tok::Str(t)); }
        else if c.is_ascii_digit() { let mut t = String::new(); while i < b.len() && (b[i].is_ascii_digit() || b[i] == '.') { t.push(b[i]); i += 1; } o.push(Tok::Num(t.parse().unwrap_or(0.0))); }
        else if c.is_alphabetic() || c == '_' { let mut t = String::new(); while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_' || b[i] == '.') { t.push(b[i]); i += 1; } o.push(Tok::Id(t)); }
        else {
            let r: String = b[i..(i + 3).min(b.len())].iter().collect();
            if r == "===" { o.push(Tok::Op("==")); i += 3; } else if r == "!==" { o.push(Tok::Op("!=")); i += 3; }
            else if r.starts_with("&&") { o.push(Tok::Op("&&")); i += 2; } else if r.starts_with("||") { o.push(Tok::Op("||")); i += 2; }
            else if c == '!' { o.push(Tok::Op("!")); i += 1; } else { i += 1; }
        }
    }
    o
}

struct Pars<'a> { t: Vec<Tok>, i: usize, p: &'a Map<String, Value> }
impl Pars<'_> {
    fn atau(&mut self) -> Value { let mut a = self.dan(); while self.t.get(self.i) == Some(&Tok::Op("||")) { self.i += 1; let b = self.dan(); a = Value::Bool(benar(&a) || benar(&b)); } a }
    fn dan(&mut self) -> Value { let mut a = self.banding(); while self.t.get(self.i) == Some(&Tok::Op("&&")) { self.i += 1; let b = self.banding(); a = Value::Bool(benar(&a) && benar(&b)); } a }
    fn banding(&mut self) -> Value {
        let a = self.unit();
        match self.t.get(self.i) {
            Some(Tok::Op(o)) if *o == "==" || *o == "!=" => { let o = *o; self.i += 1; let b = self.unit(); let s = sama(&a, &b); Value::Bool(if o == "==" { s } else { !s }) }
            _ => a,
        }
    }
    fn unit(&mut self) -> Value {
        match self.t.get(self.i).cloned() {
            Some(Tok::Op("!")) => { self.i += 1; let v = self.unit(); Value::Bool(!benar(&v)) }
            Some(Tok::Kiri) => { self.i += 1; let v = self.atau(); if self.t.get(self.i) == Some(&Tok::Kanan) { self.i += 1; } v }
            Some(Tok::Str(s)) => { self.i += 1; Value::String(s) }
            Some(Tok::Num(n)) => { self.i += 1; json!(n) }
            Some(Tok::Id(id)) => { self.i += 1; match id.strip_prefix("p.") { Some(k) => self.p.get(k).cloned().unwrap_or(Value::Null), None => match id.as_str() { "true" => Value::Bool(true), "false" => Value::Bool(false), _ => Value::Null } } }
            _ => { self.i += 1; Value::Null }
        }
    }
}
fn benar(v: &Value) -> bool { match v { Value::Bool(b) => *b, Value::Null => false, Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0, Value::String(s) => !s.is_empty(), _ => true } }
fn sama(a: &Value, b: &Value) -> bool {
    match (a, b) { (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(), _ => a == b }
}
pub fn eval_tampil(e: &str, p: &Map<String, Value>) -> bool {
    let mut ps = Pars { t: lex(e), i: 0, p };
    let v = ps.atau();
    benar(&v)
}
