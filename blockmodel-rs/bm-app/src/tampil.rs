//! Block model yang sedang tampil: memuat, mengganti, menghitung pilihan blok di latar, dan mencatat setelannya di project.
use crate::App;
use crate::kamera::{Kamera, Pandang2, Proyeksi};
use crate::kerja::Balasan;
use crate::render3d::Kotak;
use crate::sesi::{Bersama, LetakSumber, kunci, siapkan};
use bm_core::area::{Area, jangkar};
use bm_core::js;
use bm_core::model::Model;
use bm_core::pilih::{Atur, IndeksZ, Kubus, Pilihan, Sederhana, Statistik, kubus, pilih, statistik};
use bm_core::proyek::{self, Proyek};
use bm_core::sayatan::{Mode, Sayatan, Slab};
use bm_core::ukur::Ukur;
use bm_core::{sumber, waktu};
use eframe::egui;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

/// di atas ini pemilihan blok dihitung di latar, dan sayatan baru dihitung saat penggeser dilepas
const BANYAK: usize = 250_000;
/// di penampang 2D blok digambar apa adanya sampai jumlah ini
const BATAS_2D: usize = 2_000_000;

pub struct Blok {
    pub m: Arc<Model>,
    zix: Arc<Option<IndeksZ>>,
}

/// Masukan hitungan; hasil lama tetap tampil sampai yang baru selesai.
#[derive(Clone, PartialEq)]
struct Kunci {
    nomor: u64,
    atur: u64,
    slab: Vec<Slab>,
    batas: usize,
    /// kotak dipotong setebal flitch aktif (RL atas, bawah)
    jepit: Option<[f64; 2]>,
}
pub struct Hasil {
    kunci: Kunci,
    pub pilihan: Pilihan,
    pub stat: Statistik,
    pub kubus: Vec<Kubus>,
    pub sederhana: Option<Sederhana>,
    pub kotak: Arc<Vec<Kotak>>,
    /// titik nol posisi kotak, koordinat lokal
    pub asal: [f64; 3],
    /// sisi kotak terbesar
    pub sisi: f64,
    pub versi: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kinerja {
    Penuh,
    Imbang,
    Hemat,
}
pub const KINERJA: [(Kinerja, &str, &str, usize); 3] = [(Kinerja::Penuh, "full", "Kualitas penuh", 400_000), (Kinerja::Imbang, "bal", "Seimbang", 150_000), (Kinerja::Hemat, "eco", "Hemat", 60_000)];

/// Alat yang sedang memakai klik di tampilan.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Alat {
    #[default]
    Tidak,
    Ukur(Ukur),
    /// garis sayatan: titik pertama bila sudah diklik
    Garis(Option<egui::Pos2>),
}

pub struct Tampil {
    pub blok: Option<Blok>,
    nomor: u64,
    /// teks kemajuan selama membaca block model
    pub memuat: Option<String>,
    pub batal: Arc<AtomicBool>,
    /// mengapa block model yang tercatat di project tidak tampil
    pub alasan: String,
    /// letak sumber yang sudah dicoba dimuat
    pub dicoba: Option<LetakSumber>,
    pub atur: Atur,
    /// calon ukuran sub-blok minimum model bernomor itu
    calon: Option<(u64, bm_core::reporting::Calon)>,
    ubah_atur: u64,
    pub say: Sayatan,
    pub area: Area,
    pub kotor: bool,

    pub dua_d: bool,
    pub zx: f64,
    pub hover: bool,
    /// block model digambar
    pub tampak: bool,
    pub skala: bool,
    pub legenda_kecil: bool,
    pub kinerja: Kinerja,
    pub saat_lepas: bool,
    /// flitch aktif: blok yang dipakai, dan RL atas–bawahnya
    pub flitch: Option<(Slab, [f64; 2])>,
    pub kamera_ikut: bool,
    pub kam: Kamera,
    pub p2: Pandang2,
    /// tampilan perlu dipaskan ke data begitu ukuran layarnya diketahui
    pub paskan: [bool; 2],
    pub hasil: Option<Arc<Hasil>>,
    menghitung: bool,
    pub alat: Alat,
    pub pesan_alat: String,
    pub garis_tegak: bool,
    pub garis_ke_2d: bool,
    pub slicer: bool,
    /// penggeser posisi sedang ditarik
    pub draf_pos: Option<f64>,
    pub proyeksi: Option<Proyeksi>,
    pub layar: egui::Rect,
    pub gambar_png: Option<PathBuf>,
    /// diminta dari pohon; dijalankan oleh bilah tampilan
    pub minta_png: bool,
    /// potret layar dari eframe untuk `gambar_png`
    pub potret: Bersama<Option<Arc<egui::ColorImage>>>,
    pub isian_cutoff: String,
    pub bingkai: Bingkai,
}

/// Catatan kelancaran untuk laporan kinerja.
#[derive(Default)]
pub struct Bingkai {
    pub gpu: String,
    pub n: u64,
    pub total_ms: f64,
    pub maks_ms: f64,
    pub hitung_ms: f64,
}

/// Keadaan tampilan yang disisihkan selama demo.
pub struct Sisih {
    nomor: u64,
    ubah_atur: u64,
    atur: Atur,
    say: Sayatan,
    area: Area,
    kotor: bool,
    dua_d: bool,
    zx: f64,
    hover: bool,
    tampak: bool,
    legenda_kecil: bool,
    slicer: bool,
    flitch: Option<(Slab, [f64; 2])>,
    kam: Kamera,
    p2: Pandang2,
    paskan: [bool; 2],
    hasil: Option<Arc<Hasil>>,
}
impl Tampil {
    pub fn sisihkan(&mut self) -> Sisih {
        let s = Sisih {
            nomor: self.nomor,
            ubah_atur: self.ubah_atur,
            atur: self.atur.clone(),
            say: self.say.clone(),
            area: self.area,
            kotor: self.kotor,
            dua_d: self.dua_d,
            zx: self.zx,
            hover: self.hover,
            tampak: self.tampak,
            legenda_kecil: self.legenda_kecil,
            slicer: self.slicer,
            flitch: self.flitch.clone(),
            kam: self.kam.clone(),
            p2: self.p2.clone(),
            paskan: self.paskan,
            hasil: self.hasil.clone(),
        };
        // nomor lain: hitungan dari keadaan yang satu tidak pernah terpasang di yang lain
        self.nomor = versi() << 32;
        s
    }
    pub fn pulihkan(&mut self, s: Sisih) {
        (self.nomor, self.ubah_atur, self.atur, self.say, self.area, self.kotor) = (s.nomor, s.ubah_atur, s.atur, s.say, s.area, s.kotor);
        (self.dua_d, self.zx, self.hover, self.tampak, self.legenda_kecil, self.slicer) = (s.dua_d, s.zx, s.hover, s.tampak, s.legenda_kecil, s.slicer);
        (self.flitch, self.kam, self.p2, self.paskan, self.hasil) = (s.flitch, s.kam, s.p2, s.paskan, s.hasil);
        self.menghitung = false;
        self.draf_pos = None;
        self.alat = Alat::Tidak;
        self.pesan_alat.clear();
    }
}

pub fn versi() -> u64 {
    static N: AtomicU64 = AtomicU64::new(1);
    N.fetch_add(1, Ordering::Relaxed)
}

impl Tampil {
    pub fn baru(pref: &bm_core::lokal::Pref) -> Tampil {
        let k = KINERJA.iter().find(|k| k.1 == pref.teks("kinerja")).map_or(Kinerja::Imbang, |k| k.0);
        Tampil {
            blok: None,
            nomor: 0,
            memuat: None,
            batal: Arc::default(),
            alasan: String::new(),
            dicoba: None,
            atur: Atur::bawaan(&Model::default()),
            calon: None,
            ubah_atur: 0,
            say: Sayatan::default(),
            area: Area::baru([0.0; 2], [0.0, 100.0, 0.0, 100.0, 0.0, 100.0]),
            kotor: false,
            dua_d: false,
            zx: 1.0,
            hover: true,
            tampak: true,
            skala: pref.teks("skala") != "tidak",
            legenda_kecil: pref.teks("legenda") == "kecil",
            kinerja: k,
            saat_lepas: false,
            flitch: None,
            kamera_ikut: true,
            kam: Kamera::default(),
            p2: Pandang2::default(),
            paskan: [true; 2],
            hasil: None,
            menghitung: false,
            alat: Alat::Tidak,
            pesan_alat: String::new(),
            garis_tegak: true,
            garis_ke_2d: true,
            slicer: false,
            draf_pos: None,
            proyeksi: None,
            layar: egui::Rect::NOTHING,
            gambar_png: None,
            minta_png: false,
            potret: Arc::default(),
            isian_cutoff: "0.3, 0.5, 1, 2".into(),
            bingkai: Bingkai::default(),
        }
    }
    pub fn model(&self) -> Option<&Arc<Model>> {
        self.blok.as_ref().map(|b| &b.m)
    }
    /// Block model dan indeksnya untuk hitungan di latar.
    pub fn bahan(&self) -> Option<(Arc<Model>, Arc<Option<IndeksZ>>)> {
        self.blok.as_ref().map(|b| (b.m.clone(), b.zix.clone()))
    }
    /// Berubah bila block model atau setelannya berubah.
    pub fn kunci_model(&self) -> (u64, u64) {
        (self.nomor, self.ubah_atur)
    }
    /// Calon ukuran sub-blok minimum; seluruh blok diperiksa sekali per model.
    pub fn calon_sub(&mut self, m: &Model) -> bm_core::reporting::Calon {
        if self.calon.is_none_or(|c| c.0 != self.nomor) {
            self.calon = Some((self.nomor, bm_core::reporting::Calon::dari(m)));
        }
        self.calon.unwrap().1
    }
    /// Blok yang boleh tampil berganti; setelan project tidak berubah.
    pub fn topeng_berubah(&mut self) {
        self.ubah_atur += 1;
    }
    pub fn slab(&self) -> Vec<Slab> {
        if let Some((s, _)) = self.flitch.filter(|_| self.dua_d || self.say.potong) {
            return vec![s];
        }
        if self.dua_d || self.say.potong { self.say.slab(&self.area) } else { vec![] }
    }
    pub fn batas(&self) -> usize {
        if self.dua_d { BATAS_2D } else { KINERJA.iter().find(|k| k.0 == self.kinerja).unwrap().3 }
    }
    fn kunci(&self) -> Kunci {
        Kunci { nomor: self.nomor, atur: self.ubah_atur, slab: self.slab(), batas: self.batas(), jepit: self.flitch.filter(|_| self.dua_d || self.say.potong).map(|f| f.1) }
    }
    /// Kotak yang dipakai "Paskan": data yang tampil, atau area project.
    pub fn kotak_data(&self) -> [f64; 6] {
        match self.model() {
            Some(m) if m.ext.iter().all(|v| v.abs() < 1e17) => {
                let (e, o, s) = (&m.ext, &self.area.off, m.s0 / 2.0);
                [e[0] - o[0] - s, e[1] - o[0] + s, e[2] - o[1] - s, e[3] - o[1] + s, e[4], e[5]]
            }
            _ => self.area.g,
        }
    }
    /// Kotak penampang 2D: mendatar dan tegak
    pub fn kotak_2d(&self) -> [f64; 4] {
        let g = self.say.geom(&self.area);
        // blok yang sudah terpilih di sayatan ini; bila belum ada, kotak data
        if let Some(h) = self.hasil.as_ref().filter(|h| self.dua_d && h.kunci == self.kunci() && !h.kubus.is_empty()) {
            let mut r = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
            for q in &h.kubus {
                let c = g.ke_2d(self.area.off, q.p);
                let s = if g.datar { q.u } else { [q.u[0].max(q.u[1]), q.u[2], 0.0] };
                r = [r[0].min(c[0] - s[0] / 2.0), r[1].max(c[0] + s[0] / 2.0), r[2].min(c[1] - s[1] / 2.0), r[3].max(c[1] + s[1] / 2.0)];
            }
            return r;
        }
        let k = self.kotak_data();
        let mut r = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        let slab = self.say.slab(&self.area);
        for p in Area::baru(self.area.off, k).sudut() {
            let mut q = g.ke_2d(self.area.off, p);
            if let Some(b) = slab.get(1) {
                q[0] = q[0].clamp(b.lo, b.hi);
            }
            r = [r[0].min(q[0]), r[1].max(q[0]), r[2].min(q[1]), r[3].max(q[1])];
        }
        r
    }
}

fn hitung(k: Kunci, m: &Model, u: &Atur, zix: Option<&IndeksZ>, off: [f64; 2]) -> Hasil {
    let p = pilih(m, u, zix, off, &k.slab);
    let stat = statistik(m, u, &p);
    let (kb, sederhana) = kubus(m, &p, k.batas);
    let warna: Vec<[u8; 4]> = (0..u.n_kelas(m)).map(|i| u.info(m, i).1).map(|c| [c[0], c[1], c[2], 255]).collect();
    let asal = [(m.ext[0] + m.ext[1]) / 2.0 - off[0], (m.ext[2] + m.ext[3]) / 2.0 - off[1], (m.ext[4] + m.ext[5]) / 2.0];
    let mut kb = kb;
    // posisi kotak di koordinat lokal, juga untuk model terotasi
    for q in &mut kb {
        if let Some(r) = &m.rot {
            let (x, y) = (q.p[0], q.p[1]);
            q.p[0] = m.ext[0] + x * r.ex[0] + y * r.ey[0];
            q.p[1] = m.ext[2] + x * r.ex[1] + y * r.ey[1];
        }
        q.p[0] -= off[0];
        q.p[1] -= off[1];
        if let Some([atas, bawah]) = k.jepit {
            let (a, b) = ((q.p[2] + q.u[2] / 2.0).min(atas), (q.p[2] - q.u[2] / 2.0).max(bawah));
            if a > b {
                (q.p[2], q.u[2]) = ((a + b) / 2.0, a - b);
            }
        }
    }
    let kotak = kb.iter().map(|q| Kotak { pos: std::array::from_fn(|i| (q.p[i] - asal[i]) as f32), ukuran: q.u.map(|v| v as f32), warna: warna[q.kelas as usize] }).collect();
    let sisi = kb.iter().flat_map(|q| q.u).fold(0.0, f64::max);
    Hasil { sisi, kunci: k, pilihan: p, stat, kubus: kb, sederhana, kotak: Arc::new(kotak), asal, versi: versi() }
}

impl App {
    // ---------- setelan ----------
    /// Setelan warna / filter / SG berubah.
    pub fn atur_berubah(&mut self) {
        if let Some(b) = &self.v.blok {
            self.v.atur.siapkan(&b.m);
        }
        self.v.ubah_atur += 1;
        self.tampilan_berubah();
    }
    /// Setelan tampilan / sayatan berubah; ditulis ke project saat disimpan.
    pub fn tampilan_berubah(&mut self) {
        self.v.kotor = true;
        self.kotor();
    }
    /// Setelan yang berubah ditulis ke `work` project.
    pub fn catat_tampilan(&mut self) {
        self.catat_rujukan();
        self.catat_dig();
        if !self.v.kotor {
            return;
        }
        let bxui = self.atur_lengkap();
        // block model yang disembunyikan sementara oleh 3D hasil kerja tetap tercatat tampil
        let [tampak, potong] = self.tb.tiga_d.semula.unwrap_or([self.v.tampak, self.v.say.potong]);
        let v = &mut self.v;
        let Some(p) = self.proyek.as_mut().filter(|_| std::mem::take(&mut v.kotor)) else { return };
        let w = Arc::make_mut(&mut p.work);
        if v.blok.is_some() {
            w["bxui"] = bxui;
        }
        if !w["ui"].is_object() {
            w["ui"] = json!({});
        }
        if !w["ui"]["v"].is_object() {
            w["ui"]["v"] = json!({});
        }
        let u = &mut w["ui"]["v"];
        v.say.ke_json(u);
        u["sliceClip"] = json!(potong);
        u["zex"] = json!(js::angka(v.zx));
        u["hoverOn"] = json!(v.hover);
        u["bxShow"] = json!(tampak);
        self.sp.atur.ke_json(u);
        u["dgAll"] = json!(self.dig.semua_3d);
    }
    /// Setelan dibaca dari project (dibuka, dipulihkan, atau block model baru selesai dimuat).
    pub fn baca_tampilan(&mut self) {
        let Some(p) = &self.proyek else { return };
        let v = &mut self.v;
        v.area = Area::dari(&p.data);
        if let Some(b) = &v.blok {
            v.area.sertakan(&b.m);
        }
        let u = &p.work["ui"]["v"];
        if u.get("sMode").is_some() {
            v.say = Sayatan::dari_json(u);
            v.say.sesuaikan(&v.area, false);
        } else {
            v.say = Sayatan::default();
            v.say.sesuaikan(&v.area, true);
        }
        let zx = u["zex"].as_str().map(js::parse_float).or(u["zex"].as_f64());
        v.zx = zx.filter(|z| (1.0..=5.0).contains(z)).unwrap_or(1.0);
        v.hover = u["hoverOn"].as_bool().unwrap_or(true);
        v.tampak = u["bxShow"].as_bool().unwrap_or(true);
        if let Some(b) = &v.blok {
            v.atur = Atur::dari_json(&p.work["bxui"], &b.m);
            v.atur.siapkan(&b.m);
        }
        v.ubah_atur += 1;
        v.kotor = false;
        self.baca_spasial();
        self.baca_dig();
        self.baca_tambang();
        self.baca_vein();
    }

    // ---------- block model ----------
    /// Pekerjaan latar berhenti karena galat: jangan ada yang terus menunggu hasilnya.
    pub fn bersihkan_macet(&mut self) {
        self.v.memuat = None;
        self.v.menghitung = false;
        self.sp.bersihkan_macet();
        self.dig.bersihkan_macet();
        self.tb.bersihkan_macet();
        self.cetak.bersihkan_macet();
        self.lp.bersihkan_macet();
        self.sv.bersihkan_macet();
        if self.v.blok.is_none() && self.proyek.is_some() && self.v.alasan.is_empty() {
            self.v.alasan = "Block model tidak selesai dimuat.".into();
        }
        if let Some(i) = self.impor.as_mut().filter(|i| i.jalan) {
            i.jalan = false;
            i.pesan = "Import berhenti karena galat tak terduga. Block model yang lama tidak berubah.".into();
        }
    }
    /// Tiap frame: project baru, atau file sumber yang letaknya baru diketahui, dimuat sekali.
    pub fn muat_bila_perlu(&mut self) {
        if self.proyek.is_some() && self.v.blok.is_none() && self.v.memuat.is_none() && self.impor.is_none() && self.v.dicoba.as_ref() != Some(&self.sumber) {
            self.v.dicoba = Some(self.sumber.clone());
            if self.v.alasan.is_empty() {
                self.baca_tampilan();
            }
            self.muat_blok();
        }
    }
    pub fn lepas_blok(&mut self) {
        self.v.batal.store(true, Ordering::Relaxed);
        let mut v = Tampil::baru(&kunci(&self.pref));
        v.nomor = self.v.nomor + 1;
        v.ubah_atur = self.v.ubah_atur + 1;
        v.bingkai = std::mem::take(&mut self.v.bingkai);
        self.v = v;
        self.impor = None;
    }
    /// Baca block model di latar. Hasil dari permintaan yang sudah diganti atau dibatalkan dibuang.
    pub fn baca_blok(
        &mut self,
        teks: impl Into<String>,
        baca: impl FnOnce(sumber::Lapor) -> Result<(Model, Value), String> + Send + 'static,
        selesai: impl FnOnce(&mut App, Result<(Model, Value, Arc<Option<IndeksZ>>), String>) + Send + 'static,
    ) {
        self.v.batal.store(true, Ordering::Relaxed);
        let batal = Arc::new(AtomicBool::new(false));
        self.v.batal = batal.clone();
        self.v.memuat = Some(teks.into());
        self.v.alasan.clear();
        self.kerja.terpisah(move |lapor| {
            let mut akhir: Option<Instant> = None;
            let r = baca(&mut |t| {
                if akhir.is_none_or(|a| a.elapsed().as_millis() > 150) {
                    akhir = Some(Instant::now());
                    let b = batal.clone();
                    lapor(Box::new(move |a: &mut App| {
                        if Arc::ptr_eq(&a.v.batal, &b) && a.v.memuat.is_some() {
                            a.v.memuat = Some(t);
                        }
                    }));
                }
                !batal.load(Ordering::Relaxed)
            });
            let r = r.and_then(|x| if batal.load(Ordering::Relaxed) { Err(bm_core::mdl::BATAL.into()) } else { Ok(x) });
            let r = r.map(|(m, j)| {
                let z = Arc::new(IndeksZ::baru(&m));
                (m, j, z)
            });
            Box::new(move |a: &mut App| {
                if Arc::ptr_eq(&a.v.batal, &batal) {
                    a.v.memuat = None;
                    // dibatalkan sesudah semua blok terbaca: model lama tetap dipakai
                    selesai(a, if batal.load(Ordering::Relaxed) { Err(bm_core::mdl::BATAL.into()) } else { r });
                }
            }) as Balasan
        });
    }
    fn pasang_blok(&mut self, m: Model, zix: Arc<Option<IndeksZ>>) {
        self.v.nomor += 1;
        self.v.hasil = None;
        self.v.saat_lepas = m.n > BANYAK;
        self.v.paskan = [true; 2];
        self.v.blok = Some(Blok { m: Arc::new(m), zix });
        self.v.alasan.clear();
    }

    /// Project baru dibuka atau file sumbernya baru ditemukan: tampilkan block model yang tercatat.
    pub fn muat_blok(&mut self) {
        let Some(p) = self.proyek.clone() else { return };
        if self.v.blok.is_some() || self.v.memuat.is_some() {
            return;
        }
        let bx = p.work.get("bx").filter(|b| b.is_object());
        let nama = bx.and_then(|b| b["name"].as_str()).or(p.work["bxName"].as_str()).unwrap_or("block model").to_string();
        let terpasang = |a: &mut App, m: Model, z: Arc<Option<IndeksZ>>| {
            a.catat_tampilan(); // setelan yang diubah selagi memuat
            a.pasang_blok(m, z);
            a.baca_tampilan();
        };
        if bx.is_some_and(|b| b.get("x").is_some()) {
            let w = p.work.clone();
            self.baca_blok(
                format!("Memuat {nama}…"),
                move |_| Model::dari_json(&w["bx"]).map(|m| (m, Value::Null)),
                move |a, r| match r {
                    Ok((m, _, z)) => terpasang(a, m, z),
                    Err(e) => {
                        a.v.alasan = format!("Block model di project tidak terbaca ({e}). Import ulang file sumbernya.");
                        a.kabar(a.v.alasan.clone(), true);
                    }
                },
            );
            return;
        }
        let src = bx.map(|b| &b["src"]).filter(|s| s.is_object()).or_else(|| p.work.get("src").filter(|s| s.is_object())).cloned();
        let Some(src) = src else {
            if bx.is_some() {
                self.v.alasan = format!("{nama} terlalu besar untuk disimpan di project. Import ulang file sumbernya.");
            }
            return;
        };
        if !matches!(self.sumber, LetakSumber::Berkas(_) | LetakSumber::Arsip(..)) {
            if self.sumber != LetakSumber::Dicari {
                self.v.alasan = format!("File sumber {} belum ditemukan. Sambungkan filenya di Properti Proyek, atau import ulang.", src["name"].as_str().unwrap_or(""));
            }
            return;
        }
        let (l, tmp, data) = (self.sumber.clone(), self.tmp(), p.data.clone());
        self.baca_blok(
            format!("Membaca {}…", src["name"].as_str().unwrap_or("file sumber")),
            move |lapor| {
                let (f, sementara) = siapkan(&l, &tmp)?;
                // salinan sementara tidak bernama asli; kepala .mdl dikenali dari namanya
                let f2 = if sementara { f.with_extension(if src["kind"] == "mdl" { "mdl" } else { "csv" }) } else { f.clone() };
                if sementara {
                    std::fs::rename(&f, &f2).map_err(|e| bm_core::folder::galat_io(&e))?;
                }
                let r = sumber::muat(&f2, &src, &data, lapor);
                if sementara {
                    let _ = std::fs::remove_file(&f2);
                }
                let mut m = r?;
                m.periksa_data().iter().for_each(|t| m.tambah_awas(t));
                // pilihan tercatat, dengan ukuran blok yang mungkin baru dikoreksi
                let cfg = std::mem::take(&mut m.src["cfg"]);
                m.src = src;
                if cfg.is_object() {
                    m.src["cfg"] = cfg;
                }
                let j = m.ke_json();
                Ok((m, j))
            },
            move |a, r| match r {
                Ok((m, j, z)) => {
                    // blok ikut tersimpan di komputer ini dan di .prj; folder proyek tetap hanya mencatat file sumbernya
                    if let Some(p) = a.proyek.as_mut() {
                        let w = Arc::make_mut(&mut p.work);
                        w["bx"] = j;
                        w["src"] = m.src.clone();
                    }
                    terpasang(a, m, z);
                }
                Err(e) if e == bm_core::mdl::BATAL => a.v.alasan = e,
                Err(e) => {
                    a.v.alasan = format!("File sumber tidak terbaca: {e}");
                    a.kabar(a.v.alasan.clone(), true);
                }
            },
        );
    }

    /// Block model hasil import dipasang. `baru` = nama project baru bila belum ada project.
    pub fn pakai_blok(&mut self, mut m: Model, mut j: Value, zix: Arc<Option<IndeksZ>>, dari: PathBuf, baru: Option<String>) {
        if let Some(n) = baru {
            let mut d = proyek::data_kosong(&n);
            d["anch"] = json!(js::larik(&m.ext));
            self.mulai(Proyek::baru(n, waktu::iso(waktu::sekarang()), d, json!({})), None);
        }
        let Some(p) = self.proyek.as_mut() else { return };
        let mut buang = 0;
        let mut pindah = false;
        if let Some((d, b)) = jangkar(&p.data, &m) {
            pindah = p.data["anch"].is_array();
            buang = b;
            p.data = Arc::new(d);
            p.tanggal = waktu::iso(waktu::sekarang());
        } else if Area::dari(&p.data).terpisah(&m) {
            let t = "Block model tidak overlap dengan area drillhole.";
            m.tambah_awas(t);
            j["warn"] = json!(m.awas);
        }
        let mut u = Atur::bawaan(&m);
        u.siapkan(&m);
        let w = Arc::make_mut(&mut p.work);
        // data as-mined dan solid vein project ikut ke block model yang baru
        for k in ["am", "amData", "sv"] {
            if let Some(v) = w["bxui"].get(k) {
                u.lain_mut().insert(k.into(), v.clone());
            }
        }
        w["bxName"] = json!(m.nama);
        w["hasBx"] = json!(true);
        w["src"] = m.src.clone();
        w["bx"] = j;
        w["bxui"] = u.ke_json();
        self.v.atur = u;
        self.sumber = LetakSumber::Berkas(dari);
        let (nama, n, awas) = (m.nama.clone(), m.n, m.awas.clone());
        self.pasang_blok(m, zix);
        // tampilan pengguna (sayatan, eksagerasi) dipertahankan, posisinya disesuaikan dengan area yang baru
        self.v.tampak = true;
        self.v.kotor = true;
        self.catat_tampilan();
        self.baca_tampilan();
        if pindah {
            self.v.say = Sayatan::default();
            self.v.say.sesuaikan(&self.v.area, true);
        }
        self.pilih = "bm".into();
        self.tampilan_berubah();
        self.kabar(format!("{nama}: {} blok terpasang.", js::ribuan(n)), false);
        if let Some(t) = awas {
            self.kabar(t, true);
        }
        if pindah {
            let b = if buang > 0 { format!(" {} titik topografi / pit yang jauh dibuang.", js::ribuan(buang)) } else { String::new() };
            self.pesan("Acuan koordinat disesuaikan", format!("Acuan koordinat proyek ini jauh dari block model, biasanya sisa file yang dulu salah terbaca. Acuan dihitung ulang dari block model.{b}"));
        }
        if let Some(s) = self.proyek.as_ref().and_then(Proyek::sumber).filter(|_| self.folder.is_some() && !self.tampak.hanya_baca)
            && let LetakSumber::Berkas(f) = &self.sumber
            && !f.starts_with(&self.tampak.dir)
            && self.dialog.is_none()
        {
            self.dialog = Some(crate::sesi::Dialog::SalinSumber(s));
        }
    }
    pub fn hapus_blok(&mut self) {
        let am = self.sisa_tambang();
        let Some(p) = self.proyek.as_mut() else { return };
        if let Some(w) = Arc::make_mut(&mut p.work).as_object_mut() {
            for k in ["bx", "bxui", "bxName", "src", "hasBx"] {
                w.shift_remove(k);
            }
            if let Some(a) = am {
                w.insert("bxui".into(), a);
            }
        }
        self.setel_3d_hasil(false);
        self.v.batal.store(true, Ordering::Relaxed);
        self.v.memuat = None;
        self.v.blok = None;
        self.v.hasil = None;
        self.v.alasan.clear();
        self.v.nomor += 1;
        self.v.flitch = None;
        self.dig.nyala = false;
        self.dig.rekap = None;
        self.dig.flitch = None;
        self.sumber = LetakSumber::TidakAda;
        self.kotor();
    }

    // ---------- hitungan ----------
    /// Dipanggil tiap frame: hitung ulang bila setelan atau sayatan berubah.
    pub fn perbarui_pilihan(&mut self) {
        let v = &mut self.v;
        let Some(b) = &v.blok else { return };
        let k = v.kunci();
        if v.menghitung || v.hasil.as_ref().is_some_and(|h| h.kunci == k) {
            return;
        }
        let (m, z, u, off) = (b.m.clone(), b.zix.clone(), v.atur.clone(), v.area.off);
        let kerja = move || {
            let t = Instant::now();
            let h = Arc::new(hitung(k, &m, &u, z.as_ref().as_ref(), off));
            (h, t.elapsed().as_secs_f64() * 1000.0)
        };
        if b.m.n <= BANYAK {
            let (h, ms) = kerja();
            v.hasil = Some(h);
            v.bingkai.hitung_ms = ms;
            return;
        }
        v.menghitung = true;
        self.kerja.terpisah(move |_| {
            let (h, ms) = kerja();
            Box::new(move |a: &mut App| {
                a.v.menghitung = false;
                a.v.bingkai.hitung_ms = ms;
                if h.kunci.nomor == a.v.nomor {
                    a.v.hasil = Some(h);
                }
            })
        });
    }
    pub fn menghitung(&self) -> bool {
        self.v.menghitung
    }

    // ---------- sayatan ----------
    /// Kendali sayatan berubah; kamera ikut tegak lurus bila diminta.
    pub fn sayatan_berubah(&mut self, arah: bool) {
        if arah {
            self.buang_ukur_2d();
            self.v.paskan[1] = true;
            if self.v.kamera_ikut {
                self.kamera_ke_sayatan();
            }
        }
        self.tampilan_berubah();
    }
    /// Titik ukur 2D memakai sumbu penampang; begitu bidangnya berganti, titik lama tidak berarti lagi.
    pub fn buang_ukur_2d(&mut self) {
        if let Alat::Ukur(u) = &mut self.v.alat
            && !u.d3
        {
            u.p.clear();
        }
    }
    pub fn kamera_ke_sayatan(&mut self) {
        let v = &mut self.v;
        let g = v.say.geom(&v.area);
        let (m, _) = g.kamera(v.zx);
        v.kam.arah(if g.datar { [0.0, 0.0, 1.0] } else { m });
    }
    pub fn buka_2d(&mut self, on: bool) {
        if on {
            // 3D hasil kerja menyembunyikan block model; di 2D block model dibutuhkan lagi
            self.setel_3d_hasil(false);
        }
        self.v.dua_d = on;
        self.v.alat = Alat::Tidak;
        self.v.paskan[1] |= on;
    }
    pub fn geser_sayatan(&mut self, arah: f64) {
        let v = &mut self.v;
        v.say.maju(&v.area, arah);
        self.sayatan_berubah(false);
    }
    pub fn mode_sayatan(&mut self, m: Mode) {
        let v = &mut self.v;
        match m {
            Mode::Slicer => v.say.ke_slicer(&v.area),
            _ => {
                v.say.mode = m;
                v.say.sesuaikan(&v.area, true);
            }
        }
        self.sayatan_berubah(true);
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use bm_core::model::Rotasi;

    /// Kotak yang digambar berada di pusat bloknya, juga untuk model terotasi.
    #[test]
    fn kotak_di_pusat_blok() {
        for rot in [None, Some(Rotasi::baru(30.0)), Some(Rotasi::baru(200.0))] {
            let q = rot.clone().unwrap_or(Rotasi::baru(90.0));
            let mut m = Model { nama: "m".into(), n: 12, sx: vec![10.0; 12], sy: vec![5.0; 12], sz: vec![2.5; 12], rot, ..Default::default() };
            for i in 0..12 {
                let (x, y) = (10.0 * (i % 4) as f64, 5.0 * (i / 4) as f64);
                m.x.push(500_000.0 + x * q.ex[0] + y * q.ey[0]);
                m.y.push(9_000_000.0 + x * q.ex[1] + y * q.ey[1]);
                m.z.push(100.0 + i as f64);
            }
            m.num.insert("AU".into(), (0..12).map(|i| i as f32).collect());
            m.hitung_batas();
            let mut u = Atur::bawaan(&m);
            u.siapkan(&m);
            let off = [500_020.0, 9_000_010.0];
            let h = hitung(Kunci { nomor: 0, atur: 0, slab: vec![], batas: 1000, jepit: None }, &m, &u, None, off);
            assert_eq!(h.kotak.len(), 12);
            for i in 0..12 {
                let p = [m.x[i] - off[0], m.y[i] - off[1], m.z[i]];
                assert!(h.kotak.iter().any(|k| (0..3).all(|a| (k.pos[a] as f64 + h.asal[a] - p[a]).abs() < 1e-3)), "blok {i} bearing {}: {p:?}", q.b);
            }
        }
    }
}
