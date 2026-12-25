//! Tampilan project: layar awal, menu Proyek, panel Properti, bilah peringatan, jendela tanya.
use crate::bahasa::tr;
use crate::sesi::{Dialog, LetakSumber};
use crate::{App, tema};
use bm_core::{json, kemas, proyek, waktu};
use eframe::egui::{self, RichText};
use std::path::PathBuf;

fn pilih_folder(judul: &str, awal: Option<&PathBuf>) -> Option<PathBuf> {
    let mut d = rfd::FileDialog::new().set_title(tr(judul));
    if let Some(p) = awal {
        d = d.set_directory(p);
    }
    d.pick_folder()
}
pub fn pilih_bm() -> Option<PathBuf> {
    rfd::FileDialog::new().set_title(tr("Pilih file block model")).add_filter("Block model", &["mdl", "csv", "txt"]).pick_file()
}
fn pilih_proyek(judul: &str, jenis: &[&str]) -> Option<PathBuf> {
    rfd::FileDialog::new().set_title(tr(judul)).add_filter("Proyek GC-Ex", jenis).pick_file()
}
/// `true` bila tombol tebal (tindakan utama) ditekan.
pub fn utama(ui: &mut egui::Ui, t: &str) -> bool {
    ui.button(tema::tebal(t)).clicked()
}
fn baris(ui: &mut egui::Ui, k: &str, v: impl Into<egui::WidgetText>) {
    ui.colored_label(tema::redup(), tr(k));
    ui.add(egui::Label::new(v).wrap());
    ui.end_row();
}

impl App {
    // ---------- layar awal ----------
    pub fn ui_awal(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Frame::new().inner_margin(24).show(ui, |ui| {
                ui.set_max_width(760.0);
                ui.label(tema::tebal("GC-Ex Block Model").size(20.0).color(tema::pri()));
                ui.label(tr("Buka folder proyek tim, file .prj dari rekan, atau proyek yang tersimpan di komputer ini."));
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if utama(ui, "Buka folder proyek…")
                        && let Some(d) = pilih_folder("Pilih folder proyek GC-Ex", self.folder_terakhir.as_ref())
                    {
                        self.buka_folder(d);
                    }
                    if ui.button(tr("Buka file .prj / .dh3d…")).clicked()
                        && let Some(p) = pilih_proyek("Buka file proyek", &["prj", "dh3d"])
                    {
                        self.buka_berkas(p);
                    }
                    if ui.button(tr("Proyek baru dari block model…")).clicked() {
                        self.pilih_impor();
                    }
                    if ui.button(tr("Muat data latihan simulasi")).on_hover_text(tr("Block model, dua desain pit, dan dua survei topografi fiktif, sama dengan data buku tutorial")).clicked() {
                        self.muat_latihan();
                    }
                    if let Some(d) = self.folder_terakhir.clone() {
                        let n = d.file_name().unwrap_or_default().to_string_lossy().into_owned();
                        if ui.button(tr(format!("Folder terakhir: {n}"))).on_hover_text(d.display().to_string()).clicked() {
                            self.buka_folder(d);
                        }
                    }
                });
                ui.add_space(16.0);
                ui.label(tema::judul_seksi("Proyek di komputer ini"));
                if self.daftar.is_empty() {
                    ui.colored_label(tema::redup(), tr("Belum ada. Setiap proyek yang dibuka otomatis disalin ke sini."));
                }
                let mut buka = None;
                for e in &self.daftar {
                    egui::Frame::new().fill(tema::panel()).stroke(egui::Stroke::new(1.0, tema::garis())).inner_margin(8).corner_radius(4).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button(tr("Hapus…")).on_hover_text(tr("Hapus salinan di komputer ini")).clicked() {
                                    self.dialog = Some(Dialog::Hapus(e.nama.clone()));
                                }
                                if ui.button(tr("Buka")).clicked() {
                                    buka = Some(e.clone());
                                }
                                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                                    ui.add(egui::Label::new(tema::tebal_data(&e.nama)).truncate());
                                    let f = e.folder.as_ref().map_or("hanya di komputer ini".into(), |f| format!("folder {}", f.display()));
                                    ui.add(egui::Label::new(RichText::new(format!("{} · {f}", waktu::tampil(e.disimpan))).small().color(tema::redup())).truncate());
                                    if !e.ket.is_empty() {
                                        ui.add(egui::Label::new(RichText::new(&e.ket).small().color(tema::redup())).truncate());
                                    }
                                });
                            });
                        });
                    });
                }
                if let Some(e) = buka {
                    self.buka_lokal(&e);
                }
            });
        });
    }

    // ---------- menu ----------
    pub fn menu_proyek(&mut self, ui: &mut egui::Ui) {
        let ada = self.proyek.is_some();
        let folder = self.folder.is_some();
        let bebas = self.salin.is_none();
        let nama = self.proyek.as_ref().map(|p| p.nama.clone()).unwrap_or_default();
        let tekan = |ui: &mut egui::Ui, on: bool, t: &str| {
            let k = ui.add_enabled(on, egui::Button::new(tr(t))).on_disabled_hover_text(tr("Buka proyek dulu, atau tunggu salinan yang sedang berjalan")).clicked();
            if k {
                ui.close();
            }
            k
        };
        if tekan(ui, ada, "Simpan sekarang (Ctrl+S)") {
            self.simpan(true, "simpan manual");
        }
        if tekan(ui, true, if ada && !folder { "Buka / hubungkan folder proyek…" } else { "Buka folder proyek…" })
            && let Some(d) = pilih_folder("Pilih folder proyek GC-Ex", self.folder_terakhir.as_ref())
        {
            self.buka_folder(d);
        }
        if tekan(ui, true, "Buka file .prj / .dh3d…")
            && let Some(p) = pilih_proyek("Buka file proyek", &["prj", "dh3d"])
        {
            self.buka_berkas(p);
        }
        if tekan(ui, ada, "Import ulang (data lain dipertahankan)…") {
            self.pilih_impor();
        }
        ui.separator();
        if tekan(ui, ada && bebas, "Simpan sebagai file .prj…") {
            match self.proyek.as_ref().and_then(|p| p.sumber()) {
                Some(s) => {
                    let punya = matches!(self.sumber, LetakSumber::Berkas(_) | LetakSumber::Arsip(..));
                    self.dialog = Some(Dialog::PrjSumber(s, punya));
                }
                None => self.pilih_simpan_prj(None),
            }
        }
        if tekan(ui, ada && bebas, "Simpan salinan proyek (.dh3d)…")
            && let Some(f) = rfd::FileDialog::new().set_title(tr("Simpan salinan proyek")).add_filter("Proyek GC-Ex", &["dh3d"]).set_file_name(format!("{}.dh3d", kemas::slug_dh3d(&nama))).save_file()
        {
            self.simpan_dh3d(f);
        }
        if let LetakSumber::Arsip(_, n) = &self.sumber {
            let n = n.clone();
            if tekan(ui, bebas, "Ambil file sumber dari .prj…")
                && let Some(f) = rfd::FileDialog::new().set_title(tr("Simpan file sumber")).set_file_name(&n).save_file()
            {
                self.ekstrak_sumber(f);
            }
        }
        ui.separator();
        if tekan(ui, folder && !self.tampak.hanya_baca, "Pulihkan dari backup…") {
            self.lihat_cadangan();
        }
        let sumber = self.proyek.as_ref().and_then(|p| p.sumber());
        let bisa_salin = folder && bebas && !self.tampak.hanya_baca && sumber.is_some() && matches!(self.sumber, LetakSumber::Berkas(_) | LetakSumber::Arsip(..));
        if tekan(ui, bisa_salin, "Salin file sumber ke folder proyek…") {
            self.dialog = sumber.map(Dialog::SalinSumber);
        }
        if tekan(ui, ada, "Database proyek…") {
            self.lihat_database();
        }
        if tekan(ui, folder, "Lepas folder proyek…") {
            self.dialog = Some(Dialog::Lepas);
        }
        ui.separator();
        if tekan(ui, true, "Nama pengguna…") {
            self.dialog = Some(Dialog::Nama(self.pengguna.clone(), None));
        }
        if tekan(ui, ada, "Tutup proyek") {
            self.ke_layar_awal();
        }
    }
    fn pilih_simpan_prj(&mut self, sumber: Option<(String, LetakSumber)>) {
        let nama = self.proyek.as_ref().map(|p| kemas::slug_prj(&p.nama)).unwrap_or_default();
        if let Some(f) = rfd::FileDialog::new().set_title(tr("Simpan sebagai file .prj")).add_filter("Proyek GC-Ex", &["prj"]).set_file_name(format!("{nama}.prj")).save_file() {
            self.simpan_prj(f, sumber);
        }
    }

    // ---------- bilah peringatan ----------
    pub fn ui_peringatan(&mut self, ui: &mut egui::Ui) {
        let t = self.tampak.clone();
        let (isi, tombol): (String, &[&str]) = if self.proyek.is_none() {
            return;
        } else if let Some(m) = &t.konflik {
            (
                format!("Konflik: folder berisi rev {} yang disimpan {} pada {}. Versi Anda belum masuk folder. Pilih salah satu; versi yang lain tetap diamankan di backup.", json::bulat(m, "rev"), json::teks(m, "savedBy"), waktu::tampil_iso(json::teks(m, "savedAt"))),
                &["Muat versi folder", "Pakai versi saya"],
            )
        } else if self.folder.is_some() && t.hanya_baca {
            (format!("Hanya-baca: proyek sedang dipakai {}. Perubahan Anda hanya tersimpan di komputer ini.", t.oleh), &[])
        } else if self.folder.is_some() && !t.galat.is_empty() {
            (format!("Folder proyek belum tersimpan: {}. Dicoba lagi otomatis tiap 15 detik.", t.galat), &["Coba lagi"])
        } else if let Some((d, _)) = &self.tertunda {
            (format!("Belum terhubung ke folder proyek {}. Pekerjaan hanya tersimpan di komputer ini.", d.display()), &["Hubungkan sekarang"])
        } else if self.folder.is_none() {
            ("Proyek ini hanya tersimpan di komputer ini. Pilih folder proyek agar ada backup berversi dan bisa dipakai tim.".into(), &["Pilih folder…"])
        } else {
            return;
        };
        egui::Panel::top("peringatan").frame(egui::Frame::new().fill(tema::awas_latar()).inner_margin(6)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(tema::awas(), "⚠");
                ui.label(tr(isi));
                for x in tombol {
                    if ui.button(tr(*x)).clicked() {
                        match *x {
                            "Muat versi folder" => self.muat_versi_folder(),
                            "Pakai versi saya" => self.pakai_versi_saya(),
                            "Coba lagi" => self.simpan(true, "coba lagi"),
                            "Hubungkan sekarang" => self.hubungkan(),
                            _ => {
                                if let Some(d) = pilih_folder("Pilih folder proyek GC-Ex", self.folder_terakhir.as_ref()) {
                                    self.buka_folder(d);
                                }
                            }
                        }
                    }
                }
            });
        });
    }

    // ---------- properti ----------
    pub fn ui_properti_proyek(&mut self, ui: &mut egui::Ui) {
        let Some(p) = &self.proyek else {
            ui.colored_label(tema::redup(), tr("Belum ada proyek yang dibuka."));
            return;
        };
        let mut site = self.ketik_site.take().unwrap_or_else(|| p.site().to_string());
        let (nama, isi, sumber) = (p.nama.clone(), p.ringkasan(), p.sumber());
        let lb = ui.label(tr("Nama project site"));
        let r = ui.add(egui::TextEdit::singleline(&mut site).char_limit(80).desired_width(f32::INFINITY)).labelled_by(lb.id).on_hover_text(tr("Tampil di bilah atas, layout, dan laporan"));
        if r.changed() {
            self.proyek.as_mut().unwrap().setel_site(&site);
            self.kotor();
        }
        if r.has_focus() {
            self.ketik_site = Some(site);
        }
        ui.add_space(6.0);
        egui::Grid::new("prop_proyek").num_columns(2).show(ui, |ui| {
            baris(ui, "Nama proyek", tema::tebal_data(nama));
            for (k, v) in isi {
                baris(ui, k, v);
            }
        });
        ui.add_space(8.0);
        ui.label(tema::judul_seksi("Penyimpanan"));
        egui::Grid::new("prop_simpan").num_columns(2).show(ui, |ui| {
            if self.folder.is_some() {
                baris(ui, "Folder", self.tampak.dir.display().to_string());
                baris(ui, "Revisi", self.tampak.base.to_string());
                if let Some((t, o)) = &self.tampak.simpanan {
                    baris(ui, "Tersimpan", format!("{} oleh {o}", waktu::tampil(*t)));
                }
            } else {
                baris(ui, "Folder", "belum dihubungkan");
            }
            if let Some(t) = self.lokal_pada {
                baris(ui, "Komputer ini", waktu::tampil(t));
            }
            baris(ui, "Pengguna", if self.pengguna.is_empty() { "belum diisi" } else { &self.pengguna });
        });
        if let Some(s) = sumber {
            ui.add_space(8.0);
            ui.label(tema::judul_seksi("File sumber block model"));
            egui::Grid::new("prop_sumber").num_columns(2).show(ui, |ui| {
                baris(ui, "Nama", s.nama.clone());
                baris(ui, "Ukuran", if s.ukuran > 0 { proyek::ukuran(s.ukuran) } else { "tidak tercatat".into() });
                let l = match &self.sumber {
                    LetakSumber::Berkas(p) => p.display().to_string(),
                    LetakSumber::Arsip(p, _) => format!("di dalam {}", p.display()),
                    LetakSumber::Dicari => "sedang dicari…".into(),
                    _ => "belum ditemukan".into(),
                };
                baris(ui, "Lokasi", l);
            });
            if self.folder.is_some() && self.sumber == LetakSumber::Hilang && ui.button(tr("Cari file sumber…")).clicked() {
                self.cari_sumber();
            }
        }
    }

    /// Pekerjaan folder yang lama (jaringan macet) bisa dibatalkan.
    pub fn ui_sibuk(&mut self, ctx: &egui::Context) {
        let Some((t, sejak)) = &self.sibuk else { return };
        if sejak.elapsed().as_secs() < 8 {
            return;
        }
        let mut batal = false;
        egui::Modal::new(egui::Id::unique("sibuk")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.add(egui::Label::new(tr(t)).wrap());
            });
            ui.label(tr("Lebih lama dari biasanya. Folder di jaringan mungkin lambat atau terputus."));
            batal = ui.button(tr("Batalkan")).clicked();
        });
        if batal {
            self.batalkan_sibuk();
        }
    }

    // ---------- jendela tanya ----------
    pub fn ui_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.dialog.take() else { return };
        // tindakan dijalankan sesudah jendela selesai dilukis; `Some` = jendela ditutup
        let mut aksi: Option<Box<dyn FnOnce(&mut App, Dialog)>> = None;
        macro_rules! lalu {
            ($f:expr) => {
                aksi = Some(Box::new($f))
            };
        }
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let m = egui::Modal::new(egui::Id::unique("dialog")).show(ctx, |ui| {
            ui.set_width(520.0_f32.min(ctx.content_rect().width() - 40.0));
            let judul = |ui: &mut egui::Ui, t: &str| {
                ui.label(tema::tebal(t).size(15.0).color(tema::pri()));
                ui.add_space(4.0);
            };
            let batal = |ui: &mut egui::Ui, t: &str| ui.button(tr(t)).clicked();
            match &mut d {
                Dialog::Pesan(j, t) => {
                    judul(ui, j);
                    ui.label(tr(&*t));
                    if utama(ui, "Tutup") {
                        lalu!(|_, _| {});
                    }
                }
                Dialog::Nama(n, f) => {
                    judul(ui, "Nama Anda");
                    ui.label(tr("Dicatat pada setiap simpanan dan dilihat rekan yang membuka proyek yang sama."));
                    let lb = ui.label(tr("Nama pengguna"));
                    let r = ui.add(egui::TextEdit::singleline(n).char_limit(40).desired_width(f32::INFINITY)).labelled_by(lb.id);
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.memory(|m| m.focused().is_none()) && !enter {
                        r.request_focus();
                    }
                    let _ = &f;
                    ui.horizontal(|ui| {
                        let bisa = !n.trim().is_empty();
                        if (ui.add_enabled(bisa, egui::Button::new(tema::tebal("Simpan nama"))).on_disabled_hover_text(tr("Isi nama proyek dulu")).clicked() || enter) && bisa {
                            lalu!(|a, d| if let Dialog::Nama(n, f) = d {
                                a.setel_pengguna(n.trim());
                                match f {
                                    Some(f) => a.buka_folder(f),
                                    None if a.folder.is_none() && a.tertunda.is_some() => a.hubungkan(),
                                    None => {}
                                }
                            });
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::Dipakai(b, l) => {
                    judul(ui, "Proyek sedang dipakai");
                    ui.label(tr(format!("{} sedang membuka proyek di folder \"{}\" (aktif {} menit lalu).", l.nama, b.folder.nama(), l.menit)));
                    ui.label(tr("Buka hanya-baca untuk melihat dan mengekspor. Ambil alih hanya bila Anda yakin orang itu sudah selesai."));
                    ui.horizontal(|ui| {
                        if utama(ui, "Buka hanya-baca") {
                            lalu!(|a, d| if let Dialog::Dipakai(mut b, l) = d {
                                b.folder.hanya_baca = true;
                                b.folder.oleh = l.nama;
                                a.baca_data(b);
                            });
                        }
                        if ui.button(tr("Ambil alih")).clicked() {
                            lalu!(|a, d| if let Dialog::Dipakai(mut b, _) = d {
                                b.folder.ambil_alih();
                                a.baca_data(b);
                            });
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::Rusak(b, e, n) => {
                    judul(ui, "File proyek rusak");
                    ui.label(tr(format!("gcex_project.json di folder ini rusak: {e}.")));
                    ui.label(tr(format!("Backup valid terbaru: {n}, rev {}, disimpan {} oleh {}.", json::bulat(&b.isi.meta, "rev"), waktu::tampil_iso(json::teks(&b.isi.meta, "savedAt")), json::teks(&b.isi.meta, "savedBy"))));
                    ui.horizontal(|ui| {
                        if utama(ui, "Buka dari backup") {
                            lalu!(|a, d| if let Dialog::Rusak(b, ..) = d {
                                a.buka_dari_cadangan(b);
                            });
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::TanpaData(_) => {
                    judul(ui, "Data spasial tidak ditemukan");
                    ui.label(tr("gcex_data.json hilang atau tidak cocok dengan versi proyek ini, dan salinannya tidak ada di backup/data. Dig block, as-mined, dan laporan tetap bisa dibuka, tetapi topografi dan desain pit kosong."));
                    ui.colored_label(tema::awas(), tr("Bila dibuka lalu disimpan, versi tanpa data spasial itu yang masuk ke folder."));
                    ui.horizontal(|ui| {
                        if utama(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                        if ui.button(tr("Buka tanpa data spasial")).clicked() {
                            lalu!(|a, d| if let Dialog::TanpaData(b) = d {
                                a.buka_tanpa_data(b);
                            });
                        }
                    });
                }
                Dialog::Cadangan(l, pilih) => {
                    judul(ui, "Pulihkan dari backup");
                    ui.label(tr("Pilih versi. Keadaan sekarang disimpan dulu sebagai versi tersendiri, jadi bisa dikembalikan."));
                    if l.is_empty() {
                        ui.colored_label(tema::redup(), tr("Belum ada backup di folder ini."));
                    }
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        for (i, c) in l.iter().enumerate() {
                            let t = format!("rev {} · {} · {} · {} · {}", json::bulat(&c.meta, "rev"), waktu::tampil_iso(json::teks(&c.meta, "savedAt")), json::teks(&c.meta, "savedBy"), c.jenis, proyek::ukuran(c.ukuran));
                            if ui.selectable_label(*pilih == Some(i), tr(t)).on_hover_text(tr(format!("{}\n{}", c.nama, json::teks(&c.meta, "why")))).clicked() {
                                *pilih = Some(i);
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.add_enabled(pilih.is_some(), egui::Button::new(tema::tebal("Pulihkan versi ini"))).on_disabled_hover_text(tr("Pilih versi dulu")).clicked() {
                            lalu!(|a, d| if let Dialog::Cadangan(mut l, Some(i)) = d {
                                a.pulihkan(l.swap_remove(i));
                            });
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::Sambungkan { s, salin, pesan, beda } => {
                    judul(ui, "Sambungkan file");
                    ui.label(tr("File sumber block model tidak ditemukan di folder proyek. Dig block dan data lain tetap ada; block model perlu file ini."));
                    ui.label(tema::tebal_data(format!("{} ({})", s.nama, if s.ukuran > 0 { proyek::ukuran(s.ukuran) } else { "ukuran tidak tercatat".into() })));
                    if let Some(b) = beda {
                        ui.colored_label(tema::awas(), tr(format!("Ada file senama dengan ukuran berbeda: {}", b.display())));
                    }
                    let boleh = !self.tampak.hanya_baca;
                    ui.add_enabled(boleh, egui::Checkbox::new(salin, tr("Salin ke folder proyek (sumber/) agar rekan tim juga bisa membukanya"))).on_disabled_hover_text(tr("Folder proyek hanya bisa dibaca"));
                    if !pesan.is_empty() {
                        ui.colored_label(tema::awas(), &*pesan);
                    }
                    ui.horizontal(|ui| {
                        if utama(ui, "Cari file…")
                            && let Some(f) = rfd::FileDialog::new().set_title(tr(format!("Cari {}", s.nama))).pick_file()
                        {
                            let n = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
                            let u = f.metadata().map_or(0, |m| m.len());
                            let mut m = vec![];
                            if !n.eq_ignore_ascii_case(&s.nama) {
                                m.push(format!("nama file berbeda ({n})"));
                            }
                            if s.ukuran > 0 && u != s.ukuran {
                                m.push(format!("ukuran berbeda ({} dari {})", proyek::ukuran(u), proyek::ukuran(s.ukuran)));
                            }
                            *beda = Some(f);
                            *pesan = if m.is_empty() { String::new() } else { format!("Periksa dulu: {}.", m.join(", ")) };
                            if m.is_empty() {
                                lalu!(App::pakai_sumber);
                            }
                        }
                        if beda.is_some() && ui.button(tr("Tetap pakai file itu")).clicked() {
                            lalu!(App::pakai_sumber);
                        }
                        if batal(ui, "Lewati") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::SalinSumber(s) => {
                    judul(ui, "Salin file sumber ke folder proyek?");
                    ui.label(tr(format!("{} ({}) disalin ke sumber/ di folder proyek, sehingga rekan tim bisa membuka block model yang sama.", s.nama, proyek::ukuran(s.ukuran))));
                    ui.horizontal(|ui| {
                        if utama(ui, "Salin file") {
                            lalu!(|a, d| if let Dialog::SalinSumber(s) = d {
                                let l = a.sumber.clone();
                                a.salin_sumber(s, l);
                            });
                        }
                        if batal(ui, "Nanti saja") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::PrjSumber(s, sertakan) => {
                    judul(ui, "Simpan sebagai file .prj");
                    ui.label(tr("Satu file berisi seluruh pekerjaan, untuk dikirim ke rekan."));
                    let punya = matches!(self.sumber, LetakSumber::Berkas(_) | LetakSumber::Arsip(..));
                    ui.add_enabled(punya, egui::Checkbox::new(sertakan, tr(format!("Sertakan file block model {} ({})", s.nama, proyek::ukuran(s.ukuran))))).on_disabled_hover_text(tr("File sumbernya tidak ada di komputer ini"));
                    if !punya {
                        ui.colored_label(tema::awas(), tr("File block model belum ditemukan, jadi tidak bisa disertakan."));
                    }
                    ui.horizontal(|ui| {
                        if utama(ui, "Pilih lokasi…") {
                            lalu!(|a, d| if let Dialog::PrjSumber(s, y) = d {
                                let l = y.then(|| (s.nama, a.sumber.clone()));
                                a.pilih_simpan_prj(l);
                            });
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::Database(i) => {
                    judul(ui, "Database proyek (gcex_proyek.db)");
                    ui.label(tr(format!("Ukuran {}. Bisa dibuka dengan aplikasi SQLite apa pun.", proyek::ukuran(i.ukuran))));
                    if let Some([w, o, ap, v]) = &i.sinkron {
                        ui.label(tr(format!("Sinkron terakhir {w} oleh {o} ({ap} {v}).")));
                    }
                    egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                        egui::Grid::new("db_tabel").num_columns(2).striped(true).show(ui, |ui| {
                            for (t, n) in &i.tabel {
                                baris(ui, t, format!("{} baris", bm_core::js::ribuan(*n as usize)));
                            }
                            for v in &i.view {
                                baris(ui, v, "view");
                            }
                        });
                        ui.label(tema::judul_seksi("Perubahan terakhir"));
                        for [w, o, _, t, k, a] in &i.riwayat {
                            ui.label(RichText::new(format!("{w} · {o} · {a} · {t} {k}")).small());
                        }
                    });
                    ui.horizontal(|ui| {
                        if utama(ui, "Tutup") {
                            lalu!(|_, _| {});
                        }
                        if ui.button(tr("Sinkronkan sekarang")).clicked() {
                            lalu!(|a, _| a.sinkronkan_db());
                        }
                    });
                }
                Dialog::Lepas => {
                    judul(ui, "Lepas folder proyek?");
                    ui.label(tr("Pekerjaan berikutnya hanya tersimpan di komputer ini. Isi folder tidak dihapus."));
                    ui.horizontal(|ui| {
                        if utama(ui, "Lepas folder") {
                            lalu!(|a, _| a.lepas_dari_folder());
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::Hapus(n) => {
                    judul(ui, "Hapus salinan di komputer ini?");
                    ui.label(tr(format!("Salinan \"{n}\" di komputer ini dihapus dan tidak bisa dikembalikan. Folder proyek, bila ada, tidak disentuh.")));
                    ui.horizontal(|ui| {
                        if utama(ui, "Hapus salinan") {
                            lalu!(|a, d| if let Dialog::Hapus(n) = d {
                                a.hapus_lokal(n);
                            });
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::Tanya(j, t, ya, _) => {
                    judul(ui, j);
                    ui.label(tr(&*t));
                    ui.horizontal(|ui| {
                        if utama(ui, ya) {
                            lalu!(|a, d| if let Dialog::Tanya(.., f) = d {
                                f(a)
                            });
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::Pilih(j, t, l) => {
                    judul(ui, j);
                    ui.label(tr(&*t));
                    ui.horizontal_wrapped(|ui| {
                        for (i, (n, _)) in l.iter().enumerate() {
                            if if i == 0 { utama(ui, n) } else { batal(ui, n) } {
                                lalu!(move |a, d| if let Dialog::Pilih(.., mut l) = d {
                                    (l.swap_remove(i).1)(a)
                                });
                            }
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::HapusBlok => {
                    let n = self.v.model().map(|m| m.nama.clone()).or(self.proyek.as_ref().and_then(|p| p.work["bxName"].as_str().map(Into::into))).unwrap_or_default();
                    judul(ui, "Hapus block model?");
                    ui.label(tr(format!("Block model \"{n}\" beserta kelas warnanya dilepas dari proyek ini. File sumbernya dan data proyek yang lain tidak disentuh.")));
                    ui.horizontal(|ui| {
                        if utama(ui, "Hapus block model") {
                            lalu!(|a, _| a.hapus_blok());
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::ProyekBaru(f) => {
                    judul(ui, "Folder belum berisi proyek");
                    ui.label(tr(format!("Folder \"{}\" belum berisi proyek GC-Ex. Buat proyek baru di sana dari file block model (.mdl atau CSV)?\n\nUntuk memindahkan proyek yang sudah ada, buka dulu proyek itu, lalu pilih folder ini lagi.", f.display())));
                    ui.horizontal(|ui| {
                        if utama(ui, "Pilih file block model…") {
                            lalu!(|a, d| if let Dialog::ProyekBaru(f) = d {
                                if let Some(b) = pilih_bm() {
                                    a.buka_impor(b, Some(f));
                                }
                            });
                        }
                        if batal(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                    });
                }
                Dialog::BelumAman(e, t) => {
                    judul(ui, "Perubahan terakhir belum tersimpan");
                    ui.label(tr(format!("Penyebab: {e}.")));
                    if self.belum_lokal() {
                        ui.colored_label(tema::awas(), tr("Perubahan terakhir belum ada di mana pun, termasuk di komputer ini. Bila dilanjutkan, perubahan itu hilang."));
                    } else if self.belum_folder() {
                        ui.label(tr("Pekerjaan terakhir sudah tersimpan di komputer ini, tetapi belum masuk folder proyek, jadi rekan tim belum melihatnya."));
                    }
                    ui.horizontal(|ui| {
                        if utama(ui, "Batal") {
                            lalu!(|_, _| {});
                        }
                        if ui.button(tr(if t.tutup { "Tetap tutup" } else { "Tetap lanjut" })).clicked() {
                            lalu!(|a, d| if let Dialog::BelumAman(_, t) = d {
                                a.lanjut_tanpa_aman(t);
                            });
                        }
                    });
                }
                Dialog::Lisensi => {
                    judul(ui, "Lisensi GC-Ex");
                    if self.ui_info_lisensi(ui) | utama(ui, "Tutup") {
                        lalu!(|_, _| {});
                    }
                }
                Dialog::Syarat => {
                    judul(ui, "Syarat penggunaan");
                    egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| ui.label(RichText::new(crate::gerbang::SYARAT).monospace()));
                    if utama(ui, "Tutup") {
                        lalu!(|_, _| {});
                    }
                }
                Dialog::Tentang => {
                    judul(ui, &crate::judul());
                    ui.label(crate::HAK_CIPTA);
                    ui.label(tr("Prototipe native. Pakai GC-Ex Block Model yang biasa untuk pekerjaan nyata."));
                    if utama(ui, "Tutup") {
                        lalu!(|_, _| {});
                    }
                }
            }
        });
        // Esc = batal; klik di luar jendela tidak menutup supaya isian tidak hilang tak sengaja
        if aksi.is_none() && esc && m.should_close() {
            lalu!(|_, _| {});
        }
        match aksi {
            Some(f) => f(self, d),
            None => self.dialog = Some(d),
        }
    }

    /// Jawaban "Sambungkan file": pakai file pilihan, salin ke folder bila dicentang.
    fn pakai_sumber(&mut self, d: Dialog) {
        let Dialog::Sambungkan { s, salin, beda: Some(f), .. } = d else { return };
        self.sumber = LetakSumber::Berkas(f.clone());
        if salin && !self.tampak.hanya_baca && !f.starts_with(&self.tampak.dir) {
            self.salin_sumber(s, LetakSumber::Berkas(f));
        } else {
            self.kabar(format!("{} tersambung.", s.nama), false);
        }
    }
}
