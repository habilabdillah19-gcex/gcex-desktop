//! GC-Ex Block Model native: jendela, bilah menu, Project Tree, Properti. Hitungan berada di `bm-core`.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod pohon;
mod tema;
#[cfg(test)]
mod uji_ui;

use eframe::egui;

pub const VERSI: &str = env!("CARGO_PKG_VERSION");

pub fn judul() -> String {
    format!("GC-Ex Block Model {VERSI} (prototipe native)")
}

pub struct App {
    pilih: &'static str,
    gelap: bool,
}

impl App {
    pub fn baru() -> App {
        App { pilih: pohon::AKAR[0].0, gelap: true }
    }

    fn judul_node(&self) -> &'static str {
        pohon::AKAR.iter().find(|n| n.0 == self.pilih).map_or("", |n| n.1)
    }

    pub fn lukis(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("menu").show(ui, |ui| self.bilah_menu(ui));
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Belum ada project");
                ui.separator();
                ui.label("Prototipe: pakai GC-Ex Block Model yang biasa untuk pekerjaan nyata");
            });
        });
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
            ui.label(format!("Belum dipindahkan (tahap {}).", pohon::tahap(self.pilih)));
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(tema::latar_3d())).show(ui, |ui| {
            ui.centered_and_justified(|ui| ui.colored_label(tema::redup(), "Tampilan 3D (tahap 2)"));
        });
    }

    fn bilah_menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Berkas", |ui| {
                if ui.button("Keluar").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Tampilan", |ui| {
                let t = if self.gelap { "Pakai tema terang" } else { "Pakai tema gelap" };
                if ui.button(t).clicked() {
                    self.gelap = !self.gelap;
                    tema::pasang(ui.ctx(), self.gelap);
                    tema::simpan_pref(self.gelap);
                    ui.close();
                }
            });
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.lukis(ui);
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
    std::panic::set_hook(Box::new(move |i| {
        lama(i);
        kotak_galat(&format!("Aplikasi berhenti tak terduga.\n\n{i}"));
    }));
    let opsi = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title(judul()).with_inner_size([1480.0, 900.0]).with_min_inner_size([800.0, 500.0]),
        depth_buffer: 32,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let r = eframe::run_native("GCEx-BlockModel", opsi, Box::new(|cc| {
        let mut a = App::baru();
        a.gelap = tema::muat_pref();
        tema::pasang(&cc.egui_ctx, a.gelap);
        Ok(Box::new(a))
    }));
    if let Err(e) = r {
        kotak_galat(&pesan_grafis(&e.to_string()));
        std::process::exit(1);
    }
}
