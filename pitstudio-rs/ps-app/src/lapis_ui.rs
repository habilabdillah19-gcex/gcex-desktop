//! Lapisan jadwal (a78): blok tambang & Block model 3D disembunyikan satu per satu atau sekaligus ("Hanya permukaan"), keburaman blok;
//! letak & keadaan legenda (a75). Diingat per komputer di `PitStudio_lapis.json` di samping .exe.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Pref {
    /// nomor antrean / kunci periode di atas blok
    pub label: bool,
    /// keburaman warna & kerangka blok tambang 0–1
    pub op: f32,
    /// sudut kiri atas legenda relatif terhadap 3D
    pub lg: Option<[f32; 2]>,
    pub lg_min: bool,
    /// ringkasan grade × tonnage desain otomatis (a46)
    pub auto_gt: bool,
    /// ukuran tulisan & panel (a76), 1 = 100 %
    pub fz: f32,
    /// kurangi gerakan (a99f): tanpa animasi panel / menu
    pub tenang: bool,
}
impl Default for Pref {
    fn default() -> Pref {
        Pref { label: true, op: 1.0, lg: None, lg_min: false, auto_gt: true, fz: 1.0, tenang: false }
    }
}
#[derive(Default, Clone)]
pub struct LapisUi {
    pub p: Pref,
    /// "Hanya permukaan": semua kerangka, blok dan Block model 3D disembunyikan sementara
    pub solo: bool,
}
fn berkas() -> Option<std::path::PathBuf> {
    std::env::current_exe().ok().map(|p| p.with_file_name("PitStudio_lapis.json"))
}
impl LapisUi {
    pub fn muat() -> LapisUi {
        let p = berkas().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        LapisUi { p, solo: std::env::var_os("PITSTUDIO_SOLO").is_some() }
    }
    /// ukuran tulisan & animasi ke antarmuka (dipanggil saat mulai dan saat diubah)
    pub fn pasang(&self, ctx: &egui::Context) {
        ctx.set_zoom_factor(self.p.fz.clamp(0.5, 3.0));
        let d = if self.p.tenang { 0.0 } else { egui::Style::default().animation_time };
        ctx.all_styles_mut(|s| s.animation_time = d);
    }
    pub fn simpan(&self) {
        if let (Some(f), Ok(t)) = (berkas(), serde_json::to_string(&self.p)) {
            let _ = std::fs::write(f, t);
        }
    }
}

impl App {
    pub(super) fn blok_tampil(&self) -> bool {
        self.lapis_warna && !self.lx.solo && self.lx.p.op > 0.0
    }

    fn lx_ada(&self) -> bool {
        !self.proyek.blok.is_empty() || (self.b3.on && !self.b3.inst.is_empty())
    }

    /// jumlah baris yang ditambahkan [`App::lx_lapisan`]
    pub(super) fn lx_baris(&self) -> f32 {
        [self.lx_ada(), !self.proyek.blok.is_empty(), self.b3.on || !self.b3.inst.is_empty()].into_iter().filter(|b| *b).count() as f32 + if self.jl.aktif && !self.jl.tugas.is_empty() { 4.0 } else { 0.0 } + f32::from(u8::from(self.say.buka && self.say.hasil.is_some())) + if self.pf.hasil.is_some() { 1.0 } else { 0.0 } + f32::from(u8::from(self.zn_ada()))
    }

    pub(super) fn tombol_solo(&mut self, ui: &mut egui::Ui, nama: &str) {
        let bisa = self.lx.solo || self.lx_ada();
        let r = ui
            .add_enabled(bisa, egui::Button::selectable(self.lx.solo, nama))
            .on_hover_text(t("Hanya permukaan: sembunyikan / tampilkan semua kerangka blok, jalur & batas (rincian per lapisan ada di panel Lapisan)"))
            .on_disabled_hover_text(t("Belum ada blok tambang atau Block model 3D."));
        if r.clicked() {
            self.lx.solo = !self.lx.solo;
            self.kotor = true;
        }
    }

    /// baris tambahan panel Lapisan (disusun dari bawah); true bila 3D perlu digambar ulang
    pub(super) fn lx_lapisan(&mut self, ui: &mut egui::Ui) -> bool {
        if !self.lx_ada() {
            return false;
        }
        let mut ubah = false;
        if !self.proyek.blok.is_empty() {
            if Self::lapis(ui, &mut self.lx.p.label, redup(), t("Blok tambang · label"), !self.lx.solo) {
                self.lx.simpan();
            }
        }
        if !self.b3.inst.is_empty() || self.b3.on {
            Self::lapis(ui, &mut self.b3.on, Color32::from_rgb(0xef, 0x44, 0x44), t("Block model 3D"), !self.lx.solo);
        }
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            self.tombol_solo(ui, if self.lx.solo { t("Tampilkan kerangka") } else { t("Hanya permukaan") });
            if !self.proyek.blok.is_empty() {
                ui.spacing_mut().slider_width = 60.0;
                let lama = self.lx.p.op;
                let r = ui.add(egui::Slider::new(&mut self.lx.p.op, 0.0..=1.0).step_by(0.05).show_value(false)).on_hover_text(t("Transparansi warna & kerangka blok tambang"));
                ui.small(format!("{:.0}%", self.lx.p.op * 100.0));
                // hanya melewati nol yang mengubah isi mesh; selebihnya cukup keburaman GPU
                ubah |= (lama > 0.0) != (self.lx.p.op > 0.0);
                if r.drag_stopped() || (r.changed() && !r.dragged()) {
                    self.lx.simpan();
                }
            }
        });
        ubah
    }
}
