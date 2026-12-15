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
}

impl Tambal {
    fn bagian(&self) -> &'static str {
        match self {
            Tambal::On { bagian, .. } => bagian,
            Tambal::Penampang(_) => "penampang",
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
        Tambal::Penampang(d) => {
            *j = json_penampang(j, d);
            true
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
            per.entry(t.bagian()).or_default().push(t);
        }
        for (k, ts) in per {
            let row: Option<(i64, Vec<u8>)> = tx.query_row("SELECT z, v FROM bagian WHERE k=?1", [k], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
            let (z, mut j) = match row {
                Some((z, v)) => (z, serde_json::from_slice::<J>(&kembang(z, v)?).with_context(|| format!("JSON bagian '{k}' rusak"))?),
                None => (1, J::Array(vec![])),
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
            let v = if z == 1 { kempis(&teks)? } else { teks };
            tx.execute("INSERT INTO bagian(k, z, v) VALUES(?1, ?2, ?3) ON CONFLICT(k) DO UPDATE SET z=excluded.z, v=excluded.v", params![k, z, v])?;
            jadi += ubah;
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
