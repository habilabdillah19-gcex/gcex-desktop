//! Gerbang aplikasi (seperti versi Electron): syarat penggunaan disetujui sekali per versi, lalu aktivasi lisensi GC-Ex
//! terikat komputer (kode aplikasi `pso`). Berkas lisensi dipakai bersama aplikasi GC-Ex lain di komputer yang sama.
use crate::*;
use eframe::egui::{self, RichText};
use pso_core::lisensi::{self, Hasil, Penyimpan, KODE_APP};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gerbang { Buka, Syarat, Aktivasi }

pub struct Lis { pub p: Penyimpan, pub appdata: PathBuf, pub teks: String, pub pesan: Option<(String, bool)>, pub hasil: Option<Hasil> }

pub const SYARAT: &str = include_str!("../../../legal-pso/SYARAT_PENGGUNAAN.txt");

impl Lis {
    pub fn baru() -> Lis { Lis::dengan(Penyimpan::baru(), lisensi::folder_appdata()) }
    pub fn dengan(p: Penyimpan, appdata: PathBuf) -> Lis { Lis { p, appdata, teks: String::new(), pesan: None, hasil: None } }
}

impl App {
    /// Menentukan gerbang saat aplikasi dibuka; peringatan bila lisensi berakhir ≤ 14 hari.
    pub fn hitung_gerbang(&mut self) {
        let Some(l) = &mut self.lis else { self.gerbang = Gerbang::Buka; return };
        if !lisensi::syarat_disetujui(&l.appdata) { self.gerbang = Gerbang::Syarat; return; }
        let r = l.p.periksa(KODE_APP);
        self.gerbang = if r.ok { Gerbang::Buka } else { Gerbang::Aktivasi };
        if !r.ok && !r.tidak_ada { l.pesan = Some((r.alasan.clone(), false)); }
        if let Some(d) = r.sisa_hari.filter(|d| r.ok && *d <= 14) {
            let e = r.info.as_ref().map(|i| i.e.clone()).unwrap_or_default();
            self.s.set_status(format!("Lisensi GC-Ex berakhir dalam {d} hari ({e}). Minta kunci perpanjangan ke penerbit GC-Ex (Bantuan > Lisensi GC-Ex)."), Jenis::Galat);
        }
        l.hasil = Some(r);
    }

    pub fn tampil_gerbang(&mut self, ui: &mut egui::Ui) {
        let w = self.w();
        egui::CentralPanel::default().frame(egui::Frame::new().fill(w.latar).inner_margin(24)).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                egui::Frame::new().fill(w.panel).stroke(egui::Stroke::new(1.0, w.garis)).inner_margin(18).corner_radius(8).show(ui, |ui| {
                    ui.set_max_width(640.0);
                    match self.gerbang { Gerbang::Syarat => self.ui_syarat(ui), Gerbang::Aktivasi => self.ui_aktivasi(ui), Gerbang::Buka => {} }
                });
            });
        });
    }

    fn ui_syarat(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Pit Shell Optimization — Syarat Penggunaan & Penafian").strong().size(17.0).color(self.w().aksen));
        ui.label(RichText::new("Copyright © 2026 Habil Abdillah. Dilindungi UU No. 28 Tahun 2014 tentang Hak Cipta; dilisensikan, bukan dijual.").small());
        ui.add_space(6.0);
        egui::ScrollArea::vertical().max_height(ui.available_height() - 70.0).show(ui, |ui| { ui.label(RichText::new(SYARAT).monospace().size(11.5)); });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(RichText::new("Setuju").strong()).fill(self.w().aksen_muda)).clicked() {
                if let Some(l) = &self.lis { let _ = lisensi::setujui_syarat(&l.appdata, &aksi::sekarang_iso()); }
                self.hitung_gerbang();
            }
            if ui.button("Tidak setuju (keluar)").clicked() { ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close); }
        });
    }

    fn ui_aktivasi(&mut self, ui: &mut egui::Ui) {
        let w = self.w();
        let Some(l) = &mut self.lis else { return };
        ui.label(RichText::new("Aktivasi Pit Shell Optimization").strong().size(17.0).color(w.aksen));
        ui.label(RichText::new("Kirim ID komputer ini ke penerbit GC-Ex, lalu tempel kunci lisensi yang Anda terima (atau buka file .gcexlic).").color(w.redup));
        ui.add_space(8.0);
        ui.label(RichText::new("ID KOMPUTER").small().strong().color(w.redup));
        ui.horizontal(|ui| {
            ui.label(RichText::new(&l.p.mid).monospace().size(20.0).strong().color(w.aksen));
            if ui.button("Salin").clicked() { ui.ctx().copy_text(l.p.mid.clone()); l.pesan = Some(("ID komputer disalin.".into(), true)); }
        });
        ui.add_space(8.0);
        ui.label(RichText::new("KUNCI LISENSI").small().strong().color(w.redup));
        ui.add(egui::TextEdit::multiline(&mut l.teks).desired_rows(4).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text("GCEX1.…"));
        let mut aktifkan = false;
        ui.horizontal(|ui| {
            if ui.button("Buka file lisensi…").clicked() {
                if let Some(f) = rfd::FileDialog::new().set_title("Buka file lisensi GC-Ex").add_filter("Lisensi GC-Ex", &["gcexlic", "txt"]).pick_file() {
                    match std::fs::read_to_string(&f) { Ok(t) => { l.teks = t.trim().to_string(); aktifkan = true; } Err(e) => l.pesan = Some((format!("File tidak terbaca: {e}"), false)) }
                }
            }
            if ui.add_enabled(!l.teks.trim().is_empty(), egui::Button::new(RichText::new("Aktifkan").strong()).fill(w.aksen_muda)).clicked() { aktifkan = true; }
            if ui.button("Keluar").clicked() { ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close); }
        });
        if aktifkan {
            let r = l.p.aktifkan(&l.teks, KODE_APP);
            if r.ok { l.pesan = None; l.teks.clear(); l.hasil = Some(r); self.gerbang = Gerbang::Buka; self.s.catat("Lisensi GC-Ex aktif."); return; }
            l.pesan = Some((r.alasan, false));
        }
        if let Some((m, ok)) = &l.pesan { ui.add_space(6.0); ui.colored_label(if *ok { w.oke } else { w.galat }, m); }
        ui.add_space(6.0);
        ui.label(RichText::new(format!("Berkas lisensi: {}", l.p.berkas.display())).small().color(w.redup));
    }

    /// Isi dialog Bantuan > Lisensi GC-Ex.
    pub fn ui_info_lisensi(&mut self, ui: &mut egui::Ui) -> bool {
        let mut tutup = false;
        let Some(l) = &mut self.lis else { ui.label("Lisensi tidak diperiksa pada sesi ini."); return false };
        let r = l.p.periksa(KODE_APP);
        egui::Grid::new("info_lis").num_columns(2).show(ui, |ui| {
            ui.label("ID komputer"); ui.label(RichText::new(&l.p.mid).monospace()); ui.end_row();
            ui.label("Status"); ui.label(if r.ok { "aktif".to_string() } else { r.alasan.clone() }); ui.end_row();
            if let Some(i) = &r.info {
                ui.label("Dilisensikan kepada"); ui.label(if i.o.is_empty() { i.n.clone() } else { format!("{} ({})", i.n, i.o) }); ui.end_row();
                ui.label("Berlaku sampai"); ui.label(if i.e.is_empty() { "tanpa batas waktu".to_string() } else { i.e.clone() }); ui.end_row();
                ui.label("ID lisensi"); ui.label(&i.id); ui.end_row();
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Ganti kunci…").clicked() { self.gerbang = Gerbang::Aktivasi; tutup = true; }
            if ui.button("Hapus lisensi dari komputer ini").on_hover_text("Semua aplikasi GC-Ex di komputer ini akan meminta kunci lisensi lagi").clicked() {
                l.p.hapus(); self.gerbang = Gerbang::Aktivasi; tutup = true;
            }
        });
        tutup
    }
}
