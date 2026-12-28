//! Jendela Sayatan & Ukur (tahap 12b) — padanan a30 / a48 / a49 Pit Studio HTML 0.1.39: garis A→B (ketik koordinat atau klik
//! dua titik di 3D), geser sejajar, penampang topografi & desain (bagian desain di atas tanah = udara), blok model terpotong
//! (warna kelas kadar, pudar di luar galian) + ringkasan ore / waste, alat Ukur (klik dua titik di penampang), ekspor CSV.
//! Mesin: `ps_core::sayatan` (paritas HTML diuji di ps-core).

use super::*;
use ps_core::sayatan::{self as sy, BlokSayat, Permukaan, RingkasSayat, Sayatan};

#[derive(Default)]
pub struct SayUi {
    pub buka: bool,
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub off: f64,
    /// 0 = tidak memilih; 1 = menunggu klik A di 3D; 2 = menunggu klik B
    pub pilih: u8,
    /// titik di bawah klik kanan pada penampang: (jarak, RL)
    kk: Option<[f64; 2]>,
    /// minta PNG dari menu klik kanan
    minta_png: bool,
    minta_csv: bool,
    pub bm: bool,
    pub ukur: bool,
    /// titik ukur pada penampang: (jarak, RL)
    pub ms: Vec<[f64; 2]>,
    kunci: String,
    pub(super) hasil: Option<Sayatan>,
    pub blok: Vec<BlokSayat>,
    sum: Option<RingkasSayat>,
    warna_blok: Vec<Color32>,
    /// posisi kursor di penampang dalam koordinat dunia (E, N, RL) → penanda di 3D (a81 "Kursor 3D")
    kursor: Option<[f64; 3]>,
    /// zoom / geser penampang: [d0, d1, z0, z1] untuk garis sepanjang `.1`; None = pas
    lihat2: Option<([f64; 4], f64)>,
    /// garis A→B dan penanda kursor digambar di 3D (a81 "Bidang 3D")
    pub di_3d: bool,
    /// peta kunci di pojok penampang (a81)
    pub peta: bool,
    /// a81 "Lihat di 3D": kamera sebelum dipindah (Some = mode aktif) dan bidang potong lokal
    lihat: Option<Kamera>,
    /// sayatan dibuka oleh tab Section / Split (bukan dari Project Tree)
    dari_tab: bool,
    pub potong: [f32; 4],
    /// PNG: kotak gambar penampang terakhir dan permintaan tangkapan layar
    pub rect_png: Option<egui::Rect>,
    uji: bool,
    png: Option<std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<egui::ColorImage>>>>>,
}

const C_TOPO: Color32 = Color32::from_rgb(0x2f, 0x9e, 0x44);

/// perbesar bidang `v` = [d0, d1, z0, z1] sebesar `k` (< 1 = mendekat) dengan titik `f` (pecahan dari kiri-atas) tetap; dibatasi ½ m .. 20 × pas
fn zoom(v: [f64; 4], f: [f64; 2], k: f64, pas: [f64; 4]) -> [f64; 4] {
    let lebar = (v[1] - v[0]) * k;
    if lebar < 0.5 || lebar > 20.0 * (pas[1] - pas[0]) {
        return v;
    }
    let (d, z) = (v[0] + (v[1] - v[0]) * f[0], v[3] - (v[3] - v[2]) * f[1]);
    [d - (d - v[0]) * k, d + (v[1] - d) * k, z - (z - v[2]) * k, z + (v[3] - z) * k]
}

fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

impl App {
    /// Buka jendela sayatan; garis bawaan = barat–timur melalui tengah permukaan.
    pub(super) fn buka_sayatan(&mut self) {
        self.lapbm_permukaan();
        if self.say.a == self.say.b {
            self.say_preset(true);
        }
        self.say.bm = true;
        self.say.di_3d = true;
        self.say.peta = true;
        self.say.buka = true;
        self.say.kunci.clear();
    }

    fn say_luas(&self) -> Option<[f64; 4]> {
        let r = self.lap_bm.des.as_ref().or(self.lap_bm.topo.as_ref())?;
        let rs = &r.raster;
        Some([rs.x0, rs.y0, rs.x0 + rs.cell * (rs.nx as f64 - 1.0), rs.y0 + rs.cell * (rs.ny as f64 - 1.0)])
    }

    fn say_preset(&mut self, ew: bool) {
        let Some([x0, y0, x1, y1]) = self.say_luas() else { return };
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        if ew {
            self.say.a = [x0, cy];
            self.say.b = [x1, cy];
        } else {
            self.say.a = [cx, y1];
            self.say.b = [cx, y0];
        }
        self.say.off = 0.0;
        self.say.ms.clear();
    }

    /// Klik di 3D saat memilih A / B: `p` = titik dunia (E, N).
    pub(super) fn say_klik_3d(&mut self, p: [f64; 2]) {
        match self.say.pilih {
            1 => {
                self.say.a = p;
                self.say.pilih = 2;
                self.pesan = t("Sayatan: klik titik B di 3D.").into();
            }
            2 => {
                self.say.b = p;
                self.say.pilih = 0;
                self.say.off = 0.0;
                self.say.ms.clear();
                self.pesan = t("Sayatan: garis A→B dipasang.").into();
            }
            _ => {}
        }
    }

    fn say_hitung(&mut self) {
        let model = self.lapisan.iter().find_map(|l| l.bm.as_ref());
        let at = self.aturan_ui.as_ref();
        let kunci = format!(
            "{:?}{:?}{}|{}|{}|{}|{}|{:?}",
            self.say.a,
            self.say.b,
            self.say.off,
            self.lap_bm.kunci_pub(),
            self.say.bm,
            model.map_or(0, |m| m.n),
            at.map_or(String::new(), |a| format!("{}{:?}", a.attr, a.kelas.iter().map(|k| (k.lo, k.hi)).collect::<Vec<_>>())),
            self.pf.hasil.as_ref().map(|h| Arc::as_ptr(h))
        );
        if kunci == self.say.kunci {
            return;
        }
        self.say.kunci = kunci;
        self.say.hasil = None;
        self.say.blok.clear();
        self.say.sum = None;
        let Some(geo) = sy::say_geo(self.say.a, self.say.b, self.say.off) else { return };
        let topo = self.lap_bm.topo.as_ref();
        let des = self.lap_bm.des.as_ref();
        let zt = |e: f64, n: f64| topo.map_or(f64::NAN, |s| s.raster.z(e, n));
        let zd = |e: f64, n: f64| des.map_or(f64::NAN, |s| s.raster.z(e, n));
        // pit hasil *Buat pit* (bila ada) = desain aktif: permukaan pit + string untuk titik potong (seperti RES di HTML)
        let pit = self.pf.hasil.clone();
        let zp = |e: f64, n: f64| pit.as_ref().map_or(f64::NAN, |h| ps_core::tin_pit::grid_z(&h.surf.g, e, n));
        let mut surf = Vec::new();
        if let Some(s) = topo {
            surf.push(Permukaan { id: format!("tp:{}", s.nama), nm: s.nama.clone(), z: &zt, topo: true });
        }
        if pit.is_some() {
            surf.push(Permukaan { id: "res".into(), nm: t("Pit final (Desain baru)").into(), z: &zp, topo: false });
        }
        if let Some(s) = des {
            surf.push(Permukaan { id: if pit.is_some() { "fin".into() } else { "res".into() }, nm: s.nama.clone(), z: &zd, topo: false });
        }
        let ss: Vec<sy::StringSayat> = pit.as_ref().map_or(Vec::new(), |h| h.hasil.s.iter().map(|q| sy::StringSayat { t: &q.t, pts: &q.pts }).collect());
        let r = sy::say_profiles(&geo, &surf, &zt, &ss, &[]);
        if self.say.bm
            && let (Some(m), Some(a)) = (model, at)
            && let Some(g) = m.num.get(&a.attr)
        {
            let blk = sy::sy2_blocks(m, g, &geo);
            let tp = r.out.iter().find(|q| q.topo).map(|q| q.z.as_slice());
            let ds = r.out.iter().find(|q| !q.topo).map(|q| q.z.as_slice());
            let sga = a.sg.as_ref().and_then(|s| m.num.get(s)).map(|v| v.as_slice());
            let kelas = |v: f64| a.kelas_dari(v);
            self.say.sum = Some(sy::sy2_ringkas(&blk, geo.l, tp, ds, &kelas, sga, a.sgc));
            self.say.warna_blok = blk
                .iter()
                .map(|q| {
                    let k = a.kelas_dari(q.g);
                    if k < 0 { Color32::from_rgb(0xcf, 0xd4, 0xda) } else { hex(PLC[(k as usize + 1) % PLC.len()]) }
                })
                .collect();
            self.say.blok = blk;
        }
        self.say.hasil = Some(r);
    }

    fn say_csv(&mut self) {
        let Some(r) = &self.say.hasil else { return };
        let csv = sy::say_csv(r);
        let Some(path) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name("sayatan.csv").save_file() else { return };
        match std::fs::write(&path, csv.as_bytes()) {
            Ok(()) => self.pesan = tr!("Sayatan disimpan: {}", path.display()),
            Err(e) => self.pesan = tr!("⚠ Gagal menyimpan sayatan: {}", e),
        }
    }

    pub(super) fn jendela_sayatan(&mut self, ctx: &egui::Context) {
        if !self.say.buka {
            return;
        }
        self.lapbm_permukaan();
        self.say_hitung();
        let mut buka = true;
        let mut csv = false;
        let mut lihat = false;
        let mut preset: Option<bool> = None;
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(260.0, 160.0) } else { self.rect_3d.left_bottom() + Vec2::new(8.0, -430.0) };
        egui::Window::new(t("Sayatan"))
            .id(egui::Id::unique("sayatan"))
            .title_bar(false)
            .default_pos(pos)
            .default_size([900.0, 420.0])
            .resizable(true)
            .frame(Frame::window(&ctx.global_style()).inner_margin(0).fill(panel()))
            .show(ctx, |ui| {
                Frame::new().fill(navy()).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let judul = match &self.say.hasil {
                            Some(r) => tr!("Sayatan  A→B {} m · azimut {}°", angka(r.geo.l, 1), angka(r.geo.az, 1)),
                            None => t("Sayatan").to_string(),
                        };
                        ui.label(RichText::new(judul).color(menu_tx()).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                self.say_kontrol(ui, &mut csv, &mut lihat, &mut preset);
                self.say_gambar(ui);
            });
        self.say_pasca(ctx, buka, csv, lihat, preset);
    }

    /// Baris kontrol sayatan (A, B, geser, preset, CSV, PNG …) — dipakai jendela terapung dan tab Section / Split.
    pub(super) fn say_kontrol(&mut self, ui: &mut egui::Ui, csv: &mut bool, lihat: &mut bool, preset: &mut Option<bool>) {
        Frame::new().inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let s = &mut self.say;
                ui.label("A");
                ui.add(egui::DragValue::new(&mut s.a[0]).speed(1.0).prefix("E "));
                ui.add(egui::DragValue::new(&mut s.a[1]).speed(1.0).prefix("N "));
                ui.label("B");
                ui.add(egui::DragValue::new(&mut s.b[0]).speed(1.0).prefix("E "));
                ui.add(egui::DragValue::new(&mut s.b[1]).speed(1.0).prefix("N "));
                ui.label(t("Geser"));
                ui.add(egui::DragValue::new(&mut s.off).speed(1.0).suffix(" m"))
                    .on_hover_text(t("Geser garis sejajar ke kanan arah A→B (negatif = ke kiri)."));
                if ui.add(egui::Button::selectable(s.pilih > 0, t("Pilih A–B di 3D"))).clicked() {
                    s.pilih = if s.pilih > 0 { 0 } else { 1 };
                }
                if ui.button(t("Barat–Timur")).clicked() {
                    *preset = Some(true);
                }
                if ui.button(t("Utara–Selatan")).clicked() {
                    *preset = Some(false);
                }
                ui.checkbox(&mut s.bm, t("block model"));
                ui.checkbox(&mut s.di_3d, t("tampil di 3D")).on_hover_text(t("Garis A→B dan posisi kursor penampang ditandai di tampilan 3D."));
                ui.checkbox(&mut s.peta, t("peta kunci")).on_hover_text(t("Denah kecil di pojok penampang: garis A–B, arah utara."));
                if ui.add(egui::Button::selectable(s.ukur, t("Ukur"))).on_hover_text(t("Klik dua titik di penampang → jarak, beda RL, sudut lereng. Klik ketiga = mulai lagi.")).clicked() {
                    s.ukur = !s.ukur;
                    s.ms.clear();
                }
                if ui.button(t("CSV…")).clicked() || std::mem::take(&mut s.minta_csv) {
                    *csv = true;
                }
                if ui.button(t("PNG…")).clicked() || std::mem::take(&mut s.minta_png) {
                    let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
                    let s2 = slot.clone();
                    let c2 = ui.ctx().clone();
                    s.png = Some(slot);
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                        if let Ok(mut g) = s2.lock() {
                            *g = Some(img);
                        }
                        c2.request_repaint();
                    })));
                    ui.ctx().request_repaint();
                }
                if ui.add(egui::Button::selectable(s.lihat.is_some(), t("Lihat di 3D"))).on_hover_text(t("Kamera tegak lurus bidang sayatan, model di depan bidang dipotong; klik lagi = kembali.")).clicked() {
                    *lihat = true;
                }
            });
        });
    }

    /// Isi sayatan di tab tampilan (Section / Split): kontrol + penampang memenuhi area.
    pub(super) fn say_tab(&mut self, ui: &mut egui::Ui) {
        if !self.say.buka || self.say.a == self.say.b {
            self.say.dari_tab |= !self.say.buka;
            self.buka_sayatan();
        }
        self.lapbm_permukaan();
        self.say_hitung();
        let (mut csv, mut lihat, mut preset) = (false, false, None);
        self.say_kontrol(ui, &mut csv, &mut lihat, &mut preset);
        self.say_tinggi = Some(ui.available_height() - 8.0);
        self.say_gambar(ui);
        self.say_tinggi = None;
        let ctx = ui.ctx().clone();
        self.say_pasca(&ctx, true, csv, lihat, preset);
    }

    pub(super) fn say_tutup_tab(&mut self) {
        if std::mem::take(&mut self.say.dari_tab) {
            self.say.buka = false;
            self.say.pilih = 0;
            self.say_lihat_3d(false);
        }
    }

    fn say_pasca(&mut self, ctx: &egui::Context, buka: bool, csv: bool, mut lihat: bool, preset: Option<bool>) {
        if self.say.pilih == 1 && !self.pesan.starts_with(t("Sayatan")) {
            self.pesan = t("Sayatan: klik titik A di 3D.").into();
        }
        if let Some(ew) = preset {
            self.say_preset(ew);
        }
        if csv {
            self.say_csv();
        }
        // kait uji: PITSTUDIO_SAYATAN=2 → Lihat di 3D; PITSTUDIO_SAYATAN_PNG=berkas → simpan PNG penampang
        if !self.say.uji && self.say.hasil.is_some() && self.say.rect_png.is_some() && (self.pf.hasil.is_some() || !std::env::var("PITSTUDIO_BUAT").is_ok_and(|v| v == "1")) {
            self.say.uji = true;
            if std::env::var("PITSTUDIO_SAYATAN").is_ok_and(|v| v == "2") {
                lihat = true;
            }
            if std::env::var_os("PITSTUDIO_SAYATAN_PNG").is_some() {
                let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
                let s2 = slot.clone();
                let c2 = ctx.clone();
                self.say.png = Some(slot);
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                    if let Ok(mut g) = s2.lock() {
                        *g = Some(img);
                    }
                    c2.request_repaint();
                })));
                ctx.request_repaint();
            }
        }
        if lihat {
            self.say_lihat_3d(self.say.lihat.is_none());
        }
        self.say_png_terima(ctx);
        if !buka {
            self.say.buka = false;
            self.say.pilih = 0;
            self.say_lihat_3d(false);
        }
    }

    /// a81 `syxCut`: kamera tegak lurus bidang sayatan (A di kiri, B di kanan), bagian di depan bidang dipotong; `false` = kembali.
    fn say_lihat_3d(&mut self, on: bool) {
        if !on {
            if let Some(k) = self.say.lihat.take() {
                self.kam = k;
            }
            self.say.potong = [0.0; 4];
            return;
        }
        let Some(g) = self.say.hasil.as_ref().map(|r| (r.geo.a, r.geo.b, r.geo.l)) else { return };
        let (a, b, l) = g;
        let o = self.proyek.pusat();
        let (mut z0, mut z1) = (f64::MAX, f64::MIN);
        if let Some(r) = &self.say.hasil {
            for q in &r.out {
                for &z in &q.z {
                    if z.is_finite() {
                        z0 = z0.min(z);
                        z1 = z1.max(z);
                    }
                }
            }
        }
        if z0 > z1 {
            z0 = o[2];
            z1 = o[2] + 100.0;
        }
        let d = Vec3::new((b[0] - a[0]) as f32, (b[1] - a[1]) as f32, 0.0).normalize_or_zero();
        // arah pandang f = Z × d → kanan layar = d (A kiri, B kanan)
        let f = Vec3::new(-d.y, d.x, 0.0);
        let mid = Vec3::new(((a[0] + b[0]) / 2.0 - o[0]) as f32, ((a[1] + b[1]) / 2.0 - o[1]) as f32, ((z0 + z1) / 2.0 - o[2]) as f32);
        if self.say.lihat.is_none() {
            self.say.lihat = Some(Kamera { ..self.kam });
        }
        self.kam = Kamera { yaw: (-f.y).atan2(-f.x), pitch: 0.0, jarak: ((l.max(z1 - z0)) * 1.4) as f32 / (self.rect_3d.width() / self.rect_3d.height().max(1.0)).clamp(0.4, 1.0), target: mid };
        // pertahankan n·p + d ≥ 0, n = f: bagian di belakang bidang (dilihat dari kamera)
        self.say.potong = [f.x, f.y, f.z, -f.dot(mid) + 0.05];
    }

    /// Tangkapan layar (ViewportCommand::Screenshot) → potong kotak penampang → `sayatan.png`.
    fn say_png_terima(&mut self, ctx: &egui::Context) {
        let Some(slot) = &self.say.png else { return };
        let img = slot.lock().ok().and_then(|mut g| g.take());
        let Some(img) = img else {
            // tangkapan layar diambil saat frame berikutnya dilukis
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
            return;
        };
        self.say.png = None;
        let Some(r) = self.say.rect_png else { return };
        let ppp = ctx.pixels_per_point();
        let [w, h] = img.size();
        let x0 = ((r.left() * ppp).round().max(0.0) as usize).min(w);
        let y0 = ((r.top() * ppp).round().max(0.0) as usize).min(h);
        let x1 = ((r.right() * ppp).round() as usize).clamp(x0, w);
        let y1 = ((r.bottom() * ppp).round() as usize).clamp(y0, h);
        let (cw, ch) = (x1 - x0, y1 - y0);
        if cw == 0 || ch == 0 {
            return;
        }
        let mut buf = Vec::with_capacity(cw * ch * 4);
        for y in y0..y1 {
            for x in x0..x1 {
                buf.extend_from_slice(&img.pixels()[y * w + x].to_array());
            }
        }
        let path = match std::env::var_os("PITSTUDIO_SAYATAN_PNG") {
            Some(p) => std::path::PathBuf::from(p),
            None => match rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name("sayatan.png").save_file() {
                Some(p) => p,
                None => return,
            },
        };
        let tulis = || -> Result<(), String> {
            let f = std::fs::File::create(&path).map_err(|e| e.to_string())?;
            let mut en = png::Encoder::new(std::io::BufWriter::new(f), cw as u32, ch as u32);
            en.set_color(png::ColorType::Rgba);
            en.set_depth(png::BitDepth::Eight);
            let mut wr = en.write_header().map_err(|e| e.to_string())?;
            wr.write_image_data(&buf).map_err(|e| e.to_string())
        };
        self.pesan = match tulis() {
            Ok(()) => tr!("Disimpan: {}", path.display()),
            Err(e) => tr!("Gagal menyimpan PNG: {}", e),
        };
    }

    fn say_gambar(&mut self, ui: &mut egui::Ui) {
        let Some(r) = &self.say.hasil else {
            ui.label(RichText::new(t("Garis A→B terlalu pendek atau belum ada permukaan topografi / desain.")).color(redup()));
            return;
        };
        let tinggi = self.say_tinggi.unwrap_or_else(|| (ui.available_height() - 46.0).clamp(160.0, 340.0)).max(160.0);
        let (resp, p) = ui.allocate_painter(Vec2::new(ui.available_width(), tinggi), egui::Sense::click_and_drag());
        let rect = resp.rect;
        self.say.rect_png = Some(rect);
        p.rect_filled(rect, 0.0, if crate::tema::gelap() { Color32::from_rgb(0x16, 0x16, 0x16) } else { Color32::WHITE });
        let (ml, mr, mt, mb) = (58.0f32, 16.0f32, 10.0f32, 26.0f32);
        let pw = (rect.width() - ml - mr).max(10.0);
        let ph = (rect.height() - mt - mb).max(10.0);
        let (mut z0, mut z1) = (f64::MAX, f64::MIN);
        for q in &r.out {
            for &z in &q.z {
                if z.is_finite() {
                    z0 = z0.min(z);
                    z1 = z1.max(z);
                }
            }
        }
        if !(z1 > z0) {
            ui.label(RichText::new(t("Garis sayatan tidak memotong permukaan.")).color(redup()));
            return;
        }
        // skala sama (1:1) bila muat, selain itu dibesarkan vertikal
        let pad = (z1 - z0) * 0.08 + 1.0;
        let (z0, z1) = (z0 - pad, z1 + pad);
        let l = r.geo.l;
        // gulir = zoom di kursor · seret = geser · klik ganda = pas (a30)
        let pas = [0.0, l, z0, z1];
        let mut v = self.say.lihat2.filter(|v| v.1 == l).map_or(pas, |v| v.0);
        if let Some(h) = resp.hover_pos().filter(|h| rect.contains(*h)) {
            let g = ui.input(|i| i.smooth_scroll_delta.y);
            if g != 0.0 {
                v = zoom(v, [((h.x - rect.left() - ml) / pw) as f64, ((h.y - rect.top() - mt) / ph) as f64], (-g as f64 / 250.0).exp().clamp(0.5, 2.0), pas);
                ui.input_mut(|i| i.smooth_scroll_delta.y = 0.0);
            }
        }
        if resp.dragged_by(egui::PointerButton::Primary) || resp.dragged_by(egui::PointerButton::Middle) {
            let q = resp.drag_delta();
            let (dx, dz) = ((q.x / pw) as f64 * (v[1] - v[0]), (q.y / ph) as f64 * (v[3] - v[2]));
            v = [v[0] - dx, v[1] - dx, v[2] + dz, v[3] + dz];
        }
        if resp.double_clicked() && !self.say.ukur {
            v = pas;
        }
        self.say.lihat2 = (v != pas).then_some((v, l));
        let (d0, d1, z0, z1) = (v[0], v[1], v[2], v[3]);
        let x = |d: f64| rect.left() + ml + ((d - d0) / (d1 - d0)) as f32 * pw;
        let y = |z: f64| rect.top() + mt + ((z1 - z) / (z1 - z0)) as f32 * ph;
        // grid & sumbu
        let langkah = |span: f64, n: f64| {
            let r0 = span / n;
            let pp = 10f64.powf(r0.log10().floor());
            let m = r0 / pp;
            (if m < 1.5 { 1.0 } else if m < 3.0 { 2.0 } else if m < 7.0 { 5.0 } else { 10.0 }) * pp
        };
        let gz = langkah(z1 - z0, 6.0);
        let tipis = Stroke::new(1.0, if crate::tema::gelap() { Color32::from_rgb(0x2E, 0x2E, 0x2E) } else { Color32::from_rgb(0xED, 0xEB, 0xE6) });
        let teks = egui::FontId::proportional(10.5);
        let mut zz = (z0 / gz).ceil() * gz;
        while zz <= z1 {
            p.line_segment([egui::pos2(rect.left() + ml, y(zz)), egui::pos2(rect.left() + ml + pw, y(zz))], tipis);
            p.text(egui::pos2(rect.left() + ml - 4.0, y(zz)), egui::Align2::RIGHT_CENTER, angka(zz, 0), teks.clone(), redup());
            zz += gz;
        }
        let gd = langkah(d1 - d0, 8.0);
        let mut dd = (d0 / gd).ceil() * gd;
        while dd <= d1 + 1e-9 {
            p.line_segment([egui::pos2(x(dd), y(z1)), egui::pos2(x(dd), y(z0))], tipis);
            p.text(egui::pos2(x(dd), rect.bottom() - mb + 4.0), egui::Align2::CENTER_TOP, angka(dd, 0), teks.clone(), redup());
            dd += gd;
        }
        // isi penampang tidak keluar dari bidang gambar saat diperbesar
        let luar = p.clone();
        let p = p.with_clip_rect(egui::Rect::from_min_size(rect.min + Vec2::new(ml, mt), Vec2::new(pw, ph)).intersect(p.clip_rect()));
        p.text(egui::pos2(x(0.0), rect.top() + mt), egui::Align2::LEFT_TOP, "A", egui::FontId::proportional(13.0), tx());
        p.text(egui::pos2(x(l), rect.top() + mt), egui::Align2::RIGHT_TOP, "B", egui::FontId::proportional(13.0), tx());
        // blok model
        let tp = r.out.iter().find(|q| q.topo).map(|q| q.z.as_slice());
        let ds = r.out.iter().find(|q| !q.topo).map(|q| q.z.as_slice());
        let mut blok_hover: Option<&BlokSayat> = None;
        let hv = resp.hover_pos();
        for (q, c) in self.say.blok.iter().zip(&self.say.warna_blok) {
            let dm = (q.d0 + q.d1) / 2.0;
            let zc = (q.z0 + q.z1) / 2.0;
            let zt = sy::z_at(tp, dm, l);
            if zt.is_finite() && zc > zt {
                continue;
            }
            if q.z1 < z0 || q.z0 > z1 {
                continue;
            }
            let zd = if ds.is_some() { sy::z_at(ds, dm, l) } else { f64::NAN };
            let ins = zd.is_finite() && zt.is_finite() && zd < zt - 0.05 && zc >= zd;
            let a = if ins { 235 } else if ds.is_some() { 70 } else { 205 };
            let rr = egui::Rect::from_min_max(egui::pos2(x(q.d0), y(q.z1)), egui::pos2(x(q.d1), y(q.z0)));
            p.rect_filled(rr, 0.0, Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a));
            if rr.width() > 5.0 && rr.height() > 5.0 {
                p.rect_stroke(rr, 0.0, Stroke::new(0.6, Color32::from_white_alpha(if ins { 140 } else { 60 })), egui::StrokeKind::Inside);
            }
            if hv.is_some_and(|h| rr.contains(h)) {
                blok_hover = Some(q);
            }
        }
        // profil
        for q in &r.out {
            let c = self.wr.warna_say(&q.id);
            let w = if q.topo { 2.0 } else { 2.2 };
            let mut seg: Vec<egui::Pos2> = Vec::new();
            for (i, &z) in q.z.iter().enumerate() {
                if z.is_finite() {
                    seg.push(egui::pos2(x(r.d[i]), y(z)));
                } else if !seg.is_empty() {
                    p.add(egui::Shape::line(std::mem::take(&mut seg), Stroke::new(w, c)));
                }
            }
            if seg.len() > 1 {
                p.add(egui::Shape::line(seg, Stroke::new(w, c)));
            }
        }
        // titik potong string desain (crest / toe / road / floor)
        for q in &r.x {
            if q.z < z0 || q.z > z1 {
                continue;
            }
            let pt = egui::pos2(x(q.d), y(q.z));
            let c = match q.t.as_str() {
                "crest" => Color32::from_rgb(0xc9, 0x2a, 0x2a),
                "toe" => Color32::from_rgb(0x19, 0x71, 0xc2),
                "road" => Color32::from_rgb(0x86, 0x8e, 0x96),
                _ => Color32::from_rgb(0x2f, 0x9e, 0x44),
            };
            p.circle_filled(pt, 2.8, c);
        }
        // ukur
        let inv = |pt: egui::Pos2| -> [f64; 2] {
            let d = d0 + ((pt.x - rect.left() - ml) / pw) as f64 * (d1 - d0);
            let z = z1 - ((pt.y - rect.top() - mt) / ph) as f64 * (z1 - z0);
            [d.clamp(0.0, l), z]
        };
        if self.say.ukur
            && resp.clicked()
            && let Some(pt) = resp.interact_pointer_pos()
        {
            if self.say.ms.len() >= 2 {
                self.say.ms.clear();
            }
            self.say.ms.push(inv(pt));
        }
        if resp.secondary_clicked() {
            self.say.kk = resp.interact_pointer_pos().map(inv);
        }
        let ke3 = |q: [f64; 2]| [r.geo.a[0] + r.geo.ux * q[0], r.geo.a[1] + r.geo.uy * q[0], q[1]];
        for q in &self.say.ms {
            p.circle_filled(egui::pos2(x(q[0]), y(q[1])), 3.5, pri());
        }
        self.say.kursor = None;
        let mut info = String::new();
        if self.say.ms.len() == 2 {
            let (a, b) = (self.say.ms[0], self.say.ms[1]);
            p.line_segment([egui::pos2(x(a[0]), y(a[1])), egui::pos2(x(b[0]), y(b[1]))], Stroke::new(1.6, pri()));
            info = sy::uk_text(ke3(a), ke3(b)).teks;
        } else if let Some(h) = hv.filter(|h| rect.contains(*h)) {
            let q = inv(h);
            let mut s = tr!("jarak {} m", angka(q[0], 1));
            for o in &r.out {
                let z = sy::z_at(Some(&o.z), q[0], l);
                if z.is_finite() {
                    s += &format!(" · {} {}", o.nm, angka(z, 1));
                }
            }
            if let (Some(t0), Some(d0)) = (tp, ds) {
                let (a, b) = (sy::z_at(Some(t0), q[0], l), sy::z_at(Some(d0), q[0], l));
                if a.is_finite() && b.is_finite() && b < a - 0.05 {
                    s += &tr!(" · tebal galian {} m", angka(a - b, 1));
                }
            }
            if let Some(bq) = blok_hover {
                s += &tr!(" · blok kadar {}", if bq.g.is_finite() { angka(bq.g, 2) } else { "—".into() });
            }
            info = s;
            let zk = r.out.iter().find(|o| o.topo).map_or(q[1], |o| {
                let z = sy::z_at(Some(&o.z), q[0], l);
                if z.is_finite() { z } else { q[1] }
            });
            self.say.kursor = Some([r.geo.a[0] + r.geo.ux * q[0], r.geo.a[1] + r.geo.uy * q[0], zk]);
            ui.ctx().request_repaint();
            p.line_segment([egui::pos2(h.x, y(z1)), egui::pos2(h.x, y(z0))], Stroke::new(1.0, if crate::tema::gelap() { Color32::from_white_alpha(70) } else { Color32::from_black_alpha(60) }));
        }
        if self.say.peta {
            self.say_peta_kunci(&luar, rect, r);
        }
        let kk = self.say.kk.map(|q| (ke3(q), q[0]));
        Frame::new().inner_margin(Margin::symmetric(10, 4)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let leg: Vec<(Color32, String, String)> = r
                    .out
                    .iter()
                    .map(|q| (self.wr.warna_say(&q.id), q.nm.clone(), q.id.clone()))
                    .collect();
                for (c, nm, id) in leg {
                    let (r, p) = ui.allocate_painter(Vec2::new(18.0, 10.0), egui::Sense::click());
                    p.line_segment([r.rect.left_center(), r.rect.right_center()], Stroke::new(2.5, c));
                    if r.on_hover_text(t("Klik untuk mengganti warna")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.wr.buka("Warna garis sayatan", vec![format!("say:{id}")]);
                    }
                    ui.small(nm);
                }
                if let Some(s) = self.say.sum.filter(|s| s.oa > 0.0 || s.wa > 0.0) {
                    ui.separator();
                    ui.small(tr!(
                        "Pada sayatan (galian): ore {} m² @ {} · waste {} m² · luas ore × SG {}",
                        angka(s.oa, 0),
                        angka(s.g, 2),
                        angka(s.wa, 0),
                        angka(s.ot, 0)
                    ));
                }
            });
            if self.say.lihat2.is_some() && ui.small_button(t("Paskan")).on_hover_text(t("Gulir = zoom · seret = geser · klik ganda = pas.")).clicked() {
                self.say.lihat2 = None;
            }
            if !info.is_empty() {
                ui.small(RichText::new(info).color(tx()));
            }
        });
        // a90 kkSay: menu klik kanan di penampang
        if let Some((q, d)) = kk {
            resp.context_menu(|ui| self.kk_menu_sayatan(ui, q, d));
        }
    }

    fn kk_menu_sayatan(&mut self, ui: &mut egui::Ui, q: [f64; 3], d: f64) {
        ui.label(tebal(format!("E {}  N {}  RL {}  ·  {}", angka(q[0], 2), angka(q[1], 2), angka(q[2], 2), tr!("jarak {} m", angka(d, 1)))));
        if ui.button(t("Salin koordinat")).clicked() {
            self.kk_salin(ui.ctx(), q);
            ui.close();
        }
        if ui.button(t("Tandai posisi ini di 3D")).clicked() {
            self.kk.tanda = Some(q);
            self.pesan = tr!("Posisi sayatan ditandai di 3D: E {} · N {} · RL {}", angka(q[0], 1), angka(q[1], 1), angka(q[2], 1));
            ui.close();
        }
        if ui.button(t("Pusatkan 3D di posisi ini")).clicked() {
            self.kk_pusat(q);
            ui.close();
        }
        if ui.add_enabled(self.kk.tanda.is_some(), egui::Button::new(t("Hapus tanda di 3D"))).clicked() {
            self.kk.tanda = None;
            ui.close();
        }
        ui.separator();
        if ui.selectable_label(self.say.ukur, t("Ukur di sayatan")).clicked() {
            self.say.ukur = !self.say.ukur;
            self.say.ms.clear();
            ui.close();
        }
        if ui.button(t("Balik arah A ↔ B")).clicked() {
            std::mem::swap(&mut self.say.a, &mut self.say.b);
            self.say.off = -self.say.off;
            self.say.ms.clear();
            ui.close();
        }
        ui.separator();
        if ui.button(t("Simpan PNG")).clicked() {
            self.say.minta_png = true;
            ui.close();
        }
        if ui.button(t("Unduh CSV")).clicked() {
            self.say.minta_csv = true;
            ui.close();
        }
    }

    /// Peta kunci (a81): denah luas permukaan, garis A–B, panah utara, di pojok kanan atas penampang.
    fn say_peta_kunci(&self, p: &egui::Painter, rect: egui::Rect, r: &Sayatan) {
        let Some([x0, y0, x1, y1]) = self.say_luas() else { return };
        let (w, h) = (x1 - x0, y1 - y0);
        if !(w > 0.0 && h > 0.0) {
            return;
        }
        let s = 110.0 / w.max(h) as f32;
        let kotak = egui::Rect::from_min_size(egui::pos2(rect.right() - 16.0 - w as f32 * s - 8.0, rect.top() + 30.0), Vec2::new(w as f32 * s + 8.0, h as f32 * s + 8.0));
        p.rect_filled(kotak, 3.0, if crate::tema::gelap() { Color32::from_black_alpha(220) } else { Color32::from_white_alpha(235) });
        p.rect_stroke(kotak, 3.0, Stroke::new(1.0, garis()), egui::StrokeKind::Inside);
        let ke = |e: f64, n: f64| egui::pos2(kotak.left() + 4.0 + ((e - x0) as f32) * s, kotak.bottom() - 4.0 - ((n - y0) as f32) * s);
        p.rect_stroke(egui::Rect::from_two_pos(ke(x0, y0), ke(x1, y1)), 0.0, Stroke::new(1.0, C_TOPO.gamma_multiply(0.6)), egui::StrokeKind::Inside);
        let (a, b) = (ke(r.geo.a[0], r.geo.a[1]), ke(r.geo.b[0], r.geo.b[1]));
        p.line_segment([a, b], Stroke::new(2.0, pri()));
        let f = egui::FontId::proportional(10.0);
        p.text(a, egui::Align2::RIGHT_BOTTOM, "A", f.clone(), tx());
        p.text(b, egui::Align2::LEFT_BOTTOM, "B", f.clone(), tx());
        if let Some(k) = self.say.kursor {
            p.circle_filled(ke(k[0], k[1]), 3.0, BURUK);
        }
        let u = egui::pos2(kotak.left() + 10.0, kotak.top() + 6.0);
        p.arrow(u + Vec2::new(0.0, 14.0), Vec2::new(0.0, -12.0), Stroke::new(1.2, tx()));
        p.text(u + Vec2::new(6.0, 0.0), egui::Align2::LEFT_TOP, t("U"), f, tx());
    }

    /// Garis A→B (dengan tiang di ujung) dan penanda kursor penampang, digambar di atas 3D (a81).
    pub(super) fn say_overlay_3d(&self, ui: &egui::Ui, rect: egui::Rect, vp: Mat4) {
        // garis karet A → kursor selagi titik B dipilih
        if self.say.pilih == 2
            && let Some(m) = ui.input(|i| i.pointer.hover_pos()).filter(|m| rect.contains(*m))
        {
            let o = self.proyek.pusat();
            let z = self.lap_bm.topo.as_ref().map_or(o[2], |s| s.raster.z(self.say.a[0], self.say.a[1]));
            let c = vp * Vec4::new((self.say.a[0] - o[0]) as f32, (self.say.a[1] - o[1]) as f32, (if z.is_finite() { z } else { o[2] } - o[2]) as f32, 1.0);
            if c.w > 1e-6 {
                let a = egui::pos2(rect.left() + (c.x / c.w + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - c.y / c.w) / 2.0 * rect.height());
                let p = ui.painter().with_clip_rect(rect);
                p.line_segment([a, m], Stroke::new(2.5, pri()));
                p.circle_filled(a, 4.0, pri());
                p.text(a - Vec2::new(0.0, 8.0), egui::Align2::CENTER_BOTTOM, "A", egui::FontId::proportional(13.0), tx());
            }
            return;
        }
        if !self.say.buka || !self.say.di_3d {
            return;
        }
        let Some(r) = &self.say.hasil else { return };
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
        let topo = r.out.iter().find(|q| q.topo);
        let zz: Vec<f64> = r.out.iter().flat_map(|q| q.z.iter().copied()).filter(|z| z.is_finite()).collect();
        let (zmin, zmax) = zz.iter().fold((f64::MAX, f64::MIN), |(a, b), &z| (a.min(z), b.max(z)));
        if zmin > zmax {
            return;
        }
        // garis di permukaan topografi (bila ada), selain itu di RL tertinggi
        let n = r.d.len();
        let mut pts = Vec::new();
        for i in (0..n).step_by((n / 200).max(1)) {
            let z = topo.map_or(zmax, |q| if q.z[i].is_finite() { q.z[i] } else { zmax });
            if let Some(pt) = ke(r.geo.a[0] + r.geo.ux * r.d[i], r.geo.a[1] + r.geo.uy * r.d[i], z) {
                pts.push(pt);
            }
        }
        if pts.len() > 1 {
            p.add(egui::Shape::line(pts, Stroke::new(2.5, pri())));
        }
        let f = egui::FontId::proportional(13.0);
        for (lab, e, nn) in [("A", r.geo.a[0], r.geo.a[1]), ("B", r.geo.b[0], r.geo.b[1])] {
            if let (Some(lo), Some(hi)) = (ke(e, nn, zmin), ke(e, nn, zmax + 10.0)) {
                p.line_segment([lo, hi], Stroke::new(1.5, pri()));
                p.text(hi, egui::Align2::CENTER_BOTTOM, lab, f.clone(), tx());
            }
        }
        if let Some(k) = self.say.kursor
            && let Some(pt) = ke(k[0], k[1], k[2])
        {
            p.circle_filled(pt, 5.0, BURUK);
            p.circle_stroke(pt, 5.0, Stroke::new(1.5, Color32::WHITE));
        }
    }
}

#[cfg(test)]
mod uji_zoom {
    use super::zoom;
    #[test]
    fn titik_kursor_tetap() {
        let pas = [0.0, 100.0, 200.0, 300.0];
        let v = zoom(pas, [0.25, 0.4], 0.5, pas);
        assert_eq!(v, [12.5, 62.5, 230.0, 280.0]); // d = 25 dan RL 260 tetap di 25 % / 40 %
        let mut u = pas;
        for _ in 0..50 {
            u = zoom(u, [0.5, 0.5], 0.5, pas);
        }
        assert!(u[1] - u[0] >= 0.5);
    }
}
