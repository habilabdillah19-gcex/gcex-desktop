//! Jendela Desain → Trim topografi (a22 ttWin): potong string topo dengan poligon batas (digambar / jejak pit),
//! buang luar atau dalam, hasil menjadi lapisan topo baru `<nama>_trim`; ekspor STR / DXF garis / DXF permukaan.
use super::*;

#[derive(Default)]
pub struct TrimUi {
    pub buka: bool,
    pub ring: Option<Vec<[f64; 2]>>,
    pub buang_dalam: bool,
    pub pilih: usize,
    /// (indeks lapisan hasil, indeks lapisan asal)
    pub hasil: Option<(usize, usize)>,
    pub tin: Option<ps_core::tin_pit::TinPit>,
}

impl App {
    fn topo_idx(&self) -> Vec<usize> {
        (0..self.lapisan.len()).filter(|&i| self.lapisan[i].jenis == impor::Jenis::Topo).collect()
    }

    pub(super) fn trim_terapkan(&mut self) {
        let ix = self.topo_idx();
        let Some(&i) = ix.get(self.trim.pilih).or(ix.first()) else {
            self.pesan = t("Impor topografi dulu.").into();
            return;
        };
        let Some(ring) = self.trim.ring.clone() else {
            self.pesan = t("Tentukan batas trim dulu.").into();
            return;
        };
        let l = self.lapisan[i].garis.clone();
        let o = l.iter().flatten().next().map_or([0.0; 3], |p| [(p[0] + 0.5).floor(), (p[1] + 0.5).floor(), 0.0]);
        match ps_core::trim_topo::terapkan(&l, &ring, !self.trim.buang_dalam, o) {
            Ok(h) => {
                let s = ps_core::proyek_pit::SetString { nama: format!("{}_trim", self.lapisan[i].nama), l: h.l, tampil: true, ..Default::default() };
                let mut lp = impor::Lapisan::dari_string(impor::Jenis::Topo, &s, None);
                lp.ukuran = 0;
                self.lapisan[i].tampil = false;
                self.lapisan.push(lp);
                self.trim.hasil = Some((self.lapisan.len() - 1, i));
                self.trim.tin = Some(h.tin);
                self.pesan = tr!("Trim selesai: {} segmen.", self.lapisan.last().map_or(0, |l| l.garis.len()));
                self.lapbm_permukaan();
                self.kotor = true;
            }
            Err(e) => self.pesan = e,
        }
    }

    pub(super) fn trim_kembalikan(&mut self) {
        if let Some((h, a)) = self.trim.hasil.take() {
            if h < self.lapisan.len() {
                self.lapisan.remove(h);
            }
            if a < self.lapisan.len() {
                self.lapisan[a].tampil = true;
            }
            self.trim.tin = None;
            self.lapbm_permukaan();
            self.kotor = true;
        }
    }

    pub(super) fn trim_ekspor(&mut self, jenis: u8, path: Option<std::path::PathBuf>) {
        let Some((h, _)) = self.trim.hasil else { return };
        let lp = &self.lapisan[h];
        let (ext, isi) = match jenis {
            0 => ("str", ps_core::trim_topo::teks_str(&lp.nama, &pit_ui::tanggal_str(), &lp.garis)),
            1 => ("dxf", ps_core::trim_topo::teks_dxf(&ps_core::ekspor_pit::dxf_head(), &lp.garis)),
            _ => match &self.trim.tin {
                Some(tn) => ("dxf", ps_core::trim_topo::teks_dxf_permukaan(&ps_core::ekspor_pit::dxf_head(), tn)),
                None => return,
            },
        };
        let nama = format!("{}{}.{ext}", lp.nama, if jenis == 2 { "_surface" } else { "" });
        let Some(p) = path.or_else(|| rfd::FileDialog::new().set_file_name(&nama).save_file()) else { return };
        self.pesan = match std::fs::write(&p, isi) {
            Ok(_) => tr!("Tersimpan: {}", p.display()),
            Err(e) => e.to_string(),
        };
    }

    pub(super) fn jendela_trim(&mut self, ctx: &egui::Context) {
        if !self.trim.buka {
            return;
        }
        let mut buka = true;
        let (mut gambar, mut jejak, mut terap, mut balik, mut eks) = (false, false, false, false, None);
        let ix = self.topo_idx();
        egui::Window::new(t("✂ Trim topografi")).open(&mut buka).default_width(400.0).resizable(false).show(ctx, |ui| {
            if ix.is_empty() {
                ui.label(t("Impor topografi dulu."));
                return;
            }
            ui.horizontal(|ui| {
                ui.label(tebal("1."));
                ui.label(t("Topografi"));
                let cur = ix.get(self.trim.pilih).copied().unwrap_or(ix[0]);
                egui::ComboBox::from_id_salt("trim_topo").selected_text(self.lapisan[cur].nama.clone()).show_ui(ui, |ui| {
                    for (k, &i) in ix.iter().enumerate() {
                        ui.selectable_value(&mut self.trim.pilih, k, self.lapisan[i].nama.clone());
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label(tebal("2."));
                let on = self.dig.aktif == Some("trim");
                let lb = if on { format!("✓ {}", t("Selesai")) } else { t("✎ Gambar batas").to_string() };
                if ui.selectable_label(on, lb).clicked() {
                    gambar = true;
                }
                if ui.add_enabled(self.pf.hasil.is_some(), egui::Button::new(t("Jejak pit"))).clicked() {
                    jejak = true;
                }
            });
            ui.small(RichText::new(match &self.trim.ring {
                Some(r) => tr!("Batas: {} titik", r.len()),
                None => t("Belum ada batas.").to_string(),
            }).color(redup()));
            ui.horizontal(|ui| {
                ui.label(tebal("3."));
                ui.radio_value(&mut self.trim.buang_dalam, false, t("Buang di luar"));
                ui.radio_value(&mut self.trim.buang_dalam, true, t("Buang di dalam"));
            });
            ui.horizontal(|ui| {
                if ui.add_enabled(self.trim.ring.is_some(), egui::Button::new(t("Terapkan"))).clicked() {
                    terap = true;
                }
                if ui.add_enabled(self.trim.hasil.is_some(), egui::Button::new(t("Kembalikan"))).clicked() {
                    balik = true;
                }
            });
            ui.add_enabled_ui(self.trim.hasil.is_some(), |ui| {
                ui.horizontal(|ui| {
                    if ui.button(".str").clicked() { eks = Some(0); }
                    if ui.button(t(".dxf garis")).clicked() { eks = Some(1); }
                    if ui.button(t(".dxf permukaan")).clicked() { eks = Some(2); }
                });
            });
        });
        if !buka {
            self.trim.buka = false;
        }
        if gambar {
            if self.dig.aktif == Some("trim") { self.dig_selesai(); } else { self.dig_mulai("trim"); }
        }
        if jejak {
            if let Some(h) = &self.pf.hasil {
                if let Some(c) = h.hasil.foot.iter().max_by_key(|f| f.len()) {
                    self.trim.ring = Some(c.clone());
                }
            }
        }
        if terap { self.trim_terapkan(); }
        if balik { self.trim_kembalikan(); }
        if let Some(j) = eks { self.trim_ekspor(j, None); }
    }
}
