//! Viewport tengah: tab (Bagi / Peta / Penampang / Grafik / Log / 3D / Sensitivitas), peta level, penampang, digitasi wilayah.
use crate::tema::*;
use crate::*;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use pso_core::ekspor::kontur_biner;
use std::hash::{Hash, Hasher};

pub const TAB: [(Vp, &str, &str); 7] = [(Vp::Bagi, "Bagi", "Ctrl+1"), (Vp::Peta, "Peta level", "Ctrl+2"), (Vp::Penampang, "Penampang", "Ctrl+3"), (Vp::Grafik, "Grafik shell", "Ctrl+4"), (Vp::Log, "Log", "Ctrl+5"), (Vp::D3, "3D", "Ctrl+6"), (Vp::Sens, "Sensitivitas NPV", "Ctrl+7")];

impl App {
    pub fn kunci_model(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        if let Some(m) = &self.s.model {
            (m.nx, m.ny, m.nz).hash(&mut h);
            for v in [m.dx, m.dy, m.dz, m.x0, m.y0, m.z0] { v.to_bits().hash(&mut h); }
            let st = (m.topo.len() / 4096).max(1);
            for v in m.topo.iter().step_by(st) { v.to_bits().hash(&mut h); }
            let st = (m.grade.len() / 4096).max(1);
            for v in m.grade.iter().step_by(st) { v.to_bits().hash(&mut h); }
        }
        self.s.hasil.as_ref().map(|x| x.detik.to_bits()).hash(&mut h);
        self.s.shell_pilih.hash(&mut h);
        (self.tema as u8, self.latar as u8, self.lap as u8, self.s.wilayah.is_some()).hash(&mut h);
        h.finish()
    }

    pub fn viewport(&mut self, ui: &mut egui::Ui) {
        let w = self.w();
        if !self.presentasi {
            ui.horizontal(|ui| {
                for (v, n, k) in TAB {
                    if ui.selectable_label(self.vp == v, self.t(n)).on_hover_text(k).clicked() { self.vp = v; }
                }
            });
            ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, w.garis));
        }
        let rect = ui.available_rect_before_wrap();
        self.vp_rect = rect;
        match self.vp {
            Vp::Bagi => {
                let (a, b) = rect.split_top_bottom_at_fraction(0.55);
                self.peta(ui, a.shrink(1.0));
                self.penampang(ui, b.shrink(1.0));
            }
            Vp::Peta => self.peta(ui, rect),
            Vp::Penampang => self.penampang(ui, rect),
            Vp::Grafik => self.grafik_shell(ui, rect),
            Vp::Log => self.log_vp(ui, rect),
            Vp::D3 => self.tampil_3d(ui, rect),
            Vp::Sens => self.grafik_sens(ui, rect),
        }
    }

    fn log_vp(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let k = self.kv();
        ui.painter().rect_filled(rect, 0.0, k.latar);
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(8.0)));
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(&mut c, |ui| {
            for (id, en) in self.s.log.clone() {
                let t = match (&en, self.bhs) { (Some(e), Bahasa::En) => e.clone(), _ => self.t(&id) };
                ui.label(RichText::new(t).monospace().color(k.teks));
            }
        });
    }

    /// Jendela tampilan tanpa model: kosong (hanya latar).
    fn kosong(&self, ui: &mut egui::Ui, rect: Rect) { ui.painter().rect_filled(rect, 0.0, self.kv().latar); }

    fn tekstur(&self, ctx: &egui::Context, nama: &str, kunci: u64, bangun: impl FnOnce() -> egui::ColorImage) -> egui::TextureHandle {
        let id = egui::Id::unique(("tex", nama));
        if let Some((k, t)) = ctx.data_mut(|d| d.get_temp::<(u64, egui::TextureHandle)>(id)) { if k == kunci { return t; } }
        let t = ctx.load_texture(nama, bangun(), if nama == "peta" { egui::TextureOptions::LINEAR } else { egui::TextureOptions::NEAREST });
        ctx.data_mut(|d| d.insert_temp(id, (kunci, t.clone())));
        t
    }

    pub fn kolom_ore_maks(&self) -> f32 {
        self.s.model.as_ref().map_or(1.0, |m| m.grade.iter().cloned().fold(0.0f32, f32::max).max(1e-6))
    }

    // ---------------- peta level ----------------
    fn peta(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let k = self.kv();
        let Some(m) = self.model_tampil() else { return self.kosong(ui, rect) };
        let resp = ui.interact(rect, egui::Id::unique("peta"), Sense::click_and_drag());
        ui.painter().rect_filled(rect, 0.0, k.latar);
        let p = ui.painter().with_clip_rect(rect);
        let (lx, ly) = (m.nx as f64 * m.dx, m.ny as f64 * m.dy);
        let fit = ((rect.width() as f64 - 40.0) / lx).min((rect.height() as f64 - 40.0) / ly).max(1e-9);
        let z = self.kam_peta.z;
        let (cx, cy) = (self.kam_peta.cx.unwrap_or(m.x0 + lx / 2.0), self.kam_peta.cy.unwrap_or(m.y0 + ly / 2.0));
        let sc = fit * z;
        let c = rect.center();
        let ke_layar = |x: f64, y: f64| Pos2::new(c.x + ((x - cx) * sc) as f32, c.y - ((y - cy) * sc) as f32);
        let ke_dunia = |q: Pos2| [cx + (q.x - c.x) as f64 / sc, cy - (q.y - c.y) as f64 / sc];
        self.peta_layar = Some((rect, [cx, cy, sc]));
        // interaksi
        if let Some(h) = resp.hover_pos() {
            let sk = ui.input(|i| i.smooth_scroll_delta.y);
            if sk != 0.0 && resp.hovered() {
                let f = (1.0 + sk as f64 * 0.0015).clamp(0.5, 2.0);
                let dw = ke_dunia(h);
                let nz = (z * f).clamp(0.2, 60.0);
                let ns = fit * nz;
                self.kam_peta.cx = Some(dw[0] - (h.x - c.x) as f64 / ns);
                self.kam_peta.cy = Some(dw[1] + (h.y - c.y) as f64 / ns);
                self.kam_peta.z = nz;
            }
            self.kursor = Some(ke_dunia(h));
        } else { self.kursor = None; }
        let geser = self.alat == AlatPeta::Geser && self.digit.is_none();
        if (geser && resp.dragged_by(egui::PointerButton::Primary)) || resp.dragged_by(egui::PointerButton::Middle) {
            let d = resp.drag_delta();
            self.kam_peta.cx = Some(cx - d.x as f64 / sc);
            self.kam_peta.cy = Some(cy + d.y as f64 / sc);
        }
        // tekstur lapisan
        self.siapkan_3d(&m);
        let kunci = self.kunci_model() ^ self.kunci_3d(); // berkas baru dimuat = peta dilukis ulang
        let (nx, ny, nz_) = (m.nx, m.ny, m.nz);
        let pil = self.s.shell_pilih;
        let lap = self.lap;
        let gmaks = self.kolom_ore_maks() as f64;
        let hasil = self.s.hasil.clone();
        // Topografi & shell: TIN ber-hillshade yang sama dengan 3D, dilihat tepat dari atas. Kadar: warna per kolom blok.
        let tex = self.tekstur(ui.ctx(), "peta", kunci, || {
            if lap != Lapisan::Kadar {
                let u = (2000 / nx.max(ny).max(1)).clamp(1, 16);
                let (ww, hh) = (nx * u * 2, ny * u * 2);
                let (sx, sy) = ((ww as f64 / lx) as f32, (hh as f64 / ly) as f32);
                return self.pemandangan(&m, &[[sx, 0.0, 0.0, -0.5], [0.0, -sy, 0.0, hh as f32 - 0.5], [0.0, 0.0, 1.0, 0.0]], ww, hh, false).gambar(2);
            }
            let lo = m.topo.iter().copied().filter(|v| v.is_finite()).fold(f64::INFINITY, f64::min);
            let sh = hasil.as_ref().and_then(|h| h.k.shell.get(pil.max(0) as usize));
            let c_all = nx * ny;
            // warna dasar per kolom blok
            let dasar: Vec<Option<Color32>> = (0..c_all).map(|cc| {
                let t = m.topo[cc];
                if !t.is_finite() { return None; }
                let mut g = 0.0f32;
                for kk in 0..nz_ { let q = cc + c_all * kk; if sh.is_none_or(|s| s.mask[q] == 0) { g = g.max(m.grade[q]); } }
                Some(ramp_kadar(g as f64 / gmaks))
            }).collect();
            // hillshade topografi (seperti tampilan DTM): topo diperhalus bilinear ke u× resolusi blok
            let u = (720 / nx.max(ny).max(1)).clamp(1, 4);
            let (wx, wy) = (nx * u, ny * u);
            let tz = |i: usize, j: usize| -> f64 { let v = m.topo[i.min(nx - 1) + nx * j.min(ny - 1)]; if v.is_finite() { v } else { lo } };
            let tinggi = |px: f64, py: f64| -> f64 {
                let (fx, fy) = ((px - 0.5).max(0.0), (py - 0.5).max(0.0));
                let (i0, j0) = (fx.floor() as usize, fy.floor() as usize);
                let (ax, ay) = (fx - i0 as f64, fy - j0 as f64);
                let a = tz(i0, j0) * (1.0 - ax) + tz(i0 + 1, j0) * ax;
                let b = tz(i0, j0 + 1) * (1.0 - ax) + tz(i0 + 1, j0 + 1) * ax;
                a * (1.0 - ay) + b * ay
            };
            let (hx, hy) = (m.dx / u as f64, m.dy / u as f64);
            let (az, alt) = (315f64.to_radians(), 45f64.to_radians()); // cahaya dari barat laut, 45°
            let mut img = egui::ColorImage::filled([wx, wy], Color32::TRANSPARENT);
            for py in 0..wy { for px in 0..wx {
                let (i, j) = (px / u, py / u);
                let Some(c) = dasar[i + nx * j] else { img[(px, wy - 1 - py)] = k.kosong; continue };
                let (gx, gy) = ((px as f64 + 0.5) / u as f64, (py as f64 + 0.5) / u as f64);
                let d = 1.0 / u as f64;
                let dzdx = (tinggi(gx + d, gy) - tinggi(gx - d, gy)) / (2.0 * hx);
                let dzdy = (tinggi(gx, gy + d) - tinggi(gx, gy - d)) / (2.0 * hy);
                let teduh = hillshade(dzdx, dzdy, az, alt);
                let f = 0.75 + 0.25 * teduh;
                let g = |v: u8| (v as f64 * f).round().clamp(0.0, 255.0) as u8;
                img[(px, wy - 1 - py)] = Color32::from_rgb(g(c.r()), g(c.g()), g(c.b()));
            } }
            img
        });
        let r = Rect::from_min_max(ke_layar(m.x0, m.y0 + ly), ke_layar(m.x0 + lx, m.y0));
        p.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        // crest shell & wilayah & sampel
        if let Some(sh) = hasil.as_ref().and_then(|h| h.k.shell.get(pil.max(0) as usize)) {
            let c_all = nx * ny;
            let id = egui::Id::unique("crest");
            let kk = (kunci, 1u8);
            let konts: std::sync::Arc<Vec<Vec<[f64; 2]>>> = match ui.ctx().data_mut(|d| d.get_temp::<((u64, u8), std::sync::Arc<Vec<Vec<[f64; 2]>>>)>(id)) {
                Some((kc, v)) if kc == kk => v,
                _ => {
                    let v: Vec<u8> = (0..c_all).map(|cc| (0..nz_).any(|q| sh.mask[cc + c_all * q] != 0) as u8).collect();
                    let a = std::sync::Arc::new(kontur_biner(&m, &v));
                    ui.ctx().data_mut(|d| d.insert_temp(id, (kk, a.clone())));
                    a
                }
            };
            for l in konts.iter() {
                let pts: Vec<Pos2> = l.iter().map(|q| ke_layar(q[0], q[1])).collect();
                p.add(egui::Shape::line(pts, Stroke::new(2.0, k.shell)));
            }
        }
        if let Some(pl) = self.s.poligon_wilayah() {
            let mut pts: Vec<Pos2> = pl.iter().map(|q| ke_layar(q[0], q[1])).collect();
            if let Some(f) = pts.first().cloned() { pts.push(f); }
            p.add(egui::Shape::line(pts, Stroke::new(2.0, k.wilayah)));
        }
        if self.l3_sampel {
            for (q, exp) in self.collar_tampil() { p.circle_filled(ke_layar(m.x0 + q[0] as f64, m.y0 + q[1] as f64), if exp { 2.4 } else { 1.3 }, if exp { Color32::from_rgb(255, 64, 217) } else { k.sampel }); }
        }
        p.rect_stroke(r, 0.0, Stroke::new(1.0, k.garis_p), egui::StrokeKind::Outside);
        // garis penampang
        if let Some((a, b)) = self.garis_pen(&m) { p.add(egui::Shape::line(vec![ke_layar(a[0], a[1]), ke_layar(b[0], b[1])], Stroke::new(1.5, k.exp))); }
        // alat wilayah (klik yang menutup poligon tidak boleh ikut mereset zoom / memindah penampang di bawah)
        let geser_awal = self.alat == AlatPeta::Geser && self.digit.is_none();
        self.interaksi_wilayah(ui, &resp, &ke_dunia, &ke_layar, &p, &k);
        // legenda & koordinat
        let ket = format!("{}   ×{:.1}", self.t(match self.lap { Lapisan::Topo => "Topografi", Lapisan::Kadar => "Kadar maks. kolom", Lapisan::Shell => "Kedalaman shell" }), z);
        p.text(rect.left_top() + Vec2::new(8.0, 6.0), egui::Align2::LEFT_TOP, ket, egui::FontId::proportional(12.0), k.teks2);
        if let Some(q) = self.kursor { p.text(rect.right_bottom() - Vec2::new(8.0, 6.0), egui::Align2::RIGHT_BOTTOM, format!("X {:.1}  Y {:.1}", q[0], q[1]), egui::FontId::monospace(11.0), k.teks2); }
        if resp.double_clicked() && geser_awal { self.kam_peta = KamPeta { z: 1.0, cx: None, cy: None }; }
        // klik peta menggeser posisi penampang
        if resp.clicked() && geser_awal {
            if let Some(h) = resp.interact_pointer_pos() { let q = ke_dunia(h); self.set_posisi_dari(&m, q); }
        }
    }

    pub fn set_posisi_dari(&mut self, m: &pso_core::model::Grid, q: [f64; 2]) {
        let i = if self.arah_ew { ((q[1] - m.y0) / m.dy).floor() } else { ((q[0] - m.x0) / m.dx).floor() };
        self.posisi = (i.max(0.0) as usize).min(self.maks_posisi());
    }

    fn garis_pen(&self, m: &pso_core::model::Grid) -> Option<([f64; 2], [f64; 2])> {
        if self.arah_ew { let y = m.y0 + (self.posisi as f64 + 0.5) * m.dy; Some(([m.x0, y], [m.x0 + m.nx as f64 * m.dx, y])) }
        else { let x = m.x0 + (self.posisi as f64 + 0.5) * m.dx; Some(([x, m.y0], [x, m.y0 + m.ny as f64 * m.dy])) }
    }

    fn interaksi_wilayah(&mut self, ui: &mut egui::Ui, resp: &egui::Response, ke_dunia: &dyn Fn(Pos2) -> [f64; 2], ke_layar: &dyn Fn(f64, f64) -> Pos2, p: &egui::Painter, k: &Kv) {
        match self.alat {
            AlatPeta::Persegi => {
                if resp.drag_started_by(egui::PointerButton::Primary) { if let Some(h) = resp.interact_pointer_pos() { self.seret_rect = Some(ke_dunia(h)); } }
                if let (Some(a), Some(h)) = (self.seret_rect, resp.hover_pos()) {
                    let b = ke_dunia(h);
                    p.rect_stroke(Rect::from_two_pos(ke_layar(a[0], a[1]), ke_layar(b[0], b[1])), 0.0, Stroke::new(1.5, k.wilayah), egui::StrokeKind::Middle);
                    if resp.drag_stopped() {
                        self.s.set_wilayah_persegi(a[0].min(b[0]), a[0].max(b[0]), a[1].min(b[1]), a[1].max(b[1]));
                        self.seret_rect = None; self.alat = AlatPeta::Geser; self.belum_simpan = true; self.cache3 = None;
                    }
                }
            }
            AlatPeta::Poligon => {
                if let Some(d) = &mut self.digit {
                    // Klik ganda = klik kedua di tempat yang sama (< 6 px, < 0,4 s). Tidak memakai double_clicked() egui:
                    // sesudah klik-klik digitasi yang cepat, egui menghitungnya sebagai klik tiga kali sehingga poligon tak tertutup.
                    let mut tutup = false;
                    if resp.clicked() { if let Some(h) = resp.interact_pointer_pos() {
                        let t = ui.input(|i| i.time);
                        if d.klik.is_some_and(|(t0, h0)| t - t0 < 0.4 && h0.distance(h) < 6.0) && d.p.len() >= 3 { tutup = true; d.klik = None; }
                        else { d.p.push(ke_dunia(h)); d.klik = Some((t, h)); }
                    } }
                    let mut pts: Vec<Pos2> = d.p.iter().map(|q| ke_layar(q[0], q[1])).collect();
                    for q in &pts { p.circle_filled(*q, 3.0, k.wilayah); }
                    if let Some(h) = resp.hover_pos() { pts.push(h); }
                    p.add(egui::Shape::line(pts, Stroke::new(1.5, k.wilayah)));
                    if tutup { self.digit_tutup(); }
                }
            }
            AlatPeta::Geser => {}
        }
    }

    // ---------------- penampang ----------------
    fn penampang(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let k = self.kv();
        let Some(m) = self.s.model.clone() else { return self.kosong(ui, rect) };
        let resp = ui.interact(rect, egui::Id::unique("pen"), Sense::click_and_drag());
        ui.painter().rect_filled(rect, 0.0, k.latar);
        let p = ui.painter().with_clip_rect(rect);
        let (n, dh, nz) = if self.arah_ew { (m.nx, m.dx, m.nz) } else { (m.ny, m.dy, m.nz) };
        let pos = self.posisi.min(self.maks_posisi());
        let lh = n as f64 * dh; let lv = nz as f64 * m.dz * self.vex;
        let fit = ((rect.width() as f64 - 60.0) / lh).min((rect.height() as f64 - 40.0) / lv).max(1e-9);
        let zz = self.kam_pen.z;
        let sc = fit * zz;
        let c = rect.center();
        let (u0, v0) = (self.kam_pen.u, self.kam_pen.v);
        let ke = |h: f64, z: f64| Pos2::new(c.x + ((h / lh - u0) * lh * sc) as f32, c.y - (((z - m.z0) / (nz as f64 * m.dz) - v0) * (nz as f64 * m.dz) * self.vex * sc) as f32);
        if resp.dragged_by(egui::PointerButton::Primary) || resp.dragged_by(egui::PointerButton::Middle) {
            let d = resp.drag_delta();
            self.kam_pen.u -= d.x as f64 / (lh * sc);
            self.kam_pen.v += d.y as f64 / (nz as f64 * m.dz * self.vex * sc);
        }
        if resp.hovered() {
            let sk = ui.input(|i| i.smooth_scroll_delta.y);
            if sk != 0.0 { self.kam_pen.z = (zz * (1.0 + sk as f64 * 0.0015).clamp(0.5, 2.0)).clamp(0.3, 40.0); }
        }
        if resp.double_clicked() { self.kam_pen = KamPen { z: 1.0, u: 0.5, v: 0.5 }; }
        let kunci = { let mut h = std::collections::hash_map::DefaultHasher::new(); (self.kunci_model(), pos, self.arah_ew).hash(&mut h); h.finish() };
        let hasil = self.s.hasil.clone(); let pilx = self.s.shell_pilih.max(0) as usize;
        let ew = self.arah_ew; let gmaks = self.kolom_ore_maks() as f64;
        let tex = self.tekstur(ui.ctx(), "pen", kunci, || {
            let mut img = egui::ColorImage::filled([n, nz], Color32::TRANSPARENT);
            let sh = hasil.as_ref().and_then(|h| h.k.shell.get(pilx));
            let c_all = m.nx * m.ny;
            for h in 0..n { for kk in 0..nz {
                let (i, j) = if ew { (h, pos) } else { (pos, h) };
                let cc = i + m.nx * j; let q = cc + c_all * kk;
                let z = m.z0 + (kk as f64 + 0.5) * m.dz;
                let col = if !(z <= m.topo[cc]) { Color32::TRANSPARENT }
                    else if sh.is_some_and(|s| s.mask[q] != 0) { k.tergali }
                    else if m.pit.as_ref().is_some_and(|p| z > p[cc]) { Color32::TRANSPARENT } // sudah tergali di pit eksisting
                    else if m.grade[q] > 0.0 { ramp_kadar(m.grade[q] as f64 / gmaks) } else { k.limbah };
                img[(h, nz - 1 - kk)] = col;
            } }
            img
        });
        let r = Rect::from_min_max(ke(0.0, m.z0 + nz as f64 * m.dz), ke(lh, m.z0));
        p.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        // garis topo
        let mut tp = vec![];
        for h in 0..n { let (i, j) = if ew { (h, pos) } else { (pos, h) }; let t = m.topo[i + m.nx * j]; if t.is_finite() { tp.push(ke((h as f64 + 0.5) * dh, t)); } }
        p.add(egui::Shape::line(tp, Stroke::new(1.5, k.topo)));
        if let Some(pit) = &m.pit {
            let pp: Vec<Pos2> = (0..n).filter_map(|h| { let (i, j) = if ew { (h, pos) } else { (pos, h) }; let z = pit[i + m.nx * j]; z.is_finite().then(|| ke((h as f64 + 0.5) * dh, z)) }).collect();
            p.add(egui::Shape::line(pp, Stroke::new(1.5, k.pit)));
        }
        p.rect_stroke(r, 0.0, Stroke::new(1.0, k.garis_p), egui::StrokeKind::Outside);
        let ket = format!("{} {} = {}   VE ×{:.1}", self.t("Penampang"), if ew { "E–W, Y" } else { "N–S, X" }, pos, self.vex);
        p.text(rect.left_top() + Vec2::new(8.0, 6.0), egui::Align2::LEFT_TOP, ket, egui::FontId::proportional(12.0), k.teks2);
        // slider posisi
        let mut c2 = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(rect.right_top() + Vec2::new(-300.0, 4.0), Vec2::new(292.0, 22.0))));
        c2.horizontal(|ui| {
            if ui.small_button(if self.arah_ew { "E–W" } else { "N–S" }).on_hover_text(self.t("Ganti arah penampang")).clicked() { self.arah_ew = !self.arah_ew; self.posisi = self.maks_posisi() / 2; }
            let mx = self.maks_posisi();
            let mut v = self.posisi;
            ui.add(egui::Slider::new(&mut v, 0..=mx).show_value(true));
            self.posisi = v;
            ui.add(egui::DragValue::new(&mut self.vex).speed(0.1).range(1.0..=10.0).prefix("VE ×"));
        });
    }
}

/// Hillshade Lambert: kecerahan 0..1 permukaan dengan gradien (dz/dx ke timur, dz/dy ke utara) untuk cahaya
/// dari azimut `az` dan ketinggian `alt` (radian).
pub fn hillshade(dzdx: f64, dzdy: f64, az: f64, alt: f64) -> f64 {
    let nrm = (dzdx * dzdx + dzdy * dzdy + 1.0).sqrt();
    let (lx, ly, lz) = (az.sin() * alt.cos(), az.cos() * alt.cos(), alt.sin());
    ((-dzdx * lx - dzdy * ly + lz) / nrm).clamp(0.0, 1.0)
}
