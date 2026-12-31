//! Tab Analisis "⚑ Potensi terbuka" (HTML `opRun` / `opChart` / `opTable` / `opPlan`): bukti ujung lubang, PDH di
//! bawah dasar GC, tepi terbuka; zona berperingkat P#; lapisan 3D; lubang usulan ke plan "Usulan potensi terbuka".
use crate::{App, Kunci};
use eframe::egui::{self, Color32, Pos2, RichText, Stroke};
use oreworks::potensi::{self as op, HasilOp, ParamOp};

pub const PLAN_USUL: &str = "Usulan potensi terbuka";

#[derive(Default)]
pub struct StateOp {
    pub p: ParamOp,
    pub res: Option<std::sync::Arc<HasilOp>>,
    pub msg: String,
    /// lapisan 3D
    pub l: bool,
    sig: u64,
    pub paksa: bool,
}

fn c32(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn f2(v: f64) -> String {
    oreworks::analisis::ogf(v, 2)
}

impl App {
    fn op_sig(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        format!("{:?}|{:?}|{}|{}", self.an.op.p, self.an.ut, self.an.az, self.an.versi).hash(&mut h);
        h.finish()
    }

    /// `opRun` bila parameter / data berubah; hasil juga ke lapisan 3D
    pub(crate) fn op_hitung(&mut self) {
        let s = self.op_sig();
        if s == self.an.op.sig && !self.an.op.paksa && self.an.op.res.is_some() {
            return;
        }
        self.an.op.sig = s;
        self.an.op.paksa = false;
        let Some(p) = self.proj.clone() else { return };
        let dson = |i: usize| self.on_(Kunci::Dataset(i));
        let hs: Vec<oreworks::analisis::LubangA> = oreworks::ekspor::lubang_aktif(&p, &dson).iter().map(|(h, _)| oreworks::analisis::LubangA::dari(h, h.au.clone())).collect();
        let r = op::op_run(&hs, &self.an.og.x, self.an.og.ce, self.an.og.cn, self.an.az, &self.an.op.p, &self.an.ut, p.origin);
        let r = std::sync::Arc::new(r);
        self.an.op.res = Some(r.clone());
        self.op_lapis();
    }

    /// perbarui data lapisan 3D (ukuran simbol / zona teratas / status plan)
    pub(crate) fn op_lapis(&mut self) {
        let l0 = self.an.lapis.clone();
        let plan: Vec<bool> = self.an.op.res.as_ref().map(|r| r.zones.iter().map(|z| self.tu_ada(&format!("USUL_{}", z.lab))).collect()).unwrap_or_default();
        self.an.lapis = std::sync::Arc::new(oreworks::analisis::Lapis { op: self.an.op.res.clone(), op_p: self.an.op.p.clone(), op_plan: plan, sig_op: l0.sig_op.wrapping_add(1), ..(*l0).clone() });
    }

    /// `tuHas`
    pub(crate) fn tu_ada(&self, id: &str) -> bool {
        self.pl.list.iter().find(|p| p.nm == PLAN_USUL).is_some_and(|p| p.rows.iter().any(|r| r.id == id))
    }

    /// `opPlan`: lubang usulan menembus zona ke plan "Usulan potensi terbuka"
    fn op_plan(&mut self, i: usize) {
        let Some(r) = self.an.op.res.clone() else { return };
        let Some(z) = r.zones.get(i) else { return };
        let id = format!("USUL_{}", z.lab);
        if self.tu_ada(&id) {
            self.an.op.msg = format!("{} sudah punya lubang usulan.", z.lab);
            return;
        }
        self.pl_init_def();
        let ui = match self.pl.list.iter().position(|p| p.nm == PLAN_USUL) {
            Some(i) => i,
            None => {
                let mut p = oreworks::plan::Plan::baru(PLAN_USUL.into(), self.pl.list.len());
                p.col = "#2e7d32".into();
                self.pl.list.push(p);
                self.pl.list.len() - 1
            }
        };
        self.pl.akt = Some(ui);
        let pn = |s: &str, d: f64| {
            let v = oreworks::saring::js_angka(s);
            if v.is_finite() { v } else { d }
        };
        let (az, dip) = (pn(&self.pl.az, 0.0), pn(&self.pl.dip, 60.0));
        let dr = self.drape_sekarang();
        let (e, n, dep) = op::collar_usulan(z, az, dip, &|e, n| self.pl_zf(e, n, &dr));
        self.pl_titik_baru(&[[e, n]]);
        let p = &mut self.pl.list[ui];
        if let Some(rw) = p.rows.last_mut() {
            rw.id = id.clone();
            rw.dep = dep;
            for (k, v) in rw.x.iter_mut() {
                if k == "Comment" {
                    *v = format!("Target {} (potensi terbuka)", z.lab);
                }
            }
            self.an.op.msg = format!(
                "{} dibuat di plan {}: collar E {} N {} RL {}, Az {}° Dip {}°, {} m (menembus {} + 10 m).",
                rw.id,
                p.nm,
                oreworks::komposit::to_fixed_s(rw.e, 1),
                oreworks::komposit::to_fixed_s(rw.n, 1),
                oreworks::komposit::to_fixed_s(rw.z, 0),
                oreworks::bor::js_angka(rw.az),
                oreworks::bor::js_angka(rw.dip),
                oreworks::bor::js_angka(rw.dep),
                z.lab
            );
        }
        self.op_lapis();
    }

    pub(crate) fn tab_op(&mut self, ui: &mut egui::Ui) {
        let mut hitung = false;
        let mut csv = false;
        let mut ubah3d = false;
        {
            let s = &mut self.an.op.p;
            let dv = |ui: &mut egui::Ui, v: &mut f64, sp: f64| ui.add(egui::DragValue::new(v).speed(sp).range(0.0..=1e6)).changed();
            ui.horizontal_wrapped(|ui| {
                ui.label("Au ujung lubang ≥");
                dv(ui, &mut s.au, 0.05);
                ui.label("g/t pada");
                dv(ui, &mut s.len, 0.5);
                ui.label("m terakhir · GT intercept ≥");
                dv(ui, &mut s.gt, 0.05);
                ui.label("g/t·m");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Sel long section");
                dv(ui, &mut s.cell, 1.0);
                ui.label("m · terbuka bila tidak ada intercept dalam");
                dv(ui, &mut s.dist, 1.0);
                ui.label("m · koridor bidang domain ±");
                dv(ui, &mut s.w, 1.0);
                ui.label("m · zona di 3D");
                ubah3d |= ui.add(egui::DragValue::new(&mut s.top).speed(1.0).range(1..=500)).changed();
                ui.label("· ukuran simbol 3D");
                ubah3d |= dv(ui, &mut s.sz, 0.1);
            });
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("▶ Hitung potensi terbuka").clicked() {
                hitung = true;
            }
            if ui.add_enabled(self.an.op.res.is_some(), egui::Button::new("CSV zona")).on_hover_text("Potensi_terbuka.csv").clicked() {
                csv = true;
            }
            ui.checkbox(&mut self.an.op.l, "Lapisan 3D");
            if !self.an.op.msg.is_empty() {
                ui.label(RichText::new(&self.an.op.msg).small().color(crate::tema::redup()));
            }
        });
        ui.label(RichText::new("Bin & statistik dasar GC dari tab Belum teruji; strike = strike Analisis. → Plan bor: lubang usulan di plan \"Usulan potensi terbuka\" (Az/Dip dari pengaturan Plan bor), menembus zona + 10 m.").small().color(crate::tema::redup()));
        if hitung {
            self.an_hitung(true);
            self.an.op.paksa = true;
        }
        self.op_hitung();
        if ubah3d {
            self.op_lapis();
        }
        if csv {
            if let Some(r) = &self.an.op.res {
                let t = op::csv(r);
                self.gis_tulis("Potensi_terbuka.csv", t.as_bytes(), false);
            }
        }
        let w = ui.available_width().max(820.0);
        let (rc, resp) = ui.allocate_exact_size(egui::vec2(w, 440.0), egui::Sense::hover());
        let p = ui.painter_at(rc);
        p.rect_filled(rc, 0.0, Color32::WHITE);
        let mut pts: Vec<(Pos2, String)> = Vec::new();
        self.op_grafik(&p, rc, &mut pts);
        if let Some(m) = resp.hover_pos() {
            if let Some(b) = pts.iter().filter(|q| q.0.distance(m) <= 7.0).min_by(|x, y| x.0.distance(m).total_cmp(&y.0.distance(m))) {
                resp.on_hover_text_at_pointer(b.1.clone());
            }
        }
        let Some(r) = self.an.op.res.clone() else { return };
        let mut ke_plan = None;
        ui.add_space(6.0);
        egui::Grid::new("opt").striped(true).num_columns(13).show(ui, |ui| {
            for h in ["Zona", "Skor", "Bukti", "Terbuka ke", "Domain", "Easting", "Northing", "RL", "GT maks", "Au maks", "Belum teruji GC", "Lubang", ""] {
                ui.label(RichText::new(h).strong());
            }
            ui.end_row();
            for (i, z) in r.zones.iter().take(60).enumerate() {
                let ada = self.tu_ada(&format!("USUL_{}", z.lab));
                ui.label(RichText::new(&z.lab).strong());
                ui.label(oreworks::komposit::to_fixed_s(z.score, 1));
                ui.horizontal(|ui| {
                    if ada {
                        ui.label(RichText::new("✓ diusulkan").strong().color(crate::tema::jelas(Color32::from_rgb(0x2e, 0x7d, 0x32))));
                    }
                    for t in &z.ty {
                        let s = match *t {
                            "eoh" => "▼ ujung lubang",
                            "pdh" => "◆ PDH",
                            _ => "■ tepi",
                        };
                        ui.label(RichText::new(s).color(c32(op::warna(t))));
                    }
                });
                ui.label(z.dirs.join(", "));
                ui.label(if z.doms.is_empty() { "–".into() } else { z.doms.join(", ") });
                ui.label(oreworks::komposit::to_fixed_s(z.e, 1));
                ui.label(oreworks::komposit::to_fixed_s(z.n, 1));
                ui.label(oreworks::komposit::to_fixed_s(z.z, 0));
                ui.label(f2(z.gt));
                ui.label(f2(z.au));
                ui.label(if z.ut { "ya" } else { "–" });
                ui.label(format!("{}{}", z.ids.iter().take(3).cloned().collect::<Vec<_>>().join(", "), if z.ids.len() > 3 { " …" } else { "" })).on_hover_text(z.ids.join(", "));
                if ui.add_enabled(!ada, egui::Button::new("→ Plan bor")).on_hover_text("Buat lubang usulan di plan Usulan potensi terbuka (Az/Dip dari pengaturan Plan bor)").clicked() {
                    ke_plan = Some(i);
                }
                ui.end_row();
            }
        });
        if let Some(i) = ke_plan {
            self.op_plan(i);
        }
    }

    /// `opChart`
    fn op_grafik(&self, p: &egui::Painter, r: egui::Rect, pts: &mut Vec<(Pos2, String)>) {
        let Some(res) = &self.an.op.res else {
            p.text(r.center(), egui::Align2::CENTER_CENTER, "Klik \"Hitung potensi terbuka\".", egui::FontId::proportional(12.0), Color32::from_gray(0x88));
            return;
        };
        let xi = &self.an.og.x;
        let all: Vec<(f64, f64)> = xi.iter().map(|q| (q.s, q.z)).chain(res.f.iter().map(|f| (f.s, f.z))).collect();
        if all.is_empty() {
            return;
        }
        let b = egui::Rect::from_min_size(r.min + egui::vec2(60.0, 16.0), egui::vec2(r.width() - 90.0, r.height() - 58.0));
        let mm = |k: usize| all.iter().map(|q| if k == 0 { q.0 } else { q.1 }).fold([f64::INFINITY, f64::NEG_INFINITY], |m, v| [m[0].min(v), m[1].max(v)]);
        let (sx, sz) = (mm(0), mm(1));
        let azd = res.az.to_degrees();
        let sp = oreworks::struktur::dir_n(azd);
        let (x, y) = crate::ui_analisis::sumbu_pub(p, b, [sx[0] - 15.0, sx[1] + 15.0], [sz[0] - 10.0, sz[1] + 10.0], &format!("Jarak sepanjang strike (m) → {sp}"), "RL (m)");
        for q in xi {
            p.circle_filled(Pos2::new(x(q.s), y(q.z)), 2.0, Color32::from_rgba_unmultiplied(120, 130, 150, 115));
        }
        let ce = c32(op::warna("edge"));
        for f in &res.f {
            let (px, py) = (x(f.s), y(f.z));
            let c = c32(op::warna(f.t));
            match f.t {
                "edge" => {
                    p.rect_filled(egui::Rect::from_center_size(Pos2::new(px, py), egui::vec2(8.0, 8.0)), 0.0, c);
                    for d in &f.dirs {
                        let v: [f32; 2] = match d.as_str() {
                            "atas" => [0.0, -1.0],
                            "bawah" => [0.0, 1.0],
                            s if s == sp => [1.0, 0.0],
                            _ => [-1.0, 0.0],
                        };
                        let e = Pos2::new(px + v[0] * 16.0, py + v[1] * 16.0);
                        p.line_segment([Pos2::new(px, py), e], Stroke::new(2.0, ce));
                        p.add(egui::Shape::convex_polygon(vec![e, Pos2::new(px + v[0] * 11.0 - v[1] * 4.0, py + v[1] * 11.0 - v[0] * 4.0), Pos2::new(px + v[0] * 11.0 + v[1] * 4.0, py + v[1] * 11.0 + v[0] * 4.0)], ce, Stroke::NONE));
                    }
                }
                "eoh" => {
                    p.add(egui::Shape::convex_polygon(vec![Pos2::new(px - 5.0, py - 4.0), Pos2::new(px + 5.0, py - 4.0), Pos2::new(px, py + 5.0)], c, Stroke::NONE));
                }
                _ => {
                    p.add(egui::Shape::convex_polygon(vec![Pos2::new(px, py - 6.0), Pos2::new(px + 5.0, py), Pos2::new(px, py + 6.0), Pos2::new(px - 5.0, py)], c, Stroke::NONE));
                }
            }
            let mut t = format!("{}\n{}{}\nRL {}", op::nama(f.t), f.id, if f.dom.is_empty() { String::new() } else { format!(" · {}", f.dom) }, oreworks::komposit::to_fixed_s(f.z, 0));
            if f.t == "eoh" {
                let (n, s) = crate::ui_unsur::utama();
                t += &format!(" · Au ujung {} g/t · {} m mineralisasi di ujung", f2(f.au), f2(f.m)).replacen("Au", &n, 1).replacen("g/t", &s, 1);
            } else {
                t += &format!(" · GT {} · Au {}", f2(f.gt), f2(f.au)).replacen("Au", &crate::ui_unsur::utama().0, 1);
            }
            if !f.dirs.is_empty() {
                t += &format!("\nTerbuka ke: {}", f.dirs.join(", "));
            }
            if let (Some(bl), "pdh") = (f.below, f.t) {
                t += &format!("\n{} m di bawah dasar GC", oreworks::komposit::to_fixed_s(bl, 0));
            }
            pts.push((Pos2::new(px, py), t));
        }
        let merah = Color32::from_rgb(0xff, 0x17, 0x44);
        for z in res.zones.iter().take(if self.an.op.p.top > 0 { self.an.op.p.top } else { 15 }) {
            let (px, py) = (x(z.s), y(z.z));
            p.circle_stroke(Pos2::new(px, py), 11.0, Stroke::new(1.5, merah));
            p.text(Pos2::new(px + 12.0, py - 8.0), egui::Align2::LEFT_BOTTOM, &z.lab, egui::FontId::proportional(11.0), merah);
        }
        let mut lx = b.left() + 8.0;
        for (t, s) in [("eoh", "▼ "), ("pdh", "◆ "), ("edge", "■→ ")] {
            let g = p.text(Pos2::new(lx, b.top() + 12.0), egui::Align2::LEFT_BOTTOM, format!("{s}{}", op::nama(t)), egui::FontId::proportional(11.0), c32(op::warna(t)));
            lx = g.right() + 16.0;
        }
        p.text(Pos2::new(lx, b.top() + 12.0), egui::Align2::LEFT_BOTTOM, "○ P# = zona berperingkat", egui::FontId::proportional(11.0), merah);
    }
}
