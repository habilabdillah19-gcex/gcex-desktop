//! Menu utama, bilah alat, bilah status dan dialog.
use crate::*;
use eframe::egui::{self, RichText};
use pso_core::sesi::{fmt_id, Jenis};
use crate::ui_pohon::{TREE_OPTIMASI, TREE_PEMODELAN};

impl App {
    fn mi(&mut self, ui: &mut egui::Ui, teks: &str, kbd: &str, aktif: bool) -> bool {
        let t = self.t(teks);
        let label = if kbd.is_empty() { t } else { format!("{t}    {kbd}") };
        let r = ui.add_enabled(aktif, egui::Button::new(label).frame(false)).clicked();
        if r { ui.close(); }
        r
    }
    fn mi_cek(&mut self, ui: &mut egui::Ui, teks: &str, aktif: bool) -> bool {
        let t = self.t(teks);
        let r = ui.selectable_label(aktif, t).clicked();
        if r { ui.close(); }
        r
    }
    fn mi_impor(&mut self, ui: &mut egui::Ui, teks: &str, id: &str) {
        if self.mi(ui, teks, "", true) { self.impor_menu(id); }
    }
    pub fn pilih_grup(&mut self, g: &str, fokus: Option<&str>) {
        self.grup = g.to_string();
        self.simpul = if g == "*" { "param".into() } else { format!("grup:{g}") };
        self.tab_kanan = TabKanan::Prop;
        self.fokus_butir = fokus.map(|s| s.to_string());
        if !self.kanan { self.kanan = true; }
    }

    pub fn bilah_menu(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::MenuBar::new().ui(ui, |ui| {
            ui.label(RichText::new("Pit Shell Optimization").strong());
            ui.add_space(8.0);
            ui.menu_button(self.t("Berkas"), |ui| {
                if self.mi(ui, "Proyek baru", "Ctrl+N", true) { self.dialog = Some(Dialog::Konfirmasi(Tunda::Baru)); }
                if self.mi(ui, "Buka proyek…", "Ctrl+O", true) { self.buka_proyek_dialog(); }
                if self.mi(ui, "Simpan proyek (.owproj)", "Ctrl+S", true) { self.simpan_proyek(); }
                if self.mi(ui, "Simpan proyek sebagai…", "Ctrl+Shift+S", true) { self.simpan_sebagai(); }
                if self.mi(ui, "Properti proyek…", "", true) { self.pilih_grup("Proyek", Some("namaProyek")); }
                ui.separator();
                ui.menu_button(self.t("Parameter (JSON)"), |ui| {
                    if self.mi(ui, "Impor parameter…", "", true) { self.muat_parameter(); }
                    if self.mi(ui, "Ekspor parameter", "", true) { self.simpan_parameter(); }
                });
                ui.separator();
                let (ada, wil) = (self.ada_hasil(), self.s.wilayah.is_some());
                ui.menu_button(self.t("Ekspor"), |ui| {
                    if self.mi(ui, "Permukaan shell (STR + DTM Surpac)", "", ada) { self.e_str(); }
                    if self.mi(ui, "Outline crest & lantai (STR)", "", ada) { self.e_outline(); }
                    ui.separator();
                    if self.mi(ui, "Blok tergali (CSV)", "", ada) { self.e_blok(); }
                    if self.mi(ui, "Block model + shell (.mdl Surpac)", "", ada) { self.e_mdl(); }
                    if self.mi(ui, "Ringkasan shell (CSV)", "", ada) { self.e_ringkas(); }
                    ui.separator();
                    if self.mi(ui, "Poligon wilayah (STR)…", "", wil) { self.e_wilayah(); }
                });
                ui.separator();
                let keluar = self.dwi("Keluar", "Exit");
                if self.mi(ui, &keluar, "", true) { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
            });
            ui.menu_button(self.t("Data"), |ui| {
                ui.menu_button(self.t("Bor GC"), |ui| { for (t, id) in [("Collar (CSV)…", "collarGC"), ("Survey (CSV)…", "surveyGC"), ("Assay (CSV)…", "assayGC")] { self.mi_impor(ui, t, id); } });
                ui.menu_button(self.t("Bor EXP"), |ui| { for (t, id) in [("Collar (CSV)…", "collarEXP"), ("Survey (CSV)…", "surveyEXP"), ("Assay (CSV)…", "assayEXP")] { self.mi_impor(ui, t, id); } });
                ui.menu_button(self.t("Wireframe"), |ui| { for (t, id) in [("Wireframe GC (.str + .dtm)…", "wfGC"), ("Wireframe EXP (.str + .dtm)…", "wfEXP")] { self.mi_impor(ui, t, id); } });
                self.mi_impor(ui, "Block model (CSV / .mdl)…", "csvBM");
                ui.separator();
                self.mi_impor(ui, "Topografi (.str + .dtm)…", "dtmTopo");
                self.mi_impor(ui, "Pit eksisting (.str + .dtm)…", "dtmPit");
                self.mi_impor(ui, "Koridor vein (polyline STR)…", "strKoridor");
            });
            ui.menu_button(self.t("Model"), |ui| {
                // grup yang tidak punya isian pada pilihan sekarang (mis. Estimasi kadar saat sumber bukan data proyek) nonaktif
                for g in TREE_PEMODELAN {
                    let a = self.grup_tampil(g);
                    if self.mi(ui, &format!("{g}…"), "", a) { self.pilih_grup(g, None); }
                }
                ui.separator();
                if self.mi(ui, "Semua parameter", "", true) { self.pilih_grup("*", None); }
            });
            ui.menu_button(self.t("Optimasi"), |ui| {
                if self.mi(ui, "Jalankan optimasi", "F5", !self.sibuk()) { self.jalankan(&ctx); }
                ui.separator();
                for g in TREE_OPTIMASI {
                    if self.mi(ui, &format!("{g}…"), "", true) { self.pilih_grup(g, None); }
                }
                ui.separator();
                ui.menu_button(self.t("Wilayah"), |ui| {
                    if self.mi(ui, "Gambar persegi di peta", "", true) { self.alat_wilayah(AlatPeta::Persegi); }
                    if self.mi(ui, "Digitasi poligon di peta", "", true) { self.alat_wilayah(AlatPeta::Poligon); }
                    self.mi_impor(ui, "Impor poligon STR…", "strWilayah");
                    let wil = self.s.wilayah.is_some();
                    if self.mi(ui, "Hapus wilayah", "", wil) { self.s.hapus_wilayah(); self.cache3 = None; }
                });
            });
            ui.menu_button(self.t("Tampilan"), |ui| {
                ui.menu_button(self.t("Viewport"), |ui| {
                    for (v, t, k) in [(Vp::Bagi, "Peta + penampang", "Ctrl+1"), (Vp::Peta, "Peta denah", "Ctrl+2"), (Vp::Penampang, "Penampang", "Ctrl+3"), (Vp::Grafik, "Grafik shell", "Ctrl+4"), (Vp::Log, "Catatan proses", "Ctrl+5"), (Vp::D3, "Tampilan 3D", "Ctrl+6"), (Vp::Sens, "Sensitivitas NPV", "Ctrl+7")] {
                        if self.mi(ui, t, k, true) { self.vp = v; }
                    }
                });
                ui.menu_button(self.t("Lapisan peta"), |ui| {
                    for (v, t) in [(Lapisan::Topo, "Topografi"), (Lapisan::Kadar, "Kadar tertinggi per kolom"), (Lapisan::Shell, "Dasar shell terpilih")] { let a = self.lap == v; if self.mi_cek(ui, t, a) { self.lap = v; } }
                });
                ui.separator();
                ui.menu_button(self.t("Tema"), |ui| {
                    for (v, t) in [(Tema::Terang, "Terang"), (Tema::Gelap, "Gelap")] { let a = self.tema == v; if self.mi_cek(ui, t, a) { self.atur_tema(&ctx, v); } }
                });
                ui.menu_button(self.t("Latar grafik"), |ui| {
                    for (v, t) in [(Latar::Hitam, "Hitam"), (Latar::Putih, "Putih"), (Latar::Tema, "Ikuti tema")] { let a = self.latar == v; if self.mi_cek(ui, t, a) { self.latar = v; self.cache3 = None; } }
                });
                ui.menu_button(self.t("Bahasa"), |ui| {
                    for (v, t) in [(Bahasa::Id, "Bahasa Indonesia"), (Bahasa::En, "English")] { let a = self.bhs == v; if ui.selectable_label(a, t).clicked() { self.bhs = v; ui.close(); } }
                });
                ui.separator();
                let k = self.kiri; if self.mi_cek(ui, "Project tree    Ctrl+B", k) { self.kiri = !k; }
                let k = self.kanan; if self.mi_cek(ui, "Panel properti & data    Ctrl+Shift+B", k) { self.kanan = !k; }
                ui.separator();
                if self.mi(ui, "Layar penuh", "F11", true) { self.layar_penuh = !self.layar_penuh; ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.layar_penuh)); }
                if self.mi(ui, "Mode presentasi", "Ctrl+Shift+F", true) { self.presentasi = !self.presentasi; }
            });
            ui.menu_button(self.t("Bantuan"), |ui| {
                ui.menu_button(self.dwi("Demo langsung (kursor bekerja sendiri)", "Live demo (the cursor works by itself)"), |ui| {
                    for (v, nm) in naskah_pushback::PAMER {
                        let tip = self.dwi("±4,5 menit dengan data latihan fiktif. Proyek Anda kembali seperti semula sesudahnya; Esc = berhenti.", "About 4.5 minutes with fictitious training data. Your project is restored afterwards; Esc = stop.");
                        if ui.button(format!("▶ {}", nm[usize::from(self.bhs == Bahasa::En)])).on_hover_text(tip).clicked() { self.pamer = Some(v); ui.close(); }
                    }
                });
                if self.mi(ui, "Demo terpandu", "", true) { self.mulai_demo(&ctx); }
                if self.mi(ui, "Panduan pengguna", "F1", true) { self.dialog = Some(Dialog::Panduan); }
                if self.mi(ui, "Pintasan papan ketik", "", true) { self.dialog = Some(Dialog::Pintasan); }
                if self.mi(ui, "Lisensi GC-Ex", "", true) { self.dialog = Some(Dialog::Lisensi); }
                if self.mi(ui, "Tentang Pit Shell Optimization", "", true) { self.dialog = Some(Dialog::Tentang); }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(self.t(&self.s.nama_proyek())).strong());
            });
        });
    }

    pub fn set_nilai_teks(&mut self, k: &str, v: &str) {
        self.s.nilai.insert(k.into(), v.into());
        self.s.rapikan_pilihan();
        self.s.model_kotor();
        self.belum_simpan = true;
    }

    fn tombol(&mut self, ui: &mut egui::Ui, teks: &str, tip: &str, aktif: bool, tekan: bool) -> bool {
        let t = self.t(teks);
        let mut b = egui::Button::new(t).selected(tekan);
        if tekan { b = b.fill(self.w().pilih); }
        ui.add_enabled(aktif, b).on_hover_text(self.t(tip)).clicked()
    }

    pub fn bilah_alat(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal_centered(|ui| {
            let k = self.kiri;
            if self.tombol(ui, "◧", "Tampilkan / sembunyikan project tree (Ctrl+B)", true, k) { self.kiri = !k; }
            ui.separator();
            if self.tombol(ui, "Baru", "Proyek baru (Ctrl+N)", true, false) { self.dialog = Some(Dialog::Konfirmasi(Tunda::Baru)); }
            if self.tombol(ui, "Buka", "Buka proyek .owproj (Ctrl+O)", true, false) { self.buka_proyek_dialog(); }
            if self.tombol(ui, "Simpan", "Simpan proyek .owproj (Ctrl+S)", true, false) { self.simpan_proyek(); }
            ui.separator();
            let sibuk = self.sibuk();
            let j = egui::Button::new(RichText::new(format!("▶ {}", self.t("Jalankan optimasi"))).strong().color(egui::Color32::WHITE)).fill(self.w().oke);
            if ui.add_enabled(!sibuk, j).on_hover_text(self.t("Jalankan optimasi (F5)")).clicked() { self.jalankan(&ctx); }
            ui.separator();
            let a = self.alat;
            if self.tombol(ui, "Wilayah", "Gambar persegi wilayah: seret di peta", true, a == AlatPeta::Persegi) { self.alat_wilayah(AlatPeta::Persegi); }
            if self.tombol(ui, "Poligon", "Digitasi poligon wilayah: klik titik di peta; klik ganda atau Enter menutup, Backspace hapus titik terakhir, Esc batal", true, a == AlatPeta::Poligon) { self.alat_wilayah(AlatPeta::Poligon); }
            if self.tombol(ui, "Hapus wilayah", "Hapus wilayah", self.s.wilayah.is_some(), false) { self.s.hapus_wilayah(); self.cache3 = None; }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let k = self.kanan;
                if self.tombol(ui, "◨", "Tampilkan / sembunyikan panel properti & data (Ctrl+Shift+B)", true, k) { self.kanan = !k; }
                let lp = self.layar_penuh;
                if self.tombol(ui, "⛶", "Layar penuh (F11)", true, lp) { self.layar_penuh = !lp; ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.layar_penuh)); }
                let t = if self.tema == Tema::Terang { Tema::Gelap } else { Tema::Terang };
                if self.tombol(ui, "◐", "Ganti tema terang / gelap", true, false) { self.atur_tema(&ctx, t); }
                let en = self.bhs == Bahasa::En;
                if ui.button(if en { "ID" } else { "EN" }).on_hover_text(if en { "Bahasa Indonesia" } else { "English" }).clicked() { self.bhs = if en { Bahasa::Id } else { Bahasa::En }; }
            });
        });
    }

    pub fn bilah_status(&mut self, ui: &mut egui::Ui) {
        let w = self.w();
        ui.horizontal_centered(|ui| {
            let (txt, j) = self.s.status.clone();
            let c = match j { Jenis::Galat => w.galat, Jenis::Jalan => w.oke, Jenis::Info => w.status_teks };
            ui.label(RichText::new(self.t(&txt)).color(c));
            if let Some(k) = &self.kerja {
                ui.add(egui::ProgressBar::new(k.f.clamp(0.0, 1.0) as f32).desired_width(180.0).show_percentage());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let k = match self.kursor { Some(k) => format!("X {} · Y {}", fmt_id(k[0], 1), fmt_id(k[1], 1)), None => "X – · Y –".into() };
                ui.label(RichText::new(k).monospace());
            });
        });
    }

    pub fn dialog_aktif(&mut self, ctx: &egui::Context) {
        let Some(d) = self.dialog.clone() else { return };
        let mut tutup = false;
        let judul = match &d {
            Dialog::Lisensi => self.dwi("Lisensi GC-Ex", "GC-Ex license"),
            Dialog::Panduan => self.dwi("Panduan pengguna", "User guide"),
            Dialog::Tentang => self.dwi("Tentang Pit Shell Optimization", "About Pit Shell Optimization"),
            Dialog::Pintasan => self.dwi("Pintasan papan ketik", "Keyboard shortcuts"),
            Dialog::Konfirmasi(_) => self.dwi("Konfirmasi", "Confirm"),
            Dialog::Galat(_) => self.dwi("Galat", "Error"),
            Dialog::Nama => self.dwi("Simpan proyek sebagai", "Save project as"),
        };
        egui::Window::new(judul).collapsible(false).resizable(matches!(d, Dialog::Panduan)).default_size([820.0, 620.0]).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            match &d {
                Dialog::Lisensi => { if self.ui_info_lisensi(ui) { tutup = true; } }
                Dialog::Panduan => { egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.7).show(ui, |ui| tampil_panduan(ui)); }
                Dialog::Tentang => {
                    ui.label(RichText::new(format!("Pit Shell Optimization {} {}", self.dwi("versi", "version"), VERSI)).strong());
                    ui.label(self.dwi("(keluarga GC-Ex, aplikasi Rust native)", "(GC-Ex family, native Rust application)"));
                    ui.label("Copyright © 2026 Habil Abdillah. Hak cipta dilindungi undang-undang.");
                    ui.label(self.dwi("Optimasi pit shell dan pushback berbasis block model (max-closure min-cut, aturan lebar lantai dan SR), ekspor permukaan ke STR/DTM Surpac. Bekerja offline.", "Block-model based pit shell and pushback optimization (max-closure min-cut, floor-width and SR rules), surface export to Surpac STR/DTM. Works offline."));
                    ui.colored_label(self.w().amber, self.dwi("Shell adalah hasil optimasi, bukan desain pit: belum ada bench, berm, jalan angkut, atau sudut geoteknik rinci.", "A shell is an optimization result, not a pit design: no benches, berms, haul roads or detailed geotechnical angles yet."));
                }
                Dialog::Pintasan => {
                    egui::Grid::new("pintasan").num_columns(2).striped(true).show(ui, |ui| {
                        for (a, b) in [("Ctrl+N", "Proyek baru"), ("Ctrl+O", "Buka proyek"), ("Ctrl+S", "Simpan proyek"), ("Ctrl+Shift+S", "Simpan proyek sebagai"), ("F5", "Jalankan optimasi"), ("F1", "Panduan pengguna"), ("Ctrl+1 … Ctrl+7", "Ganti viewport"),
                            ("Ctrl+B / Ctrl+Shift+B", "Tutup / buka project tree / panel properti"), ("F11", "Layar penuh"), ("Ctrl+Shift+F", "Mode presentasi"), ("+ / −", "Kecepatan demo"), ("Esc", "Tutup menu / batalkan gambar wilayah")] {
                            ui.label(RichText::new(a).monospace()); ui.label(self.t(b)); ui.end_row();
                        }
                    });
                }
                Dialog::Konfirmasi(t) => {
                    if let Tunda::Impor(id) = t {
                        let v = App::prasyarat_impor(id).into_iter().find(|(k, _)| *k == "sumber").map_or("", |(_, v)| v);
                        let lbl = self.s.skema.iter().flat_map(|g| g.item.iter()).find(|i| i.id == "sumber").and_then(|i| i.opsi.iter().find(|o| o[0] == v).map(|o| o[1].clone())).unwrap_or_default();
                        ui.label(self.dwi(&format!("Berkas ini dipakai pada sumber data \"{lbl}\". Ganti sumber data sekarang? Block model akan dibangun ulang."),
                            &format!("This file is used with the data source \"{}\". Switch the data source now? The block model will be rebuilt.", self.t(&lbl))));
                    } else {
                        ui.label(self.dwi("Mulai proyek baru? Parameter, berkas, dan hasil yang belum disimpan akan hilang.", "Start a new project? Unsaved parameters, files and results will be lost."));
                    }
                    ui.horizontal(|ui| {
                        if ui.button(self.dwi("Ya", "Yes")).clicked() { match t { Tunda::Baru => self.baru_proyek(), Tunda::Impor(id) => { let id = id.clone(); self.dialog = None; self.impor_lanjut(&id); } Tunda::Buka => {} } tutup = true; }
                        if ui.button(self.dwi("Batal", "Cancel")).clicked() { tutup = true; }
                    });
                }
                Dialog::Galat(m) => { ui.label(m); }
                Dialog::Nama => {
                    ui.label(self.dwi("Nama proyek:", "Project name:"));
                    let r = ui.text_edit_singleline(&mut self.nama_baru);
                    r.request_focus();
                    ui.horizontal(|ui| {
                        if ui.button("OK").clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) { self.simpan_sebagai_lanjut(); tutup = true; }
                        if ui.button(self.dwi("Batal", "Cancel")).clicked() { tutup = true; }
                    });
                }
            }
            if matches!(d, Dialog::Panduan | Dialog::Tentang | Dialog::Pintasan | Dialog::Galat(_)) && ui.button(self.dwi("Tutup", "Close")).clicked() { tutup = true; }
        });
        if tutup { self.dialog = None; }
    }
}

/// Panduan pengguna (pso-rs/PANDUAN_PENGGUNAAN.md) tertanam di exe: tetap ada walau berkas di folder aplikasi terhapus.
pub const PANDUAN: &str = include_str!("../../PANDUAN_PENGGUNAAN.md");

/// Tampilan Markdown sederhana: judul, tabel (kolom monospace), blok kode, butir, teks tebal/miring dibuang tandanya.
pub fn tampil_panduan(ui: &mut egui::Ui) {
    let bersih = |t: &str| t.replace("**", "").replace('`', "").replace("<v>", "‹v›");
    let mut kode = false;
    for l in PANDUAN.lines() {
        if l.starts_with("```") { kode = !kode; continue; }
        if kode { ui.label(RichText::new(l).monospace().small()); continue; }
        let t = l.trim();
        if let Some(h) = t.strip_prefix("# ") { ui.heading(bersih(h)); }
        else if let Some(h) = t.strip_prefix("## ") { ui.add_space(8.0); ui.label(RichText::new(bersih(h)).strong().size(16.0)); }
        else if let Some(h) = t.strip_prefix("### ") { ui.add_space(4.0); ui.label(RichText::new(bersih(h)).strong()); }
        else if t.starts_with('|') {
            if t.chars().all(|c| matches!(c, '|' | '-' | ' ' | ':')) { continue; }
            let sel: Vec<String> = t.trim_matches('|').split('|').map(|c| bersih(c.trim())).collect();
            ui.horizontal_wrapped(|ui| { for (i, c) in sel.iter().enumerate() { if i > 0 { ui.label("·"); } ui.label(if i == 0 { RichText::new(c).strong() } else { RichText::new(c) }); } });
        }
        else if let Some(b) = t.strip_prefix("- ") { ui.horizontal_wrapped(|ui| { ui.label("•"); ui.label(bersih(b)); }); }
        else if let Some(b) = t.strip_prefix("> ") { ui.label(RichText::new(bersih(b)).italics()); }
        else if t.is_empty() { ui.add_space(2.0); }
        else { ui.label(bersih(t)); }
    }
}
