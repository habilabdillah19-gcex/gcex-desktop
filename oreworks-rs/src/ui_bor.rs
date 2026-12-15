//! Dialog **Data bor → Impor collar / survey / assay…** (panel impor dataset HTML):
//! empat slot CSV, kolom Au, nama, mode, jenis lubang → `oreworks::bor::ds_build` di latar.

use crate::{tema, App, Kunci, Pesan, Pilihan};
use eframe::egui;
use oreworks::bor::{cek_slot, csv_read, ds_build, nama_bawaan, rapikan, Berkas, FmKonteks, KpKonteks, Lama, Titik};
use oreworks::lapangan::Pemetaan;
use oreworks::lapangan::{hx, Kampanye};
use oreworks::format::V;
use oreworks::model::dataset_dari;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

const SLOT: [(&str, &str); 4] = [("collar", "Collar"), ("survey", "Survey"), ("assay", "Assay"), ("geo", "Geologi")];
const MODE: [(&str, &str); 2] = [("upsert", "Upsert: Hole_ID sama diganti"), ("append", "Append: hanya Hole_ID baru")];
const JENIS: [(&str, &str); 3] = [
    ("auto", "Otomatis (kolom Hole_Purpose / Type; hampir datar = channel; awalan PDH/MDH/DDH = eksplorasi)"),
    ("GC", "GC"),
    ("EKS", "Eksplorasi"),
];

pub struct Slot {
    name: String,
    txt: String,
    n: usize,
    hd0: Vec<String>,
    au: Option<usize>,
    err: String,
}

#[derive(Default)]
pub struct DialogBor {
    pub buka: bool,
    slot: [Option<Slot>; 4],
    nama: String,
    mode: usize,
    jenis: usize,
    /// kampanye pilihan (None = Otomatis: kolom Campaign → awalan Hole ID → jenis lubang)
    kp: Option<String>,
    proses: bool,
    hasil: Vec<(bool, String)>,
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
        let c = csv_read(&txt);
        let (au, err) = cek_slot(SLOT[i].0, &c);
        self.bor.slot[i] = Some(Slot { name: path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), n: c.rows.len(), hd0: c.hd0, au, err, txt });
    }

    pub(crate) fn jendela_bor(&mut self, ctx: &egui::Context) {
        if !self.bor.buka {
            return;
        }
        let mut buka = true;
        let mut pilih: Option<usize> = None;
        let mut proses = false;
        egui::Window::new("Impor data bor (CSV)").open(&mut buka).resizable(false).default_width(520.0).show(ctx, |ui| {
            ui.visuals_mut().override_text_color = Some(tema::TEKS);
            ui.label(egui::RichText::new("Collar wajib untuk lubang baru; survey, assay & geologi opsional. Pemisah , ; atau tab dikenali otomatis.").small().color(tema::REDUP));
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
                            });
                        }
                        None => {
                            ui.label(egui::RichText::new("belum dipilih").color(tema::REDUP));
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Pilih…").clicked() {
                            pilih = Some(i);
                        }
                        if self.bor.slot[i].is_some() && ui.small_button("×").on_hover_text("Lepas berkas").clicked() {
                            self.bor.slot[i] = None;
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
                            ui.selectable_value(&mut a.au, Some(i), h);
                        }
                    });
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
            ui.label(egui::RichText::new("Channel / trench (lubang hampir datar atau Hole_Purpose = CH) masuk ke Pemetaan sebagai Channel sampling.").small().color(tema::REDUP));
            ui.horizontal(|ui| {
                let ada = self.bor.slot.iter().any(|s| s.is_some());
                if ui.add_enabled(ada && !self.bor.proses, egui::Button::new("Proses dataset")).clicked() {
                    proses = true;
                }
                if ui.button("Kosongkan pilihan").clicked() {
                    self.bor.slot = Default::default();
                    self.bor.hasil.clear();
                }
                if self.bor.proses {
                    ui.spinner();
                }
            });
            for (ok, t) in &self.bor.hasil {
                let c = if *ok { tema::TEKS } else { egui::Color32::from_rgb(0xc6, 0x28, 0x28) };
                ui.label(egui::RichText::new(t).color(c));
            }
        });
        if !buka {
            self.bor.buka = false;
        }
        if let Some(i) = pilih {
            if let Some(p) = rfd::FileDialog::new().set_title(format!("Pilih CSV {}", SLOT[i].1)).add_filter("CSV / teks", &["csv", "txt", "tsv"]).pick_file() {
                self.isi_slot(i, &p);
            }
        }
        if proses {
            self.proses_bor(ctx);
        }
    }

    fn proses_bor(&mut self, ctx: &egui::Context) {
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
                Berkas { name: s.name.clone(), txt: s.txt.clone(), kind: SLOT[i].0.into(), au: s.au }
            })
            .collect();
        let nm = match self.bor.nama.trim() {
            "" => nama_bawaan(&files[ks.iter().position(|&i| i == 0).or_else(|| ks.iter().position(|&i| i == 2)).unwrap_or(0)].name, p.dataset.len()),
            s => s.to_string(),
        };
        // activeHoles(): dataset yang tampil; mode append tidak menimpa Hole_ID yang sudah ada
        let mut prev: HashMap<String, Lama> = HashMap::new();
        for (i, d) in p.dataset.iter().enumerate() {
            if !self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(d.on) {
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
        let kosong = p.permukaan.is_empty() && p.dataset.is_empty() && p.origin == [0.0; 3];
        let origin = (!kosong).then_some(p.origin);
        let (mode, jenis) = (MODE[self.bor.mode].0, JENIS[self.bor.jenis].0);
        let (tx, ctx, angkatan) = (self.tx.clone(), ctx.clone(), self.angkatan);
        self.bor.proses = true;
        self.bor.hasil = vec![(true, "Memproses…".into())];
        std::thread::spawn(move || {
            let (d, o) = ds_build(&files, &nm, mode, jenis, origin, &prev);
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
        if r.n_lubang > 0 || r.n_geo > 0 {
            let mut ds = dataset_dari(&V::dari_json(&r.simpan), p.origin);
            let nm = ds.nm.clone();
            ds.baru = Some(Arc::new(r.simpan));
            p.dataset.push(ds);
            let i = p.dataset.len() - 1;
            self.on.insert(Kunci::Dataset(i), true);
            pilih = Some(i);
            out.insert(0, (true, format!("Dataset \"{nm}\": {} lubang", oreworks::fmt_ribu(r.n_lubang))));
        }
        for c in &r.kp_baru {
            let t = |k: &str| c[k].as_str().unwrap_or("").to_string();
            p.lap.kampanye.list.push(Kampanye { id: t("id"), nm: t("nm"), jenis: t("jenis"), col: hx(&t("col")), on: true, par: vec![], f: None, ids: None });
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
