//! Data referensi project (`work.md`): permukaan DTM dan wireframe geologi, titik survey, string.
use crate::berkas::{P3, Ruas};
use crate::js;
use crate::mesh::Mesh;
use crate::model::{baca_ta, ta};
use crate::pilih::{hex, rgb};
use crate::spasial::Garis;
use crate::titik::Titik;
use serde_json::{Map, Value, json};
use std::sync::Arc;

pub const PALET_MODEL: [&str; 8] = ["#d9480f", "#9c36b5", "#1098ad", "#e67700", "#2f9e44", "#c2255c", "#5f3dc4", "#495057"];
pub const PALET_TITIK: [&str; 12] = ["#e03131", "#1971c2", "#2f9e44", "#f08c00", "#9c36b5", "#0c8599", "#c2255c", "#5c940d", "#862e9c", "#364fc7", "#d9480f", "#087f5b"];
pub const PALET_STRING: [&str; 8] = ["#1c7ed6", "#e8590c", "#2b8a3e", "#ae3ec9", "#f59f00", "#0b7285", "#c92a2a", "#5c7cfa"];

/// Permukaan (`jenis: surf`) atau wireframe geologi.
#[derive(Debug, Clone)]
pub struct Muka {
    pub m: Arc<Mesh>,
    pub warna: [u8; 3],
    pub op: f64,
    pub tampak: bool,
    pub permukaan: bool,
    /// bidang lain yang ditulis HTML (gabungan Topo × Pit, survei, …), dipertahankan apa adanya
    pub lain: Map<String, Value>,
}
#[derive(Debug, Clone)]
pub struct Survei {
    pub t: Arc<Titik>,
    pub warna: [u8; 3],
    pub besar: f64,
    pub tampak: bool,
    pub label: bool,
    /// kolom yang mewarnai titik; kosong = satu warna
    pub menurut: String,
    pub lain: Map<String, Value>,
}
#[derive(Debug, Clone)]
pub struct Tali {
    pub nama: String,
    pub g: Arc<Vec<Ruas>>,
    pub warna: [u8; 3],
    pub tebal: f64,
    pub tampak: bool,
    pub lain: Map<String, Value>,
}
impl Tali {
    pub fn n_titik(&self) -> usize {
        self.g.iter().map(|r| r.p.len()).sum()
    }
    pub fn garis(&self) -> Garis {
        self.g.iter().map(|r| r.p.clone()).collect()
    }
}
#[derive(Debug, Clone, Default)]
pub struct Rujukan {
    pub muka: Vec<Muka>,
    pub titik: Vec<Survei>,
    pub tali: Vec<Tali>,
    /// butir yang tidak terbaca (beserta daftarnya) dan bidang yang tidak dikenal, disimpan lagi apa adanya
    asing: Vec<(&'static str, Value)>,
    lain: Map<String, Value>,
}

fn warna_dari(v: &Value, bawaan: &str) -> [u8; 3] {
    rgb(v.as_str().unwrap_or(bawaan))
}
fn sisa(v: &Value, dikenal: &[&str]) -> Map<String, Value> {
    v.as_object().into_iter().flatten().filter(|(k, _)| !dikenal.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()
}
fn gabung(mut o: Value, lain: &Map<String, Value>) -> Value {
    lain.iter().for_each(|(k, v)| o[k] = v.clone());
    o
}
fn f64s(v: impl Iterator<Item = f64>) -> Value {
    ta("Float64Array", &v.flat_map(f64::to_le_bytes).collect::<Vec<u8>>())
}

impl Muka {
    pub fn baru(m: Mesh, permukaan: bool, urut: usize) -> Muka {
        Muka { m: Arc::new(m), warna: rgb(PALET_MODEL[urut % 8]), op: 0.55, tampak: true, permukaan, lain: Map::new() }
    }
    fn dari_json(v: &Value) -> Result<Muka, String> {
        let p = baca_ta(&v["v"])?;
        let t: Vec<u32> = baca_ta(&v["t"])?.into_iter().map(|x| x as u32).collect();
        let v3: Vec<P3> = p.as_chunks().0.to_vec();
        let t3: Vec<[u32; 3]> = t.as_chunks().0.to_vec();
        if t3.iter().flatten().any(|&k| k as usize >= v3.len()) {
            return Err("indeks segitiga di luar jumlah titik".into());
        }
        Ok(Muka {
            m: Arc::new(Mesh { nama: v["name"].as_str().unwrap_or("").into(), v: v3, t: t3, buang: 0 }),
            warna: warna_dari(&v["col"], PALET_MODEL[0]),
            op: v["op"].as_f64().unwrap_or(0.55),
            tampak: v["vis"] != false,
            permukaan: v["jenis"] == "surf",
            lain: sisa(v, &["name", "v", "t", "nv", "nt", "col", "op", "vis", "jenis"]),
        })
    }
    fn ke_json(&self) -> Value {
        let m = &self.m;
        let t: Vec<u8> = m.t.iter().flatten().flat_map(|k| k.to_le_bytes()).collect();
        let o = json!({"name": m.nama, "v": f64s(m.v.iter().flatten().copied()), "t": ta("Uint32Array", &t), "nv": m.v.len(), "nt": m.t.len(),
            "col": hex(self.warna), "op": js::nilai(self.op), "vis": self.tampak, "jenis": if self.permukaan { "surf" } else { "geo" }});
        gabung(o, &self.lain)
    }
}
impl Survei {
    pub fn baru(t: Titik, urut: usize) -> Survei {
        let menurut = t.kategori.keys().next().cloned().unwrap_or_default();
        Survei { warna: rgb(PALET_TITIK[urut % 12]), besar: 6.0, tampak: true, label: t.x.len() <= 400, menurut, t: Arc::new(t), lain: Map::new() }
    }
    fn dari_json(v: &Value) -> Result<Survei, String> {
        let [x, y, z] = ["x", "y", "z"].map(|k| baca_ta(&v[k]));
        let (x, y, z) = (x?, y?, z?);
        let n = x.len();
        let teks = |v: &Value| -> Vec<String> { v.as_array().into_iter().flatten().map(|t| t.as_str().map_or_else(|| if t.is_null() { String::new() } else { t.to_string() }, Into::into)).chain(std::iter::repeat(String::new())).take(n).collect() };
        if y.len() != n || z.len() != n {
            return Err("jumlah koordinat titik survey tidak cocok".into());
        }
        let kategori = v["cats"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|c| (c.to_string(), teks(&v["cv"][c]))).collect();
        Ok(Survei {
            t: Arc::new(Titik { nama: v["name"].as_str().unwrap_or("").into(), x, y, z, id: teks(&v["id"]), kategori, catatan: v["note"].as_str().unwrap_or("").into() }),
            warna: warna_dari(&v["col"], PALET_TITIK[0]),
            besar: v["size"].as_f64().unwrap_or(6.0),
            tampak: v["vis"] != false,
            label: v["lab"] == true,
            menurut: v["by"].as_str().unwrap_or("").into(),
            lain: sisa(v, &["name", "x", "y", "z", "id", "cats", "cv", "n", "note", "vis", "col", "size", "lab", "by"]),
        })
    }
    fn ke_json(&self) -> Value {
        let t = &self.t;
        let o = json!({"name": t.nama, "x": js::larik(&t.x), "y": js::larik(&t.y), "z": js::larik(&t.z), "id": t.id,
            "cats": t.kategori.keys().collect::<Vec<_>>(), "cv": t.kategori, "n": t.x.len(), "note": t.catatan, "vis": self.tampak,
            "col": hex(self.warna), "size": js::nilai(self.besar), "lab": self.label, "by": self.menurut});
        gabung(o, &self.lain)
    }
}
impl Tali {
    pub fn baru(nama: &str, g: Vec<Ruas>, urut: usize) -> Tali {
        Tali { nama: nama.into(), g: Arc::new(g), warna: rgb(PALET_STRING[urut % 8]), tebal: 3.0, tampak: true, lain: Map::new() }
    }
    fn dari_json(v: &Value) -> Result<Tali, String> {
        let [x, y, z] = ["x", "y", "z"].map(|k| baca_ta(&v[k]));
        let (x, y, z) = (x?, y?, z?);
        if y.len() != x.len() || z.len() != x.len() {
            return Err("jumlah koordinat string tidak cocok".into());
        }
        let sn = v["sn"].as_array();
        let (mut g, mut c) = (vec![], vec![]);
        for i in 0..=x.len() {
            if i < x.len() && x[i].is_finite() {
                c.push([x[i], y[i], z[i]]);
            } else if !c.is_empty() {
                g.push(Ruas { sn: sn.and_then(|s| s.get(g.len())).and_then(Value::as_f64).filter(|n| *n != 0.0), p: std::mem::take(&mut c) });
            }
        }
        Ok(Tali {
            nama: v["name"].as_str().unwrap_or("").into(),
            g: Arc::new(g),
            warna: warna_dari(&v["col"], PALET_STRING[0]),
            tebal: v["lw"].as_f64().unwrap_or(3.0),
            tampak: v["vis"] != false,
            lain: sisa(v, &["name", "sn", "x", "y", "z", "ns", "np", "col", "vis", "lw"]),
        })
    }
    fn ke_json(&self) -> Value {
        // tiap string ditutup NaN, seperti HTML
        let kol = |k: usize| self.g.iter().flat_map(move |r| r.p.iter().map(move |p| p[k]).chain([f64::NAN]));
        let z: Vec<u8> = kol(2).flat_map(|v| (v as f32).to_le_bytes()).collect();
        let sn: Vec<Value> = self.g.iter().map(|r| js::nilai(r.sn.unwrap_or(0.0))).collect();
        let o = json!({"name": self.nama, "sn": sn, "x": f64s(kol(0)), "y": f64s(kol(1)), "z": ta("Float32Array", &z), "ns": self.g.len(), "np": self.n_titik(),
            "col": hex(self.warna), "vis": self.tampak, "lw": js::nilai(self.tebal)});
        gabung(o, &self.lain)
    }
}

impl Rujukan {
    /// Bagian yang tidak terbaca dilewati dan dilaporkan.
    pub fn dari_json(v: &Value) -> (Rujukan, Vec<String>) {
        let mut galat = vec![];
        let mut asing = vec![];
        fn semua<T>(v: &Value, k: &'static str, galat: &mut Vec<String>, asing: &mut Vec<(&'static str, Value)>, f: impl Fn(&Value) -> Result<T, String>) -> Vec<T> {
            let mut o = vec![];
            for x in v[k].as_array().into_iter().flatten() {
                match f(x) {
                    Ok(t) => o.push(t),
                    Err(e) => {
                        galat.push(format!("{}: {e}", x["name"].as_str().unwrap_or("?")));
                        asing.push((k, x.clone()));
                    }
                }
            }
            o
        }
        let (g, a) = (&mut galat, &mut asing);
        let (muka, titik, tali) = (semua(v, "models", g, a, Muka::dari_json), semua(v, "pts", g, a, Survei::dari_json), semua(v, "str", g, a, Tali::dari_json));
        (Rujukan { muka, titik, tali, asing, lain: sisa(v, &["models", "pts", "str"]) }, galat)
    }
    pub fn kosong(&self) -> bool {
        self.muka.is_empty() && self.titik.is_empty() && self.tali.is_empty() && self.asing.is_empty()
    }
    pub fn ke_json(&self) -> Value {
        let mut o = json!({"str": self.tali.iter().map(Tali::ke_json).collect::<Vec<_>>(), "models": self.muka.iter().map(Muka::ke_json).collect::<Vec<_>>(), "pts": self.titik.iter().map(Survei::ke_json).collect::<Vec<_>>()});
        for (k, v) in &self.asing {
            o[*k].as_array_mut().unwrap().push(v.clone());
        }
        gabung(o, &self.lain)
    }
}
