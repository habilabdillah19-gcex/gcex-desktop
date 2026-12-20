//! Berkas proyek `.owproj` (SQLite; konvensi wadah sama dengan Ore Works, aplikasi = "Pit Shell Optimization").
//! Tabel: info(k,v), bagian(k,z,v) = JSON (deflate-raw bila z=1), biner(id,y,n,z,v) = berkas masukan & larik angka (little-endian),
//! serta bor_<set>_<jenis> (salinan collar/survey/assay agar terbaca alat SQLite lain). Bolak-balik identik dengan versi HTML.
use crate::model::Grid;
use crate::optim::{Bangku, Kandidat, Keluaran, Shell, Statistik};
use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};
use rusqlite::{params, Connection};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::{Read, Write};

pub const APLIKASI: &str = "Pit Shell Optimization";

#[derive(Debug, Clone)]
pub struct Biner {
    pub tipe: String,
    pub n: i64,
    pub data: Vec<u8>,
}

/// Isi proyek yang dibaca: info, bagian JSON (rujukan `{"__biner":id}` masih utuh), dan tabel biner.
#[derive(Debug, Default)]
pub struct Proyek {
    pub info: HashMap<String, String>,
    pub bagian: Vec<(String, Value)>,
    pub biner: HashMap<i64, Biner>,
}

impl Proyek {
    pub fn bagian(&self, k: &str) -> Option<&Value> { self.bagian.iter().find(|b| b.0 == k).map(|b| &b.1) }
    fn larik(&self, v: &Value) -> Option<&Biner> { self.biner.get(&v.get("__biner")?.as_i64()?) }
    pub fn f64s(&self, v: &Value) -> Option<Vec<f64>> {
        let b = self.larik(v)?;
        Some(b.data.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect())
    }
    pub fn f32s(&self, v: &Value) -> Option<Vec<f32>> {
        let b = self.larik(v)?;
        Some(b.data.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
    }
    pub fn u8s(&self, v: &Value) -> Option<Vec<u8>> { Some(self.larik(v)?.data.clone()) }
}

fn kembang(u: &[u8]) -> Result<Vec<u8>, String> {
    let mut o = Vec::new();
    DeflateDecoder::new(u).read_to_end(&mut o).map_err(|e| format!("deflate: {e}"))?;
    Ok(o)
}
fn kempis(u: &[u8]) -> Vec<u8> {
    let mut e = DeflateEncoder::new(Vec::new(), Compression::default());
    e.write_all(u).unwrap();
    e.finish().unwrap()
}

pub fn baca_berkas(path: &std::path::Path) -> Result<Proyek, String> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|_| "bukan berkas SQLite yang sah".to_string())?;
    let mut p = Proyek::default();
    {
        let mut st = db.prepare("SELECT k,v FROM info").map_err(|_| "tabel info tidak ada; bukan berkas .owproj".to_string())?;
        for r in st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(|e| e.to_string())? {
            let (k, v) = r.map_err(|e| e.to_string())?;
            p.info.insert(k, v);
        }
    }
    if p.info.get("format").map(String::as_str) != Some("owproj") { return Err("format bukan owproj".into()); }
    let app = p.info.get("aplikasi").cloned().unwrap_or_default();
    if app != APLIKASI { return Err(format!("proyek ini milik aplikasi \"{}\", bukan {APLIKASI}", if app.is_empty() { "?" } else { &app })); }
    if let Ok(mut st) = db.prepare("SELECT id,y,n,z,v FROM biner") {
        let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?, r.get::<_, Vec<u8>>(4)?))).map_err(|e| e.to_string())?;
        for r in rows {
            let (id, y, n, z, v) = r.map_err(|e| e.to_string())?;
            p.biner.insert(id, Biner { tipe: y, n, data: if z != 0 { kembang(&v)? } else { v } });
        }
    }
    let mut st = db.prepare("SELECT k,z,v FROM bagian").map_err(|e| e.to_string())?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, Vec<u8>>(2)?))).map_err(|e| e.to_string())?;
    for r in rows {
        let (k, z, v) = r.map_err(|e| e.to_string())?;
        let u = if z != 0 { kembang(&v)? } else { v };
        p.bagian.push((k, serde_json::from_slice(&u).map_err(|e| format!("JSON bagian: {e}"))?));
    }
    Ok(p)
}

/// Penulis proyek: kumpulkan larik angka ke tabel biner dan hasilkan rujukan `{"__biner":id}`.
#[derive(Default)]
pub struct Penulis {
    pub biner: Vec<(i64, String, i64, Vec<u8>)>,
    pub bagian: Vec<(String, Value)>,
    pub bor: Vec<(String, String, String)>,
}
impl Penulis {
    fn tambah(&mut self, tipe: &str, n: usize, data: Vec<u8>) -> Value {
        let id = self.biner.len() as i64 + 1;
        self.biner.push((id, tipe.into(), n as i64, data));
        json!({ "__biner": id })
    }
    pub fn f64s(&mut self, v: &[f64]) -> Value { self.tambah("Float64Array", v.len(), v.iter().flat_map(|x| x.to_le_bytes()).collect()) }
    pub fn f32s(&mut self, v: &[f32]) -> Value { self.tambah("Float32Array", v.len(), v.iter().flat_map(|x| x.to_le_bytes()).collect()) }
    pub fn u8s(&mut self, v: &[u8]) -> Value { self.tambah("Uint8Array", v.len(), v.to_vec()) }
    /// Berkas masukan asli (tanpa kehilangan): y = "berkas".
    pub fn berkas(&mut self, isi: &[u8]) -> i64 {
        let id = self.biner.len() as i64 + 1;
        self.biner.push((id, "berkas".into(), isi.len() as i64, isi.to_vec()));
        id
    }
    pub fn set_bagian(&mut self, k: &str, v: Value) { self.bagian.push((k.into(), v)); }
    /// Salinan tabel bor (`teks` = CSV collar/survey/assay) agar terbaca alat SQLite lain.
    pub fn tabel_bor(&mut self, set: &str, jenis: &str, teks: &str) { self.bor.push((set.to_lowercase(), jenis.into(), teks.into())); }

    pub fn tulis_berkas(&self, path: &std::path::Path, dibuat: &str) -> Result<(), String> {
        let tmp = path.with_extension("owproj.tmp");
        let _ = std::fs::remove_file(&tmp);
        {
            let mut db = Connection::open(&tmp).map_err(|e| e.to_string())?;
            let tx = db.transaction().map_err(|e| e.to_string())?;
            tx.execute_batch("CREATE TABLE info(k TEXT PRIMARY KEY, v TEXT); CREATE TABLE bagian(k TEXT PRIMARY KEY, z INTEGER, v BLOB); CREATE TABLE biner(id INTEGER PRIMARY KEY, y TEXT, n INTEGER, z INTEGER, v BLOB);").map_err(|e| e.to_string())?;
            for (k, v) in [("format", "owproj"), ("format_versi", "1"), ("aplikasi", APLIKASI), ("nama", "Pit Shell Optimization"), ("dibuat", dibuat),
                ("catatan", "Bagian: tabel bagian (JSON, deflate-raw bila z=1) + biner (berkas masukan asli dan larik angka). Tabel bor: bor_<set>_<jenis>.")] {
                tx.execute("INSERT INTO info VALUES (?,?)", params![k, v]).map_err(|e| e.to_string())?;
            }
            for (id, y, n, v) in &self.biner {
                let z = v.len() >= 2048;
                tx.execute("INSERT INTO biner VALUES (?,?,?,?,?)", params![id, y, n, z as i64, if z { kempis(v) } else { v.clone() }]).map_err(|e| e.to_string())?;
            }
            for (k, v) in &self.bagian {
                let u = serde_json::to_vec(v).map_err(|e| e.to_string())?;
                let z = u.len() >= 2048;
                tx.execute("INSERT INTO bagian VALUES (?,?,?)", params![k, z as i64, if z { kempis(&u) } else { u }]).map_err(|e| e.to_string())?;
            }
            for (set, jenis, teks) in &self.bor { tulis_tabel_bor(&tx, set, jenis, teks)?; }
            tx.commit().map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
}

fn sql_nm(x: &str) -> String {
    let mut o = String::new();
    let mut dalam = false;
    for ch in x.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' { o.push(ch); dalam = false; } else if !dalam { o.push('_'); dalam = true; }
    }
    if o.chars().next().is_some_and(|c| c.is_ascii_digit()) { o.insert(0, '_'); }
    let o: String = o.chars().take(60).collect();
    if o.is_empty() { "kolom".into() } else { o }
}

fn tulis_tabel_bor(tx: &rusqlite::Transaction, set: &str, jenis: &str, teks: &str) -> Result<(), String> {
    let (kolom, baris) = crate::tabel::baca_tabel(teks);
    let mut dip = std::collections::HashSet::new();
    let cols: Vec<String> = kolom.iter().enumerate().map(|(i, c)| {
        let n = sql_nm(&if c.is_empty() { format!("kolom_{}", i + 1) } else { c.clone() });
        let (mut m, mut q) = (n.clone(), 2);
        while dip.contains(&m.to_lowercase()) { m = format!("{n}_{q}"); q += 1; }
        dip.insert(m.to_lowercase());
        m
    }).collect();
    let js_num = |s: &str| -> Option<f64> { let t = s.trim(); if t.is_empty() { Some(0.0) } else { t.parse::<f64>().ok().filter(|v| v.is_finite()) } };
    let real: Vec<bool> = (0..cols.len()).map(|i| baris.iter().all(|r| r.get(i).is_none_or(|s| s.is_empty() || js_num(s).is_some()))).collect();
    let nm = format!("bor_{set}_{jenis}");
    tx.execute(&format!("CREATE TABLE \"{nm}\" ({})", cols.iter().enumerate().map(|(i, c)| format!("\"{c}\" {}", if real[i] { "REAL" } else { "TEXT" })).collect::<Vec<_>>().join(",")), []).map_err(|e| e.to_string())?;
    let mut st = tx.prepare(&format!("INSERT INTO \"{nm}\" VALUES ({})", cols.iter().map(|_| "?").collect::<Vec<_>>().join(","))).map_err(|e| e.to_string())?;
    for r in &baris {
        let vals: Vec<rusqlite::types::Value> = (0..cols.len()).map(|i| match r.get(i) {
            None => rusqlite::types::Value::Null,
            Some(s) if s.is_empty() => rusqlite::types::Value::Null,
            Some(s) => if real[i] { rusqlite::types::Value::Real(js_num(s).unwrap()) } else { rusqlite::types::Value::Text(s.clone()) },
        }).collect();
        st.execute(rusqlite::params_from_iter(vals)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ---------- konversi model / hasil ↔ JSON (bentuk sama dengan MODEL / HASIL pada HTML) ----------
fn nn(v: &[f64]) -> Vec<f64> { v.to_vec() }

pub fn model_ke_json(w: &mut Penulis, m: &Grid) -> Value {
    let mut o = Map::new();
    for (k, v) in [("nx", m.nx as f64), ("ny", m.ny as f64), ("nz", m.nz as f64), ("dx", m.dx), ("dy", m.dy), ("dz", m.dz), ("x0", m.x0), ("y0", m.y0), ("z0", m.z0)] { o.insert(k.into(), json!(v)); }
    o.insert("frac".into(), m.frac.as_ref().map_or(Value::Null, |f| w.f32s(f)));
    o.insert("dens".into(), m.dens.as_ref().map_or(Value::Null, |f| w.f32s(f)));
    o.insert("topo".into(), w.f64s(&nn(&m.topo)));
    if let Some(pp) = m.pusat_pit { o.insert("pusatPit".into(), json!(pp)); }
    o.insert("grade".into(), w.f32s(&m.grade));
    o.insert("pit".into(), m.pit.as_ref().map_or(Value::Null, |f| w.f64s(f)));
    if !m.dom.is_empty() {
        let d: Vec<Value> = m.dom.iter().map(|d| json!({ "nama": d.nama, "frac": d.frac.as_ref().map_or(Value::Null, |f| w.f32s(f)), "grade": w.f32s(&d.grade) })).collect();
        o.insert("dom".into(), Value::Array(d));
    }
    Value::Object(o)
}

pub fn model_dari_json(p: &Proyek, v: &Value) -> Result<Grid, String> {
    let f = |k: &str| v[k].as_f64().ok_or_else(|| format!("model: {k} tidak ada"));
    let mut m = Grid { nx: f("nx")? as usize, ny: f("ny")? as usize, nz: f("nz")? as usize, dx: f("dx")?, dy: f("dy")?, dz: f("dz")?, x0: f("x0")?, y0: f("y0")?, z0: f("z0")?, ..Default::default() };
    m.topo = p.f64s(&v["topo"]).ok_or("model: topo")?;
    m.grade = p.f32s(&v["grade"]).ok_or("model: grade")?;
    m.pit = p.f64s(&v["pit"]);
    m.dens = p.f32s(&v["dens"]);
    m.frac = p.f32s(&v["frac"]);
    if let Some(a) = v["pusatPit"].as_array() { m.pusat_pit = Some([a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0)]); }
    if let Some(ds) = v["dom"].as_array() {
        for d in ds { m.dom.push(crate::model::Domain { nama: d["nama"].as_str().unwrap_or("").into(), frac: p.f32s(&d["frac"]), grade: p.f32s(&d["grade"]).unwrap_or_default() }); }
    }
    Ok(m)
}

fn st_json(s: &Statistik) -> Value {
    json!({ "tot": s.tot, "ore": s.ore, "logamGram": s.logam_gram, "kadar": s.kadar, "limbah": s.limbah, "limbahBcm": s.limbah_bcm, "sr": s.sr, "nilai": s.nilai, "nilaiDasar": s.nilai_dasar })
}
fn st_dari(v: &Value) -> Statistik {
    let g = |k: &str| v[k].as_f64().unwrap_or(f64::INFINITY.min(if k == "sr" { f64::INFINITY } else { 0.0 }));
    Statistik { tot: g("tot"), ore: g("ore"), logam_gram: g("logamGram"), kadar: g("kadar"), limbah: g("limbah"), limbah_bcm: g("limbahBcm"), sr: if v["sr"].is_null() { f64::INFINITY } else { g("sr") }, nilai: g("nilai"), nilai_dasar: g("nilaiDasar") }
}

pub fn hasil_ke_json(w: &mut Penulis, h: &Keluaran, shell_pilih: i64, param: &Value) -> Value {
    let shell: Vec<Value> = h.shell.iter().map(|s| {
        let mut o = Map::new();
        o.insert("label".into(), json!(s.label)); o.insert("rf".into(), json!(s.rf)); o.insert("harga".into(), json!(s.harga));
        o.insert("mask".into(), w.u8s(&s.mask)); o.insert("st".into(), st_json(&s.st)); o.insert("cutoff".into(), json!(s.cutoff));
        if let Some(rl) = s.rl { o.insert("rl".into(), json!(rl)); }
        let b = &s.bangku;
        o.insert("bangku".into(), json!({ "tot": w.f64s(&b.tot), "ore": w.f64s(&b.ore), "rv": w.f64s(&b.rv), "pc": w.f64s(&b.pc), "tb": w.f64s(&b.tb) }));
        Value::Object(o)
    }).collect();
    let kand: Vec<Value> = h.kandidat.iter().map(|c| json!({ "rl": c.rl, "komp": c.komp, "sel": c.sel, "st": st_json(&c.st), "takLayak": c.tak_layak })).collect();
    json!({ "shell": shell, "kandidat": kand, "cutoff": h.cutoff, "jmlBusur": h.busur.len(), "busur": h.busur.iter().map(|b| json!([b.0, b.1, b.2])).collect::<Vec<_>>(),
        "simpul": h.simpul, "val": w.f64s(&h.val), "param": param, "shellPilih": shell_pilih })
}

pub fn hasil_dari_json(p: &Proyek, v: &Value) -> Result<(Keluaran, i64), String> {
    let mut k = Keluaran { cutoff: v["cutoff"].as_f64().unwrap_or(0.0), simpul: v["simpul"].as_u64().unwrap_or(0) as usize, val: p.f64s(&v["val"]).unwrap_or_default(), ..Default::default() };
    k.busur = v["busur"].as_array().map(|a| a.iter().map(|b| (b[0].as_i64().unwrap_or(0) as i32, b[1].as_i64().unwrap_or(0) as i32, b[2].as_i64().unwrap_or(0) as i32)).collect()).unwrap_or_default();
    for s in v["shell"].as_array().ok_or("hasil: shell")? {
        let bf = |n: &str| p.f64s(&s["bangku"][n]).unwrap_or_default();
        k.shell.push(Shell { label: s["label"].as_str().unwrap_or("").into(), rf: s["rf"].as_f64().unwrap_or(1.0), harga: s["harga"].as_f64().unwrap_or(0.0), cutoff: s["cutoff"].as_f64().unwrap_or(0.0),
            rl: s["rl"].as_f64(), mask: p.u8s(&s["mask"]).ok_or("hasil: mask")?, st: st_dari(&s["st"]), bangku: Bangku { tot: bf("tot"), ore: bf("ore"), rv: bf("rv"), pc: bf("pc"), tb: bf("tb") } });
    }
    for c in v["kandidat"].as_array().cloned().unwrap_or_default() {
        k.kandidat.push(Kandidat { rl: c["rl"].as_f64().unwrap_or(0.0), komp: c["komp"].as_u64().unwrap_or(0) as usize, sel: c["sel"].as_u64().unwrap_or(0) as usize, st: st_dari(&c["st"]), tak_layak: c["takLayak"].as_bool().unwrap_or(false) });
    }
    Ok((k, v["shellPilih"].as_i64().unwrap_or(-1)))
}
