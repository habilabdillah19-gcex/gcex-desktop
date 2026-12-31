//! Viewport 3D: tab di atas viewport, langit gradien, render wgpu, label, kompas, skala, legenda.

use crate::tema;
use crate::ui_kanan::swatch;
use crate::{bulat_skala, fmt_angka, App, Kunci, TabVp};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use eframe::egui_wgpu::wgpu;
use oreworks::lapangan::fmk;
use oreworks::warna::col_r;

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn cf(c: [f32; 3]) -> Color32 {
    Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8)
}

/// Pita warna kadar (skala log) dari `lo` ke `hi`: dipakai legenda dan toolbar.
pub(crate) fn pita_kadar(p: &egui::Painter, r: Rect, lo: f64, hi: f64) {
    let mut m = egui::Mesh::default();
    let n = 32;
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let c = cf(col_r(lo * (hi / lo).powf(t), lo, hi));
        let x = r.left() + r.width() * t as f32;
        m.colored_vertex(egui::pos2(x, r.top()), c);
        m.colored_vertex(egui::pos2(x, r.bottom()), c);
        if i > 0 {
            let b = (i * 2) as u32;
            m.add_triangle(b - 2, b - 1, b);
            m.add_triangle(b - 1, b + 1, b);
        }
    }
    p.add(m);
}

impl App {
    fn bar_tab(&mut self, ui: &mut egui::Ui, r: Rect) {
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, tema::toolbar());
        p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, tema::garis()));
        let mut x = r.left();
        let tab = [(Some(TabVp::Tiga), "3D", ""), (Some(TabVp::Penampang), "Penampang", "Penampang vertikal 2D"), (Some(TabVp::Level), "Peta level", "Irisan horizontal pada RL"), (Some(TabVp::Studio), "Studio", "Studio Pemodelan (F9): digitasi wireframe gaya CAD"), (Some(TabVp::Peta), "Studio Pemetaan", "Studio Pemetaan (F8): digitasi pemetaan di plan 2D"), (Some(TabVp::Tabel), "Tabel atribut", "Tabel penuh: cari, urut, ekspor CSV")];
        for (i, (t, nm, tip)) in tab.iter().enumerate() {
            let w = 28.0 + p.layout_no_wrap(crate::bahasa::t(nm), tema::tebal(12.5), Color32::WHITE).size().x;
            let rt = Rect::from_min_size(egui::pos2(x, r.top()), egui::vec2(w, r.height()));
            let aktif = *t == Some(self.tab_vp);
            let f = if aktif { tema::tebal(12.5) } else { egui::FontId::proportional(12.5) };
            if aktif {
                p.rect_filled(rt, 0.0, tema::kertas());
                p.line_segment([rt.left_bottom(), rt.right_bottom()], Stroke::new(2.0, tema::aksen()));
            }
            let warna = if aktif { tema::p().aksen_teks } else if t.is_some() { tema::redup() } else { Color32::from_rgb(0xa0, 0xa6, 0xad).gamma_multiply(if tema::p().gelap_mode() { 0.6 } else { 1.0 }) };
            p.text(rt.center(), egui::Align2::CENTER_CENTER, crate::bahasa::t(nm), f, warna);
            let mut resp = ui.interact(rt, ui.scope_id().with(("tabvp", i)), egui::Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, aktif, crate::bahasa::t(nm)));
            if !tip.is_empty() {
                resp = resp.on_hover_text(*tip);
            }
            if let (true, Some(t)) = (resp.clicked(), t) {
                self.tab_vp = *t;
                match t {
                    TabVp::Penampang => self.pn.q.m = oreworks::penampang::Mode::Vertikal,
                    TabVp::Level => self.pn.q.m = oreworks::penampang::Mode::Level,
                    _ => {}
                }
                self.kotor = true;
            }
            p.line_segment([rt.right_top(), rt.right_bottom()], Stroke::new(1.0, tema::garis()));
            x += w;
        }
        // tombol Maksimalkan viewport (Ctrl+Shift+F)
        let rm = Rect::from_min_max(egui::pos2(r.right() - 192.0, r.top() + 3.0), egui::pos2(r.right() - 166.0, r.bottom() - 3.0));
        let maks = self.ux.maks.is_some();
        let rs = ui.interact(rm, ui.scope_id().with("maks"), egui::Sense::click()).on_hover_text(if maks { "Kembalikan panel (Ctrl+Shift+F)" } else { "Maksimalkan viewport: sembunyikan panel kiri & kanan (Ctrl+Shift+F)" });
        if maks || rs.hovered() {
            p.rect_filled(rm, 3.0, if maks { tema::aksen_muda() } else { tema::kertas() });
        }
        tema::gambar(&p, Rect::from_center_size(rm.center(), egui::Vec2::splat(13.0)), tema::Ikon::Layar, if maks { tema::p().aksen_teks } else { tema::teks() });
        if rs.clicked() {
            self.maks_set(None);
        }
        // tombol Belah 3D | Penampang
        let rb = Rect::from_min_max(egui::pos2(r.right() - 160.0, r.top() + 3.0), egui::pos2(r.right() - 8.0, r.bottom() - 3.0));
        let resp = ui.interact(rb, ui.scope_id().with("belah"), egui::Sense::click()).on_hover_text("Bagi tampilan: 3D di kiri, penampang 2D di kanan");
        if self.belah {
            p.rect(rb, 3.0, tema::aksen_muda(), Stroke::new(1.0, tema::aksen()), egui::StrokeKind::Inside);
        } else if resp.hovered() {
            p.rect_filled(rb, 3.0, tema::kertas());
        }
        p.text(rb.center(), egui::Align2::CENTER_CENTER, crate::bahasa::t("Belah 3D | Penampang"), egui::FontId::proportional(12.0), if self.belah { tema::p().aksen_teks } else { tema::teks() });
        if resp.clicked() {
            self.belah = !self.belah;
            if self.belah {
                self.tab_vp = TabVp::Tiga;
            }
            self.kotor = true;
        }
    }

    pub(crate) fn viewport(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        let semua = ui.max_rect();
        // mode presentasi: tanpa bilah tab
        let (r_tab, rect) = if self.ux.pres { (Rect::NOTHING, semua) } else { semua.split_top_bottom_at_y(semua.top() + 28.0) };
        if !self.ux.pres {
            self.bar_tab(ui, r_tab);
        }
        self.kursor = None;
        match self.tab_vp {
            TabVp::Tiga if self.belah && self.proj.is_some() => {
                let (a, b) = rect.split_left_right_at_x(rect.center().x);
                self.tampilan_3d(ui, frame, a);
                self.kanvas_penampang(ui, b.with_min_x(b.left() + 1.0));
                ui.painter().line_segment([b.left_top(), b.left_bottom()], Stroke::new(1.0, tema::garis()));
            }
            TabVp::Tiga => self.tampilan_3d(ui, frame, rect),
            TabVp::Penampang | TabVp::Level => {
                self.rect_vp = Rect::NOTHING;
                self.kanvas_penampang(ui, rect);
            }
            TabVp::Studio => {
                self.rect_vp = Rect::NOTHING;
                self.tab_studio(ui, frame, rect);
            }
            TabVp::Peta => {
                self.rect_vp = Rect::NOTHING;
                self.tab_studio_peta(ui, frame, rect);
            }
            TabVp::Tabel => {
                self.rect_vp = Rect::NOTHING;
                self.tab_tabel(ui, rect);
            }
        }
    }

    pub(crate) fn tampilan_3d(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, rect: Rect) {
        self.rect_vp = rect;
        let resp = ui.interact(rect, ui.scope_id().with("vp3d"), egui::Sense::click_and_drag());
        let p = ui.painter_at(rect);

        // langit gradien (di bawah render 3D yang latarnya transparan)
        let mut m = egui::Mesh::default();
        for (pos, c) in [(rect.left_top(), tema::langit_atas()), (rect.right_top(), tema::langit_atas()), (rect.right_bottom(), tema::langit_bawah()), (rect.left_bottom(), tema::langit_bawah())] {
            m.colored_vertex(pos, c);
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        p.add(m);

        let mulai = self.layar_mulai(ui, rect);
        if self.proj.is_none() {
            if mulai {
                return;
            }
            let t = if self.membuka { "Membuka project…" } else { "Buka berkas .owproj (Ctrl+O) atau seret ke jendela ini" };
            p.text(rect.center(), egui::Align2::CENTER_CENTER, crate::bahasa::t(t), egui::FontId::proportional(15.0), tema::redup());
            return;
        }

        // input kamera
        let (mod_shift, scroll, zoom) = ui.input(|i| (i.modifiers.shift, i.smooth_scroll_delta.y, i.zoom_delta()));
        let fm_alat = self.fm.dig || self.fm.geom.is_some();
        let alat = self.pl.alat.is_some() || self.st.gambar || fm_alat || self.sl.tarik;
        if resp.dragged_by(egui::PointerButton::Primary) && !mod_shift && !alat {
            let d = resp.drag_delta();
            self.kam.orbit(d.x, d.y);
            self.kotor = true;
        } else if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) || (resp.dragged_by(egui::PointerButton::Primary) && mod_shift && !alat) {
            let d = resp.drag_delta();
            self.kam.geser(d.x, d.y, rect.height());
            self.kotor = true;
        }
        if resp.hovered() {
            if scroll != 0.0 {
                self.kam.zoom(scroll * 1.5);
                self.kotor = true;
            }
            if zoom != 1.0 {
                self.kam.jarak = (self.kam.jarak / zoom).clamp(0.5, 1e6);
                self.kotor = true;
            }
        }
        if self.flt.gambar.is_some() {
            self.gambar_poligon_input(ui, &resp, rect);
        } else if self.sl.tarik {
            let jangkau = self.batas_tampil().map(|(a, b)| (b - a).length()).unwrap_or(1000.0);
            let pt = p.clone();
            self.sl_tarik_input(ui, rect, jangkau, &pt);
        } else if self.st.gambar {
            let jangkau = self.batas_tampil().map(|(a, b)| (b - a).length()).unwrap_or(1000.0);
            let pt = p.clone();
            self.st_gambar_input(ui, rect, jangkau, &pt);
        } else if fm_alat {
        } else if alat {
            let jangkau = self.batas_tampil().map(|(a, b)| (b - a).length()).unwrap_or(1000.0);
            self.alat_plan_input(ui, &resp, rect, jangkau);
        } else if self.georef.pick.is_some() && resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let jangkau = self.batas_tampil().map(|(a, b)| (b - a).length()).unwrap_or(1000.0);
                let w = self.gr_titik(pos, rect, jangkau);
                self.gr_ambil(w);
            }
        } else if self.st.ambil && resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let jangkau = self.batas_tampil().map(|(a, b)| (b - a).length()).unwrap_or(1000.0);
                let w = self.titik_drape(pos, rect, jangkau);
                self.st_ambil(w);
            }
        } else if resp.double_clicked() {
            let jangkau = self.batas_tampil().map(|(a, b)| (b - a).length()).unwrap_or(1000.0);
            if !resp.interact_pointer_pos().is_some_and(|pos| self.gis_klik_ganda(pos, rect, jangkau)) {
                self.pas();
            }
        }

        let jangkau = self.batas_tampil().map(|(a, b)| (b - a).length()).unwrap_or(1000.0);
        let ppp = ui.ctx().pixels_per_point();
        let Some(rs) = frame.wgpu_render_state() else { return };
        let Some(mut r) = self.r.take() else { return };
        self.render_ke(&mut r, rs, &p, rect, ppp, jangkau);
        self.r = Some(r);
        if self.label {
            self.gambar_label(&p, rect, jangkau);
        }
        if self.belah || (self.pn.di_3d && self.pn.siap) {
            self.bidang_di_3d(&p, rect, jangkau);
        }
        self.sl_semua_3d(&p, rect, jangkau);
        self.poligon_di_3d(&p, rect, jangkau);
        self.plan_di_3d(&p, rect, jangkau);
        self.ms_di_3d(&p, rect, jangkau);
        self.im_di_3d(&p, rect, jangkau);
        if self.fm.dig {
            self.fm_dig_input(ui, &resp, rect, jangkau, &p);
        } else if self.fm.geom.is_some() {
            self.fm_geom_input(ui, rect, jangkau, &p);
        }
        if !fm_alat && !alat && self.flt.gambar.is_none() && self.georef.pick.is_none() && !self.st.ambil {
            self.hv_menu(&resp, rect, jangkau);
            if !self.hv_hover(&resp, rect, jangkau, &p) {
                self.gis_hover(ui, &resp, rect, jangkau, &p);
            }
        }
        // Intip 3D Studio (kecil): tanpa kompas & batang skala
        if self.tab_vp != TabVp::Studio || self.ms.besar3 {
            self.gizmo(&p, rect);
            self.skala_bar(&p, rect);
        }
        let sibuk = self.sibuk();
        if sibuk > 0 {
            p.text(rect.left_top() + egui::vec2(12.0, 10.0), egui::Align2::LEFT_TOP, crate::bahasa::t(&format!("Membangun {sibuk} objek…")), egui::FontId::proportional(12.5), tema::redup());
        }
    }

    fn render_ke(&mut self, r: &mut oreworks::render3d::Renderer, rs: &eframe::egui_wgpu::RenderState, p: &egui::Painter, rect: Rect, ppp: f32, jangkau: f32) {
        r.ppp = ppp;
        let klip = self.sl_klip();
        if klip != r.klip {
            r.klip = klip;
            self.kotor = true;
        }
        let (w, h) = ((rect.width() * ppp).round().max(1.0) as u32, (rect.height() * ppp).round().max(1.0) as u32);
        if r.atur_ukuran(&rs.device, w, h) || self.tex.is_none() {
            if let Some(view) = r.hasil_view.as_ref() {
                let mut er = rs.renderer.write();
                match self.tex {
                    Some(id) => er.update_egui_texture_from_wgpu_texture(&rs.device, view, wgpu::FilterMode::Linear, id),
                    None => self.tex = Some(er.register_native_texture(&rs.device, view, wgpu::FilterMode::Linear)),
                }
            }
            self.kotor = true;
        }
        self.ot_perbarui(r, rs, p.ctx(), rect.height(), rect.width() / rect.height().max(1.0), jangkau);
        if self.kotor || self.minta_png {
            let t0 = std::time::Instant::now();
            let mut daftar = Vec::new();
            for (k, it) in &self.item {
                if !self.tampil(*k) {
                    continue;
                }
                daftar.extend(it.mesh.iter());
                if self.garis_sumber {
                    if let Some(g) = &it.garis {
                        daftar.push(g);
                    }
                }
            }
            daftar.extend(self.ot.mesh());
            if self.minta_png {
                self.minta_png = false;
                r.latar = [0.871, 0.886, 0.902, 1.0];
                r.gambar(&rs.device, &rs.queue, &self.kam, jangkau, &daftar);
                let data = r.baca(&rs.device, &rs.queue);
                r.latar = [0.0; 4];
                if let Some((bw, bh, px)) = data {
                    let nama = format!("{}.png", self.proj.as_ref().map(|p| p.nama.as_str()).unwrap_or("oreworks"));
                    if let Some(f) = rfd::FileDialog::new().set_file_name(nama).add_filter("PNG", &["png"]).save_file() {
                        self.pesan = match image::save_buffer(&f, &px, bw, bh, image::ColorType::Rgba8) {
                            Ok(()) => format!("Gambar disimpan: {}", f.display()),
                            Err(e) => format!("Gagal menyimpan gambar: {e}"),
                        };
                    }
                }
            }
            r.angkat = if tema::p().gelap_mode() { tema::TERANG_MIN as f32 / 255.0 } else { 0.0 };
            r.gambar(&rs.device, &rs.queue, &self.kam, jangkau, &daftar);
            r.angkat = 0.0; // simpan PNG & Intip 3D berlatar terang: warna asli
            self.lama_render = t0.elapsed();
            self.kotor = false;
        }
        if let Some(id) = self.tex {
            p.image(id, rect, Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
    }

    fn gambar_label(&self, p: &egui::Painter, rect: Rect, jangkau: f32) {
        let vp = self.kam.view_proj(rect.width() / rect.height(), jangkau);
        let mut terpakai: Vec<Rect> = Vec::new();
        let mut n = 0;
        // struktur dulu (prioritas), lalu sisanya
        let mut kunci: Vec<&Kunci> = self.item.keys().filter(|k| self.tampil(**k)).collect();
        kunci.sort_by_key(|k| match k {
            Kunci::Struktur(_) => 0,
            Kunci::Fitur(_) => 1,
            Kunci::Titik(_) => 2,
            _ => 3,
        });
        for k in kunci {
            let it = &self.item[k];
            let hindari = matches!(k, Kunci::Gis(_) | Kunci::Titik(_) | Kunci::Fitur(_));
            for lb in &it.label {
                if n >= 4000 {
                    return;
                }
                let c = vp * glam::Vec4::new(lb.pos[0], lb.pos[1], lb.pos[2], 1.0);
                if c.w <= 0.0 {
                    continue;
                }
                let (x, y, z) = (c.x / c.w, c.y / c.w, c.z / c.w);
                if !(-1.0..=1.0).contains(&x) || !(-1.0..=1.0).contains(&y) || !(0.0..=1.0).contains(&z) {
                    continue;
                }
                let pos = egui::pos2(rect.left() + (x * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - y * 0.5) * rect.height());
                let font = egui::FontId::proportional(11.5);
                if hindari {
                    let g = p.layout_no_wrap(lb.teks.clone(), font.clone(), Color32::BLACK);
                    let rr = egui::Align2::LEFT_BOTTOM.anchor_size(pos + egui::vec2(4.0, -2.0), g.size()).expand(1.0);
                    if terpakai.iter().any(|t| t.intersects(rr)) {
                        continue;
                    }
                    terpakai.push(rr);
                }
                tema::teks_halo(p, pos + egui::vec2(4.0, -2.0), egui::Align2::LEFT_BOTTOM, &lb.teks, font, c32(lb.warna));
                n += 1;
            }
        }
    }

    /// klik = titik poligon (bidang datar setinggi pusat pandangan); klik ganda / Enter = selesai, Esc = batal,
    /// Backspace = hapus titik terakhir (`F2.draw`)
    fn gambar_poligon_input(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: Rect) {
        let Some(o) = self.proj.as_ref().map(|p| p.origin) else { return };
        if resp.clicked() || resp.double_clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let jangkau = self.batas_tampil().map(|(a, b)| (b - a).length()).unwrap_or(1000.0);
                let inv = self.kam.view_proj(rect.width() / rect.height(), jangkau).inverse();
                let x = (pos.x - rect.left()) / rect.width() * 2.0 - 1.0;
                let y = 1.0 - (pos.y - rect.top()) / rect.height() * 2.0;
                let a = inv * glam::Vec4::new(x, y, 0.0, 1.0);
                let b = inv * glam::Vec4::new(x, y, 1.0, 1.0);
                let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
                let zt = self.kam.target.z;
                if (b.z - a.z).abs() > 1e-9 {
                    let t = (zt - a.z) / (b.z - a.z);
                    if t > 0.0 {
                        let q = a + (b - a) * t;
                        let g = self.flt.gambar.as_mut().unwrap();
                        g.push([q.x as f64 + o[0], q.y as f64 + o[1], zt as f64 + o[2]]);
                    }
                }
            }
        }
        if resp.double_clicked() {
            // titik kembar dari klik ganda
            if let Some(g) = self.flt.gambar.as_mut() {
                g.pop();
                if g.len() > 1 {
                    let (a, b) = (g[g.len() - 1], g[g.len() - 2]);
                    if (a[0] - b[0]).hypot(a[1] - b[1]) < 0.5 {
                        g.pop();
                    }
                }
            }
            self.selesai_gambar();
        }
        if ui.ctx().memory(|m| m.focused().is_none()) {
            let (enter, esc, bs) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::Backspace)));
            if enter {
                self.selesai_gambar();
            } else if esc {
                self.flt.gambar = None;
            } else if bs {
                if let Some(g) = self.flt.gambar.as_mut() {
                    g.pop();
                }
            }
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }

    /// Garis poligon filter (di atas segalanya, seperti `depthTest:false` HTML) + poligon yang sedang digambar.
    fn poligon_di_3d(&self, p: &egui::Painter, rect: Rect, jangkau: f32) {
        let Some(o) = self.proj.as_ref().map(|p| p.origin) else { return };
        if self.f2.poly.iter().all(|q| !q.on) && self.flt.gambar.is_none() {
            return;
        }
        let vp = self.kam.view_proj(rect.width() / rect.height(), jangkau);
        let ke = |e: f64, n: f64, z: f64| -> Option<egui::Pos2> {
            let c = vp * glam::Vec4::new((e - o[0]) as f32, (n - o[1]) as f32, (z - o[2]) as f32, 1.0);
            (c.w > 0.0).then(|| egui::pos2(rect.left() + (c.x / c.w * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - c.y / c.w * 0.5) * rect.height()))
        };
        for q in self.f2.poly.iter().filter(|q| q.on) {
            let z = q.z.unwrap_or(o[2]);
            let mut t: Vec<egui::Pos2> = q.pts.iter().filter_map(|a| ke(a[0], a[1], z)).collect();
            if t.len() == q.pts.len() && t.len() >= 2 {
                t.push(t[0]);
                let c = oreworks::lapangan::hex_rgb(&q.col).unwrap_or([255, 109, 0]);
                p.add(egui::Shape::line(t, egui::Stroke::new(2.0, c32(c))));
            }
        }
        if let Some(g) = &self.flt.gambar {
            let t: Vec<egui::Pos2> = g.iter().filter_map(|a| ke(a[0], a[1], a[2])).collect();
            let c = Color32::from_rgb(0xff, 0x6d, 0x00);
            for q in &t {
                p.circle_filled(*q, 3.0, c);
            }
            if t.len() >= 2 {
                p.add(egui::Shape::line(t, egui::Stroke::new(2.0, c)));
            }
            tema::teks_halo(p, rect.center_bottom() - egui::vec2(0.0, 40.0), egui::Align2::CENTER_BOTTOM, &format!("Gambar poligon: {} titik · klik ganda / Enter = selesai · Esc = batal · Backspace = hapus titik terakhir", g.len()), egui::FontId::proportional(12.5), tema::teks());
        }
    }

    fn gizmo(&self, p: &egui::Painter, rect: Rect) {
        let c = rect.left_bottom() + egui::vec2(60.0, -60.0);
        let rad = 46.0;
        let isi = if tema::p().gelap_mode() { tema::seksi().gamma_multiply(0.9) } else { Color32::from_rgba_unmultiplied(214, 228, 244, 225) };
        p.circle(c, rad, isi, Stroke::new(1.0, Color32::from_rgb(150, 165, 185)));
        let (ka, at) = (self.kam.kanan(), self.kam.atas());
        let ke_layar = |v: glam::Vec3| egui::vec2(v.dot(ka), -v.dot(at));
        // lingkaran horizontal
        let ring: Vec<Pos2> = (0..=48)
            .map(|i| {
                let a = i as f32 / 48.0 * std::f32::consts::TAU;
                c + ke_layar(glam::Vec3::new(a.cos(), a.sin(), 0.0)) * (rad - 12.0)
            })
            .collect();
        p.add(egui::Shape::line(ring, Stroke::new(1.0, Color32::from_rgb(120, 135, 155))));
        let sumbu = [
            (glam::Vec3::Y, "U", Color32::from_rgb(200, 40, 40)),
            (-glam::Vec3::Y, "S", tema::teks()),
            (glam::Vec3::X, "T", tema::teks()),
            (-glam::Vec3::X, "B", tema::teks()),
            (glam::Vec3::Z, "Z", Color32::from_rgb(230, 120, 20)),
        ];
        for (v, nm, w) in sumbu {
            let d = ke_layar(v) * (rad - 12.0);
            let tebal = if nm == "U" || nm == "Z" { 2.0 } else { 1.0 };
            p.line_segment([c, c + d], Stroke::new(tebal, w));
            p.text(c + d * 1.22, egui::Align2::CENTER_CENTER, crate::bahasa::arah(nm), egui::FontId::proportional(11.5), w);
        }
        p.circle_filled(c, 2.5, tema::teks());
    }

    fn skala_bar(&self, p: &egui::Painter, rect: Rect) {
        let m_px = self.kam.m_per_px(rect.height());
        let n = bulat_skala(m_px / (0.0254 / 96.0));
        let maks = 115.0 * m_px;
        let mut l = 10f32.powf(maks.log10().floor());
        for k in [5.0, 2.0, 1.0] {
            if l * k <= maks {
                l *= k;
                break;
            }
        }
        let wpx = l / m_px;
        let x0 = rect.left() + 130.0;
        let y0 = rect.bottom() - 30.0;
        p.text(egui::pos2(x0, y0 - 16.0), egui::Align2::LEFT_BOTTOM, crate::bahasa::t(&format!("Skala ≈ 1 : {}", fmt_angka(n as f64, 0))), egui::FontId::proportional(11.5), tema::teks());
        for i in 0..4 {
            let r = Rect::from_min_size(egui::pos2(x0 + wpx * i as f32 / 4.0, y0 - 5.0), egui::vec2(wpx / 4.0, 5.0));
            p.rect_filled(r, 0.0, if i % 2 == 0 { tema::teks() } else { Color32::WHITE });
        }
        p.rect_stroke(Rect::from_min_size(egui::pos2(x0, y0 - 5.0), egui::vec2(wpx, 5.0)), 0.0, Stroke::new(1.0, tema::teks()), egui::StrokeKind::Middle);
        p.text(egui::pos2(x0, y0 + 2.0), egui::Align2::CENTER_TOP, "0", egui::FontId::proportional(11.0), tema::teks());
        let lt = if l >= 1.0 { fmt_angka(l as f64, 0) } else { fmt_angka(l as f64, 2) };
        p.text(egui::pos2(x0 + wpx, y0 + 2.0), egui::Align2::CENTER_TOP, format!("{lt} m"), egui::FontId::proportional(11.0), tema::teks());
        p.text(egui::pos2(x0 + wpx + 26.0, y0 + 2.0), egui::Align2::LEFT_TOP, crate::bahasa::t("di pusat pandangan (perspektif)"), egui::FontId::proportional(10.5), tema::redup());
    }

    pub(crate) fn panel_legenda(&mut self, ctx: &egui::Context) {
        let Some(pr) = self.proj.clone() else { return };
        if !self.legenda || !self.rect_vp.is_positive() {
            return;
        }
        let layar = ctx.content_rect();
        let off = egui::vec2(self.rect_vp.right() - layar.right() - 12.0, self.rect_vp.bottom() - layar.bottom() - 12.0);
        let mut tutup = false;
        egui::Area::new(egui::Id::unique("legenda")).anchor(egui::Align2::RIGHT_BOTTOM, off).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::new().fill(tema::kertas()).stroke(Stroke::new(1.0, tema::garis())).corner_radius(4.0).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                ui.set_width(228.0);
                ui.spacing_mut().item_spacing.y = 3.0;
                // kepala navy bergaris aksen (Block Model `#tpLeg .tplg-t`)
                let hd = Rect::from_min_size(ui.cursor().min - egui::vec2(8.0, 8.0), egui::vec2(244.0, 28.0));
                ui.painter().rect_filled(hd, egui::CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, tema::gelap());
                ui.painter().line_segment([hd.left_bottom(), hd.right_bottom()], Stroke::new(2.0, tema::aksen()));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Legenda").strong().size(12.5).color(tema::teks_gelap()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Label::new(RichText::new("×").size(14.0).color(tema::teks_gelap())).sense(egui::Sense::click())).on_hover_text("Tutup legenda").clicked() {
                            tutup = true;
                        }
                    });
                });
                ui.add_space(6.0);
                let sub = |ui: &mut egui::Ui, t: &str| {
                    ui.add_space(3.0);
                    ui.label(RichText::new(t).size(11.5).strong().color(tema::teks()));
                };
                let lap = &pr.lap;
                let bor = self.lp("bor") && pr.dataset.iter().enumerate().any(|(i, d)| !d.pemetaan && self.on_(Kunci::Dataset(i)));
                if bor {
                    let (lo, hi, cut) = self.ue_skala();
                    sub(ui, &format!("Lubang bor · {}", self.ue_nama_satuan()));
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 12.0), egui::Sense::hover());
                    pita_kadar(ui.painter(), r, lo, hi);
                    let (rt, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 12.0), egui::Sense::hover());
                    let g = (lo * hi).sqrt();
                    let fm = oreworks::unsur::fmt;
                    let t3 = if cut > g { cut } else { (g * hi).sqrt() };
                    // 4 tik rata kiri–kanan (`.tk` flex space-between di HTML)
                    for (i, t) in [format!("≤{}", fm(lo)), fm(g), fm(t3), format!("≥{}", fm(hi))].into_iter().enumerate() {
                        let f = i as f32 / 3.0;
                        let al = if f <= 0.0 { egui::Align2::LEFT_TOP } else if f >= 1.0 { egui::Align2::RIGHT_TOP } else { egui::Align2::CENTER_TOP };
                        ui.painter().text(egui::pos2(rt.left() + rt.width() * f, rt.top()), al, t, egui::FontId::proportional(10.5), tema::teks());
                    }
                    swatch(ui, Color32::from_rgb(184, 184, 184), &format!("GC < {} / tanpa assay", fm(lo)));
                    swatch(ui, Color32::from_rgb(38, 38, 38), &format!("Eksplorasi < {} / tanpa assay", fm(lo)));
                    let kp = &lap.kampanye;
                    sub(ui, &kp.judul_warna());
                    if kp.cw_m != "kp" {
                        for (c, t) in kp.item_legenda() {
                            swatch(ui, c32(c), &t);
                        }
                    } else {
                        for (i, c) in kp.list.iter().enumerate() {
                            if self.kp_on.get(i).copied().unwrap_or(false) {
                                swatch(ui, c32(c.col), &c.nm);
                            }
                        }
                    }
                }
                let pl: Vec<&oreworks::plan::Plan> = self.pl.list.iter().filter(|q| q.on).collect();
                if !pl.is_empty() {
                    sub(ui, "Plan bor");
                    for q in pl {
                        swatch(ui, c32(oreworks::lapangan::hex_rgb(&q.col).unwrap_or([255, 109, 0])), &format!("{} · {} lubang", q.nm, q.rows.len()));
                    }
                }
                let wf: Vec<usize> = (0..pr.wireframe.len()).filter(|i| self.tampil(Kunci::Wireframe(*i))).collect();
                if !wf.is_empty() {
                    sub(ui, "Wireframe geologi");
                    for i in wf.iter().take(12) {
                        swatch(ui, c32(pr.wireframe[*i].warna), &pr.wireframe[*i].nm);
                    }
                }
                let mut lain: Vec<(Color32, String)> = Vec::new();
                for (i, s) in pr.permukaan.iter().enumerate() {
                    if self.tampil(Kunci::Permukaan(i)) {
                        lain.push((c32(s.warna), s.nm.clone()));
                    }
                }
                for (i, o) in lap.orto.iter().enumerate() {
                    if self.tampil(Kunci::Orto(i)) {
                        lain.push((Color32::from_rgb(120, 140, 110), format!("Ortofoto · {}", o.nm)));
                    }
                }
                let n_str = (0..lap.struktur.len()).filter(|i| self.tampil(Kunci::Struktur(*i))).count();
                if n_str > 0 {
                    lain.push((Color32::from_rgb(200, 60, 60), format!("Bidang struktur ({n_str})")));
                }
                let mut jenis: Vec<&str> = Vec::new();
                for (i, f) in lap.pemetaan.fitur.iter().enumerate() {
                    if self.tampil(Kunci::Fitur(i)) && !jenis.contains(&f.k.as_str()) {
                        jenis.push(f.k.as_str());
                    }
                }
                for k in jenis {
                    let (nm, _, c) = fmk(k);
                    lain.push((c32(oreworks::lapangan::hex_rgb(c).unwrap_or([128, 128, 128])), format!("Pemetaan · {nm}")));
                }
                for (i, t) in lap.gis.iter().enumerate() {
                    if self.tampil(Kunci::Gis(i)) {
                        lain.push((c32(t.col), format!("GIS · {}", t.nm)));
                    }
                }
                if !lain.is_empty() {
                    sub(ui, "Lapisan lain");
                    for (c, t) in lain.iter().take(14) {
                        swatch(ui, *c, t);
                    }
                }
            });
        });
        if tutup {
            self.legenda = false;
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    /// ujung pita sama dengan warna lubang bor pada batas bawah dan batas atas skala
    #[test]
    fn pita_kadar_berujung_di_batas_skala() {
        let ctx = egui::Context::default();
        let r = Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(80.0, 8.0));
        let out = ctx.run_ui(egui::RawInput::default(), |ui| pita_kadar(ui.painter(), r, 0.1, 3.0));
        let m = out.shapes.iter().find_map(|s| if let egui::Shape::Mesh(m) = &s.shape { Some(m.clone()) } else { None }).unwrap();
        let (a, z) = (m.vertices.first().unwrap(), m.vertices.last().unwrap());
        assert_eq!((a.pos, a.color), (r.left_top(), cf(col_r(0.1, 0.1, 3.0))));
        assert_eq!((z.pos, z.color), (r.right_bottom(), cf(col_r(3.0, 0.1, 3.0))));
        assert_ne!(a.color, z.color);
    }
}
