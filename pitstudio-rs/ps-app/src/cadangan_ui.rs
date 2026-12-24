//! File → Cadangan otomatis (tahap 7, port a99_cadangan.js): 3 cadangan terakhir project di folder `PitStudio_cadangan`
//! di samping exe, dibuat saat Simpan, sebelum membuka project lain, otomatis tiap 3 menit bila project berubah, atau
//! manual. Pulihkan = buka cadangan lewat jalur Buka project biasa (keadaan sekarang dicadangkan dulu).

use super::*;
use ps_core::cadangan_pit::{self as cp, Gudang};

#[derive(Default)]
pub struct Cadangan {
    pub buka: bool,
    /// waktu cek otomatis terakhir (detik, jam egui)
    pub t_cek: f64,
    pub pesan: String,
}

fn umur(t_ms: u64) -> String {
    let d = cp::sekarang_ms().saturating_sub(t_ms) / 1000;
    match d {
        0..60 => t("baru saja").into(),
        60..3600 => tr!("{} menit lalu", d / 60),
        3600..86_400 => tr!("{} jam lalu", d / 3600),
        _ => tr!("{} hari lalu", d / 86_400),
    }
}

impl App {
    pub(super) fn gudang(&self) -> Gudang {
        match std::env::var("PITSTUDIO_CADANGAN_DIR") {
            Ok(d) if !d.is_empty() => Gudang::baru(d),
            _ => Gudang::baru(std::env::current_exe().map(|e| cp::folder_bawaan(&e)).unwrap_or_else(|_| "PitStudio_cadangan".into())),
        }
    }

    /// `bkKosong`: belum ada topografi, pit final, bentuk awal, atau pit yang diedit.
    pub(super) fn pit_kosong(&self) -> bool {
        let ada_string = self.lapisan.iter().any(|l| l.jenis != impor::Jenis::Bm);
        let ada_dok = self.pit.as_ref().is_some_and(|p| ["base", "fin", "edit"].iter().any(|k| p.get(*k).is_some_and(|v| !v.is_null())));
        !ada_string && !ada_dok
    }

    /// Cadangkan keadaan sekarang (`bkAuto`). `None` = project kosong; `Some(false)` = tidak berubah sejak cadangan terakhir.
    pub(super) fn cadangkan(&mut self, sebab: &str) -> Option<bool> {
        if self.pit_kosong() {
            return None;
        }
        let mut pj = self.susun_pit();
        self.or_simpan(&mut pj);
        if let Some(q) = self.psh_simpan() {
            pj["pshell"] = q;
        }
        let teks = ps_core::proyek_pit::teks(&ps_core::proyek_pit::untuk_simpan(&pj));
        match self.gudang().taruh(&teks, sebab, cp::sekarang_ms()) {
            Ok(b) => Some(b),
            Err(e) => {
                eprintln!("[Pit Studio] cadangan {sebab} gagal: {e}");
                Some(false)
            }
        }
    }

    /// Cadangan otomatis tiap 3 menit (dipanggil tiap frame; hanya bekerja bila selang sudah lewat).
    pub(super) fn cadangan_otomatis(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.cad.t_cek == 0.0 {
            self.cad.t_cek = now;
        }
        if now - self.cad.t_cek >= cp::SELANG_MS as f64 / 1000.0 {
            self.cad.t_cek = now;
            self.cadangkan("otomatis");
        }
    }

    pub(super) fn jendela_cadangan(&mut self, ctx: &egui::Context) {
        if !self.cad.buka {
            return;
        }
        let mut buka = true;
        let mut pulih: Option<cp::Entri> = None;
        let mut unduh: Option<cp::Entri> = None;
        let mut sekarang = false;
        let daftar = self.gudang().semua();
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(260.0, 140.0) } else { self.rect_3d.left_top() + Vec2::new(8.0, 72.0) };
        egui::Window::new(t("Cadangan otomatis"))
            .id(egui::Id::unique("cadangan"))
            .title_bar(false)
            .default_pos(pos)
            .default_width(520.0)
            .resizable(false)
            .frame(Frame::window(&ctx.global_style()).inner_margin(0).fill(panel()))
            .show(ctx, |ui| {
                Frame::new().fill(navy()).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("File › ")).color(menu_tx()));
                        ui.label(tebal(t("Cadangan otomatis")).color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new(RichText::new("×").color(Color32::WHITE)).frame(false)).clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                Frame::new().inner_margin(Margin::same(8)).show(ui, |ui| {
                    ui.label(
                        RichText::new(tr!(
                            "{} cadangan terakhir project, dibuat saat Simpan, sebelum membuka project lain, dan otomatis tiap {} menit bila project berubah. Tersimpan di folder {} di samping PitStudio.exe (bukan di berkas project).",
                            cp::JUMLAH,
                            cp::SELANG_MS / 60_000,
                            self.gudang().dir.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
                        ))
                        .small()
                        .color(redup()),
                    );
                    ui.add_space(6.0);
                    if !self.cad.pesan.is_empty() {
                        ui.label(RichText::new(&self.cad.pesan).small());
                    }
                    if daftar.is_empty() {
                        ui.label(RichText::new(t("Belum ada cadangan.")).small().color(redup()));
                    } else {
                        egui::Grid::new("cad_tb").num_columns(5).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
                            for h in [t("Waktu"), t("Project"), t("Sebab"), t("Ukuran"), ""] {
                                ui.label(tebal(h).small());
                            }
                            ui.end_row();
                            for e in &daftar {
                                ui.label(umur(e.t));
                                ui.label(&e.nama);
                                ui.label(&e.sebab);
                                ui.label(format!("{} KB", angka(e.ukuran as f64 / 1024.0, 0)));
                                ui.horizontal(|ui| {
                                    if ui.button(t("Pulihkan")).clicked() {
                                        pulih = Some(e.clone());
                                    }
                                    if ui.button("⇩").on_hover_text(t("Simpan sebagai .pit.json")).clicked() {
                                        unduh = Some(e.clone());
                                    }
                                });
                                ui.end_row();
                            }
                        });
                    }
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(t("Cadangkan sekarang")).on_hover_text(t("Buat cadangan keadaan sekarang")).clicked() {
                            sekarang = true;
                        }
                    });
                });
            });
        self.cad.buka = buka;
        if sekarang {
            self.cad.pesan = match self.cadangkan("manual") {
                None => t("Project masih kosong.").into(),
                Some(false) => t("Tidak ada perubahan sejak cadangan terakhir.").into(),
                Some(true) => t("Cadangan dibuat.").into(),
            };
        }
        if let Some(e) = unduh {
            let nm: String = e.nama.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
            if let Some(p) = rfd::FileDialog::new()
                .add_filter(t("Project Pit Studio (.pit.json)"), &["json"])
                .set_file_name(format!("{nm}_cadangan_{}.pit.json", e.t / 1000))
                .save_file()
                && let Err(err) = std::fs::copy(&e.path, &p)
            {
                laporkan_galat(t("Simpan cadangan gagal"), &err.to_string());
            }
        }
        if let Some(e) = pulih {
            let ok = self.pit_kosong()
                || rfd::MessageDialog::new()
                    .set_level(rfd::MessageLevel::Warning)
                    .set_title("Pit Studio")
                    .set_description(tr!("Pulihkan cadangan {}?\\nKeadaan sekarang dicadangkan dulu.", umur(e.t)))
                    .set_buttons(rfd::MessageButtons::OkCancel)
                    .show()
                    == rfd::MessageDialogResult::Ok;
            if ok {
                // buka_pit mencadangkan keadaan sekarang dulu ("sebelum membuka …"), lalu membuka salinannya
                let tmp = std::env::temp_dir().join(format!("pitstudio_pulih_{}.pit.json", e.t));
                if std::fs::copy(&e.path, &tmp).is_ok() {
                    self.buka_pit(Some(tmp.clone()));
                    let _ = std::fs::remove_file(tmp);
                }
            }
        }
    }
}
