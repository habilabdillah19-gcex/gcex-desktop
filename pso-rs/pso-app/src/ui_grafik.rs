//! Grafik shell (bar ore/waste + nilai) dan tornado sensitivitas NPV.
use crate::ui_prop::SENS_LABEL;
use crate::*;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use pso_core::npv::SENS_D;
use pso_core::sesi::fmt_id;

pub const WARNA_SENS: [(&str, u32); 5] = [("harga", 0xE3B505), ("proses", 0x4F8FE0), ("tambang", 0xE0604F), ("diskon", 0x9C6ADE), ("kapasitas", 0x3FB37F)];

impl App {
    pub fn grafik_shell(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let k = self.kv();
        ui.painter().rect_filled(rect, 0.0, k.latar);
        let Some(h) = self.s.hasil.clone() else { ui.painter().text(rect.center(), Align2::CENTER_CENTER, self.t("Belum ada hasil. Jalankan optimasi (F5)."), FontId::proportional(14.0), k.teks2); return };
        let p = ui.painter().with_clip_rect(rect);
        let n = h.k.shell.len();
        if n == 0 { return; }
        let area = Rect::from_min_max(rect.min + Vec2::new(70.0, 36.0), rect.max - Vec2::new(70.0, 46.0));
        let maks_t = h.k.shell.iter().map(|s| s.st.tot).fold(0.0, f64::max).max(1.0);
        let (mut vlo, mut vhi) = (0.0f64, 1.0f64);
        for s in &h.k.shell { vlo = vlo.min(s.st.nilai_dasar); vhi = vhi.max(s.st.nilai_dasar); }
        let bw = area.width() / n as f32;
        p.text(rect.left_top() + Vec2::new(10.0, 8.0), Align2::LEFT_TOP, format!("{} — {} (kt)  ·  {} ({})", self.t("Shell"), self.t("Ore / Waste"), self.t("Nilai"), self.dwi("juta USD", "million USD")), FontId::proportional(12.0), k.g_teks);
        p.hline(area.x_range(), area.bottom(), Stroke::new(1.0, k.garis_p));
        let mut klik = None;
        for (i, s) in h.k.shell.iter().enumerate() {
            let x0 = area.left() + i as f32 * bw;
            let r = Rect::from_min_max(Pos2::new(x0 + bw * 0.15, area.top()), Pos2::new(x0 + bw * 0.85, area.bottom()));
            let ht = (s.st.tot / maks_t) as f32 * area.height();
            let ho = (s.st.ore / maks_t) as f32 * area.height();
            let sel = i as i64 == self.s.shell_pilih;
            p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), area.bottom() - ht), Pos2::new(r.right(), area.bottom() - ho)), 0.0, k.g_waste);
            p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), area.bottom() - ho), Pos2::new(r.right(), area.bottom())), 0.0, k.g_ore);
            if sel { p.rect_stroke(Rect::from_min_max(Pos2::new(r.left(), area.bottom() - ht), r.right_bottom()), 0.0, Stroke::new(2.0, k.g_pilih), egui::StrokeKind::Outside); }
            let yn = area.bottom() - ((s.st.nilai_dasar - vlo) / (vhi - vlo).max(1.0)) as f32 * area.height();
            p.circle_filled(Pos2::new(r.center().x, yn), 4.0, k.g_nilai);
            p.text(Pos2::new(r.center().x, area.bottom() + 6.0), Align2::CENTER_TOP, self.t(&s.label), FontId::proportional(11.0), if sel { k.g_pilih } else { k.g_teks });
            p.text(Pos2::new(r.center().x, area.bottom() + 20.0), Align2::CENTER_TOP, fmt_id(s.st.nilai_dasar / 1e6, 1), FontId::proportional(10.0), k.g_nilai);
            let rr = Rect::from_min_max(Pos2::new(x0, area.top()), Pos2::new(x0 + bw, rect.bottom()));
            let rsp = ui.interact(rr, egui::Id::unique(("gs", i)), Sense::click());
            if rsp.clicked() { klik = Some(i); }
            rsp.on_hover_text(format!("{}\nTotal {} kt · Ore {} kt\nSR {} · {} {}", self.t(&s.label), fmt_id(s.st.tot / 1e3, 0), fmt_id(s.st.ore / 1e3, 1), fmt_id(s.st.sr, 2), fmt_id(s.st.nilai_dasar / 1e6, 2), self.dwi("juta USD", "million USD")));
        }
        p.text(rect.left_bottom() + Vec2::new(10.0, -8.0), Align2::LEFT_BOTTOM, format!("■ {}   ■ {}   ● {}", self.t("Ore"), self.t("Waste"), self.t("Nilai dasar")), FontId::proportional(11.0), k.g_teks);
        if let Some(i) = klik { self.pilih_shell(i); }
    }

    pub fn grafik_sens(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let k = self.kv();
        ui.painter().rect_filled(rect, 0.0, k.latar);
        let Some(sn) = self.s.sensitivitas() else { ui.painter().text(rect.center(), Align2::CENTER_CENTER, self.t("Sensitivitas NPV butuh hasil optimasi."), FontId::proportional(14.0), k.teks2); return };
        let p = ui.painter().with_clip_rect(rect);
        let j0 = SENS_D.iter().position(|d| *d == -0.2).unwrap();
        let j1 = SENS_D.iter().position(|d| *d == 0.2).unwrap();
        let mut baris: Vec<(&str, f64, f64)> = sn.garis.iter().map(|(id, v)| (*id, v[j0], v[j1])).collect();
        baris.sort_by(|a, b| (b.2 - b.1).abs().partial_cmp(&(a.2 - a.1).abs()).unwrap_or(std::cmp::Ordering::Equal));
        let area = Rect::from_min_max(rect.min + Vec2::new(210.0, 50.0), rect.max - Vec2::new(40.0, 40.0));
        let (mut lo, mut hi) = (sn.dasar, sn.dasar);
        for (_, a, b) in &baris { lo = lo.min(*a).min(*b); hi = hi.max(*a).max(*b); }
        let pad = (hi - lo).max(1.0) * 0.08; lo -= pad; hi += pad;
        let xp = |v: f64| area.left() + ((v - lo) / (hi - lo)) as f32 * area.width();
        let lab = self.s.hasil.as_ref().and_then(|h| h.k.shell.get(sn.shell)).map(|s| s.label.clone()).unwrap_or_default();
        p.text(rect.left_top() + Vec2::new(10.0, 8.0), Align2::LEFT_TOP, format!("{} — {} · {} ({})", self.t("Sensitivitas NPV"), self.t(&lab), self.dwi(if sn.terbaik { "kasus terbaik" } else { "kasus terburuk" }, if sn.terbaik { "best case" } else { "worst case" }), self.dwi("juta USD", "million USD")), FontId::proportional(12.0), k.g_teks);
        let bh = (area.height() / baris.len().max(1) as f32).min(48.0);
        for (i, (id, a, b)) in baris.iter().enumerate() {
            let y = area.top() + i as f32 * bh;
            let col = WARNA_SENS.iter().find(|x| x.0 == *id).map_or(k.g_ore, |x| crate::tema::rgb(x.1));
            let nm = SENS_LABEL.iter().find(|x| x.0 == *id).map_or("", |x| x.1);
            p.text(Pos2::new(area.left() - 8.0, y + bh / 2.0), Align2::RIGHT_CENTER, self.t(nm), FontId::proportional(12.0), k.g_teks);
            let r = Rect::from_min_max(Pos2::new(xp(a.min(*b)), y + bh * 0.2), Pos2::new(xp(a.max(*b)), y + bh * 0.8));
            p.rect_filled(r, 2.0, col);
            p.text(Pos2::new(r.left() - 4.0, y + bh / 2.0), Align2::RIGHT_CENTER, fmt_id(a.min(*b) / 1e6, 1), FontId::proportional(10.0), k.g_teks);
            p.text(Pos2::new(r.right() + 4.0, y + bh / 2.0), Align2::LEFT_CENTER, fmt_id(a.max(*b) / 1e6, 1), FontId::proportional(10.0), k.g_teks);
        }
        let x0 = xp(sn.dasar);
        p.line_segment([Pos2::new(x0, area.top() - 6.0), Pos2::new(x0, area.bottom())], Stroke::new(1.5, k.g_pilih));
        p.text(Pos2::new(x0, area.top() - 8.0), Align2::CENTER_BOTTOM, format!("{} {}", self.t("Dasar"), fmt_id(sn.dasar / 1e6, 1)), FontId::proportional(11.0), k.g_pilih);
        let _ = Color32::WHITE;
    }
}
