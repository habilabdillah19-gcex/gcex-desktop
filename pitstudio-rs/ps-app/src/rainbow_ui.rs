//! Jendela Rainbow Contour (a93 Pit Studio HTML): peta warna selisih elevasi A − B antar permukaan (topografi lama / baru,
//! pit final, desain impor), kelas interval tetap atau batas sendiri, tabel luas & volume per kelas, drape di 3D.
//! Mesin: `ps_core::rainbow` (paritas HTML diuji, `tests/rainbow_paritas.rs`).

use super::*;
use ps_core::laporan_bm::Raster;
use ps_core::rainbow::{self as rb, Hasil, Opsi};

pub struct RbUi {
    pub buka: bool,
    pub a: usize,
    pub b: usize,
    pub o: Opsi,
    pub op: f32,
    pub on: bool,
    /// `RB.drape`: ditempel di permukaan; false = bidang datar 1 m di atas titik tertinggi
    pub drape: bool,
    pub hasil: Option<Hasil>,
    pub nm: (String, String),
    pub galat: String,
    /// raster topografi per lapisan (kunci = nama + jumlah titik)
    cache: Vec<(String, Raster)>,
}

impl Default for RbUi {
    fn default() -> Self {
        RbUi { buka: false, a: 0, b: 1, o: Opsi::default(), op: 0.8, on: true, drape: true, hasil: None, nm: Default::default(), galat: String::new(), cache: Vec::new() }
    }
}

/// Satu permukaan pilihan: nama + raster (absolut) + batas atas opsional (desain dipotong di atas topografi tertinggi).
struct Pm<'a> {
    nama: String,
    r: &'a Raster,
    pit: Option<&'a ps_core::tin_pit::Grid>,
}

fn kotak(r: &Raster) -> [f64; 4] {
    [r.x0, r.y0, r.x0 + r.cell * (r.nx - 1) as f64, r.y0 + r.cell * (r.ny - 1) as f64]
}

impl App {
    pub(super) fn buka_rainbow(&mut self) {
        self.lapbm_permukaan();
        self.rb_cache();
        self.rb.buka = true;
    }

    /// Raster semua lapisan topografi (Rainbow membandingkan survei lama / baru).
    fn rb_cache(&mut self) {
        let o = self.lapisan.iter().find(|l| l.jenis == impor::Jenis::Topo).map_or([0.0, 0.0], |l| lapbm::origin(&l.garis));
        let mut baru = Vec::new();
        for l in self.lapisan.iter().filter(|l| l.jenis == impor::Jenis::Topo) {
            let k = format!("{}|{}", l.nama, l.n_titik());
            if let Some(i) = self.rb.cache.iter().position(|c| c.0 == k) {
                baru.push(self.rb.cache.swap_remove(i));
            } else if let Some(s) = lapbm::dari_string(&l.nama, &l.garis, o, 0.0, None) {
                baru.push((k, s.raster));
            }
        }
        self.rb.cache = baru;
    }

    /// `rbSurf`: topografi (tiap lapisan; tanpa lapisan = topografi proyek), pit final, desain impor.
    fn rb_daftar(&self) -> Vec<Pm<'_>> {
        let mut o: Vec<Pm> = self.rb.cache.iter().map(|(k, r)| Pm { nama: format!("{} · {}", t("Topografi"), k.rsplit_once('|').map_or(k.as_str(), |p| p.0)), r, pit: None }).collect();
        if o.is_empty()
            && let Some(s) = &self.lap_bm.topo
        {
            o.push(Pm { nama: format!("{} · {}", t("Topografi"), s.nama), r: &s.raster, pit: None });
        }
        if let (Some(h), Some(tp)) = (&self.pf.hasil, o.first().map(|p| p.r)) {
            o.push(Pm { nama: format!("{} · {}", t("Desain"), t("Pit final")), r: tp, pit: Some(&h.surf.g) });
        }
        if let Some(d) = &self.lap_bm.des {
            o.push(Pm { nama: format!("{} · {}", t("Desain"), d.nama), r: &d.raster, pit: None });
        }
        o
    }

    /// Pencuplik z permukaan k. Desain hanya dipakai di tempat tidak lebih tinggi dari topografi tertinggi (+0,05 m).
    fn rb_z(&self, k: usize) -> Option<(Box<dyn Fn(f64, f64) -> f64 + '_>, [f64; 4])> {
        let d = self.rb_daftar();
        let p = d.get(k)?;
        let topos: Vec<&Raster> = d.iter().filter(|q| q.nama.starts_with(&format!("{} ·", t("Topografi")))).map(|q| q.r).collect();
        let zt = move |x: f64, y: f64| topos.iter().map(|r| r.z(x, y)).filter(|z| !z.is_nan()).fold(f64::NAN, |m: f64, z| if m >= z { m } else { z });
        let desain = !p.nama.starts_with(&format!("{} ·", t("Topografi")));
        if let Some(g) = p.pit {
            let g = g.clone();
            let kt = [g.x0, g.y0, g.x0 + g.cell * (g.nx - 1) as f64, g.y0 + g.cell * (g.ny - 1) as f64];
            return Some((Box::new(move |x, y| {
                let z = ps_core::tin_pit::grid_z(&g, x, y);
                if z <= zt(x, y) + 0.05 { z } else { f64::NAN }
            }), kt));
        }
        let r: &Raster = p.r;
        let kt = kotak(r);
        if desain {
            Some((Box::new(move |x, y| {
                let z = r.z(x, y);
                if z <= zt(x, y) + 0.05 { z } else { f64::NAN }
            }), kt))
        } else {
            Some((Box::new(move |x, y| r.z(x, y)), kt))
        }
    }

    pub(super) fn rb_hitung(&mut self) {
        self.rb.galat.clear();
        self.rb.hasil = None;
        let n = self.rb_daftar().len();
        let (a, b) = (self.rb.a, self.rb.b);
        let r = if a >= n || b >= n {
            Err(t("Pilih permukaan A dan B.").to_string())
        } else if a == b {
            Err(t("Permukaan A dan B sama.").to_string())
        } else {
            let (za, ka) = self.rb_z(a).unwrap();
            let (zb, kb) = self.rb_z(b).unwrap();
            rb::hitung(&*za, ka, &*zb, kb, &self.rb.o)
        };
        match r {
            Ok(h) => {
                let d = self.rb_daftar();
                self.rb.nm = (d[a].nama.clone(), d[b].nama.clone());
                self.pesan = tr!("Rainbow: {} kelas, positif {} m³, negatif {} m³", h.kelas.len(), angka(h.vp, 0), angka(h.vn, 0));
                self.rb.hasil = Some(h);
            }
            Err(e) => {
                self.rb.galat = ["Pilih permukaan A dan B.", "Permukaan A dan B sama.", "Kedua permukaan tidak bertumpang-tindih.", "Isi batas kelas, mis. -10, -5, 0, 5, 10."]
                    .into_iter()
                    .find(|m| *m == e)
                    .map_or(e.clone(), |m| t(m).to_string())
            }
        }
        self.kotor = true;
    }

    /// Drape: tiap simpul di permukaan yang lebih tinggi dari A dan B (+0,4 m), warna kelas dicampur abu sesuai transparansi.
    pub(super) fn mesh_rainbow(&self, mesh: &mut Mesh, o: &[f64; 3]) {
        if !self.rb.on || !self.rb.buka && self.rb.hasil.is_none() {
            return;
        }
        let Some(r) = &self.rb.hasil else { return };
        let (Some((za, _)), Some((zb, _))) = (self.rb_z(self.rb.a), self.rb_z(self.rb.b)) else { return };
        let [a0, b0, a1, b1] = r.bb;
        let (sw, sh) = ((a1 + 1 - a0) as usize, (b1 + 1 - b0) as usize);
        let st = 1usize.max(((sw * sh) as f64 / 60000.0).sqrt().ceil() as usize);
        let (nx, ny) = (sw.div_ceil(st), sh.div_ceil(st));
        let (a0, b0) = (a0 as usize, b0 as usize);
        let mut zv = vec![f64::NAN; (nx + 1) * (ny + 1)];
        for j in 0..=ny {
            for i in 0..=nx {
                let (ci, cj) = ((a0 + i * st).min(a0 + sw), (b0 + j * st).min(b0 + sh));
                let (x, y) = (r.x0 + ci as f64 * r.cell, r.y1 - cj as f64 * r.cell);
                if !self.rb.drape {
                    zv[j * (nx + 1) + i] = r.zt + 1.0;
                    continue;
                }
                let (p, q) = (za(x, y), zb(x, y));
                let z = if p.is_nan() { q } else if q.is_nan() { p } else { p.max(q) };
                zv[j * (nx + 1) + i] = if z.is_nan() { r.zt } else { z } + 0.4;
            }
        }
        let a = self.rb.op;
        let mut per: Vec<([u8; 3], Vec<f64>, Vec<f64>, Vec<f64>, Vec<u32>)> = Vec::new();
        for j in 0..ny {
            for i in 0..nx {
                let (ci, cj) = ((a0 + i * st + st / 2).min(r.nx - 1), (b0 + j * st + st / 2).min(r.ny - 1));
                let Some(c) = r.warna_sel(cj * r.nx + ci, self.rb.o.step.max(0.01)) else { continue };
                let q = match per.iter().position(|p| p.0 == c) {
                    Some(k) => &mut per[k],
                    None => {
                        per.push((c, Vec::new(), Vec::new(), Vec::new(), Vec::new()));
                        per.last_mut().unwrap()
                    }
                };
                let n = q.1.len() as u32;
                let k = j * (nx + 1) + i;
                for kk in [k, k + 1, k + nx + 2, k + nx + 1] {
                    let (ii, jj) = (kk % (nx + 1), kk / (nx + 1));
                    q.1.push(r.x0 + (a0 + ii * st).min(a0 + sw) as f64 * r.cell);
                    q.2.push(r.y1 - (b0 + jj * st).min(b0 + sh) as f64 * r.cell);
                    q.3.push(zv[kk]);
                }
                q.4.extend_from_slice(&[n, n + 3, n + 2, n, n + 2, n + 1]);
            }
        }
        let mix = |v: u8| (v as f32 / 255.0) * a + 0.78 * (1.0 - a);
        for q in &per {
            let rgb = [mix(q.0[0]), mix(q.0[1]), mix(q.0[2])];
            ps_core::tambah_segitiga(mesh, &q.1, &q.2, &q.3, &q.4, o, &|_| rgb);
        }
    }

    pub(super) fn jendela_rainbow(&mut self, ctx: &egui::Context) {
        if !self.rb.buka {
            return;
        }
        self.lapbm_permukaan();
        self.rb_cache();
        let daftar: Vec<String> = self.rb_daftar().into_iter().map(|p| p.nama).collect();
        let mut buka = true;
        let (mut hitung, mut hapus, mut ubah, mut csv, mut png) = (false, false, false, false, false);
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(300.0, 120.0) } else { self.rect_3d.right_top() + Vec2::new(-420.0, 72.0) };
        egui::Window::new(t("Rainbow Contour"))
            .id(egui::Id::unique("rainbow"))
            .title_bar(false)
            .default_pos(pos)
            .default_width(400.0)
            .resizable(true)
            .frame(Frame::window(&ctx.global_style()).inner_margin(0).fill(panel()))
            .show(ctx, |ui| {
                Frame::new().fill(navy()).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{} › {}", t("Desain"), t("Rainbow Contour"))).color(menu_tx()).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                Frame::new().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                    ui.small(RichText::new(t("Peta warna selisih elevasi dua permukaan (A − B), dikelompokkan per rentang. Contoh: topografi sebelum − sesudah, atau topografi update − desain pit.")).color(redup()));
                    let s = &mut self.rb;
                    if daftar.len() < 2 {
                        ui.colored_label(BURUK, t("Perlu dua permukaan: impor topografi kedua atau buat pit final."));
                    } else {
                        s.a = s.a.min(daftar.len() - 1);
                        s.b = s.b.min(daftar.len() - 1);
                        for (lb, v, id) in [("Permukaan A", &mut s.a, "rb_a"), ("Permukaan B", &mut s.b, "rb_b")] {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(t(lb)).color(redup()));
                                egui::ComboBox::from_id_salt(id).width(ui.available_width() - 4.0).selected_text(&daftar[*v]).show_ui(ui, |ui| {
                                    for (i, d) in daftar.iter().enumerate() {
                                        ui.selectable_value(v, i, d);
                                    }
                                });
                            });
                        }
                        if ui.button(format!("⇅ {}", t("Tukar"))).on_hover_text(t("Tukar A dan B (tanda positif / negatif terbalik)")).clicked() {
                            std::mem::swap(&mut s.a, &mut s.b);
                            hitung = s.hasil.is_some();
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("Kelas")).color(redup()));
                        ui.radio_value(&mut s.o.kelas_sendiri, false, t("Interval tetap"));
                        ui.radio_value(&mut s.o.kelas_sendiri, true, t("Kelas sendiri (diskret)"));
                    });
                    egui::Grid::new("rb_isian").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                        if s.o.kelas_sendiri {
                            ui.label(RichText::new(t("Batas kelas (m)")).color(redup()))
                                .on_hover_text(t("Batas antar kelas dalam meter, dipisah koma. Contoh -10, -5, 0, 5, 10 memberi 6 kelas."));
                            ui.add(egui::TextEdit::singleline(&mut s.o.batas).hint_text("-10, -5, 0, 5, 10").desired_width(160.0));
                        } else {
                            ui.label(RichText::new(t("Interval kelas")).color(redup()));
                            ui.add(egui::DragValue::new(&mut s.o.step).speed(0.1).range(0.01..=1e4).suffix(" m"));
                        }
                        ui.label(RichText::new(t("abaikan <")).color(redup())).on_hover_text(t("Selisih yang lebih kecil dari nilai ini tidak diwarnai (dianggap tidak berubah)"));
                        ui.add(egui::DragValue::new(&mut s.o.tol).speed(0.05).range(0.0..=1e3).suffix(" m"));
                        ui.end_row();
                        ui.label(RichText::new(t("Ukuran sel")).color(redup())).on_hover_text(t("0 = otomatis"));
                        ui.add(egui::DragValue::new(&mut s.o.cell).speed(0.5).range(0.0..=1e4).suffix(" m"));
                        ui.label(RichText::new(t("Transparansi")).color(redup()));
                        ubah |= ui.add(egui::Slider::new(&mut s.op, 0.2..=1.0).show_value(false)).changed();
                        ui.end_row();
                    });
                    ui.horizontal(|ui| {
                        hitung |= ui.add(egui::Button::new(RichText::new(format!("▶ {}", t("Hitung & tampilkan"))).color(Color32::WHITE)).fill(pri())).clicked();
                        hapus = ui.add_enabled(s.hasil.is_some(), egui::Button::new(t("Hapus"))).clicked();
                        csv = ui.add_enabled(s.hasil.is_some(), egui::Button::new("⇩ CSV")).clicked();
                        png = ui.add_enabled(s.hasil.is_some(), egui::Button::new("⇩ PNG")).clicked();
                        if s.hasil.is_some() {
                            ubah |= ui.checkbox(&mut s.on, t("Tampilkan di 3D")).changed();
                            ubah |= ui.checkbox(&mut s.drape, t("Tempel di permukaan")).on_hover_text(t("Tidak dicentang = peta datar di atas titik tertinggi, enak dibaca dari atas.")).changed();
                        }
                    });
                    if !s.galat.is_empty() {
                        ui.colored_label(BURUK, &s.galat);
                    }
                    if let Some(r) = &s.hasil {
                        ui.add_space(4.0);
                        ui.small(RichText::new(format!("A = {} · B = {}", s.nm.0, s.nm.1)).color(redup()));
                        ui.small(tr!("Selisih {} … {} m · sel {} m · {}×{}", angka(r.lo, 2), angka(r.hi, 2), angka(r.cell, 1), r.nx, r.ny));
                        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            egui::Grid::new("rb_tabel").striped(true).num_columns(4).spacing([10.0, 2.0]).show(ui, |ui| {
                                for h in ["Rentang (m)", "Luas (m²)", "Volume (m³)", ""] {
                                    ui.label(RichText::new(t(h)).strong().small());
                                }
                                ui.end_row();
                                for c in &r.kelas {
                                    ui.horizontal(|ui| {
                                        let (rc, _) = ui.allocate_exact_size(Vec2::new(14.0, 10.0), egui::Sense::hover());
                                        ui.painter().rect_filled(rc, 2.0, Color32::from_rgb(c.rgb[0], c.rgb[1], c.rgb[2]));
                                        let b = |v: f64| if v.is_infinite() { "".to_string() } else { angka(v, 2) };
                                        ui.label(if c.lo.is_infinite() { format!("< {}", b(c.hi)) } else if c.hi.is_infinite() { format!("≥ {}", b(c.lo)) } else { format!("{} … {}", b(c.lo), b(c.hi)) });
                                    });
                                    ui.label(angka(c.area, 0));
                                    ui.label(angka(c.vol, 0));
                                    ui.label("");
                                    ui.end_row();
                                }
                            });
                        });
                        ui.separator();
                        ui.label(tr!("Positif (A di atas B): {} m³ pada {} m²", angka(r.vp, 0), angka(r.ap, 0)));
                        ui.label(tr!("Negatif (A di bawah B): {} m³ pada {} m²", angka(r.vn, 0), angka(r.an, 0)));
                        ui.label(RichText::new(tr!("Bersih: {} m³", angka(r.vp + r.vn, 0))).strong());
                    }
                });
            });
        if !buka {
            self.rb.buka = false;
        }
        if hapus {
            self.rb.hasil = None;
            self.kotor = true;
        }
        if hitung {
            self.rb_hitung();
        }
        if ubah {
            self.kotor = true;
        }
        if png && let Some(path) = rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name("rainbow_contour.png").save_file() {
            self.rb_png(&path);
        }
        if csv && let Some(r) = &self.rb.hasil {
            let mut s = String::from("lo,hi,luas_m2,volume_m3\n");
            for c in &r.kelas {
                s += &format!("{},{},{:.2},{:.2}\n", c.lo, c.hi, c.area, c.vol);
            }
            s += &format!("positif,,{:.2},{:.2}\nnegatif,,{:.2},{:.2}\n", r.ap, r.vp, r.an, r.vn);
            if let Some(path) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name("rainbow.csv").save_file() {
                self.pesan = match std::fs::write(&path, s.as_bytes()) {
                    Ok(()) => tr!("Rainbow disimpan: {}", path.display()),
                    Err(e) => tr!("⚠ Gagal menyimpan: {}", e),
                };
            }
        }
    }

    /// `rbPng`: peta selisih + legenda sebagai gambar
    pub(super) fn rb_png(&mut self, path: &std::path::Path) {
        use ps_core::{layout as ly, layout_lapis as lapis};
        let Some(r) = &self.rb.hasil else { return };
        let warna = |k: &str| self.wr.string(k);
        let a = ly::Alat { warna: &warna, lebar: &cetak::lebar, tr: &t, latar: &[], legenda: None };
        let l = lapis::LegRainbow { r, step: self.rb.o.step, nama: [&self.rb.nm.0, &self.rb.nm.1] };
        let (w, h, o) = lapis::rainbow_lembar(&a, &l, &lapis::gambar_rainbow(r, self.rb.o.step));
        let isi = cetak::raster(&o, w, h, 1.0).ok_or_else(|| "raster".to_string()).and_then(|(w, h, b)| cetak::png(w, h, &b, 96.0));
        self.pesan = match isi.and_then(|b| std::fs::write(path, b).map_err(|e| e.to_string())) {
            Ok(()) => tr!("Rainbow disimpan: {}", path.display()),
            Err(e) => tr!("⚠ Gagal menyimpan: {}", e),
        };
    }
}
