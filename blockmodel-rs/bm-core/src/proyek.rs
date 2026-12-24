//! Isi satu project. `data` = data spasial dan bor, `work` = pekerjaan (dig block, as-mined, tampilan, …). Keduanya disimpan
//! sebagai JSON berurutan: bidang yang belum dikenal native ikut tersimpan apa adanya.
use crate::{json, js};
use serde_json::{Map, Value, json};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Proyek {
    pub nama: String,
    /// waktu simpan data (ISO)
    pub tanggal: String,
    pub data: Arc<Value>,
    pub work: Arc<Value>,
}

/// File sumber block model yang tercatat di project.
#[derive(Debug, Clone, PartialEq)]
pub struct Sumber {
    pub nama: String,
    pub ukuran: u64,
}

impl Proyek {
    pub fn baru(nama: String, tanggal: String, mut data: Value, work: Value) -> Proyek {
        bersih_koordinat(&mut data);
        let work = if work.is_object() { work } else { json!({}) };
        Proyek { nama, tanggal, data: Arc::new(data), work: Arc::new(work) }
    }

    /// Berkas `.dh3d` (`SA.openProjFile`).
    pub fn dari_dh3d(t: &str) -> Result<Proyek, String> {
        let mut v = json::baca(t)?;
        if json::teks(&v, "format") != "dh3d-project" || !v["data"].is_object() {
            return Err("bukan file proyek GC-Ex (.dh3d)".into());
        }
        let nama = json::teks(&v, "name").to_string();
        if nama.is_empty() {
            return Err("nama proyek tidak ada di file".into());
        }
        Ok(Proyek::baru(nama, json::teks(&v, "date").into(), v["data"].take(), v["work"].take()))
    }

    pub fn ke_dh3d(&self) -> String {
        format!(
            r#"{{"format":"dh3d-project","version":1,"name":{},"date":{},"data":{},"work":{}}}"#,
            json::tulis(&json!(self.nama)),
            json::tulis(&json!(self.tanggal)),
            json::tulis(&self.data),
            json::tulis(&self.work)
        )
    }

    /// `FP.workObj`: pekerjaan yang masuk `gcex_project.json`. Block model tidak ikut; ia dibaca ulang dari file sumbernya.
    pub fn kerja_folder(&self) -> Value {
        let mut w = (*self.work).clone();
        let src = w.pointer("/bx/src").filter(|s| s.is_object()).cloned();
        if let Some(o) = w.as_object_mut() {
            for k in ["date", "bx", "bm"] {
                o.shift_remove(k);
            }
            if let Some(s) = src {
                o.insert("src".into(), s);
            }
        }
        w
    }

    /// Pekerjaan dari cadangan dipasang; block model (dan model referensi bila cadangan tidak memuatnya) tidak berubah.
    pub fn pasang_kerja(&mut self, mut w: Value) {
        if let Some(o) = w.as_object_mut() {
            for k in ["bx", "bm", "md"] {
                if k != "md" {
                    o.shift_remove(k);
                }
                if !o.contains_key(k)
                    && let Some(v) = self.work.get(k)
                {
                    o.insert(k.into(), v.clone());
                }
            }
            if !o.get("dg").is_some_and(Value::is_array) {
                o.insert("dg".into(), json!([]));
            }
            self.work = Arc::new(w);
        }
    }

    pub fn sumber(&self) -> Option<Sumber> {
        let s = self.work.pointer("/bx/src").filter(|s| s.is_object()).or_else(|| self.work.get("src"))?;
        let nama = json::teks(s, "name");
        (!nama.is_empty()).then(|| Sumber { nama: nama.into(), ukuran: json::bulat(s, "size").max(0) as u64 })
    }

    /// Block model > 1 juta blok: isinya tidak ikut di `.dh3d`, jadi `.prj` wajib membawa file sumbernya.
    pub fn bm_besar(&self) -> bool {
        self.work.pointer("/bx/big").is_some_and(|b| b.as_i64() == Some(1) || b.as_bool() == Some(true))
    }

    pub fn site(&self) -> &str {
        json::teks(&self.work, "site")
    }
    pub fn setel_site(&mut self, s: &str) {
        let s: String = s.trim().chars().take(80).collect();
        if s != self.site() {
            Arc::make_mut(&mut self.work)["site"] = s.into();
        }
    }

    /// Keterangan singkat isi project untuk daftar dan panel Properti.
    pub fn ringkasan(&self) -> Vec<(&'static str, String)> {
        let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_array).map_or(0, Vec::len);
        let flitch_db = n(&self.work, "dg");
        let mut r = vec![
            ("Block model", self.work.get("bxName").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or("-").to_string()),
            ("Titik topografi", ribuan(n(&self.data, "topoData"))),
            ("Titik desain pit", ribuan(n(&self.data, "pitData"))),
            ("String dig block", ribuan(flitch_db)),
        ];
        if let Some(m) = self.work.get("md") {
            r.push(("Model referensi", ribuan(n(m, "models") + n(m, "pts") + n(m, "str"))));
        }
        r
    }
}

pub fn ribuan(n: usize) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push('.');
        }
        o.push(c);
    }
    o
}
/// Ukuran berkas gaya `uk()` sambung.js.
pub fn ukuran(b: u64) -> String {
    let f = b as f64;
    if b >= 1 << 30 {
        format!("{} GB", js::to_fixed(f / 1_073_741_824.0, 2))
    } else if b >= 1 << 20 {
        format!("{} MB", js::to_fixed(f / 1_048_576.0, 1))
    } else {
        format!("{} KB", js::to_fixed(f / 1024.0, 0))
    }
}

fn koord_ok(x: f64, y: f64, z: f64) -> bool {
    x.is_finite() && y.is_finite() && x.abs() < 1e8 && y.abs() < 1e8 && (x.abs() > 1e-3 || y.abs() > 1e-3) && !(z.is_finite() && z.abs() >= 1e6)
}

/// `SA.bersihD`: titik topografi / pit berkoordinat rusak dibuang; jangkar area dihitung ulang bila ikut rusak.
fn bersih_koordinat(d: &mut Value) {
    // isFinite(null) benar di JS (null → 0); bidang yang tidak ada = NaN
    let f = |p: &Value, i: usize| match p.get(i) {
        Some(Value::Null) => 0.0,
        Some(v) => v.as_f64().unwrap_or(f64::NAN),
        None => f64::NAN,
    };
    let mut a = [1e18, -1e18, 1e18, -1e18, 1e18, -1e18];
    for k in ["topoData", "pitData"] {
        let Some(l) = d.get_mut(k).and_then(Value::as_array_mut) else { continue };
        l.retain(|p| {
            if !p.is_array() {
                return true;
            }
            let c = [f(p, 0), f(p, 1), f(p, 2)];
            if !koord_ok(c[0], c[1], c[2]) {
                return false;
            }
            for i in 0..3 {
                if c[i].is_finite() {
                    a[2 * i] = f64::min(a[2 * i], c[i]);
                    a[2 * i + 1] = f64::max(a[2 * i + 1], c[i]);
                }
            }
            true
        });
    }
    if let Some(j) = d.get("anch").filter(|j| j.is_array()) {
        let rusak = !(koord_ok(f(j, 0), f(j, 2), f64::NAN) && koord_ok(f(j, 1), f(j, 3), f64::NAN));
        if rusak && a[0] < 1e17 {
            if a[4] > 1e17 {
                (a[4], a[5]) = (0.0, 100.0);
            }
            d["anch"] = a.iter().map(|x| json!(x)).collect();
        }
    }
}

/// Data spasial kosong, dipakai bila `gcex_data.json` hilang dan pengguna memilih tetap membuka.
pub fn data_kosong(nama: &str) -> Value {
    let mut o = Map::new();
    o.insert("name".into(), nama.into());
    for k in ["collars", "surveys", "elements", "asCat", "assays", "geoCat", "geoRows"] {
        o.insert(k.into(), json!([]));
    }
    o.insert("benchmap".into(), json!({}));
    o.insert("topoData".into(), json!([]));
    o.insert("pitData".into(), json!([]));
    Value::Object(o)
}
