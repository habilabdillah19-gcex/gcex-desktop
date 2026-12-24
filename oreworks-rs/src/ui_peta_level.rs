//! Tab Analisis "★ Peta level" (HTML `ptCompute` / `ptDraw`): peta horizontal di RL ± tebal — kadar interpolasi
//! anisotropik, arsir alterasi dominan, potongan / garis tengah wireframe & struktur, lubang tembus, plan bor,
//! pergeseran batas domain, titik struktur, kontur topografi, judul, panah utara, skala, legenda, grid.
use crate::{App, Kunci};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use oreworks::penampang::{potong, potong_tin, Mode, Sayatan};
use oreworks::peta_level::{self as pl, GarisTengah, HasilPt, ParamPt};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// lapisan (`.ptl`): (kunci, label, bawaan)
pub const LAPISAN: [(&str, &str, bool); 17] = [
    ("kadar", "Kadar", true),
    ("alt", "Arsir alterasi", true),
    ("wf", "Wireframe", true),
    ("env", "Envelope", false),
    ("str", "Struktur", true),
    ("stp", "Titik struktur", true),
    ("wlab", "Label domain", true),
    ("lub", "Lubang", true),
    ("lid", "Hole ID eksplorasi", true),
    ("gid", "Hole ID GC", false),
    ("plan", "Plan bor", true),
    ("kont", "Kontur", true),
    ("judul", "Judul", true),
    ("utara", "Panah utara & skala", true),
    ("leg", "Legenda", true),
    ("grid", "Grid koordinat", true),
    ("strus", "Pergeseran usulan", false),
];

/// hasil siap gambar
pub struct Peta {
    pub h: HasilPt,
    /// potongan (a, b, indeks gaya)
    pub cuts: Vec<([f64; 2], [f64; 2], usize)>,
    /// gaya: (nama, warna, jenis "wf" / "env" / "str")
    pub gaya: Vec<(String, [u8; 3], &'static str)>,
    pub mids: Vec<GarisTengah>,
    pub kont: Vec<([f64; 2], [f64; 2])>,
    /// plan bor: (id, E, N, warna, collar di irisan)
    pub plan: Vec<(String, f64, f64, Color32, bool)>,
}

pub struct StatePt {
    pub p: ParamPt,
    pub rl: String,
    pub st: f64,
    pub cls: String,
    pub az: String,
    pub ki: f64,
    pub mid: bool,
    pub lw: f32,
    pub lap: HashMap<&'static str, bool>,
    pub off: HashSet<String>,
    pub c: Option<Arc<Peta>>,
    /// tampilan: pusat (E, N), skala px/m
    v: Option<(f64, f64, f64)>,
    tex: Option<(egui::TextureHandle, [f64; 4])>,
    tex_sig: u64,
}

impl Default for StatePt {
    fn default() -> Self {
        StatePt {
            p: ParamPt::default(),
            rl: String::new(),
            st: 5.0,
            cls: "0.4; 0.5; 1; 3".into(),
            az: String::new(),
            ki: 5.0,
            mid: true,
            lw: 2.5,
            lap: LAPISAN.iter().map(|x| (x.0, x.2)).collect(),
            off: HashSet::new(),
            c: None,
            v: None,
            tex: None,
            tex_sig: 0,
        }
    }
}

fn hx(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn c3(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
fn hex_teks(s: &str) -> Color32 {
    hx(u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xd6249f))
}
fn jsn(s: &str) -> f64 {
    oreworks::saring::js_angka(s)
}

impl App {
    fn pt_on(&self, k: &str) -> bool {
        self.an.pt.lap.get(k).copied().unwrap_or(true)
    }

    /// `ptCompute` + potongan / kontur / plan
    pub(crate) fn pt_hitung(&mut self) {
        let um = self.ue_peta();
        let Some(p) = self.proj.clone() else { return };
        if self.an.pt.rl.trim().is_empty() {
            let z = self.kam.target.z as f64 + p.origin[2];
            self.an.pt.rl = oreworks::bor::js_angka((z / 5.0).round() * 5.0);
        }
        let mut prm = self.an.pt.p.clone();
        prm.rl = jsn(&self.an.pt.rl);
        if !prm.rl.is_finite() {
            prm.rl = 0.0;
        }
        let az = jsn(&self.an.pt.az.replace(',', "."));
        prm.az = if self.an.pt.az.trim().is_empty() || !az.is_finite() { None } else { Some(az) };
        let dson = |i: usize| self.on_(Kunci::Dataset(i));
        let hs: Vec<oreworks::analisis::LubangA> = oreworks::ekspor::lubang_aktif(&p, &dson).iter().map(|(h, _)| oreworks::analisis::LubangA::dari(h, crate::ui_unsur::nilai(&um, h))).collect();
        let ga = oreworks::ekspor::interval_aktif(&p, &dson, |d| &d.geo);
        let gm: HashMap<&str, &Vec<oreworks::model::Iv>> = ga.iter().cloned().collect();
        let icm: HashMap<&str, &Vec<oreworks::analisis::Icp>> = self.an.ic.iter().map(|(k, v)| (k.as_str(), v)).collect();
        let h = pl::hitung_pt(&hs, &icm, &gm, &prm, self.an.ut.az, p.origin);
        let q = Sayatan { m: Mode::Level, rl: prm.rl, t: 0.1f64.max(prm.t), ..Default::default() };
        let mut cuts = Vec::new();
        let mut gaya: Vec<(String, [u8; 3], &'static str)> = Vec::new();
        for (i, w) in p.wireframe.iter().enumerate() {
            if !self.tampil(Kunci::Wireframe(i)) || w.dihapus || w.t.is_empty() {
                continue;
            }
            gaya.push((w.dom.clone().filter(|d| !d.is_empty()).unwrap_or_else(|| w.nm.clone()), w.warna, "wf"));
            potong(&q, &w.v, &w.t, gaya.len() - 1, &mut cuts);
        }
        for (i, s) in self.str_list_on().iter().enumerate() {
            if !s.on || !self.tampil(Kunci::Struktur(i)) || !self.st.gaya.kat_on(s.kat_ef()) {
                continue;
            }
            gaya.push((format!("{}{}", if s.usulan { "? " } else { "" }, s.nm), s.col, "str"));
            let g = gaya.len() - 1;
            match &s.mesh {
                Some((v, t)) => potong(&q, v, t, g, &mut cuts),
                None => {
                    let v: Vec<f64> = s.quad().iter().flatten().copied().collect();
                    potong(&q, &v, &[0, 1, 2, 0, 2, 3], g, &mut cuts);
                }
            }
        }
        // kontur topografi
        let mut kont = Vec::new();
        let ki = self.an.pt.ki;
        if ki > 0.0 && !h.kosong {
            if let Some(cache) = self.cache.clone() {
                for i in 0..p.permukaan.len() {
                    if !self.tampil(Kunci::Permukaan(i)) || p.permukaan[i].jenis != oreworks::model::JenisPermukaan::Topo {
                        continue;
                    }
                    let Some(Ok(tin)) = cache.tin[i].get() else { continue };
                    let mut z = (tin.z0 / ki).ceil() * ki;
                    let mut n = 0;
                    while z <= tin.z1 && n < 2000 {
                        let mut o = Vec::new();
                        potong_tin(&Sayatan { m: Mode::Level, rl: z, t: 0.0, ..Default::default() }, tin, 0, &mut o);
                        let di = |a: [f64; 2]| a[0] > h.x0 && a[0] < h.x1 && a[1] > h.y0 && a[1] < h.y1;
                        kont.extend(o.into_iter().filter(|s| di(s.0) || di(s.1)).map(|s| (s.0, s.1)));
                        z += ki;
                        n += 1;
                    }
                }
            }
        }
        // plan bor
        let mut plan = Vec::new();
        for pp in &self.pl.list {
            if !pp.on {
                continue;
            }
            let col = hex_teks(&pp.col);
            for r in &pp.rows {
                let e = r.ujung();
                if (r.z - prm.rl) * (e[2] - prm.rl) <= 0.0 && r.z != e[2] {
                    let f = (prm.rl - r.z) / (e[2] - r.z);
                    plan.push((r.id.clone(), r.e + (e[0] - r.e) * f, r.n + (e[1] - r.n) * f, col, false));
                } else if (r.z - prm.rl).abs() <= prm.t {
                    plan.push((r.id.clone(), r.e, r.n, col, true));
                }
            }
        }
        let nm: Vec<String> = gaya.iter().map(|g| g.0.clone()).collect();
        let mids = pl::garis_tengah(&cuts, &|g| nm[g].clone());
        self.an.pt.c = Some(Arc::new(Peta { h, cuts, gaya, mids, kont, plan }));
        self.an.pt.v = None;
        self.an.pt.tex = None;
    }

    pub(crate) fn tab_pt(&mut self, ui: &mut egui::Ui) {
        let mut ulang = false;
        let alts: Vec<String> = {
            let mut g: Vec<String> = Vec::new();
            if let Some(p) = &self.proj {
                for (i, d) in p.dataset.iter().enumerate() {
                    if self.on_(Kunci::Dataset(i)) {
                        for c in &d.gcols {
                            if !g.contains(c) {
                                g.push(c.clone());
                            }
                        }
                    }
                }
            }
            g
        };
        {
            let s = &mut self.an.pt;
            let dv = |ui: &mut egui::Ui, v: &mut f64, sp: f64| ui.add(egui::DragValue::new(v).speed(sp).range(0.0..=1e6)).changed();
            ui.horizontal_wrapped(|ui| {
                ui.label("RL (m)");
                if ui.small_button("▼").clicked() {
                    s.rl = oreworks::bor::js_angka(jsn(&s.rl).max(f64::MIN) - s.st);
                    ulang = true;
                }
                ulang |= ui.add(egui::TextEdit::singleline(&mut s.rl).desired_width(56.0)).lost_focus();
                if ui.small_button("▲").clicked() {
                    s.rl = oreworks::bor::js_angka(if jsn(&s.rl).is_finite() { jsn(&s.rl) } else { 0.0 } + s.st);
                    ulang = true;
                }
                ui.label("tebal irisan ±");
                ulang |= dv(ui, &mut s.p.t, 0.5);
                ui.label("langkah ▲▼");
                dv(ui, &mut s.st, 0.5);
                ui.label("mode");
                let m0 = s.p.mode.clone();
                egui::ComboBox::from_id_salt("ptmode").selected_text(if s.p.mode == "dom" { "Di dalam domain saja" } else { "Anomali (interpolasi)" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut s.p.mode, "anom".to_string(), "Anomali (interpolasi)");
                    ui.selectable_value(&mut s.p.mode, "dom".to_string(), "Di dalam domain saja");
                });
                ulang |= m0 != s.p.mode;
                ui.label(format!("Kelas {} (4 batas)", crate::ui_unsur::uns()));
                ui.add(egui::TextEdit::singleline(&mut s.cls).desired_width(90.0));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Anisotropi strike : tegak lurus");
                ulang |= dv(ui, &mut s.p.rat, 0.5);
                ui.label("arah anisotropi / trend (°)");
                ulang |= ui.add(egui::TextEdit::singleline(&mut s.az).desired_width(48.0).hint_text("otomatis")).on_hover_text("Azimut arah memanjang anomali (trend). Kosong = ikut Strike di tab Belum teruji.").lost_focus();
                ui.label("jangkauan searah strike");
                ulang |= dv(ui, &mut s.p.rng, 1.0);
                ui.label("m · batas warna dari data");
                ulang |= dv(ui, &mut s.p.mask, 1.0);
                ui.label("m");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Alterasi (arsir)");
                let a0 = s.p.alt.clone();
                egui::ComboBox::from_id_salt("ptalt").selected_text(if s.p.alt.is_empty() { "(tanpa)".to_string() } else { s.p.alt.clone() }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut s.p.alt, String::new(), "(tanpa)");
                    for c in &alts {
                        ui.selectable_value(&mut s.p.alt, c.clone(), c);
                    }
                });
                ulang |= a0 != s.p.alt;
                ui.label("dominan min (%)");
                ulang |= dv(ui, &mut s.p.amin, 1.0);
                ui.label("kontur topografi tiap (m)");
                ulang |= dv(ui, &mut s.ki, 1.0);
                ui.label("resolusi sel (m)");
                ulang |= dv(ui, &mut s.p.res, 0.1);
                ui.label("wireframe");
                egui::ComboBox::from_id_salt("ptwm").selected_text(if s.mid { "Garis tengah" } else { "Outline (potongan)" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut s.mid, true, "Garis tengah");
                    ui.selectable_value(&mut s.mid, false, "Outline (potongan)");
                });
                ui.label("tebal garis");
                ui.add(egui::DragValue::new(&mut s.lw).speed(0.5).range(0.5..=20.0).suffix(" px"));
                if ui.button("▶ Buat peta").clicked() {
                    ulang = true;
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Lapisan:").strong());
                for (k, nm, _) in LAPISAN {
                    let v = s.lap.entry(k).or_insert(true);
                    ui.checkbox(v, nm);
                }
            });
        }
        if ulang || self.an.pt.c.is_none() {
            self.pt_hitung();
        }
        let Some(c) = self.an.pt.c.clone() else { return };
        // centang domain
        {
            let mut nm: Vec<(String, [u8; 3])> = Vec::new();
            for q in &c.cuts {
                let g = &c.gaya[q.2];
                if !nm.iter().any(|x| x.0 == g.0) {
                    nm.push((g.0.clone(), g.1));
                }
            }
            if !nm.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Domain:").strong());
                    for (n, col) in nm {
                        let mut on = !self.an.pt.off.contains(&n);
                        if ui.checkbox(&mut on, RichText::new(format!("■ {}", strip_ext(&n))).color(c3(col))).changed() {
                            if on {
                                self.an.pt.off.remove(&n);
                            } else {
                                self.an.pt.off.insert(n);
                            }
                        }
                    }
                });
            }
        }
        let w = ui.available_width().max(820.0);
        let hgt = (ui.ctx().content_rect().height() - 360.0).clamp(380.0, 900.0);
        let (r, resp) = ui.allocate_exact_size(egui::vec2(w, hgt), egui::Sense::click_and_drag());
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, Color32::WHITE);
        if c.h.kosong {
            p.text(r.center(), egui::Align2::CENTER_CENTER, format!("Tidak ada data bor di RL {} ± {} m.", oreworks::bor::js_angka(c.h.rl), oreworks::bor::js_angka(c.h.t)), egui::FontId::proportional(13.0), Color32::from_gray(0x88));
            return;
        }
        let h = &c.h;
        let (mut cx, mut cy, mut sc) = self.an.pt.v.unwrap_or_else(|| ((h.x0 + h.x1) / 2.0, (h.y0 + h.y1) / 2.0, ((r.width() as f64 - 20.0) / (h.x1 - h.x0)).min((r.height() as f64 - 20.0) / (h.y1 - h.y0))));
        // pan / zoom
        if resp.dragged() {
            let d = resp.drag_delta();
            cx -= d.x as f64 / sc;
            cy += d.y as f64 / sc;
        }
        if resp.double_clicked() {
            cx = (h.x0 + h.x1) / 2.0;
            cy = (h.y0 + h.y1) / 2.0;
            sc = ((r.width() as f64 - 20.0) / (h.x1 - h.x0)).min((r.height() as f64 - 20.0) / (h.y1 - h.y0));
        }
        if let Some(m) = resp.hover_pos() {
            let sd = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta).y);
            if sd != 0.0 {
                // satu takik roda (±50 px) ≈ ×1,2 seperti HTML
                let k = (1.2f64).powf(sd as f64 / 50.0);
                let pe = cx + (m.x - r.center().x) as f64 / sc;
                let pn = cy - (m.y - r.center().y) as f64 / sc;
                sc *= k;
                cx = pe - (pe - cx) / k;
                cy = pn - (pn - cy) / k;
            }
        }
        self.an.pt.v = Some((cx, cy, sc));
        let (w2, h2) = (r.center().x as f64, r.center().y as f64);
        let xf = move |e: f64| (w2 + (e - cx) * sc) as f32;
        let yf = move |n: f64| (h2 - (n - cy) * sc) as f32;
        let cls = pl::kelas(&self.an.pt.cls);
        let mut tips: Vec<(Pos2, f32, String)> = Vec::new();
        // raster kadar
        if self.pt_on("kadar") {
            let sig = {
                use std::hash::{Hash, Hasher};
                let mut s = std::collections::hash_map::DefaultHasher::new();
                (Arc::as_ptr(&c) as usize, cls.map(|x| x.to_bits())).hash(&mut s);
                s.finish()
            };
            if self.an.pt.tex.is_none() || self.an.pt.tex_sig != sig {
                let mut px = vec![Color32::TRANSPARENT; h.nx * h.ny];
                for j in 0..h.ny {
                    for i in 0..h.nx {
                        let v = h.v[j * h.nx + i];
                        if v.is_nan() {
                            continue;
                        }
                        let k = pl::kelas_i(v as f64, &cls);
                        let col = pl::PTC[k];
                        let a = if k == 0 { 150 } else { 235 };
                        px[(h.ny - 1 - j) * h.nx + i] = Color32::from_rgba_unmultiplied((col >> 16) as u8, (col >> 8) as u8, col as u8, a);
                    }
                }
                let img = egui::ColorImage::new([h.nx, h.ny], px);
                let opt = egui::TextureOptions::NEAREST;
                let t = ui.ctx().load_texture("ptkadar", img, opt);
                self.an.pt.tex = Some((t, [h.x0, h.y0, h.x0 + h.nx as f64 * h.res, h.y0 + h.ny as f64 * h.res]));
                self.an.pt.tex_sig = sig;
            }
            if let Some((t, bb)) = &self.an.pt.tex {
                let rr = Rect::from_min_max(Pos2::new(xf(bb[0]), yf(bb[3])), Pos2::new(xf(bb[2]), yf(bb[1])));
                p.image(t.id(), rr, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
        }
        // arsir alterasi
        if self.pt_on("alt") && !h.cats.is_empty() {
            let cs = (h.res * sc) as f32;
            for j in 0..h.ny {
                let mut i = 0;
                while i < h.nx {
                    let Some(a) = h.a[j * h.nx + i].filter(|a| (*a as usize) < 8) else {
                        i += 1;
                        continue;
                    };
                    let mut e = i;
                    while e + 1 < h.nx && h.a[j * h.nx + e + 1] == Some(a) {
                        e += 1;
                    }
                    let rr = Rect::from_min_size(Pos2::new(xf(h.x0 + i as f64 * h.res), yf(h.y0 + (j + 1) as f64 * h.res)), egui::vec2((e - i + 1) as f32 * cs, cs + 0.5));
                    if rr.intersects(r) {
                        let col = hx(pl::ACOL[a as usize % 8]);
                        let pc = p.with_clip_rect(rr.intersect(r));
                        // garis diagonal tiap 8 px (fase global agar arsir menyambung)
                        let mut x = (rr.left() / 8.0).floor() * 8.0 - rr.height();
                        while x < rr.right() {
                            pc.line_segment([Pos2::new(x, rr.bottom()), Pos2::new(x + rr.height(), rr.top())], Stroke::new(1.3, col));
                            x += 8.0;
                        }
                    }
                    i = e + 1;
                }
            }
        }
        // grid koordinat
        if self.pt_on("grid") {
            let t3 = 150.0 / sc;
            let pw = 10f64.powf(t3.log10().floor());
            let sx = [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * pw).find(|v| *v >= t3).unwrap_or(10.0 * pw);
            let gc = Color32::from_rgba_unmultiplied(120, 130, 150, 64);
            let tc = Color32::from_rgb(0x5b, 0x64, 0x78);
            let (e0, e1) = (cx - (r.width() as f64 / 2.0) / sc, cx + (r.width() as f64 / 2.0) / sc);
            let (n0, n1) = (cy - (r.height() as f64 / 2.0) / sc, cy + (r.height() as f64 / 2.0) / sc);
            let mut g = (e0 / sx).ceil() * sx;
            while g <= e1 {
                p.line_segment([Pos2::new(xf(g), r.top()), Pos2::new(xf(g), r.bottom())], Stroke::new(1.0, gc));
                p.text(Pos2::new(xf(g) + 2.0, r.top() + 2.0), egui::Align2::LEFT_TOP, format!("{} mE", oreworks::komposit::angka_id(g.round(), 0)), egui::FontId::proportional(10.0), tc);
                g += sx;
            }
            let mut g = (n0 / sx).ceil() * sx;
            while g <= n1 {
                p.line_segment([Pos2::new(r.left(), yf(g)), Pos2::new(r.right(), yf(g))], Stroke::new(1.0, gc));
                let gal = p.layout_no_wrap(format!("{} mN", oreworks::komposit::angka_id(g.round(), 0)), egui::FontId::proportional(10.0), tc);
                p.add(egui::epaint::TextShape::new(Pos2::new(r.left() + 2.0, yf(g) - 2.0), gal, tc).with_angle(-std::f32::consts::FRAC_PI_2));
                g += sx;
            }
        }
        if self.pt_on("kont") {
            let kc = Color32::from_rgba_unmultiplied(110, 90, 60, 140);
            for k in &c.kont {
                p.line_segment([Pos2::new(xf(k.0[0]), yf(k.0[1])), Pos2::new(xf(k.1[0]), yf(k.1[1]))], Stroke::new(0.8, kc));
            }
        }
        // wireframe / struktur
        let lw = self.an.pt.lw.max(0.5);
        let jenis_on = |k: &str| match k {
            "wf" => self.pt_on("wf"),
            "env" => self.pt_on("env"),
            _ => self.pt_on("str"),
        };
        let off = &self.an.pt.off;
        let mut wlab: Vec<(String, [f64; 2], Color32, f64)> = Vec::new();
        if self.an.pt.mid {
            for m in &c.mids {
                let g = &c.gaya[m.gaya];
                if !jenis_on(g.2) || off.contains(&m.nm) {
                    continue;
                }
                let pts: Vec<Pos2> = m.pts.iter().map(|q| Pos2::new(xf(q[0]), yf(q[1]))).collect();
                p.add(egui::Shape::line(pts, Stroke::new(lw, c3(g.1))));
                if m.len > 8.0 {
                    let tengah = m.pts[m.pts.len() / 2];
                    match wlab.iter_mut().find(|w| w.0 == m.nm) {
                        None => wlab.push((m.nm.clone(), tengah, c3(g.1), m.len)),
                        Some(ex) if m.len > ex.3 => {
                            ex.1 = tengah;
                            ex.3 = m.len;
                        }
                        _ => {}
                    }
                }
            }
        } else {
            for s2 in &c.cuts {
                let g = &c.gaya[s2.2];
                if !jenis_on(g.2) || off.contains(&g.0) {
                    continue;
                }
                p.line_segment([Pos2::new(xf(s2.0[0]), yf(s2.0[1])), Pos2::new(xf(s2.1[0]), yf(s2.1[1]))], Stroke::new(lw, c3(g.1)));
            }
        }
        if self.an.pt.mid && self.pt_on("wlab") {
            let mut used: Vec<(f32, f32, f32)> = Vec::new();
            for (nm, q, _, _) in &wlab {
                let t2 = strip_ext(nm);
                let gal = p.layout_no_wrap(t2.to_string(), egui::FontId::proportional(11.0), Color32::WHITE);
                let tw = gal.size().x + 10.0;
                let (px, py) = (xf(q[0]) + 6.0, yf(q[1]) - 8.0);
                if used.iter().any(|u| (u.0 - px).abs() < tw.max(u.2) && (u.1 - py).abs() < 16.0) {
                    continue;
                }
                used.push((px, py, tw));
                p.rect_filled(Rect::from_min_size(Pos2::new(px, py - 11.0), egui::vec2(tw, 15.0)), 0.0, Color32::from_rgb(0x11, 0x11, 0x11));
                p.galley(Pos2::new(px + 5.0, py - 10.0), gal, Color32::WHITE);
            }
        }
        let mut used: Vec<[f32; 3]> = Vec::new();
        let mut lab = |p: &egui::Painter, t: &str, px: f32, py: f32, tebal: bool| {
            let f = egui::FontId::proportional(10.0);
            let gal = p.layout_no_wrap(t.to_string(), f.clone(), Color32::BLACK);
            let tw = gal.size().x;
            if used.iter().any(|u| px < u[0] + u[2] && px + tw > u[0] && py - 10.0 < u[1] && py > u[1] - 10.0) {
                return;
            }
            used.push([px, py, tw]);
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                p.text(Pos2::new(px + dx, py + dy), egui::Align2::LEFT_BOTTOM, t, f.clone(), Color32::from_rgba_unmultiplied(255, 255, 255, 230));
            }
            let c = if tebal { Color32::BLACK } else { Color32::from_rgb(0x11, 0x11, 0x11) };
            p.text(Pos2::new(px, py), egui::Align2::LEFT_BOTTOM, t, f, c);
        };
        // lubang
        if self.pt_on("lub") {
            for t in &h.h {
                let (px, py) = (xf(t.e), yf(t.n));
                let e = t.src != "GC" && t.src != "CH";
                let rad = if e { 4.5 } else { 2.2 };
                if t.k == "end" {
                    p.circle_stroke(Pos2::new(px, py), rad, Stroke::new(1.2, Color32::from_gray(0x22)));
                } else if e {
                    p.circle(Pos2::new(px, py), rad, Color32::WHITE, Stroke::new(1.6, Color32::from_gray(0x11)));
                } else {
                    p.circle_filled(Pos2::new(px, py), rad, Color32::from_gray(0x33));
                }
                tips.push((Pos2::new(px, py), 5.0, format!("{} · {}{}", t.id, if t.src == "GC" { "GC" } else if t.src == "CH" { "Channel" } else { "Eksplorasi" }, if t.k == "end" { " (berakhir di irisan)" } else { "" })));
                if (e && self.pt_on("lid")) || (!e && self.pt_on("gid")) {
                    lab(&p, &t.id, px + 5.0, py - 4.0, e);
                }
            }
        }
        if self.pt_on("plan") {
            for (id, e, n, col, _) in &c.plan {
                let (px, py) = (xf(*e), yf(*n));
                p.line_segment([Pos2::new(px - 5.0, py), Pos2::new(px + 5.0, py)], Stroke::new(2.0, *col));
                p.line_segment([Pos2::new(px, py - 5.0), Pos2::new(px, py + 5.0)], Stroke::new(2.0, *col));
                tips.push((Pos2::new(px, py), 6.0, format!("{id} · plan bor")));
                lab(&p, id, px + 6.0, py + 10.0, false);
            }
        }
        // pergeseran batas domain (usulan pergeseran)
        if self.pt_on("str") {
            let su = self.pt_on("strus");
            for s2 in self.str_list_on() {
                let g = |k: &str| s2.j.get(k).and_then(|v| v.as_f64());
                let (Some(d), Some(ux), Some(uy), Some(zlo), Some(zhi)) = (g("dwP"), g("ux"), g("uy"), g("zlo"), g("zhi")) else { continue };
                if !s2.on || !self.st.gaya.kat_on(s2.kat_ef()) || (s2.usulan && !su) || h.rl < zlo || h.rl > zhi {
                    continue;
                }
                let hxp = (((if s2.l > 0.0 { s2.l } else { 60.0 }) / 2.0 * sc).clamp(20.0, 120.0)) as f32;
                let (tx, ty) = (-uy as f32, -ux as f32);
                let pc = Pos2::new(xf(s2.e), yf(s2.n));
                let pb = Pos2::new(xf(s2.e - ux * d / 2.0), yf(s2.n - uy * d / 2.0));
                let pa = Pos2::new(xf(s2.e + ux * d / 2.0), yf(s2.n + uy * d / 2.0));
                let col = c3(s2.col);
                let len = ((d * sc).clamp(18.0, 160.0)) as f32;
                let ex = Pos2::new(pc.x + ux as f32 * len, pc.y - uy as f32 * len);
                p.extend(egui::Shape::dashed_line(&[Pos2::new(pb.x - tx * hxp, pb.y - ty * hxp), Pos2::new(pb.x + tx * hxp, pb.y + ty * hxp)], Stroke::new(1.5, Color32::from_rgb(0x88, 0x87, 0x80)), 5.0, 4.0));
                let ln = [Pos2::new(pa.x - tx * hxp, pa.y - ty * hxp), Pos2::new(pa.x + tx * hxp, pa.y + ty * hxp)];
                if s2.usulan {
                    p.extend(egui::Shape::dashed_line(&ln, Stroke::new(2.2, col), 6.0, 3.0));
                } else {
                    p.line_segment(ln, Stroke::new(2.2, col));
                }
                p.line_segment([pc, ex], Stroke::new(2.0, col));
                let ang = (ex.y - pc.y).atan2(ex.x - pc.x);
                p.add(egui::Shape::convex_polygon(vec![ex, Pos2::new(ex.x - 10.0 * (ang - 0.45).cos(), ex.y - 10.0 * (ang - 0.45).sin()), Pos2::new(ex.x - 10.0 * (ang + 0.45).cos(), ex.y - 10.0 * (ang + 0.45).sin())], col, Stroke::NONE));
                let fx = |v: f64| oreworks::komposit::to_fixed_s(v, 0);
                let (dw, hi, lo) = (g("dw").unwrap_or(0.0), g("dwHi").unwrap_or(0.0), g("dwLo").unwrap_or(0.0));
                lab(&p, &format!("{}Δ {} m · atas {}{} / bawah {}{}", if s2.usulan { "? " } else { "" }, fx(dw.abs()), if hi >= 0.0 { "+" } else { "" }, fx(hi), if lo >= 0.0 { "+" } else { "" }, fx(lo)), ex.x + 5.0, ex.y - 4.0, true);
            }
        }
        // titik struktur
        let mut stp_leg: Vec<(String, Color32)> = Vec::new();
        if self.pt_on("stp") {
            for q in self.stp_list() {
                if !q.on || !self.st.gaya.kat_on(&q.kat) {
                    continue;
                }
                let (px, py) = (xf(q.e), yf(q.n));
                let col = hex_teks(&q.warna());
                gambar_glyph(&p, Pos2::new(px, py), &oreworks::struktur::glyph(&q.jenis, &q.kat, q.dip, q.dd, true), col);
                tips.push((Pos2::new(px, py), 8.0, format!("{} · {} {}", q.nm, q.jenis, q.fmt())));
                if !stp_leg.iter().any(|x| x.0 == q.jenis) {
                    stp_leg.push((q.jenis.clone(), col));
                }
            }
        }
        let kotak = |p: &egui::Painter, rr: Rect| {
            p.rect_filled(rr, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 237));
            p.rect_stroke(rr, 0.0, Stroke::new(1.0, Color32::from_rgb(0x1f, 0x2d, 0x6b)), egui::StrokeKind::Inside);
        };
        let navy = Color32::from_rgb(0x1f, 0x2d, 0x6b);
        if self.pt_on("judul") {
            let t1 = format!("Peta level RL {} · irisan ±{} m", oreworks::bor::js_angka(h.rl), oreworks::bor::js_angka(h.t));
            let t2 = format!("{} sampel · {}, anisotropi {}:1 searah azimut {}°", h.n, if h.mode == "dom" { "di dalam domain" } else { "interpolasi anomali" }, oreworks::bor::js_angka(h.rat), oreworks::bor::js_angka(h.az));
            let g1 = p.layout_no_wrap(t1, egui::FontId::proportional(15.0), navy);
            let g2 = p.layout_no_wrap(t2, egui::FontId::proportional(10.0), Color32::from_rgb(0x5b, 0x64, 0x78));
            let tw = g1.size().x.max(g2.size().x) + 20.0;
            let rr = Rect::from_min_size(Pos2::new(r.right() - tw - 12.0, r.top() + 10.0), egui::vec2(tw, 42.0));
            kotak(&p, rr);
            p.galley(Pos2::new(rr.left() + 10.0, rr.top() + 4.0), g1, navy);
            p.galley(Pos2::new(rr.left() + 10.0, rr.top() + 26.0), g2, navy);
        }
        if self.pt_on("utara") {
            let t3 = 110.0 / sc;
            let pw = 10f64.powf(t3.log10().floor());
            let sb = [5.0, 2.0, 1.0].iter().map(|m| m * pw).find(|v| *v <= t3).unwrap_or(pw);
            let bl = (sb * sc) as f32;
            let (x0, y0) = (r.left(), r.bottom());
            kotak(&p, Rect::from_min_size(Pos2::new(x0 + 12.0, y0 - 92.0), egui::vec2(130f32.max(bl + 30.0), 80.0)));
            p.add(egui::Shape::convex_polygon(vec![Pos2::new(x0 + 36.0, y0 - 84.0), Pos2::new(x0 + 44.0, y0 - 62.0), Pos2::new(x0 + 36.0, y0 - 67.0), Pos2::new(x0 + 28.0, y0 - 62.0)], Color32::from_gray(0x11), Stroke::NONE));
            p.text(Pos2::new(x0 + 32.0, y0 - 48.0), egui::Align2::LEFT_BOTTOM, "N", egui::FontId::proportional(12.0), Color32::from_gray(0x11));
            for i in 0..4 {
                p.rect_filled(Rect::from_min_size(Pos2::new(x0 + 22.0 + i as f32 * bl / 4.0, y0 - 36.0), egui::vec2(bl / 4.0, 5.0)), 0.0, if i % 2 == 1 { Color32::WHITE } else { Color32::from_gray(0x11) });
            }
            p.rect_stroke(Rect::from_min_size(Pos2::new(x0 + 22.0, y0 - 36.0), egui::vec2(bl, 5.0)), 0.0, Stroke::new(1.0, Color32::from_gray(0x11)), egui::StrokeKind::Inside);
            p.text(Pos2::new(x0 + 20.0, y0 - 20.0), egui::Align2::LEFT_BOTTOM, "0", egui::FontId::proportional(10.0), Color32::from_gray(0x11));
            p.text(Pos2::new(x0 + 22.0 + bl - 12.0, y0 - 20.0), egui::Align2::LEFT_BOTTOM, format!("{} m", oreworks::bor::js_angka(sb)), egui::FontId::proportional(10.0), Color32::from_gray(0x11));
        }
        if self.pt_on("leg") {
            // (jenis, teks, warna): h judul, c kotak warna, a arsir, l garis, o/g/e lubang, p plan, s titik struktur
            let mut it: Vec<(char, String, Color32)> = Vec::new();
            let fm = |v: f64| oreworks::komposit::angka_id(v, 3).trim_end_matches('0').trim_end_matches(',').to_string();
            it.push(('h', crate::ui_unsur::gt(&crate::ui_unsur::uns()), Color32::BLACK));
            let tk = [format!("< {}", fm(cls[0])), format!("{} – {}", fm(cls[0]), fm(cls[1])), format!("{} – {}", fm(cls[1]), fm(cls[2])), format!("{} – {}", fm(cls[2]), fm(cls[3])), format!("≥ {}", fm(cls[3]))];
            for (i, t) in tk.into_iter().enumerate() {
                it.push(('c', t, hx(pl::PTC[i])));
            }
            if self.pt_on("alt") && !h.cats.is_empty() {
                it.push(('h', format!("Alterasi {}", self.an.pt.p.alt), Color32::BLACK));
                for (i, k) in h.cats.iter().take(8).enumerate() {
                    it.push(('a', k.clone(), hx(pl::ACOL[i % 8])));
                }
            }
            if !stp_leg.is_empty() {
                it.push(('h', "Titik struktur".into(), Color32::BLACK));
                for (j, c) in stp_leg.iter().take(8) {
                    it.push(('s', j.clone(), *c));
                }
            }
            let mut wn: Vec<(String, Color32)> = Vec::new();
            for s2 in &c.cuts {
                let g = &c.gaya[s2.2];
                if jenis_on(g.2) && !off.contains(&g.0) && !wn.iter().any(|x| x.0 == g.0) {
                    wn.push((g.0.clone(), c3(g.1)));
                }
            }
            if !wn.is_empty() {
                it.push(('h', "Wireframe".into(), Color32::BLACK));
                for (n, c) in wn.into_iter().take(10) {
                    it.push(('l', n, c));
                }
            }
            if self.pt_on("lub") {
                it.push(('h', "Lubang".into(), Color32::BLACK));
                it.push(('o', "Eksplorasi menembus RL".into(), Color32::BLACK));
                it.push(('g', "GC menembus RL".into(), Color32::BLACK));
                it.push(('e', "Berakhir di irisan".into(), Color32::BLACK));
            }
            if self.pt_on("plan") && !c.plan.is_empty() {
                it.push(('p', "Plan bor".into(), Color32::from_rgb(0xd6, 0x24, 0x9f)));
            }
            let f = egui::FontId::proportional(10.0);
            let lwd = it.iter().map(|x| p.layout_no_wrap(x.1.clone(), f.clone(), Color32::BLACK).size().x).fold(0.0, f32::max) + 40.0;
            let lh = it.len() as f32 * 13.0 + 10.0;
            let rr = Rect::from_min_size(Pos2::new(r.right() - lwd - 12.0, r.bottom() - lh - 12.0), egui::vec2(lwd, lh));
            kotak(&p, rr);
            let mut yy = rr.top() + 8.0;
            let bx = rr.left() + 8.0;
            for (k, t, col) in &it {
                match k {
                    'h' => {
                        p.text(Pos2::new(bx, yy + 4.0), egui::Align2::LEFT_CENTER, t, egui::FontId::proportional(10.0), Color32::from_gray(0x11));
                        yy += 13.0;
                        continue;
                    }
                    'c' => {
                        p.rect_filled(Rect::from_min_size(Pos2::new(bx, yy - 2.0), egui::vec2(14.0, 9.0)), 0.0, *col);
                    }
                    'a' => {
                        for q in (0..14).step_by(4) {
                            p.line_segment([Pos2::new(bx + q as f32, yy + 7.0), Pos2::new(bx + q as f32 + 5.0, yy - 2.0)], Stroke::new(1.3, *col));
                        }
                    }
                    'l' => {
                        p.line_segment([Pos2::new(bx, yy + 3.0), Pos2::new(bx + 14.0, yy + 3.0)], Stroke::new(2.0, *col));
                    }
                    'o' => {
                        p.circle(Pos2::new(bx + 7.0, yy + 3.0), 4.0, Color32::WHITE, Stroke::new(1.5, Color32::from_gray(0x11)));
                    }
                    'g' => {
                        p.circle_filled(Pos2::new(bx + 7.0, yy + 3.0), 2.2, Color32::from_gray(0x33));
                    }
                    'e' => {
                        p.circle_stroke(Pos2::new(bx + 7.0, yy + 3.0), 3.0, Stroke::new(1.2, Color32::from_gray(0x22)));
                    }
                    'p' => {
                        p.line_segment([Pos2::new(bx + 2.0, yy + 3.0), Pos2::new(bx + 12.0, yy + 3.0)], Stroke::new(2.0, *col));
                        p.line_segment([Pos2::new(bx + 7.0, yy - 2.0), Pos2::new(bx + 7.0, yy + 8.0)], Stroke::new(2.0, *col));
                    }
                    _ => {
                        p.circle_filled(Pos2::new(bx + 7.0, yy + 3.0), 3.5, *col);
                    }
                }
                p.text(Pos2::new(bx + 20.0, yy + 3.0), egui::Align2::LEFT_CENTER, t, egui::FontId::proportional(10.0), Color32::from_gray(0x11));
                yy += 13.0;
            }
        }
        // tooltip
        if let Some(m) = resp.hover_pos() {
            let best = tips.iter().filter(|q| q.0.distance(m) <= q.1 + 3.0).min_by(|x, y| x.0.distance(m).total_cmp(&y.0.distance(m)));
            let e = cx + (m.x - r.center().x) as f64 / sc;
            let n = cy - (m.y - r.center().y) as f64 / sc;
            let i = ((e - h.x0) / h.res).floor();
            let j = ((n - h.y0) / h.res).floor();
            let ada = i >= 0.0 && j >= 0.0 && (i as usize) < h.nx && (j as usize) < h.ny;
            let k = if ada { j as usize * h.nx + i as usize } else { 0 };
            let v = if ada { h.v[k] as f64 } else { f64::NAN };
            let a = if ada { h.a[k].and_then(|x| h.cats.get(x as usize)) } else { None };
            let mut t = best.map(|b| format!("{}\n", b.2)).unwrap_or_default();
            t += &format!("E {} · N {}", oreworks::komposit::to_fixed_s(e, 1), oreworks::komposit::to_fixed_s(n, 1));
            if v.is_finite() {
                t += &format!("\n{} interpolasi {}{}", crate::ui_unsur::uns(), oreworks::komposit::to_fixed_s(v, 2).replace('.', ","), if crate::ui_unsur::uns() == "Au" { " g/t" } else { "" });
            }
            if let Some(a) = a {
                t += &format!(" · {a}");
            }
            resp.on_hover_text_at_pointer(t);
        }
    }
}

fn strip_ext(n: &str) -> &str {
    match n.rfind('.') {
        Some(i) if i > 0 => &n[..i],
        _ => n,
    }
}

/// gambar simbol `stpGlyph` (koordinat px, y ke bawah) di posisi c
fn gambar_glyph(p: &egui::Painter, c: Pos2, prim: &[oreworks::struktur::Prim], col: Color32) {
    use oreworks::struktur::Prim;
    let q = |a: &[f64; 2]| Pos2::new(c.x + a[0] as f32, c.y + a[1] as f32);
    for pr in prim {
        match pr {
            Prim::Garis(a, b, w, putus) => {
                if *putus {
                    p.extend(egui::Shape::dashed_line(&[q(a), q(b)], Stroke::new(*w as f32, col), 3.0, 2.0));
                } else {
                    p.line_segment([q(a), q(b)], Stroke::new(*w as f32, col));
                }
            }
            Prim::Isi(v) => {
                p.add(egui::Shape::convex_polygon(v.iter().map(q).collect(), col, Stroke::NONE));
            }
            Prim::Tepi(v, w) => {
                p.add(egui::Shape::closed_line(v.iter().map(q).collect(), Stroke::new(*w as f32, col)));
            }
            Prim::Lingkar(a, rr, w) => {
                p.circle_stroke(q(a), *rr as f32, Stroke::new(*w as f32, col));
            }
            Prim::Bulat(a, rr) => {
                p.circle_filled(q(a), *rr as f32, col);
            }
            Prim::Teks(a, t) => {
                p.text(q(a), egui::Align2::CENTER_CENTER, t, egui::FontId::proportional(9.0), col);
            }
        }
    }
}
