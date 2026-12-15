//! Simpan / Simpan sebagai project `.owproj`, penanda perubahan belum disimpan, dan
//! konfirmasi sebelum project ditutup (buka project lain, muat ulang, keluar).
//!
//! Yang ikut tersimpan: centang tampil objek (permukaan, wireframe, dataset, ortofoto,
//! struktur, pemetaan, titik pick-up, tabel GIS), kampanye aktif, dan daftar penampang.
//! Isi lain berkas tidak diubah (lihat `oreworks::simpan`).

use crate::{App, Kunci};
use eframe::egui;
use oreworks::penampang::Sayatan;
use oreworks::simpan::{simpan_owproj, Tambal};
use std::collections::HashMap;
use std::path::PathBuf;

/// Keadaan seperti di berkas terakhir dibuka / disimpan.
#[derive(Default)]
pub struct Tersimpan {
    pub on: HashMap<Kunci, bool>,
    pub kp_on: Vec<bool>,
    pub pn: Vec<Sayatan>,
}

/// Aksi yang menunggu jawaban "simpan perubahan?".
#[derive(Clone)]
pub enum Tunda {
    DialogBuka,
    Buka(PathBuf),
    MuatUlang,
    Keluar,
}

impl App {
    pub(crate) fn catat_tersimpan(&mut self) {
        self.tersimpan = Tersimpan { on: self.on.clone(), kp_on: self.kp_on.clone(), pn: self.pn.simpanan.clone() };
    }

    /// Perubahan dibanding berkas, sebagai tambalan bagian `.owproj`.
    pub(crate) fn tambalan(&self) -> Vec<Tambal> {
        let Some(p) = &self.proj else { return Vec::new() };
        let mut t = Vec::new();
        let mut k: Vec<_> = self.on.iter().filter(|(k, v)| self.tersimpan.on.get(k) != Some(v)).map(|(k, v)| (*k, *v)).collect();
        k.sort_by_key(|(k, _)| format!("{k:?}"));
        for (k, nilai) in k {
            let (bagian, jalur, i): (&'static str, &'static [&'static str], usize) = match k {
                Kunci::Permukaan(i) => ("permukaan", &[], i),
                Kunci::Wireframe(i) => ("wireframe", &[], i),
                Kunci::Dataset(i) => ("dataset", &[], i),
                Kunci::Orto(i) => ("orto", &[], p.lap.orto[i].asal),
                Kunci::Struktur(i) => ("struktur", &["list"], i),
                Kunci::Fitur(i) => ("pemetaan", &["F"], i),
                Kunci::Titik(i) => ("pemetaan", &["pf"], i),
                Kunci::Gis(i) => ("gis", &["t"], i),
            };
            t.push(Tambal::On { bagian, jalur, i, nilai });
        }
        for (i, v) in self.kp_on.iter().enumerate() {
            if self.tersimpan.kp_on.get(i) != Some(v) {
                t.push(Tambal::On { bagian: "kampanye", jalur: &["list"], i, nilai: *v });
            }
        }
        if self.pn.simpanan != self.tersimpan.pn {
            t.push(Tambal::Penampang(self.pn.simpanan.clone()));
        }
        t
    }

    pub(crate) fn belum_disimpan(&self) -> bool {
        self.proj.is_some() && !self.tambalan().is_empty()
    }

    /// Simpan ke `tujuan` (None = berkas yang sedang dibuka). `true` bila berhasil.
    pub(crate) fn simpan(&mut self, tujuan: Option<PathBuf>) -> bool {
        let Some(asal) = self.path.clone() else { return false };
        let tujuan = tujuan.unwrap_or_else(|| asal.clone());
        let t = self.tambalan();
        match simpan_owproj(&asal, &tujuan, &t) {
            Ok(n) => {
                self.pesan = format!(
                    "Tersimpan: {} · {}",
                    tujuan.file_name().map(|s| s.to_string_lossy()).unwrap_or_default(),
                    if n == 0 { "tanpa perubahan".to_string() } else { format!("{n} perubahan") }
                );
                self.path = Some(tujuan);
                self.catat_tersimpan();
                true
            }
            Err(e) => {
                self.pesan = format!("Gagal menyimpan: {e:#}");
                rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Gagal menyimpan project").set_description(format!("{e:#}")).show();
                false
            }
        }
    }

    pub(crate) fn dialog_simpan_sebagai(&mut self) -> bool {
        let Some(asal) = self.path.clone() else { return false };
        let nama = asal.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "project.owproj".into());
        let mut d = rfd::FileDialog::new().set_title("Simpan project sebagai").add_filter("Project Ore Works", &["owproj"]).set_file_name(nama);
        if let Some(dir) = asal.parent() {
            d = d.set_directory(dir);
        }
        match d.save_file() {
            Some(mut p) => {
                if p.extension().is_none() {
                    p.set_extension("owproj");
                }
                self.simpan(Some(p))
            }
            None => false,
        }
    }

    /// Jalankan aksi, atau tanyakan dulu bila ada perubahan belum disimpan.
    pub(crate) fn minta(&mut self, a: Tunda, ctx: &egui::Context) {
        if self.belum_disimpan() {
            self.tanya = Some(a);
        } else {
            self.jalankan(a, ctx);
        }
    }

    fn jalankan(&mut self, a: Tunda, ctx: &egui::Context) {
        match a {
            Tunda::DialogBuka => {
                if let Some(p) = rfd::FileDialog::new().set_title("Buka project Ore Works").add_filter("Project Ore Works", &["owproj"]).pick_file() {
                    self.buka(p, ctx);
                }
            }
            Tunda::Buka(p) => self.buka(p, ctx),
            Tunda::MuatUlang => {
                if let Some(p) = self.path.clone() {
                    self.buka(p, ctx);
                }
            }
            Tunda::Keluar => {
                self.boleh_tutup = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    /// Pintasan Ctrl+S / Ctrl+Shift+S, cegat tombol tutup jendela, dialog konfirmasi.
    pub(crate) fn kendali_simpan(&mut self, ctx: &egui::Context) {
        if self.proj.is_some() {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::S)) {
                self.dialog_simpan_sebagai();
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
                self.simpan(None);
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.boleh_tutup && self.belum_disimpan() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.tanya = Some(Tunda::Keluar);
        }
        let Some(a) = self.tanya.clone() else { return };
        let n = self.tambalan().len();
        let mut jawab = None;
        egui::Modal::new(egui::Id::unique("tanya_simpan")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading("Simpan perubahan?");
            ui.add_space(4.0);
            ui.label(format!(
                "Project \"{}\" punya {n} perubahan yang belum disimpan (tampilan objek, kampanye, penampang).",
                self.proj.as_ref().map(|p| p.nama.as_str()).unwrap_or("")
            ));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Simpan").clicked() {
                    jawab = Some(1);
                }
                if ui.button("Jangan simpan").clicked() {
                    jawab = Some(2);
                }
                if ui.button("Batal").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    jawab = Some(0);
                }
            });
        });
        match jawab {
            Some(0) => self.tanya = None,
            Some(1) => {
                self.tanya = None;
                if self.simpan(None) {
                    self.jalankan(a, ctx);
                }
            }
            Some(2) => {
                self.tanya = None;
                self.jalankan(a, ctx);
            }
            _ => {}
        }
    }
}
