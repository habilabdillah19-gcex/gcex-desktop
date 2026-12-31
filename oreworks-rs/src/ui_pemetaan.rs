//! Panel Pemetaan lapangan (versi HTML: `<h2>Pemetaan lapangan</h2>`): titik pick-up (impor, pemeriksaan otomatis,
//! koreksi RL, pecah), fitur pemetaan, impor DXF, ekspor.

use crate::{App, Kunci};
use eframe::egui;
use egui::{Color32, RichText};
use oreworks::pemetaan as fm;
use serde_json::{json, Value as J};
use std::path::PathBuf;

pub struct StateFm {
    pub buka: bool,
    /// kategori digitasi (`fmk`), menempel ke pick-up / topografi, layer (`fmgrp`)
    pub k: String,
    pub sn_p: bool,
    pub sn_t: bool,
    pub grp: String,
    /// digitasi aktif & titik yang sedang dibuat
    pub dig: bool,
    pub cur: Vec<[f64; 3]>,
    pub dig_pesan: String,
    pub klik_akhir: f64,
    /// buat dari pick-up: file & nomor
    pub pf_sel: usize,
    pub rng: String,
    /// fitur yang dibuka atributnya (`FMED`) dan yang disunting bentuknya (`FE.f`), verteks yang diseret
    pub edit: Option<usize>,
    pub geom: Option<usize>,
    pub drag: Option<usize>,
    /// dialog sesi lapangan
    pub sesi_buka: bool,
    pub ss: [String; 3],
    /// isian formulir atribut
    pub tol: String,
    pub step: String,
    pub iv_l: String,
    pub iv_n: String,
    pub pre: String,
    pub st: String,
    pub els: String,
    pub tempel: String,
    pub pesan_at: String,
    pub cari: String,
    /// pesan impor pick-up (`fmpw`): (teks, tingkat 0 biasa / 1 peringatan / 2 galat)
    pub pf_pesan: Vec<(String, u8)>,
    /// isian koreksi RL per file pick-up (indeks)
    pub kor_isi: std::collections::HashMap<usize, String>,
    /// impor DXF pemetaan (`FMDX`) dan pilihannya
    pub dx: Option<oreworks::dxf_fm::Rencana>,
    pub dx_pil: oreworks::dxf_fm::Pilihan,
    pub dx_pesan: Vec<(String, u8)>,
    /// pengaturan tampilan 3D + isian teks batas kelas
    pub gaya: oreworks::scene_lapangan::GayaFm,
    pub gcl_teks: String,
    pub drp_pesan: String,
}

impl Default for StateFm {
    fn default() -> Self {
        StateFm {
            buka: false,
            k: "vein".into(),
            sn_p: true,
            sn_t: true,
            grp: String::new(),
            dig: false,
            cur: Vec::new(),
            dig_pesan: String::new(),
            klik_akhir: 0.0,
            pf_sel: 0,
            rng: String::new(),
            edit: None,
            geom: None,
            drag: None,
            sesi_buka: false,
            ss: Default::default(),
            tol: "0.3".into(),
            step: "1".into(),
            iv_l: "1".into(),
            iv_n: "4".into(),
            pre: String::new(),
            st: "1".into(),
            els: String::new(),
            tempel: String::new(),
            pesan_at: String::new(),
            cari: String::new(),
            pf_pesan: Vec::new(),
            kor_isi: Default::default(),
            dx: None,
            dx_pil: Default::default(),
            dx_pesan: Vec::new(),
            gaya: Default::default(),
            gcl_teks: "0.4; 0.5; 1; 3".into(),
            drp_pesan: String::new(),
        }
    }
}

/// warna kode pick-up (`FMPAL`)
pub const FMPAL: [&str; 14] = ["#e6194b", "#3cb44b", "#4363d8", "#f58231", "#911eb4", "#42d4f4", "#f032e6", "#9A6324", "#469990", "#800000", "#808000", "#000075", "#bfef45", "#fabed4"];

pub(crate) fn c32(hex: &str) -> Color32 {
    let h = hex.trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).unwrap_or(0x888888);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

enum AksiPf {
    Impor,
    On(usize, bool),
    Lab(usize, String),
    Garis(usize, bool),
    Hapus(usize),
    Zoom(usize, Option<usize>),
    Koreksi(usize, f64),
    Pecah(usize, usize),
}

impl App {
    /// bagian `pemetaan` dengan status tampil dari centang (`fmSave`)
    pub(crate) fn fm_json(&self) -> J {
        let Some(p) = self.proj.as_ref() else { return J::Null };
        let mut j = p.lap.pemetaan.mentah.clone();
        if let Some(a) = j.get_mut("F").and_then(|v| v.as_array_mut()) {
            for (i, f) in a.iter_mut().enumerate() {
                if let (Some(on), Some(o)) = (self.on.get(&Kunci::Fitur(i)), f.as_object_mut()) {
                    o.insert("on".into(), J::Bool(*on));
                }
            }
        }
        if let Some(a) = j.get_mut("pf").and_then(|v| v.as_array_mut()) {
            for (i, f) in a.iter_mut().enumerate() {
                if let (Some(on), Some(o)) = (self.on.get(&Kunci::Titik(i)), f.as_object_mut()) {
                    o.insert("on".into(), J::Bool(*on));
                }
            }
        }
        j
    }

    /// sunting bagian `pemetaan`, lalu bangun ulang model, centang & objek 3D
    pub(crate) fn fm_ubah(&mut self, f: impl FnOnce(&mut J)) {
        let mut j = self.fm_json();
        if j.is_null() {
            if self.proj.is_none() {
                return;
            }
            j = json!({});
        }
        if !j.is_object() {
            j = json!({});
        }
        let o = j.as_object_mut().unwrap();
        for k in ["pf", "F"] {
            if !o.get(k).is_some_and(|v| v.is_array()) {
                o.insert(k.into(), json!([]));
            }
        }
        if !o.get("els").is_some_and(|v| v.is_array()) {
            o.insert("els".into(), json!(["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm"]));
        }
        f(&mut j);
        let pm = oreworks::lapangan::Pemetaan::dari(&oreworks::format::V::dari_json(&j));
        let (n0f, n0t) = self.proj.as_ref().map(|p| (p.lap.pemetaan.fitur.len(), p.lap.pemetaan.titik.len())).unwrap_or_default();
        for i in 0..n0f.max(pm.fitur.len()) {
            self.on.remove(&Kunci::Fitur(i));
            self.item.remove(&Kunci::Fitur(i));
        }
        for i in 0..n0t.max(pm.titik.len()) {
            self.on.remove(&Kunci::Titik(i));
            self.item.remove(&Kunci::Titik(i));
        }
        for (i, x) in pm.fitur.iter().enumerate() {
            self.on.insert(Kunci::Fitur(i), x.on);
        }
        for (i, x) in pm.titik.iter().enumerate() {
            self.on.insert(Kunci::Titik(i), x.on);
        }
        if let Some(p) = self.proj.as_mut() {
            std::sync::Arc::make_mut(p).lap.pemetaan = pm;
        }
        self.kotor = true;
    }

    /// channel hasil impor data bor (`fm_tunda`) langsung masuk bagian `pemetaan`
    pub(crate) fn fm_serap_tunda(&mut self) {
        if self.fm_tunda.is_empty() {
            return;
        }
        let t = std::mem::take(&mut self.fm_tunda);
        self.fm_ubah(|j| {
            for (fitur, els) in &t {
                oreworks::kanal::gabung_kanal(j, fitur, els);
            }
        });
    }

    fn fm_pf(&self) -> Vec<J> {
        self.proj.as_ref().and_then(|p| p.lap.pemetaan.mentah.get("pf")).and_then(|v| v.as_array()).cloned().unwrap_or_default()
    }

    pub(crate) fn fm_ada_topo(&self) -> bool {
        self.proj.as_ref().is_some_and(|p| p.permukaan.iter().enumerate().any(|(i, s)| s.jenis == oreworks::model::JenisPermukaan::Topo && self.on_(Kunci::Permukaan(i))))
    }

    pub(crate) fn fm_impor_pf(&mut self) {
        let f: Vec<PathBuf> = match std::env::var_os("OW_UJI_PF") {
            Some(f) => std::env::split_paths(&f).collect(),
            None => rfd::FileDialog::new().add_filter("Pick-up", &["csv", "txt", "str"]).pick_files().unwrap_or_default(),
        };
        self.fm_impor_pf_dari(f);
    }

    /// impor berkas pick-up (CSV / TXT / STR) yang sudah dipilih
    pub(crate) fn fm_impor_pf_dari(&mut self, f: Vec<PathBuf>) {
        if f.is_empty() {
            return;
        }
        let dr = self.drape_sekarang();
        let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
        let mut pid = self.proj.as_ref().and_then(|p| p.lap.pemetaan.mentah.get("pid")).and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
        if pid <= 0 {
            pid = self.fm_pf().len() as i64 + 1;
        }
        let mut msg = Vec::new();
        let mut baru = Vec::new();
        for p in &f {
            let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let r: Result<(Vec<J>, usize, bool), String> = (|| {
                let b = std::fs::read(p).map_err(|e| e.to_string())?;
                if nm.to_lowercase().ends_with(".str") {
                    let ls = oreworks::impor::str_read(&b, &nm).map_err(|e| e.to_string())?;
                    let pp = fm::pf_dari_str(&ls);
                    if pp.is_empty() {
                        return Err("tidak ada string berkoordinat".into());
                    }
                    Ok((pp, 0, true))
                } else {
                    let t = String::from_utf8_lossy(&b).into_owned();
                    let (pp, n) = fm::fm_parse(&t, &|e, n| dr.z_topo_min(e, n), o[2])?;
                    Ok((pp, n, false))
                }
            })();
            match r {
                Ok((pp, topo, s)) => {
                    let n = pp.len() as f64;
                    let cx = pp.iter().map(|r| fm::baris(r).1).sum::<f64>() / n;
                    let cy = pp.iter().map(|r| fm::baris(r).2).sum::<f64>() / n;
                    let far = (cx - o[0]).hypot(cy - o[1]);
                    let mut m = format!("{nm}: {} titik", pp.len());
                    if topo > 0 {
                        m += &format!(" ({topo} RL dari topografi)");
                    }
                    let jauh = far > 5000.0;
                    if jauh {
                        m += &format!(" (berjarak {} km dari data, cek koordinat)", oreworks::struktur::js_round(far / 1000.0));
                    }
                    msg.push((m, if jauh { 2 } else { 0 }));
                    let o = fm::pf_baru(pid, &nm, pp, s);
                    pid += 1;
                    baru.push(o);
                }
                Err(e) => msg.push((format!("{nm}: {e}"), 2)),
            }
        }
        if !baru.is_empty() {
            let nb = baru.len();
            self.fm_ubah(|j| {
                let a = j["pf"].as_array_mut().unwrap();
                a.extend(baru);
                j["pid"] = json!(pid);
            });
            // catatan pemeriksaan per file baru (disisipkan setelah baris pesannya)
            let pf = self.fm_pf();
            let topo = self.fm_ada_topo();
            let mut k = 0;
            let mut m2 = Vec::new();
            for (t, lv) in msg {
                let ok = lv != 2 || t.contains("berjarak");
                m2.push((t, lv));
                if ok && k < nb {
                    let fi = pf.len() - nb + k;
                    k += 1;
                    let w: Vec<fm::Cek> = fm::fmp_cek(&pf, fi, topo.then_some(&|e, n| dr.z_topo_min(e, n))).into_iter().filter(|w| w.lv > 0).collect();
                    if let Some(w0) = w.first() {
                        let lv = if w.iter().any(|w| w.lv > 1) { 2 } else { 1 };
                        m2.push((format!("   ⚠ {} catatan pemeriksaan: {}{}", w.len(), w0.s, if w.len() > 1 { " (lihat daftar di bawah)" } else { "" }), lv));
                    }
                }
            }
            msg = m2;
            if let Some(l) = pf.last() {
                let q: Vec<[f64; 3]> = l["P"].as_array().map(|a| a.iter().map(|r| { let b = fm::baris(r); [b.1, b.2, b.3] }).collect()).unwrap_or_default();
                self.fm_zoom(&q);
            }
        }
        self.fm.pf_pesan = msg;
    }

    /// `fmZoom`: arahkan kamera ke titik-titik
    pub(crate) fn fm_zoom(&mut self, pts: &[[f64; 3]]) {
        let Some(o) = self.proj.as_ref().map(|p| p.origin) else { return };
        if pts.is_empty() {
            return;
        }
        let n = pts.len() as f64;
        let c = [0, 1, 2].map(|k| pts.iter().map(|p| p[k]).sum::<f64>() / n);
        let r = pts.iter().fold(5f64, |r, p| r.max((p[0] - c[0]).hypot(p[1] - c[1])));
        self.kam.target = glam::Vec3::new((c[0] - o[0]) as f32, (c[1] - o[1]) as f32, (c[2] - o[2]) as f32);
        self.kam.jarak = (25f64.max(r * 3.0)) as f32;
        self.kotor = true;
    }

    pub(crate) fn jendela_pemetaan(&mut self, ctx: &egui::Context) {
        self.fm_serap_tunda();
        if !self.fm.buka {
            return;
        }
        let mut buka = true;
        let mut aksi: Vec<AksiPf> = Vec::new();
        let mut af: Vec<crate::ui_fitur::AksiF> = Vec::new();
        let pf = self.fm_pf();
        let on: Vec<bool> = (0..pf.len()).map(|i| self.on_(Kunci::Titik(i))).collect();
        let topo = self.fm_ada_topo();
        let dr = self.drape_sekarang();
        let cek: Vec<Vec<fm::Cek>> = (0..pf.len()).map(|i| fm::fmp_cek(&pf, i, topo.then_some(&|e, n| dr.z_topo_min(e, n) as f64))).collect();
        let mut lp_fmp = self.lp("fmp");
        let mut lp_fm = self.lp("fm");
        let mut buka_ly = false;
        egui::Window::new("Pemetaan lapangan").open(&mut buka).resizable(true).default_width(420.0).default_height((ctx.content_rect().height() - 140.0).min(820.0)).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                if ui.button("🗺 Layout peta (PNG / PDF)").on_hover_text("Lembar peta A4 / A3 dengan legenda, skala, grid, inset dan kop peta").clicked() {
                    buka_ly = true;
                }
                let s = &mut self.fm;
                ui.label(RichText::new("Lapisan & label").strong());
                ui.checkbox(&mut lp_fmp, "Titik pick-up");
                ui.checkbox(&mut lp_fm, "Fitur pemetaan");
                crate::ui_fitur::panel_gaya(s, ui, &mut af);
                ui.add_space(8.0);
                ui.label(RichText::new("1 · Titik pick-up").strong());
                if ui.button("⇧ Impor pick-up (.csv / .txt / .str)").clicked() {
                    aksi.push(AksiPf::Impor);
                }
                ui.label(RichText::new("CSV ID, East, North, RL, Code dengan atau tanpa baris judul (pemisah koma / titik koma / tab), atau string Surpac .str.").small().color(Color32::GRAY));
                for (m, lv) in &s.pf_pesan {
                    ui.label(RichText::new(m).small().color([Color32::GRAY, Color32::from_rgb(0xb3, 0x5c, 0x00), Color32::from_rgb(0xc6, 0x28, 0x28)][*lv as usize]));
                }
                if pf.is_empty() {
                    ui.label(RichText::new("Belum ada titik pick-up.").small().color(Color32::GRAY));
                }
                let mut kode_semua: Vec<String> = Vec::new();
                for f in &pf {
                    for r in f["P"].as_array().into_iter().flatten() {
                        let c = fm::baris(r).4;
                        if !kode_semua.contains(&c) {
                            kode_semua.push(c);
                        }
                    }
                }
                let warna_kode = |c: &str| c32(FMPAL[kode_semua.iter().position(|x| x == c).unwrap_or(0) % FMPAL.len()]);
                for (i, f) in pf.iter().enumerate() {
                    let p: Vec<(String, f64, f64, f64, String)> = f["P"].as_array().map(|a| a.iter().map(fm::baris).collect()).unwrap_or_default();
                    ui.separator();
                    ui.horizontal(|ui| {
                        let mut o = on[i];
                        if ui.checkbox(&mut o, "").changed() {
                            aksi.push(AksiPf::On(i, o));
                        }
                        ui.label(RichText::new(oreworks::plan::teks(&f["nm"])).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new(RichText::new("✕").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).small()).clicked() {
                                aksi.push(AksiPf::Hapus(i));
                            }
                            if ui.small_button("Lihat").on_hover_text("Arahkan kamera").clicked() {
                                aksi.push(AksiPf::Zoom(i, None));
                            }
                        });
                    });
                    let mut cs: Vec<&str> = Vec::new();
                    for q in &p {
                        if !cs.contains(&q.4.as_str()) {
                            cs.push(&q.4);
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(22.0);
                        ui.label(RichText::new(format!("{} titik · kode", p.len())).small().color(Color32::GRAY));
                        for c in cs.iter().take(6) {
                            ui.label(RichText::new("■").small().color(warna_kode(c)));
                            ui.label(RichText::new(if c.is_empty() { "(kosong)" } else { c }).small().color(Color32::GRAY));
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(22.0);
                        ui.label("Label");
                        let lab = oreworks::plan::teks(&f["lab"]);
                        let mut l2 = lab.clone();
                        egui::ComboBox::from_id_salt(("fpl", i)).width(60.0).selected_text(match lab.as_str() { "id" => "ID", "code" => "Code", "z" => "RL", _ => "–" }).show_ui(ui, |ui| {
                            for (k, t) in [("id", "ID"), ("code", "Code"), ("z", "RL"), ("none", "–")] {
                                ui.selectable_value(&mut l2, k.to_string(), t);
                            }
                        });
                        if l2 != lab {
                            aksi.push(AksiPf::Lab(i, l2));
                        }
                        let mut ln = f["line"].as_bool().unwrap_or(false);
                        if ui.checkbox(&mut ln, "sambung titik").changed() {
                            aksi.push(AksiPf::Garis(i, ln));
                        }
                    });
                    let kor = f.get("kor").and_then(|v| v.as_f64()).filter(|x| *x != 0.0);
                    if let Some(k) = kor {
                        ui.horizontal_wrapped(|ui| {
                            ui.add_space(22.0);
                            ui.label(RichText::new(format!("✓ RL sudah dikoreksi {}{} m", if k > 0.0 { "+" } else { "" }, oreworks::komposit::to_fixed_s(k, 2))).small().color(crate::tema::jelas(Color32::from_rgb(0x2b, 0x8a, 0x3e))));
                        });
                    }
                    for w in &cek[i] {
                        let col = [Color32::from_rgb(0x49, 0x50, 0x57), Color32::from_rgb(0xb3, 0x5c, 0x00), Color32::from_rgb(0xc6, 0x28, 0x28)][w.lv as usize];
                        ui.horizontal_wrapped(|ui| {
                            ui.add_space(22.0);
                            ui.label(RichText::new(format!("{} {}", ["•", "⚠", "⚠"][w.lv as usize], w.s)).small().color(col));
                            match w.t {
                                "rl" => {
                                    let t = s.kor_isi.entry(i).or_insert_with(|| oreworks::komposit::to_fixed_s(-w.dz, 2));
                                    ui.add(egui::TextEdit::singleline(t).desired_width(50.0)).on_hover_text("Geser RL semua titik sebesar (m; negatif = turun). Pakai nilai koreksi resmi dari surveyor bila ada; bawaan = selisih median terhadap topografi.");
                                    if ui.small_button("Koreksi RL").clicked() {
                                        let x = fm::fm_num(t);
                                        if x.is_finite() && x != 0.0 {
                                            aksi.push(AksiPf::Koreksi(i, x));
                                        }
                                    }
                                }
                                "jp" => {
                                    if ui.small_button("Pecah di sini").clicked() {
                                        aksi.push(AksiPf::Pecah(i, w.i.unwrap_or(0)));
                                    }
                                }
                                "bk" => {
                                    if ui.small_button("Lihat").clicked() {
                                        aksi.push(AksiPf::Zoom(i, w.i));
                                    }
                                }
                                _ => {}
                            }
                        });
                    }
                }
                self.panel_dxf(ui, &mut af);
                self.panel_shp_fm(ui);
                self.panel_fitur(ui, &mut af);
                self.panel_gis(ui);
            });
        });
        self.fm.buka = buka;
        if buka_ly {
            self.ly_buka();
        }
        self.fm_aksi(af);
        self.jendela_sesi(ctx);
        self.jendela_atribut(ctx);
        self.jendela_gis(ctx);
        if lp_fmp != self.lp("fmp") || lp_fm != self.lp("fm") {
            self.lapis.insert("fmp", lp_fmp);
            self.lapis.insert("fm", lp_fm);
            self.kotor = true;
        }
        let tanya = |t: String| std::env::var_os("OW_UJI_EKSPOR").is_some() || rfd::MessageDialog::new().set_title("Pemetaan").set_description(t).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
        for a in aksi {
            match a {
                AksiPf::Impor => self.fm_impor_pf(),
                AksiPf::On(i, o) => {
                    self.on.insert(Kunci::Titik(i), o);
                    self.kotor = true;
                }
                AksiPf::Lab(i, l) => self.fm_ubah(|j| j["pf"][i]["lab"] = json!(l)),
                AksiPf::Garis(i, l) => self.fm_ubah(|j| j["pf"][i]["line"] = json!(l)),
                AksiPf::Hapus(i) => {
                    if tanya(format!("Hapus titik pick-up \"{}\"? Fitur hasil digitasi tetap ada.", oreworks::plan::teks(&pf[i]["nm"]))) {
                        self.bt_catat(vec![(i, oreworks::batal::Isi::Pf(pf[i].clone()))]);
                        self.fm_ubah(|j| {
                            j["pf"].as_array_mut().unwrap().remove(i);
                        });
                    }
                }
                AksiPf::Zoom(i, k) => {
                    let p: Vec<[f64; 3]> = pf[i]["P"].as_array().map(|a| a.iter().map(|r| { let b = fm::baris(r); [b.1, b.2, b.3] }).collect()).unwrap_or_default();
                    let q = match k {
                        Some(k) => p[k.saturating_sub(2)..(k + 3).min(p.len())].to_vec(),
                        None => p,
                    };
                    self.fm_zoom(&q);
                }
                AksiPf::Koreksi(i, x) => {
                    self.fm.kor_isi.remove(&i);
                    self.fm_ubah(|j| fm::koreksi_rl(&mut j["pf"][i], x));
                }
                AksiPf::Pecah(i, k) => {
                    let nm = oreworks::plan::teks(&pf[i]["nm"]);
                    let tid = pf[i]["P"].get(k).map(|r| fm::baris(r).0).unwrap_or_default();
                    if tanya(format!("Pecah \"{nm}\" menjadi dua file pick-up di titik {tid}?")) {
                        self.fm_ubah(|j| {
                            let pid = j.get("pid").and_then(|v| v.as_i64()).unwrap_or(j["pf"].as_array().map(|a| a.len() as i64 + 1).unwrap_or(1));
                            let o = fm::pecah(&mut j["pf"][i], k, pid);
                            j["pf"].as_array_mut().unwrap().insert(i + 1, o);
                            j["pid"] = json!(pid + 1);
                        });
                    }
                }
            }
        }
    }
}
