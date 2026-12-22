//! Jendela Desain → Lantai bertingkat + jalan tengah (a23 terWin): sumbu jalan digambar di 3D dari sisi atas lereng ke bawah,
//! RL lantai teratas (otomatis / isian), landasan, aktifkan → *Buat pit* memakai `ps_core::pit_final::buat_ter`.
use super::*;

pub struct TerUi {
    pub buka: bool,
    pub line: Option<Vec<[f64; 2]>>,
    pub z0: Option<f64>,
    pub land: f64,
    pub on: bool,
}

impl Default for TerUi {
    fn default() -> Self {
        TerUi { buka: false, line: None, z0: None, land: 20.0, on: false }
    }
}

impl App {
    /// `TER` aktif untuk *Buat pit*
    pub(super) fn ter_aktif(&self) -> Option<ps_core::desain::teras::Teras> {
        let l = self.ter.line.as_ref().filter(|l| l.len() >= 2 && self.ter.on)?;
        Some(ps_core::desain::teras::Teras { line: l.clone(), z0u: self.ter.z0.unwrap_or(f64::NAN), land: self.ter.land })
    }

    pub(super) fn jendela_teras(&mut self, ctx: &egui::Context) {
        if !self.ter.buka {
            return;
        }
        let mut buka = true;
        let (mut gambar, mut buat) = (false, false);
        egui::Window::new(t("Desain › Lantai bertingkat + jalan tengah")).open(&mut buka).default_width(420.0).resizable(false).show(ctx, |ui| {
            ui.small(RichText::new(t("Untuk pit di lereng: jalan lurus di tengah pit dari atas ke bawah, lantai turun bertingkat mengikuti jalan, badan jalan menjadi taji batuan. Pakai bersama Bentuk awal dari batas topo (atas → bawah). Tinggi bench, sudut muka, lebar & kemiringan jalan dipakai.")).color(redup()));
            ui.add_space(4.0);
            let on = self.dig.aktif == Some("ter");
            ui.horizontal(|ui| {
                ui.label(tebal("1."));
                let lb = if on { format!("✓ {}", t("Selesai")) } else { t("✎ Gambar sumbu jalan").to_string() };
                if ui.selectable_label(on, lb).clicked() {
                    gambar = true;
                }
                ui.small(RichText::new(t("klik dari sisi atas lereng ke bawah, klik ganda = selesai")).color(redup()));
            });
            match &self.ter.line {
                Some(l) => {
                    let mut ln = 0.0;
                    for w in l.windows(2) {
                        ln += ps_core::tin::js_hypot(w[1][0] - w[0][0], w[1][1] - w[0][1]);
                    }
                    ui.small(RichText::new(tr!("Sumbu: {} titik · panjang {} m", l.len(), angka(ln, 1))).color(redup()));
                }
                None => {
                    ui.small(RichText::new(t("Belum ada sumbu.")).color(redup()));
                }
            }
            ui.horizontal(|ui| {
                ui.label(tebal("2."));
                ui.label(t("RL lantai teratas"));
                let mut oto = self.ter.z0.is_none();
                if ui.checkbox(&mut oto, t("otomatis")).changed() {
                    self.ter.z0 = if oto { None } else { Some(300.0) };
                }
                if let Some(z) = self.ter.z0.as_mut() {
                    ui.add(egui::DragValue::new(z).speed(1.0).suffix(" m"));
                }
                ui.label(t("landasan"));
                ui.add(egui::DragValue::new(&mut self.ter.land).speed(1.0).range(0.0..=500.0).suffix(" m"));
            });
            ui.horizontal(|ui| {
                ui.label(tebal("3."));
                ui.checkbox(&mut self.ter.on, t("aktifkan"));
                if ui.add_enabled(self.ter.line.is_some() && self.pf.jalan.is_none(), egui::Button::new(t("▶ Buat pit"))).clicked() {
                    buat = true;
                }
            });
            if self.ter.on && self.ter.line.is_some() {
                ui.small(RichText::new(t("✓ aktif — \"Buat pit\" memakai lantai bertingkat.")).color(Color32::from_rgb(0x2b, 0x8a, 0x3e)));
            } else {
                ui.small(RichText::new(t("Belum aktif.")).color(redup()));
            }
        });
        if gambar {
            if self.dig.aktif == Some("ter") {
                self.dig_selesai();
            } else {
                self.dig_mulai("ter");
            }
        }
        if buat {
            self.ter.on = true;
            self.buat_pit();
        }
        if !buka {
            self.ter.buka = false;
            if self.dig.aktif == Some("ter") {
                self.dig_batal();
            }
        }
    }
}
