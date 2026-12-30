//! Node Flitch Aktif dan Dig Block: isi pohon, panel Properti, gambar di Penampang 2D, dan jendela kecil string.
use crate::bahasa::tr;
use crate::rapi::penjelas;
use crate::dig::{Dig, jumlah, ton_kadar};
use crate::pohon::{Menu, Simpul, butir};
use crate::tampil::Alat;
use crate::ui_blok::{angka, warna};
use crate::{App, tema};
use bm_core::digblock::warnai_semua;
use bm_core::ekspor::Bentuk;
use bm_core::flitch::tengah;
use bm_core::js;
use bm_core::pilih::rgb;
use bm_core::setelan::{Sempit, Setelan, Sulfida, Tujuan};
use bm_core::strdb::{self, Garis};
use bm_core::tonase::{Butir, fmt, tujuan_aturan};
use bm_core::warna as warna_str;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, pos2, vec2};
use std::sync::Arc;

const ORANYE: Color32 = Color32::from_rgb(0xe8, 0x59, 0x0c);
const MERAH: Color32 = Color32::from_rgb(225, 29, 72);

pub fn kode(b: [f64; 2]) -> String {
    format!("{}_{}", fmt(b[0]), fmt(b[1])).replace('.', ",")
}
pub fn nama_rl(b: [f64; 2]) -> String {
    format!("RL {} – {}", fmt(b[0]), fmt(b[1]))
}
fn judul_string(g: &Garis) -> String {
    format!("#{} {}", g.no, if g.ket.is_empty() { "-" } else { &g.ket })
}
/// Isian angka yang boleh kosong; dipakai saat Enter atau pindah fokus.
pub fn angka_boleh(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, v: &mut Option<f64>, petunjuk: &str, lebar: f32) -> bool {
    let id = ui.scope_id().with(id);
    let mut t = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| v.map_or(String::new(), js::angka));
    let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(lebar).hint_text(petunjuk));
    if r.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(id));
        let b = if t.trim().is_empty() { None } else { crate::ui_blok::baca_angka(&t).or(*v) };
        let ubah = b != *v;
        *v = b;
        return ubah;
    }
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, t));
    }
    false
}
/// Isian teks yang dipakai saat Enter atau pindah fokus, jadi spasi dan isian yang sedang kosong tidak langsung ditolak.
pub fn teks_tunda(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, v: &mut String, petunjuk: &str, lebar: f32) -> bool {
    let id = ui.scope_id().with(id);
    let mut t = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| v.clone());
    let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(lebar).hint_text(petunjuk));
    if r.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(id));
        let ubah = t.trim() != v.as_str();
        *v = t.trim().into();
        return ubah;
    }
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, t));
    }
    false
}
pub fn catatan(ui: &mut egui::Ui, t: impl Into<String>) {
    ui.add(egui::Label::new(egui::RichText::new(tr(t)).small().color(tema::redup())).wrap());
}
pub fn pilih_teks(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, v: &mut String, kosong: &str, l: &[String], lebar: f32) -> bool {
    let mut ubah = false;
    egui::ComboBox::from_id_salt(id).selected_text(if v.is_empty() { tr(kosong) } else { v.clone() }).width(lebar).show_ui(ui, |ui| {
        ubah |= ui.selectable_value(v, String::new(), tr(kosong)).changed();
        for x in l {
            ubah |= ui.selectable_value(v, x.clone(), x).changed();
        }
    });
    ubah
}

impl App {
    /// Alat lain dipakai: digitasi dibatalkan, edit bentuk diselesaikan.
    pub fn lepas_dig(&mut self) {
        self.dig.digit = None;
        self.dig.popup = None;
        if self.dig.edit.is_some() {
            self.edit_selesai();
        }
    }
    fn flitch_dari(&self, id: &str, awalan: &str) -> Option<([f64; 2], Vec<usize>)> {
        let r = id.strip_prefix(awalan)?;
        self.flitch_semua().into_iter().find(|(b, _)| r.strip_prefix(&kode(*b)).is_some_and(|s| s.is_empty() || s.starts_with('.')))
    }
    fn nama_bahan(&self) -> Vec<String> {
        let mut l: Vec<String> = self.dig.s.bahan_semua().into_iter().map(|b| b.0).collect();
        if !l.iter().any(|b| b == "WASTE") {
            l.push("WASTE".into());
        }
        if !self.dig.s.bahan.is_empty() && !l.contains(&self.dig.s.bahan) {
            l.push(self.dig.s.bahan.clone());
        }
        l
    }
    fn nama_tujuan(&self) -> Vec<String> {
        let mut l: Vec<String> = vec![];
        for t in self.dig.s.aturan.iter().map(|a| &a.tujuan).chain([&self.dig.s.tujuan]) {
            if !t.is_empty() && !l.contains(t) {
                l.push(t.clone());
            }
        }
        l
    }

    // ---------- pohon ----------
    pub fn simpul_flitch(&self, s: Simpul) -> Simpul {
        let (l, kini) = (self.flitch_semua(), self.bangku());
        let aktif = self.flitch_aktif();
        let mut anak = vec![Simpul::baru("fl.2d", "Buat Flitch Aktif").centang(self.v.dua_d, |a, on| a.buka_2d(on))];
        if let Some(o) = &self.sp.orto {
            let o = o.nama.clone();
            anak.push(Simpul::baru("fl.ortho", "Orthofoto di flitch").ket(o).centang(self.sp.atur.orto, |a, on| {
                a.sp.atur.orto = on;
                a.tampilan_berubah();
            }));
        }
        if !l.is_empty() {
            let kids = l
                .iter()
                .map(|(b, idx)| {
                    let (b, id) = (*b, format!("fl.{}", kode(*b)));
                    let db = idx
                        .iter()
                        .map(|&i| {
                            let g = &self.dig.l[i];
                            let tujuan = self.cari_butir(b, &g.id).map_or(String::new(), |q| format!(" → {}", q.tujuan));
                            let (x, y) = (g.id.clone(), g.id.clone());
                            Simpul::baru(format!("{id}.db.{}", g.id), judul_string(g) + &tujuan).menu(vec![butir("Buka flitch & sorot", move |a| a.buka_bidang(&x)), butir("Edit bentuk…", move |a| a.edit_mulai(&y)), crate::ui_tambang::butir_pindah(&g.id)])
                        })
                        .collect();
                    Simpul::baru(&id, nama_rl(b) + if aktif && strdb::sama(b, kini) { " (aktif)" } else { "" })
                        .ket(format!("{} DB", idx.len()))
                        .menu(vec![
                            butir("Buka flitch ini (Penampang 2D)", move |a| a.buka_flitch(b)),
                            butir("Lihat running grade & tonase", move |a| a.pilih = format!("rep.fl.{}", kode(b))),
                            Menu::Garis,
                            butir("Hapus semua dig block di flitch ini…", move |a| a.tanya_hapus_flitch(b)),
                            butir("Buka daftar poligon as-mined flitch ini", move |a| {
                                a.buka_flitch(b);
                                a.pilih = "am.3".into();
                            }),
                            butir("Hapus semua poligon as-mined di flitch ini…", move |a| a.tanya_hapus_poligon_flitch(b)),
                        ])
                        .anak(std::iter::once(Simpul::baru(format!("{id}.db"), format!("Dig block ({})", idx.len())).anak(db)).chain(crate::ui_tambang::simpul_flitch_am(self, b, &id)).collect())
                })
                .collect();
            anak.push(Simpul::baru("fl.list", format!("Semua flitch ({})", l.len())).anak(kids));
        }
        s.ket(if aktif { nama_rl(kini) } else { String::new() }).menu(vec![butir("Terapkan flitch (buka Penampang 2D)", |a| a.terapkan_flitch())]).anak(anak)
    }
    fn cari_butir(&self, b: [f64; 2], id: &str) -> Option<&Butir> {
        let r = self.dig.rekap.as_ref()?;
        r.semua.iter().find(|x| strdb::sama(x.0, b))?.1.iter().find(|q| r.l[q.i].id == id)
    }
    pub fn simpul_dig(&self, s: Simpul) -> Simpul {
        let ada = self.dig.periksa.is_some();
        let pst = self.preset();
        let mut anak = vec![
            Simpul::baru("dig.auto", "Otomatis (kelas kadar)"),
            Simpul::baru("dig.dest", "Tujuan (DEST) per material"),
            Simpul::baru("dig.man", "Digit manual (snap sudut blok)"),
            Simpul::baru("dig.str", "Rekap & edit string").ket(if self.dig.l.is_empty() { String::new() } else { self.dig.l.len().to_string() }),
            Simpul::baru("dig.qc", "Pemeriksaan dig block")
                .ket(self.dig.periksa.as_ref().map_or(String::new(), |q| {
                    let c = q.temuan.iter().filter(|t| t.cegah).count();
                    if q.temuan.is_empty() { "bersih".into() } else { format!("{c} cegah / {} periksa", q.temuan.len() - c) }
                }))
                .menu({
                    let mut m = vec![butir("Periksa flitch aktif", |a| a.periksa_dig(false)), butir("Periksa semua flitch", |a| a.periksa_dig(true))];
                    if ada {
                        m.extend([Menu::Garis, butir("Lihat hasil terakhir", |a| a.pilih = "dig.qc".into()), butir("Export CSV…", |a| a.ekspor_periksa())]);
                    }
                    m
                }),
            Simpul::baru("dig.pst", "Preset kelas kadar & tujuan").redup(pst.is_empty()).anak(
                pst.iter()
                    .map(|(n, _, p)| {
                        let (x, y) = (n.clone(), n.clone());
                        let k = |k: &str| p[k].as_array().map_or(0, Vec::len);
                        Simpul::baru(format!("dig.pst.{n}"), n).ket(format!("{} kelas · {} tujuan", k("rules"), k("destR"))).menu(vec![butir("Pakai preset ini…", move |a| a.pakai_preset(&x)), Menu::Garis, butir("Hapus preset ini…", move |a| a.hapus_preset(&y))])
                    })
                    .collect(),
            ),
        ];
        let l = self.flitch_semua();
        if !l.is_empty() {
            let kids = l
                .iter()
                .map(|(b, idx)| {
                    let id = format!("dig.fl.{}", kode(*b));
                    let hit = self.dig.rekap.as_ref().and_then(|r| r.semua.iter().find(|x| strdb::sama(x.0, *b)));
                    let ket = hit.map_or(String::new(), |h| {
                        let (t, g) = jumlah(&h.1);
                        format!(" · {}", ton_kadar(t, g))
                    });
                    let db = idx
                        .iter()
                        .map(|&i| {
                            let g = &self.dig.l[i];
                            let q = self.cari_butir(*b, &g.id);
                            let (x, y) = (g.id.clone(), g.id.clone());
                            let t = q.map_or_else(|| judul_string(g), |q| format!("{} · {} → {}", q.nama, g.ket, q.tujuan));
                            let k = q.and_then(|q| q.ton.as_ref()).map_or(String::new(), |t| ton_kadar(t.ton, t.kadar) + &if t.flag.is_empty() { String::new() } else { format!(" · ⚑ {}", t.flag.join(", ")) });
                            Simpul::baru(format!("{id}.{}", g.id), t).ket(k).menu(vec![butir("Edit bentuk…", move |a| a.edit_mulai(&x)), butir("Hapus dig block…", move |a| a.tanya_hapus_string(&y))])
                        })
                        .collect();
                    Simpul::baru(id, nama_rl(*b)).ket(format!("{} DB{ket}", idx.len())).anak(db)
                })
                .collect();
            anak.push(Simpul::baru("dig.fl", format!("Per flitch ({})", l.len())).anak(kids));
        }
        let b = self.bangku();
        s.menu(vec![butir("Buat dig block otomatis (flitch aktif)", |a| a.dig_otomatis()), Menu::Garis, butir("Hapus semua dig block di flitch aktif…", move |a| a.tanya_hapus_flitch(b))]).anak(anak)
    }

    // ---------- panel flitch ----------
    /// Ubah setelan lewat salinannya; perubahan baru dicatat bila memang berbeda.
    pub fn atur_dig(&mut self, ui: &mut egui::Ui, f: impl FnOnce(&mut Self, &mut egui::Ui, &mut Setelan)) {
        let mut s = self.dig.s.clone();
        f(self, ui, &mut s);
        if s != self.dig.s {
            let mut l = self.dig.l.clone();
            let nama: Vec<(String, String)> = if s.flag.len() == self.dig.s.flag.len() { self.dig.s.flag.iter().zip(&s.flag).filter(|(a, b)| a.nama != b.nama).map(|(a, b)| (a.nama.clone(), b.nama.clone())).collect() } else { vec![] };
            for g in l.iter_mut().filter(|g| g.induk.is_some()) {
                if let Some(n) = nama.iter().find(|n| n.0 == g.flag) {
                    g.flag = n.1.clone();
                }
            }
            if s.flag != self.dig.s.flag || s.ganda_kadar != self.dig.s.ganda_kadar {
                warnai_semua(&s, &mut l);
            }
            self.dig.s = s;
            if l != self.dig.l {
                self.dig.l = l;
                self.string_berubah();
            }
            self.dig_berubah();
        }
    }
    pub fn ui_flitch(&mut self, ui: &mut egui::Ui) {
        let id = self.pilih.clone();
        if id == "fl.list" {
            penjelas(ui, "Pilih flitch di bawah. Tinggi dan RL diatur di Flitch Aktif, dig block dibuat di Dig Block.");
            for (b, i) in self.flitch_semua() {
                if ui.button(tr(format!("{} · {} dig block", nama_rl(b), i.len()))).clicked() {
                    self.pilih = format!("fl.{}", kode(b));
                }
            }
            return;
        }
        if let Some((b, idx)) = self.flitch_dari(&id, "fl.") {
            if let Some(g) = idx.iter().map(|&i| self.dig.l[i].id.clone()).find(|g| id.ends_with(&format!(".db.{g}"))) {
                self.ui_string(ui, &g);
                return;
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Buka flitch ini")).clicked() {
                    self.buka_flitch(b);
                }
                if ui.button(tr("Hapus semua dig block…")).clicked() {
                    self.tanya_hapus_flitch(b);
                }
            });
            self.ui_butir_flitch(ui, b);
            return;
        }
        if self.v.blok.is_none() {
            catatan(ui, "Import block model dulu. Flitch dan dig block dihitung dari bloknya.");
            return;
        }
        let nums: Vec<String> = self.v.model().map(|m| m.num.keys().cloned().collect()).unwrap_or_default();
        self.atur_dig(ui, |a, ui, s| {
            let b = a.bangku();
            egui::Grid::new("fl").num_columns(2).show(ui, |ui| {
                ui.label(tr("Tinggi flitch (m)"));
                angka(ui, &mut s.tinggi, 0.1, 0.1..=100.0);
                ui.end_row();
                ui.label(tr("RL atas"));
                if angka_boleh(ui, "atas", &mut s.atas, &fmt(b[0]), 90.0) {
                    s.bawah = None;
                }
                ui.end_row();
                ui.label(tr("RL bawah"));
                angka_boleh(ui, "bawah", &mut s.bawah, &fmt(b[1]), 90.0);
                ui.end_row();
                ui.label(tr("Sayatan BM"));
                egui::ComboBox::from_id_salt("fl_k").selected_text(tr(if s.komposit { "Komposit seluruh tebal" } else { "Bidang tengah" })).show_ui(ui, |ui| {
                    ui.selectable_value(&mut s.komposit, true, tr("Komposit seluruh tebal"));
                    ui.selectable_value(&mut s.komposit, false, tr("Bidang tengah"));
                });
                ui.end_row();
            });
        });
        let b = self.bangku();
        ui.horizontal_wrapped(|ui| {
            for (t, d, h) in [("▲ Flitch atas", 1.0, "Pindah ke flitch di atasnya"), ("▼ Flitch bawah", -1.0, "Pindah ke flitch di bawahnya")] {
                if ui.button(tr(t)).on_hover_text(tr(h)).clicked() {
                    let g = (b[0] - b[1]) * d;
                    self.buka_flitch([b[0] + g, b[1] + g]);
                }
            }
        });
        let b = self.bangku();
        ui.horizontal(|ui| {
            if self.flitch_aktif() {
                ui.colored_label(tema::pri(), tr(format!("✓ Flitch aktif {}", nama_rl(b))));
                if ui.small_button(tr("Matikan")).clicked() {
                    self.matikan_flitch();
                }
            } else if ui.button(tema::tebal(format!("Terapkan flitch {}", nama_rl(b)))).on_hover_text(tr("Buka Penampang 2D tepat di flitch ini")).clicked() {
                self.terapkan_flitch();
            }
        });
        if let Some(p) = self.dig.flitch.as_ref().filter(|f| f.untuk(b)).map(|f| f.periksa.clone()) {
            if p.kena > 0 {
                let c = if p.lolos == p.kena { String::new() } else { format!(", {} lolos filter ({} tersaring cut-off, {} tersaring kategori)", js::ribuan(p.lolos), js::ribuan(p.cutoff), js::ribuan(p.kategori)) };
                catatan(ui, format!("{} blok menyentuh flitch ini{c}.", js::ribuan(p.kena)));
            } else {
                ui.colored_label(tema::awas(), tr(format!("Tidak ada blok BM di {} (rentang block model RL {} – {}{}).", nama_rl(b), fmt(p.lo), fmt(p.hi), p.dekat.map_or(String::new(), |d| format!("; terdekat RL {}", fmt(d))))));
            }
        }
        ui.separator();
        ui.label(tema::judul_seksi("Tonase"));
        self.atur_dig(ui, |_, ui, s| {
            ui.horizontal(|ui| {
                ui.label(tr("Kadar untuk tonase"));
                pilih_teks(ui, "fl_g", &mut s.kadar, "otomatis", &nums, 110.0);
            });
            ui.checkbox(&mut s.lolos_saja, tr("Hanya blok yang lolos filter"));
            ui.radio_value(&mut s.surpac, false, tr("Presisi: blok dipotong tepat di garis poligon"));
            ui.radio_value(&mut s.surpac, true, tr("Seperti Surpac: blok utuh bila titik tengahnya di dalam"));
            ui.checkbox(&mut s.waste, tr("Area poligon tanpa blok BM dihitung sebagai waste"));
            if s.waste {
                ui.horizontal(|ui| {
                    ui.label(tr("Kadar waste"));
                    angka(ui, &mut s.waste_kadar, 0.01, 0.0..=1000.0);
                    ui.label(tr("SG"));
                    angka_boleh(ui, "wsg", &mut s.waste_sg, "SG BM", 60.0);
                });
                if s.surpac {
                    catatan(ui, "Cara Surpac tidak memuat waste pengisi: hanya blok yang titik tengahnya masuk.");
                }
            }
        });
        penjelas(ui, "SG blok yang ≤ 0 diatur di Block Model.");
    }

    // ---------- panel dig block ----------
    pub fn ui_dig(&mut self, ui: &mut egui::Ui) {
        let id = self.pilih.clone();
        match id.as_str() {
            "dig.str" => return self.ui_string_semua(ui),
            "dig.dest" => return self.ui_tujuan(ui),
            "dig.qc" => return self.ui_periksa(ui),
            "dig.pst" => return self.ui_preset(ui),
            "dig.fl" => {
                for (b, _) in self.flitch_semua() {
                    ui.label(tema::tebal(nama_rl(b)));
                    self.ui_butir_flitch(ui, b);
                    ui.separator();
                }
                if ui.button(tr("Rekap semua flitch (CSV)…")).clicked() {
                    self.ekspor_csv(|h| Some(h.rekap_csv()));
                }
                return;
            }
            _ => {}
        }
        if let Some(n) = id.strip_prefix("dig.pst.") {
            let n = n.to_string();
            ui.horizontal(|ui| {
                if ui.button(tr("Pakai preset ini…")).clicked() {
                    self.pakai_preset(&n);
                }
                if ui.button(tr("Hapus preset ini…")).clicked() {
                    self.hapus_preset(&n);
                }
            });
            return;
        }
        if let Some((b, idx)) = self.flitch_dari(&id, "dig.fl.") {
            if let Some(g) = idx.iter().map(|&i| self.dig.l[i].id.clone()).find(|g| id.ends_with(&format!(".{g}"))) {
                return self.ui_string(ui, &g);
            }
            if ui.button(tr("Buka flitch ini")).clicked() {
                self.buka_flitch(b);
            }
            return self.ui_butir_flitch(ui, b);
        }
        if self.v.blok.is_none() {
            catatan(ui, "Import block model dulu. Flitch dan dig block dihitung dari bloknya.");
            return;
        }
        if !self.flitch_aktif() {
            catatan(ui, "Flitch belum diterapkan. Tombol di bawah menerapkannya lebih dulu.");
        } else {
            ui.colored_label(tema::pri(), tr(format!("Flitch aktif {}", nama_rl(self.bangku()))));
        }
        if id == "dig.man" {
            self.ui_manual(ui);
        } else {
            self.ui_otomatis(ui);
        }
        ui.separator();
        self.ui_daftar(ui);
    }

    fn ui_otomatis(&mut self, ui: &mut egui::Ui) {
        if ui.button(tema::tebal("Buat dig block otomatis")).on_hover_text(tr("Dig block otomatis yang lama di flitch ini diganti; yang didigit tangan tetap")).clicked() {
            self.dig_otomatis();
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Rentang RL"));
            let atas = fmt(self.bangku()[0]);
            angka_boleh(ui, "ra", &mut self.dig.rentang[0], &atas, 56.0);
            ui.label("–");
            angka_boleh(ui, "rb", &mut self.dig.rentang[1], &tr("ore habis"), 56.0);
            let t = "Membuat dig block otomatis di setiap flitch dari RL atas ke bawah. RL bawah kosong = sampai tidak ada lagi ore.";
            if ui.add_enabled(self.dig.maju.is_none(), egui::Button::new(tr("Buat semua flitch"))).on_hover_text(tr(t)).clicked() {
                self.dig_rentang();
            }
        });
        if let Some(t) = &self.dig.maju {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr(t.clone()));
            });
        }
        if !self.dig.pesan.is_empty() {
            ui.add(egui::Label::new(self.dig.pesan.clone()).wrap());
        }
        let m = self.v.model().cloned();
        let nums: Vec<String> = m.as_ref().map(|m| m.num.keys().cloned().collect()).unwrap_or_default();
        let kats: Vec<String> = m.as_ref().map(|m| m.kat.keys().cloned().collect()).unwrap_or_default();
        egui::CollapsingHeader::new(tr("Kelas kadar")).default_open(true).show(ui, |ui| {
            self.atur_dig(ui, |_, ui, s| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr("Berdasarkan"));
                    pilih_teks(ui, "db_ra", &mut s.attr_kelas, "atribut kadar", &nums, 110.0);
                    ui.label(tr("dan"));
                    pilih_teks(ui, "db_ra2", &mut s.attr_kelas2, "satu unsur saja", &nums, 110.0);
                });
                let dua = !s.attr_kelas2.is_empty();
                let mut hapus = None;
                egui::ScrollArea::horizontal().id_salt("db_kelas").show(ui, |ui| {
                    egui::Grid::new("db_kelas").striped(true).show(ui, |ui| {
                        for t in ["Dari ≥", "s/d <"] {
                            ui.label(tema::tebal(t));
                        }
                        if dua {
                            ui.label(egui::RichText::new(format!("{} ≥", s.attr_kelas2)).strong());
                            ui.label(egui::RichText::new(format!("{} <", s.attr_kelas2)).strong());
                        }
                        for t in ["String", "Warna", "Material", ""] {
                            ui.label(tema::tebal(t));
                        }
                        ui.end_row();
                        for i in 0..s.kelas.len() {
                            angka_boleh(ui, ("lo", i), &mut s.kelas[i].lo, "", 44.0);
                            angka_boleh(ui, ("hi", i), &mut s.kelas[i].hi, "", 44.0);
                            if dua {
                                angka_boleh(ui, ("lo2", i), &mut s.kelas[i].lo2, "", 44.0);
                                angka_boleh(ui, ("hi2", i), &mut s.kelas[i].hi2, "", 44.0);
                            }
                            let mut n = s.kelas[i].no;
                            if ui.add(egui::DragValue::new(&mut n).range(1..=32000).update_while_editing(false)).changed() {
                                s.nomor_kelas(i, n);
                            }
                            if let Some(c) = warna(ui, rgb(&s.kelas[i].warna)) {
                                s.warna_kelas(i, &c);
                            }
                            ui.add(egui::TextEdit::singleline(&mut s.kelas[i].bahan).desired_width(60.0));
                            if ui.small_button("✕").on_hover_text(tr("Hapus kelas ini")).clicked() {
                                hapus = Some(i);
                            }
                            ui.end_row();
                        }
                    });
                });
                if let Some(i) = hapus {
                    s.hapus_kelas(i);
                }
                if ui.button(tr("+ Kelas")).clicked() {
                    s.tambah_kelas();
                }
                penjelas(ui, "Kelas tanpa batas bawah hanya menjadi pilihan material, tidak dipakai dig block otomatis.");
                if dua {
                    penjelas(ui, "Blok tanpa nilai unsur kedua dianggap di bawah batasnya. Versi HTML hanya membaca batas unsur pertama.");
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Simpan sebagai standar")).on_hover_text(tr("Tabel kelas dan warna material disimpan di komputer ini untuk project lain")).clicked() {
                    self.simpan_standar();
                }
                if ui.add_enabled(self.standar().is_some(), egui::Button::new(tr("Pakai standar…"))).on_disabled_hover_text(tr("Belum ada standar yang disimpan di komputer ini")).clicked() {
                    self.pakai_standar();
                }
            });
            self.ui_gaya_ssi(ui);
        });
        egui::CollapsingHeader::new(tr("Bentuk poligon")).default_open(false).show(ui, |ui| {
            self.atur_dig(ui, |_, ui, s| {
                ui.radio_value(&mut s.satu_tubuh, true, tr("Satu tubuh: blok berdekatan digabung, kelas dari kadar gabungannya"));
                ui.radio_value(&mut s.satu_tubuh, false, tr("Dipisah per kelas"));
                egui::Grid::new("db_bentuk").num_columns(2).show(ui, |ui| {
                    let b = |ui: &mut egui::Ui, t: &str, v: &mut f64, m: f64| {
                        ui.label(tr(t));
                        angka(ui, v, 0.1, 0.0..=m);
                        ui.end_row();
                    };
                    if s.satu_tubuh {
                        b(ui, "Jarak gabung (m)", &mut s.gabung, 100.0);
                    }
                    b(ui, "Lebar minimum alat (m)", &mut s.lebar, 100.0);
                    b(ui, "Luas minimum (m²)", &mut s.luas_min, 100_000.0);
                    b(ui, "Haluskan sudut (m)", &mut s.halus, 50.0);
                    ui.label(tr("Bagian yang lebih sempit"));
                    let n = |x: Sempit| match x {
                        Sempit::Perlebar => "Perlebar",
                        Sempit::Buang => "Buang",
                        Sempit::Biarkan => "Biarkan",
                    };
                    egui::ComboBox::from_id_salt("db_s").selected_text(tr(n(s.sempit))).show_ui(ui, |ui| {
                        for x in [Sempit::Perlebar, Sempit::Buang, Sempit::Biarkan] {
                            ui.selectable_value(&mut s.sempit, x, tr(n(x)));
                        }
                    });
                    ui.end_row();
                });
                ui.checkbox(&mut s.tutup_celah, tr("Satukan celah satu blok"));
                ui.checkbox(&mut s.isi_lubang, tr("Isi blok bolong di dalam poligon"));
            });
        });
        egui::CollapsingHeader::new(tr("Flag dan garis ganda")).default_open(false).show(ui, |ui| {
            self.atur_dig(ui, |a, ui, s| {
                ui.checkbox(&mut s.ganda, tr("Buat garis ganda untuk poligon berflag"));
                ui.horizontal(|ui| {
                    ui.label(tr("Geser ke dalam (m)"));
                    angka(ui, &mut s.geser, 0.05, 0.05..=20.0);
                });
                ui.radio_value(&mut s.ganda_kadar, false, tr("Warna menurut flag"));
                ui.radio_value(&mut s.ganda_kadar, true, tr("Warna sama dengan garis asli"));
                let mut hapus = None;
                for i in 0..s.flag.len() {
                    ui.push_id(("flag", i), |ui| {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut s.flag[i].aktif, "").on_hover_text(tr("Aturan aktif"));
                                ui.add(egui::TextEdit::singleline(&mut s.flag[i].nama).desired_width(120.0).hint_text(tr("Nama flag")));
                                if ui.small_button("✕").on_hover_text(tr("Hapus aturan ini")).clicked() {
                                    hapus = Some(i);
                                }
                            });
                            ui.horizontal(|ui| {
                                let f = &mut s.flag[i];
                                let mut at = f.attr.clone();
                                if pilih_teks(ui, "a", &mut at, "(atribut)", &nums.iter().chain(&kats).cloned().collect::<Vec<_>>(), 90.0) {
                                    f.kategori = kats.contains(&at) && !nums.contains(&at);
                                    f.attr = at;
                                }
                                if f.kategori {
                                    ui.add(egui::TextEdit::singleline(&mut f.kode).desired_width(100.0).hint_text(tr("kode, dipisah koma")));
                                } else {
                                    egui::ComboBox::from_id_salt("op").selected_text(&f.op).width(44.0).show_ui(ui, |ui| {
                                        for o in [">", ">="] {
                                            ui.selectable_value(&mut f.op, o.into(), o);
                                        }
                                    });
                                    angka_boleh(ui, "c", &mut f.batas, "batas", 60.0);
                                }
                            });
                            ui.horizontal(|ui| {
                                let w = if s.flag[i].warna.is_empty() { "#000000" } else { &s.flag[i].warna };
                                if let Some(c) = warna(ui, rgb(w)) {
                                    s.warna_flag(i, &c);
                                }
                                ui.label(tr("String"));
                                let mut n = s.flag[i].no.map(|n| n as f64);
                                if angka_boleh(ui, "n", &mut n, "ikut asli", 60.0) {
                                    s.nomor_flag(i, n.map(|n| n as i64));
                                }
                            });
                        });
                    });
                }
                if let Some(i) = hapus {
                    s.flag.remove(i);
                }
                if ui.button(tr("+ Aturan flag")).clicked()
                    && let Some(m) = a.v.model()
                {
                    s.tambah_flag(m);
                }
            });
            if ui.add_enabled(self.flitch_aktif(), egui::Button::new(tr("Perbarui garis ganda"))).on_disabled_hover_text(tr("Terapkan flitch dulu")).clicked() {
                self.perbarui_ganda();
            }
        });
    }

    fn ui_tujuan(&mut self, ui: &mut egui::Ui) {
        penjelas(ui, "Aturan dibaca dari atas; yang cocok pertama dipakai. Material * = semua.");
        self.atur_dig(ui, |_, ui, s| {
            let mut hapus = None;
            egui::Grid::new("dest").striped(true).show(ui, |ui| {
                for t in ["Material", "Flag?", "Tujuan", ""] {
                    ui.label(tema::tebal(t));
                }
                ui.end_row();
                for (i, t) in s.aturan.iter_mut().enumerate() {
                    ui.add(egui::TextEdit::singleline(&mut t.bahan).id_salt(("db", i)).desired_width(64.0).hint_text("*"));
                    let n = |x: Sulfida| match x {
                        Sulfida::Semua => "Semua",
                        Sulfida::Ya => "Ya",
                        Sulfida::Tidak => "Tidak",
                    };
                    egui::ComboBox::from_id_salt(("df", i)).selected_text(tr(n(t.flag))).width(58.0).show_ui(ui, |ui| {
                        for x in [Sulfida::Semua, Sulfida::Ya, Sulfida::Tidak] {
                            ui.selectable_value(&mut t.flag, x, tr(n(x)));
                        }
                    });
                    ui.add(egui::TextEdit::singleline(&mut t.tujuan).id_salt(("dt", i)).desired_width(80.0));
                    if ui.small_button("✕").on_hover_text(tr("Hapus aturan ini")).clicked() {
                        hapus = Some(i);
                    }
                    ui.end_row();
                }
            });
            if let Some(i) = hapus {
                s.aturan.remove(i);
            }
            if ui.button(tr("+ Aturan tujuan")).clicked() {
                s.aturan.push(Tujuan { bahan: String::new(), flag: Sulfida::Semua, tujuan: String::new() });
            }
            ui.horizontal(|ui| {
                ui.label(tr("Tujuan bila tidak ada yang cocok"));
                ui.add(egui::TextEdit::singleline(&mut s.tujuan).desired_width(80.0));
            });
        });
        self.ui_rekap_tujuan(ui);
    }
    fn ui_rekap_tujuan(&self, ui: &mut egui::Ui) {
        let Some(r) = self.dig.rekap.as_ref().filter(|r| !r.butir.is_empty()) else { return };
        let mut grup = |judul: &str, f: &dyn Fn(&Butir) -> String| {
            let mut m = std::collections::BTreeMap::<String, Vec<Butir>>::new();
            r.butir.iter().for_each(|b| m.entry(f(b)).or_default().push(b.clone()));
            ui.label(tema::tebal(judul));
            egui::Grid::new(("grup", judul)).striped(true).show(ui, |ui| {
                for (k, v) in m {
                    let (t, g) = jumlah(&v);
                    ui.label(if k.is_empty() { "-" } else { &k });
                    ui.label(tr(format!("{} blok", v.len())));
                    ui.label(ton_kadar(t, g));
                    ui.end_row();
                }
            });
        };
        grup("Per material", &|b| r.l[b.i].ket.to_uppercase());
        grup("Per tujuan", &|b| b.tujuan.clone());
        let (t, g) = jumlah(&r.butir);
        ui.label(tema::tebal(format!("Total {}", ton_kadar(t, g))));
    }

    fn ui_manual(&mut self, ui: &mut egui::Ui) {
        let (bahan, tujuan) = (self.nama_bahan(), self.nama_tujuan());
        let mut ganti = None;
        egui::Grid::new("man").num_columns(2).show(ui, |ui| {
            ui.label(tr("Material"));
            ui.horizontal(|ui| {
                let kini = if self.dig.s.bahan.is_empty() { "ORE".to_string() } else { self.dig.s.bahan.clone() };
                egui::ComboBox::from_id_salt("man_b").selected_text(tr(format!("{kini} · string {}", self.dig.s.nomor_warna(&kini).0))).show_ui(ui, |ui| {
                    for b in &bahan {
                        if ui.selectable_label(*b == kini, tr(format!("{b} · string {}", self.dig.s.nomor_warna(b).0))).clicked() {
                            ganti = Some(b.clone());
                        }
                    }
                });
                if let Some(c) = warna(ui, rgb(&self.dig.s.nomor_warna(&kini).1)) {
                    match self.dig.s.kelas.iter().position(|k| k.bahan.eq_ignore_ascii_case(&kini)) {
                        Some(i) => self.dig.s.warna_kelas(i, &c),
                        None => self.dig.s.warna_bahan(&kini, &c),
                    }
                    self.dig_berubah();
                }
            });
            ui.end_row();
            ui.label(tr("Material lain"));
            let id = ui.scope_id().with("lain");
            let mut t = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
            let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(90.0).hint_text(tr("ketik, Enter")));
            if r.lost_focus() && !t.trim().is_empty() {
                ganti = Some(t.trim().to_uppercase());
                t.clear();
            }
            ui.data_mut(|d| d.insert_temp(id, t));
            ui.end_row();
            ui.label(tr("Tujuan"));
            pilih_teks(ui, "man_t", &mut self.dig.tujuan, "ikut aturan", &tujuan, 110.0);
            ui.end_row();
        });
        if let Some(b) = ganti {
            self.dig.s.bahan = b;
            self.dig_berubah();
        }
        self.atur_dig(ui, |_, ui, s| {
            ui.checkbox(&mut s.snap, tr("Tempel ke sudut blok"));
        });
        if self.dig.digit.is_none() {
            if ui.button(tema::tebal("Mulai digit")).clicked() {
                self.digit_mulai(true);
            }
        } else {
            self.ui_digit_tombol(ui);
        }
        let akhir = self.dig.akhir.clone();
        if let Some(i) = self.dig.cari(&akhir).filter(|_| self.dig.digit.is_none()) {
            ui.separator();
            ui.colored_label(tema::pri(), tr(format!("✓ Dig block tersimpan: {}", judul_string(&self.dig.l[i]))));
            ui.label(self.teks_ton(self.butir(&akhir).and_then(|b| b.ton.as_ref())));
            ui.horizontal(|ui| {
                if ui.button(tr("Edit bentuk")).clicked() {
                    self.edit_mulai(&akhir);
                }
                if ui.button(tr("Properti")).clicked() {
                    self.pilih = format!("fl.{}.db.{akhir}", kode(self.bangku()));
                }
                if ui.button(tr("Hapus…")).clicked() {
                    self.tanya_hapus_string(&akhir);
                }
            });
        }
        if self.folder.is_some() && ui.button(tr("Ambil string dari penampil 3D Qt")).on_hover_text(tr("Membaca gcex_dig_qt.json di folder proyek. Menambah, tidak mengganti.")).clicked() {
            self.impor_qt();
        }
    }
    fn ui_digit_tombol(&mut self, ui: &mut egui::Ui) {
        let Some(d) = &self.dig.digit else { return };
        let (n, db) = (d.titik.len(), d.db);
        let (db, batal) = (db || d.am || d.vein.is_some(), d.am);
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(n >= 3, egui::Button::new(tr("Tutup & simpan (Enter)"))).on_disabled_hover_text(tr("Butuh minimal 3 titik")).clicked() {
                self.digit_selesai(true);
            }
            if !db && ui.add_enabled(n >= 2, egui::Button::new(tr("Simpan terbuka"))).on_disabled_hover_text(tr("Butuh minimal 2 titik")).clicked() {
                self.digit_selesai(false);
            }
            if ui.add_enabled(n > 0, egui::Button::new(tr("Hapus titik terakhir"))).on_disabled_hover_text(tr("Belum ada titik")).clicked() {
                self.digit_undo();
            }
            if batal && self.pilih.starts_with("dig") && ui.button(tr("Kembali ke As-Mined")).clicked() {
                self.pilih = "am.3".into();
            }
            if ui.button(tr("Batal")).clicked() {
                self.dig.digit = None;
            }
        });
    }

    /// Dig block di flitch aktif: pilih, cetak, ubah, hapus.
    fn ui_daftar(&mut self, ui: &mut egui::Ui) {
        let b = self.bangku();
        let l: Vec<String> = self.dig.l.iter().filter(|g| g.di_flitch(b)).map(|g| g.id.clone()).collect();
        ui.label(tema::judul_seksi(&format!("Dig block di flitch ini ({})", l.len())));
        let urung = self.dig.urung.as_ref().map_or(0, |u| u.n);
        if l.is_empty() {
            catatan(ui, "Belum ada dig block di flitch ini.");
        } else {
            let n = l.iter().filter(|g| self.dig.pilih.contains(*g)).count();
            ui.horizontal_wrapped(|ui| {
                if ui.small_button(tr("Pilih semua")).clicked() {
                    self.dig.pilih = l.iter().cloned().collect();
                }
                if ui.add_enabled(n > 0, egui::Button::new(tr("Kosongkan")).small()).on_disabled_hover_text(tr("Belum ada yang dipilih")).clicked() {
                    self.dig.pilih.clear();
                }
                if ui.add_enabled(n > 0, egui::Button::new(tr(format!("Hapus terpilih ({n})…"))).small()).on_disabled_hover_text(tr("Belum ada yang dipilih")).clicked() {
                    self.tanya_hapus_terpilih();
                }
                if ui.small_button(tr(format!("Hapus semua ({})…", l.len()))).clicked() {
                    self.tanya_hapus_flitch(b);
                }
            });
        }
        if urung > 0 && ui.small_button(tr(format!("Urungkan hapus ({urung})"))).clicked() {
            self.urungkan_hapus();
        }
        if l.is_empty() {
            return;
        }
        if self.dig.menghitung() {
            ui.spinner();
        }
        if !self.dig.s.nama.is_empty() && ui.small_button(tr("Kembalikan semua nama ke templat")).clicked() {
            self.dig.s.nama.clear();
            self.dig_berubah();
        }
        egui::ScrollArea::vertical().id_salt("db_daftar").max_height(320.0).auto_shrink([false, true]).show_rows(ui, 38.0, l.len(), |ui, r| {
            for id in &l[r] {
                let Some(i) = self.dig.cari(id) else { continue };
                ui.push_id(id, |ui| {
                    ui.set_height(38.0);
                    ui.horizontal(|ui| {
                        let mut on = self.dig.pilih.contains(id);
                        if ui.checkbox(&mut on, "").on_hover_text(tr("Pilih")).changed() && !self.dig.pilih.remove(id) {
                            self.dig.pilih.insert(id.clone());
                        }
                        if let Some(c) = warna(ui, rgb(&self.dig.l[i].warna)) {
                            self.ubah_string(id, |s, l, i| warna_str::ubah_warna(s, l, i, &c));
                        }
                        let q = self.butir(id);
                        let nama = q.map_or_else(|| judul_string(&self.dig.l[i]), |q| q.nama.clone());
                        if ui.add(egui::Button::selectable(self.dig.sorot == *id, nama).truncate()).on_hover_text(tr("Sorot dan ubah")).clicked() {
                            self.dig.sorot = id.clone();
                            self.pilih = format!("dig.fl.{}.{id}", kode(b));
                        }
                    });
                    catatan(ui, self.rincian(id));
                });
            }
        });
        self.ui_rekap_tujuan(ui);
        self.ui_ekspor_dig(ui);
    }
    /// "MATERIAL → tujuan · luas · ton @ kadar · …"
    fn rincian(&self, id: &str) -> String {
        let (Some(q), Some(i)) = (self.butir(id).or_else(|| self.dig.cari(id).and_then(|i| self.cari_butir(self.dig.l[i].db?, id))), self.dig.cari(id)) else { return "menghitung…".into() };
        let g = &self.dig.l[i];
        let mut t = format!("{} → {}{} · {} m² · {}", g.ket, q.tujuan, if g.tujuan.trim().is_empty() { "" } else { " (manual)" }, js::to_fixed(q.luas, 1), self.teks_ton(q.ton.as_ref()));
        if let Some(n) = &q.ton {
            if n.waste_luas > 0.5 {
                t += &format!(" · {} m² tanpa blok → waste {} t", js::to_fixed(n.waste_luas, 1), fmt(n.waste_ton));
            } else if n.cakupan < 0.98 {
                t += &format!(" · BM {}%", js::to_fixed(n.cakupan * 100.0, 0));
            }
            if !n.flag.is_empty() {
                t += &format!(" · ⚑ {}", n.flag.join(", "));
            }
        }
        if q.sarang > 0 {
            t += &format!(" · dikurangi {} poligon di dalamnya", q.sarang);
        }
        t
    }
    pub fn ui_butir_flitch(&mut self, ui: &mut egui::Ui, b: [f64; 2]) {
        let Some(l) = self.dig.rekap.as_ref().and_then(|r| r.semua.iter().find(|x| strdb::sama(x.0, b)).map(|x| x.1.iter().map(|q| (r.l[q.i].id.clone(), q.nama.clone())).collect::<Vec<_>>())) else {
            ui.spinner();
            return;
        };
        let (t, g) = jumlah(&self.dig.rekap.as_ref().unwrap().semua.iter().find(|x| strdb::sama(x.0, b)).unwrap().1);
        ui.label(tema::tebal(format!("{} dig block · {}", l.len(), ton_kadar(t, g))));
        for (id, nama) in l {
            if ui.link(nama).clicked() {
                self.pilih = format!("dig.fl.{}.{id}", kode(b));
            }
            catatan(ui, self.rincian(&id));
        }
    }

    /// Ubah satu string lewat fungsi inti yang juga menyesuaikan setelan warnanya.
    fn ubah_string(&mut self, id: &str, f: impl FnOnce(&mut Setelan, &mut Vec<Garis>, usize)) {
        let Some(i) = self.dig.cari(id) else { return };
        let Dig { s, l, .. } = &mut self.dig;
        f(s, l, i);
        self.string_berubah();
        self.dig_berubah();
    }
    /// Rincian dan ubahan satu string (jendela kecil di 2D dan panel Properti).
    fn ui_string(&mut self, ui: &mut egui::Ui, id: &str) {
        let Some(i) = self.dig.cari(id) else { return };
        let g = self.dig.l[i].clone();
        let q = self.butir(id).cloned().or_else(|| self.cari_butir(g.db?, id).cloned());
        let k = q.as_ref().map(|_| g.kunci());
        if let (Some(q), Some(k)) = (&q, &k) {
            let tid = ui.scope_id().with(("nama", id));
            ui.horizontal(|ui| {
                ui.label(tr("Nama"));
                let mut t = ui.data(|d| d.get_temp::<String>(tid)).unwrap_or_else(|| q.nama.clone());
                let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(170.0));
                if r.has_focus() {
                    ui.data_mut(|d| d.insert_temp(tid, t.clone()));
                }
                if r.lost_focus() {
                    ui.data_mut(|d| d.remove::<String>(tid));
                    if t != q.nama {
                        if t.trim().is_empty() { self.dig.s.nama.shift_remove(k); } else { self.dig.s.nama.insert(k.clone(), t); }
                        self.dig_berubah();
                    }
                }
            });
            if self.dig.s.nama.contains_key(k) && ui.small_button(tr("Kembalikan nama ke templat")).clicked() {
                self.dig.s.nama.shift_remove(k);
                self.dig_berubah();
            }
            let mut on = self.dig.s.cetak.get(k) != Some(&false);
            if ui.checkbox(&mut on, tr("Ikut cetak dan ekspor")).changed() {
                self.dig.s.cetak.insert(k.clone(), on);
                self.dig_berubah();
            }
            catatan(ui, self.rincian(id));
        }
        egui::Grid::new(("str", id)).num_columns(2).show(ui, |ui| {
            ui.label(tr("Nomor string"));
            let mut n = g.no;
            if ui.add(egui::DragValue::new(&mut n).range(1..=32000).update_while_editing(false)).changed() {
                self.ubah_string(id, |s, l, i| warna_str::ubah_nomor(s, l, i, n));
            }
            ui.end_row();
            ui.label(tr("Warna"));
            if let Some(c) = warna(ui, rgb(&g.warna)) {
                self.ubah_string(id, |s, l, i| warna_str::ubah_warna(s, l, i, &c));
            }
            ui.end_row();
            for (t, mut v, tujuan) in [("Material", g.ket.clone(), false), ("Tujuan", g.tujuan.clone(), true)] {
                ui.label(tr(t));
                let aturan = if tujuan { format!("{} (otomatis)", tujuan_aturan(&self.dig.s, &g.ket, q.as_ref().and_then(|q| q.ton.as_ref()).is_some_and(|t| t.ganda))) } else { String::new() };
                if teks_tunda(ui, ("isi", t, id), &mut v, &aturan, 130.0) {
                    if tujuan { self.dig.l[i].tujuan = v; } else { bm_core::digblock::setel_kelas(&mut self.dig.l, i, None, None, Some(v)); }
                    self.string_berubah();
                }
                ui.end_row();
            }
        });
        if g.induk.is_none() {
            ui.horizontal_wrapped(|ui| {
                for k in self.dig.s.kelas.clone() {
                    let c = rgb(&k.warna);
                    let on = k.no == g.no && k.warna.eq_ignore_ascii_case(&g.warna);
                    let t = egui::RichText::new(format!("{} · {}", k.bahan, k.no)).color(tema::terbaca(Color32::from_rgb(c[0], c[1], c[2]), tema::panel(), tema::tx()));
                    if ui.add(egui::Button::selectable(on, t)).on_hover_text(tr("Pakai nomor, warna, dan material kelas ini")).clicked() {
                        bm_core::digblock::setel_kelas(&mut self.dig.l, i, Some(k.no), Some(k.warna), Some(k.bahan));
                        self.string_berubah();
                    }
                }
                if ui.button(tr("Kelas…")).on_hover_text(tr("Tambah atau ubah kelas material")).clicked() {
                    self.dig.popup = None;
                    self.pilih = "dig.auto".into();
                }
            });
            catatan(ui, format!("Surpac mewarnai per nomor: warna di sini berlaku untuk semua string nomor {}.", g.no));
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(g.datar(), egui::Button::new(tr("Edit bentuk"))).on_disabled_hover_text(tr("Bentuk hanya bisa diedit untuk string mendatar")).clicked() {
                self.edit_mulai(id);
            }
            if ui.button(tr("Hapus…")).clicked() {
                self.dig.popup = None;
                self.tanya_hapus_string(id);
            }
        });
    }

    /// `dig.str`: semua string digitasi, dan digitasi bebas di sayatan mana pun
    fn ui_string_semua(&mut self, ui: &mut egui::Ui) {
        if self.dig.digit.as_ref().is_some_and(|d| !d.db) {
            self.ui_digit_tombol(ui);
        } else {
            ui.horizontal(|ui| {
                ui.label(tr("Nomor"));
                ui.add(egui::DragValue::new(&mut self.dig.no).range(1..=32000));
                ui.add(egui::TextEdit::singleline(&mut self.dig.ket).desired_width(110.0).hint_text(tr("keterangan")));
            });
            if ui.button(tr("Mulai digit string")).on_hover_text(tr("Di bidang sayatan yang sedang tampil: plan, slicer, atau garis")).clicked() {
                self.digit_mulai(false);
            }
            penjelas(ui, "Poligon tertutup yang didigit selagi flitch aktif langsung menjadi dig block.");
        }
        ui.checkbox(&mut self.dig.snap_titik, tr("Tempel ke titik string yang ada"));
        let r = ui.checkbox(&mut self.dig.semua_3d, tr("Tampilkan semua string di 3D"));
        if r.changed() {
            self.tampilan_berubah();
        }
        ui.separator();
        let mut l: Vec<(String, String)> = vec![];
        for g in &self.dig.l {
            let uk = match g.luas() {
                Some(a) => format!("{} titik · {} m²", g.titik.len(), js::to_fixed(a, 1)),
                None => format!("{} titik · {} m", g.titik.len(), js::to_fixed(g.panjang(), 1)),
            };
            let di = match (g.db, &g.induk) {
                (_, Some(_)) => format!("garis ganda{}", if g.flag.is_empty() { String::new() } else { format!(" ⚑ {}", g.flag) }),
                (Some(b), _) => format!("dig block {}", nama_rl(b)),
                _ if g.datar() => format!("Z {}", g.bidang["pos"].as_f64().map_or("-".into(), fmt)),
                _ => format!("bidang az {}° dip {}°", fmt(g.bidang["az"].as_f64().unwrap_or(0.0)), fmt(g.bidang["dip"].as_f64().unwrap_or(0.0))),
            };
            l.push((g.id.clone(), format!("{uk} · {di}")));
        }
        if l.is_empty() {
            catatan(ui, "Belum ada string.");
        }
        egui::ScrollArea::vertical().id_salt("str_daftar").max_height(380.0).auto_shrink([false, true]).show_rows(ui, 58.0, l.len(), |ui, r| {
            for (id, ket) in &l[r] {
                let Some(i) = self.dig.cari(id) else { continue };
                ui.push_id(id, |ui| {
                    ui.set_height(58.0);
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut self.dig.l[i].tampil, "").on_hover_text(tr("Tampilkan")).changed() {
                            self.string_berubah();
                        }
                        if let Some(c) = warna(ui, rgb(&self.dig.l[i].warna)) {
                            self.ubah_string(id, |s, l, i| warna_str::ubah_warna(s, l, i, &c));
                        }
                        let mut n = self.dig.l[i].no;
                        if ui.add(egui::DragValue::new(&mut n).range(1..=32000).update_while_editing(false)).changed() {
                            self.ubah_string(id, |s, l, i| warna_str::ubah_nomor(s, l, i, n));
                        }
                        let mut k = self.dig.l[i].ket.clone();
                        if teks_tunda(ui, "ket", &mut k, "", 110.0) {
                            bm_core::digblock::setel_kelas(&mut self.dig.l, i, None, None, Some(k));
                            self.string_berubah();
                        }
                    });
                    catatan(ui, ket.as_str());
                    ui.horizontal(|ui| {
                        if ui.small_button(tr("Buka bidang")).on_hover_text(tr("Buka sayatan tempat string ini berada")).clicked() {
                            self.buka_bidang(id);
                        }
                        let g = &self.dig.l[i];
                        let (tutup, ganda, db) = (g.tutup && g.datar(), g.induk.is_some(), g.db.is_some());
                        if tutup && !ganda && !db && ui.small_button(tr("Jadikan dig block")).clicked() {
                            self.string_ke_db(id);
                        }
                        if ui.small_button(tr("Hapus…")).clicked() {
                            self.tanya_hapus_string(id);
                        }
                    });
                });
            }
        });
        if !l.is_empty() {
            ui.horizontal(|ui| {
                ui.label(tr("Ekspor yang tampil:"));
                if ui.button(tr("STR…")).clicked() {
                    self.ekspor_string(Bentuk::StrTeks, false);
                }
                if ui.button(tr("DXF…")).clicked() {
                    self.ekspor_string(Bentuk::Dxf, false);
                }
            });
        }
        if self.dig.urung.is_some() && ui.button(tr("Urungkan hapus terakhir")).clicked() {
            self.urungkan_hapus();
        }
        if self.folder.is_some() && ui.button(tr("Ambil string dari penampil 3D Qt")).clicked() {
            self.impor_qt();
        }
    }
    pub fn ui_ekspor_dig(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.label(tema::judul_seksi("Ekspor flitch ini"));
        ui.horizontal_wrapped(|ui| {
            for (t, x, h) in [("STR teks…", Bentuk::StrTeks, "Surpac, bisa dibaca di editor teks"), ("STR biner…", Bentuk::StrBiner, "Surpac, koordinat tanpa pembulatan"), ("DXF…", Bentuk::Dxf, "Tiap nomor string satu layer")] {
                if ui.button(tr(t)).on_hover_text(tr(h)).clicked() {
                    self.ekspor_string(x, true);
                }
            }
            let b = self.bangku();
            if ui.button(tr("Ringkasan CSV…")).clicked() {
                self.ekspor_csv(move |h| Some(h.ringkasan_csv(b)));
            }
            if ui.button(tr("Audit per blok…")).on_hover_text(tr("Tiap blok di dalam poligon, cara presisi dan cara Surpac berdampingan")).clicked() {
                self.ekspor_csv(move |h| h.audit_csv(b));
            }
        });
        self.atur_dig(ui, |_, ui, s| {
            ui.checkbox(&mut s.keterangan_str, tr("STR teks: sertakan material (D1) dan tujuan (D2)"));
            ui.checkbox(&mut s.ssi_ikut, tr("Sertakan gaya warna .ssi"));
        });
    }

    pub fn ui_gaya_ssi(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Import .ssi…")).on_hover_text(tr("Gaya string Surpac situs: warna mengikuti nomor string")).clicked()
                && let Some(f) = rfd::FileDialog::new().set_title(tr("Pilih gaya string Surpac")).add_filter("Gaya Surpac", &["ssi"]).pick_file()
            {
                self.impor_ssi(f);
            }
            if self.dig.s.ssi.is_some() && ui.button(tr("Lepas gaya situs")).on_hover_text(tr("Ekspor berikutnya memakai gaya bawaan GC-Ex; warna yang sudah disamakan tidak berubah")).clicked() {
                self.dig.s.ssi = None;
                self.dig_berubah();
            }
        });
        if let Some((n, _)) = &self.dig.s.ssi {
            catatan(ui, format!("Gaya string: {n}"));
        }
    }
    fn ui_periksa(&mut self, ui: &mut egui::Ui) {
        penjelas(ui, "Jalankan sebelum dig plan terbit. CEGAH = jangan terbit sebelum dibereskan; PERIKSA = lihat dulu, belum tentu salah.");
        ui.horizontal(|ui| {
            if ui.button(tr("Periksa flitch aktif")).clicked() {
                self.periksa_dig(false);
            }
            if ui.button(tr("Periksa semua flitch")).clicked() {
                self.periksa_dig(true);
            }
        });
        let basi = self.periksa_basi();
        let Some(q) = &self.dig.periksa else { return };
        if basi {
            ui.colored_label(tema::awas(), tr("Dig block berubah sejak pemeriksaan ini. Periksa ulang."));
        }
        ui.label(tr(format!("{} dig block di {} flitch{}", js::ribuan(q.dig), q.flitch, q.b.map_or(String::new(), |b| format!(" ({})", nama_rl(b))))));
        if q.temuan.is_empty() {
            ui.colored_label(tema::pri(), tr(if q.dig == 0 { "Belum ada dig block untuk diperiksa." } else { "✓ Tidak ada temuan." }));
        }
        for t in &q.temuan {
            ui.separator();
            let (k, w) = if t.cegah { ("CEGAH", tema::awas()) } else { ("PERIKSA", ORANYE) };
            ui.colored_label(tema::terbaca(w, tema::panel(), tema::tx()), format!("{k} · {} · {}", t.flitch, t.nama));
            ui.add(egui::Label::new(&t.apa).wrap());
            catatan(ui, t.saran);
        }
        if ui.button(tr("Export CSV…")).clicked() {
            self.ekspor_periksa();
        }
    }
    pub fn ekspor_periksa(&mut self) {
        if self.periksa_basi() {
            let semua = self.dig.periksa.as_ref().is_some_and(|q| q.b.is_none());
            self.periksa_dig(semua);
            self.kabar("Dig block berubah sejak pemeriksaan terakhir, jadi diperiksa ulang sebelum diekspor.", false);
        }
        if let Some(q) = &self.dig.periksa {
            let h = q.csv(&self.dig.s, self.dig.saat_periksa.1);
            self.simpan_hasil(vec![h]);
        }
    }
    fn ui_preset(&mut self, ui: &mut egui::Ui) {
        penjelas(ui, "Simpan batas kelas kadar dan aturan tujuan yang sedang dipakai, supaya setiap shift memakai batas yang sama.");
        ui.horizontal(|ui| {
            ui.label(tr("Nama"));
            ui.add(egui::TextEdit::singleline(&mut self.dig.nama_preset).desired_width(130.0));
            if ui.add_enabled(!self.dig.nama_preset.trim().is_empty() && self.v.blok.is_some(), egui::Button::new(tr("Simpan preset"))).on_disabled_hover_text(tr("Isi nama preset dulu")).clicked() {
                self.simpan_preset();
            }
        });
        for (n, t, _) in self.preset() {
            ui.horizontal(|ui| {
                if ui.button(&n).on_hover_text(tr(format!("Disimpan {t}. Klik untuk memakai."))).clicked() {
                    self.pakai_preset(&n);
                }
                if ui.small_button("✕").on_hover_text(tr("Hapus preset ini")).clicked() {
                    self.hapus_preset(&n);
                }
            });
        }
    }

    // ---------- Penampang 2D ----------
    /// Tarikan kiri dipakai edit bentuk atau kotak pilih; `false` = menggeser tampilan seperti biasa.
    pub fn tarik_dig(&mut self, ui: &egui::Ui, r: &egui::Response) -> bool {
        let (asal, kini, shift) = ui.input(|i| (i.pointer.press_origin(), i.pointer.interact_pos(), i.modifiers.shift));
        if r.drag_started()
            && let Some(p) = asal
        {
            if self.dig.edit.is_some() {
                self.edit_tekan(p);
            } else if shift {
                self.kotak_mulai(p);
            }
        }
        let Some(k) = kini else { return false };
        if self.dig.edit.as_ref().is_some_and(|e| e.k.is_some()) {
            self.edit_geser(k);
            return true;
        }
        if let Some(q) = &mut self.dig.kotak {
            q[1] = k;
            return true;
        }
        false
    }
    fn titik_layar(&self, g: &Garis) -> Vec<Pos2> {
        let o = self.v.area.off;
        g.titik.iter().map(|q| self.v.p2.ke_layar([q[0] + o[0], q[1] + o[1]], self.v.layar, self.v.zx)).collect()
    }
    pub fn lukis_dig(&self, ui: &egui::Ui, p: &egui::Painter, r: &egui::Response) {
        if !self.v.dua_d {
            return;
        }
        let datar = self.v.say.geom(&self.v.area).datar;
        let l = self.v.layar;
        let garis = |t: &[Pos2], tutup: bool, s: Stroke| {
            let mut t = t.to_vec();
            if tutup && t.len() > 2 {
                t.push(t[0]);
            }
            p.add(egui::Shape::line(t, s));
        };
        if datar {
            let b = self.bangku();
            for g in self.dig.l.iter().filter(|g| self.dig.pilih.contains(&g.id) && g.tampil && g.di_flitch(b)) {
                let mut t = self.titik_layar(g);
                t.push(t[0]);
                p.extend(egui::Shape::dashed_line(&t, Stroke::new(3.5, MERAH.gamma_multiply(0.9)), 8.0, 5.0));
            }
            if let Some(i) = self.dig.cari(&self.dig.sorot).filter(|&i| self.dig.edit.is_none() && self.dig.l[i].tampil && self.dig.l[i].datar()) {
                garis(&self.titik_layar(&self.dig.l[i]), self.dig.l[i].tutup, Stroke::new(5.0, Color32::from_rgba_unmultiplied(196, 154, 76, 217)));
            }
        }
        if let Some([a, b]) = self.dig.kotak {
            p.rect(Rect::from_two_pos(a, b), 0.0, MERAH.gamma_multiply(0.12), Stroke::new(1.2, MERAH), egui::StrokeKind::Middle);
        }
        let kursor = r.hover_pos().or(r.interact_pointer_pos());
        if let Some(d) = &self.dig.digit {
            let mut t: Vec<Pos2> = d.t2.iter().map(|q| self.v.p2.ke_layar(*q, l, self.v.zx)).collect();
            for q in &t {
                p.circle_filled(*q, 3.0, ORANYE);
            }
            let awal = t.first().copied();
            t.extend(kursor);
            garis(&t, false, Stroke::new(2.5, ORANYE));
            if let Some(a) = awal {
                p.circle(a, 6.0, Color32::WHITE, Stroke::new(2.0, ORANYE));
                if d.t2.len() >= 3 && kursor.is_some_and(|k| (k - a).length() < 10.0) {
                    p.text(a + vec2(10.0, -10.0), egui::Align2::LEFT_BOTTOM, "klik: tutup string", egui::FontId::proportional(12.0), tema::tx());
                }
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if let Some(g) = self.garis_edit().filter(|_| datar) {
            let t = self.titik_layar(g);
            garis(&t, g.tutup, Stroke::new(3.0, ORANYE));
            let n = if g.tutup { t.len() } else { t.len().saturating_sub(1) };
            for k in 0..n {
                p.circle(t[k] + (t[(k + 1) % t.len()] - t[k]) / 2.0, 3.5, tema::panel(), Stroke::new(1.0, ORANYE));
            }
            for q in &t {
                p.rect(Rect::from_center_size(*q, vec2(9.0, 9.0)), 1.0, Color32::WHITE, Stroke::new(1.5, ORANYE), egui::StrokeKind::Middle);
            }
            if let Some(s) = self.dig.edit.as_ref().and_then(|e| e.tempel) {
                p.circle_stroke(self.v.p2.ke_layar(s, l, self.v.zx), 8.0, Stroke::new(2.0, Color32::from_rgb(0x2f, 0x9e, 0x44)));
            }
            if kursor.is_some_and(|k| self.kena_edit(k).is_some()) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
        }
    }
    /// Bilah digitasi / edit bentuk, dan jendela kecil string yang diklik.
    pub fn ui_dig_layar(&mut self, ui: &mut egui::Ui, l: Rect) {
        if !self.v.dua_d {
            return;
        }
        let bilah = |ui: &mut egui::Ui, f: &mut dyn FnMut(&mut egui::Ui)| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_size(l.left_top() + vec2(8.0, 26.0), vec2(430.0_f32.min(l.width() - 16.0), 200.0))), |ui| {
                egui::Frame::new().fill(tema::panel()).stroke(Stroke::new(1.0, ORANYE)).inner_margin(8).corner_radius(3).show(ui, f);
            });
        };
        if let Some(d) = self.dig.digit.as_ref().filter(|_| self.v.alat == Alat::Tidak) {
            let t = match &d.jalan {
                Some((a, t)) => format!("{} titik · {} m² · {}", d.titik.len(), js::to_fixed(*a, 1), self.teks_ton(t.as_ref())),
                None => format!("{} titik{}", d.titik.len(), if d.titik.len() < 3 { " · klik minimal 3 titik untuk poligon" } else { "" }),
            };
            let j = format!("Digit {} di {}", if d.am { "poligon AS-MINED".into() } else if d.vein.is_some() { "poligon SOLID VEIN".into() } else if d.db { self.dig.s.bahan.clone() } else { "string".into() }, d.label);
            bilah(ui, &mut |ui| {
                ui.label(tema::tebal(&j));
                ui.add(egui::Label::new(&t).wrap());
                self.ui_digit_tombol(ui);
            });
            return;
        }
        if let Some(e) = &self.dig.edit {
            let (id, n) = (e.id.clone(), e.riwayat.len());
            let Some(g) = self.garis_edit() else { return };
            let vein = e.vein.is_some();
            let nama = match &e.am {
                _ if vein => format!("poligon vein {}", e.vein.as_ref().and_then(|v| self.sv.d.per()?.poligon.iter().find(|x| x.id == *v)).map_or("", |x| x.label())),
                Some(a) => format!("poligon {}", self.tb.rinci(a).map_or("as-mined", |r| &r.kode)),
                None => judul_string(g),
            };
            let j = format!("Edit bentuk {nama} · {} m²", g.luas().map_or("-".into(), |a| js::to_fixed(a, 1)));
            let t = self.butir(&id).map(|b| self.teks_ton(b.ton.as_ref()));
            bilah(ui, &mut |ui| {
                ui.label(tema::tebal(&j));
                if let Some(t) = &t {
                    ui.add(egui::Label::new(tr(t)).wrap());
                }
                catatan(ui, "Tarik titik. Tarik bulatan di tengah garis untuk menambah titik. Shift+klik menghapus titik.");
                ui.horizontal(|ui| {
                    if ui.add_enabled(n > 0, egui::Button::new(tr("Urungkan (Ctrl+Z)"))).on_disabled_hover_text(tr("Belum ada perubahan")).clicked() {
                        self.edit_undo();
                    }
                    if ui.button(tr("Selesai (Enter)")).clicked() {
                        self.edit_selesai();
                    }
                    if vein && ui.button(tr("Batal")).on_hover_text(tr("Buang perubahan bentuk ini")).clicked() {
                        self.edit_batal();
                    }
                });
            });
            return;
        }
        let Some(p) = self.dig.popup else { return };
        let id = self.dig.sorot.clone();
        if self.dig.cari(&id).is_none() {
            self.dig.popup = None;
            return;
        }
        let mut buka = true;
        let di = pos2((p.x + 12.0).min(l.right() - 290.0).max(l.left()), (p.y + 12.0).min(l.bottom() - 330.0).max(l.top()));
        egui::Window::new(tr("Dig block")).id(egui::Id::unique("db_popup").with(&id)).open(&mut buka).default_pos(di).resizable(false).collapsible(false).default_width(270.0).show(ui.ctx(), |ui| {
            ui.set_max_width(270.0);
            self.ui_string(ui, &id);
        });
        if !buka {
            self.dig.popup = None;
            self.dig.sorot.clear();
        }
    }
    /// RL tengah flitch aktif, untuk keterangan tampilan.
    pub fn label_flitch(&self) -> Option<Arc<str>> {
        self.flitch_aktif().then(|| {
            let b = self.bangku();
            format!("Flitch {} · tengah {} · {}", nama_rl(b), fmt(tengah(b)), if self.dig.s.komposit { "komposit" } else { "bidang tengah" }).into()
        })
    }
}
