//! Panel Struktur (versi HTML: `<h2>Struktur</h2>`): tampilan struktur, tambah / impor / ekspor titik struktur
//! (`stpAdd`, `stpCsv`, template, ekspor), daftar titik per kategori (`stpList`).

use crate::{App, Kunci};
use eframe::egui;
use egui::{Color32, RichText};
use oreworks::lapangan::Struktur;
use oreworks::struktur::{self, GayaStp, Stp};
use serde_json::Value as J;
use std::path::PathBuf;

pub struct StateStruktur {
    pub buka: bool,
    pub gaya: GayaStp,
    pub t_sz: String,
    pub t_pl: String,
    pub t_ph: String,
    /// isian formulir tambah titik
    pub f_kat: String,
    pub f_jenis: String,
    pub f_id: String,
    pub f_e: String,
    pub f_n: String,
    pub f_z: String,
    pub f_dip: String,
    /// "dd" | "strike"
    pub f_cv: String,
    pub f_az: String,
    pub f_tb: String,
    pub f_ket: String,
    pub f_pesan: String,
    /// Ambil dari 3D aktif
    pub ambil: bool,
    pub im_ganti: bool,
    pub kd: String,
    pub csv_pesan: String,
    pub csv_galat: bool,
    pub id: u64,
    /// titik struktur yang dibuka rinciannya
    pub buka_rinci: Option<u64>,
    // ---- bidang struktur (STR)
    /// dip bawaan & tinggi (`stdip`, `sth`)
    pub t_dip: String,
    pub t_h: String,
    /// label nama struktur di 3D (`stlab`)
    pub lab: bool,
    /// pesan impor / ekspor bidang (`stmsg`): (teks, galat)
    pub b_pesan: Vec<(String, bool)>,
    /// alat *Gambar struktur* aktif
    pub gambar: bool,
    /// titik awal tarikan (dunia, layar)
    pub g_awal: Option<([f64; 3], egui::Pos2)>,
    pub g_hint: String,
    /// `STRJ` (kunci usulan yang ditolak) & kode log sesar
    pub tolak: Vec<String>,
    pub codes: String,
    /// `STRID` berikutnya
    pub sid: u64,
    /// isian dip/dd jejak tanpa atribut (per id fitur)
    pub jj_isi: std::collections::HashMap<i64, String>,
    pub jj_pesan: String,
}

impl Default for StateStruktur {
    fn default() -> Self {
        let g = GayaStp::default();
        StateStruktur {
            buka: false,
            t_sz: "4".into(),
            t_pl: "30".into(),
            t_ph: "20".into(),
            gaya: g,
            f_kat: "geologi".into(),
            f_jenis: "Sesar".into(),
            f_id: String::new(),
            f_e: String::new(),
            f_n: String::new(),
            f_z: String::new(),
            f_dip: String::new(),
            f_cv: "dd".into(),
            f_az: String::new(),
            f_tb: String::new(),
            f_ket: String::new(),
            f_pesan: String::new(),
            ambil: false,
            im_ganti: false,
            kd: "auto".into(),
            csv_pesan: String::new(),
            csv_galat: false,
            id: 1,
            buka_rinci: None,
            t_dip: "80".into(),
            t_h: "60".into(),
            lab: true,
            b_pesan: Vec::new(),
            gambar: false,
            g_awal: None,
            g_hint: String::new(),
            tolak: Vec::new(),
            codes: "BFZ; SZM; FLT; FBX; GOU".into(),
            sid: 1,
            jj_isi: Default::default(),
            jj_pesan: String::new(),
        }
    }
}

fn pf(s: &str) -> f64 {
    oreworks::komposit::parse_float(s).unwrap_or(f64::NAN)
}

/// isian angka yang teksnya bertahan selama disunting; mengembalikan nilai (parseFloat) saat fokus lepas.
/// `t` berisi teks nilai sekarang dan, sesudah fokus lepas, teks yang diketik.
fn isian_angka(ui: &mut egui::Ui, id: egui::Id, t: &mut String, w: f32) -> Option<f64> {
    let simpan: Option<String> = ui.data(|d| d.get_temp(id));
    let mut buf = simpan.clone().unwrap_or_else(|| t.clone());
    let r = ui.add(egui::TextEdit::singleline(&mut buf).id(id).desired_width(w));
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, buf));
        None
    } else if r.lost_focus() || simpan.is_some() {
        ui.data_mut(|d| d.remove::<String>(id));
        if buf == *t {
            return None;
        }
        *t = buf.clone();
        Some(pf(&buf))
    } else {
        None
    }
}

fn c32(hex: &str) -> Color32 {
    let c = oreworks::lapangan::hex_rgb(hex).unwrap_or([0x55, 0x55, 0x55]);
    Color32::from_rgb(c[0], c[1], c[2])
}

fn sw(ui: &mut egui::Ui, c: Color32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
    ui.painter().rect_filled(r.shrink(1.0), 2.0, c);
}

/// aksi panel bidang struktur (dijalankan sesudah jendela digambar)
pub enum AksiB {
    Gambar,
    Impor,
    Ekspor(&'static str),
    Jejak(i64),
    JejakSemua,
    On(usize, bool),
    Ubah(usize, Struktur),
    Hapus(usize),
    BukaSi,
}

const MODE: [(&str, &str); 5] = [("both", "Cakram + simbol peta"), ("disk", "Cakram saja"), ("plsym", "Bidang 3D + simbol peta"), ("pl", "Bidang 3D saja"), ("sym", "Simbol peta (gaya USGS) saja")];
const ARAH_T: [(&str, &str); 3] = [("c", "Ke atas & ke bawah (titik di tengah)"), ("d", "Ke bawah dari titik"), ("u", "Ke atas dari titik")];

impl App {
    /// pengaturan tampilan dari `ui` project (`uiRestore`)
    pub(crate) fn st_pasang(&mut self, l: &oreworks::lapangan::Lapangan) {
        let u = &l.ui;
        let v = |k: &str, d: &str| u.v.get(k).cloned().unwrap_or_else(|| d.into());
        let mut s = StateStruktur { buka: self.st.buka, ..Default::default() };
        s.gaya.mode = v("stpm", "both");
        if !MODE.iter().any(|m| m.0 == s.gaya.mode) {
            s.gaya.mode = "both".into();
        }
        s.t_sz = v("stpsz", "4");
        s.t_pl = v("stppl", "30");
        s.t_ph = v("stpph", "20");
        s.gaya.pm = v("stppm", "c");
        s.gaya.op = u.angka("stppo", 0.55);
        s.gaya.lab = u.centang("stplab", true);
        s.gaya.kg = u.centang("stkg", true);
        s.gaya.kv = u.centang("stkv", true);
        s.id = struktur::id_berikut(&l.titik_struktur);
        s.t_dip = v("stdip", "80");
        s.t_h = v("sth", "60");
        s.lab = u.centang("stlab", true);
        s.tolak = l.struktur_tolak.clone();
        s.codes = l.struktur_codes.clone();
        s.sid = struktur::id_bidang(&l.struktur);
        self.st = s;
        self.st_gaya_angka();
        // pemetaan (UI_V fmk / fmgrp, UI_C fmgrd / fmsid / fmlab)
        let k = v("fmk", "vein");
        self.fm.k = if oreworks::pemetaan::FMK.iter().any(|x| x.0 == k) { k } else { "vein".into() };
        self.fm.grp = v("fmgrp", "");
        self.fm.gaya.grd = u.centang("fmgrd", true);
        self.fm.gaya.sid = u.centang("fmsid", false);
        self.fm.gaya.lab = u.centang("fmlab", true);
    }

    /// isian tampilan yang disimpan di `ui` (urutan = `ST_UI` di ui_simpan)
    pub(crate) fn st_ui(&self) -> Vec<String> {
        let s = &self.st;
        let g = &s.gaya;
        let f = &self.fm;
        vec![g.mode.clone(), s.t_sz.clone(), s.t_pl.clone(), s.t_ph.clone(), g.pm.clone(), oreworks::bor::js_angka(g.op), s.t_dip.clone(), s.t_h.clone(), g.lab.to_string(), g.kg.to_string(), g.kv.to_string(), s.lab.to_string(), f.k.clone(), f.grp.clone(), f.gaya.grd.to_string(), f.gaya.sid.to_string(), f.gaya.lab.to_string()]
    }

    fn st_gaya_angka(&mut self) {
        let g = &mut self.st.gaya;
        g.sz = { let x = pf(&self.st.t_sz); if x.is_finite() && x != 0.0 { x } else { 4.0 } };
        g.pl = { let x = pf(&self.st.t_pl); if x.is_finite() && x != 0.0 { x } else { 30.0 } };
        g.ph = { let x = pf(&self.st.t_ph); if x.is_finite() && x != 0.0 { x } else { 20.0 } };
    }

    pub(crate) fn stp_list(&self) -> &[Stp] {
        self.proj.as_ref().map(|p| p.lap.titik_struktur.as_slice()).unwrap_or(&[])
    }

    pub(crate) fn stp_mut(&mut self) -> Option<&mut Vec<Stp>> {
        self.kotor = true;
        self.proj.as_mut().map(|p| &mut std::sync::Arc::make_mut(p).lap.titik_struktur)
    }

    fn st_simpan_berkas(&mut self, nama: &str, isi: &str) -> Option<PathBuf> {
        let tujuan = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(PathBuf::from(d).join(nama)),
            None => rfd::FileDialog::new().set_file_name(nama).add_filter("CSV", &["csv"]).save_file(),
        }?;
        match std::fs::write(&tujuan, isi.as_bytes()) {
            Ok(_) => Some(tujuan),
            Err(e) => {
                self.pesan = format!("Gagal menyimpan {}: {e}", tujuan.display());
                None
            }
        }
    }

    fn st_impor_csv(&mut self) {
        let f = match std::env::var_os("OW_UJI_STP") {
            Some(f) => Some(PathBuf::from(f)),
            None => rfd::FileDialog::new().add_filter("CSV", &["csv", "txt"]).pick_file(),
        };
        let Some(f) = f else { return };
        let nm = f.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let teks = match std::fs::read(&f) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => {
                self.st.csv_pesan = format!("{nm}: {e}");
                self.st.csv_galat = true;
                return;
            }
        };
        let dr = self.drape_sekarang();
        let (ganti, kd) = (self.st.im_ganti, self.st.kd.clone());
        let mut id = self.st.id;
        let mut l = self.stp_list().to_vec();
        let r = struktur::baca_csv(&teks, ganti, &kd, &|e, n| dr.z_topo_min(e, n), &mut l, &mut id);
        match r {
            Ok(r) => {
                let mut m = format!("{nm}: {} titik ditambahkan", r.ok);
                if r.topo > 0 {
                    m += &format!(" ({} RL dari topografi)", r.topo);
                }
                if !r.skip.is_empty() {
                    let b: Vec<String> = r.skip.iter().take(12).map(|x| x.to_string()).collect();
                    m += &format!("\n{} baris dilewati (koordinat/dip/arah kosong atau RL tidak bisa ditentukan): baris {}{}", r.skip.len(), b.join(", "), if r.skip.len() > 12 { ", …" } else { "" });
                }
                self.st.csv_pesan = m;
                self.st.csv_galat = !r.skip.is_empty();
                self.st.id = id;
                if let Some(x) = self.stp_mut() {
                    *x = l;
                }
            }
            Err(e) => {
                self.st.csv_pesan = format!("{nm}: {e}");
                self.st.csv_galat = true;
            }
        }
    }

    /// tombol *+ Tambah ke 3D* (`stpadd`)
    fn st_tambah(&mut self) {
        let s = &self.st;
        let (e, n, dip, az) = (pf(&s.f_e), pf(&s.f_n), pf(&s.f_dip), pf(&s.f_az));
        let mut z = pf(&s.f_z);
        if !e.is_finite() || !n.is_finite() {
            self.st.f_pesan = "Isi koordinat E dan N.".into();
            return;
        }
        if !dip.is_finite() || !(0.0..=90.0).contains(&dip) {
            self.st.f_pesan = "Dip harus 0–90°.".into();
            return;
        }
        if !az.is_finite() {
            self.st.f_pesan = "Isi arah (dip direction / strike / trend).".into();
            return;
        }
        let mut zs = "";
        if !z.is_finite() {
            z = self.drape_sekarang().z_topo_min(e, n);
            zs = " (RL dari topografi)";
            if !z.is_finite() {
                self.st.f_pesan = "RL kosong dan titik di luar topografi: isi RL atau impor topografi.".into();
                return;
            }
        }
        let s = &self.st;
        let dd = if s.f_cv == "strike" && !struktur::lin_jenis(&s.f_jenis) { az + 90.0 } else { az };
        let tb = pf(&s.f_tb);
        let p = Stp {
            kat: s.f_kat.clone(),
            jenis: s.f_jenis.clone(),
            nm: s.f_id.trim().to_string(),
            e,
            n,
            z: oreworks::komposit::to_fixed(z, 2),
            dip,
            dd,
            tebal: Some(tb).filter(|x| s.f_kat == "vein" && x.is_finite()),
            ket: s.f_ket.trim().to_string(),
            ..Stp::default()
        };
        let mut id = self.st.id;
        let mut l = self.stp_list().to_vec();
        let i = struktur::tambah(&mut l, &mut id, p);
        self.st.f_pesan = format!("Ditambahkan: {} {}{zs}.", l[i].nm, l[i].fmt());
        self.st.id = id;
        self.st.f_id.clear();
        self.st.f_ket.clear();
        if let Some(x) = self.stp_mut() {
            *x = l;
        }
    }

    /// titik permukaan (topografi / pit tampil) di bawah kursor
    pub(crate) fn titik_drape(&self, pos: egui::Pos2, rect: egui::Rect, jangkau: f32) -> Option<[f64; 3]> {
        let o = self.proj.as_ref()?.origin;
        let inv = self.kam.view_proj(rect.width() / rect.height(), jangkau).inverse();
        let x = (pos.x - rect.left()) / rect.width() * 2.0 - 1.0;
        let y = 1.0 - (pos.y - rect.top()) / rect.height() * 2.0;
        let a = inv * glam::Vec4::new(x, y, 0.0, 1.0);
        let b = inv * glam::Vec4::new(x, y, 1.0, 1.0);
        let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
        let abs = |v: glam::Vec3| [v.x as f64 + o[0], v.y as f64 + o[1], v.z as f64 + o[2]];
        self.drape_sekarang().potong_sinar(abs(a), abs(b))
    }

    /// klik di 3D saat *Ambil dari 3D* aktif
    pub(crate) fn st_ambil(&mut self, w: Option<[f64; 3]>) {
        match w {
            Some(w) => {
                self.st.f_e = format!("{:.2}", w[0]);
                self.st.f_n = format!("{:.2}", w[1]);
                self.st.f_z = format!("{:.2}", w[2]);
                self.st.f_pesan = "Posisi diambil dari 3D.".into();
                self.st.ambil = false;
            }
            None => self.st.f_pesan = "Tidak mengenai permukaan apa pun, coba lagi.".into(),
        }
    }

    pub(crate) fn jendela_struktur(&mut self, ctx: &egui::Context) {
        if !self.st.buka {
            return;
        }
        let mut buka = true;
        let gaya0 = self.st.gaya.clone();
        let mut aksi: Option<&'static str> = None;
        let mut ubah: Option<(usize, Stp)> = None;
        let mut hapus: Option<usize> = None;
        let mut ke: Option<usize> = None;
        let ada_proj = self.proj.is_some();
        let l: Vec<Stp> = self.stp_list().to_vec();
        let mut lp_stp = self.lp("stp");
        let mut lp_str = self.lp("str2");
        let mut ab: Vec<AksiB> = Vec::new();
        let lab0 = self.st.lab;
        egui::Window::new("Struktur").open(&mut buka).resizable(true).default_width(400.0).default_height((ctx.content_rect().height() - 140.0).min(820.0)).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let s = &mut self.st;
                ui.label(RichText::new("Tampilan struktur").strong());
                ui.label(RichText::new("Kelompok").small().color(Color32::GRAY));
                ui.horizontal(|ui| {
                    ui.checkbox(&mut s.gaya.kg, "");
                    sw(ui, c32("#d32f2f"));
                    ui.label("Struktur geologi");
                    ui.label(RichText::new("(sesar, kekar, bedding …)").small().color(Color32::GRAY));
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut s.gaya.kv, "");
                    sw(ui, c32("#f9a825"));
                    ui.label("Struktur vein");
                    ui.label(RichText::new("(vein, veinlet, stockwork …)").small().color(Color32::GRAY));
                });
                ui.add_space(4.0);
                ui.label(RichText::new("Titik struktur (pengukuran)").small().color(Color32::GRAY));
                ui.checkbox(&mut lp_stp, "Titik struktur");
                ui.horizontal(|ui| {
                    ui.label("Bentuk 3D");
                    egui::ComboBox::from_id_salt("stpm").selected_text(MODE.iter().find(|m| m.0 == s.gaya.mode).map(|m| m.1).unwrap_or("")).show_ui(ui, |ui| {
                        for (k, t) in MODE {
                            ui.selectable_value(&mut s.gaya.mode, k.to_string(), t);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Ukuran simbol");
                    ui.add(egui::TextEdit::singleline(&mut s.t_sz).desired_width(50.0));
                    ui.label("m");
                    ui.checkbox(&mut s.gaya.lab, "Label dip/arah");
                });
                if s.gaya.mode == "pl" || s.gaya.mode == "plsym" {
                    ui.horizontal(|ui| {
                        ui.label("Panjang");
                        ui.add(egui::TextEdit::singleline(&mut s.t_pl).desired_width(50.0));
                        ui.label("m · tinggi");
                        ui.add(egui::TextEdit::singleline(&mut s.t_ph).desired_width(50.0));
                        ui.label("m");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Arah tinggi");
                        egui::ComboBox::from_id_salt("stppm").selected_text(ARAH_T.iter().find(|m| m.0 == s.gaya.pm).map(|m| m.1).unwrap_or("")).show_ui(ui, |ui| {
                            for (k, t) in ARAH_T {
                                ui.selectable_value(&mut s.gaya.pm, k.to_string(), t);
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label("Transparansi");
                        ui.add(egui::Slider::new(&mut s.gaya.op, 0.15..=1.0).step_by(0.05));
                    });
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Bidang struktur (terdaftar & usulan)").small().color(Color32::GRAY));
                ui.checkbox(&mut lp_str, "Bidang struktur terdaftar & usulan");
                ui.checkbox(&mut s.lab, "Label nama struktur di 3D");

                ui.separator();
                ui.label(RichText::new("Tambah titik struktur").strong());
                egui::Grid::new("stpform").num_columns(2).spacing([6.0, 4.0]).show(ui, |ui| {
                    ui.label("Kategori");
                    let k0 = s.f_kat.clone();
                    egui::ComboBox::from_id_salt("stpk").selected_text(if s.f_kat == "vein" { "Struktur vein" } else { "Struktur geologi" }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut s.f_kat, "geologi".to_string(), "Struktur geologi");
                        ui.selectable_value(&mut s.f_kat, "vein".to_string(), "Struktur vein");
                    });
                    if s.f_kat != k0 && !struktur::jenis_kat(&s.f_kat).contains(&s.f_jenis.as_str()) {
                        s.f_jenis = struktur::jenis_kat(&s.f_kat)[0].into();
                    }
                    ui.end_row();
                    ui.label("Jenis");
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("stpj").selected_text(s.f_jenis.clone()).show_ui(ui, |ui| {
                            for j in struktur::jenis_kat(&s.f_kat) {
                                ui.selectable_value(&mut s.f_jenis, j.to_string(), *j);
                            }
                        });
                        ui.label("ID");
                        ui.add(egui::TextEdit::singleline(&mut s.f_id).hint_text("otomatis").desired_width(72.0));
                    });
                    ui.end_row();
                    ui.label("E");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut s.f_e).desired_width(100.0));
                        ui.label("N");
                        ui.add(egui::TextEdit::singleline(&mut s.f_n).desired_width(100.0));
                    });
                    ui.end_row();
                    ui.label("RL");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut s.f_z).hint_text("kosong = topografi").desired_width(120.0));
                        if ui.selectable_label(s.ambil, "Ambil dari 3D").on_hover_text("Klik titik di tampilan 3D").clicked() {
                            s.ambil = !s.ambil;
                            s.f_pesan = if s.ambil { "Klik permukaan / wireframe / bidang di 3D.".into() } else { String::new() };
                        }
                    });
                    ui.end_row();
                    let lin = struktur::lin_jenis(&s.f_jenis);
                    ui.label(if lin { "Plunge" } else { "Dip" });
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut s.f_dip).desired_width(52.0));
                        ui.label("°");
                        if lin {
                            s.f_cv = "dd".into();
                            ui.label("Trend");
                        } else {
                            egui::ComboBox::from_id_salt("stpcv").selected_text(if s.f_cv == "strike" { "Strike (kaidah tangan kanan)" } else { "Dip direction" }).show_ui(ui, |ui| {
                                ui.selectable_value(&mut s.f_cv, "dd".to_string(), "Dip direction");
                                ui.selectable_value(&mut s.f_cv, "strike".to_string(), "Strike (kaidah tangan kanan)");
                            });
                        }
                        ui.add(egui::TextEdit::singleline(&mut s.f_az).desired_width(56.0));
                        ui.label("°");
                    });
                    ui.end_row();
                    if s.f_kat == "vein" {
                        ui.label("Tebal vein");
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut s.f_tb).desired_width(72.0));
                            ui.label("m");
                        });
                        ui.end_row();
                    }
                    ui.label("Keterangan");
                    ui.add(egui::TextEdit::singleline(&mut s.f_ket).desired_width(260.0));
                    ui.end_row();
                });
                if ui.add_enabled(ada_proj, egui::Button::new("+ Tambah ke 3D").min_size(egui::vec2(ui.available_width(), 22.0))).clicked() {
                    aksi = Some("tambah");
                }
                if !s.f_pesan.is_empty() {
                    ui.label(RichText::new(&s.f_pesan).small());
                }

                ui.separator();
                ui.label(RichText::new("Impor / ekspor titik struktur").strong());
                ui.horizontal(|ui| {
                    if ui.add_enabled(ada_proj, egui::Button::new("⇧ Impor CSV titik struktur")).clicked() {
                        aksi = Some("impor");
                    }
                    egui::ComboBox::from_id_salt("stpim").selected_text(if s.im_ganti { "Ganti semua" } else { "Tambah" }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut s.im_ganti, false, "Tambah");
                        ui.selectable_value(&mut s.im_ganti, true, "Ganti semua");
                    });
                });
                ui.label("Kategori bila kolom Kategori/Jenis kosong");
                let kd_t = [("auto", "Otomatis dari keterangan (Qz, Cal, vein → vein)"), ("geologi", "Semua struktur geologi"), ("vein", "Semua struktur vein")];
                egui::ComboBox::from_id_salt("stpkd").width(300.0).selected_text(kd_t.iter().find(|k| k.0 == s.kd).map(|k| k.1).unwrap_or("")).show_ui(ui, |ui| {
                    for (k, t) in kd_t {
                        ui.selectable_value(&mut s.kd, k.to_string(), t);
                    }
                });
                ui.horizontal(|ui| {
                    if ui.add_enabled(ada_proj, egui::Button::new("Template CSV")).clicked() {
                        aksi = Some("template");
                    }
                    if ui.add_enabled(ada_proj, egui::Button::new("Ekspor CSV")).clicked() {
                        aksi = Some("ekspor");
                    }
                });
                if s.csv_pesan.is_empty() {
                    ui.label(RichText::new("Kolom dikenali otomatis: ID, Kategori (Geologi/Vein), Jenis, X/E/Easting, Y/N/Northing, Z/RL (kosong = dari topografi), Dip, DipDirection / Azimuth / Trend atau Strike, Tebal, Keterangan. Pemisah koma, titik koma atau tab.").small().color(Color32::GRAY));
                } else {
                    ui.label(RichText::new(&s.csv_pesan).small().color(if s.csv_galat { Color32::from_rgb(0xc6, 0x28, 0x28) } else { ui.visuals().text_color() }));
                }
                if !l.is_empty() {
                    let ng = l.iter().filter(|p| p.kat == "geologi").count();
                    ui.label(RichText::new(format!("{} titik struktur ({} geologi, {} vein)", l.len(), ng, l.iter().filter(|p| p.kat == "vein").count())).small().color(Color32::GRAY));
                }
                // stpList
                for k in ["geologi", "vein"] {
                    let rows: Vec<usize> = (0..l.len()).filter(|&i| l[i].kat == k).collect();
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("{} · {} titik", if k == "vein" { "Struktur vein" } else { "Struktur geologi" }, rows.len())).small().strong());
                    for i in rows {
                        let p = &l[i];
                        let mut q = p.clone();
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut q.on, "");
                            sw(ui, c32(&p.warna()));
                            ui.add(egui::TextEdit::singleline(&mut q.nm).desired_width(70.0));
                            ui.label(RichText::new(format!("{} · ", p.jenis)).small());
                            ui.label(RichText::new(p.fmt()).small().strong());
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button(RichText::new("✕").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).clicked() {
                                    hapus = Some(i);
                                }
                                if ui.small_button("Lihat").on_hover_text("Arahkan kamera ke titik ini").clicked() {
                                    ke = Some(i);
                                }
                                let rinci = s.buka_rinci == Some(p.id);
                                if ui.small_button(if rinci { "▾ Ubah" } else { "▸ Ubah" }).clicked() {
                                    s.buka_rinci = if rinci { None } else { Some(p.id) };
                                }
                            });
                        });
                        if s.buka_rinci == Some(p.id) {
                            ui.indent(("stpr", p.id), |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Kategori");
                                    let k0 = q.kat.clone();
                                    egui::ComboBox::from_id_salt(("pk", p.id)).selected_text(if q.kat == "vein" { "Vein" } else { "Geologi" }).show_ui(ui, |ui| {
                                        ui.selectable_value(&mut q.kat, "geologi".to_string(), "Geologi");
                                        ui.selectable_value(&mut q.kat, "vein".to_string(), "Vein");
                                    });
                                    if q.kat != k0 && !struktur::jenis_kat(&q.kat).contains(&q.jenis.as_str()) {
                                        q.jenis = struktur::jenis_kat(&q.kat)[0].into();
                                    }
                                    ui.label("Jenis");
                                    let mut js: Vec<String> = struktur::jenis_kat(&q.kat).iter().map(|s| s.to_string()).collect();
                                    if !js.contains(&q.jenis) {
                                        js.push(q.jenis.clone());
                                    }
                                    egui::ComboBox::from_id_salt(("pj", p.id)).selected_text(q.jenis.clone()).show_ui(ui, |ui| {
                                        for j in js {
                                            ui.selectable_value(&mut q.jenis, j.clone(), j);
                                        }
                                    });
                                });
                                let lin = p.lin();
                                let pid = p.id;
                                let num = |ui: &mut egui::Ui, k: &str, v: &mut f64, w: f32| {
                                    let mut t = Some(*v).filter(|x| x.is_finite()).map(|x| format!("{x:.1}")).unwrap_or_default();
                                    if let Some(x) = isian_angka(ui, ui.scope_id().with(("stpf", pid, k)), &mut t, w) {
                                        if x.is_finite() {
                                            *v = x;
                                        }
                                    }
                                };
                                ui.horizontal(|ui| {
                                    ui.label(if lin { "Plunge" } else { "Dip" });
                                    num(ui, "dip", &mut q.dip, 50.0);
                                    ui.label(if lin { "Trend" } else { "Dip dir" });
                                    num(ui, "dd", &mut q.dd, 56.0);
                                    if !lin {
                                        ui.label(RichText::new(format!("strike {:.1}", p.strike())).small().color(Color32::GRAY));
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label("E");
                                    num(ui, "E", &mut q.e, 90.0);
                                    ui.label("N");
                                    num(ui, "N", &mut q.n, 90.0);
                                    ui.label("RL");
                                    num(ui, "Z", &mut q.z, 56.0);
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Tebal");
                                    let mut t = q.tebal.map(oreworks::bor::js_angka).unwrap_or_default();
                                    if isian_angka(ui, ui.scope_id().with(("stpf", pid, "tebal")), &mut t, 50.0).is_some() {
                                        q.tebal = if t.trim().is_empty() { None } else { Some(oreworks::saring::js_angka(&t)) };
                                    }
                                    ui.label("m · Ket");
                                    ui.add(egui::TextEdit::singleline(&mut q.ket).desired_width(160.0));
                                });
                            });
                        }
                        if q != *p {
                            q.dd = ((q.dd % 360.0) + 360.0) % 360.0;
                            q.dip = q.dip.clamp(0.0, 90.0);
                            ubah = Some((i, q));
                        }
                    }
                }
                self.panel_bidang(ui, &mut ab);
            });
        });
        self.st.buka = buka;
        if !buka {
            self.st.ambil = false;
            self.st.gambar = false;
        }
        if self.st.lab != lab0 {
            self.kotor = true;
        }
        self.st_aksi_bidang(ab);
        self.st_gaya_angka();
        if self.st.gaya != gaya0 {
            self.kotor = true;
        }
        if lp_stp != self.lp("stp") || lp_str != self.lp("str2") {
            self.lapis.insert("stp", lp_stp);
            self.lapis.insert("str2", lp_str);
            self.kotor = true;
        }
        if let Some((i, q)) = ubah {
            if let Some(x) = self.stp_mut() {
                x[i] = q;
            }
        }
        if let Some(i) = hapus {
            let nm = l[i].nm.clone();
            let ya = std::env::var_os("OW_UJI_EKSPOR").is_some() || rfd::MessageDialog::new().set_title("Struktur").set_description(format!("Hapus titik struktur \"{nm}\"?")).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
            if ya {
                self.bt_catat(vec![(i, oreworks::batal::Isi::Stp(l[i].clone()))]);
                if let Some(x) = self.stp_mut() {
                    x.remove(i);
                }
            }
        }
        if let Some(i) = ke {
            if let (Some(p), Some(pr)) = (l.get(i), self.proj.as_ref()) {
                let o = pr.origin;
                self.kam.target = glam::Vec3::new((p.e - o[0]) as f32, (p.n - o[1]) as f32, (p.z - o[2]) as f32);
                self.kam.jarak = self.kam.jarak.min(120.0);
                self.kotor = true;
            }
        }
        match aksi {
            Some("tambah") => self.st_tambah(),
            Some("impor") => self.st_impor_csv(),
            Some("template") => {
                let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
                if let Some(t) = self.st_simpan_berkas("Template_titik_struktur.csv", &struktur::template_csv(o)) {
                    self.pesan = format!("Template disimpan: {}", t.display());
                }
            }
            Some("ekspor") => {
                if l.is_empty() {
                    self.st.csv_pesan = "Belum ada titik struktur.".into();
                    self.st.csv_galat = true;
                } else if let Some(t) = self.st_simpan_berkas("Titik_struktur.csv", &struktur::ekspor_csv(&l)) {
                    self.pesan = format!("Diekspor: {}", t.display());
                }
            }
            _ => {}
        }
        let _ = Kunci::Stp;
    }
}

// ------------------------------------------------------------------ bidang struktur (STR)
impl App {
    pub(crate) fn str_list(&self) -> &[Struktur] {
        self.proj.as_ref().map(|p| p.lap.struktur.as_slice()).unwrap_or(&[])
    }

    /// daftar bidang dengan status tampil (`on`) dari centang
    pub(crate) fn str_list_on(&self) -> Vec<Struktur> {
        self.str_list().iter().enumerate().map(|(i, s)| Struktur { on: self.on.get(&Kunci::Struktur(i)).copied().unwrap_or(s.on), ..s.clone() }).collect()
    }

    /// bagian `struktur` project
    pub(crate) fn str_json(&self) -> J {
        struktur::struktur_json(&self.str_list_on(), &self.st.tolak, &self.st.codes)
    }

    /// ganti daftar bidang; centang & objek 3D disinkronkan
    pub(crate) fn str_ganti(&mut self, l: Vec<Struktur>) {
        let n0 = self.str_list().len();
        for i in 0..n0.max(l.len()) {
            self.on.remove(&Kunci::Struktur(i));
            self.item.remove(&Kunci::Struktur(i));
        }
        for (i, s) in l.iter().enumerate() {
            self.on.insert(Kunci::Struktur(i), s.on);
        }
        if let Some(p) = self.proj.as_mut() {
            std::sync::Arc::make_mut(p).lap.struktur = l;
        }
        self.kotor = true;
    }

    fn st_dip_h(&self) -> (f64, f64) {
        let d = pf(&self.st.t_dip);
        let h = pf(&self.st.t_h);
        (if d.is_finite() && d != 0.0 { d } else { 80.0 }, if h.is_finite() && h != 0.0 { h } else { 60.0 })
    }

    fn st_impor_bidang(&mut self) {
        let f: Vec<PathBuf> = match std::env::var_os("OW_UJI_STR") {
            Some(f) => std::env::split_paths(&f).collect(),
            None => rfd::FileDialog::new().add_filter("Struktur", &["str", "dxf", "msh", "dtm", "obj"]).pick_files().unwrap_or_default(),
        };
        if f.is_empty() {
            return;
        }
        let mut berkas = Vec::new();
        let mut pesan = Vec::new();
        for p in &f {
            let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            match std::fs::read(p) {
                Ok(b) => berkas.push((nm, b)),
                Err(e) => pesan.push((format!("{nm}: {e}"), true)),
            }
        }
        let (dip, h) = self.st_dip_h();
        let mut id = self.st.sid;
        let (baru, m) = struktur::impor_bidang(&berkas, dip, h, &mut id);
        pesan.extend(m);
        self.st.sid = id;
        self.st.b_pesan = pesan;
        if !baru.is_empty() {
            let mut l = self.str_list_on();
            l.extend(baru);
            self.str_ganti(l);
        }
    }

    fn st_ekspor_bidang(&mut self, k: &'static str) {
        let tgl = crate::ui_impor::waktu_iso()[..10].to_string();
        let Some(isi) = struktur::ekspor_bidang(self.str_list(), k, &tgl) else {
            self.st.b_pesan = vec![("Belum ada struktur terdaftar untuk diekspor.".into(), true)];
            return;
        };
        let nama = format!("struktur.{k}");
        let tujuan = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(PathBuf::from(d).join(&nama)),
            None => rfd::FileDialog::new().set_file_name(&nama).add_filter(k, &[k]).save_file(),
        };
        let Some(t) = tujuan else { return };
        match std::fs::write(&t, isi.as_bytes()) {
            Ok(_) => self.pesan = format!("Diekspor: {}", t.display()),
            Err(e) => self.st.b_pesan = vec![(format!("Gagal menyimpan {}: {e}", t.display()), true)],
        }
    }

    /// jejak pemetaan → bidang (satu fitur atau semua)
    pub(crate) fn st_jejak(&mut self, fid: Option<i64>) {
        let Some(p) = self.proj.as_ref() else { return };
        let fitur: Vec<oreworks::lapangan::Fitur> = p.lap.pemetaan.fitur.iter().filter(|f| f.k == "sl" && fid.is_none_or(|x| x == f.id)).cloned().collect();
        let mut l = self.str_list_on();
        let mut id = self.st.sid;
        let (mut n, mut perlu) = (0, Vec::new());
        for f in &fitur {
            let isian = self.st.jj_isi.get(&f.id).and_then(|t| {
                let m: Vec<f64> = t.split(|c: char| c == '/' || c.is_whitespace() || c == ',' || c == ';').filter(|x| !x.is_empty()).map(oreworks::saring::js_angka).collect();
                (m.len() >= 2).then(|| (m[0], m[1]))
            });
            match struktur::st_dari_jejak(&mut l, &mut id, f, isian) {
                Ok(i) => {
                    n += 1;
                    if fid.is_some() {
                        let s = &l[i];
                        self.st.jj_pesan = format!("✓ Bidang struktur {} {}/{:03.0} dibuat / diperbarui.", s.nm, oreworks::bor::js_angka(s.dip), struktur::js_round((s.strike + 90.0) % 360.0));
                    }
                }
                Err(true) => perlu.push(f.nm.clone()),
                Err(false) => {}
            }
        }
        if fid.is_none() {
            self.st.jj_pesan = format!("{n} dari {} jejak struktur dijadikan / diperbarui sebagai bidang struktur.", fitur.len());
        }
        if !perlu.is_empty() {
            self.st.jj_pesan += &format!("\nDip / dip direction belum diisi untuk {}: ketik dip/dipdir di kolom isian, lalu ulangi.", perlu.join(", "));
        }
        self.st.sid = id;
        if n > 0 {
            self.str_ganti(l);
        }
    }

    /// titik dunia untuk alat gambar: permukaan tampil, atau bidang datar setinggi target kamera
    pub(crate) fn st_pick(&self, pos: egui::Pos2, rect: egui::Rect, jangkau: f32) -> Option<[f64; 3]> {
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
        let z = self.kam.target.z;
        if (b.z - a.z).abs() < 1e-9 {
            return None;
        }
        let t = (z - a.z) / (b.z - a.z);
        let p = a + (b - a) * t;
        Some([p.x as f64 + o[0], p.y as f64 + o[1], p.z as f64 + o[2]])
    }

    /// alat *Gambar struktur*: tekan – tarik – lepas di 3D
    pub(crate) fn st_gambar_input(&mut self, ui: &egui::Ui, rect: egui::Rect, jangkau: f32, painter: &egui::Painter) {
        let (tekan, lepas, pos, esc) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released(), i.pointer.interact_pos(), i.key_pressed(egui::Key::Escape)));
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        if esc {
            self.st.gambar = false;
            self.st.g_awal = None;
            return;
        }
        if tekan {
            if let Some(p) = pos.filter(|p| rect.contains(*p) && ui.ctx().layer_id_at(*p) == Some(ui.layer_id())) {
                self.st.g_awal = self.st_pick(p, rect, jangkau).map(|w| (w, p));
            }
        }
        if let (Some((a, sa)), Some(p)) = (self.st.g_awal, pos) {
            painter.line_segment([sa, p], egui::Stroke::new(2.5, Color32::from_rgb(0xad, 0x14, 0x57)));
            if let Some(b) = self.st_pick(p, rect, jangkau) {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                self.st.g_hint = format!("Jejak {:.1} m · strike {:.0}°", dx.hypot(dy), (dx.atan2(dy).to_degrees() + 360.0) % 360.0);
            }
            if lepas {
                self.st.g_awal = None;
                let (dip, h) = self.st_dip_h();
                let mut id = self.st.sid;
                if let Some(b) = self.st_pick(p, rect, jangkau) {
                    if let Some(s) = struktur::st_manual(&mut id, a, b, dip, h) {
                        self.st.sid = id;
                        self.st.b_pesan = vec![(format!("{}: strike {}° / dip {}° · {} × {} m", s.nm, oreworks::bor::js_angka(s.strike), oreworks::bor::js_angka(s.dip), oreworks::bor::js_angka(s.l), oreworks::bor::js_angka(s.h)), false)];
                        let mut l = self.str_list_on();
                        l.push(s);
                        self.str_ganti(l);
                    }
                }
                self.st.gambar = false;
                self.st.g_hint.clear();
            }
        }
        let t = if self.st.g_hint.is_empty() { "Tekan – tarik – lepas di 3D untuk menggambar jejak struktur · Esc batal".to_string() } else { self.st.g_hint.clone() };
        painter.text(rect.center_top() + egui::vec2(0.0, 40.0), egui::Align2::CENTER_TOP, t, egui::FontId::proportional(13.0), Color32::from_rgb(0xad, 0x14, 0x57));
    }

    /// bagian panel: jejak pemetaan, gambar / impor / ekspor, usulan log bor, daftar bidang
    fn panel_bidang(&mut self, ui: &mut egui::Ui, aksi: &mut Vec<AksiB>) {
        let fitur: Vec<(i64, String, String, String, String)> = self
            .proj
            .as_ref()
            .map(|p| {
                p.lap.pemetaan.fitur.iter().filter(|f| f.k == "sl").map(|f| {
                    let dp = if !f.attr_s("dip").is_empty() && !f.attr_s("dd").is_empty() {
                        format!("{}/{:03.0}", oreworks::bor::js_angka(f.attr_n("dip")), struktur::js_round(f.attr_n("dd")))
                    } else {
                        "dip ?".into()
                    };
                    (f.id, f.nm.clone(), f.attr_s("jenis"), dp, format!("70/{:.0}", (struktur::arah_jejak(f) + 90.0) % 360.0))
                }).collect()
            })
            .unwrap_or_default();
        let l = self.str_list_on();
        let s = &mut self.st;
        ui.add_space(8.0);
        ui.label(RichText::new("Jejak struktur dari pemetaan").strong());
        ui.label(RichText::new("Fault / jejak struktur yang digitasi di Studio Pemetaan. Jadikan bidang memakai Dip & Dip direction dari atributnya (bila kosong: dihitung dari bentuk 3D jejak, atau dari isian dip/dipdir).").small().color(Color32::GRAY));
        if fitur.is_empty() {
            ui.label(RichText::new("Belum ada jejak struktur. Gambar dengan alat Struktur (4) di Studio Pemetaan.").small().color(Color32::GRAY));
        }
        for (id, nm, jen, dp, saran) in &fitur {
            let ada = l.iter().any(|b| b.j.get("fmId").and_then(|v| v.as_i64()) == Some(*id));
            ui.horizontal(|ui| {
                ui.label(RichText::new(nm).strong());
                ui.label(RichText::new(format!("{jen} · {dp}{}", if ada { " · ✓ bidang" } else { "" })).small().color(Color32::GRAY));
                if dp == "dip ?" {
                    let t = s.jj_isi.entry(*id).or_insert_with(|| saran.clone());
                    ui.add(egui::TextEdit::singleline(t).desired_width(56.0)).on_hover_text("dip/dipdir bila atribut kosong dan bentuk jejak tidak cukup");
                }
                if ui.small_button(if ada { "Perbarui bidang" } else { "Jadikan bidang" }).clicked() {
                    aksi.push(AksiB::Jejak(*id));
                }
            });
        }
        if ui.add_enabled(!fitur.is_empty(), egui::Button::new("⇨ Jadikan semua bidang")).clicked() {
            aksi.push(AksiB::JejakSemua);
        }
        if !s.jj_pesan.is_empty() {
            ui.label(RichText::new(&s.jj_pesan).small());
        }
        ui.add_space(8.0);
        ui.label(RichText::new("Gambar / impor / ekspor bidang struktur").strong());
        let tb = egui::Button::new(RichText::new(if s.gambar { "✎ Menggambar… (Esc batal)" } else { "✎ Gambar struktur (tarik jejak di 3D)" }).color(Color32::WHITE)).fill(Color32::from_rgb(0x15, 0x65, 0xc0));
        if ui.add_sized([ui.available_width(), 22.0], tb).clicked() {
            aksi.push(AksiB::Gambar);
        }
        ui.horizontal(|ui| {
            ui.label("Dip bawaan");
            ui.add(egui::TextEdit::singleline(&mut s.t_dip).desired_width(50.0));
            ui.label("° Tinggi");
            ui.add(egui::TextEdit::singleline(&mut s.t_h).desired_width(50.0));
            ui.label("m");
        });
        if ui.button("⇧ Impor struktur (.str / .dxf / .msh / .dtm+.str)").clicked() {
            aksi.push(AksiB::Impor);
        }
        ui.horizontal(|ui| {
            ui.label("Ekspor bidang");
            for (k, t) in [("str", ".str"), ("dxf", ".dxf"), ("csv", "CSV")] {
                if ui.small_button(t).clicked() {
                    aksi.push(AksiB::Ekspor(k));
                }
            }
        });
        for (m, g) in &s.b_pesan {
            ui.label(RichText::new(m).small().color(if *g { Color32::from_rgb(0xc6, 0x28, 0x28) } else { Color32::GRAY }));
        }
        ui.add_space(6.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label(RichText::new("Usulan dari log bor").strong());
            ui.horizontal(|ui| {
                ui.label("Kode log sesar");
                ui.add(egui::TextEdit::singleline(&mut s.codes).desired_width(200.0)).on_hover_text("Pisahkan dengan titik koma; tambahkan kode lain sesuai database");
            });
            if ui.button("⚙ Interpretasi struktur (Analisis)").on_hover_text("Usulan bidang dari log sesar, geometri intercept & pengukuran lapangan; kolom geologi dipilih di tab itu").clicked() {
                aksi.push(AksiB::BukaSi);
            }
        });
        // daftar bidang terdaftar (geologi dulu, lalu vein)
        let mut rows: Vec<usize> = (0..l.len()).filter(|&i| !l[i].usulan).collect();
        rows.sort_by_key(|&i| l[i].kat_ef() != "geologi");
        let u = l.iter().filter(|b| b.usulan).count();
        ui.add_space(4.0);
        ui.label(RichText::new(format!("{} struktur terdaftar{}", rows.len(), if u > 0 { format!(" · {u} usulan menunggu di Analisis → Interpretasi struktur") } else { String::new() })).small().color(Color32::GRAY));
        if rows.is_empty() {
            ui.label(RichText::new("Belum ada struktur terdaftar.").small().color(Color32::GRAY));
        }
        for i in rows {
            let b0 = &l[i];
            let mut b = b0.clone();
            let mut kat = b.kat_ef().to_string();
            ui.horizontal(|ui| {
                let mut on = b.on;
                if ui.checkbox(&mut on, "").changed() {
                    aksi.push(AksiB::On(i, on));
                }
                let mut c = Color32::from_rgb(b.col[0], b.col[1], b.col[2]);
                ui.spacing_mut().interact_size.x = 26.0;
                if ui.color_edit_button_srgba(&mut c).changed() {
                    b.col = [c.r(), c.g(), c.b()];
                }
                egui::ComboBox::from_id_salt(("strk", b.id)).width(66.0).selected_text(if kat == "vein" { "Vein" } else { "Geologi" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut kat, "geologi".to_string(), "Geologi");
                    ui.selectable_value(&mut kat, "vein".to_string(), "Vein");
                });
                ui.add(egui::TextEdit::singleline(&mut b.nm).desired_width(150.0));
                if b.warn {
                    ui.label(RichText::new("⚠").color(crate::tema::jelas(Color32::from_rgb(0xe6, 0x51, 0x00)))).on_hover_text("Bukti otomatis tidak muncul lagi pada data terbaru");
                }
                if ui.add(egui::Button::new(RichText::new("✕").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).small()).clicked() {
                    aksi.push(AksiB::Hapus(i));
                }
            });
            let f1 = |x: f64| oreworks::komposit::to_fixed_s(x, 1);
            ui.horizontal_wrapped(|ui| {
                ui.add_space(22.0);
                ui.label(RichText::new(format!("{}{} · strike {}° · dip {}° ke {}{}", struktur::nama_sumber(&b.src), if b.mesh.is_some() { " · mesh" } else { "" }, f1(b.strike), f1(b.dip), struktur::dir_n((b.strike + 90.0) % 360.0), if b.ev.is_empty() { String::new() } else { format!(" · {}", b.ev) })).small().color(Color32::GRAY));
            });
            if b.mesh.is_none() {
                ui.horizontal(|ui| {
                    ui.add_space(22.0);
                    egui::CollapsingHeader::new(RichText::new("Ubah strike / dip / posisi / ukuran").small()).id_salt(("strd", b.id)).show(ui, |ui| {
                        let mut ed = false;
                        ui.horizontal(|ui| {
                            for (t, k, w) in [("Strike", 0, 56.0), ("Dip", 1, 50.0), ("L", 2, 50.0), ("H", 3, 50.0)] {
                                ui.label(t);
                                let v = [b.strike, b.dip, b.l, b.h][k];
                                let mut tx = f1(v);
                                if let Some(x) = isian_angka(ui, ui.scope_id().with(("strf", b.id, k)), &mut tx, w).filter(|x| x.is_finite()) {
                                    match k {
                                        0 => b.strike = x.rem_euclid(360.0),
                                        1 => b.dip = x.clamp(0.0, 90.0),
                                        2 => b.l = x,
                                        _ => b.h = x,
                                    }
                                    ed = true;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            for (t, k, w) in [("E", 0, 80.0), ("N", 1, 80.0), ("RL", 2, 56.0)] {
                                ui.label(t);
                                let mut tx = f1([b.e, b.n, b.z][k]);
                                if let Some(x) = isian_angka(ui, ui.scope_id().with(("strp", b.id, k)), &mut tx, w).filter(|x| x.is_finite()) {
                                    match k {
                                        0 => b.e = x,
                                        1 => b.n = x,
                                        _ => b.z = x,
                                    }
                                    ed = true;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Catatan");
                            ui.add(egui::TextEdit::singleline(&mut b.note).desired_width(220.0));
                        });
                        if ed {
                            b.j.insert("edited".into(), J::Bool(true));
                        }
                    });
                });
            }
            if kat != b0.kat_ef() {
                b.kat = Some(kat);
            }
            if b != *b0 {
                aksi.push(AksiB::Ubah(i, b));
            }
        }
    }

    pub(crate) fn st_aksi_bidang(&mut self, aksi: Vec<AksiB>) {
        for a in aksi {
            match a {
                AksiB::Gambar => {
                    self.st.gambar = !self.st.gambar;
                    self.st.g_awal = None;
                    self.st.g_hint.clear();
                    if self.st.gambar {
                        self.st.ambil = false;
                        self.pl_alat(None);
                    }
                }
                AksiB::Impor => self.st_impor_bidang(),
                AksiB::BukaSi => {
                    self.an.buka = true;
                    self.an.tab = crate::ui_analisis::Tab::Si;
                }
                AksiB::Ekspor(k) => self.st_ekspor_bidang(k),
                AksiB::Jejak(id) => self.st_jejak(Some(id)),
                AksiB::JejakSemua => self.st_jejak(None),
                AksiB::On(i, on) => {
                    self.on.insert(Kunci::Struktur(i), on);
                    self.kotor = true;
                }
                AksiB::Ubah(i, b) => {
                    let mut l = self.str_list_on();
                    if i < l.len() {
                        let on = l[i].on;
                        l[i] = Struktur { on, ..b };
                        if let Some(p) = self.proj.as_mut() {
                            std::sync::Arc::make_mut(p).lap.struktur[i] = l[i].clone();
                        }
                        self.kotor = true;
                    }
                }
                AksiB::Hapus(i) => {
                    let mut l = self.str_list_on();
                    let Some(b) = l.get(i) else { continue };
                    let ya = std::env::var_os("OW_UJI_EKSPOR").is_some() || rfd::MessageDialog::new().set_title("Struktur").set_description(format!("Hapus struktur \"{}\"?", b.nm)).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
                    if ya {
                        if b.src.starts_with("usul") {
                            if let Some(k) = b.j.get("key").map(oreworks::plan::teks) {
                                self.st.tolak.push(k);
                            }
                        }
                        self.bt_catat(vec![(i, oreworks::batal::Isi::Str(l[i].clone()))]);
                        l.remove(i);
                        self.str_ganti(l);
                    }
                }
            }
        }
    }
}
