//! Jendela Desain → Jalan penghubung dua lantai (a26 lnkWin): garis dari tepi lantai A ke tepi lantai B digambar di 3D,
//! kemiringan (kosong = kemiringan jalan), aktifkan → *Buat pit* memakai `ps_core::pit_final::buat_dgn`.
use super::*;
use ps_core::desain::{Konteks, penghubung};

pub struct LnkUi {
    pub buka: bool,
    pub garis: Option<[[f64; 2]; 2]>,
    /// RL lantai area di dekat A (NaN = belum diketahui); untuk tampilan, Buat pit menghitungnya sendiri
    pub z0: f64,
    pub g: Option<f64>,
    pub on: bool,
}

impl Default for LnkUi {
    fn default() -> Self {
        LnkUi { buka: false, garis: None, z0: f64::NAN, g: None, on: false }
    }
}

impl LnkUi {
    fn panjang(&self) -> f64 {
        self.garis.map_or(0.0, |[a, b]| ps_core::tin::js_hypot(b[0] - a[0], b[1] - a[1]))
    }
    /// kemiringan yang dipakai (%); `rg` = kemiringan jalan rencana
    fn miring(&self, rg: Option<f64>) -> f64 {
        self.g.or(rg).filter(|g| *g > 0.0).unwrap_or(10.0).max(1.0)
    }
    /// (bagian panjang 0–1, beda tinggi dari lantai) di A, punggungan, B
    pub fn profil(&self, rg: Option<f64>) -> [(f64, f64); 3] {
        [(0.0, 0.0), (0.5, self.miring(rg) / 100.0 * self.panjang() / 2.0), (1.0, 0.0)]
    }
}

impl App {
    /// `LNK` aktif untuk *Buat pit*
    pub(super) fn lnk_aktif(&self) -> Option<penghubung::Penghubung> {
        let [a, b] = self.lnk.garis.filter(|_| self.lnk.on)?;
        Some(penghubung::Penghubung { a, b, z0: f64::NAN, g: self.lnk.g.unwrap_or(0.0) })
    }

    /// label RL pit di 3D (`labels`); label yang bertumpuk di layar dilewati
    pub(super) fn label_rl_overlay(&self, p: &egui::Painter, ke: &dyn Fn(f64, f64, f64) -> Option<egui::Pos2>) {
        // permukaan jadwal menggantikan pit: labelnya ikut disembunyikan
        let jadwal = self.jl_tampil() || (self.tampil.sampai_periode > 0 && self.mj_aktif());
        let Some(h) = self.pf.hasil.as_ref().filter(|_| self.lapis_label && !jadwal) else { return };
        let u = self.lnk_aktif().map(|u| penghubung::Penghubung { z0: self.lnk.z0, ..u }).filter(|u| u.z0.is_finite());
        let (w, g) = (self.prm_f("rW").unwrap_or(12.0), self.prm_f("rG").unwrap_or(10.0));
        let mut l = penghubung::label_rl(&h.hasil.s, u.as_ref().map(|u| (u, w, g)));
        if let Some(rl) = self.pf.sampai {
            l.retain(|l| l.rl >= rl - 0.05);
        }
        // lantai & simpang didahulukan
        l.sort_by_key(|l| l.jenis == penghubung::JenisLabel::Crest);
        let mut ada: Vec<egui::Rect> = Vec::new();
        for mut l in l {
            // titik label di atas topografi (bagian string yang tidak digali): pindah ke titik paling timur yang tergali
            let atas = |p: &[f64; 3]| p[2] > h.topo_z(p[0], p[1]) + 0.05;
            if l.jenis == penghubung::JenisLabel::Crest && atas(&l.p) {
                let q = h.hasil.s.iter().filter(|s| s.t == "crest").flat_map(|s| &s.pts).filter(|p| (p[2] - l.rl).abs() < 0.05 && !atas(p)).max_by(|a, b| a[0].total_cmp(&b[0]));
                let Some(q) = q else { continue };
                l.p = [q[0], q[1], l.p[2]];
            }
            let Some(c) = ke(l.p[0], l.p[1], l.p[2]) else { continue };
            let rl = ps_core::js::to_fixed(l.rl, 1).trim_end_matches(".0").to_string();
            let (s, warna) = match l.jenis {
                penghubung::JenisLabel::Crest => (format!("RL {rl}"), Color32::from_rgb(0x1b, 0x2a, 0x4e)),
                penghubung::JenisLabel::Lantai => (tr!("Lantai RL {}", rl), Color32::from_rgb(0xc9, 0x2a, 0x2a)),
                penghubung::JenisLabel::Simpang => (tr!("Simpang jalan RL {}", rl), Color32::from_rgb(0xb4, 0x53, 0x09)),
            };
            let g = p.layout_no_wrap(s, egui::FontId::proportional(11.5), warna);
            let r = egui::Rect::from_center_size(c, g.size() + Vec2::new(8.0, 3.0));
            if ada.iter().any(|a| a.intersects(r)) {
                continue;
            }
            p.rect_filled(r, 3.0, Color32::from_rgba_unmultiplied(255, 255, 255, 225));
            p.galley(r.min + Vec2::new(4.0, 1.5), g, warna);
            ada.push(r);
        }
    }

    fn lnk_konteks(&self) -> Option<Konteks> {
        Konteks::dari_pit(self.pit.as_ref()?).ok()
    }

    /// `lnkSet`: garis A → B dari gambar di 3D
    pub(super) fn lnk_garis(&mut self, a: [f64; 2], b: [f64; 2]) {
        if ps_core::tin::js_hypot(b[0] - a[0], b[1] - a[1]) < 5.0 {
            self.pesan = t("Jalan penghubung perlu 2 titik berjarak ≥ 5 m.").into();
            return;
        }
        self.lnk.garis = Some([a, b]);
        self.lnk.z0 = self.lnk_konteks().map_or(f64::NAN, |k| penghubung::rl_lantai(&k, a));
        self.dig = Default::default();
    }

    /// kait uji `PITSTUDIO_PENGHUBUNG`
    pub(super) fn lnk_kait(&mut self, v: &str) {
        let (r, g) = v.split_once('|').unwrap_or((v, ""));
        let q: Vec<f64> = r.split([',', ';']).filter_map(|x| x.trim().parse().ok()).collect();
        if q.len() == 4 {
            self.lnk_garis([q[0], q[1]], [q[2], q[3]]);
            self.lnk.g = g.parse().ok();
            if g == "pas" {
                self.lnk_pas();
            }
            self.lnk.on = true;
            self.lnk.buka = true;
        }
    }

    fn lnk_pas(&mut self) {
        if let (Some([a, b]), Some(k)) = (self.lnk.garis, self.lnk_konteks()) {
            self.lnk.g = Some(penghubung::pas(&k, a, b));
        }
    }

    pub(super) fn jendela_penghubung(&mut self, ctx: &egui::Context) {
        if !self.lnk.buka {
            return;
        }
        let mut buka = true;
        let (mut gambar, mut buat, mut pas) = (false, false, false);
        let rg = self.prm_f("rG");
        let mode = self.pit.as_ref().and_then(|p| p["base"]["mode"].as_str()).unwrap_or("bot").to_string();
        egui::Window::new(t("Desain › Jalan penghubung dua lantai")).open(&mut buka).default_pos([252.0, 104.0]).default_width(420.0).resizable(false).show(ctx, |ui| {
            ui.small(RichText::new(t("Desain dari dasar dengan dua area pada RL dasar sama: jalan naik dari tepi lantai A ke punggungan lalu turun ke tepi lantai B, sehingga kedua lubang menjadi satu pit. Lebar & kemiringan jalan rencana dipakai.")).color(redup()));
            ui.add_space(4.0);
            let on = self.dig.aktif == Some("lnk");
            ui.horizontal(|ui| {
                ui.label(tebal("1."));
                let lb = if on { format!("✓ {}", t("Selesai")) } else { t("✎ Gambar jalan (tepi A → tepi B)").to_string() };
                if ui.selectable_label(on, lb).clicked() {
                    gambar = true;
                }
            });
            ui.small(RichText::new(t("klik tepi lantai A lalu tepi lantai B, klik ganda = selesai")).color(redup()));
            if self.lnk.garis.is_some() {
                let zt = self.lnk.z0 + self.lnk.profil(rg)[1].1;
                ui.small(RichText::new(tr!("Jalan {} m · RL {} → {} (tengah) → {} · {}%", angka(self.lnk.panjang(), 1), angka(self.lnk.z0, 1), angka(zt, 1), angka(self.lnk.z0, 1), angka(self.lnk.miring(rg), 1))).color(redup()));
            } else {
                ui.small(RichText::new(t("Belum ada jalan.")).color(redup()));
            }
            ui.horizontal(|ui| {
                ui.label(tebal("2."));
                let mut ikut = self.lnk.g.is_none();
                if ui.checkbox(&mut ikut, t("ikut kemiringan jalan")).changed() {
                    self.lnk.g = if ikut { None } else { Some(self.lnk.miring(rg)) };
                }
                if let Some(g) = self.lnk.g.as_mut() {
                    ui.add(egui::DragValue::new(g).speed(0.1).range(1.0..=50.0).max_decimals(3).suffix(" %"));
                }
                if ui.add_enabled(self.lnk.garis.is_some(), egui::Button::new(t("↕ Pas ke RL bench"))).on_hover_text(t("Hitung kemiringan supaya puncak jalan jatuh tepat di RL bench terdekat")).clicked() {
                    pas = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label(tebal("3."));
                ui.checkbox(&mut self.lnk.on, t("aktifkan"));
                if ui.add_enabled(self.lnk.garis.is_some() && self.pf.jalan.is_none(), egui::Button::new(t("▶ Buat pit"))).clicked() {
                    buat = true;
                }
            });
            if mode != "bot" {
                ui.small(RichText::new(t("⚠ Hanya berlaku untuk desain dari dasar pit (bawah → atas).")).color(Color32::from_rgb(0xc9, 0x2a, 0x2a)));
            } else if self.lnk.on && self.lnk.garis.is_some() {
                ui.small(RichText::new(t("✓ aktif — \"Buat pit\" memakai jalan penghubung.")).color(Color32::from_rgb(0x2b, 0x8a, 0x3e)));
            } else {
                ui.small(RichText::new(t("Belum aktif.")).color(redup()));
            }
        });
        if gambar {
            if self.dig.aktif == Some("lnk") {
                self.dig_selesai();
            } else {
                self.dig_mulai("lnk");
            }
        }
        if pas {
            self.lnk_pas();
        }
        if buat {
            self.lnk.on = true;
            self.buat_pit();
        }
        if !buka {
            self.lnk.buka = false;
            if self.dig.aktif == Some("lnk") {
                self.dig_batal();
            }
        }
    }
}
