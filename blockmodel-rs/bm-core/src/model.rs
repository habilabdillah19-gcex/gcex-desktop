//! Block model di memori dan bentuk simpanannya (`work.bx`, larik bertipe `{__ta, b}` seperti HTML).
use crate::js;
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use indexmap::IndexMap;
use serde_json::{Map, Value, json};
use std::borrow::Cow;
use std::collections::HashMap;

pub const KOSONG: u16 = 65535;
/// di atas ini isi blok tidak ikut disimpan di project, hanya nama file sumbernya (`SA.BIG`)
pub const BESAR: usize = 1_000_000;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kategori {
    pub kode: Vec<u16>,
    pub kamus: Vec<String>,
    pub jumlah: Vec<usize>,
}
impl Kategori {
    pub fn teks(&self, i: usize) -> Option<&str> {
        self.kamus.get(self.kode[i] as usize).map(String::as_str)
    }
}

/// Urutan teks JS (`<` pada string): per satuan UTF-16.
fn urut_js(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// Atribut teks → kode; kamus diurutkan. Paling banyak 65.000 teks berbeda, sisanya dianggap kosong.
pub fn buat_kategori<'a>(n: usize, teks: impl Fn(usize) -> Option<Cow<'a, str>>) -> Kategori {
    let mut no: HashMap<Cow<'a, str>, u16> = HashMap::new();
    let (mut d, mut c) = (Vec::<String>::new(), Vec::<usize>::new());
    let mut kode = vec![KOSONG; n];
    for (i, k) in kode.iter_mut().enumerate() {
        let Some(t) = teks(i).filter(|t| !t.is_empty()) else { continue };
        let j = match no.get(&t) {
            Some(&j) => j,
            None if d.len() >= 65000 => continue,
            None => {
                d.push(t.to_string());
                c.push(0);
                no.insert(t, d.len() as u16 - 1);
                d.len() as u16 - 1
            }
        };
        *k = j;
        c[j as usize] += 1;
    }
    let mut o: Vec<usize> = (0..d.len()).collect();
    o.sort_by(|&a, &b| urut_js(&d[a], &d[b]));
    let mut baru = vec![0u16; d.len()];
    o.iter().enumerate().for_each(|(q, &a)| baru[a] = q as u16);
    kode.iter_mut().filter(|k| **k != KOSONG).for_each(|k| *k = baru[*k as usize]);
    Kategori { kode, kamus: o.iter().map(|&a| std::mem::take(&mut d[a])).collect(), jumlah: o.iter().map(|&a| c[a]).collect() }
}

/// Rotasi bearing (`bmrot.js`): 90 = tidak diputar.
#[derive(Debug, Clone, PartialEq)]
pub struct Rotasi {
    pub b: f64,
    pub ex: [f64; 2],
    pub ey: [f64; 2],
    /// titik putar bila koordinat file lokal
    pub putar: Option<[f64; 2]>,
}
impl Rotasi {
    pub fn baru(b: f64) -> Rotasi {
        let r = b * (std::f64::consts::PI / 180.0);
        let (s, c) = (crate::jsmath::sin(r), crate::jsmath::cos(r));
        Rotasi { b, ex: [s, c], ey: [-c, s], putar: None }
    }
}
pub fn norm_bearing(b: f64) -> f64 {
    ((b % 360.0) + 360.0) % 360.0
}

#[derive(Debug, Clone, Default)]
pub struct Model {
    pub nama: String,
    pub n: usize,
    /// pusat blok, koordinat lapangan
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub sx: Vec<f32>,
    pub sy: Vec<f32>,
    pub sz: Vec<f32>,
    pub num: IndexMap<String, Vec<f32>>,
    pub kat: IndexMap<String, Kategori>,
    /// sisi datar terkecil
    pub s0: f64,
    /// batas pusat blok: x0 x1 y0 y1 z0 z1
    pub ext: [f64; 6],
    pub ukuran: String,
    pub awas: Option<String>,
    pub rot: Option<Rotasi>,
    pub mdl: Value,
    pub src: Value,
}

pub fn ukuran_teks(x: f64, y: f64, z: f64) -> String {
    format!("{}×{}×{}", js::angka(x), js::angka(y), js::angka(z))
}

pub fn ta(jenis: &str, b: &[u8]) -> Value {
    json!({"__ta": jenis, "b": B64.encode(b)})
}
/// Larik angka JSON biasa atau `{__ta, b}` berjenis apa pun.
pub fn baca_ta(v: &Value) -> Result<Vec<f64>, String> {
    if let Some(a) = v.as_array() {
        return Ok(a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect());
    }
    let b = B64.decode(v["b"].as_str().ok_or("larik tidak dikenal")?).map_err(|e| e.to_string())?;
    macro_rules! ubah {
        ($t:ty) => {
            b.as_chunks().0.iter().map(|c| <$t>::from_le_bytes(*c) as f64).collect()
        };
    }
    Ok(match v["__ta"].as_str() {
        Some("Float64Array") => ubah!(f64),
        Some("Float32Array") => ubah!(f32),
        Some("Uint32Array") => ubah!(u32),
        Some("Int32Array") => ubah!(i32),
        Some("Uint16Array") => ubah!(u16),
        Some("Uint8Array") => ubah!(u8),
        _ => return Err("jenis larik tidak dikenal".into()),
    })
}
macro_rules! larik {
    ($tulis:ident, $baca:ident, $t:ty, $nama:literal) => {
        fn $tulis(v: &[$t]) -> Value {
            ta($nama, &v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
        }
        fn $baca(v: &Value, n: usize) -> Result<Vec<$t>, String> {
            if let Some(a) = v.as_array() {
                let r: Vec<$t> = a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN) as $t).collect();
                return if r.len() == n { Ok(r) } else { Err("jumlah blok tidak cocok".into()) };
            }
            let b = v.get("b").and_then(Value::as_str).filter(|_| v["__ta"] == $nama).ok_or("larik block model tidak dikenal")?;
            let b = B64.decode(b).map_err(|e| e.to_string())?;
            let r: Vec<$t> = b.as_chunks().0.iter().map(|c| <$t>::from_le_bytes(*c)).collect();
            if r.len() == n { Ok(r) } else { Err("jumlah blok tidak cocok".into()) }
        }
    };
}
larik!(tulis_f64, baca_f64, f64, "Float64Array");
larik!(tulis_f32, baca_f32, f32, "Float32Array");
larik!(tulis_u16, baca_u16, u16, "Uint16Array");

impl Model {
    /// Batas pusat blok dan sisi terkecil. Blok tanpa ukuran dilewati.
    pub fn hitung_batas(&mut self) {
        let mut e = [1e18, -1e18, 1e18, -1e18, 1e18, -1e18];
        let mut s0 = f64::INFINITY;
        for i in 0..self.n {
            if self.sx[i] > 0.0 {
                s0 = s0.min(self.sx[i] as f64).min(self.sy[i] as f64);
                for (k, v) in [self.x[i], self.y[i], self.z[i]].into_iter().enumerate() {
                    e[2 * k] = f64::min(e[2 * k], v);
                    e[2 * k + 1] = f64::max(e[2 * k + 1], v);
                }
            }
        }
        self.s0 = s0;
        self.ext = e;
    }
    /// Titik lapangan di kerangka model, tempat semua blok sejajar sumbu; tanpa rotasi titiknya tidak berubah
    pub fn ke_model(&self, p: [f64; 2]) -> [f64; 2] {
        let Some(r) = &self.rot else { return p };
        let (x, y) = (p[0] - self.ext[0], p[1] - self.ext[2]);
        [x * r.ex[0] + y * r.ex[1], x * r.ey[0] + y * r.ey[1]]
    }
    /// Kebalikan `ke_model`
    pub fn ke_lapangan(&self, p: [f64; 2]) -> [f64; 2] {
        let Some(r) = &self.rot else { return p };
        [self.ext[0] + p[0] * r.ex[0] + p[1] * r.ey[0], self.ext[2] + p[0] * r.ex[1] + p[1] * r.ey[1]]
    }
    /// Pusat blok di kerangka model
    pub fn pusat(&self, i: usize) -> [f64; 2] {
        self.ke_model([self.x[i], self.y[i]])
    }
    pub fn volume(&self, i: usize) -> f64 {
        self.sx[i] as f64 * self.sy[i] as f64 * self.sz[i] as f64
    }
    pub fn atribut(&self) -> impl Iterator<Item = &String> {
        self.num.keys().chain(self.kat.keys())
    }
    /// Ditulis bila blok jauh dari data lain di project.
    pub fn tambah_awas(&mut self, t: &str) {
        self.awas = Some(match self.awas.take() {
            Some(a) => format!("{a} {t}"),
            None => t.into(),
        });
    }

    /// Nilai yang tidak mungkin benar atau membuat tonase hilang; diperiksa saat block model dibaca.
    pub fn periksa_data(&self) -> Vec<String> {
        let mut o = vec![];
        let persen = |a: &str| ["pct", "perc", "%"].iter().any(|p| a.contains(p)) || (["cu", "pb", "zn", "fe", "mn", "ni"].iter().any(|p| a.starts_with(p)) && crate::satuan::el_unit(a, &Default::default()) == "%");
        for (nama, v) in self.num.iter().filter(|(n, _)| persen(&n.to_lowercase())) {
            let (n, maks) = v.iter().filter(|v| **v > 100.0 && v.is_finite()).fold((0, 0f32), |s, v| (s.0 + 1, s.1.max(*v)));
            if n > 0 {
                o.push(format!("{nama}: {} blok bernilai di atas 100 (maks. {}) padahal satuannya %. Kemungkinan ppm dan % tercampur; periksa assay-nya.", js::ribuan(n), js::angka((maks as f64).round())));
            }
        }
        let u = crate::pilih::Atur::bawaan(self);
        let lo = crate::setelan::Setelan::dari(&u, self).kelas.iter().filter_map(|k| k.lo).fold(f64::INFINITY, f64::min);
        if let Some(a) = self.num.get(u.utama(self)).filter(|_| !u.sg_kol.is_empty()) {
            let sg = u.sg_blok(self);
            let (n, vol) = (0..self.n).filter(|&i| a[i] as f64 >= lo && sg(i) <= 0.0).fold((0, 0.0), |s, i| (s.0 + 1, s.1 + self.volume(i)));
            if n > 0 {
                o.push(format!("{} blok {} ≥ {} ({} m³) ber-SG 0 di kolom {}: tonasenya nol dan tidak menjadi dig block.", js::ribuan(n), u.utama(self), js::angka(lo), js::to_fixed(vol, 1), u.sg_kol));
            }
        }
        o
    }

    /// `work.bx`
    pub fn ke_json(&self) -> Value {
        if self.n > BESAR {
            return json!({"big": 1, "name": self.nama, "n": self.n, "file": self.mdl.get("file"), "flt": self.mdl.get("flt"), "src": self.src});
        }
        let num: Map<String, Value> = self.num.iter().map(|(k, v)| (k.clone(), tulis_f32(v))).collect();
        let kat: Map<String, Value> = self.kat.iter().map(|(k, v)| (k.clone(), json!({"codes": tulis_u16(&v.kode), "dict": v.kamus, "cnt": v.jumlah}))).collect();
        let mut o = json!({
            "name": self.nama, "n": self.n, "x": tulis_f64(&self.x), "y": tulis_f64(&self.y), "z": tulis_f64(&self.z),
            "sx": tulis_f32(&self.sx), "sy": tulis_f32(&self.sy), "sz": tulis_f32(&self.sz), "num": num, "cat": kat,
            "s0": js::nilai(self.s0), "ext": js::larik(&self.ext), "sizes": self.ukuran,
        });
        if let Some(r) = &self.rot {
            let p = r.putar.map_or([Value::Null, Value::Null], |p| p.map(js::nilai));
            o["rot"] = json!({"b": js::nilai(r.b), "ex": r.ex, "ey": r.ey, "mode": if r.putar.is_some() { "lokal" } else { "dunia" }, "px": p[0], "py": p[1]});
        }
        for (k, v) in [("mdl", &self.mdl), ("src", &self.src)] {
            if v.is_object() {
                o[k] = v.clone();
            }
        }
        if let Some(a) = &self.awas {
            o["warn"] = json!(a);
        }
        o
    }

    pub fn dari_json(v: &Value) -> Result<Model, String> {
        let n = v["n"].as_u64().ok_or("block model di project tidak lengkap")? as usize;
        let teks = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let mut m = Model {
            nama: teks("name"),
            n,
            x: baca_f64(&v["x"], n)?,
            y: baca_f64(&v["y"], n)?,
            z: baca_f64(&v["z"], n)?,
            sx: baca_f32(&v["sx"], n)?,
            sy: baca_f32(&v["sy"], n)?,
            sz: baca_f32(&v["sz"], n)?,
            ukuran: teks("sizes"),
            awas: v["warn"].as_str().map(Into::into),
            mdl: v["mdl"].clone(),
            src: v["src"].clone(),
            ..Default::default()
        };
        for (k, a) in v["num"].as_object().into_iter().flatten() {
            m.num.insert(k.clone(), baca_f32(a, n)?);
        }
        for (k, a) in v["cat"].as_object().into_iter().flatten() {
            let kamus: Vec<String> = a["dict"].as_array().into_iter().flatten().map(|t| t.as_str().unwrap_or("").into()).collect();
            let mut kode = baca_u16(&a["codes"], n)?;
            // kode di luar kamus (berkas rusak) dianggap kosong
            kode.iter_mut().filter(|c| **c as usize >= kamus.len()).for_each(|c| *c = KOSONG);
            let jumlah = a["cnt"].as_array().into_iter().flatten().map(|c| c.as_u64().unwrap_or(0) as usize).chain(std::iter::repeat(0)).take(kamus.len()).collect();
            m.kat.insert(k.clone(), Kategori { kode, kamus, jumlah });
        }
        m.hitung_batas();
        let r = &v["rot"];
        if let Some(b) = r["b"].as_f64() {
            let mut q = Rotasi::baru(b);
            q.putar = r["px"].as_f64().zip(r["py"].as_f64()).map(|(x, y)| [x, y]);
            m.rot = Some(q);
        }
        Ok(m)
    }
}
