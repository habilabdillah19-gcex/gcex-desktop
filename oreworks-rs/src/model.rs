//! Model data project Ore Works (subset tahap 1): permukaan, wireframe, dataset bor.

use crate::format::{baca_owproj, Mentah, V};
use crate::lapangan::Lapangan;
use anyhow::{anyhow, Result};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JenisPermukaan {
    Topo,
    Pit,
}

impl JenisPermukaan {
    pub fn nama(self) -> &'static str {
        match self {
            JenisPermukaan::Topo => "Topografi",
            JenisPermukaan::Pit => "Desain pit",
        }
    }
    /// warna bawaan (SFK di versi HTML)
    pub fn warna(self) -> [u8; 3] {
        match self {
            JenisPermukaan::Topo => [0xb5, 0xc9, 0x8e],
            JenisPermukaan::Pit => [0x8f, 0xb0, 0xd9],
        }
    }
    pub fn warna_garis(self) -> [u8; 3] {
        match self {
            JenisPermukaan::Topo => [0x4e, 0x3b, 0x26],
            JenisPermukaan::Pit => [0x1a, 0x3c, 0x6e],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Permukaan {
    pub nm: String,
    pub jenis: JenisPermukaan,
    pub on: bool,
    pub warna: [u8; 3],
    pub opasitas: f32,
    /// "elev" = warna menurut ketinggian, selain itu satu warna
    pub warna_elev: bool,
    pub max_e: f64,
    pub max_em: Option<String>,
    /// `kt` HTML: kontur poligon `{on, d, maxE, halus, auto}` (objek utuh, untuk disimpan kembali)
    pub kt: Option<serde_json::Value>,
    /// segitiga tersimpan (permukaan gabungan)
    pub tri: Option<Vec<u32>>,
    /// polyline sumber (E, N, RL)
    pub garis: Vec<Vec<[f64; 3]>>,
    /// permukaan baru yang belum disimpan dengan objek HTML-nya sendiri (mis. topo gabungan);
    /// `None` untuk hasil impor biasa (objeknya dibuat saat disimpan)
    pub baru: Option<std::sync::Arc<serde_json::Value>>,
}

#[derive(Debug, Clone)]
pub struct Wireframe {
    pub nm: String,
    pub on: bool,
    pub warna: [u8; 3],
    pub opasitas: f32,
    /// verteks (E, N, RL) datar
    pub v: Vec<f64>,
    pub t: Vec<u32>,
    /// nama domain analisis (`dom`), kosong = nama berkas
    pub dom: Option<String>,
    /// dipakai di analisis (`useDom`)
    pub use_dom: Option<bool>,
    /// dihapus di sesi ini (dibuang dari berkas saat disimpan)
    pub dihapus: bool,
    /// berapa kali geometrinya diganti berkas baru di sesi ini (⟳ `wiReplace`)
    pub ganti: u32,
    /// solid hasil pemodelan string (`ms` = id model), dibangun ulang dari string
    pub ms: Option<i64>,
    /// wireframe Studio Implisit (sesi; dicocokkan menurut nama saat project dibuka)
    pub im: Option<ImTanda>,
}

/// asal wireframe Studio Implisit (`w.im`, `w.imU2`, `w.imU`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImTanda {
    Dom(i64),
    Union(i64),
    Semua,
    /// solid lapisan ke-n (mode Stratified / Laterit)
    Lapis(usize),
    /// permukaan atap batuan dasar (mode Stratified / Laterit)
    Atap,
}

#[derive(Debug, Clone)]
pub struct Lubang {
    pub id: String,
    /// "EKS", "GC", "CH"
    pub src: String,
    /// titik lintasan relatif terhadap origin project, meter (E, N, RL)
    pub p: Vec<[f64; 3]>,
    /// kadar Au per segmen (NaN = tanpa assay)
    pub au: Vec<f64>,
    /// kampanye dasar (h.kp), bila ada
    pub kp: Option<String>,
    /// RL collar absolut
    pub collar_rl: f64,
    /// kolom tambahan file collar (`h.cx`), urutan seperti berkas
    pub cx: Vec<(String, String)>,
}

impl Lubang {
    pub fn kedalaman(&self) -> f64 {
        self.p.windows(2).map(|w| dist(w[0], w[1])).sum()
    }
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[derive(Debug, Clone)]
pub struct Dataset {
    pub nm: String,
    pub on: bool,
    /// dataset pemetaan (channel) — di versi HTML tidak digambar sebagai lubang bor 3D
    pub pemetaan: bool,
    pub lubang: Vec<Lubang>,
    /// mode impor "append": Hole_ID yang sudah ada di dataset lain tidak ditimpa (`activeHoles`)
    pub append: bool,
    pub n_assay: usize,
    /// dataset hasil impor yang belum disimpan: objek dataset HTML yang akan ditambahkan ke bagian `dataset`
    pub baru: Option<std::sync::Arc<serde_json::Value>>,
    /// interval geologi per Hole_ID (`geo`) dan kolomnya (`gcols`)
    pub geo: std::sync::Arc<IntervalPerLubang>,
    pub gcols: Vec<String>,
    /// interval assay per Hole_ID (`ael`) dan kolom unsurnya (`acols`)
    pub ael: std::sync::Arc<IntervalPerLubang>,
    pub acols: Vec<String>,
    /// kategori kolom geologi (`gcat`: kolom → lith / alt / vein / ...)
    pub gcat: Vec<(String, String)>,
    /// batas deteksi tercatat per unsur (`dlx`)
    pub dlx: Vec<(String, f64)>,
    /// tabel mentah impor tersimpan (`raw`) → bisa dibuka di editor tabel
    pub ada_raw: bool,
    /// nama unsur dan satuan kolom kadar utama bila bukan emas (dari judul kolom di tabel mentah impor)
    pub utama: Option<(String, String)>,
    /// naik tiap kali kampanye / jenis lubang diubah di aplikasi (pemicu bangun ulang 3D)
    pub versi: u64,
}

/// Satu interval tabel bor (`{f, t, v}`).
#[derive(Debug, Clone)]
pub struct Iv {
    pub f: f64,
    pub t: f64,
    pub v: serde_json::Map<String, serde_json::Value>,
}

/// Hole_ID → interval, urutan Hole_ID seperti di berkas.
pub type IntervalPerLubang = Vec<(String, Vec<Iv>)>;

fn interval_dari(v: &V) -> IntervalPerLubang {
    let V::Obj(m) = v else { return Vec::new() };
    m.iter()
        .map(|(id, l)| {
            let iv = l
                .items()
                .iter()
                .map(|q| Iv {
                    f: q.get("f").as_f64().unwrap_or(f64::NAN),
                    t: q.get("t").as_f64().unwrap_or(f64::NAN),
                    v: match q.get("v").ke_json() {
                        serde_json::Value::Object(o) => o,
                        _ => serde_json::Map::new(),
                    },
                })
                .collect();
            (id.clone(), iv)
        })
        .collect()
}

fn teks_list(v: &V) -> Vec<String> {
    v.items().iter().filter_map(|x| x.as_str().map(String::from)).collect()
}

/// Dataset dari objek dataset HTML (`holes[].p` = desimeter relatif origin).
pub fn dataset_dari(d: &V, origin: [f64; 3]) -> Dataset {
    let lubang = d
        .get("holes")
        .items()
        .iter()
        .map(|h| {
            let p = h.get("p").angka().unwrap_or_default();
            Lubang {
                id: h.get("id").as_str().unwrap_or("?").to_string(),
                src: h.get("src").as_str().unwrap_or("").to_string(),
                p: p.chunks_exact(3).map(|c| [c[0] / 10.0, c[1] / 10.0, c[2] / 10.0]).collect(),
                au: h.get("au").angka().unwrap_or_default(),
                kp: h.get("kp").as_str().filter(|s| !s.is_empty()).map(str::to_string),
                collar_rl: p.get(2).map(|z| z / 10.0 + origin[2]).unwrap_or(f64::NAN),
                cx: match h.get("cx") {
                    V::Obj(m) => m.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), crate::lapangan::teks_nilai(v))).collect(),
                    _ => Vec::new(),
                },
            }
        })
        .collect();
    let n_assay = match d.get("ael") {
        V::Obj(m) => m.values().map(panjang).sum(),
        _ => 0,
    };
    Dataset {
        nm: d.get("nm").as_str().unwrap_or("dataset").to_string(),
        on: d.get("on").as_bool().unwrap_or(true),
        pemetaan: !d.get("fm").is_null() && d.get("fm").as_bool() != Some(false),
        lubang,
        append: d.get("mode").as_str() == Some("append"),
        n_assay,
        baru: None,
        geo: std::sync::Arc::new(interval_dari(d.get("geo"))),
        gcols: teks_list(d.get("gcols")),
        ael: std::sync::Arc::new(interval_dari(d.get("ael"))),
        acols: teks_list(d.get("acols")),
        gcat: match d.get("gcat") {
            V::Obj(m) => m.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.to_string(), s.to_string()))).collect(),
            _ => Vec::new(),
        },
        dlx: match d.get("dlx") {
            V::Obj(m) => m.iter().filter_map(|(k, v)| v.as_f64().map(|x| (k.to_string(), x))).collect(),
            _ => Vec::new(),
        },
        ada_raw: !d.get("raw").is_null(),
        utama: {
            let a = d.get("raw").get("t").get("assay");
            a.get("map").items().iter().position(|r| r.as_str() == Some("au")).and_then(|i| a.get("tb").get("hd0").items().get(i)?.as_str()).and_then(crate::unsur::utama_dari_judul)
        },
        versi: 0,
    }
}

#[derive(Debug, Clone)]
pub struct Project {
    pub nama: String,
    pub aplikasi: String,
    pub dibuat: String,
    /// titik acuan lokal (E, N, RL); semua geometri 3D relatif terhadap titik ini
    pub origin: [f64; 3],
    pub permukaan: Vec<Permukaan>,
    pub wireframe: Vec<Wireframe>,
    pub dataset: Vec<Dataset>,
    pub lap: Lapangan,
}

fn hex_rgb(s: &str) -> Option<[u8; 3]> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let p = |i| u8::from_str_radix(&s[i..i + 2], 16).ok();
    Some([p(0)?, p(2)?, p(4)?])
}

fn titik3(v: &V) -> Option<[f64; 3]> {
    let a = v.angka()?;
    (a.len() >= 3).then(|| [a[0], a[1], a[2]])
}

fn panjang(v: &V) -> usize {
    match v {
        V::Arr(a) => a.len(),
        V::Angka(a) => a.len(),
        V::Obj(m) => m.len(),
        _ => 0,
    }
}

impl Project {
    pub fn buka(path: &Path) -> Result<Project> {
        Self::dari_mentah(baca_owproj(path)?)
    }

    pub fn dari_mentah(m: Mentah) -> Result<Project> {
        let b = &m.bagian;
        let nul = V::Null;
        let g = |k: &str| b.get(k).unwrap_or(&nul);
        let origin = {
            let o = g("origin").angka().or_else(|| m.info.get("origin").and_then(|s| serde_json::from_str::<Vec<f64>>(s).ok()));
            match o {
                Some(o) if o.len() >= 3 => [o[0], o[1], o[2]],
                _ => [0.0; 3],
            }
        };

        let permukaan: Vec<Permukaan> = g("permukaan")
            .items()
            .iter()
            .map(|s| {
                let jenis = if s.get("kind").as_str() == Some("pit") { JenisPermukaan::Pit } else { JenisPermukaan::Topo };
                let garis = s.get("L").items().iter().map(|l| l.items().iter().filter_map(titik3).collect()).collect();
                Permukaan {
                    nm: s.get("nm").as_str().unwrap_or("permukaan").to_string(),
                    jenis,
                    on: s.get("on").as_bool().unwrap_or(true),
                    warna: s.get("col").as_str().and_then(hex_rgb).unwrap_or(jenis.warna()),
                    opasitas: s.get("op").as_f64().unwrap_or(if jenis == JenisPermukaan::Pit { 0.85 } else { 0.7 }) as f32,
                    warna_elev: s.get("cm").as_str() == Some("elev"),
                    max_e: s.get("maxE").as_f64().unwrap_or(0.0),
                    max_em: s.get("maxEm").as_str().map(str::to_string),
                    kt: match s.get("kt") {
                        V::Obj(_) => Some(crate::kontur::kt_urut(s.get("kt").ke_json())),
                        _ => None,
                    },
                    tri: s.get("tri").angka().filter(|t| !t.is_empty()).map(|t| t.iter().map(|&x| x as u32).collect()),
                    garis,
                    baru: None,
                }
            })
            .map(|mut s| {
                // aturan bawaan `sfBuild` HTML (kontur otomatis / sisi segitiga maks) untuk permukaan lama
                crate::kontur::terapkan_bawaan(&mut s, origin);
                s
            })
            .collect();

        let wireframe = g("wireframe")
            .items()
            .iter()
            .map(|w| -> Result<Wireframe> {
                Ok(Wireframe {
                    nm: w.get("nm").as_str().unwrap_or("wireframe").to_string(),
                    on: w.get("on").as_bool().unwrap_or(true),
                    warna: w.get("col").as_str().and_then(hex_rgb).unwrap_or([0x1e, 0x88, 0xe5]),
                    opasitas: w.get("op").as_f64().unwrap_or(0.55) as f32,
                    v: w.get("v").angka().ok_or_else(|| anyhow!("wireframe tanpa verteks"))?,
                    t: w.get("t").angka().ok_or_else(|| anyhow!("wireframe tanpa segitiga"))?.iter().map(|&x| x as u32).collect(),
                    dom: w.get("dom").as_str().map(String::from),
                    use_dom: w.get("useDom").as_bool(),
                    dihapus: false,
                    ganti: 0,
                    ms: w.get("ms").as_f64().map(|x| x as i64),
                    im: None,
                })
            })
            .collect::<Result<_>>()?;

        let dataset = g("dataset").items().iter().map(|d| dataset_dari(d, origin)).collect();

        let lap = Lapangan::dari(|k| g(k).clone(), origin[2]);

        Ok(Project {
            nama: g("nama").as_str().or(m.info.get("nama").map(String::as_str)).unwrap_or("Project").to_string(),
            aplikasi: m.info.get("aplikasi").cloned().unwrap_or_default(),
            dibuat: m.info.get("dibuat").cloned().unwrap_or_default(),
            origin,
            permukaan,
            wireframe,
            dataset,
            lap,
        })
    }
}
