//! Gerbang aplikasi, sama dengan versi Electron: syarat penggunaan disetujui sekali per versi, lalu lisensi GC-Ex terikat
//! komputer. Kedua berkasnya dipakai bersama GC-Ex Block Model yang terpasang.
use crate::bahasa::tr;
use crate::{App, tema};
use bm_core::lisensi::{self, Hasil, KODE_APP, Penyimpan};
use bm_core::waktu;
use eframe::egui::{self, RichText};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gerbang {
    Buka,
    Syarat,
    Aktivasi,
}

pub struct Lisensi {
    pub p: Penyimpan,
    pub appdata: PathBuf,
    pub teks: String,
    /// (pesan, baik)
    pub pesan: Option<(String, bool)>,
}

pub const SYARAT: &str = include_str!("../../../legal-gcex/SYARAT_PENGGUNAAN.txt");

impl App {
    pub fn hitung_gerbang(&mut self) {
        let Some(l) = &mut self.lisensi else {
            self.gerbang = Gerbang::Buka;
            return;
        };
        if !lisensi::syarat_disetujui(&l.appdata) {
            self.gerbang = Gerbang::Syarat;
            return;
        }
        let r = l.p.periksa(KODE_APP);
        self.gerbang = if r.ok { Gerbang::Buka } else { Gerbang::Aktivasi };
        if !r.ok && !r.tidak_ada {
            l.pesan = Some((r.alasan.clone(), false));
        }
        if let Some(d) = r.sisa_hari.filter(|d| r.ok && *d <= 14) {
            let e = r.info.map(|i| i.e).unwrap_or_default();
            self.kabar(format!("Lisensi GC-Ex berakhir dalam {d} hari ({e}). Minta kunci perpanjangan ke penerbit GC-Ex (menu Bantuan > Lisensi GC-Ex)."), true);
        }
    }

    pub fn ui_gerbang(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().frame(egui::Frame::new().fill(tema::latar_3d()).inner_margin(24)).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                egui::Frame::new().fill(tema::panel()).stroke(egui::Stroke::new(1.0, tema::garis())).inner_margin(18).corner_radius(8).show(ui, |ui| {
                    ui.set_max_width(660.0);
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| match self.gerbang {
                        Gerbang::Syarat => self.ui_syarat(ui),
                        Gerbang::Aktivasi => self.ui_aktivasi(ui),
                        Gerbang::Buka => {}
                    });
                });
            });
        });
    }

    fn ui_syarat(&mut self, ui: &mut egui::Ui) {
        ui.label(tema::tebal("Syarat Penggunaan & Penafian GC-Ex").size(17.0).color(tema::pri()));
        ui.add_space(6.0);
        egui::ScrollArea::vertical().max_height((ui.available_height() - 60.0).max(120.0)).show(ui, |ui| ui.label(RichText::new(SYARAT).monospace()));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(tema::tebal("Setuju")).clicked() {
                let r = self.lisensi.as_ref().map(|l| lisensi::setujui_syarat(&l.appdata, &waktu::iso(waktu::sekarang())));
                self.hitung_gerbang();
                if let Some(Err(e)) = r {
                    // tidak bisa dicatat: jangan mengunci pengguna di layar ini, tanyakan lagi lain kali
                    self.gerbang = Gerbang::Aktivasi;
                    self.kabar(format!("Persetujuan tidak bisa dicatat ({e}); akan ditanyakan lagi lain kali."), true);
                    if self.lisensi.as_ref().is_some_and(|l| l.p.periksa(KODE_APP).ok) {
                        self.gerbang = Gerbang::Buka;
                    }
                }
            }
            if ui.button(tr("Tidak setuju (keluar)")).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }

    fn ui_aktivasi(&mut self, ui: &mut egui::Ui) {
        let batal = self.gerbang_batal;
        let Some(l) = &mut self.lisensi else { return };
        ui.label(tema::tebal("Aktivasi GC-Ex Block Model").size(17.0).color(tema::pri()));
        ui.label(tr("Kirim ID komputer ini ke penerbit GC-Ex, lalu tempel kunci lisensi yang Anda terima, atau buka file .gcexlic."));
        ui.add_space(8.0);
        ui.label(tema::tebal("ID komputer"));
        ui.horizontal(|ui| {
            ui.label(RichText::new(&l.p.mid).monospace().size(20.0).color(tema::pri()));
            if ui.button(tr("Salin")).clicked() {
                ui.ctx().copy_text(l.p.mid.clone());
                l.pesan = Some(("ID komputer disalin.".into(), true));
            }
        });
        ui.add_space(8.0);
        let lb = ui.label(tema::tebal("Kunci lisensi"));
        ui.add(egui::TextEdit::multiline(&mut l.teks).desired_rows(4).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text(tr("GCEX1.…"))).labelled_by(lb.id);
        let mut aktifkan = false;
        ui.horizontal(|ui| {
            if ui.add_enabled(!l.teks.trim().is_empty(), egui::Button::new(tema::tebal("Aktifkan"))).on_disabled_hover_text(tr("Tempel kunci lisensi dulu")).clicked() {
                aktifkan = true;
            }
            if ui.button(tr("Buka file lisensi…")).clicked()
                && let Some(f) = rfd::FileDialog::new().set_title(tr("Buka file lisensi GC-Ex")).add_filter("Lisensi GC-Ex", &["gcexlic", "txt"]).pick_file()
            {
                match std::fs::read_to_string(&f) {
                    Ok(t) => {
                        l.teks = t.trim().to_string();
                        aktifkan = true;
                    }
                    Err(e) => l.pesan = Some((format!("File tidak terbaca: {e}"), false)),
                }
            }
            if batal && ui.button(tr("Batal")).clicked() {
                self.gerbang = Gerbang::Buka;
            }
            if ui.button(tr("Keluar")).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        if aktifkan {
            let r = l.p.aktifkan(&l.teks, KODE_APP);
            if r.ok {
                l.pesan = None;
                l.teks.clear();
                self.gerbang = Gerbang::Buka;
                self.kabar("Lisensi GC-Ex aktif.", false);
                return;
            }
            l.pesan = Some((r.alasan, false));
        }
        if let Some((m, baik)) = &l.pesan {
            ui.colored_label(if *baik { tema::oke() } else { tema::awas() }, m);
        }
        ui.label(RichText::new(tr(format!("Berkas lisensi: {}", l.p.berkas.display()))).small().color(tema::redup()));
    }

    /// Isi jendela Bantuan > Lisensi GC-Ex. `true` = tutup jendelanya.
    pub fn ui_info_lisensi(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(l) = &self.lisensi else {
            ui.label(tr("Lisensi tidak diperiksa pada sesi ini."));
            return false;
        };
        let r: Hasil = l.p.periksa(KODE_APP);
        let r_ok = r.ok;
        let mut baris = vec![("ID komputer", l.p.mid.clone()), ("Status", if r.ok { "aktif".into() } else { r.alasan })];
        if let Some(i) = r.info {
            baris.push(("Dilisensikan kepada", if i.o.is_empty() { i.n } else { format!("{} ({})", i.n, i.o) }));
            baris.push(("Berlaku sampai", if i.e.is_empty() { "tanpa batas waktu".into() } else { i.e }));
            baris.push(("ID lisensi", i.id));
        }
        egui::Grid::new("info_lis").num_columns(2).show(ui, |ui| {
            for (k, v) in baris {
                ui.label(k);
                ui.label(v);
                ui.end_row();
            }
        });
        let ganti = ui.button(tr("Ganti kunci…")).clicked();
        if ganti {
            self.gerbang_batal = r_ok;
            self.gerbang = Gerbang::Aktivasi;
        }
        ganti
    }
}
