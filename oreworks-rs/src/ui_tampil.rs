//! UI/UX 0.38 (HTML): skala tampilan 80–150 % (Ctrl + / − / 0, menu Tampilan), Maksimalkan viewport
//! (Ctrl+Shift+F: sembunyikan panel kiri & kanan), Mode presentasi (Ctrl+Shift+P: hanya viewport, layar penuh,
//! Esc keluar; label "Mode presentasi" meredup sesudah 2,5 detik tanpa gerakan tetikus).

use crate::{tema, App};
use eframe::egui::{self, Color32, RichText};

#[derive(Default)]
pub struct StateUx {
    /// panel sebelum dimaksimalkan (kiri, kanan)
    pub maks: Option<(bool, bool)>,
    pub pres: bool,
    gerak: f64,
}

impl App {
    pub(crate) fn skala_set(&mut self, ctx: &egui::Context, k: f32) {
        let k = k.clamp(0.8, 1.5);
        ctx.set_zoom_factor(k);
        self.pref.skala = k;
        self.pref.simpan();
        self.pesan = format!("Skala tampilan {} %", (k * 100.0).round());
    }

    pub(crate) fn maks_set(&mut self, on: Option<bool>) {
        let on = on.unwrap_or(self.ux.maks.is_none());
        match (on, self.ux.maks) {
            (true, None) => {
                self.ux.maks = Some((self.panel_kiri, self.panel_kanan));
                self.panel_kiri = false;
                self.panel_kanan = false;
            }
            (false, Some((a, b))) => {
                self.ux.maks = None;
                self.panel_kiri = a;
                self.panel_kanan = b;
            }
            _ => {}
        }
    }

    pub(crate) fn pres_set(&mut self, ctx: &egui::Context, on: Option<bool>) {
        let on = on.unwrap_or(!self.ux.pres);
        if on == self.ux.pres {
            return;
        }
        self.ux.pres = on;
        self.ux.gerak = ctx.input(|i| i.time);
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
        self.pesan = if on { "Mode presentasi — Esc untuk keluar".into() } else { "Mode presentasi selesai".into() };
    }

    /// pintasan UI/UX (dipanggil tiap bingkai sebelum panel)
    pub(crate) fn ux_pintasan(&mut self, ctx: &egui::Context) {
        let teks = ctx.egui_wants_keyboard_input();
        if self.ux.pres && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.pres_set(ctx, Some(false));
            return;
        }
        if teks {
            return;
        }
        let cs = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        if ctx.input_mut(|i| i.consume_key(cs, egui::Key::P)) {
            self.pres_set(ctx, None);
        }
        if ctx.input_mut(|i| i.consume_key(cs, egui::Key::F)) {
            self.maks_set(None);
        }
        let k = self.pref.skala;
        let arah = ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Plus) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Equals) {
                Some(1)
            } else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Minus) {
                Some(-1)
            } else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Num0) {
                Some(0)
            } else {
                None
            }
        });
        if let Some(a) = arah {
            self.skala_set(ctx, crate::pref::skala_langkah(k, a));
        }
    }

    /// label "Mode presentasi · Keluar (Esc)" di pojok kanan atas, meredup sesudah 2,5 detik diam
    pub(crate) fn pres_label(&mut self, ctx: &egui::Context) {
        if !self.ux.pres {
            return;
        }
        let t = ctx.input(|i| i.time);
        if ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
            self.ux.gerak = t;
        }
        let diam = t - self.ux.gerak;
        let a = if diam < 2.5 { 0.92 } else { (0.92 - (diam - 2.5) as f32 / 0.4).max(0.0) };
        if a > 0.0 {
            ctx.request_repaint();
        }
        let r = ctx.content_rect();
        egui::Area::new(egui::Id::unique("ow-pres-x")).fixed_pos(egui::pos2(r.right() - 230.0, r.top() + 10.0)).order(egui::Order::Foreground).show(ctx, |ui| {
            ui.set_opacity(a.max(0.05));
            egui::Frame::new().fill(tema::gelap()).corner_radius(4.0).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Mode presentasi").color(Color32::WHITE));
                    if ui.add(egui::Button::new(RichText::new("Keluar (Esc)").color(Color32::WHITE)).fill(Color32::TRANSPARENT).stroke(egui::Stroke::new(1.0, Color32::WHITE))).clicked() {
                        self.pres_set(ctx, Some(false));
                    }
                });
            });
        });
    }
}
