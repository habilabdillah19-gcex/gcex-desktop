//! Pembaca berkas `.owproj` (SQLite) buatan Ore Works versi HTML.
//!
//! Struktur (lihat `urai()` di Ore_Works_*.html):
//! - `info(k, v)`            : metadata teks (nama, origin, ...)
//! - `bagian(k, z, v)`       : satu JSON per bagian project; `z=1` berarti deflate-raw
//! - `biner(id, y, n, z, v)` : larik angka / teks. `y = "kolam:<TipeArray>"` adalah potongan
//!   kolam yang digabung berurutan `n`; `y = "s"` teks panjang; selain itu satu larik bertipe.
//!
//! Di dalam JSON, rujukan ke biner ditulis sebagai objek khusus:
//! `{$p:tipe,o,n,a}` potongan kolam, `{$b:id}` satu baris biner, `{$s:id}` teks,
//! `{$ta:tipe,d:[..]}` larik kecil, `{$t:kolom,c,m,p,n}` tabel kolumnar.

use anyhow::{anyhow, bail, Context, Result};
use flate2::read::DeflateDecoder;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value as J;
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::Path;

/// Nilai hasil dekode: seperti JSON, ditambah larik angka padat.
#[derive(Debug, Clone)]
pub enum V {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<V>),
    Obj(BTreeMap<String, V>),
    /// larik angka (dari Float64Array, Int32Array, dll.); NaN = kosong
    Angka(Vec<f64>),
}

impl V {
    /// Dari JSON polos (tanpa rujukan biner), mis. dataset hasil impor yang belum disimpan.
    pub fn dari_json(j: &J) -> V {
        match j {
            J::Null => V::Null,
            J::Bool(b) => V::Bool(*b),
            J::Number(n) => V::Num(n.as_f64().unwrap_or(f64::NAN)),
            J::String(s) => V::Str(s.clone()),
            J::Array(a) => V::Arr(a.iter().map(V::dari_json).collect()),
            J::Object(o) => V::Obj(o.iter().map(|(k, v)| (k.clone(), V::dari_json(v))).collect()),
        }
    }
    /// Ke JSON polos (urutan kunci objek menurut abjad; `Angka` menjadi larik, NaN = null).
    pub fn ke_json(&self) -> J {
        // seperti JSON.stringify: bilangan bulat tanpa ".0"
        let n = |x: f64| {
            if x.fract() == 0.0 && x.abs() < 9.0e15 {
                J::Number((x as i64).into())
            } else {
                serde_json::Number::from_f64(x).map(J::Number).unwrap_or(J::Null)
            }
        };
        match self {
            V::Null => J::Null,
            V::Bool(b) => J::Bool(*b),
            V::Num(x) => n(*x),
            V::Str(s) => J::String(s.clone()),
            V::Arr(a) => J::Array(a.iter().map(V::ke_json).collect()),
            V::Obj(o) => J::Object(o.iter().map(|(k, v)| (k.clone(), v.ke_json())).collect()),
            V::Angka(a) => J::Array(a.iter().map(|&x| n(x)).collect()),
        }
    }
    pub fn get(&self, k: &str) -> &V {
        static NULL: V = V::Null;
        match self {
            V::Obj(m) => m.get(k).unwrap_or(&NULL),
            _ => &NULL,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            V::Num(x) => Some(*x),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            V::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            V::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn items(&self) -> &[V] {
        match self {
            V::Arr(a) => a,
            _ => &[],
        }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, V::Null)
    }
    /// Larik angka dari `Angka` atau `Arr` berisi angka / null (null -> NaN).
    pub fn angka(&self) -> Option<Vec<f64>> {
        match self {
            V::Angka(a) => Some(a.clone()),
            V::Arr(a) => Some(a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()),
            _ => None,
        }
    }
}

fn kembang(z: i64, v: Vec<u8>) -> Result<Vec<u8>> {
    if z == 0 {
        return Ok(v);
    }
    let mut out = Vec::with_capacity(v.len() * 4);
    DeflateDecoder::new(&v[..]).read_to_end(&mut out).context("deflate-raw gagal")?;
    Ok(out)
}

fn ke_angka(tipe: &str, u: &[u8]) -> Result<Vec<f64>> {
    macro_rules! baca {
        ($t:ty) => {{
            let w = std::mem::size_of::<$t>();
            if u.len() % w != 0 {
                bail!("panjang biner {} tidak kelipatan {} ({})", u.len(), w, tipe);
            }
            u.chunks_exact(w).map(|c| <$t>::from_le_bytes(c.try_into().unwrap()) as f64).collect()
        }};
    }
    Ok(match tipe {
        "Float64Array" => baca!(f64),
        "Float32Array" => baca!(f32),
        "Int32Array" => baca!(i32),
        "Uint32Array" => baca!(u32),
        "Int16Array" => baca!(i16),
        "Uint16Array" => baca!(u16),
        "Int8Array" => baca!(i8),
        "Uint8Array" | "Uint8ClampedArray" => baca!(u8),
        _ => bail!("tipe larik tidak dikenal: {tipe}"),
    })
}

struct Biner {
    y: String,
    n: i64,
    u: Vec<u8>,
}

struct Dekoder {
    b: HashMap<i64, Biner>,
    kolam: HashMap<String, Vec<f64>>,
}

impl Dekoder {
    fn dec(&self, v: &J) -> Result<V> {
        Ok(match v {
            J::Null => V::Null,
            J::Bool(b) => V::Bool(*b),
            J::Number(n) => V::Num(n.as_f64().unwrap_or(f64::NAN)),
            J::String(s) => V::Str(s.clone()),
            J::Array(a) => V::Arr(a.iter().map(|x| self.dec(x)).collect::<Result<_>>()?),
            J::Object(o) => {
                if let Some(t) = o.get("$p").and_then(|x| x.as_str()) {
                    let k = self.kolam.get(t).ok_or_else(|| anyhow!("kolam {t} tidak ada"))?;
                    let (a, n) = (o["o"].as_u64().unwrap_or(0) as usize, o["n"].as_u64().unwrap_or(0) as usize);
                    let s = k.get(a..a + n).ok_or_else(|| anyhow!("potongan kolam {t} {a}+{n} di luar batas"))?;
                    V::Angka(s.to_vec())
                } else if let Some(id) = o.get("$b").and_then(|x| x.as_i64()) {
                    let b = self.b.get(&id).ok_or_else(|| anyhow!("biner #{id} hilang"))?;
                    V::Angka(ke_angka(&b.y, &b.u)?)
                } else if let Some(id) = o.get("$s").and_then(|x| x.as_i64()) {
                    let b = self.b.get(&id).ok_or_else(|| anyhow!("teks #{id} hilang"))?;
                    V::Str(String::from_utf8_lossy(&b.u).into_owned())
                } else if let Some(t) = o.get("$ta").and_then(|x| x.as_str()) {
                    let _ = t;
                    V::Angka(o["d"].as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()).unwrap_or_default())
                } else if let Some(kol) = o.get("$t").and_then(|x| x.as_array()) {
                    self.tabel(o, kol)?
                } else {
                    V::Obj(o.iter().map(|(k, x)| Ok((k.clone(), self.dec(x)?))).collect::<Result<_>>()?)
                }
            }
        })
    }

    /// `{$t:[[kunci],[kunci,sub]...], c:[kolom...], m:[hilang...], p:[[k, 1|indeks]], n}`
    fn tabel(&self, o: &serde_json::Map<String, J>, kol: &[J]) -> Result<V> {
        let n = o["n"].as_u64().unwrap_or(0) as usize;
        let mut out: Vec<BTreeMap<String, V>> = vec![BTreeMap::new(); n];
        if let Some(p) = o.get("p").and_then(|x| x.as_array()) {
            for e in p {
                let k = e[0].as_str().unwrap_or_default().to_string();
                if e[1].as_i64() == Some(1) {
                    out.iter_mut().for_each(|r| {
                        r.insert(k.clone(), V::Obj(BTreeMap::new()));
                    });
                } else if let Some(ix) = e[1].as_array() {
                    for i in ix.iter().filter_map(|x| x.as_u64()) {
                        if let Some(r) = out.get_mut(i as usize) {
                            r.insert(k.clone(), V::Obj(BTreeMap::new()));
                        }
                    }
                }
            }
        }
        let cols = o["c"].as_array().ok_or_else(|| anyhow!("tabel tanpa kolom"))?;
        let miss = o.get("m").and_then(|x| x.as_array());
        for (j, path) in kol.iter().enumerate() {
            let path: Vec<&str> = path.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
            let col = self.dec(&cols[j])?;
            let hilang: std::collections::HashSet<u64> = miss
                .and_then(|m| m.get(j))
                .and_then(|x| x.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_u64()).collect())
                .unwrap_or_default();
            for i in 0..n {
                if hilang.contains(&(i as u64)) {
                    continue;
                }
                let x = match &col {
                    V::Angka(a) => a.get(i).map(|v| if v.is_finite() { V::Num(*v) } else { V::Null }).unwrap_or(V::Null),
                    V::Arr(a) => a.get(i).cloned().unwrap_or(V::Null),
                    _ => V::Null,
                };
                let r = &mut out[i];
                match path.as_slice() {
                    [k] => {
                        r.insert(k.to_string(), x);
                    }
                    [k, s, ..] => {
                        let e = r.entry(k.to_string()).or_insert_with(|| V::Obj(BTreeMap::new()));
                        if let V::Obj(m) = e {
                            m.insert(s.to_string(), x);
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(V::Arr(out.into_iter().map(V::Obj).collect()))
    }
}

/// Isi mentah project: metadata + bagian yang sudah didekode.
pub struct Mentah {
    pub info: BTreeMap<String, String>,
    pub bagian: BTreeMap<String, V>,
}

pub fn baca_owproj(path: &Path) -> Result<Mentah> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("tidak bisa membuka {}", path.display()))?;
    let mut info = BTreeMap::new();
    {
        let mut q = db.prepare("SELECT k, v FROM info").context("bukan berkas .owproj (tabel info tidak ada)")?;
        for r in q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (k, v) = r?;
            info.insert(k, v);
        }
    }
    if info.get("format").map(String::as_str) != Some("owproj") {
        bail!("format berkas bukan owproj");
    }
    let mut b = HashMap::new();
    {
        let mut q = db.prepare("SELECT id, y, n, z, v FROM biner")?;
        for r in q.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i64>>(2)?, r.get::<_, i64>(3)?, r.get::<_, Vec<u8>>(4)?))
        })? {
            let (id, y, n, z, v) = r?;
            b.insert(id, Biner { y, n: n.unwrap_or(0), u: kembang(z, v)? });
        }
    }
    // gabungkan kolam per tipe, urut n
    let mut per: HashMap<String, Vec<&Biner>> = HashMap::new();
    for x in b.values() {
        if let Some(t) = x.y.strip_prefix("kolam:") {
            per.entry(t.to_string()).or_default().push(x);
        }
    }
    let mut kolam = HashMap::new();
    for (t, mut l) in per {
        l.sort_by_key(|x| x.n);
        let mut u = Vec::with_capacity(l.iter().map(|x| x.u.len()).sum());
        l.iter().for_each(|x| u.extend_from_slice(&x.u));
        kolam.insert(t.clone(), ke_angka(&t, &u)?);
    }
    let d = Dekoder { b, kolam };
    let mut bagian = BTreeMap::new();
    let mut q = db.prepare("SELECT k, z, v FROM bagian")?;
    for r in q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, Vec<u8>>(2)?)))? {
        let (k, z, v) = r?;
        let teks = kembang(z, v)?;
        let j: J = serde_json::from_slice(&teks).with_context(|| format!("JSON bagian '{k}' rusak"))?;
        bagian.insert(k.clone(), d.dec(&j).with_context(|| format!("bagian '{k}'"))?);
    }
    Ok(Mentah { info, bagian })
}
