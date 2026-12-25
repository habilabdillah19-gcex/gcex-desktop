//! Poligon catchment di 3D (a98): garis batas bersama, label nama & luas, edit titik (seret, klik dua kali pada garis = tambah,
//! Shift+klik / Delete = hapus). Batas dua catchment memakai titik yang sama, jadi tetangganya ikut bergeser.

use super::*;
use ps_core::catchment::{Hasil, PAL};
use ps_core::catchment_poligon::{self as cp, Poligon};

#[derive(Default)]
pub struct CtEdit {
    pub aktif: bool,
    /// titik yang sedang diseret, dan sudah bergeser
    seret: Option<(usize, bool)>,
    /// elevasi tiap titik poligon
    z: Vec<f64>,
    /// sel → catchment menurut poligon (warna 3D)
    pub lb: Vec<i32>,
}

type Ke<'a> = &'a dyn Fn([f64; 3]) -> Option<egui::Pos2>;

/// `cpNear`: titik batas terdekat dalam `maks` piksel
fn titik_dekat(g: &Poligon, z: &[f64], m: egui::Pos2, maks: f32, ke: Ke) -> Option<usize> {
    let mut b = (None, maks);
    for i in cp::titik_batas(g) {
        let d = ke([g.v[i][0], g.v[i][1], z[i]]).map_or(f32::MAX, |q| q.distance(m));
        if d < b.1 {
            b = (Some(i), d);
        }
    }
    b.0
}

/// ruas batas terdekat ≤ 9 px: (arc, ruas, posisi 0–1)
fn ruas_dekat(g: &Poligon, z: &[f64], m: egui::Pos2, ke: Ke) -> Option<(usize, usize, f64)> {
    let l: Vec<Vec<[f64; 3]>> = g.a.iter().map(|a| if a.l < 0 && a.r < 0 { Vec::new() } else { a.v.iter().map(|&i| [g.v[i][0], g.v[i][1], z[i]]).collect() }).collect();
    let (a, k, _) = crate::manual_ui::ruas_terdekat(&l, m, 9.0, ke, None)?;
    // posisi pada ruas DUNIA yang tampil di bawah kursor (perspektif: bukan perbandingan jarak di layar, seperti di HTML)
    let (p, q) = (l[a][k], l[a][k + 1]);
    let d = |t: f64| ke(std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t)).map_or(f32::MAX, |s| s.distance_sq(m));
    let (mut u, mut v) = (0.0, 1.0);
    for _ in 0..40 {
        let (e, f) = (u + (v - u) / 3.0, v - (v - u) / 3.0);
        if d(e) <= d(f) { v = f } else { u = e }
    }
    Some((a, k, (u + v) / 2.0))
}

impl App {
    /// `cpMake`: batas hasil hitungan → poligon (edit sebelumnya dibuang)
    pub(super) fn ct_poligon(&mut self) {
        let Some(h) = &self.ct.hasil else { return };
        self.ct.pg = Some(cp::bangun(h));
        self.ct.ed.aktif = false;
        self.ct_terapkan();
    }

    /// `cpApply`: luas, limpasan, elevasi titik, dan warna sel mengikuti poligon
    pub(super) fn ct_terapkan(&mut self) {
        let (Some(h), Some(g)) = (self.ct.hasil.as_mut(), &self.ct.pg) else { return };
        cp::terapkan(h, g, self.ct.o.rain, self.ct.o.c);
        let lb = cp::label_sel(h, g);
        let z = match (self.ct_z(), &self.ct.hasil) {
            (Some(fz), Some(h)) => g.v.iter().map(|p| cp::z_titik(h, &*fz, *p)).collect(),
            _ => vec![0.0; g.v.len()],
        };
        self.ct.ed.lb = lb;
        self.ct.ed.z = z;
        self.ct.urung.baru = true;
        self.kotor = true;
    }

    pub(super) fn ct_edit(&mut self, on: bool) {
        self.ct.ed.aktif = on && self.ct.pg.is_some();
        self.ct.ed.seret = None;
        if self.ct.ed.aktif {
            self.ct.pilih = false;
            self.ct.on = true;
            self.dig_batal();
        }
    }

    fn ct_hapus_titik(&mut self, i: usize) {
        if self.ct.pg.as_mut().is_some_and(|g| cp::hapus_titik(g, i)) {
            self.ct_terapkan();
        } else {
            self.pesan = t("Titik ini tidak bisa dihapus: pertemuan tiga catchment, atau poligon akan hilang.").into();
        }
    }

    /// Masukan tetikus 3D saat poligon catchment diedit; true = dipakai (kamera & klik biasa tidak jalan).
    pub(super) fn ct_masukan(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, vp: Mat4) -> bool {
        if !self.ct.ed.aktif || self.dig.aktif.is_some() || !self.ct.on {
            return false;
        }
        let o = self.proyek.pusat();
        let ke = |q: [f64; 3]| ke_layar(q, o, rect, vp);
        let Some(g) = &self.ct.pg else { return false };
        let z = &self.ct.ed.z;
        let (press, m, shift) = ui.input(|i| (i.pointer.press_origin(), i.pointer.latest_pos(), i.modifiers.shift));
        if !ui.ctx().egui_wants_keyboard_input() {
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.ct_edit(false);
                return false;
            }
            if ui.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)) {
                if let Some(i) = m.filter(|m| rect.contains(*m)).and_then(|m| titik_dekat(g, z, m, 14.0, &ke)) {
                    self.ct_hapus_titik(i);
                }
                return true;
            }
        }
        if resp.double_clicked() {
            if let Some((a, k, s)) = resp.interact_pointer_pos().filter(|m| titik_dekat(g, z, *m, 11.0, &ke).is_none()).and_then(|m| ruas_dekat(g, z, m, &ke)) {
                cp::sisip_titik(self.ct.pg.as_mut().expect("poligon"), a, k, s);
                self.ct_terapkan();
            }
            return true;
        }
        if resp.clicked() {
            if let Some(i) = resp.interact_pointer_pos().filter(|_| shift).and_then(|m| titik_dekat(g, z, m, 11.0, &ke)) {
                self.ct_hapus_titik(i);
            }
            return true;
        }
        if resp.drag_started_by(egui::PointerButton::Primary) {
            self.ct.ed.seret = press.and_then(|m| titik_dekat(g, z, m, 11.0, &ke)).map(|i| (i, false));
        }
        let Some((i, geser)) = self.ct.ed.seret else { return false };
        if let Some(p) = m.filter(|_| resp.dragged_by(egui::PointerButton::Primary)).and_then(|m| self.kk_titik(m, rect, vp)) {
            let z = match (self.ct_z(), &self.ct.hasil) {
                (Some(fz), Some(h)) => cp::z_titik(h, &*fz, [p[0], p[1]]),
                _ => p[2],
            };
            self.ct.ed.z[i] = z;
            self.ct.pg.as_mut().expect("poligon").v[i] = [p[0], p[1]];
            self.ct.ed.seret = Some((i, true));
            return true;
        }
        if resp.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
            self.ct.ed.seret = None;
            if geser {
                self.ct_terapkan();
            }
        }
        true
    }

    /// `cpLines` + `cpLabs`: garis batas, titik edit, label nama & luas
    pub(super) fn ct_poligon_3d(&self, p: &egui::Painter, r: &Hasil, ke: Ke) {
        let (Some(g), z) = (&self.ct.pg, &self.ct.ed.z) else { return };
        if z.len() != g.v.len() {
            return;
        }
        let tepi = Color32::from_rgb(0x1b, 0x2a, 0x4e);
        for a in g.a.iter().filter(|a| a.l >= 0 || a.r >= 0) {
            let q: Vec<_> = a.v.iter().filter_map(|&i| ke([g.v[i][0], g.v[i][1], z[i] + 1.1])).collect();
            p.add(egui::Shape::line(q, Stroke::new(1.3, tepi)));
        }
        if self.ct.ed.aktif {
            for i in cp::titik_batas(g) {
                if let Some(q) = ke([g.v[i][0], g.v[i][1], z[i] + 1.3]) {
                    let pas = self.ct.ed.seret.is_some_and(|s| s.0 == i);
                    p.circle(q, if pas { 5.5 } else { 3.5 }, Color32::from_rgb(0xff, 0xd4, 0x3b), Stroke::new(1.0, tepi));
                }
            }
        }
        if !self.ct.lab {
            return;
        }
        let Some(fz) = self.ct_z() else { return };
        // catchment terluas dulu; label yang bertumpuk dilewati (HTML: digambar bertumpuk)
        let mut kotak: Vec<egui::Rect> = Vec::new();
        for (l, c) in r.c.iter().enumerate() {
            let q = cp::titik_label(g, l, c.xy);
            let Some(m) = ke([q[0], q[1], cp::z_titik(r, &*fz, q) + 2.0]) else { continue };
            let u = PAL[c.warna % PAL.len()];
            let luas = format!("{} ha", angka(c.area / 1e4, 2));
            let baris = [(c.nm.as_str(), 13.0, tepi), (luas.as_str(), 12.0, Color32::from_rgb((u >> 16) as u8, (u >> 8) as u8, u as u8))];
            let gl = baris.map(|(s, sz, w)| (p.layout_no_wrap(s.into(), egui::FontId::proportional(sz), w), w));
            let uk = Vec2::new(gl[0].0.size().x.max(gl[1].0.size().x), gl[0].0.size().y + gl[1].0.size().y);
            let kt = egui::Rect::from_center_size(m, uk + Vec2::new(8.0, 4.0));
            if kotak.iter().any(|k| k.intersects(kt)) {
                continue;
            }
            kotak.push(kt);
            p.rect_filled(kt, 3.0, Color32::from_white_alpha(215));
            let mut y = kt.top() + 2.0;
            for (gl, w) in gl {
                let s = gl.size();
                p.galley(egui::pos2(m.x - s.x / 2.0, y), gl, w);
                y += s.y;
            }
        }
    }
}

/// titik dunia → layar 3D
pub(super) fn ke_layar(q: [f64; 3], o: [f64; 3], rect: egui::Rect, vp: Mat4) -> Option<egui::Pos2> {
    let c = vp * Vec4::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32, 1.0);
    (c.w > 1e-6).then(|| egui::pos2(rect.left() + (c.x / c.w + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - c.y / c.w) / 2.0 * rect.height()))
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn titik_dan_ruas_terdekat() {
        let g = Poligon {
            v: vec![[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0], [500.0, 0.0]],
            a: vec![cp::Arc { v: vec![0, 1, 2, 3, 0], l: 0, r: -1 }, cp::Arc { v: vec![1, 4], l: -1, r: -1 }],
        };
        let z = [0.0; 5];
        let ke = |q: [f64; 3]| Some(egui::pos2(q[0] as f32, q[1] as f32));
        assert_eq!(titik_dekat(&g, &z, egui::pos2(95.0, 3.0), 11.0, &ke), Some(1));
        assert_eq!(titik_dekat(&g, &z, egui::pos2(50.0, 3.0), 11.0, &ke), None);
        // batas luar–luar tidak bisa disentuh
        assert_eq!(titik_dekat(&g, &z, egui::pos2(500.0, 0.0), 11.0, &ke), None);
        assert_eq!(ruas_dekat(&g, &z, egui::pos2(300.0, 1.0), &ke), None);
        let (a, k, t) = ruas_dekat(&g, &z, egui::pos2(103.0, 25.0), &ke).unwrap();
        assert!((a, k) == (0, 1) && (t - 0.25).abs() < 1e-3, "{a} {k} {t}");
        // perspektif: y dunia 0–100 tampil di 1/(1 + y/50) → titik di layar 50 = y dunia 50, bukan 75
        let kp = |q: [f64; 3]| Some(egui::pos2(q[0] as f32, (100.0 / (1.0 + q[1] / 50.0)) as f32));
        let (a, k, t) = ruas_dekat(&g, &z, egui::pos2(103.0, 50.0), &kp).unwrap();
        assert!((a, k) == (0, 1) && (t - 0.5).abs() < 1e-3, "{a} {k} {t}");
        assert_eq!(ruas_dekat(&g, &z, egui::pos2(110.0, 25.0), &ke), None);
    }
}
