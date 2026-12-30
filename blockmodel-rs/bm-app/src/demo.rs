//! Demo terpandu: langkah demi langkah menggerakkan fungsi aplikasi yang sama dengan yang dipakai tombolnya, di atas block model
//! yang sedang terbuka. Project dikembalikan persis seperti sebelumnya, dan tidak ada yang disimpan selama demo berjalan.
//! Sumber HTML: demo.js, demox.js, demohalus.js, demodata.js, dan `dmSteps` di Block Model.
use crate::bahasa::tr;
use crate::tampil::Sisih;
use crate::lapor::Lapor;
use crate::rekam::{FPS, Rekam};
use crate::sesi::kunci;
use crate::ui_dig::nama_rl;
use crate::{App, dig::{self, ton_kadar}, tema};
use bm_core::model::Model;
use bm_core::proyek::Proyek;
use bm_core::reporting::{Asal, Batas, Kelompok};
use bm_core::sayatan::Mode;
use bm_core::tonase::fmt;
use bm_core::{js, mesh, waktu};
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, pos2, vec2};
use serde_json::json;
use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const LAJU: [(&str, f32); 4] = [("Pelan", 1.0), ("Sedang", 0.75), ("Cepat", 0.55), ("Kilat", 0.4)];
pub const BAGIAN: [&str; 14] = ["Pembuka", "Block model", "Tampilan", "Sayatan", "Dig block", "Pemeriksaan", "Laporan", "Layout PDF", "As-mined", "Solid Vein", "Periode", "Proyek", "Referensi & Overlay", "Penutup"];
pub const LATIHAN: &str = "Latihan_BM";
const DATA: [(&str, &[u8]); 5] = [
    ("SIM_BM_GC_kadar.csv", include_bytes!(concat!(env!("OUT_DIR"), "/SIM_BM_GC_kadar.csv.gz"))),
    ("SIM_pit_fase1.dxf", include_bytes!(concat!(env!("OUT_DIR"), "/SIM_pit_fase1.dxf.gz"))),
    ("SIM_pit_fase2.dxf", include_bytes!(concat!(env!("OUT_DIR"), "/SIM_pit_fase2.dxf.gz"))),
    ("SIM_topo_akhir_juni.dxf", include_bytes!(concat!(env!("OUT_DIR"), "/SIM_topo_akhir_juni.dxf.gz"))),
    ("SIM_topo_akhir_juli.dxf", include_bytes!(concat!(env!("OUT_DIR"), "/SIM_topo_akhir_juli.dxf.gz"))),
];

type Aksi = Box<dyn FnOnce(&mut App)>;
pub struct Langkah {
    pub bagian: &'static str,
    pub judul: String,
    pub ket: String,
    pub dur: f32,
    /// (detik, tujuan kursor, klik). `n:<id>` = node pohon, selain itu teks tombol / label di layar.
    pub sasaran: Vec<(f32, &'static str, bool)>,
    /// kamera berputar: dari detik, sampai detik, derajat
    putar: Option<(f32, f32, f64)>,
    aksi: Vec<(f32, Aksi)>,
    /// angka hasil yang sebenarnya, muncul sesudah hitungannya selesai
    hasil: Option<fn(&App) -> String>,
}
impl Langkah {
    fn baru(bagian: &'static str, judul: impl Into<String>, ket: impl Into<String>, dur: f32) -> Langkah {
        Langkah { bagian, judul: judul.into(), ket: ket.into(), dur, sasaran: vec![], putar: None, aksi: vec![], hasil: None }
    }
    fn tunjuk(mut self, t: f32, s: &'static str) -> Self {
        self.sasaran.push((t, s, false));
        self
    }
    fn klik(mut self, t: f32, s: &'static str) -> Self {
        self.sasaran.push((t, s, true));
        self
    }
    fn di(mut self, t: f32, f: impl FnOnce(&mut App) + 'static) -> Self {
        self.aksi.push((t, Box::new(f)));
        self
    }
    fn node(self, t: f32, id: &'static str) -> Self {
        self.di(t, move |a| {
            a.pilih = id.into();
            a.rapi.ke_node = true;
        })
    }
    fn putar(mut self, a: f32, b: f32, derajat: f64) -> Self {
        self.putar = Some((a, b, derajat));
        self
    }
    fn hasil(mut self, f: fn(&App) -> String) -> Self {
        self.hasil = Some(f);
        self
    }
}

/// Keadaan sebelum demo, disisihkan utuh: demo memakai salinannya sendiri.
struct Semula {
    nomor: u64,
    proyek: Proyek,
    v: Sisih,
    sp: crate::lapis::Spasial,
    dig: dig::Dig,
    tb: crate::tambang::Tambang,
    sv: crate::vein::Urat,
    cetak: crate::ui_lembar::Cetak,
    lp: Lapor,
    pilih: String,
    cari: String,
    tutup: std::collections::BTreeSet<String>,
    pohon: bool,
    buka: Vec<(String, String)>,
    layer: bool,
    ubah: u64,
    kotor_sejak: Option<Instant>,
}
pub struct Demo {
    pub langkah: Vec<Langkah>,
    pub ke: usize,
    /// detik di dalam langkah, sebelum dikali laju
    pub t: f32,
    pub jeda: bool,
    pub laju: usize,
    semula: Semula,
    akhir: Option<Instant>,
    /// lama menunggu hitungan latar
    tunggu: f32,
    pub letak: Vec<(String, Rect)>,
    kursor: Pos2,
    /// sasaran yang sedang dituju, dan sejak kapan
    tuju: Option<(&'static str, Rect, f32)>,
    /// geseran panel Properti selagi mencari sasaran yang tidak terlihat
    pub gulir: f32,
    /// sasaran yang pernah terlihat
    pub tampak: std::collections::BTreeSet<&'static str>,
    kam_ke: Option<([f64; 2], [f64; 2], f32)>,
    pub teks_hasil: String,
    pub rekam: Option<Rekam>,
}

/// Flitch dengan blok ore terbanyak, dan garis yang melintang tubuh orenya (`dmBMPick`).
struct Pilihan {
    attr: String,
    lo: f64,
    atas: f64,
    tengah: f64,
    pusat: [f64; 2],
    garis: [f64; 4],
    strike: f64,
}
fn pilihan(m: &Model, attr: &str, lo: f64) -> Pilihan {
    let g = m.num.get(attr);
    let ore = |i: usize| g.is_some_and(|g| g[i] as f64 >= lo);
    let luas = |i: usize| m.sx[i] as f64 * m.sy[i] as f64;
    let mut l = std::collections::BTreeMap::<i64, f64>::new();
    for i in (0..m.n).filter(|&i| ore(i) && m.sz[i] <= 6.0) {
        *l.entry((m.z[i] * 2.0).round() as i64).or_default() += luas(i);
    }
    let z = l.iter().fold(None, |a: Option<(i64, f64)>, (k, v)| if a.is_none_or(|a| *v > a.1) { Some((*k, *v)) } else { a }).map_or(((m.ext[4] + m.ext[5]) / 2.0).round(), |x| x.0 as f64 / 2.0);
    let atas = ((z + 0.75) * 2.0).round() / 2.0;
    let tengah = atas - 0.75;
    let kena: Vec<usize> = (0..m.n).filter(|&i| ore(i) && m.z[i] - m.sz[i] as f64 / 2.0 <= tengah && m.z[i] + m.sz[i] as f64 / 2.0 > tengah).collect();
    let w: f64 = kena.iter().map(|&i| luas(i)).sum();
    let rata = |v: &[f64], k: usize| if w > 0.0 { kena.iter().map(|&i| v[i] * luas(i)).sum::<f64>() / w } else { (m.ext[2 * k] + m.ext[2 * k + 1]) / 2.0 };
    let c = [rata(&m.x, 0), rata(&m.y, 1)];
    let (mut xx, mut yy, mut xy) = (0.0, 0.0, 0.0);
    for &i in &kena {
        let (dx, dy, w) = (m.x[i] - c[0], m.y[i] - c[1], luas(i));
        xx += w * dx * dx;
        yy += w * dy * dy;
        xy += w * dx * dy;
    }
    let (uy, ux) = (0.5 * (2.0 * xy).atan2(xx - yy)).sin_cos();
    let p = if w > 0.0 { (((xx + yy) / w).sqrt() * 1.6).clamp(40.0, 400.0) } else { 48.0 };
    Pilihan { attr: attr.into(), lo, atas, tengah, pusat: c, garis: [c[0] + uy * p, c[1] - ux * p, c[0] - uy * p, c[1] + ux * p], strike: ((ux.atan2(uy).to_degrees() + 360.0) % 180.0).round() }
}

fn hasil_dig(a: &App) -> String {
    let Some(r) = a.dig.rekap.as_ref().filter(|_| !a.dig.menghitung()) else { return String::new() };
    let (t, g) = dig::jumlah(&r.butir);
    if t > 0.0 { format!("{} dig block, {}{} di flitch {}", r.butir.len(), ton_kadar(t, g), a.satuan_utama(), nama_rl(r.b)) } else { String::new() }
}
fn hasil_pit(a: &App) -> String {
    let Some(j) = &a.lp.pit else { return String::new() };
    let l: Vec<String> = j
        .h
        .baris
        .iter()
        .map(|(n, h)| {
            let t = j.h.total(h, 0);
            format!("{n}: {} t", bm_core::ukur::id(t.ton, 0))
        })
        .collect();
    l.join(" · ")
}
fn hasil_reporting(a: &App) -> String {
    let Some(j) = &a.lp.hasil else { return String::new() };
    let t = bm_core::reporting::total(&j.h.baris[0]);
    format!("{} blok, {} t @ {}", js::ribuan(t.n as usize), bm_core::ukur::id(t.ton, 0), bm_core::ukur::id(t.kadar(0), 2))
}

impl App {
    // ---------- menu dan data latihan ----------
    pub fn menu_demo(&mut self, ui: &mut egui::Ui) {
        let siap = self.v.blok.is_some();
        let alasan = "Buka proyek dengan block model dulu, atau muat data latihan.";
        ui.horizontal(|ui| {
            ui.label(tr("Laju"));
            let kini = self.laju_demo();
            for (i, l) in LAJU.iter().enumerate() {
                if ui.selectable_label(kini == i, tr(l.0)).clicked() {
                    kunci(&self.pref).setel("laju_demo", json!(l.0));
                }
            }
        });
        ui.separator();
        if ui.add_enabled(siap, egui::Button::new(tr("Mulai demo"))).on_disabled_hover_text(tr(alasan)).clicked() {
            self.demo_mulai(None);
            ui.close();
        }
        ui.add_enabled_ui(siap, |ui| {
            ui.menu_button(tr("Mulai dari bagian"), |ui| {
                for b in BAGIAN {
                    if ui.button(tr(b)).clicked() {
                        self.demo_mulai(Some(b));
                        ui.close();
                    }
                }
            })
            .response
            .on_disabled_hover_text(tr(alasan));
        });
        if ui.add_enabled(siap, egui::Button::new(tr("Rekam demo ke video…"))).on_hover_text(tr("Jendela direkam selama demo berjalan, 5 gambar per detik, ke file AVI")).on_disabled_hover_text(tr(alasan)).clicked() {
            let nama = format!("GC-Ex_Demo_{}_{}.avi", self.zona(), &waktu::iso(waktu::sekarang())[..10]);
            if let Some(f) = rfd::FileDialog::new().set_title(tr("Simpan video demo")).add_filter("Video AVI", &["avi"]).set_file_name(nama).save_file()
                && self.demo_mulai(None)
            {
                self.demo.as_mut().unwrap().rekam = Some(Rekam::mulai(f));
            }
            ui.close();
        }
        ui.separator();
        if ui.button(tr("Muat data latihan simulasi")).on_hover_text(tr("Block model, dua desain pit, dan dua survei topografi fiktif, sama dengan data buku tutorial")).clicked() {
            self.muat_latihan();
            ui.close();
        }
    }
    fn laju_demo(&self) -> usize {
        LAJU.iter().position(|l| l.0 == kunci(&self.pref).teks("laju_demo")).unwrap_or(2)
    }
    /// Proyek latihan yang sudah ada di komputer ini dibuka lagi; bila belum ada, disusun dari data di dalam exe.
    pub fn muat_latihan(&mut self) {
        if self.proyek.as_ref().is_some_and(|p| p.nama == LATIHAN) {
            return self.kabar("Proyek Latihan_BM sudah terbuka.", false);
        }
        let (l, p) = (self.lokal.clone(), kunci(&self.pref).clone());
        self.kerja.simpan_lokal(move || {
            let d = kunci(&l).daftar(&p);
            Box::new(move |a: &mut App| {
                a.daftar = d;
                if let Some(e) = a.daftar.iter().find(|e| e.nama == LATIHAN).cloned() {
                    a.kabar("Proyek Latihan_BM yang sudah ada di komputer ini dibuka lagi.", false);
                    a.buka_lokal(&e);
                } else {
                    a.susun_latihan();
                }
            })
        });
    }
    fn susun_latihan(&mut self) {
        let d = self.akar.join("latihan");
        self.latar("Menyiapkan data latihan…".into(), move || {
            let r = (|| -> Result<_, String> {
                let galat = |e: std::io::Error| bm_core::folder::galat_io(&e);
                std::fs::create_dir_all(&d).map_err(galat)?;
                let mut f: Vec<PathBuf> = vec![];
                for (n, z) in DATA {
                    let mut b = vec![];
                    flate2::read::GzDecoder::new(z).read_to_end(&mut b).map_err(galat)?;
                    f.push(d.join(n));
                    std::fs::write(f.last().unwrap(), b).map_err(galat)?;
                }
                let t = bm_core::sumber::baca_csv(&f[0])?;
                let m = bm_core::bmcsv::bangun(&t, &bm_core::bmcsv::Atur::bawaan(&t))?;
                let j = m.ke_json();
                let z = Arc::new(bm_core::pilih::IndeksZ::baru(&m));
                let mut muka = vec![];
                for p in &f[1..] {
                    muka.extend(mesh::baca(&crate::ui_spasial::baca_semua(std::slice::from_ref(p))?, true)?.0);
                }
                Ok((f.swap_remove(0), m, j, z, muka))
            })();
            Box::new(move |a: &mut App| match r {
                Err(e) => a.pesan("Data latihan tidak bisa disiapkan", e),
                Ok((f, m, j, z, muka)) => a.sesudah_aman(false, move |a| {
                    a.pakai_blok(m, j, z, f, Some(LATIHAN.into()));
                    for m in muka {
                        let n = a.sp.ruj.muka.len();
                        let mut m = bm_core::rujukan::Muka::baru(m, true, n);
                        m.tampak = false; // ditampilkan lewat panel Layer atau oleh demo
                        a.sp.ruj.muka.push(m);
                    }
                    a.rujukan_berubah();
                    a.dialog = None;
                    a.pilih = "bm".into();
                    a.kabar("Data latihan simulasi termuat di proyek Latihan_BM. Demo bisa dimulai dari menu Demo.", false);
                }),
            })
        });
    }

    // ---------- jalannya demo ----------
    /// `false` = demo tidak bisa dimulai sekarang.
    pub fn demo_mulai(&mut self, dari: Option<&str>) -> bool {
        if self.demo.is_some() || self.v.blok.is_none() || self.dialog.is_some() || self.impor.is_some() || self.tunda.is_some() || self.sibuk.is_some() {
            return false;
        }
        if self.dig.digit.is_some() || self.dig.edit.is_some() {
            self.kabar("Selesaikan atau batalkan digitasi dulu, lalu mulai demo.", true);
            return false;
        }
        // yang selesai selagi demo berjalan tidak sampai ke project aslinya
        let membaca = !self.membaca.is_empty() || self.salin.is_some() || self.sumber == crate::sesi::LetakSumber::Dicari;
        if membaca || self.demo_menunggu() || self.sv.menghitung() || self.kerja.menyimpan() {
            self.kabar("Tunggu berkas, hitungan, atau simpanan yang sedang berjalan selesai dulu, lalu mulai demo.", true);
            return false;
        }
        self.catat_tampilan();
        let Some(proyek) = self.proyek.clone() else { return false };
        let langkah = self.susun_demo();
        let ke = dari.and_then(|b| langkah.iter().position(|l| l.bagian == b)).unwrap_or(0);
        use std::mem::take;
        let semula = Semula {
            nomor: self.nomor,
            proyek,
            v: self.v.sisihkan(),
            sp: take(&mut self.sp),
            dig: take(&mut self.dig),
            tb: take(&mut self.tb),
            sv: take(&mut self.sv),
            cetak: take(&mut self.cetak),
            lp: take(&mut self.lp),
            pilih: self.pilih.clone(),
            cari: take(&mut self.rapi.cari),
            tutup: self.rapi.tutup.clone(),
            pohon: std::mem::replace(&mut self.rapi.pohon, true),
            buka: take(&mut self.rapi.buka),
            layer: self.rapi.layer,
            ubah: self.ubah,
            kotor_sejak: self.kotor_sejak,
        };
        self.nomor = crate::tampil::versi() << 32;
        self.v.alat = crate::tampil::Alat::Tidak;
        self.baca_tampilan();
        self.demo = Some(Demo { langkah, ke, t: 0.0, jeda: false, laju: self.laju_demo(), semula, akhir: None, tunggu: 0.0, letak: vec![], kursor: self.v.layar.center(), tuju: None, gulir: 0.0, tampak: Default::default(), kam_ke: None, teks_hasil: String::new(), rekam: None });
        true
    }
    /// Hentikan demo: project, tampilan, dan status simpan kembali seperti sebelum demo.
    pub fn demo_henti(&mut self) {
        let Some(d) = self.demo.take() else { return };
        let s = d.semula;
        self.kabar.clear();
        (self.nomor, self.proyek) = (s.nomor, Some(s.proyek));
        self.v.pulihkan(s.v);
        (self.sp, self.dig, self.tb, self.sv, self.cetak, self.lp) = (s.sp, s.dig, s.tb, s.sv, s.cetak, s.lp);
        // hitungan yang masih berjalan saat demo dimulai sudah tidak punya tujuan: mulai lagi bila perlu
        self.bersihkan_macet();
        self.pilih = s.pilih;
        (self.rapi.cari, self.rapi.tutup, self.rapi.pohon, self.rapi.buka, self.rapi.layer) = (s.cari, s.tutup, s.pohon, s.buka, s.layer);
        (self.ubah, self.kotor_sejak) = (s.ubah, s.kotor_sejak);
        if let Some(r) = d.rekam {
            self.kabar("Menyusun video demo…", false);
            self.kerja.terpisah(move |_| {
                let r = r.selesai();
                Box::new(move |a: &mut App| match r {
                    Ok((f, n, beda)) => {
                        a.kabar(format!("Video demo disimpan: {} ({} detik)", f.display(), n as u32 / FPS), false);
                        if beda {
                            a.kabar("Ukuran jendela berubah selagi merekam: bagian dengan ukuran lain tidak ada di video.", true);
                        }
                    }
                    Err(e) => a.pesan("Video demo tidak tersimpan", e),
                })
            });
        }
    }
    pub fn demo_lompat(&mut self, d: i64) {
        let Some(m) = &mut self.demo else { return };
        let ke = m.ke as i64 + d;
        if ke >= m.langkah.len() as i64 {
            return self.demo_henti();
        }
        // langkah yang ditinggalkan diselesaikan dulu; langkah berikutnya bergantung pada hasilnya
        if d > 0 {
            while let Some(f) = self.aksi_berikut(f32::MAX) {
                f(self);
            }
            self.demo_ke(ke as usize);
        } else {
            // mundur = susun ulang dari awal sampai langkah itu
            let (laju, jeda, rekam) = (m.laju, m.jeda, m.rekam.take());
            let ke = ke.max(0) as usize;
            self.demo_henti();
            if self.demo_mulai(None) {
                let d = self.demo.as_mut().unwrap();
                (d.laju, d.jeda, d.rekam) = (laju, jeda, rekam);
                self.demo_ke(ke);
            }
        }
    }
    fn demo_ke(&mut self, ke: usize) {
        // jendela milik langkah sebelumnya
        self.cetak.buka = false;
        self.tb.jendela_periode = false;
        self.dig.popup = None;
        if self.dig.edit.is_some() {
            self.edit_selesai();
        }
        self.dig.digit = None;
        if let Some(d) = &mut self.demo {
            (d.ke, d.t, d.tunggu, d.tuju, d.gulir) = (ke, 0.0, 0.0, None, 0.0);
            d.teks_hasil.clear();
        }
    }
    fn aksi_berikut(&mut self, t: f32) -> Option<Aksi> {
        let d = self.demo.as_mut()?;
        let l = &mut d.langkah[d.ke].aksi;
        (l.first()?.0 <= t).then(|| l.remove(0).1)
    }
    /// Hitungan latar yang ditunggu sebelum tindakan atau langkah berikutnya
    fn demo_menunggu(&self) -> bool {
        self.menghitung() || self.dig.menghitung() || self.lp.jalan.is_some() || self.tb.menghitung() || self.v.memuat.is_some()
    }
    /// Majukan demo `dt` detik jam dinding.
    pub fn demo_maju(&mut self, dt: f32) {
        let menunggu = self.demo_menunggu();
        let Some(d) = &mut self.demo else { return };
        if d.jeda {
            return;
        }
        let l = &d.langkah[d.ke];
        let t = d.t + dt / LAJU[d.laju].1;
        let batas = l.aksi.first().map_or(l.dur, |a| a.0.min(l.dur));
        if menunggu && t >= batas && d.tunggu < 30.0 {
            d.tunggu += dt;
            d.t = batas - 1e-3;
            return;
        }
        // kamera
        if let Some((a, b, s)) = l.putar.filter(|p| t >= p.0 && d.t <= p.1) {
            self.v.kam.az = (self.v.kam.az + s * ((t - d.t) / (b - a)) as f64).rem_euclid(360.0);
        }
        if let Some((a, b, mulai)) = &mut d.kam_ke {
            *mulai += dt;
            let f = (*mulai / 0.8).min(1.0) as f64;
            let f = f * f * (3.0 - 2.0 * f);
            (self.v.kam.az, self.v.kam.miring) = ((a[0] + (b[0] - a[0]) * f).rem_euclid(360.0), a[1] + (b[1] - a[1]) * f);
            if f >= 1.0 {
                d.kam_ke = None;
            }
        }
        d.t = t;
        if let Some(f) = self.aksi_berikut(t) {
            if let Some(d) = &mut self.demo {
                d.tunggu = 0.0;
            }
            f(self);
            return;
        }
        let Some(d) = &self.demo else { return };
        let l = &d.langkah[d.ke];
        if let Some(h) = l.hasil.filter(|_| d.teks_hasil.is_empty() && t > 1.0 && l.aksi.is_empty()) {
            let t = h(self);
            self.demo.as_mut().unwrap().teks_hasil = t;
        }
        let d = self.demo.as_ref().unwrap();
        if t >= d.langkah[d.ke].dur {
            let ke = d.ke + 1;
            if ke < d.langkah.len() { self.demo_ke(ke) } else { self.demo_henti() }
        }
    }
    pub fn demo_detak(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        if self.dialog.is_some() {
            return self.demo_henti();
        }
        let tekan = |k| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if tekan(Key::Escape) {
            return self.demo_henti();
        }
        if tekan(Key::ArrowRight) {
            self.demo_lompat(1);
        }
        if tekan(Key::ArrowLeft) {
            self.demo_lompat(-1);
        }
        let spasi = tekan(Key::Space);
        // tombol lain tidak sampai ke aplikasi
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Paste(_))));
        let Some(d) = &mut self.demo else { return };
        d.jeda ^= spasi;
        d.letak.clear();
        let kini = Instant::now();
        let dt = d.akhir.replace(kini).map_or(0.0, |a| (kini - a).as_secs_f32().min(0.25));
        self.demo_maju(dt);
        ctx.request_repaint_after(Duration::from_millis(33));
    }
    fn demo_kamera(&mut self, az: f64, miring: f64) {
        let k = &self.v.kam;
        let selisih = (az - k.az + 180.0).rem_euclid(360.0) - 180.0;
        let (a, b) = ([k.az, k.miring], [k.az + selisih, miring]);
        if let Some(d) = &mut self.demo {
            d.kam_ke = Some((a, b, 0.0));
        }
    }

    // ---------- lapisan di atas jendela ----------
    /// Letak sasaran: node pohon, atau teks yang terlihat di layar.
    fn cari_sasaran(&self, ctx: &egui::Context, s: &str) -> Option<Rect> {
        let d = self.demo.as_ref()?;
        if s.starts_with("n:") {
            return d.letak.iter().find(|l| l.0 == s).map(|l| l.1);
        }
        // judul seksi ditulis dengan huruf kapital renggang
        let rapat = |t: &str| t.replace('\u{2009}', "").to_lowercase();
        let t = rapat(&tr(s));
        let lapis: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().collect());
        let layar = ctx.content_rect();
        ctx.graphics(|g| {
            lapis.iter().rev().filter(|l| l.id != egui::Id::unique("demo_tirai") && l.id != egui::Id::unique("demo_bilah")).find_map(|l| {
                g.get(*l)?.all_entries().find_map(|c| {
                    let egui::Shape::Text(x) = &c.shape else { return None };
                    let r = Rect::from_min_size(x.pos + x.galley.rect.min.to_vec2(), x.galley.size());
                    (rapat(x.galley.text()).starts_with(&t) && c.clip_rect.intersect(layar).contains(r.center())).then(|| r.expand2(vec2(6.0, 4.0)))
                })
            })
        })
    }
    pub fn ui_demo(&mut self, ctx: &egui::Context) {
        if self.demo.is_none() {
            return;
        }
        let layar = ctx.content_rect();
        let d = self.demo.as_ref().unwrap();
        let l = &d.langkah[d.ke];
        let s = l.sasaran.iter().rev().find(|s| s.0 <= d.t).copied();
        let letak = s.and_then(|s| self.cari_sasaran(ctx, s.1));
        let t = d.t;
        let d = self.demo.as_mut().unwrap();
        if let Some((_, n, _)) = s {
            match letak {
                Some(r) => {
                    d.tampak.insert(n);
                    if d.tuju.is_none_or(|x| x.0 != n) {
                        d.tuju = Some((n, r, 0.0));
                    } else if let Some(x) = &mut d.tuju {
                        x.1 = r;
                    }
                }
                // tidak terlihat: panel Properti digulir pelan sampai ketemu
                None if !n.starts_with("n:") && !d.jeda => d.gulir += 90.0,
                None => {}
            }
        }
        // tirai: klik dan gulir tidak sampai ke aplikasi
        egui::Area::new(egui::Id::unique("demo_tirai")).order(egui::Order::Foreground).fixed_pos(layar.min).show(ctx, |ui| {
            ui.allocate_rect(layar, egui::Sense::click_and_drag());
            let d = self.demo.as_mut().unwrap();
            let p = ui.painter();
            if let Some((n, r, lama)) = &mut d.tuju
                && s.is_some_and(|s| s.1 == *n)
            {
                *lama += ui.input(|i| i.stable_dt).min(0.1);
                let f = 1.0 - (-*lama * 9.0).exp();
                d.kursor += (r.center() - d.kursor) * f.clamp(0.08, 1.0);
                p.rect_stroke(*r, 5.0, Stroke::new(2.0, KUNING), egui::StrokeKind::Outside);
                let ketuk = t - s.unwrap().0;
                if s.unwrap().2 && (0.4..1.0).contains(&ketuk) {
                    p.circle_stroke(d.kursor, 6.0 + 26.0 * (ketuk - 0.4) / 0.6, Stroke::new(2.5, KUNING.gamma_multiply(1.0 - (ketuk - 0.4) / 0.6)));
                }
                panah(p, d.kursor);
            }
        });
        self.bilah_demo(ctx, layar);
        self.rekam_bingkai(ctx);
    }
    fn bilah_demo(&mut self, ctx: &egui::Context, layar: Rect) {
        let d = self.demo.as_ref().unwrap();
        let l = &d.langkah[d.ke];
        let (n, ke, jeda) = (d.langkah.len(), d.ke, d.jeda);
        let (judul, ket, hasil) = (format!("{} · {}", tr(l.bagian), tr(&l.judul)), tr(&l.ket), d.teks_hasil.clone());
        let maju = (d.ke as f32 + (d.t / l.dur).clamp(0.0, 1.0)) / n as f32;
        let mut aksi = None;
        let mut laju = d.laju;
        let lebar = (layar.width() - 40.0).min(860.0);
        // naik bila sasarannya berada di tempat bilah ini
        let naik = d.tuju.map_or(0.0, |(_, r, _)| if r.bottom() > layar.bottom() - 125.0 { layar.bottom() - r.top() + 8.0 } else { 0.0 });
        egui::Area::new(egui::Id::unique("demo_bilah")).order(egui::Order::Tooltip).anchor(Align2::CENTER_BOTTOM, [0.0, -naik.max(34.0)]).show(ctx, |ui| {
            egui::Frame::new().fill(tema::panel()).stroke(Stroke::new(1.5, tema::pri())).inner_margin(10).corner_radius(6).show(ui, |ui| {
                ui.set_width(lebar);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(tr("Stop (Esc)")).on_hover_text(tr("Hentikan demo dan kembalikan tampilan semula")).clicked() {
                            aksi = Some(9);
                        }
                        if ui.button("▶▶").on_hover_text(tr("Langkah berikutnya (→)")).clicked() {
                            aksi = Some(1);
                        }
                        if ui.button(tr(if jeda { "Lanjut" } else { "Jeda" })).on_hover_text(tr("Spasi")).clicked() {
                            aksi = Some(0);
                        }
                        if ui.add_enabled(ke > 0, egui::Button::new("◀◀")).on_hover_text(tr("Langkah sebelumnya (←)")).on_disabled_hover_text(tr("Ini langkah pertama")).clicked() {
                            aksi = Some(-1);
                        }
                        egui::ComboBox::from_id_salt("laju").selected_text(tr(LAJU[laju].0)).width(70.0).show_ui(ui, |ui| {
                            for (i, l) in LAJU.iter().enumerate() {
                                ui.selectable_value(&mut laju, i, tr(l.0));
                            }
                        });
                        ui.colored_label(tema::redup(), format!("{} / {n}", ke + 1));
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(egui::RichText::new(judul).strong().size(15.0).color(tema::pri())).truncate()));
                    });
                });
                ui.add(egui::Label::new(egui::RichText::new(ket).size(14.0)).wrap());
                if !hasil.is_empty() {
                    ui.add(egui::Label::new(tema::tebal(format!("→ {hasil}"))).wrap());
                }
                let (r, _) = ui.allocate_exact_size(vec2(lebar, 4.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 2.0, tema::garis());
                ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(r.width() * maju, 4.0)), 2.0, tema::pri());
            });
        });
        self.demo.as_mut().unwrap().laju = laju;
        match aksi {
            Some(9) => self.demo_henti(),
            Some(0) => self.demo.as_mut().unwrap().jeda = !jeda,
            Some(d) => self.demo_lompat(d),
            None => {}
        }
    }
    fn rekam_bingkai(&mut self, ctx: &egui::Context) {
        let Some(r) = self.demo.as_mut().and_then(|d| d.rekam.as_mut()) else { return };
        if r.minta.is_some_and(|m| m.elapsed().as_secs_f64() < 1.0 / FPS as f64) {
            return;
        }
        r.minta = Some(Instant::now());
        let (tx, mulai) = (r.pengirim(), r.mulai);
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |g| {
            let _ = tx.try_send((mulai.elapsed(), g)); // antrean penuh: bingkai ini dilewati
        })));
    }

    // ---------- langkah ----------
    pub fn susun_demo(&self) -> Vec<Langkah> {
        let Some(m) = self.v.model().cloned() else { return vec![] };
        let lo = self.dig.s.kelas.iter().filter_map(|k| k.lo).fold(f64::INFINITY, f64::min);
        let lo = if lo.is_finite() { lo } else { 0.4 };
        let kadar = [&self.dig.s.attr_kelas, &self.dig.s.kadar].into_iter().find(|k| m.num.contains_key(*k)).cloned().or_else(|| self.dig.rekap.as_ref().and_then(|r| r.utama.clone())).unwrap_or_else(|| if m.num.contains_key(&self.v.atur.attr) { self.v.atur.attr.clone() } else { m.num.keys().next().cloned().unwrap_or_default() });
        let k = pilihan(&m, &kadar, lo);
        let latihan = self.proyek.as_ref().is_some_and(|p| p.nama == LATIHAN) || m.nama.to_lowercase().starts_with("sim_");
        let muka = |t: &str| self.sp.ruj.muka.iter().position(|m| m.permukaan && m.m.nama.to_lowercase().contains(t)).map(Asal::Muka);
        let (pit, topo) = ([muka("fase1"), muka("fase2")], [muka("juni"), muka("juli")]);
        let kat = m.kat.keys().find(|k| ["mat", "type", "class", "ore", "domain"].iter().any(|t| k.to_lowercase().contains(t))).or(m.kat.keys().next()).cloned();
        let attr0 = self.v.atur.attr.clone();
        let mut l = vec![];
        let d = |s: &'static str, j: &str, k: &str, t: f32| Langkah::baru(s, j, k, t);

        // ---- pembuka
        l.push(
            Langkah::baru("Pembuka", "Data yang dipakai demo ini", format!("{} — {} blok, ukuran {}. {}", m.nama, js::ribuan(m.n), m.ukuran, if latihan { "Ini data latihan simulasi; urutan demo mengikuti buku tutorial." } else { "Demo dirancang untuk data latihan simulasi; dengan data lain langkahnya tetap sama." }), 5.0)
                .node(0.0, "bm")
                .tunjuk(0.6, "n:bm")
                .di(0.0, |a| {
                    a.matikan_flitch();
                    a.buka_2d(false);
                    a.v.say.potong = false;
                    a.v.tampak = true;
                    a.v.paskan = [true; 2];
                    a.demo_kamera(215.0, 32.0);
                }),
        );
        l.push(d("Pembuka", "GC-Ex Block Model", "Aplikasi grade control: dig block per flitch, tonase dan kadar, ekspor string Surpac, dan dig plan PDF. Semuanya offline.", 6.0).putar(0.5, 5.5, 60.0));

        // ---- block model
        l.push(d("Block model", "Import block model", "Menu … di node Block Model membuka file .mdl Surpac (octree, sub-blok) atau CSV.", 7.0).node(0.0, "bm").tunjuk(0.5, "n:bm").klik(3.5, "Import ulang"));
        l.push(d("Block model", "Data Spasial", "Topografi, desain pit, dan orthofoto dimuat dari node Data Spasial dan ikut tersimpan di proyek.", 6.0).node(0.3, "sp").klik(0.3, "n:sp"));
        {
            let k = (k.attr.clone(), k.lo);
            l.push(d("Block model", "Block model 3D", "Setiap blok digambar sesuai ukurannya. Tarik untuk memutar, gulir untuk mendekat, klik kanan untuk menggeser.", 9.0).node(0.0, "bm").di(0.0, move |a| a.demo_saring(&k.0, &js::angka(k.1))).putar(0.8, 8.5, 300.0));
        }
        l.push(d("Block model", "Kelas kadar", "Warna blok mengikuti kelas kadar yang bisa diedit; tombol Kuantil mengisi batas kelas dari data.", 7.0).node(0.0, "bm").klik(0.8, "Kuantil").di(1.4, |a| {
            if let Some(m) = a.v.model().cloned() {
                a.v.atur.kelas_kuantil(&m);
                a.atur_berubah();
            }
        }));
        if let Some(kat) = kat {
            l.push(
                Langkah::baru("Block model", "Warna per material", "Warnai dengan atribut apa pun; tiap kode kategori bisa ditampilkan atau disembunyikan.", 8.0)
                    .node(0.0, "bm")
                    .klik(0.4, "Atribut")
                    .di(1.0, move |a| {
                        a.v.atur.attr = kat;
                        a.v.atur.f_attr.clear();
                        a.atur_berubah();
                    })
                    .di(6.8, move |a| {
                        a.v.atur.attr = attr0;
                        a.atur_berubah();
                    }),
            );
        }
        {
            let n = js::angka(k.lo);
            let mut s = d("Block model", "Cut-off tampilan", "Tampilkan hanya blok di atas cut-off supaya tubuh ore jelas; ringkasan per kelas ikut menyesuaikan.", 9.0).node(0.0, "bm").klik(0.3, "Tampilkan bila").tunjuk(5.0, "Statistik");
            let at = k.attr.clone();
            s = s.di(1.0, move |a| a.demo_saring(&at, ""));
            // isian diketik huruf demi huruf
            for i in 1..=n.chars().count() {
                let (at, t) = (k.attr.clone(), n.chars().take(i).collect::<String>());
                s = s.di(1.6 + i as f32 * 0.35, move |a| a.demo_saring(&at, &t));
            }
            l.push(s);
        }

        // ---- tampilan
        l.push(
            d("Tampilan", "Sudut pandang cepat", "Atas, Selatan, Barat, dan Miring memindahkan kamera dalam satu klik; kompas selalu menunjuk utara.", 8.0)
                .klik(0.4, "Atas")
                .di(0.9, |a| a.demo_kamera(180.0, 90.0))
                .klik(2.2, "Selatan")
                .di(2.7, |a| a.demo_kamera(180.0, 0.0))
                .klik(4.0, "Barat")
                .di(4.5, |a| a.demo_kamera(270.0, 0.0))
                .klik(5.8, "Miring")
                .di(6.3, |a| a.demo_kamera(215.0, 32.0)),
        );

        // ---- sayatan
        {
            let z = k.tengah;
            l.push(
                Langkah::baru("Sayatan", "Sayatan mendatar", format!("Block model dipotong di RL {} m dengan tebal 1,5 m; hanya blok di dalamnya yang tampil.", js::angka(z).replace('.', ",")), 8.0)
                    .klik(0.3, "Plan")
                    .di(0.8, move |a| {
                        a.mode_sayatan(Mode::Datar);
                        a.v.say.setel_pos(&a.v.area, z);
                        a.v.say.tebal = 1.5;
                        a.v.say.potong = true;
                        a.v.say.bidang = true;
                        a.sayatan_berubah(false);
                    })
                    .tunjuk(3.0, "Potong data"),
            );
        }
        l.push(d("Sayatan", "Geser sayatan", "Tombol ▲ dan ▼ memindahkan sayatan satu tebal, seperti membuka bench satu per satu.", 6.0).klik(0.4, "▲").di(1.0, |a| a.geser_sayatan(1.0)).di(2.4, |a| a.geser_sayatan(1.0)).klik(3.2, "▼").di(3.8, |a| a.geser_sayatan(-1.0)).di(4.8, |a| a.geser_sayatan(-1.0)));
        l.push(d("Sayatan", "Penampang 2D (plan)", "Penampang 2D menampilkan sayatan tanpa perspektif dengan skala sebenarnya.", 6.0).klik(0.5, "Penampang 2D").di(1.1, |a| a.buka_2d(true)));
        {
            let g = k.garis;
            l.push(
                Langkah::baru("Sayatan", "Penampang tegak melintang ore", format!("Garis sayatan melintang tubuh ore (strike {}°); profil topografi dan desain pit ikut tampil.", k.strike), 9.0).klik(0.4, "Garis").di(1.2, move |a| {
                    let ar = a.v.area;
                    a.v.say.setel_garis(&ar, g, 90.0);
                    a.v.say.tebal = 3.0;
                    a.v.say.pos = 0.0;
                    a.v.say.profil = true;
                    a.sayatan_berubah(true);
                    a.buka_2d(true);
                }),
            );
            let az = (k.strike + 90.0) % 360.0;
            l.push(
                Langkah::baru("Sayatan", "Slicer: potong dari arah mana saja", format!("Dip, dip azimuth, dan pusat bidang bebas, tanpa menggambar garis. Contoh: dip 60° ke azimuth {az}°."), 10.0)
                    .klik(0.4, "Slicer")
                    .di(1.0, move |a| {
                        a.buka_2d(false);
                        a.mode_sayatan(Mode::Slicer);
                        a.v.slicer = true;
                        let ar = a.v.area;
                        a.v.say.setel_arah(&ar, Some(60.0), Some(az));
                        a.v.say.bidang = true;
                        a.sayatan_berubah(true);
                    })
                    .klik(4.0, "▲")
                    .di(4.6, |a| a.geser_sayatan(1.0))
                    .di(6.0, |a| a.geser_sayatan(1.0))
                    .di(9.4, |a| {
                        a.v.slicer = false;
                        let ar = a.v.area;
                        a.v.say.setel_arah(&ar, Some(0.0), None);
                        a.v.say.bidang = false;
                        a.sayatan_berubah(false);
                        a.demo_kamera(215.0, 32.0);
                    }),
            );
        }

        // ---- dig block
        {
            let atas = k.atas;
            l.push(
                Langkah::baru("Dig block", format!("Flitch {} – {}", fmt(atas), fmt(atas - 1.5)), "Isi RL atas, RL bawah terisi sendiri. Terapkan flitch membuka Penampang 2D tepat di flitch itu.", 9.0)
                    .node(0.0, "fl")
                    .di(0.0, |a| {
                        a.demo_saring("", "");
                        a.dig.s.tinggi = 1.5;
                    })
                    .klik(0.6, "RL atas")
                    .di(1.6, move |a| {
                        (a.dig.s.atas, a.dig.s.bawah) = (Some(atas), None);
                        a.dig_berubah();
                    })
                    .klik(3.6, "Terapkan flitch")
                    .di(4.4, |a| a.terapkan_flitch()),
            );
        }
        l.push(d("Dig block", "Komposit seluruh tebal flitch", "Kadar flitch = Σ(kadar × tebal × SG) / Σ(tebal × SG), jadi ore pada sub-blok tipis tidak hilang.", 7.0).node(0.0, "fl").tunjuk(0.6, "Sayatan BM"));
        l.push(d("Dig block", "Kelas kadar dig block", "Tabel kelas menentukan nomor string, warna, dan material dari kadar tiap poligon.", 7.0).node(0.0, "dig.auto").tunjuk(0.6, "Kelas kadar"));
        l.push(d("Dig block", "Tujuan per material", "Aturan material dan sulfida memberi tujuan tiap dig block, misalnya LG ke stockpile dan HG ke ROM.", 7.0).node(0.0, "dig.dest").tunjuk(0.6, "n:dig.dest"));
        {
            let [x, y] = k.pusat;
            let r = 6.0;
            let mut s = d("Dig block", "Digit manual dan running grade", "Titik menempel ke sudut blok; kotak di layar menghitung ton @ kadar poligon seketika.", 11.0).node(0.0, "dig.man").klik(0.4, "n:dig.man").di(1.0, |a| a.digit_mulai(true));
            for (i, q) in [[x - r, y - r], [x + r, y - r * 0.6], [x + r * 1.1, y + r], [x - r * 0.4, y + r * 1.3], [x - r * 1.2, y + r * 0.2]].into_iter().enumerate() {
                s = s.di(2.2 + i as f32 * 1.2, move |a| {
                    let p = a.v.p2.ke_layar(q, a.v.layar, a.v.zx);
                    a.digit_klik(p);
                });
            }
            l.push(s.di(10.2, |a| a.dig.digit = None));
        }
        l.push(d("Dig block", "Dig block otomatis", "Satu klik: blok lolos kelas disatukan, lubang diisi, lebar minimum alat dijaga, tanpa overlap.", 10.0).node(0.0, "dig.auto").klik(0.6, "Buat dig block otomatis").di(1.3, |a| a.dig_otomatis()).hasil(hasil_dig));
        l.push(d("Dig block", "Running grade dan tonase", "Tabel dig block: nama, luas, dan ton @ kadar, dengan jumlah per material dan per tujuan.", 8.0).node(0.0, "dig.auto").tunjuk(0.6, "Dig block di flitch ini").hasil(hasil_dig));
        l.push(d("Dig block", "Edit string satu per satu", "Klik garis string di Penampang 2D untuk mengubah nomor, warna, material, dan tujuannya.", 8.0).di(0.8, |a| {
            if let Some(id) = a.demo_terbesar() {
                let i = a.dig.cari(&id).unwrap();
                let t = a.dig.l[i].titik[0];
                let q = [t[0] + a.v.area.off[0], t[1] + a.v.area.off[1]];
                let p = a.v.p2.ke_layar(q, a.v.layar, a.v.zx);
                a.klik_dig(p, false, false);
            }
        }));
        l.push(
            d("Dig block", "Hapus banyak sekaligus", "Pilih dengan centang, Ctrl+klik, atau Shift+tarik kotak, lalu hapus. Penghapusan bisa diurungkan.", 9.0)
                .node(0.0, "dig.auto")
                .di(0.8, |a| {
                    let l: Vec<String> = a.dig.l.iter().filter(|g| g.db.is_some() && g.induk.is_none()).rev().take(3).map(|g| g.id.clone()).collect();
                    a.dig.pilih = l.into_iter().collect();
                })
                .di(3.8, |a| {
                    let p = a.dig.pilih.clone();
                    a.hapus_string(&p);
                })
                .klik(4.4, "Urungkan hapus")
                .di(6.4, |a| a.urungkan_hapus()),
        );
        l.push(d("Dig block", "Edit bentuk dengan kursor", "Tarik titik (menempel ke sudut blok); tonase diperbarui tiap titik dilepas. Ctrl+Z membatalkan.", 8.0).di(0.8, |a| {
            if let Some(id) = a.demo_terbesar() {
                a.edit_mulai(&id);
            }
        }).di(7.4, |a| a.edit_selesai()));
        l.push(d("Dig block", "Waste dan string ganda", "Area tanpa blok dihitung waste; dig block sulfida mendapat string kedua yang putus-putus.", 7.0).node(0.0, "fl").tunjuk(0.6, "Area poligon tanpa blok BM"));
        l.push(d("Dig block", "Ekspor string Surpac", "STR biner, STR teks, dan DXF, dengan nama berkas DigPlan_<zona>_<atas>-<bawah>.", 7.0).node(0.0, "dig.auto").tunjuk(0.6, "Ekspor flitch ini"));

        // ---- pemeriksaan
        l.push(d("Pemeriksaan", "Pemeriksaan sebelum terbit", "Lebar di bawah lebar alat, poligon menyilang diri, tanpa tujuan, dan nama ganda diperiksa lebih dulu.", 8.0).node(0.0, "dig.qc").klik(0.6, "Periksa flitch aktif").di(1.3, |a| a.periksa_dig(false)));
        l.push(d("Pemeriksaan", "Preset kelas kadar dan tujuan", "Kelas kadar dan aturan tujuan disimpan sebagai preset per pit, lalu dipakai ulang.", 5.0).node(0.0, "dig.pst").tunjuk(0.4, "n:dig.pst"));

        // ---- laporan
        l.push(d("Laporan", "Ringkasan flitch aktif", "Ton dan kadar per material dan per tujuan untuk flitch yang sedang dikerjakan.", 7.0).node(0.0, "rep").di(0.3, |a| a.pilih = format!("rep.fl.{}", crate::ui_dig::kode(a.bangku()))).tunjuk(0.6, "Per material dan tujuan").hasil(hasil_dig));
        l.push(d("Laporan", "Reporting block model", "Tonase × kadar seluruh model dengan batas topografi, pit, RL, dan poligon; hasilnya bisa diekspor ke CSV.", 8.0).node(0.0, "bm.rep.3").di(0.8, |a| a.jalankan_reporting(false)).hasil(hasil_reporting));
        if let ([Some(a1), Some(a2)], [Some(juni), Some(juli)]) = (pit, topo) {
            l.push(
                d("Laporan", "Beberapa desain pit sekaligus", "Beberapa desain pit dilaporkan bersama dengan topografi yang sama.", 10.0)
                    .node(0.0, "rep.x")
                    .di(1.0, move |a| {
                        a.demo_batas_laporan();
                        a.lp.prog = crate::lapor::AturProgres { topo_mode: false, topo: Some(juni), pit: vec![a1, a2], ..Default::default() };
                        a.jalankan_progres();
                    })
                    .hasil(hasil_pit),
            );
            l.push(
                d("Laporan", "Progres topo ke topo", "Material yang tergali di antara dua survei topografi, juni ke juli.", 9.0)
                    .node(0.0, "rep.x")
                    .di(0.8, move |a| {
                        a.lp.pit = None;
                        a.lp.prog = crate::lapor::AturProgres { topo_mode: true, atas: Some(juni), bawah: Some(juli), ..Default::default() };
                        a.jalankan_progres();
                    })
                    .hasil(hasil_pit),
            );
        }

        // ---- layout
        l.push(d("Layout PDF", "Layout dan plot PDF", "Dig plan siap cetak: kop gambar, kertas A4 sampai A2, skala otomatis, dig block berdempet jadi satu halaman.", 7.0).node(0.0, "out.ly").tunjuk(0.6, "n:out.ly"));
        l.push(d("Layout PDF", "Pratinjau PDF", "Tiap halaman bisa dilihat sebelum disimpan, dan unsurnya bisa diseret.", 9.0).node(0.0, "out.ly").klik(0.6, "Pratinjau").di(1.3, |a| a.pratinjau_lembar()).di(5.5, |a| {
            if a.cetak.lembar().len() > 1 {
                a.cetak.hal = 1;
            }
        }));

        // ---- as-mined
        l.push(d("As-mined", "Model as-mined", "Batas aktual galian dan sampel as-mined dihitung per flitch, lalu dibandingkan dengan model resmi.", 8.0).node(0.0, "am").tunjuk(0.6, "n:am").di(4.0, |a| a.pilih = "am.3".into()));
        l.push(d("Solid Vein", "Solid Vein Aktual (trial)", "Titik atap vein dan poligon per flitch menjadi solid vein aktual, lalu direkonsiliasi dengan model.", 7.0).node(0.0, "sv").tunjuk(0.6, "n:sv"));
        l.push(d("Periode", "Laporan mingguan dan bulanan", "Register as-mined dijumlahkan per minggu atau bulan, per shift, tujuan, atau flitch, dibanding periode sebelumnya.", 7.0).node(0.0, "reg").tunjuk(0.4, "n:reg").di(2.0, |a| a.buka_periode(None)));

        // ---- proyek
        l.push(d("Proyek", "Proyek dan penyimpanan", "Pekerjaan tersimpan otomatis di komputer ini dan ke folder proyek tim, dengan backup berversi.", 6.0).node(0.0, "proj").tunjuk(0.4, "n:proj"));

        // ---- referensi
        if !self.sp.ruj.muka.is_empty() {
            let (at, n) = (k.attr.clone(), js::angka(k.lo));
            l.push(
                Langkah::baru("Referensi & Overlay", "Permukaan, wireframe, dan overlay", "Desain pit, topografi, wireframe, dan titik survey memberi konteks lapangan; panel Layer mengatur yang tampil.", 11.0)
                    .node(0.0, "ref")
                    .di(0.0, move |a| {
                        a.matikan_flitch();
                        a.buka_2d(false);
                        a.v.say.potong = false;
                        a.demo_saring(&at, &n);
                        a.v.paskan[0] = true;
                        // satu pit dan satu topografi cukup; semuanya sekaligus saling menutupi
                        a.sp.ruj.muka.iter_mut().for_each(|m| m.tampak = false);
                        if let Some(i) = a.sp.ruj.muka.iter().position(|m| m.m.nama.to_lowercase().contains("fase1")).or(Some(0)) {
                            a.sp.ruj.muka[i].tampak = true;
                        }
                        a.rujukan_berubah();
                    })
                    .klik(0.6, "Layer")
                    .di(1.2, |a| a.rapi.layer = true)
                    .putar(3.0, 10.5, 120.0),
            );
            l.push(d("Referensi & Overlay", "Tampak atas", "Dari atas terlihat posisi block model terhadap pit.", 5.0).di(0.4, |a| a.demo_kamera(180.0, 90.0)));
        }
        l.push(d("Penutup", "Selesai", "Import block model, buat dig block per flitch, periksa tonase dan kadar, ekspor string, cetak dig plan. Tekan Stop untuk kembali ke tampilan semula.", 7.0).di(0.0, |a| {
            a.buka_2d(false);
            a.demo_kamera(215.0, 32.0);
        }));
        // urutan bagian = urutan bab tutorial
        l.sort_by_key(|x| BAGIAN.iter().position(|b| *b == x.bagian));
        l.iter_mut().for_each(|x| x.aksi.sort_by(|a, b| a.0.total_cmp(&b.0)));
        l
    }
    fn demo_saring(&mut self, attr: &str, nilai: &str) {
        let u = &mut self.v.atur;
        (u.f_attr, u.f_op, u.f_nilai) = (attr.into(), "ge".into(), nilai.into());
        self.atur_berubah();
    }
    /// Seluruh model, satu cut-off, supaya angkanya sama dengan buku tutorial
    fn demo_batas_laporan(&mut self) {
        self.siapkan_lapor();
        if let Some(o) = &mut self.lp.atur {
            (o.cutoff, o.grup, o.tinggi, o.batas) = ("0".into(), Kelompok::Bench, 5.0, Batas::Tidak);
        }
    }
    fn demo_terbesar(&self) -> Option<String> {
        let r = self.dig.rekap.as_ref()?;
        let b = r.butir.iter().max_by(|a, b| a.luas.total_cmp(&b.luas))?;
        r.l.get(b.i).map(|g| g.id.clone()).filter(|id| self.dig.cari(id).is_some())
    }
}
const KUNING: Color32 = Color32::from_rgb(250, 190, 20);
fn panah(p: &egui::Painter, k: Pos2) {
    let t = [[0.0, 0.0], [0.0, 19.0], [4.6, 14.8], [8.0, 22.0], [11.0, 20.6], [7.7, 13.6], [14.0, 13.6]].map(|q| pos2(k.x + q[0], k.y + q[1]));
    // segitiga cekung: digambar sebagai dua bagian supaya terisi benar
    p.add(egui::Shape::convex_polygon(vec![t[0], t[1], t[2], t[5], t[6]], Color32::WHITE, Stroke::NONE));
    p.add(egui::Shape::convex_polygon(vec![t[2], t[3], t[4], t[5]], Color32::WHITE, Stroke::NONE));
    p.add(egui::Shape::closed_line(t.to_vec(), Stroke::new(1.3, Color32::BLACK)));
}
