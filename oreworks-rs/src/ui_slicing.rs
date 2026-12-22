//! Jendela **Slicing 2D / 3D** (HTML `#slw`, tombol toolbar ✂ Slicing): parameter sayatan aktif, alat
//! "✎ Tarik garis sayatan" di 3D (tekan-tarik-lepas = penampang vertikal, klik = penampang Level di RL titik),
//! **Potong 3D** (hanya slab sayatan yang tampil — bidang potong di shader), bidang sayatan & semua penampang
//! tersimpan di 3D.

use crate::tema;
use crate::{fmt_angka, App, TabVp};
use eframe::egui::{self, Color32, Pos2, RichText};
use oreworks::penampang::{arah_nama, Mode};

#[derive(Default)]
pub struct StateSlicing {
    pub buka: bool,
    /// Potong 3D: hanya slab sayatan yang tampil
    pub potong: bool,
    /// tampilkan semua penampang tersimpan di 3D
    pub semua: bool,
    /// alat tarik garis sayatan aktif
    pub tarik: bool,
    awal: Option<([f64; 3], Pos2)>,
    /// mulai dari tombol Studio "✎ Sayatan": kembali ke Studio sesudah garis selesai / batal
    pub dari_studio: Option<(oreworks::kamera::Kamera, bool)>,
    pub pesan: String,
}

impl App {
    /// bidang potong yang berlaku untuk render 3D saat ini
    pub(crate) fn sl_klip(&self) -> Vec<[f32; 4]> {
        match (&self.proj, self.sl.potong) {
            (Some(p), true) => self.pn.q.klip(p.origin),
            _ => Vec::new(),
        }
    }

    pub(crate) fn slc_buka(&mut self) {
        self.sl.buka = true;
        if !self.pn.siap {
            self.pn.siap = true;
            self.pusat_dari_tampilan();
        }
    }

    pub(crate) fn jendela_slicing(&mut self, ctx: &egui::Context) {
        if !self.sl.buka || self.proj.is_none() {
            if self.sl.tarik {
                self.sl.tarik = false;
            }
            return;
        }
        let mut buka = true;
        let mut ke_2d = false;
        let q0 = self.pn.q.clone();
        let (potong0, semua0, di3d0) = (self.sl.potong, self.sl.semua, self.pn.di_3d);
        egui::Window::new("Slicing 2D / 3D").open(&mut buka).resizable(false).default_width(330.0).default_pos([ctx.content_rect().right() - 680.0, 110.0]).show(ctx, |ui| {
            let q = &mut self.pn.q;
            egui::Grid::new("sl-g").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                ui.label("Arah");
                egui::ComboBox::from_id_salt("sl-m").width(170.0).selected_text(if q.m == Mode::Vertikal { "Vertikal (penampang)" } else { "Horizontal (level RL)" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut q.m, Mode::Vertikal, "Vertikal (penampang)");
                    ui.selectable_value(&mut q.m, Mode::Level, "Horizontal (level RL)");
                });
                ui.end_row();
                let dv = |ui: &mut egui::Ui, v: &mut f64, kec: f64, s: &str| {
                    ui.add(egui::DragValue::new(v).speed(kec).max_decimals(2).suffix(s));
                };
                if q.m == Mode::Vertikal {
                    ui.label("Azimut garis");
                    ui.horizontal(|ui| {
                        dv(ui, &mut q.azd, 0.5, "°");
                        ui.label(RichText::new(arah_nama(q.azd)).small().color(tema::redup()));
                    });
                    ui.end_row();
                    ui.label("Pusat E / N");
                    ui.horizontal(|ui| {
                        dv(ui, &mut q.e, 1.0, "");
                        dv(ui, &mut q.n, 1.0, "");
                    });
                    ui.end_row();
                    ui.label("Geser");
                    dv(ui, &mut q.off, 1.0, " m");
                    ui.end_row();
                    ui.label("Panjang garis");
                    ui.horizontal(|ui| {
                        dv(ui, &mut q.len, 5.0, " m");
                        ui.label(RichText::new("(0 = tanpa batas)").small().color(tema::redup()));
                    });
                    q.len = q.len.max(0.0);
                    ui.end_row();
                } else {
                    ui.label("RL");
                    dv(ui, &mut q.rl, 1.0, "");
                    ui.end_row();
                }
                ui.label("Tebal ±");
                ui.horizontal(|ui| {
                    dv(ui, &mut q.t, 0.5, " m");
                    ui.label("· langkah");
                    dv(ui, &mut q.st, 1.0, " m");
                });
                q.t = q.t.max(0.05);
                q.st = q.st.max(0.5);
                ui.end_row();
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let t = if self.sl.tarik { "✎ Menarik… (Esc = batal)" } else { "✎ Tarik garis sayatan" };
                if ui.selectable_label(self.sl.tarik, t).on_hover_text("Tekan, tarik dan lepas di tampilan 3D untuk membuat garis sayatan; klik saja = penampang Level di RL titik itu").clicked() {
                    self.sl.tarik = !self.sl.tarik;
                    self.sl.awal = None;
                    self.sl.pesan = if self.sl.tarik { "Tekan di titik awal, TARIK ke titik akhir, lalu lepas (Esc = batal). Putar 3D dinonaktifkan selama menggambar. Tips: pakai tampilan Plan.".into() } else { String::new() };
                }
                if ui.button("◀ Mundur").clicked() {
                    self.pn.q.langkah(-1.0);
                }
                if ui.button("Maju ▶").clicked() {
                    self.pn.q.langkah(1.0);
                }
                if ui.button("Pusat dari tampilan").on_hover_text("Pusat sayatan = titik tengah tampilan 3D saat ini").clicked() {
                    self.pusat_dari_tampilan();
                }
            });
            if !self.sl.pesan.is_empty() {
                ui.label(RichText::new(&self.sl.pesan).small().color(tema::redup()));
            }
            ui.checkbox(&mut self.sl.potong, "Potong 3D: hanya slab sayatan yang tampil");
            ui.checkbox(&mut self.pn.di_3d, "Tampilkan bidang sayatan di 3D (label, slab)");
            ui.checkbox(&mut self.sl.semua, "Tampilkan semua penampang tersimpan di 3D").on_hover_text(format!("{} penampang tersimpan", self.pn.simpanan.len()));
            ui.label(RichText::new(self.pn.q.judul()).strong());
            ke_2d = ui.button("Buka penampang 2D").on_hover_text("Tab Penampang: lubang, permukaan, wireframe & struktur yang terpotong slab").clicked();
        });
        if self.pn.q != q0 || self.sl.potong != potong0 || self.sl.semua != semua0 || self.pn.di_3d != di3d0 {
            self.kotor = true;
        }
        if ke_2d {
            self.tab_vp = TabVp::Penampang;
        }
        if !buka {
            self.sl.buka = false;
            self.sl.tarik = false;
            self.sl.awal = None;
            self.kotor = true;
        }
    }

    /// tombol Studio "✎ Sayatan" (HTML `SY`): pindah ke 3D pandangan plan, alat tarik aktif; selesai → kembali ke Studio
    pub(crate) fn slc_dari_studio(&mut self) {
        self.sl.dari_studio = Some((self.kam, self.sl.buka));
        self.tab_vp = TabVp::Tiga;
        self.pandang("plan");
        self.slc_buka();
        self.sl.tarik = true;
        self.sl.awal = None;
        self.sl.pesan = "Tarik garis sayatan di 3D: tekan, tarik, lepas = penampang vertikal · klik saja = penampang Level · Esc = batal.".into();
    }

    /// alat tarik berakhir (selesai atau batal): kembali ke Studio bila dimulai dari sana
    fn sl_akhir(&mut self) {
        self.sl.tarik = false;
        self.sl.awal = None;
        if let Some((k, buka)) = self.sl.dari_studio.take() {
            self.kam = k;
            self.sl.buka = buka;
            self.tab_vp = TabVp::Studio;
            self.pn.v = None;
            self.kotor = true;
        }
    }

    /// input alat tarik garis sayatan di viewport 3D
    pub(crate) fn sl_tarik_input(&mut self, ui: &egui::Ui, rect: egui::Rect, jangkau: f32, painter: &egui::Painter) {
        let (tekan, lepas, pos, esc) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released(), i.pointer.interact_pos(), i.key_pressed(egui::Key::Escape)));
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        if esc {
            self.sl_akhir();
            self.sl.pesan = "Dibatalkan.".into();
            return;
        }
        if tekan {
            if let Some(p) = pos.filter(|p| rect.contains(*p) && ui.ctx().layer_id_at(*p) == Some(ui.layer_id())) {
                self.sl.awal = self.st_pick(p, rect, jangkau).map(|w| (w, p));
            }
        }
        let oranye = Color32::from_rgb(0xef, 0x6c, 0x00);
        let Some((a, sa)) = self.sl.awal else { return };
        let Some(p) = pos else { return };
        painter.circle_filled(sa, 4.0, oranye);
        painter.line_segment([sa, p], egui::Stroke::new(2.5, oranye));
        let b = self.st_pick(p, rect, jangkau);
        if let Some(b) = b {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let az = dx.atan2(dy).to_degrees().rem_euclid(360.0);
            self.sl.pesan = format!("Panjang {} m · azimut {}° ({}). Lepas untuk selesai.", fmt_angka(dx.hypot(dy), 1), fmt_angka(az, 1), arah_nama(az));
        }
        if !lepas {
            return;
        }
        self.sl.awal = None;
        if (p - sa).length() <= 4.0 {
            // klik tanpa tarik = penampang Level di RL titik yang diklik
            match self.titik_drape(p, rect, jangkau) {
                Some(w) => {
                    self.pn.q.m = Mode::Level;
                    self.pn.q.rl = (w[2] * 100.0).round() / 100.0;
                    self.sl_akhir();
                    self.sl.pesan = format!("Penampang Level RL {}.", fmt_angka(w[2], 1));
                    self.kotor = true;
                }
                None => self.sl.pesan = "Klik di permukaan untuk penampang Level, atau tarik garis untuk penampang vertikal.".into(),
            }
            return;
        }
        let Some(b) = b else { return };
        if self.pn.q.dari_tarik([a[0], a[1]], [b[0], b[1]]) {
            let q = &self.pn.q;
            self.sl.pesan = format!("Garis {} m, azimut {}° ({}).", fmt_angka(q.len, 1), fmt_angka(q.azd, 1), arah_nama(q.azd));
            self.sl_akhir();
            self.pn.di_3d = true;
            self.pn.v = None;
            self.kotor = true;
        } else {
            self.sl.pesan = "Garis terlalu pendek. Tekan di titik awal, tarik, lalu lepas di titik akhir.".into();
        }
    }

    /// semua penampang tersimpan di 3D (selain yang aktif)
    pub(crate) fn sl_semua_3d(&self, p: &egui::Painter, rect: egui::Rect, jangkau: f32) {
        if !self.sl.semua {
            return;
        }
        for q in self.pn.simpanan.iter().filter(|q| q.nm != self.pn.q.nm) {
            self.bidang_q_3d(p, rect, jangkau, q, Color32::from_rgb(0x45, 0x6b, 0x9a), 14);
        }
    }
}
