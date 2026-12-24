//! Jendela "Georeferensi gambar" (HTML `#grw`, Permukaan → Georeferensi gambar (geofisika)): titik kontrol di gambar,
//! E / N (atau jarak / RL untuk penampang vertikal), transformasi afin, kotak potong, putih → transparan,
//! hasil ke Ortofoto (peta) atau penampang tegak di 3D (`geov`), world file.
use crate::{App, Kunci, Pilihan};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use image::RgbaImage;
use oreworks::georef::{self as gr, GeoV, Tk};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
pub enum Pick {
    /// ambil E / N titik kontrol ke-i dari 3D
    Titik(usize),
    /// ujung garis penampang (0 = awal, 1 = akhir)
    Garis(u8),
}

enum Seret {
    Geser { awal: Pos2, ox: f32, oy: f32 },
    Potong,
    Titik { i: Option<usize>, awal: Pos2, gerak: bool },
}

pub struct StateGeoref {
    pub buka: bool,
    img: Option<Arc<RgbaImage>>,
    tex: Option<egui::TextureHandle>,
    nm: String,
    ext: String,
    p: Vec<Tk>,
    /// skala, ox, oy (titik layar = ox + kolom·s)
    v: Option<(f32, f32, f32)>,
    pub pick: Option<Pick>,
    vert: bool,
    line: [String; 4],
    crop: Option<[f64; 4]>,
    cdr: Option<[f64; 4]>,
    cm: bool,
    putih: bool,
    thr: u8,
    op: f32,
    st: (String, bool),
    seret: Option<Seret>,
    fokus: Option<usize>,
    /// versi daftar `geov` (disimpan utuh saat berbeda dengan yang tersimpan)
    pub versi: u64,
}

impl Default for StateGeoref {
    fn default() -> Self {
        StateGeoref {
            buka: false,
            img: None,
            tex: None,
            nm: String::new(),
            ext: String::new(),
            p: Vec::new(),
            v: None,
            pick: None,
            vert: false,
            line: Default::default(),
            crop: None,
            cdr: None,
            cm: false,
            putih: false,
            thr: 242,
            op: 0.85,
            st: (String::new(), false),
            seret: None,
            fokus: None,
            versi: 0,
        }
    }
}

impl StateGeoref {
    fn fit(&self) -> Option<Result<gr::Fit, String>> {
        let p: Vec<(f64, f64, f64, f64)> = self.p.iter().map(|q| (q.c, q.r, gr::num(&q.x), gr::num(&q.y))).filter(|q| q.2.is_finite() && q.3.is_finite()).collect();
        gr::fit(&p)
    }
    fn garis(&self) -> Option<[f64; 4]> {
        let v = self.line.clone().map(|s| gr::num(&s));
        (v.iter().all(|x| x.is_finite()) && (v[2] - v[0]).hypot(v[3] - v[1]) > 1.0).then_some(v)
    }
    fn crop_info(&self) -> String {
        match self.crop {
            Some(c) => format!("{}×{} px dipakai", (c[2] - c[0]).round(), (c[3] - c[1]).round()),
            None => "seluruh gambar dipakai".into(),
        }
    }
}

fn dasar(p: &std::path::Path) -> (String, String) {
    let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = p.extension().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_else(|| "png".into());
    let st = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let _ = nm;
    (st, ext)
}

impl App {
    /// `grf.onchange`: muat gambar; nama berkas geofisika menyalakan "putih jadi transparan" / mode penampang.
    pub(crate) fn gr_muat(&mut self, ctx: &egui::Context, path: &std::path::Path) {
        let g = &mut self.georef;
        match oreworks::orto::baca_gambar(path) {
            Err(e) => g.st = (e.to_string(), true),
            Ok(im) => {
                let (nm, ext) = dasar(path);
                let fname = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                // tekstur tampilan ≤ 4.096 px (koordinat tetap piksel asli)
                let k = (4096.0 / im.width().max(im.height()) as f64).min(1.0);
                let tampil = if k < 1.0 {
                    image::imageops::resize(&im, ((im.width() as f64 * k) as u32).max(1), ((im.height() as f64 * k) as u32).max(1), image::imageops::FilterType::Triangle)
                } else {
                    im.clone()
                };
                let ci = egui::ColorImage::from_rgba_unmultiplied([tampil.width() as usize, tampil.height() as usize], tampil.as_raw());
                g.tex = Some(ctx.load_texture("georef", ci, egui::TextureOptions::LINEAR));
                g.img = Some(Arc::new(im));
                g.nm = nm;
                g.ext = ext;
                g.p.clear();
                g.v = None;
                g.crop = None;
                g.cm = false;
                g.st = (String::new(), false);
                static GF: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)rtp|mag|res|ip|csamt|geofis|resistiv|chargeab").unwrap());
                static VT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)resist|ip_|pseudo|section|penampang|csamt|\bert\b").unwrap());
                if GF.is_match(&fname) {
                    g.putih = true;
                }
                if VT.is_match(&fname) {
                    g.vert = true;
                }
            }
        }
    }

    fn gr_pilih(&mut self, ctx: &egui::Context) {
        if let Ok(p) = std::env::var("OW_UJI_GEOREF") {
            self.gr_muat(ctx, std::path::Path::new(&p));
            return;
        }
        if let Some(f) = rfd::FileDialog::new().set_title("Pilih gambar (PNG / JPG)").add_filter("Gambar", &["png", "jpg", "jpeg", "webp", "bmp", "gif"]).pick_file() {
            self.gr_muat(ctx, &f);
        }
    }

    /// `pick3`: permukaan / objek di bawah kursor, atau bidang datar setinggi pusat pandangan
    pub(crate) fn gr_titik(&self, pos: Pos2, rect: Rect, jangkau: f32) -> Option<[f64; 3]> {
        if let Some(w) = self.titik_drape(pos, rect, jangkau) {
            return Some(w);
        }
        let o = self.proj.as_ref()?.origin;
        let inv = self.kam.view_proj(rect.width() / rect.height(), jangkau).inverse();
        let x = (pos.x - rect.left()) / rect.width() * 2.0 - 1.0;
        let y = 1.0 - (pos.y - rect.top()) / rect.height() * 2.0;
        let a = inv * glam::Vec4::new(x, y, 0.0, 1.0);
        let b = inv * glam::Vec4::new(x, y, 1.0, 1.0);
        let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
        let zt = self.kam.target.z;
        if (b.z - a.z).abs() < 1e-9 {
            return None;
        }
        let t = (zt - a.z) / (b.z - a.z);
        (t > 0.0).then(|| {
            let q = a + (b - a) * t;
            [q.x as f64 + o[0], q.y as f64 + o[1], zt as f64 + o[2]]
        })
    }

    /// klik di tampilan 3D saat mengambil koordinat (`pick3`)
    pub(crate) fn gr_ambil(&mut self, w: Option<[f64; 3]>) {
        let Some(q) = w else { return };
        let g = &mut self.georef;
        match g.pick {
            Some(Pick::Garis(k)) => {
                let k = k as usize;
                g.line[k * 2] = oreworks::komposit::to_fixed_s(q[0], 2);
                g.line[k * 2 + 1] = oreworks::komposit::to_fixed_s(q[1], 2);
                if k == 0 {
                    g.pick = Some(Pick::Garis(1));
                    self.pesan = "Georeferensi: klik ujung AKHIR garis penampang.".into();
                } else {
                    g.pick = None;
                    self.pesan.clear();
                }
            }
            Some(Pick::Titik(i)) => {
                if let Some(t) = g.p.get_mut(i) {
                    t.x = oreworks::komposit::to_fixed_s(q[0], 2);
                    t.y = oreworks::komposit::to_fixed_s(q[1], 2);
                }
                g.pick = None;
                self.pesan.clear();
            }
            None => {}
        }
    }

    /// `grgo`: tampilkan hasil di 3D
    fn gr_tampilkan(&mut self) {
        let g = &self.georef;
        let Some(img) = g.img.clone() else {
            self.georef.st = ("Pilih gambar dulu.".into(), true);
            return;
        };
        let Some(Ok(t)) = g.fit() else {
            self.georef.st = ("Lengkapi titik kontrol (minimal 2).".into(), true);
            return;
        };
        let lim = 4096u32.min(self.r.as_ref().map(|r| r.maks_tekstur).unwrap_or(8192));
        let (cn, aff) = gr::olah(&img, g.crop, g.putih.then_some(g.thr), &t.aff, lim);
        let src = if g.putih { gr::src_png(&cn) } else { gr::src_jpeg(&cn) };
        let src = match src {
            Ok(s) => s,
            Err(e) => {
                self.georef.st = (e.to_string(), true);
                return;
            }
        };
        let op = oreworks::orto::tetap(g.op);
        if !g.vert {
            let c = oreworks::orto::Citra { nm: format!("{} (georef)", g.nm), w: cn.width(), h: cn.height(), aff, rgba: cn, full: None, note: String::new(), gt: None, alpha: g.putih };
            let (w, h) = (c.w, c.h);
            self.tambah_orto(c, src);
            let Some(p) = self.proj.as_mut() else { return };
            let p = Arc::make_mut(p);
            let o = p.lap.orto.last_mut().unwrap();
            o.op = op as f32;
            let info = format!("{w}×{h} px · piksel {} m", oreworks::komposit::to_fixed_s(oreworks::orto::piksel(&aff), 2));
            let tg = if o.target == "flat" { format!("datar di RL {}", o.rl) } else { format!("drape ke {}", o.target) };
            self.georef.st = (format!("Ditambahkan ke daftar Ortofoto (Permukaan → Ortofoto & drape): {info} · {tg}. Atur drape / opasitas di properti ortofoto."), false);
            let o2 = p.origin;
            let k = oreworks::orto::sudut(&aff, w, h);
            let pts: Vec<[f64; 3]> = k.iter().map(|q| [q[0], q[1], o2[2]]).collect();
            self.perlu_pas = false;
            self.fm_zoom(&pts);
            return;
        }
        let Some(l2) = g.garis() else {
            self.georef.st = ("Isi garis penampang (E1, N1 → E2, N2) atau ambil dari 3D.".into(), true);
            return;
        };
        let v = GeoV { nm: g.nm.clone(), src, w: cn.width(), h: cn.height(), aff, line: l2, op, on: true };
        let kotak = v.kotak();
        let pj = (l2[2] - l2[0]).hypot(l2[3] - l2[1]);
        let nm = v.nm.clone();
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        if p.permukaan.is_empty() && p.dataset.is_empty() && p.origin == [0.0; 3] {
            p.origin = oreworks::impor::origin_dari([l2[0], l2[1], aff[5]]);
        }
        p.lap.geov.push(v);
        let i = p.lap.geov.len() - 1;
        self.on.insert(Kunci::GeoV(i), true);
        self.georef.versi += 1;
        self.kotor = true;
        self.georef.st = (format!("Penampang {nm} ditampilkan tegak di 3D sepanjang garis ({} m).", oreworks::komposit::to_fixed_s(pj, 0)), false);
        self.fm_zoom(&kotak);
    }

    fn gr_world(&mut self) {
        let g = &self.georef;
        let Some(Ok(t)) = g.fit() else {
            self.georef.st = ("Lengkapi titik kontrol dulu.".into(), true);
            return;
        };
        if g.vert {
            self.georef.st = ("World file hanya untuk peta (plan).".into(), true);
            return;
        }
        let nama = format!("{}.{}", g.nm, gr::ext_world(&g.ext));
        self.gis_tulis(&nama, gr::world_file(&t.aff).as_bytes(), false);
    }

    /// ubah daftar `geov` (properti / hapus)
    pub(crate) fn geov_ubah(&mut self, f: impl FnOnce(&mut Vec<GeoV>)) {
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        f(&mut p.lap.geov);
        let n = p.lap.geov.len();
        self.on.retain(|k, _| !matches!(k, Kunci::GeoV(_)));
        self.item.retain(|k, _| !matches!(k, Kunci::GeoV(_)));
        for i in 0..n {
            self.on.insert(Kunci::GeoV(i), p.lap.geov[i].on);
        }
        self.georef.versi += 1;
        self.kotor = true;
    }

    pub(crate) fn geov_json(&self) -> serde_json::Value {
        let Some(p) = &self.proj else { return serde_json::json!([]) };
        serde_json::Value::Array(
            p.lap
                .geov
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let mut v = v.clone();
                    v.on = self.on.get(&Kunci::GeoV(i)).copied().unwrap_or(v.on);
                    v.json()
                })
                .collect(),
        )
    }

    /// properti penampang geofisika (daftar `#grvl` HTML)
    pub(crate) fn properti_geov(&mut self, ui: &mut egui::Ui, v: &GeoV, i: usize) {
        crate::ui_kanan::seksi(ui, "Penampang geofisika");
        let l = &v.line;
        crate::ui_kanan::kv(ui, "Garis", &format!("{} , {} → {} , {}", oreworks::komposit::to_fixed_s(l[0], 1), oreworks::komposit::to_fixed_s(l[1], 1), oreworks::komposit::to_fixed_s(l[2], 1), oreworks::komposit::to_fixed_s(l[3], 1)));
        crate::ui_kanan::kv(ui, "Ukuran", &gr::garis_info(l));
        let k = v.kotak();
        crate::ui_kanan::kv(ui, "RL", &format!("{} – {}", oreworks::komposit::to_fixed_s(k[1][2], 1), oreworks::komposit::to_fixed_s(k[0][2], 1)));
        crate::ui_kanan::kv(ui, "Gambar", &format!("{}×{} px", v.w, v.h));
        ui.horizontal(|ui| {
            ui.label("Opasitas");
            let mut op = v.op as f32;
            if ui.add(egui::Slider::new(&mut op, 0.2..=1.0).step_by(0.05)).changed() {
                self.geov_ubah(|g| g[i].op = oreworks::orto::tetap(op));
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Arahkan kamera").clicked() {
                self.fm_zoom(&k);
            }
            if ui.button("✕ Hapus").clicked()
                && (std::env::var("OW_UJI_EKSPOR").is_ok()
                    || rfd::MessageDialog::new().set_title("Hapus penampang").set_description(format!("Hapus penampang \"{}\"?", v.nm)).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes)
            {
                self.geov_ubah(|g| {
                    g.remove(i);
                });
                self.pilih = Pilihan::Project;
            }
        });
    }

    pub(crate) fn jendela_georef(&mut self, ctx: &egui::Context) {
        if !self.georef.buka {
            return;
        }
        if self.georef.pick.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.georef.pick = None;
            self.pesan.clear();
        }
        let mut buka = true;
        let judul = match &self.georef.img {
            Some(im) => format!("Georeferensi gambar · {}.{} · {}×{} px", self.georef.nm, self.georef.ext, im.width(), im.height()),
            None => "Georeferensi gambar".into(),
        };
        egui::Window::new(judul).id(egui::Id::unique("grw")).open(&mut buka).default_size([1120.0, 660.0]).min_size([640.0, 380.0]).resizable(true).show(ctx, |ui| {
            let tinggi = (ui.available_height() - 4.0).max(360.0);
            let sela = ui.spacing().item_spacing.x * 2.0 + 8.0;
            ui.horizontal_top(|ui| {
                let lebar = (ui.available_width() - 340.0 - sela).max(260.0);
                self.gr_kanvas(ui, Vec2::new(lebar, tinggi));
                ui.separator();
                ui.vertical(|ui| {
                    ui.set_width(340.0);
                    egui::ScrollArea::vertical().max_height(tinggi).show(ui, |ui| self.gr_panel(ui, ctx));
                });
            });
        });
        if !buka {
            self.georef.buka = false;
            self.georef.pick = None;
        }
    }

    fn gr_kanvas(&mut self, ui: &mut egui::Ui, uk: Vec2) {
        let (resp, p) = ui.allocate_painter(uk, Sense::click_and_drag());
        let r = resp.rect;
        p.rect_filled(r, 0.0, Color32::from_rgb(0xe9, 0xed, 0xf3));
        let g = &mut self.georef;
        let (Some(img), Some(tex)) = (g.img.clone(), g.tex.clone()) else {
            p.text(r.left_top() + Vec2::new(10.0, 10.0), egui::Align2::LEFT_TOP, "Pilih gambar PNG / JPG di panel kanan.", egui::FontId::proportional(12.5), Color32::from_rgb(0x44, 0x4c, 0x5c));
            return;
        };
        let (w, h) = (img.width() as f32, img.height() as f32);
        if g.v.is_none() {
            let s = ((r.width() - 20.0) / w).min((r.height() - 20.0) / h);
            g.v = Some((s, (r.width() - w * s) / 2.0, (r.height() - h * s) / 2.0));
        }
        let (s, ox, oy) = g.v.unwrap();
        let to_s = |c: f64, rr: f64| Pos2::new(r.left() + ox + c as f32 * s, r.top() + oy + rr as f32 * s);
        let to_i = |q: Pos2| (((q.x - r.left() - ox) / s) as f64, ((q.y - r.top() - oy) / s) as f64);
        // roda = zoom di kursor
        if resp.hovered() {
            let d = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta.y));
            if d != 0.0 {
                if let Some(m) = resp.hover_pos() {
                    let k = 1.2f32.powf(d / 50.0);
                    let (px, py) = (m.x - r.left(), m.y - r.top());
                    g.v = Some((s * k, px - (px - ox) * k, py - (py - oy) * k));
                }
            }
        }
        // seret
        if resp.drag_started() {
            if let Some(m) = resp.interact_pointer_pos() {
                if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) {
                    g.seret = Some(Seret::Geser { awal: m, ox, oy });
                } else if g.cm {
                    let (c, rr) = to_i(m);
                    g.cdr = Some([c, rr, c, rr]);
                    g.seret = Some(Seret::Potong);
                } else {
                    let hit = g.p.iter().position(|q| to_s(q.c, q.r).distance(m) < 9.0);
                    g.seret = Some(Seret::Titik { i: hit, awal: m, gerak: false });
                }
            }
        }
        if let (Some(sr), Some(m)) = (g.seret.as_mut(), ui.input(|i| i.pointer.latest_pos())) {
            match sr {
                Seret::Geser { awal, ox: x0, oy: y0 } => g.v = Some((s, *x0 + m.x - awal.x, *y0 + m.y - awal.y)),
                Seret::Potong => {
                    let (c, rr) = to_i(m);
                    if let Some(q) = g.cdr.as_mut() {
                        q[2] = c.clamp(0.0, w as f64);
                        q[3] = rr.clamp(0.0, h as f64);
                    }
                }
                Seret::Titik { i, awal, gerak } => {
                    if m.distance(*awal) > 3.0 {
                        *gerak = true;
                    }
                    if let (Some(i), true) = (*i, *gerak) {
                        let (c, rr) = to_i(m);
                        g.p[i].c = c;
                        g.p[i].r = rr;
                    }
                }
            }
        }
        let lepas = resp.drag_stopped() || (g.seret.is_some() && !ui.input(|i| i.pointer.any_down()));
        let klik = resp.clicked().then(|| resp.interact_pointer_pos()).flatten();
        if lepas || klik.is_some() {
            match g.seret.take() {
                Some(Seret::Potong) => {
                    let q = g.cdr.take();
                    g.cm = false;
                    if let Some(q) = q {
                        if (q[2] - q[0]).abs() > 10.0 && (q[3] - q[1]).abs() > 10.0 {
                            g.crop = Some([q[0].min(q[2]).max(0.0), q[1].min(q[3]).max(0.0), q[0].max(q[2]).min(w as f64), q[1].max(q[3]).min(h as f64)]);
                        }
                    }
                }
                Some(Seret::Titik { i: None, gerak: false, awal }) => {
                    let (c, rr) = to_i(klik.unwrap_or(awal));
                    if c >= 0.0 && rr >= 0.0 && c <= w as f64 && rr <= h as f64 {
                        g.p.push(Tk { c, r: rr, ..Default::default() });
                        g.fokus = Some(g.p.len() - 1);
                    }
                }
                None if !g.cm => {
                    if let Some(m) = klik {
                        if resp.clicked_by(egui::PointerButton::Primary) && !g.p.iter().any(|q| to_s(q.c, q.r).distance(m) < 9.0) {
                            let (c, rr) = to_i(m);
                            if c >= 0.0 && rr >= 0.0 && c <= w as f64 && rr <= h as f64 {
                                g.p.push(Tk { c, r: rr, ..Default::default() });
                                g.fokus = Some(g.p.len() - 1);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let (s, ox, oy) = g.v.unwrap();
        let to_s = |c: f64, rr: f64| Pos2::new(r.left() + ox + c as f32 * s, r.top() + oy + rr as f32 * s);
        let p = p.with_clip_rect(r);
        p.image(tex.id(), Rect::from_min_max(to_s(0.0, 0.0), to_s(w as f64, h as f64)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        if let Some(q) = g.crop.or(g.cdr) {
            let a = to_s(q[0].min(q[2]), q[1].min(q[3]));
            let b = to_s(q[0].max(q[2]), q[1].max(q[3]));
            let gel = Color32::from_rgba_unmultiplied(20, 30, 50, 90);
            p.rect_filled(Rect::from_min_max(r.min, Pos2::new(r.right(), a.y)), 0.0, gel);
            p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), b.y), r.max), 0.0, gel);
            p.rect_filled(Rect::from_min_max(Pos2::new(r.left(), a.y), Pos2::new(a.x, b.y)), 0.0, gel);
            p.rect_filled(Rect::from_min_max(Pos2::new(b.x, a.y), Pos2::new(r.right(), b.y)), 0.0, gel);
            let pts = [a, Pos2::new(b.x, a.y), b, Pos2::new(a.x, b.y), a];
            p.extend(egui::Shape::dashed_line(&pts, Stroke::new(2.0, Color32::from_rgb(0xf5, 0x9f, 0x00)), 6.0, 4.0));
        }
        for (i, q) in g.p.iter().enumerate() {
            let c = to_s(q.c, q.r);
            let pk = g.pick == Some(Pick::Titik(i));
            let col = if pk { Color32::from_rgb(0xf5, 0x9f, 0x00) } else { Color32::from_rgb(0xe5, 0x39, 0x35) };
            let st = Stroke::new(2.0, col);
            p.line_segment([c - Vec2::new(9.0, 0.0), c + Vec2::new(9.0, 0.0)], st);
            p.line_segment([c - Vec2::new(0.0, 9.0), c + Vec2::new(0.0, 9.0)], st);
            p.circle_stroke(c, 5.0, st);
            let t = (i + 1).to_string();
            let f = egui::FontId::proportional(12.0);
            for d in [Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0), Vec2::new(0.0, 1.0)] {
                p.text(c + Vec2::new(7.0, -7.0) + d, egui::Align2::LEFT_BOTTOM, &t, f.clone(), Color32::WHITE);
            }
            p.text(c + Vec2::new(7.0, -7.0), egui::Align2::LEFT_BOTTOM, &t, f, if pk { Color32::from_rgb(0xb2, 0x6a, 0) } else { Color32::from_rgb(0xc6, 0x28, 0x28) });
        }
        if g.cm {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Cell);
        } else if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
    }

    fn gr_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let merah = Color32::from_rgb(0xc6, 0x28, 0x28);
        let redup = crate::tema::redup();
        if ui.button("⇧ Pilih gambar (PNG / JPG)").clicked() {
            self.gr_pilih(ctx);
        }
        let g = &mut self.georef;
        ui.horizontal(|ui| {
            ui.label("Jenis");
            egui::ComboBox::from_id_salt("grm").width(250.0).selected_text(if g.vert { "Penampang vertikal — jarak / RL" } else { "Peta (plan) — E / N" }).show_ui(ui, |ui| {
                ui.selectable_value(&mut g.vert, false, "Peta (plan) — E / N");
                ui.selectable_value(&mut g.vert, true, "Penampang vertikal — jarak / RL");
            });
        });
        let mut ambil_garis = false;
        if g.vert {
            ui.label(egui::RichText::new("Garis penampang di lapangan (titik awal = jarak 0):").small().color(redup));
            for k in 0..2 {
                ui.horizontal(|ui| {
                    ui.label(format!("E{}", k + 1));
                    ui.add(egui::TextEdit::singleline(&mut g.line[k * 2]).desired_width(100.0));
                    ui.label(format!("N{}", k + 1));
                    ui.add(egui::TextEdit::singleline(&mut g.line[k * 2 + 1]).desired_width(110.0));
                });
            }
            ui.horizontal(|ui| {
                ambil_garis = ui.button("Ambil 2 titik dari 3D").clicked();
                if let Some(l) = g.garis() {
                    ui.label(egui::RichText::new(gr::garis_info(&l)).small().color(redup));
                }
            });
        }
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Titik kontrol · klik di gambar = tambah · seret = geser · roda = zoom · seret kanan = geser gambar").small().color(redup));
        let fit = g.fit();
        let ok_fit = fit.as_ref().and_then(|f| f.as_ref().ok()).cloned();
        let mut hapus = None;
        let mut pick = None;
        egui::Grid::new("grtb").num_columns(5).striped(true).spacing([6.0, 2.0]).show(ui, |ui| {
            ui.label(egui::RichText::new("#").strong());
            ui.label(egui::RichText::new(if g.vert { "Jarak (m)" } else { "E" }).strong());
            ui.label(egui::RichText::new(if g.vert { "RL" } else { "N" }).strong());
            ui.label(egui::RichText::new("Residu").strong());
            ui.label("");
            ui.end_row();
            let mut k = 0;
            for (i, q) in g.p.iter_mut().enumerate() {
                let pk = g.pick == Some(Pick::Titik(i));
                ui.label(egui::RichText::new((i + 1).to_string()).color(if pk { Color32::from_rgb(0xb2, 0x6a, 0) } else { ui.visuals().text_color() }));
                let rx = ui.add_sized([92.0, 20.0], egui::TextEdit::singleline(&mut q.x));
                if g.fokus == Some(i) {
                    rx.request_focus();
                    g.fokus = None;
                }
                ui.add_sized([92.0, 20.0], egui::TextEdit::singleline(&mut q.y));
                let ok = gr::num(&q.x).is_finite() && gr::num(&q.y).is_finite();
                let rs = match (&ok_fit, ok) {
                    (Some(f), true) => {
                        let t = if f.n > 2 { oreworks::komposit::to_fixed_s(f.res[k], 2) } else { "–".into() };
                        k += 1;
                        t
                    }
                    _ => String::new(),
                };
                ui.label(rs);
                ui.horizontal(|ui| {
                    if !g.vert && ui.small_button("Ambil").on_hover_text("Ambil E / N dari klik di 3D").clicked() {
                        pick = Some(i);
                    }
                    if ui.small_button("✕").on_hover_text("Hapus titik").clicked() {
                        hapus = Some(i);
                    }
                });
                ui.end_row();
            }
        });
        if let Some(i) = hapus {
            g.p.remove(i);
        }
        if g.img.is_some() {
            match &fit {
                Some(Err(e)) => {
                    ui.label(egui::RichText::new(e).color(merah).strong());
                }
                None => {
                    let n = g.p.iter().filter(|q| gr::num(&q.x).is_finite() && gr::num(&q.y).is_finite()).count();
                    ui.label(egui::RichText::new(format!("Butuh minimal 2 titik kontrol dengan koordinat ({n} terisi).")).small().color(redup));
                }
                Some(Ok(f)) => {
                    let (t, buruk) = gr::info(f);
                    ui.label(egui::RichText::new(t).small().color(if buruk { merah } else { redup }));
                    if f.n == 2 {
                        ui.label(egui::RichText::new("Tambah titik ke-3 untuk memeriksa ketelitian (residu).").small().color(redup));
                    }
                }
            }
        }
        ui.horizontal(|ui| {
            if ui.selectable_label(g.cm, "✂ Kotak potong").on_hover_text("Seret kotak di gambar: hanya isi kotak yang ditampilkan (buang bingkai, judul, label sumbu)").clicked() && g.img.is_some() {
                g.cm = !g.cm;
                if g.cm {
                    g.st = ("Seret kotak di gambar mengelilingi isi peta (di dalam bingkai).".into(), false);
                }
            }
            if ui.small_button("✕").on_hover_text("Hapus kotak potong").clicked() {
                g.crop = None;
            }
            ui.label(egui::RichText::new(g.crop_info()).small().color(redup));
        });
        ui.checkbox(&mut g.putih, "Putih jadi transparan");
        if g.putih {
            ui.horizontal(|ui| {
                ui.label("ambang");
                ui.add(egui::Slider::new(&mut g.thr, 200..=254));
            });
        }
        ui.horizontal(|ui| {
            ui.label("Opasitas");
            ui.add(egui::Slider::new(&mut g.op, 0.2..=1.0).step_by(0.05));
        });
        let (mut go, mut wf) = (false, false);
        ui.horizontal(|ui| {
            go = ui.add(egui::Button::new(egui::RichText::new("✓ Tampilkan di 3D").strong())).clicked();
            wf = ui.button("⇩ World file").on_hover_text("Simpan world file untuk gambar ini (bisa diimpor ulang di Ortofoto / GIS lain)").clicked();
        });
        if !g.st.0.is_empty() {
            ui.label(egui::RichText::new(g.st.0.clone()).small().color(if g.st.1 { merah } else { redup }));
        }
        if let Some(i) = pick {
            self.georef.pick = Some(Pick::Titik(i));
            self.pesan = format!("Georeferensi: klik lokasi titik {} di tampilan 3D (Esc = batal).", i + 1);
        }
        if ambil_garis {
            self.georef.pick = Some(Pick::Garis(0));
            self.pesan = "Georeferensi: klik ujung AWAL garis penampang (jarak 0) di 3D.".into();
        }
        if go {
            self.gr_tampilkan();
        }
        if wf {
            self.gr_world();
        }
    }
}
