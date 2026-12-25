//! Kirim register ke workbook Excel yang SUDAH ADA (`xlsx_patch.py`): hanya sel tujuan yang disunting di XML sheet-nya,
//! bagian lain disalin apa adanya sehingga rumus, grafik, format bersyarat, dan makro tetap utuh.
//! - kolom dicocokkan dengan nama header; kolom berumus tidak pernah ditimpa;
//! - baris baru ditaruh sesudah baris terakhir yang kolom kuncinya terisi;
//! - salinan cadangan dibuat dulu, lalu file diganti dalam satu langkah.
use crate::asmined::register::Isi;
use crate::prj::Arsip;
use crate::waktu;
use crate::xml::{self, Dokumen, Elemen};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ditulis,
    Rumus,
    TidakAda,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Baris {
    pub kode: String,
    pub baris: u32,
    /// `false` = memperbarui baris yang sudah ada
    pub baru: bool,
}
/// Yang akan, atau sudah, ditulis.
#[derive(Debug, Clone, Default)]
pub struct Rencana {
    pub sheet: String,
    pub baris_header: u32,
    pub kolom_kunci: String,
    /// header, huruf kolom, keadaannya
    pub peta: Vec<(String, String, Status)>,
    pub baris: Vec<Baris>,
    /// kode dan alasannya
    pub lewat: Vec<(String, String)>,
    pub peringatan: Vec<String>,
    pub cadangan: Option<PathBuf>,
}
impl Rencana {
    pub fn baru(&self) -> usize {
        self.baris.iter().filter(|b| b.baru).count()
    }
    pub fn diperbarui(&self) -> usize {
        self.baris.len() - self.baru()
    }
}
pub struct Kirim<'a> {
    pub kepala: &'a [String],
    pub baris: &'a [Vec<Isi>],
    /// kosong = dicari sendiri
    pub sheet: &'a str,
    pub kunci: &'a str,
    /// kode yang sudah ada diperbarui, bukan dilewati
    pub perbarui: bool,
}

fn norma(t: &str) -> String {
    t.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}
pub fn huruf(mut i: u32) -> String {
    let mut s = String::new();
    while i > 0 {
        s.insert(0, (b'A' + ((i - 1) % 26) as u8) as char);
        i = (i - 1) / 26;
    }
    s
}
/// "$AB$12" → (28, 12)
fn alamat(t: &str) -> Option<(u32, u32)> {
    let t = t.replace('$', "").to_uppercase();
    let n = t.find(|c: char| c.is_ascii_digit())?;
    let k = t[..n].chars().try_fold(0u32, |k, c| c.is_ascii_uppercase().then(|| k.checked_mul(26)?.checked_add(c as u32 - 64)).flatten())?;
    Some((k, t[n..].parse().ok()?)).filter(|x| x.0 > 0)
}
fn letak(dasar: &str, tuju: &str) -> String {
    if let Some(t) = tuju.strip_prefix('/') {
        return t.into();
    }
    let mut o: Vec<&str> = dasar.rsplit_once('/').map_or(vec![], |x| x.0.split('/').collect());
    for p in tuju.split('/') {
        match p {
            ".." => drop(o.pop()),
            "" | "." => {}
            p => o.push(p),
        }
    }
    o.join("/")
}

struct Buku {
    z: Arsip,
    sheet: Vec<(String, String)>,
    teks: Vec<String>,
}
impl Buku {
    fn isi(&self, n: &str) -> Result<Dokumen, String> {
        let mut b = vec![];
        self.z.salin(n, &mut b)?;
        xml::baca(&b)
    }
    fn ada(&self, n: &str) -> bool {
        self.z.berkas.iter().any(|b| b.nama == n)
    }
    /// Id → (jenis, bagian)
    fn hubungan(&self, bagian: &str) -> Result<HashMap<String, (String, String)>, String> {
        let (d, f) = bagian.rsplit_once('/').unwrap_or(("", bagian));
        let n = format!("{d}/_rels/{f}.rels");
        if !self.ada(&n) {
            return Ok(HashMap::new());
        }
        let r = self.isi(&n)?;
        let a = |e: &Elemen, k: &str| xml::buka_lolos(e.a(k).unwrap_or(""));
        Ok(r.akar.el().filter(|e| e.lokal() == "Relationship" && e.a("TargetMode") != Some("External")).map(|e| (a(e, "Id"), (a(e, "Type").rsplit('/').next().unwrap().into(), letak(bagian, &a(e, "Target"))))).collect())
    }
    fn buka(p: &Path) -> Result<Buku, String> {
        let bukan = "Bukan workbook Excel .xlsx / .xlsm (format .xls lama atau berkata sandi tidak didukung; simpan ulang sebagai .xlsx di Excel).";
        let mut b = Buku { z: Arsip::buka_zip(p).map_err(|_| bukan)?, sheet: vec![], teks: vec![] };
        if !b.ada("xl/workbook.xml") {
            return Err(bukan.into());
        }
        let (w, r) = (b.isi("xl/workbook.xml")?, b.hubungan("xl/workbook.xml")?);
        for s in w.akar.cari("sheets").into_iter().flat_map(Elemen::el).filter(|e| e.lokal() == "sheet") {
            let id = s.atr.iter().find(|x| x.0.ends_with(":id")).map_or("", |x| &x.1);
            if let Some((_, t)) = r.get(id).filter(|x| x.0 == "worksheet") {
                b.sheet.push((xml::buka_lolos(s.a("name").unwrap_or("")), t.clone()));
            }
        }
        if let Some((_, t)) = r.values().find(|x| x.0 == "sharedStrings" && b.ada(&x.1)) {
            b.teks = b.isi(t)?.akar.el().filter(|e| e.lokal() == "si").map(|e| e.teks_t("rPh")).collect();
        }
        Ok(b)
    }
    fn nilai(&self, c: &Elemen) -> Option<String> {
        if c.a("t") == Some("inlineStr") {
            return Some(c.teks_t(""));
        }
        let v = c.cari("v")?.teks();
        if c.a("t") == Some("s") { self.teks.get(v.trim().parse::<usize>().ok()?).cloned() } else { Some(v) }
    }
}
/// Baris dan sel tanpa alamat (sah menurut standar) diberi alamatnya.
fn alamati(sd: &mut Elemen) -> Result<(), String> {
    let mut r = 0;
    for i in &mut sd.anak {
        let xml::Isi::El(b) = i else { continue };
        r = b.a("r").map_or(Ok(r + 1), |t| t.parse::<u32>()).map_err(|_| "nomor baris di sheet rusak")?;
        if b.a("r").is_none() {
            b.setel("r", &r.to_string());
        }
        let mut k = 0;
        for i in &mut b.anak {
            let xml::Isi::El(c) = i else { continue };
            if c.lokal() != "c" {
                continue;
            }
            k = c.a("r").map_or(Some(k + 1), |t| alamat(t).map(|x| x.0)).ok_or("alamat sel di sheet rusak")?;
            if c.a("r").is_none() {
                c.setel("r", &format!("{}{r}", huruf(k)));
            }
        }
    }
    Ok(())
}
fn no(b: &Elemen) -> u32 {
    b.a("r").unwrap().parse().unwrap()
}
fn kol(c: &Elemen) -> u32 {
    alamat(c.a("r").unwrap()).unwrap().0
}
fn sel(b: &Elemen) -> impl Iterator<Item = &Elemen> {
    b.el().filter(|e| e.lokal() == "c")
}
/// Baris header terbaik di 30 baris pertama: (baris, nama header → kolom)
fn pindai(b: &Buku, sd: &Elemen, mau: &BTreeSet<String>) -> (u32, HashMap<String, u32>) {
    let mut baik = (0, HashMap::new());
    for row in sd.el().filter(|e| e.lokal() == "row").take_while(|e| no(e) <= 30) {
        let mut k = HashMap::new();
        for c in sel(row) {
            let n = norma(&b.nilai(c).unwrap_or_default());
            if mau.contains(&n) {
                k.entry(n).or_insert(kol(c));
            }
        }
        if k.len() > baik.1.len() {
            baik = (no(row), k);
        }
    }
    baik
}
fn setel_sel(c: &mut Elemen, v: &Isi) {
    let w = c.awalan().to_string();
    c.anak.clear();
    c.atr.retain(|a| a.0 != "t");
    let teks = |e: &str, t: &str| {
        let mut e = Elemen::baru(&w, e);
        e.anak.push(xml::Isi::Teks(xml::lolos(t)));
        e
    };
    match v {
        Isi::N(v) if v.is_finite() => c.anak.push(xml::Isi::El(teks("v", &crate::js::angka(*v)))),
        Isi::T(t) if !t.trim().is_empty() => {
            c.setel("t", "inlineStr");
            let mut t2 = teks("t", t);
            if t.trim() != t {
                t2.setel("xml:space", "preserve");
            }
            c.anak.push(xml::Isi::El(Elemen { anak: vec![xml::Isi::El(t2)], ..Elemen::baru(&w, "is") }));
        }
        _ => {}
    }
}
fn terkunci(p: &Path) -> String {
    format!("Workbook '{}' sedang dibuka di Excel atau dipakai program lain. Simpan dan tutup dulu, lalu kirim lagi. File asli tidak berubah.", p.file_name().unwrap_or_default().to_string_lossy())
}
fn periksa_kunci(p: &Path) -> Result<(), String> {
    std::fs::OpenOptions::new().read(true).write(true).open(p).map(drop).map_err(|_| terkunci(p))
}

/// Rencana saja (`tulis` = false), atau tulis ke workbook `p`.
pub fn kirim(p: &Path, a: &Kirim, tulis: bool, ms: i64) -> Result<Rencana, String> {
    if !p.is_file() {
        return Err(format!("File tidak ditemukan: {}", p.display()));
    }
    let akhiran = p.extension().unwrap_or_default().to_string_lossy().to_string();
    if !["xlsx", "xlsm"].contains(&akhiran.to_lowercase().as_str()) {
        return Err("Hanya file .xlsx / .xlsm yang bisa ditulisi.".into());
    }
    if tulis {
        periksa_kunci(p)?;
    }
    let buku = Buku::buka(p)?;
    if !a.sheet.is_empty() && !buku.sheet.iter().any(|s| s.0 == a.sheet) {
        return Err(format!("Sheet '{}' tidak ada. Sheet tersedia: {}", a.sheet, buku.sheet.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(", ")));
    }
    let mau: BTreeSet<String> = a.kepala.iter().map(|h| norma(h)).filter(|h| !h.is_empty()).collect();
    let mut pilih: Option<(&(String, String), Dokumen, u32, HashMap<String, u32>)> = None;
    for s in buku.sheet.iter().filter(|s| a.sheet.is_empty() || s.0 == a.sheet) {
        let mut d = buku.isi(&s.1)?;
        let Some(sd) = d.akar.cari_mut("sheetData") else { continue };
        alamati(sd)?;
        let (h, k) = pindai(&buku, sd, &mau);
        if pilih.as_ref().is_none_or(|q| k.len() > q.3.len()) {
            pilih = Some((s, d, h, k));
        }
    }
    let Some((s, mut dok, hdr, peta)) = pilih.filter(|q| q.3.len() >= 2) else {
        return Err("Header register (mis. 'Kode Poligon GC') tidak ditemukan di sheet mana pun.".into());
    };
    let ki = a.kepala.iter().position(|h| h == a.kunci).unwrap_or(0);
    let kk = *peta.get(&norma(&a.kepala[ki])).ok_or_else(|| format!("Kolom kunci '{}' tidak ada di sheet '{}'.", a.kepala[ki], s.0))?;

    let sd = dok.akar.cari_mut("sheetData").unwrap();
    let (mut rumus, mut rumus_akhir, mut ada, mut akhir) = (BTreeSet::new(), 0, HashMap::<String, u32>::new(), hdr);
    let mut terisi = BTreeSet::new();
    for row in sd.el().filter(|e| e.lokal() == "row" && no(e) > hdr) {
        let r = no(row);
        for c in sel(row) {
            let k = kol(c);
            if c.cari("f").is_some() {
                rumus.insert(k);
                rumus_akhir = rumus_akhir.max(r);
            } else if let Some(v) = buku.nilai(c).filter(|v| !v.is_empty()) {
                terisi.insert((r, k));
                if k == kk {
                    ada.entry(v.trim().to_uppercase()).or_insert(r);
                    akhir = akhir.max(r);
                }
            }
        }
    }
    let mut n = Rencana { sheet: s.0.clone(), baris_header: hdr, kolom_kunci: huruf(kk), ..Default::default() };
    let mut kolom = vec![];
    for (i, h) in a.kepala.iter().enumerate() {
        n.peta.push(match peta.get(&norma(h)) {
            None => (h.clone(), String::new(), Status::TidakAda),
            Some(k) if rumus.contains(k) => (h.clone(), huruf(*k), Status::Rumus),
            Some(k) => {
                kolom.push((i, *k));
                (h.clone(), huruf(*k), Status::Ditulis)
            }
        });
    }
    let (mut lihat, mut nxt, mut isi) = (BTreeSet::new(), akhir + 1, vec![]);
    for r in a.baris {
        let k = match r.get(ki) {
            Some(Isi::T(t)) => t.trim().to_string(),
            Some(Isi::N(v)) => crate::js::angka(*v),
            None => continue,
        };
        if k.is_empty() {
            continue;
        }
        let u = k.to_uppercase();
        if !lihat.insert(u.clone()) {
            n.lewat.push((k, "ganda di kiriman GC-Ex".into()));
            continue;
        }
        match ada.get(&u) {
            Some(b) if a.perbarui => n.baris.push(Baris { kode: k, baris: *b, baru: false }),
            Some(b) => {
                n.lewat.push((k, format!("sudah ada di baris {b}")));
                continue;
            }
            None => {
                n.baris.push(Baris { kode: k, baris: nxt, baru: true });
                nxt += 1;
            }
        }
        isi.push(r);
    }
    let ujung = n.baris.iter().map(|b| b.baris).max().unwrap_or(0);
    if !rumus.is_empty() && ujung > rumus_akhir {
        n.peringatan.push(format!("Rumus di sheet hanya sampai baris {rumus_akhir}; baris setelahnya akan berisi input tanpa rumus. Tarik (fill down) rumus di Excel sampai baris {ujung}."));
    }
    let timpa: BTreeSet<u32> = n.baris.iter().filter(|b| b.baru && kolom.iter().any(|k| terisi.contains(&(b.baris, k.1)))).map(|b| b.baris).collect();
    if !timpa.is_empty() {
        n.peringatan.push(format!("Baris {} sudah berisi data tetapi kolom kuncinya kosong; isinya akan tertimpa.", timpa.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")));
    }
    // tabel Excel yang header-nya di baris header register ikut diperpanjang
    let mut ganti = vec![];
    for (_, t) in buku.hubungan(&s.1)?.into_values().filter(|x| x.0 == "table" && buku.ada(&x.1)) {
        let mut d = buku.isi(&t)?;
        let Some((a1, b1)) = d.akar.a("ref").and_then(|r| r.split_once(':')).and_then(|(a, b)| Some((alamat(a)?, alamat(b)?))) else { continue };
        if a1.1 != hdr || ujung <= b1.1 - d.akar.a("totalsRowCount").map_or(0, |t| t.parse().unwrap_or(0)) {
            continue;
        }
        if d.akar.a("totalsRowCount").is_some_and(|t| t != "0") {
            return Err(format!("Tabel register di sheet '{}' punya baris total (Total Row) tepat di bawah datanya. Matikan Total Row di Excel, simpan, lalu kirim lagi.", s.0));
        }
        let r = format!("{}{}:{}{ujung}", huruf(a1.0), a1.1, huruf(b1.0));
        d.akar.setel("ref", &r);
        if let Some(f) = d.akar.cari_mut("autoFilter") {
            f.setel("ref", &r);
        }
        ganti.push((t, d.tulis()));
    }
    if !tulis || n.baris.is_empty() {
        return Ok(n);
    }

    let w = sd.awalan().to_string();
    // baris terurut menurut nomornya, supaya sisipan tidak mencari ulang
    let mut baris: BTreeMap<u32, usize> = sd.anak.iter().enumerate().filter_map(|(i, x)| if let xml::Isi::El(e) = x { (e.lokal() == "row").then(|| (no(e), i)) } else { None }).collect();
    for (b, v) in n.baris.iter().zip(isi) {
        let r = b.baris;
        if !baris.contains_key(&r) {
            let i = baris.range(..r).next_back().map_or(0, |x| x.1 + 1);
            let mut e = Elemen::baru(&w, "row");
            e.setel("r", &r.to_string());
            sd.anak.insert(i, xml::Isi::El(e));
            baris.values_mut().filter(|j| **j >= i).for_each(|j| *j += 1);
            baris.insert(r, i);
        }
        let ambil = |sd: &Elemen, r: u32| baris.get(&r).map(|i| if let xml::Isi::El(e) = &sd.anak[*i] { e.clone() } else { unreachable!() });
        let atas = ambil(sd, r - 1);
        let xml::Isi::El(row) = &mut sd.anak[baris[&r]] else { unreachable!() };
        for (i, k) in &kolom {
            let ada = row.anak.iter().position(|x| matches!(x, xml::Isi::El(e) if e.lokal() == "c" && kol(e) == *k));
            let j = ada.unwrap_or_else(|| {
                let mut c = Elemen::baru(&w, "c");
                c.setel("r", &format!("{}{r}", huruf(*k)));
                // ikut format sel di atasnya
                if let Some(s) = atas.as_ref().and_then(|a| sel(a).find(|c| kol(c) == *k)).and_then(|c| c.a("s")) {
                    c.setel("s", s);
                }
                let j = row.anak.iter().position(|x| matches!(x, xml::Isi::El(e) if e.lokal() != "c" || kol(e) > *k)).unwrap_or(row.anak.len());
                row.anak.insert(j, xml::Isi::El(c));
                j
            });
            let xml::Isi::El(c) = &mut row.anak[j] else { unreachable!() };
            setel_sel(c, v.get(*i).unwrap_or(&Isi::T(String::new())));
        }
        row.atr.retain(|a| a.0 != "spans"); // opsional; dihapus agar tidak salah bila kolom bertambah
    }
    if let Some(d) = dok.akar.cari_mut("dimension")
        && let Some((x, y)) = d.a("ref").and_then(|r| r.split_once(':')).map(|x| (x.0.to_string(), x.1.to_string()))
        && let Some((k, _)) = alamat(&y).filter(|y| ujung > y.1)
    {
        d.setel("ref", &format!("{x}:{}{ujung}", huruf(k)));
    }
    ganti.push((s.1.clone(), dok.tulis()));
    // Excel menghitung ulang semua rumus saat file dibuka
    let mut wb = buku.isi("xl/workbook.xml")?;
    if wb.akar.cari("calcPr").is_none() {
        let sesudah = ["oleSize", "customWorkbookViews", "pivotCaches", "smartTagPr", "smartTagTypes", "webPublishing", "fileRecoveryPr", "webPublishObjects", "extLst"];
        let i = wb.akar.anak.iter().position(|x| matches!(x, xml::Isi::El(e) if sesudah.contains(&e.lokal()))).unwrap_or(wb.akar.anak.len());
        let c = Elemen::baru(wb.akar.awalan(), "calcPr");
        wb.akar.anak.insert(i, xml::Isi::El(c));
    }
    wb.akar.cari_mut("calcPr").unwrap().setel("fullCalcOnLoad", "1");
    ganti.push(("xl/workbook.xml".into(), wb.tulis()));
    let isi = buku.z.ganti(&ganti)?;
    drop(buku);

    let g = |e: std::io::Error| format!("Gagal menulis di folder workbook ({e}). File asli tidak berubah.");
    let (dir, batang) = (p.parent().unwrap_or(Path::new(".")), p.file_stem().unwrap_or_default().to_string_lossy().to_string());
    let bd = dir.join("_backup_gcex");
    std::fs::create_dir_all(&bd).map_err(g)?;
    let bak = bd.join(format!("{batang}_{}.{akhiran}", waktu::cap(ms)));
    std::fs::copy(p, &bak).map_err(g)?;
    let sementara = dir.join(format!(".gcex-{}.{akhiran}", waktu::cap(ms)));
    let hasil = std::fs::write(&sementara, isi).map_err(g).and_then(|_| periksa_kunci(p)).and_then(|_| {
        // OneDrive, antivirus, atau pengindeks kadang memegang file sebentar
        (0..8).any(|k| std::fs::rename(&sementara, p).is_ok() || { std::thread::sleep(std::time::Duration::from_millis(250 * (k + 1))); false }).then_some(()).ok_or_else(|| terkunci(p))
    });
    if let Err(e) = hasil {
        let _ = std::fs::remove_file(&sementara);
        return Err(e);
    }
    n.cadangan = Some(bak);
    // simpan 30 cadangan terakhir workbook ini
    let mut lama: Vec<PathBuf> = std::fs::read_dir(&bd).into_iter().flatten().flatten().map(|e| e.path()).filter(|q| {
        let t = q.file_name().unwrap_or_default().to_string_lossy();
        t.strip_prefix(&format!("{batang}_")).and_then(|t| t.strip_suffix(&format!(".{akhiran}"))).is_some_and(|t| t.len() == waktu::cap(0).len() && t.bytes().all(|b| b.is_ascii_digit() || b == b'-'))
    }).collect();
    lama.sort();
    for q in lama.iter().rev().skip(30) {
        let _ = std::fs::remove_file(q);
    }
    Ok(n)
}
