//! GC-Ex Block Model native: jendela, bilah menu, Project Tree, Properti. Hitungan berada di `bm-core`.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod bahasa;
mod demo;
mod dig;
mod gerbang;
mod impor;
mod kamera;
mod kerja;
mod lapis;
mod lapor;
mod pandang;
mod pohon;
mod rapi;
mod rekam;
mod render3d;
mod sesi;
mod tambang;
mod tampil;
mod tema;
mod titipan;
mod ui_blok;
mod ui_dig;
mod ui_lapor;
mod ui_lembar;
mod ui_proyek;
mod ui_spasial;
mod ui_tambang;
mod ui_vein;
mod vein;
#[cfg(test)]
mod uji_ui;

use crate::bahasa::tr;
use bm_core::folder::Folder;
use bm_core::lisensi::{Penyimpan, folder_appdata};
use bm_core::lokal::{self, Entri, Lokal, Pref};
use bm_core::proyek::Proyek;
use bm_core::waktu;
use eframe::egui;
use gerbang::{Gerbang, Lisensi};
use serde_json::json;
use sesi::{Bersama, Dialog, LetakSumber, Tampak, Tunda, kunci};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const VERSI: &str = env!("CARGO_PKG_VERSION");
pub const HAK_CIPTA: &str = "© Copyright Habil Abdillah 2026";

pub fn judul() -> String {
    format!("GC-Ex Block Model {VERSI} (prototipe native)")
}

struct Kabar {
    teks: String,
    awas: bool,
    sejak: Instant,
}

pub struct App {
    pub pilih: String,
    pub rapi: rapi::Rapi,
    /// kotak isian memegang papan tik di akhir gambar sebelumnya
    pub ketik: bool,
    pub demo: Option<demo::Demo>,
    pub sp: lapis::Spasial,
    pub dig: dig::Dig,
    pub cetak: ui_lembar::Cetak,
    /// As-Mined
    pub tb: tambang::Tambang,
    pub lp: lapor::Lapor,
    pub sv: vein::Urat,
    gelap: bool,
    layar_penuh: bool,
    pub gerbang: Gerbang,
    /// layar aktivasi dibuka dari menu saat lisensi masih sah
    pub gerbang_batal: bool,
    pub lisensi: Option<Lisensi>,
    pub kerja: kerja::Kerja,
    pub akar: PathBuf,
    pub pref: Bersama<Pref>,
    /// dipegang pekerjaan latar; jendela tidak pernah mengunci ini
    pub lokal: Bersama<Lokal>,
    pub pengguna: String,
    pub perangkat: String,
    pub sesi: String,
    pub daftar: Vec<Entri>,
    pub folder_terakhir: Option<PathBuf>,

    pub v: tampil::Tampil,
    pub impor: Option<impor::Impor>,
    pub proyek: Option<Proyek>,
    /// naik setiap project di jendela diganti
    pub nomor: u64,
    /// naik setiap ada perubahan
    pub ubah: u64,
    /// perubahan sampai nomor ini sudah tersimpan di komputer ini / di folder
    pub aman_lokal: u64,
    pub aman_folder: u64,
    pub lokal_galat: String,
    pub kotor_sejak: Option<Instant>,
    pub folder: Option<Bersama<Folder>>,
    pub tampak: Tampak,
    /// folder project ini yang belum terhubung, dan rev terakhir yang kita kenal
    pub tertunda: Option<(PathBuf, i64)>,
    pub sumber: LetakSumber,
    pub lokal_pada: Option<i64>,
    pub detak_akhir: Instant,

    /// isian nama site selama diketik; di project tersimpan tanpa spasi di ujungnya
    pub ketik_site: Option<String>,
    pub dialog: Option<Dialog>,
    /// pekerjaan yang menahan tombol
    pub sibuk: Option<(String, Instant)>,
    pub sibuk_nomor: u64,
    /// salinan besar di latar; jendela tetap bisa dipakai
    pub salin: Option<String>,
    /// file yang sedang dibaca untuk diimport (nomor, teks); boleh beberapa sekaligus
    pub membaca: Vec<(u64, String)>,
    kabar: Vec<Kabar>,
    pub tunda: Option<Tunda>,
    /// sudah boleh tutup, tinggal melepas kunci folder
    pub pamit: Option<Instant>,
    /// berkas yang menunggu dibuka
    pub nanti: Option<PathBuf>,
    pub titipan: Option<titipan::Titipan>,
    pub fokus: bool,
    pub boleh_tutup: bool,
}

impl App {
    pub fn baru(appdata: &Path, lisensi: Option<Lisensi>) -> App {
        let akar = lokal::akar(appdata);
        let pref = Arc::new(Mutex::new(Pref::buka(&akar)));
        let (pengguna, perangkat, gelap, akhir) = {
            let l = kunci(&pref);
            (l.teks("pengguna").to_string(), l.teks("perangkat").to_string(), l.teks("tema") != "terang", l.teks("folder_terakhir").to_string())
        };
        let v = tampil::Tampil::baru(&kunci(&pref));
        let rapi = rapi::Rapi::baca(kunci(&pref).teks("rapi"));
        bahasa::setel(kunci(&pref).teks("bahasa"));
        let mut a = App {
            v,
            rapi,
            demo: None,
            impor: None,
            pilih: pohon::AKAR[0].0.into(),
            sp: Default::default(),
            dig: Default::default(),
            cetak: Default::default(),
            tb: Default::default(),
            lp: Default::default(),
            sv: Default::default(),
            gelap,
            layar_penuh: false,
            gerbang: Gerbang::Buka,
            gerbang_batal: false,
            lisensi,
            kerja: kerja::Kerja::baru(),
            lokal: Arc::new(Mutex::new(Lokal::buka(&akar))),
            akar,
            pref,
            pengguna,
            perangkat,
            sesi: format!("n{:x}{:x}", waktu::sekarang(), std::process::id()),
            daftar: vec![],
            folder_terakhir: (!akhir.is_empty()).then(|| akhir.into()),
            proyek: None,
            nomor: 0,
            ubah: 0,
            aman_lokal: 0,
            aman_folder: 0,
            lokal_galat: String::new(),
            kotor_sejak: None,
            folder: None,
            tampak: Tampak::default(),
            tertunda: None,
            sumber: LetakSumber::TidakAda,
            lokal_pada: None,
            detak_akhir: Instant::now(),
            ketik_site: None,
            dialog: None,
            sibuk: None,
            sibuk_nomor: 0,
            salin: None,
            membaca: vec![],
            ketik: false,
            kabar: vec![],
            tunda: None,
            pamit: None,
            nanti: None,
            titipan: None,
            fokus: false,
            boleh_tutup: false,
        };
        a.hitung_gerbang();
        a.segarkan_daftar();
        a
    }

    pub fn kabar(&mut self, t: impl Into<String>, awas: bool) {
        let teks = t.into();
        self.kabar.retain(|k| k.teks != teks);
        self.kabar.push(Kabar { teks, awas, sejak: Instant::now() });
    }
    pub fn pesan(&mut self, judul: impl Into<String>, t: impl Into<String>) {
        self.dialog = Some(Dialog::Pesan(judul.into(), t.into()));
    }
    pub fn setel_pengguna(&mut self, n: &str) {
        self.pengguna = n.chars().take(40).collect();
        kunci(&self.pref).setel("pengguna", json!(self.pengguna));
        if let Some(f) = self.folder.clone() {
            let n = self.pengguna.clone();
            self.kerja.antri(move || {
                kunci(&f).saya.nama = n;
                Box::new(|_| {})
            });
        }
    }
    fn judul_node(&self) -> String {
        self.simpul().iter().find_map(|s| s.cari(&self.pilih)).map_or(String::new(), |s| s.teks.clone())
    }

    pub fn lukis(&mut self, ui: &mut egui::Ui) {
        while let Some(b) = self.kerja.ambil() {
            b(self);
        }
        self.detik();
        self.muat_bila_perlu();
        if self.gerbang != Gerbang::Buka {
            self.ui_gerbang(ui);
            self.ui_dialog(&ui.ctx().clone());
            return;
        }
        if self.demo.is_some() {
            self.demo_detak(ui.ctx());
        } else {
            self.pintasan(ui.ctx());
        }
        // file yang dijatuhkan ke jendela
        if let Some(p) = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf())) {
            self.nanti = Some(p);
        }
        if self.sibuk.is_some() || self.tunda.is_some() || self.pamit.is_some() {
            ui.disable();
        }
        egui::Panel::top("menu").show(ui, |ui| self.bilah_menu(ui));
        self.ui_peringatan(ui);
        egui::Panel::bottom("status").show(ui, |ui| self.bilah_status(ui));
        if self.proyek.is_none() {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(tema::latar_3d())).show(ui, |ui| self.ui_awal(ui));
        } else {
            self.ui_kerja(ui);
        }
        self.ui_kabar(ui.ctx());
        let ctx = ui.ctx().clone();
        self.ui_impor(&ctx);
        self.ui_pratinjau(&ctx);
        self.ui_periode(&ctx);
        self.ui_dialog(&ctx);
        self.ui_sibuk(&ctx);
        self.ui_demo(&ctx);
        self.ketik = ctx.egui_wants_keyboard_input();
    }

    fn ui_kerja(&mut self, ui: &mut egui::Ui) {
        use rapi::Posisi;
        let pos = self.rapi.posisi;
        if self.rapi.pohon {
            egui::Panel::left("pohon").default_size(270.0).show(ui, |ui| {
                if pos == Posisi::Kiri {
                    egui::Panel::bottom("properti_kiri").resizable(true).default_size(380.0).show(ui, |ui| self.ui_properti(ui));
                }
                self.ui_kepala_pohon(ui);
                self.rapi.kotak_pohon = ui.available_rect_before_wrap();
                egui::ScrollArea::vertical().show(ui, |ui| self.ui_pohon(ui));
            });
        } else {
            egui::Panel::left("pohon_kecil").exact_size(24.0).show(ui, |ui| {
                if ui.small_button("▶").on_hover_text(tr("Tampilkan Project tree")).clicked() {
                    self.rapi.pohon = true;
                    self.simpan_rapi();
                }
            });
            if pos == Posisi::Kiri {
                egui::Panel::left("properti_saja").default_size(300.0).show(ui, |ui| self.ui_properti(ui));
            }
        }
        match pos {
            Posisi::Kiri => {}
            Posisi::Kanan => drop(egui::Panel::right("properti").default_size(300.0).show(ui, |ui| self.ui_properti(ui))),
            Posisi::Lepas => {
                let ctx = ui.ctx().clone();
                egui::Window::new(tr("Properti")).id(egui::Id::unique("properti_lepas")).default_size([330.0, 520.0]).default_pos([300.0, 120.0]).show(&ctx, |ui| self.ui_properti(ui));
            }
        }
        egui::CentralPanel::default().frame(egui::Frame::new()).show(ui, |ui| self.ui_pandang(ui));
        let ctx = ui.ctx().clone();
        self.ui_pop(&ctx);
        self.ui_layer(&ctx);
    }
    /// Panel node `id`.
    pub fn ui_isi(&mut self, ui: &mut egui::Ui, id: &str) {
        match id.split('.').next().unwrap_or("") {
            "proj" => self.ui_properti_proyek(ui),
            "bm" if id == "bm" => self.ui_properti_blok(ui),
            "bm" | "rep" if id.starts_with("bm.") || id == "rep.x" => self.ui_reporting(ui),
            "sp" if id == "sp.tp" => self.ui_topopit(ui),
            "set" if id != "set.o" => self.ui_properti_tampilan(ui),
            "sp" | "set" => self.ui_overlay(ui),
            "ref" => self.ui_rujukan(ui),
            "wf" => self.ui_wireframe(ui),
            "fl" => self.ui_flitch(ui),
            "dig" => self.ui_dig(ui),
            "am" => self.ui_tambang(ui),
            "reg" => self.ui_register(ui),
            "rep" => self.ui_laporan(ui),
            "out" => self.ui_keluaran(ui),
            "sv" => self.ui_vein(ui),
            _ => {}
        }
    }

    fn pintasan(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) {
            self.setel_layar_penuh(ctx);
        }
        if self.dialog.is_none() && self.sibuk.is_none() && self.tunda.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) {
            self.simpan(true, "simpan manual");
        }
        if self.dialog.is_none() && self.sibuk.is_none() && self.tunda.is_none() && self.impor.is_none() && !self.mengetik(ctx) {
            let alt = |k| ctx.input_mut(|i| i.consume_key(Modifiers::ALT, k));
            if alt(Key::Num1) {
                self.ke_mode(0);
            } else if alt(Key::Num2) {
                self.ke_mode(1);
            } else if alt(Key::Num0) {
                self.nol_dan_simpan();
            }
        }
    }
    fn setel_layar_penuh(&mut self, ctx: &egui::Context) {
        self.layar_penuh = !self.layar_penuh;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.layar_penuh));
    }

    fn bilah_menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(tr("Proyek"), |ui| {
                self.menu_proyek(ui);
                ui.separator();
                if ui.button(tr("Keluar")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button(tr("Tampilan"), |ui| {
                if ui.button(tr(if self.gelap { "Pakai tema terang" } else { "Pakai tema gelap" })).clicked() {
                    self.gelap = !self.gelap;
                    tema::pasang(ui.ctx(), self.gelap);
                    kunci(&self.pref).setel("tema", json!(if self.gelap { "gelap" } else { "terang" }));
                    ui.close();
                }
                ui.menu_button(tr("Bahasa / Language"), |ui| {
                    for (i, (k, t)) in bahasa::BAHASA.iter().enumerate() {
                        if ui.selectable_label(bahasa::kini() == i, *t).clicked() {
                            bahasa::setel(k);
                            kunci(&self.pref).setel("bahasa", json!(k));
                            ui.close();
                        }
                    }
                });
                if ui.button(tr("Layar penuh (F11)")).clicked() {
                    self.setel_layar_penuh(&ui.ctx().clone());
                    ui.close();
                }
            });
            ui.menu_button(tr("Demo"), |ui| self.menu_demo(ui));
            ui.menu_button(tr("Bantuan"), |ui| {
                for (t, d) in [("Lisensi GC-Ex…", Dialog::Lisensi), ("Syarat penggunaan…", Dialog::Syarat), ("Tentang…", Dialog::Tentang)] {
                    if ui.button(tr(t)).clicked() {
                        self.dialog = Some(d);
                        ui.close();
                    }
                }
            });
            if let Some(p) = &self.proyek {
                let (t, w) = if p.site().is_empty() { (tr("Nama project site belum diisi"), tema::redup()) } else { (p.site().to_string(), tema::pri()) };
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.add(egui::Label::new(tema::tebal_data(t).color(w)).truncate()));
            }
        });
    }

    fn bilah_status(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.colored_label(tema::redup(), HAK_CIPTA);
                ui.separator();
                if self.proyek.is_some() {
                    ui.label(tr(format!("VE {}×", bm_core::js::angka(self.v.zx).replace('.', ",")))).on_hover_text(tr("Eksagerasi vertikal"));
                    ui.separator();
                    let a = |v: f64| bm_core::ukur::id(v, 1);
                    ui.label(tr(self.rapi.kursor.map_or("E — · N — · RL —".into(), |p| format!("E {} · N {} · RL {}", a(p[0]), a(p[1]), a(p[2]))))).on_hover_text(tr("Koordinat titik di bawah kursor"));
                    ui.separator();
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let kerja = if self.tunda.is_some() || self.pamit.is_some() { Some("Menyimpan dulu…") } else { self.sibuk.as_ref().map(|s| s.0.as_str()).or(self.salin.as_deref()).or(self.membaca.first().map(|m| m.1.as_str())) };
                    if let Some(t) = kerja {
                        ui.spinner();
                        ui.add(egui::Label::new(tr(t)).truncate());
                        return;
                    }
                    let t = match (&self.proyek, &self.folder) {
                        (None, _) => "Prototipe: pakai GC-Ex Block Model yang biasa untuk pekerjaan nyata".to_string(),
                        (Some(p), None) => format!("{} · hanya di komputer ini{}", p.nama, if self.belum_lokal() { " · belum tersimpan" } else { "" }),
                        (Some(p), Some(_)) => format!("{} · folder {} · rev {}{}", p.nama, self.tampak.nama, self.tampak.base, if self.tampak.hanya_baca { if self.belum_lokal() { " · hanya-baca · belum tersimpan" } else { " · hanya-baca" } } else if self.belum_aman() { " · belum tersimpan" } else { " · tersimpan" }),
                    };
                    ui.add(egui::Label::new(tr(t)).truncate());
                });
            });
        });
    }

    fn ui_kabar(&mut self, ctx: &egui::Context) {
        let umur = |k: &Kabar| Duration::from_secs(if k.awas { 14 } else { 6 });
        self.kabar.retain(|k| k.sejak.elapsed() < umur(k));
        if self.kabar.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(500));
        let mut tutup = None;
        let mut ke = None;
        egui::Area::new(egui::Id::unique("kabar")).anchor(egui::Align2::RIGHT_BOTTOM, [-12.0, -36.0]).order(egui::Order::Foreground).show(ctx, |ui| {
            for (i, k) in self.kabar.iter().enumerate() {
                let (latar, tepi) = if k.awas { (tema::awas_latar(), tema::awas()) } else { (tema::panel(), tema::garis()) };
                let r = egui::Frame::new().fill(latar).stroke(egui::Stroke::new(1.0, tepi)).inner_margin(8).corner_radius(4).show(ui, |ui| {
                    ui.set_width(360.0);
                    ui.horizontal_top(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            let x = ui.small_button("✕").on_hover_text(tr("Tutup kabar ini")).clicked();
                            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.add(egui::Label::new(tr(&k.teks)).wrap());
                                if let Some((t, n)) = rapi::pintas(&k.teks).filter(|_| self.proyek.is_some())
                                    && ui.button(tr(t)).clicked()
                                {
                                    ke = Some((i, n));
                                }
                            });
                            x
                        })
                        .inner
                    })
                    .inner
                });
                if r.inner {
                    tutup = Some(i);
                }
            }
        });
        if let Some((i, n)) = ke {
            self.pilih = n.into();
            self.rapi.ke_node = true;
            tutup = Some(i);
        }
        if let Some(i) = tutup {
            self.kabar.remove(i);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.kerja.pasang_ctx(ui.ctx());
        self.lukis(ui);
        if ui.input(|i| i.viewport().close_requested()) && !self.boleh_tutup {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.minta_tutup();
        }
        if self.boleh_tutup {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if std::mem::take(&mut self.fokus) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        // detak kunci, simpan otomatis, batas waktu, dan titipan jendela kedua tetap berjalan walau tidak ada gerakan mouse
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }
}

/// Isi kotak pesan bila jendela grafis tidak bisa dibuka.
pub fn pesan_grafis(galat: &str) -> String {
    format!("Tampilan 3D tidak bisa dibuka di komputer ini. Perbarui driver kartu grafis, lalu coba lagi.\n\n{galat}")
}

fn kotak_galat(isi: &str) {
    // rilis Windows tidak punya konsol; di Linux (uji) pesan juga terbaca di stderr
    eprintln!("{isi}");
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("GC-Ex Block Model - galat").set_description(isi).show();
}

fn main() {
    let lama = std::panic::take_hook();
    let utama = std::thread::current().id();
    std::panic::set_hook(Box::new(move |i| {
        lama(i);
        // galat di pekerjaan latar ditangkap dan dikabarkan di jendela; aplikasinya tetap jalan
        if std::thread::current().id() == utama {
            kotak_galat(&format!("Aplikasi berhenti tak terduga.\n\n{i}"));
        }
    }));
    let berkas = std::env::args_os().nth(1).map(|a| std::path::absolute(&a).unwrap_or(a.into()));
    // satu jendela per komputer: dua jendela akan saling menimpa simpanan di komputer ini
    let titipan = match titipan::Titipan::pegang(&lokal::akar(&folder_appdata())) {
        Ok(t) => t,
        Err(lain) => {
            lain.titip(berkas.as_deref());
            return;
        }
    };
    let opsi = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title(judul()).with_inner_size([1480.0, 900.0]).with_min_inner_size([800.0, 500.0]),
        depth_buffer: 32,
        multisampling: render3d::MSAA as u16,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let r = eframe::run_native("GCEx-BlockModel", opsi, Box::new(move |cc| {
        let d = folder_appdata();
        // hanya build debug (tangkapan layar pengembang); exe rilis tidak memuat jalan ini
        let bebas = cfg!(debug_assertions) && std::env::var_os("BM_UJI_TANPA_LISENSI").is_some();
        let lisensi = (!bebas).then(|| Lisensi { p: Penyimpan::baru(), appdata: d.clone(), teks: String::new(), pesan: None });
        let mut a = App::baru(&d, lisensi);
        let p = kunci(&a.pref).teks("palet").to_string();
        tema::setel_palet(tema::PALET.iter().position(|x| x.0 == p).unwrap_or(0));
        tema::pasang(&cc.egui_ctx, a.gelap);
        if let Some(rs) = &cc.wgpu_render_state {
            render3d::pasang(rs);
            a.v.bingkai.gpu = rs.adapter.get_info().name;
        }
        a.nanti = berkas;
        a.titipan = titipan;
        Ok(Box::new(a))
    }));
    if let Err(e) = r {
        kotak_galat(&pesan_grafis(&e.to_string()));
        std::process::exit(1);
    }
}
