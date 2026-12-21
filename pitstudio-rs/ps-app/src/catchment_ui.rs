//! Jendela Catchment area (tahap 15) — padanan Desain › Catchment area (a97 / a98) Pit Studio HTML 0.1.39: permukaan topografi
//! atau topografi + pit / desain (setelah digali), isian sel / isi cekungan / ambang alur / hujan / koef. limpasan, titik keluaran
//! pilihan (klik di 3D), tabel catchment, warna catchment + alur air + titik keluaran di 3D, poligon batas bersama → ekspor
//! DXF / STR Surpac. Mesin: `ps_core::catchment` + `ps_core::catchment_poligon` (paritas HTML diuji).

use super::*;
use ps_core::catchment::{self as ct, Hasil, Jenis, Opsi, PAL};
use ps_core::catchment_poligon as cp;

pub struct CtUi {
    pub buka: bool,
    pub src: usize,
    pub o: Opsi,
    pub op: f32,
    pub on: bool,
    pub pilih: bool,
    pub hasil: Option<Hasil>,
    pub pg: Option<cp::Poligon>,
    pub nm_src: String,
    pub galat: String,
}

impl Default for CtUi {
    fn default() -> Self {
        CtUi { buka: false, src: 0, o: Opsi::default(), op: 0.55, on: true, pilih: false, hasil: None, pg: None, nm_src: String::new(), galat: String::new() }
    }
}

fn warna(i: usize) -> Color32 {
    let c = PAL[i % PAL.len()];
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

impl App {
    pub(super) fn buka_catchment(&mut self) {
        self.lapbm_permukaan();
        self.ct.buka = true;
    }

    /// `ctSurf`: daftar permukaan (nama) yang tersedia.
    fn ct_daftar(&self) -> Vec<String> {
        let mut o = Vec::new();
        if let Some(s) = &self.lap_bm.topo {
            o.push(format!("{} ({})", t("Topografi"), s.nama));
            if self.pf.hasil.is_some() {
                o.push(tr!("Topografi + {} (permukaan setelah digali)", t("Pit final (Desain baru)")));
            }
            if let Some(d) = &self.lap_bm.des {
                o.push(tr!("Topografi + {} (permukaan setelah digali)", d.nama));
            }
        }
        o
    }

    /// Pencuplik z permukaan terpilih (dipakai hitung, elevasi poligon, ekspor).
    fn ct_z(&self) -> Option<Box<dyn Fn(f64, f64) -> f64 + '_>> {
        let topo = self.lap_bm.topo.as_ref()?;
        let tz = move |e: f64, n: f64| topo.raster.z(e, n);
        let dig = |p: f64, t: f64| if !p.is_nan() && !t.is_nan() { p.min(t) } else { t };
        let mut k = self.ct.src;
        if k == 0 {
            return Some(Box::new(tz));
        }
        if let Some(h) = &self.pf.hasil {
            if k == 1 {
                let h = h.clone();
                return Some(Box::new(move |e, n| dig(ps_core::tin_pit::grid_z(&h.surf.g, e, n), tz(e, n))));
            }
            k -= 1;
        }
        let d = self.lap_bm.des.as_ref().filter(|_| k == 1)?;
        Some(Box::new(move |e, n| dig(d.raster.z(e, n), tz(e, n))))
    }

    pub(super) fn ct_hitung(&mut self) {
        self.ct.galat.clear();
        self.ct.pg = None;
        let daftar = self.ct_daftar();
        if self.ct.src >= daftar.len() {
            self.ct.src = 0;
        }
        let Some(topo) = &self.lap_bm.topo else {
            self.ct.hasil = None;
            self.ct.galat = t("Pilih permukaan (impor topografi dulu).").into();
            return;
        };
        let g = &topo.raster;
        let kotak = [g.x0, g.y0, g.x0 + g.cell * (g.nx as f64 - 1.0), g.y0 + g.cell * (g.ny as f64 - 1.0)];
        let r = match self.ct_z() {
            Some(z) => ct::hitung(kotak, &*z, &self.ct.o),
            None => Err(t("Pilih permukaan (impor topografi dulu).").into()),
        };
        match r {
            Ok(h) => {
                self.ct.hasil = Some(h);
                self.ct.nm_src = daftar[self.ct.src].clone();
                self.ct.on = true;
            }
            Err(e) => {
                self.ct.hasil = None;
                // pesan tetap dari mesin diterjemahkan; pesan berangka (grid terlalu besar) apa adanya
                self.ct.galat = ["Tidak ada topografi yang dicentang.", "Permukaan kosong di area ini."]
                    .into_iter()
                    .find(|m| *m == e)
                    .map_or(e.clone(), |m| t(m).to_string());
            }
        }
        self.kotor = true;
    }

    /// Klik di 3D saat memilih titik keluaran.
    pub(super) fn ct_klik_3d(&mut self, p: [f64; 2]) {
        self.ct.o.pts.push(p);
        self.ct_hitung();
    }

    fn ct_ekspor(&mut self, dxf: bool) {
        let Some(h) = self.ct.hasil.as_mut() else { return };
        let pg = self.ct.pg.get_or_insert_with(|| cp::bangun(h)).clone();
        cp::terapkan(h, &pg, self.ct.o.rain, self.ct.o.c);
        let h = self.ct.hasil.as_ref().unwrap();
        let Some(z) = self.ct_z() else { return };
        let (isi, ext, nm) = if dxf {
            (cp::dxf(h, &pg, &*z), "dxf", "catchment.dxf")
        } else {
            let pj = self.nama_file.trim_end_matches(".json").trim_end_matches(".pit").to_string();
            (cp::str_surpac(h, &pg, &*z, &pj, &pit_ui::tanggal().0), "str", "catchment.str")
        };
        drop(z);
        let Some(path) = rfd::FileDialog::new().add_filter(ext.to_uppercase(), &[ext]).set_file_name(nm).save_file() else { return };
        self.pesan = match std::fs::write(&path, isi.as_bytes()) {
            Ok(()) => tr!("Catchment disimpan: {}", path.display()),
            Err(e) => tr!("⚠ Gagal menyimpan: {}", e),
        };
    }

    /// `ctMesh` (isian): sel catchment diwarnai di atas permukaan (diperkasar ≤ 60.000 sel), z + 0,5 m.
    pub(super) fn mesh_catchment(&self, mesh: &mut Mesh, o: &[f64; 3]) {
        if !self.ct.on {
            return;
        }
        let Some(r) = &self.ct.hasil else { return };
        let Some(fz) = self.ct_z() else { return };
        let st = 1usize.max(((r.nx * r.ny) as f64 / 60000.0).sqrt().ceil() as usize);
        let (nx, ny) = (r.nx.div_ceil(st), r.ny.div_ceil(st));
        let mut zv = vec![f64::NAN; (nx + 1) * (ny + 1)];
        for j in 0..=ny {
            for i in 0..=nx {
                let (ci, cj) = ((i * st).min(r.nx), (j * st).min(r.ny));
                zv[j * (nx + 1) + i] = fz(r.x0 + ci as f64 * r.cell, r.y1 - cj as f64 * r.cell);
            }
        }
        let mut per: Vec<(Vec<f64>, Vec<f64>, Vec<f64>, Vec<u32>)> = vec![Default::default(); r.c.len()];
        for j in 0..ny {
            for i in 0..nx {
                let (ci, cj) = ((i * st + st / 2).min(r.nx - 1), (j * st + st / 2).min(r.ny - 1));
                let l = r.lb[cj * r.nx + ci];
                if l < 0 {
                    continue;
                }
                let a = j * (nx + 1) + i;
                let ids = [a, a + 1, a + nx + 2, a + nx + 1];
                if ids.iter().any(|&k| zv[k].is_nan()) {
                    continue;
                }
                let q = &mut per[l as usize];
                let n = q.0.len() as u32;
                for &k in &ids {
                    let (ii, jj) = (k % (nx + 1), k / (nx + 1));
                    q.0.push(r.x0 + (ii * st).min(r.nx) as f64 * r.cell);
                    q.1.push(r.y1 - (jj * st).min(r.ny) as f64 * r.cell);
                    q.2.push(zv[k] + 0.5);
                }
                q.3.extend_from_slice(&[n, n + 3, n + 2, n, n + 2, n + 1]);
            }
        }
        let a = self.ct.op;
        for (l, q) in per.iter().enumerate() {
            if q.3.is_empty() {
                continue;
            }
            let c = warna(r.c[l].warna);
            // tanpa transparansi di pipeline: warna dicampur dengan abu permukaan sesuai "Transparansi"
            let mix = |v: u8| (v as f32 / 255.0) * a + 0.78 * (1.0 - a);
            let rgb = [mix(c.r()), mix(c.g()), mix(c.b())];
            ps_core::tambah_segitiga(mesh, &q.0, &q.1, &q.2, &q.3, o, &|_| rgb);
        }
    }

    /// Alur air (3 kelas tebal) dan titik keluaran digambar di atas tampilan 3D.
    pub(super) fn ct_overlay_3d(&self, ui: &egui::Ui, rect: egui::Rect, vp: Mat4) {
        if !self.ct.on {
            return;
        }
        let Some(r) = &self.ct.hasil else { return };
        let o = self.proyek.pusat();
        let ke = |e: f64, n: f64, z: f64| -> Option<egui::Pos2> {
            let c = vp * Vec4::new((e - o[0]) as f32, (n - o[1]) as f32, (z - o[2]) as f32, 1.0);
            if c.w <= 1e-6 {
                return None;
            }
            let (x, y) = (c.x / c.w, c.y / c.w);
            Some(egui::pos2(rect.left() + (x + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - y) / 2.0 * rect.height()))
        };
        let p = ui.painter().with_clip_rect(rect);
        let amax = r.lines.iter().fold(1f64, |m, l| m.max(l.a));
        for l in &r.lines {
            let f = l.a / amax;
            let (w, c) = if f < 0.08 {
                (1.2, Color32::from_rgb(0x4d, 0xab, 0xf7))
            } else if f < 0.35 {
                (1.8, Color32::from_rgb(0x1c, 0x7e, 0xd6))
            } else {
                (2.6, Color32::from_rgb(0x0b, 0x3d, 0x91))
            };
            let pts: Vec<egui::Pos2> = l.p.iter().filter_map(|q| ke(q[0], q[1], q[2] + 0.9)).collect();
            if pts.len() > 1 {
                p.add(egui::Shape::line(pts, Stroke::new(w, c)));
            }
        }
        for c in &r.c {
            if let Some(q) = ke(c.xy[0], c.xy[1], c.xy[2] + 1.2) {
                let col = if c.k == Jenis::Titik { Color32::from_rgb(0xe0, 0x31, 0x31) } else { Color32::from_rgb(0x0b, 0x3d, 0x91) };
                p.circle(q, 4.5, col, Stroke::new(1.0, Color32::WHITE));
            }
        }
    }

    pub(super) fn jendela_catchment(&mut self, ctx: &egui::Context) {
        if !self.ct.buka {
            return;
        }
        self.lapbm_permukaan();
        let daftar = self.ct_daftar();
        let mut buka = true;
        let (mut hitung, mut hapus, mut dxf, mut strf, mut buang) = (false, false, false, false, false);
        let mut op_ubah = false;
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(300.0, 120.0) } else { self.rect_3d.right_top() + Vec2::new(-420.0, 72.0) };
        egui::Window::new(t("Catchment area"))
            .id(egui::Id::unique("catchment"))
            .title_bar(false)
            .default_pos(pos)
            .default_width(400.0)
            .resizable(true)
            .frame(Frame::window(&ctx.global_style()).inner_margin(0).fill(PANEL))
            .show(ctx, |ui| {
                Frame::new().fill(NAVY).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{} › {}", t("Desain"), t("Catchment area"))).color(MENU_TX).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                Frame::new().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                    ui.small(RichText::new(t("Daerah tangkapan air: ke mana air hujan mengalir dan seberapa luas area yang bermuara ke pit, sump, atau titik yang Anda pilih.")).color(MUT));
                    let s = &mut self.ct;
                    if daftar.is_empty() {
                        ui.colored_label(Color32::from_rgb(0xc9, 0x2a, 0x2a), t("Impor topografi dulu."));
                    } else {
                        if s.src >= daftar.len() {
                            s.src = daftar.len().min(2) - 1;
                        }
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t("Permukaan")).color(MUT));
                            egui::ComboBox::from_id_salt("ct_src").width(ui.available_width()).selected_text(&daftar[s.src]).show_ui(ui, |ui| {
                                for (i, d) in daftar.iter().enumerate() {
                                    ui.selectable_value(&mut s.src, i, d);
                                }
                            });
                        });
                    }
                    egui::Grid::new("ct_isian").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                        ui.label(RichText::new(t("Isi cekungan s/d")).color(MUT))
                            .on_hover_text(t("Cekungan yang lebih dalam dari nilai ini dianggap cekungan nyata (pit, sump): air berakhir di sana. Yang lebih dangkal dianggap cacat data dan dilewati air."));
                        ui.add(egui::DragValue::new(&mut s.o.fill).speed(0.1).range(0.0..=1e4).suffix(" m"));
                        ui.label(RichText::new(t("Ambang alur")).color(MUT)).on_hover_text(t("Jumlah sel di hulu agar sebuah sel disebut alur air. 0 = otomatis."));
                        ui.add(egui::DragValue::new(&mut s.o.thr).speed(1.0).range(0.0..=1e7).suffix(" sel"));
                        ui.end_row();
                        ui.label(RichText::new(t("Ukuran sel")).color(MUT)).on_hover_text(t("0 = otomatis"));
                        ui.add(egui::DragValue::new(&mut s.o.cell).speed(0.5).range(0.0..=1e4).suffix(" m"));
                        ui.label(RichText::new(t("Transparansi")).color(MUT));
                        op_ubah |= ui.add(egui::Slider::new(&mut s.op, 0.15..=1.0).show_value(false)).changed();
                        ui.end_row();
                        ui.label(RichText::new(t("Hujan")).color(MUT)).on_hover_text(t("Hujan rencana untuk perkiraan volume limpasan"));
                        ui.add(egui::DragValue::new(&mut s.o.rain).speed(1.0).range(0.0..=1e4).suffix(" mm"));
                        ui.label(RichText::new(t("Koef. limpasan")).color(MUT)).on_hover_text(t("Koefisien limpasan: bagian hujan yang menjadi aliran permukaan (0–1)"));
                        ui.add(egui::DragValue::new(&mut s.o.c).speed(0.01).range(0.0..=1.0));
                        ui.end_row();
                    });
                    ui.horizontal(|ui| {
                        hitung = ui.add(egui::Button::new(RichText::new(format!("▶ {}", t("Hitung catchment"))).color(Color32::WHITE)).fill(PRI)).clicked();
                        hapus = ui.add_enabled(s.hasil.is_some(), egui::Button::new(t("Hapus"))).clicked();
                        if s.hasil.is_some() {
                            op_ubah |= ui.checkbox(&mut s.on, t("Tampilkan di 3D")).changed();
                        }
                    });
                    ui.horizontal(|ui| {
                        let lb = if s.pilih { format!("✓ {}", t("Selesai memilih titik")) } else { format!("◎ {}", t("Pilih titik keluaran di 3D")) };
                        if ui.selectable_label(s.pilih, lb).clicked() {
                            s.pilih = !s.pilih;
                        }
                        if !s.o.pts.is_empty() {
                            ui.small(tr!("{} titik keluaran", s.o.pts.len()));
                        }
                        buang = ui.add_enabled(!s.o.pts.is_empty(), egui::Button::new(t("Buang titik"))).on_hover_text(t("Buang semua titik keluaran pilihan")).clicked();
                    });
                    if !s.galat.is_empty() {
                        ui.colored_label(Color32::from_rgb(0xc9, 0x2a, 0x2a), format!("⚠ {}", s.galat));
                    }
                    let Some(r) = &s.hasil else { return };
                    ui.separator();
                    ui.small(RichText::new(tr!(
                        "{} · sel {} m ({} × {}) · ambang alur {} sel = {} ha",
                        s.nm_src,
                        angka(r.cell, if r.cell < 1.0 { 2 } else { 0 }),
                        r.nx,
                        r.ny,
                        angka(r.thr, 0),
                        angka(r.thr * r.cell * r.cell / 1e4, 2)
                    ))
                    .color(MUT));
                    ui.small(RichText::new(tr!("cekungan nyata (lebih dalam dari {} m): {} · cekungan dangkal yang dilewati air: {}", angka(r.fill, 1), r.ndep, r.nshal)).color(MUT));
                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        egui::Grid::new("ct_tabel").num_columns(5).striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                            ui.label("");
                            ui.label(RichText::new(t("Catchment")).color(MUT));
                            ui.label(RichText::new(t("Luas (ha)")).color(MUT));
                            ui.label(RichText::new(t("RL terendah")).color(MUT));
                            ui.label(RichText::new(t("Limpasan (m³)")).color(MUT)).on_hover_text(t("koefisien limpasan × hujan × luas"));
                            ui.end_row();
                            let (mut ta, mut tv) = (0.0, 0.0);
                            for c in &r.c {
                                let (rc, _) = ui.allocate_exact_size(Vec2::new(14.0, 11.0), egui::Sense::hover());
                                ui.painter().rect_filled(rc, 1.0, warna(c.warna));
                                ui.label(&c.nm);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(angka(c.area / 1e4, 2)));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(angka(c.zlo, 1)));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(angka(c.vol, 0)));
                                ui.end_row();
                                ta += c.area;
                                tv += c.vol;
                            }
                            ui.label("");
                            ui.label(tebal(t("Jumlah")));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(tebal(angka(ta / 1e4, 2))));
                            ui.label("");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(tebal(angka(tv, 0))));
                            ui.end_row();
                        });
                    });
                    if r.un > 0.0 {
                        ui.small(RichText::new(tr!("{} ha lainnya mengalir keluar tepi data lewat lereng tanpa alur (di bawah ambang) dan tidak diberi warna.", angka(r.un / 1e4, 2))).color(MUT));
                    }
                    ui.small(RichText::new(tr!("Limpasan = koefisien {} × hujan {} mm × luas. Angka perkiraan untuk ukuran pompa / sump, bukan pengganti kajian hidrologi.", angka(s.o.c, 2), angka(s.o.rain, 0))).color(MUT));
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("Poligon batas → ekspor")).color(MUT))
                            .on_hover_text(t("Batas catchment dijadikan poligon dengan batas bersama; luas tabel diambil dari poligon."));
                        dxf = ui.button("DXF").clicked();
                        strf = ui.button(t("String Surpac (.str)")).clicked();
                    });
                });
            });
        if hitung {
            self.ct_hitung();
        }
        if buang {
            self.ct.o.pts.clear();
            if self.ct.hasil.is_some() {
                self.ct_hitung();
            }
        }
        if hapus {
            self.ct.hasil = None;
            self.ct.pg = None;
            self.kotor = true;
        }
        if op_ubah && self.ct.hasil.is_some() {
            self.kotor = true;
        }
        if dxf || strf {
            self.ct_ekspor(dxf);
        }
        if !buka {
            self.ct.buka = false;
            self.ct.pilih = false;
        }
    }
}
