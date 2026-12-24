//! Simpan project `.owproj` tanpa kehilangan isi.
//!
//! Aplikasi Rust belum memodelkan seluruh isi project HTML (tabel bor asli, pemodelan,
//! komposit, filter, ...). Karena itu menyimpan TIDAK menulis ulang berkas dari model, tetapi:
//! salin berkas asal ke berkas sementara di samping tujuan, tambal hanya JSON bagian yang
//! diubah di aplikasi ini (rujukan biner `$p/$b/$s/$t` di dalamnya tetap apa adanya), lalu
//! ganti nama ke tujuan. Tabel `biner` dan bagian lain tidak disentuh, sehingga versi HTML
//! membuka hasilnya persis seperti sebelumnya kecuali yang memang diubah.

use crate::penampang::{Mode, Sayatan};
use anyhow::{bail, Context, Result};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value as J};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Satu perubahan pada bagian project.
#[derive(Debug, Clone)]
pub enum Tambal {
    /// `bagian[jalur...][i].on = nilai` (jalur kosong = bagian itu sendiri larik)
    On { bagian: &'static str, jalur: &'static [&'static str], i: usize, nilai: bool },
    /// ganti daftar penampang tersimpan (kunci tak dikenal pada item bernama sama dipertahankan)
    Penampang(Vec<Sayatan>),
    /// ganti seluruh isi bagian (mis. `origin`, `nama`, `judul`)
    Ganti { bagian: &'static str, nilai: J },
    /// tambahkan item ke larik bagian (mis. permukaan hasil impor)
    Tambah { bagian: &'static str, nilai: J },
    /// baris tabel `info` (mis. `nama`, `origin`)
    Info { k: &'static str, v: String },
    /// kampanye baru hasil impor data bor: ditambahkan ke `kampanye.list`, `kampanye.n` diganti
    KampanyeBaru { list: Vec<J>, n: u64 },
    /// channel hasil impor data bor → `pemetaan.F` (lihat `kanal::gabung_kanal`); sesudahnya dataset
    /// "Channel sampling (pemetaan)" dibangun ulang dari semua channel (`kanal::fm_ch_ds`)
    Kanal { fitur: Vec<J>, els: Vec<String> },
    /// `bagian[jalur...][i][kunci] = nilai` (mis. `orto[i].tg` sesudah topografi digabung)
    Setel { bagian: &'static str, jalur: &'static [&'static str], i: usize, kunci: &'static str, nilai: J },
    /// hapus `bagian[jalur...][i]` (kirim berurutan dari indeks terbesar, sesudah tambalan lain)
    Hapus { bagian: &'static str, jalur: &'static [&'static str], i: usize },
    /// ganti `bagian[i]` seluruhnya (mis. dataset yang dibangun ulang dari editor tabel)
    GantiItem { bagian: &'static str, i: usize, nilai: J },
    /// `ui[grup][k] = nilai` (grup `v` = nilai isian, `c` = centang; `uiSave` HTML). Bagian / grup dibuat bila belum ada.
    Ui { grup: &'static str, k: &'static str, nilai: J },
    /// `ui[k] = nilai` seluruhnya (mis. `ui.fl` = pengaturan Layout peta, `flxSave`)
    UiKunci { k: &'static str, nilai: J },
}

impl Tambal {
    fn bagian(&self) -> &'static str {
        match self {
            Tambal::On { bagian, .. } | Tambal::Setel { bagian, .. } | Tambal::Hapus { bagian, .. } => bagian,
            Tambal::Penampang(_) => "penampang",
            Tambal::Ganti { bagian, .. } | Tambal::Tambah { bagian, .. } | Tambal::GantiItem { bagian, .. } => bagian,
            Tambal::Info { .. } => "",
            Tambal::KampanyeBaru { .. } => "kampanye",
            Tambal::Kanal { .. } => "pemetaan",
            Tambal::Ui { .. } | Tambal::UiKunci { .. } => "ui",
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

fn kempis(u: &[u8]) -> Result<Vec<u8>> {
    let mut e = DeflateEncoder::new(Vec::with_capacity(u.len() / 3), Compression::default());
    e.write_all(u)?;
    Ok(e.finish()?)
}

/// angka JSON: bulat ditulis tanpa ".0" (seperti JSON.stringify), NaN/inf -> null
fn n(x: f64) -> J {
    if !x.is_finite() {
        J::Null
    } else if x.fract() == 0.0 && x.abs() < 9.0e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

fn json_penampang(lama: &J, daftar: &[Sayatan]) -> J {
    let lama: BTreeMap<String, &Map<String, J>> = lama
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_object()).filter_map(|o| Some((o.get("nm")?.as_str()?.to_string(), o))).collect())
        .unwrap_or_default();
    J::Array(
        daftar
            .iter()
            .map(|s| {
                let mut o = lama.get(&s.nm).map(|m| (*m).clone()).unwrap_or_default();
                o.insert("nm".into(), json!(s.nm));
                o.insert("m".into(), json!(if s.m == Mode::Level { "h" } else { "v" }));
                for (k, v) in [("azd", s.azd), ("E", s.e), ("N", s.n), ("off", s.off), ("len", s.len), ("rl", s.rl), ("t", s.t)] {
                    o.insert(k.into(), n(v));
                }
                J::Object(o)
            })
            .collect(),
    )
}

/// Terapkan satu tambalan ke JSON mentah sebuah bagian. `false` = sasaran tidak ada (dilewati).
fn terapkan(j: &mut J, t: &Tambal) -> bool {
    match t {
        Tambal::Setel { jalur, i, kunci, nilai, .. } => {
            let mut x = &mut *j;
            for k in *jalur {
                match x.get_mut(*k) {
                    Some(y) => x = y,
                    None => return false,
                }
            }
            match x.get_mut(*i).and_then(J::as_object_mut) {
                Some(o) => {
                    o.insert((*kunci).into(), nilai.clone());
                    true
                }
                None => false,
            }
        }
        Tambal::On { jalur, i, nilai, .. } => {
            let mut x = &mut *j;
            for k in *jalur {
                match x.get_mut(*k) {
                    Some(y) => x = y,
                    None => return false,
                }
            }
            match x.get_mut(*i).and_then(J::as_object_mut) {
                Some(o) => {
                    o.insert("on".into(), J::Bool(*nilai));
                    true
                }
                None => false,
            }
        }
        Tambal::Hapus { jalur, i, .. } => {
            let mut x = &mut *j;
            for k in *jalur {
                match x.get_mut(*k) {
                    Some(y) => x = y,
                    None => return false,
                }
            }
            match x.as_array_mut() {
                Some(a) if *i < a.len() => {
                    a.remove(*i);
                    true
                }
                _ => false,
            }
        }
        Tambal::Penampang(d) => {
            *j = json_penampang(j, d);
            true
        }
        Tambal::Ganti { nilai, .. } => {
            *j = nilai.clone();
            true
        }
        Tambal::GantiItem { i, nilai, .. } => match j.as_array_mut().and_then(|a| a.get_mut(*i)) {
            Some(x) => {
                *x = nilai.clone();
                true
            }
            None => false,
        },
        Tambal::Tambah { nilai, .. } => match j.as_array_mut() {
            Some(a) => {
                a.push(nilai.clone());
                true
            }
            None => false,
        },
        Tambal::Info { .. } => false,
        Tambal::Ui { grup, k, nilai } => {
            if !j.is_object() {
                *j = serde_json::json!({"v": {}, "c": {}, "l": {}});
            }
            let o = j.as_object_mut().unwrap();
            let g = o.entry(*grup).or_insert_with(|| J::Object(Map::new()));
            if !g.is_object() {
                *g = J::Object(Map::new());
            }
            g.as_object_mut().unwrap().insert((*k).into(), nilai.clone());
            true
        }
        Tambal::UiKunci { k, nilai } => {
            if !j.is_object() {
                *j = serde_json::json!({"v": {}, "c": {}, "l": {}});
            }
            j.as_object_mut().unwrap().insert((*k).into(), nilai.clone());
            true
        }
        Tambal::Kanal { fitur, els } => {
            crate::kanal::gabung_kanal(j, fitur, els);
            true
        }
        Tambal::KampanyeBaru { list, n } => {
            // bagian tak ada / rusak → isi bawaan HTML (BAWAAN, CW0)
            if !j.is_object() {
                *j = serde_json::json!({"list": [], "atur": [], "cw": {"m": "kp", "cut": "", "len": 1, "st": "max", "kls": "", "kol": ""}, "n": 1});
            }
            let o = j.as_object_mut().unwrap();
            let kosong = o.get("list").and_then(J::as_array).is_none_or(|a| a.is_empty());
            if kosong {
                o.insert(
                    "list".into(),
                    serde_json::json!([{"id": "gc", "nm": "GC", "jenis": "GC", "col": "#1565c0", "on": true}, {"id": "eks", "nm": "Eksplorasi", "jenis": "EKS", "col": "#222222", "on": true}]),
                );
            }
            o.get_mut("list").and_then(J::as_array_mut).unwrap().extend(list.iter().cloned());
            o.insert("n".into(), serde_json::json!(n));
            true
        }
    }
}

/// `+x.toFixed(3)` JavaScript (seri dibulatkan menjauhi nol, bukan ke genap).
pub fn tetap3(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    // seri hanya bila x·2000 tepat bilangan bulat ganjil (residu FMA = 0, bukan hasil pembulatan perkalian)
    let d = x * 2000.0;
    if d.fract() == 0.0 && (d as i64) % 2 != 0 && x.mul_add(2000.0, -d) == 0.0 {
        return x.signum() * ((x.abs() * 1000.0 + 0.5).floor() / 1000.0);
    }
    format!("{x:.3}").parse().unwrap_or(x)
}

/// Objek permukaan seperti `prjState()` HTML (`permukaan:SF.map(...)`).
pub fn json_permukaan(s: &crate::model::Permukaan, on: bool) -> J {
    if let Some(b) = &s.baru {
        let mut j = (**b).clone();
        j["on"] = json!(on);
        return j;
    }
    let pit = s.jenis == crate::model::JenisPermukaan::Pit;
    let mut o = serde_json::Map::new();
    o.insert("nm".into(), json!(s.nm));
    o.insert("kind".into(), json!(if pit { "pit" } else { "topo" }));
    o.insert("on".into(), json!(on));
    o.insert("col".into(), json!(format!("#{:02x}{:02x}{:02x}", s.warna[0], s.warna[1], s.warna[2])));
    o.insert("op".into(), n(tetap3(s.opasitas as f64)));
    o.insert("cm".into(), json!(if s.warna_elev { "elev" } else { "one" }));
    o.insert("maxE".into(), n(s.max_e));
    if let Some(m) = &s.max_em {
        o.insert("maxEm".into(), json!(m));
    }
    if let Some(k) = &s.kt {
        o.insert("kt".into(), k.clone());
    }
    if let Some(t) = &s.tri {
        o.insert("tri".into(), json!(t));
    }
    o.insert("L".into(), json_garis(&s.garis));
    J::Object(o)
}

/// `L` permukaan: titik dibulatkan 3 desimal seperti `prjState`.
pub fn json_garis(garis: &[Vec<[f64; 3]>]) -> J {
    garis.iter().map(|l| J::Array(l.iter().map(|q| J::Array(q.iter().map(|&v| n(tetap3(v))).collect())).collect())).collect::<Vec<_>>().into()
}

/// Templat project kosong: bagian yang ditulis Ore Works HTML 0.40.2 untuk "Project baru"
/// (tanpa nama / judul / dibuat / origin, yang diisi di `buat_owproj`).
const TEMPLAT: &str = include_str!("templat_kosong.json");

/// Bagian project kosong seperti HTML (untuk "Project baru" di memori, sebelum disimpan).
pub fn templat_bagian() -> std::collections::BTreeMap<String, crate::format::V> {
    let t: J = serde_json::from_str(TEMPLAT).expect("templat_kosong.json");
    t.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), crate::format::V::dari_json(v))).collect()
}

/// Buat berkas `.owproj` kosong seperti versi HTML (urutan bagian & isi bawaan sama).
pub fn buat_owproj(tujuan: &Path, nama: &str, origin: [f64; 3], dibuat: &str, aplikasi: &str) -> Result<()> {
    let tmp = sementara(tujuan);
    let _ = std::fs::remove_file(&tmp);
    let hasil = (|| -> Result<()> {
        let mut db = Connection::open(&tmp)?;
        db.execute_batch(
            "PRAGMA page_size=8192;
             CREATE TABLE info(k TEXT PRIMARY KEY, v TEXT);
             CREATE TABLE bagian(k TEXT PRIMARY KEY, z INTEGER, v BLOB);
             CREATE TABLE biner(id INTEGER PRIMARY KEY, y TEXT, n INTEGER, z INTEGER, v BLOB);",
        )?;
        let tx = db.transaction()?;
        let o = J::Array(origin.iter().map(|&x| n(x)).collect());
        for (k, v) in [
            ("format", "owproj".to_string()),
            ("format_versi", "1".into()),
            ("aplikasi", aplikasi.into()),
            ("nama", nama.into()),
            ("dibuat", dibuat.into()),
            ("origin", o.to_string()),
            ("catatan", "Bagian proyek: tabel bagian (JSON deflate-raw) + biner (larik angka deflate-raw). Tabel bor asli: ds<N>_<jenis>.".into()),
            ("tabel_bor", "[]".into()),
        ] {
            tx.execute("INSERT INTO info VALUES(?1, ?2)", params![k, v])?;
        }
        let t: Map<String, J> = serde_json::from_str(TEMPLAT)?;
        let mut bag: Vec<(String, J)> = vec![];
        for (k, v) in t {
            bag.push((k.clone(), v));
            if k == "v" {
                bag.push(("nama".into(), json!(nama)));
                bag.push(("judul".into(), json!(format!("{nama} · Ore Works"))));
                bag.push(("origin".into(), o.clone()));
                bag.push(("dibuat".into(), json!(dibuat)));
            }
        }
        for (k, v) in bag {
            let u = serde_json::to_vec(&v)?;
            let (z, u) = if u.len() >= 2048 { (1, kempis(&u)?) } else { (0, u) };
            tx.execute("INSERT INTO bagian VALUES(?1, ?2, ?3)", params![k, z, u])?;
        }
        tx.commit()?;
        db.close().map_err(|(_, e)| e)?;
        Ok(())
    })();
    match hasil {
        Ok(()) => Ok(std::fs::rename(&tmp, tujuan).with_context(|| format!("tidak bisa menulis {}", tujuan.display()))?),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

fn sementara(tujuan: &Path) -> PathBuf {
    let mut s = tujuan.as_os_str().to_owned();
    s.push(format!(".{}.tmp", std::process::id()));
    PathBuf::from(s)
}

/// Salin `asal` ke `tujuan` dengan tambalan. `asal` boleh sama dengan `tujuan` (Simpan).
/// Mengembalikan jumlah tambalan yang diterapkan.
pub fn simpan_owproj(asal: &Path, tujuan: &Path, tambal: &[Tambal]) -> Result<usize> {
    let tmp = sementara(tujuan);
    std::fs::copy(asal, &tmp).with_context(|| format!("tidak bisa menyalin {}", asal.display()))?;
    let hasil = (|| -> Result<usize> {
        // salinan berkas read-only ikut read-only (Windows menolak menulis)
        let mut izin = std::fs::metadata(&tmp)?.permissions();
        if izin.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            izin.set_readonly(false);
            std::fs::set_permissions(&tmp, izin)?;
        }
        let mut db = Connection::open(&tmp)?;
        let fmt: Option<String> = db.query_row("SELECT v FROM info WHERE k='format'", [], |r| r.get(0)).optional()?;
        if fmt.as_deref() != Some("owproj") {
            bail!("berkas asal bukan .owproj");
        }
        let tx = db.transaction()?;
        let mut jadi = 0;
        let mut per: BTreeMap<&str, Vec<&Tambal>> = BTreeMap::new();
        for t in tambal {
            if let Tambal::Info { k, v } = t {
                tx.execute("INSERT INTO info(k, v) VALUES(?1, ?2) ON CONFLICT(k) DO UPDATE SET v=excluded.v", params![k, v])?;
                jadi += 1;
                continue;
            }
            per.entry(t.bagian()).or_default().push(t);
        }
        for (k, ts) in per {
            let row: Option<(i64, Vec<u8>)> = tx.query_row("SELECT z, v FROM bagian WHERE k=?1", [k], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
            let (_z, mut j) = match row {
                Some((z, v)) => (z, serde_json::from_slice::<J>(&kembang(z, v)?).with_context(|| format!("JSON bagian '{k}' rusak"))?),
                None => (-1, J::Array(vec![])),
            };
            let mut ubah = 0;
            for t in ts {
                if terapkan(&mut j, t) {
                    ubah += 1;
                }
            }
            if ubah == 0 {
                continue;
            }
            let teks = serde_json::to_vec(&j)?;
            // aturan `tulis()` HTML: bagian ≥ 2048 bita dimampatkan (deflate-raw), selain itu teks
            let z = (teks.len() >= 2048) as i64;
            let v = if z == 1 { kempis(&teks)? } else { teks };
            tx.execute("INSERT INTO bagian(k, z, v) VALUES(?1, ?2, ?3) ON CONFLICT(k) DO UPDATE SET z=excluded.z, v=excluded.v", params![k, z, v])?;
            jadi += ubah;
        }
        if tambal.iter().any(|t| matches!(t, Tambal::Kanal { .. })) {
            // fmChDs: dataset turunan channel dibangun ulang dari pemetaan yang sudah ditambal
            let baca = |k: &str| -> Result<Option<J>> {
                let row: Option<(i64, Vec<u8>)> = tx.query_row("SELECT z, v FROM bagian WHERE k=?1", [k], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
                row.map(|(z, v)| -> Result<J> { Ok(serde_json::from_slice(&kembang(z, v)?)?) }).transpose()
            };
            let pm = baca("pemetaan")?.unwrap_or(J::Null);
            let o = baca("origin")?.and_then(|o| o.as_array().map(|a| [0, 1, 2].map(|i| a.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0)))).unwrap_or([0.0; 3]);
            let mut ds: Vec<J> = baca("dataset")?.and_then(|d| d.as_array().cloned()).unwrap_or_default();
            let n_baru = tambal.iter().filter(|t| matches!(t, Tambal::Tambah { bagian: "dataset", .. })).count();
            let n_lama = ds.len().saturating_sub(n_baru);
            let fm_lama = ds[..n_lama].iter().filter(|d| d.get("fm").is_some_and(|f| f.as_bool() != Some(false) && !f.is_null())).count();
            ds.retain(|d| !d.get("fm").is_some_and(|f| f.as_bool() != Some(false) && !f.is_null()));
            if let Some(f) = crate::kanal::fm_ch_ds(&pm, o) {
                // HTML: dataset channel masuk sebelum dataset yang sedang diimpor
                ds.insert(n_lama - fm_lama, f);
            }
            let teks = serde_json::to_vec(&J::Array(ds))?;
            let z = (teks.len() >= 2048) as i64;
            let v = if z == 1 { kempis(&teks)? } else { teks };
            tx.execute("INSERT INTO bagian(k, z, v) VALUES(?1, ?2, ?3) ON CONFLICT(k) DO UPDATE SET z=excluded.z, v=excluded.v", params!["dataset", z, v])?;
        }
        tx.commit()?;
        if jadi > 0 {
            // baris lama yang diganti meninggalkan halaman kosong (bisa MB): padatkan
            db.execute_batch("VACUUM")?;
        }
        db.close().map_err(|(_, e)| e)?;
        Ok(jadi)
    })();
    match hasil {
        Ok(n) => {
            // Windows: tujuan bisa terkunci sesaat (antivirus, pengindeks); coba lagi sebentar
            let mut coba = 0;
            loop {
                match std::fs::rename(&tmp, tujuan) {
                    Ok(()) => break Ok(n),
                    Err(_) if coba < 10 => {
                        coba += 1;
                        std::thread::sleep(std::time::Duration::from_millis(150));
                    }
                    Err(e) => {
                        let _ = std::fs::remove_file(&tmp);
                        break Err(anyhow::Error::new(e).context(format!(
                            "tidak bisa menulis {} (berkas sedang dibuka program lain?)",
                            tujuan.display()
                        )));
                    }
                }
            }
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    fn buat(p: &Path) {
        let db = Connection::open(p).unwrap();
        db.execute_batch(
            "CREATE TABLE info(k TEXT PRIMARY KEY, v TEXT); CREATE TABLE bagian(k TEXT PRIMARY KEY, z INTEGER, v BLOB);
             CREATE TABLE biner(id INTEGER PRIMARY KEY, y TEXT, n INTEGER, z INTEGER, v BLOB);
             INSERT INTO info VALUES('format','owproj');",
        )
        .unwrap();
        let tulis = |k: &str, j: J| {
            db.execute("INSERT INTO bagian VALUES(?1,1,?2)", params![k, kempis(&serde_json::to_vec(&j).unwrap()).unwrap()]).unwrap();
        };
        tulis("permukaan", json!([{"nm":"A","on":false,"L":{"$p":"Float64Array","o":0,"n":3}},{"nm":"B","on":true}]));
        tulis("gis", json!({"wor":[],"t":[{"nm":"T","on":false,"kolom":{"$t":[]}}]}));
        db.execute("INSERT INTO biner VALUES(1,'kolam:Float64Array',0,0,?1)", [vec![7u8; 24]]).unwrap();
    }

    fn baca(p: &Path, k: &str) -> J {
        let db = Connection::open(p).unwrap();
        let (z, v): (i64, Vec<u8>) = db.query_row("SELECT z,v FROM bagian WHERE k=?1", [k], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        serde_json::from_slice(&kembang(z, v).unwrap()).unwrap()
    }

    #[test]
    fn tambal_tanpa_merusak() {
        let d = std::env::temp_dir().join(format!("ow_simpan_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (a, b) = (d.join("a.owproj"), d.join("b.owproj"));
        buat(&a);
        let s = Sayatan { nm: "A".into(), m: Mode::Vertikal, e: 100.0, n: 200.5, azd: 45.0, off: 0.0, len: 300.0, rl: 0.0, t: 5.0, st: 10.0 };
        let t = [
            Tambal::On { bagian: "permukaan", jalur: &[], i: 0, nilai: true },
            Tambal::On { bagian: "permukaan", jalur: &[], i: 9, nilai: true }, // di luar larik: dilewati
            Tambal::On { bagian: "gis", jalur: &["t"], i: 0, nilai: true },
            Tambal::Penampang(vec![s]),
        ];
        assert_eq!(simpan_owproj(&a, &b, &t).unwrap(), 3);
        let p = baca(&b, "permukaan");
        assert_eq!(p[0]["on"], J::Bool(true));
        assert_eq!(p[1]["on"], J::Bool(true));
        assert_eq!(p[0]["L"]["$p"], "Float64Array", "rujukan biner tetap");
        assert_eq!(baca(&b, "gis")["t"][0]["on"], J::Bool(true));
        assert_eq!(baca(&b, "penampang"), json!([{"nm":"A","m":"v","azd":45,"E":100,"N":200.5,"off":0,"len":300,"rl":0,"t":5}]));
        {
            // ditutup sebelum simpan di tempat: Windows tidak bisa mengganti berkas yang sedang dibuka
            let db = Connection::open(&b).unwrap();
            let u: Vec<u8> = db.query_row("SELECT v FROM biner WHERE id=1", [], |r| r.get(0)).unwrap();
            assert_eq!(u, vec![7u8; 24]);
        }
        // berkas asal tidak berubah; simpan di tempat (asal == tujuan) juga jalan
        assert_eq!(baca(&a, "permukaan")[0]["on"], J::Bool(false));
        simpan_owproj(&b, &b, &[Tambal::On { bagian: "permukaan", jalur: &[], i: 1, nilai: false }]).unwrap();
        assert_eq!(baca(&b, "permukaan")[1]["on"], J::Bool(false));
        assert!(std::fs::read_dir(&d).unwrap().count() == 2, "berkas sementara tidak tertinggal");
        std::fs::remove_dir_all(&d).unwrap();
    }
}

#[cfg(test)]
mod uji_baru {
    use super::*;

    #[test]
    fn project_baru_lalu_tambah_permukaan() {
        let d = std::env::temp_dir().join(format!("ow_baru_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("baru.owproj");
        buat_owproj(&f, "Project baru", [0.0; 3], "2026-12-15T00:00:00.000Z", "Ore Works (uji)").unwrap();
        let m = crate::format::baca_owproj(&f).unwrap();
        assert_eq!(m.info["origin"], "[0,0,0]");
        let kunci: Vec<_> = m.bagian.keys().cloned().collect();
        for k in ["app", "produk", "v", "nama", "judul", "origin", "dibuat", "permukaan", "dataset", "ui", "kampanye", "komposit"] {
            assert!(kunci.iter().any(|x| x == k), "bagian {k}");
        }
        let g = vec![vec![[551000.0625, 9001000.12345, 250.0], [551001.0, 9001001.0, 251.5]]];
        let t = [
            Tambal::Tambah {
                bagian: "permukaan",
                nilai: json_permukaan(
                    &crate::model::Permukaan {
                        nm: "topo.str".into(),
                        jenis: crate::model::JenisPermukaan::Topo,
                        on: true,
                        warna: crate::model::JenisPermukaan::Topo.warna(),
                        opasitas: 0.7,
                        warna_elev: false,
                        max_e: 0.0,
                        max_em: None,
                        kt: None,
                        tri: None,
                        garis: g,
                        baru: None,
                    },
                    true,
                ),
            },
            Tambal::Ganti { bagian: "origin", nilai: json!([551001, 9001001, 251]) },
            Tambal::Info { k: "origin", v: "[551001,9001001,251]".into() },
        ];
        assert_eq!(simpan_owproj(&f, &f, &t).unwrap(), 3);
        let p = crate::model::Project::buka(&f).unwrap();
        assert_eq!(p.origin, [551001.0, 9001001.0, 251.0]);
        assert_eq!(p.permukaan.len(), 1);
        assert_eq!(p.permukaan[0].garis[0][0], [551000.063, 9001000.123, 250.0], "toFixed(3): seri menjauhi nol");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn tambal_ui_gaya_lubang() {
        let mut j = J::Null;
        assert!(terapkan(&mut j, &Tambal::Ui { grup: "v", k: "hshp", nilai: "line".into() }));
        assert!(terapkan(&mut j, &Tambal::Ui { grup: "c", k: "hclb", nilai: true.into() }));
        assert_eq!(j, json!({"v": {"hshp": "line"}, "c": {"hclb": true}, "l": {}}));
        // kunci ui lain (mis. lapis, vx) dipertahankan
        let mut j = json!({"v": {"vx": "2"}, "l": {"gc": false}});
        assert!(terapkan(&mut j, &Tambal::Ui { grup: "c", k: "htrj", nilai: false.into() }));
        assert_eq!(j, json!({"v": {"vx": "2"}, "l": {"gc": false}, "c": {"htrj": false}}));
        // ui.fl (Layout peta) diganti utuh, kunci lain tetap
        assert!(terapkan(&mut j, &Tambal::UiKunci { k: "fl", nilai: json!({"v": {"flt": "Peta"}}) }));
        assert_eq!(j["fl"], json!({"v": {"flt": "Peta"}}));
        assert_eq!(j["v"], json!({"vx": "2"}));
        let mut j0 = J::Null;
        assert!(terapkan(&mut j0, &Tambal::UiKunci { k: "fl", nilai: json!({}) }));
        assert_eq!(j0, json!({"v": {}, "c": {}, "l": {}, "fl": {}}));
    }

    #[test]
    fn tetap3_seperti_tofixed() {
        assert_eq!(tetap3(0.0625), 0.063);
        assert_eq!(tetap3(-0.0625), -0.063);
        assert_eq!(tetap3(1.0005), 1.0); // 1.0005 tidak tepat di biner (sedikit di bawah)
        assert_eq!(tetap3(123.4564), 123.456);
    }
}
