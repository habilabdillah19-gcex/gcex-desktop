//! Node dan panel Solid Vein Aktual (trial).
use crate::bahasa::tr;
use crate::rapi::penjelas;
use crate::pohon::{Menu, Simpul, butir};
use crate::ui_blok::angka;
use crate::ui_dig::{angka_boleh, catatan, nama_rl, teks_tunda};
use crate::ui_lapor::{daftar, tabel};
use crate::ui_tambang::{pilihan, tanggal};
use crate::vein::periode_node;
use crate::{App, tema};
use bm_core::pilih::rgb;
use bm_core::reporting::{Gaya, Tabel};
use bm_core::strdb::sama;
use bm_core::vein::geometri::Cara;
use bm_core::vein::laporan::{BAGIAN, Isi};
use bm_core::vein::{Hasil, Periode, ZAtap, f2};
use bm_core::{js, waktu};
use eframe::egui::{self, Color32};

fn awas(ui: &mut egui::Ui, t: impl Into<String>) {
    ui.add(egui::Label::new(egui::RichText::new(tr(t)).small().color(tema::awas())).wrap());
}
fn id(v: f64, d: usize) -> String {
    js::ribuan_id(v, d)
}
fn pesan(ui: &mut egui::Ui, p: &(String, bool)) {
    if !p.0.is_empty() {
        if p.1 { awas(ui, &p.0) } else { catatan(ui, &p.0) }
    }
}

impl App {
    // ---------- pohon ----------
    pub fn simpul_vein(&self, s: Simpul) -> Simpul {
        if self.v.blok.is_none() {
            return s.ket("trial");
        }
        let d = &self.sv.d;
        let mut anak: Vec<Simpul> = (0..d.periode.len()).map(|i| self.simpul_periode(i)).collect();
        anak.push(Simpul::tindakan("sv.+", "+ Tambah periode…", |a| a.tambah_periode()));
        let mut menu = vec![butir("Tambah periode…", |a| a.tambah_periode())];
        if d.per().is_some_and(|p| !p.poligon.is_empty()) {
            menu.push(butir("Bangun solid periode aktif", |a| a.bangun_vein()));
        }
        s.ket(if d.periode.is_empty() { "trial".into() } else { format!("{} periode", d.periode.len()) }).centang(self.sv.tampil, |a, on| a.tampilkan_vein(on)).menu(menu).anak(anak)
    }
    fn simpul_periode(&self, i: usize) -> Simpul {
        let d = &self.sv.d;
        let p = &d.periode[i];
        let id0 = format!("sv.p.{}", p.id);
        let lv = d.tingkat(i);
        // tindakan dari menu berlaku untuk periode ini, bukan yang sedang aktif
        let di = |f: fn(&mut App)| {
            let k = p.id.clone();
            move |a: &mut App| {
                a.pilih_periode(&k);
                f(a);
            }
        };
        let mut menu = vec![];
        if !p.poligon.is_empty() {
            menu.extend([butir("Lihat di 3D (zoom ke vein)", di(|a| a.lihat_vein())), butir("Bangun solid", di(|a| a.bangun_vein())), Menu::Garis]);
        }
        if p.hasil.is_some() {
            menu.extend([butir("Export DTM + STR Surpac", di(|a| a.ekspor_vein(0))), butir("Export DXF 3DFACE", di(|a| a.ekspor_vein(1))), butir("Export CSV volume", di(|a| a.ekspor_vein(2))), Menu::Garis]);
        }
        let (n, h) = (p.id.clone(), p.id.clone());
        menu.push(butir("Ganti nama…", move |a| a.pilih = format!("sv.p.{n}")));
        menu.push(butir("Hapus periode…", move |a| a.tanya_hapus_periode(&h)));
        let titik = self.jumlah_titik_vein();
        let mut flitch: Vec<Simpul> = lv.iter().map(|(b, l)| Simpul::baru(format!("{id0}.lv.{}", js::to_fixed(b[0], 3)), nama_rl(*b)).ket(format!("{} pol", l.len()))).collect();
        flitch.push(Simpul::tindakan(&format!("{id0}.poly.+"), "+ Digit poligon di flitch kerja", di(|a| a.digit_vein())));
        let pulau = p.hasil.iter().flat_map(|h| &h.pulau).map(|s| {
            let (k, n) = (p.id.clone(), s.n);
            Simpul::baru(format!("{id0}.isl.{n}"), format!("Pulau #{n} RL {}–{}", f2(s.top), f2(s.bot)))
                .ket(format!("{} m³{}", id(s.vol, 0), if s.tertutup { "" } else { " · terbuka" }))
                .centang(s.tampak, move |a, on| a.tampilkan_pulau(&k, n, on))
        });
        let anak = vec![
            Simpul::baru(format!("{id0}.pts"), "Titik atap").ket(if d.titik.is_empty() { String::new() } else { format!("{}/{}", js::ribuan(titik), js::ribuan(d.titik.len())) }).redup(d.titik.is_empty()),
            Simpul::baru(format!("{id0}.poly"), "Poligon per flitch").ket(if p.poligon.is_empty() { String::new() } else { format!("{} flitch", lv.len()) }).redup(p.poligon.is_empty()).anak(flitch),
            Simpul::baru(format!("{id0}.par"), "Parameter & bangun"),
            Simpul::baru(format!("{id0}.rep"), "Report block model dalam solid").ket(if p.hasil.is_some() { "BM mentah" } else { "bangun solid dulu" }).redup(p.hasil.is_none()),
            Simpul::baru(format!("{id0}.res"), format!("Solid ({})", p.hasil.as_ref().map_or(0, |h| h.pulau.len()))).redup(p.hasil.is_none()).anak(pulau.collect()),
        ];
        let ket = [(!p.poligon.is_empty()).then(|| format!("{} pol", p.poligon.len())), p.hasil.as_ref().map(|h| format!("{} solid", h.pulau.len()))];
        Simpul::baru(id0, &p.nama).ket(ket.into_iter().flatten().collect::<Vec<_>>().join(" · ")).menu(menu).anak(anak)
    }

    // ---------- panel ----------
    pub fn ui_vein(&mut self, ui: &mut egui::Ui) {
        if self.v.blok.is_none() {
            catatan(ui, "Belum ada block model. Import dulu di node Block Model. Flitch dan SG mengikuti block model aktif.");
            return;
        }
        self.ui_periode_vein(ui);
        let Some(p) = self.sv.d.per() else { return };
        let (dasar, sub) = (format!("sv.p.{}", p.id), self.pilih.clone());
        let sub = sub.strip_prefix("sv.p.").and_then(|s| s.split('.').nth(1)).unwrap_or("");
        let kini = match sub {
            "lv" => "poly",
            "isl" => "res",
            x => x,
        };
        ui.horizontal_wrapped(|ui| {
            for (k, t) in [("", "Periode"), ("pts", "Titik atap"), ("poly", "Poligon"), ("par", "Parameter"), ("res", "Solid"), ("rep", "Report")] {
                if ui.selectable_label(kini == k, tr(t)).clicked() {
                    self.pilih = if k.is_empty() { dasar.clone() } else { format!("{dasar}.{k}") };
                }
            }
        });
        ui.separator();
        match kini {
            "pts" => self.ui_titik_vein(ui),
            "poly" => self.ui_poligon_vein(ui),
            "par" => self.ui_par_vein(ui),
            "res" => self.ui_solid_vein(ui),
            "rep" => self.ui_report_vein(ui),
            _ => self.ui_ringkas_vein(ui),
        }
    }
    fn ui_periode_vein(&mut self, ui: &mut egui::Ui) {
        let l: Vec<(String, String)> = self.sv.d.periode.iter().map(|p| (p.id.clone(), p.nama.clone())).collect();
        if l.is_empty() {
            penjelas(ui, "Tubuh vein yang benar-benar tergali: poligon per flitch dan titik atap hasil pick-up disambung menjadi solid tertutup, seperti di Surpac. Poligon dan solid dikelompokkan per periode.");
            if ui.button(tema::tebal("Tambah periode")).clicked() {
                self.tambah_periode();
            }
            return;
        }
        let mut k = self.sv.d.per().map_or(String::new(), |p| p.id.clone());
        ui.horizontal(|ui| {
            ui.label(tr("Periode"));
            if daftar(ui, "sv_per", &mut k, &l, "", 130.0) {
                // panel yang sama untuk periode yang dipilih
                let s = periode_node(&self.pilih).and_then(|_| self.pilih.splitn(4, '.').nth(3)).filter(|s| ["pts", "poly", "par", "res", "rep"].contains(s)).map_or(String::new(), |s| format!(".{s}"));
                self.pilih = format!("sv.p.{k}{s}");
                self.pilih_periode(&k);
            }
            if ui.button(tr("+ Periode")).on_hover_text(tr("Periode baru, misalnya mingguan atau bulanan")).clicked() {
                self.tambah_periode();
            }
        });
    }
    fn ui_ringkas_vein(&mut self, ui: &mut egui::Ui) {
        let Some(p) = self.sv.d.per() else { return };
        let (k, mut nama, mut dari, mut sampai) = (p.id.clone(), p.nama.clone(), p.dari.clone(), p.sampai.clone());
        let mut ubah = [false; 2];
        egui::Grid::new(("sv_per", &k)).num_columns(2).show(ui, |ui| {
            ui.label(tr("Nama"));
            ubah[0] = teks_tunda(ui, "nama", &mut nama, "mis. Nov-2026 W1", 150.0);
            ui.end_row();
            ui.label(tr("Dari tanggal"));
            ubah[1] |= tanggal(ui, "dari", &mut dari);
            ui.end_row();
            ui.label(tr("Sampai"));
            ubah[1] |= tanggal(ui, "sampai", &mut sampai);
            ui.end_row();
        });
        if ubah[0] {
            self.nama_periode(&k, &nama);
        }
        if ubah[1] && let Some(p) = self.sv.d.per_mut() {
            (p.dari, p.sampai) = (dari, sampai);
            self.vein_berubah();
        }
        penjelas(ui, "Tanggal hanya catatan. Data panel ini berdiri sendiri: tidak mengambil apa pun dari Dig Block atau As-Mined, kecuali saat disalin dengan tombolnya.");
        let Some(p) = self.sv.d.per() else { return };
        let t = [format!("{} titik atap", js::ribuan(self.sv.d.titik.len())), format!("{} poligon", p.poligon.len()), p.hasil.as_ref().map_or("solid belum dibangun".into(), |h| format!("{} solid, {} m³", h.pulau.len(), id(h.volume(), 1)))];
        ui.label(t.join(" · "));
        let (ada, basi) = (!p.poligon.is_empty(), p.basi && p.hasil.is_some());
        if basi {
            awas(ui, "Poligon, titik, atau parameter berubah sesudah solid ini dibangun. Bangun solid lagi.");
        }
        ui.horizontal_wrapped(|ui| {
            self.tombol_bangun(ui);
            if ui.add_enabled(ada, egui::Button::new(tr("Lihat di 3D"))).on_disabled_hover_text(tr("Belum ada poligon di periode ini")).clicked() {
                self.lihat_vein();
            }
            if ui.button(tr("Hapus periode…")).clicked() {
                self.tanya_hapus_periode(&k);
            }
        });
        pesan(ui, &self.sv.pesan);
    }
    fn tombol_bangun(&mut self, ui: &mut egui::Ui) {
        let bangun = self.sv.jalan.as_ref().is_some_and(|j| j.1);
        let ada = self.sv.d.i_aktif().is_some_and(|i| !self.sv.d.poligon(i).is_empty());
        let t = if bangun { "Membangun…" } else { "Bangun solid" };
        if ui.add_enabled(self.sv.jalan.is_none() && ada, egui::Button::new(tema::tebal(t))).on_disabled_hover_text(tr(if ada { "Solid sedang disusun" } else { "Belum ada poligon di periode ini" })).clicked() {
            self.bangun_vein();
        }
        if bangun {
            ui.spinner();
        }
    }

    fn ui_titik_vein(&mut self, ui: &mut egui::Ui) {
        let (kerja, tampil) = (self.flitch_vein(), self.flitch_vein_tampil());
        let ada = !self.sv.d.titik.is_empty();
        ui.horizontal_wrapped(|ui| {
            if ui.button(tema::tebal("Import titik atap…")).on_hover_text(tr(".csv / .txt / .str / .dxf")).clicked() {
                self.pilih_titik_vein();
            }
            if ada && ui.button(tr("Hapus semua titik…")).clicked() {
                self.tanya_hapus_titik_vein(None);
            }
        });
        self.sv.pesan_titik.iter().for_each(|p| pesan(ui, p));
        if !ada {
            catatan(ui, "Belum ada titik atap. Import hasil survey atap galian: CSV (ID, X, Y, Z, kode), STR, atau DXF.");
            return;
        }
        let mut aksi: Option<Box<dyn FnOnce(&mut App)>> = None;
        for f in self.sv.berkas().iter() {
            let n = f.nama.clone();
            ui.push_id(&n, |ui| {
                ui.horizontal(|ui| {
                    let mut on = !self.sv.d.saring.mati.contains(&n);
                    if ui.checkbox(&mut on, "").on_hover_text(tr("Pakai titik file ini")).changed() {
                        let n = n.clone();
                        aksi = Some(Box::new(move |a| a.nyalakan_berkas(&n, on)));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("✕").on_hover_text(tr("Hapus titik file ini")).clicked() {
                            let n = n.clone();
                            aksi = Some(Box::new(move |a| a.tanya_hapus_titik_vein(Some(n))));
                        }
                        if let Some(b) = f.b
                            && ui.selectable_label(tampil && sama(b, kerja), tr("Buka")).on_hover_text(tr("Jadikan flitch kerja dan buka plan-nya")).clicked()
                        {
                            aksi = Some(Box::new(move |a| a.buka_flitch_vein(b)));
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(&n).truncate()).on_hover_text(&n));
                    });
                });
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.label(tr("RL"));
                    let isian = self.sv.d.saring.flitch.get(&n).copied();
                    let lama = isian.unwrap_or(f.b.map_or([None; 2], |b| b.map(Some)));
                    let mut b = lama;
                    let mut ubah = false;
                    for (k, t) in [(0, "atas"), (1, "bawah")] {
                        ubah |= angka_boleh(ui, k, &mut b[k], t, 52.0);
                    }
                    if ubah && b != lama {
                        let n = n.clone();
                        aksi = Some(Box::new(move |a| {
                            a.sv.d.saring.flitch.insert(n, b);
                            a.vein_berubah();
                        }));
                    }
                    ui.small(format!("{} titik{}", js::ribuan(f.n), f.z.map_or(String::new(), |z| format!(" · Z {}–{}", f2(z[0]), f2(z[1])))));
                });
                if f.b.is_none() {
                    awas(ui, "Nama file tidak memuat RL flitch: isi RL atas dan bawah.");
                }
            });
        }
        penjelas(ui, "Import ulang file bernama sama mengganti titik file itu. RL flitch dibaca dari nama file (mis. …_235-5_234_… = RL 235,5–234), bukan dari Z titiknya, karena atap galian naik turun melewati batas flitch.");
        ui.label(tema::judul_seksi("Saring manual menurut Z"));
        let mut z = self.sv.d.saring.z;
        let pita = self.sv.d.pita(Some(kerja));
        ui.horizontal(|ui| {
            ui.label(tr("RL min"));
            let mut u = angka_boleh(ui, "z0", &mut z[0], &f2(pita[0]), 60.0);
            ui.label(tr("maks"));
            u |= angka_boleh(ui, "z1", &mut z[1], &f2(pita[1]), 60.0);
            if ui.add_enabled(self.sv.d.pita_manual(), egui::Button::new(tr("Kosongkan"))).on_disabled_hover_text(tr("Saringan sudah kosong")).on_hover_text(tr("Kosong = titik milik flitch kerja menurut filenya")).clicked() {
                (z, u) = ([None; 2], true);
            }
            if u {
                self.sv.d.saring.z = z;
                self.vein_berubah();
            }
        });
        let n = self.jumlah_titik_vein();
        let apa = if self.sv.d.pita_manual() { format!("pita RL {}–{}", f2(pita[0]), f2(pita[1])) } else { format!("flitch kerja RL {}–{}", f2(kerja[0]), f2(kerja[1])) };
        catatan(ui, format!("{} dari {} titik dipakai untuk {apa}. Titik ini ditempeli saat mendigit. Saringan ini hanya mengatur titik yang tampil, tidak mengubah solid.", js::ribuan(n), js::ribuan(self.sv.d.titik.len())));
        if let Some(f) = aksi {
            f(self);
        }
    }

    fn ui_poligon_vein(&mut self, ui: &mut egui::Ui) {
        let (b, tampil) = (self.flitch_vein(), self.flitch_vein_tampil());
        ui.label(tema::judul_seksi("Flitch kerja Solid Vein"));
        egui::Grid::new("sv_fl").num_columns(2).show(ui, |ui| {
            for (k, t, v) in [(0, "Tinggi flitch", b[0] - b[1]), (1, "RL atas", b[0]), (2, "RL bawah", b[1])] {
                ui.label(tr(t));
                let mut x = Some(js::r_fixed(v, 3));
                if angka_boleh(ui, k, &mut x, "", 80.0) && let Some(x) = x {
                    self.atur_flitch_vein(k, x);
                }
                ui.end_row();
            }
        });
        let mut l: Vec<[f64; 2]> = vec![];
        for f in self.sv.berkas().iter().filter(|f| !self.sv.d.saring.mati.contains(&f.nama)) {
            l.extend(f.b.filter(|b| !l.iter().any(|x| sama(*x, *b))));
        }
        l.sort_by(|a, b| b[0].total_cmp(&a[0]));
        if !l.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Dari file titik:"));
                for x in l {
                    if ui.selectable_label(tampil && sama(x, b), tr(format!("RL {}–{}", f2(x[0]), f2(x[1])))).clicked() {
                        self.buka_flitch_vein(x);
                    }
                }
            });
        }
        if tampil {
            catatan(ui, format!("Flitch kerja RL {}–{} sedang tampil di Penampang 2D.", f2(b[0]), f2(b[1])));
        } else if ui.button(tr("Buka plan flitch kerja (2D)")).clicked() {
            self.buka_flitch_vein(b);
        }
        penjelas(ui, "Flitch ini milik panel Solid Vein saja, tidak mengubah flitch Dig Block atau As-Mined.");
        ui.label(tema::judul_seksi("Buat poligon"));
        if self.dig.digit.as_ref().is_some_and(|d| d.vein.is_some()) {
            ui.colored_label(tema::pri(), tr("Sedang mendigit poligon. Klik di Penampang 2D, klik titik pertama untuk menutup."));
        } else if ui.button(tema::tebal("Digit poligon vein")).on_hover_text(tr("Poligon tertutup di plan flitch kerja. Satu poligon per pulau per flitch.")).clicked() {
            self.digit_vein();
        }
        let ada = [!self.sv.d.titik.is_empty(), !self.tb.am.data.atap.is_empty(), !self.tb.am.data.poligon.is_empty()];
        let mut par = self.sv.d.per().map(|p| p.par.clone());
        if let Some(p) = &mut par {
            let mut ubah = ui.checkbox(&mut p.snap, tr("Tempel ke titik atap saat mendigit")).changed();
            ui.horizontal(|ui| {
                ui.label(tr("Sisi terpanjang garis luar (m)"));
                ubah |= angka(ui, &mut p.sisi, 0.5, 0.0..=1000.0);
            })
            .response
            .on_hover_text(tr("Dua titik dianggap satu tubuh bila bisa dihubungkan segitiga dengan sisi sependek ini. Kecil mengikuti lekuk dan memisah pulau, besar lebih membulat dan menyatukan."));
            if ubah {
                self.sv.d.per_mut().unwrap().par = p.clone();
                self.vein_berubah();
            }
        }
        if ui.add_enabled(ada[0], egui::Button::new(tr("Garis luar otomatis (semua file)"))).on_disabled_hover_text(tr("Belum ada titik atap")).on_hover_text(tr("Usulan poligon dari gugus titik atap tiap file yang RL flitchnya diketahui")).clicked() {
            self.garis_luar_vein();
        }
        ui.label(tr("Dari titik atap As-Mined:"));
        ui.horizontal(|ui| {
            for (s, t) in [(false, "Flitch aktif"), (true, "Semua flitch")] {
                if ui.push_id("atap", |ui| ui.add_enabled(ada[1], egui::Button::new(tr(t))).on_disabled_hover_text(tr("Belum ada titik atap di As-Mined")).clicked()).inner {
                    self.vein_dari_atap(s);
                }
            }
        });
        ui.label(tr("Salin poligon As-Mined:"));
        ui.horizontal(|ui| {
            for (s, t) in [(false, "Flitch aktif"), (true, "Semua flitch")] {
                if ui.push_id("am", |ui| ui.add_enabled(ada[2], egui::Button::new(tr(t))).on_disabled_hover_text(tr("Belum ada poligon As-Mined")).clicked()).inner {
                    self.vein_dari_poligon(s);
                }
            }
        });
        pesan(ui, &self.sv.pesan);
        ui.label(tema::judul_seksi("Poligon periode ini"));
        self.ui_daftar_vein(ui, b, tampil);
    }
    fn ui_daftar_vein(&mut self, ui: &mut egui::Ui, kerja: [f64; 2], tampil: bool) {
        let Some(p) = self.sv.d.per() else { return };
        if p.poligon.is_empty() {
            catatan(ui, "Belum ada poligon.");
            return;
        }
        let mut l: Vec<_> = p.poligon.iter().map(|x| (x.id.clone(), x.label().to_string(), x.b, x.aktif, format!("{} titik · {} m² · {}", x.p.len(), id(x.luas(), 0), x.asal()))).collect();
        l.sort_by(|a, b| b.2[0].total_cmp(&a.2[0]));
        let mut akhir = None;
        for (k, n, b, mut on, ket) in l {
            if akhir != Some(b) {
                akhir = Some(b);
                let t = nama_rl(b);
                if ui.selectable_label(tampil && sama(b, kerja), tema::tebal(&t)).on_hover_text(tr("Buka flitch ini")).clicked() {
                    self.buka_flitch_vein(b);
                }
            }
            ui.push_id(&k, |ui| {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut on, "").on_hover_text(tr("Ikut dibangun")).changed() {
                        self.aktifkan_vein(&k, on);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("✕").on_hover_text(tr("Hapus poligon")).clicked() {
                            self.tanya_hapus_vein(&k);
                        }
                        let sedang = self.dig.edit.as_ref().is_some_and(|e| e.vein.as_ref() == Some(&k));
                        if ui.selectable_label(sedang, tr("Edit")).on_hover_text(tr("Geser, sisipkan, atau hapus titik di Penampang 2D")).clicked() && !sedang {
                            self.edit_vein(&k);
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(&n).truncate()).on_hover_text(&n));
                    });
                });
                catatan(ui, ket);
            });
        }
        if ui.button(tr("Lihat poligon di 3D")).clicked() {
            self.lihat_vein();
        }
    }

    fn ui_par_vein(&mut self, ui: &mut egui::Ui) {
        let Some(lama) = self.sv.d.per().map(|p| p.par.clone()) else { return };
        let mut p = lama.clone();
        egui::Grid::new("sv_par").num_columns(2).show(ui, |ui| {
            ui.label(tr("Jarak sambung maks (m)")).on_hover_text(tr("Poligon dua flitch berurutan disambung bila jarak datarnya tidak lebih dari ini. Yang lebih jauh menjadi pulau terpisah."));
            angka(ui, &mut p.jarak, 0.5, 0.0..=10000.0);
            ui.end_row();
            ui.label(tr("Cara menyambung"));
            pilihan(ui, "cara", &mut p.cara, &[(Cara::Min, "Luas permukaan minimum"), (Cara::Equi, "Equi-angular"), (Cara::Prop, "Proporsional keliling")], 150.0);
            ui.end_row();
            ui.label(tr("Z atap poligon"));
            pilihan(ui, "zatap", &mut p.z, &[(ZAtap::Tin, "Triangulasi titik atap (Surpac)"), (ZAtap::Idw, "IDW radius (cara lama)"), (ZAtap::Datar, "Datar = RL atas flitch")], 150.0);
            ui.end_row();
            ui.label(tr("Radius IDW (m)")).on_hover_text(tr("Untuk IDW, dan cadangan triangulasi di luar jangkauan titik"));
            angka(ui, &mut p.radius, 0.5, 0.1..=10000.0);
            ui.end_row();
            ui.label(tr("Pita RL titik ± (m)")).on_hover_text(tr("Untuk file yang RL flitchnya tidak diketahui: titik yang Z-nya sedekat ini dari RL atas flitch dipakai"));
            angka(ui, &mut p.tol, 0.05, 0.0..=1000.0);
            ui.end_row();
            ui.label(tr("SG (t/m³)"));
            angka(ui, &mut p.sg, 0.01, 0.0..=20.0);
            ui.end_row();
        });
        ui.checkbox(&mut p.atap_titik, tr("Atap pulau teratas mengikuti titik atap di dalam poligon"));
        ui.checkbox(&mut p.gabung, tr("Gabung poligon bertampalan")).on_hover_text(tr("Poligon yang bertampalan di flitch yang sama menjadi satu tubuh dengan atap tertinggi, supaya tampalannya tidak terhitung dua kali"));
        ui.checkbox(&mut p.satukan, tr("Satukan pulau yang bertampalan")).on_hover_text(tr("Seperti Solid > Boolean > Union di Surpac"));
        ui.checkbox(&mut p.kumulatif, tr("Kumulatif: ikutkan poligon periode sebelumnya"));
        ui.checkbox(&mut p.daftar, tr("Daftarkan ke Import Wireframe Geologi")).on_hover_text(tr("Solidnya tampil juga di penampang dan bisa menjadi batas domain Reporting"));
        if p != lama {
            let daftar = p.daftar != lama.daftar;
            self.sv.d.per_mut().unwrap().par = p;
            self.vein_berubah();
            if daftar {
                self.daftar_vein_berubah();
            }
        }
        ui.horizontal_wrapped(|ui| self.tombol_bangun(ui));
        pesan(ui, &self.sv.pesan);
        if let Some(h) = self.sv.d.per().and_then(|p| p.hasil.as_ref()) {
            catatan(ui, format!("Solid terakhir: {} pulau, {} m³.", h.pulau.len(), id(h.volume(), 1)));
        }
    }

    fn ui_solid_vein(&mut self, ui: &mut egui::Ui) {
        let Some(p) = self.sv.d.per().cloned() else { return };
        ui.horizontal_wrapped(|ui| self.tombol_bangun(ui));
        pesan(ui, &self.sv.pesan);
        let Some(h) = &p.hasil else {
            catatan(ui, "Solid periode ini belum dibangun.");
            return;
        };
        if p.basi {
            awas(ui, "Poligon, titik, atau parameter berubah sesudah solid ini dibangun. Bangun solid lagi.");
        }
        catatan(ui, format!("{} segitiga · {} pulau · dibangun {}", js::ribuan(h.n_tri), h.pulau.len(), waktu::tampil_iso(&h.waktu)));
        let ganda: f64 = h.tampal.iter().map(|t| t.vol).sum();
        if !h.tampal.is_empty() {
            awas(ui, format!("Volume ganda karena poligon bertampalan: ± {} m³, sudah termasuk di total di bawah.", id(ganda, 1)));
        }
        h.awas.iter().for_each(|t| awas(ui, t));
        h.info.iter().for_each(|t| catatan(ui, t));
        satuan(ui, &p, h);
        let terbuka = h.pulau.iter().filter(|s| !s.tertutup).count();
        if terbuka > 0 {
            awas(ui, format!("{terbuka} pulau tidak tertutup, jadi tidak ikut dihitung. Betulkan poligonnya, lalu bangun solid lagi."));
        }
        egui::Grid::new("sv_pulau").striped(true).num_columns(6).show(ui, |ui| {
            for t in ["", "#", "RL", "Tertutup", "Volume m³", "Ton"] {
                ui.label(tema::tebal(t));
            }
            ui.end_row();
            for s in &h.pulau {
                let mut on = s.tampak;
                if ui.checkbox(&mut on, "").on_hover_text(tr("Tampilkan")).changed() {
                    self.tampilkan_pulau(&p.id, s.n, on);
                }
                ui.label(s.n.to_string());
                ui.label(format!("{}–{}", f2(s.top), f2(s.bot))).on_hover_text(tr(format!("{} flitch, {} poligon", s.n_flitch, s.n_poligon)));
                if s.tertutup {
                    ui.label(tr("ya"));
                } else {
                    ui.colored_label(tema::awas(), tr(format!("tidak ({})", s.terbuka))).on_hover_text(tr(format!("{} sisi terbuka, {} sisi ganda", s.terbuka, s.ganda)));
                }
                for v in [id(s.vol, 1), id(s.vol * p.par.sg, 0)] {
                    ui.monospace(if s.tertutup { v } else { "-".into() });
                }
                ui.end_row();
            }
            for _ in 0..3 {
                ui.label("");
            }
            ui.label(tema::tebal("Total"));
            ui.monospace(id(h.volume(), 1));
            ui.monospace(id(h.volume() * p.par.sg, 0));
            ui.end_row();
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Lihat di 3D")).on_hover_text(tr("Kamera didekatkan ke vein periode ini")).clicked() {
                self.lihat_vein();
            }
            for (k, t) in ["DTM + STR", "DXF 3DFACE", "CSV volume"].into_iter().enumerate() {
                if ui.button(tr(t)).clicked() {
                    self.ekspor_vein(k);
                }
            }
        });
        self.ui_rekonsiliasi(ui, &p);
    }
    fn ui_rekonsiliasi(&mut self, ui: &mut egui::Ui, p: &Periode) {
        ui.label(tema::judul_seksi("Rekonsiliasi dengan wireframe model"));
        let l: Vec<(String, usize)> = self.model_vein().into_iter().map(|m| (m.nama.clone(), m.t.len())).collect();
        if l.is_empty() {
            penjelas(ui, "Import wireframe model ore di node Import Wireframe Geologi untuk membandingkan solid aktual dengan model: ore tergali, dilusi, dan ore loss.");
            return;
        }
        let lama = p.rek.clone();
        let mut r = lama.clone();
        catatan(ui, "Wireframe model yang dibandingkan:");
        for (n, t) in l {
            let mut on = r.model.contains(&n);
            if ui.checkbox(&mut on, tr(format!("{n} ({} segitiga)", js::ribuan(t)))).changed() {
                if on { r.model.push(n) } else { r.model.retain(|x| *x != n) }
            }
        }
        ui.horizontal(|ui| {
            ui.label(tr("Lebar zona penilaian (m)")).on_hover_text(tr("Ore loss hanya dihitung di dalam poligon aktual tiap flitch yang diperlebar sejauh ini. Ore model di luar zona dianggap belum ditambang, bukan hilang."));
            angka(ui, &mut r.lebar, 0.5, 0.0..=1000.0);
        });
        let kini = self.rek_kini().is_some();
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.sv.rek_jalan && !r.model.is_empty(), egui::Button::new(tr(if self.sv.rek_jalan { "Menghitung…" } else { "Hitung rekonsiliasi" }))).on_disabled_hover_text(tr("Centang wireframe model dulu")).clicked() {
                self.hitung_rek();
            }
            if self.sv.rek_jalan {
                ui.spinner();
            }
        });
        if !self.sv.rek_galat.is_empty() {
            awas(ui, self.sv.rek_galat.clone());
        }
        if let Some(h) = &p.hasil_rek {
            if !kini && !self.sv.rek_jalan {
                awas(ui, "Hasil ini tersimpan dari hitungan sebelumnya. Hitung rekonsiliasi lagi untuk menampilkannya di 3D, mengekspornya, atau bila solid dan pilihannya sudah berubah.");
            }
            egui::Grid::new("sv_rek").striped(true).num_columns(6).show(ui, |ui| {
                let g = if h.attr().is_empty() { "kadar" } else { h.attr() };
                for t in ["", "Bagian", "Volume m³", "Ton", "Blok: ton", g] {
                    ui.label(tema::tebal(t));
                }
                ui.end_row();
                for ((b, q), on) in BAGIAN.iter().zip(&h.bagian).zip(&mut r.tampak) {
                    if kini {
                        ui.checkbox(on, "").on_hover_text(tr("Tampilkan di 3D"));
                    } else {
                        ui.label("");
                    }
                    let [m, h, k] = rgb(b.warna);
                    ui.colored_label(tema::terbaca(Color32::from_rgb(m, h, k), tema::panel(), tema::tx()), b.nama).on_hover_text(b.arti);
                    ui.monospace(id(q.vol, 1));
                    ui.monospace(id(q.ton, 0));
                    ui.monospace(q.blok.as_ref().map_or("-".into(), |b| id(b.ton, 0)));
                    ui.monospace(q.blok.as_ref().filter(|b| b.kadar.is_finite()).map_or("-".into(), |b| id(b.kadar, 3)));
                    ui.end_row();
                }
            });
            let f = |v: f64| if v.is_finite() { id(v, 1) } else { "-".into() };
            let [dil, loss] = h.persen();
            catatan(ui, format!("Dilusi {}% dari volume aktual, ore loss {}% dari model di zona penilaian (lebar {} m). Kolom Blok: blok utuh yang titik pusatnya di dalam bagian itu, cara Surpac.", f(dil), f(loss), js::angka(h.lebar)));
            if kini {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr("DTM + STR:"));
                    for (k, b) in BAGIAN.iter().enumerate() {
                        if ui.button(b.nama).clicked() {
                            self.ekspor_bagian(k);
                        }
                    }
                });
                if ui.button(tr("CSV rekonsiliasi")).clicked() {
                    self.simpan_hasil(vec![h.csv(p)]);
                }
            }
        }
        if r != lama && let Some(p) = self.sv.d.per_mut() {
            p.rek = r;
            self.vein_berubah();
        }
    }

    fn ui_report_vein(&mut self, ui: &mut egui::Ui) {
        let Some(p) = self.sv.d.per().cloned() else { return };
        if p.hasil.is_none() {
            catatan(ui, "Periode ini belum punya solid. Buka Parameter, lalu tekan Bangun solid.");
            return;
        }
        if p.basi {
            awas(ui, "Poligon, titik, atau parameter berubah sesudah solid ini dibangun. Bangun solid lagi.");
        }
        let kol: Vec<(String, String)> = self.v.model().iter().flat_map(|m| m.num.keys()).map(|k| (k.clone(), k.clone())).collect();
        let r = self.sv.rep.as_ref().filter(|r| r.1.id == p.id).map(|r| r.1.clone());
        let mut a = r.as_ref().map_or(self.sv.attr.clone(), |r| r.attr.clone());
        egui::Grid::new("sv_rep").num_columns(2).show(ui, |ui| {
            ui.label(tr("Atribut cut-off"));
            if daftar(ui, "sv_attr", &mut a, &kol, "", 130.0) {
                self.sv.attr = a;
            }
            ui.end_row();
            ui.label(tr("Cut-off"));
            teks_tunda(ui, "sv_cut", &mut self.sv.cuts, "0, 0.5, 1", 130.0);
            ui.end_row();
        });
        if self.sv.gagal(&p.id) {
            awas(ui, "Solid periode ini tidak bisa disusun ulang. Bangun solid lagi.");
            return;
        }
        let Some(r) = r else {
            if p.basi && self.sv.geo(&p.id).is_none() {
                return;
            }
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr("Menghitung…"));
            });
            return;
        };
        let mut t = r.nama.clone();
        if !(p.dari.is_empty() && p.sampai.is_empty()) {
            t += &format!(" · {} s/d {}", if p.dari.is_empty() { "?" } else { &p.dari }, if p.sampai.is_empty() { "?" } else { &p.sampai });
        }
        if r.kumulatif {
            t += " · kumulatif, poligon periode sebelumnya ikut";
        }
        catatan(ui, format!("{t}. {} blok di dalam solid.", js::ribuan(r.semua.n)));
        ui.horizontal(|ui| {
            if ui.button(tr("Salin ke Excel")).on_hover_text(tr("Tempel di Excel dengan Ctrl+V")).clicked() {
                ui.ctx().copy_text(r.tsv());
                self.kabar("Report tersalin. Tempel di Excel dengan Ctrl+V.", false);
            }
            if ui.button(tr("CSV")).clicked() {
                self.simpan_hasil(vec![r.csv()]);
            }
        });
        let buat = |k: &str, l: Vec<(String, &Isi)>| Tabel {
            kepala: [k, "Blok", "Volume (m³)", "Ton"].map(String::from).into_iter().chain(r.elemen.iter().cloned()).collect(),
            isi: l.into_iter().map(|(n, a)| (Gaya::Biasa, [n, js::ribuan(a.n), id(a.vol, 1), id(a.ton, 1)].into_iter().chain(a.kadar.iter().map(|g| if g.is_finite() { id(*g, 3) } else { "-".into() })).collect())).collect(),
        };
        let c = r.cutoff_pertama();
        for (n, j, t) in [
            ("sv_r1", format!("Grade × tonase per cut-off ({})", r.attr), buat("Cut-off", r.cutoff.iter().map(|(c, a)| (format!("≥ {}", js::angka(*c)), a)).collect())),
            ("sv_r2", format!("Per pulau solid (cut-off {c})"), buat("Pulau", r.pulau.iter().map(|(n, a)| (format!("#{n}"), a)).collect())),
            ("sv_r3", format!("Per flitch RL (cut-off {c})"), buat("Flitch RL", r.flitch.iter().map(|(k, a)| (k.clone(), a)).collect())),
        ] {
            ui.label(tema::judul_seksi(&j));
            tabel(ui, n, &t, 1);
        }
        let u = &self.v.atur;
        catatan(
            ui,
            format!(
                "Blok utuh dihitung bila titik pusatnya di dalam solid, cara Surpac. Kadar tertimbang tonase. SG {}. Volume solid {} m³, volume blok terhitung {} m³; selisihnya blok di tepi solid.",
                if u.sg_kol.is_empty() { format!("tetap {}", js::angka(u.sg)) } else { format!("kolom {}", u.sg_kol) },
                id(r.vol_solid, 1),
                id(r.semua.vol, 1)
            ),
        );
        if r.terbuka > 0 {
            awas(ui, format!("{} pulau tidak tertutup, jadi tidak ikut dihitung. Betulkan poligonnya, lalu bangun solid lagi.", r.terbuka));
        }
    }
}
/// Hasil penyatuan pulau
fn satuan(ui: &mut egui::Ui, p: &Periode, h: &Hasil) {
    let Some(u) = h.uni.as_ref().filter(|_| p.par.satukan) else { return };
    if u.gabung == 0 {
        catatan(ui, "Tidak ada pulau yang bertampalan, solid tidak diubah.");
    } else {
        let s = if u.serpih > 0 { format!(" {} serpihan tanpa volume dibuang.", u.serpih) } else { String::new() };
        catatan(ui, format!("{} pulau bertampalan disatukan: {} menjadi {} tubuh. Volume {} menjadi {} m³ ({} m³ ganda dihapus).{s}", u.gabung, u.masuk, u.keluar, id(u.vol_masuk, 1), id(u.vol, 1), id((u.vol_masuk - u.vol).max(0.0), 1)));
    }
    if !u.gagal.is_empty() {
        awas(ui, format!("{} kelompok gagal disatukan dan tetap terpisah.", u.gagal.len()));
    }
}
