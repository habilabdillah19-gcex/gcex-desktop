//! Layar mulai di viewport 3D selama project kosong (HTML `#owMulai`, 0.40.5): pilih CSV collar / survey / assay /
//! geologi, proses, atau buka project / impor topografi / demo. Memakai slot impor yang sama dengan `ui_bor.rs`.

use crate::ui_bor::SLOT;
use crate::{tema, App};
use eframe::egui::{self, Color32, Rect, RichText, Stroke};
use oreworks::model::Project;

const KET: [&str; 4] = [
    "Hole ID, easting, northing, RL, kedalaman total",
    "Azimut dan dip menurut kedalaman",
    "Kadar tiap interval from–to",
    "Litologi dan alterasi tiap interval",
];
const LEBAR: f32 = 600.0;
const TINGGI: f32 = 420.0;
const BARIS: f32 = 60.0;
const LOG: f32 = 76.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Aksi {
    Pilih(usize),
    Proses,
    Buka,
    Topografi,
    Demo(String),
}

/// Isi slot untuk digambar: nama berkas dan galat kolom (kosong = tidak ada).
type Isi = [Option<(String, String)>; 4];

/// Project tanpa satu pun objek (layar mulai tampil).
pub(crate) fn kosong(p: &Project) -> bool {
    let l = &p.lap;
    p.permukaan.is_empty()
        && p.wireframe.is_empty()
        && p.dataset.is_empty()
        && l.orto.is_empty()
        && l.geov.is_empty()
        && l.gis.is_empty()
        && l.struktur.is_empty()
        && l.titik_struktur.is_empty()
        && l.pemetaan.fitur.is_empty()
        && l.pemetaan.titik.is_empty()
        && l.plan.is_empty()
        && l.pemodelan.l.is_empty()
}

/// Satu lubang bor menerus lewat empat baris: collar di permukaan, arah survey, batang kadar, log litologi.
fn lubang(p: &egui::Painter, kiri_atas: egui::Pos2) {
    let q = |x: f32, y: f32| kiri_atas + egui::vec2(x, y);
    let ac = tema::p().aksen_teks;
    let tanah = [q(2.0, 32.0), q(14.0, 29.0), q(30.0, 31.0), q(46.0, 29.5), q(58.0, 31.0), q(70.0, 28.0)];
    p.add(egui::Shape::line(tanah.to_vec(), Stroke::new(2.0, Color32::from_rgb(0xb3, 0xa1, 0x84))));
    p.line_segment([q(26.0, 30.0), q(26.0, BARIS * 4.0)], Stroke::new(2.0, tema::redup()));
    p.circle_filled(q(26.0, 30.0), 6.0, ac);
    for (y, dx, dy) in [(74.0, 9.0, 3.0), (90.0, 12.0, 5.0), (106.0, 15.0, 8.0)] {
        p.line_segment([q(26.0, y), q(26.0 + dx, y + dy)], Stroke::new(2.0, ac));
    }
    let kadar = [(3.0, 0x4662d7), (5.0, 0x4662d7), (4.0, 0x4662d7), (9.0, 0x36aaf9), (18.0, 0xa4fc3b), (31.0, 0xe4460a), (24.0, 0xfb8022), (12.0, 0x1ae4b6), (4.0, 0x4662d7)];
    let rgb = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    for (i, (w, c)) in kadar.into_iter().enumerate() {
        p.rect_filled(Rect::from_min_size(q(28.0, 123.0 + i as f32 * 6.0), egui::vec2(w, 5.0)), 0.0, rgb(c));
    }
    for (y, h, c) in [(182.0, 19.0, 0x7d8c6a), (201.0, 12.0, 0xd9c27a), (213.0, 27.0, 0x8d6f86)] {
        p.rect_filled(Rect::from_min_size(q(19.0, y), egui::vec2(14.0, h)), 0.0, rgb(c));
    }
}

/// Gambar layar mulai di tengah `rect`; hasil = tombol yang diklik.
fn gambar(ui: &mut egui::Ui, rect: Rect, isi: &Isi, sibuk: bool, galat: Option<&str>, demo: &[(String, String, String)]) -> Option<Aksi> {
    let mut aksi = None;
    let r = Rect::from_center_size(rect.center() - egui::vec2(0.0, 20.0), egui::vec2(LEBAR, TINGGI));
    ui.scope_builder(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        ui.spacing_mut().button_padding = egui::vec2(12.0, 6.0);
        ui.visuals_mut().override_text_color = Some(tema::teks());
        ui.label(RichText::new("Mulai dari data bor").font(tema::tebal(23.0)));
        ui.add_space(6.0);
        ui.label(RichText::new("Pilih tabel CSV yang sudah ada. Boleh sebagian dulu, sisanya menyusul.").size(14.0).color(tema::redup()));
        ui.add_space(18.0);
        let atas = ui.cursor().min;
        lubang(ui.painter(), atas);
        for i in 0..4 {
            let b = Rect::from_min_max(atas + egui::vec2(LOG, BARIS * i as f32), egui::pos2(r.right(), atas.y + BARIS * (i + 1) as f32));
            ui.painter().line_segment([b.left_top(), b.right_top()], Stroke::new(1.0, tema::garis()));
            ui.scope_builder(egui::UiBuilder::new().max_rect(b).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
                if ui.add_enabled(!sibuk, egui::Button::new(if isi[i].is_some() { "Ganti" } else { "Pilih CSV" })).clicked() {
                    aksi = Some(Aksi::Pilih(i));
                }
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new(SLOT[i].1).font(tema::tebal(14.0)));
                    ui.add_space(3.0);
                    let (t, w) = match &isi[i] {
                        Some((_, e)) if !e.is_empty() => (e.as_str(), ui.visuals().error_fg_color),
                        Some((n, _)) => (n.as_str(), tema::p().aksen_teks),
                        None => (KET[i], tema::redup()),
                    };
                    ui.add(egui::Label::new(RichText::new(t).size(13.0).color(w)).truncate());
                });
            });
        }
        let k = Rect::from_min_size(atas + egui::vec2(LOG, BARIS * 4.0 + 12.0), egui::vec2(LEBAR - LOG, 32.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(k).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
            let siap = !sibuk && isi.iter().any(|s| s.is_some());
            let utama = egui::Button::new(if siap { RichText::new("Proses dataset").font(tema::tebal(13.0)).color(Color32::WHITE) } else { RichText::new("Proses dataset") });
            if ui.add_enabled(siap, if siap { utama.fill(tema::aksen()) } else { utama }).clicked() {
                aksi = Some(Aksi::Proses);
            }
            if sibuk {
                ui.spinner();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button("Lihat demo", |ui| {
                    let khusus = [("peta", "Studio Pemetaan"), ("ana", "Analisis & folder Project Tree")];
                    for (k, nm) in khusus.into_iter().chain(demo.iter().map(|d| (d.0.as_str(), d.1.as_str()))) {
                        if ui.button(nm).clicked() {
                            ui.close();
                            aksi = Some(Aksi::Demo(k.into()));
                        }
                    }
                });
                if ui.button("Impor topografi").clicked() {
                    aksi = Some(Aksi::Topografi);
                }
                if ui.button("Buka project").clicked() {
                    aksi = Some(Aksi::Buka);
                }
            });
        });
        let b = Rect::from_min_max(k.left_bottom() + egui::vec2(0.0, 14.0), egui::pos2(r.right(), k.bottom() + 60.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(b), |ui| {
            let (t, w) = galat.map(|g| (g, ui.visuals().error_fg_color)).unwrap_or(("Buka berkas .owproj (Ctrl+O) atau seret ke jendela ini", tema::redup()));
            ui.label(RichText::new(t).size(12.5).color(w));
        });
    });
    aksi
}

impl App {
    /// Isi tab selama belum ada project: kegunaan tab dan dua jalan untuk mulai.
    pub(crate) fn tab_tanpa_project(&mut self, ui: &mut egui::Ui, rect: Rect, pesan: &str) {
        ui.painter().rect_filled(rect, 0.0, tema::langit_bawah());
        let r = Rect::from_center_size(rect.center() - egui::vec2(0.0, 20.0), egui::vec2(LEBAR.min(rect.width()), 90.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
            ui.spacing_mut().button_padding = egui::vec2(12.0, 6.0);
            ui.label(RichText::new(pesan).font(tema::tebal(18.0)).color(tema::teks()));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Buka project").clicked() {
                    self.dialog_buka(ui.ctx());
                }
                if ui.button("Mulai dari data bor").clicked() {
                    self.tab_vp = crate::TabVp::Tiga;
                }
            });
        });
    }

    /// Layar mulai bila project kosong; `false` = tidak digambar (ada data, demo / alat berjalan, atau ruang terlalu kecil).
    pub(crate) fn layar_mulai(&mut self, ui: &mut egui::Ui, rect: Rect) -> bool {
        let alat = self.pl.alat.is_some() || self.st.gambar || self.st.ambil || self.fm.dig || self.fm.geom.is_some() || self.sl.tarik || self.flt.gambar.is_some();
        if self.membuka || self.dm.on || self.bor.buka || alat || self.ux.pres || !self.proj.as_deref().is_none_or(kosong) || rect.width() < LEBAR + 20.0 || rect.height() < TINGGI + 40.0 {
            return false;
        }
        let isi: Isi = std::array::from_fn(|i| self.bor.slot[i].as_ref().map(|s| (s.name.clone(), s.err.clone())));
        let demo = self.demo_sistem();
        let galat = self.bor.galat();
        let ctx = ui.ctx().clone();
        match gambar(ui, rect, &isi, self.bor.proses, galat.as_deref(), &demo) {
            Some(Aksi::Pilih(i)) => {
                if self.proj.is_none() {
                    self.project_baru();
                }
                self.pilih_slot(i);
            }
            Some(Aksi::Proses) => self.proses_bor(&ctx),
            Some(Aksi::Buka) => self.dialog_buka(&ctx),
            Some(Aksi::Topografi) => self.dialog_impor_permukaan(false, &ctx),
            Some(Aksi::Demo(k)) => self.demo_mulai(&k),
            None => {}
        }
        true
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    fn project_kosong() -> Project {
        Project::dari_mentah(oreworks::format::Mentah { info: Default::default(), bagian: oreworks::simpan::templat_bagian() }).unwrap()
    }

    #[test]
    fn layar_mulai_hanya_untuk_project_kosong() {
        let mut p = project_kosong();
        assert!(kosong(&p));
        p.dataset.push(oreworks::model::dataset_dari(&oreworks::format::V::dari_json(&serde_json::json!({ "nm": "A" })), [0.0; 3]));
        assert!(!kosong(&p));
    }

    #[test]
    fn teks_layar_mulai_punya_terjemahan() {
        for t in KET.into_iter().chain(["Buka project untuk membuat penampang", "Buka project untuk memakai Studio Pemodelan", "Buka project untuk memakai Studio Pemetaan", "Buka project untuk melihat tabel atribut", "Mulai dari data bor", "Pilih tabel CSV yang sudah ada. Boleh sebagian dulu, sisanya menyusul.", "Pilih CSV", "Ganti", "Proses dataset", "Buka project", "Impor topografi", "Lihat demo", "Studio Pemetaan", "Analisis & folder Project Tree", "Buka berkas .owproj (Ctrl+O) atau seret ke jendela ini"]) {
            let en = crate::bahasa::tr_en(t);
            assert!(en.as_deref().is_some_and(|e| e != t), "{t}: {en:?}");
        }
    }

    /// klik di seluruh area panel: tiap tombol menghasilkan aksinya, Proses hanya aktif bila ada berkas
    #[test]
    fn tombol_layar_mulai() {
        let klik = |isi: &Isi| -> Vec<Aksi> {
            let ctx = egui::Context::default();
            let layar = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0));
            tema::pasang(&ctx, tema::Tema::Native, tema::aksen_dari("baja"));
            let mut out = Vec::new();
            let mut jalan = |events: Vec<egui::Event>| {
                let _ = ctx.run_ui(egui::RawInput { screen_rect: Some(layar), events, ..Default::default() }, |ui| {
                    if let Some(a) = gambar(ui, layar, isi, false, None, &[]) {
                        if !out.contains(&a) {
                            out.push(a);
                        }
                    }
                });
            };
            for y in (90..500).step_by(12) {
                for x in (160..750).step_by(24) {
                    let pos = egui::pos2(x as f32, y as f32);
                    let tombol = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
                    jalan(vec![egui::Event::PointerMoved(pos)]);
                    jalan(vec![tombol(true)]);
                    jalan(vec![tombol(false)]);
                }
            }
            out
        };
        let a = klik(&Default::default());
        for x in [Aksi::Pilih(0), Aksi::Pilih(1), Aksi::Pilih(2), Aksi::Pilih(3), Aksi::Buka, Aksi::Topografi] {
            assert!(a.contains(&x), "{x:?} tidak ada di {a:?}");
        }
        assert!(!a.contains(&Aksi::Proses));
        assert!(klik(&[Some(("collar.csv".into(), String::new())), None, None, None]).contains(&Aksi::Proses));
    }
}
