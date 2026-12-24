//! Format project lama **`.gcv.json`** (`prjState` HTML, teks JSON): dibuka dengan mengubahnya
//! menjadi `.owproj` (bagian = kunci state, JSON polos) lalu memakai pembaca biasa; disimpan dengan
//! membaca seluruh bagian `.owproj` (rujukan biner & tabel SQL diurai) menjadi satu objek JSON.

use crate::format::baca_owproj;
use anyhow::{bail, Context, Result};
use flate2::write::DeflateEncoder;
use flate2::Compression;
use rusqlite::{params, Connection};
use serde_json::{json, Map, Value as J};
use std::io::Write;
use std::path::Path;

/// Urutan kunci `prjState` HTML; kunci lain menyusul sesuai abjad.
const URUT: [&str; 26] = [
    "app", "produk", "v", "bawaan", "nama", "judul", "origin", "dibuat", "filter", "permukaan", "titikStruktur", "orto", "pemetaan", "struktur", "plan", "wireframe",
    "dataset", "pemodelan", "filter2", "gis", "geov", "gdox", "ui", "penampang", "kampanye", "komposit",
];

/// Berkas teks JSON (bukan SQLite)?
pub fn adalah_gcv(path: &Path) -> bool {
    let mut b = [0u8; 16];
    let n = std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut b)).unwrap_or(0);
    !b[..n].starts_with(b"SQLite format 3") && b[..n].iter().find(|c| !c.is_ascii_whitespace() && **c != 0xEF && **c != 0xBB && **c != 0xBF) == Some(&b'{')
}

/// `prjOpen`: periksa state dan rapikan seperti HTML (dataset `fm` → lubang `src = CH`; interval tanpa `v` → `v:{}`).
pub fn rapikan_state(st: &mut J) -> Result<()> {
    if st.get("app").and_then(J::as_str) != Some("GC-Ex viewer 3D") {
        bail!("bukan file project viewer 3D GC-Ex");
    }
    if st.get("bawaan").is_some_and(|b| !b.is_null()) {
        bail!("paket zona (.gcv.json berisi data bawaan) belum didukung versi portable; buka dengan Ore Works HTML lalu simpan sebagai .owproj");
    }
    if let Some(ds) = st.get_mut("dataset").and_then(J::as_array_mut) {
        for d in ds {
            let fm = d.get("fm").is_some_and(|f| !f.is_null() && f.as_bool() != Some(false));
            if fm {
                for h in d.get_mut("holes").and_then(J::as_array_mut).into_iter().flatten() {
                    h["src"] = json!("CH");
                }
            }
            for k in ["ael", "geo"] {
                for l in d.get_mut(k).and_then(J::as_object_mut).into_iter().flat_map(|o| o.values_mut()) {
                    for q in l.as_array_mut().into_iter().flatten() {
                        if let Some(o) = q.as_object_mut() {
                            if o.get("v").is_none_or(|v| v.is_null() || v.as_bool() == Some(false)) {
                                o.insert("v".into(), json!({}));
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn kempis(u: &[u8]) -> Result<Vec<u8>> {
    let mut e = DeflateEncoder::new(Vec::new(), Compression::default());
    e.write_all(u)?;
    Ok(e.finish()?)
}

/// `.gcv.json` → `.owproj` baru di `tujuan` (bagian = kunci state).
pub fn owproj_dari_gcv(teks: &str, tujuan: &Path, aplikasi: &str) -> Result<()> {
    let mut st: J = serde_json::from_str(teks.trim_start_matches('\u{feff}')).context("JSON project rusak")?;
    rapikan_state(&mut st)?;
    let o = st.as_object().context("project bukan objek JSON")?;
    let _ = std::fs::remove_file(tujuan);
    let mut db = Connection::open(tujuan)?;
    db.execute_batch(
        "PRAGMA page_size=8192;
         CREATE TABLE info(k TEXT PRIMARY KEY, v TEXT);
         CREATE TABLE bagian(k TEXT PRIMARY KEY, z INTEGER, v BLOB);
         CREATE TABLE biner(id INTEGER PRIMARY KEY, y TEXT, n INTEGER, z INTEGER, v BLOB);",
    )?;
    let tx = db.transaction()?;
    let s = |k: &str| o.get(k).and_then(J::as_str).unwrap_or("").to_string();
    for (k, v) in [
        ("format", "owproj".to_string()),
        ("format_versi", "1".into()),
        ("aplikasi", aplikasi.into()),
        ("nama", s("nama")),
        ("dibuat", s("dibuat")),
        ("origin", o.get("origin").cloned().unwrap_or(J::Null).to_string()),
        ("catatan", "Bagian proyek: tabel bagian (JSON deflate-raw) + biner (larik angka deflate-raw). Tabel bor asli: ds<N>_<jenis>.".into()),
        ("tabel_bor", "[]".into()),
    ] {
        tx.execute("INSERT INTO info VALUES(?1, ?2)", params![k, v])?;
    }
    for (k, v) in o {
        if v.is_null() {
            continue;
        }
        let u = serde_json::to_vec(v)?;
        let (z, u) = if u.len() >= 2048 { (1, kempis(&u)?) } else { (0, u) };
        tx.execute("INSERT INTO bagian VALUES(?1, ?2, ?3)", params![k, z, u])?;
    }
    tx.commit()?;
    db.close().map_err(|(_, e)| e)?;
    Ok(())
}

/// Seluruh isi `.owproj` sebagai state `.gcv.json` (urutan kunci seperti `prjState`).
pub fn gcv_dari_owproj(path: &Path) -> Result<J> {
    let m = baca_owproj(path)?;
    let mut o = Map::new();
    o.insert("app".into(), json!("GC-Ex viewer 3D"));
    o.insert("produk".into(), json!("Ore Works"));
    o.insert("v".into(), json!(1));
    for k in URUT.iter().skip(3) {
        if let Some(v) = m.bagian.get(*k) {
            o.insert((*k).into(), v.ke_json());
        }
    }
    for (k, v) in &m.bagian {
        if !o.contains_key(k) && !URUT.contains(&k.as_str()) {
            o.insert(k.clone(), v.ke_json());
        }
    }
    Ok(J::Object(o))
}

/// Nama berkas unduhan HTML: `Project_<nama>_<yyyymmdd>_<hhmm>.gcv.json`
pub fn nama_berkas(nama: &str, waktu: (i32, u32, u32, u32, u32)) -> String {
    let re = regex::Regex::new(r"[^A-Za-z0-9_\-]+").unwrap();
    let (y, mo, d, h, mi) = waktu;
    format!("Project_{}_{y}{mo:02}{d:02}_{h:02}{mi:02}.gcv.json", re.replace_all(nama, "_"))
}
