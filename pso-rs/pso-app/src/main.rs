//! Pit Shell Optimization (Rust + egui): migrasi penuh dari `prototipe-pso/Pit_Shell_Optimization.html`.
//! Mesin, format berkas, ekspor, NPV dan terjemahan berasal dari `pso-core` (identik dengan HTML, diuji per tahap).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod aksi;
mod demo;
mod dialog_demo;
mod gerbang;
mod kursor;
mod naskah;
mod naskah_pushback;
mod raster3d;
mod tema;
mod ui_3d;
mod ui_atas;
mod ui_grafik;
mod ui_pohon;
mod ui_prop;
mod ui_vp;

use eframe::egui;
use pso_core::i18n::{terjemah, Bahasa};
use pso_core::sesi::{Jenis, Sesi};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use tema::{Latar, Tema};

pub const VERSI: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vp { Bagi, Peta, Penampang, Grafik, Log, D3, Sens }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TabKanan { Prop, Data }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lapisan { Topo, Kadar, Shell }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Blok3 { Shell, Semua, Tidak }

/// Titik digitasi; `klik` = waktu & posisi layar klik terakhir (klik ganda dideteksi sendiri, lihat ui_vp).
pub struct Digit { pub p: Vec<[f64; 2]>, pub klik: Option<(f64, egui::Pos2)> }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AlatPeta { Geser, Persegi, Poligon }

pub enum Pesan { Progres(String, f64), Selesai(Result<Sesi, String>) }
pub struct Kerja { pub rx: Receiver<Pesan>, pub teks: String, pub f: f64 }

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Dialog { Lisensi, Panduan, Tentang, Pintasan, Konfirmasi(Tunda), Galat(String), Nama }
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Tunda { Baru, Buka, Impor(String) }

pub struct KamPeta { pub z: f64, pub cx: Option<f64>, pub cy: Option<f64> }
pub struct KamPen { pub z: f64, pub u: f64, pub v: f64 }
#[derive(Clone, Copy)]
pub struct Kam3 { pub yaw: f64, pub pitch: f64, pub jarak: f64, pub t: [f64; 3] }
pub const KAM3_AWAL: Kam3 = Kam3 { yaw: 0.6, pitch: 0.5, jarak: 1.9, t: [0.0, 0.0, 0.0] };

pub struct App {
    pub s: Sesi,
    pub bhs: Bahasa,
    pub tema: Tema,
    pub latar: Latar,
    pub kiri: bool,
    pub kanan: bool,
    pub presentasi: bool,
    pub vp: Vp,
    /// Rect peta level terakhir dan transformasinya (cx, cy, skala) — untuk perekam video uji.
    pub peta_layar: Option<(egui::Rect, [f64; 3])>,
    pub tab_kanan: TabKanan,
    pub grup: String,
    pub simpul: String,
    pub tree_buka: HashSet<String>,
    pub lap: Lapisan,
    pub arah_ew: bool,
    pub posisi: usize,
    pub vex: f64,
    pub vex3: f64,
    pub kam_peta: KamPeta,
    pub kam_pen: KamPen,
    pub kam3: Kam3,
    pub l3_topo: bool,
    pub l3_pit: bool,
    pub l3_shell: bool,
    pub l3_sampel: bool,
    pub l3_wf: bool,
    pub blok3: Blok3,
    pub alat: AlatPeta,
    pub digit: Option<Digit>,
    pub seret_rect: Option<[f64; 2]>,
    pub kerja: Option<Kerja>,
    pub path_proyek: Option<PathBuf>,
    pub dialog: Option<Dialog>,
    pub nama_baru: String,
    pub kursor: Option<[f64; 2]>,
    pub demo: Option<demo::Demo>,
    pub fokus_butir: Option<String>,
    pub cache3: Option<ui_3d::Cache3>,
    pub layar_penuh: bool,
    pub belum_simpan: bool,
    pub gerbang: gerbang::Gerbang,
    /// tema perlu dipasang ulang ke egui (diubah tanpa akses Context)
    pub tema_kotor: bool,
    /// catatan hasil demo terakhir (diuji)
    pub demo_terakhir: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    pub lis: Option<gerbang::Lis>,
    /// demo berkursor (Bantuan > Demo langsung / perekam video) dan keadaan pengguna yang dikembalikan sesudahnya
    pub naskah: Option<naskah::Naskah>,
    pub pamer: Option<&'static str>,
    pub lama: Option<Box<App>>,
    /// demo berkursor: "disk" latihan (folder\\berkas → isi), nama folder proyeknya, dan popup pilih berkas (dialog sistem tidak dibuka)
    pub disk_demo: std::collections::BTreeMap<String, Vec<u8>>,
    pub folder_demo: String,
    pub dialog_demo: Option<dialog_demo::DialogDemo>,
    /// hasil tiap kandidat wilayah pada demo langsung (kartu perbandingan)
    pub demo_ringkas: Vec<naskah_pushback::Ringkas>,
    /// pratinjau berkas termuat sebelum block model dibangun: (kunci berkas, grid tampilan)
    pub prat: (u64, Option<pso_core::model::Grid>),
    /// (jam asli, percepatan yang sudah ditambahkan) untuk demo langsung
    pub jam: (f64, f64),
    /// area viewport terakhir
    pub vp_rect: egui::Rect,
}

impl App {
    pub fn baru() -> App {
        let mut s = Sesi::baru();
        s.catat("Pit Shell Optimization siap.");
        let a = App {
            s, bhs: Bahasa::Id, tema: Tema::Terang, latar: Latar::Hitam, kiri: true, kanan: true, presentasi: false, vp: Vp::Bagi, peta_layar: None, tab_kanan: TabKanan::Prop,
            grup: "Sumber & grid block model".into(), simpul: "grup:Sumber & grid block model".into(), tree_buka: ["proyek", "data", "model", "optim", "hasil", "shell"].iter().map(|x| x.to_string()).collect(),
            lap: Lapisan::Shell, arah_ew: true, posisi: 0, vex: 1.0, vex3: 1.0, kam_peta: KamPeta { z: 1.0, cx: None, cy: None }, kam_pen: KamPen { z: 1.0, u: 0.5, v: 0.5 },
            kam3: KAM3_AWAL, l3_topo: true, l3_pit: true, l3_shell: true, l3_sampel: true, l3_wf: true, blok3: Blok3::Shell, alat: AlatPeta::Geser, digit: None, seret_rect: None, kerja: None,
            path_proyek: None, dialog: None, nama_baru: String::new(), kursor: None, demo: None, fokus_butir: None, cache3: None, layar_penuh: false, belum_simpan: false,
            gerbang: gerbang::Gerbang::Buka, lis: None, tema_kotor: false, demo_terakhir: None, naskah: None, pamer: None, lama: None, disk_demo: Default::default(), folder_demo: String::new(), dialog_demo: None, jam: (0.0, 0.0), prat: (0, None), demo_ringkas: vec![], vp_rect: egui::Rect::NOTHING,
        };
        // jendela tampilan kosong saat mulai: block model baru dibangun dari data pengguna saat optimasi dijalankan
        a
    }
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        let mut a = App::baru();
        tema::pasang(&cc.egui_ctx, a.tema);
        tema::pasang_fon(&cc.egui_ctx);
        a.lis = Some(gerbang::Lis::baru());
        a.hitung_gerbang();
        // alat pengembang: perekam video (PSO_NASKAH + PSO_REKAM). Masukan pengguna diabaikan dan aplikasi menutup sendiri sesudahnya.
        if let (Ok(v), Ok(_)) = (std::env::var("PSO_NASKAH"), std::env::var("PSO_REKAM")) {
            if let Some(z) = std::env::var("PSO_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()) { cc.egui_ctx.set_zoom_factor(z); }
            a.gerbang = gerbang::Gerbang::Buka;
            if std::env::var("PSO_BAHASA").is_ok_and(|b| b == "en") { a.bhs = Bahasa::En; }
            a.siapkan_pamer(&cc.egui_ctx, &v);
        }
        a
    }
    /// Terjemahkan teks tampilan (UI dan log) menurut bahasa aktif.
    pub fn t(&self, s: &str) -> String { terjemah(self.bhs, s) }
    pub fn dwi(&self, id: &str, en: &str) -> String { if self.bhs == Bahasa::En { en.into() } else { id.into() } }
    pub fn w(&self) -> tema::Warna { tema::warna(self.tema) }
    pub fn kv(&self) -> tema::Kv { tema::kv(self.tema, self.latar) }
    pub fn sibuk(&self) -> bool { self.kerja.is_some() }

    /// Model awal (HTML `siapkanModel()` saat dimuat).
    pub fn siapkan_model_awal(&mut self) {
        match self.s.bangun_model(&|_, _| {}) {
            Ok(()) => self.sesuaikan_posisi(),
            Err(e) => self.s.set_status(e, Jenis::Galat),
        }
    }
    pub fn sesuaikan_posisi(&mut self) {
        if let Some(m) = &self.s.model {
            let maks = if self.arah_ew { m.ny } else { m.nx }.saturating_sub(1);
            self.posisi = maks / 2;
        }
        self.kam_peta = KamPeta { z: 1.0, cx: None, cy: None };
        self.kam_pen = KamPen { z: 1.0, u: 0.5, v: 0.5 };
        self.cache3 = None;
    }
    /// Grid yang ditampilkan: block model bila sudah ada, selain itu pratinjau berkas yang sudah dimuat (dulu viewport kosong
    /// sampai optimasi dijalankan, padahal topografi dan pit sudah terbaca).
    pub fn model_tampil(&mut self) -> Option<pso_core::model::Grid> {
        if self.s.model.is_some() { return self.s.model.clone(); }
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for (id, b) in &self.s.berkas { id.hash(&mut h); for f in &b.files { (&f.0, f.1.len()).hash(&mut h); } }
        for k in ["sumber", "modeTopo", "modePit", "kolomKadar", "konvensiDip"] { self.s.s(k).hash(&mut h); }
        let k = h.finish();
        if self.prat.0 != k {
            let r = if self.s.berkas.is_empty() { None } else { self.s.pratinjau() };
            (self.s.lubang, self.s.sampel) = r.as_ref().map(|r| (r.1.clone(), r.2.clone())).unwrap_or_default();
            self.prat = (k, r.map(|r| r.0));
        }
        self.prat.1.clone()
    }
    pub fn maks_posisi(&self) -> usize {
        self.s.model.as_ref().map_or(0, |m| if self.arah_ew { m.ny } else { m.nx }.saturating_sub(1))
    }
    pub fn atur_tema(&mut self, ctx: &egui::Context, t: Tema) { self.tema = t; tema::pasang(ctx, t); self.cache3 = None; }
    pub fn pilih_shell(&mut self, x: usize) {
        self.s.shell_pilih = x as i64;
        self.cache3 = None;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) { self.tampil(ui); }
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        // demo langsung berjalan 2×: jam aplikasi dipercepat, tidak pernah mundur
        if let Some(j) = raw.time.as_mut() {
            if let Some(n) = self.naskah.as_ref().filter(|n| n.langsung) { self.jam.1 += (*j - self.jam.0).clamp(0.0, 0.1) * (n.laju - 1.0); }
            self.jam.0 = *j;
            *j += self.jam.1;
        }
        if let Some(n) = &mut self.naskah { n.masukan(raw); }
    }
    fn output_hook(&mut self, _ctx: &egui::Context, o: &mut egui::FullOutput) { if let Some(n) = &mut self.naskah { n.terima_pohon(o); } }
}

impl App {
    /// Seluruh jendela aplikasi (dipakai eframe dan perekam video uji).
    pub fn tampil(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.gerbang != gerbang::Gerbang::Buka { self.tampil_gerbang(ui); return; }
        pso_core::sesi::set_angka_en(self.bhs == Bahasa::En);
        self.terima_kerja(&ctx);
        self.pintasan(&ctx);
        self.demo_langkah(&ctx);
        let judul = format!("{}{} — Pit Shell Optimization {VERSI}", if self.belum_simpan { "* " } else { "" }, self.s.nama_proyek());
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.t(&judul)));
        let w = self.w();
        if !self.presentasi {
            egui::Panel::top("judul").frame(egui::Frame::new().fill(w.menu).inner_margin(egui::Margin::symmetric(6, 2)).stroke(egui::Stroke::new(1.0, w.garis))).exact_size(26.0).show(ui, |ui| self.bilah_menu(ui));
            egui::Panel::top("bilahAlat").frame(egui::Frame::new().fill(w.panel).inner_margin(egui::Margin::symmetric(6, 3)).stroke(egui::Stroke::new(1.0, w.garis))).exact_size(32.0).show(ui, |ui| self.bilah_alat(ui));
        }
        egui::Panel::bottom("status").frame(egui::Frame::new().fill(w.status).inner_margin(egui::Margin::symmetric(8, 2)).stroke(egui::Stroke::new(1.0, w.garis))).exact_size(24.0).show(ui, |ui| self.bilah_status(ui));
        if self.kiri && !self.presentasi {
            egui::Panel::left("pohon").frame(egui::Frame::new().fill(w.panel).stroke(egui::Stroke::new(1.0, w.garis))).resizable(true).default_size(if self.naskah.is_some() { 300.0 } else { 240.0 }).size_range(170.0..=620.0).show(ui, |ui| self.pohon(ui));
        }
        if self.kanan && !self.presentasi {
            egui::Panel::right("properti").frame(egui::Frame::new().fill(w.panel).stroke(egui::Stroke::new(1.0, w.garis))).resizable(true).default_size(330.0).size_range(240.0..=620.0).show(ui, |ui| self.properti(ui));
        }
        egui::CentralPanel::no_frame().show(ui, |ui| self.viewport(ui));
        self.dialog_aktif(&ctx);
        self.tampil_dialog_demo(&ctx);
        self.kartu_demo(&ctx);
        if let Some(v) = self.pamer.take() { self.mulai_pamer(&ctx, v); }
        self.tick_naskah(&ctx);
        if self.sibuk() || self.demo.is_some() { ctx.request_repaint_after(std::time::Duration::from_millis(50)); }
    }
}

/// Ikon jendela / taskbar dari build/pso-icon.png (ikon yang sama dengan versi Electron).
pub fn ikon_jendela() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../../../build/pso-icon.png")).map(|i| i.resize(256, 256, image::imageops::FilterType::Lanczos3).to_rgba8());
    match img { Ok(i) => egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }, Err(_) => egui::IconData::default() }
}

fn main() -> eframe::Result {
    // catatan galat di samping exe (untuk dikirim ke admin); aplikasi berlayar tanpa konsol
    std::panic::set_hook(Box::new(|i| {
        let t = format!("{i}\n");
        if let Ok(e) = std::env::current_exe() { let _ = std::fs::write(e.with_file_name("pso_galat.txt"), &t); }
        eprintln!("{t}");
    }));
    let opsi = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(std::env::var("PSO_UKURAN").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some([a.parse().ok()?, b.parse().ok()?]))).unwrap_or([1480.0f32, 900.0])).with_min_inner_size([980.0, 600.0]).with_drag_and_drop(true).with_title("Pit Shell Optimization").with_icon(std::sync::Arc::new(ikon_jendela())),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native("Pit Shell Optimization", opsi, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod uji_ui;
