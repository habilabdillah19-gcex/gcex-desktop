//! Project tree (kiri): Proyek ▸ Data masukan / Pemodelan / Optimasi / Hasil ▸ Shell. Satu simpul per konsep; simpul yang tidak
//! berlaku pada sumber data / pilihan sekarang disembunyikan (sama dengan HTML 0.1.14).
use crate::*;
use eframe::egui::{self, RichText};
use pso_core::sesi::fmt_id;

struct Daun { id: &'static str, label: &'static str, ok: bool, lencana: Option<String>, grup: &'static str, fokus: Option<&'static str>, tampil: bool }

/// Grup di cabang Pemodelan / Optimasi (urutan sama dengan menu Model / Optimasi).
pub const TREE_PEMODELAN: [&str; 4] = ["Sumber & grid block model", "Estimasi kadar", "Vein konseptual", "Block model konseptual"];
pub const TREE_OPTIMASI: [&str; 4] = ["Ekonomi", "Lereng", "Jadwal & NPV", "Jenis optimasi"];

impl App {
    fn baris_tree(&mut self, ui: &mut egui::Ui, dalam: usize, id: &str, label: &str, panah: Option<bool>, lencana: Option<&str>, titik: Option<bool>) -> egui::Response {
        let w = self.w();
        let pilih = self.simpul == id;
        let tinggi = 19.0;
        let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), tinggi), egui::Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, pilih, label)); // pembaca layar & naskah demo
        if pilih { ui.painter().rect_filled(r, 0.0, w.pilih); } else if resp.hovered() { ui.painter().rect_filled(r, 0.0, w.panel2); }
        let x0 = r.left() + 6.0 + dalam as f32 * 14.0;
        let c = if pilih { w.pilih_teks } else { w.teks };
        if let Some(buka) = panah {
            let p = egui::pos2(x0 + 4.0, r.center().y);
            let pts = if buka { vec![p + egui::vec2(-3.0, -2.0), p + egui::vec2(3.0, -2.0), p + egui::vec2(0.0, 3.0)] } else { vec![p + egui::vec2(-2.0, -3.0), p + egui::vec2(-2.0, 3.0), p + egui::vec2(3.0, 0.0)] };
            ui.painter().add(egui::Shape::convex_polygon(pts, c, egui::Stroke::NONE));
        }
        let mut x = x0 + 12.0;
        if let Some(ok) = titik {
            ui.painter().circle_filled(egui::pos2(x + 3.0, r.center().y), 3.0, if ok { w.oke } else { w.garis });
            x += 10.0;
        }
        let g = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(12.5), c);
        ui.painter().galley(egui::pos2(x, r.center().y - g.size().y / 2.0), g.clone(), c);
        if let Some(l) = lencana {
            let gl = ui.painter().layout_no_wrap(l.to_string(), egui::FontId::proportional(10.5), w.redup);
            ui.painter().galley(egui::pos2(r.right() - gl.size().x - 8.0, r.center().y - gl.size().y / 2.0), gl, w.redup);
        }
        resp
    }

    fn cabang(&mut self, ui: &mut egui::Ui, dalam: usize, id: &str, label: &str, lencana: Option<&str>) -> bool {
        let buka = self.tree_buka.contains(id);
        let r = self.baris_tree(ui, dalam, id, label, Some(buka), lencana, None);
        if r.clicked() {
            if buka { self.tree_buka.remove(id); } else { self.tree_buka.insert(id.to_string()); }
        }
        self.tree_buka.contains(id)
    }

    pub fn pohon(&mut self, ui: &mut egui::Ui) {
        let w = self.w();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Project tree").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("«").on_hover_text(self.t("Sembunyikan project tree (Ctrl+B)")).clicked() { self.kiri = false; }
            });
        });
        ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), egui::Stroke::new(1.0, w.garis2));
        let sumber = self.s.s("sumber");
        let ada = |k: &str| self.s.berkas.contains_key(k);
        let bor = |set: &str| ["collar", "survey", "assay"].iter().filter(|j| ada(&format!("{j}{set}"))).count();
        let (pr, vein) = (sumber == "proyek", self.s.s("veinAktif") == "ya");
        let data: Vec<Daun> = vec![
            Daun { id: "csv", label: "Block model (CSV / .mdl)", ok: ada("csvBM"), lencana: None, grup: "Block model (CSV / .mdl)", fokus: Some("csvBM"), tampil: sumber == "csv" },
            Daun { id: "bGC", label: "Bor GC", ok: bor("GC") >= 2, lencana: Some(format!("{}/3", bor("GC"))), grup: "Data bor & wireframe", fokus: Some("collarGC"), tampil: pr },
            Daun { id: "bEXP", label: "Bor EXP", ok: bor("EXP") >= 2, lencana: Some(format!("{}/3", bor("EXP"))), grup: "Data bor & wireframe", fokus: Some("collarEXP"), tampil: pr },
            Daun { id: "wGC", label: "Wireframe GC", ok: ada("wfGC"), lencana: None, grup: "Data bor & wireframe", fokus: Some("wfGC"), tampil: pr },
            Daun { id: "wEXP", label: "Wireframe EXP", ok: ada("wfEXP"), lencana: None, grup: "Data bor & wireframe", fokus: Some("wfEXP"), tampil: pr },
            Daun { id: "topo", label: "Topografi", ok: ada("dtmTopo") || ada("csvTopo"), lencana: None, grup: "Topografi", fokus: None, tampil: true },
            Daun { id: "pit", label: "Pit eksisting", ok: ada("dtmPit") || ada("csvPit"), lencana: None, grup: "Pit eksisting", fokus: None, tampil: true },
            Daun { id: "kor", label: "Koridor vein", ok: ada("strKoridor"), lencana: None, grup: "Vein konseptual", fokus: Some("strKoridor"), tampil: pr && vein },
            Daun { id: "wil", label: "Wilayah", ok: self.s.wilayah.is_some(), lencana: None, grup: "Jenis optimasi", fokus: Some("strWilayah"), tampil: true },
        ].into_iter().filter(|d| d.tampil).collect();
        let grup_model: Vec<&str> = TREE_PEMODELAN.into_iter().filter(|g| self.grup_tampil(g)).collect();
        let shells: Vec<(String, f64)> = self.s.hasil.as_ref().map(|h| h.k.shell.iter().map(|s| (s.label.clone(), s.st.ore)).collect()).unwrap_or_default();
        let n_kand = self.s.hasil.as_ref().map_or(0, |h| h.k.kandidat.len());
        let model_l = self.s.model.as_ref().map(|m| format!("{}×{}×{}", m.nx, m.ny, m.nz)).unwrap_or_else(|| "–".into());
        let nm = self.s.nama_proyek();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let nama = self.t(&nm);
            let r = self.baris_tree(ui, 0, "proyek", &nama, Some(self.tree_buka.contains("proyek")), None, None);
            if r.clicked() { self.pilih_grup("Proyek", Some("namaProyek")); self.simpul = "proyek".into(); if !self.tree_buka.remove("proyek") { self.tree_buka.insert("proyek".into()); } }
            if !self.tree_buka.contains("proyek") { return; }
            let lb = match sumber.as_str() { "proyek" => "proyek", "sintetis" => "sintetis", "csv" => "CSV / .mdl", _ => "" };
            let lb = self.t(lb);
            if self.cabang(ui, 1, "data", &self.t("Data masukan"), Some(&lb)) {
                for d in &data {
                    let r = self.baris_tree(ui, 2, &format!("data:{}", d.id), &self.t(d.label), None, d.lencana.as_deref(), Some(d.ok));
                    if r.clicked() { self.pilih_grup(d.grup, d.fokus); self.simpul = format!("data:{}", d.id); }
                }
            }
            for (cab, judul, daftar) in [("model", "Pemodelan", grup_model), ("optim", "Optimasi", TREE_OPTIMASI.to_vec())] {
                if self.cabang(ui, 1, cab, &self.t(judul), None) {
                    for g in daftar {
                        let r = self.baris_tree(ui, 2, &format!("grup:{g}"), &self.t(g), None, None, None);
                        if r.clicked() { self.pilih_grup(g, None); }
                    }
                }
            }
            if self.cabang(ui, 1, "hasil", &self.t("Hasil"), None) {
                let r = self.baris_tree(ui, 2, "hasil:model", &self.t("Model terbangun"), None, Some(&model_l), None);
                if r.clicked() { self.simpul = "hasil:model".into(); self.tab_kanan = TabKanan::Data; }
                if self.cabang(ui, 2, "shell", &self.t("Shell"), Some(&shells.len().to_string())) {
                    for (x, (lab, ore)) in shells.iter().enumerate() {
                        let r = self.baris_tree(ui, 3, &format!("shell:{x}"), &self.t(lab), None, Some(&format!("{} kt", fmt_id(ore / 1e3, 0))), None);
                        if r.clicked() { self.pilih_shell(x); self.simpul = format!("shell:{x}"); self.tab_kanan = TabKanan::Data; }
                        if r.double_clicked() { self.vp = Vp::Peta; }
                    }
                }
                if n_kand > 0 {
                    let r = self.baris_tree(ui, 2, "hasil:kandidat", &self.t("Kandidat lantai"), None, Some(&n_kand.to_string()), None);
                    if r.clicked() { self.simpul = "hasil:kandidat".into(); self.tab_kanan = TabKanan::Data; }
                }
            }
        });
    }
}
