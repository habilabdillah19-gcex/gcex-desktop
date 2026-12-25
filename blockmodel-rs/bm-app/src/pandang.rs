//! Tampilan 3D dan Penampang 2D: gambar, mouse, sayatan, ukur, legenda, skala, simpan PNG.
use crate::bahasa::tr;
use crate::kamera::{Kamera, P3, Proyeksi};
use crate::render3d::{Gambar, Lapis, Ruas, Titik};
use crate::sesi::kunci;
use crate::tampil::Alat;
use crate::ui_blok::{angka, baca_angka};
use crate::{App, tema};
use bm_core::js;
use bm_core::model::Model;
use bm_core::sayatan::{Bebas, Geom, Mode, garis_bebas};
use bm_core::ukur::{self, Ukur};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, pos2, vec2};
use eframe::egui_wgpu;
use glam::{DMat4, DVec3};

const KUNING: Color32 = Color32::from_rgb(0xFC, 0xC4, 0x19);
/// di atas ini blok di bawah kursor baru dicari saat kursor berhenti
const BATAS_HOVER: usize = 100_000;

/// Jarak garis bantu yang enak dibaca: 1, 2, atau 5 × 10^k
fn langkah(kasar: f64) -> f64 {
    let p = 10f64.powf(kasar.max(1e-6).log10().floor());
    [1.0, 2.0, 5.0].into_iter().map(|k| k * p).find(|v| *v >= kasar).unwrap_or(10.0 * p)
}
fn tanda(lo: f64, hi: f64, l: f64) -> impl Iterator<Item = f64> {
    let a = (lo / l).ceil() as i64;
    (a..=(hi / l).floor() as i64).take(200).map(move |k| k as f64 * l)
}
fn tulis(p: &egui::Painter, di: Pos2, a: Align2, t: impl ToString, w: Color32) {
    p.text(di, a, t, FontId::proportional(11.0), w);
}

/// Blok `i` di kerangka bloknya: pusat lokal, sumbu datar x dan y, setengah ukuran.
fn kotak_blok(m: &Model, off: [f64; 2], i: usize) -> (P3, [[f64; 2]; 2], P3) {
    let s = m.rot.as_ref().map_or([[1.0, 0.0], [0.0, 1.0]], |r| [r.ex, r.ey]);
    ([m.x[i] - off[0], m.y[i] - off[1], m.z[i]], s, [m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0, m.sz[i] as f64 / 2.0])
}
fn ke_blok(c: P3, s: [[f64; 2]; 2], p: P3) -> P3 {
    let d = [p[0] - c[0], p[1] - c[1]];
    [d[0] * s[0][0] + d[1] * s[0][1], d[0] * s[1][0] + d[1] * s[1][1], p[2] - c[2]]
}
/// Jarak (0–1) sepanjang sinar sampai masuk ke blok.
fn tembus(m: &Model, off: [f64; 2], i: usize, r: &[P3; 2]) -> Option<f64> {
    let (c, s, h) = kotak_blok(m, off, i);
    let (a, b) = (ke_blok(c, s, r[0]), ke_blok(c, s, r[1]));
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for k in 0..3 {
        let d = b[k] - a[k];
        if d.abs() < 1e-12 {
            if a[k].abs() > h[k] {
                return None;
            }
            continue;
        }
        let (x, y) = ((-h[k] - a[k]) / d, (h[k] - a[k]) / d);
        t0 = t0.max(x.min(y));
        t1 = t1.min(x.max(y));
    }
    (t0 <= t1).then_some(t0)
}
fn di_sinar(r: &[P3; 2], t: f64) -> P3 {
    std::array::from_fn(|k| r[0][k] + (r[1][k] - r[0][k]) * t)
}
/// Blok terdepan yang kena sinar.
fn cari_3d(m: &Model, off: [f64; 2], idx: &[u32], r: &[P3; 2]) -> Option<(usize, P3)> {
    let (i, t) = idx.iter().filter_map(|&i| tembus(m, off, i as usize, r).map(|t| (i as usize, t))).min_by(|a, b| a.1.total_cmp(&b.1))?;
    Some((i, di_sinar(r, t)))
}
/// Blok terdepan di titik penampang `q`.
fn cari_2d(m: &Model, off: [f64; 2], idx: &[u32], g: &Geom, q: [f64; 2]) -> Option<usize> {
    let [_, _, n] = g.sumbu_layar();
    let p = if g.datar { [q[0] - off[0], q[1] - off[1], 0.0] } else { [g.c[0] + g.u[0] * q[0], g.c[1] + g.u[1] * q[0], q[1]] };
    let r = [1e5, -1e5].map(|t| std::array::from_fn(|k| p[k] + n[k] * t));
    cari_3d(m, off, idx, &r).map(|x| x.0)
}

/// Teks keterangan blok: atribut aktif, posisi, ukuran, atribut lain.
fn keterangan(m: &Model, attr: &str, i: usize) -> String {
    let n = |v: f64, d| js::angka(js::r_fixed(v, d));
    let nilai = |a: &str| {
        m.num.get(a).map(|v| if v[i].is_nan() { "-".into() } else { n(v[i] as f64, 3) }).or_else(|| m.kat.get(a).map(|k| k.teks(i).unwrap_or("-").to_string())).unwrap_or_default()
    };
    let mut t = format!("{attr}: {}\nE {} · N {} · Z {}\nUkuran {} × {} × {} m", nilai(attr), n(m.x[i], 2), n(m.y[i], 2), n(m.z[i], 2), n(m.sx[i] as f64, 2), n(m.sy[i] as f64, 2), n(m.sz[i] as f64, 2));
    for a in m.atribut().filter(|a| *a != attr).take(12) {
        t += &format!("\n{a}: {}", nilai(a));
    }
    t
}

/// Rangka kotak: 12 rusuk
fn rusuk(g: [f64; 6]) -> impl Iterator<Item = [P3; 2]> {
    let s = move |i: usize| [g[i & 1], g[2 + (i >> 1 & 1)], g[4 + (i >> 2 & 1)]];
    (0..8usize).flat_map(move |i| [1, 2, 4].into_iter().filter(move |b| i & b == 0).map(move |b| [s(i), s(i | b)]))
}
/// Bidang sayatan yang memotong kotak `k`: sudut-sudutnya berurutan.
fn bidang(g: &Geom, pos: f64, k: [f64; 6]) -> Vec<P3> {
    let d = |p: P3| if g.datar { p[2] - pos } else { bm_core::sayatan::sd(g.n, g.c, p) - pos };
    let mut l: Vec<P3> = rusuk(k)
        .filter_map(|[a, b]| {
            let (x, y) = (d(a), d(b));
            ((x < 0.0) != (y < 0.0)).then(|| di_sinar(&[a, b], x / (x - y)))
        })
        .collect();
    if l.len() < 3 {
        return vec![];
    }
    let c: P3 = std::array::from_fn(|k| l.iter().map(|p| p[k]).sum::<f64>() / l.len() as f64);
    let sudut = |p: &P3| {
        let q = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        bm_core::sayatan::dot(q, g.u).atan2(bm_core::sayatan::dot(q, g.w))
    };
    l.sort_by(|a, b| sudut(a).total_cmp(&sudut(b)));
    l
}

impl App {
    pub fn ui_pandang(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("mode").show(ui, |ui| self.bilah_mode(ui));
        if self.tb.nol {
            return self.ui_nol(ui);
        }
        egui::Panel::top("alat").show(ui, |ui| self.bilah_alat(ui));
        if self.rapi.tampak("slab") {
            egui::Panel::bottom("sayatan").show(ui, |ui| self.bilah_sayatan(ui));
        }
        self.perbarui_lapor();
        self.perbarui_pilihan();
        self.perbarui_lapis();
        self.perbarui_potongan();
        self.perbarui_dig();
        self.perbarui_tambang();
        self.perbarui_vein();
        self.perbarui_lembar();
        self.perbarui_garis_dig();
        if self.menghitung() || self.sp.menghitung() || self.dig.menghitung() || self.tb.menghitung() || self.sv.menghitung() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(tema::latar_3d())).show(ui, |ui| {
            let t = std::time::Instant::now();
            self.ui_layar(ui);
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            let b = &mut self.v.bingkai;
            b.n += 1;
            b.total_ms += ms;
            b.maks_ms = b.maks_ms.max(ms);
        });
        self.pintasan_pandang(ui.ctx());
    }

    // ---------- bilah ----------
    fn bilah_alat(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (t, on) in [("3D", false), ("Penampang 2D", true)] {
                if ui.selectable_label(self.v.dua_d == on, tr(t)).clicked() && self.v.dua_d != on {
                    self.buka_2d(on);
                }
            }
            ui.separator();
            if ui.button(tr("Muat semua")).on_hover_text(tr("Paskan tampilan ke semua data")).clicked() {
                self.v.paskan[self.v.dua_d as usize] = true;
            }
            if !self.v.dua_d {
                for (t, az, m, h) in [("Atas", 180.0, 90.0, "Lihat dari atas, utara di atas"), ("Selatan", 180.0, 0.0, "Lihat dari selatan ke utara"), ("Barat", 270.0, 0.0, "Lihat dari barat ke timur"), ("Miring", 215.0, 32.0, "Pandangan perspektif awal")] {
                    if ui.button(tr(t)).on_hover_text(tr(h)).clicked() {
                        (self.v.kam.az, self.v.kam.miring) = (az, m);
                    }
                }
                if ui.button(tr("Tegak lurus sayatan")).clicked() {
                    self.kamera_ke_sayatan();
                }
            }
            ui.separator();
            let ukur = matches!(self.v.alat, Alat::Ukur(_));
            if ui.selectable_label(ukur, tr("Ukur (U)")).on_hover_text(tr("Klik titik demi titik. Klik kanan atau Backspace menghapus titik terakhir, Esc selesai.")).clicked() {
                self.alat_ukur();
            }
            let garis = matches!(self.v.alat, Alat::Garis(_));
            if ui.selectable_label(garis, tr("Garis sayatan")).on_hover_text(tr("Tarik garis, atau klik dua titik, di tampilan 3D atau di plan")).clicked() {
                self.alat_garis();
            }
            if (ui.button(tr("Simpan PNG…")).clicked() | std::mem::take(&mut self.v.minta_png))
                && let Some(f) = rfd::FileDialog::new().set_title(tr("Simpan gambar")).add_filter("PNG", &["png"]).set_file_name(if self.v.dua_d { "penampang_2d.png" } else { "block_model_3d.png" }).save_file()
            {
                self.minta_png(ui.ctx(), f);
            }
            ui.separator();
            self.alat_rapi(ui);
        });
        if matches!(self.v.alat, Alat::Garis(_)) {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(tema::pri(), tr("Tarik garis sayatan, atau klik dua titik. Esc batal."));
                ui.checkbox(&mut self.v.garis_tegak, tr("Bidang tegak (dip 90°)"));
                ui.checkbox(&mut self.v.garis_ke_2d, tr("Buka Penampang 2D"));
            });
        }
        if !self.v.pesan_alat.is_empty() {
            ui.colored_label(tema::awas(), &self.v.pesan_alat);
        }
    }
    fn alat_ukur(&mut self) {
        self.lepas_dig();
        self.v.pesan_alat.clear();
        self.v.alat = if matches!(self.v.alat, Alat::Ukur(_)) { Alat::Tidak } else { Alat::Ukur(Ukur { d3: !self.v.dua_d, p: vec![] }) };
    }
    fn alat_garis(&mut self) {
        self.lepas_dig();
        self.v.pesan_alat.clear();
        if matches!(self.v.alat, Alat::Garis(_)) {
            self.v.alat = Alat::Tidak;
            return;
        }
        if self.v.dua_d && !self.v.say.geom(&self.v.area).datar {
            self.buka_2d(false); // penampang tegak tidak punya arah mendatar untuk digambari garis
        }
        self.v.alat = Alat::Garis(None);
    }

    fn bilah_sayatan(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (m, t, h) in [(Mode::Datar, "Plan", "Sayatan mendatar per elevasi"), (Mode::Slicer, "Slicer", "Dip dan dip azimuth bebas"), (Mode::Garis, "Garis", "Lewat garis P1 → P2")] {
                if ui.selectable_label(self.v.say.mode == m, tr(t)).on_hover_text(tr(h)).clicked() && self.v.say.mode != m {
                    if m == Mode::Garis && self.v.say.garis.is_none() {
                        self.v.alat = Alat::Tidak;
                        self.alat_garis();
                    } else {
                        self.mode_sayatan(m);
                    }
                }
            }
            ui.separator();
            if ui.button("▼").on_hover_text(tr("Mundur satu langkah (PageDown)")).clicked() {
                self.geser_sayatan(-1.0);
            }
            let [lo, hi] = self.v.say.rentang(&self.v.area);
            let mut p = self.v.draf_pos.unwrap_or(self.v.say.pos);
            ui.spacing_mut().slider_width = 180.0;
            let r = ui.add(egui::Slider::new(&mut p, lo..=hi).max_decimals(2).suffix(" m").custom_parser(baca_angka).update_while_editing(false));
            if r.dragged() && self.v.saat_lepas {
                self.v.draf_pos = Some(p);
            } else if r.changed() || self.v.draf_pos.is_some() {
                self.v.draf_pos = None;
                self.v.say.setel_pos(&self.v.area, p);
                self.sayatan_berubah(false);
            }
            if ui.button("▲").on_hover_text(tr("Maju satu langkah (PageUp)")).clicked() {
                self.geser_sayatan(1.0);
            }
            ui.label(tr("Tebal"));
            let mut ubah = angka(ui, &mut self.v.say.tebal, 0.1, 0.1..=10000.0);
            ubah |= ui.checkbox(&mut self.v.say.potong, tr("Potong data")).on_hover_text(tr("Tampilan 3D hanya memuat blok di dalam sayatan")).changed();
            ubah |= ui.checkbox(&mut self.v.say.bidang, tr("Bidang potong")).changed();
            ubah |= ui.checkbox(&mut self.v.say.profil, tr("Profil topo / pit")).on_hover_text(tr("Garis potongan topografi dan desain pit pada sayatan tegak atau miring")).changed();
            ui.checkbox(&mut self.v.slicer, tr("Rincian"));
            if ubah {
                self.sayatan_berubah(false);
            }
        });
        if self.v.slicer {
            self.rincian_sayatan(ui);
        }
    }

    fn rincian_sayatan(&mut self, ui: &mut egui::Ui) {
        let a = self.v.area;
        let mut arah = false;
        ui.horizontal_wrapped(|ui| {
            for (t, d, z) in [("Plan", 0.0, 0.0), ("E-W", 90.0, 0.0), ("N-S", 90.0, 90.0)] {
                if ui.button(tr(t)).on_hover_text(tr("Arah siap pakai")).clicked() {
                    self.v.say.setel_arah(&a, Some(d), Some(z));
                    arah = true;
                }
            }
            ui.separator();
            match self.v.say.mode {
                Mode::Garis => {
                    if let Some(mut g) = self.v.say.garis {
                        let mut ubah = false;
                        for (k, t) in ["P1 E", "N", "P2 E", "N"].iter().enumerate() {
                            ui.label(tr(*t));
                            ubah |= angka(ui, &mut g[k], 1.0, f64::MIN..=f64::MAX);
                        }
                        ui.label(tr("Dip"));
                        let mut d = self.v.say.dip_garis;
                        ubah |= angka(ui, &mut d, 1.0, 0.0..=90.0);
                        if ubah {
                            self.v.say.setel_garis(&a, g, d);
                            arah = true;
                        }
                        if ui.button(tr("Tukar P1 dan P2")).on_hover_text(tr("Arah dip berbalik")).clicked() {
                            self.v.say.balik_garis();
                            arah = true;
                        }
                        if ui.checkbox(&mut self.v.say.sepanjang_garis, tr("Hanya sepanjang garis")).changed() {
                            arah = true;
                        }
                    }
                }
                _ => {
                    let (mut d, mut z) = (self.v.say.dip, self.v.say.dip_az);
                    ui.label(tr("Dip"));
                    let x = angka(ui, &mut d, 1.0, 0.0..=90.0);
                    ui.label(tr("Dip azimuth"));
                    let y = angka(ui, &mut z, 1.0, 0.0..=360.0);
                    if x || y {
                        self.v.say.setel_arah(&a, x.then_some(d), y.then_some(z));
                        arah = true;
                    }
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if self.v.say.mode == Mode::Slicer {
                ui.label(tr("Langkah"));
                let mut l = self.v.say.jarak_langkah();
                if angka(ui, &mut l, 0.1, 0.1..=10000.0) {
                    self.v.say.langkah = Some(l);
                    self.sayatan_berubah(false);
                }
                let mut p = [self.v.say.pusat[0].unwrap_or((a.g[0] + a.g[1]) / 2.0 + a.off[0]), self.v.say.pusat[1].unwrap_or((a.g[2] + a.g[3]) / 2.0 + a.off[1]), self.v.say.pusat[2].unwrap_or((a.g[4] + a.g[5]) / 2.0)];
                let mut ubah = false;
                for (k, t) in ["Pusat E", "N", "RL"].iter().enumerate() {
                    ui.label(tr(*t));
                    ubah |= angka(ui, &mut p[k], 1.0, f64::MIN..=f64::MAX);
                }
                if ui.button(tr("Pusat data")).clicked() {
                    p = [(a.g[0] + a.g[1]) / 2.0 + a.off[0], (a.g[2] + a.g[3]) / 2.0 + a.off[1], (a.g[4] + a.g[5]) / 2.0];
                    ubah = true;
                }
                if !self.v.dua_d && ui.button(tr("Pusat pandangan")).clicked() {
                    let c = self.v.kam.pusat;
                    p = [c[0] + a.off[0], c[1] + a.off[1], c[2]];
                    ubah = true;
                }
                if ubah {
                    self.v.say.setel_pusat(&a, p.map(|v| Some(js::r_fixed(v, 1))));
                    self.v.paskan[1] = true;
                    self.buang_ukur_2d();
                    self.sayatan_berubah(false);
                }
            }
            if ui.button(tr("Kembalikan ke awal")).clicked() {
                self.v.say = Default::default();
                self.v.say.sesuaikan(&a, true);
                arah = true;
            }
            ui.checkbox(&mut self.v.kamera_ikut, tr("Kamera ikut sayatan"));
        });
        if arah {
            self.sayatan_berubah(true);
        }
    }

    fn pintasan_pandang(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        if self.dialog.is_some() || self.impor.is_some() || self.sibuk.is_some() || self.tunda.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let tekan = |k| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if self.dig.digit.is_some() {
            if tekan(Key::Enter) {
                self.digit_selesai(self.dig.digit.as_ref().is_some_and(|d| d.db));
            } else if tekan(Key::Backspace) {
                self.digit_undo();
            } else if tekan(Key::Escape) {
                self.dig.digit = None;
            }
        } else if self.dig.edit.is_some() {
            if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
                self.edit_undo();
            } else if tekan(Key::Enter) || tekan(Key::Escape) {
                self.edit_selesai();
            }
        } else if !self.dig.pilih.is_empty() && tekan(Key::Delete) {
            self.tanya_hapus_terpilih();
        } else if self.dig.popup.is_some() && tekan(Key::Escape) {
            self.dig.popup = None;
            self.dig.sorot.clear();
        }
        if tekan(Key::PageUp) {
            self.geser_sayatan(1.0);
        }
        if tekan(Key::PageDown) {
            self.geser_sayatan(-1.0);
        }
        if tekan(Key::U) {
            self.alat_ukur();
        }
        if self.v.alat != Alat::Tidak && tekan(Key::Escape) {
            self.v.alat = Alat::Tidak;
            self.v.pesan_alat.clear();
        }
        if matches!(self.v.alat, Alat::Ukur(_)) && tekan(Key::Backspace) {
            self.hapus_titik();
        }
    }
    fn hapus_titik(&mut self) {
        match &mut self.v.alat {
            Alat::Ukur(u) => drop(u.p.pop()),
            Alat::Garis(p) => *p = None,
            Alat::Tidak => {}
        }
    }

    // ---------- layar ----------
    fn ui_layar(&mut self, ui: &mut egui::Ui) {
        let l = ui.available_rect_before_wrap();
        if l.width() < 20.0 || l.height() < 20.0 {
            return;
        }
        self.v.layar = l;
        let r = ui.allocate_rect(l, Sense::click_and_drag());
        let d = self.v.dua_d as usize;
        if std::mem::take(&mut self.v.paskan[d]) {
            let zx = self.v.zx;
            if d == 1 {
                let k = self.v.kotak_2d();
                self.v.p2.muat(k, l, zx);
            } else {
                let k = self.v.kotak_data();
                self.v.kam.muat(k, l, zx);
            }
        }
        self.mouse(ui, &r);
        let p = ui.painter_at(l);
        if self.v.dua_d { self.lukis_2d(&p, l) } else { self.lukis_3d(&p, l) }
        self.lukis_alat(ui, &p, &r);
        self.lukis_tambang(&p);
        self.lukis_dig(ui, &p, &r);
        if self.rapi.tampak("legenda") {
            self.ui_legenda(ui, l);
        }
        if self.rapi.tampak("skala") {
            self.lukis_skala(&p, l);
        }
        self.ui_ukur(ui, l);
        self.ui_dig_layar(ui, l);
        self.ui_kosong(ui, l);
        self.ambil_png(ui.ctx());
    }

    fn mouse(&mut self, ui: &egui::Ui, r: &egui::Response) {
        let l = self.v.layar;
        let zx = self.v.zx;
        let menggaris = matches!(self.v.alat, Alat::Garis(_));
        let kiri = r.dragged_by(egui::PointerButton::Primary);
        let geser = r.dragged_by(egui::PointerButton::Secondary) || r.dragged_by(egui::PointerButton::Middle) || (kiri && ui.input(|i| i.modifiers.shift));
        let d = r.drag_delta();
        if menggaris && kiri {
            if r.drag_started() {
                let p = ui.input(|i| i.pointer.press_origin());
                self.v.alat = Alat::Garis(p);
            }
        } else if self.v.dua_d && r.dragged_by(egui::PointerButton::Primary) && self.tarik_dig(ui, r) {
        } else if self.v.dua_d {
            if kiri || geser {
                self.v.p2.geser(d, zx);
            }
        } else if geser {
            self.v.kam.geser(d, l, zx);
        } else if kiri {
            self.v.kam.putar(d);
        }
        if r.contains_pointer() {
            let (s, z) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
            let f = (-s as f64 * 0.0025).exp() / z as f64;
            let k = ui.input(|i| i.pointer.hover_pos());
            if f != 1.0 {
                if self.v.dua_d { self.v.p2.dekat(f, k.unwrap_or(l.center()), l, zx) } else { self.v.kam.dekat(f, k, l, zx) }
            }
        }
        if r.drag_stopped_by(egui::PointerButton::Primary) {
            self.edit_lepas();
            self.kotak_selesai();
        }
        if r.double_clicked() && self.v.alat == Alat::Tidak && self.dig.digit.is_none() && self.dig.edit.is_none() {
            self.v.paskan[self.v.dua_d as usize] = true;
        }
        if menggaris && r.drag_stopped_by(egui::PointerButton::Primary) {
            if let (Alat::Garis(Some(a)), Some(b)) = (self.v.alat.clone(), r.interact_pointer_pos()) {
                if (b - a).length() > 8.0 { self.garis_selesai(a, b) } else { self.v.alat = Alat::Garis(None) }
            }
        } else if r.clicked()
            && let Some(p) = r.interact_pointer_pos()
        {
            let m = ui.input(|i| i.modifiers);
            if !(self.v.dua_d && self.klik_dig(p, m.command, m.shift || m.alt)) {
                self.klik(p);
            }
        }
        if r.secondary_clicked() {
            self.digit_undo();
            self.hapus_titik();
        }
    }
    pub fn klik(&mut self, p: Pos2) {
        match self.v.alat.clone() {
            Alat::Tidak => {}
            Alat::Garis(None) => self.v.alat = Alat::Garis(Some(p)),
            Alat::Garis(Some(a)) => {
                if (p - a).length() > 8.0 {
                    self.garis_selesai(a, p);
                }
            }
            Alat::Ukur(mut u) => {
                let q = if u.d3 { self.titik_3d(p) } else { Some(self.v.p2.dari_layar(p, self.v.layar, self.v.zx)).map(|q| [q[0], q[1], 0.0]) };
                self.v.pesan_alat.clear();
                match q {
                    Some(q) => {
                        u.p.push(q);
                        self.v.alat = Alat::Ukur(u);
                    }
                    None => self.v.pesan_alat = "Klik tepat pada blok: titik 3D diambil dari permukaan blok.".into(),
                }
            }
        }
    }
    fn proyeksi(&self) -> Proyeksi {
        self.v.kam.proyeksi(self.v.layar, self.v.zx)
    }
    /// Titik di permukaan blok terdepan; menempel ke sudut blok bila kursor dekat (14 px).
    fn titik_3d(&self, p: Pos2) -> Option<P3> {
        let (m, h) = (self.v.model()?, self.v.hasil.as_ref().filter(|_| self.v.tampak)?);
        let pr = self.proyeksi();
        let off = self.v.area.off;
        let (i, q) = cari_3d(m, off, &h.pilihan.idx, &pr.sinar(p))?;
        let (c, s, u) = kotak_blok(m, off, i);
        let sudut = (0..8usize).map(|k| {
            let t = |b: usize| if k >> b & 1 == 1 { u[b] } else { -u[b] };
            [c[0] + s[0][0] * t(0) + s[1][0] * t(1), c[1] + s[0][1] * t(0) + s[1][1] * t(1), c[2] + t(2)]
        });
        // sudut di balik blok tidak dipilih walau berimpit di layar
        let mata = pr.sinar(p)[0];
        let jauh = |a: P3| (DVec3::from(a) - DVec3::from(mata)).length();
        sudut
            .filter_map(|q| Some((q, (pr.titik(q)? - p).length())))
            .filter(|x| x.1 <= 14.0)
            .min_by(|a, b| (a.1.round(), jauh(a.0)).partial_cmp(&(b.1.round(), jauh(b.0))).unwrap())
            .map(|x| x.0)
            .or(Some(q))
    }
    pub fn garis_selesai(&mut self, a: Pos2, b: Pos2) {
        let area = self.v.area;
        self.v.alat = Alat::Tidak;
        self.v.pesan_alat.clear();
        let hasil = if self.v.dua_d {
            let q = [a, b].map(|p| self.v.p2.dari_layar(p, self.v.layar, self.v.zx));
            let dip = if self.v.garis_tegak { 90.0 } else { self.v.say.dip_garis };
            self.v.say.setel_garis(&area, [q[0][0], q[0][1], q[1][0], q[1][1]], dip);
            Ok(())
        } else {
            let pr = self.proyeksi();
            garis_bebas(&area, pr.sinar(a), pr.sinar(b), pr.sinar(a + (b - a) / 2.0), self.v.garis_tegak).map(|h| match h {
                Bebas::Datar(z) => {
                    self.v.say.mode = Mode::Datar;
                    self.v.say.setel_pos(&area, (z * 2.0).round() / 2.0);
                }
                Bebas::Garis { a, b, dip, .. } => {
                    let o = area.off;
                    self.v.say.setel_garis(&area, [a[0] + o[0], a[1] + o[1], b[0] + o[0], b[1] + o[1]], dip);
                }
            })
        };
        match hasil {
            Err(e) => {
                self.v.pesan_alat = e.into();
                self.v.alat = Alat::Garis(None);
            }
            Ok(()) => {
                self.v.say.potong = true;
                self.v.say.bidang = true;
                if self.v.garis_ke_2d {
                    self.buka_2d(true);
                }
                self.sayatan_berubah(true);
            }
        }
    }

    // ---------- gambar ----------
    fn kirim(&self, p: &egui::Painter, l: Rect, mvp: DMat4, garis: Vec<([P3; 2], Color32)>, isi: Vec<([P3; 3], Color32)>) {
        let kosong = std::sync::Arc::default();
        let komposit = self.komposit_2d().filter(|_| self.v.tampak);
        let (kotak, versi, asal) = match komposit {
            Some(f) => f.gambar.as_ref().map(|g| (g.0.clone(), f.versi, g.1)).unwrap(),
            None => self.v.hasil.as_ref().filter(|_| self.v.tampak).map_or((kosong, 0, [0.0; 3]), |h| (h.kotak.clone(), h.versi, h.asal)),
        };
        let t = |q: P3, w: Color32| Titik { pos: std::array::from_fn(|k| (q[k] - asal[k]) as f32), warna: w.to_srgba_unmultiplied() };
        let s = self.v.model().and_then(|m| m.rot.as_ref()).map_or([1.0, 0.0, 0.0, 1.0], |r| [r.ex[0], r.ex[1], r.ey[0], r.ey[1]].map(|v| v as f32));
        let geser = |a: P3| (mvp * DMat4::from_translation(DVec3::from(a))).as_mat4();
        let titik = |q: P3| -> [f32; 3] { std::array::from_fn(|k| (q[k] - asal[k]) as f32) };
        let ruas = garis.into_iter().map(|(g, w)| Ruas { a: titik(g[0]), b: titik(g[1]), warna: w.to_srgba_unmultiplied(), tebal: 1.2 });
        p.add(egui_wgpu::Callback::new_paint_callback(
            l,
            Gambar {
                mvp: geser(asal),
                sumbu: s,
                cahaya: !self.v.dua_d,
                dua_d: self.v.dua_d,
                layar: [l.width(), l.height()],
                op: if komposit.is_some() { self.v.atur.op.max(0.35) } else { self.v.atur.op } as f32,
                kotak,
                versi,
                ruas: ruas.chain(self.sp.potongan.gpu(asal)).chain(self.ruas_tambang(asal)).chain(self.ruas_vein(asal)).chain(self.ruas_dig(asal)).collect(),
                lapis: self.muka_tampil().into_iter().map(|m| Lapis { versi: m.versi, mvp: geser(if self.v.dua_d { [m.isi.asal[0], m.isi.asal[1], self.v.say.pos] } else { m.isi.asal }), isi: m.isi, op: m.op, latar: self.v.dua_d }).collect(),
                segitiga: isi.into_iter().flat_map(|(g, w)| g.map(|q| t(q, w))).collect(),
            },
        ));
    }

    /// ID titik survey
    fn lukis_label(&self, p: &egui::Painter, l: Rect, ke: impl Fn(P3) -> Option<Pos2>) {
        for (q, t, w) in &self.sp.potongan.label {
            if let Some(s) = ke(*q).filter(|s| l.contains(*s)) {
                tulis(p, s - vec2(0.0, 5.0), Align2::CENTER_BOTTOM, t, tema::terbaca(Color32::from_rgb(w[0], w[1], w[2]), tema::latar_3d(), tema::tx()));
            }
        }
    }
    /// Titik survey di bawah kursor (8 poin): keterangannya.
    fn cari_titik(&self, k: Pos2) -> Option<String> {
        let (l, off) = (self.v.layar, self.v.area.off);
        let (pr, g) = (self.proyeksi(), self.v.say.geom(&self.v.area));
        let ke = |q: P3| if self.v.dua_d { Some(self.v.p2.ke_layar(g.ke_2d(off, q), l, self.v.zx)) } else { pr.titik(q) };
        let (d, q) = self.sp.potongan.titik.iter().filter_map(|q| Some(((ke(q.p)? - k).length(), q))).min_by(|a, b| a.0.total_cmp(&b.0))?;
        let s = self.sp.ruj.titik.get(q.dari.0).filter(|_| d <= 8.0)?;
        let (t, i) = (&s.t, q.dari.1);
        let n = |v: f64| js::to_fixed(v, 2);
        let mut o = format!("{} · {}\nE {} · N {} · Z {}", t.nama, if t.id[i].is_empty() { format!("titik {}", i + 1) } else { t.id[i].clone() }, n(t.x[i]), n(t.y[i]), n(t.z[i]));
        t.kategori.iter().for_each(|(c, v)| o += &format!("\n{c}: {}", v[i]));
        Some(o)
    }

    /// Teks di atas latar 3D
    fn tx_3d(&self) -> Color32 {
        if self.rapi.latar == 2 && !self.v.dua_d { Color32::from_rgb(0xDB, 0xE3, 0xEC) } else { tema::tx() }
    }
    /// Latar gradasi, dari atas ke bawah
    fn lukis_latar(&self, p: &egui::Painter, l: Rect) {
        let c = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        let [a, b] = match (self.rapi.latar, tema::gelap()) {
            (0, _) => return,
            (1, false) => [c(0xFFFFFF), c(0xD5DDE8)],
            (1, true) => [c(0x2B3340), c(0x12151A)],
            _ => [c(0x1D2B5E), c(0x0B1230)],
        };
        let mut m = egui::Mesh::default();
        for (q, w) in [(l.left_top(), a), (l.right_top(), a), (l.right_bottom(), b), (l.left_bottom(), b)] {
            m.colored_vertex(q, w);
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        p.add(m);
    }
    fn lukis_3d(&mut self, p: &egui::Painter, l: Rect) {
        let pr = self.proyeksi();
        let k = self.v.kotak_data();
        let off = self.v.area.off;
        self.lukis_latar(p, l);
        let navy = self.rapi.latar == 2;
        let (redup, gr) = if navy { (Color32::from_rgb(0xC9, 0xD2, 0xE3), Color32::from_rgb(0x4A, 0x5D, 0x86)) } else { (tema::redup(), tema::garis()) };
        let mut garis: Vec<_> = rusuk(k).map(|g| (g, gr)).collect();
        // tanda koordinat di sisi bawah kotak dan di satu rusuk tegak
        let lk: [f64; 3] = std::array::from_fn(|i| langkah((k[2 * i + 1] - k[2 * i]) / 6.0));
        let mut label = vec![];
        for e in tanda(k[0] + off[0], k[1] + off[0], lk[0]) {
            garis.push(([[e - off[0], k[2], k[4]], [e - off[0], k[3], k[4]]], gr));
            label.push(([e - off[0], k[2], k[4]], Align2::CENTER_TOP, format!("E {}", js::angka(e))));
        }
        for n in tanda(k[2] + off[1], k[3] + off[1], lk[1]) {
            garis.push(([[k[0], n - off[1], k[4]], [k[1], n - off[1], k[4]]], gr));
            label.push(([k[0], n - off[1], k[4]], Align2::CENTER_TOP, format!("N {}", js::angka(n))));
        }
        // elevasi di rusuk tegak paling kiri di layar
        let tegak = [[k[0], k[2]], [k[0], k[3]], [k[1], k[2]], [k[1], k[3]]].into_iter().min_by(|a, b| {
            let x = |q: &[f64; 2]| pr.titik([q[0], q[1], k[4]]).map_or(f32::MAX, |s| s.x);
            x(a).total_cmp(&x(b))
        });
        for (z, [x, y]) in tanda(k[4], k[5], lk[2]).zip(std::iter::repeat(tegak.unwrap())) {
            label.push(([x, y, z], Align2::RIGHT_CENTER, format!("Z {} ", js::angka(z))));
        }
        let mut isi = vec![];
        if self.v.say.bidang {
            let g = self.v.say.geom(&self.v.area);
            let b = bidang(&g, self.v.say.pos, k);
            let w = tema::pri();
            for i in 0..b.len() {
                garis.push(([b[i], b[(i + 1) % b.len()]], w));
            }
            for i in 1..b.len().saturating_sub(1) {
                isi.push(([b[0], b[i], b[i + 1]], w.gamma_multiply(0.18)));
            }
        }
        self.kirim(p, l, pr.mvp, garis, isi);
        self.lukis_label(p, l, |q| pr.titik(q));
        let mut terisi: Vec<Rect> = vec![];
        for (q, a, t) in label {
            if let Some(s) = pr.titik(q).filter(|s| l.contains(*s)) {
                let g = p.layout_no_wrap(t, FontId::proportional(11.0), redup);
                let r = a.anchor_size(s, g.size());
                if !terisi.iter().any(|x| x.intersects(r)) {
                    p.galley(r.min, g, redup);
                    terisi.push(r);
                }
            }
        }
        self.v.proyeksi = Some(pr);
        if self.rapi.tampak("kompas") {
            lukis_kompas(p, l, &self.v.kam, self.tx_3d());
        }
    }

    /// Proyeksi penampang; kedalamannya memuat seluruh blok, juga yang lebih tebal dari sayatannya.
    pub fn mvp_2d(&self, l: Rect) -> (DMat4, Geom) {
        let (v, a) = (&self.v, &self.v.area);
        let g = v.say.geom(a);
        let (c, nol) = if g.datar { ([0.0, 0.0, v.say.pos], a.off) } else { ([g.c[0], g.c[1], 0.0], [0.0; 2]) };
        let s = g.sumbu_layar();
        let dalam = a.sudut().chain(bm_core::area::Area::baru(a.off, v.kotak_data()).sudut()).map(|q| bm_core::sayatan::sd(s[2], c, q).abs()).fold(1.0, f64::max) * 1.1 + v.say.tebal + 2.0 * v.hasil.as_ref().map_or(0.0, |h| h.sisi);
        (v.p2.mvp(l, v.zx, s, c, nol, dalam), g)
    }
    fn lukis_2d(&mut self, p: &egui::Painter, l: Rect) {
        let v = &self.v;
        let zx = v.zx;
        let [lo, hi] = [l.left_bottom(), l.right_top()].map(|q| v.p2.dari_layar(q, l, zx));
        let lk = [langkah((hi[0] - lo[0]) / 8.0), langkah((hi[1] - lo[1]) / 8.0)];
        let gr = Stroke::new(1.0, tema::garis().gamma_multiply(0.6));
        let tx: Vec<f64> = tanda(lo[0], hi[0], lk[0]).collect();
        let ty: Vec<f64> = tanda(lo[1], hi[1], lk[1]).collect();
        for x in &tx {
            p.vline(v.p2.ke_layar([*x, 0.0], l, zx).x, l.y_range(), gr);
        }
        for y in &ty {
            p.hline(l.x_range(), v.p2.ke_layar([0.0, *y], l, zx).y, gr);
        }
        let (mvp, g) = self.mvp_2d(l);
        self.kirim(p, l, mvp, vec![], vec![]);
        let (v, off) = (&self.v, self.v.area.off);
        self.lukis_label(p, l, |q| Some(v.p2.ke_layar(g.ke_2d(off, q), l, zx)));
        let w = tema::redup();
        for x in &tx {
            tulis(p, pos2(v.p2.ke_layar([*x, 0.0], l, zx).x, l.bottom() - 18.0), Align2::CENTER_BOTTOM, js::angka(*x), w);
        }
        // sudut kiri bawah dipakai skala
        let bawah = if v.skala { 66.0 } else { 24.0 };
        for y in ty.iter().filter(|y| v.p2.ke_layar([0.0, **y], l, zx).y < l.bottom() - bawah) {
            tulis(p, pos2(l.left() + 4.0, v.p2.ke_layar([0.0, *y], l, zx).y), Align2::LEFT_BOTTOM, js::angka(*y), w);
        }
        let [sx, sy] = g.sumbu();
        tulis(p, l.center_bottom() - vec2(0.0, 3.0), Align2::CENTER_BOTTOM, sx, tema::tx());
        tulis(p, l.left_top() + vec2(4.0, 4.0), Align2::LEFT_TOP, sy, tema::tx());
        p.text(l.center_top() + vec2(0.0, 6.0), Align2::CENTER_TOP, self.label_flitch().map_or_else(|| format!("{} · tebal {} m", v.say.label(&v.area), js::angka(v.say.tebal)), |t| t.to_string()), FontId::proportional(13.0), tema::tx());
    }

    /// Garis alat yang sedang dipakai, dan keterangan blok di bawah kursor.
    fn lukis_alat(&mut self, ui: &egui::Ui, p: &egui::Painter, r: &egui::Response) {
        let l = self.v.layar;
        let kursor = r.hover_pos();
        // blok terdepan di bawah kursor; pada model besar baru dicari saat kursor berhenti
        let tunda = self.v.hasil.as_ref().is_some_and(|h| h.pilihan.idx.len() > BATAS_HOVER) && ui.input(|i| !i.pointer.is_still());
        let off = self.v.area.off;
        let kena_3d = kursor.filter(|_| !self.v.dua_d && !tunda && self.v.tampak && !r.dragged()).and_then(|k| {
            let (m, h) = (self.v.model()?, self.v.hasil.as_ref()?);
            cari_3d(m, off, &h.pilihan.idx, &self.proyeksi().sinar(k))
        });
        if !tunda && !r.dragged() {
            let q = if self.v.dua_d { kursor.map(|k| self.v.say.geom(&self.v.area).dari_2d(off, self.v.p2.dari_layar(k, l, self.v.zx), self.v.say.pos)) } else { kena_3d.map(|x| x.1) };
            let baru = q.map(|q| [q[0] + off[0], q[1] + off[1], q[2]]);
            if baru != self.rapi.kursor {
                self.rapi.kursor = baru;
                ui.ctx().request_repaint();
            }
        }
        match &self.v.alat {
            Alat::Ukur(u) => {
                let pr = self.proyeksi();
                let t: Vec<Option<Pos2>> = u.p.iter().map(|q| if u.d3 { pr.titik(*q) } else { Some(self.v.p2.ke_layar([q[0], q[1]], l, self.v.zx)) }).collect();
                for w in t.windows(2) {
                    if let [Some(a), Some(b)] = w {
                        p.line_segment([*a, *b], Stroke::new(5.0, Color32::from_black_alpha(140)));
                        p.line_segment([*a, *b], Stroke::new(2.5, KUNING));
                    }
                }
                for q in t.into_iter().flatten() {
                    p.circle(q, 4.0, KUNING, Stroke::new(1.0, Color32::BLACK));
                }
            }
            Alat::Garis(Some(a)) => {
                if let Some(k) = kursor.or(r.interact_pointer_pos()) {
                    p.line_segment([*a, k], Stroke::new(2.5, KUNING));
                }
                p.circle(*a, 4.0, KUNING, Stroke::new(1.0, Color32::BLACK));
            }
            _ => {}
        }
        if !self.v.hover || self.v.alat != Alat::Tidak || r.dragged() {
            return;
        }
        let kotak = |k: Pos2, t: String| {
            let g = ui.painter().layout_no_wrap(t, FontId::proportional(11.5), tema::tx());
            let mut q = Rect::from_min_size(k + vec2(16.0, 12.0), g.size() + vec2(12.0, 8.0));
            q = q.translate(vec2((l.right() - q.right()).min(0.0), (l.bottom() - q.bottom()).min(0.0)));
            p.rect(q, 3.0, tema::panel(), Stroke::new(1.0, tema::garis()), egui::StrokeKind::Inside);
            p.galley(q.min + vec2(6.0, 4.0), g, tema::tx());
        };
        if let Some((k, t)) = kursor.and_then(|k| Some((k, self.cari_titik(k)?))) {
            kotak(k, t);
            return;
        }
        if let Some((k, t)) = kursor.and_then(|k| Some((k, self.keterangan_vein(k)?))) {
            kotak(k, t);
            return;
        }
        if let Some((k, t)) = kursor.and_then(|k| Some((k, self.keterangan_tambang(k)?))) {
            kotak(k, t);
            return;
        }
        if let Some(k) = kursor.filter(|_| self.v.tampak && self.komposit_2d().is_some()) {
            if self.dig.digit.is_none() && self.dig.edit.is_none()
                && let Some(t) = self.keterangan_komposit(self.v.p2.dari_layar(k, l, self.v.zx))
            {
                kotak(k, t);
            }
            return;
        }
        let (Some(k), Some(m), Some(h)) = (kursor, self.v.model(), self.v.hasil.as_ref().filter(|_| self.v.tampak)) else { return };
        if tunda {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
            return;
        }
        let kena = if self.v.dua_d { cari_2d(m, off, &h.pilihan.idx, &self.v.say.geom(&self.v.area), self.v.p2.dari_layar(k, l, self.v.zx)) } else { kena_3d.map(|x| x.0) };
        if let Some(i) = kena {
            kotak(k, keterangan(m, &self.v.atur.attr, i));
        }
    }

    fn ui_legenda(&mut self, ui: &mut egui::Ui, l: Rect) {
        let (blok, lain) = (self.v.model().cloned().zip(self.v.hasil.clone()).filter(|_| self.v.tampak), self.legenda_lapis());
        if blok.is_none() && lain.is_empty() {
            return;
        }
        let kecil = self.v.legenda_kecil;
        let mut ganti = false;
        let batas = crate::ui_lapor::BATAS_BLOK.iter().find(|x| x.0 == self.batas_blok()).filter(|x| !x.0.is_empty()).map(|x| x.1);
        let u = &self.v.atur;
        let baris = |ui: &mut egui::Ui, t: &str, c: [u8; 3]| {
            ui.horizontal(|ui| {
                let (q, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                ui.painter().rect_filled(q, 2.0, Color32::from_rgb(c[0], c[1], c[2]));
                ui.add(egui::Label::new(tr(if t.is_empty() { "(kosong)" } else { t })).truncate());
            });
        };
        // teks terpanjang menentukan lebar; kategori yang banyak digulir
        let r = Rect::from_min_max(pos2((l.right() - 210.0).max(l.left()), l.top() + 8.0), pos2(l.right() - 8.0, l.bottom() - 60.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Max)), |ui| {
            egui::Frame::new().fill(tema::panel().gamma_multiply(0.92)).stroke(Stroke::new(1.0, tema::garis())).inner_margin(6).corner_radius(3).show(ui, |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_max_width(186.0);
                    ui.spacing_mut().interact_size.y = 15.0;
                    ui.horizontal(|ui| {
                        ui.label(tema::tebal("Legenda"));
                        ganti = ui.small_button(tr(if kecil { "Buka" } else { "Kecilkan" })).clicked();
                    });
                    if kecil {
                        return;
                    }
                    if let Some((m, h)) = &blok {
                        ui.label(tema::tebal_data(&u.attr));
                        egui::ScrollArea::vertical().id_salt("legenda").max_height((r.height() - 90.0).clamp(40.0, 320.0)).show_rows(ui, 15.0, u.n_kelas(m), |ui, b| {
                            for (t, c) in b.map(|k| u.info(m, k)) {
                                baris(ui, &t, c);
                            }
                        });
                        if let Some(b) = batas {
                            ui.add(egui::Label::new(egui::RichText::new(b).small().color(tema::redup())).wrap());
                        }
                        ui.colored_label(tema::redup(), tr(format!("{} blok tampil", js::ribuan(h.pilihan.idx.len()))));
                        if let Some(s) = &h.sederhana {
                            ui.add(egui::Label::new(egui::RichText::new(tr(format!("Disederhanakan menjadi {} kotak {} × {} × {} m supaya lancar. Laporan tetap memakai semua blok.", js::ribuan(s.tampil), js::angka(s.sel[0]), js::angka(s.sel[1]), js::angka(s.sel[2])))).small().color(tema::redup())).wrap());
                        }
                    }
                    for (t, c) in lain.iter().take(12) {
                        baris(ui, t, *c);
                    }
                });
            });
        });
        if ganti {
            self.v.legenda_kecil = !kecil;
            kunci(&self.pref).setel("legenda", serde_json::json!(if kecil { "buka" } else { "kecil" }));
        }
    }

    fn lukis_skala(&self, p: &egui::Painter, l: Rect) {
        if !self.v.skala {
            return;
        }
        let v = &self.v;
        let mpp = if v.dua_d { v.p2.mpp } else { v.kam.mpp(l) };
        let (m, r) = ukur::skala(mpp, l.width() as f64);
        let w = (m / mpp) as f32;
        let kiri = !v.dua_d && !v.kam.orto;
        let o = l.left_bottom() + vec2(10.0, -36.0);
        let mut t = tr(format!("Skala {}1 : {}", if kiri { "≈ " } else { "" }, js::ribuan(r as usize)));
        if v.zx != 1.0 {
            t += &format!(" · VE {}×", js::angka(v.zx));
        }
        if kiri {
            t += &format!(" {}", tr("(di pusat pandangan)"));
        }
        let tx = self.tx_3d();
        tulis(p, o - vec2(0.0, 16.0), Align2::LEFT_BOTTOM, t, tx);
        for i in 0..4 {
            let q = Rect::from_min_size(o + vec2(w / 4.0 * i as f32, -12.0), vec2(w / 4.0, 6.0));
            p.rect(q, 0.0, if i % 2 == 0 { tema::tx() } else { tema::kotak() }, Stroke::new(1.0, tema::tx()), egui::StrokeKind::Inside);
        }
        tulis(p, o + vec2(w + 6.0, -4.0), Align2::LEFT_BOTTOM, format!("{} m", js::angka(m)), tx);
    }

    fn ui_ukur(&mut self, ui: &mut egui::Ui, l: Rect) {
        let Alat::Ukur(u) = &self.v.alat else { return };
        let sumbu = self.v.say.geom(&self.v.area).sumbu();
        let (teks, off, n) = (u.teks(self.v.area.off, &sumbu), self.v.area.off, u.p.len());
        let salin = u.salin(off);
        let (mut hapus, mut selesai) = (false, false);
        ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_size(l.left_top() + vec2(8.0, 26.0), vec2(360.0_f32.min(l.width() - 16.0), 200.0))), |ui| {
            egui::Frame::new().fill(tema::panel()).stroke(Stroke::new(1.0, KUNING)).inner_margin(8).corner_radius(3).show(ui, |ui| {
                for t in teks {
                    ui.add(egui::Label::new(tr(t)).wrap());
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(n > 0, egui::Button::new(tr("Salin"))).on_disabled_hover_text(tr("Belum ada titik ukur")).clicked() {
                        ui.ctx().copy_text(salin);
                    }
                    hapus = ui.add_enabled(n > 0, egui::Button::new(tr("Hapus titik terakhir"))).on_disabled_hover_text(tr("Belum ada titik ukur")).clicked();
                    selesai = ui.button(tr("Selesai")).clicked();
                });
            });
        });
        if hapus {
            self.hapus_titik();
        }
        if selesai {
            self.v.alat = Alat::Tidak;
        }
    }

    /// Kemajuan membaca, alasan block model tidak tampil, atau ajakan import.
    fn ui_kosong(&mut self, ui: &mut egui::Ui, l: Rect) {
        if self.v.blok.is_some() || self.impor.is_some() {
            return;
        }
        let r = Rect::from_center_size(l.center(), vec2(420.0_f32.min(l.width() - 20.0), 130.0));
        let (mut impor, mut ulang, mut henti) = (false, false, false);
        ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
            egui::Frame::new().fill(tema::panel()).stroke(Stroke::new(1.0, tema::garis())).inner_margin(12).corner_radius(4).show(ui, |ui| {
                if let Some(t) = &self.v.memuat {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.add(egui::Label::new(tr(t)).wrap());
                    });
                    henti = ui.button(tr("Batalkan")).clicked();
                    return;
                }
                ui.add(egui::Label::new(tr(if self.v.alasan.is_empty() { "Proyek ini belum punya block model." } else { &self.v.alasan })).wrap());
                ui.horizontal(|ui| {
                    ulang = !self.v.alasan.is_empty() && ui.button(tr("Coba lagi")).clicked();
                    impor = ui.button(tema::tebal("Import block model…")).clicked();
                });
            });
        });
        if impor {
            self.pilih_impor();
        } else if ulang {
            self.v.dicoba = None;
        } else if henti {
            self.batal_baca();
        }
    }

    // ---------- PNG ----------
    fn minta_png(&mut self, ctx: &egui::Context, f: std::path::PathBuf) {
        self.v.gambar_png = Some(f);
        let (potret, c) = (self.v.potret.clone(), ctx.clone());
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |g| {
            *kunci(&potret) = Some(g);
            c.request_repaint();
        })));
        ctx.request_repaint();
    }
    fn ambil_png(&mut self, ctx: &egui::Context) {
        let Some(g) = kunci(&self.v.potret).take() else { return };
        let Some(f) = self.v.gambar_png.take() else { return };
        let g = g.region(&self.v.layar, Some(ctx.pixels_per_point()));
        match tulis_png(&f, &g) {
            Ok(()) => self.kabar(format!("Gambar disimpan: {}", f.display()), false),
            Err(e) => self.pesan("Gambar tidak bisa disimpan", format!("{}\n\n{e}", f.display())),
        }
    }
}

pub fn tulis_png(f: &std::path::Path, g: &egui::ColorImage) -> Result<(), String> {
    let w = std::fs::File::create(f).map_err(|e| bm_core::folder::galat_io(&e))?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(w), g.resolution()[0] as u32, g.resolution()[1] as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let b: Vec<u8> = g.pixels().iter().flat_map(|c| [c.r(), c.g(), c.b(), 255]).collect();
    e.write_header().and_then(|mut w| w.write_image_data(&b)).map_err(|e| e.to_string())
}

fn lukis_kompas(p: &egui::Painter, l: Rect, k: &Kamera, tx: Color32) {
    let [r, u, _] = k.basis();
    let o = l.right_bottom() - vec2(42.0, 42.0);
    for (a, t) in [(DVec3::X, "E"), (DVec3::Y, "N"), (DVec3::Z, "Z")] {
        let d = vec2(a.dot(r) as f32, -a.dot(u) as f32) * 26.0;
        p.line_segment([o, o + d], Stroke::new(2.0, tema::pri()));
        tulis(p, o + d * 1.3, Align2::CENTER_CENTER, t, tx);
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use bm_core::area::Area;
    use bm_core::model::Rotasi;
    use bm_core::sayatan::Sayatan;

    fn model(rot: Option<Rotasi>) -> Model {
        let mut m = Model { nama: "m".into(), n: 2, x: vec![1005.0, 1015.0], y: vec![2005.0; 2], z: vec![50.0; 2], sx: vec![10.0; 2], sy: vec![4.0; 2], sz: vec![10.0; 2], rot, ..Default::default() };
        m.hitung_batas();
        m
    }

    #[test]
    fn sinar_kena_blok_terdepan() {
        let m = model(None);
        let off = [1000.0, 2000.0];
        // dari barat ke timur setinggi pusat blok: blok 0 lebih dulu
        let (i, q) = cari_3d(&m, off, &[1, 0], &[[-100.0, 5.0, 50.0], [100.0, 5.0, 50.0]]).unwrap();
        assert!(i == 0 && (q[0] - 0.0).abs() < 1e-9);
        assert_eq!(cari_3d(&m, off, &[0, 1], &[[100.0, 5.0, 50.0], [-100.0, 5.0, 50.0]]).unwrap().0, 1);
        assert!(cari_3d(&m, off, &[0, 1], &[[-100.0, 8.0, 50.0], [100.0, 8.0, 50.0]]).is_none(), "di luar setengah lebar 2 m");
        // bearing 0: sumbu X blok ke utara, jadi lebarnya 4 m di arah timur dan 10 m di arah utara
        let m = model(Some(Rotasi::baru(0.0)));
        assert!(cari_3d(&m, off, &[0], &[[5.0, 9.5, 100.0], [5.0, 9.5, 0.0]]).is_some());
        assert!(cari_3d(&m, off, &[0], &[[8.0, 5.0, 100.0], [8.0, 5.0, 0.0]]).is_none());
    }

    #[test]
    fn blok_di_penampang() {
        let m = model(None);
        let a = Area::baru([1000.0, 2000.0], [0.0, 20.0, 0.0, 10.0, 0.0, 100.0]);
        let mut s = Sayatan::default();
        assert_eq!(cari_2d(&m, a.off, &[0, 1], &s.geom(&a), [1016.0, 2005.0]), Some(1));
        s.setel_garis(&a, [1000.0, 2005.0, 1020.0, 2005.0], 90.0);
        assert_eq!(cari_2d(&m, a.off, &[0, 1], &s.geom(&a), [6.0, 52.0]), Some(0));
        assert_eq!(cari_2d(&m, a.off, &[0, 1], &s.geom(&a), [6.0, 60.0]), None);
    }

    #[test]
    fn bidang_potong_menutup_kotak() {
        let a = Area::baru([0.0; 2], [0.0, 20.0, 0.0, 10.0, 0.0, 100.0]);
        let mut s = Sayatan::default();
        s.setel_pos(&a, 40.0);
        let b = bidang(&s.geom(&a), s.pos, a.g);
        assert!(b.len() == 4 && b.iter().all(|p| (p[2] - 40.0).abs() < 1e-9));
        // berurutan keliling: panjang sisi 10 dan 20, bukan diagonal
        let k: f64 = (0..4).map(|i| (DVec3::from(b[i]) - DVec3::from(b[(i + 1) % 4])).length()).sum();
        assert!((k - 60.0).abs() < 1e-9);
        assert_eq!((langkah(0.3), langkah(7.0), langkah(20.0)), (0.5, 10.0, 20.0));
    }
}
