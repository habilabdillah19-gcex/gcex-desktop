//! Folder proyek (penyimpanan tim), sama dengan bab FOLDER PROYEK HTML + `fp2.js` + `sambung.js`:
//! ```text
//! gcex_project.json   pekerjaan          gcex_data.json   data spasial (ditulis hanya bila berubah)
//! gcex.lock           pemakai aktif      backup/          40 versi + harian/ (90) + data/ + KONFLIK_…
//! sumber/             file block model   export/<tanggal>/ salinan ekspor
//! ```
//! Tidak ada yang ditulis saat hanya-baca, saat konflik, atau saat kunci orang lain masih hidup.
use crate::{js, json, kemas, proyek::Proyek, waktu};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub const UTAMA: &str = "gcex_project.json";
pub const DATA: &str = "gcex_data.json";
pub const KUNCI: &str = "gcex.lock";
const SIMPAN_CADANGAN: usize = 40;
const SIMPAN_HARIAN: usize = 90;
/// Kunci tanpa detak selama ini dianggap ditinggalkan.
const BASI: i64 = 180_000;
const JEDA_CADANGAN: i64 = 600_000;

pub type Jam = Arc<dyn Fn() -> i64 + Send + Sync>;

#[derive(Debug, Clone)]
pub struct Saya {
    pub nama: String,
    pub sesi: String,
    pub perangkat: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hasil {
    Tersimpan,
    TidakBerubah,
    /// proyek sedang dipakai orang lain
    HanyaBaca(String),
    /// folder berisi versi lebih baru; versi kita diamankan di backup/KONFLIK_…
    Konflik,
}

#[derive(Debug, Clone)]
pub struct Pemakai {
    pub nama: String,
    pub menit: i64,
}

/// Isi `gcex_project.json` saat folder dibuka.
pub enum Isi {
    Kosong,
    Ada(kemas::Isi),
    /// berkas utama rusak: sebabnya, dan cadangan valid terbaru bila ada
    Rusak(String, Option<(String, kemas::Isi)>),
}

#[derive(Debug, Clone)]
pub struct Cadangan {
    pub lokasi: PathBuf,
    pub nama: String,
    pub jenis: &'static str,
    pub ukuran: u64,
    pub meta: Value,
}

pub struct Folder {
    pub dir: PathBuf,
    pub saya: Saya,
    pub hanya_baca: bool,
    pub oleh: String,
    pub base: i64,
    /// rev yang terakhir dicoba ditulis: bila ternyata sudah masuk walau dilaporkan gagal, itu bukan konflik
    coba: i64,
    pub konflik: Option<Value>,
    pub galat: String,
    /// salin setiap ekspor ke export/<tanggal>/
    pub ekspor: bool,
    /// (waktu, pengguna) simpanan terakhir dari sesi ini
    pub simpanan: Option<(i64, String)>,
    ambil_alih: bool,
    sejak: Option<i64>,
    hash_akhir: String,
    data_tertulis: String,
    data_ingat: Option<(Arc<Value>, String)>,
    cadangan_akhir: Option<i64>,
    jam: Jam,
}

pub fn galat_io(e: &std::io::Error) -> String {
    let t = match e.kind() {
        ErrorKind::NotFound => "folder proyek dipindah / dihapus, atau jaringan terputus",
        ErrorKind::PermissionDenied => "akses ditolak: folder hanya-baca, atau file dikunci program lain (OneDrive / antivirus / Excel)",
        ErrorKind::StorageFull => "disk penuh",
        _ => return e.to_string(),
    };
    t.into()
}

/// Tulis lewat berkas sementara lalu ganti nama, jadi berkas lama tidak pernah setengah tertimpa. 4 percobaan (`FP.write`).
pub fn tulis_aman(p: &Path, isi: &[u8]) -> Result<(), String> {
    let nama = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let tmp = p.with_file_name(format!("{nama}.{}.tmp", std::process::id()));
    let mut akhir = None;
    for a in 0..4u64 {
        let r = (|| {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(isi)?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, p)
        })();
        match r {
            Ok(()) => return Ok(()),
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                let henti = matches!(e.kind(), ErrorKind::NotFound | ErrorKind::StorageFull);
                akhir = Some(e);
                if henti {
                    break;
                }
                if a < 3 {
                    std::thread::sleep(Duration::from_millis(400 * (a + 1)));
                }
            }
        }
    }
    Err(format!("gagal menulis \"{nama}\": {}", galat_io(&akhir.unwrap())))
}

/// `None` = berkas tidak ada; galat lain (jaringan putus, terkunci) dilaporkan, tidak disamakan dengan "tidak ada".
fn baca_teks(p: &Path) -> Result<Option<String>, String> {
    match fs::read(p) {
        Ok(b) => Ok(Some(String::from_utf8_lossy(&b).into_owned())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(galat_io(&e)),
    }
}
fn meta_berkas(p: &Path) -> Option<Value> {
    let mut b = vec![];
    fs::File::open(p).ok()?.take(6000).read_to_end(&mut b).ok()?;
    kemas::meta_saja(&String::from_utf8_lossy(&b))
}
/// Nama berkas (bukan folder) langsung di dalam `d`.
fn berkas(d: &Path) -> Vec<String> {
    fs::read_dir(d).map_or(vec![], |r| r.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_file())).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
}
fn subfolder(d: &Path) -> Vec<String> {
    fs::read_dir(d).map_or(vec![], |r| r.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
}

/// /^gcex_project_\d{8}-\d{6}/
fn nama_versi(n: &str) -> bool {
    n.strip_prefix("gcex_project_").is_some_and(|s| s.len() >= 15 && s.bytes().take(15).enumerate().all(|(i, b)| if i == 8 { b == b'-' } else { b.is_ascii_digit() }))
}

impl Folder {
    pub fn baru(dir: &Path, saya: Saya, jam: Jam) -> Folder {
        Folder {
            dir: dir.into(),
            saya,
            hanya_baca: false,
            oleh: String::new(),
            base: 0,
            coba: 0,
            konflik: None,
            galat: String::new(),
            ekspor: true,
            simpanan: None,
            ambil_alih: false,
            sejak: None,
            hash_akhir: String::new(),
            data_tertulis: String::new(),
            data_ingat: None,
            cadangan_akhir: None,
            jam,
        }
    }

    pub fn nama(&self) -> String {
        self.dir.file_name().map_or_else(|| self.dir.display().to_string(), |n| n.to_string_lossy().into_owned())
    }

    /// Subfolder dibuat bila perlu, tetapi folder proyeknya sendiri tidak pernah dibuat ulang (drive jaringan putus ≠ folder baru).
    fn sub(&self, jalur: &[&str]) -> Result<PathBuf, String> {
        let mut d = self.dir.clone();
        for j in jalur {
            d.push(j);
            match fs::create_dir(&d) {
                Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(format!("gagal membuat folder \"{j}\": {}", galat_io(&e))),
                _ => {}
            }
        }
        Ok(d)
    }

    // ---------- membuka ----------
    pub fn intip(&self) -> Result<Isi, String> {
        if !self.dir.is_dir() {
            return Err("folder tidak bisa dibuka (dipindah, dihapus, atau jaringan terputus)".into());
        }
        let Some(t) = baca_teks(&self.dir.join(UTAMA))? else { return Ok(Isi::Kosong) };
        match kemas::buka(&t) {
            Ok(i) if json::teks(&i.meta, "format") == "gcex-project" => Ok(Isi::Ada(i)),
            Ok(_) => Err("bukan file proyek GC-Ex".into()),
            Err(e) => Ok(Isi::Rusak(e, self.cadangan_valid())),
        }
    }

    /// Cadangan utuh terbaru (`FP.validBackup`), menurut waktu simpan lalu rev.
    fn cadangan_valid(&self) -> Option<(String, kemas::Isi)> {
        let b = self.dir.join("backup");
        let mut l: Vec<_> = berkas(&b).into_iter().filter(|n| n.starts_with("gcex_project_")).filter_map(|n| {
            let m = meta_berkas(&b.join(&n))?;
            Some((json::teks(&m, "savedAt").to_string(), json::bulat(&m, "rev"), n))
        }).collect();
        l.sort();
        l.into_iter().rev().find_map(|(_, _, n)| {
            let i = kemas::buka(&fs::read_to_string(b.join(&n)).ok()?).ok()?;
            (json::teks(&i.meta, "format") == "gcex-project").then_some((n, i))
        })
    }

    /// Data spasial milik versi ini: `gcex_data.json`, atau salinannya di backup/data bila berkas utama rusak / berbeda.
    pub fn muat_data(&self, isi: &kemas::Isi) -> Option<Value> {
        let mau = json::teks(&isi.body, "dataHash");
        let coba = |p: PathBuf| {
            let i = kemas::buka(&fs::read_to_string(p).ok()?).ok()?;
            (mau.is_empty() || json::teks(&i.meta, "hash") == mau).then_some(i.body)
        };
        coba(self.dir.join(DATA)).or_else(|| {
            if mau.is_empty() {
                return None;
            }
            let d = self.dir.join("backup").join("data");
            berkas(&d).into_iter().find_map(|n| coba(d.join(n)))
        })
    }

    /// Rakit project dari isi folder dan catat keadaannya, sehingga membuka tanpa mengubah apa pun tidak menulis apa pun.
    pub fn pasang(&mut self, isi: kemas::Isi, data: Value) -> Proyek {
        let m = &isi.meta;
        let nama = [json::teks(&data, "name"), json::teks(m, "name")].into_iter().find(|s| !s.is_empty()).unwrap_or("Proyek").to_string();
        let tgl = json::teks(m, "savedAt").to_string();
        self.base = json::bulat(m, "rev");
        let mut work = isi.body.get("work").cloned().unwrap_or(json!({}));
        if let Some(o) = work.as_object_mut() {
            o.shift_remove("date");
        }
        let p = Proyek::baru(nama, tgl, data, work);
        let dh = self.hash_data(&p);
        if json::teks(&isi.body, "dataHash") == dh && meta_berkas(&self.dir.join(DATA)).is_some_and(|m| json::teks(&m, "hash") == dh) {
            self.data_tertulis = dh.clone();
        }
        self.hash_akhir = kemas::hash(&Self::body(&p, &dh));
        p
    }

    // ---------- kunci ----------
    fn kunci_baca(&self) -> Option<Value> {
        json::baca(&fs::read_to_string(self.dir.join(KUNCI)).ok()?).ok()
    }
    fn bebas(&self, l: &Value) -> bool {
        let p = json::teks(l, "dev");
        json::teks(l, "session") == self.saya.sesi || (!p.is_empty() && p == self.saya.perangkat) || (self.jam)() - json::bulat(l, "beat") > BASI
    }
    /// Orang lain yang sedang memakai proyek ini, bila ada.
    pub fn dipakai(&self) -> Option<Pemakai> {
        let l = self.kunci_baca().filter(|l| !self.bebas(l))?;
        let menit = (((self.jam)() - json::bulat(&l, "beat")) as f64 / 60_000.0).round().max(0.0) as i64;
        Some(Pemakai { nama: json::teks(&l, "user").into(), menit })
    }
    pub fn ambil_alih(&mut self) {
        self.ambil_alih = true;
        self.hanya_baca = false;
    }
    /// Detak kunci (dipanggil saat tersambung lalu tiap 60 detik). `Some(nama)` = proyek ternyata dipakai orang lain,
    /// sesi ini beralih ke hanya-baca.
    pub fn detak(&mut self) -> Option<String> {
        if self.hanya_baca {
            return None;
        }
        if let Some(p) = self.dipakai()
            && !self.ambil_alih
        {
            self.jadi_hanya_baca(&p.nama);
            return Some(p.nama);
        }
        let t = (self.jam)();
        let sejak = *self.sejak.get_or_insert(t);
        let l = json!({"user": self.saya.nama, "session": self.saya.sesi, "dev": self.saya.perangkat, "since": sejak, "beat": t, "app": "GC-Ex", "ua": "GC-Ex Block Model native"});
        if tulis_aman(&self.dir.join(KUNCI), json::tulis(&l).as_bytes()).is_ok() {
            self.ambil_alih = false;
        }
        None
    }
    fn jadi_hanya_baca(&mut self, oleh: &str) {
        self.hanya_baca = true;
        self.oleh = oleh.into();
    }
    pub fn lepas_kunci(&self) {
        if !self.hanya_baca && self.kunci_baca().is_some_and(|l| json::teks(&l, "session") == self.saya.sesi) {
            let _ = fs::remove_file(self.dir.join(KUNCI));
        }
    }

    // ---------- menyimpan ----------
    fn hash_data(&mut self, p: &Proyek) -> String {
        if let Some((d, h)) = &self.data_ingat
            && Arc::ptr_eq(d, &p.data)
        {
            return h.clone();
        }
        let h = kemas::hash(&json::tulis(&p.data));
        self.data_ingat = Some((p.data.clone(), h.clone()));
        h
    }
    fn body(p: &Proyek, dh: &str) -> String {
        json::tulis(&json!({"work": p.kerja_folder(), "dataHash": dh, "dataFile": DATA}))
    }
    fn oleh_slug(&self) -> String {
        kemas::slug(&self.saya.nama)
    }

    /// `FP.save`. `paksa` = tulis walau tidak berubah dan buat cadangan sekarang.
    pub fn simpan(&mut self, p: &Proyek, paksa: bool, alasan: &str) -> Result<Hasil, String> {
        if self.hanya_baca {
            return Ok(Hasil::HanyaBaca(self.oleh.clone()));
        }
        if self.konflik.is_some() {
            return Ok(Hasil::Konflik);
        }
        let r = self.simpan_isi(p, paksa, alasan);
        self.galat = r.as_ref().err().cloned().unwrap_or_default();
        r
    }

    fn simpan_isi(&mut self, p: &Proyek, paksa: bool, alasan: &str) -> Result<Hasil, String> {
        let dh = self.hash_data(p);
        let body = Self::body(p, &dh);
        let bh = kemas::hash(&body);
        if !paksa && bh == self.hash_akhir && self.data_tertulis == dh {
            return Ok(Hasil::TidakBerubah);
        }
        if !self.dir.is_dir() {
            return Err("folder proyek tidak terjangkau (dipindah, dihapus, atau jaringan terputus)".into());
        }
        if let Some(l) = self.dipakai()
            && !self.ambil_alih
        {
            self.jadi_hanya_baca(&l.nama);
            return Ok(Hasil::HanyaBaca(l.nama));
        }
        let t = (self.jam)();
        let m = match baca_teks(&self.dir.join(UTAMA))? {
            Some(x) => kemas::meta_saja(&x),
            None => None,
        };
        let rev_folder = m.as_ref().map_or(0, |m| json::bulat(m, "rev"));
        if let Some(m) = m.filter(|m| rev_folder > self.base && !(json::teks(m, "session") == self.saya.sesi && rev_folder == self.coba)) {
            self.amankan(p, &body, rev_folder)?;
            self.konflik = Some(m);
            return Ok(Hasil::Konflik);
        }
        if self.data_tertulis != dh {
            let ada = meta_berkas(&self.dir.join(DATA)).is_some_and(|m| json::teks(&m, "hash") == dh);
            if !ada {
                let meta = json!({"format": "gcex-data", "version": 2, "name": p.nama, "savedAt": waktu::iso(t), "savedBy": self.saya.nama});
                let teks = kemas::kemas(meta, &json::tulis(&p.data));
                let d = self.sub(&["backup", "data"])?;
                tulis_aman(&d.join(format!("gcex_data_{}.json", dh.split('-').next().unwrap())), teks.as_bytes())?;
                tulis_aman(&self.dir.join(DATA), teks.as_bytes())?;
            }
            self.data_tertulis = dh;
        }
        let rev = rev_folder.max(self.base) + 1;
        let meta = json!({"format": "gcex-project", "version": 2, "app": crate::prj::APP, "name": p.nama, "rev": rev, "savedAt": waktu::iso(t),
            "savedBy": self.saya.nama, "session": self.saya.sesi, "why": alasan});
        let teks = kemas::kemas(meta, &body);
        if paksa || self.cadangan_akhir.is_none_or(|c| t - c > JEDA_CADANGAN) {
            let b = self.sub(&["backup"])?;
            let cap = waktu::cap(t);
            tulis_aman(&b.join(format!("gcex_project_{cap}_r{rev:06}_{}.json", self.oleh_slug())), teks.as_bytes())?;
            self.cadangan_akhir = Some(t);
            tulis_aman(&self.sub(&["backup", "harian"])?.join(format!("gcex_project_{}.json", &cap[..8])), teks.as_bytes())?;
            self.pangkas();
        }
        self.coba = rev;
        tulis_aman(&self.dir.join(UTAMA), teks.as_bytes())?;
        let baca = self.dir.join("BACA_SAYA.txt");
        if !baca.exists() {
            tulis_aman(&baca, BACA_SAYA.replace('\n', "\r\n").as_bytes())?;
        }
        self.base = rev;
        self.hash_akhir = bh;
        self.simpanan = Some((t, self.saya.nama.clone()));
        Ok(Hasil::Tersimpan)
    }

    /// Versi kita → backup/KONFLIK_…
    fn amankan(&self, p: &Proyek, body: &str, rev_lain: i64) -> Result<(), String> {
        let t = (self.jam)();
        let meta = json!({"format": "gcex-project", "version": 2, "name": p.nama, "rev": self.base, "savedAt": waktu::iso(t), "savedBy": self.saya.nama,
            "session": self.saya.sesi, "conflictWith": rev_lain});
        tulis_aman(&self.sub(&["backup"])?.join(format!("KONFLIK_{}_{}.json", waktu::cap(t), self.oleh_slug())), kemas::kemas(meta, body).as_bytes())
    }

    fn pangkas(&self) {
        let b = self.dir.join("backup");
        for (d, maks, versi) in [(b.clone(), SIMPAN_CADANGAN, true), (b.join("harian"), SIMPAN_HARIAN, false)] {
            let mut l: Vec<String> = berkas(&d).into_iter().filter(|n| if versi { nama_versi(n) } else { n.starts_with("gcex_project_") }).collect();
            l.sort();
            l.reverse();
            for n in l.into_iter().skip(maks) {
                let _ = fs::remove_file(d.join(n));
            }
        }
    }

    // ---------- konflik ----------
    /// Sambungkan project yang sudah terbuka ke foldernya: bila folder lebih baru dan isinya beda, jadi konflik.
    pub fn sambung(&mut self, p: &Proyek, base: i64) -> Result<(), String> {
        self.base = base;
        self.hash_akhir.clear();
        self.data_tertulis.clear();
        self.konflik = None;
        if let Isi::Ada(i) = self.intip()? {
            let rev = json::bulat(&i.meta, "rev");
            let dh = self.hash_data(p);
            let kita = kemas::hash(&Self::body(p, &dh));
            if kemas::hash(&json::tulis(&i.body)) == kita {
                self.base = rev;
                self.hash_akhir = kita;
                if meta_berkas(&self.dir.join(DATA)).is_some_and(|m| json::teks(&m, "hash") == dh) {
                    self.data_tertulis = dh;
                }
            } else if rev > base {
                self.konflik = Some(i.meta);
            }
        }
        Ok(())
    }

    /// Sebelum memuat versi folder: versi kita diamankan dulu. Bila gagal diamankan, versi folder tidak boleh dimuat.
    pub fn amankan_untuk_muat(&mut self, p: &Proyek) -> Result<(), String> {
        let rev = self.konflik.as_ref().map_or(0, |m| json::bulat(m, "rev"));
        let dh = self.hash_data(p);
        self.amankan(p, &Self::body(p, &dh), rev)
    }

    /// Versi kita menggantikan versi folder; versi folder disalin ke backup/SEBELUM_TIMPA_… lebih dulu.
    pub fn pakai_versi_saya(&mut self, p: &Proyek) -> Result<Hasil, String> {
        let m = self.konflik.clone().unwrap_or(json!({}));
        if let Some(t) = baca_teks(&self.dir.join(UTAMA))? {
            let siapa = json::teks(&m, "savedBy");
            let n = format!("SEBELUM_TIMPA_{}_r{}_{}.json", waktu::cap((self.jam)()), json::bulat(&m, "rev"), kemas::slug(if siapa.is_empty() { "lain" } else { siapa }));
            tulis_aman(&self.sub(&["backup"])?.join(n), t.as_bytes())?;
        }
        self.konflik = None;
        self.base = self.base.max(json::bulat(&m, "rev"));
        let r = self.simpan(p, true, "pakai versi saya");
        if r.is_err() {
            self.konflik = Some(m);
        }
        r
    }

    // ---------- cadangan ----------
    pub fn daftar_cadangan(&self) -> Vec<Cadangan> {
        let b = self.dir.join("backup");
        let mut l = vec![];
        for (d, jenis) in [(b.clone(), "versi"), (b.join("harian"), "harian")] {
            for nama in berkas(&d).into_iter().filter(|n| n.ends_with(".json")) {
                let lokasi = d.join(&nama);
                if let Some(meta) = meta_berkas(&lokasi).filter(|m| json::teks(m, "format") == "gcex-project") {
                    l.push(Cadangan { ukuran: lokasi.metadata().map_or(0, |m| m.len()), lokasi, nama, jenis, meta });
                }
            }
        }
        l.sort_by(|a, b| json::teks(&b.meta, "savedAt").cmp(json::teks(&a.meta, "savedAt")).then(b.nama.cmp(&a.nama)));
        l
    }

    /// Pulihkan pekerjaan dari cadangan; keadaan sekarang disimpan dulu sebagai versi tersendiri.
    pub fn pulihkan(&mut self, p: &mut Proyek, c: &Cadangan) -> Result<Hasil, String> {
        let i = kemas::buka(&baca_teks(&c.lokasi)?.ok_or("berkas cadangan sudah tidak ada")?).map_err(|e| format!("Backup rusak: {e}"))?;
        self.konflik = None;
        match self.simpan(p, true, "sebelum pulih")? {
            Hasil::Tersimpan => {}
            lain => return Ok(lain),
        }
        p.pasang_kerja(i.body.get("work").cloned().unwrap_or(json!({})));
        self.simpan(p, true, &format!("pulih dari rev {}", json::bulat(&c.meta, "rev")))
    }

    // ---------- file sumber ----------
    /// `FP.findFile`: folder proyek + satu tingkat subfolder (tanpa backup / export). `ukuran` 0 = ukuran bebas.
    pub fn cari_sumber(&self, nama: &str, ukuran: u64) -> Option<PathBuf> {
        let cocok = |d: &Path| {
            let p = d.join(nama);
            p.metadata().is_ok_and(|m| m.is_file() && (ukuran == 0 || m.len() == ukuran)).then_some(p)
        };
        cocok(&self.dir).or_else(|| subfolder(&self.dir).iter().filter(|n| !lewati(n)).take(41).find_map(|n| cocok(&self.dir.join(n))))
    }
    /// `FP.findDeep`: sampai 5 tingkat. Hasil kedua `true` = nama sama tetapi ukurannya berbeda dari yang tercatat.
    pub fn cari_dalam(&self, nama: &str, ukuran: u64) -> Option<(PathBuf, bool)> {
        let mut antri = VecDeque::from([(self.dir.clone(), 0)]);
        let mut beda = None;
        for _ in 0..600 {
            let Some((d, lv)) = antri.pop_front() else { break };
            let p = d.join(nama);
            if let Ok(m) = p.metadata()
                && m.is_file()
            {
                if ukuran == 0 || m.len() == ukuran {
                    return Some((p, false));
                }
                beda.get_or_insert(p);
            }
            if lv < 5 {
                antri.extend(subfolder(&d).into_iter().filter(|n| !(lv == 0 && lewati(n)) && !n.starts_with('.')).map(|n| (d.join(n), lv + 1)));
            }
        }
        beda.map(|p| (p, true))
    }

    /// Salin file block model ke sumber/ dengan nama yang tercatat di project. `maju(selesai, total)` → false = batal.
    pub fn salin_sumber(&self, dari: &mut dyn Read, total: u64, nama: &str, maju: &mut dyn FnMut(u64, u64) -> bool) -> Result<PathBuf, String> {
        let nama = Path::new(nama).file_name().ok_or("nama file sumber tidak sah")?;
        let ke = self.sub(&["sumber"])?.join(nama);
        let tmp = ke.with_file_name(format!("{}.tmp", nama.to_string_lossy()));
        let r = (|| {
            let mut f = fs::File::create(&tmp).map_err(|e| galat_io(&e))?;
            let (mut b, mut n) = (vec![0; 1 << 20], 0);
            loop {
                let k = dari.read(&mut b).map_err(|e| galat_io(&e))?;
                if k == 0 {
                    break;
                }
                f.write_all(&b[..k]).map_err(|e| galat_io(&e))?;
                n += k as u64;
                if !maju(n, total) {
                    return Err("dibatalkan".into());
                }
            }
            f.sync_all().map_err(|e| galat_io(&e))?;
            drop(f);
            fs::rename(&tmp, &ke).map_err(|e| galat_io(&e))
        })();
        if r.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        r.map(|_| ke)
    }

    /// Salinan ekspor → export/<tanggal>/. Hasil: jalur relatif, atau `None` bila tidak perlu disalin.
    pub fn salin_ekspor(&self, nama: &str, isi: &[u8]) -> Result<Option<String>, String> {
        let kecil = nama.to_lowercase();
        if !self.ekspor || self.hanya_baca || [".dh3d", ".html", ".prj"].iter().any(|x| kecil.ends_with(x)) {
            return Ok(None);
        }
        let tgl = waktu::tanggal((self.jam)());
        tulis_aman(&self.sub(&["export", &tgl])?.join(nama), isi)?;
        Ok(Some(format!("export/{tgl}/{nama}")))
    }
}

fn lewati(n: &str) -> bool {
    n.eq_ignore_ascii_case("backup") || n.eq_ignore_ascii_case("export")
}

/// Persentase salinan untuk pesan kemajuan.
pub fn persen(n: u64, total: u64) -> String {
    js::to_fixed(n as f64 / total.max(1) as f64 * 100.0, 0)
}

const BACA_SAYA: &str = include_str!("baca_saya.txt");
