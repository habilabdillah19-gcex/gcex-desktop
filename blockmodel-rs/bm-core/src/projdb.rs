//! `gcex_proyek.db`: tabel isi project + riwayat setiap perubahan baris. Port `backend/gcex_backend/proj_db.py`.
//! Salinan kerja ada di komputer ini; berkasnya disalin ke folder proyek sesudah sinkron.
use crate::js;
use rusqlite::{Connection, types::ToSql, types::Value as Sql};
use serde_json::{Map, Value, json};
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const NAMA: &str = "gcex_proyek.db";

#[derive(Debug, Clone)]
pub struct Tabel {
    pub nama: String,
    pub kunci: Vec<String>,
    pub kolom: Vec<String>,
    pub baris: Vec<Vec<Value>>,
    /// baris yang tidak dikirim dianggap terhapus
    pub penuh: bool,
}

/// Salinan kerja untuk kunci "<nama folder>|<nama project>".
pub fn lokasi(akar: &Path, kunci: &str) -> PathBuf {
    let h: String = Sha1::digest(kunci.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    akar.join(format!("{}.db", &h[..24]))
}

fn pengenal(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        let c = if c.is_ascii_alphanumeric() || c == '_' { c } else { '\0' };
        if c != '\0' {
            o.push(c);
        } else if !o.ends_with('\0') {
            o.push('\0');
        }
    }
    let o = o.replace('\0', "_");
    let t = o.trim_matches('_');
    let t = if t.is_empty() { "kolom".to_string() } else { t.to_string() };
    let t = if t.starts_with(|c: char| c.is_ascii_digit()) { format!("k_{t}") } else { t };
    t.chars().take(60).collect()
}

fn galat(e: rusqlite::Error) -> String {
    format!("database proyek: {e}")
}

/// Pasang berkas `.db` dari folder proyek sebagai salinan kerja.
pub fn muat(p: &Path, isi: &[u8]) -> Result<(), String> {
    if isi.is_empty() {
        return Ok(());
    }
    if !isi.starts_with(b"SQLite format 3\0") {
        return Err(format!("{NAMA} di folder proyek bukan file SQLite."));
    }
    let tmp = p.with_extension("tmp");
    fs::create_dir_all(p.parent().unwrap()).and_then(|_| fs::write(&tmp, isi)).map_err(|e| e.to_string())?;
    let ok = Connection::open(&tmp).and_then(|c| c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))).unwrap_or_else(|e| e.to_string());
    if ok != "ok" {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{NAMA} rusak ({ok}); salinan kerja tidak diganti."));
    }
    fs::rename(&tmp, p).map_err(|e| e.to_string())
}

fn sambung(p: &Path) -> Result<Connection, String> {
    fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    let c = Connection::open(p).map_err(galat)?;
    c.busy_timeout(std::time::Duration::from_secs(30)).map_err(galat)?;
    c.execute_batch(
        "PRAGMA journal_mode=DELETE; PRAGMA foreign_keys=OFF;
        CREATE TABLE IF NOT EXISTS meta(kunci TEXT PRIMARY KEY, nilai TEXT);
        CREATE TABLE IF NOT EXISTS riwayat(id INTEGER PRIMARY KEY AUTOINCREMENT, waktu TEXT, pengguna TEXT, aplikasi TEXT,
            tabel TEXT, kunci TEXT, aksi TEXT, data_lama TEXT, data_baru TEXT);
        CREATE INDEX IF NOT EXISTS ix_riwayat_tabel ON riwayat(tabel, kunci);
        CREATE TABLE IF NOT EXISTS sinkron(id INTEGER PRIMARY KEY AUTOINCREMENT, waktu TEXT, pengguna TEXT, aplikasi TEXT,
            versi TEXT, ringkasan TEXT);",
    )
    .map_err(galat)?;
    Ok(c)
}

fn norma(v: &Value) -> Sql {
    match v {
        Value::Null => Sql::Null,
        Value::Bool(b) => Sql::Integer(*b as i64),
        Value::Number(n) => n.as_i64().map_or_else(|| Sql::Real(n.as_f64().unwrap()), Sql::Integer),
        Value::String(s) => Sql::Text(s.clone()),
        _ => Sql::Text(crate::json::tulis(v)),
    }
}
/// `json.dumps` Python untuk satu nilai (ensure_ascii=False).
fn py(v: &Sql) -> String {
    match v {
        Sql::Null => "null".into(),
        Sql::Integer(i) => i.to_string(),
        Sql::Real(x) => py_angka(*x),
        Sql::Text(s) => serde_json::to_string(s).unwrap(),
        Sql::Blob(_) => "null".into(),
    }
}
/// `repr(float)` Python: digit sama dengan JS, tetapi selalu ada ".0" dan pangkat mulai 1e16 / di bawah 1e-4, minimal 2 digit.
fn py_angka(x: f64) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    if (1e-4..1e16).contains(&x.abs()) {
        let s = js::angka(x);
        return if s.contains('.') { s } else { s + ".0" };
    }
    let (d, n) = js::digit(x.abs());
    let titik = if d.len() > 1 { "." } else { "" };
    format!("{}{}{titik}{}e{}{:02}", if x < 0.0 { "-" } else { "" }, &d[..1], &d[1..], if n < 1 { '-' } else { '+' }, (n - 1).abs())
}
fn py_daftar(v: &[Sql]) -> String {
    format!("[{}]", v.iter().map(py).collect::<Vec<_>>().join(", "))
}
fn py_kamus(k: &[String], v: &[Sql]) -> String {
    format!("{{{}}}", k.iter().zip(v).map(|(k, v)| format!("{}: {}", serde_json::to_string(k).unwrap(), py(v))).collect::<Vec<_>>().join(", "))
}
/// Perbandingan Python: 1 == 1.0
fn sama(a: &Sql, b: &Sql) -> bool {
    match (a, b) {
        (Sql::Integer(i), Sql::Real(x)) | (Sql::Real(x), Sql::Integer(i)) => *i as f64 == *x,
        _ => a == b,
    }
}
fn kolom(c: &Connection, t: &str) -> Result<Vec<String>, rusqlite::Error> {
    c.prepare(&format!("PRAGMA table_info(\"{t}\")"))?.query_map([], |r| r.get(1))?.collect()
}
fn kutip(l: &[String]) -> String {
    l.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(", ")
}

/// Baris tabel `digblock`: satu baris per dig block di semua flitch. `l` = daftar string yang ditunjuk `Butir`.
pub fn tabel_digblock(l: &[crate::strdb::Garis], semua: &[([f64; 2], Vec<crate::tonase::Butir>)], off: [f64; 2]) -> Tabel {
    let r3 = |v: f64| if v.is_finite() { js::nilai((v * 1000.0 + 0.5).floor() / 1000.0) } else { Value::Null };
    let mut baris = vec![];
    for (b, isi) in semua {
        for q in isi {
            let g = &l[q.i];
            let (ton, kadar, flag) = q.ton.as_ref().map_or((0.0, f64::NAN, String::new()), |t| (t.ton, t.kadar, t.flag.join("; ")));
            let xy: Vec<Value> = g.titik.iter().map(|t| json!([r3(t[0] + off[0]), r3(t[1] + off[1])])).collect();
            baris.push(vec![json!(g.id), js::nilai(b[0]), js::nilai(b[1]), json!(q.nama), json!(g.ket), json!(q.tujuan), r3(q.luas), r3(ton), r3(kadar), json!(flag), Value::Array(xy)]);
        }
    }
    let kolom = ["id", "rl_atas", "rl_bawah", "nama", "material", "tujuan", "luas_m2", "ton", "kadar", "flag", "titik_xy"];
    Tabel { nama: "digblock".into(), kunci: vec!["id".into()], kolom: kolom.map(String::from).into(), baris, penuh: true }
}

/// Baris tabel `asmined`: satu baris per poligon as-mined di semua flitch.
pub fn tabel_asmined(l: &[crate::asmined::register::Info]) -> Tabel {
    let r3 = |v: f64| if v.is_finite() { js::nilai((v * 1000.0 + 0.5).floor() / 1000.0) } else { Value::Null };
    let baris = l
        .iter()
        .map(|i| {
            let x = i.x;
            let xy: Vec<Value> = x.titik.iter().map(|t| json!([r3(t[0]), r3(t[1])])).collect();
            let ada = i.st().is_some();
            vec![json!(x.id), js::nilai(x.b[0]), js::nilai(x.b[1]), json!(i.kode), json!(x.nama), json!(x.aktif as i64), json!(ada as i64), r3(i.bcm), r3(i.ton), r3(i.ga), Value::Array(xy)]
        })
        .collect();
    let kolom = ["id", "rl_atas", "rl_bawah", "kode", "nama", "aktif", "dihitung", "bcm", "ton", "kadar", "titik_xy"];
    Tabel { nama: "asmined".into(), kunci: vec!["id".into()], kolom: kolom.map(String::from).into(), baris, penuh: true }
}

/// Seluruh langkah `PDB.sync`: berkas di folder `dir` dipakai sebagai dasar, diperbarui di salinan kerja, lalu ditulis kembali.
pub fn ke_folder(akar: &Path, dir: &Path, kunci: &str, pengguna: &str, versi: &str, tabel: &[Tabel]) -> Result<(), String> {
    let (p, d) = (lokasi(&akar.join("projdb"), &format!("{kunci}|{}", dir.display())), dir.join(NAMA));
    match fs::read(&d) {
        Ok(b) => muat(&p, &b)?,
        // folder tanpa database mulai dari kosong: salinan kerja lama bisa milik folder lain yang pernah ada di alamat ini
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => match fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
            _ => {}
        },
        Err(e) => return Err(format!("{NAMA} tidak terbaca: {e}")),
    }
    sinkron(&p, kunci, "bm", pengguna, versi, &crate::waktu::db(crate::waktu::sekarang()), tabel)?;
    crate::folder::tulis_aman(&d, &fs::read(&p).map_err(|e| e.to_string())?)
}

/// Perbarui tabel dan catat riwayat. `waktu` = "YYYY-MM-DD HH:MM:SS". Hasil: ringkasan per tabel.
pub fn sinkron(p: &Path, kunci: &str, app: &str, pengguna: &str, versi: &str, waktu: &str, tabel: &[Tabel]) -> Result<Value, String> {
    let mut c = sambung(p)?;
    let tx = c.transaction().map_err(galat)?;
    let mut ringkas = Map::new();
    for t in tabel {
        let (n, r) = satu_tabel(&tx, app, pengguna, waktu, t).map_err(galat)?;
        ringkas.insert(n, r);
    }
    let ringkas = Value::Object(ringkas);
    let teks = serde_json::to_string(&ringkas).unwrap().replace("\":", "\": ").replace(",\"", ", \"");
    (|| {
        for v in VIEW {
            tx.execute_batch(v)?;
        }
        for (k, v) in [("schema", "1"), ("kunci_proyek", kunci), (&format!("terakhir_{}", pengenal(app)), waktu)] {
            tx.execute("INSERT OR REPLACE INTO meta VALUES (?,?)", [k, v])?;
        }
        tx.execute("INSERT INTO sinkron(waktu,pengguna,aplikasi,versi,ringkasan) VALUES (?,?,?,?,?)", [waktu, pengguna, app, versi, &teks])?;
        tx.commit()
    })()
    .map_err(galat)?;
    Ok(json!({"ok": true, "tabel": ringkas, "waktu": waktu}))
}

fn satu_tabel(c: &Connection, app: &str, pengguna: &str, waktu: &str, t: &Tabel) -> Result<(String, Value), rusqlite::Error> {
    let nama = pengenal(&t.nama);
    let kol: Vec<String> = t.kolom.iter().map(|x| pengenal(x)).collect();
    let kk: Vec<String> = if t.kunci.is_empty() { kol[..1].to_vec() } else { t.kunci.iter().map(|x| pengenal(x)).collect() };
    let ki: Vec<usize> = kk.iter().filter_map(|k| kol.iter().position(|x| x == k)).collect();
    let ada = kolom(c, &nama)?;
    let pertama = ada.is_empty();
    if pertama {
        c.execute_batch(&format!("CREATE TABLE \"{nama}\" ({}); CREATE INDEX \"ix_{nama}_kunci\" ON \"{nama}\" ({});", kutip(&kol), kutip(&kk)))?;
    } else {
        for x in kol.iter().filter(|x| !ada.contains(x)) {
            c.execute_batch(&format!("ALTER TABLE \"{nama}\" ADD COLUMN \"{x}\""))?;
        }
    }
    let sel = kutip(&kol);
    // isi lama per kunci; urutannya dipakai saat mencatat baris yang dihapus
    let mut lama: Vec<(String, i64, Vec<Sql>)> = vec![];
    let mut letak: HashMap<String, usize> = HashMap::new();
    if !pertama {
        let mut q = c.prepare(&format!("SELECT rowid, {sel} FROM \"{nama}\""))?;
        let mut r = q.query([])?;
        while let Some(b) = r.next()? {
            let v = (0..kol.len()).map(|i| b.get(i + 1)).collect::<Result<Vec<Sql>, _>>()?;
            let k = py_daftar(&ki.iter().map(|&i| v[i].clone()).collect::<Vec<_>>());
            let isi = (k.clone(), b.get(0)?, v);
            match letak.get(&k) {
                Some(&i) => lama[i] = isi,
                None => {
                    letak.insert(k, lama.len());
                    lama.push(isi);
                }
            }
        }
    }
    let mut ins = c.prepare(&format!("INSERT INTO \"{nama}\" ({sel}) VALUES ({})", vec!["?"; kol.len()].join(",")))?;
    let mut upd = c.prepare(&format!("UPDATE \"{nama}\" SET {} WHERE rowid=?", kol.iter().map(|x| format!("\"{x}\"=?")).collect::<Vec<_>>().join(", ")))?;
    let (mut tambah, mut ubah, mut hapus) = (0, 0, 0);
    let mut lihat = HashSet::new();
    let mut log: Vec<(String, &str, Option<String>, Option<String>)> = vec![];
    for r in &t.baris {
        let v: Vec<Sql> = r.iter().map(norma).collect();
        let k = py_daftar(&ki.iter().map(|&i| v[i].clone()).collect::<Vec<_>>());
        if !lihat.insert(k.clone()) {
            continue;
        }
        match letak.get(&k).map(|&i| &lama[i]) {
            None => {
                ins.execute(rusqlite::params_from_iter(&v))?;
                tambah += 1;
                if !pertama {
                    log.push((k, "tambah", None, Some(py_kamus(&kol, &v))));
                }
            }
            Some((_, id, o)) if !(o.len() == v.len() && o.iter().zip(&v).all(|(a, b)| sama(a, b))) => {
                let mut a: Vec<&dyn ToSql> = v.iter().map(|x| x as &dyn ToSql).collect();
                a.push(id);
                upd.execute(&a[..])?;
                ubah += 1;
                log.push((k, "ubah", Some(py_kamus(&kol, o)), Some(py_kamus(&kol, &v))));
            }
            _ => {}
        }
    }
    if t.penuh {
        for (k, id, o) in &lama {
            if !lihat.contains(k) {
                c.execute(&format!("DELETE FROM \"{nama}\" WHERE rowid=?"), [id])?;
                hapus += 1;
                log.push((k.clone(), "hapus", Some(py_kamus(&kol, o)), None));
            }
        }
    }
    if pertama && !t.baris.is_empty() {
        let k = kol.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(", ");
        log = vec![("*".into(), "impor", None, Some(format!("{{\"baris\": {}, \"kolom\": [{k}]}}", lihat.len())))];
    }
    if log.len() > 5000 {
        log.truncate(5000);
        log.push(("*".into(), "ringkas", None, Some(format!("{{\"tambah\": {tambah}, \"ubah\": {ubah}, \"hapus\": {hapus}}}"))));
    }
    let mut q = c.prepare("INSERT INTO riwayat(waktu,pengguna,aplikasi,tabel,kunci,aksi,data_lama,data_baru) VALUES (?,?,?,?,?,?,?,?)")?;
    for (k, a, l, b) in log {
        q.execute(rusqlite::params![waktu, pengguna, app, nama, k, a, l, b])?;
    }
    let r = json!({"baris": lihat.len(), "tambah": if pertama { lihat.len() } else { tambah }, "ubah": ubah, "hapus": hapus});
    Ok((nama, r))
}

#[derive(Debug, Clone, Default)]
pub struct Info {
    pub tabel: Vec<(String, i64)>,
    pub view: Vec<String>,
    /// waktu, pengguna, aplikasi, tabel, kunci, aksi
    pub riwayat: Vec<[String; 6]>,
    /// waktu, pengguna, aplikasi, versi
    pub sinkron: Option<[String; 4]>,
    pub ukuran: u64,
}

/// Isi database untuk ditampilkan; dibuka hanya-baca.
pub fn info(p: &Path, n: usize) -> Result<Info, String> {
    let c = Connection::open_with_flags(p, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(galat)?;
    (|| {
        let nama = |q: &str| -> Result<Vec<String>, rusqlite::Error> { c.prepare(q)?.query_map([], |r| r.get(0))?.collect() };
        let t = |r: &rusqlite::Row, i: usize| r.get::<_, Option<String>>(i).map(Option::unwrap_or_default);
        let mut tabel = vec![];
        for x in nama("SELECT name FROM sqlite_master WHERE type='table' AND name NOT IN ('sqlite_sequence') ORDER BY name")? {
            let k = c.query_row(&format!("SELECT COUNT(*) FROM \"{x}\""), [], |r| r.get(0))?;
            tabel.push((x, k));
        }
        let riwayat = c
            .prepare("SELECT waktu,pengguna,aplikasi,tabel,kunci,aksi FROM riwayat ORDER BY id DESC LIMIT ?")?
            .query_map([n as i64], |r| Ok([t(r, 0)?, t(r, 1)?, t(r, 2)?, t(r, 3)?, t(r, 4)?, t(r, 5)?]))?
            .collect::<Result<_, _>>()?;
        let sinkron = c
            .prepare("SELECT waktu,pengguna,aplikasi,versi FROM sinkron ORDER BY id DESC LIMIT 1")?
            .query_map([], |r| Ok([t(r, 0)?, t(r, 1)?, t(r, 2)?, t(r, 3)?]))?
            .next()
            .transpose()?;
        Ok(Info { tabel, view: nama("SELECT name FROM sqlite_master WHERE type='view' ORDER BY name")?, riwayat, sinkron, ukuran: p.metadata().map_or(0, |m| m.len()) })
    })()
    .map_err(galat)
}

const VIEW: [&str; 2] = [include_str!("view_rekap_flitch.sql"), include_str!("view_assay_domain.sql")];
