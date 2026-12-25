//! Jendela Layout peta (a7): lembar A4 / A3 siap cetak dengan pratinjau langsung (gulir = zoom, seret = geser), PNG 300 dpi, PDF vektor.
//! Isinya dari [`ps_core::layout`]; Rainbow Contour dan catchment yang sedang tampil ikut tergambar bersama legendanya.
use super::*;
use crate::cetak;
use ps_core::layout::{self as ly, Kertas, Mode, Op, Pandang, Peta};
use ps_core::layout_lapis as lapis;

pub struct LyUi {
    pub buka: bool,
    u: ly::Isian,
    kontur: String,
    /// skala diketik, kosong = pas
    skala: String,
    v: Option<Pandang>,
    bahan: Option<(u64, ly::Bahan)>,
    op: Vec<Op>,
    tex: Option<egui::TextureHandle>,
    /// kunci keadaan yang tergambar
    kunci: String,
    uji: bool,
}

impl Default for LyUi {
    fn default() -> Self {
        let s = String::new;
        let u = ly::Isian { kertas: Kertas::A4L, judul: s(), subjudul: s(), dibuat: s(), diperiksa: s(), disetujui: s(), perusahaan: s(), nomor: s(), kontur: 5.0, label_rl: true, tanggal: s() };
        LyUi { buka: false, u, kontur: "5".into(), skala: s(), v: None, bahan: None, op: Vec::new(), tex: None, kunci: s(), uji: false }
    }
}

fn mode_teks(m: Mode) -> (&'static str, &'static str) {
    match m {
        Mode::Edit => ("Desain Pit — ", "Revisi pit yang sudah ada"),
        Mode::Staging => ("Staging Pit — ", "Staging bulanan, dibatasi pit final"),
        Mode::Baru => ("Desain Pit — ", "Pit final otomatis dengan jalan spiral"),
    }
}

impl App {
    fn ly_mode(&self) -> Mode {
        if self.staging() {
            Mode::Staging
        } else if self.pit.as_ref().is_some_and(|p| p["mode"] == "edit") {
            Mode::Edit
        } else {
            Mode::Baru
        }
    }

    pub(super) fn buka_layout(&mut self) {
        self.ly.buka = true;
        let pj = self.susun_pit();
        let nama = pj["name"].as_str().unwrap_or_default().trim().to_string();
        let (j, s) = mode_teks(self.ly_mode());
        // judul bawaan mengikuti mode & nama project selama belum diganti pengguna
        let bawaan = |t0: &str| t0.is_empty() || ["Desain Pit — ", "Staging Pit — "].iter().any(|p| t0.starts_with(p) || t0.starts_with(t(p)));
        if bawaan(&self.ly.u.judul) {
            self.ly.u.judul = format!("{}{nama}", t(j));
        }
        let semua = [Mode::Edit, Mode::Staging, Mode::Baru].map(|m| mode_teks(m).1);
        if self.ly.u.subjudul.is_empty() || semua.iter().any(|q| self.ly.u.subjudul == *q || self.ly.u.subjudul == t(q)) {
            self.ly.u.subjudul = t(s).into();
        }
        self.ly.bahan = None;
        self.ly.v = None;
    }

    /// kunci data: pit, project, lapisan yang tampil
    fn ly_data(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.pf.hasil.as_ref().map(|p| Arc::as_ptr(p) as usize).hash(&mut h);
        self.pit.as_ref().map(|p| format!("{}{}{}{}", p["mode"], p["prm"], p["base"], p["stg"])).hash(&mut h);
        for l in &self.lapisan {
            (&l.nama, l.tampil, l.garis.len()).hash(&mut h);
        }
        h.finish()
    }

    /// susun ulang lembar bila ada yang berubah
    fn ly_susun(&mut self) {
        let kd = self.ly_data();
        if self.ly.bahan.as_ref().is_none_or(|b| b.0 != kd) {
            let b = ly::Bahan::baru(&self.susun_pit(), self.pf.hasil.clone(), self.ly_mode());
            self.ly.v = self.ly.v.or_else(|| b.pas(self.ly.u.kertas));
            self.ly.bahan = Some((kd, b));
            self.ly.kunci.clear();
        }
        self.ly.u.kontur = self.ly.kontur.trim().replace(',', ".").parse().unwrap_or(0.0);
        let (_, d) = pit_ui::tanggal();
        let bln = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];
        let m: usize = d[4..6].parse().unwrap_or(1);
        self.ly.u.tanggal = format!("{} {} {}", &d[6..8], t(bln[m.clamp(1, 12) - 1]), &d[..4]);
        let rb = self.rb.hasil.as_ref().filter(|_| self.rb.on);
        let ct = self.ct.hasil.as_ref().filter(|_| self.ct.on);
        let kunci = format!(
            "{kd} {} {:?} {:?} {} {:?} {:?} {:?}",
            self.or_kunci(),
            self.ly.u,
            self.ly.v,
            i18n::bahasa(),
            self.wr.ke_project(),
            rb.map(|r| (r.lo, r.hi, r.nx, r.kelas.len(), r.x0, self.rb.op, r.kelas.iter().map(|c| c.rgb).collect::<Vec<_>>())),
            ct.map(|r| (r.area, r.nx, self.ct.op, self.ct.lab, self.ct.pg.as_ref().map(|g| (g.v.len(), g.v.iter().map(|p| p[0] + p[1]).sum::<f64>())), r.c.iter().map(|c| c.nm.as_str()).collect::<String>()))
        );
        if kunci == self.ly.kunci {
            return;
        }
        let warna = |k: &str| self.wr.string(k);
        let leg = rb.map(|r| lapis::LegRainbow { r, step: self.rb.o.step, nama: [&self.rb.nm.0, &self.rb.nm.1] });
        let lg = |o: &mut Vec<Op>, a: &ly::Alat, x: f64, y: f64, f: f64, w: f64| lapis::legenda(o, a, leg.as_ref(), ct, x, y, f, w);
        let latar = self.ly.v.map(|v| self.or_latar(&Peta::baru(self.ly.u.kertas, v))).unwrap_or_default();
        let a = ly::Alat { warna: &warna, lebar: &cetak::lebar, tr: &t, latar: &latar, legenda: Some(&lg) };
        let mut o = ly::gambar(&self.ly.bahan.as_ref().expect("bahan").1, &self.ly.u, self.ly.v, &a);
        if let Some(v) = self.ly.v {
            let (p, f) = (Peta::baru(self.ly.u.kertas, v), self.ly.u.kertas.ukuran()[0] / 1754.0);
            if let Some(r) = rb {
                lapis::rainbow_peta(&mut o, &p, f, r, lapis::gambar_rainbow(r, self.rb.o.step), self.rb.op as f64);
            }
            if let Some(r) = ct {
                lapis::catchment_peta(&mut o, &a, &p, f, r, lapis::gambar_catchment(r), self.ct.op as f64, self.ct.pg.as_ref(), self.ct.lab);
            }
        }
        self.ly.op = o;
        self.ly.kunci = kunci;
        self.ly.tex = None;
    }

    fn ly_simpan(&mut self, pdf: bool, ke: Option<std::path::PathBuf>) {
        let ext = if pdf { "pdf" } else { "png" };
        let nm = format!("{}_layout_{}.{ext}", ps_core::ekspor_pit::pj_name(self.pit.as_ref().and_then(|p| p["name"].as_str()).unwrap_or_default(), self.staging()), pit_ui::tanggal().1);
        let Some(path) = ke.or_else(|| rfd::FileDialog::new().add_filter(ext.to_uppercase(), &[ext]).set_file_name(&nm).save_file()) else { return };
        let uk = self.ly.u.kertas.ukuran();
        // PNG dua kali ukuran layar = 300 dpi
        let isi = if pdf {
            Ok(cetak::pdf(&self.ly.op, uk))
        } else {
            cetak::raster(&self.ly.op, uk[0], uk[1], 2.0).ok_or_else(|| "raster".to_string()).and_then(|(w, h, b)| cetak::png(w, h, &b, w as f64 / uk[2] * 25.4))
        };
        self.pesan = match isi.and_then(|b| std::fs::write(&path, b).map_err(|e| e.to_string())) {
            Ok(()) => tr!("Disimpan: {}", path.display()),
            Err(e) => tr!("⚠ Gagal menyimpan: {}", e),
        };
    }

    pub(super) fn jendela_layout(&mut self, ctx: &egui::Context) {
        if !self.ly.buka {
            return;
        }
        self.ly_susun();
        let (mut buka, mut pas, mut png, mut pdf) = (true, false, false, false);
        let layar = ctx.content_rect();
        egui::Window::new(t("Layout peta"))
            .id(egui::Id::new("lyw"))
            .open(&mut buka)
            .default_pos([layar.left() + 220.0, layar.top() + 60.0])
            .default_size([(layar.width() - 300.0).clamp(560.0, 1100.0), (layar.height() - 130.0).clamp(420.0, 900.0)])
            .show(ctx, |ui| {
                let l = &mut self.ly;
                ui.horizontal(|ui| {
                    pas = ui.button(t("Pas")).on_hover_text(t("Seluruh desain masuk lembar pada skala bulat")).clicked();
                    png = ui.button("↓ PNG").on_hover_text("300 dpi").clicked();
                    pdf = ui.button("↓ PDF").on_hover_text(t("PDF vektor, tajam pada pembesaran berapa pun")).clicked();
                    ui.label(RichText::new(t("gulir = zoom · seret = geser")).color(redup()));
                });
                ui.separator();
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(168.0);
                        let k0 = l.u.kertas;
                        ui.label(RichText::new(t("Kertas")).color(redup()));
                        egui::ComboBox::from_id_salt("lyp").width(160.0).selected_text(t(Kertas::SEMUA.iter().find(|q| q.0 == k0).map_or("", |q| q.1))).show_ui(ui, |ui| {
                            for (k, nm) in Kertas::SEMUA {
                                ui.selectable_value(&mut l.u.kertas, k, t(nm));
                            }
                        });
                        pas |= l.u.kertas != k0;
                        for (nm, v) in [
                            ("Judul", &mut l.u.judul),
                            ("Subjudul", &mut l.u.subjudul),
                            ("Dibuat oleh", &mut l.u.dibuat),
                            ("Diperiksa", &mut l.u.diperiksa),
                            ("Disetujui", &mut l.u.disetujui),
                            ("Perusahaan / proyek", &mut l.u.perusahaan),
                            ("No. gambar", &mut l.u.nomor),
                            ("Kontur topo (m)", &mut l.kontur),
                        ] {
                            ui.label(RichText::new(t(nm)).color(redup()));
                            ui.add(egui::TextEdit::singleline(v).desired_width(152.0));
                        }
                        ui.label(RichText::new(t("Skala 1 : (kosong = pas)")).color(redup()));
                        if ui.add(egui::TextEdit::singleline(&mut l.skala).desired_width(152.0)).changed() {
                            match l.skala.trim().parse::<f64>() {
                                Ok(s) if s > 0.0 => {
                                    if let Some(v) = &mut l.v {
                                        v.s = s.max(10.0);
                                    }
                                }
                                _ => pas |= l.skala.trim().is_empty(),
                            }
                        }
                        ui.checkbox(&mut l.u.label_rl, t("Label RL"));
                    });
                    let [w, h, ..] = l.u.kertas.ukuran();
                    let ada = ui.available_size().max(Vec2::splat(120.0));
                    let k = (ada.x / w as f32).min(ada.y / h as f32);
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(w as f32 * k, h as f32 * k), egui::Sense::click_and_drag());
                    // tekstur seukuran layar, jadi huruf kecil tetap terbaca
                    let skala = (k * ui.ctx().pixels_per_point()) as f64;
                    let ukuran = [(w * skala).round() as usize, (h * skala).round() as usize];
                    if l.tex.as_ref().is_none_or(|x| x.size() != ukuran)
                        && let Some((pw, ph, b)) = cetak::raster(&l.op, w, h, skala)
                    {
                        l.tex = Some(ui.ctx().load_texture("lycv", egui::ColorImage::from_rgba_unmultiplied([pw, ph], &b), Default::default()));
                    }
                    if let Some(x) = &l.tex {
                        ui.painter().image(x.id(), r, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)), Color32::WHITE);
                    }
                    ui.painter().rect_stroke(r, 0.0, Stroke::new(1.0, garis()), egui::StrokeKind::Outside);
                    if let Some(v) = l.v {
                        let p = Peta::baru(l.u.kertas, v);
                        let mut q = v;
                        let d = resp.drag_delta();
                        q.cx -= (d.x / k) as f64 / p.k;
                        q.cy += (d.y / k) as f64 / p.k;
                        let g = if resp.hovered() { ui.input(|i| i.smooth_scroll_delta().y) } else { 0.0 };
                        if g != 0.0 {
                            q.s = ((v.s * 1.2f64.powf(-g as f64 / 50.0)) / 10.0).round().max(5.0) * 10.0;
                            l.skala = format!("{:.0}", q.s);
                        }
                        l.v = Some(q);
                    }
                });
            });
        self.ly.buka = buka;
        if pas {
            self.ly.skala.clear();
            self.ly.v = self.ly.bahan.as_ref().and_then(|b| b.1.pas(self.ly.u.kertas));
        }
        if png || pdf {
            self.ly_simpan(pdf, None);
        }
        // kait uji: PITSTUDIO_LAYOUT=folder → setelah pit jadi, tulis layout.png & layout.pdf
        if !self.ly.uji
            && (self.pf.hasil.is_some() || !std::env::var("PITSTUDIO_BUAT").is_ok_and(|v| v == "1"))
            && let Ok(d) = std::env::var("PITSTUDIO_LAYOUT")
            && std::path::Path::new(&d).is_dir()
        {
            self.ly.uji = true;
            if let Some(k) = std::env::var("PITSTUDIO_LAYOUT_KERTAS").ok().and_then(|v| v.parse::<usize>().ok()) {
                self.ly.u.kertas = Kertas::SEMUA[k % 4].0;
            }
            if std::env::var("PITSTUDIO_RAINBOW").is_ok() {
                self.lapbm_permukaan();
                self.rb_hitung();
                self.rb_png(&std::path::Path::new(&d).join("rainbow.png"));
            }
            self.buka_layout();
            let t0 = std::time::Instant::now();
            self.ly_susun();
            let t1 = t0.elapsed().as_millis();
            for p in [false, true] {
                self.ly_simpan(p, Some(std::path::Path::new(&d).join(if p { "layout.pdf" } else { "layout.png" })));
                println!("layout: susun {t1} ms, {}", self.pesan);
            }
        }
    }
}
