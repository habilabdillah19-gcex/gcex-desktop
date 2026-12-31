//! Dialog **Data bor → Impor collar / survey / assay…** (panel impor dataset HTML):
//! empat slot CSV, kolom Au, nama, mode, jenis lubang → `oreworks::bor::ds_build` di latar.

use crate::{tema, App, Kunci, Pesan, Pilihan};
use eframe::egui;
use oreworks::bor::{csv_read, Csv, ds_build_opsi, nama_bawaan, rapikan, Berkas, FmKonteks, KpKonteks, Lama, Titik};
use oreworks::lapangan::Pemetaan;
use oreworks::lapangan::{hx, Kampanye};
use oreworks::format::V;
use oreworks::model::dataset_dari;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use oreworks::validasi as vg;

pub(crate) const SLOT: [(&str, &str); 4] = [("collar", "Collar"), ("survey", "Survey"), ("assay", "Assay"), ("geo", "Geologi")];
const MODE: [(&str, &str); 2] = [("upsert", "Upsert: Hole_ID sama diganti"), ("append", "Append: hanya Hole_ID baru")];
const JENIS: [(&str, &str); 3] = [
    ("auto", "Otomatis (kolom Hole_Purpose / Type; hampir datar = channel; awalan PDH/MDH/DDH = eksplorasi)"),
    ("GC", "GC"),
    ("EKS", "Eksplorasi"),
];
const DESURVEY: [&str; 2] = ["Minimum curvature", "Tangent (cara lama)"];
const DL: [&str; 2] = ["Nilai batas deteksi (DL)", "Separuh batas deteksi (½ DL)"];

pub struct Slot {
    pub(crate) name: String,
    pub(crate) n: usize,
    pub(crate) hd0: Vec<String>,
    pub(crate) au: Option<usize>,
    pub(crate) err: String,
    /// tabel terurai & kategori kolom (`vgGuess`), jumlah galat / peringatan validasi
    pub(crate) tb: Csv,
    pub(crate) map: Vec<String>,
    pub(crate) vs: (usize, usize),
}

/// Dialog "Kategori kolom" (`mapOpen`): slot, kategori sementara, menunggu konfirmasi simpan meski ada galat
pub struct DialogKolom {
    pub(crate) slot: usize,
    pub(crate) m: Vec<String>,
    pub(crate) konfirmasi: bool,
    /// tabel mentah dataset di editor tabel (bukan slot impor)
    pub(crate) ds: bool,
}

#[derive(Default)]
pub struct DialogBor {
    pub buka: bool,
    pub(crate) slot: [Option<Slot>; 4],
    pub(crate) nama: String,
    mode: usize,
    jenis: usize,
    /// nilai di bawah batas deteksi: 0 = nilai DL, 1 = ½ DL
    dl: usize,
    /// desurvey: 0 = minimum curvature, 1 = tangent
    ds: usize,
    /// kampanye pilihan (None = Otomatis: kolom Campaign → awalan Hole ID → jenis lubang)
    kp: Option<String>,
    pub(crate) proses: bool,
    hasil: Vec<(bool, String)>,
    /// lubang impor terakhir yang tidak dikenali kampanyenya (`KP.akhir`): (indeks dataset, Hole_ID)
    pub(crate) kp_tak: Vec<(usize, String)>,
    pub(crate) kolom: Option<DialogKolom>,
}

impl DialogBor {
    /// galat proses terakhir (baris merah di jendela impor)
    pub(crate) fn galat(&self) -> Option<String> {
        self.hasil.iter().find(|h| !h.0).map(|h| h.1.clone())
    }
    /// project baru: berkas & hasil impor sebelumnya dilepas
    pub(crate) fn lepas(&mut self) {
        self.slot = Default::default();
        self.hasil.clear();
    }
}

/// Hasil dari utas latar.
pub struct HasilBor {
    pub d: serde_json::Value,
    pub o: Titik,
    pub kosong: bool,
}

/// Uji GUI otomatis: `OW_UJI_BOR="collar=a.csv;survey=b.csv;..."` mengisi slot tanpa dialog berkas.
fn slot_uji() -> Vec<(usize, PathBuf)> {
    std::env::var("OW_UJI_BOR")
        .ok()
        .map(|v| {
            v.split(';')
                .filter_map(|q| q.split_once('='))
                .filter_map(|(k, p)| SLOT.iter().position(|s| s.0 == k).map(|i| (i, PathBuf::from(p))))
                .collect()
        })
        .unwrap_or_default()
}

impl App {
    pub(crate) fn buka_impor_bor(&mut self) {
        if self.proj.is_none() {
            self.project_baru();
        }
        self.bor.buka = true;
        for (i, p) in slot_uji() {
            self.isi_slot(i, &p);
        }
    }

    fn isi_slot(&mut self, i: usize, path: &std::path::Path) {
        let txt = match std::fs::read(path) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => {
                self.bor.hasil = vec![(false, format!("{}: {e}", path.display()))];
                return;
            }
        };
        let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        self.isi_slot_teks(i, name, &txt);
    }

    /// slot impor dari teks (berkas sudah dibaca; dipakai juga oleh demo terpandu)
    pub(crate) fn isi_slot_teks(&mut self, i: usize, name: String, txt: &str) {
        let c = csv_read(txt);
        // `vgSlotLoaded`: kategori kolom ditebak (templat pengguna dulu), pesan galat = kolom wajib belum dipetakan
        let k = SLOT[i].0;
        let map = vg::vg_guess(k, &c, &vg::templat(k));
        let err = vg::vg_err(k, &map);
        let au = map.iter().position(|r| r == "au");
        self.bor.slot[i] = Some(Slot { name, n: c.rows.len(), hd0: c.hd0.clone(), au, err, tb: c, map, vs: (0, 0) });
        self.cek_slot_bor();
    }

    /// `activeHoles()`: lubang dataset yang tampil (kecuali dataset `kecuali`); mode append tidak
    /// menimpa Hole_ID yang sudah ada
    pub(crate) fn lubang_lama(&self, kecuali: Option<usize>) -> HashMap<String, Lama> {
        let mut prev: HashMap<String, Lama> = HashMap::new();
        let Some(p) = self.proj.as_deref() else { return prev };
        for (i, d) in p.dataset.iter().enumerate() {
            if Some(i) == kecuali || !self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(d.on) {
                continue;
            }
            let mode_append = d.baru.as_ref().and_then(|b| b.get("mode").and_then(|m| m.as_str()).map(|m| m == "append")).unwrap_or(false);
            for h in &d.lubang {
                if mode_append && prev.contains_key(&h.id) {
                    continue;
                }
                let o = p.origin;
                prev.insert(
                    h.id.clone(),
                    Lama {
                        pts: h.p.iter().map(|q| [q[0] + o[0], q[1] + o[1], q[2] + o[2]]).collect(),
                        au: h.au.iter().map(|&x| x.is_finite().then_some(x)).collect(),
                        src: h.src.clone(),
                        kp: h.kp.clone(),
                    },
                );
            }
        }
        prev
    }

    /// Hole_ID dataset yang tampil (pembanding validasi "Hole_ID sudah ada")
    pub(crate) fn id_aktif(&self) -> std::collections::HashSet<String> {
        match &self.proj {
            Some(p) => p.dataset.iter().enumerate().filter(|(i, d)| self.on.get(&Kunci::Dataset(*i)).copied().unwrap_or(d.on)).flat_map(|(_, d)| d.lubang.iter().map(|h| h.id.clone())).collect(),
            None => Default::default(),
        }
    }

    /// `slotCheck`: validasi semua slot bersama (Hole_ID antar-tabel, kedalaman collar)
    pub(crate) fn cek_slot_bor(&mut self) {
        let prev = self.id_aktif();
        let t: HashMap<&str, vg::TabelPeta> = (0..4).filter_map(|i| self.bor.slot[i].as_ref().map(|s| (SLOT[i].0, vg::TabelPeta { tb: &s.tb, map: &s.map }))).collect();
        let r = vg::vg_check(&t, &prev);
        let vs: Vec<Option<(usize, usize)>> = (0..4).map(|i| r.get(SLOT[i].0).map(|o| o.jumlah())).collect();
        for (i, v) in vs.into_iter().enumerate() {
            if let (Some(s), Some(v)) = (self.bor.slot[i].as_mut(), v) {
                s.vs = v;
            }
        }
    }

    pub(crate) fn jendela_bor(&mut self, ctx: &egui::Context) {
        if !self.bor.buka {
            return;
        }
        let mut buka = true;
        let mut pilih: Option<usize> = None;
        let mut proses = false;
        let mut kolom: Option<usize> = None;
        let mut pindah_tak = false;
        let mut periksa: Option<Option<usize>> = None;
        let mut lepas = false;
        let mut au_ubah = false;
        egui::Window::new("Impor data bor (CSV)").open(&mut buka).resizable(false).default_width(520.0).show(ctx, |ui| {
            ui.visuals_mut().override_text_color = Some(tema::teks());
            ui.label(egui::RichText::new("Collar wajib untuk lubang baru; survey, assay & geologi opsional. Pemisah , ; atau tab dikenali otomatis.").small().color(tema::redup()));
            ui.add_space(4.0);
            egui::Grid::new("slot_bor").num_columns(3).min_col_width(60.0).spacing([8.0, 6.0]).show(ui, |ui| {
                for (i, (_, label)) in SLOT.iter().enumerate() {
                    ui.label(*label);
                    match &self.bor.slot[i] {
                        Some(s) => {
                            ui.vertical(|ui| {
                                ui.add(egui::Label::new(egui::RichText::new(format!("{} · {} baris", s.name, oreworks::fmt_ribu(s.n))).strong()).extend());
                                if !s.err.is_empty() {
                                    ui.label(egui::RichText::new(&s.err).color(egui::Color32::from_rgb(0xc6, 0x28, 0x28)));
                                }
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    if ui.link("Kolom").on_hover_text("Atur kategori tiap kolom").clicked() {
                                        kolom = Some(i);
                                    }
                                    ui.label("·");
                                    if ui.link("Periksa").on_hover_text("Buka tabel, sel bermasalah disorot").clicked() {
                                        periksa = Some(Some(i));
                                    }
                                    if s.err.is_empty() {
                                        ui.label("·");
                                        let (e, w) = s.vs;
                                        if e == 0 && w == 0 {
                                            ui.label(egui::RichText::new("✓ tanpa masalah").color(egui::Color32::from_rgb(0x2e, 0x7d, 0x32)));
                                        } else {
                                            if e > 0 {
                                                ui.label(egui::RichText::new(format!("{} galat", oreworks::fmt_ribu(e))).color(egui::Color32::from_rgb(0xc6, 0x28, 0x28)));
                                            }
                                            if e > 0 && w > 0 {
                                                ui.label("·");
                                            }
                                            if w > 0 {
                                                ui.label(egui::RichText::new(format!("{} peringatan", oreworks::fmt_ribu(w))).color(egui::Color32::from_rgb(0xb2, 0x6a, 0x00)));
                                            }
                                        }
                                    }
                                });
                            });
                        }
                        None => {
                            ui.label(egui::RichText::new("belum dipilih").color(tema::redup()));
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Pilih…").clicked() {
                            pilih = Some(i);
                        }
                        if self.bor.slot[i].is_some() && ui.small_button("×").on_hover_text("Lepas berkas").clicked() {
                            self.bor.slot[i] = None;
                            lepas = true;
                        }
                    });
                    ui.end_row();
                }
            });
            if let Some(a) = self.bor.slot[2].as_mut().filter(|s| s.err.is_empty()) {
                ui.horizontal(|ui| {
                    ui.label("Kolom Au");
                    let cur = a.au.and_then(|i| a.hd0.get(i).cloned()).unwrap_or_default();
                    egui::ComboBox::from_id_salt("bor_au").selected_text(cur).show_ui(ui, |ui| {
                        for (i, h) in a.hd0.iter().enumerate() {
                            if ui.selectable_value(&mut a.au, Some(i), h).changed() {
                                au_ubah = true;
                            }
                        }
                    });
                    // kolom Au dipilih manual → kategori kolom ikut (Au lama jadi unsur lain)
                    if au_ubah {
                        if let Some(i) = a.au {
                            for (j, r) in a.map.iter_mut().enumerate() {
                                if r == "au" && j != i {
                                    *r = "el".into();
                                }
                            }
                            if let Some(r) = a.map.get_mut(i) {
                                *r = "au".into();
                            }
                            a.err = vg::vg_err("assay", &a.map);
                        }
                    }
                });
            }
            ui.separator();
            egui::Grid::new("opsi_bor").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label("Nama");
                ui.add(egui::TextEdit::singleline(&mut self.bor.nama).hint_text("opsional").desired_width(300.0));
                ui.end_row();
                ui.label("Mode");
                egui::ComboBox::from_id_salt("bor_mode").width(300.0).selected_text(MODE[self.bor.mode].1).show_ui(ui, |ui| {
                    for (i, m) in MODE.iter().enumerate() {
                        ui.selectable_value(&mut self.bor.mode, i, m.1);
                    }
                });
                ui.end_row();
                ui.label("Jenis lubang");
                egui::ComboBox::from_id_salt("bor_jenis").width(300.0).selected_text(JENIS[self.bor.jenis].1).show_ui(ui, |ui| {
                    for (i, m) in JENIS.iter().enumerate() {
                        ui.selectable_value(&mut self.bor.jenis, i, m.1);
                    }
                });
                ui.end_row();
                ui.label("Desurvey");
                egui::ComboBox::from_id_salt("bor_ds").width(300.0).selected_text(DESURVEY[self.bor.ds]).show_ui(ui, |ui| {
                    for (i, m) in DESURVEY.iter().enumerate() {
                        ui.selectable_value(&mut self.bor.ds, i, *m);
                    }
                });
                ui.end_row();
                ui.label("Di bawah deteksi");
                egui::ComboBox::from_id_salt("bor_dl").width(300.0).selected_text(DL[self.bor.dl]).show_ui(ui, |ui| {
                    for (i, m) in DL.iter().enumerate() {
                        ui.selectable_value(&mut self.bor.dl, i, *m);
                    }
                });
                ui.end_row();
                ui.label("Kampanye");
                let daftar: Vec<(String, String)> =
                    self.proj.as_ref().map(|p| p.lap.kampanye.list.iter().filter(|c| !c.turunan()).map(|c| (c.id.clone(), c.nm.clone())).collect()).unwrap_or_default();
                let nm = self.bor.kp.as_ref().and_then(|k| daftar.iter().find(|d| &d.0 == k)).map(|d| d.1.clone()).unwrap_or_else(|| "Otomatis".into());
                egui::ComboBox::from_id_salt("bor_kp").width(300.0).selected_text(nm).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.bor.kp, None, "Otomatis");
                    for (id, nm) in &daftar {
                        ui.selectable_value(&mut self.bor.kp, Some(id.clone()), nm);
                    }
                })
                .response
                .on_hover_text("Otomatis: kolom Campaign di collar → aturan awalan Hole ID → jenis lubang");
                ui.end_row();
            });
            ui.label(egui::RichText::new("Channel / trench (lubang hampir datar atau Hole_Purpose = CH) masuk ke Pemetaan sebagai Channel sampling.").small().color(tema::redup()));
            ui.horizontal(|ui| {
                let ada = self.bor.slot.iter().any(|s| s.is_some());
                if ui.add_enabled(ada && !self.bor.proses, egui::Button::new("Proses dataset")).clicked() {
                    proses = true;
                }
                if ui.button("Kosongkan pilihan").clicked() {
                    self.bor.slot = Default::default();
                    self.bor.hasil.clear();
                }
                let b = ui.add_enabled(ada, egui::Button::new("Validasi & edit tabel"));
                let b = if ada { b.on_hover_text("Periksa tabel yang dipilih: sel bermasalah disorot, bisa diedit lalu diekspor") } else { b.on_disabled_hover_text("Pilih file Collar / Survey / Assay / Geologi dulu") };
                if b.clicked() {
                    periksa = Some(None);
                }
                if self.bor.proses {
                    ui.spinner();
                }
            });
            for (ok, t) in &self.bor.hasil {
                let c = if *ok { tema::teks() } else { egui::Color32::from_rgb(0xc6, 0x28, 0x28) };
                ui.label(egui::RichText::new(t).color(c));
            }
            if !self.bor.kp_tak.is_empty() && ui.button(format!("Pindahkan {} lubang tak dikenali ke…", oreworks::fmt_ribu(self.bor.kp_tak.len()))).clicked() {
                pindah_tak = true;
            }
        });
        if !buka {
            self.bor.buka = false;
        }
        if lepas || au_ubah {
            self.cek_slot_bor();
        }
        if pindah_tak {
            self.buka_pindah(self.bor.kp_tak.clone(), String::new());
        }
        if let Some(i) = kolom {
            if let Some(s) = &self.bor.slot[i] {
                self.bor.kolom = Some(DialogKolom { slot: i, m: s.map.clone(), konfirmasi: false, ds: false });
            }
        }
        if let Some(k) = periksa {
            self.buka_tabel_bor(crate::ui_tabel_bor::Sumber::Slot, k);
        }
        if let Some(i) = pilih {
            self.pilih_slot(i);
        }
        if proses {
            self.proses_bor(ctx);
        }
    }

    /// dialog berkas CSV untuk satu slot (jendela impor & layar mulai)
    pub(crate) fn pilih_slot(&mut self, i: usize) {
        if let Some(p) = slot_uji().into_iter().find(|q| q.0 == i).map(|q| q.1).or_else(crate::ui_kursor::berkas_demo).or_else(|| rfd::FileDialog::new().set_title(format!("Pilih CSV {}", SLOT[i].1)).add_filter("CSV / teks", &["csv", "txt", "tsv"]).pick_file()) {
            self.isi_slot(i, &p);
        }
    }

    pub(crate) fn proses_bor(&mut self, ctx: &egui::Context) {
        let Some(p) = self.proj.clone() else { return };
        let ks: Vec<usize> = (0..4).filter(|&i| self.bor.slot[i].is_some()).collect();
        let bad: Vec<&str> = ks.iter().filter(|&&i| !self.bor.slot[i].as_ref().unwrap().err.is_empty()).map(|&i| SLOT[i].0).collect();
        if !bad.is_empty() {
            self.bor.hasil = vec![(false, format!("Perbaiki dulu: {}", bad.join(", ")))];
            return;
        }
        let files: Vec<Berkas> = ks
            .iter()
            .map(|&i| {
                let s = self.bor.slot[i].as_ref().unwrap();
                // `vgFile`: header dipetakan ke nama kanonik
                let k = SLOT[i].0;
                let au = s.map.iter().position(|r| r == "au").or(s.au);
                Berkas { name: s.name.clone(), txt: String::new(), kind: k.into(), au, tb: Some(vg::vg_mapped(k, &s.tb, &s.map)) }
            })
            .collect();
        let nm = match self.bor.nama.trim() {
            "" => nama_bawaan(&files[ks.iter().position(|&i| i == 0).or_else(|| ks.iter().position(|&i| i == 2)).unwrap_or(0)].name, p.dataset.len()),
            s => s.to_string(),
        };
        let prev = self.lubang_lama(None);
        let kosong = p.permukaan.is_empty() && p.dataset.is_empty() && p.origin == [0.0; 3];
        let origin = (!kosong).then_some(p.origin);
        let (mode, jenis) = (MODE[self.bor.mode].0, JENIS[self.bor.jenis].0);
        let opsi = oreworks::bor::OpsiBor { separuh: self.bor.dl == 1, mc: self.bor.ds == 0 };
        let (tx, ctx, angkatan) = (self.tx.clone(), ctx.clone(), self.angkatan);
        let mentah: Vec<(&'static str, String, Csv, Vec<String>)> = ks.iter().map(|&i| {
            let s = self.bor.slot[i].as_ref().unwrap();
            (SLOT[i].0, s.name.clone(), s.tb.clone(), s.map.clone())
        }).collect();
        self.bor.proses = true;
        self.bor.hasil = vec![(true, "Memproses…".into())];
        std::thread::spawn(move || {
            let (mut d, o) = ds_build_opsi(&files, &nm, mode, jenis, origin, &prev, opsi);
            let t: Vec<(&str, &str, &Csv, &[String])> = mentah.iter().map(|(k, n, tb, m)| (*k, n.as_str(), tb, m.as_slice())).collect();
            vg::lampirkan(&mut d, &t, jenis);
            if opsi.separuh && d.get("raw").is_some() {
                d["raw"]["dl"] = serde_json::json!("half");
            }
            if opsi.mc && d.get("raw").is_some() {
                d["raw"]["ds"] = serde_json::json!("mc");
            }
            let _ = tx.send(Pesan::ImporBor { angkatan, hasil: HasilBor { d, o, kosong } });
            ctx.request_repaint();
        });
    }

    pub(crate) fn terima_bor(&mut self, h: HasilBor) {
        self.bor.proses = false;
        let Some(p0) = self.proj.as_deref() else { return };
        let k = &p0.lap.kampanye;
        let mut kx = KpKonteks {
            list: k.list.iter().map(|c| (c.id.clone(), c.nm.clone(), c.jenis.clone(), c.turunan())).collect(),
            atur: k.atur.clone(),
            n: k.n,
            pil: self.bor.kp.clone(),
        };
        let fm = FmKonteks {
            els: p0.lap.pemetaan.unsur.clone(),
            ada: p0.lap.pemetaan.fitur.iter().filter(|f| f.k == "ch").map(|f| f.nm.clone()).collect(),
            o: if h.kosong { h.o } else { p0.origin },
        };
        let r = rapikan(h.d, &mut kx, &fm);
        // pesan sama dengan HTML; "→" tidak ada di fon bawaan egui
        let teks = |t: &String| t.replace(" → ", ": ");
        let mut out: Vec<(bool, String)> = r.pesan.iter().map(|t| (true, teks(t))).collect();
        out.extend(r.peringatan.iter().map(|t| (false, teks(t))));
        if r.n_lubang == 0 && r.n_geo == 0 && r.kanal.is_none() {
            out.push((false, "Tidak ada lubang atau geologi yang bisa ditampilkan.".into()));
            self.bor.hasil = out;
            return;
        }
        let Some(arc) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(arc);
        if h.kosong {
            p.origin = h.o;
        }
        let mut pilih = None;
        if let Some(ch) = r.kanal {
            // fitur channel di memori (berkas: Tambal::Kanal saat disimpan, lalu project dibuka ulang)
            let pm = &mut p.lap.pemetaan;
            let mut id = pm.fitur.iter().map(|f| f.id).max().unwrap_or(0) + 1;
            let baru = Pemetaan::dari(&V::dari_json(&serde_json::json!({ "F": ch.fitur }))).fitur;
            for mut f in baru {
                if let Some(i) = pm.fitur.iter().position(|x| x.k == "ch" && x.nm == f.nm) {
                    f.id = pm.fitur[i].id;
                    f.on = pm.fitur[i].on;
                    f.col = pm.fitur[i].col;
                    pm.fitur[i] = f;
                } else {
                    f.id = id;
                    id += 1;
                    pm.fitur.push(f);
                    self.on.insert(Kunci::Fitur(pm.fitur.len() - 1), true);
                }
            }
            pm.unsur = ch.els.clone();
            // dataset "Channel sampling (pemetaan)": lubang channel yang sama diganti, lainnya ditambahkan
            let mini = serde_json::json!({ "F": ch.fitur, "els": ch.els });
            if let Some(j) = oreworks::kanal::fm_ch_ds(&mini, p.origin) {
                let dn = dataset_dari(&V::dari_json(&j), p.origin);
                match p.dataset.iter().position(|d| d.pemetaan) {
                    Some(i) => {
                        let d = &mut p.dataset[i];
                        for l in dn.lubang {
                            match d.lubang.iter().position(|x| x.id == l.id) {
                                Some(k) => d.lubang[k] = l,
                                None => d.lubang.push(l),
                            }
                        }
                        d.n_assay = d.n_assay.max(dn.n_assay);
                    }
                    None => {
                        p.dataset.push(dn);
                        self.on.insert(Kunci::Dataset(p.dataset.len() - 1), true);
                    }
                }
            }
            self.fm_tunda.push((ch.fitur, ch.els));
        }
        self.bor.kp_tak.clear();
        if r.n_lubang > 0 || r.n_geo > 0 {
            let mut ds = dataset_dari(&V::dari_json(&r.simpan), p.origin);
            let nm = ds.nm.clone();
            ds.baru = Some(Arc::new(r.simpan));
            p.dataset.push(ds);
            let i = p.dataset.len() - 1;
            self.on.insert(Kunci::Dataset(i), true);
            pilih = Some(i);
            let ada: std::collections::HashSet<&str> = p.dataset[i].lubang.iter().map(|l| l.id.as_str()).collect();
            self.bor.kp_tak = r.tak.iter().filter(|t| ada.contains(t.as_str())).map(|t| (i, t.clone())).collect();
            out.insert(0, (true, format!("Dataset \"{nm}\": {} lubang", oreworks::fmt_ribu(r.n_lubang))));
        }
        for c in &r.kp_baru {
            let t = |k: &str| c[k].as_str().unwrap_or("").to_string();
            p.lap.kampanye.list.push(Kampanye::dasar_baru(t("id"), t("nm"), t("jenis"), hx(&t("col"))));
            self.kp_on.push(true);
        }
        p.lap.kampanye.n = kx.n;
        let l = &p.lap;
        self.kp_jumlah = l
            .kampanye
            .list
            .iter()
            .map(|c| p.dataset.iter().filter(|d| !d.pemetaan).flat_map(|d| d.lubang.iter()).filter(|h| l.kampanye.anggota(c, h, 0)).count())
            .collect();
        if let Some(i) = pilih {
            self.pilih = Pilihan::Objek(Kunci::Dataset(i));
        }
        self.perlu_pas = true;
        self.kotor = true;
        self.pesan = out.first().map(|x| x.1.clone()).unwrap_or_default();
        self.bor.hasil = out;
        self.bor.slot = Default::default();
        self.bor.nama.clear();
    }
}

impl App {
    /// Dialog "Kategori kolom" (`mapOpen` HTML)
    pub(crate) fn dialog_kolom(&mut self, ctx: &egui::Context) {
        let Some(dk) = self.bor.kolom.as_mut() else { return };
        // sasaran: slot impor, atau tabel mentah dataset yang terbuka di editor tabel
        let s = if dk.ds {
            self.ted.as_mut().and_then(|e| e.raw.t[dk.slot].as_mut()).map(|t| (&t.name, &t.tb, &mut t.map))
        } else {
            self.bor.slot[dk.slot].as_mut().map(|t| (&t.name, &t.tb, &mut t.map))
        };
        let Some((s_name, s_tb, s_map)) = s else {
            self.bor.kolom = None;
            return;
        };
        let (k, kn) = SLOT[dk.slot];
        let mut tutup = false;
        let mut simpan = false;
        let mut buka = true;
        egui::Window::new(format!("Kategori kolom — {kn} · {}", s_name)).id(egui::Id::unique("vgmw")).order(egui::Order::Foreground).open(&mut buka).collapsible(false).default_width(660.0).show(ctx, |ui| {
            ui.visuals_mut().override_text_color = Some(tema::teks());
            let wajib: Vec<&str> = vg::wajib(k).iter().map(|r| vg::nama_peran(r)).collect();
            ui.label(egui::RichText::new(format!("Pilih kategori tiap kolom bila nama header berbeda dari biasanya. Wajib: {}. Pilihan disimpan sebagai templat: kolom bernama sama di file berikutnya otomatis memakai kategori ini.", wajib.join(", "))).small().color(tema::redup()));
            ui.add_space(4.0);
            let contoh = |c: usize| {
                let mut a: Vec<&str> = Vec::new();
                for r in &s_tb.rows {
                    if let Some(v) = r.get(c).map(String::as_str).filter(|v| !v.trim().is_empty()) {
                        if !a.contains(&v) {
                            a.push(v);
                        }
                    }
                    if a.len() >= 3 {
                        break;
                    }
                }
                a.join(" · ")
            };
            let mut ubah: Option<(usize, &str)> = None;
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.6).show(ui, |ui| {
                egui::Grid::new("vgmb").num_columns(3).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                    ui.label(egui::RichText::new("Kolom di file").strong());
                    ui.label(egui::RichText::new("Contoh isi").strong());
                    ui.label(egui::RichText::new("Kategori").strong());
                    ui.end_row();
                    for (c, h) in s_tb.hd0.iter().enumerate() {
                        let req = vg::wajib(k).contains(&dk.m[c].as_str());
                        let nm = if h.is_empty() { "(tanpa nama)" } else { h.as_str() };
                        ui.label(if req { egui::RichText::new(nm).strong() } else { egui::RichText::new(nm) });
                        let ex = contoh(c);
                        ui.add_sized([230.0, 18.0], egui::Label::new(egui::RichText::new(&ex).color(tema::redup())).truncate()).on_hover_text(&ex);
                        egui::ComboBox::from_id_salt(("vgm", c)).width(190.0).selected_text(vg::peran(k).iter().find(|r| r.0 == dk.m[c]).map(|r| r.1).unwrap_or("")).show_ui(ui, |ui| {
                            for (r, n) in vg::peran(k) {
                                if ui.selectable_label(dk.m[c] == *r, *n).clicked() && dk.m[c] != *r {
                                    ubah = Some((c, r));
                                }
                            }
                        });
                        ui.end_row();
                    }
                });
            });
            if let Some((c, r)) = ubah {
                if vg::UNIK.contains(&r) {
                    let ganti = if k == "assay" && r == "au" { "el" } else if k == "geo" { "code" } else { "oth" };
                    for (j, x) in dk.m.iter_mut().enumerate() {
                        if x == r && j != c {
                            *x = ganti.into();
                        }
                    }
                }
                dk.m[c] = r.into();
                dk.konfirmasi = false;
            }
            let er = vg::vg_err(k, &dk.m);
            ui.add_space(4.0);
            ui.label(egui::RichText::new(if dk.konfirmasi { format!("{er} — tetap simpan? Tabel ini belum bisa diproses sampai kolom wajib dipetakan.") } else { er.clone() }).color(egui::Color32::from_rgb(0xc6, 0x28, 0x28)));
            ui.horizontal(|ui| {
                if ui.button(if dk.konfirmasi { "Tetap simpan" } else { "Simpan" }).clicked() {
                    if er.is_empty() || dk.konfirmasi {
                        simpan = true;
                    } else {
                        dk.konfirmasi = true;
                    }
                }
                if ui.button("Deteksi otomatis").on_hover_text("Tebak ulang dari nama kolom tanpa templat").clicked() {
                    dk.m = vg::vg_guess(k, s_tb, &HashMap::new());
                    dk.konfirmasi = false;
                }
                if ui.button("Batal").clicked() {
                    tutup = true;
                }
            });
        });
        let ds = dk.ds;
        if simpan {
            *s_map = dk.m.clone();
            vg::simpan_templat(k, &s_tb.hd0, s_map);
            if !ds {
                if let Some(s) = self.bor.slot[dk.slot].as_mut() {
                    s.err = vg::vg_err(k, &s.map);
                    s.au = s.map.iter().position(|r| r == "au");
                }
            }
            self.pesan = format!("Kategori kolom {kn} disimpan.");
            tutup = true;
        }
        if tutup || !buka {
            self.bor.kolom = None;
        }
        if simpan {
            if ds {
                if let Some(e) = self.ted.as_mut() {
                    e.dirty = true;
                }
            } else {
                self.cek_slot_bor();
            }
            if let Some(e) = self.ted.as_mut() {
                e.perlu_cek = true;
            }
        }
    }
}
