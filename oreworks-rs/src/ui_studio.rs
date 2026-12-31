//! Tab **Studio** (HTML `Studio Pemodelan`, F9): digitasi wireframe gaya CAD di atas mesin penampang yang sama —
//! alat V D I X T B C M, snap per jenis (kontak bor / titik string / grid / ortho), bar atas (solid aktif, mode, ◀ ▶,
//! langkah, slab, VE, zoom), panel kanan (daftar solid + setelan), status koordinat, Intip 3D (Tab).

use crate::ui_pemodelan::{Aksi, Alat, ALAT};
use crate::{fmt_angka, tema, App, Kunci, TabVp};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use oreworks::pemodelan as pm;
use oreworks::penampang::Mode;

const NAVY: Color32 = Color32::from_rgb(0x1c, 0x27, 0x33);
const TEKS_T: Color32 = Color32::from_rgb(0xdf, 0xe7, 0xf5);
const KUNING: Color32 = Color32::from_rgb(0xff, 0xd4, 0x3b);

fn c32(hex: &str) -> Color32 {
    let c = oreworks::lapangan::hex_rgb(hex).unwrap_or([0xd8, 0x1b, 0x60]);
    Color32::from_rgb(c[0], c[1], c[2])
}

fn chip(ui: &mut egui::Ui, on: bool, t: &str, tip: &str) -> bool {
    let b = egui::Button::new(RichText::new(t).size(12.0).color(if on { Color32::WHITE } else { NAVY })).fill(if on { tema::p().tombol_judul[0] } else { Color32::WHITE }).corner_radius(10.0);
    ui.add(b).on_hover_text(tip).clicked()
}

impl App {
    /// pilih alat (`pickTool`)
    pub(crate) fn st_alat(&mut self, a: Alat) {
        if a == Alat::Salin {
            self.ms_salin();
            return;
        }
        if self.ms.drw.is_some() && !matches!(a, Alat::Digit | Alat::Cabang) {
            self.ms.drw = None;
        }
        self.ms.alat = a;
        self.ms.mz.clear();
        self.ms.dig = true;
    }

    fn st_langkah(&mut self, k: f64) {
        if self.ms.drw.is_some() {
            self.pesan = "Selesaikan atau batalkan string dulu (Enter / Esc).".into();
            return;
        }
        self.ms.arah = k;
        self.pn.q.langkah(k);
        self.pn.q.nm.clear();
    }

    fn st_zoom(&mut self, k: f64) {
        if let Some(v) = &mut self.pn.v {
            v.s = (v.s * k).clamp(1e-4, 1e4);
        }
    }

    /// teks ukur (`ukurTeks`)
    fn st_ukur_teks(&self) -> String {
        let Some((d, dx, dy, dip, ang)) = pm::ukur(&self.ms.mz) else { return "klik titik kedua".into() };
        let mut t = format!("Jarak {} m · Δmendatar {} · Δtegak {} · kemiringan {}°", fmt_angka(d, 2), fmt_angka(dx, 2), fmt_angka(dy, 2), fmt_angka(dip, 1));
        if let Some(an) = ang {
            t += &format!(" · sudut di titik 2: {}°", fmt_angka(an, 1));
        }
        t
    }

    /// petunjuk alat (`hint`)
    fn st_petunjuk(&self) -> String {
        let q = &self.pn.q;
        let nm = ALAT.iter().find(|a| a.0 == self.ms.alat).map(|a| a.1.split(':').next().unwrap_or("").to_string()).unwrap_or_default();
        let t = match self.ms.alat {
            Alat::Digit | Alat::Cabang => {
                let mut t = match &self.ms.drw {
                    Some(d) => format!("{} titik · Enter / klik titik awal = tutup · Backspace = mundur · Esc = batal", d.len()),
                    None if self.ms.alat == Alat::Cabang => "Cabang: klik titik pertama → solid cabang baru dibuat otomatis".into(),
                    None => "Klik kiri = titik · Enter = tutup · Shift = ortho · Alt = tanpa snap".into(),
                };
                if self.ms.drw.is_none() && self.ms.alat == Alat::Digit {
                    if let Some(m) = self.ms.cur() {
                        if pm::str_di(m, q).is_some() {
                            t += &format!(" · sudah ada string \"{}\" di sini: string baru MENGGANTI (pakai B untuk cabang)", m.nm);
                        }
                    }
                }
                t
            }
            Alat::Pilih => "Seret titik untuk memindah · seret latar = geser tampilan · roda = zoom".into(),
            Alat::Sisip => "Klik pada ruas string untuk menyisipkan titik".into(),
            Alat::Hapus => "Klik titik untuk menghapus".into(),
            Alat::Ikat => "Klik titik untuk memasang / melepas titik ikat (awal sambungan ke penampang tetangga)".into(),
            Alat::Ukur if !self.ms.mz.is_empty() => self.st_ukur_teks(),
            Alat::Ukur => "Klik dua titik untuk jarak; titik ketiga = sudut · Esc = ulang".into(),
            Alat::Salin => String::new(),
        };
        format!("{nm} — {t}")
    }

    /// tab Studio
    pub(crate) fn tab_studio(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, rect: Rect) {
        if self.proj.is_none() {
            return self.tab_tanpa_project(ui, rect, "Buka project untuk memakai Studio Pemodelan");
        }
        if !self.pn.siap {
            self.pn.siap = true;
            self.pusat_dari_tampilan();
        }
        self.ms.dig = true;
        // setelan awal otomatis: sekali per data bor, selama belum ada solid
        if self.ms.data.l.is_empty() {
            let p = self.proj.as_ref().unwrap();
            let sig = format!("{}#{}", p.dataset.len(), p.dataset.iter().map(|d| d.lubang.len()).sum::<usize>());
            if self.ms.awal_sig.as_deref() != Some(sig.as_str()) {
                self.ms.awal_sig = Some(sig);
                self.st_awal(true);
            }
        }
        let fokus_teks = ui.ctx().egui_wants_keyboard_input();
        // papan ketik Studio
        if !fokus_teks {
            let (tab, f, f11, mods) = ui.input(|i| (i.key_pressed(egui::Key::Tab), i.key_pressed(egui::Key::F), i.key_pressed(egui::Key::F11), i.modifiers));
            if tab {
                self.ms.besar3 = !self.ms.besar3;
                self.ms.pip_min = false;
            }
            if f11 {
                let penuh = !self.panel_kiri && !self.panel_kanan;
                self.panel_kiri = penuh;
                self.panel_kanan = penuh;
            }
            if !mods.command && !mods.alt {
                if f && self.ms.drw.is_none() {
                    self.pn.v = None;
                }
                for (a, _, _, k) in ALAT {
                    if ui.input(|i| i.key_pressed(k)) && !(self.ms.drw.is_some() && a != Alat::Digit) {
                        self.st_alat(a);
                    }
                }
            }
        }
        let mut aksi: Vec<Aksi> = Vec::new();
        let (r_hd, r) = rect.split_top_bottom_at_y(rect.top() + 34.0);
        let (r_top, r) = r.split_top_bottom_at_y(r.top() + 34.0);
        let (r, r_st) = r.split_top_bottom_at_y(r.bottom() - 24.0);
        let (r_tool, r) = r.split_left_right_at_x(r.left() + 48.0);
        let (r_cv, r_rt) = r.split_left_right_at_x(r.right() - 300.0);
        let p = ui.painter();
        // ---- kepala
        p.rect_filled(r_hd, 0.0, tema::gelap());
        {
            let mut hu = ui.new_child(egui::UiBuilder::new().max_rect(r_hd.shrink2(egui::vec2(10.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            hu.label(RichText::new("Studio Pemodelan").strong().color(Color32::WHITE));
            let sub = format!("{}{}", self.pn.q.judul(), self.ms.cur().map(|m| format!(" · solid aktif: {}", m.nm)).unwrap_or_default());
            hu.label(RichText::new(sub).size(12.0).color(Color32::from_rgb(0xc5, 0xd3, 0xea)));
            hu.with_layout(egui::Layout::right_to_left(egui::Align::Center), |hu| {
                let tb = |t: &str| egui::Button::new(RichText::new(t).size(12.0).color(Color32::WHITE)).fill(tema::p().tombol_judul[0]).stroke(Stroke::new(1.0, Color32::from_rgb(0x3d, 0x54, 0x88)));
                if hu.add(tb("✕ Tutup")).on_hover_text("Tutup Studio (F9)").clicked() {
                    self.tab_vp = TabVp::Penampang;
                    self.ms.drw = None;
                }
                if hu.add(tb(if self.ms.lapis { "☰ Lapisan ✓" } else { "☰ Lapisan" })).on_hover_text("Tampilkan / sembunyikan lapisan project (centang = tampil) tanpa keluar dari Studio").clicked() {
                    self.ms.lapis = !self.ms.lapis;
                }
                let mut demo = None;
                hu.visuals_mut().widgets.inactive.weak_bg_fill = tema::p().tombol_judul[0]; // tulisan putih, muka tombol jangan ikut tema terang
                hu.menu_button(RichText::new("▶ Demo").size(12.0).color(Color32::WHITE), |ui| {
                    ui.label(RichText::new("Demo Studio terpandu (data simulasi) — pilih jenis vein:").size(12.0).color(tema::redup()));
                    for (k, nm, desk) in self.demo_sistem() {
                        if ui.button(nm).on_hover_text(desk).clicked() {
                            ui.close();
                            demo = Some(k);
                        }
                    }
                });
                if let Some(k) = demo {
                    self.demo_mulai(&k);
                }
                if hu.add(tb("✎ Sayatan")).on_hover_text("Tarik garis sayatan di 3D (pandangan plan): tekan, tarik, lepas = penampang vertikal · klik = penampang Level · Esc = batal; lalu kembali ke Studio").clicked() {
                    self.slc_dari_studio();
                }
                let penuh = !self.panel_kiri && !self.panel_kanan;
                if hu.add(tb(if penuh { "Jendela" } else { "Layar penuh" })).on_hover_text("Sembunyikan / tampilkan panel samping (F11)").clicked() {
                    self.panel_kiri = penuh;
                    self.panel_kanan = penuh;
                }
            });
        }
        // ---- bar atas
        ui.painter().rect_filled(r_top, 0.0, tema::panel());
        ui.painter().line_segment([r_top.left_bottom(), r_top.right_bottom()], Stroke::new(1.0, tema::garis()));
        {
            let mut tu = ui.new_child(egui::UiBuilder::new().max_rect(r_top.shrink2(egui::vec2(8.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            egui::ScrollArea::horizontal().id_salt("st-top").show(&mut tu, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label("Solid aktif");
                    let mut cur = self.ms.data.cur;
                    let t = self.ms.cur().map(|m| m.nm.clone()).unwrap_or_else(|| "(solid baru)".into());
                    egui::ComboBox::from_id_salt("st-sel").selected_text(t).width(150.0).show_ui(ui, |ui| {
                        for m in &self.ms.data.l {
                            // folder aktif kelompok Solid Studio menyaring daftar (cabang ikut induknya)
                            if !self.pf.lolos("ms", &format!("ms:{}", m.par.unwrap_or(m.id))) && Some(m.id) != self.ms.data.cur {
                                continue;
                            }
                            ui.selectable_value(&mut cur, Some(m.id), if m.par.is_some() { format!("{} (cabang)", m.nm) } else { m.nm.clone() });
                        }
                    });
                    if cur != self.ms.data.cur {
                        aksi.push(Aksi::Pilih(cur));
                    }
                    if ui.button("+ Solid").on_hover_text("Solid baru").clicked() {
                        aksi.push(Aksi::Baru);
                        self.ms.alat = Alat::Digit;
                    }
                    ui.separator();
                    if ui.button("↺ Setelan awal").on_hover_text("Setelan awal pemula: arah penampang tegak lurus jurus vein, langkah = jarak pagar bor, slab ½ langkah, snap kontak bor").clicked() {
                        self.st_awal(false);
                    }
                    ui.label("Mode");
                    let mut m = self.pn.q.m;
                    egui::ComboBox::from_id_salt("st-mode").selected_text(if m == Mode::Level { "Level (RL)" } else { "Vertikal" }).width(90.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut m, Mode::Vertikal, "Vertikal");
                        ui.selectable_value(&mut m, Mode::Level, "Level (RL)");
                    });
                    if m != self.pn.q.m {
                        self.pn.q.m = m;
                        self.pn.v = None;
                        self.ms.drw = None;
                    }
                    if ui.button("◀").on_hover_text("Penampang sebelumnya (PgUp)").clicked() {
                        self.st_langkah(-1.0);
                    }
                    let q = &self.pn.q;
                    let sec = if q.m == Mode::Level { format!("RL {}", fmt_angka((q.rl * 100.0).round() / 100.0, 2)) } else { format!("Az {}° · geser {}{} m", fmt_angka(q.azd, 1), if q.off >= 0.0 { "+" } else { "" }, fmt_angka((q.off * 100.0).round() / 100.0, 2)) };
                    ui.label(RichText::new(sec).strong());
                    if ui.button("▶").on_hover_text("Penampang berikutnya (PgDn)").clicked() {
                        self.st_langkah(1.0);
                    }
                    ui.label("Langkah").on_hover_text("Jarak antar-penampang");
                    ui.add(egui::DragValue::new(&mut self.pn.q.st).speed(0.5).range(0.1..=10000.0).max_decimals(2).suffix(" m"));
                    ui.label("Slab ±").on_hover_text("Tebal slab (± dari bidang penampang)");
                    ui.add(egui::DragValue::new(&mut self.pn.q.t).speed(0.2).range(0.05..=10000.0).max_decimals(2).suffix(" m"));
                    ui.label("VE").on_hover_text("Eksagerasi vertikal");
                    let mut ve = self.kam.ve;
                    egui::ComboBox::from_id_salt("st-ve").selected_text(format!("{ve}")).width(46.0).show_ui(ui, |ui| {
                        for v in [1.0f32, 1.5, 2.0, 2.5, 3.0] {
                            ui.selectable_value(&mut ve, v, format!("{v}"));
                        }
                    });
                    if ve != self.kam.ve {
                        self.kam.ve = ve;
                        self.pn.v = None;
                        self.kotor = true;
                    }
                    ui.separator();
                    if ui.button("−").on_hover_text("Perkecil").clicked() {
                        self.st_zoom(0.8);
                    }
                    if ui.button("+").on_hover_text("Perbesar").clicked() {
                        self.st_zoom(1.25);
                    }
                    if ui.button("Pas").on_hover_text("Pas ke layar (F)").clicked() {
                        self.pn.v = None;
                    }

                    ui.separator();
                    ui.label(RichText::new("Snap").strong());
                    let sn = &mut self.ms.sn;
                    if chip(ui, sn.bor, "Kontak bor", "Kontak interval bor, sampel") {
                        sn.bor = !sn.bor;
                    }
                    self.sg_pilih(ui);
                    let sn = &mut self.ms.sn;
                    if chip(ui, sn.titik, "Titik string", "Titik string lain & bayangan penampang tetangga") {
                        sn.titik = !sn.titik;
                    }
                    if chip(ui, sn.grid, "Grid", "Kelipatan grid") {
                        sn.grid = !sn.grid;
                    }
                    ui.add(egui::DragValue::new(&mut sn.gs).speed(0.1).range(0.01..=1000.0).max_decimals(2)).on_hover_text("Ukuran grid (m)");
                    if chip(ui, sn.ortho, "Ortho", "Ruas horizontal / vertikal (tahan Shift = sementara)") {
                        sn.ortho = !sn.ortho;
                    }
                });
            });
        }
        // ---- alat
        ui.painter().rect_filled(r_tool, 0.0, tema::gelap());
        {
            let mut au = ui.new_child(egui::UiBuilder::new().max_rect(r_tool.shrink(4.0)).layout(egui::Layout::top_down(egui::Align::Center)));
            au.spacing_mut().item_spacing.y = 4.0;
            for (a, nm, k, _) in ALAT {
                let on = self.ms.alat == a;
                let b = egui::Button::new(RichText::new(k).size(15.0).strong().color(if on { NAVY } else { Color32::WHITE })).fill(if on { KUNING } else { tema::p().tombol_judul[0] }).min_size(egui::vec2(38.0, 34.0));
                if au.add(b).on_hover_text(format!("{nm} ({k})")).clicked() {
                    self.st_alat(a);
                }
            }
            au.add_space(10.0);
            let kb = |t: &str| egui::Button::new(RichText::new(t).size(15.0).color(Color32::WHITE)).fill(tema::p().tombol_judul[0]).min_size(egui::vec2(38.0, 30.0));
            if au.add(kb("↶")).on_hover_text("Urungkan (Ctrl+Z)").clicked() {
                match &mut self.ms.drw {
                    Some(d) => {
                        d.pop();
                        if d.is_empty() {
                            self.ms.drw = None;
                        }
                    }
                    None => self.ms_urung_pub(),
                }
            }
            if au.add(kb("↷")).on_hover_text("Ulangi (Ctrl+Y)").clicked() {
                self.ms_ulang();
            }
        }
        // ---- kanvas
        self.ms.r_cv = Some(r_cv);
        self.kanvas_penampang(ui, r_cv);
        self.st_lapisan(ui, r_cv);
        self.ms.r_pip = None;
        // Intip 3D
        if self.ms.besar3 || !self.ms.pip_min {
            let mut pip0 = Pos2::ZERO;
            let (r3, hd) = if self.ms.besar3 {
                let r3 = Rect::from_min_max(r_cv.min + egui::vec2(0.0, 28.0), r_cv.max);
                (r3, Rect::from_min_size(r_cv.min, egui::vec2(r_cv.width(), 28.0)))
            } else {
                let w = (r_cv.width() * 0.3).clamp(220.0, 360.0);
                let h = (w * 0.66).round();
                let mut r3 = Rect::from_min_size(Pos2::new(r_cv.left() + 10.0, r_cv.bottom() - 10.0 - h), egui::vec2(w, h));
                pip0 = r3.min;
                if let Some(g) = self.ms.pip_geser {
                    // tetap di dalam kanvas (kepala 26 px di atas)
                    let t = r3.translate(g);
                    let dx = (r_cv.left() - t.left()).max(0.0) + (r_cv.right() - t.right()).min(0.0);
                    let dy = (r_cv.top() + 26.0 - t.top()).max(0.0) + (r_cv.bottom() - t.bottom()).min(0.0);
                    r3 = t.translate(egui::vec2(dx, dy));
                }
                (r3, Rect::from_min_size(r3.min - egui::vec2(0.0, 26.0), egui::vec2(w, 26.0)))
            };
            self.ms.r_pip = Some(r3.union(hd));
            self.tampilan_3d(ui, frame, r3);
            // legenda 3D tidak menutupi Studio
            self.rect_vp = Rect::NOTHING;
            self.st_pip_kepala(ui, hd);
            if !self.ms.besar3 {
                // seret kepala (hanya drag: tombol di kepala tetap menerima klik)
                let rs = ui.interact(hd, ui.make_persistent_id("st-pip-seret"), egui::Sense::drag());
                // offset efektif (sesudah dijepit) saat seret dimulai + jarak kursor dari titik tekan
                if rs.drag_started() {
                    self.ms.pip_mulai = Some(r3.min - pip0);
                }
                if rs.dragged() {
                    if let (Some(o0), Some(p0), Some(p)) = (self.ms.pip_mulai, ui.input(|i| i.pointer.press_origin()), ui.input(|i| i.pointer.interact_pos())) {
                        self.ms.pip_geser = Some(o0 + (p - p0));
                    }
                }
                if rs.drag_stopped() {
                    self.ms.pip_geser = Some(r3.min - pip0);
                    self.ms.pip_mulai = None;
                }
                let dc = ui.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary) && i.pointer.interact_pos().is_some_and(|p| hd.contains(p) && p.x < hd.right() - 64.0));
                if dc {
                    self.ms.pip_geser = None;
                }
                if rs.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }
            }
            ui.painter().rect_stroke(r3, 0.0, Stroke::new(1.0, Color32::from_rgb(0x3d, 0x54, 0x88)), egui::StrokeKind::Outside);
        } else {
            let hd = Rect::from_min_size(Pos2::new(r_cv.left() + 10.0, r_cv.bottom() - 36.0), egui::vec2(220.0, 26.0));
            self.st_pip_kepala(ui, hd);
        }
        // ---- panel kanan
        ui.painter().rect_filled(r_rt, 0.0, tema::kertas());
        ui.painter().line_segment([r_rt.left_top(), r_rt.left_bottom()], Stroke::new(1.0, tema::garis()));
        {
            let strs: Vec<(String, String)> = self.str_list().iter().filter(|s| !s.usulan).map(|s| (s.id.to_string(), s.nm.clone())).collect();
            let mut ru = ui.new_child(egui::UiBuilder::new().max_rect(r_rt.shrink2(egui::vec2(8.0, 6.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            egui::ScrollArea::vertical().id_salt("st-rt").auto_shrink([false, false]).show(&mut ru, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Solid ({})", self.ms.data.l.len())).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+ Baru").clicked() {
                            aksi.push(Aksi::Baru);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.ms.cari).hint_text("Cari solid / domain…").desired_width(190.0));
                    if chip(ui, self.ms.di_sini, "Di sini", "Hanya solid yang punya string di penampang ini") {
                        self.ms.di_sini = !self.ms.di_sini;
                    }
                });
                self.st_daftar(ui, &mut aksi);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Setelan solid aktif").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled(self.ms.cur().is_some(), egui::Button::new("Hapus")).on_hover_text("Hapus solid aktif beserta stringnya").clicked() {
                            aksi.push(Aksi::Hapus);
                        }
                    });
                });
                self.ms_panel_isi(ui, &mut aksi, &strs);
            });
        }
        // ---- status
        ui.painter().rect_filled(r_st, 0.0, tema::gelap());
        {
            let q = self.pn.q.clone();
            let mut su = ui.new_child(egui::UiBuilder::new().max_rect(r_st.shrink2(egui::vec2(12.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            su.spacing_mut().item_spacing.x = 16.0;
            let tx = |t: String| RichText::new(t).size(11.5).color(TEKS_T);
            let koord = match self.ms.mouse {
                Some((p, _)) if q.m == Mode::Level => format!("E {} · N {} · RL {}", fmt_angka(p[0], 2), fmt_angka(p[1], 2), fmt_angka(q.rl, 2)),
                Some((p, _)) => {
                    let (u, nr) = (q.u(), q.nr());
                    let (e, n) = (q.e + u[0] * p[0] + nr[0] * q.off, q.n + u[1] * p[0] + nr[1] * q.off);
                    format!("Jarak {} m · RL {} · E {} · N {}", fmt_angka(p[0], 2), fmt_angka(p[1], 2), fmt_angka(e, 2), fmt_angka(n, 2))
                }
                None => "arahkan kursor ke penampang".into(),
            };
            su.label(tx(koord));
            if self.ms.mouse.is_some_and(|m| m.1.is_some()) {
                su.label(RichText::new("Snap ✓").size(11.5).color(KUNING));
            }
            su.with_layout(egui::Layout::right_to_left(egui::Align::Center), |su| {
                su.label(tx("F9 tutup · F11 layar penuh · Tab intip 3D".into()));
                su.label(tx(self.ms.cur().map(|m| m.nm.clone()).unwrap_or_else(|| "(solid baru)".into())));
                let sh = su.input(|i| i.modifiers.shift);
                su.label(tx(format!("Ortho: {}", if self.ms.sn.ortho { "aktif" } else if sh { "Shift" } else { "mati" })));
                let nm = ALAT.iter().find(|a| a.0 == self.ms.alat).map(|a| a.1.split(':').next().unwrap_or("").to_string()).unwrap_or_default();
                su.label(tx(format!("Alat: {nm}")));
            });
        }
        for a in aksi {
            self.ms_aksi_pub(a);
        }
        // panel Lapisan mengambang (isi = Project Tree)
        if self.ms.lapis {
            let mut buka = true;
            egui::Window::new("Lapisan")
                .open(&mut buka)
                .default_pos(r_cv.left_top() + egui::vec2(60.0, 40.0))
                .default_size([280.0, 420.0])
                .resizable(true)
                .show(ui.ctx(), |ui| {
                    egui::ScrollArea::vertical().id_salt("st-lapis").auto_shrink([false, false]).show(ui, |ui| { ui.push_id("st-lapis-isi", |ui| self.pohon(ui)); });
                });
            if !buka {
                self.ms.lapis = false;
            }
        }
    }

    fn st_pip_kepala(&mut self, ui: &mut egui::Ui, hd: Rect) {
        ui.painter().rect_filled(hd, egui::CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, tema::gelap());
        let mut pu = ui.new_child(egui::UiBuilder::new().max_rect(hd.shrink2(egui::vec2(8.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        pu.label(RichText::new("Intip 3D").strong().size(12.0).color(Color32::WHITE));
        pu.label(RichText::new(if self.ms.besar3 { "Tab = kembali" } else { "Tab = besar" }).size(11.0).color(Color32::from_rgb(0xc5, 0xd3, 0xea)));
        pu.with_layout(egui::Layout::right_to_left(egui::Align::Center), |pu| {
            let kb = |t: &str| egui::Button::new(RichText::new(t).size(11.0).color(Color32::WHITE)).fill(tema::p().tombol_judul[0]);
            if pu.add(kb(if self.ms.pip_min && !self.ms.besar3 { "+" } else { "−" })).on_hover_text("Kecilkan / tampilkan").clicked() {
                if self.ms.besar3 {
                    self.ms.besar3 = false;
                } else {
                    self.ms.pip_min = !self.ms.pip_min;
                }
            }
            if pu.add(kb("↺")).on_hover_text("Lihat tegak lurus penampang").clicked() {
                self.st_pandang_tegak();
            }
        });
    }

    /// `pandangTegak`: kamera menghadap bidang penampang (level: tampak atas)
    fn st_pandang_tegak(&mut self) {
        let q = self.pn.q.clone();
        let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
        if q.m == Mode::Level {
            self.kam.plunge = 89.0;
        } else {
            // pengamat di sisi −nr menghadap +nr (kiri layar = arah −u, seperti kanvas penampang)
            let nr = q.nr();
            self.kam.azimut = ((-nr[0]).atan2(-nr[1]).to_degrees() as f32 + 360.0) % 360.0;
            self.kam.plunge = 7.0;
            let r = q.nr();
            self.kam.target = glam::Vec3::new((q.e + r[0] * q.off - o[0]) as f32, (q.n + r[1] * q.off - o[1]) as f32, self.kam.target.z);
        }
    }

    /// daftar solid: ringkas satu baris, cabang di bawah induk (bisa dilipat), cari & saring "di sini"
    fn st_daftar(&mut self, ui: &mut egui::Ui, aksi: &mut Vec<Aksi>) {
        let q = self.pn.q.clone();
        let fq = self.ms.cari.trim().to_lowercase();
        let l = self.ms.data.l.clone();
        let cur = self.ms.data.cur;
        let di_sini = self.ms.di_sini;
        let here = |m: &pm::ModelS| pm::sama_kerangka(m, &q) && pm::str_di(m, &q).is_some();
        let cocok = |m: &pm::ModelS| (fq.is_empty() || m.nm.to_lowercase().contains(&fq)) && (!di_sini || here(m) || Some(m.id) == cur);
        let roots: Vec<&pm::ModelS> = l.iter().filter(|m| m.par.is_none_or(|p| !l.iter().any(|x| x.id == p))).collect();
        let mut ada = false;
        for m in roots {
            let kids: Vec<&pm::ModelS> = l.iter().filter(|k| k.par == Some(m.id)).collect();
            let kc: Vec<&pm::ModelS> = kids.iter().copied().filter(|k| cocok(k)).collect();
            if !cocok(m) && kc.is_empty() {
                continue;
            }
            ada = true;
            let op = self.ms.buka_cabang.contains(&m.id) || ((!fq.is_empty() || di_sini) && !kc.is_empty()) || kids.iter().any(|k| Some(k.id) == cur);
            self.st_baris(ui, m, 0, kids.len(), op, here(m), aksi);
            if op {
                for k in if !fq.is_empty() || di_sini { kc } else { kids } {
                    self.st_baris(ui, k, 1, 0, false, here(k), aksi);
                }
            }
        }
        if !ada {
            ui.label(RichText::new(if l.is_empty() { "Belum ada solid. Pilih alat D lalu klik titik-titik batas vein." } else { "Tidak ada solid yang cocok." }).small().color(tema::redup()));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn st_baris(&mut self, ui: &mut egui::Ui, m: &pm::ModelS, lv: usize, nk: usize, op: bool, here: bool, aksi: &mut Vec<Aksi>) {
        let on = self.ms.data.cur == Some(m.id);
        let r = self.ms.res.get(&m.id).cloned();
        let (r_b, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::click());
        let p = ui.painter_at(r_b);
        if on {
            p.rect_filled(r_b, 3.0, tema::aksen_muda());
        } else if resp.hovered() {
            p.rect_filled(r_b, 3.0, tema::belang());
        }
        let mut x = r_b.left() + 4.0 + lv as f32 * 18.0;
        if nk > 0 {
            let rt = Rect::from_center_size(Pos2::new(x + 6.0, r_b.center().y), egui::vec2(14.0, 18.0));
            tema::panah(&p, rt.center(), op, tema::redup());
            if ui.interact(rt, ui.scope_id().with(("st-tg", m.id)), egui::Sense::click()).clicked() {
                if !self.ms.buka_cabang.remove(&m.id) {
                    self.ms.buka_cabang.insert(m.id);
                }
                return;
            }
        }
        x += 14.0;
        p.rect_filled(Rect::from_center_size(Pos2::new(x + 5.0, r_b.center().y), egui::vec2(10.0, 10.0)), 2.0, c32(&m.col));
        x += 14.0;
        let nm = if nk > 0 { format!("{} +{nk} cabang", m.nm) } else { m.nm.clone() };
        p.text(Pos2::new(x, r_b.center().y), egui::Align2::LEFT_CENTER, nm, egui::FontId::proportional(12.0), tema::teks());
        let ok = r.as_ref().is_some_and(|r| r.open == 0 && r.nm == 0);
        let dot = match &r {
            None => Color32::from_gray(190),
            Some(_) if ok => Color32::from_rgb(0x2e, 0x7d, 0x32),
            Some(_) => Color32::from_rgb(0xc6, 0x28, 0x28),
        };
        p.circle_filled(Pos2::new(r_b.right() - 8.0, r_b.center().y), 4.0, dot);
        let vol = r.as_ref().map(|r| format!("{} m³", fmt_angka(r.vol.round(), 0))).unwrap_or_else(|| "–".into());
        p.text(Pos2::new(r_b.right() - 18.0, r_b.center().y), egui::Align2::RIGHT_CENTER, vol, egui::FontId::proportional(11.5), tema::redup());
        if here {
            p.text(Pos2::new(r_b.right() - 90.0, r_b.center().y), egui::Align2::RIGHT_CENTER, "●", egui::FontId::proportional(10.0), Color32::from_rgb(0xd8, 0x1b, 0x60));
        }
        let tt = match &r {
            None => "kosong".to_string(),
            Some(_) if ok => "tertutup".into(),
            Some(r) => format!("{} sisi terbuka", r.open),
        };
        let resp = resp.on_hover_text(format!("{} · {} string · {tt}{}", m.nm, m.s.len(), if m.par.is_some() { " · cabang (union ke induk)" } else { "" }));
        if resp.clicked() {
            aksi.push(Aksi::Pilih(Some(m.id)));
        }
    }

    /// lapisan Studio di atas kanvas: silang kursor, garis ukur, petunjuk alat
    fn st_lapisan(&self, ui: &egui::Ui, r_cv: Rect) {
        let p = ui.painter_at(r_cv);
        let Some(v) = self.pn.v else { return };
        let q = &self.pn.q;
        let ve = if q.m == Mode::Vertikal { self.kam.ve as f64 } else { 1.0 };
        let (w, h) = (r_cv.width() as f64, r_cv.height() as f64);
        let (ox, oy) = (r_cv.left() as f64, r_cv.top() as f64);
        let pt = |a: [f64; 2]| Pos2::new((ox + w / 2.0 + 20.0 + (a[0] - v.cx) * v.s) as f32, (oy + h / 2.0 - 12.0 - (a[1] - v.cy) * v.s * ve) as f32);
        if let Some((m, _)) = self.ms.mouse {
            if self.ms.alat != Alat::Pilih {
                let c = pt(m);
                let s = Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x1b, 0x2a, 0x4e, 0x99));
                p.line_segment([c - egui::vec2(16.0, 0.0), c + egui::vec2(16.0, 0.0)], s);
                p.line_segment([c - egui::vec2(0.0, 16.0), c + egui::vec2(0.0, 16.0)], s);
            }
        }
        if self.ms.alat == Alat::Ukur && !self.ms.mz.is_empty() {
            let mut pp = self.ms.mz.clone();
            if pp.len() < 3 {
                if let Some((m, _)) = self.ms.mouse {
                    pp.push(m);
                }
            }
            let biru = Color32::from_rgb(0x0b, 0x72, 0x85);
            let sp: Vec<Pos2> = pp.iter().map(|a| pt(*a)).collect();
            p.extend(egui::Shape::dashed_line(&sp, Stroke::new(2.0, biru), 6.0, 4.0));
            for s in &sp {
                p.circle_filled(*s, 4.0, biru);
            }
            if pp.len() >= 2 {
                let d = (pp[1][0] - pp[0][0]).hypot(pp[1][1] - pp[0][1]);
                let mid = Pos2::new((sp[0].x + sp[1].x) / 2.0 + 10.0, (sp[0].y + sp[1].y) / 2.0 - 8.0);
                let g = p.layout_no_wrap(format!("{} m", fmt_angka(d, 2)), egui::FontId::proportional(12.0), biru);
                let rr = Rect::from_min_size(mid - egui::vec2(4.0, g.size().y / 2.0 + 1.0), g.size() + egui::vec2(8.0, 2.0));
                p.rect_filled(rr, 2.0, Color32::WHITE);
                p.galley(rr.min + egui::vec2(4.0, 1.0), g, biru);
            }
        }
        // petunjuk
        // Intip 3D di kanan atas: petunjuk memakai ruang di kirinya supaya tidak tertutup
        let kanan = self.ms.r_pip.filter(|r| !self.ms.besar3 && r.left() > r_cv.center().x && r.top() < r_cv.top() + 60.0).map_or(r_cv.right(), |r| r.left());
        let ruang = r_cv.with_max_x(kanan);
        let g = p.layout(self.st_petunjuk(), egui::FontId::proportional(11.5), Color32::WHITE, (r_cv.width() * 0.6).min(ruang.width() - 32.0).max(200.0));
        let rr = Rect::from_min_size(Pos2::new(ruang.center().x - g.size().x / 2.0 - 8.0, r_cv.top() + 28.0), g.size() + egui::vec2(16.0, 8.0));
        p.rect_filled(rr, 4.0, tema::gelap().gamma_multiply(0.94));
        p.galley(rr.min + egui::vec2(8.0, 4.0), g, Color32::WHITE);
    }
}

impl App {
    /// `awalTerapkan`: setelan awal Studio untuk pemula (dari interval ≥ cut-off lubang tampil)
    pub(crate) fn st_awal(&mut self, diam: bool) -> bool {
        let r = {
            let Some(p) = self.proj.as_ref() else { return false };
            let (gc, pdh) = (self.lp("gc"), self.lp("pdh"));
            let ue = self.ue_tersimpan().map(|u| u.1);
            let (_, _, cut) = self.ue_skala();
            let o = p.origin;
            let mut seg: Vec<(&str, [f64; 3], [f64; 3], f64)> = Vec::new();
            for (di, d) in p.dataset.iter().enumerate() {
                if d.pemetaan || !self.tampil(Kunci::Dataset(di)) {
                    continue;
                }
                for h in &d.lubang {
                    if !((if h.src == "EKS" { pdh } else { gc }) && p.lap.kampanye.tampil(h, &self.kp_on)) {
                        continue;
                    }
                    for (s, w) in h.p.windows(2).enumerate() {
                        let v = match &ue {
                            None => h.au.get(s).copied(),
                            Some(m) => m.get(&h.id).and_then(|v| v.get(s)).copied(),
                        }
                        .unwrap_or(f64::NAN);
                        seg.push((h.id.as_str(), [w[0][0] + o[0], w[0][1] + o[1], w[0][2]], [w[1][0] + o[0], w[1][1] + o[1], w[1][2]], v));
                    }
                }
            }
            oreworks::penampang::setelan_awal(seg.into_iter(), cut)
        };
        let Some(r) = r else {
            if !diam {
                self.pesan = "Setelan awal butuh data bor ber-assay (interval kadar tinggi) — muat data bor dulu.".into();
            }
            return false;
        };
        let q = &mut self.pn.q;
        q.m = Mode::Vertikal;
        q.azd = r.az;
        q.e = r.e;
        q.n = r.n;
        q.off = 0.0;
        q.st = r.st;
        q.t = r.slab;
        self.kam.ve = 1.0;
        self.ms.sn.bor = true;
        self.ms.sn.titik = true;
        self.pn.v = None;
        self.pn.cache = None;
        self.pesan = format!(
            "Setelan awal: penampang az {}° (tegak lurus jurus vein ≈ {:03}°), langkah {} m, slab ±{} m, dari {} lubang kadar tinggi.{}",
            r.az,
            r.jurus as i64,
            crate::fmt_angka(r.st, 1),
            crate::fmt_angka(r.slab, 1),
            r.nl,
            if diam { " Ubah kapan saja; ↺ Setelan awal untuk mengulang." } else { "" }
        );
        true
    }
}
