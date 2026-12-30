//! Panel Properti untuk node Block Model dan Pengaturan tampilan.
use crate::bahasa::tr;
use crate::sesi::{Dialog, kunci};
use crate::tampil::KINERJA;
use crate::{App, tema};
use bm_core::elemen;
use bm_core::js;
use bm_core::model::Model;
use bm_core::pilih::{Atur, hex, rgb};
use bm_core::reporting::{Calon, ukuran_sub};
pub use bm_core::ukur::id;
use eframe::egui;
use serde_json::json;

fn info(ui: &mut egui::Ui, k: &str, v: impl Into<egui::WidgetText>) {
    ui.colored_label(tema::redup(), tr(k));
    ui.add(egui::Label::new(v).wrap());
    ui.end_row();
}
/// Isian angka yang baru dipakai saat Enter atau pindah fokus.
pub fn angka(ui: &mut egui::Ui, v: &mut f64, speed: f64, r: std::ops::RangeInclusive<f64>) -> bool {
    ui.add(egui::DragValue::new(v).speed(speed).range(r).update_while_editing(false).custom_parser(baca_angka)).changed()
}
/// Koma desimal sama dengan titik: "2,65" = 2.65
pub fn baca_angka(t: &str) -> Option<f64> {
    let t: String = t.chars().filter(|c| c.is_ascii_digit() || ".,-+eE".contains(*c)).collect();
    t.replacen(',', ".", 1).parse().ok().filter(|v: &f64| v.is_finite())
}
pub fn warna(ui: &mut egui::Ui, c: [u8; 3]) -> Option<String> {
    let mut c = c;
    ui.color_edit_button_srgb(&mut c).changed().then(|| hex(c))
}

/// Daftar centang elemen laporan beserta satuannya; `true` = ada yang berubah.
pub fn isi_elemen(ui: &mut egui::Ui, m: &Model, u: &mut Atur) -> bool {
    let calon: Vec<String> = elemen::calon(m, &u.sg_kol).into_iter().map(Into::into).collect();
    let mut ubah = false;
    let mut l = u.centang(m);
    let mut ganti = false;
    ui.horizontal(|ui| {
        if ui.small_button(tr("Semua")).clicked() {
            l = calon.clone();
            ganti = true;
        }
        if ui.small_button(tr("Hanya utama")).clicked() {
            l = vec![];
            ganti = true;
        }
        if ui.small_button(tr("Bawaan")).clicked() {
            l = elemen::bawaan(m, &u.sg_kol, if m.num.contains_key(&u.attr) { &u.attr } else { "" });
            ganti = true;
        }
    });
    egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
        for a in &calon {
            let mut on = l.contains(a);
            ui.horizontal(|ui| {
                if ui.checkbox(&mut on, a).changed() {
                    if on {
                        l.push(a.clone());
                    } else {
                        l.retain(|x| x != a);
                    }
                    ganti = true;
                }
                let kini = bm_core::satuan::el_unit(a, &u.satuan());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.menu_button(tr(if kini.is_empty() { "satuan?" } else { &kini }), |ui| {
                        for s in ["g/t", "%", "ppm", "ppb"] {
                            if ui.selectable_label(kini == s, s).clicked() {
                                u.setel_satuan(a, s);
                                ubah = true;
                                ui.close();
                            }
                        }
                    });
                });
            });
        }
    });
    if ganti {
        u.setel_centang(m, l);
        ubah = true;
    }
    ubah
}

/// Pilihan ukuran sub-blok minimum untuk Reporting BM dan ringkasan per RL (`#bxSub`).
fn isi_sub(ui: &mut egui::Ui, c: &Calon, u: &mut Atur) -> bool {
    let mut ubah = false;
    let mut cara = u.sub_cara().to_string();
    let otomatis = {
        let mut u = u.clone();
        u.setel_sub_cara("");
        c.pilih(&u)
    };
    let mut l = vec![("", format!("{}: {} ({})", tr("Otomatis"), ukuran_sub(otomatis.s), tr(otomatis.asal)))];
    l.extend(c.kepala.map(|s| ("header", format!("{}: {}", tr("Header .mdl"), ukuran_sub(s)))));
    l.extend(c.berkas.map(|s| ("berkas", format!("{}: {}", tr(if c.mdl { "Blok terkecil di berkas" } else { "Blok terkecil di model" }), ukuran_sub(s)))));
    l.push(("isi", tr("Isi sendiri")));
    ui.label(tr("Sub-blok minimum")).on_hover_text(tr("Reporting BM dan Ringkasan per RL memecah blok induk ke ukuran ini di batas permukaan, poligon, RL, dan bench, seperti Surpac."));
    let kini = l.iter().find(|x| x.0 == cara).unwrap_or(&l[0]).1.clone();
    egui::ComboBox::from_id_salt("bm_sub").selected_text(kini).width(ui.available_width().min(300.0)).show_ui(ui, |ui| {
        for (k, t) in &l {
            ubah |= ui.selectable_value(&mut cara, k.to_string(), t).changed();
        }
    });
    if ubah {
        u.setel_sub_cara(&cara);
        if cara == "isi" && u.sub_isian().is_none() {
            u.setel_sub_isian(otomatis.s);
        }
    }
    if cara == "isi" {
        let mut s = u.sub_isian().unwrap_or(otomatis.s);
        ui.horizontal(|ui| {
            let mut ganti = false;
            for (k, t) in ["X", "Y", "Z"].iter().enumerate() {
                ui.label(*t);
                ganti |= angka(ui, &mut s[k], 0.05, 0.01..=1000.0);
            }
            ui.label("m");
            if ganti {
                u.setel_sub_isian(s);
                ubah = true;
            }
        });
    }
    let p = c.pilih(u);
    if !p.awas.is_empty() {
        ui.colored_label(tema::awas(), tr(&p.awas));
    }
    ubah
}
impl App {
    pub fn ui_properti_blok(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr(if self.v.blok.is_some() { "Import ulang…" } else { "Import dari file (.mdl / CSV)…" })).clicked() {
                self.pilih_impor();
            }
            let ada = self.v.blok.is_some() || self.proyek.as_ref().is_some_and(|p| p.work["hasBx"] == true);
            if ui.add_enabled(ada, egui::Button::new(tr("Hapus block model…"))).on_disabled_hover_text(tr("Belum ada block model")).clicked() {
                self.dialog = Some(Dialog::HapusBlok);
            }
        });
        let Some(m) = self.v.model().cloned() else {
            ui.colored_label(tema::redup(), tr("Belum ada block model yang tampil."));
            return;
        };
        let mut ubah = false;
        if ui.checkbox(&mut self.v.tampak, tr("Tampilkan block model")).changed() {
            self.tampilan_berubah();
        }
        egui::Grid::new("bm_info").num_columns(2).show(ui, |ui| {
            info(ui, "Nama", tema::tebal_data(&m.nama));
            info(ui, "Jumlah blok", js::ribuan(m.n));
            info(ui, "Ukuran blok", &m.ukuran);
            if let Some(r) = &m.rot {
                info(ui, "Rotasi", format!("bearing {}°", js::angka(js::r_fixed(r.b, 2))));
            }
            for (k, t) in ["E", "N", "Z"].iter().enumerate() {
                info(ui, t, format!("{} – {}", js::angka(js::r_fixed(m.ext[2 * k], 1)), js::angka(js::r_fixed(m.ext[2 * k + 1], 1))));
            }
            if let Some(f) = m.mdl["flt"].as_str().filter(|f| !f.is_empty()) {
                info(ui, "Filter import", f);
            }
            if let Some(f) = m.mdl["note"].as_str().filter(|f| !f.is_empty()) {
                info(ui, "Catatan", f);
            }
        });
        if let Some(w) = &m.awas {
            ui.colored_label(tema::awas(), format!("⚠ {w}"));
        }
        ui.separator();
        egui::CollapsingHeader::new(tr("Warna & kelas")).default_open(true).show(ui, |ui| ubah |= self.ui_kelas(ui, &m));
        egui::CollapsingHeader::new(tr("Filter & SG")).default_open(true).show(ui, |ui| {
            ubah |= self.ui_filter(ui, &m);
            self.ui_batas_blok(ui);
        });
        egui::CollapsingHeader::new(tr("Statistik")).default_open(true).show(ui, |ui| ubah |= self.ui_statistik(ui, &m));
        if ubah {
            self.atur_berubah();
        }
    }

    fn ui_kelas(&mut self, ui: &mut egui::Ui, m: &Model) -> bool {
        let v = &mut self.v;
        let u = &mut v.atur;
        let mut ubah = false;
        ui.horizontal(|ui| {
            ui.label(tr("Atribut"));
            egui::ComboBox::from_id_salt("bm_attr").selected_text(&u.attr).width(170.0).show_ui(ui, |ui| {
                for a in m.atribut() {
                    ubah |= ui.selectable_value(&mut u.attr, a.clone(), a).changed();
                }
            });
        });
        if let Some(c) = m.kat.get(&u.attr) {
            let n = c.kamus.len();
            ui.horizontal(|ui| {
                for (t, on) in [("Semua", true), ("Kosongkan", false)] {
                    if ui.small_button(tr(t)).clicked() {
                        c.kamus.iter().for_each(|d| u.setel_kategori(d, on));
                        ubah = true;
                    }
                }
            });
            egui::ScrollArea::vertical().id_salt("kategori").max_height(260.0).show_rows(ui, ui.spacing().interact_size.y, n, |ui, r| {
                for k in r {
                    let d = &c.kamus[k];
                    ui.horizontal(|ui| {
                        if let Some(w) = warna(ui, u.info(m, k).1) {
                            u.setel_warna_kategori(d, w);
                            ubah = true;
                        }
                        let mut on = u.kategori_tampil(d);
                        if ui.checkbox(&mut on, tr(format!("{} ({})", if d.is_empty() { "(kosong)" } else { d }, js::ribuan(c.jumlah[k])))).changed() {
                            u.setel_kategori(d, on);
                            ubah = true;
                        }
                    });
                }
            });
            return ubah;
        }
        let l = u.kelas_aktif().to_vec();
        let mut hapus = None;
        egui::Grid::new("kelas").num_columns(4).show(ui, |ui| {
            for (k, c) in l.iter().enumerate() {
                if let Some(w) = warna(ui, rgb(&c.col)) {
                    u.setel_warna(k, w);
                    ubah = true;
                }
                match c.lo {
                    Some(mut x) => {
                        if angka(ui, &mut x, 0.01, f64::MIN..=f64::MAX) {
                            u.setel_batas(k, false, x);
                            ubah = true;
                        }
                    }
                    None => drop(ui.label("<")),
                }
                match c.hi {
                    Some(mut x) => {
                        if angka(ui, &mut x, 0.01, f64::MIN..=f64::MAX) {
                            u.setel_batas(k, true, x);
                            ubah = true;
                        }
                    }
                    None => drop(ui.label("≥")),
                }
                if ui.add_enabled(l.len() > 1, egui::Button::new("✕").small()).on_disabled_hover_text(tr("Minimal satu kelas harus ada")).on_hover_text(tr("Hapus kelas ini")).clicked() {
                    hapus = Some(k);
                }
                ui.end_row();
            }
        });
        if let Some(k) = hapus {
            u.hapus_kelas(k);
            ubah = true;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Tambah kelas")).clicked() {
                u.tambah_kelas();
                ubah = true;
            }
            if ui.button(tr("Kuantil")).on_hover_text(tr("Bagi kelas dari sebaran nilainya")).clicked() {
                u.kelas_kuantil(m);
                ubah = true;
            }
        });
        let mut salah = false;
        ui.horizontal(|ui| {
            let l = ui.label(tr("Cut-off"));
            ui.add(egui::TextEdit::singleline(&mut v.isian_cutoff).desired_width(110.0)).labelled_by(l.id);
            if ui.button(tr("Pakai cut-off")).clicked() {
                salah = !u.kelas_batas(&v.isian_cutoff);
                ubah |= !salah;
            }
        });
        if salah {
            self.kabar("Isi cut-off dengan angka, misalnya 0.3, 0.5, 1, 2.", true);
        }
        ubah
    }

    fn ui_filter(&mut self, ui: &mut egui::Ui, m: &Model) -> bool {
        let calon = self.v.calon_sub(m);
        let u = &mut self.v.atur;
        let mut ubah = false;
        ui.label(tr("Tampilkan bila"));
        ui.horizontal(|ui| {
            let t = if u.f_attr.is_empty() { "(semua blok)" } else { &u.f_attr }.to_string();
            egui::ComboBox::from_id_salt("bm_flt").selected_text(tr(t)).width(120.0).show_ui(ui, |ui| {
                ubah |= ui.selectable_value(&mut u.f_attr, String::new(), tr("(semua blok)")).changed();
                for a in m.num.keys() {
                    ubah |= ui.selectable_value(&mut u.f_attr, a.clone(), a).changed();
                }
            });
            if !u.f_attr.is_empty() {
                let lt = u.f_op == "lt";
                if ui.button(if lt { "<" } else { "≥" }).on_hover_text(tr("Ganti ≥ atau <")).clicked() {
                    u.f_op = if lt { "ge" } else { "lt" }.into();
                    ubah = true;
                }
                if ui.add(egui::TextEdit::singleline(&mut u.f_nilai).desired_width(60.0).hint_text(tr("cut-off"))).changed() {
                    u.f_nilai = u.f_nilai.replacen(',', ".", 1);
                    ubah = true;
                }
            }
        });
        if !u.f_attr.is_empty() && !u.f_nilai.trim().is_empty() && !js::number(&u.f_nilai).is_finite() {
            ui.colored_label(tema::awas(), tr(format!("\"{}\" bukan angka, jadi tidak ada blok yang tampil.", u.f_nilai)));
        }
        ui.horizontal(|ui| {
            ui.label(tr("Opasitas"));
            ubah |= ui.add(egui::Slider::new(&mut u.op, 0.1..=1.0).step_by(0.05).custom_parser(baca_angka)).changed();
        });
        ui.horizontal(|ui| {
            ui.label(tr("SG"));
            let t = if u.sg_kol.is_empty() { "nilai tetap" } else { &u.sg_kol }.to_string();
            egui::ComboBox::from_id_salt("bm_sg").selected_text(tr(t)).width(120.0).show_ui(ui, |ui| {
                ubah |= ui.selectable_value(&mut u.sg_kol, String::new(), tr("nilai tetap")).changed();
                for a in m.num.keys() {
                    ubah |= ui.selectable_value(&mut u.sg_kol, a.clone(), a).changed();
                }
            });
            if u.sg_kol.is_empty() {
                ubah |= angka(ui, &mut u.sg, 0.01, 0.01..=20.0);
            }
        });
        if let Some(k) = m.num.get(&u.sg_kol) {
            let n = k.iter().filter(|s| s.is_nan() || **s <= 0.0).count();
            if n > 0 {
                ui.label(tr(format!("{} blok tanpa SG (≤ 0):", js::ribuan(n))));
                let mut c = u.sg_cara().to_string();
                for (k, t) in [("mdl", "bawaan atribut di file, seperti Surpac"), ("zero", "SG 0 (tidak ikut tonase)"), ("rep", "pakai SG pengganti")] {
                    if ui.radio_value(&mut c, k.to_string(), tr(t)).changed() {
                        u.setel_sg_cara(k);
                        ubah = true;
                    }
                }
                if c == "rep" {
                    let mut s = u.sg_pengganti();
                    if angka(ui, &mut s, 0.01, 0.01..=20.0) {
                        u.setel_sg_pengganti(s);
                        ubah = true;
                    }
                }
            }
        }
        ubah |= isi_sub(ui, &calon, u);
        ubah
    }

    fn ui_statistik(&mut self, ui: &mut egui::Ui, m: &Model) -> bool {
        let mut ubah = false;
        let u = &mut self.v.atur;
        ui.menu_button(tr("Elemen laporan ▾"), |ui| {
            ubah |= isi_elemen(ui, m, u);
        });
        let Some(h) = self.v.hasil.clone() else {
            ui.spinner();
            return ubah;
        };
        let sayat = self.v.dua_d || self.v.say.potong;
        ui.colored_label(tema::redup(), tr(if sayat { format!("Blok di dalam sayatan: {}", self.v.say.label(&self.v.area)) } else { "Seluruh block model".into() }));
        let (s, u) = (&h.stat, &self.v.atur);
        egui::ScrollArea::horizontal().id_salt("stat").show(ui, |ui| {
            egui::Grid::new("stat").striped(true).show(ui, |ui| {
                for t in ["Kelas", "Blok", "Vol (m³)", "Ton"].into_iter().map(String::from).chain(s.elemen.clone()) {
                    ui.label(tema::tebal(t));
                }
                ui.end_row();
                let mut baris = |t: String, b: &bm_core::pilih::Baris| {
                    ui.label(tr(t));
                    ui.monospace(js::ribuan(b.n));
                    ui.monospace(id(b.vol, 0));
                    ui.monospace(id(b.ton, 0));
                    for k in 0..s.elemen.len() {
                        let g = b.kadar(k);
                        ui.monospace(if g.is_finite() { id(g, 3) } else { "-".into() });
                    }
                    ui.end_row();
                };
                for b in &s.kelas {
                    // kelas hasil hitungan lama bisa sudah tidak ada sesudah kelas diubah
                    if b.kelas < u.n_kelas(m) {
                        baris(u.info(m, b.kelas).0, b);
                    }
                }
                baris("Total".into(), &s.total);
            });
        });
        ubah
    }

    pub fn ui_properti_tampilan(&mut self, ui: &mut egui::Ui) {
        let mut ubah = false;
        ui.horizontal(|ui| {
            ui.label(tr("Eksagerasi Z"));
            ubah |= ui.add(egui::Slider::new(&mut self.v.zx, 1.0..=5.0).step_by(0.5).suffix("×").custom_parser(baca_angka)).changed();
        });
        ubah |= ui.checkbox(&mut self.v.hover, tr("Keterangan blok di bawah kursor")).changed();
        if ubah {
            self.tampilan_berubah();
        }
        ui.checkbox(&mut self.v.kam.orto, tr("Proyeksi ortografik (tanpa perspektif)"));
        if ui.checkbox(&mut self.v.skala, tr("Skala di tampilan 2D dan 3D")).changed() {
            kunci(&self.pref).setel("skala", json!(if self.v.skala { "ya" } else { "tidak" }));
        }
        ui.add_space(6.0);
        ui.label(tema::judul_seksi("Kinerja"));
        for (k, kode, t, n) in KINERJA {
            if ui.radio_value(&mut self.v.kinerja, k, tr(format!("{t} (sampai {} kotak di 3D)", js::ribuan(n)))).changed() {
                kunci(&self.pref).setel("kinerja", json!(kode));
            }
        }
        ui.checkbox(&mut self.v.saat_lepas, tr("Hitung sayatan setelah penggeser dilepas"));
        if ui.button(tr("Salin laporan kinerja")).clicked() {
            ui.ctx().copy_text(self.laporan_kinerja());
            self.kabar("Laporan kinerja disalin.", false);
        }
        ui.add_space(6.0);
        ui.label(tema::judul_seksi("Palet warna"));
        for (i, p) in tema::PALET.iter().enumerate() {
            if ui.radio(tema::palet() == i, p.1).clicked() {
                tema::setel_palet(i);
                tema::pasang(ui.ctx(), self.gelap);
                kunci(&self.pref).setel("palet", json!(p.0));
            }
        }
    }
    pub fn laporan_kinerja(&self) -> String {
        let b = &self.v.bingkai;
        let r = if b.n > 0 { b.total_ms / b.n as f64 } else { 0.0 };
        let (n, p, k) = (self.v.model().map_or(0, |m| m.n), self.v.hasil.as_ref().map_or(0, |h| h.pilihan.idx.len()), self.v.hasil.as_ref().map_or(0, |h| h.kubus.len()));
        format!("{}\nKartu grafis: {}\nBlok: {} · terpilih {} · kotak digambar {}\nHitung pilihan: {} ms\nMenyusun gambar: rata-rata {} ms, terlama {} ms ({} gambar)", crate::judul(), if b.gpu.is_empty() { "tidak diketahui" } else { &b.gpu }, js::ribuan(n), js::ribuan(p), js::ribuan(k), id(b.hitung_ms, 1), id(r, 2), id(b.maks_ms, 1), b.n)
    }
}
