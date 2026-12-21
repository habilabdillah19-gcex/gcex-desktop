//! Panel kanan: tab Properti (formulir parameter dari SKEMA) dan tab Data (ringkasan, tabel shell, kandidat, sensitivitas, ekspor).
use crate::*;
use eframe::egui::{self, RichText};
use pso_core::npv::SENS_D;
use pso_core::sesi::{fmt_id, per_gram};
use pso_core::skema::{Butir, GRUP_MODEL};
use serde_json::{json, Value};

pub const SENS_LABEL: [(&str, &str); 5] = [("harga", "Harga logam / recovery"), ("proses", "Biaya proses"), ("tambang", "Biaya tambang"), ("diskon", "Tingkat diskonto"), ("kapasitas", "Kapasitas tambang & proses")];
const NPV_ID: [&str; 4] = ["kapTambang", "kapProses", "diskon", "modal"];

impl App {
    pub fn properti(&mut self, ui: &mut egui::Ui) {
        let w = self.w();
        ui.horizontal(|ui| {
            for (t, tk) in [("Properti", TabKanan::Prop), ("Data", TabKanan::Data)] {
                if ui.selectable_label(self.tab_kanan == tk, self.t(t)).clicked() { self.tab_kanan = tk; }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("»").on_hover_text(self.t("Sembunyikan panel properti & data (Ctrl+Shift+B)")).clicked() { self.kanan = false; }
            });
        });
        ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), egui::Stroke::new(1.0, w.garis2));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(4.0);
            match self.tab_kanan { TabKanan::Prop => self.tab_properti(ui), TabKanan::Data => self.tab_data(ui) }
        });
    }

    fn tab_properti(&mut self, ui: &mut egui::Ui) {
        let semua = self.grup == "*";
        let sk = self.s.skema.clone();
        let judul = if semua { "Semua parameter".to_string() } else { self.grup.clone() };
        let mut ada = false;
        let mut isi_judul = true;
        for g in &sk {
            if !semua && g.grup != self.grup { continue; }
            let terlihat: Vec<&Butir> = g.item.iter().filter(|b| b.terlihat(&self.s.nilai)).collect();
            if terlihat.is_empty() { continue; }
            ada = true;
            if isi_judul && !semua { ui.label(RichText::new(self.t(&judul)).strong().size(14.0)); isi_judul = false; }
            if semua { ui.add_space(4.0); ui.label(RichText::new(self.t(&g.grup)).strong()); }
            ui.add_space(2.0);
            for b in terlihat { self.butir(ui, &g.grup, b); }
        }
        if !ada { ui.label(RichText::new(format!("{} ({})", self.t(&judul), self.t("tidak dipakai pada pilihan ini"))).strong()); }
        self.fokus_butir = None;
    }

    fn butir(&mut self, ui: &mut egui::Ui, grup: &str, b: &Butir) {
        let model_grup = GRUP_MODEL.contains(&grup);
        let lbl = self.t(&b.label);
        match b.tipe.as_str() {
            "teks" => { ui.label(RichText::new(self.t(&b.isi)).small().color(self.w().redup)); ui.add_space(4.0); }
            "petaKolom" => self.peta_kolom(ui),
            "pilih" => {
                let opsi = b.opsi_untuk(&self.s.nilai);
                let cur = self.s.nilai.get(&b.id).and_then(|v| v.as_str()).unwrap_or("").to_string();
                let sel_txt = opsi.iter().find(|o| o[0] == cur).map(|o| self.t(&o[1])).unwrap_or_default();
                ui.label(lbl);
                let mut baru: Option<String> = None;
                egui::ComboBox::from_id_salt(format!("p_{}", b.id)).width(ui.available_width() - 8.0).selected_text(sel_txt).show_ui(ui, |ui| {
                    for o in &opsi { if ui.selectable_label(o[0] == cur, self.t(&o[1])).clicked() { baru = Some(o[0].clone()); } }
                });
                if let Some(v) = baru { self.s.nilai.insert(b.id.clone(), json!(v)); self.s.rapikan_pilihan(); self.s.model_kotor(); self.belum_simpan = true; self.cache3 = None; }
                ui.add_space(3.0);
            }
            "angka" => {
                let mut v = self.s.f(&b.id);
                if !v.is_finite() { v = 0.0; }
                let lama = v;
                ui.label(lbl.clone());
                // satuan di kanan, isian mengisi sisa lebar: tidak pernah lebih lebar dari panel (dulu lebar isian =
                // available − 70 px sehingga satuan panjang seperti "USD/t per bench" membuat panel melebar terus)
                ui.allocate_ui_with_layout(egui::vec2(ui.available_width() - 4.0, 20.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !b.satuan.is_empty() { ui.label(RichText::new(self.t(&b.satuan)).small().color(self.w().redup)); }
                    let vv = v; let mut d = egui::DragValue::new(&mut v).max_decimals(8);
                    let lo = b.min.unwrap_or(f64::NEG_INFINITY); let hi = b.maks.unwrap_or(f64::INFINITY);
                    d = d.range(lo..=hi);
                    if let Some(l) = b.langkah { d = d.speed(l.max(0.01)); if l >= 1.0 { d = d.max_decimals(0); } } else { d = d.speed(((vv.abs() * 0.01).max(0.01)).min(50.0)); }
                    let r = ui.add_sized([ui.available_width().max(40.0), 20.0], d);
                    if r.has_focus() || r.dragged() { self.fokus_butir = None; }
                    if self.fokus_butir.as_deref() == Some(b.id.as_str()) { r.request_focus(); self.fokus_butir = None; ui.scroll_to_rect(r.rect, Some(egui::Align::Center)); }
                });
                if v != lama {
                    self.s.nilai.insert(b.id.clone(), json!(v));
                    self.belum_simpan = true;
                    if model_grup { self.s.model_kotor(); self.cache3 = None; }
                    if NPV_ID.contains(&b.id.as_str()) { self.s.hitung_npv(); }
                }
                ui.add_space(3.0);
            }
            "teks-isian" => {
                let mut t = self.s.nilai.get(&b.id).and_then(|v| v.as_str()).unwrap_or("").to_string();
                ui.label(lbl);
                let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(ui.available_width() - 8.0));
                if self.fokus_butir.as_deref() == Some(b.id.as_str()) { r.request_focus(); self.fokus_butir = None; }
                if r.changed() { self.s.nilai.insert(b.id.clone(), Value::String(t)); self.belum_simpan = true; if model_grup { self.s.model_kotor(); } }
                ui.add_space(3.0);
            }
            "berkas" | "berkas-multi" => {
                ui.label(lbl);
                ui.horizontal(|ui| {
                    let fokus = self.fokus_butir.as_deref() == Some(b.id.as_str());
                    let r = ui.button(self.t("Pilih berkas…"));
                    if fokus { r.request_focus(); self.fokus_butir = None; ui.scroll_to_rect(r.rect, Some(egui::Align::Center)); }
                    if r.clicked() { self.impor(&b.id); }
                    if let Some(bk) = self.s.berkas.get(&b.id) {
                        let nm = if bk.nama.chars().count() > 34 { format!("{}…", bk.nama.chars().take(32).collect::<String>()) } else { bk.nama.clone() };
                        ui.label(RichText::new(format!("{} {nm}", self.t("Termuat:"))).small().color(self.w().redup));
                        if ui.small_button("×").on_hover_text(self.t("Hapus berkas")).clicked() { self.s.hapus_berkas(&b.id); self.belum_simpan = true; }
                    }
                });
                ui.add_space(3.0);
            }
            _ => {}
        }
    }

    fn peta_kolom(&mut self, ui: &mut egui::Ui) {
        let Some((kol, baris)) = self.s.csv_bm.clone() else { ui.label(RichText::new(self.t("Pilih berkas CSV berkolom koordinat pusat blok dan kadar.")).small().color(self.w().redup)); return };
        for (k, lbl, wajib) in [("x", "Kolom X", true), ("y", "Kolom Y", true), ("z", "Kolom Z", true), ("kadar", "Kolom kadar", true), ("dens", "Kolom densitas", false), ("frac", "Kolom fraksi ore (0–1)", false)] {
            let cur = self.s.nilai["peta"][k].as_str().unwrap_or("").to_string();
            let txt = if cur.is_empty() { self.t("(tidak ada)") } else { cur.parse::<usize>().ok().and_then(|i| kol.get(i).cloned()).unwrap_or_default() };
            ui.label(self.t(lbl));
            let mut baru: Option<String> = None;
            egui::ComboBox::from_id_salt(format!("pk_{k}")).width(ui.available_width() - 8.0).selected_text(txt).show_ui(ui, |ui| {
                if !wajib && ui.selectable_label(cur.is_empty(), self.t("(tidak ada)")).clicked() { baru = Some(String::new()); }
                for (i, c) in kol.iter().enumerate() { if ui.selectable_label(cur == i.to_string(), c).clicked() { baru = Some(i.to_string()); } }
            });
            if let Some(v) = baru { self.s.nilai["peta"][k] = Value::String(v); self.s.model_kotor(); }
            ui.add_space(3.0);
        }
        ui.label(RichText::new(format!("{} {}", fmt_id(baris.len() as f64, 0), self.t("baris data."))).small().color(self.w().redup));
    }

    // ---------------- tab Data ----------------
    fn blok_data(&mut self, ui: &mut egui::Ui, judul: &str, isi: impl FnOnce(&mut Self, &mut egui::Ui)) {
        ui.label(RichText::new(self.t(judul)).strong());
        egui::Frame::new().fill(self.w().kotak).stroke(egui::Stroke::new(1.0, self.w().garis2)).inner_margin(6).show(ui, |ui| { ui.set_width(ui.available_width()); isi(self, ui); });
        ui.add_space(6.0);
    }
    fn dl(&self, ui: &mut egui::Ui, id: &str, baris: Vec<(String, String)>) {
        egui::Grid::new(id).num_columns(2).spacing([10.0, 2.0]).show(ui, |ui| {
            for (k, v) in baris { ui.label(RichText::new(self.t(&k)).color(self.w().redup)); ui.label(v); ui.end_row(); }
        });
    }

    fn tab_data(&mut self, ui: &mut egui::Ui) {
        // Block model
        let m = self.s.model.clone();
        let valid = self.s.model_valid;
        self.blok_data(ui, "Block model", |a, ui| {
            let rows = match &m {
                Some(m) => vec![("Grid".into(), format!("{} × {} × {}", m.nx, m.ny, m.nz)), ("Ukuran blok".into(), format!("{} × {} × {} m", m.dx, m.dy, m.dz)),
                    ("Origin X / Y".into(), format!("{} / {}", fmt_id(m.x0, 1), fmt_id(m.y0, 1))), ("Origin Z".into(), fmt_id(m.z0, 1)), ("Jumlah blok".into(), fmt_id((m.nx * m.ny * m.nz) as f64, 0)),
                    ("Status".into(), a.t(if valid { "terkini" } else { "perlu dibangun ulang" }))],
                None => vec![("Status".into(), a.t("belum dibangun"))],
            };
            a.dl(ui, "dl_model", rows);
        });
        // Berkas
        let rows: Vec<(String, String)> = self.s.berkas.iter().map(|(k, b)| (k.clone(), if b.nama.chars().count() > 34 { format!("{}…", b.nama.chars().take(32).collect::<String>()) } else { b.nama.clone() })).collect();
        self.blok_data(ui, "Berkas data", |a, ui| { if rows.is_empty() { a.dl(ui, "dl_berkas", vec![("Berkas".into(), a.t("belum ada"))]); } else { a.dl(ui, "dl_berkas", rows); } });
        // Shell
        self.tabel_shell(ui);
        // Kandidat
        let kand: Vec<(f64, usize, f64, f64, f64, f64, bool)> = self.s.hasil.as_ref().map(|h| h.k.kandidat.iter().take(60).map(|k| (k.rl, k.sel, k.st.tot, k.st.ore, k.st.sr, k.st.nilai_dasar, k.tak_layak)).collect()).unwrap_or_default();
        if !kand.is_empty() {
            let sr_s = if self.s.s("srSatuan") == "bcmt" { "bcm/t" } else { "t/t" };
            self.blok_data(ui, "Kandidat lantai pushback", |a, ui| {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    egui::Grid::new("t_kand").striped(true).show(ui, |ui| {
                        for h in ["RL lantai".to_string(), a.t("Sel"), "Total kt".to_string(), "Ore kt".to_string(), format!("SR {sr_s}"), a.t("Nilai juta USD")] { ui.label(RichText::new(h).strong().small()); }
                        ui.end_row();
                        for (rl, sel, tot, ore, sr, nd, tl) in &kand {
                            let c = if *nd < 0.0 { a.w().galat } else { a.w().teks };
                            ui.colored_label(c, format!("{}{}", fmt_id(*rl, 1), if *tl { format!(" ({})", a.t("tak layak")) } else { String::new() }));
                            ui.colored_label(c, sel.to_string());
                            ui.colored_label(c, fmt_id(tot / 1e3, 0)); ui.colored_label(c, fmt_id(ore / 1e3, 1)); ui.colored_label(c, fmt_id(*sr, 1)); ui.colored_label(c, fmt_id(nd / 1e6, 2));
                            ui.end_row();
                        }
                    });
                });
            });
        }
        // Sensitivitas
        if let Some(sn) = self.s.sensitivitas() {
            let j0 = SENS_D.iter().position(|d| *d == -0.2).unwrap();
            let j1 = SENS_D.iter().position(|d| *d == 0.2).unwrap();
            let mut baris: Vec<(&str, f64, f64)> = sn.garis.iter().map(|(id, v)| (*id, v[j0], v[j1])).collect();
            baris.sort_by(|a, b| (b.2 - b.1).abs().partial_cmp(&(a.2 - a.1).abs()).unwrap_or(std::cmp::Ordering::Equal));
            let lab = self.s.hasil.as_ref().and_then(|h| h.k.shell.get(sn.shell)).map(|s| s.label.clone()).unwrap_or_default();
            self.blok_data(ui, "Sensitivitas NPV (juta USD)", |a, ui| {
                ui.label(RichText::new(format!("{} · {}", a.t(&lab), a.dwi(if sn.terbaik { "kasus terbaik" } else { "kasus terburuk" }, if sn.terbaik { "best case" } else { "worst case" }))).small().color(a.w().redup));
                egui::Grid::new("t_sens").striped(true).show(ui, |ui| {
                    for h in ["Variabel", "−20 %", "Dasar", "+20 %"] { ui.label(RichText::new(a.t(h)).strong().small()); }
                    ui.end_row();
                    for (id, lo, hi) in baris {
                        ui.label(a.t(SENS_LABEL.iter().find(|x| x.0 == id).map_or("", |x| x.1)));
                        ui.label(fmt_id(lo / 1e6, 2)); ui.label(fmt_id(sn.dasar / 1e6, 2)); ui.label(fmt_id(hi / 1e6, 2)); ui.end_row();
                    }
                });
                ui.label(RichText::new(a.t("Klasifikasi ore tetap; diurutkan dari pengaruh terbesar. Grafik lengkap: tab Sensitivitas NPV.")).small().color(a.w().redup));
            });
        }
        // Ekspor
        let ada = self.ada_hasil();
        self.blok_data(ui, "Ekspor shell terpilih", |a, ui| {
            let w = ui.available_width();
            let tt: Vec<String> = ["Permukaan shell (STR + DTM Surpac)","Outline crest & lantai (STR)","Blok tergali (CSV)","Block model + shell (.mdl)","Ringkasan shell (CSV)"].iter().map(|x| a.t(x)).collect();
            let b = |ui: &mut egui::Ui, i: usize| ui.add_enabled(ada, egui::Button::new(tt[i].as_str()).min_size(egui::vec2(w, 22.0))).clicked();
            if b(ui, 0) { a.e_str(); }
            if b(ui, 1) { a.e_outline(); }
            if b(ui, 2) { a.e_blok(); }
            if b(ui, 3) { a.e_mdl(); }
            if b(ui, 4) { a.e_ringkas(); }
        });
    }

    fn tabel_shell(&mut self, ui: &mut egui::Ui) {
        let Some(h) = self.s.hasil.as_ref() else {
            self.blok_data(ui, "Shell", |a, ui| { ui.label(RichText::new(a.t("Belum ada hasil.")).color(a.w().redup)); });
            return;
        };
        let pg = per_gram(h.param.get("satHarga").and_then(|v| v.as_str()).unwrap_or("g"));
        let sat_l = h.param.get("satHarga").and_then(|v| v.as_str()).unwrap_or("g").to_string();
        let sr_s = if self.s.s("srSatuan") == "bcmt" { "bcm/t" } else { "t/t" };
        let npv = self.s.npv.clone();
        let rows: Vec<_> = h.k.shell.iter().map(|s| (s.label.clone(), s.st.tot, s.st.ore, s.st.kadar, s.st.logam_gram / pg, s.st.sr, s.st.nilai_dasar)).collect();
        let pil = self.s.shell_pilih;
        let mut klik: Option<usize> = None;
        self.blok_data(ui, "Shell", |a, ui| {
            egui::ScrollArea::horizontal().show(ui, |ui| {
                egui::Grid::new("t_shell").striped(true).spacing([8.0, 2.0]).show(ui, |ui| {
                    let hd = ["Shell".to_string(), "Total kt".into(), "Ore kt".into(), a.t("Kadar"), format!("{} {sat_l}", a.t("Logam")), format!("SR {sr_s}"), a.t("Nilai juta USD"), a.t("NPV terbaik"), a.t("NPV terburuk"), a.t("Umur thn")];
                    for t in hd { ui.label(RichText::new(t).strong().small()); }
                    ui.end_row();
                    for (x, (lab, tot, ore, kad, logam, sr, nd)) in rows.iter().enumerate() {
                        let c = if *nd < 0.0 { a.w().galat } else { a.w().teks };
                        let sel = x as i64 == pil;
                        let r = ui.selectable_label(sel, RichText::new(a.t(lab)).color(c));
                        if r.clicked() { klik = Some(x); }
                        for t in [fmt_id(tot / 1e3, 0), fmt_id(ore / 1e3, 1), fmt_id(*kad, 2), fmt_id(*logam, 0), fmt_id(*sr, 1), fmt_id(nd / 1e6, 2)] { ui.colored_label(c, t); }
                        match npv.as_ref().and_then(|n| n.get(x)) {
                            Some(n) => { ui.colored_label(c, fmt_id(n.terbaik / 1e6, 2)); ui.colored_label(c, fmt_id(n.terburuk / 1e6, 2)); ui.colored_label(c, fmt_id(n.tahun, 1)); }
                            None => { for _ in 0..3 { ui.label("–"); } }
                        }
                        ui.end_row();
                    }
                });
            });
            ui.label(RichText::new(a.t("Klik baris untuk menampilkan shell di peta dan untuk ekspor.")).small().color(a.w().redup));
        });
        if let Some(x) = klik { self.pilih_shell(x); self.simpul = format!("shell:{x}"); }
    }
}
