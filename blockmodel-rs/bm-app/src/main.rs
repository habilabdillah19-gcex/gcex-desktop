//! GC-Ex Block Model native: jendela, bilah menu, Project Tree, Properti. Hitungan berada di `bm-core`.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod gerbang;
mod kerja;
mod pohon;
mod sesi;
mod tema;
mod ui_proyek;
#[cfg(test)]
mod uji_ui;

use bm_core::folder::Folder;
use bm_core::lisensi::{Penyimpan, folder_appdata};
use bm_core::lokal::{Entri, Lokal};
use bm_core::proyek::Proyek;
use bm_core::waktu;
use eframe::egui;
use gerbang::{Gerbang, Lisensi};
use serde_json::json;
use sesi::{Bersama, Dialog, LetakSumber, Tampak, kunci};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const VERSI: &str = env!("CARGO_PKG_VERSION");
pub const HAK_CIPTA: &str = "© Copyright Habil Abdillah 2026";

pub fn judul() -> String {
    format!("GC-Ex Block Model {VERSI} (prototipe native)")
}

struct Kabar {
    teks: String,
    awas: bool,
    sejak: Instant,
}

pub struct App {
    pilih: &'static str,
    gelap: bool,
    layar_penuh: bool,
    pub gerbang: Gerbang,
    pub lisensi: Option<Lisensi>,
    pub kerja: kerja::Kerja,
    pub lokal: Bersama<Lokal>,
    pub pengguna: String,
    pub perangkat: String,
    pub sesi: String,
    pub daftar: Vec<Entri>,
    pub folder_terakhir: Option<PathBuf>,

    pub proyek: Option<Proyek>,
    /// naik setiap project di jendela diganti
    pub nomor: u64,
    /// naik setiap ada perubahan
    pub ubah: u64,
    pub kotor_sejak: Option<Instant>,
    pub folder: Option<Bersama<Folder>>,
    pub tampak: Tampak,
    /// folder project ini yang belum terhubung, dan rev terakhir yang kita kenal
    pub tertunda: Option<(PathBuf, i64)>,
    pub sumber: LetakSumber,
    pub lokal_pada: Option<i64>,
    pub detak_akhir: Instant,

    /// isian nama site selama diketik; di project tersimpan tanpa spasi di ujungnya
    pub ketik_site: Option<String>,
    pub dialog: Option<Dialog>,
    /// pekerjaan yang menahan tombol
    pub sibuk: Option<String>,
    /// salinan besar di latar; jendela tetap bisa dipakai
    pub salin: Option<String>,
    kabar: Vec<Kabar>,
    pub tutup: Option<Instant>,
    pub boleh_tutup: bool,
}

impl App {
    pub fn baru(appdata: &Path, lisensi: Option<Lisensi>) -> App {
        let lokal = sesi::lokal_bersama(appdata);
        let (pengguna, perangkat, gelap, akhir) = {
            let l = kunci(&lokal);
            (l.teks("pengguna").to_string(), l.teks("perangkat").to_string(), l.teks("tema") != "terang", l.teks("folder_terakhir").to_string())
        };
        let mut a = App {
            pilih: pohon::AKAR[0].0,
            gelap,
            layar_penuh: false,
            gerbang: Gerbang::Buka,
            lisensi,
            kerja: kerja::Kerja::baru(),
            lokal,
            pengguna,
            perangkat,
            sesi: format!("n{:x}{:x}", waktu::sekarang(), std::process::id()),
            daftar: vec![],
            folder_terakhir: (!akhir.is_empty()).then(|| akhir.into()),
            proyek: None,
            nomor: 0,
            ubah: 0,
            kotor_sejak: None,
            folder: None,
            tampak: Tampak::default(),
            tertunda: None,
            sumber: LetakSumber::TidakAda,
            lokal_pada: None,
            detak_akhir: Instant::now(),
            ketik_site: None,
            dialog: None,
            sibuk: None,
            salin: None,
            kabar: vec![],
            tutup: None,
            boleh_tutup: false,
        };
        a.hitung_gerbang();
        a.segarkan_daftar();
        a
    }

    pub fn kabar(&mut self, t: impl Into<String>, awas: bool) {
        let teks = t.into();
        self.kabar.retain(|k| k.teks != teks);
        self.kabar.push(Kabar { teks, awas, sejak: Instant::now() });
    }
    pub fn pesan(&mut self, judul: impl Into<String>, t: impl Into<String>) {
        self.dialog = Some(Dialog::Pesan(judul.into(), t.into()));
    }
    pub fn setel_pengguna(&mut self, n: &str) {
        self.pengguna = n.chars().take(40).collect();
        kunci(&self.lokal).setel("pengguna", json!(self.pengguna));
        if let Some(f) = self.folder.clone() {
            let n = self.pengguna.clone();
            self.kerja.antri(move || {
                kunci(&f).saya.nama = n;
                Box::new(|_| {})
            });
        }
    }
    pub fn hapus_lokal(&mut self, n: String) {
        let r = kunci(&self.lokal).hapus(&n);
        if let Err(e) = r {
            self.kabar(format!("Salinan \"{n}\" tidak bisa dihapus: {e}"), true);
        }
        self.segarkan_daftar();
    }

    fn judul_node(&self) -> &'static str {
        pohon::AKAR.iter().find(|n| n.0 == self.pilih).map_or("", |n| n.1)
    }

    pub fn lukis(&mut self, ui: &mut egui::Ui) {
        while let Some(b) = self.kerja.ambil() {
            b(self);
        }
        self.detik();
        if self.gerbang != Gerbang::Buka {
            self.ui_gerbang(ui);
            return;
        }
        self.pintasan(ui.ctx());
        if self.sibuk.is_some() || self.tutup.is_some() {
            ui.disable();
        }
        egui::Panel::top("menu").show(ui, |ui| self.bilah_menu(ui));
        self.ui_peringatan(ui);
        egui::Panel::bottom("status").show(ui, |ui| self.bilah_status(ui));
        if self.proyek.is_none() {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(tema::latar_3d())).show(ui, |ui| self.ui_awal(ui));
        } else {
            self.ui_kerja(ui);
        }
        self.ui_kabar(ui.ctx());
        self.ui_dialog(&ui.ctx().clone());
    }

    fn ui_kerja(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("pohon").default_size(270.0).show(ui, |ui| {
            ui.label(tema::judul_seksi("Project tree"));
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (id, t) in pohon::AKAR {
                    if ui.selectable_label(self.pilih == id, t).clicked() {
                        self.pilih = id;
                    }
                }
            });
        });
        egui::Panel::right("properti").default_size(300.0).show(ui, |ui| {
            ui.label(tema::judul_seksi("Properti"));
            ui.label(tema::tebal(self.judul_node()));
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.pilih == "proj" {
                    self.ui_properti_proyek(ui);
                } else {
                    ui.label(format!("Belum dipindahkan (tahap {}).", pohon::tahap(self.pilih)));
                }
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(tema::latar_3d())).show(ui, |ui| {
            ui.centered_and_justified(|ui| ui.colored_label(tema::redup(), "Tampilan 3D (tahap 2)"));
        });
    }

    fn pintasan(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) {
            self.setel_layar_penuh(ctx);
        }
        if self.dialog.is_none() && self.sibuk.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) {
            self.simpan(true, "simpan manual");
        }
    }
    fn setel_layar_penuh(&mut self, ctx: &egui::Context) {
        self.layar_penuh = !self.layar_penuh;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.layar_penuh));
    }

    fn bilah_menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Proyek", |ui| {
                self.menu_proyek(ui);
                ui.separator();
                if ui.button("Keluar").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Tampilan", |ui| {
                if ui.button(if self.gelap { "Pakai tema terang" } else { "Pakai tema gelap" }).clicked() {
                    self.gelap = !self.gelap;
                    tema::pasang(ui.ctx(), self.gelap);
                    kunci(&self.lokal).setel("tema", json!(if self.gelap { "gelap" } else { "terang" }));
                    ui.close();
                }
                if ui.button("Layar penuh (F11)").clicked() {
                    self.setel_layar_penuh(&ui.ctx().clone());
                    ui.close();
                }
            });
            ui.menu_button("Bantuan", |ui| {
                for (t, d) in [("Lisensi GC-Ex…", Dialog::Lisensi), ("Syarat penggunaan…", Dialog::Syarat), ("Tentang…", Dialog::Tentang)] {
                    if ui.button(t).clicked() {
                        self.dialog = Some(d);
                        ui.close();
                    }
                }
            });
            if let Some(p) = &self.proyek {
                let (t, w) = if p.site().is_empty() { ("Nama project site belum diisi", tema::redup()) } else { (p.site(), tema::pri()) };
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.add(egui::Label::new(tema::tebal(t).color(w)).truncate()));
            }
        });
    }

    fn bilah_status(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.colored_label(tema::redup(), HAK_CIPTA);
                ui.separator();
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let kerja = if self.tutup.is_some() { Some("Menyimpan sebelum menutup…") } else { self.sibuk.as_deref().or(self.salin.as_deref()) };
                    if let Some(t) = kerja {
                        ui.spinner();
                        ui.add(egui::Label::new(t).truncate());
                        return;
                    }
                    let t = match (&self.proyek, &self.folder) {
                        (None, _) => "Prototipe: pakai GC-Ex Block Model yang biasa untuk pekerjaan nyata".to_string(),
                        (Some(p), None) => format!("{} · hanya di komputer ini", p.nama),
                        (Some(p), Some(_)) => format!("{} · folder {} · rev {}{}", p.nama, self.tampak.nama, self.tampak.base, if self.tampak.hanya_baca { " · hanya-baca" } else if self.belum_aman() { " · belum tersimpan" } else { " · tersimpan" }),
                    };
                    ui.add(egui::Label::new(t).truncate());
                });
            });
        });
    }

    fn ui_kabar(&mut self, ctx: &egui::Context) {
        let umur = |k: &Kabar| Duration::from_secs(if k.awas { 14 } else { 6 });
        self.kabar.retain(|k| k.sejak.elapsed() < umur(k));
        if self.kabar.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(500));
        let mut tutup = None;
        egui::Area::new(egui::Id::unique("kabar")).anchor(egui::Align2::RIGHT_BOTTOM, [-12.0, -36.0]).order(egui::Order::Foreground).show(ctx, |ui| {
            for (i, k) in self.kabar.iter().enumerate() {
                let (latar, tepi) = if k.awas { (tema::awas_latar(), tema::awas()) } else { (tema::panel(), tema::garis()) };
                let r = egui::Frame::new().fill(latar).stroke(egui::Stroke::new(1.0, tepi)).inner_margin(8).corner_radius(4).show(ui, |ui| {
                    ui.set_width(360.0);
                    ui.horizontal_top(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            let x = ui.small_button("✕").on_hover_text("Tutup kabar ini").clicked();
                            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| ui.add(egui::Label::new(&k.teks).wrap()));
                            x
                        })
                        .inner
                    })
                    .inner
                });
                if r.inner {
                    tutup = Some(i);
                }
            }
        });
        if let Some(i) = tutup {
            self.kabar.remove(i);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.kerja.pasang_ctx(ui.ctx());
        self.lukis(ui);
        if ui.input(|i| i.viewport().close_requested()) && !self.boleh_tutup {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.minta_tutup();
        }
        if self.boleh_tutup {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        // detak kunci, simpan otomatis, dan batas waktu menutup tetap berjalan walau tidak ada gerakan mouse
        if self.proyek.is_some() || self.tutup.is_some() || self.kerja.jalan > 0 {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
    }
}

/// Isi kotak pesan bila jendela grafis tidak bisa dibuka.
pub fn pesan_grafis(galat: &str) -> String {
    format!("Tampilan 3D tidak bisa dibuka di komputer ini. Perbarui driver kartu grafis, lalu coba lagi.\n\n{galat}")
}

fn kotak_galat(isi: &str) {
    // rilis Windows tidak punya konsol; di Linux (uji) pesan juga terbaca di stderr
    eprintln!("{isi}");
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title(judul()).set_description(isi).show();
}

fn main() {
    let lama = std::panic::take_hook();
    let utama = std::thread::current().id();
    std::panic::set_hook(Box::new(move |i| {
        lama(i);
        // galat di pekerjaan latar ditangkap dan dikabarkan di jendela; aplikasinya tetap jalan
        if std::thread::current().id() == utama {
            kotak_galat(&format!("Aplikasi berhenti tak terduga.\n\n{i}"));
        }
    }));
    let berkas = std::env::args_os().nth(1).map(PathBuf::from);
    let opsi = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title(judul()).with_inner_size([1480.0, 900.0]).with_min_inner_size([800.0, 500.0]),
        depth_buffer: 32,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let r = eframe::run_native("GCEx-BlockModel", opsi, Box::new(move |cc| {
        let d = folder_appdata();
        // hanya build debug (tangkapan layar pengembang); exe rilis tidak memuat jalan ini
        let bebas = cfg!(debug_assertions) && std::env::var_os("BM_UJI_TANPA_LISENSI").is_some();
        let lisensi = (!bebas).then(|| Lisensi { p: Penyimpan::baru(), appdata: d.clone(), teks: String::new(), pesan: None });
        let mut a = App::baru(&d, lisensi);
        tema::pasang(&cc.egui_ctx, a.gelap);
        match berkas {
            Some(p) if p.is_dir() => a.buka_folder(p),
            Some(p) => a.buka_berkas(p),
            None => {}
        }
        Ok(Box::new(a))
    }));
    if let Err(e) = r {
        kotak_galat(&pesan_grafis(&e.to_string()));
        std::process::exit(1);
    }
}
