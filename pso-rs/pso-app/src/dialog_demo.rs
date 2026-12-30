//! Popup pilih / simpan berkas untuk **demo berkursor**. Pengguna biasa tetap memakai dialog Windows (rfd); jendela sistem itu tidak
//! bisa digerakkan naskah maupun direkam, jadi saat demo diganti popup di dalam aplikasi dengan alur yang sama: folder → pilih berkas →
//! Buka. Isinya "disk latihan" di memori (`App::disk_demo`); tidak ada berkas pengguna yang dibaca atau ditulis.
use crate::*;
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Key, Modifiers, Rect, RichText, Sense, Vec2};
use pso_core::sesi::{fmt_id, Jenis};

#[derive(Clone)]
pub enum Tujuan { Impor(String), Ekspor(String), Proyek }

#[derive(Clone)]
pub struct DialogDemo {
    pub judul: String, pub folder: String, pub tuju: Tujuan, multi: bool,
    /// (nama, ukuran byte; None = folder, terpilih)
    pub isi: Vec<(String, Option<usize>, bool)>,
    /// isian di bawah daftar: nama berkas (impor / simpan) atau folder (ekspor)
    nama: String,
    /// letak di layar, dipakai kursor naskah
    pub baris: Vec<Rect>, pub oke: Rect,
}

/// Folder tiap jenis berkas di disk latihan.
pub fn folder_berkas(id: &str) -> &'static str {
    match id {
        "wfGC" => "Wireframes\\GC", "wfEXP" => "Wireframes\\EXP",
        "dtmTopo" => "Surfaces\\Topography", "dtmPit" => "Surfaces\\Pit", "strKoridor" => "Strings",
        _ => "Drillholes",
    }
}
fn jenis_berkas(n: &str) -> &'static str {
    match n.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() { "csv" => "CSV", "str" => "Surpac STR", "dtm" => "Surpac DTM", "owproj" => "PSO project", _ => "" }
}

impl App {
    fn akar_demo(&self) -> String { format!("D:\\Projects\\{}", self.folder_demo) }
    pub fn dialog_impor(&mut self, id: &str, judul: String, multi: bool) {
        let f = folder_berkas(id);
        let isi = self.disk_demo.iter().filter_map(|(k, v)| k.strip_prefix(f)?.strip_prefix('\\').map(|n| (n.to_string(), Some(v.len()), false))).collect();
        self.dialog_demo = Some(DialogDemo { judul, folder: format!("{}\\{f}", self.akar_demo()), tuju: Tujuan::Impor(id.into()), multi, isi, nama: String::new(), baris: vec![], oke: Rect::NOTHING });
    }
    pub fn dialog_ekspor(&mut self, berkas: String) {
        let isi = ["Drillholes", "Export", "Surfaces", "Wireframes"].map(|n| (n.to_string(), None, false)).to_vec();
        self.dialog_demo = Some(DialogDemo { judul: self.dwi("Pilih folder tujuan ekspor", "Choose the export folder"), folder: self.akar_demo(), tuju: Tujuan::Ekspor(berkas), multi: false, isi, nama: String::new(), baris: vec![], oke: Rect::NOTHING });
    }
    pub fn dialog_simpan(&mut self) {
        let isi = ["Drillholes", "Export", "Surfaces", "Wireframes"].map(|n| (n.to_string(), None, false)).to_vec();
        self.dialog_demo = Some(DialogDemo { judul: self.dwi("Simpan proyek", "Save project"), folder: self.akar_demo(), tuju: Tujuan::Proyek, multi: false, isi, nama: self.s.nama_berkas_proyek(), baris: vec![], oke: Rect::NOTHING });
    }

    pub fn tampil_dialog_demo(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.dialog_demo.take() else { return };
        let w = self.w();
        let (mut oke, mut batal) = (false, false);
        let t = |a: &str, b: &str| self.dwi(a, b);
        let lbl_oke = match d.tuju { Tujuan::Impor(_) => t("Buka", "Open"), Tujuan::Ekspor(_) => t("Pilih folder", "Select folder"), Tujuan::Proyek => t("Simpan", "Save") };
        if d.multi && d.isi.iter().any(|q| q.2) && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::A)) { for q in &mut d.isi { q.2 = true; } }
        let lebar = 600.0;
        egui::Window::new(RichText::new(&d.judul).strong()).id(egui::Id::unique("dialog_demo")).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).fixed_pos(self.vp_rect.center()).fixed_size([lebar, 10.0]).show(ctx, |ui| {
            ui.set_width(lebar);
            egui::Frame::new().fill(w.kotak).stroke(egui::Stroke::new(1.0, w.garis2)).corner_radius(3).inner_margin(egui::Margin::symmetric(8, 5)).show(ui, |ui| {
                ui.set_width(lebar - 18.0);
                ui.label(RichText::new(d.folder.replace('\\', "  ›  ")).color(w.teks));
            });
            ui.add_space(6.0);
            let kol = [30.0, lebar - 200.0, lebar - 10.0];
            let (kepala, _) = ui.allocate_exact_size(Vec2::new(lebar, 18.0), Sense::hover());
            let f = FontId::proportional(11.5);
            for (x, a, s) in [(kol[0], Align2::LEFT_CENTER, t("Nama", "Name")), (kol[1], Align2::LEFT_CENTER, t("Jenis", "Type")), (kol[2], Align2::RIGHT_CENTER, t("Ukuran", "Size"))] {
                ui.painter().text(egui::pos2(kepala.left() + x, kepala.center().y), a, s, f.clone(), w.redup);
            }
            ui.spacing_mut().item_spacing.y = 1.0;
            d.baris.clear();
            let mut klik = None;
            for (i, (n, uk, pilih)) in d.isi.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(lebar, 23.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, *pilih, n));
                if *pilih { ui.painter().rect_filled(r, 3.0, w.pilih); } else if resp.hovered() { ui.painter().rect_filled(r, 3.0, w.panel2); }
                let c = if *pilih { w.pilih_teks } else { w.teks };
                ikon(ui.painter(), egui::pos2(r.left() + 15.0, r.center().y), n, uk.is_none());
                let y = r.center().y;
                ui.painter().text(egui::pos2(r.left() + kol[0], y), Align2::LEFT_CENTER, n, FontId::proportional(13.0), c);
                let redup = if *pilih { c } else { w.redup };
                ui.painter().text(egui::pos2(r.left() + kol[1], y), Align2::LEFT_CENTER, if uk.is_none() { "Folder" } else { jenis_berkas(n) }, f.clone(), redup);
                if let Some(b) = uk { ui.painter().text(egui::pos2(r.left() + kol[2], y), Align2::RIGHT_CENTER, format!("{} KB", fmt_id((*b as f64 / 1024.0).ceil(), 0)), f.clone(), redup); }
                if resp.clicked() { klik = Some(i); }
                d.baris.push(r);
            }
            if let Some(i) = klik { for (j, q) in d.isi.iter_mut().enumerate() { q.2 = i == j; } }
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add_space(8.0);
            let nama = match &d.tuju {
                Tujuan::Proyek => d.nama.clone(),
                Tujuan::Ekspor(_) => d.isi.iter().find(|q| q.2).map_or(d.folder.clone(), |q| format!("{}\\{}", d.folder, q.0)),
                _ => d.isi.iter().filter(|q| q.2).map(|q| format!("\"{}\"", q.0)).collect::<Vec<_>>().join(" "),
            };
            ui.horizontal(|ui| {
                ui.label(if matches!(d.tuju, Tujuan::Ekspor(_)) { "Folder:".into() } else { t("Nama berkas:", "File name:") });
                egui::Frame::new().fill(w.kotak).stroke(egui::Stroke::new(1.0, w.garis2)).corner_radius(3).inner_margin(egui::Margin::symmetric(6, 3)).show(ui, |ui| {
                    ui.set_width(ui.available_width() - 6.0);
                    ui.add(egui::Label::new(RichText::new(if nama.is_empty() { " " } else { &nama })).truncate());
                });
            });
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                batal = ui.add(egui::Button::new(t("Batal", "Cancel")).min_size(Vec2::new(92.0, 26.0))).clicked();
                let ada = d.isi.iter().any(|q| q.2) || matches!(d.tuju, Tujuan::Proyek);
                let r = ui.add_enabled(ada, egui::Button::new(RichText::new(lbl_oke).color(w.pilih_teks)).fill(w.pilih).min_size(Vec2::new(110.0, 26.0)));
                oke = r.clicked();
                d.oke = r.rect;
            });
        });
        if batal { return; }
        if !oke { self.dialog_demo = Some(d); return; }
        match &d.tuju {
            Tujuan::Impor(id) => {
                let f = folder_berkas(id);
                let b = d.isi.iter().filter(|q| q.2).map(|q| (q.0.clone(), self.disk_demo[&format!("{f}\\{}", q.0)].clone())).collect();
                self.pasang_berkas(id, b);
            }
            Tujuan::Ekspor(b) => self.catat_status(self.dwi(&format!("Siap diekspor: {b}."), &format!("Ready to export: {b}.")), Jenis::Info),
            Tujuan::Proyek => { self.belum_simpan = false; self.catat_status(self.dwi(&format!("Siap disimpan: {}.", d.nama), &format!("Ready to save: {}.", d.nama)), Jenis::Info); }
        }
    }
}

fn ikon(p: &egui::Painter, c: egui::Pos2, n: &str, folder: bool) {
    let kotak = |dx: f32, dy: f32, l: f32, t: f32| Rect::from_min_size(c + Vec2::new(dx, dy), Vec2::new(l, t));
    if folder {
        let k = Color32::from_rgb(222, 178, 84);
        p.rect_filled(kotak(-7.0, -6.0, 6.0, 4.0), CornerRadius::same(1), k);
        p.rect_filled(kotak(-7.0, -4.0, 14.0, 10.0), CornerRadius::same(1), k);
        return;
    }
    let k = match jenis_berkas(n) { "CSV" => Color32::from_rgb(92, 168, 112), "Surpac DTM" => Color32::from_rgb(206, 136, 76), _ => Color32::from_rgb(98, 148, 214) };
    p.rect_filled(kotak(-5.0, -7.0, 10.0, 14.0), CornerRadius::same(1), k);
    for y in [-3.0, 0.0, 3.0] { p.rect_filled(kotak(-3.0, y, 6.0, 1.0), CornerRadius::ZERO, Color32::from_white_alpha(190)); }
}
