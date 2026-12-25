//! Import block model: .mdl Surpac atau CSV. Kepala file dibaca dulu, pengguna memilih, lalu blok dibaca di latar.
use crate::bahasa::tr;
use crate::{App, tema};
use bm_core::bmcsv::{self, IsianRotasi, Tabel};
use bm_core::mdl::{BATAL, KepalaMdl};
use bm_core::sumber::{self, Saring};
use bm_core::{js, proyek};
use eframe::egui;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;

/// filter pit / topografi menyala sendiri di atas ukuran ini (HTML: 1,5 GB)
const BESAR: u64 = 1_500_000_000;

pub struct Impor {
    pub berkas: PathBuf,
    pub isi: Isi,
    pub nama: String,
    /// nama project baru bila belum ada project yang terbuka
    pub proyek: Option<String>,
    /// folder kosong yang menunggu project ini
    pub folder: Option<PathBuf>,
    pub pesan: String,
    pub jalan: bool,
}
pub enum Isi {
    Mdl { k: Arc<KepalaMdl>, lo: String, hi: String, pit: bool, topo: bool, pakai: Vec<bool> },
    Csv { t: Arc<Tabel>, a: bmcsv::Atur, rot: Rot, uk: Tebakan },
}
#[derive(Default)]
pub struct Rot {
    pub on: bool,
    pub b: String,
    pub lokal: bool,
    pub px: String,
    pub py: String,
}

/// Ukuran blok yang ditebak dari jarak antar blok, per kolom koordinat: (cuplikan baris seperti HTML, semua baris).
pub type Tebakan = HashMap<usize, (f64, f64)>;
fn tebak(t: &Tabel, a: &bmcsv::Atur, uk: &mut Tebakan) {
    for k in (0..3).filter(|k| a.kol[3 + k].is_none()) {
        if let Some(c) = a.kol[k] {
            uk.entry(c).or_insert_with(|| (t.jarak(c), t.jarak_penuh(c)));
        }
    }
}
/// Sumbu yang kedua tebakannya berbeda dan belum dipilih pengguna.
fn ragu(a: &bmcsv::Atur, uk: &Tebakan) -> bool {
    (0..3).any(|k| a.kol[3 + k].is_none() && a.ukuran[k].is_none() && a.kol[k].and_then(|c| uk.get(&c)).is_some_and(|u| u.0 != u.1))
}

/// Isian angka: koma atau titik desimal; kosong = `None`.
fn angka(t: &str, nama: &str) -> Result<Option<f64>, String> {
    let t = t.trim();
    if t.is_empty() {
        return Ok(None);
    }
    t.replacen(',', ".", 1).parse().ok().filter(|v: &f64| v.is_finite()).map(Some).ok_or_else(|| format!("{nama}: \"{t}\" bukan angka."))
}
fn berisi(d: &Value, k: &str) -> bool {
    d[k].as_array().is_some_and(|l| !l.is_empty())
}

impl Impor {
    fn baru(berkas: PathBuf, isi: Isi, proyek: Option<String>, folder: Option<PathBuf>) -> Impor {
        let nama = match &isi {
            Isi::Mdl { k, .. } => k.nama.clone(),
            Isi::Csv { a, .. } => a.nama.clone(),
        };
        Impor { berkas, isi, nama, proyek, folder, pesan: String::new(), jalan: false }
    }
}

impl App {
    pub fn pilih_impor(&mut self) {
        if let Some(f) = crate::ui_proyek::pilih_bm() {
            self.buka_impor(f, None);
        }
    }
    /// Baca kepala .mdl, atau seluruh CSV, lalu buka jendela pilihan import.
    pub fn buka_impor(&mut self, f: PathBuf, folder: Option<PathBuf>) {
        let nama = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.latar(format!("Membaca {nama}…"), move || {
            let r = (|| {
                if let Some(k) = sumber::kepala(&f)? {
                    return Ok(Err(k));
                }
                if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("mdl")) {
                    return Err("Bukan file block model Surpac (.mdl).".to_string());
                }
                let t = sumber::baca_csv(&f)?;
                let a = bmcsv::Atur::bawaan(&t);
                let mut uk = Tebakan::new();
                tebak(&t, &a, &mut uk);
                Ok(Ok((t, a, uk)))
            })();
            Box::new(move |a: &mut App| {
                if a.impor.is_some() {
                    return;
                }
                match r {
                    Err(e) => a.pesan("File block model tidak terbaca", format!("{}\n\n{e}", f.display())),
                    Ok(isi) => {
                        let d = a.proyek.as_ref().map(|p| p.data.clone());
                        let ada = |k: &str| d.as_ref().is_some_and(|d| berisi(d, k));
                        let isi = match isi {
                            Ok((t, c, uk)) => Isi::Csv { t: Arc::new(t), a: c, rot: Rot { b: "90".into(), ..Rot::default() }, uk },
                            Err(k) => {
                                let besar = k.ukuran > BESAR;
                                Isi::Mdl { pit: besar && ada("pitData"), topo: besar && ada("topoData"), lo: String::new(), hi: String::new(), pakai: vec![true; k.atribut.len()], k: Arc::new(k) }
                            }
                        };
                        let baru = a.proyek.is_none().then(|| folder.as_ref().unwrap_or(&f).file_stem().unwrap_or_default().to_string_lossy().into_owned());
                        a.impor = Some(Impor::baru(f, isi, baru, folder));
                    }
                }
            })
        });
    }
    /// Model project yang pemuatannya terhenti karena import dimuat lagi.
    fn coba_lagi_model(&mut self) {
        if self.v.blok.is_none() {
            self.v.dicoba = None;
        }
    }
    pub fn batal_baca(&mut self) {
        self.v.batal.store(true, Ordering::Relaxed);
    }

    /// Tombol "Import".
    pub fn jalankan_impor(&mut self) {
        let Some(i) = &mut self.impor else { return };
        i.pesan.clear();
        let nama = i.nama.trim().to_string();
        let f = i.berkas.clone();
        let data = self.proyek.as_ref().map_or_else(|| Arc::new(proyek::data_kosong("")), |p| p.data.clone());
        type Baca = Box<dyn FnOnce(sumber::Lapor) -> Result<bm_core::model::Model, String> + Send>;
        let kerja: Result<Baca, String> = (|| {
            if i.proyek.as_ref().is_some_and(|n| n.trim().is_empty()) {
                return Err("Isi nama proyek dulu.".into());
            }
            match &mut i.isi {
                Isi::Mdl { k, lo, hi, pit, topo, pakai } => {
                    let s = Saring { lo: angka(lo, "RL bawah")?, hi: angka(hi, "RL atas")?, pit: *pit, topo: *topo, atribut: k.atribut.iter().zip(pakai).filter(|x| *x.1).map(|x| x.0.nama.clone()).collect() };
                    if s.atribut.is_empty() {
                        return Err("Pilih minimal satu atribut.".into());
                    }
                    if matches!((s.lo, s.hi), (Some(a), Some(b)) if a >= b) {
                        return Err("RL bawah harus lebih kecil dari RL atas.".into());
                    }
                    let k = k.clone();
                    Ok(Box::new(move |l: sumber::Lapor| sumber::baca_mdl(&f, &k, &s, &data, l)) as Baca)
                }
                Isi::Csv { t, a, rot, uk } => {
                    tebak(t, a, uk);
                    let mut a = a.clone();
                    if a.kol[..3].contains(&None) {
                        return Err("Pilih kolom X, Y, dan Z.".into());
                    }
                    if a.atribut.is_empty() {
                        return Err("Pilih minimal satu atribut.".into());
                    }
                    if ragu(&a, uk) {
                        return Err("Pilih ukuran blok yang benar dulu: volume dan tonase bergantung padanya.".into());
                    }
                    a.nama = if nama.is_empty() { "Block model".into() } else { nama.clone() };
                    if rot.on {
                        let b = angka(&rot.b, "Bearing")?.ok_or("Isi bearing dulu.")?;
                        a.rot = Some(IsianRotasi { b, lokal: rot.lokal, px: angka(&rot.px, "Titik putar E")?, py: angka(&rot.py, "Titik putar N")? });
                    }
                    let t = t.clone();
                    Ok(Box::new(move |l: sumber::Lapor| {
                        l(format!("Menyusun {} blok…", js::ribuan(t.n)));
                        bmcsv::bangun(&t, &a)
                    }))
                }
            }
        })();
        let baca = match kerja {
            Ok(b) => b,
            Err(e) => {
                i.pesan = e;
                return;
            }
        };
        i.jalan = true;
        self.baca_blok(
            "Membaca block model…",
            move |l| {
                let mut m = baca(l)?;
                if m.n == 0 {
                    return Err("Tidak ada blok yang lolos filter.".into());
                }
                if !nama.is_empty() {
                    m.nama = nama;
                }
                let j = m.ke_json();
                Ok((m, j))
            },
            |a, r| {
                let Some(mut i) = a.impor.take().filter(|i| i.jalan) else { return };
                match r {
                    Ok((m, j, z)) => {
                        a.pakai_blok(m, j, z, i.berkas, i.proyek.map(|n| n.trim().to_string()));
                        if let Some(d) = i.folder {
                            a.buka_folder(d);
                        }
                    }
                    Err(e) => {
                        i.jalan = false;
                        i.pesan = if e == BATAL { "Dibatalkan. Block model yang lama tidak berubah.".into() } else { e };
                        a.impor = Some(i);
                        a.coba_lagi_model();
                    }
                }
            },
        );
    }

    pub fn ui_impor(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        let ada = |k: &str| self.proyek.as_ref().is_some_and(|p| berisi(&p.data, k));
        let (ada_pit, ada_topo) = (ada("pitData"), ada("topoData"));
        let Some(i) = &mut self.impor else { return };
        let (mut mulai, mut tutup, mut henti) = (false, false, false);
        let tinggi = ctx.content_rect().height();
        // Escape menutup daftar pilihan dulu, baru jendelanya
        let daftar = egui::Popup::is_any_open(ctx);
        egui::Modal::new(egui::Id::unique("impor")).show(ctx, |ui| {
            ui.set_width(600.0_f32.min(ctx.content_rect().width() - 40.0));
            ui.label(tema::tebal("Import block model").size(15.0).color(tema::pri()));
            ui.add(egui::Label::new(i.berkas.display().to_string()).truncate());
            if i.jalan {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.add(egui::Label::new(tr(self.v.memuat.as_deref().unwrap_or("Menyelesaikan…"))).wrap());
                });
                henti = ui.button(tr("Batalkan")).clicked();
                return;
            }
            ui.separator();
            egui::ScrollArea::vertical().max_height(tinggi - 210.0).show(ui, |ui| {
                if let Some(n) = &mut i.proyek {
                    let l = ui.label(tr("Nama proyek baru"));
                    ui.add(egui::TextEdit::singleline(n).char_limit(80).desired_width(f32::INFINITY)).labelled_by(l.id);
                }
                let l = ui.label(tr("Nama block model"));
                ui.add(egui::TextEdit::singleline(&mut i.nama).char_limit(80).desired_width(f32::INFINITY)).labelled_by(l.id);
                ui.add_space(6.0);
                match &mut i.isi {
                    Isi::Mdl { k, lo, hi, pit, topo, pakai } => ui_mdl(ui, k, lo, hi, [(pit, ada_pit), (topo, ada_topo)], pakai),
                    Isi::Csv { t, a, rot, uk } => ui_csv(ui, t, a, rot, uk),
                }
            });
            ui.separator();
            if !i.pesan.is_empty() {
                ui.colored_label(tema::awas(), &i.pesan);
            }
            if self.v.blok.is_some() {
                ui.colored_label(tema::redup(), tr("Block model yang sekarang diganti; data proyek yang lain dipertahankan."));
            }
            ui.horizontal(|ui| {
                mulai = ui.button(tema::tebal("Import")).clicked();
                tutup = ui.button(tr("Batal")).clicked() || (!daftar && ui.input(|i| i.key_pressed(egui::Key::Escape)));
            });
        });
        if mulai {
            self.jalankan_impor();
        } else if tutup {
            self.impor = None;
            self.coba_lagi_model();
        } else if henti {
            self.batal_baca();
        }
    }
}

fn ui_mdl(ui: &mut egui::Ui, k: &KepalaMdl, lo: &mut String, hi: &mut String, saring: [(&mut bool, bool); 2], pakai: &mut [bool]) {
    let z = [k.origin[2], k.origin[2] + k.extent[2]];
    egui::Grid::new("mdl_info").num_columns(2).show(ui, |ui| {
        let mut b = |a: &str, v: String| {
            ui.colored_label(tema::redup(), a);
            ui.label(v);
            ui.end_row();
        };
        b("Ukuran file", proyek::ukuran(k.ukuran));
        b("Titik asal", format!("E {} · N {} · Z {}", js::angka(k.origin[0]), js::angka(k.origin[1]), js::angka(k.origin[2])));
        b("Luas model", format!("{} × {} × {} m", js::angka(k.extent[0]), js::angka(k.extent[1]), js::angka(k.extent[2])));
        b("RL", format!("{} – {}", js::angka(z[0]), js::angka(z[1])));
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for (t, v, h) in [("RL bawah", lo, z[0]), ("RL atas", hi, z[1])] {
            let l = ui.label(tr(t));
            ui.add(egui::TextEdit::singleline(v).desired_width(80.0).hint_text(js::angka(h))).labelled_by(l.id);
        }
    });
    for ((v, ada), t, kurang) in saring.into_iter().zip([("Hanya di dalam desain pit", "Desain pit belum diimpor ke proyek ini."), ("Hanya di bawah topografi asbuilt", "Topografi belum diimpor ke proyek ini.")]).map(|(a, b)| (a, b.0, b.1)) {
        ui.add_enabled(ada, egui::Checkbox::new(v, tr(t))).on_disabled_hover_text(kurang);
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(tema::judul_seksi(&format!("Atribut ({} dari {})", pakai.iter().filter(|p| **p).count(), pakai.len())));
        for (t, on) in [("Semua", true), ("Kosongkan", false)] {
            if ui.small_button(tr(t)).clicked() {
                pakai.fill(on);
            }
        }
    });
    for (a, p) in k.atribut.iter().zip(pakai) {
        let j = if a.kalkulasi { "kalkulasi" } else if a.tipe == 3 { "teks" } else { "angka" };
        let r = ui.checkbox(p, format!("{} ({j})", a.nama));
        let h = [a.deskripsi.as_str(), a.ekspresi.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
        if !h.is_empty() {
            r.on_hover_text(tr(h));
        }
    }
}

fn ui_csv(ui: &mut egui::Ui, t: &Tabel, a: &mut bmcsv::Atur, rot: &mut Rot, uk: &mut Tebakan) {
    ui.colored_label(tema::redup(), tr(format!("{} baris · {} kolom · {}", js::ribuan(t.n), t.judul.len(), proyek::ukuran(t.ukuran))));
    let judul = |c: usize| if t.judul[c].is_empty() { format!("Kolom {}", c + 1) } else { t.judul[c].clone() };
    egui::Grid::new("csv_kolom").num_columns(4).show(ui, |ui| {
        for k in 0..6 {
            ui.label(tr(["X / Easting", "Y / Northing", "Z / RL", "Ukuran X", "Ukuran Y", "Ukuran Z"][k]));
            let kosong = if k < 3 { "(pilih kolom)" } else { "dari jarak antar blok" };
            let pil = a.kol[k].map_or(kosong.to_string(), judul);
            egui::ComboBox::from_id_salt(("csv_kol", k)).selected_text(pil).width(170.0).show_ui(ui, |ui| {
                let lama = a.kol[k];
                ui.selectable_value(&mut a.kol[k], None, tr(kosong));
                for c in (0..t.judul.len()).filter(|c| t.info[*c].angka) {
                    if ui.selectable_value(&mut a.kol[k], Some(c), judul(c)).clicked() {
                        a.atribut.retain(|x| *x != c);
                    }
                }
                if a.kol[k] != lama {
                    a.ukuran[k % 3] = None;
                }
            });
            if k % 2 == 1 {
                ui.end_row();
            }
        }
    });
    if a.kol[..3].iter().all(|k| k.is_some()) && a.kol[3..].contains(&None) {
        tebak(t, a, uk);
        let bimbang = ragu(a, uk);
        let u: [(f64, f64); 3] = std::array::from_fn(|k| if a.kol[3 + k].is_some() { (0.0, 0.0) } else { uk[&a.kol[k].unwrap()] });
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Ukuran blok (dari jarak antar blok)"));
            for k in (0..3).filter(|k| a.kol[3 + k].is_none()) {
                ui.label(["X", "Y", "Z"][k]);
                let mut v = a.ukuran[k].unwrap_or(u[k].1);
                if crate::ui_blok::angka(ui, &mut v, 0.1, 0.001..=100000.0) {
                    a.ukuran[k] = Some(v);
                }
            }
        });
        if bimbang {
            let tulis = |f: fn(&(f64, f64)) -> f64| (0..3).map(|k| if a.kol[3 + k].is_some() { "kolom".into() } else { js::angka(f(&u[k])) }).collect::<Vec<_>>().join(" × ");
            let (penuh, cuplik) = (tulis(|x| x.1), tulis(|x| x.0));
            ui.colored_label(tema::awas(), tr("⚠ Ukuran blok perlu dipastikan. Tebakan GC-Ex Block Model versi HTML berbeda dari jarak antar blok di semua baris; volume dan tonase bergantung padanya."));
            for (t, semua) in [(format!("{penuh} m (dari semua baris)"), true), (format!("{cuplik} m (sama dengan versi HTML)"), false)] {
                if ui.button(tr(t)).clicked() {
                    for k in (0..3).filter(|k| a.kol[3 + k].is_none()) {
                        a.ukuran[k] = Some(if semua { u[k].1 } else { u[k].0 });
                    }
                }
            }
        }
    }
    ui.horizontal(|ui| {
        ui.label(tr("Koordinat file ="));
        ui.radio_value(&mut a.sudut_minimum, false, tr("titik pusat blok"));
        ui.radio_value(&mut a.sudut_minimum, true, tr("sudut minimum blok"));
    });
    ui.checkbox(&mut rot.on, tr("Block model terotasi"));
    if rot.on {
        ui.indent("rot", |ui| {
            ui.horizontal(|ui| {
                let l = ui.label(tr("Bearing sumbu X (°)"));
                ui.add(egui::TextEdit::singleline(&mut rot.b).desired_width(60.0)).labelled_by(l.id).on_hover_text(tr("90 = sumbu X blok ke timur (tidak terotasi)"));
            });
            ui.radio_value(&mut rot.lokal, false, tr("Koordinat di file sudah koordinat lapangan"));
            ui.radio_value(&mut rot.lokal, true, tr("Koordinat di file belum diputar"));
            if rot.lokal {
                ui.horizontal(|ui| {
                    for (t, v) in [("Titik putar E", &mut rot.px), ("N", &mut rot.py)] {
                        let l = ui.label(tr(t));
                        ui.add(egui::TextEdit::singleline(v).desired_width(90.0).hint_text(tr("otomatis"))).labelled_by(l.id);
                    }
                });
            }
        });
    }
    ui.add_space(6.0);
    ui.label(tema::judul_seksi("Atribut"));
    for c in (0..t.judul.len()).filter(|c| !a.kol.contains(&Some(*c))) {
        let mut on = a.atribut.contains(&c);
        if ui.checkbox(&mut on, tr(format!("{} ({})", judul(c), if t.info[c].angka { "angka" } else { "teks" }))).changed() {
            if on {
                a.atribut.push(c);
                a.atribut.sort();
            } else {
                a.atribut.retain(|x| *x != c);
            }
        }
    }
}
