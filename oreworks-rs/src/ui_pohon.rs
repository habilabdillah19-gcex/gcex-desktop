//! Panel PROJECT: pohon objek dengan centang tiga-keadaan, ikon berwarna, jumlah di kanan (seperti versi HTML).

use crate::ui_folder::ObjPohon;
use crate::tema::{self, Ikon};
use crate::{App, Kunci, Pilihan, Status};
use eframe::egui::{self, Color32, Rect, RichText, Stroke};
use oreworks::fmt_ribu;
use oreworks::lapangan::{fmk, hex_rgb, Pemetaan};
use oreworks::model::JenisPermukaan;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cek {
    Ya,
    Tidak,
    Sebagian,
}

impl Cek {
    pub fn dari(v: impl IntoIterator<Item = bool>) -> Cek {
        let (mut y, mut t) = (false, false);
        for b in v {
            if b {
                y = true
            } else {
                t = true
            }
        }
        match (y, t) {
            (true, false) => Cek::Ya,
            (true, true) => Cek::Sebagian,
            _ => Cek::Tidak,
        }
    }
    pub fn b(v: bool) -> Cek {
        if v { Cek::Ya } else { Cek::Tidak }
    }
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn kepala_panel(ui: &mut egui::Ui, judul: &str) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 0.0, tema::toolbar());
    p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, tema::garis()));
    for dx in [0.0, 0.6] {
        p.text(egui::pos2(r.left() + 8.0 + dx, r.center().y), egui::Align2::LEFT_CENTER, crate::bahasa::t(judul), egui::FontId::proportional(12.0), tema::teks());
    }
}

impl App {
    /// Satu baris pohon. Kembalikan (terbuka, centang baru bila kotak centang diklik).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn baris(&mut self, ui: &mut egui::Ui, id: &str, dalam: usize, anak: bool, cek: Option<Cek>, ik: Ikon, nama: &str, ket: &str, pilih: Option<Pilihan>, redup: bool) -> (bool, Option<bool>) {
        let paksa = !self.cari.is_empty();
        let bawaan = dalam == 0 || id.starts_with("fm-grup:");
        let terbuka = paksa || *self.buka.get(id).unwrap_or(&bawaan);
        let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), egui::Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TreeItem, true, nama));
        let x0 = r.left() + 6.0 + dalam as f32 * 14.0;
        let dipilih = pilih.is_some() && pilih == Some(self.pilih);
        let p = ui.painter().with_clip_rect(r);
        if dipilih {
            p.rect_filled(r, 0.0, tema::aksen_muda());
        } else if resp.hovered() {
            p.rect_filled(r, 0.0, tema::belang());
        }
        let mut cek_baru = None;
        if anak {
            tema::panah(&p, egui::pos2(x0 + 4.0, r.center().y), terbuka, Color32::from_gray(110));
            let ra = Rect::from_center_size(egui::pos2(x0 + 4.0, r.center().y), egui::vec2(14.0, 20.0));
            if ui.interact(ra, ui.scope_id().with(("panah", id)), egui::Sense::click()).clicked() {
                self.buka.insert(id.to_string(), !terbuka);
            }
        }
        let mut x = x0 + 13.0;
        if let Some(c) = cek {
            let rc = Rect::from_center_size(egui::pos2(x + 7.0, r.center().y), egui::vec2(13.0, 13.0));
            if c == Cek::Tidak {
                p.rect(rc, 2.5, tema::kertas(), Stroke::new(1.0, Color32::from_gray(120)), egui::StrokeKind::Inside);
            } else {
                p.rect_filled(rc, 2.5, tema::aksen());
                let s = Stroke::new(1.8, Color32::WHITE);
                if c == Cek::Ya {
                    p.line(vec![rc.center() + egui::vec2(-3.5, 0.0), rc.center() + egui::vec2(-1.0, 2.8), rc.center() + egui::vec2(3.8, -2.8)], s);
                } else {
                    p.line_segment([rc.center() + egui::vec2(-3.5, 0.0), rc.center() + egui::vec2(3.5, 0.0)], s);
                }
            }
            let rk = ui.interact(rc.expand(3.0), ui.scope_id().with(("cek", id)), egui::Sense::click());
            rk.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, c == Cek::Ya, format!("Tampilkan {nama}")));
            if rk.clicked() {
                cek_baru = Some(c != Cek::Ya);
            }
            x += 19.0;
        }
        let warna_ikon = match ik {
            Ikon::Bor => Color32::from_rgb(0x1f, 0x5f, 0xbf),
            Ikon::Titik => Color32::from_gray(150),
            Ikon::Gambar => Color32::from_rgb(0xb0, 0x6a, 0x1e),
            Ikon::Wireframe => Color32::from_rgb(0x1e, 0x88, 0xe5),
            Ikon::Solid | Ikon::Struktur | Ikon::Pin => Color32::from_rgb(0xd9, 0x48, 0x3b),
            Ikon::Pemetaan => Color32::from_rgb(0x2b, 0x8a, 0x3e),
            Ikon::Dunia => Color32::from_rgb(0x1e, 0x6f, 0xb5),
            _ => tema::redup(),
        };
        tema::gambar(&p, Rect::from_center_size(egui::pos2(x + 7.0, r.center().y), egui::vec2(13.0, 13.0)), ik, warna_ikon);
        x += 19.0;
        let gk = p.layout_no_wrap(crate::bahasa::t(ket), egui::FontId::proportional(12.0), tema::redup());
        let xk = r.right() - 8.0 - gk.size().x;
        if !ket.is_empty() {
            p.galley(egui::pos2(xk, r.center().y - gk.size().y / 2.0), gk, tema::redup());
        }
        let mut job = egui::text::LayoutJob::simple_singleline(crate::bahasa::t(nama), egui::FontId::proportional(12.5), if redup { tema::redup() } else { tema::teks() });
        job.wrap = egui::text::TextWrapping { max_width: (xk - 6.0 - x).max(10.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        let g = ui.fonts_mut(|f| f.layout_job(job));
        p.galley(egui::pos2(x, r.center().y - g.size().y / 2.0), g, tema::teks());
        if resp.clicked() {
            if let Some(pl) = pilih {
                self.pilih = pl;
            } else if anak {
                self.buka.insert(id.to_string(), !terbuka);
            }
        }
        let resp = resp.on_hover_text(nama);
        if resp.double_clicked() && anak && pilih.is_some() {
            self.buka.insert(id.to_string(), !terbuka);
        }
        self.pf_resp = Some(resp);
        (terbuka && anak, cek_baru)
    }

    pub(crate) fn daun(&mut self, ui: &mut egui::Ui, k: Kunci, dalam: usize, ik: Ikon, nm: &str, ket: &str) {
        let ket = match self.item.get(&k).map(|i| &i.status) {
            Some(Status::Proses) => "memuat…".to_string(),
            Some(Status::Gagal(_)) => "gagal".to_string(),
            _ => ket.to_string(),
        };
        let (_, c) = self.baris(ui, &format!("{k:?}"), dalam, false, Some(Cek::b(self.tampil(k))), ik, nm, &ket, Some(Pilihan::Objek(k)), false);
        if let Some(v) = c {
            self.set_on(k, v);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn grup_daftar(&mut self, ui: &mut egui::Ui, id: &str, judul: &str, ik: Ikon, kunci: &[Kunci], isi: &dyn Fn(usize) -> (String, String, Ikon), cocok: &dyn Fn(&str) -> bool) -> bool {
        let ck = Cek::dari(kunci.iter().map(|&k| self.tampil(k)));
        let (b, c) = self.baris(ui, id, 0, true, Some(ck), ik, judul, "", None, false);
        if let Some(v) = c {
            for &k in kunci {
                self.set_on(k, v);
            }
        }
        if b {
            if kunci.is_empty() {
                self.baris(ui, &format!("{id}-kosong"), 1, false, None, Ikon::Titik, "kosong", "", None, true);
            }
            for (i, &k) in kunci.iter().enumerate() {
                let (nm, ket, ikon) = isi(i);
                if cocok(&nm) {
                    self.daun(ui, k, 1, ikon, &nm, &ket);
                }
            }
        }
        b
    }

    #[allow(clippy::too_many_arguments)]
    fn jenis_fitur(&mut self, ui: &mut egui::Ui, id: &str, dalam: usize, j: &str, sub: &[usize], pm: &Pemetaan, cocok: &dyn Fn(&str) -> bool) {
        let (nm, _, cw) = fmk(j);
        let ck = Cek::dari(sub.iter().map(|&i| self.tampil(Kunci::Fitur(i))));
        let (b, c) = self.baris(ui, id, dalam, true, Some(ck), Ikon::Kotak(rgb(hex_rgb(cw).unwrap_or([90, 90, 90]))), nm, &sub.len().to_string(), None, false);
        if let Some(v) = c {
            for &i in sub {
                self.set_on(Kunci::Fitur(i), v);
            }
        }
        if b {
            for &i in sub {
                let f = &pm.fitur[i];
                if !cocok(&f.nm) {
                    continue;
                }
                let ket = if f.iv.is_empty() { String::new() } else { format!("{} interval", f.iv.len()) };
                self.daun(ui, Kunci::Fitur(i), dalam + 1, Ikon::Kotak(rgb(pm.warna(f))), &f.nm, &ket);
            }
        }
    }

    pub(crate) fn pohon(&mut self, ui: &mut egui::Ui) {
        kepala_panel(ui, &crate::bahasa::t("Project").to_uppercase());
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.add(egui::TextEdit::singleline(&mut self.cari).hint_text("Cari objek…").desired_width(ui.available_width() - 6.0));
        });
        ui.add_space(4.0);
        let Some(p) = self.proj.clone() else {
            ui.add_space(8.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Belum ada project.").color(tema::redup()));
                if ui.button("Buka project…").clicked() {
                    self.dialog_buka(ui.ctx());
                }
            });
            return;
        };
        let cari = self.cari.to_lowercase();
        let cocok = move |s: &str| cari.is_empty() || s.to_lowercase().contains(&cari);
        let l = &p.lap;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            // ---------------- Data bor
            let ket = self.pf_ket("bor");
            let (b, c) = self.baris(ui, "bor", 0, true, Some(Cek::b(self.lp("bor"))), Ikon::Bor, "Data bor", &ket, None, false);
            if let Some(v) = c {
                self.set_lapis("bor", v);
            }
            if let Some(r) = self.pf_resp.take() {
                self.menu_grup(&r, "bor");
            }
            if b {
                let ck = Cek::dari(self.kp_on.iter().copied());
                let (b2, c2) = self.baris(ui, "kp", 1, true, Some(ck), Ikon::Bor, "Kampanye", &format!("{} kampanye", l.kampanye.list.len()), None, false);
                if let Some(v) = c2 {
                    self.kp_on.iter_mut().for_each(|x| *x = v);
                    self.kotor = true;
                }
                if b2 {
                    for (i, kp) in l.kampanye.list.iter().enumerate() {
                        if !cocok(&kp.nm) {
                            continue;
                        }
                        let ket = format!("{} lubang", fmt_ribu(*self.kp_jumlah.get(i).unwrap_or(&0)));
                        let (_, c3) = self.baris(ui, &format!("kp:{i}"), 2, false, Some(Cek::b(self.kp_on[i])), Ikon::Kotak(rgb(kp.col)), &kp.nm, &ket, Some(Pilihan::Kampanye(i)), false);
                        if let Some(v) = c3 {
                            self.kp_on[i] = v;
                            self.kotor = true;
                        }
                    }
                }
                for (k, nm) in [("gc", "Lubang GC"), ("pdh", "Lubang eksplorasi")] {
                    let (_, c3) = self.baris(ui, k, 1, false, Some(Cek::b(self.lp(k))), Ikon::Titik, nm, "", None, false);
                    if let Some(v) = c3 {
                        self.set_lapis(if k == "gc" { "gc" } else { "pdh" }, v);
                    }
                }
                let objs: Vec<ObjPohon> = p.dataset.iter().enumerate().map(|(i, d)| ObjPohon { kunci: format!("ds:{}", d.nm), k: Some(Kunci::Dataset(i)), ms: None, nm: d.nm.clone(), ket: format!("{} lubang", fmt_ribu(d.lubang.len())), ik: Ikon::Bor }).collect();
                self.grup_folder(ui, "bor", 1, &objs, &cocok);
            }
            // ---------------- Permukaan
            let objs: Vec<ObjPohon> = p
                .permukaan
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let pit = s.jenis == JenisPermukaan::Pit;
                    let c = if pit { Color32::from_rgb(0x5b, 0x8f, 0xd9) } else { Color32::from_rgb(0x9a, 0xa8, 0x5a) };
                    ObjPohon { kunci: format!("sf:{}", s.nm), k: Some(Kunci::Permukaan(i)), ms: None, nm: s.nm.clone(), ket: if pit { "desain pit" } else { "topografi" }.into(), ik: Ikon::Permukaan(c) }
                })
                .collect();
            self.grup_berfolder(ui, "sf", "sf", "Permukaan", Ikon::Permukaan(Color32::from_rgb(0x6b, 0x8e, 0x3a)), &objs, &cocok);
            // ---------------- Ortofoto
            let ket = self.pf_ket("or");
            let (b, c) = self.baris(ui, "orto", 0, true, Some(Cek::b(self.lp("orto"))), Ikon::Gambar, "Ortofoto", &ket, None, false);
            if let Some(v) = c {
                self.set_lapis("orto", v);
            }
            if let Some(r) = self.pf_resp.take() {
                self.menu_grup(&r, "or");
            }
            if b {
                if l.orto.iter().all(|o| o.dihapus) && self.pf.di_grup("or").is_empty() {
                    self.baris(ui, "orto-kosong", 1, false, None, Ikon::Titik, "kosong", "", None, true);
                }
                let objs: Vec<ObjPohon> = l.orto.iter().enumerate().filter(|(_, o)| !o.dihapus).map(|(i, o)| ObjPohon { kunci: format!("or:{}", o.nm), k: Some(Kunci::Orto(i)), ms: None, nm: o.nm.clone(), ket: String::new(), ik: Ikon::Gambar }).collect();
                self.grup_folder(ui, "or", 1, &objs, &cocok);
            }
            // ---------------- Wireframe
            let iw: Vec<usize> = (0..p.wireframe.len()).filter(|&i| !p.wireframe[i].dihapus).collect();
            let objs: Vec<ObjPohon> = iw
                .iter()
                .map(|&i| {
                    let w = &p.wireframe[i];
                    ObjPohon { kunci: format!("wi:{}", w.nm), k: Some(Kunci::Wireframe(i)), ms: None, nm: w.nm.clone(), ket: if w.ms.is_some() { "solid" } else { "impor" }.into(), ik: Ikon::Wireframe }
                })
                .collect();
            if self.grup_berfolder(ui, "wi", "wf", "Wireframe", Ikon::Wireframe, &objs, &cocok) {
                let n = self.ms.data.l.len();
                let ket = format!("{n}{}", if self.pf.act.contains_key("ms") { format!(" · {}", self.pf_ket("ms")) } else { String::new() });
                let (bs, _) = self.baris(ui, "solid", 1, n > 0 || !self.pf.di_grup("ms").is_empty(), None, Ikon::Solid, "Solid Studio", &ket, None, false);
                if let Some(r) = self.pf_resp.take() {
                    self.menu_grup(&r, "ms");
                }
                if n == 0 {
                    self.baris(ui, "solid-k", 1, false, None, Ikon::Titik, "kosong — menu Pemodelan", "", None, true);
                }
                if bs {
                    let objs: Vec<ObjPohon> = self.ms.data.l.iter().map(|m| ObjPohon { kunci: format!("ms:{}", m.id), k: None, ms: Some((m.id, m.on)), nm: m.nm.clone(), ket: if m.par.is_some() { "cabang".to_string() } else { format!("{} string", m.s.len()) }, ik: Ikon::Solid }).collect();
                    self.grup_folder(ui, "ms", 2, &objs, &cocok);
                }
            }
            // ---------------- Struktur
            let cs = Cek::dari([self.lp("str2"), self.lp("stp")]);
            let (b, c) = self.baris(ui, "str", 0, true, Some(cs), Ikon::Struktur, "Struktur", "", None, false);
            if let Some(v) = c {
                self.set_lapis("str2", v);
                self.set_lapis("stp", v);
            }
            if b {
                let ket = format!("{}{}", l.struktur.len(), if self.pf.act.contains_key("st:b") { format!(" · {}", self.pf_ket("st:b")) } else { String::new() });
                let (b2, c2) = self.baris(ui, "str2", 1, !l.struktur.is_empty() || !self.pf.di_grup("st:b").is_empty(), Some(Cek::b(self.lp("str2"))), Ikon::Struktur, "Bidang struktur", &ket, None, false);
                if let Some(v) = c2 {
                    self.set_lapis("str2", v);
                }
                if let Some(r) = self.pf_resp.take() {
                    self.menu_grup(&r, "st:b");
                }
                if b2 {
                    let objs: Vec<ObjPohon> = l.struktur.iter().enumerate().map(|(i, s)| ObjPohon { kunci: crate::ui_folder::kunci_str(s), k: Some(Kunci::Struktur(i)), ms: None, nm: s.nm.clone(), ket: if s.usulan { "usulan" } else { "" }.into(), ik: Ikon::Kotak(rgb(s.col)) }).collect();
                    self.grup_folder(ui, "st:b", 2, &objs, &cocok);
                }
                let (_, c2) = self.baris(ui, "stp", 1, false, Some(Cek::b(self.lp("stp"))), Ikon::Pin, "Titik struktur", &l.titik_struktur.len().to_string(), None, false);
                if let Some(v) = c2 {
                    self.set_lapis("stp", v);
                }
            }
            // ---------------- Pemetaan
            let pm = &l.pemetaan;
            let cs = Cek::dari([self.lp("fm"), self.lp("fmp")]);
            let (b, c) = self.baris(ui, "fm", 0, true, Some(cs), Ikon::Pemetaan, "Pemetaan", "", None, false);
            if let Some(v) = c {
                self.set_lapis("fm", v);
                self.set_lapis("fmp", v);
            }
            if b {
                // folder per layer (a.grup), lalu per jenis fitur
                let mut grup: Vec<String> = Vec::new();
                for f in &pm.fitur {
                    let g = f.attr_s("grup");
                    if !g.is_empty() && !grup.contains(&g) {
                        grup.push(g);
                    }
                }
                for g in &grup {
                    let idx: Vec<usize> = (0..pm.fitur.len()).filter(|&i| pm.fitur[i].attr_s("grup") == *g).collect();
                    if !cocok(g) && !idx.iter().any(|&i| cocok(&pm.fitur[i].nm)) {
                        continue;
                    }
                    let mut jenis: Vec<String> = Vec::new();
                    for &i in &idx {
                        if !jenis.contains(&pm.fitur[i].k) {
                            jenis.push(pm.fitur[i].k.clone());
                        }
                    }
                    let ck = Cek::dari(idx.iter().map(|&i| self.tampil(Kunci::Fitur(i))));
                    let (b2, c2) = self.baris(ui, &format!("fm-grup:{g}"), 1, true, Some(ck), Ikon::Folder, g, &format!("{} objek", jenis.len()), None, false);
                    if let Some(v) = c2 {
                        for &i in &idx {
                            self.set_on(Kunci::Fitur(i), v);
                        }
                    }
                    if b2 {
                        for j in &jenis {
                            let sub: Vec<usize> = idx.iter().copied().filter(|&i| pm.fitur[i].k == *j).collect();
                            self.jenis_fitur(ui, &format!("fm-j:{g}:{j}"), 2, j, &sub, pm, &cocok);
                        }
                    }
                }
                let mut tanpa: Vec<String> = Vec::new();
                for f in pm.fitur.iter().filter(|f| f.attr_s("grup").is_empty()) {
                    if !tanpa.contains(&f.k) {
                        tanpa.push(f.k.clone());
                    }
                }
                for j in &tanpa {
                    let sub: Vec<usize> = (0..pm.fitur.len()).filter(|&i| pm.fitur[i].k == *j && pm.fitur[i].attr_s("grup").is_empty()).collect();
                    self.jenis_fitur(ui, &format!("fm-j::{j}"), 1, j, &sub, pm, &cocok);
                }
                let (b2, c2) = self.baris(ui, "fmp", 1, !pm.titik.is_empty(), Some(Cek::b(self.lp("fmp"))), Ikon::Pin, "Titik pick-up", &format!("{} file", pm.titik.len()), None, false);
                if let Some(v) = c2 {
                    self.set_lapis("fmp", v);
                }
                if b2 {
                    for (i, t) in pm.titik.iter().enumerate() {
                        if cocok(&t.nm) {
                            self.daun(ui, Kunci::Titik(i), 2, Ikon::Titik, &t.nm, &t.p.len().to_string());
                        }
                    }
                }
            }
            // ---------------- Arsip GIS
            let objs: Vec<ObjPohon> = l.gis.iter().enumerate().map(|(i, t)| ObjPohon { kunci: format!("gis:{}", t.nm), k: Some(Kunci::Gis(i)), ms: None, nm: t.nm.clone(), ket: format!("{} objek", fmt_ribu(t.jumlah_objek())), ik: Ikon::Globe(rgb(t.col)) }).collect();
            self.grup_berfolder(ui, "gis", "gis", "Arsip GIS", Ikon::Dunia, &objs, &cocok);
            // ---------------- Gambar geofisika (penampang tegak)
            if !l.geov.is_empty() {
                let kk: Vec<Kunci> = (0..l.geov.len()).map(Kunci::GeoV).collect();
                let isi_gv = |i: usize| (l.geov[i].nm.clone(), "penampang".to_string(), Ikon::Gambar);
                self.grup_daftar(ui, "geov", "Gambar geofisika", Ikon::Gambar, &kk, &isi_gv, &cocok);
            }
            ui.add_space(10.0);
        });
    }
}
