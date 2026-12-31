//! Data bor → **Komposit sampel** (`kmbox` HTML): parameter, pratinjau lubang, simpan set, ekspor CSV, hapus set,
//! tampil di 3D. Perhitungan di `oreworks::komposit` (paritas `KM.hitung`).
use crate::{App, Kunci};
use eframe::egui::{self, Color32, RichText};
use oreworks::komposit::{self as km, angka_id};
use serde_json::Value as J;

#[derive(Default)]
pub struct StateKomposit {
    pub buka: bool,
    /// isian "Nama set"
    pub nm: String,
    /// lubang pratinjau
    pub hole: String,
    /// pesan (`kmw`)
    pub pesan: String,
}

fn teks(v: Option<&J>) -> String {
    match v {
        None | Some(J::Null) => String::new(),
        Some(J::String(s)) => s.clone(),
        Some(x) => oreworks::ekspor::js_str(x).replacen('.', ",", 1),
    }
}

impl App {
    pub(crate) fn jendela_komposit(&mut self, ctx: &egui::Context) {
        if !self.kmt.buka {
            return;
        }
        let Some(p) = self.proj.clone() else { return };
        let ds_on: Vec<bool> = (0..p.dataset.len()).map(|i| self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(false)).collect();
        let on = |i: usize| ds_on.get(i).copied().unwrap_or(false);
        let mut k = self.km.clone();
        let mut buka = true;
        let (mut simpan, mut csv, mut xyz, mut hapus) = (false, false, false, false);
        let kolom = km::kolom(&p, &on);
        egui::Window::new("Komposit sampel").open(&mut buka).resizable(true).default_width(380.0).show(ctx, |ui| {
            ui.label(RichText::new("Economic composite ore / waste (aturan dilusi Basic, seperti Leapfrog). Hasilnya alat bantu tampilan + tabel CSV; flag domain tetap digambar geolog.").small().color(crate::tema::redup()));
            egui::Grid::new("kmg").num_columns(2).spacing([8.0, 5.0]).show(ui, |ui| {
                ui.label("Set");
                let nm_set = k.aktif().map(|s| s.nm.clone()).unwrap_or_else(|| "(set baru)".into());
                egui::ComboBox::from_id_salt("kmset").width(220.0).selected_text(nm_set).show_ui(ui, |ui| {
                    if ui.selectable_label(k.act.is_none(), "(set baru)").clicked() {
                        k.act = None;
                        self.kmt.nm.clear();
                    }
                    for s in self.km.sets.iter() {
                        if ui.selectable_label(k.act.as_deref() == Some(&s.id), &s.nm).clicked() {
                            k.act = Some(s.id.clone());
                            k.par = km::par_lengkap(&s.par);
                            self.kmt.nm = s.nm.clone();
                        }
                    }
                });
                ui.end_row();
                ui.label("Nama set");
                ui.add(egui::TextEdit::singleline(&mut self.kmt.nm).hint_text("mis. COG 0,5").desired_width(220.0));
                ui.end_row();
                let par = &mut k.par;
                ui.label("Kampanye");
                let mut kp: Vec<(String, String)> = vec![(String::new(), "Semua kampanye".into())];
                kp.extend(p.lap.kampanye.list.iter().map(|c| (c.id.clone(), c.nm.clone())));
                pilih(ui, par, "kmkp", "kp", &kp);
                ui.end_row();
                ui.label("Unsur");
                // unsur kosong / tidak ada → kolom pertama (seperti `isi` HTML)
                let el = par.get("el").and_then(J::as_str).unwrap_or("").to_string();
                if !kolom.contains(&el) {
                    par.insert("el".into(), J::String(kolom.first().cloned().unwrap_or_default()));
                }
                let ops: Vec<(String, String)> = kolom.iter().map(|c| (c.clone(), c.clone())).collect();
                pilih(ui, par, "kmel", "el", &ops);
                ui.end_row();
                ui.label("Assay hilang");
                ui.horizontal(|ui| {
                    pilih(ui, par, "kmmiss", "miss", &[("fix".into(), "Nilai tetap".into()), ("avg".into(), "Rata-rata pengapit".into())]);
                    isian(ui, par, "fix", 54.0, "").on_hover_text("Nilai pengganti interval tanpa assay");
                });
                ui.end_row();
                ui.label("Batasi kadar tinggi");
                isian(ui, par, "cap", 70.0, "tanpa");
                ui.end_row();
                ui.label("Aturan dilusi");
                ui.label("Basic").on_hover_text("Advanced / Advanced+ Leapfrog belum dibuat: dokumentasinya tidak merinci ujinya");
                ui.end_row();
                ui.label("Cut-off");
                ui.horizontal(|ui| {
                    isian(ui, par, "cut", 60.0, "");
                    ui.label("Arah");
                    pilih(ui, par, "kmdir", "dir", &[("down".into(), "Turun".into()), ("up".into(), "Naik".into()), ("both".into(), "Keduanya".into())]);
                });
                ui.end_row();
                ui.label("Panjang ore min (m)");
                isian(ui, par, "minOre", 54.0, "");
                ui.end_row();
                ui.label("Waste total maks (m)");
                isian(ui, par, "maxInc", 54.0, "opsional");
                ui.end_row();
                ui.label("Waste berurutan maks (m)");
                isian(ui, par, "maxCons", 54.0, "opsional");
                ui.end_row();
            });
            let par = &mut k.par;
            ui.horizontal(|ui| {
                centang(ui, par, "keepS", "Pertahankan ore pendek berkadar tinggi, GT >");
                isian(ui, par, "minLG", 48.0, "");
            });
            centang(ui, par, "dua", "Komposit dua kali");
            ui.horizontal(|ui| {
                centang(ui, par, "tt", "Tebal sebenarnya, dip");
                isian(ui, par, "dip", 42.0, "");
                ui.label("/ arah dip");
                isian(ui, par, "dd", 46.0, "");
            });
            ui.add_space(4.0);
            // pratinjau
            let lb = km::lubang_assay(&p, &on, &k.par);
            if !lb.iter().any(|h| h.id == self.kmt.hole) {
                self.kmt.hole = lb.first().map(|h| h.id.clone()).unwrap_or_default();
            }
            ui.horizontal(|ui| {
                ui.label("Pratinjau");
                egui::ComboBox::from_id_salt("kmhole").width(220.0).selected_text(self.kmt.hole.clone()).show_ui(ui, |ui| {
                    for h in lb.iter().take(800) {
                        ui.selectable_value(&mut self.kmt.hole, h.id.clone(), &h.id);
                    }
                });
            });
            self.pratinjau_komposit(ui, &p, &k.par, &lb);
            ui.horizontal_wrapped(|ui| {
                simpan = ui.button("Simpan set").on_hover_text("Hitung semua lubang dan simpan sebagai set bernama di project").clicked();
                csv = ui.button("Ekspor CSV").clicked();
                xyz = ui.button("Ekspor XYZ").on_hover_text("CSV komposit dengan koordinat titik tengah (X, Y, Z)").clicked();
                hapus = ui.button("Hapus set").clicked();
            });
            ui.checkbox(&mut k.show, "Tampilkan komposit (3D)");
            ui.add_enabled(k.show, egui::Checkbox::new(&mut k.lab, "Label panjang · kadar (penampang — menyusul)"));
            if !self.kmt.pesan.is_empty() {
                ui.label(RichText::new(&self.kmt.pesan).small().color(crate::tema::jelas(Color32::from_rgb(0x17, 0x80, 0x6b))));
            }
        });
        if simpan {
            match km::simpan_set(&mut k, &p, &on, &self.kmt.nm) {
                Ok(m) => {
                    self.kmt.nm = k.aktif().map(|s| s.nm.clone()).unwrap_or_default();
                    self.kmt.pesan = m;
                }
                Err(e) => self.status = e,
            }
        }
        if xyz {
            self.ekspor_komposit(&k, Some((&p, &on)));
        }
        if csv {
            self.ekspor_komposit(&k, None);
        }
        if hapus {
            if let Some(s) = k.aktif().cloned() {
                k.sets.retain(|q| q.id != s.id);
                match k.sets.last().cloned() {
                    Some(n) => {
                        k.act = Some(n.id.clone());
                        k.par = km::par_lengkap(&n.par);
                        self.kmt.nm = n.nm.clone();
                        self.kmt.pesan = format!("Set \"{}\" dihapus. Set aktif sekarang \"{}\".", s.nm, n.nm);
                    }
                    None => {
                        k.act = None;
                        self.kmt.nm.clear();
                        self.kmt.pesan = format!("Set \"{}\" dihapus.", s.nm);
                    }
                }
            }
        }
        if k != self.km {
            self.km = k;
        }
        if !buka {
            self.kmt.buka = false;
        }
    }

    /// Pita "Assay" dan "Komposit" lubang pratinjau + ringkasan (`pratinjau`).
    fn pratinjau_komposit(&self, ui: &mut egui::Ui, p: &oreworks::model::Project, par: &serde_json::Map<String, J>, lb: &[&oreworks::model::Lubang]) {
        let on = |i: usize| self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(false);
        let w = ui.available_width().max(120.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(w, 74.0), egui::Sense::hover());
        let pt = ui.painter_at(r);
        let el = par.get("el").and_then(J::as_str).unwrap_or("");
        let h = lb.iter().find(|h| h.id == self.kmt.hole);
        let aa: std::collections::HashMap<&str, &Vec<oreworks::model::Iv>> = oreworks::ekspor::interval_aktif(p, &on, |d| &d.ael).into_iter().collect();
        let iv = match (h, el.is_empty()) {
            (Some(h), false) => aa.get(h.id.as_str()).map(|v| km::selang(v, el)).unwrap_or_default(),
            _ => vec![],
        };
        if iv.is_empty() {
            ui.label(RichText::new(if el.is_empty() { "Belum ada kolom assay." } else { "Tidak ada assay di lubang ini." }).small());
            return;
        }
        let h = h.unwrap();
        let rr = km::hitung_lubang(h, aa[h.id.as_str()], par);
        let (d0, d1) = (iv[0].0, iv[iv.len() - 1].1);
        let x = |v: f64| r.left() + 50.0 + ((v - d0) / if d1 - d0 != 0.0 { d1 - d0 } else { 1.0 }) as f32 * (w - 56.0);
        let cut = km::num(par.get("cut")).filter(|c| *c != 0.0).unwrap_or(0.0);
        let f = egui::FontId::proportional(10.0);
        let abu = Color32::from_rgb(0x5b, 0x66, 0x75);
        pt.text(r.left_top() + egui::vec2(0.0, 14.0), egui::Align2::LEFT_CENTER, "Assay", f.clone(), abu);
        pt.text(r.left_top() + egui::vec2(0.0, 44.0), egui::Align2::LEFT_CENTER, "Komposit", f.clone(), abu);
        for a in &iv {
            let c = match a.2 {
                None => Color32::WHITE,
                Some(v) if v >= 2.0 * cut && cut > 0.0 => Color32::from_rgb(0xe2, 0x4b, 0x4a),
                Some(v) if v >= cut => Color32::from_rgb(0xef, 0x9f, 0x27),
                _ => Color32::from_rgb(0xd3, 0xd1, 0xc7),
            };
            let q = egui::Rect::from_min_size(egui::pos2(x(a.0), r.top() + 6.0), egui::vec2((x(a.1) - x(a.0) - 0.5).max(1.0), 16.0));
            pt.rect_filled(q, 0.0, c);
            if a.2.is_none() {
                pt.rect_stroke(q, 0.0, egui::Stroke::new(1.0, Color32::from_rgb(0xb4, 0xb2, 0xa9)), egui::StrokeKind::Inside);
            }
        }
        for b in &rr {
            let ore = b[2] != 0.0;
            let q = egui::Rect::from_min_size(egui::pos2(x(b[0]), r.top() + 34.0), egui::vec2((x(b[1]) - x(b[0]) - 1.0).max(1.0), 20.0));
            pt.rect_filled(q, 0.0, if ore { Color32::from_rgb(0xe8, 0x59, 0x3c) } else { Color32::from_rgb(0xc9, 0xcd, 0xd3) });
            if ore {
                let t = format!("{} m · {}", angka_id(b[1] - b[0], 1), angka_id(b[3], 2));
                let g = pt.layout_no_wrap(t.clone(), f.clone(), Color32::WHITE);
                if g.size().x < q.width() - 4.0 {
                    pt.text(egui::pos2(q.left() + 3.0, q.center().y), egui::Align2::LEFT_CENTER, t, f.clone(), Color32::WHITE);
                }
            }
        }
        pt.text(egui::pos2(r.left() + 50.0, r.top() + 66.0), egui::Align2::LEFT_CENTER, angka_id(d0, 1), f.clone(), abu);
        pt.text(egui::pos2(r.right() - 6.0, r.top() + 66.0), egui::Align2::RIGHT_CENTER, format!("{} m", angka_id(d1, 1)), f, abu);
        let o2: Vec<&km::Baris> = rr.iter().filter(|b| b[2] != 0.0).collect();
        let l: f64 = o2.iter().map(|b| b[1] - b[0]).sum();
        let m: f64 = o2.iter().map(|b| b[3] * b[4]).sum();
        let lw: f64 = o2.iter().map(|b| b[4]).sum();
        ui.label(RichText::new(format!("ore {} interval · {} m{}", o2.len(), angka_id(l, 1), if lw > 0.0 { format!(" · rata-rata {}", angka_id(m / lw, 2)) } else { String::new() })).small());
    }

    /// `xyz` = (project, dataset menyala): ekspor dengan koordinat titik tengah; `None` = CSV biasa
    fn ekspor_komposit(&mut self, k: &km::Komposit, xyz: Option<(&oreworks::model::Project, &dyn Fn(usize) -> bool)>) {
        let isi = match xyz {
            None => k.csv(),
            Some((p, on)) => k.csv_xyz(p, on),
        };
        let (Some(s), Some(isi)) = (k.aktif(), isi) else {
            self.status = "Pilih atau simpan set komposit dulu.".into();
            return;
        };
        let re = regex::Regex::new(r"[^A-Za-z0-9_.-]+").unwrap();
        let nama = re.replace_all(&format!("Komposit_{}{}", s.nm, if xyz.is_some() { "_XYZ" } else { "" }), "_").into_owned() + ".csv";
        let tujuan = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(std::path::PathBuf::from(d).join(&nama)),
            None => rfd::FileDialog::new().set_file_name(&nama).add_filter("CSV", &["csv"]).save_file(),
        };
        let Some(t) = tujuan else { return };
        self.status = match std::fs::write(&t, format!("\u{feff}{isi}")) {
            Ok(()) => format!("Tersimpan: {}", t.display()),
            Err(e) => format!("Gagal menulis {}: {e}", t.display()),
        };
    }
}

fn isian(ui: &mut egui::Ui, par: &mut serde_json::Map<String, J>, k: &str, w: f32, hint: &str) -> egui::Response {
    let mut s = teks(par.get(k));
    let r = ui.add(egui::TextEdit::singleline(&mut s).desired_width(w).hint_text(hint));
    if r.changed() {
        par.insert(k.into(), J::String(s));
    }
    r
}

fn pilih(ui: &mut egui::Ui, par: &mut serde_json::Map<String, J>, id: &str, kunci: &str, ops: &[(String, String)]) {
    let cur = par.get(kunci).and_then(J::as_str).unwrap_or("").to_string();
    let t = ops.iter().find(|o| o.0 == cur).map(|o| o.1.clone()).unwrap_or_default();
    egui::ComboBox::from_id_salt(id).width(220.0).selected_text(t).show_ui(ui, |ui| {
        for (v, l) in ops {
            if ui.selectable_label(*v == cur, l).clicked() {
                par.insert(kunci.into(), J::String(v.clone()));
            }
        }
    });
}

fn centang(ui: &mut egui::Ui, par: &mut serde_json::Map<String, J>, k: &str, label: &str) {
    let mut b = par.get(k).and_then(J::as_bool).unwrap_or(false);
    if ui.checkbox(&mut b, label).changed() {
        par.insert(k.into(), J::Bool(b));
    }
}
