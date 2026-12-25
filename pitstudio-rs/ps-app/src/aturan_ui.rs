//! Aturan kadar block model (a36 "Kelas kadar & tujuan"): atribut, SG, kelas + tujuan, kategori ore, unsur lain, preset GC-Ex.
//! Dipakai cadangan per blok tambang, laporan per bench / per periode, Block model 3D, dan sayatan.
use super::*;
use ps_core::cadangan::{Aturan, Kategori, Kelas, Rinci, Tujuan};
use ps_core::laporan_bm::{Preset, preset_gcex};

/// isian angka yang boleh kosong (`ph` = teks saat kosong)
fn angka_opsi(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, v: &mut Option<f64>, ph: &str) {
    let id = ui.make_persistent_id(id);
    let mut s = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| v.map_or(String::new(), |v| v.to_string()));
    let r = ui.add(egui::TextEdit::singleline(&mut s).desired_width(40.0).hint_text(ph));
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, s.clone()));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    if r.changed() || r.lost_focus() {
        let s = s.trim().replace(',', ".");
        if s.is_empty() {
            *v = None;
        } else if let Ok(a) = s.parse() {
            *v = Some(a);
        }
    }
}

fn hapus(ui: &mut egui::Ui) -> bool {
    ui.small_button("×").on_hover_text(t("Hapus")).clicked()
}

/// `gtPreset`: pasang satu preset GC-Ex
pub(super) fn pasang(a: &mut Aturan, p: &Preset, ada: impl Fn(&str) -> bool) {
    if !p.kelas.is_empty() {
        a.kelas = p.kelas.clone();
    }
    (a.rinci.tujuan, a.rinci.umum) = (p.tujuan.clone(), p.umum.clone());
    if let Some(b) = p.batas {
        a.rinci.kategori = Rinci::oksida(b);
    }
    // atribut kategori tidak ada di preset GC-Ex: dipakai sxs bila ada
    if p.kategori == Some(false) {
        a.rinci.atribut = None;
    } else if p.kategori == Some(true) && a.rinci.atribut.is_none() && ada("sxs") {
        a.rinci.atribut = Some("sxs".into());
    }
    if let Some(n) = p.atribut.as_ref().filter(|n| ada(n)) {
        a.attr = n.clone();
    }
}

impl App {
    /// Bagian "Aturan kadar" di Properti block model.
    pub(super) fn properti_aturan(&mut self, ui: &mut egui::Ui, i: usize) {
        let Some(m) = self.lapisan.get(i).and_then(|l| l.bm.as_ref()) else { return };
        if self.aturan_ui.is_none() {
            let mut a = self.b3_aturan(m);
            if let Some(d) = self.proyek.hitung.as_ref().map(|h| &h.aturan) {
                if m.num.contains_key(&d.attr) {
                    a.attr = d.attr.clone();
                }
                a.sg = (!d.sg.is_empty() && m.num.contains_key(&d.sg)).then(|| d.sg.clone());
                (a.sgc, a.proporsional, a.sg_vol) = (d.sgc, d.prop, d.sg_vol);
                a.kelas = d.kelas.iter().map(|k| Kelas { nama: k.nama.clone(), lo: k.lo, hi: k.hi }).collect();
            }
            self.aturan_ui = Some(a);
        }
        let num: Vec<String> = m.num.keys().cloned().collect();
        let a = self.aturan_ui.as_mut().expect("baru diisi");
        ui.add_space(8.0);
        ui.separator();
        ui.label(tebal(t("Aturan kadar")));
        egui::Grid::new("atur_cad").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
            ui.label(RichText::new(t("Atribut kadar")).color(redup()));
            egui::ComboBox::from_id_salt("cad_attr").selected_text(a.attr.as_str()).show_ui(ui, |ui| {
                for n in &num {
                    ui.selectable_value(&mut a.attr, n.clone(), n);
                }
            });
            ui.end_row();
            ui.label(RichText::new(t("Atribut SG")).color(redup()));
            let lab = a.sg.clone().unwrap_or_else(|| t("(konstanta)").into());
            egui::ComboBox::from_id_salt("cad_sg").selected_text(lab).show_ui(ui, |ui| {
                ui.selectable_value(&mut a.sg, None, t("(konstanta)"));
                for n in &num {
                    ui.selectable_value(&mut a.sg, Some(n.clone()), n);
                }
            });
            ui.end_row();
            ui.label(RichText::new(t("SG konstanta")).color(redup()));
            ui.add(egui::DragValue::new(&mut a.sgc).speed(0.01).range(0.5..=6.0));
            ui.end_row();
        });
        ui.horizontal(|ui| {
            ui.radio_value(&mut a.proporsional, false, t("Cara pusat (Surpac)"));
            ui.radio_value(&mut a.proporsional, true, t("Proporsional"));
        });
        let mut preset = false;
        egui::CollapsingHeader::new(t("Kelas kadar & tujuan")).default_open(true).show(ui, |ui| {
            let mut buang = None;
            egui::Grid::new("atur_kelas").num_columns(5).spacing([6.0, 4.0]).show(ui, |ui| {
                for h in ["kelas", "≥ dari", "< sampai", "tujuan"] {
                    ui.small(RichText::new(super::fase_ui::t_teks(h)).color(redup()));
                }
                ui.end_row();
                for k in 0..a.kelas.len() {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, 0.0, super::bm3d_ui::warna32(ps_core::bm3d::warna_utama(k)));
                        let lama = a.kelas[k].nama.clone();
                        if ui.add_sized([44.0, 18.0], egui::TextEdit::singleline(&mut a.kelas[k].nama)).changed() {
                            // tujuan mengikuti nama kelas yang diganti
                            let n = a.kelas[k].nama.clone();
                            a.rinci.tujuan.iter_mut().filter(|t| t.kelas == lama).for_each(|t| t.kelas = n.clone());
                        }
                    });
                    let mut lo = Some(a.kelas[k].lo);
                    angka_opsi(ui, ("kls_lo", k), &mut lo, "0");
                    a.kelas[k].lo = lo.unwrap_or(0.0);
                    angka_opsi(ui, ("kls_hi", k), &mut a.kelas[k].hi, "∞");
                    let n = a.kelas[k].nama.clone();
                    let mut d = a.rinci.tujuan_dari(&n, false).replace('—', "");
                    if ui.add_sized([76.0, 18.0], egui::TextEdit::singleline(&mut d)).on_hover_text(t("Tujuan (mis. ROM / stockpile); aturan sulfida dari preset GC-Ex tetap dipakai")).changed() {
                        a.rinci.tujuan.retain(|t| !(t.kelas == n && t.sulfida.is_none()));
                        a.rinci.tujuan.push(Tujuan { kelas: n, sulfida: None, ke: d });
                    }
                    if hapus(ui) {
                        buang = Some(k);
                    }
                    ui.end_row();
                }
                ui.small(RichText::new("waste").color(redup())).on_hover_text(t("di luar kelas = waste"));
                ui.label("");
                ui.label("");
                ui.add_sized([76.0, 18.0], egui::TextEdit::singleline(&mut a.rinci.waste));
                ui.end_row();
            });
            if let Some(k) = buang {
                a.kelas.remove(k);
            }
            ui.horizontal(|ui| {
                if ui.button(t("+ kelas")).clicked() {
                    let lo = a.kelas.last().map_or(0.0, |k| k.lo) + 1.0;
                    a.kelas.push(Kelas { nama: format!("K{}", a.kelas.len() + 1), lo, hi: None });
                }
                preset = ui.button(t("Preset GC-Ex…")).on_hover_text(t("Ambil kelas kadar dan tujuan dari gcex_project.json GC-Ex Block Model")).clicked();
            });
            ui.small(RichText::new(t("Kelas pertama yang memenuhi ≥ dari dan < sampai dipakai.")).color(redup()));
        });
        egui::CollapsingHeader::new(t("Kategori ore & unsur lain")).default_open(a.rinci.atribut.is_some()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Kategori dari")).color(redup()));
                egui::ComboBox::from_id_salt("kat_attr").selected_text(a.rinci.atribut.clone().unwrap_or_else(|| t("(tanpa kategori)").into())).show_ui(ui, |ui| {
                    ui.selectable_value(&mut a.rinci.atribut, None, t("(tanpa kategori)"));
                    for n in &num {
                        ui.selectable_value(&mut a.rinci.atribut, Some(n.clone()), n);
                    }
                });
            });
            if a.rinci.atribut.is_some() {
                let mut buang = None;
                egui::Grid::new("atur_kat").num_columns(4).spacing([6.0, 4.0]).show(ui, |ui| {
                    for (j, k) in a.rinci.kategori.iter_mut().enumerate() {
                        ui.add(egui::TextEdit::singleline(&mut k.nama).desired_width(90.0));
                        angka_opsi(ui, ("kat_lo", j), &mut k.lo, "−∞");
                        angka_opsi(ui, ("kat_hi", j), &mut k.hi, "∞");
                        if hapus(ui) {
                            buang = Some(j);
                        }
                        ui.end_row();
                    }
                });
                if let Some(j) = buang {
                    a.rinci.kategori.remove(j);
                }
                if ui.button(t("+ kategori")).clicked() {
                    let k = &mut a.rinci.kategori;
                    let lo = k.last().map_or(0.0, |k| k.hi.unwrap_or(k.lo.unwrap_or(0.0) + 1.0));
                    if let Some(k) = k.last_mut() {
                        k.hi = k.hi.or(Some(lo));
                    }
                    let nama = tr!("Kategori {}", k.len() + 1);
                    k.push(Kategori { nama, lo: Some(lo), hi: None });
                }
            }
            let lain: Vec<&String> = num.iter().filter(|n| **n != a.attr && Some(*n) != a.sg.as_ref()).collect();
            if !lain.is_empty() {
                ui.label(RichText::new(t("Unsur lain di laporan")).color(redup())).on_hover_text(t("Kadar rata-rata tertimbang tonase, seluruh kelas ore"));
                ui.horizontal_wrapped(|ui| {
                    for n in lain {
                        let mut on = a.rinci.unsur.contains(n);
                        if ui.checkbox(&mut on, n).changed() {
                            a.rinci.unsur.retain(|q| q != n);
                            if on {
                                a.rinci.unsur.push(n.clone());
                            }
                        }
                    }
                });
            }
        });
        if preset && let Some(p) = rfd::FileDialog::new().add_filter("GC-Ex", &["json"]).pick_file() {
            self.aturan_preset(&p, &num);
        }
        let mut pakai = None;
        if self.preset_gc.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.small(RichText::new(t("Preset:")).color(redup()));
                for (j, p) in self.preset_gc.iter().enumerate() {
                    if ui.small_button(tr!("{} — {} kelas", p.nama, p.kelas.len())).clicked() {
                        pakai = Some(j);
                    }
                }
            });
        }
        if let (Some(j), Some(a)) = (pakai, self.aturan_ui.as_mut()) {
            pasang(a, &self.preset_gc[j], |n| num.iter().any(|q| q == n));
        }
        self.lap_bm_ulang(i);
    }

    fn aturan_preset(&mut self, p: &std::path::Path, num: &[String]) {
        let r = std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string())).and_then(|j| preset_gcex(&j));
        match r {
            Ok(l) => {
                if let (Some(a), Some(p)) = (self.aturan_ui.as_mut(), l.first()) {
                    pasang(a, p, |n| num.iter().any(|q| q == n));
                    self.pesan = tr!("Preset GC-Ex dipasang: {}", p.nama);
                }
                self.preset_gc = l;
            }
            Err(e) => laporkan_galat(t("Preset GC-Ex gagal dibaca"), &e),
        }
    }
}
