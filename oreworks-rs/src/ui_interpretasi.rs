//! Tab Analisis "⚙ Interpretasi struktur" (HTML `siRun` / `siDraw` / `siTable`): usulan bidang struktur, Terima
//! (masuk daftar Struktur) / Tolak (`STRJ`), hubungan struktur – kadar, pengukuran vein lapangan vs domain.
use crate::{App, Kunci};
use eframe::egui;
use egui::{Color32, Pos2, RichText, Stroke};
use oreworks::analisis::ogf;
use oreworks::interpretasi::{self as si, ParamSi, VeinDom};
use oreworks::lapangan::Struktur;
use serde_json::Value as J;

#[derive(Default)]
pub struct StateSi {
    pub p: ParamSi,
    /// kolom geologi log sesar (`stcol`)
    pub col: Option<String>,
    pub siv: Vec<VeinDom>,
    sig: u64,
    pub paksa: bool,
}

enum Aksi {
    Terima(u64),
    Tolak(u64),
}

fn hx(c: &str) -> Color32 {
    let v = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0x888888);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn rgb3(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn bidang(s: &Struktur) -> si::Bidang<'_> {
    // bidang mesh: bidang terbaik melalui verteks
    if let Some((v, _)) = &s.mesh {
        let p: Vec<[f64; 3]> = v.chunks(3).filter(|c| c.len() == 3).map(|c| [c[0], c[1], c[2]]).collect();
        if !p.is_empty() {
            let f = oreworks::struktur::st_fit(&p, 0.0, 0.0);
            return si::Bidang { e: f.e, n: f.n, z: f.z, strike: f.strike, dip: f.dip, l: f.l, h: f.h, kat: s.kat_ef() };
        }
    }
    si::Bidang { e: s.e, n: s.n, z: s.z, strike: s.strike, dip: s.dip, l: s.l, h: s.h, kat: s.kat_ef() }
}

fn jn(v: f64) -> J {
    oreworks::plan::jn(v)
}

/// objek usulan → kunci-kunci struktur (urutan seperti `Object.assign(u,{st:'usulan'})`)
fn kunci_usul(u: &si::Usul) -> Vec<(&'static str, J)> {
    let mut o: Vec<(&'static str, J)> = Vec::new();
    let geo = vec![("E", jn(u.e)), ("N", jn(u.n)), ("Z", jn(u.z)), ("strike", jn(u.strike)), ("dip", jn(u.dip)), ("L", jn(u.l)), ("H", jn(u.h))];
    if let Some((pl, w2)) = u.plan {
        o.extend(geo);
        o.push(("plan", jn(pl)));
        o.push(("w2", jn(w2)));
        o.push(("nm", u.nm.clone().into()));
        o.push(("src", u.src.into()));
        o.push(("col", u.col.into()));
        o.push(("ev", u.ev.clone().into()));
    } else {
        o.push(("nm", u.nm.clone().into()));
        o.push(("src", u.src.into()));
        if let Some(k) = u.kat {
            o.push(("kat", k.into()));
        }
        if u.src == "usul_off" {
            o.push(("dom", u.dom.clone().into()));
            o.push(("sbv", jn(u.sbv)));
            o.push(("sz", jn(u.sz)));
            o.push(("lemah", u.lemah.into()));
        }
        o.extend(geo);
        o.push(("col", u.col.into()));
        o.push(("ev", u.ev.clone().into()));
        if let Some(g) = &u.geser {
            o.push(("dw", jn(g.dw)));
            o.push(("dwLo", jn(g.dw_lo)));
            o.push(("dwHi", jn(g.dw_hi)));
            o.push(("dwP", jn(g.dw_p)));
            o.push(("nn", J::Array(g.nn.iter().map(|v| jn(*v)).collect())));
            o.push(("zlo", jn(g.zlo)));
            o.push(("zhi", jn(g.zhi)));
            o.push(("ux", jn(g.ux)));
            o.push(("uy", jn(g.uy)));
        }
    }
    o.push(("key", u.key.clone().into()));
    o.push(("st", "usulan".into()));
    o
}

fn kunci_s(s: &Struktur) -> Option<&str> {
    s.j.get("key").and_then(|v| v.as_str()).filter(|k| !k.is_empty())
}

impl App {
    /// kolom geologi dataset aktif
    fn si_gcols(&self) -> (Vec<String>, Vec<(String, String)>) {
        let mut g: Vec<String> = Vec::new();
        let mut cat = Vec::new();
        if let Some(p) = &self.proj {
            for (i, d) in p.dataset.iter().enumerate() {
                if self.on_(Kunci::Dataset(i)) {
                    for c in &d.gcols {
                        if !g.contains(c) {
                            g.push(c.clone());
                        }
                    }
                    cat.extend(d.gcat.iter().cloned());
                }
            }
        }
        (g, cat)
    }

    /// kolom log sesar efektif (`stColOpts`)
    pub(crate) fn si_kolom(&self) -> String {
        let (gs, cat) = self.si_gcols();
        if let Some(c) = &self.an.si.col {
            if c.is_empty() || gs.contains(c) {
                return c.clone();
            }
        }
        let gc = |k: &str| cat.iter().find(|(c, v)| v == k && gs.contains(c)).map(|(c, _)| c.clone());
        let re = regex::Regex::new(r"(?i)^lith|^litho|struct|fault|sesar").unwrap();
        gc("str").or_else(|| gc("lith")).or_else(|| gs.iter().find(|c| re.is_match(c)).cloned()).unwrap_or_default()
    }

    /// `siRun` + penggabungan ke daftar struktur; dihitung ulang bila parameter / data berubah
    pub(crate) fn si_hitung(&mut self) {
        let col = self.si_kolom();
        let sig = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            format!("{:?}|{col}|{}|{}|{}|{}", self.an.si.p, self.st.codes, self.an.ut.bw, self.an.az, self.stp_list().len()).hash(&mut h);
            for s in self.stp_list() {
                format!("{}{}{}{}{}{}", s.on, s.e, s.n, s.z, s.dip, s.dd).hash(&mut h);
            }
            self.an.versi.hash(&mut h);
            h.finish()
        };
        if sig == self.an.si.sig && !self.an.si.paksa {
            return;
        }
        self.an.si.sig = sig;
        self.an.si.paksa = false;
        let Some(p) = self.proj.clone() else { return };
        let dson = |i: usize| self.on_(Kunci::Dataset(i));
        let hs: Vec<oreworks::analisis::LubangA> = oreworks::ekspor::lubang_aktif(&p, &dson).iter().map(|(h, _)| oreworks::analisis::LubangA::dari(h, Vec::new())).collect();
        let ga = oreworks::ekspor::interval_aktif(&p, &dson, |d| &d.geo);
        let o = p.origin;
        let mut segs = Vec::new();
        for h in &hs {
            for w in h.p.windows(2) {
                segs.push([0, 1, 2].map(|j| (w[0][j] + w[1][j]) / 20.0 + o[j]));
            }
        }
        let lp = si::titik_log(&hs, &ga, &col, &self.st.codes, o);
        let bw = if self.an.ut.bw > 0.0 { self.an.ut.bw } else { 25.0 };
        let stp = self.stp_list().to_vec();
        let (u, _, siv) = si::si_run(&self.an.og.x, self.an.og.ce, self.an.og.cn, &segs, self.an.az, bw, &self.an.si.p, &lp, &stp);
        self.an.si.siv = siv;
        // gabung ke STR
        let keys: std::collections::HashSet<&str> = u.iter().map(|q| q.key.as_str()).collect();
        let mut l: Vec<Struktur> = self.str_list_on().into_iter().filter(|s| !s.usulan).collect();
        for s in l.iter_mut() {
            if s.src.starts_with("usul") {
                let w = !kunci_s(s).is_some_and(|k| keys.contains(k));
                if s.warn != w {
                    s.warn = w;
                }
            }
        }
        let acc: std::collections::HashSet<String> = l.iter().filter_map(|s| kunci_s(s).map(String::from)).collect();
        let mut id = self.st.sid.max(oreworks::struktur::id_bidang(&l));
        for q in &u {
            if self.st.tolak.contains(&q.key) || acc.contains(&q.key) {
                continue;
            }
            l.push(oreworks::struktur::st_baru(&mut id, kunci_usul(q)));
        }
        self.st.sid = id;
        let lama = self.str_list();
        let sama = lama.len() == l.len() && lama.iter().zip(&l).all(|(a, b)| a.json() == b.json() && a.usulan == b.usulan);
        if !sama {
            let kotor = self.kotor;
            self.str_ganti(l);
            // usulan tidak tersimpan: penandaan belum disimpan hanya bila bidang terdaftar berubah
            self.kotor = kotor || self.str_json() != self.tersimpan.str_j;
        }
    }

    fn si_aksi(&mut self, a: Aksi) {
        let mut l = self.str_list_on();
        match a {
            Aksi::Terima(id) => {
                if let Some(s) = l.iter_mut().find(|s| s.id == id) {
                    s.usulan = false;
                    s.warn = false;
                }
            }
            Aksi::Tolak(id) => {
                if let Some(i) = l.iter().position(|s| s.id == id) {
                    if let Some(k) = kunci_s(&l[i]) {
                        if !self.st.tolak.iter().any(|t| t == k) {
                            self.st.tolak.push(k.to_string());
                        }
                    }
                    l.remove(i);
                }
            }
        }
        self.str_ganti(l);
    }

    /// isi tab Interpretasi struktur
    pub(crate) fn tab_si(&mut self, ui: &mut egui::Ui) {
        let (gs, _) = self.si_gcols();
        let mut col = self.si_kolom();
        let ps0 = self.an.si.p.clone();
        let mut hitung = false;
        {
            let s = &mut self.an.si.p;
            let dv = |ui: &mut egui::Ui, v: &mut f64, sp: f64| {
                ui.add(egui::DragValue::new(v).speed(sp).range(0.0..=1e6));
            };
            ui.horizontal_wrapped(|ui| {
                ui.label("GT cut-off");
                dv(ui, &mut s.cut, 0.05);
                ui.label("· ujung: turun <");
                dv(ui, &mut s.drop, 0.01);
                ui.label("× GT · pergeseran ≥");
                dv(ui, &mut s.off, 0.5);
                ui.label("m");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Signifikansi usulan pergeseran: p ≤");
                dv(ui, &mut s.p, 0.005);
                ui.label("· selisih ≥");
                dv(ui, &mut s.sg, 0.1);
                ui.label("σ · min lubang per sisi");
                dv(ui, &mut s.mb, 1.0);
                ui.label("· maks usulan per domain");
                dv(ui, &mut s.cap, 1.0);
                ui.checkbox(&mut s.lemah, "tampilkan kandidat lemah");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Log sesar: jarak kelompok");
                dv(ui, &mut s.rad, 1.0);
                ui.label("m · min titik");
                dv(ui, &mut s.min, 1.0);
                ui.label("· hubungan kadar: dekat ≤");
                dv(ui, &mut s.dn, 1.0);
                ui.label("m");
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("Kode log sesar");
            ui.add(egui::TextEdit::singleline(&mut self.st.codes).desired_width(180.0)).on_hover_text("Pisahkan dengan titik koma (sama dengan menu Struktur)");
            ui.label("kolom geologi");
            egui::ComboBox::from_id_salt("stcol").selected_text(if col.is_empty() { "(hanya log bawaan)".to_string() } else { col.clone() }).show_ui(ui, |ui| {
                ui.selectable_value(&mut col, String::new(), "(hanya log bawaan)");
                for c in &gs {
                    ui.selectable_value(&mut col, c.clone(), c);
                }
            });
            if ui.button("▶ Hitung usulan struktur").clicked() {
                hitung = true;
            }
        });
        if col != self.si_kolom() {
            self.an.si.col = Some(col);
        }
        ui.label(
            RichText::new("Usulan otomatis: (1) ujung ore — GT bin ≥ cut-off lalu turun tajam padahal ada data bor; (2) pergeseran bidang tengah domain ≥ ambang antar bin; (3) bidang dari kelompok log sesar (kode di menu Struktur); (4) domain sejajar 5–40 m. Terima → masuk menu Struktur (bisa diedit); Tolak → tidak diusulkan lagi. Dihitung ulang saat data berubah; struktur diterima yang buktinya hilang diberi ⚠. Bin = isian bin tab Belum teruji; strike = strike Analisis.")
                .small()
                .color(crate::tema::redup()),
        );
        if hitung {
            self.an_hitung(true);
            self.an.si.paksa = true;
        }
        let _ = ps0;
        self.si_hitung();
        // grafik long section
        let w = ui.available_width().max(820.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(w, 420.0), egui::Sense::hover());
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, Color32::WHITE);
        self.si_grafik(&p, r);
        // tabel
        let mut aksi = None;
        let l = self.str_list_on();
        let u: Vec<&Struktur> = l.iter().filter(|s| s.usulan).collect();
        let f1 = |v: f64| oreworks::komposit::to_fixed_s(v, 1);
        ui.add_space(6.0);
        ui.label(RichText::new(format!("Usulan ({})", u.len())).strong());
        egui::Grid::new("siu").striped(true).num_columns(6).show(ui, |ui| {
            for h in ["Usulan", "Bukti", "Strike", "Dip", "RL", ""] {
                ui.label(RichText::new(h).strong());
            }
            ui.end_row();
            for s in &u {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("■").color(rgb3(s.col)));
                    ui.label(&s.nm);
                });
                ui.allocate_ui(egui::vec2(320.0, 0.0), |ui| {
                    ui.set_width(320.0);
                    ui.add(egui::Label::new(RichText::new(&s.ev).small()).wrap());
                });
                ui.label(f1(s.strike));
                ui.label(f1(s.dip));
                ui.label(f1(s.z));
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("✓ Terima").color(crate::tema::jelas(Color32::from_rgb(0x2e, 0x7d, 0x32)))).clicked() {
                        aksi = Some(Aksi::Terima(s.id));
                    }
                    if ui.button(RichText::new("✗ Tolak").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).clicked() {
                        aksi = Some(Aksi::Tolak(s.id));
                    }
                });
                ui.end_row();
            }
        });
        ui.add_space(8.0);
        let dn = if self.an.si.p.dn > 0.0 { self.an.si.p.dn } else { 10.0 };
        ui.label(RichText::new(format!("Hubungan struktur – mineralisasi (GT intercept dekat ≤ {} m vs jauh)", ogf(dn, 2))).strong());
        let stp = self.stp_list();
        egui::Grid::new("sirel").striped(true).num_columns(8).show(ui, |ui| {
            for h in ["Struktur", "Status", "n dekat", "GT med dekat", "GT med jauh", "Rasio", "p (Mann-Whitney)", "Pengukuran lapangan"] {
                ui.label(RichText::new(h).strong());
            }
            ui.end_row();
            for s in l.iter().filter(|s| s.on) {
                let b = bidang(s);
                let (n, mn, mf, pp) = si::si_rel(&b, &self.an.og.x, dn);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("■").color(rgb3(s.col)));
                    ui.label(format!("{}{}", s.nm, if s.warn { " ⚠" } else { "" }));
                });
                ui.label(if s.usulan { "usulan" } else { "terdaftar" });
                ui.label(n.to_string());
                ui.label(ogf(mn, 2));
                ui.label(ogf(mf, 2));
                ui.label(if (mn / mf).is_finite() { format!("{}×", ogf(mn / mf, 2)) } else { "–".into() });
                let t = if pp.is_finite() { oreworks::geokimia::to_precision(pp, 2) } else { "–".into() };
                ui.label(if pp < 0.05 { RichText::new(t).strong().color(crate::tema::jelas(Color32::from_rgb(0x2e, 0x7d, 0x32))) } else { RichText::new(t) });
                ui.label(if s.mesh.is_some() { "0".to_string() } else { si::stp_dukung(&b, stp, 25.0, 25.0).len().to_string() })
                    .on_hover_text("Titik struktur lapangan ≤ 25 m dari bidang dan beda orientasi ≤ 25°");
                ui.end_row();
            }
        });
        if !self.an.si.siv.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new(format!("Pengukuran vein lapangan vs domain ({})", self.an.si.siv.len())).strong());
            egui::Grid::new("siv").striped(true).num_columns(7).show(ui, |ui| {
                for h in ["Titik", "Jenis", "Dip/arah", "Domain terdekat", "Jarak ke bidang (m)", "Beda orientasi", "Status"] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for r in &self.an.si.siv {
                    let Some(q) = stp.get(r.stp) else { continue };
                    let ada = r.dom.is_some();
                    let ok = ada && r.dn <= 15.0 && r.ang <= 20.0;
                    let mid = ada && r.dn <= 30.0;
                    ui.label(&q.nm);
                    ui.label(&q.jenis);
                    ui.label(q.fmt());
                    ui.label(r.dom.clone().unwrap_or("–".into()));
                    ui.label(if ada { oreworks::komposit::to_fixed_s(r.dn, 1) } else { "–".into() });
                    ui.label(if ada { format!("{}°", oreworks::komposit::to_fixed_s(r.ang, 0)) } else { "–".into() });
                    let (t, c) = if ok {
                        ("cocok", Color32::from_rgb(0x2e, 0x7d, 0x32))
                    } else if mid {
                        (if r.ang > 20.0 { "orientasi beda" } else { "dekat" }, Color32::from_rgb(0xe6, 0x51, 0x00))
                    } else {
                        ("di luar domain", Color32::from_rgb(0xc6, 0x28, 0x28))
                    };
                    ui.label(RichText::new(t).color(c));
                    ui.end_row();
                }
            });
        }
        if let Some(a) = aksi {
            self.si_aksi(a);
        }
    }

    /// `siDraw`: long section intercept (warna GT) + jejak bidang struktur
    fn si_grafik(&self, p: &egui::Painter, r: egui::Rect) {
        let x = &self.an.og.x;
        if x.is_empty() {
            p.text(r.center(), egui::Align2::CENTER_CENTER, "Belum ada intercept", egui::FontId::proportional(12.0), Color32::from_gray(0x88));
            return;
        }
        let b = egui::Rect::from_min_size(r.min + egui::vec2(60.0, 16.0), egui::vec2(r.width() - 90.0, r.height() - 58.0));
        let az = self.an.az.to_radians();
        let (ce, cn) = (self.an.og.ce, self.an.og.cn);
        let pr = |q: [f64; 3]| [(q[0] - ce) * az.sin() + (q[1] - cn) * az.cos(), q[2]];
        let mm = |it: &mut dyn Iterator<Item = f64>| it.fold([f64::INFINITY, f64::NEG_INFINITY], |m, v| [m[0].min(v), m[1].max(v)]);
        let sx = mm(&mut x.iter().map(|q| q.s));
        let sz = mm(&mut x.iter().map(|q| q.z));
        let (xf, yf) = crate::ui_analisis::sumbu_pub(p, b, [sx[0] - 30.0, sx[1] + 30.0], [sz[0] - 20.0, sz[1] + 20.0], &format!("Jarak sepanjang strike (m) → {}", oreworks::struktur::dir_n(self.an.az)), "RL (m)");
        let mut s: Vec<&oreworks::analisis::Intercept> = x.iter().collect();
        s.sort_by(|a, b| a.gt.total_cmp(&b.gt));
        for q in s {
            let c = oreworks::warna::col_r(q.gt, 0.2, 8.0);
            p.circle_filled(Pos2::new(xf(q.s), yf(q.z)), 2.6, Color32::from_rgb((c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8));
        }
        let pc = p.with_clip_rect(b);
        for st in self.str_list_on() {
            if !st.on || st.mesh.is_some() {
                continue;
            }
            let (u, d, _) = oreworks::struktur::st_dirs(st.strike, st.dip);
            let (a2, b2) = (st.l / 2.0, st.h / 2.0);
            let q: Vec<Pos2> = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]]
                .iter()
                .map(|[i, j]| {
                    let v = pr([st.e + u[0] * i * a2 + d[0] * j * b2, st.n + u[1] * i * a2 + d[1] * j * b2, st.z + u[2] * i * a2 + d[2] * j * b2]);
                    Pos2::new(xf(v[0]), yf(v[1]))
                })
                .collect();
            let col = rgb3(st.col);
            if st.usulan {
                pc.extend(egui::Shape::dashed_line(&q, Stroke::new(1.4, col), 5.0, 4.0));
            } else {
                pc.add(egui::Shape::line(q, Stroke::new(2.2, col)));
            }
            let c = pr([st.e, st.n, st.z]);
            pc.text(Pos2::new(xf(c[0]) + 4.0, b.top() + 14.0 + (st.id % 6) as f32 * 12.0), egui::Align2::LEFT_BOTTOM, format!("{}{}", if st.usulan { "? " } else { "" }, st.nm), egui::FontId::proportional(10.0), col);
        }
        p.text(Pos2::new(b.left() + 6.0, r.top() + 16.0 + r.height() - 70.0), egui::Align2::LEFT_BOTTOM, "Long section: intercept (warna GT) + jejak struktur (garis putus-putus = usulan)", egui::FontId::proportional(11.0), Color32::from_rgb(0x1f, 0x2d, 0x6b));
        let _ = hx;
    }
}
