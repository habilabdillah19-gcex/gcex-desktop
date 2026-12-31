//! Tab Penampang / Peta level: kanvas 2D (port `scDraw`) + bilah parameter sayatan.

use crate::tema;
use crate::{fmt_angka, App, Kunci};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use oreworks::penampang::{arah_nama, grid_nice, kumpul, Kumpulan, Mode, Sayatan, Tampil};
use oreworks::warna::col_r;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Pandang2d {
    pub m: Mode,
    pub cx: f64,
    pub cy: f64,
    pub s: f64,
}

pub struct StatePenampang {
    pub q: Sayatan,
    pub v: Option<Pandang2d>,
    pub cache: Option<(u64, Arc<Kumpulan>)>,
    pub label: bool,
    /// tampilkan bidang sayatan di 3D
    pub di_3d: bool,
    pub simpanan: Vec<Sayatan>,
    pub siap: bool,
    /// tinggi bilah sayatan (1 atau 2 baris)
    t_bar: f32,
    /// titik kanvas tempat menu klik-kanan dibuka
    pub menu_di: Option<[f64; 2]>,
    /// log geologi & label kadar
    pub lg: crate::ui_log::StateLog,
    /// transformasi kanvas bingkai lalu (rect, VE, pandang) — kursor demo menghitung posisi layar titik kanvas
    pub xf: Option<(egui::Rect, f64, Pandang2d)>,
}

impl StatePenampang {
    pub fn baru(simpanan: Vec<Sayatan>) -> Self {
        StatePenampang { q: Sayatan::default(), v: None, cache: None, label: true, di_3d: true, simpanan, siap: false, t_bar: 30.0, menu_di: None, lg: Default::default(), xf: None }
    }
}

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn warna_seg(au: f64, gc: bool, (lo, hi): (f64, f64)) -> Color32 {
    if au >= lo {
        let c = col_r(au, lo, hi);
        Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8)
    } else if gc {
        Color32::from_rgb(0xb8, 0xb8, 0xb8)
    } else {
        Color32::from_rgb(0x33, 0x33, 0x33)
    }
}

/// nama penampang berikutnya yang belum dipakai (A, B, …)
fn nama_baru(dipakai: &[Sayatan]) -> String {
    for i in 0..26u8 {
        let c = ((b'A' + i) as char).to_string();
        if !dipakai.iter().any(|s| s.nm == c) {
            return c;
        }
    }
    format!("P{}", dipakai.len() + 1)
}

impl App {
    /// pusat sayatan = titik tengah tampilan 3D
    pub(crate) fn pusat_dari_tampilan(&mut self) {
        let Some(p) = &self.proj else { return };
        let o = p.origin;
        let t = self.kam.target;
        let q = &mut self.pn.q;
        q.e = (t.x as f64 + o[0]).round();
        q.n = (t.y as f64 + o[1]).round();
        q.rl = ((t.z as f64 + o[2]) / 5.0).round() * 5.0;
        q.off = 0.0;
        self.pn.v = None;
    }

    fn sig_penampang(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        format!("{:?}", self.pn.q).hash(&mut h);
        self.ue_sig().hash(&mut h);
        let mut on: Vec<(String, bool)> = self.on.iter().map(|(k, v)| (format!("{k:?}"), *v)).collect();
        on.sort();
        on.hash(&mut h);
        let mut l: Vec<(&str, bool)> = self.lapis.iter().map(|(k, v)| (*k, *v)).collect();
        l.sort();
        l.hash(&mut h);
        self.kp_on.hash(&mut h);
        if let Some(c) = &self.cache {
            c.tin.iter().map(|t| matches!(t.get(), Some(Ok(_)))).collect::<Vec<_>>().hash(&mut h);
        }
        h.finish()
    }

    pub(crate) fn kumpulan(&mut self) -> Option<Arc<Kumpulan>> {
        let _ = self.ue_peta();
        let p = self.proj.clone()?;
        let sig = self.sig_penampang();
        if let Some((s, k)) = &self.pn.cache {
            if *s == sig {
                return Some(k.clone());
            }
        }
        let cache = self.cache.clone()?;
        let (gc, pdh) = (self.lp("gc"), self.lp("pdh"));
        let ds_on: Vec<bool> = (0..p.dataset.len()).map(|i| self.tampil(Kunci::Dataset(i))).collect();
        let kp_on = self.kp_on.clone();
        let lubang = |di: usize, hi: usize| {
            let h = &p.dataset[di].lubang[hi];
            ds_on[di] && (if h.src == "EKS" { pdh } else { gc }) && p.lap.kampanye.tampil(h, &kp_on)
        };
        let tp = Tampil {
            lubang: &lubang,
            permukaan: (0..p.permukaan.len())
                .filter(|i| self.tampil(Kunci::Permukaan(*i)))
                .filter_map(|i| match cache.tin[i].get() {
                    Some(Ok(t)) => Some((i, t.clone())),
                    _ => None,
                })
                .collect(),
            wireframe: (0..p.wireframe.len()).filter(|i| self.tampil(Kunci::Wireframe(*i))).collect(),
            struktur: (0..p.lap.struktur.len()).filter(|i| self.tampil(Kunci::Struktur(*i))).collect(),
            ue: self.ue_tersimpan().map(|u| u.1),
        };
        let k = Arc::new(kumpul(&p, &self.pn.q, &tp));
        self.pn.cache = Some((sig, k.clone()));
        Some(k)
    }

    /// bilah parameter sayatan di atas kanvas 2D
    fn bilah_sayatan(&mut self, ui: &mut egui::Ui) {
        let q0 = self.pn.q.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(5.0, 4.0);
            ui.spacing_mut().interact_size.y = 20.0;
            let lbl = |ui: &mut egui::Ui, t: &str| {
                ui.label(RichText::new(t).size(12.0).color(tema::redup()));
            };
            let dv = |ui: &mut egui::Ui, v: &mut f64, kec: f64, satuan: &str| {
                ui.add(egui::DragValue::new(v).speed(kec).max_decimals(1).suffix(satuan));
            };
            let q = &mut self.pn.q;
            egui::ComboBox::from_id_salt("pn-mode")
                .width(118.0)
                .selected_text(if q.m == Mode::Vertikal { "Vertikal (penampang)" } else { "Horizontal (level RL)" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut q.m, Mode::Vertikal, "Vertikal (penampang)");
                    ui.selectable_value(&mut q.m, Mode::Level, "Horizontal (level RL)");
                });
            if q.m == Mode::Vertikal {
                lbl(ui, "Az");
                dv(ui, &mut q.azd, 0.5, "°");
                lbl(ui, "Pusat E");
                dv(ui, &mut q.e, 1.0, "");
                lbl(ui, "N");
                dv(ui, &mut q.n, 1.0, "");
                lbl(ui, "Geser");
                dv(ui, &mut q.off, 1.0, " m");
                lbl(ui, "Panjang");
                dv(ui, &mut q.len, 5.0, " m");
                q.len = q.len.max(0.0);
            } else {
                lbl(ui, "RL");
                dv(ui, &mut q.rl, 1.0, "");
            }
            lbl(ui, "Tebal ±");
            dv(ui, &mut q.t, 0.5, " m");
            q.t = q.t.max(0.05);
            lbl(ui, "Langkah");
            dv(ui, &mut q.st, 1.0, " m");
            q.st = q.st.max(0.5);
            if ui.small_button("Mundur").on_hover_text("Mundur satu langkah (PgUp)").clicked() {
                q.langkah(-1.0);
            }
            if ui.small_button("Maju").on_hover_text("Maju satu langkah (PgDn)").clicked() {
                q.langkah(1.0);
            }
            if ui.small_button("Pusat dari tampilan").on_hover_text("Pusat sayatan = titik tengah tampilan 3D").clicked() {
                self.pusat_dari_tampilan();
            }
            if ui.small_button("Pas").on_hover_text("Pas ke isi penampang (klik ganda di kanvas)").clicked() {
                self.pn.v = None;
            }
            ui.checkbox(&mut self.pn.label, RichText::new("ID lubang").size(12.0));
            ui.label(RichText::new("(?)").size(12.0).color(tema::redup())).on_hover_text("Seret = geser · roda = zoom · klik ganda = pas · PgUp/PgDn = langkah\nKlik-kanan / Ctrl+klik di Peta level = pusat penampang; di penampang = RL level");
            ui.checkbox(&mut self.pn.di_3d, RichText::new("Bidang di 3D").size(12.0)).on_hover_text("Tampilkan bidang sayatan di tampilan 3D");
            tema::pemisah_v(ui, tema::garis());
            let teks = if self.pn.q.nm.is_empty() { "Tersimpan…".to_string() } else { self.pn.q.nm.clone() };
            let mut pilih: Option<usize> = None;
            egui::ComboBox::from_id_salt("pn-simpan").width(90.0).selected_text(teks).show_ui(ui, |ui| {
                if self.pn.simpanan.is_empty() {
                    ui.label(RichText::new("belum ada penampang tersimpan").color(tema::redup()));
                }
                for (i, s) in self.pn.simpanan.iter().enumerate() {
                    let ket = if s.m == Mode::Vertikal { format!("{} · az {}°", s.nm, fmt_angka(s.azd, 1)) } else { format!("{} · RL {}", s.nm, fmt_angka(s.rl, 0)) };
                    if ui.selectable_label(false, ket).clicked() {
                        pilih = Some(i);
                    }
                }
            });
            if let Some(i) = pilih {
                let st = self.pn.q.st;
                self.pn.q = self.pn.simpanan[i].clone();
                self.pn.q.st = st;
                self.pn.v = None;
            }
            if ui.small_button("Simpan").on_hover_text("Simpan penampang aktif ke daftar project (ikut tersimpan ke .owproj saat Berkas → Simpan project)").clicked() {
                let mut s = self.pn.q.clone();
                match self.pn.simpanan.iter().position(|x| !s.nm.is_empty() && x.nm == s.nm) {
                    Some(i) => self.pn.simpanan[i] = s.clone(),
                    None => {
                        s.nm = nama_baru(&self.pn.simpanan);
                        self.pn.simpanan.push(s.clone());
                    }
                }
                self.pn.q.nm = s.nm;
            }
        });
        if self.pn.q.m != q0.m {
            self.pn.v = None;
        }
        if self.pn.q != q0 {
            if self.pn.q.m != q0.m || self.pn.q.azd != q0.azd || self.pn.q.e != q0.e || self.pn.q.n != q0.n || self.pn.q.off != q0.off || self.pn.q.rl != q0.rl {
                if !self.pn.simpanan.iter().any(|s| *s == self.pn.q) {
                    self.pn.q.nm.clear();
                }
            }
            self.kotor = true;
        }
    }

    /// Tab Penampang / Peta level (atau separuh kanan pada mode Belah)
    pub(crate) fn kanvas_penampang(&mut self, ui: &mut egui::Ui, rect: Rect) {
        if self.tab_vp != crate::TabVp::Studio && !self.dm.on && self.proj.as_deref().is_none_or(crate::ui_mulai::kosong) {
            return self.tab_tanpa_project(ui, rect, "Buka project untuk membuat penampang");
        }
        let sk = { let s = self.ue_skala(); (s.0, s.1) };
        // Studio: bilah sayatan / log / pemodelan diganti bilah Studio
        let studio = self.tab_vp == crate::TabVp::Studio;
        let (r_bar, rect) = if studio { (Rect::NOTHING, rect) } else { rect.split_top_bottom_at_y(rect.top() + self.pn.t_bar) };
        ui.painter().rect_filled(r_bar, 0.0, tema::panel());
        ui.painter().line_segment([r_bar.left_bottom(), r_bar.right_bottom()], Stroke::new(1.0, tema::garis()));
        if !self.pn.siap {
            self.pn.siap = true;
            self.pusat_dari_tampilan();
        }
        if !studio {
            // bilah melipat ke baris berikutnya bila tidak muat; tingginya dipakai di bingkai berikut
            let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(r_bar.shrink2(egui::vec2(8.0, 4.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            self.bilah_sayatan(&mut bar);
            let t = (bar.min_rect().height() + 8.0).max(30.0);
            if (t - self.pn.t_bar).abs() > 0.5 {
                self.pn.t_bar = t;
                ui.ctx().request_repaint();
            }
        }
        // bilah Log geologi (bila ada kolom geologi / assay pada dataset tampil)
        let rect = if !studio && self.ada_log() {
            let r_lg = Rect::from_min_size(rect.min, egui::vec2(rect.width(), 26.0));
            ui.painter().rect_filled(r_lg, 0.0, tema::panel());
            ui.painter().line_segment([r_lg.left_bottom(), r_lg.right_bottom()], Stroke::new(1.0, tema::garis()));
            let mut blg = ui.new_child(egui::UiBuilder::new().max_rect(r_lg.shrink2(egui::vec2(8.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            egui::ScrollArea::horizontal().id_salt("pn-lg").show(&mut blg, |ui| self.bilah_log(ui));
            Rect::from_min_max(Pos2::new(rect.left(), r_lg.bottom()), rect.max)
        } else {
            rect
        };
        // bilah pemodelan string (`msbar`)
        let rect = if studio {
            rect
        } else {
            let r_ms = Rect::from_min_size(rect.min, egui::vec2(rect.width(), 28.0));
            ui.painter().rect_filled(r_ms, 0.0, tema::panel());
            ui.painter().line_segment([r_ms.left_bottom(), r_ms.right_bottom()], Stroke::new(1.0, tema::garis()));
            let mut bms = ui.new_child(egui::UiBuilder::new().max_rect(r_ms.shrink2(egui::vec2(8.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            egui::ScrollArea::horizontal().id_salt("pn-ms").show(&mut bms, |ui| self.ms_bilah(ui));
            Rect::from_min_max(Pos2::new(rect.left(), r_ms.bottom()), rect.max)
        };

        let resp = ui.interact(rect, ui.scope_id().with("pn2d"), egui::Sense::click_and_drag());
        if (resp.hovered() || resp.has_focus()) && self.ms.drw.is_some() && ui.input(|i| i.key_pressed(egui::Key::PageUp) || i.key_pressed(egui::Key::PageDown)) {
            self.pesan = "Selesaikan atau batalkan string dulu (Enter / Esc).".into();
        } else if resp.hovered() || resp.has_focus() {
            let (atas, bawah) = ui.input(|i| (i.key_pressed(egui::Key::PageUp), i.key_pressed(egui::Key::PageDown)));
            if atas {
                self.pn.q.langkah(-1.0);
                self.ms.arah = -1.0;
            }
            if bawah {
                self.pn.q.langkah(1.0);
                self.ms.arah = 1.0;
            }
        }
        let Some(g) = self.kumpulan() else { return };
        let q = self.pn.q.clone();
        let ve = if q.m == Mode::Vertikal { self.kam.ve as f64 } else { 1.0 };
        let (w, h) = (rect.width() as f64, rect.height() as f64);
        let v = match self.pn.v {
            Some(v) if v.m == q.m => v,
            _ => {
                let (mut a, mut c, mut b, mut e) = match g.batas() {
                    Some(bb) => (bb[0], bb[1], bb[2], bb[3]),
                    None if q.m == Mode::Vertikal => (-100.0, q.rl - 100.0, 100.0, q.rl + 100.0),
                    None => (q.e - 100.0, q.n - 100.0, q.e + 100.0, q.n + 100.0),
                };
                let (px, py) = (((b - a) * 0.12).max(15.0), ((e - c) * 0.12).max(15.0));
                a -= px;
                b += px;
                c -= py;
                e += py;
                let s = ((w - 70.0) / (b - a).max(10.0)).min((h - 50.0) / ((e - c) * ve).max(10.0));
                let v = Pandang2d { m: q.m, cx: (a + b) / 2.0, cy: (c + e) / 2.0, s };
                self.pn.v = Some(v);
                v
            }
        };
        self.pn.xf = Some((rect, ve, v));
        let (ox, oy) = (rect.left() as f64, rect.top() as f64);
        let x_ = |x: f64| (ox + w / 2.0 + 20.0 + (x - v.cx) * v.s) as f32;
        let y_ = |y: f64| (oy + h / 2.0 - 12.0 - (y - v.cy) * v.s * ve) as f32;
        let pt = |p: [f64; 2]| Pos2::new(x_(p[0]), y_(p[1]));
        let inv = |pos: Pos2| [(pos.x as f64 - ox - w / 2.0 - 20.0) / v.s + v.cx, -(pos.y as f64 - oy - h / 2.0 + 12.0) / (v.s * ve) + v.cy];

        // digit string pemodelan (mode D) memakai klik / seret verteks / klik kanan lebih dulu
        // alat Studio Implisit (flag / hapus / digit / sunting string) lebih dulu
        // Shift + klik di penampang vertikal = penampang Level di RL itu (0.29.1), selama tidak sedang
        // menggambar string / mem-flag (Studio Implisit mode Flag / Digit)
        let shift_lv = resp.clicked()
            && q.m == Mode::Vertikal
            && ui.input(|i| i.modifiers.shift && !i.modifiers.alt && !i.modifiers.command)
            && !(self.im.buka && self.im.mode.is_some())
            && self.ms.drw.is_none();
        if shift_lv {
            if let Some(pos) = resp.interact_pointer_pos() {
                let z = inv(pos)[1];
                self.pn.q.m = Mode::Level;
                self.pn.q.rl = (z * 100.0).round() / 100.0;
                self.pn.v = None;
                self.pesan = format!("Penampang Level RL {} (Shift + klik).", fmt_angka(z, 1));
            }
        }
        let im_pakai = shift_lv || self.im_interaksi(ui, &resp, &q, &g, &pt, &inv);
        let ms_pakai = im_pakai || self.ms_interaksi(ui, &resp, &q, &g, &pt, &inv);
        let dig = self.ms.dig;
        // interaksi: seret = geser, roda = zoom di kursor, klik ganda = pas
        if resp.dragged() && !ms_pakai && self.ms.drag.is_none() {
            let d = resp.drag_delta();
            if let Some(vv) = &mut self.pn.v {
                vv.cx -= d.x as f64 / vv.s;
                vv.cy += d.y as f64 / (vv.s * ve);
            }
        }
        if resp.double_clicked() && !dig {
            self.pn.v = None;
        }
        // Ctrl+klik atau menu klik-kanan: Peta level → pusat penampang; penampang → RL level
        let mut titik: Option<[f64; 2]> = None;
        if resp.clicked() && !dig && ui.input(|i| i.modifiers.command) {
            titik = resp.interact_pointer_pos().map(inv);
        }
        if resp.secondary_clicked() && !dig {
            self.pn.menu_di = resp.interact_pointer_pos().map(inv);
        }
        if !dig { resp.context_menu(|ui| {
            let teks = if q.m == Mode::Level { "Jadikan pusat penampang di sini" } else { "Jadikan RL Peta level di sini" };
            if ui.button(teks).clicked() {
                titik = self.pn.menu_di;
                ui.close();
            }
            if ui.button("Pas ke isi").clicked() {
                self.pn.v = None;
                ui.close();
            }
        }); }
        if let Some(a) = titik {
            match q.m {
                Mode::Level => {
                    self.pn.q.e = a[0].round();
                    self.pn.q.n = a[1].round();
                    self.pn.q.off = 0.0;
                    self.pesan = format!("Pusat penampang: E {} · N {}", fmt_angka(a[0], 0), fmt_angka(a[1], 0));
                }
                Mode::Vertikal => {
                    self.pn.q.rl = a[1].round();
                    self.pesan = format!("RL Peta level: {}", fmt_angka(a[1], 0));
                }
            }
            self.pn.q.nm.clear();
        }
        if let Some(pos) = resp.hover_pos() {
            let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let f = (scroll as f64 * 0.0025).exp() * zoom as f64;
            if f != 1.0 {
                let a = inv(pos);
                if let Some(vv) = &mut self.pn.v {
                    vv.s = (vv.s * f).clamp(1e-4, 1e4);
                    // jaga titik di bawah kursor tetap
                    vv.cx = a[0] - (pos.x as f64 - ox - w / 2.0 - 20.0) / vv.s;
                    vv.cy = a[1] + (pos.y as f64 - oy - h / 2.0 + 12.0) / (vv.s * ve);
                }
            }
            let a = inv(pos);
            let d = q.ke_dunia(a[0], a[1]);
            self.kursor = Some(d);
        }

        let p = ui.painter_at(rect);
        p.rect_filled(rect, 0.0, Color32::WHITE);
        // grid koordinat
        let (lo, hi) = (inv(rect.left_bottom()), inv(rect.right_top()));
        let sx = grid_nice(hi[0] - lo[0]);
        let sy = grid_nice((hi[1] - lo[1]) * ve) / ve;
        let gw = Stroke::new(1.0, Color32::from_rgb(0xee, 0xf0, 0xf4));
        let gt = Color32::from_rgb(0x8a, 0x90, 0xa0);
        let f10 = egui::FontId::proportional(10.5);
        let mut g0 = (lo[0] / sx).ceil() * sx;
        while g0 <= hi[0] {
            let px = x_(g0);
            p.line_segment([Pos2::new(px, rect.top()), Pos2::new(px, rect.bottom())], gw);
            p.text(Pos2::new(px + 2.0, rect.bottom() - 3.0), egui::Align2::LEFT_BOTTOM, fmt_angka(g0, 0), f10.clone(), gt);
            g0 += sx;
        }
        let mut g1 = (lo[1] / sy).ceil() * sy;
        while g1 <= hi[1] {
            let py = y_(g1);
            p.line_segment([Pos2::new(rect.left(), py), Pos2::new(rect.right(), py)], gw);
            let t = format!("{}{}", if q.m == Mode::Vertikal { "RL " } else { "N " }, fmt_angka(g1, 0));
            p.text(Pos2::new(rect.left() + 2.0, py - 2.0), egui::Align2::LEFT_BOTTOM, t, f10.clone(), gt);
            g1 += sy;
        }
        // potongan permukaan / wireframe / struktur
        for (a, b, gi) in &g.cuts {
            let st = &g.gaya[*gi];
            let s = Stroke::new(st.w, c32(st.c));
            match st.dash {
                Some([dl, gp]) => {
                    p.extend(egui::Shape::dashed_line(&[pt(*a), pt(*b)], s, dl, gp));
                }
                None => {
                    p.line_segment([pt(*a), pt(*b)], s);
                }
            }
        }
        // lubang bor
        for (a, b, au, gc) in &g.segs {
            p.line_segment([pt(*a), pt(*b)], Stroke::new(if *gc { 2.4 } else { 3.0 }, warna_seg(*au, *gc, sk)));
        }
        // komposit: interval ore (jingga tebal) / waste (abu tipis) digeser 8 px di samping jejak lubang (`KM.seksi`)
        if let (true, Some(s), Some(pj)) = (self.km.show, self.km.aktif(), self.proj.clone()) {
            let ds_on: Vec<bool> = (0..pj.dataset.len()).map(|i| self.tampil(Kunci::Dataset(i))).collect();
            let akt: std::collections::HashMap<&str, &oreworks::model::Lubang> =
                oreworks::ekspor::lubang_aktif(&pj, &|i| ds_on[i]).into_iter().map(|(h, _)| (h.id.as_str(), h)).collect();
            let rows: std::collections::HashMap<&str, &Vec<oreworks::komposit::Baris>> = s.rows.iter().map(|r| (r.0.as_str(), &r.1)).collect();
            let o = pj.origin;
            let font = egui::FontId::proportional(10.0);
            for id in &g.slab {
                let (Some(rr), Some(h)) = (rows.get(id.as_str()), akt.get(id.as_str())) else { continue };
                if h.p.len() < 2 {
                    continue;
                }
                let cum = oreworks::ekspor::cum_p(&h.p);
                let mx = cum[cum.len() - 1];
                for r in rr.iter() {
                    if r[0] >= mx {
                        continue;
                    }
                    let mut dd = vec![r[0]];
                    dd.extend(cum.iter().copied().filter(|c| *c > r[0] + 1e-6 && *c < r[1] - 1e-6));
                    dd.push(r[1].min(mx));
                    let ps: Vec<Pos2> = dd
                        .iter()
                        .map(|d| {
                            let t = oreworks::komposit::titik(&h.p, &cum, *d);
                            pt(q.proj(t[0] + o[0], t[1] + o[1], t[2] + o[2]))
                        })
                        .collect();
                    let (a, b) = (ps[0], ps[ps.len() - 1]);
                    let l = (b - a).length();
                    if !(l > 0.5) {
                        continue;
                    }
                    let mut nv = egui::vec2(-(b.y - a.y) / l, (b.x - a.x) / l);
                    if nv.x < 0.0 {
                        nv = -nv;
                    }
                    let ore = r[2] != 0.0;
                    let warna = if ore { Color32::from_rgba_unmultiplied(0xe8, 0x59, 0x3c, 242) } else { Color32::from_rgba_unmultiplied(0x9a, 0xa3, 0xad, 178) };
                    let geser: Vec<Pos2> = ps.iter().map(|p| *p + nv * 8.0).collect();
                    p.add(egui::Shape::line(geser, Stroke::new(if ore { 5.0 } else { 2.0 }, warna)));
                    if ore && self.km.lab && l > 26.0 {
                        let t = format!("{} m · {}", oreworks::komposit::angka_id(r[1] - r[0], 1), oreworks::komposit::angka_id(r[3], 2));
                        tema::teks_halo(&p, a + (b - a) / 2.0 + nv * 15.0, egui::Align2::CENTER_CENTER, &t, font.clone(), Color32::from_rgb(0x99, 0x3c, 0x1d));
                    }
                }
            }
        }
        // garis pasangan: jejak penampang di Peta level, garis RL di penampang
        let oranye = Color32::from_rgb(0xef, 0x6c, 0x00);
        match q.m {
            Mode::Level => {
                let (a, b) = q.ujung(((hi[0] - lo[0]).abs() + (hi[1] - lo[1]).abs()) * 2.0);
                p.extend(egui::Shape::dashed_line(&[pt(a), pt(b)], Stroke::new(1.5, oranye), 8.0, 4.0));
                let c = pt([q.e, q.n]);
                p.circle_stroke(c, 4.0, Stroke::new(1.5, oranye));
                tema::teks_halo(&p, c + egui::vec2(6.0, -4.0), egui::Align2::LEFT_BOTTOM, &format!("penampang az {}°", fmt_angka(q.azd, 1)), egui::FontId::proportional(10.5), oranye);
            }
            Mode::Vertikal => {
                let y = y_(q.rl);
                p.extend(egui::Shape::dashed_line(&[Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.2, oranye), 8.0, 4.0));
                tema::teks_halo(&p, Pos2::new(rect.right() - 8.0, y - 3.0), egui::Align2::RIGHT_BOTTOM, &format!("level RL {}", fmt_angka(q.rl, 0)), egui::FontId::proportional(10.5), oranye);
            }
        }
        // label lubang
        let mut dipakai: Vec<Rect> = Vec::new();
        if self.pn.label {
            let font = egui::FontId::proportional(10.5);
            for (id, a) in &g.labs {
                let pos = pt(*a) + egui::vec2(6.0, -4.0);
                let gl = p.layout_no_wrap(id.clone(), font.clone(), Color32::BLACK);
                let rr = egui::Align2::LEFT_BOTTOM.anchor_size(pos, gl.size());
                if !rect.contains_rect(rr) || dipakai.iter().any(|r| r.intersects(rr)) {
                    continue;
                }
                dipakai.push(rr);
                tema::teks_halo(&p, pos, egui::Align2::LEFT_BOTTOM, id, font.clone(), Color32::from_rgb(0x1f, 0x2d, 0x6b));
            }
        }
        // log geologi + label kadar (sesudah label lubang: tabrakan dicek terhadapnya)
        let mut terpakai: Vec<(f32, f32, f32)> = dipakai.iter().map(|r| (r.left(), r.bottom(), r.width())).collect();
        let hover_log = self.gambar_log(&p, rect, &g, &pt, v.s, &mut terpakai, resp.hover_pos());
        self.ms_overlay(&p, &q, &g, &pt);
        self.im_overlay(&p, &q, &g, &pt, resp.hover_pos());
        // arah pandang
        let biru = Color32::from_rgb(0x1f, 0x2d, 0x6b);
        let f11 = egui::FontId::proportional(11.5);
        let panah = |ujung: Pos2, arah: egui::Vec2| {
            let s = Stroke::new(1.6, biru);
            p.line_segment([ujung - arah * 14.0, ujung], s);
            let n = egui::vec2(-arah.y, arah.x);
            p.add(egui::Shape::convex_polygon(vec![ujung + arah * 2.0, ujung - arah * 5.0 + n * 4.0, ujung - arah * 5.0 - n * 4.0], biru, Stroke::NONE));
        };
        if q.m == Mode::Vertikal {
            p.rect_filled(Rect::from_min_size(rect.left_top(), egui::vec2(rect.width(), 24.0)), 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 235));
            let nm = if q.nm.is_empty() { String::new() } else { format!("{}   ", q.nm) };
            let y = rect.top() + 13.0;
            panah(Pos2::new(rect.left() + 8.0, y), egui::vec2(-1.0, 0.0));
            p.text(Pos2::new(rect.left() + 28.0, y), egui::Align2::LEFT_CENTER, format!("{} {nm}", arah_nama(q.azd + 180.0)), f11.clone(), biru);
            let nm2 = if q.nm.is_empty() { String::new() } else { format!("{}'   ", q.nm) };
            panah(Pos2::new(rect.right() - 8.0, y), egui::vec2(1.0, 0.0));
            p.text(Pos2::new(rect.right() - 28.0, y), egui::Align2::RIGHT_CENTER, format!("{nm2}{}", arah_nama(q.azd)), f11.clone(), biru);
        } else {
            let c = Pos2::new(rect.right() - 18.0, rect.top() + 26.0);
            panah(c, egui::vec2(0.0, -1.0));
            p.text(c + egui::vec2(-8.0, -6.0), egui::Align2::RIGHT_TOP, "N", f11.clone(), biru);
        }
        // batang skala
        let t = 90.0 / v.s;
        let pw = 10f64.powf(t.log10().floor());
        let sb = [5.0, 2.0, 1.0].iter().map(|m| m * pw).find(|x| *x <= t).unwrap_or(pw);
        let lb = (sb * v.s) as f32;
        let r0 = Rect::from_min_size(Pos2::new(rect.right() - 20.0 - lb, rect.bottom() - 22.0), egui::vec2(lb, 3.0));
        p.rect_filled(r0, 0.0, Color32::from_rgb(0x22, 0x22, 0x22));
        let vt = if ve > 1.0 { format!(" · VE {ve}×") } else { String::new() };
        p.text(r0.left_top() - egui::vec2(0.0, 3.0), egui::Align2::LEFT_BOTTOM, format!("{} m{vt}", fmt_angka(sb, if sb < 1.0 { 2 } else { 0 })), f10.clone(), Color32::from_rgb(0x22, 0x22, 0x22));
        let n = crate::bulat_skala((1.0 / v.s / (0.0254 / 96.0)) as f32);
        p.text(Pos2::new(rect.right() - 20.0, rect.bottom() - 38.0), egui::Align2::RIGHT_BOTTOM, format!("Skala 1 : {}{}", fmt_angka(n as f64, 0), if ve > 1.0 { " (horizontal)" } else { "" }), f10.clone(), Color32::from_rgb(0x22, 0x22, 0x22));
        // legenda potongan
        let mut nama: Vec<usize> = Vec::new();
        for (_, _, gi) in &g.cuts {
            if !nama.iter().any(|j| g.gaya[*j].nm == g.gaya[*gi].nm) {
                nama.push(*gi);
            }
        }
        if !nama.is_empty() {
            let pend = |s: &str| if s.chars().count() > 34 { format!("{}…", s.chars().take(33).collect::<String>()) } else { s.to_string() };
            let mw = nama.iter().map(|j| p.layout_no_wrap(pend(&g.gaya[*j].nm), f10.clone(), Color32::BLACK).size().x).fold(0.0, f32::max);
            let kotak = Rect::from_min_size(rect.left_top() + egui::vec2(4.0, 24.0), egui::vec2(mw + 34.0, nama.len() as f32 * 14.0 + 6.0));
            p.rect_filled(kotak, 2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 230));
            for (k, j) in nama.iter().enumerate() {
                let st = &g.gaya[*j];
                let y = kotak.top() + 10.0 + k as f32 * 14.0;
                let s = Stroke::new(st.w, c32(st.c));
                let a = [Pos2::new(kotak.left() + 4.0, y), Pos2::new(kotak.left() + 22.0, y)];
                match st.dash {
                    Some([dl, gp]) => p.extend(egui::Shape::dashed_line(&a, s, dl, gp)),
                    None => {
                        p.line_segment(a, s);
                    }
                }
                p.text(Pos2::new(kotak.left() + 26.0, y), egui::Align2::LEFT_CENTER, pend(&st.nm), f10.clone(), Color32::from_rgb(0x33, 0x33, 0x33));
            }
        }
        // kaki: ringkasan
        let kaki = hover_log.unwrap_or_else(|| format!("{} · {} segmen bor · {} lubang dalam slab", q.judul(), g.segs.len(), g.labs.len()));
        let gk = p.layout_no_wrap(kaki, f10, tema::TINTA_REDUP);
        let rk = egui::Align2::LEFT_BOTTOM.anchor_size(rect.left_bottom() + egui::vec2(6.0, -18.0), gk.size()).expand(2.0);
        p.rect_filled(rk, 2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 235));
        p.galley(rk.min + egui::vec2(2.0, 2.0), gk, tema::TINTA_REDUP);
        p.rect_stroke(rect, 0.0, Stroke::new(1.0, tema::garis()), egui::StrokeKind::Inside);
    }

    /// bidang sayatan digambar di atas tampilan 3D (garis tepi + nama)
    pub(crate) fn bidang_di_3d(&self, p: &egui::Painter, rect: Rect, jangkau: f32) {
        self.bidang_q_3d(p, rect, jangkau, &self.pn.q, Color32::from_rgb(0xef, 0x6c, 0x00), 28);
    }

    /// bidang sebuah sayatan di 3D (aktif = oranye; tersimpan = abu-biru, Slicing "semua penampang")
    pub(crate) fn bidang_q_3d(&self, p: &egui::Painter, rect: Rect, jangkau: f32, q: &Sayatan, warna: Color32, isi: u8) {
        let Some(pr) = &self.proj else { return };
        let Some((a, b)) = self.batas_tampil() else { return };
        let o = pr.origin;
        let lokal = |e: f64, n: f64, z: f64| glam::Vec3::new((e - o[0]) as f32, (n - o[1]) as f32, (z - o[2]) as f32);
        let sudut: Vec<glam::Vec3> = match q.m {
            Mode::Vertikal => {
                let (u0, u1) = q.ujung(((b - a).truncate().length() as f64).max(50.0));
                let (z0, z1) = (a.z as f64 + o[2], b.z as f64 + o[2]);
                vec![lokal(u0[0], u0[1], z0), lokal(u1[0], u1[1], z0), lokal(u1[0], u1[1], z1), lokal(u0[0], u0[1], z1)]
            }
            Mode::Level => {
                let z = q.rl;
                vec![lokal(a.x as f64 + o[0], a.y as f64 + o[1], z), lokal(b.x as f64 + o[0], a.y as f64 + o[1], z), lokal(b.x as f64 + o[0], b.y as f64 + o[1], z), lokal(a.x as f64 + o[0], b.y as f64 + o[1], z)]
            }
        };
        let vp = self.kam.view_proj(rect.width() / rect.height(), jangkau);
        let ke_layar = |v: glam::Vec3| {
            let c = vp * v.extend(1.0);
            (c.w > 0.0).then(|| Pos2::new(rect.left() + (c.x / c.w * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - c.y / c.w * 0.5) * rect.height()))
        };
        let pts: Option<Vec<Pos2>> = sudut.iter().map(|v| ke_layar(*v)).collect();
        let Some(pts) = pts else { return };
        p.add(egui::Shape::convex_polygon(pts.clone(), Color32::from_rgba_unmultiplied(warna.r(), warna.g(), warna.b(), isi), Stroke::new(1.6, warna)));
        let nm = if q.nm.is_empty() { q.judul() } else { format!("{} · {}", q.nm, q.judul()) };
        tema::teks_halo(p, pts[3] + egui::vec2(4.0, -4.0), egui::Align2::LEFT_BOTTOM, &nm, egui::FontId::proportional(11.5), warna);
    }
}
