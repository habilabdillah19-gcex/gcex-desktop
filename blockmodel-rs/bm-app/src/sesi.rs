//! Alur project: membuka, menyambung ke folder, menyimpan otomatis, konflik, menutup. Tampilannya di `ui_proyek.rs`.
use crate::App;
use crate::kerja::Balasan;
use bm_core::folder::{self, Cadangan, Folder, Hasil, Isi, Pemakai, Saya};
use bm_core::kemas;
use bm_core::lokal::Entri;
use bm_core::prj::{self, Arsip};
use bm_core::projdb;
use bm_core::proyek::{self, Proyek, Sumber};
use bm_core::{json, waktu};
use serde_json::{Value, json};
use std::fs;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub type Bersama<T> = Arc<Mutex<T>>;
pub fn kunci<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Keadaan folder untuk ditampilkan; diperbarui setiap pekerjaan selesai, jadi jendela tidak menunggu folder jaringan.
#[derive(Debug, Clone, Default)]
pub struct Tampak {
    pub nama: String,
    pub dir: PathBuf,
    pub base: i64,
    pub hanya_baca: bool,
    pub oleh: String,
    pub konflik: Option<Value>,
    pub galat: String,
    pub simpanan: Option<(i64, String)>,
    pub ekspor: bool,
}
impl Tampak {
    pub fn dari(f: &Folder) -> Tampak {
        Tampak {
            nama: f.nama(),
            dir: f.dir.clone(),
            base: f.base,
            hanya_baca: f.hanya_baca,
            oleh: f.oleh.clone(),
            konflik: f.konflik.clone(),
            galat: f.galat.clone(),
            simpanan: f.simpanan.clone(),
            ekspor: f.ekspor,
        }
    }
}

/// Letak file sumber block model yang tercatat di project.
#[derive(Debug, Clone, PartialEq)]
pub enum LetakSumber {
    TidakAda,
    /// belum dicari
    Dicari,
    Berkas(PathBuf),
    /// di dalam .prj yang dibuka
    Arsip(PathBuf, String),
    Hilang,
}

/// Folder yang sedang dibuka, menunggu jawaban pengguna.
pub struct Buka {
    pub folder: Folder,
    pub isi: kemas::Isi,
}

pub enum Dialog {
    Pesan(String, String),
    /// nama pengguna; sesudahnya sambungkan folder ini bila ada
    Nama(String, Option<PathBuf>),
    Dipakai(Buka, Pemakai),
    Rusak(Buka, String, String),
    TanpaData(Buka),
    Cadangan(Vec<Cadangan>, Option<usize>),
    Sambungkan { s: Sumber, salin: bool, pesan: String, beda: Option<PathBuf> },
    SalinSumber(Sumber),
    PrjSumber(Sumber, bool),
    Database(Box<projdb::Info>),
    Lepas,
    Hapus(String),
    HapusBlok,
    /// judul, isi, tombol tindakan, tindakannya
    Tanya(String, String, String, Box<dyn FnOnce(&mut App) + Send>),
    /// judul, isi, pilihan (tombol, tindakannya)
    Pilih(String, String, Vec<(String, Box<dyn FnOnce(&mut App) + Send>)>),
    /// folder kosong: buat project baru dari file block model
    ProyekBaru(PathBuf),
    /// alasan, dan langkah yang menunggu jawaban
    BelumAman(String, Tunda),
    Lisensi,
    Syarat,
    Tentang,
}

/// Langkah yang baru dijalankan sesudah semua perubahan tersimpan: menutup, atau membuka project lain.
pub struct Tunda {
    sejak: Instant,
    pub tutup: bool,
    aksi: Box<dyn FnOnce(&mut App) + Send>,
}

#[cfg(test)]
impl Tunda {
    pub fn mundurkan(&mut self, d: Duration) {
        self.sejak = self.sejak.checked_sub(d).unwrap();
    }
}

const JEDA_SIMPAN: Duration = Duration::from_secs(3);
const JEDA_ULANG: Duration = Duration::from_secs(15);
const JEDA_DETAK: Duration = Duration::from_secs(60);
const BATAS_TUNGGU: Duration = Duration::from_secs(20);

impl App {
    pub fn saya(&self) -> Saya {
        let nama = if self.pengguna.is_empty() { "tanpa-nama".to_string() } else { self.pengguna.clone() };
        Saya { nama, sesi: self.sesi.clone(), perangkat: self.perangkat.clone() }
    }
    fn folder_baru(&self, d: &Path) -> Folder {
        Folder::baru(d, self.saya(), Arc::new(waktu::sekarang))
    }
    pub fn galat_kerja(&mut self) {
        self.sibuk = None;
        self.salin = None;
        self.membaca.clear();
        self.bersihkan_macet();
        self.kabar("Pekerjaan latar berhenti karena galat tak terduga. Pekerjaan Anda masih terbuka; coba simpan sebagai .dh3d.", true);
    }
    /// Pekerjaan di antrean folder yang menahan tombol. Bila dibatalkan pengguna (jaringan macet), hasilnya dibuang.
    fn kerjakan(&mut self, teks: impl Into<String>, f: impl FnOnce() -> Balasan + Send + 'static) {
        self.sibuk = Some((teks.into(), Instant::now()));
        self.sibuk_nomor += 1;
        let n = self.sibuk_nomor;
        self.kerja.antri(move || {
            let b = f();
            Box::new(move |a: &mut App| {
                if a.sibuk_nomor == n {
                    a.sibuk = None;
                    b(a);
                }
            })
        });
    }
    pub fn batalkan_sibuk(&mut self) {
        self.sibuk = None;
        self.sibuk_nomor += 1;
        self.tinggalkan_macet();
        self.kabar("Dibatalkan. Folder di jaringan tidak merespons.", true);
    }

    // ---------- simpan dulu, baru pindah ----------
    pub fn belum_lokal(&self) -> bool {
        self.proyek.is_some() && self.ubah != self.aman_lokal
    }
    pub fn belum_folder(&self) -> bool {
        self.folder.is_some() && !self.tampak.hanya_baca && (self.ubah != self.aman_folder || self.tampak.konflik.is_some())
    }
    pub fn belum_aman(&self) -> bool {
        self.belum_lokal() || self.belum_folder()
    }
    pub fn sesudah_aman(&mut self, tutup: bool, aksi: impl FnOnce(&mut App) + Send + 'static) {
        self.demo_henti();
        if self.belum_aman() {
            self.simpan(tutup, if tutup { "saat menutup" } else { "otomatis" });
        }
        self.tunda = Some(Tunda { sejak: Instant::now(), tutup, aksi: Box::new(aksi) });
        self.cek_tunda();
    }
    fn cek_tunda(&mut self) {
        let Some(t) = &self.tunda else { return };
        let lama = t.sejak.elapsed() > BATAS_TUNGGU;
        if (self.kerja.menyimpan() || self.menunggu_db()) && !lama {
            return;
        }
        let t = self.tunda.take().unwrap();
        let e = if self.belum_lokal() {
            if self.lokal_galat.is_empty() { "simpanan di komputer ini belum selesai".into() } else { self.lokal_galat.clone() }
        } else if self.belum_folder() {
            if self.tampak.konflik.is_some() {
                "versi di folder berbeda (konflik) dan belum dipilih".into()
            } else if !self.tampak.galat.is_empty() {
                self.tampak.galat.clone()
            } else {
                "folder proyek tidak merespons".into()
            }
        } else if t.tutup && !self.membaca.is_empty() {
            "file yang diimport masih dibaca; bila ditutup sekarang, isinya tidak masuk project".into()
        } else if t.tutup && self.salin.is_some() {
            "file masih disalin; bila ditutup sekarang, file itu tidak jadi".into()
        } else {
            (t.aksi)(self);
            return;
        };
        self.dialog = Some(Dialog::BelumAman(e, t));
    }
    /// Pengguna memilih tetap lanjut. Antrean folder yang mungkin macet ditinggalkan.
    pub fn lanjut_tanpa_aman(&mut self, t: Tunda) {
        if self.kerja.menyimpan() {
            self.tinggalkan_macet();
        }
        (t.aksi)(self);
    }
    /// Antrean folder macet: pakai antrean baru. Folder yang masih dipegang pekerjaan macet dilepas dari jendela supaya
    /// pekerjaan berikutnya tidak ikut menunggu; bisa dihubungkan lagi lewat bilah peringatan.
    fn tinggalkan_macet(&mut self) {
        self.kerja.ganti_antrean_folder();
        if self.folder.as_ref().is_some_and(|f| f.try_lock().is_err()) {
            self.tertunda = Some((self.tampak.dir.clone(), self.tampak.base));
            self.folder = None;
            self.tampak = Tampak::default();
        }
    }

    // ---------- membuka ----------
    /// Folder dari jendela pilih folder / folder terakhir.
    pub fn buka_folder(&mut self, d: PathBuf) {
        if self.pengguna.is_empty() {
            self.dialog = Some(Dialog::Nama(String::new(), Some(d)));
            return;
        }
        self.sesudah_aman(false, move |a| a.baca_folder(d));
    }
    fn baca_folder(&mut self, d: PathBuf) {
        let f = self.folder_baru(&d);
        let ada = self.proyek.is_some();
        self.kerjakan(format!("Membuka folder {}…", d.display()), move || {
            let r = f.intip();
            let l = f.dipakai();
            Box::new(move |a| {
                match r {
                    Err(e) => a.pesan("Folder tidak bisa dibuka", e),
                    Ok(Isi::Kosong) if ada => a.sambungkan(f, 0, true),
                    Ok(Isi::Kosong) => a.dialog = Some(Dialog::ProyekBaru(f.dir.clone())),
                    Ok(Isi::Rusak(e, None)) => a.pesan("File proyek rusak", format!("File proyek di folder rusak ({e}) dan tidak ada backup yang valid.")),
                    Ok(Isi::Rusak(e, Some((n, isi)))) => a.dialog = Some(Dialog::Rusak(Buka { folder: f, isi }, e, n)),
                    Ok(Isi::Ada(isi)) => a.cek_pemakai(Buka { folder: f, isi }, l),
                }
            })
        });
    }
    /// Berkas utama rusak: buka dari cadangan yang ditawarkan.
    pub fn buka_dari_cadangan(&mut self, b: Buka) {
        self.kerjakan("Memeriksa pemakai lain…", move || {
            let l = b.folder.dipakai();
            Box::new(move |a: &mut App| a.cek_pemakai(b, l))
        });
    }
    pub fn cek_pemakai(&mut self, b: Buka, l: Option<Pemakai>) {
        match l {
            Some(l) => self.dialog = Some(Dialog::Dipakai(b, l)),
            None => self.baca_data(b),
        }
    }
    pub fn baca_data(&mut self, b: Buka) {
        self.kerjakan(format!("Membaca proyek dari folder {}…", b.folder.nama()), move || {
            let d = b.folder.muat_data(&b.isi);
            let perlu = !json::teks(&b.isi.body, "dataHash").is_empty();
            match d {
                None if perlu => Box::new(move |a: &mut App| {
                    a.dialog = Some(Dialog::TanpaData(b));
                }) as Balasan,
                d => {
                    let nama = json::teks(&b.isi.meta, "name").to_string();
                    rakit(b, d.unwrap_or_else(|| proyek::data_kosong(&nama)))
                }
            }
        });
    }
    pub fn buka_tanpa_data(&mut self, b: Buka) {
        let nama = json::teks(&b.isi.meta, "name").to_string();
        self.kerjakan("Membuka proyek…", move || rakit(b, proyek::data_kosong(&nama)));
    }

    /// Berkas `.prj` / `.dh3d`, atau block model `.mdl` / CSV.
    pub fn buka_berkas(&mut self, p: PathBuf) {
        if p.extension().is_some_and(|e| ["mdl", "csv", "txt"].iter().any(|x| e.eq_ignore_ascii_case(x))) {
            self.buka_impor(p, None);
            return;
        }
        self.sesudah_aman(false, move |a| a.baca_berkas(p));
    }
    fn baca_berkas(&mut self, p: PathBuf) {
        self.kerjakan(format!("Membuka {}…", p.display()), move || {
            let r = if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("prj")) {
                Arsip::buka(&p).and_then(|a| Ok((a.proyek()?, a.sumber(), json::teks(&a.manifest, "createdBy").to_string())))
            } else {
                fs::read_to_string(&p).map_err(|e| format!("file tidak terbaca ({e})")).and_then(|t| Ok((Proyek::dari_dh3d(&t)?, vec![], String::new())))
            };
            Box::new(move |a: &mut App| {
                match r {
                    Err(e) => a.pesan("File tidak bisa dibuka", format!("{}\n\n{e}", p.display())),
                    Ok((pr, s, oleh)) => {
                        let nama = pr.nama.clone();
                        a.mulai(pr, None);
                        if let Some((n, _)) = s.into_iter().next() {
                            a.sumber = LetakSumber::Arsip(p, n);
                        }
                        a.kotor();
                        a.cari_folder_lama(0);
                        a.kabar(format!("Proyek {nama} dibuka{}.", if oleh.is_empty() { String::new() } else { format!(" (dibuat {oleh})") }), false);
                    }
                }
            })
        });
    }
    /// Dari daftar proyek di komputer ini: langsung dari foldernya bila terjangkau.
    pub fn buka_lokal(&mut self, e: &Entri) {
        let (nama, dir) = (e.nama.clone(), e.folder.clone());
        self.sesudah_aman(false, move |a| a.baca_lokal(nama, dir));
    }
    fn baca_lokal(&mut self, nama: String, dir: Option<PathBuf>) {
        let l = self.lokal.clone();
        self.kerjakan(format!("Membuka {nama}…"), move || {
            if let Some(d) = dir.filter(|d| d.join(folder::UTAMA).is_file()) {
                return Box::new(move |a: &mut App| a.buka_folder(d));
            }
            let r = kunci(&l).muat(&nama);
            Box::new(move |a: &mut App| match r {
                Err(e) => a.pesan("Proyek tidak bisa dibuka", e),
                Ok(p) => {
                    a.mulai(p, None);
                    let rev = kunci(&a.pref).folder(&nama).map_or(0, |f| f.1);
                    a.cari_folder_lama(rev);
                }
            })
        });
    }
    /// Project ini pernah tersimpan di folder: sambungkan lagi. Versi folder yang berbeda dan lebih baru dari `rev` → konflik.
    fn cari_folder_lama(&mut self, rev: i64) {
        let Some(nama) = self.proyek.as_ref().map(|p| p.nama.clone()) else { return };
        let f = kunci(&self.pref).folder(&nama);
        if let Some((d, _)) = f {
            self.tertunda = Some((d, rev));
            self.hubungkan();
        } else {
            self.cari_sumber();
        }
    }
    /// Tombol "Hubungkan sekarang" / "Hubungkan lagi".
    pub fn hubungkan(&mut self) {
        if self.folder.is_some() {
            self.simpan(true, "hubungkan lagi");
            return;
        }
        let Some((d, rev)) = self.tertunda.clone() else { return };
        if self.pengguna.is_empty() {
            self.dialog = Some(Dialog::Nama(String::new(), None));
            return;
        }
        let f = self.folder_baru(&d);
        self.kerjakan(format!("Menghubungkan ke {}…", d.display()), move || {
            let ada = d.is_dir();
            Box::new(move |a: &mut App| {
                if ada {
                    a.sambungkan(f, rev, false);
                } else {
                    a.kabar(format!("Folder {} belum terjangkau. Pekerjaan tersimpan di komputer ini.", d.display()), true);
                }
            })
        });
    }
    /// Project yang terbuka → folder ini. `baru` = folder masih kosong.
    pub fn sambungkan(&mut self, f: Folder, rev: i64, baru: bool) {
        let Some(p) = self.proyek.clone() else { return };
        self.lepas_folder();
        let mut f = f;
        self.kerjakan("Menghubungkan folder proyek…", move || {
            let lain = f.dipakai();
            let r = f.sambung(&p, rev);
            if let Some(o) = &lain {
                f.hanya_baca = true;
                f.oleh = o.nama.clone();
            } else if r.is_ok() {
                f.detak();
                if baru {
                    let _ = f.simpan(&p, true, "proyek baru di folder");
                }
            }
            Box::new(move |a: &mut App| {
                if let Err(e) = r {
                    a.pesan("Folder tidak bisa dihubungkan", e);
                    return;
                }
                if f.konflik.is_none() {
                    kunci(&a.pref).setel_folder(&p.nama, Some((&f.dir, f.base)));
                }
                a.pasang_folder(f);
                a.kotor(); // perubahan yang dibuat saat terputus ikut tersimpan
                if a.sumber == LetakSumber::TidakAda || matches!(a.sumber, LetakSumber::Hilang) {
                    a.cari_sumber();
                } else if baru && let Some(s) = a.proyek.as_ref().and_then(Proyek::sumber) {
                    a.dialog = Some(Dialog::SalinSumber(s));
                }
            })
        });
    }
    fn pasang_folder(&mut self, f: Folder) {
        self.tertunda = None;
        let t = Tampak::dari(&f);
        if t.hanya_baca {
            self.kabar(format!("Hanya-baca: proyek sedang dipakai {}. Anda bisa melihat dan mengekspor; perubahan tidak disimpan ke folder.", t.oleh), true);
        } else if t.konflik.is_none() {
            self.kabar(format!("Terhubung ke folder proyek {}. Simpan otomatis dan backup berversi aktif.", t.nama), false);
        }
        kunci(&self.pref).setel("folder_terakhir", json!(t.dir.to_string_lossy()));
        self.folder_terakhir = Some(t.dir.clone());
        self.tampak = t;
        self.folder = Some(Arc::new(Mutex::new(f)));
        self.detak_akhir = Instant::now();
    }

    /// Pasang project di jendela menggantikan yang sebelumnya (yang sudah disimpan lewat `sesudah_aman`).
    pub fn mulai(&mut self, p: Proyek, f: Option<Folder>) {
        self.demo_henti();
        self.tutup_proyek();
        self.sumber = if p.sumber().is_some() { LetakSumber::Hilang } else { LetakSumber::TidakAda };
        self.pilih = "proj".into();
        self.proyek = Some(p.clone());
        self.nomor += 1;
        self.ubah += 1;
        let (l, ubah, dari_folder) = (self.lokal.clone(), self.ubah, f.is_some());
        self.kerja.simpan_lokal(move || {
            let mut l = kunci(&l);
            l.mulai();
            let r = l.simpan(&p, ubah);
            if dari_folder {
                l.di_folder(&p.nama, ubah);
            }
            Box::new(move |a: &mut App| a.catat_lokal(r, ubah))
        });
        if let Some(f) = f {
            self.aman_folder = ubah;
            let nama = self.proyek.as_ref().map(|p| p.nama.clone()).unwrap();
            kunci(&self.pref).setel_folder(&nama, Some((&f.dir, f.base)));
            self.pasang_folder(f);
            let g = self.folder.clone().unwrap();
            self.kerja.antri(move || {
                let mut g = kunci(&g);
                g.detak();
                let t = Tampak::dari(&g);
                Box::new(move |a: &mut App| {
                    a.segarkan_tampak(t);
                })
            });
            self.cari_sumber();
        }
    }
    fn segarkan_tampak(&mut self, t: Tampak) -> bool {
        let sama = self.folder.is_some() && self.tampak.dir == t.dir;
        if sama {
            self.tampak = t;
        }
        sama
    }

    // ---------- menyimpan ----------
    /// Tandai ada perubahan; disimpan otomatis 3 detik kemudian.
    pub fn kotor(&mut self) {
        self.ubah += 1;
        self.kotor_sejak = Some(Instant::now());
    }
    fn catat_lokal(&mut self, r: Result<Option<String>, String>, ubah: u64) {
        match r {
            Ok(geser) => {
                self.lokal_galat.clear();
                self.aman_lokal = self.aman_lokal.max(ubah);
                self.lokal_pada = Some(waktu::sekarang());
                if let Some(n) = geser {
                    self.pesan("Project senama diamankan", format!("Di komputer ini sudah ada project senama yang belum masuk folder proyek. Project itu tidak ditimpa, melainkan disimpan sebagai \"{n}\" di daftar layar awal."));
                }
            }
            Err(e) => {
                if self.lokal_galat != e {
                    self.kabar(format!("Salinan di komputer ini gagal disimpan: {e}"), true);
                }
                self.lokal_galat = e;
                self.ulangi_nanti();
            }
        }
    }
    fn ulangi_nanti(&mut self) {
        self.kotor_sejak = self.kotor_sejak.or(Some(Instant::now() + JEDA_ULANG));
    }
    pub fn simpan(&mut self, paksa: bool, alasan: &'static str) {
        self.demo_henti(); // isi demo tidak pernah tersimpan
        self.catat_tampilan();
        let Some(p) = self.proyek.clone() else { return };
        self.kotor_sejak = None;
        let ubah = self.ubah;
        let (l, q) = (self.lokal.clone(), p.clone());
        self.kerja.simpan_lokal(move || {
            let r = kunci(&l).simpan(&q, ubah);
            Box::new(move |a: &mut App| a.catat_lokal(r, ubah))
        });
        let Some(f) = self.folder.clone().filter(|_| !self.tampak.hanya_baca) else {
            if paksa && self.folder.is_none() {
                self.kabar("Tersimpan di komputer ini. Hubungkan folder proyek agar aman dan bisa dipakai tim.", false);
            }
            return;
        };
        self.kerja.simpan_folder(move || {
            let mut f = kunci(&f);
            let r = f.simpan(&p, paksa, alasan);
            let t = Tampak::dari(&f);
            Box::new(move |a: &mut App| {
                let baru_galat = a.tampak.galat.is_empty();
                if !a.segarkan_tampak(t) {
                    return; // folder sudah dilepas atau diganti sejak pekerjaan ini diantrekan
                }
                match r {
                    Err(e) => {
                        a.ulangi_nanti();
                        if paksa || baru_galat {
                            a.kabar(format!("Gagal menyimpan ke folder proyek: {e}. Pekerjaan tetap disimpan di komputer ini."), true);
                        }
                    }
                    Ok(Hasil::Konflik) => {}
                    Ok(Hasil::HanyaBaca(o)) => a.kabar(format!("Proyek sekarang dipakai {o}. GC-Ex Anda beralih ke hanya-baca; perubahan Anda tetap tersimpan di komputer ini."), true),
                    Ok(_) => {
                        a.masuk_folder(&p.nama, ubah);
                        a.dig.db_perlu = true;
                        if paksa {
                            a.kabar(format!("Tersimpan di folder {} (rev {}) + backup.", a.tampak.nama, a.tampak.base), false);
                        }
                    }
                }
            })
        });
    }
    /// Perubahan sampai `ubah` sudah ada di folder.
    fn masuk_folder(&mut self, nama: &str, ubah: u64) {
        self.aman_folder = self.aman_folder.max(ubah);
        kunci(&self.pref).setel_folder(nama, Some((&self.tampak.dir, self.tampak.base)));
        let (l, n) = (self.lokal.clone(), nama.to_string());
        self.kerja.simpan_lokal(move || {
            kunci(&l).di_folder(&n, ubah);
            Box::new(|_| {})
        });
    }

    /// Dipanggil tiap frame: simpan otomatis, detak kunci, coba ulang.
    pub fn detik(&mut self) {
        let t = Instant::now();
        if self.demo.is_none() && self.proyek.is_some() && self.kotor_sejak.is_some_and(|k| t.checked_duration_since(k).is_some_and(|d| d > JEDA_SIMPAN)) {
            self.simpan(false, "otomatis");
        }
        if let Some(f) = self.folder.clone().filter(|_| t - self.detak_akhir > JEDA_DETAK) {
            self.detak_akhir = t;
            self.kerja.antri(move || {
                let mut f = kunci(&f);
                let o = f.detak();
                let t = Tampak::dari(&f);
                Box::new(move |a: &mut App| {
                    if a.segarkan_tampak(t)
                        && let Some(o) = o
                    {
                        a.kabar(format!("Proyek sekarang dipakai {o} di komputer lain. GC-Ex Anda beralih ke hanya-baca agar tidak saling menimpa."), true);
                    }
                })
            });
        }
        self.cek_tunda();
        // kunci dilepas di latar; folder yang macet tidak menahan jendela lebih dari 3 detik
        if self.pamit.is_some_and(|m| !self.kerja.sibuk() || t - m > Duration::from_secs(3)) {
            self.boleh_tutup = true;
        }
        // berkas dari baris perintah atau dari jendela kedua, sesudah gerbang terbuka dan tidak ada yang menunggu jawaban
        if self.gerbang == crate::gerbang::Gerbang::Buka && self.dialog.is_none() && self.sibuk.is_none() && self.tunda.is_none() && self.impor.is_none() && self.salin.is_none() && self.membaca.is_empty() {
            if self.nanti.is_none() {
                self.nanti = self.titipan.as_ref().and_then(|t| t.ambil());
                self.fokus |= self.nanti.is_some();
            }
            match self.nanti.take() {
                Some(p) if p.is_dir() => self.buka_folder(p),
                Some(p) if !p.as_os_str().is_empty() => self.buka_berkas(p),
                _ => {}
            }
        }
    }

    // ---------- konflik ----------
    pub fn muat_versi_folder(&mut self) {
        self.catat_tampilan();
        let (Some(p), Some(f)) = (self.proyek.clone(), self.folder.clone()) else { return };
        let dir = self.tampak.dir.clone();
        self.kerjakan("Mengamankan versi Anda…", move || {
            let r = kunci(&f).amankan_untuk_muat(&p);
            Box::new(move |a: &mut App| match r {
                Err(e) => a.pesan("Versi folder belum dimuat", format!("Versi Anda tidak bisa diamankan ke backup ({e}), jadi versi folder tidak dimuat supaya pekerjaan Anda tidak hilang.")),
                Ok(()) => {
                    // versi kita sudah ada di backup/KONFLIK_…; bila pembukaan batal, project ini masih bisa dihubungkan lagi
                    let rev = a.tampak.base;
                    a.lepas_folder();
                    a.tertunda = Some((dir.clone(), rev));
                    a.baca_folder(dir);
                }
            })
        });
    }
    pub fn pakai_versi_saya(&mut self) {
        self.catat_tampilan();
        let (Some(p), Some(f), ubah) = (self.proyek.clone(), self.folder.clone(), self.ubah) else { return };
        self.kerjakan("Menyimpan versi Anda…", move || {
            let mut f = kunci(&f);
            let r = f.pakai_versi_saya(&p);
            if matches!(r, Ok(Hasil::Tersimpan)) {
                f.detak();
            }
            let t = Tampak::dari(&f);
            Box::new(move |a: &mut App| {
                a.segarkan_tampak(t);
                match r {
                    Ok(Hasil::Tersimpan) => {
                        a.masuk_folder(&p.nama, ubah);
                        a.dig.db_perlu = true;
                        a.kabar(format!("Versi Anda disimpan ke folder sebagai rev {}. Versi sebelumnya diamankan di backup/SEBELUM_TIMPA_….", a.tampak.base), false);
                    }
                    Ok(_) => a.kabar("Versi Anda belum disimpan: proyek sedang dipakai orang lain.", true),
                    Err(e) => a.kabar(format!("Gagal menyimpan: {e}"), true),
                }
            })
        });
    }

    // ---------- cadangan ----------
    pub fn lihat_cadangan(&mut self) {
        let Some(f) = self.folder.clone() else { return };
        self.kerja.antri(move || {
            let l = kunci(&f).daftar_cadangan();
            Box::new(move |a: &mut App| a.dialog = Some(Dialog::Cadangan(l, None)))
        });
    }
    pub fn pulihkan(&mut self, c: Cadangan) {
        let (Some(mut p), Some(f)) = (self.proyek.clone(), self.folder.clone()) else { return };
        self.kerjakan("Memulihkan dari backup…", move || {
            let mut f = kunci(&f);
            let r = f.pulihkan(&mut p, &c);
            let t = Tampak::dari(&f);
            Box::new(move |a: &mut App| {
                a.segarkan_tampak(t);
                match r {
                    Ok(Hasil::Tersimpan) => {
                        // blok yang selesai dimuat selagi memulihkan tetap ikut
                        if let Some(bx) = a.proyek.as_ref().and_then(|q| q.work.get("bx")).filter(|_| a.v.blok.is_some() && p.work.get("bx").is_none()) {
                            Arc::make_mut(&mut p.work)["bx"] = bx.clone();
                        }
                        a.proyek = Some(p);
                        a.ketik_site = None;
                        a.nomor += 1;
                        a.baca_tampilan();
                        if a.v.blok.is_none() {
                            a.sumber = LetakSumber::Hilang;
                            a.v.dicoba = None;
                            a.cari_sumber();
                        }
                        a.kotor();
                        a.kabar(format!("Dipulihkan dari backup rev {}. Disimpan sebagai rev {}.", json::bulat(&c.meta, "rev"), a.tampak.base), false);
                    }
                    Ok(_) => a.kabar("Tidak dipulihkan: folder hanya-baca atau sedang konflik.", true),
                    Err(e) => a.pesan("Tidak bisa dipulihkan", e),
                }
            })
        });
    }

    // ---------- file sumber ----------
    /// Cari file sumber block model di folder proyek; bila tidak ada, tawarkan "Sambungkan file".
    pub fn cari_sumber(&mut self) {
        let Some(s) = self.proyek.as_ref().and_then(Proyek::sumber) else { return };
        if matches!(self.sumber, LetakSumber::Arsip(..) | LetakSumber::Berkas(_)) {
            return;
        }
        let Some(f) = self.folder.as_ref().map(|_| self.folder_baru(&self.tampak.dir)) else {
            self.sumber = LetakSumber::Hilang;
            return;
        };
        self.sumber = LetakSumber::Dicari;
        let nomor = self.nomor;
        self.kerja.terpisah(move |_| {
            let r = f.cari_sumber(&s.nama, s.ukuran).map(|p| (p, false)).or_else(|| f.cari_dalam(&s.nama, s.ukuran));
            Box::new(move |a: &mut App| {
                if a.nomor != nomor {
                    return;
                }
                match r {
                    Some((p, false)) => a.sumber = LetakSumber::Berkas(p),
                    r => {
                        a.sumber = LetakSumber::Hilang;
                        if a.dialog.is_none() {
                            a.dialog = Some(Dialog::Sambungkan { s, salin: true, pesan: String::new(), beda: r.map(|x| x.0) });
                        }
                    }
                }
            })
        });
    }
    /// Salin file sumber ke folder proyek/sumber/. `dari` = lokasi pilihan pengguna, atau letak yang sudah diketahui.
    pub fn salin_sumber(&mut self, s: Sumber, dari: LetakSumber) {
        let Some(f) = self.folder.as_ref().map(|_| self.folder_baru(&self.tampak.dir)) else { return };
        let (nomor, tmp) = (self.nomor, self.tmp());
        self.salin = Some(format!("Menyalin {} ke folder proyek…", s.nama));
        self.kerja.terpisah(move |lapor| {
            let r = (|| {
                let (p, sementara) = siapkan(&dari, &tmp)?;
                let mut r = fs::File::open(&p).map_err(|e| folder::galat_io(&e))?;
                let total = r.metadata().map_or(0, |m| m.len());
                let mut akhir = Instant::now();
                let h = f.salin_sumber(&mut r, total, &s.nama, &mut |n, t| {
                    if akhir.elapsed() > Duration::from_millis(300) {
                        akhir = Instant::now();
                        let m = format!("Menyalin {} ke sumber/: {}% dari {}", s.nama, folder::persen(n, t), proyek::ukuran(t));
                        lapor(Box::new(move |a: &mut App| a.salin = Some(m)));
                    }
                    true
                });
                if sementara {
                    let _ = fs::remove_file(p);
                }
                h
            })();
            Box::new(move |a: &mut App| {
                a.salin = None;
                match r {
                    Ok(p) => {
                        a.kabar(format!("{} tersalin ke folder proyek sumber/.", p.file_name().unwrap_or_default().to_string_lossy()), false);
                        if a.nomor == nomor {
                            a.sumber = LetakSumber::Berkas(p);
                        }
                    }
                    Err(e) => a.kabar(format!("Gagal menyalin file sumber: {e}"), true),
                }
            })
        });
    }
    pub fn tmp(&self) -> PathBuf {
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.akar.join("sementara").join(format!("sumber-{}-{n}", self.sesi))
    }

    // ---------- menyimpan berkas ----------
    pub fn simpan_dh3d(&mut self, ke: PathBuf) {
        self.catat_tampilan();
        let Some(p) = self.proyek.clone() else { return };
        self.simpan_ke(ke, move |w| {
            use std::io::Write;
            w.write_all(p.ke_dh3d().as_bytes()).map_err(|e| folder::galat_io(&e))
        });
    }
    pub fn simpan_prj(&mut self, ke: PathBuf, sumber: Option<(String, LetakSumber)>) {
        self.catat_tampilan();
        let Some(p) = self.proyek.clone() else { return };
        let (oleh, tmp) = (self.pengguna.clone(), self.tmp());
        self.simpan_ke(ke, move |w| {
            let s = sumber.map(|(n, l)| siapkan(&l, &tmp).map(|x| (n, x))).transpose()?;
            let r = prj::tulis(w, &p, &oleh, s.as_ref().map(|(n, x)| (n.as_str(), x.0.as_path())), waktu::sekarang());
            if let Some((_, (f, true))) = s {
                let _ = fs::remove_file(f);
            }
            r.map(|_| ())
        });
    }
    pub fn ekstrak_sumber(&mut self, ke: PathBuf) {
        let LetakSumber::Arsip(p, n) = self.sumber.clone() else { return };
        self.simpan_ke(ke, move |w| Arsip::buka(&p)?.salin(&format!("sumber/{n}"), w));
    }
    /// Tulis lewat berkas sementara lalu ganti nama: file lama tidak rusak bila penulisan gagal.
    fn simpan_ke(&mut self, ke: PathBuf, isi: impl FnOnce(&mut BufWriter<fs::File>) -> Result<(), String> + Send + 'static) {
        self.salin = Some(format!("Menyimpan {}…", ke.display()));
        self.kerja.terpisah(move |_| {
            let tmp = ke.with_file_name(format!("{}.{}.tmp", ke.file_name().unwrap_or_default().to_string_lossy(), std::process::id()));
            let r = (|| {
                use std::io::Write;
                let io = |e: std::io::Error| folder::galat_io(&e);
                let mut w = BufWriter::new(fs::File::create(&tmp).map_err(io)?);
                isi(&mut w)?;
                w.flush().map_err(io)?;
                w.get_ref().sync_all().map_err(io)?;
                drop(w);
                fs::rename(&tmp, &ke).map_err(io)?;
                ke.metadata().map(|m| m.len()).map_err(io)
            })();
            if r.is_err() {
                let _ = fs::remove_file(&tmp);
            }
            Box::new(move |a: &mut App| {
                a.salin = None;
                match r {
                    Ok(n) => a.kabar(format!("{} tersimpan ({}).", ke.display(), proyek::ukuran(n)), false),
                    Err(e) => a.pesan("File tidak tersimpan", format!("{}\n\n{e}", ke.display())),
                }
            })
        });
    }

    // ---------- database ----------
    /// Tombol "Sinkronkan sekarang": ditulis walau isinya sama dengan yang terakhir dikirim.
    pub fn sinkronkan_db(&mut self) {
        if self.folder.is_none() || self.v.bahan().is_none() || self.tampak.hanya_baca || self.tampak.konflik.is_some() {
            self.kabar("Database proyek ditulis hanya bila folder proyek tersambung, boleh ditulis, dan block model terbuka.", true);
            return;
        }
        self.dig.db_akhir = None;
        self.dig.db_perlu = true;
        self.dig.db_kabar = true;
    }
    pub fn lihat_database(&mut self) {
        if self.folder.is_none() {
            self.pesan("Database proyek", "Database proyek aktif bila proyek disimpan di folder proyek.");
            return;
        }
        let d = self.tampak.dir.join(projdb::NAMA);
        self.kerja.antri(move || {
            let r = if d.is_file() { projdb::info(&d, 15).map(Some) } else { Ok(None) };
            Box::new(move |a: &mut App| match r {
                Ok(Some(i)) => a.dialog = Some(Dialog::Database(Box::new(i))),
                Ok(None) => a.pesan("Database proyek", "gcex_proyek.db belum ada di folder ini. Berkasnya dibuat saat project yang berisi block model disimpan ke folder."),
                Err(e) => a.pesan("Database proyek", e),
            })
        });
    }

    // ---------- menutup ----------
    /// Lepas kunci di antrean folder, jadi tidak mendahului simpanan sebelumnya.
    fn lepas_folder(&mut self) {
        let Some(f) = self.folder.take() else { return };
        self.tampak = Tampak::default();
        self.kerja.antri(move || {
            kunci(&f).lepas_kunci();
            Box::new(|_| {})
        });
    }
    fn tutup_proyek(&mut self) {
        self.lepas_folder();
        self.lepas_blok();
        self.proyek = None;
        self.sp = Default::default();
        self.dig = Default::default();
        self.membaca.clear();
        self.ketik_site = None;
        self.kotor_sejak = None;
        self.tertunda = None;
        self.lokal_galat.clear();
        self.sumber = LetakSumber::TidakAda;
    }
    pub fn ke_layar_awal(&mut self) {
        self.sesudah_aman(false, |a| {
            a.tutup_proyek();
            a.segarkan_daftar();
        });
    }
    pub fn segarkan_daftar(&mut self) {
        let (l, p) = (self.lokal.clone(), kunci(&self.pref).clone());
        self.kerja.simpan_lokal(move || {
            let d = kunci(&l).daftar(&p);
            Box::new(move |a: &mut App| a.daftar = d)
        });
    }
    pub fn hapus_lokal(&mut self, n: String) {
        kunci(&self.pref).setel_folder(&n, None);
        let l = self.lokal.clone();
        self.kerja.simpan_lokal(move || {
            let r = kunci(&l).hapus(&n);
            Box::new(move |a: &mut App| {
                if let Err(e) = r {
                    a.kabar(format!("Salinan \"{n}\" tidak bisa dihapus: {e}"), true);
                }
            })
        });
        self.segarkan_daftar();
    }
    pub fn lepas_dari_folder(&mut self) {
        self.sesudah_aman(false, |a| {
            a.lepas_folder();
            if let Some(p) = &a.proyek {
                kunci(&a.pref).setel_folder(&p.nama, None);
            }
            a.kabar("Folder proyek dilepas. Pekerjaan tetap tersimpan di komputer ini.", false);
        });
    }
    /// Jendela akan ditutup: simpan, lepas kunci, baru boleh tutup.
    pub fn minta_tutup(&mut self) {
        let sedang = self.tunda.as_ref().is_some_and(|t| t.tutup) || self.pamit.is_some() || matches!(self.dialog, Some(Dialog::BelumAman(..)));
        if !sedang {
            self.sesudah_aman(true, |a| {
                a.lepas_folder();
                a.pamit = Some(Instant::now());
            });
        }
    }
}

fn rakit(mut b: Buka, data: Value) -> Balasan {
    let p = b.folder.pasang(b.isi, data);
    Box::new(move |a: &mut App| {
        a.mulai(p, Some(b.folder));
    })
}

/// File sumber sebagai berkas biasa; `true` = salinan sementara yang harus dihapus pemanggil.
pub fn siapkan(l: &LetakSumber, tmp: &Path) -> Result<(PathBuf, bool), String> {
    match l {
        LetakSumber::Berkas(p) => Ok((p.clone(), false)),
        LetakSumber::Arsip(p, n) => {
            let io = |e: std::io::Error| folder::galat_io(&e);
            fs::create_dir_all(tmp.parent().unwrap()).map_err(io)?;
            let mut w = BufWriter::new(fs::File::create(tmp).map_err(io)?);
            Arsip::buka(p)?.salin(&format!("sumber/{n}"), &mut w)?;
            w.into_inner().map_err(|e| e.to_string())?;
            Ok((tmp.into(), true))
        }
        _ => Err("file sumber block model tidak tersedia".into()),
    }
}
