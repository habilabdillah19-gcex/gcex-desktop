//! Fitur pemetaan: digitasi di 3D (`fmDigSet`, `fmSnap`, `fmFinish`), buat dari pick-up, daftar fitur per jenis /
//! layer (panel Data HTML), formulir atribut (`fmEdit`) dan edit bentuk di 3D (`fmHandles`).

use crate::ui_pemetaan::c32;
use crate::{App, Kunci};
use eframe::egui;
use egui::{Color32, RichText};
use oreworks::pemetaan as fm;
use serde_json::{json, Value as J};

pub enum AksiF {
    Dig(bool),
    Selesai,
    Urung,
    DariPf,
    Sesi,
    On(Vec<usize>, bool),
    Atribut(usize),
    Bentuk(usize),
    Zoom(Vec<usize>),
    Hapus(Vec<usize>),
    GantiLayer(Vec<usize>, String),
    Ekspor(&'static str),
    DxBaca,
    DxImpor,
    DxBatal,
    DrpSemua,
}

fn hari_ini() -> String {
    crate::ui_impor::waktu_iso()[..10].to_string()
}

impl App {
    pub(crate) fn fm_f(&self) -> Vec<J> {
        self.proj.as_ref().and_then(|p| p.lap.pemetaan.mentah.get("F")).and_then(|v| v.as_array()).cloned().unwrap_or_default()
    }

    /// `fmZref`: RL bidang datar bila tidak menempel ke apa pun
    fn fm_zref(&self) -> f64 {
        if let Some(l) = self.fm.cur.last() {
            return l[2];
        }
        let mut zs: Vec<f64> = Vec::new();
        let pm = self.proj.as_ref().map(|p| &p.lap.pemetaan);
        if let Some(pm) = pm {
            for (i, t) in pm.titik.iter().enumerate() {
                if self.on_(Kunci::Titik(i)) {
                    zs.extend(t.p.iter().map(|q| q.1[2]));
                }
            }
        }
        zs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if zs.is_empty() {
            let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
            self.kam.target.z as f64 + o[2]
        } else {
            zs[zs.len() >> 1]
        }
    }

    /// `fmSnap`: titik pick-up / verteks terdekat (≤ 14 px), lalu topografi, lalu bidang datar RL `zr`
    pub(crate) fn fm_snap(&self, pos: egui::Pos2, rect: egui::Rect, jangkau: f32, zr: f64, skip: Option<usize>) -> Option<([f64; 3], String)> {
        let p = self.proj.as_ref()?;
        let o = p.origin;
        let vp = self.kam.view_proj(rect.width() / rect.height(), jangkau);
        let ke = |q: [f64; 3]| {
            let c = vp * glam::Vec4::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32, 1.0);
            (c.w > 0.0 && c.z / c.w <= 1.0).then(|| egui::pos2(rect.left() + (c.x / c.w * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - c.y / c.w * 0.5) * rect.height()))
        };
        if self.fm.sn_p {
            let mut best = 14f32;
            let mut res = None;
            let mut uji = |q: [f64; 3]| {
                if let Some(s) = ke(q) {
                    let d = s.distance(pos);
                    if d < best {
                        best = d;
                        res = Some(q);
                    }
                }
            };
            let pm = &p.lap.pemetaan;
            if self.lp("fmp") {
                for (i, t) in pm.titik.iter().enumerate() {
                    if self.on_(Kunci::Titik(i)) {
                        t.p.iter().for_each(|q| uji(q.1));
                    }
                }
            }
            if self.lp("fm") {
                for (i, f) in pm.fitur.iter().enumerate() {
                    if self.on_(Kunci::Fitur(i)) {
                        for (j, q) in f.pts.iter().enumerate() {
                            if self.fm.geom == Some(i) && skip == Some(j) {
                                continue;
                            }
                            uji(*q);
                        }
                    }
                }
            }
            self.fm.cur.iter().for_each(|q| uji(*q));
            if let Some(q) = res {
                return Some((q, "titik pick-up / verteks".into()));
            }
        }
        let inv = vp.inverse();
        let x = (pos.x - rect.left()) / rect.width() * 2.0 - 1.0;
        let y = 1.0 - (pos.y - rect.top()) / rect.height() * 2.0;
        let a = inv * glam::Vec4::new(x, y, 0.0, 1.0);
        let b = inv * glam::Vec4::new(x, y, 1.0, 1.0);
        let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
        if self.fm.sn_t {
            let abs = |v: glam::Vec3| [v.x as f64 + o[0], v.y as f64 + o[1], v.z as f64 + o[2]];
            if let Some(q) = self.drape_sekarang().potong_sinar(abs(a), abs(b)) {
                return Some((q, "topografi".into()));
            }
        }
        let z = (zr - o[2]) as f32;
        if (b.z - a.z).abs() < 1e-9 {
            return None;
        }
        let t = (z - a.z) / (b.z - a.z);
        if t < 0.0 {
            return None;
        }
        let q = a + (b - a) * t;
        Some(([q.x as f64 + o[0], q.y as f64 + o[1], zr], format!("bidang datar RL {}", oreworks::komposit::to_fixed_s(zr, 1))))
    }

    fn fm_set_dig(&mut self, on: bool) {
        if on && self.fm.geom.is_some() {
            self.fm.geom = None;
        }
        if on {
            self.pl.alat = None;
            self.st.gambar = false;
            self.st.ambil = false;
        }
        self.fm.dig = on;
        self.fm.cur.clear();
        self.fm.dig_pesan.clear();
    }

    /// `fmFinish`
    fn fm_selesai(&mut self) {
        if !self.fm.dig {
            return;
        }
        let k = self.fm.k.clone();
        let g = fm::fmk(&k).2;
        let mut p: Vec<[f64; 3]> = Vec::new();
        for q in &self.fm.cur {
            if p.last().is_none_or(|l| ((l[0] - q[0]).powi(2) + (l[1] - q[1]).powi(2) + (l[2] - q[2]).powi(2)).sqrt() > 1e-3) {
                p.push(*q);
            }
        }
        let min = match g {
            "poly" => 3,
            "pt" => 1,
            _ => 2,
        };
        if p.len() < min {
            self.fm.dig_pesan = if g == "poly" { "Poligon butuh minimal 3 titik.".into() } else { "Garis butuh minimal 2 titik.".into() };
            return;
        }
        self.fm.cur.clear();
        self.fm_buat(&k, vec![p]);
    }

    /// `fmNew` untuk satu atau beberapa fitur (titik dari pick-up), lalu buka atributnya
    fn fm_buat(&mut self, k: &str, daftar: Vec<Vec<[f64; 3]>>) -> Vec<usize> {
        let grp = self.fm.grp.clone();
        let hari = hari_ini();
        let mut idx = Vec::new();
        self.fm_ubah(|j| {
            for p in &daftar {
                idx.push(fm::fitur_baru(j, k, p, &grp, &hari));
            }
        });
        if let Some(&i) = idx.last() {
            self.fm_buka_atribut(i);
        }
        idx
    }

    pub(crate) fn fm_buka_atribut(&mut self, i: usize) {
        self.fm.edit = Some(i);
        let f = self.fm_f().get(i).cloned().unwrap_or(J::Null);
        let s = &mut self.fm;
        s.pesan_at.clear();
        s.pre = f["a"]["pre"].as_str().map(String::from).unwrap_or_else(|| format!("{}-", oreworks::plan::teks(&f["nm"])));
        s.st = "1".into();
        let ivm = f["ivm"].as_f64().unwrap_or(0.0);
        s.iv_l = if ivm > 0.0 { oreworks::bor::js_angka(ivm) } else { "1".into() };
        let ivn = f["ivn"].as_f64().unwrap_or(0.0);
        let niv = f["iv"].as_array().map(|a| a.len()).unwrap_or(0);
        s.iv_n = if ivn > 0.0 { oreworks::bor::js_angka(ivn) } else if niv > 0 { niv.to_string() } else { "4".into() };
        s.els = self.proj.as_ref().map(|p| p.lap.pemetaan.unsur.join(", ")).unwrap_or_default();
    }

    /// input viewport saat digitasi aktif
    pub(crate) fn fm_dig_input(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, jangkau: f32, painter: &egui::Painter) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        let (enter, esc, bs, hover, t) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::Backspace), i.pointer.hover_pos(), i.time));
        let fokus = ui.ctx().memory(|m| m.focused().is_some());
        if !fokus {
            if enter {
                self.fm_selesai();
            } else if esc {
                self.fm_set_dig(false);
                return;
            } else if bs {
                self.fm.cur.pop();
            }
        }
        if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                if t - self.fm.klik_akhir < 0.3 && !self.fm.cur.is_empty() {
                    self.fm.klik_akhir = 0.0;
                    self.fm_selesai();
                } else {
                    self.fm.klik_akhir = t;
                    match self.fm_snap(pos, rect, jangkau, self.fm_zref(), None) {
                        Some((q, _)) => {
                            self.fm.cur.push(q);
                            self.fm.dig_pesan.clear();
                            if fm::fmk(&self.fm.k).2 == "pt" {
                                self.fm_selesai();
                            }
                        }
                        None => self.fm.dig_pesan = "Tidak mengenai titik pick-up / permukaan. Klik lebih dekat ke titik.".into(),
                    }
                }
            }
        }
        // garis sementara + penanda snap
        let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
        let vp = self.kam.view_proj(rect.width() / rect.height(), jangkau);
        let ke = |q: [f64; 3]| {
            let c = vp * glam::Vec4::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32, 1.0);
            (c.w > 0.0).then(|| egui::pos2(rect.left() + (c.x / c.w * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - c.y / c.w * 0.5) * rect.height()))
        };
        let col = c32(fm::fmk(&self.fm.k).3);
        let mut ss: Vec<egui::Pos2> = self.fm.cur.iter().filter_map(|q| ke(*q)).collect();
        if fm::fmk(&self.fm.k).2 == "poly" && ss.len() > 2 {
            ss.push(ss[0]);
        }
        painter.add(egui::Shape::line(ss.clone(), egui::Stroke::new(2.0, col)));
        for s in &ss {
            painter.circle_filled(*s, 3.5, Color32::from_rgb(0x11, 0x11, 0x11));
        }
        let mut hud = String::new();
        if let Some(h) = hover.filter(|h| rect.contains(*h)) {
            if let Some((q, how)) = self.fm_snap(h, rect, jangkau, self.fm_zref(), None) {
                if let Some(s) = ke(q) {
                    let c = if how == "topografi" { Color32::from_rgb(0x12, 0xb8, 0x86) } else if how.starts_with("titik") { Color32::from_rgb(0xfa, 0xb0, 0x05) } else { Color32::from_rgb(0x86, 0x8e, 0x96) };
                    painter.circle_filled(s, 6.0, c);
                }
                hud = format!("Snap: {how} · E {} · N {} · RL {}", oreworks::komposit::to_fixed_s(q[0], 1), oreworks::komposit::to_fixed_s(q[1], 1), oreworks::komposit::to_fixed_s(q[2], 1));
            }
        }
        let nm = fm::fmk(&self.fm.k).1;
        let t1 = format!("Digitasi {nm}: klik titik di 3D (menempel ke titik pick-up / verteks terdekat ≤ 14 px). Enter / klik ganda = selesai · Backspace = hapus titik terakhir · Esc = batal.");
        painter.text(rect.center_top() + egui::vec2(0.0, 40.0), egui::Align2::CENTER_TOP, t1, egui::FontId::proportional(12.5), Color32::from_rgb(0xc9, 0x2a, 0x2a));
        let t2 = if self.fm.dig_pesan.is_empty() { hud } else { self.fm.dig_pesan.clone() };
        painter.text(rect.center_top() + egui::vec2(0.0, 58.0), egui::Align2::CENTER_TOP, t2, egui::FontId::proportional(12.5), Color32::from_rgb(0x33, 0x33, 0x33));
    }

    /// input viewport saat edit bentuk: seret verteks putih, klik titik kuning (tengah segmen) = tambah, Shift+klik = hapus
    pub(crate) fn fm_geom_input(&mut self, ui: &egui::Ui, rect: egui::Rect, jangkau: f32, painter: &egui::Painter) {
        let Some(fi) = self.fm.geom else { return };
        let Some(f) = self.fm_f().get(fi).cloned() else {
            self.fm.geom = None;
            return;
        };
        let k = fm::kunci(&f);
        let g = fm::fmk(&k).2;
        let mut p = fm::pts(&f);
        let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
        let vp = self.kam.view_proj(rect.width() / rect.height(), jangkau);
        let ke = |q: [f64; 3]| {
            let c = vp * glam::Vec4::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32, 1.0);
            (c.w > 0.0 && c.z / c.w <= 1.0).then(|| egui::pos2(rect.left() + (c.x / c.w * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - c.y / c.w * 0.5) * rect.height()))
        };
        let mids = |p: &[[f64; 3]]| -> Vec<(usize, [f64; 3])> {
            if g == "pt" {
                return vec![];
            }
            let mut o: Vec<(usize, [f64; 3])> = (1..p.len()).map(|i| (i, [0, 1, 2].map(|k| (p[i - 1][k] + p[i][k]) / 2.0))).collect();
            if g == "poly" && p.len() > 2 {
                o.push((p.len(), [0, 1, 2].map(|k| (p[p.len() - 1][k] + p[0][k]) / 2.0)));
            }
            o
        };
        let (tekan, lepas, pos, shift, esc) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released(), i.pointer.interact_pos(), i.modifiers.shift, i.key_pressed(egui::Key::Escape)));
        if esc && ui.ctx().memory(|m| m.focused().is_none()) {
            self.fm.geom = None;
            self.fm.drag = None;
            return;
        }
        let min = match g {
            "poly" => 3,
            "pt" => 1,
            _ => 2,
        };
        let mut ubah = false;
        if tekan {
            if let Some(m) = pos.filter(|q| rect.contains(*q) && ui.ctx().layer_id_at(*q) == Some(ui.layer_id())) {
                let mut bi = None;
                let mut bd = 12f32;
                for (i, q) in p.iter().enumerate() {
                    if let Some(s) = ke(*q) {
                        if s.distance(m) < bd {
                            bd = s.distance(m);
                            bi = Some(i);
                        }
                    }
                }
                if let (Some(i), true) = (bi, shift) {
                    if p.len() <= min {
                        self.fm.dig_pesan = format!("Titik minimal {min}.");
                    } else {
                        p.remove(i);
                        ubah = true;
                    }
                } else if bi.is_none() {
                    let mut mb = None;
                    let mut md = 10f32;
                    for (i, q) in mids(&p) {
                        if let Some(s) = ke(q) {
                            if s.distance(m) < md {
                                md = s.distance(m);
                                mb = Some((i, q));
                            }
                        }
                    }
                    if let Some((i, q)) = mb {
                        p.insert(i, q);
                        self.fm.drag = Some(i);
                        self.fm_ubah(|j| fm::set_pts(&mut j["F"][fi], &p));
                    }
                } else {
                    self.fm.drag = bi;
                }
            }
        }
        if let (Some(d), Some(m)) = (self.fm.drag, pos) {
            if d < p.len() {
                if let Some((q, _)) = self.fm_snap(m, rect, jangkau, p[d][2], Some(d)) {
                    if q != p[d] {
                        p[d] = q;
                        // pindah tanpa menyusun ulang interval (dilakukan saat lepas)
                        if let Some(pr) = self.proj.as_mut() {
                            let pr = std::sync::Arc::make_mut(pr);
                            if let Some(ff) = pr.lap.pemetaan.mentah["F"].get_mut(fi) {
                                fm::set_pts(ff, &p);
                            }
                            if let Some(ff) = pr.lap.pemetaan.fitur.get_mut(fi) {
                                ff.pts = p.clone();
                            }
                            self.item.remove(&Kunci::Fitur(fi));
                            self.kotor = true;
                        }
                    }
                }
            }
            if lepas {
                self.fm.drag = None;
                ubah = true;
            }
        }
        if ubah {
            self.fm_ubah(|j| {
                fm::set_pts(&mut j["F"][fi], &p);
                fm::geom_done(&mut j["F"][fi]);
            });
        }
        // gambar pegangan
        let mut ln: Vec<egui::Pos2> = p.iter().filter_map(|q| ke(*q)).collect();
        if g == "poly" && ln.len() > 2 {
            ln.push(ln[0]);
        }
        let kuning = Color32::from_rgb(0xfc, 0xc4, 0x19);
        painter.add(egui::Shape::line(ln, egui::Stroke::new(2.0, kuning)));
        for (_, q) in mids(&p) {
            if let Some(s) = ke(q) {
                painter.circle_filled(s, 4.0, kuning);
            }
        }
        for q in &p {
            if let Some(s) = ke(*q) {
                painter.circle(s, 5.5, Color32::WHITE, egui::Stroke::new(1.0, Color32::from_gray(60)));
            }
        }
        let nm = oreworks::plan::teks(&f["nm"]);
        painter.text(rect.center_top() + egui::vec2(0.0, 40.0), egui::Align2::CENTER_TOP, format!("Edit bentuk {nm}: seret titik putih untuk memindah (menempel ke titik pick-up terdekat, lalu ke permukaan) · klik titik kuning di tengah segmen untuk menambah titik · Shift+klik titik putih untuk menghapus · Esc / ✓ Selesai untuk keluar."), egui::FontId::proportional(12.0), Color32::from_rgb(0x33, 0x33, 0x33));
        if !self.fm.dig_pesan.is_empty() {
            painter.text(rect.center_top() + egui::vec2(0.0, 58.0), egui::Align2::CENTER_TOP, &self.fm.dig_pesan, egui::FontId::proportional(12.0), Color32::from_rgb(0xc6, 0x28, 0x28));
        }
    }

    /// bagian panel: 2 · Digitasi dan 3 · daftar fitur (panel Data HTML)
    pub(crate) fn panel_fitur(&mut self, ui: &mut egui::Ui, aksi: &mut Vec<AksiF>) {
        let pf = self.proj.as_ref().and_then(|p| p.lap.pemetaan.mentah.get("pf")).and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let ff = self.fm_f();
        let on: Vec<bool> = (0..ff.len()).map(|i| self.on_(Kunci::Fitur(i))).collect();
        let warna: Vec<[u8; 3]> = self.proj.as_ref().map(|p| p.lap.pemetaan.fitur.iter().map(|f| p.lap.pemetaan.warna(f)).collect()).unwrap_or_default();
        let sesi = self.proj.as_ref().and_then(|p| p.lap.pemetaan.mentah.get("sesi")).cloned().unwrap_or(json!({}));
        let s = &mut self.fm;
        ui.add_space(8.0);
        ui.label(RichText::new("2 · Digitasi").strong());
        ui.horizontal(|ui| {
            ui.label("Kategori");
            let lama = s.k.clone();
            egui::ComboBox::from_id_salt("fmk").width(230.0).selected_text(fm::fmk(&s.k).1).show_ui(ui, |ui| {
                for (k, nm, g, _, _) in fm::FMK {
                    ui.selectable_value(&mut s.k, k.to_string(), format!("{nm} ({})", match g { "pt" => "titik", "poly" => "poligon", _ => "garis" }));
                }
            });
            if s.k != lama && s.dig {
                s.cur.clear();
            }
        });
        ui.horizontal(|ui| {
            ui.label("Menempel ke");
            ui.toggle_value(&mut s.sn_p, "◉ Pick-up").on_hover_text("Klik dekat titik pick-up → titik ikut pick-up");
            ui.toggle_value(&mut s.sn_t, "Topografi").on_hover_text("Titik jatuh di permukaan topografi (bila tidak ada, desain pit)");
        });
        let saran: Vec<String> = {
            let mut g: Vec<String> = Vec::new();
            for f in ff.iter().filter(|f| fm::kunci(f) == s.k) {
                let v = if s.k == "pol" { fm::fm_code(f) } else { oreworks::plan::teks(&f["a"]["grup"]) };
                if !v.is_empty() && !g.contains(&v) && !f["a"]["grup"].is_null() | (s.k == "pol") {
                    g.push(v);
                }
            }
            g
        };
        ui.horizontal(|ui| {
            ui.label("Layer");
            ui.add(egui::TextEdit::singleline(&mut s.grp).desired_width(150.0).hint_text("(tanpa layer)"));
            if !saran.is_empty() {
                egui::ComboBox::from_id_salt("fmgrpl").width(20.0).selected_text("").show_ui(ui, |ui| {
                    for g in &saran {
                        if ui.selectable_label(s.grp == *g, g).clicked() {
                            s.grp = g.clone();
                        }
                    }
                });
            }
            let t = oreworks::plan::teks(&sesi["tgl"]);
            let lab = [if t.len() >= 10 { format!("{}/{}", &t[8..10], &t[5..7]) } else { String::new() }, oreworks::plan::teks(&sesi["geolog"]), oreworks::plan::teks(&sesi["lokasi"])].into_iter().filter(|x| !x.is_empty() && x != "null").collect::<Vec<_>>().join(" · ");
            if ui.button(if lab.is_empty() { "Sesi".to_string() } else { format!("Sesi · {lab}") }).on_hover_text("Sesi lapangan: tanggal, geolog, lokasi — otomatis masuk ke setiap fitur baru").clicked() {
                aksi.push(AksiF::Sesi);
            }
        });
        ui.label(RichText::new("Fitur baru masuk ke layer ini. Vein / poligon / channel dengan layer yang sama dikelompokkan jadi satu.").small().color(Color32::GRAY));
        ui.horizontal(|ui| {
            let b = if s.dig { egui::Button::new(RichText::new("✎ Digit di 3D").color(Color32::WHITE)).fill(Color32::from_rgb(0xc9, 0x2a, 0x2a)) } else { egui::Button::new("✎ Digit di 3D") };
            if ui.add(b).clicked() {
                aksi.push(AksiF::Dig(!s.dig));
            }
            if ui.button("✓ Selesai").clicked() {
                aksi.push(AksiF::Selesai);
            }
            if ui.button("↶").on_hover_text("Hapus titik terakhir").clicked() {
                aksi.push(AksiF::Urung);
            }
            if ui.button("✕").on_hover_text("Batal").clicked() {
                aksi.push(AksiF::Dig(false));
            }
        });
        ui.label(RichText::new(if s.dig { "Klik titik di 3D · Enter / klik ganda = selesai · Backspace = hapus titik terakhir · Esc = batal." } else { "Klik ✎ untuk mulai mendigit. Tombol aktif: titik menempel ke pick-up terdekat dan/atau ke permukaan topografi. Keduanya mati = bidang datar di RL titik sebelumnya." }).small().color(Color32::GRAY));
        ui.horizontal(|ui| {
            ui.label("atau dari pick-up");
            let nm = pf.get(s.pf_sel).map(|f| oreworks::plan::teks(&f["nm"])).unwrap_or_default();
            egui::ComboBox::from_id_salt("fmpsel").width(110.0).selected_text(nm).show_ui(ui, |ui| {
                for (i, f) in pf.iter().enumerate() {
                    ui.selectable_value(&mut s.pf_sel, i, oreworks::plan::teks(&f["nm"]));
                }
            });
            ui.label("nomor");
            ui.add(egui::TextEdit::singleline(&mut s.rng).desired_width(80.0).hint_text("1-12, kode:VN")).on_hover_text("Kosong = semua titik. Contoh: 1-12; 15; kode:VN");
            if ui.button("Buat").clicked() {
                aksi.push(AksiF::DariPf);
            }
        });
        if !s.dig_pesan.is_empty() && !s.dig {
            ui.label(RichText::new(&s.dig_pesan).small().color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28))));
        }
        // ---- 3 · daftar fitur (panel Data HTML)
        ui.add_space(8.0);
        ui.label(RichText::new("3 · Repositori data pemetaan").strong());
        let tot = ff.len();
        let ringkas = if tot == 0 {
            "Belum ada fitur. Digit di 3D atau buat dari nomor titik pick-up.".to_string()
        } else {
            let parts: Vec<String> = fm::FMK.iter().filter_map(|k| { let n = ff.iter().filter(|f| fm::kunci(f) == k.0).count(); (n > 0).then(|| format!("{n} {}", k.1.to_lowercase())) }).collect();
            format!("{tot} fitur: {}", parts.join(", "))
        };
        ui.label(RichText::new(ringkas).small().color(Color32::GRAY));
        ui.add(egui::TextEdit::singleline(&mut s.cari).hint_text("Cari nama, layer, Sample_ID…").desired_width(f32::INFINITY));
        let q = s.cari.to_lowercase();
        let geom = s.geom;
        for (k, nm, g, c, _) in fm::FMK {
            let semua: Vec<usize> = (0..ff.len()).filter(|&i| fm::kunci(&ff[i]) == k).collect();
            let sel: Vec<usize> = semua
                .into_iter()
                .filter(|&i| {
                    if q.is_empty() {
                        return true;
                    }
                    let f = &ff[i];
                    let sid: Vec<String> = f["iv"].as_array().map(|a| a.iter().map(|v| oreworks::plan::teks(&v["sid"])).collect()).unwrap_or_default();
                    format!("{} {} {} {}", oreworks::plan::teks(&f["nm"]), fm::fm_grp(f), oreworks::plan::teks(&f["a"]["sid"]), sid.join(" ")).to_lowercase().contains(&q)
                })
                .collect();
            if sel.is_empty() {
                continue;
            }
            let id = ui.make_persistent_id(("fmk_l", k));
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
                .show_header(ui, |ui| {
                    let mut o = sel.iter().any(|&i| on[i]);
                    if ui.checkbox(&mut o, "").changed() {
                        aksi.push(AksiF::On(sel.clone(), o));
                    }
                    let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 2.0, c32(c));
                    ui.label(RichText::new(nm).strong());
                    ui.label(RichText::new(sel.len().to_string()).small().color(Color32::GRAY));
                })
                .body(|ui| {
                    let mut grup: Vec<(String, Vec<usize>)> = Vec::new();
                    for &i in &sel {
                        let gn = fm::fm_grp(&ff[i]);
                        match grup.iter_mut().find(|x| x.0 == gn) {
                            Some(x) => x.1.push(i),
                            None => grup.push((gn, vec![i])),
                        }
                    }
                    for (gn, l2) in grup {
                        let len: f64 = l2.iter().map(|&i| match g { "poly" => fm::fm_area(&ff[i]), "pt" => 0.0, _ => fm::fm_len(&ff[i]) }).sum();
                        let info = match g {
                            "poly" => format!(" · {} m²", oreworks::struktur::js_round(len)),
                            "pt" => String::new(),
                            _ => format!(" · {} m", oreworks::komposit::to_fixed_s(len, 1)),
                        };
                        let gid = ui.make_persistent_id(("fmg_l", k, &gn));
                        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), gid, !q.is_empty())
                            .show_header(ui, |ui| {
                                let mut o = l2.iter().any(|&i| on[i]);
                                if ui.checkbox(&mut o, "").changed() {
                                    aksi.push(AksiF::On(l2.clone(), o));
                                }
                                let w = warna.get(l2[0]).copied().unwrap_or([128; 3]);
                                let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                                ui.painter().rect_filled(r, 2.0, Color32::from_rgb(w[0], w[1], w[2]));
                                ui.label(&gn);
                                ui.label(RichText::new(format!("{}{info}", l2.len())).small().color(Color32::GRAY));
                                if ui.small_button("Lihat").on_hover_text("Arahkan kamera ke layer").clicked() {
                                    aksi.push(AksiF::Zoom(l2.clone()));
                                }
                                let did = ui.make_persistent_id(("fmg_rn", k, &gn));
                                let mut rn: Option<String> = ui.data(|d| d.get_temp(did));
                                if let Some(t) = rn.as_mut() {
                                    let r = ui.add(egui::TextEdit::singleline(t).desired_width(80.0));
                                    if r.lost_focus() {
                                        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                            aksi.push(AksiF::GantiLayer(l2.clone(), t.trim().to_string()));
                                        }
                                        rn = None;
                                    } else {
                                        r.request_focus();
                                    }
                                    ui.data_mut(|d| match &rn {
                                        Some(t) => { d.insert_temp(did, t.clone()); }
                                        None => { d.remove::<String>(did); }
                                    });
                                } else if ui.small_button("✎").on_hover_text("Ganti nama layer").clicked() {
                                    let awal = regex::Regex::new(r"^[^:]+: ").unwrap().replace(&gn, "").replace("(tanpa layer)", "").replace("(tanpa kode)", "");
                                    ui.data_mut(|d| d.insert_temp(did, awal));
                                }
                                if ui.add(egui::Button::new(RichText::new("✕").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).small()).on_hover_text("Hapus seluruh layer").clicked() {
                                    aksi.push(AksiF::Hapus(l2.clone()));
                                }
                            })
                            .body(|ui| {
                                for &i in &l2 {
                                    let f = &ff[i];
                                    ui.horizontal(|ui| {
                                        let mut o = on[i];
                                        if ui.checkbox(&mut o, "").changed() {
                                            aksi.push(AksiF::On(vec![i], o));
                                        }
                                        let nmf = oreworks::plan::teks(&f["nm"]);
                                        if ui.add(egui::Label::new(&nmf).sense(egui::Sense::click())).on_hover_text(info_fitur(f)).clicked() {
                                            aksi.push(AksiF::Atribut(i));
                                        }
                                        let cnt = match g {
                                            "pt" => {
                                                let sid = oreworks::plan::teks(&f["a"]["sid"]);
                                                if !sid.is_empty() && sid != nmf && !f["a"]["sid"].is_null() { sid } else { String::new() }
                                            }
                                            "poly" => format!("{} m²", oreworks::struktur::js_round(fm::fm_area(f))),
                                            _ => format!("{} m{}", oreworks::komposit::to_fixed_s(fm::fm_len(f), 1), if k == "ch" { format!(" · {} smp", f["iv"].as_array().map(|a| a.len()).unwrap_or(0)) } else { String::new() }),
                                        };
                                        ui.label(RichText::new(cnt).small().color(Color32::GRAY));
                                        if ui.small_button("✎").on_hover_text("Atribut").clicked() {
                                            aksi.push(AksiF::Atribut(i));
                                        }
                                        if ui.add(egui::Button::new("✥").small().selected(geom == Some(i))).on_hover_text("Edit bentuk di 3D").clicked() {
                                            aksi.push(AksiF::Bentuk(i));
                                        }
                                        if ui.small_button("Lihat").clicked() {
                                            aksi.push(AksiF::Zoom(vec![i]));
                                        }
                                        if ui.add(egui::Button::new(RichText::new("✕").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).small()).clicked() {
                                            aksi.push(AksiF::Hapus(vec![i]));
                                        }
                                    });
                                }
                            });
                    }
                });
        }
        ui.add_space(8.0);
        ui.label(RichText::new("4 · Ekspor").strong());
        ui.horizontal_wrapped(|ui| {
            if ui.button("Channel → CSV bor (4 file)").on_hover_text("Format seperti data pemboran: Collar, Survey, Assay, Geologi").clicked() {
                aksi.push(AksiF::Ekspor("ch"));
            }
            if ui.button("Channel → Data bor (dataset)").on_hover_text("Tampilkan channel sebagai lubang di 3D dan pakai di Analisis").clicked() {
                aksi.push(AksiF::Ekspor("ds"));
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Grab CSV").clicked() {
                aksi.push(AksiF::Ekspor("grab"));
            }
            if ui.button("Fitur CSV").clicked() {
                aksi.push(AksiF::Ekspor("fitur"));
            }
            if ui.button("Semua fitur .str").clicked() {
                aksi.push(AksiF::Ekspor("str"));
            }
        });
    }

    pub(crate) fn fm_aksi(&mut self, aksi: Vec<AksiF>) {
        let tanya = |t: String| std::env::var_os("OW_UJI_EKSPOR").is_some() || rfd::MessageDialog::new().set_title("Pemetaan").set_description(t).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
        for a in aksi {
            match a {
                AksiF::Dig(on) => self.fm_set_dig(on),
                AksiF::Selesai => {
                    if self.fm.geom.is_some() {
                        self.fm.geom = None;
                    } else {
                        self.fm_selesai();
                    }
                }
                AksiF::Urung => {
                    self.fm.cur.pop();
                }
                AksiF::Sesi => {
                    let s = self.proj.as_ref().and_then(|p| p.lap.pemetaan.mentah.get("sesi")).cloned().unwrap_or(json!({}));
                    let t = |k: &str| s.get(k).map(oreworks::plan::teks).filter(|x| !x.is_empty()).unwrap_or_default();
                    self.fm.ss = [if t("tgl").is_empty() { hari_ini() } else { t("tgl") }, t("geolog"), t("lokasi")];
                    self.fm.sesi_buka = true;
                }
                AksiF::DariPf => {
                    let pf = self.proj.as_ref().and_then(|p| p.lap.pemetaan.mentah.get("pf")).and_then(|v| v.as_array()).cloned().unwrap_or_default();
                    let Some(f) = pf.get(self.fm.pf_sel) else {
                        self.fm.dig_pesan = "Impor titik pick-up dulu.".into();
                        continue;
                    };
                    let p = f["P"].as_array().cloned().unwrap_or_default();
                    match fm::pilih_pickup(&p, &self.fm.rng) {
                        Err(e) => self.fm.dig_pesan = e,
                        Ok(q) => {
                            let k = self.fm.k.clone();
                            let g = fm::fmk(&k).2;
                            let xyz = |r: &J| {
                                let b = fm::baris(r);
                                [b.1, b.2, b.3]
                            };
                            if g == "pt" {
                                let idx = self.fm_buat(&k, q.iter().map(|r| vec![xyz(r)]).collect());
                                if k == "grab" {
                                    self.fm_ubah(|j| {
                                        for (i, r) in idx.iter().zip(&q) {
                                            let id = fm::baris(r).0;
                                            if !id.is_empty() {
                                                j["F"][*i]["a"]["sid"] = json!(id);
                                            }
                                        }
                                    });
                                }
                            } else if q.len() < if g == "poly" { 3 } else { 2 } {
                                self.fm.dig_pesan = "Titik terlalu sedikit.".into();
                            } else {
                                self.fm.dig_pesan.clear();
                                self.fm_buat(&k, vec![q.iter().map(xyz).collect()]);
                            }
                        }
                    }
                }
                AksiF::On(l, o) => {
                    for i in l {
                        self.on.insert(Kunci::Fitur(i), o);
                    }
                    self.kotor = true;
                }
                AksiF::Atribut(i) => self.fm_buka_atribut(i),
                AksiF::Bentuk(i) => {
                    if self.fm.dig {
                        self.fm_set_dig(false);
                    }
                    self.fm.geom = if self.fm.geom == Some(i) { None } else { Some(i) };
                    self.fm.dig_pesan.clear();
                    if self.fm.geom.is_some() {
                        let p = fm::pts(&self.fm_f()[i]);
                        self.fm_zoom(&p);
                    }
                }
                AksiF::Zoom(l) => {
                    let ff = self.fm_f();
                    let p: Vec<[f64; 3]> = l.iter().flat_map(|&i| fm::pts(&ff[i])).collect();
                    self.fm_zoom(&p);
                }
                AksiF::Hapus(l) => {
                    let ff = self.fm_f();
                    let t = if l.len() == 1 { format!("Hapus {} \"{}\"?", fm::fmk(&fm::kunci(&ff[l[0]])).1, oreworks::plan::teks(&ff[l[0]]["nm"])) } else { format!("Hapus layer \"{}\" beserta {} fitur di dalamnya?", fm::fm_grp(&ff[l[0]]), l.len()) };
                    if tanya(t) {
                        let mut l = l.clone();
                        l.sort_unstable_by(|a, b| b.cmp(a));
                        self.fm.edit = None;
                        self.fm.geom = None;
                        self.bt_catat(l.iter().filter_map(|&i| ff.get(i).map(|f| (i, oreworks::batal::Isi::Fitur(f.clone())))).collect());
                        self.fm_ubah(|j| {
                            let a = j["F"].as_array_mut().unwrap();
                            for i in &l {
                                a.remove(*i);
                            }
                        });
                    }
                }
                AksiF::Ekspor(k) => self.fm_ekspor(k),
                AksiF::DxBaca => self.fm_dx_baca(),
                AksiF::DrpSemua => self.fm_drp_semua(),
                AksiF::DxImpor => self.fm_dx_terapkan(),
                AksiF::DxBatal => {
                    self.fm.dx = None;
                    self.fm.dx_pesan = vec![("Impor DXF dibatalkan.".into(), 0)];
                }
                AksiF::GantiLayer(l, v) => {
                    self.fm_ubah(|j| {
                        for i in &l {
                            let f = &mut j["F"][*i];
                            let kk = if fm::kunci(f) == "pol" { "kode" } else { "grup" };
                            f["a"][kk] = json!(v);
                        }
                    });
                }
            }
        }
    }

    /// dialog sesi lapangan
    pub(crate) fn jendela_sesi(&mut self, ctx: &egui::Context) {
        if !self.fm.sesi_buka {
            return;
        }
        let mut buka = true;
        let mut simpan = false;
        egui::Window::new("Sesi lapangan").open(&mut buka).collapsible(false).resizable(false).default_width(330.0).show(ctx, |ui| {
            ui.label(RichText::new("Diisi sekali; otomatis masuk ke setiap fitur baru (channel, grab, observasi …). Tetap bisa diubah per fitur.").small().color(Color32::GRAY));
            egui::Grid::new("sesi").num_columns(2).show(ui, |ui| {
                for (i, l) in ["Tanggal", "Geolog / sampler", "Lokasi / bench"].iter().enumerate() {
                    ui.label(*l);
                    ui.add(egui::TextEdit::singleline(&mut self.fm.ss[i]).desired_width(180.0).hint_text(if i == 0 { "YYYY-MM-DD" } else { "" }));
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Batal").clicked() {
                    self.fm.sesi_buka = false;
                }
                if ui.add(egui::Button::new(RichText::new("Simpan sesi").color(Color32::WHITE)).fill(Color32::from_rgb(0x17, 0x80, 0x6b))).clicked() {
                    simpan = true;
                }
            });
        });
        if simpan {
            let ss = self.fm.ss.clone();
            self.fm_ubah(|j| {
                if !j["sesi"].is_object() {
                    j["sesi"] = json!({});
                }
                j["sesi"]["tgl"] = json!(ss[0]);
                j["sesi"]["geolog"] = json!(ss[1].trim());
                j["sesi"]["lokasi"] = json!(ss[2].trim());
            });
            self.fm.sesi_buka = false;
        }
        if !buka {
            self.fm.sesi_buka = false;
        }
    }
}

/// `fmInfo` (teks polos)
pub fn info_fitur(f: &J) -> String {
    let k = fm::kunci(f);
    let p = fm::pts(f);
    let f1 = |x: f64| oreworks::komposit::to_fixed_s(x, 1);
    match fm::fmk(&k).2 {
        "pt" => p.first().map(|q| format!("E {} N {} RL {}", f1(q[0]), f1(q[1]), f1(q[2]))).unwrap_or_default(),
        "poly" => format!("{} titik · luas {} m²{}", p.len(), oreworks::fmt_ribu(oreworks::struktur::js_round(fm::fm_area(f)) as usize), { let c = fm::fm_code(f); if c.is_empty() { String::new() } else { format!(" · {c}") } }),
        _ => {
            let iv = f["iv"].as_array().cloned().unwrap_or_default();
            format!("{} titik · {} m{}", p.len(), f1(fm::fm_len(f)), if k == "ch" { format!(" · {} interval, {} Sample_ID", iv.len(), iv.iter().filter(|v| !oreworks::plan::teks(&v["sid"]).is_empty()).count()) } else { String::new() })
        }
    }
}

/// kotak isian yang baru dikirim saat fokus lepas / Enter (seperti `onchange` HTML)
fn isian(ui: &mut egui::Ui, id: egui::Id, nilai: &str, lebar: f32, hint: &str) -> Option<String> {
    let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| nilai.to_string());
    let r = ui.add(egui::TextEdit::singleline(&mut t).id(id).desired_width(lebar).hint_text(hint));
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, t.clone()));
        None
    } else if r.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(id));
        (t != nilai).then_some(t)
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
        None
    }
}

fn angka_j(t: &str) -> J {
    let v = fm::parse_float(t.trim());
    if t.trim().is_empty() || !v.is_finite() { J::Null } else { fm::jn(v) }
}

fn nilai_teks(v: &J) -> String {
    match v {
        J::Null => String::new(),
        J::Number(n) => oreworks::bor::js_angka(n.as_f64().unwrap_or(0.0)),
        _ => oreworks::plan::teks(v),
    }
}

enum AksiAt {
    Nama(String),
    A(String, J),
    V(String, J),
    Iv(usize, String, J),
    IvV(usize, String, J),
    Bentuk,
    Haluskan,
    Luruskan,
    Balik,
    Topo,
    Seg,
    Len,
    N,
    Sid,
    Els,
    Tempel,
}

impl App {
    /// jendela atribut (`fmEdit`)
    pub(crate) fn jendela_atribut(&mut self, ctx: &egui::Context) {
        let Some(fi) = self.fm.edit else { return };
        let ff = self.fm_f();
        let Some(f) = ff.get(fi).cloned() else {
            self.fm.edit = None;
            return;
        };
        let els: Vec<String> = self.proj.as_ref().map(|p| p.lap.pemetaan.unsur.clone()).unwrap_or_default();
        let k = fm::kunci(&f);
        let (_, nmk, g, _, _) = fm::fmk(&k);
        let nm = oreworks::plan::teks(&f["nm"]);
        let a = f["a"].clone();
        let mut buka = true;
        let mut aksi: Vec<AksiAt> = Vec::new();
        let saran = |kk: &str| -> Vec<String> {
            let mut r: Vec<String> = Vec::new();
            for f in ff.iter().rev() {
                if let Some(iv) = f["iv"].as_array() {
                    for v in iv.iter().rev() {
                        let t = nilai_teks(&v[kk]);
                        if !t.trim().is_empty() && !r.contains(&t) {
                            r.push(t);
                        }
                    }
                }
                let t = nilai_teks(&f["a"][kk]);
                if !t.trim().is_empty() && !r.contains(&t) {
                    r.push(t);
                }
            }
            r.truncate(40);
            r
        };
        let s = &mut self.fm;
        egui::Window::new(format!("{nmk} · {nm}")).id(egui::Id::unique("fm_atribut")).open(&mut buka).resizable(true).default_width(560.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("ID");
                if let Some(t) = isian(ui, egui::Id::unique(("fe-nm", fi)), &nm, 120.0, "") {
                    aksi.push(AksiAt::Nama(t));
                }
                ui.label(RichText::new(info_fitur(&f)).small().color(Color32::GRAY));
            });
            ui.horizontal_wrapped(|ui| {
                if ui.add(egui::Button::new(if g == "pt" { "✥ Pindah posisi di 3D" } else { "✥ Edit bentuk di 3D" }).selected(s.geom == Some(fi))).clicked() {
                    aksi.push(AksiAt::Bentuk);
                }
                if g != "pt" {
                    if ui.button("Haluskan").on_hover_text("Tambah titik dan bulatkan tikungan").clicked() {
                        aksi.push(AksiAt::Haluskan);
                    }
                    if ui.button("Luruskan").on_hover_text("Buang titik yang hampir segaris (toleransi m)").clicked() {
                        aksi.push(AksiAt::Luruskan);
                    }
                    ui.add(egui::TextEdit::singleline(&mut s.tol).desired_width(34.0)).on_hover_text("Toleransi pelurusan (m): titik yang menyimpang kurang dari ini dari garis lurus dibuang.");
                    if ui.button("Balik arah").on_hover_text("Balik urutan titik (awal ↔ akhir)").clicked() {
                        aksi.push(AksiAt::Balik);
                    }
                    if ui.add(egui::Button::new(RichText::new("Ikuti topografi").color(Color32::WHITE)).fill(Color32::from_rgb(0x17, 0x80, 0x6b))).on_hover_text("Sisipkan titik tiap ±1 m di sepanjang garis dan tempelkan ke permukaan topografi").clicked() {
                        aksi.push(AksiAt::Topo);
                    }
                    ui.label("tiap");
                    ui.add(egui::TextEdit::singleline(&mut s.step).desired_width(30.0));
                    ui.label("m");
                }
            });
            egui::Grid::new(("fe-a", fi)).num_columns(3).spacing([10.0, 2.0]).show(ui, |ui| {
                for (n, (kk, lab, jenis)) in fm::fmatt(&k).iter().enumerate() {
                    ui.vertical(|ui| {
                        ui.set_width(164.0);
                        ui.label(RichText::new(*lab).small());
                        let v = nilai_teks(&a[*kk]);
                        match jenis {
                            fm::Isian::Pilih(o) => {
                                let mut x = v.clone();
                                egui::ComboBox::from_id_salt(("fe-sel", fi, *kk)).width(150.0).selected_text(&x).show_ui(ui, |ui| {
                                    for c in std::iter::once(&"").chain(o.iter()) {
                                        ui.selectable_value(&mut x, c.to_string(), if c.is_empty() { " " } else { c });
                                    }
                                });
                                if x != v {
                                    aksi.push(AksiAt::A(kk.to_string(), json!(x)));
                                }
                            }
                            _ => {
                                let id = egui::Id::unique(("fe-a", fi, *kk));
                                ui.horizontal(|ui| {
                                    let hint = if matches!(jenis, fm::Isian::Tanggal) { "YYYY-MM-DD" } else { "" };
                                    if let Some(t) = isian(ui, id, &v, 128.0, hint) {
                                        aksi.push(AksiAt::A(kk.to_string(), if matches!(jenis, fm::Isian::Angka) { angka_j(&t) } else { json!(t) }));
                                    }
                                    if fm::FMTEKS.contains(kk) {
                                        let sr = saran(kk);
                                        if !sr.is_empty() {
                                            egui::ComboBox::from_id_salt(("fe-dl", fi, *kk)).width(14.0).selected_text("").show_ui(ui, |ui| {
                                                for x in &sr {
                                                    if ui.selectable_label(false, x).clicked() {
                                                        aksi.push(AksiAt::A(kk.to_string(), json!(x)));
                                                    }
                                                }
                                            });
                                        }
                                    }
                                });
                            }
                        }
                    });
                    if n % 3 == 2 {
                        ui.end_row();
                    }
                }
            });
            if k == "grab" {
                ui.add_space(6.0);
                ui.label(RichText::new("Hasil assay").strong().small());
                ui.horizontal_wrapped(|ui| {
                    for e in &els {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(e).small());
                            if let Some(t) = isian(ui, egui::Id::unique(("fe-v", fi, e)), &nilai_teks(&a["v"][e]), 80.0, "") {
                                aksi.push(AksiAt::V(e.clone(), angka_j(&t)));
                            }
                        });
                    }
                });
            }
            if k == "ch" {
                ui.add_space(8.0);
                ui.label(RichText::new("Interval sampel — panjang miring sepanjang garis channel").small().color(Color32::GRAY));
                ui.horizontal_wrapped(|ui| {
                    ui.label("Interval");
                    if ui.button("per segmen titik").clicked() {
                        aksi.push(AksiAt::Seg);
                    }
                    ui.label("atau tiap");
                    ui.add(egui::TextEdit::singleline(&mut s.iv_l).desired_width(40.0));
                    ui.label("m");
                    if ui.button("Bagi").clicked() {
                        aksi.push(AksiAt::Len);
                    }
                    ui.label("atau jadi");
                    ui.add(egui::TextEdit::singleline(&mut s.iv_n).desired_width(40.0)).on_hover_text("Jumlah interval sama panjang");
                    ui.label("interval");
                    if ui.button("Bagi rata").on_hover_text("Bagi garis channel menjadi sejumlah interval sama panjang").clicked() {
                        aksi.push(AksiAt::N);
                    }
                    let n = fm::parse_float(&s.iv_n).round();
                    if n >= 1.0 {
                        let c = fm::fm_cum(&fm::pts(&f));
                        let t = c.last().copied().unwrap_or(0.0);
                        ui.label(RichText::new(format!("≈ {} m per interval", oreworks::komposit::to_fixed_s(t / n, 2).trim_end_matches('0').trim_end_matches('.').replace('.', ","))).small().color(Color32::GRAY));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Sample_ID otomatis");
                    ui.add(egui::TextEdit::singleline(&mut s.pre).desired_width(80.0));
                    ui.label("mulai");
                    ui.add(egui::TextEdit::singleline(&mut s.st).desired_width(40.0));
                    if ui.button("Isi").clicked() {
                        aksi.push(AksiAt::Sid);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Unsur");
                    ui.add(egui::TextEdit::singleline(&mut s.els).desired_width(220.0)).on_hover_text("Pisahkan dengan koma; berlaku untuk semua channel & grab");
                    if ui.button("Terapkan").clicked() {
                        aksi.push(AksiAt::Els);
                    }
                });
                egui::CollapsingHeader::new("Tempel dari Excel (Sample_ID, unsur, Lith, Alt, Deskripsi)").id_salt(("fe-paste", fi)).show(ui, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut s.tempel).desired_rows(4).desired_width(f32::INFINITY).hint_text("Salin tabel dari Excel beserta baris judul. Kolom dikenali dari nama: Sample_ID, From, To, Au_ppm, …, Lith, Alt, Deskripsi. Bila ada Sample_ID yang sama, baris itu yang diisi; bila tidak, diisi berurutan."));
                    ui.horizontal(|ui| {
                        if ui.button("Tempel").clicked() {
                            aksi.push(AksiAt::Tempel);
                        }
                        ui.label(RichText::new(&s.pesan_at).small().color(Color32::GRAY));
                    });
                });
                let iv = f["iv"].as_array().cloned().unwrap_or_default();
                egui::ScrollArea::both().max_height(ctx.content_rect().height() * 0.46).id_salt(("fe-iv", fi)).show(ui, |ui| {
                    egui::Grid::new(("fe-ivt", fi)).striped(true).spacing([4.0, 2.0]).show(ui, |ui| {
                        for h in ["#", "From", "To", "m", "Sample_ID"].iter().map(|x| x.to_string()).chain(els.iter().cloned()).chain(["Lith", "Alt", "Deskripsi"].iter().map(|x| x.to_string())) {
                            ui.label(RichText::new(h).strong().small());
                        }
                        ui.end_row();
                        for (i, v) in iv.iter().enumerate() {
                            let ff_ = v["f"].as_f64().unwrap_or(0.0);
                            let tt = v["t"].as_f64().unwrap_or(0.0);
                            ui.label((i + 1).to_string());
                            ui.label(oreworks::komposit::to_fixed_s(ff_, 2));
                            ui.label(oreworks::komposit::to_fixed_s(tt, 2));
                            ui.label(oreworks::komposit::to_fixed_s(tt - ff_, 2));
                            if let Some(t) = isian(ui, egui::Id::unique(("fi-sid", fi, i)), &nilai_teks(&v["sid"]), 86.0, "") {
                                aksi.push(AksiAt::Iv(i, "sid".into(), json!(t)));
                            }
                            for e in &els {
                                if let Some(t) = isian(ui, egui::Id::unique(("fi-v", fi, i, e)), &nilai_teks(&v["v"][e]), 56.0, "") {
                                    aksi.push(AksiAt::IvV(i, e.clone(), angka_j(&t)));
                                }
                            }
                            for (kk, w) in [("lith", 56.0), ("alt", 56.0), ("desc", 180.0)] {
                                if let Some(t) = isian(ui, egui::Id::unique(("fi-k", fi, i, kk)), &nilai_teks(&v[kk]), w, "") {
                                    aksi.push(AksiAt::Iv(i, kk.into(), json!(t)));
                                }
                            }
                            ui.end_row();
                        }
                    });
                });
            }
        });
        if !buka {
            self.fm.edit = None;
        }
        let tanya = |t: &str| std::env::var_os("OW_UJI_EKSPOR").is_some() || rfd::MessageDialog::new().set_title("Pemetaan").set_description(t).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
        let ada_sid = f["iv"].as_array().is_some_and(|a| a.iter().any(|v| !oreworks::plan::teks(&v["sid"]).is_empty() && !v["sid"].is_null()));
        for x in aksi {
            match x {
                AksiAt::Nama(t) => {
                    let t = t.trim().to_string();
                    if !t.is_empty() {
                        self.fm_ubah(|j| j["F"][fi]["nm"] = json!(t));
                    }
                }
                AksiAt::A(kk, v) => self.fm_ubah(|j| j["F"][fi]["a"][kk.as_str()] = v),
                AksiAt::V(e, v) => self.fm_ubah(|j| {
                    if !j["F"][fi]["a"]["v"].is_object() {
                        j["F"][fi]["a"]["v"] = json!({});
                    }
                    j["F"][fi]["a"]["v"][e.as_str()] = v;
                }),
                AksiAt::Iv(i, kk, v) => self.fm_ubah(|j| j["F"][fi]["iv"][i][kk.as_str()] = v),
                AksiAt::IvV(i, e, v) => self.fm_ubah(|j| j["F"][fi]["iv"][i]["v"][e.as_str()] = v),
                AksiAt::Bentuk => self.fm_aksi(vec![AksiF::Bentuk(fi)]),
                AksiAt::Haluskan => self.fm_ubah(|j| fm::haluskan(&mut j["F"][fi])),
                AksiAt::Luruskan => {
                    let t = fm::parse_float(&self.fm.tol);
                    if t > 0.0 {
                        self.fm_ubah(|j| fm::luruskan(&mut j["F"][fi], t));
                    }
                }
                AksiAt::Balik => self.fm_ubah(|j| fm::balik(&mut j["F"][fi])),
                AksiAt::Topo => {
                    let st = fm::parse_float(&self.fm.step);
                    if !(st > 0.0) {
                        continue;
                    }
                    if !self.fm_ada_topo() {
                        self.fm.pesan_at = "Belum ada permukaan topografi yang tampil.".into();
                        continue;
                    }
                    let dr = self.drape_sekarang();
                    let mut r = (0, 0);
                    self.fm_ubah(|j| r = fm::ikuti_topo(&mut j["F"][fi], st, &|e, n| dr.z_topo_min(e, n) as f64));
                    let t = format!("{} titik disisipkan{}.{}", r.0, if r.1 > 0 { format!(" · {} titik di luar topografi (RL tidak diubah)", r.1) } else { String::new() }, if k == "ch" { " Batas interval sampel tetap di posisinya." } else { "" });
                    if std::env::var_os("OW_UJI_EKSPOR").is_none() {
                        rfd::MessageDialog::new().set_title("Ikuti topografi").set_description(t.clone()).show();
                    }
                    self.fm.pesan_at = t;
                }
                AksiAt::Seg => {
                    if !ada_sid || tanya("Susun ulang interval per segmen titik? Isian lama dipertahankan berurutan.") {
                        self.fm_ubah(|j| fm::iv_seg(&mut j["F"][fi]));
                        self.fm_buka_atribut(fi);
                    }
                }
                AksiAt::Len => {
                    let l = fm::parse_float(&self.fm.iv_l);
                    if l > 0.0 && (!ada_sid || tanya(&format!("Bagi ulang tiap {} m? Isian lama dipertahankan berurutan.", oreworks::bor::js_angka(l)))) {
                        self.fm_ubah(|j| fm::iv_len(&mut j["F"][fi], l));
                        self.fm_buka_atribut(fi);
                    }
                }
                AksiAt::N => {
                    let n = fm::parse_float(&self.fm.iv_n).round();
                    if (1.0..=500.0).contains(&n) && (!ada_sid || tanya(&format!("Bagi ulang jadi {n} interval sama panjang? Isian lama dipertahankan berurutan."))) {
                        self.fm_ubah(|j| fm::iv_n(&mut j["F"][fi], n));
                        self.fm_buka_atribut(fi);
                    }
                }
                AksiAt::Sid => {
                    let pre = self.fm.pre.clone();
                    let st = self.fm.st.trim().parse::<i64>().ok().filter(|x| *x != 0).unwrap_or(1);
                    self.fm_ubah(|j| fm::isi_sid(&mut j["F"][fi], &pre, st));
                }
                AksiAt::Els => {
                    let mut e: Vec<String> = Vec::new();
                    for x in regex::Regex::new(r"[,;]+").unwrap().split(&self.fm.els).map(|x| x.trim()).filter(|x| !x.is_empty()) {
                        if !e.iter().any(|y| y == x) {
                            e.push(x.to_string());
                        }
                    }
                    if !e.is_empty() {
                        self.fm_ubah(|j| j["els"] = json!(e));
                        self.fm_buka_atribut(fi);
                    }
                }
                AksiAt::Tempel => {
                    let t = self.fm.tempel.trim().to_string();
                    if t.is_empty() {
                        continue;
                    }
                    let mut r = (0, Vec::new());
                    self.fm_ubah(|j| {
                        let mut e: Vec<String> = j["els"].as_array().map(|a| a.iter().map(oreworks::plan::teks).collect()).unwrap_or_default();
                        r = fm::tempel(&mut j["F"][fi], &mut e, &t);
                        j["els"] = json!(e);
                    });
                    self.fm_buka_atribut(fi);
                    self.fm.pesan_at = format!("{} baris terisi{}", r.0, if r.1.is_empty() { String::new() } else { format!(" · unsur: {}", r.1.join(", ")) });
                }
            }
        }
    }
}

/// "16-Dec-26" dari "2026-12-16"
fn tgl_str(iso: &str) -> String {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let m: usize = iso[5..7].parse().unwrap_or(1);
    format!("{}-{}-{}", &iso[8..10], M[(m.max(1) - 1).min(11)], &iso[2..4])
}

impl App {
    fn fm_tulis(&mut self, dir: Option<&std::path::Path>, nama: &str, isi: &str, bom: bool) -> Option<std::path::PathBuf> {
        let t = match (dir, std::env::var_os("OW_UJI_EKSPOR")) {
            (Some(d), _) => Some(d.join(nama)),
            (None, Some(d)) => Some(std::path::PathBuf::from(d).join(nama)),
            (None, None) => {
                let ext = nama.rsplit('.').next().unwrap_or("csv");
                rfd::FileDialog::new().set_file_name(nama).add_filter(ext, &[ext]).save_file()
            }
        }?;
        let mut b = Vec::new();
        if bom {
            b.extend_from_slice("\u{feff}".as_bytes());
        }
        b.extend_from_slice(isi.as_bytes());
        match std::fs::write(&t, b) {
            Ok(_) => Some(t),
            Err(e) => {
                self.fm.dig_pesan = format!("Gagal menyimpan {}: {e}", t.display());
                None
            }
        }
    }

    /// ekspor pemetaan (`fmxch`, `fmxds`, `fmxgb`, `fmxft`, `fmxstr`)
    pub(crate) fn fm_ekspor(&mut self, k: &str) {
        let fm_j = self.fm_json();
        let iso = crate::ui_impor::waktu_iso();
        let d = iso[..10].replace('-', "");
        let info = |t: &str| {
            if std::env::var_os("OW_UJI_EKSPOR").is_none() {
                rfd::MessageDialog::new().set_title("Pemetaan").set_description(t).show();
            }
        };
        match k {
            "ch" => {
                let Some(r) = fm::ch_csv(&fm_j) else { return info("Belum ada channel.") };
                let dir = match std::env::var_os("OW_UJI_EKSPOR") {
                    Some(x) => Some(std::path::PathBuf::from(x)),
                    None => rfd::FileDialog::new().set_title("Folder tujuan 4 file CSV channel").pick_folder(),
                };
                let Some(dir) = dir else { return };
                let mut n = 0;
                for (nm, isi) in ["Collar", "Survey", "Assay", "Geologi"].iter().zip(r.iter()) {
                    if self.fm_tulis(Some(&dir), &format!("Channel_{nm}_{d}.csv"), isi, true).is_some() {
                        n += 1;
                    }
                }
                self.pesan = format!("{n} file CSV channel disimpan di {}", dir.display());
            }
            "grab" => {
                let Some(t) = fm::grab_csv(&fm_j) else { return info("Belum ada grab sample.") };
                if let Some(p) = self.fm_tulis(None, &format!("Grab_sample_{d}.csv"), &t, true) {
                    self.pesan = format!("Diekspor: {}", p.display());
                }
            }
            "fitur" => {
                let Some(t) = fm::fitur_csv(&fm_j) else { return info("Belum ada fitur.") };
                if let Some(p) = self.fm_tulis(None, &format!("Fitur_pemetaan_{d}.csv"), &t, true) {
                    self.pesan = format!("Diekspor: {}", p.display());
                }
            }
            "str" => {
                let judul = self.proj.as_ref().map(|p| p.nama.clone()).filter(|x| !x.is_empty()).unwrap_or_else(|| "pemetaan".into());
                let Some(t) = fm::fm_str(&fm_j, &judul, &tgl_str(&iso)) else { return info("Belum ada fitur.") };
                if let Some(p) = self.fm_tulis(None, &format!("Pemetaan_{d}.str"), &t, false) {
                    self.pesan = format!("Diekspor: {}", p.display());
                }
            }
            "ds" => {
                let Some(p) = self.proj.as_ref() else { return };
                let Some(mut j) = oreworks::kanal::fm_ch_ds(&fm_j, p.origin) else { return info("Belum ada channel ber-interval.") };
                fm::lengkapi_ds(&mut j);
                let n = j["holes"].as_array().map(|a| a.len()).unwrap_or(0);
                let nd = self.tersimpan.n_dataset;
                let p = std::sync::Arc::make_mut(self.proj.as_mut().unwrap());
                let mut ds = oreworks::model::dataset_dari(&oreworks::format::V::dari_json(&j), p.origin);
                ds.baru = Some(std::sync::Arc::new(j));
                let i = match p.dataset.iter().position(|d| d.pemetaan) {
                    Some(i) => {
                        ds.on = p.dataset[i].on;
                        p.dataset[i] = ds;
                        if i < nd {
                            self.ds_ganti.insert(i);
                        }
                        i
                    }
                    None => {
                        p.dataset.push(ds);
                        p.dataset.len() - 1
                    }
                };
                self.on.insert(Kunci::Dataset(i), true);
                self.item.remove(&Kunci::Dataset(i));
                self.kotor = true;
                info(&format!("{n} channel masuk ke Data bor sebagai \"Channel sampling (pemetaan)\". Ikut dihitung di Analisis, Peta level, Profil vertikal dan penampang. Kirim ulang setelah mengubah data channel."));
                self.pesan = format!("{n} channel → dataset \"Channel sampling (pemetaan)\"");
            }
            _ => {}
        }
    }
}

fn warna_pesan(t: u8) -> Color32 {
    match t {
        2 => Color32::from_rgb(0xc6, 0x28, 0x28),
        1 => Color32::from_rgb(0xb2, 0x6a, 0x00),
        3 => Color32::from_rgb(0x2b, 0x8a, 0x3e),
        _ => Color32::GRAY,
    }
}

impl App {
    /// bagian panel "Impor DXF pemetaan" (`fmdxf`, `fmDxfShow`)
    pub(crate) fn panel_dxf(&mut self, ui: &mut egui::Ui, aksi: &mut Vec<AksiF>) {
        let s = &mut self.fm;
        ui.add_space(8.0);
        ui.label(RichText::new("Impor DXF pemetaan").strong());
        if ui.button("⇧ Impor DXF (garis, titik sampel, strike-dip)").clicked() {
            aksi.push(AksiF::DxBaca);
        }
        if s.dx_pesan.is_empty() {
            ui.label(RichText::new("DXF dari Global Mapper / CAD. Garis per layer menjadi Vein / Kontak / Jejak struktur; titik berlabel Au: … ppm menjadi Grab sample; titik ber-atribut DIP + DIP_AZI menjadi Titik struktur.").small().color(Color32::GRAY));
        }
        for (t, w) in &s.dx_pesan {
            ui.label(RichText::new(t).small().color(warna_pesan(*w)));
        }
        let Some(p) = s.dx.as_mut() else { return };
        ui.label(RichText::new(p.files.join(", ")).small().strong());
        if !p.lines.is_empty() {
            const KO: [(&str, &str); 5] = [("vein", "Vein"), ("kon", "Kontak geologi"), ("sl", "Jejak struktur"), ("pol", "Poligon"), ("", "Abaikan")];
            egui::Grid::new("fmdxt").striped(true).spacing([8.0, 2.0]).show(ui, |ui| {
                for h in ["Layer garis", "Garis", "Panjang", "Jadikan"] {
                    ui.label(RichText::new(h).small().strong());
                }
                ui.end_row();
                for (i, g) in p.lines.iter_mut().enumerate() {
                    let r = ui.label(&g.lay).on_hover_text(&g.file);
                    if g.guess {
                        r.on_hover_text("Nama layer tidak menunjukkan jenis; mengikuti jenis terbanyak di file ini");
                        ui.label(RichText::new(format!("{} ?", g.ents.len())).color(crate::tema::jelas(Color32::from_rgb(0xb2, 0x6a, 0x00))));
                    } else {
                        ui.label(g.ents.len().to_string());
                    }
                    ui.label(format!("{} m", oreworks::fmt_ribu(oreworks::struktur::js_round(g.len) as usize)));
                    let nm = KO.iter().find(|x| x.0 == g.kind).map(|x| x.1).unwrap_or("Abaikan");
                    egui::ComboBox::from_id_salt(("fmdxk", i)).width(120.0).selected_text(nm).show_ui(ui, |ui| {
                        for (k, t) in KO {
                            ui.selectable_value(&mut g.kind, k.to_string(), t);
                        }
                    });
                    ui.end_row();
                }
            });
        }
        let nd = p.smp.iter().filter(|q| q.dup).count();
        let pl = &mut s.dx_pil;
        if !p.smp.is_empty() {
            ui.checkbox(&mut pl.sampel, format!("{} titik sampel berkadar → Grab sample", p.smp.len()));
            if nd > 0 {
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    ui.checkbox(&mut pl.lewati_dup, format!("lewati {nd} titik yang sama dengan interval channel / grab yang sudah ada (lokasi dan Au sama)"));
                });
            }
        }
        if !p.named.is_empty() {
            ui.checkbox(&mut pl.bernama, format!("{} titik bernama tanpa kadar → Grab sample kosong", p.named.len()));
        }
        if !p.stp.is_empty() {
            ui.checkbox(&mut pl.stp, format!("{} titik strike / dip → Titik struktur", p.stp.len()));
            ui.horizontal(|ui| {
                ui.add_space(18.0);
                ui.label("Kategori");
                egui::ComboBox::from_id_salt("fmdx-k").selected_text(if pl.kat == "vein" { "Vein" } else { "Geologi (sesar, kekar …)" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut pl.kat, "vein".to_string(), "Vein");
                    ui.selectable_value(&mut pl.kat, "geologi".to_string(), "Geologi (sesar, kekar …)");
                });
            });
        }
        ui.label(RichText::new("Elevasi kosong diisi dari topografi; bila tidak ada, dari titik berelevasi terdekat (≤ 50 m) pada file ini, fitur pemetaan, atau collar. Objek yang tetap tanpa elevasi dilewati.").small().color(Color32::GRAY));
        for b in &p.bad {
            ui.label(RichText::new(b).small().color(warna_pesan(2)));
        }
        if p.lines.is_empty() && p.smp.is_empty() && p.named.is_empty() && p.stp.is_empty() {
            ui.label(RichText::new("Tidak ada garis atau titik yang bisa diimpor.").small().color(warna_pesan(2)));
        }
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(RichText::new("Impor ke Pemetaan").color(Color32::WHITE)).fill(Color32::from_rgb(0x17, 0x80, 0x6b))).clicked() {
                aksi.push(AksiF::DxImpor);
            }
            if ui.button("Batal").clicked() {
                aksi.push(AksiF::DxBatal);
            }
        });
    }

    fn fm_dx_baca(&mut self) {
        let files: Vec<std::path::PathBuf> = match std::env::var("OW_UJI_DXF") {
            Ok(v) => v.split(';').filter(|x| !x.is_empty()).map(std::path::PathBuf::from).collect(),
            Err(_) => rfd::FileDialog::new().add_filter("DXF", &["dxf"]).pick_files().unwrap_or_default(),
        };
        if files.is_empty() {
            return;
        }
        let (mut out, mut err) = (Vec::new(), Vec::new());
        for f in &files {
            let nm = f.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let r = (|| -> Result<Vec<oreworks::dxf_fm::Ent>, String> {
                let n = std::fs::metadata(f).map_err(|e| e.to_string())?.len();
                if n as f64 > 60e6 {
                    return Err(format!("file terlalu besar untuk impor pemetaan ({} MB); DXF topografi dimuat lewat menu Permukaan", (n as f64 / 1e6).round()));
                }
                let b = std::fs::read(f).map_err(|e| e.to_string())?;
                let e = oreworks::dxf_fm::dxf_read(&String::from_utf8_lossy(&b));
                if e.is_empty() {
                    return Err("tidak ada garis / titik".into());
                }
                Ok(e)
            })();
            match r {
                Ok(e) => out.push((nm, e)),
                Err(e) => err.push(format!("{nm}: {e}")),
            }
        }
        self.fm.dx_pesan = if err.is_empty() { vec![("Periksa daftar di bawah, lalu klik Impor ke Pemetaan.".into(), 0)] } else { err.into_iter().map(|t| (t, 2)).collect() };
        if out.is_empty() {
            self.fm.dx = None;
            return;
        }
        let fm_j = self.fm_json();
        let collar: Vec<[f64; 3]> = match &self.proj {
            Some(p) => {
                let o = p.origin;
                oreworks::ekspor::lubang_aktif(p, &|i| !p.dataset[i].pemetaan && self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(true)).iter().filter_map(|(h, _)| h.p.first().map(|q| [q[0] + o[0], q[1] + o[1], q[2] + o[2]])).collect()
            }
            None => vec![],
        };
        self.fm.dx = Some(oreworks::dxf_fm::rencana(out, &fm_j, &collar));
        self.fm.dx_pil = Default::default();
    }

    fn fm_dx_terapkan(&mut self) {
        let Some(p) = self.fm.dx.take() else { return };
        let ada_topo = self.fm_ada_topo();
        let dr = self.drape_sekarang();
        let topo = |e: f64, n: f64| if ada_topo { dr.z_topo_min(e, n) } else { f64::NAN };
        let pil = std::mem::take(&mut self.fm.dx_pil);
        let mut stp = self.stp_list().to_vec();
        let mut sid = oreworks::struktur::id_berikut(&stp);
        let mut r = oreworks::dxf_fm::Hasil::default();
        self.fm_ubah(|j| r = oreworks::dxf_fm::terapkan(&p, &pil, j, &mut stp, &mut sid, &topo));
        if r.stp > 0 {
            if let Some(x) = self.stp_mut() {
                *x = stp;
            }
        }
        if !r.zp.is_empty() {
            self.fm_zoom(&r.zp);
        }
        let mut m = vec![(
            format!(
                "DXF diimpor: {} garis, {} grab sample, {} titik struktur{}{}",
                r.line,
                r.pt,
                r.stp,
                if r.zs.topo + r.zs.near > 0 { format!(" · elevasi dari topografi {} titik, dari titik terdekat {} titik", r.zs.topo, r.zs.near) } else { String::new() },
                if r.dup_l > 0 { format!(" · {} garis sudah ada (dilewati)", r.dup_l) } else { String::new() }
            ),
            3,
        )];
        if r.noz > 0 {
            m.push((format!("{} objek tanpa elevasi dilewati: muat topografi dulu, lalu impor ulang.", r.noz), 2));
        }
        let mut jm: Vec<String> = Vec::new();
        for l in r.jump {
            if !jm.contains(&l) {
                jm.push(l);
            }
        }
        if !jm.is_empty() {
            m.push((format!("Elevasi meloncat tajam pada layer: {}. Periksa di 3D atau tempelkan dengan Ikuti topografi.", jm.join(", ")), 1));
        }
        m.extend(p.bad.iter().map(|b| (b.clone(), 2)));
        self.pesan = format!("DXF: {} garis, {} grab, {} titik struktur", r.line, r.pt, r.stp);
        self.fm.dx_pesan = m;
    }
}

fn isian_angka(ui: &mut egui::Ui, v: &mut f64, lebar: f32) -> bool {
    let id = ui.next_auto_id();
    let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| oreworks::bor::js_angka(*v));
    let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(lebar));
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, t.clone()));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    if r.lost_focus() {
        let x = fm::parse_float(&t.replace(',', "."));
        if x.is_finite() && x != *v {
            *v = x;
            return true;
        }
    }
    false
}

/// "Lapisan & label" (lanjutan), "Ukuran & perbesar", "Bentuk vein 3D", "Warna kadar channel & grab"
pub(crate) fn panel_gaya(s: &mut crate::ui_pemetaan::StateFm, ui: &mut egui::Ui, aksi: &mut Vec<AksiF>) {
    let g = &mut s.gaya;
    let abu = |t: &str| RichText::new(t.to_string()).small().color(Color32::GRAY);
    ui.horizontal(|ui| {
        ui.checkbox(&mut g.lab, "Label fitur");
        ui.checkbox(&mut g.sid, "Label Sample_ID");
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut g.drp, "Drape poligon & garis ke topografi").on_hover_text("Isi poligon mengikuti permukaan topografi (bila tidak ada: desain pit); garis tepi poligon, kontak dan jejak struktur digambar menempel. Data titik tidak diubah.");
        if ui.small_button("Tempel semua ke topografi…").on_hover_text("Ubah data: sisipkan titik tiap ±1 m dan pakai RL topografi untuk semua poligon, kontak, jejak struktur dan titik strike/dip").clicked() {
            aksi.push(AksiF::DrpSemua);
        }
    });
    if !s.drp_pesan.is_empty() {
        ui.label(RichText::new(&s.drp_pesan).small().color(crate::tema::jelas(Color32::from_rgb(0x2b, 0x8a, 0x3e))));
    }
    ui.checkbox(&mut g.grd, "Label kadar channel").on_hover_text("Angka kadar unsur aktif di tiap interval channel (warna = kelas kadar)");
    egui::CollapsingHeader::new("Ukuran, bentuk vein & warna kadar").id_salt("fm_gaya").show(ui, |ui| {
        ui.label(RichText::new("Ukuran & perbesar").strong().small());
        ui.horizontal(|ui| {
            ui.label("Lebar channel bawaan");
            isian_angka(ui, &mut g.chw, 44.0);
            ui.label("cm");
        });
        ui.horizontal(|ui| {
            ui.label("Garis lain");
            isian_angka(ui, &mut g.lnw, 44.0);
            ui.label("m");
            ui.label("· Perbesar tampilan ×");
            isian_angka(ui, &mut g.sk, 40.0);
        });
        ui.label(abu("Lebar bawaan dipakai bila channel belum punya isian Lebar channel (cm). Perbesar hanya untuk tampilan (×1 = skala sebenarnya; mis. ×5 agar channel 30 cm terlihat dari jauh), data tidak berubah."));
        ui.add_space(4.0);
        ui.label(RichText::new("Bentuk vein 3D").strong().small());
        ui.horizontal(|ui| {
            ui.label("Bentuk");
            egui::ComboBox::from_id_salt("fmvm").width(220.0).selected_text(if g.vm == "tube" { "Tabung (versi lama)" } else { "Lembaran urat (tebal + kedalaman)" }).show_ui(ui, |ui| {
                ui.selectable_value(&mut g.vm, "urat".to_string(), "Lembaran urat (tebal + kedalaman)");
                ui.selectable_value(&mut g.vm, "tube".to_string(), "Tabung (versi lama)");
            });
        });
        ui.horizontal(|ui| {
            ui.label("Tebal bawaan");
            isian_angka(ui, &mut g.vnw, 40.0);
            ui.label("m · kedalaman");
            isian_angka(ui, &mut g.vdep, 44.0);
            ui.label("m · dip");
            isian_angka(ui, &mut g.vdip, 40.0);
            ui.label("°");
        });
        ui.horizontal(|ui| {
            ui.label("Variasi tebal (pinch & swell)");
            isian_angka(ui, &mut g.vamp, 40.0);
            ui.label("%");
        });
        ui.label(abu("Vein tampil sebagai lembaran urat: tebal dari isian Tebal (m), miring menurut Dip & Dip direction, menerus ke bawah sejauh Kedalaman ke bawah (m) di formulir atribut. Bila dip/arah kosong, dipakai dip bawaan dan vein miring ke kanan arah digitasi (tombol Balik arah membaliknya)."));
        ui.add_space(4.0);
        ui.label(RichText::new("Warna kadar channel & grab").strong().small());
        ui.horizontal(|ui| {
            ui.label("Unsur");
            ui.add(egui::TextEdit::singleline(&mut g.gel).desired_width(96.0).hint_text("otomatis Au"));
            egui::ComboBox::from_id_salt("fmgm").selected_text(if g.grad { "Gradasi" } else { "Kelas kadar" }).show_ui(ui, |ui| {
                ui.selectable_value(&mut g.grad, false, "Kelas kadar");
                ui.selectable_value(&mut g.grad, true, "Gradasi");
            });
        });
        ui.horizontal(|ui| {
            ui.label("Batas kelas");
            let r = ui.add(egui::TextEdit::singleline(&mut s.gcl_teks).desired_width(140.0)).on_hover_text("1 sampai 6 angka, pisahkan dengan titik koma. Dipakai di 3D, legenda dan layout peta.");
            if r.lost_focus() || r.changed() {
                g.gcl = oreworks::scene_lapangan::GayaFm::kelas_dari(&s.gcl_teks);
            }
            for c in g.palet() {
                let (rr, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                ui.painter().rect_filled(rr, 2.0, Color32::from_rgb(c[0], c[1], c[2]));
            }
        });
    });
}

impl App {
    /// `fmDrpSemua`
    fn fm_drp_semua(&mut self) {
        if !self.fm_ada_topo() {
            self.fm.drp_pesan.clear();
            if std::env::var_os("OW_UJI_EKSPOR").is_none() {
                rfd::MessageDialog::new().set_title("Pemetaan").set_description("Muat / nyalakan topografi dulu.").show();
            }
            self.pesan = "Muat / nyalakan topografi dulu.".into();
            return;
        }
        let ff = self.fm_f();
        let idx: Vec<usize> = (0..ff.len()).filter(|&i| self.on_(Kunci::Fitur(i)) && { let k = fm::kunci(&ff[i]); fm::fmk(&k).2 == "poly" || k == "kon" || k == "sl" }).collect();
        let sp: Vec<usize> = self.stp_list().iter().enumerate().filter(|(_, p)| p.on).map(|(i, _)| i).collect();
        let t = format!("Tempel ke topografi: {} poligon / kontak / jejak struktur (sisip titik tiap ±1 m, RL dari topografi) dan {} titik strike/dip (RL dari topografi).\n\nData titik berubah; vein dan channel tidak disentuh. Lanjut?", idx.len(), sp.len());
        let ya = std::env::var_os("OW_UJI_EKSPOR").is_some() || rfd::MessageDialog::new().set_title("Pemetaan").set_description(t).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
        if !ya {
            return;
        }
        let dr = self.drape_sekarang();
        let (mut n, mut miss, mut ns) = (0, 0, 0);
        self.fm_ubah(|j| {
            for &i in &idx {
                let r = fm::ikuti_topo(&mut j["F"][i], 1.0, &|e, nn| dr.z_topo_min(e, nn));
                n += r.0;
                miss += r.1;
            }
        });
        let mut l = self.stp_list().to_vec();
        for &i in &sp {
            let z = dr.z_topo_min(l[i].e, l[i].n);
            if z.is_finite() {
                l[i].z = fm::parse_float(&oreworks::komposit::to_fixed_s(z, 3));
                ns += 1;
            }
        }
        if ns > 0 {
            if let Some(x) = self.stp_mut() {
                *x = l;
            }
        }
        self.fm.drp_pesan = format!("✓ {} fitur ditempel (+{n} titik{}), {ns} titik strike/dip memakai RL topografi.", idx.len(), if miss > 0 { format!(", {miss} di luar topografi") } else { String::new() });
    }
}
