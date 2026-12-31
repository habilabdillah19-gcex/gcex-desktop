//! Tab "Dashboard geokimia" jendela Analisis (HTML `gdRender` dan panel-panelnya). Grafik digambar dalam
//! koordinat viewBox SVG HTML lalu diskalakan ke lebar panel.
use crate::{App, Kunci};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Stroke};
use oreworks::geokimia::{self as gk, gd_f, DataGd, Gd, ParamOx, Rasio};
use std::sync::Arc;

#[derive(Default)]
pub struct StateGd {
    pub g: Gd,
    pub px: ParamOx,
    pub c: Arc<DataGd>,
    sig: u64,
    pub l_oxb: bool,
    pub l_oxs: bool,
    rasio_teks: String,
    pesan: String,
    ox_a: String,
    ox_b: String,
}

const T9: Color32 = Color32::from_rgb(0x8a, 0x92, 0xa3);
const T10: Color32 = Color32::from_rgb(0x52, 0x59, 0x6a);
const NAVY: Color32 = Color32::from_rgb(0x1b, 0x2a, 0x4e);

fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn hexa(c: u32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied((c >> 16) as u8, (c >> 8) as u8, c as u8, a)
}

/// kanvas berkoordinat viewBox
struct Vb {
    p: egui::Painter,
    o: Pos2,
    s: f32,
}

impl Vb {
    fn baru(ui: &mut egui::Ui, w: f64, h: f64, maks: f32) -> (Vb, egui::Response) {
        let lebar = ui.available_width().min(maks).max(120.0);
        let s = lebar / w as f32;
        let (r, resp) = ui.allocate_exact_size(egui::vec2(lebar, h as f32 * s), egui::Sense::hover());
        let p = ui.painter_at(r.expand(2.0));
        (Vb { p, o: r.min, s }, resp)
    }
    /// sub-kanvas bergeser (dx, dy) satuan viewBox
    fn geser(&self, dx: f64, dy: f64) -> Vb {
        Vb { p: self.p.clone(), o: self.pt(dx, dy), s: self.s }
    }
    fn pt(&self, x: f64, y: f64) -> Pos2 {
        Pos2::new(self.o.x + x as f32 * self.s, self.o.y + y as f32 * self.s)
    }
    fn garis(&self, x1: f64, y1: f64, x2: f64, y2: f64, c: Color32, w: f32) {
        self.p.line_segment([self.pt(x1, y1), self.pt(x2, y2)], Stroke::new(w, c));
    }
    fn kotak(&self, x: f64, y: f64, w: f64, h: f64, isi: Color32, garis: Option<Color32>, rad: f32) {
        let r = Rect::from_min_max(self.pt(x, y), self.pt(x + w, y + h));
        self.p.rect_filled(r, rad * self.s, isi);
        if let Some(g) = garis {
            self.p.rect_stroke(r, rad * self.s, Stroke::new(1.0, g), egui::StrokeKind::Inside);
        }
    }
    /// teks gaya SVG (y = garis dasar); jangkar "start" / "middle" / "end"
    fn teks(&self, x: f64, y: f64, t: &str, jangkar: &str, ukuran: f32, c: Color32) {
        let a = match jangkar {
            "middle" => Align2::CENTER_BOTTOM,
            "end" => Align2::RIGHT_BOTTOM,
            _ => Align2::LEFT_BOTTOM,
        };
        let f = (ukuran * self.s).max(8.0);
        self.p.text(self.pt(x, y) + egui::vec2(0.0, f * 0.22), a, t, FontId::proportional(f), c);
    }
    fn teks_tegak(&self, x: f64, y: f64, t: &str, ukuran: f32, c: Color32) {
        let f = (ukuran * self.s).max(8.0);
        let g = self.p.layout_no_wrap(t.to_string(), FontId::proportional(f), c);
        let w = g.size().x;
        let h = g.size().y;
        let q = self.pt(x, y);
        self.p.add(egui::epaint::TextShape::new(Pos2::new(q.x - h / 2.0, q.y + w / 2.0), g, c).with_angle(-std::f32::consts::FRAC_PI_2));
    }
    fn titik(&self, x: f64, y: f64, r: f32, c: Color32) {
        self.p.circle_filled(self.pt(x, y), r * self.s, c);
    }
    fn jalur(&self, v: &[(f64, f64)], c: Color32, w: f32, putus: bool) {
        let pts: Vec<Pos2> = v.iter().map(|q| self.pt(q.0, q.1)).collect();
        if pts.len() < 2 {
            return;
        }
        if putus {
            self.p.extend(egui::Shape::dashed_line(&pts, Stroke::new(w, c), 5.0 * self.s, 3.0 * self.s));
        } else {
            self.p.add(egui::Shape::line(pts, Stroke::new(w, c)));
        }
    }
}

struct Ax {
    x: Box<dyn Fn(f64) -> f64>,
    y: Box<dyn Fn(f64) -> f64>,
}

/// `gdAxes`; `xtik` = tampilkan label tik X, `ytik` = tampilkan label tik Y
#[allow(clippy::too_many_arguments)]
fn sumbu(v: &Vb, w: f64, h: f64, pd: [f64; 4], xr: (f64, f64), yr: (f64, f64), xl: bool, yl: bool, xlab: &str, ylab: &str, yf: Option<&dyn Fn(f64) -> String>, xtik: bool, ytik: bool) -> Ax {
    let [l, t, r, b] = pd;
    let x = gk::skala(xr.0, xr.1, l, w - r, xl);
    let y = gk::skala(yr.0, yr.1, h - b, t, yl);
    for q in gk::tik(yr.0, yr.1, yl, 4) {
        let yy = y(q);
        v.garis(l, yy, w - r, yy, Color32::from_rgb(0xe9, 0xec, 0xf1), 1.0);
        if ytik {
            v.teks(l - 4.0, yy + 3.0, &yf.map(|f| f(q)).unwrap_or_else(|| gd_f(q, None)), "end", 9.5, T9);
        }
    }
    for q in gk::tik(xr.0, xr.1, xl, 4) {
        let xx = x(q);
        if xtik {
            v.garis(xx, t, xx, h - b, Color32::from_rgb(0xf1, 0xf3, 0xf7), 1.0);
            v.teks(xx, h - b + 12.0, &gd_f(q, None), "middle", 9.5, T9);
        }
    }
    v.kotak(l, t, w - l - r, h - t - b, Color32::TRANSPARENT, Some(Color32::from_rgb(0xd6, 0xdd, 0xe8)), 0.0);
    if !xlab.is_empty() {
        v.teks((l + w - r) / 2.0, h - 2.0, xlab, "middle", 10.5, T10);
    }
    if !ylab.is_empty() {
        v.teks_tegak(10.0, (t + h - b) / 2.0, ylab, 10.5, T10);
    }
    Ax { x: Box::new(x), y: Box::new(y) }
}

/// `gdBox`
fn kotak_box(v: &Vb, st: &gk::Stat, cx: f64, w: f64, col: u32, y: &dyn Fn(f64) -> f64) {
    v.garis(cx, y(st.p975), cx, y(st.p025), Color32::from_rgb(0x8a, 0x92, 0xa3), 1.0);
    let h = (y(st.p25) - y(st.p75)).max(2.0);
    v.kotak(cx - w / 2.0, y(st.p75), w, h, hexa(col, 0x33), Some(hex(col)), 3.0);
    v.garis(cx - w / 2.0, y(st.med), cx + w / 2.0, y(st.med), hex(col), 2.5);
    v.titik(cx, y(st.mean), 3.2, NAVY);
}

fn catatan(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).size(10.5).color(T9));
}

fn panel<S>(ui: &mut egui::Ui, n: u32, judul: &str, st: &mut S, ktrl: impl FnOnce(&mut egui::Ui, &mut S), isi: impl FnOnce(&mut egui::Ui, &mut S)) {
    egui::Frame::new().stroke(Stroke::new(1.0, Color32::from_rgb(0xe3, 0xe7, 0xee))).corner_radius(8.0).inner_margin(egui::Margin::symmetric(8, 6)).fill(Color32::WHITE).show(ui, |ui| {
        crate::tema::mode_kertas(ui);
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!(" {n} ")).size(11.0).color(Color32::from_rgb(0x15, 0x57, 0xc0)).background_color(Color32::from_rgb(0xe6, 0xf1, 0xfb)));
            ui.label(RichText::new(judul).strong().color(NAVY));
            ktrl(ui, st);
        });
        isi(ui, st);
    });
}

fn seg(ui: &mut egui::Ui, v: &mut String, op: &[(&str, &str)]) {
    for (k, t) in op {
        if ui.selectable_label(v == k, *t).clicked() {
            *v = k.to_string();
        }
    }
}

fn pilih(ui: &mut egui::Ui, id: &str, v: &mut String, op: &[(String, String)]) -> bool {
    let t = op.iter().find(|x| &x.0 == v).map(|x| x.1.clone()).unwrap_or_else(|| v.clone());
    let mut ubah = false;
    egui::ComboBox::from_id_salt(id).selected_text(t).width(110.0).show_ui(ui, |ui| {
        for (k, nm) in op {
            if ui.selectable_label(v == k, nm).clicked() && v != k {
                *v = k.clone();
                ubah = true;
            }
        }
    });
    ubah
}

fn op_el(el: &[String]) -> Vec<(String, String)> {
    el.iter().map(|e| (e.clone(), e.clone())).collect()
}

impl App {
    /// `gdData` (di-cache per tanda tangan data Analisis + pengaturan oksidasi)
    pub(crate) fn gd_hitung(&mut self) {
        let Some(p) = self.proj.clone() else { return };
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let sf: Vec<bool> = (0..p.permukaan.len()).map(|i| self.on_(Kunci::Permukaan(i))).collect();
        (self.an.versi, format!("{:?}", self.an.gd.px), sf).hash(&mut h);
        let s = h.finish() | 1;
        if s == self.an.gd.sig {
            return;
        }
        self.an.gd.sig = s;
        let onv: Vec<bool> = (0..p.dataset.len()).map(|i| self.on_(Kunci::Dataset(i))).collect();
        let dson = |i: usize| onv[i];
        let la = oreworks::ekspor::lubang_aktif(&p, &dson);
        let hs: Vec<oreworks::analisis::LubangA> = la.iter().map(|(h, _)| oreworks::analisis::LubangA::dari(h, h.au.clone())).collect();
        let mut fm: std::collections::HashMap<&str, bool> = std::collections::HashMap::new();
        for (i, d) in p.dataset.iter().enumerate() {
            if onv[i] {
                for h in &d.lubang {
                    fm.insert(h.id.as_str(), d.pemetaan);
                }
            }
        }
        let lg: Vec<gk::LubangGd> = hs.iter().map(|h| gk::LubangGd { h, fm: fm.get(h.id.as_str()).copied().unwrap_or(false) }).collect();
        let aa = oreworks::ekspor::interval_aktif(&p, &dson, |d| &d.ael);
        let ga = oreworks::ekspor::interval_aktif(&p, &dson, |d| &d.geo);
        let am = aa.into_iter().collect();
        let gm = ga.into_iter().collect();
        let icm = self.an.ic.iter().cloned().collect();
        let mut gcat = Vec::new();
        let mut dlx = Vec::new();
        for (i, d) in p.dataset.iter().enumerate() {
            if onv[i] {
                gcat.extend(d.gcat.iter().cloned());
                dlx.extend(d.dlx.iter().cloned());
            }
        }
        let dr = self.drape_sekarang();
        let tf = |e: f64, n: f64| dr.z_topo_min(e, n);
        let c = gk::data(&lg, &am, &gm, &icm, &gcat, &dlx, p.origin, &tf, &self.an.gd.px);
        let l0 = self.an.lapis.clone();
        self.an.lapis = Arc::new(oreworks::analisis::Lapis {
            oxb: c.ox.iter().map(|o| o.pb).collect(),
            oxs: c.ox.iter().filter_map(|o| o.pt).collect(),
            sig_ox: s,
            ..(*l0).clone()
        });
        self.an.gd.c = Arc::new(c);
    }

    pub(crate) fn gd_tulis(&mut self, ox: bool) {
        let gd = &self.an.gd;
        let c = gd.c.clone();
        if ox {
            let t = gk::csv_ox(&c.ox);
            self.gis_tulis("Batas_oksidasi_per_lubang.csv", t.as_bytes(), true);
        } else {
            let r = gk::saring(&c, &gd.g);
            let st: Vec<(String, gk::Stat)> = c.el.iter().filter_map(|&e| gk::stat_v(&gk::nilai(&c, &r, e, &gd.g)).map(|s| (c.nama[e].clone(), s))).collect();
            let t = gk::csv_stat(&st);
            self.gis_tulis("Statistik_geokimia.csv", t.as_bytes(), true);
        }
    }
}

/// isi tab; mengembalikan permintaan CSV (Some(false) = statistik, Some(true) = oksidasi) dan ubah-data (oksidasi)
pub(crate) fn tab_gd(ui: &mut egui::Ui, a: &mut crate::ui_analisis::StateAnalisis) -> Option<bool> {
    let mut csv = None;
    let az0 = a.az;
    let c = a.gd.c.clone();
    if c.s.is_empty() {
        ui.label(RichText::new("Belum ada sampel assay. Impor dataset bor (Collar, Survey, Assay, Geologi) lewat menu Data bor → Impor tabel, atau kirim channel ke dataset dari Pemetaan → 4 · Ekspor & layout.").color(T9));
        return None;
    }
    let s = &mut a.gd;
    let gkk = s.g.rapikan(&c);
    let el = c.el_nama();
    let rt = gk::rasio(&el, &s.g.cr);
    let r = gk::saring(&c, &s.g);
    let g = &mut s.g;
    // bilah filter
    egui::Frame::new().fill(Color32::from_rgb(0xf3, 0xf6, 0xfa)).stroke(Stroke::new(1.0, Color32::from_rgb(0xe3, 0xe7, 0xee))).corner_radius(8.0).inner_margin(egui::Margin::symmetric(8, 5)).show(ui, |ui| {
        crate::tema::mode_kertas(ui);
        ui.horizontal_wrapped(|ui| {
            let srcn: Vec<(String, String)> = [("all", "Semua sumber"), ("GC", "Grade control"), ("EXP", "Eksplorasi"), ("CH", "Channel sampling"), ("GCEXP", "Grade control + eksplorasi")].iter().map(|x| (x.0.to_string(), x.1.to_string())).collect();
            ui.label("Sumber");
            pilih(ui, "gd-src", &mut g.src, &srcn);
            ui.label("Kelompok");
            if pilih(ui, "gd-grp", &mut g.grp, &gkk.iter().map(|k| (k.to_string(), gk::grp_nm(k, &c, s.px.fill))).collect::<Vec<_>>()) {
                g.k_grp = g.grp.clone();
                g.sc = g.grp.clone();
            }
            ui.label("Domain");
            let mut od = vec![(String::new(), "Semua".to_string())];
            od.extend(c.doms.iter().map(|d| (d.clone(), d.clone())));
            pilih(ui, "gd-dom", &mut g.dom, &od);
            ui.label("Bench");
            let mut ob = vec![(String::new(), "Semua".to_string())];
            ob.extend(c.benches.iter().map(|b| (b.to_string(), b.to_string())));
            pilih(ui, "gd-bench", &mut g.bench, &ob);
            ui.label("Unsur");
            pilih(ui, "gd-el", &mut g.x_el, &op_el(&el));
            ui.checkbox(&mut g.log, "Log");
            ui.checkbox(&mut g.w, "Bobot panjang");
            ui.checkbox(&mut g.dl, "DL dihitung");
            if ui.button("⇩ CSV").on_hover_text("Ekspor statistik ke CSV").clicked() {
                csv = Some(false);
            }
        });
    });
    let g = &s.g;
    let xi = c.idx(&g.x_el).unwrap_or(c.el[0]);
    let vx = gk::nilai(&c, &r, xi, g);
    let sx = gk::stat_v(&vx);
    let nl: f64 = r.iter().map(|&i| c.s[i].l).sum();
    let mut ids: Vec<&str> = r.iter().map(|&i| c.s[i].id.as_str()).collect();
    ids.sort();
    ids.dedup();
    let ada: Vec<usize> = r.iter().copied().filter(|&i| !c.s[i].v[xi].is_nan()).collect();
    let at_dl = ada.iter().filter(|&&i| c.s[i].v[xi] <= c.dl[xi]).count() as f64 / ada.len().max(1) as f64 * 100.0;
    let u = gk::satuan(&g.x_el);
    let kp: [(&str, u32, u32, String, String); 6] = [
        ("⚗", 0xe6f1fb, 0x1557c0, "Sampel".into(), oreworks::analisis::ogf(r.len() as f64, 0)),
        ("↦", 0xe1f5ee, 0x0f6e56, "Panjang".into(), format!("{} m", gd_f(nl, Some(0)))),
        ("◎", 0xeeedfe, 0x534ab7, "Lubang / channel".into(), oreworks::analisis::ogf(ids.len() as f64, 0)),
        ("◆", 0xfaeeda, 0x854f0b, format!("{} rata2", g.x_el), sx.map(|s| format!("{} {u}", gd_f(s.mean, None))).unwrap_or("–".into())),
        ("✂", 0xfaece7, 0x993c1d, "Top-cut P97,5".into(), sx.map(|s| format!("{} {u}", gd_f(s.p975, None))).unwrap_or("–".into())),
        ("⚠", 0xfcebeb, 0xa32d2d, format!("{} = DL", g.x_el), format!("{} %", gd_f(at_dl, Some(0)))),
    ];
    ui.add_space(4.0);
    ui.columns(6, |cols| {
        for (i, k) in kp.iter().enumerate() {
            egui::Frame::new().fill(Color32::from_rgb(0xf6, 0xf8, 0xfb)).stroke(Stroke::new(1.0, Color32::from_rgb(0xe3, 0xe7, 0xee))).corner_radius(8.0).inner_margin(egui::Margin::symmetric(6, 4)).show(&mut cols[i], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(k.0).size(15.0).color(hex(k.2)).background_color(hex(k.1)));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&k.3).size(10.5).color(Color32::from_rgb(0x66, 0x70, 0x85)));
                        ui.label(RichText::new(&k.4).size(13.5).strong().color(NAVY));
                    });
                });
            });
        }
    });
    ui.add_space(4.0);
    let st: Vec<(String, gk::Stat)> = c.el.iter().filter_map(|&e| gk::stat_v(&gk::nilai(&c, &r, e, g)).map(|s| (c.nama[e].clone(), s))).collect();
    let mut stat = g.stat.clone();
    panel(
        ui,
        1,
        "Statistik deskriptif per unsur",
        &mut stat,
        |ui, stat| seg(ui, stat, &[("box", "Box plot"), ("bar", "Batang"), ("his", "Histogram"), ("tab", "Tabel")]),
        |ui, stat| {
            let mut g = g.clone();
            g.stat = stat.clone();
            p_stat(ui, &st, &c, &r, &g)
        },
    );
    s.g.stat = stat;
    ui.add_space(6.0);
    let mut cdl = s.g.cdl;
    let mut dist = s.g.dist.clone();
    ui.columns(2, |cols| {
        let g = &s.g;
        panel(
            &mut cols[0],
            2,
            "Korelasi antarunsur",
            &mut cdl,
            |ui, cdl| {
                ui.checkbox(cdl, "tanpa pasangan di DL").on_hover_text("Pasangan yang salah satu nilainya di batas deteksi tidak ikut dihitung");
                catatan(ui, "Spearman · n = jumlah pasangan · min 8");
            },
            |ui, cdl| {
                let mut g = g.clone();
                g.cdl = *cdl;
                p_korelasi(ui, &c, &r, &g)
            },
        );
        panel(&mut cols[1], 3, &format!("Distribusi {}", g.x_el), &mut dist, |ui, d| seg(ui, d, &[("his", "Histogram"), ("prob", "Probability")]), |ui, d| p_dist(ui, &vx, &g.x_el, g, d));
    });
    s.g.cdl = cdl;
    s.g.dist = dist;
    ui.add_space(6.0);
    // 4 profil vertikal
    let mut g2 = s.g.clone();
    let mut tambah = false;
    panel(
        ui,
        4,
        "Profil vertikal unsur dan rasio",
        &mut g2,
        |ui, g2: &mut Gd| {
            ui.label(RichText::new("sumbu").size(11.0).color(T10));
            let mut ax = if g2.pv_dt { "dt".to_string() } else { "rl".to_string() };
            pilih(ui, "gd-pvax", &mut ax, &[("rl".into(), "RL".into()), ("dt".into(), "Kedalaman dari topografi".into())]);
            g2.pv_dt = ax == "dt";
            ui.label(RichText::new("pita").size(11.0).color(T10));
            let mut b = oreworks::bor::js_angka(g2.pv_b);
            pilih(ui, "gd-pvb", &mut b, &[("2.5".into(), "2,5 m".into()), ("5".into(), "5 m".into()), ("10".into(), "10 m".into()), ("20".into(), "20 m".into())]);
            g2.pv_b = b.parse().unwrap_or(5.0);
            pilih(ui, "gd-pvs", &mut g2.pv_s, &[("mean".into(), "rata2 tertimbang".into()), ("med".into(), "median".into())]);
        },
        |ui, g2: &mut Gd| {
            ui.horizontal_wrapped(|ui| {
                let pe = g2.pv_e.get_or_insert_with(Vec::new);
                for e in &el {
                    let on = pe.contains(e);
                    if ui.selectable_label(on, e).clicked() {
                        if on { pe.retain(|x| x != e) } else { pe.push(e.clone()) }
                    }
                }
                catatan(ui, "rasio");
                let pr = g2.pv_r.get_or_insert_with(Vec::new);
                for x in &rt {
                    let on = pr.contains(&x.k);
                    if ui.selectable_label(on, &x.k).clicked() {
                        if on { pr.retain(|y| y != &x.k) } else { pr.push(x.k.clone()) }
                    }
                }
                ui.add(egui::TextEdit::singleline(&mut s.rasio_teks).hint_text("Ag/Au, (Pb+Zn)/Cu").desired_width(110.0));
                if ui.button("+ rasio sendiri").on_hover_text(format!("Contoh: Ag/Au · (Pb+Zn)/Cu · (Cu+Pb)/(Zn+Au)\nNama unsur: {}", el.join(", "))).clicked() {
                    tambah = true;
                }
                if !s.pesan.is_empty() {
                    ui.label(RichText::new(&s.pesan).color(Color32::from_rgb(0xc0, 0x39, 0x2b)));
                }
            });
            p_pv(ui, &c, &r, g2, &rt);
        },
    );
    if tambah {
        match rasio_sendiri(&s.rasio_teks, &el) {
            Ok(x) => {
                g2.cr.retain(|y| y.k != x.k);
                g2.pv_r.get_or_insert_with(Vec::new).push(x.k.clone());
                g2.cr.push(x);
                s.pesan.clear();
                s.rasio_teks.clear();
            }
            Err(e) => s.pesan = e.into(),
        }
    }
    s.g = g2;
    ui.add_space(6.0);
    let mut g2 = s.g.clone();
    ui.columns(2, |cols| {
        let mut bel = el.clone();
        bel.extend(rt.iter().map(|x| x.k.clone()));
        panel(
            &mut cols[0],
            5,
            "Profil per bench",
            &mut g2,
            |ui, g2: &mut Gd| {
                pilih(ui, "gd-bel", &mut g2.b_el, &op_el(&bel));
                ui.label(RichText::new("1 bench").size(11.0).color(T10));
                pilih(ui, "gd-bm", &mut g2.bm, &[("id".into(), "dari Hole_ID".into()), ("2.5".into(), "2,5 m".into()), ("5".into(), "5 m".into()), ("10".into(), "10 m".into())]);
            },
            |ui, g2: &mut Gd| p_bench(ui, &c, &r, g2, &rt),
        );
        let og: Vec<(String, String)> = gkk.iter().map(|k| (k.to_string(), gk::grp_nm(k, &c, s.px.fill).split(" (").next().unwrap_or("").to_string())).collect();
        panel(
            &mut cols[1],
            6,
            "Per kelompok",
            &mut g2,
            |ui, g2: &mut Gd| {
                pilih(ui, "gd-kel", &mut g2.k_el, &op_el(&el));
                pilih(ui, "gd-kgrp", &mut g2.k_grp, &og);
            },
            |ui, g2: &mut Gd| {
                p_kelompok(ui, &c, &r, g2);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(" 7 ").size(11.0).color(Color32::from_rgb(0x15, 0x57, 0xc0)).background_color(Color32::from_rgb(0xe6, 0xf1, 0xfb)));
                    ui.label(RichText::new("Scatter").strong().color(NAVY));
                    ui.label("X");
                    pilih(ui, "gd-sx", &mut g2.sx, &op_el(&el));
                    ui.label("Y");
                    pilih(ui, "gd-sy", &mut g2.sy, &op_el(&el));
                    ui.label("warna");
                    pilih(ui, "gd-sc", &mut g2.sc, &og);
                });
                p_sebar(ui, &c, &r, g2);
            },
        );
    });
    s.g = g2;
    ui.add_space(6.0);
    let mut g2 = s.g.clone();
    let x = a.og.x.clone();
    panel(
        ui,
        8,
        &format!("Ringkasan per {}", match g2.sum_by.as_str() { "dom" => "domain", "lith" => "litologi", _ => "alterasi" }),
        &mut g2,
        |ui, g2: &mut Gd| {
            seg(ui, &mut g2.sum_by, &[("dom", "Domain"), ("lith", "Litologi"), ("alt", "Alterasi")]);
            pilih(ui, "gd-sel", &mut g2.sum_el, &op_el(&el));
            pilih(ui, "gd-sv", &mut g2.sum_v, &[("med".into(), "Median".into()), ("mean".into(), "Rata2 tertimbang".into())]);
        },
        |ui, g2: &mut Gd| p_ringkas(ui, &c, &r, g2, &x),
    );
    let s = &mut a.gd;
    s.g = g2;
    ui.add_space(6.0);
    let mut st9 = (s.px.clone(), s.g.ox_ax.clone());
    let sxn = c.sx.map(|i| c.nama[i].clone());
    panel(
        ui,
        9,
        &format!("Batas oksidasi per lubang{}", sxn.as_ref().map(|x| format!(" (dari {x})")).unwrap_or_default()),
        &mut st9,
        |ui, (px, ox_ax)| {
            ui.label(RichText::new("sumber").size(11.0).color(T10));
            if pilih(ui, "gd-oxsrc", &mut px.src, &[(String::new(), "(pilih)".into()), ("sxs".into(), "SxS".into()), ("ts".into(), "Total Sulphur".into())]) {
                px.a = None;
                px.b = None;
                px.col = if px.src.is_empty() { String::new() } else { el.iter().find(|e| gk::ox_re(&px.src, e)).cloned().unwrap_or_default() };
                s.ox_a.clear();
                s.ox_b.clear();
            }
            if !px.src.is_empty() {
                ui.label(RichText::new("kolom").size(11.0).color(T10));
                let mut oc = vec![(String::new(), "(pilih)".to_string())];
                oc.extend(op_el(&el));
                pilih(ui, "gd-oxcol", &mut px.col, &oc);
                let (da, db) = (px_def(px, true), px_def(px, false));
                for (lbl, t, v, def) in [("oksida <", &mut s.ox_a, &mut px.a, da), ("sulfida >", &mut s.ox_b, &mut px.b, db)] {
                    ui.label(RichText::new(lbl).size(11.0).color(T10));
                    if t.is_empty() {
                        *t = gd_f(def, None);
                    }
                    let rr = ui.add(egui::TextEdit::singleline(t).desired_width(42.0));
                    if rr.lost_focus() {
                        let x = oreworks::saring::js_angka(&t.replace(',', "."));
                        *v = x.is_finite().then_some(x);
                        t.clear();
                    }
                    ui.label("%");
                }
            }
            ui.label(RichText::new("sumbu X").size(11.0).color(T10));
            pilih(ui, "gd-oxax", ox_ax, &[("auto".into(), "Otomatis".into()), ("E".into(), "Easting".into()), ("N".into(), "Northing".into()), ("st".into(), "Azimut Analisis".into())]);
            ui.checkbox(&mut px.fill, format!("isi sampel tanpa {} dari batas lubang", sxn.clone().unwrap_or("data belerang".into()))).on_hover_text("Sampel tanpa SxS memakai zona dari batas lubangnya (untuk kelompok Oksidasi)");
            if ui.small_button("⇩ CSV").clicked() {
                csv = Some(true);
            }
        },
        |ui, (px, ox_ax)| p_ox(ui, &c, &r, px, ox_ax, az0),
    );
    let (px, ox_ax) = st9;
    let s = &mut a.gd;
    s.g.ox_ax = ox_ax;
    s.px = px;
    let g = &a.gd.g;
    let sxn2 = c.sx.map(|i| c.nama[i].clone());
    catatan(
        ui,
        &format!(
            "Sumber: {} · {} · {}{}",
            match g.src.as_str() { "GC" => "Grade control", "EXP" => "Eksplorasi", "CH" => "Channel sampling", "GCEXP" => "Grade control + eksplorasi", _ => "Semua sumber" },
            if g.w { "tertimbang panjang sampel" } else { "per sampel" },
            if g.dl { "nilai DL dihitung" } else { "nilai di batas deteksi dikeluarkan" },
            match &sxn2 {
                Some(x) => format!(" · oksidasi dari {}", ox_txt(x, &a.gd.px)),
                None => " · batas oksidasi: sumber belum dipilih".into(),
            }
        ),
    );
    csv
}

fn px_def(px: &ParamOx, a: bool) -> f64 {
    if a { px.oa() } else { px.ob() }
}

/// `gdOxTxt`
fn ox_txt(c: &str, px: &ParamOx) -> String {
    let (a, b) = (gd_f(px.oa(), None), gd_f(px.ob(), None));
    format!("{c}: < {a} % Oksida · {}> {b} % Sulfida", if px.oa() < px.ob() { format!("{a}–{b} % Transisi · ") } else { String::new() })
}

/// rasio sendiri: "Ag/Au", "(Pb+Zn)/Cu", "(Cu+Pb)/(Zn+Au)"
fn rasio_sendiri(t: &str, el: &[String]) -> Result<Rasio, &'static str> {
    let re = regex::Regex::new(r"^\s*\(?([^()/]+)\)?\s*/\s*\(?([^()/]+)\)?\s*$").unwrap();
    let Some(m) = re.captures(t) else { return Err("Format tidak dikenali.") };
    let pick = |x: &str| -> Vec<Option<String>> {
        x.split('+')
            .map(|s| s.trim().to_lowercase())
            .map(|s| el.iter().find(|e| e.to_lowercase() == s).or_else(|| el.iter().find(|e| e.to_lowercase().starts_with(&s))).cloned())
            .collect()
    };
    let (nu, de) = (pick(&m[1]), pick(&m[2]));
    if nu.iter().chain(de.iter()).any(|x| x.is_none()) {
        return Err("Unsur tidak ditemukan.");
    }
    let nu: Vec<String> = nu.into_iter().flatten().collect();
    let de: Vec<String> = de.into_iter().flatten().collect();
    let k = format!("{}/{}", if nu.len() > 1 { format!("({})", nu.join("+")) } else { nu[0].clone() }, if de.len() > 1 { format!("({})", de.join("+")) } else { de[0].clone() });
    Ok(if de.len() > 1 { Rasio { k, num: nu, den: None, dens: Some(de) } } else { Rasio { k, num: nu, den: Some(de[0].clone()), dens: None } })
}

fn p_stat(ui: &mut egui::Ui, st: &[(String, gk::Stat)], c: &DataGd, r: &[usize], g: &Gd) {
    if st.is_empty() {
        catatan(ui, "Tidak ada nilai.");
        return;
    }
    if g.stat == "tab" {
        egui::Grid::new("gdtb").striped(true).spacing([12.0, 3.0]).show(ui, |ui| {
            for h in ["Unsur", "n", "Panjang (m)", "Min", "P25", "Median", "Rata2", "P75", "P97,5", "Maks", "SD", "CV"] {
                ui.label(RichText::new(h).strong().size(11.0));
            }
            ui.end_row();
            for (e, s) in st {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("■").color(hex(gk::warna_unsur(e))));
                    ui.label(gk::nama_unsur(e));
                });
                ui.label(oreworks::analisis::ogf(s.n as f64, 0));
                ui.label(gd_f(s.l, Some(0)));
                for k in ["min", "p25", "med", "mean", "p75", "p975", "max", "sd"] {
                    ui.label(gd_f(s.ambil(k), None));
                }
                ui.label(gd_f(s.cv, Some(2)));
                ui.end_row();
            }
        });
        return;
    }
    let n = st.len().min(8);
    let w = (880 / n).max(110) as f64;
    let cells = &st[..n];
    let tw = n as f64 * w + 8.0;
    if g.stat == "box" {
        let (v, _) = Vb::baru(ui, tw, 152.0, 900.0);
        for (i, (e, s)) in cells.iter().enumerate() {
            let x0 = 4.0 + i as f64 * w;
            let ww = w - 8.0;
            let lg = g.log && s.min > 0.0;
            let lo = if lg { s.p025.max(1e-6) } else { s.min };
            let hi = if s.p975 > lo { s.p975 } else { s.max };
            let y = gk::skala(lo, hi, 120.0, 16.0, lg);
            let cx = x0 + ww / 2.0;
            let col = gk::warna_unsur(e);
            v.kotak(x0, 6.0, ww, 124.0, hexa(col, 0x0d), Some(hexa(col, 0x40)), 6.0);
            kotak_box(&v, s, cx, 32f64.min(ww * 0.3), col, &y);
            v.teks(cx + 18.0, y(s.mean) + 3.0, &gd_f(s.mean, None), "start", 9.5, T9);
            v.teks(x0 + 4.0, 17.0, &gd_f(hi, None), "start", 9.5, T9);
            v.teks(x0 + 4.0, 126.0, &gd_f(lo, None), "start", 9.5, T9);
            v.teks(cx, 146.0, &format!("{} · n {}", gk::nama_unsur(e), oreworks::analisis::ogf(s.n as f64, 0)), "middle", 10.5, T10);
        }
        catatan(ui, &format!("box P25–P75 · garis = median · ujung P2,5–P97,5 · titik gelap = rata-rata{}{}", if g.w { " tertimbang" } else { "" }, if st.len() > 8 { format!(" · {} unsur lain ada di Tabel", st.len() - 8) } else { String::new() }));
        return;
    }
    if g.stat == "bar" {
        let (v, _) = Vb::baru(ui, tw, 152.0, 900.0);
        for (i, (e, s)) in cells.iter().enumerate() {
            let x0 = 4.0 + i as f64 * w;
            let ww = w - 8.0;
            let col = gk::warna_unsur(e);
            let vv = [s.med, s.mean, s.p975];
            let lg = g.log && s.min > 0.0;
            let mx = vv.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let lo = if lg { (vv.iter().cloned().fold(f64::INFINITY, f64::min) / 3.0).max(1e-6) } else { 0.0 };
            let y = gk::skala(lo, mx * 1.15, 120.0, 16.0, lg);
            let bw = (ww - 24.0) / 3.0;
            v.kotak(x0, 6.0, ww, 124.0, hexa(col, 0x0d), Some(hexa(col, 0x40)), 6.0);
            for (j, x) in vv.iter().enumerate() {
                let xx = x0 + 12.0 + j as f64 * bw;
                let yy = y(*x);
                v.kotak(xx + 2.0, yy, bw - 4.0, (120.0 - yy).max(1.0), hexa(col, [89, 166, 255][j]), None, 3.0);
                v.teks(xx + bw / 2.0, yy - 3.0, &gd_f(*x, None), "middle", 9.5, T9);
            }
            v.teks(x0 + ww / 2.0, 146.0, &gk::nama_unsur(e), "middle", 10.5, T10);
        }
        catatan(ui, "batang: median · rata-rata · P97,5 (terang → gelap)");
        return;
    }
    let (v, _) = Vb::baru(ui, tw, 156.0, 900.0);
    for (i, (e, s)) in cells.iter().enumerate() {
        let x0 = 4.0 + i as f64 * w;
        let ww = w - 8.0;
        let col = gk::warna_unsur(e);
        let ei = c.idx(e).unwrap();
        let vs = gk::nilai(c, r, ei, g);
        let lg = g.log && s.min > 0.0;
        let (lo, hi) = (s.min, s.max);
        let nb = 12usize;
        let mut bins = vec![0.0; nb];
        let sc = gk::skala(lo, hi, 0.0, nb as f64 - 1e-9, lg);
        for q in &vs {
            let b = (sc(q.0).floor().max(0.0) as usize).min(nb - 1);
            bins[b] += q.1;
        }
        let mx = bins.iter().cloned().fold(0.0, f64::max);
        let mx = if mx > 0.0 { mx } else { 1.0 };
        let bw = (ww - 12.0) / nb as f64;
        v.kotak(x0, 6.0, ww, 124.0, hexa(col, 0x0d), Some(hexa(col, 0x40)), 6.0);
        for (j, b) in bins.iter().enumerate() {
            let hh = b / mx * 100.0;
            v.kotak(x0 + 6.0 + j as f64 * bw + 0.5, 120.0 - hh, bw - 1.0, hh, hex(col), None, 1.0);
        }
        v.teks(x0 + 4.0, 140.0, &gd_f(lo, None), "start", 9.5, T9);
        v.teks(x0 + ww - 4.0, 140.0, &gd_f(hi, None), "end", 9.5, T9);
        v.teks(x0 + ww / 2.0, 152.0, &format!("{e}{}", if lg { " (log)" } else { "" }), "middle", 10.5, T10);
    }
}

fn p_korelasi(ui: &mut egui::Ui, c: &DataGd, r: &[usize], g: &Gd) {
    let ce: Vec<usize> = c.el.iter().take(10).copied().collect();
    let n = ce.len();
    let w = ui.available_width();
    let cw = (w - 46.0) / n as f32;
    let rh = 30.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 20.0 + rh * n as f32), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let pendek = |e: &str| if e.chars().count() > 7 { e.chars().take(6).collect::<String>() + "…" } else { e.to_string() };
    for (j, &b) in ce.iter().enumerate() {
        p.text(Pos2::new(rect.left() + 46.0 + cw * (j as f32 + 0.5), rect.top() + 10.0), Align2::CENTER_CENTER, pendek(&c.nama[b]), FontId::proportional(10.5), T10);
    }
    let mut tip = None;
    for (i, &a) in ce.iter().enumerate() {
        let y0 = rect.top() + 20.0 + rh * i as f32;
        p.text(Pos2::new(rect.left() + 2.0, y0 + rh / 2.0), Align2::LEFT_CENTER, pendek(&c.nama[a]), FontId::proportional(10.5), T10);
        for (j, &b) in ce.iter().enumerate() {
            let (rr, np) = gk::spearman(c, r, a, b, g.cdl);
            let cell = Rect::from_min_size(Pos2::new(rect.left() + 46.0 + cw * j as f32 + 1.0, y0 + 1.0), egui::vec2(cw - 2.0, rh - 2.0));
            let v = if rr.is_finite() { rr } else { 0.0 };
            let al = v.abs();
            let bg = if rr.is_finite() {
                let (cr, cg, cb) = if v >= 0.0 { (31, 111, 235) } else { (227, 73, 72) };
                Color32::from_rgba_unmultiplied(cr, cg, cb, ((0.06 + al * 0.85) * 255.0) as u8)
            } else {
                Color32::from_rgb(0xf3, 0xf5, 0xf9)
            };
            p.rect_filled(cell, 4.0, bg);
            let fg = if al > 0.5 { Color32::WHITE } else { Color32::from_rgb(0x1d, 0x24, 0x33) };
            p.text(cell.center() - egui::vec2(0.0, 5.0), Align2::CENTER_CENTER, if rr.is_finite() { gd_f(rr, Some(2)) } else { "–".into() }, FontId::proportional(10.5), fg);
            p.text(cell.center() + egui::vec2(0.0, 7.0), Align2::CENTER_CENTER, format!("n {}", oreworks::analisis::ogf(np as f64, 0)), FontId::proportional(8.5), fg.gamma_multiply(0.85));
            if resp.hover_pos().is_some_and(|h| cell.contains(h)) {
                tip = Some(format!("{} – {} · {} pasang", c.nama[a], c.nama[b], oreworks::analisis::ogf(np as f64, 0)));
            }
        }
    }
    if let Some(t) = tip {
        resp.on_hover_text(t);
    }
}

fn p_dist(ui: &mut egui::Ui, vs: &[(f64, f64, usize)], e: &str, g: &Gd, mode: &str) {
    if vs.len() < 3 {
        catatan(ui, "Data terlalu sedikit.");
        return;
    }
    let (w, h) = (440.0, 200.0);
    let lg = g.log && vs.iter().all(|v| v.0 > 0.0);
    let col = gk::warna_unsur(e);
    let (v, _) = Vb::baru(ui, w, h, 520.0);
    if mode == "his" {
        let xs: Vec<f64> = vs.iter().map(|v| v.0).collect();
        let (lo, hi) = gk::rentang(&xs, lg);
        let nb = 24usize;
        let mut b = vec![0.0; nb];
        let sc = gk::skala(lo, hi, 0.0, nb as f64 - 1e-9, lg);
        for q in vs {
            b[(sc(q.0).floor().max(0.0) as usize).min(nb - 1)] += q.1;
        }
        let tot: f64 = b.iter().sum::<f64>();
        let tot = if tot != 0.0 { tot } else { 1.0 };
        let mx = b.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let ax = sumbu(&v, w, h, [44.0, 8.0, 10.0, 30.0], (lo, hi), (0.0, mx * 1.08), lg, false, &format!("{}{}", gk::nama_unsur(e), if lg { " · log" } else { "" }), if g.w { "panjang (m)" } else { "n" }, None, true, true);
        let bw = (w - 54.0) / nb as f64;
        let mut cum = 0.0;
        let mut pl = Vec::new();
        for (j, c) in b.iter().enumerate() {
            let y = (ax.y)(*c);
            v.kotak(44.0 + j as f64 * bw + 0.5, y, bw - 1.0, h - 30.0 - y, hex(col), None, 1.0);
            cum += c;
            pl.push((44.0 + (j + 1) as f64 * bw, h - 30.0 - (cum / tot) * (h - 38.0)));
        }
        v.jalur(&pl, NAVY, 1.6, false);
        catatan(ui, "garis gelap = kumulatif (0–100 %)");
        return;
    }
    let pts = gk::prob(vs);
    let (ylo, yhi) = gk::rentang(&pts.iter().map(|p| p.1).collect::<Vec<_>>(), lg);
    let ax = sumbu(&v, w, h, [44.0, 8.0, 10.0, 30.0], (-3.5, 3.5), (ylo, yhi), false, lg, "z normal (kumulatif)", &gk::nama_unsur(e), None, true, true);
    for (z, t) in [(-1.96, "2,5%"), (0.0, "50%"), (1.96, "97,5%")] {
        let x = (ax.x)(z);
        v.jalur(&[(x, 8.0), (x, h - 30.0)], Color32::from_rgb(0xc9, 0xd3, 0xe1), 1.0, true);
        v.teks(x + 3.0, 18.0, t, "start", 9.5, T9);
    }
    let pl: Vec<(f64, f64)> = pts.iter().map(|p| ((ax.x)(p.0.clamp(-3.5, 3.5)), (ax.y)(p.1))).collect();
    v.jalur(&pl, hex(col), 2.0, false);
    catatan(ui, "patahan kemiringan = batas populasi (dasar cut-off / top-cut)");
}

fn p_pv(ui: &mut egui::Ui, c: &DataGd, r: &[usize], g: &Gd, rt: &[Rasio]) {
    let (bands, ser) = gk::pv(c, r, g, rt);
    if ser.is_empty() {
        catatan(ui, "Pilih unsur atau rasio.");
        return;
    }
    if bands.is_empty() {
        return;
    }
    let bw = if g.pv_b > 0.0 { g.pv_b } else { 5.0 };
    let yr = (bands[0], bands[bands.len() - 1] + bw);
    let n = ser.len();
    let cols = n.min(6);
    let nb = n.div_ceil(cols);
    let (wc, h, th) = (200.0, 230.0, 18.0);
    let (vb, resp) = Vb::baru(ui, cols as f64 * wc, nb as f64 * (h + th + 6.0), 1300.0);
    let mut tip = None;
    for (i, sp) in ser.iter().enumerate() {
        let v = vb.geser((i % cols) as f64 * wc, (i / cols) as f64 * (h + th + 6.0));
        let col = if sp.rasio { 0xe87ba4 } else { gk::warna_unsur(&sp.k) };
        v.kotak(2.0, 0.0, wc - 4.0, h + th, hexa(col, 0x0d), None, 6.0);
        v.teks(wc / 2.0, 13.0, &if sp.rasio { sp.k.clone() } else { gk::nama_unsur(&sp.k) }, "middle", 11.0, NAVY);
        let v = v.geser(0.0, th);
        let lg = g.log && sp.pts.iter().all(|p| p.0 > 0.0);
        let (lo, hi) = gk::rentang(&sp.pts.iter().map(|p| p.0).collect::<Vec<_>>(), lg);
        let pertama = i % cols == 0;
        let yf = |q: f64| if g.pv_dt { gd_f(-q, None) } else { gd_f(q, None) };
        let ax = sumbu(&v, wc, h, [if pertama { 36.0 } else { 14.0 }, 6.0, 14.0, 26.0], (lo, hi), yr, lg, false, "", if pertama { if g.pv_dt { "Kedalaman (m)" } else { "RL (m)" } } else { "" }, Some(&yf), true, pertama);
        let pl: Vec<(f64, f64)> = sp.pts.iter().map(|p| ((ax.x)(p.0), (ax.y)(p.1))).collect();
        v.jalur(&pl, hex(col), 2.0, sp.rasio);
        for (q, p) in pl.iter().zip(&sp.pts) {
            v.titik(q.0, q.1, 2.6, hex(col));
            if resp.hover_pos().is_some_and(|hp| hp.distance(v.pt(q.0, q.1)) < 6.0) {
                tip = Some(format!("{} · {} · {} · n {}", sp.k, if g.pv_dt { format!("Kedalaman {}", gd_f(-p.1, Some(1))) } else { format!("RL {}", gd_f(p.1, Some(1))) }, gd_f(p.0, None), p.2));
            }
        }
    }
    if let Some(t) = tip {
        resp.on_hover_text(t);
    }
    if g.pv_dt {
        catatan(ui, "Kedalaman vertikal di bawah topografi aktif; di luar topografi (atau tanpa topografi) dipakai RL collar.");
    }
}

fn p_bench(ui: &mut egui::Ui, c: &DataGd, r: &[usize], g: &Gd, rt: &[Rasio]) {
    let (rows, auto, bs) = gk::bench(c, r, g, rt);
    if rows.is_empty() {
        catatan(ui, "Bench tidak terbaca dari Hole_ID (pola _RL_). Pilih \"1 bench\" = interval meter.");
        return;
    }
    let w = 420.0;
    let rh = (300.0 / rows.len() as f64).clamp(14.0, 22.0);
    let h = rows.len() as f64 * rh + 52.0;
    let mx = rows.iter().map(|r| r.1).filter(|x| x.is_finite()).fold(1e-9, f64::max);
    let mn = rows.iter().map(|r| r.2).max().unwrap_or(1) as f64;
    let x = gk::skala(0.0, mx * 1.1, 52.0, w - 12.0, false);
    let xn = gk::skala(0.0, mn * 1.1, 52.0, w - 12.0, false);
    let (v, resp) = Vb::baru(ui, w, h, 520.0);
    for t in gk::tik(0.0, mx * 1.1, false, 4) {
        v.garis(x(t), 24.0, x(t), h - 26.0, Color32::from_rgb(0xe9, 0xec, 0xf1), 1.0);
        v.teks(x(t), 18.0, &gd_f(t, None), "middle", 9.5, T9);
    }
    for t in gk::tik(0.0, mn * 1.1, false, 4) {
        v.teks(xn(t), h - 14.0, &gd_f(t, Some(0)), "middle", 9.5, T9);
    }
    let col = gk::warna_unsur(&g.b_el);
    let mut pl = Vec::new();
    let mut tip = None;
    for (i, rw) in rows.iter().enumerate() {
        let y = 26.0 + i as f64 * rh + rh / 2.0;
        v.kotak(52.0, y - rh * 0.33, (xn(rw.2 as f64) - 52.0).max(0.0), rh * 0.66, Color32::from_rgb(0xdf, 0xe5, 0xee), None, 2.0);
        v.teks(46.0, y + 3.0, &gd_f(rw.0, Some(if bs != 0.0 && bs % 1.0 != 0.0 { 1 } else { 0 })), "end", 9.5, T9);
        if rw.1.is_finite() {
            pl.push((x(rw.1), y));
            if resp.hover_pos().is_some_and(|h| (h.y - v.pt(0.0, y).y).abs() < (rh as f32 * v.s) / 2.0) {
                tip = Some(format!("bench {} · {} · n {}", gd_f(rw.0, None), gd_f(rw.1, None), rw.2));
            }
        }
    }
    v.jalur(&pl, hex(col), 2.0, false);
    for q in &pl {
        v.titik(q.0, q.1, 3.0, hex(col));
    }
    v.teks((52.0 + w - 12.0) / 2.0, 8.0, &format!("{} rata-rata{}", g.b_el, if g.w { " tertimbang" } else { "" }), "middle", 10.5, T10);
    v.teks((52.0 + w - 12.0) / 2.0, h - 2.0, "n sampel (batang abu)", "middle", 10.5, T10);
    v.teks_tegak(10.0, h / 2.0, "Bench (RL)", 10.5, T10);
    if let Some(t) = tip {
        resp.on_hover_text(t);
    }
    if auto {
        catatan(ui, "Hole_ID tidak memuat RL bench (pola _RL_) → dipakai 1 bench = 5 m dari elevasi sampel.");
    }
}

fn p_kelompok(ui: &mut egui::Ui, c: &DataGd, r: &[usize], g: &Gd) {
    let st = gk::kelompok(c, r, g);
    if st.is_empty() {
        catatan(ui, "Tidak ada data kelompok.");
        return;
    }
    let lg = g.log && st.iter().all(|s| s.1.min > 0.0);
    let (lo, hi) = gk::rentang(&st.iter().flat_map(|s| [s.1.p025, s.1.p975]).collect::<Vec<_>>(), lg);
    let (w, h) = (440.0, 190.0);
    let (v, _) = Vb::baru(ui, w, h, 520.0);
    let ax = sumbu(&v, w, h, [44.0, 8.0, 8.0, 34.0], (0.0, st.len() as f64), (lo, hi), false, lg, "", &gk::nama_unsur(&g.k_el), None, false, true);
    for (i, (k, t)) in st.iter().enumerate() {
        let cx = (ax.x)(i as f64 + 0.5);
        let col = gk::GDP[i % gk::GDP.len()];
        kotak_box(&v, t, cx, 30f64.min((w - 60.0) / st.len() as f64 * 0.5), col, &ax.y);
        let kk = if k.chars().count() > 12 { k.chars().take(11).collect::<String>() + "…" } else { k.clone() };
        v.teks(cx, h - 20.0, &kk, "middle", 10.5, T10);
        v.teks(cx, h - 8.0, &format!("n {}", t.n), "middle", 9.5, T9);
    }
}

fn p_sebar(ui: &mut egui::Ui, c: &DataGd, r: &[usize], g: &Gd) {
    let (pts, gs, rr) = gk::sebar(c, r, g);
    if pts.len() < 3 {
        catatan(ui, &format!("Pasangan {}–{} terlalu sedikit.", g.sx, g.sy));
        return;
    }
    let lg = g.log && pts.iter().all(|p| p.0 > 0.0 && p.1 > 0.0);
    ui.horizontal_wrapped(|ui| {
        for (i, k) in gs.iter().take(8).enumerate() {
            ui.label(RichText::new(format!("{} {k}", ["●", "■", "▲"][i % 3])).size(11.0).color(hex(gk::GDP[i % gk::GDP.len()])));
        }
        ui.label(RichText::new(format!("r Spearman = {} · n {}", gd_f(rr, Some(2)), oreworks::analisis::ogf(pts.len() as f64, 0))).size(11.0));
    });
    let (w, h) = (440.0, 200.0);
    let (v, _) = Vb::baru(ui, w, h, 520.0);
    let xr = gk::rentang(&pts.iter().map(|p| p.0).collect::<Vec<_>>(), lg);
    let yr = gk::rentang(&pts.iter().map(|p| p.1).collect::<Vec<_>>(), lg);
    let ax = sumbu(&v, w, h, [44.0, 8.0, 10.0, 30.0], xr, yr, lg, lg, &gk::nama_unsur(&g.sx), &gk::nama_unsur(&g.sy), None, true, true);
    let st = (pts.len() / 1500).max(1);
    for p in pts.iter().step_by(st) {
        let col = hexa(gk::GDP[p.2 % gk::GDP.len()], 191);
        let (px, py) = ((ax.x)(p.0), (ax.y)(p.1));
        match p.2 % 3 {
            0 => v.titik(px, py, 2.4, col),
            1 => v.kotak(px - 2.2, py - 2.2, 4.4, 4.4, col, None, 0.0),
            _ => {
                v.p.add(egui::Shape::convex_polygon(vec![v.pt(px, py - 2.8), v.pt(px + 2.6, py + 1.8), v.pt(px - 2.6, py + 1.8)], col, Stroke::NONE));
            }
        }
    }
}

fn p_ringkas(ui: &mut egui::Ui, c: &DataGd, r: &[usize], g: &Gd, x: &[oreworks::analisis::Intercept]) {
    let Some((cats, ser, _)) = gk::ringkas(c, r, g, x) else {
        catatan(ui, "Belum ada intercept domain. Atur sumber domain di tab Domain (wireframe / kolom geologi), lalu klik Hitung ulang sekarang.");
        return;
    };
    let (w, h, th) = (210.0, 180.0, 18.0);
    let (vb, resp) = Vb::baru(ui, w * ser.len() as f64, h + th, 1000.0);
    let mut tip = None;
    for (si, (t, col, vals)) in ser.iter().enumerate() {
        let v = vb.geser(si as f64 * w, 0.0);
        v.teks(w / 2.0, 13.0, t, "middle", 11.0, NAVY);
        let v = v.geser(0.0, th);
        let mx = vals.iter().cloned().filter(|v| v.is_finite()).fold(1e-9, f64::max);
        let ax = sumbu(&v, w, h, [40.0, 8.0, 6.0, 46.0], (0.0, cats.len() as f64), (0.0, mx * 1.12), false, false, "", "", None, false, true);
        let bw = (w - 46.0) / cats.len() as f64;
        for (i, val) in vals.iter().enumerate() {
            let x0 = (ax.x)(i as f64);
            if val.is_finite() {
                let y = (ax.y)(*val);
                v.kotak(x0 + bw * 0.15, y, bw * 0.7, h - 46.0 - y, hex(*col), None, 3.0);
                if cats.len() <= 8 {
                    v.teks(x0 + bw / 2.0, y - 3.0, &gd_f(*val, None), "middle", 9.5, T9);
                }
                if resp.hover_pos().is_some_and(|hp| Rect::from_min_max(v.pt(x0, 8.0), v.pt(x0 + bw, h - 46.0)).contains(hp)) {
                    tip = Some(format!("{} · {}", cats[i], gd_f(*val, None)));
                }
            }
            let lbl: String = cats[i].chars().take(12).collect();
            let gl = v.p.layout_no_wrap(lbl, FontId::proportional((9.5 * v.s).max(8.0)), T9);
            let ww = gl.size().x;
            let a = -35f32.to_radians();
            let q = v.pt(x0 + bw / 2.0, h - 40.0);
            v.p.add(egui::epaint::TextShape::new(Pos2::new(q.x - ww * a.cos(), q.y - ww * a.sin()), gl, T9).with_angle(a));
        }
    }
    if let Some(t) = tip {
        resp.on_hover_text(t);
    }
    catatan(ui, &if g.sum_by == "dom" { "Domain: dari intercept di dalam wireframe / domain (tab Domain). Kadar = unsur aktif Analisis (Au).".to_string() } else { format!("Dari kolom geologi: panjang sampel, kadar, % sampel ≥ cut-off ({}), jumlah lubang.", if gk::kolom_au(&g.sum_el) { "cut-off unsur aktif" } else { "P75 unsur" }) });
}

fn p_ox(ui: &mut egui::Ui, c: &DataGd, r: &[usize], px: &ParamOx, ox_ax: &str, az_deg: f64) {
    if px.src.is_empty() {
        catatan(ui, "Pilih sumber batas oksidasi (SxS atau Total Sulphur) di atas.");
        return;
    }
    let Some(sx) = c.sx else {
        catatan(ui, &format!("Pilih kolom {} dari data assay di atas.", if px.src == "ts" { "Total Sulphur" } else { "SxS" }));
        return;
    };
    let sxn = &c.nama[sx];
    let ids: std::collections::HashSet<&str> = r.iter().map(|&i| c.s[i].id.as_str()).collect();
    let ox: Vec<&gk::OxLubang> = c.ox.iter().filter(|o| ids.contains(o.id.as_str())).collect();
    if ox.is_empty() {
        catatan(ui, "Belum ada lubang dengan minimal 2 sampel ber-SxS.");
        return;
    }
    let mm = |f: &dyn Fn(&gk::OxLubang) -> f64| ox.iter().map(|o| f(o)).fold([f64::INFINITY, f64::NEG_INFINITY], |m, x| [m[0].min(x), m[1].max(x)]);
    let (ee, en) = (mm(&|o| o.e), mm(&|o| o.nn));
    let ax = if ox_ax != "auto" { ox_ax } else if ee[1] - ee[0] >= en[1] - en[0] { "E" } else { "N" };
    let az = az_deg.to_radians();
    let xv = |o: &gk::OxLubang| match ax {
        "E" => o.e,
        "N" => o.nn,
        _ => o.e * az.sin() + o.nn * az.cos(),
    };
    let xl = match ax {
        "E" => "Easting (m)",
        "N" => "Northing (m)",
        _ => "Jarak sepanjang azimut Analisis (m)",
    };
    let nb = ox.iter().filter(|o| !o.no_ox).count();
    let ns = ox.iter().filter(|o| o.pt.is_some()).count();
    ui.horizontal_wrapped(|ui| {
        let chip = |ui: &mut egui::Ui, t: &str, v: String| {
            egui::Frame::new().stroke(Stroke::new(1.0, Color32::from_rgb(0xc9, 0xd3, 0xe1))).corner_radius(10.0).inner_margin(egui::Margin::symmetric(8, 1)).show(ui, |ui| {
                ui.label(RichText::new(format!("{t} ")).size(11.0).color(T10));
                ui.label(RichText::new(v).size(11.0).strong());
            });
        };
        chip(ui, &format!("Lubang ber-{sxn}"), ox.len().to_string());
        chip(ui, "Dasar oksida · median kedalaman", format!("{} m ({nb} lubang)", gd_f(gk::median(&ox.iter().filter(|o| !o.no_ox).map(|o| o.dbo).collect::<Vec<_>>()), Some(1))));
        chip(ui, "Puncak sulfida · median kedalaman", format!("{} m ({ns} lubang)", gd_f(gk::median(&ox.iter().filter_map(|o| o.dts).collect::<Vec<_>>()), Some(1))));
        chip(ui, "Tebal transisi · median", format!("{} m", gd_f(gk::median(&ox.iter().filter_map(|o| o.ts.map(|t| t - o.bo)).collect::<Vec<_>>()), Some(1))));
    });
    ui.horizontal_wrapped(|ui| {
        for (t, c) in [("● dasar oksida", 0xe67700), ("○ tanpa oksida (batas di atas sampel pertama)", 0xe67700), ("■ puncak sulfida", 0x1c7ed6), ("- - permukaan (topografi / collar)", 0x52596a), ("| rentang sampel ber-SxS", 0x52596a)] {
            ui.label(RichText::new(t).size(11.0).color(hex(c)));
        }
    });
    let (w, h) = (900.0, 250.0);
    let xr = gk::rentang(&ox.iter().map(|o| xv(o)).collect::<Vec<_>>(), false);
    let mut ys = Vec::new();
    for o in &ox {
        ys.extend([o.surf, o.pb[2], o.pe[2]]);
        if let Some(p) = o.pt {
            ys.push(p[2]);
        }
    }
    let yr = gk::rentang(&ys, false);
    let (v, resp) = Vb::baru(ui, w, h, 1000.0);
    let a = sumbu(&v, w, h, [52.0, 10.0, 12.0, 34.0], xr, yr, false, false, xl, "RL (m)", None, true, true);
    let mut so = ox.clone();
    so.sort_by(|a, b| xv(a).partial_cmp(&xv(b)).unwrap());
    v.jalur(&so.iter().map(|o| ((a.x)(xv(o)), (a.y)(o.surf))).collect::<Vec<_>>(), Color32::from_rgb(0x8a, 0x92, 0xa3), 1.2, true);
    let mut tip = None;
    let cek = |x: f64, y: f64| resp.hover_pos().is_some_and(|hp| hp.distance(v.pt(x, y)) < 6.0);
    for o in &ox {
        let x = (a.x)(xv(o));
        v.garis(x, (a.y)(o.surf), x, (a.y)(o.pe[2]), Color32::from_rgb(0xc9, 0xd3, 0xe1), 1.0);
        let yb = (a.y)(o.pb[2]);
        v.titik(x, yb, 4.0, Color32::from_rgb(0xe6, 0x77, 0x00));
        if o.no_ox {
            v.titik(x, yb, 2.4, Color32::WHITE);
        }
        if cek(x, yb) {
            tip = Some(format!("{} · dasar oksida {} m (RL {}){}", o.id, gd_f(o.bo, Some(1)), gd_f(o.pb[2], Some(1)), if o.no_ox { " · tanpa oksida di sampel SxS" } else { "" }));
        }
        if let (Some(pt), Some(ts)) = (o.pt, o.ts) {
            let yt = (a.y)(pt[2]);
            v.kotak(x - 3.6, yt - 3.6, 7.2, 7.2, Color32::from_rgb(0x1c, 0x7e, 0xd6), None, 0.0);
            if cek(x, yt) {
                tip = Some(format!("{} · puncak sulfida {} m (RL {})", o.id, gd_f(ts, Some(1)), gd_f(pt[2], Some(1))));
            }
        }
    }
    if let Some(t) = tip {
        resp.on_hover_text(t);
    }
    catatan(
        ui,
        &format!(
            "Dasar oksida = akhir zona {sxn} < {} % dari atas (zona berakhir bila 2 sampel berurutan bukan oksida). Puncak sulfida = awal 2 sampel berurutan {sxn} > {} %. Kedalaman = vertikal di bawah topografi aktif (tanpa topografi: RL collar). Permukaan 3D: centang Dasar oksida / Puncak sulfida di baris Lapisan 3D.",
            gd_f(px.oa(), None),
            gd_f(px.ob(), None)
        ),
    );
}
