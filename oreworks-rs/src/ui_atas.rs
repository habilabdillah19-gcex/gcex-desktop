//! Bilah judul gelap + menu, toolbar, dan bilah status — mengikuti tata letak Ore Works HTML.

use crate::tema::{self, Ikon};
use crate::{fmt_angka, App, TabKanan, VERSI};
use eframe::egui::{self, Color32, RichText};
use oreworks::fmt_ribu;

impl App {
    pub(crate) fn bilah_judul(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let [muka, sorot, tepi] = tema::p().tombol_judul;
            let (r, _) = ui.allocate_exact_size(egui::vec2(26.0, 22.0), egui::Sense::hover());
            tema::logo(ui.painter(), egui::pos2(r.left() + 2.0, r.center().y));
            ui.label(RichText::new("Ore Works").font(tema::tebal(15.0)).color(Color32::WHITE));
            ui.add_space(8.0);
            let nama = self.proj.as_ref().map(|p| p.nama.clone()).unwrap_or_else(|| "Project baru".into());
            egui::Frame::new().fill(muka).stroke(egui::Stroke::new(1.0, tepi)).corner_radius(5).outer_margin(egui::Margin::symmetric(0, 2)).inner_margin(egui::Margin::symmetric(8, 0)).show(ui, |ui| {
                ui.label(RichText::new(nama).strong().color(Color32::WHITE));
                ui.add_space(10.0);
                ui.label(RichText::new("ubah").color(tema::merek())).on_hover_text("Ubah nama project: tahap berikutnya (penyimpanan)");
            });
            ui.add_space(6.0);
            tema::pemisah_v(ui, Color32::from_rgb(0x55, 0x60, 0x6c));
            let v = ui.visuals_mut();
            v.override_text_color = Some(Color32::WHITE);
            v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
            v.widgets.hovered.weak_bg_fill = sorot;
            v.widgets.open.weak_bg_fill = sorot;
            self.menu(ui);
        });
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        let gelap = |ui: &mut egui::Ui| {
            ui.visuals_mut().override_text_color = Some(tema::teks());
        };
        ui.menu_button("Berkas", |ui| {
            gelap(ui);
            if ui.button("Project baru   Ctrl+N").clicked() {
                ui.close();
                self.minta(crate::ui_simpan::Tunda::ProjectBaru, ui.ctx());
            }
            if ui.button("Buka project…   Ctrl+O").clicked() {
                ui.close();
                self.dialog_buka(ui.ctx());
            }
            if self.path.is_some() && ui.button("Muat ulang project").clicked() {
                ui.close();
                self.minta(crate::ui_simpan::Tunda::MuatUlang, ui.ctx());
            }
            let ada = self.proj.is_some();
            if ui
                .add_enabled(ada, egui::Button::new("Simpan project   Ctrl+S"))
                .on_hover_text("Simpan tampilan objek, kampanye & penampang ke berkas .owproj; isi lain berkas tetap utuh")
                .clicked()
            {
                ui.close();
                self.simpan(None);
            }
            if ui.add_enabled(ada, egui::Button::new("Simpan sebagai…   Ctrl+Shift+S")).clicked() {
                ui.close();
                self.dialog_simpan_sebagai();
            }
            if ui.add_enabled(ada, egui::Button::new("Simpan sebagai .gcv.json (format lama)…")).on_hover_text("Teks JSON, lebih besar; untuk Ore Works versi lama").clicked() {
                ui.close();
                self.simpan_gcv();
            }
            ui.separator();
            if ui.add_enabled(self.proj.is_some(), egui::Button::new("Simpan gambar 3D (PNG)…")).clicked() {
                ui.close();
                self.minta_png = true;
            }
            ui.separator();
            if ui.button("Keluar").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button("Edit", |ui| {
            gelap(ui);
            let (nb, nu) = (self.bt.batal.len(), self.bt.ulang.len());
            let ket = |l: Option<&oreworks::batal::Langkah>| l.map(|l| l.ket("")).unwrap_or_default();
            if ui.add_enabled(nb > 0, egui::Button::new("Urungkan").shortcut_text("Ctrl+Z")).on_hover_text(format!("Kembalikan objek yang dihapus: {}", ket(self.bt.batal.last()))).on_disabled_hover_text("Belum ada penghapusan titik / bidang struktur, fitur atau pick-up").clicked() {
                ui.close();
                self.bt_batal();
            }
            if ui.add_enabled(nu > 0, egui::Button::new("Ulangi").shortcut_text("Ctrl+Y")).on_hover_text(format!("Hapus lagi: {}", ket(self.bt.ulang.last()))).clicked() {
                ui.close();
                self.bt_ulang();
            }
        });
        ui.menu_button("Tampilan", |ui| {
            gelap(ui);
            ui.checkbox(&mut self.hv.bor, "Hover lubang bor & collar (Hole ID, kedalaman, kadar)");
            ui.checkbox(&mut self.hv.sf, "Hover: lihat RL string topografi / desain pit");
            ui.separator();
            for (nm, k) in [("Plan", "plan"), ("Dari WSW", "wsw"), ("Dari ENE", "ene"), ("Sepanjang NNW", "nnw"), ("Oblik SSE", "sse")] {
                if ui.button(nm).clicked() {
                    ui.close();
                    self.pandang(k);
                }
            }
            if ui.button("Pas ke data (dobel klik viewport)").clicked() {
                ui.close();
                self.pas();
            }
            ui.separator();
            let mut ubah = false;
            ubah |= ui.checkbox(&mut self.label, "Label").changed();
            ubah |= ui.checkbox(&mut self.legenda, "Legenda").changed();
            ubah |= ui.checkbox(&mut self.panel_kiri, "Panel Project").changed();
            ubah |= ui.checkbox(&mut self.panel_kanan, "Panel Properti").changed();
            ubah |= ui.checkbox(&mut self.garis_sumber, "Garis sumber permukaan").on_hover_text("Garis string topografi asli (crest / toe hasil survei)").changed();
            ubah |= ui.checkbox(&mut self.sisi_dtm, "Sisi segitiga permukaan (DTM)").changed();
            ubah |= ui.checkbox(&mut self.wie, "Tampilkan garis segitiga wireframe").changed();
            if ubah {
                self.kotor = true;
            }
            ui.separator();
            let mut ganti = false;
            ui.menu_button("Tema", |ui| {
                for (_, k, nm) in tema::TEMA {
                    let tip = match k {
                        "native" => "Abu arang dengan aksen biru baja, sama dengan Pit Studio dan Block Model native (bawaan)",
                        "ringkas" => "Gelap, huruf lebih kecil dan jarak rapat (gaya Pit Shell Optimization)",
                        "kontras" => "Hitam-putih, garis tebal, aksen digelapkan (kontras ≥ 7:1)",
                        _ => "",
                    };
                    let r = ui.radio(self.pref.tema == k, nm);
                    let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
                    if r.clicked() {
                        // aksen ikut berganti hanya bila pemakai belum memilih aksen lain
                        if self.pref.aksen == tema::aksen_bawaan(&self.pref.tema) {
                            self.pref.aksen = tema::aksen_bawaan(k).into();
                        }
                        self.pref.tema = k.into();
                        ganti = true;
                    }
                }
            });
            ui.menu_button("Warna aksen", |ui| {
                for (k, nm, c) in tema::AKSEN_PIL {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, 2.0, Color32::from_rgb(c[0], c[1], c[2]));
                        if ui.radio(self.pref.aksen == k, nm).clicked() {
                            self.pref.aksen = k.into();
                            ganti = true;
                        }
                    });
                }
            });
            if ganti {
                tema::pasang(ui.ctx(), tema::tema_dari(&self.pref.tema), tema::aksen_dari(&self.pref.aksen));
                self.pref.simpan();
                self.kotor = true;
            }
            let mut sk = None;
            ui.menu_button(format!("Skala tampilan ({} %)", (self.pref.skala * 100.0).round()), |ui| {
                for k in crate::pref::SKALA {
                    if ui.radio((self.pref.skala - k).abs() < 0.001, format!("{} %", (k * 100.0).round())).clicked() {
                        sk = Some(k);
                    }
                }
                ui.label(egui::RichText::new("Ctrl + / Ctrl − / Ctrl 0").small().color(tema::redup()));
            });
            if let Some(k) = sk {
                self.skala_set(ui.ctx(), k);
            }
            ui.separator();
            if ui.button(if self.ux.maks.is_some() { "Kembalikan panel (Ctrl+Shift+F)" } else { "Maksimalkan viewport (Ctrl+Shift+F)" }).clicked() {
                ui.close();
                self.maks_set(None);
            }
            if ui.button("Mode presentasi (Ctrl+Shift+P)").on_hover_text("Hanya viewport, layar penuh; Esc untuk keluar").clicked() {
                ui.close();
                let ctx = ui.ctx().clone();
                self.pres_set(&ctx, Some(true));
            }
        });
        ui.menu_button("Data bor", |ui| {
            gelap(ui);
            let mut gc = self.lp("gc");
            if ui.checkbox(&mut gc, "Lubang GC").changed() {
                self.set_lapis("gc", gc);
            }
            let mut pdh = self.lp("pdh");
            if ui.checkbox(&mut pdh, "Lubang eksplorasi").changed() {
                self.set_lapis("pdh", pdh);
            }
            ui.separator();
            if ui.button("Impor collar / survey / assay…").clicked() {
                ui.close();
                self.buka_impor_bor();
            }
            ui.separator();
            if ui.add_enabled(self.proj.is_some(), egui::Button::new("Filter lubang…")).on_hover_text("Hole_ID, bench, RL collar, intercept ore, kadar, di bawah topografi; jadikan kampanye").clicked() {
                ui.close();
                self.flt.buka = true;
            }
            if ui.add_enabled(self.proj.is_some(), egui::Button::new("Kampanye pemboran…")).on_hover_text("Tambah / ubah / gabung kampanye, aturan awalan Hole ID, warna kepala collar").clicked() {
                ui.close();
                self.flt.buka_kp = true;
            }
            if ui.add_enabled(self.proj.is_some(), egui::Button::new("Komposit sampel…")).on_hover_text("Komposit ore / waste per lubang (economic composite, aturan Basic), set tersimpan, ekspor CSV").clicked() {
                ui.close();
                self.kmt.buka = true;
            }
        });
        ui.menu_button("Permukaan", |ui| {
            gelap(ui);
            ui.set_max_width(340.0);
            if ui.button("Impor topografi (STR / DXF)…").clicked() {
                ui.close();
                self.dialog_impor_permukaan(false, ui.ctx());
            }
            if ui.button("Impor desain pit (STR / DXF)…").clicked() {
                ui.close();
                self.dialog_impor_permukaan(true, ui.ctx());
            }
            // pilihan "File besar" (panel Topografi HTML)
            let a = &mut self.atur_besar;
            ui.horizontal(|ui| {
                ui.label("File besar");
                egui::ComboBox::from_id_salt("sfcrop")
                    .selected_text(match a.mode { "bor" => "Selalu potong ke area data bor", "all" => "Seluruh isi file", _ => "Otomatis: ≥ 20 MB dipotong ke area data bor" })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut a.mode, "auto", "Otomatis: ≥ 20 MB dipotong ke area data bor");
                        ui.selectable_value(&mut a.mode, "bor", "Selalu potong ke area data bor");
                        ui.selectable_value(&mut a.mode, "all", "Seluruh isi file");
                    })
                    .response
                    .on_hover_text("Area yang diambil dari file topografi");
            });
            ui.horizontal(|ui| {
                ui.label("Penyangga");
                ui.add(egui::DragValue::new(&mut a.penyangga).range(0.0..=f64::MAX).suffix(" m"));
                ui.label("Maks.");
                ui.add(egui::DragValue::new(&mut a.maks).range(20_000.0..=790_000.0).speed(1000.0).suffix(" titik"));
            });
            ui.add(egui::Label::new(egui::RichText::new("File besar (ratusan MB) dibaca bertahap: titik di luar area data bor + penyangga dilewati; bila masih melebihi batas, titik sepanjang string dijarangkan otomatis.").small().color(tema::redup())).wrap());
            ui.separator();
            if ui
                .add_enabled(self.proj.is_some(), egui::Button::new("Gabung topografi (periode)…"))
                .on_hover_text("Gabungkan topografi beberapa periode: area yang di-update memakai data terbaru, area lain tetap dari periode lama")
                .clicked()
            {
                ui.close();
                self.buka_gabung();
            }
            ui.separator();
            if ui.button("Impor ortofoto (GeoTIFF / .jpg / .png + world file)…").on_hover_text("Pilih gambar dan world file-nya (.jgw / .pgw / .tfw) sekaligus. Tanpa world file, isi batas koordinat. Ortofoto otomatis di-drape ke topografi; bisa dipindah ke desain pit atau bidang datar di RL tertentu.").clicked() {
                ui.close();
                self.dialog_impor_orto(ui.ctx());
            }
            if ui
                .add_enabled(self.proj.is_some(), egui::Button::new("Georeferensi gambar (geofisika)…"))
                .on_hover_text("Peta / penampang geofisika (RTP, magnetik, resistivity, IP, CSAMT …) berupa PNG / JPG tanpa world file: tentukan titik kontrol lalu tampilkan di 3D. Gambar yang sudah punya world file cukup diimpor di Ortofoto.")
                .clicked()
            {
                ui.close();
                self.georef.buka = true;
            }
        });
        ui.menu_button("Wireframe", |ui| {
            gelap(ui);
            if ui
                .button("Impor wireframe (.msh / .dtm + .str / .obj / .dxf)…")
                .on_hover_text("Leapfrog .msh, Surpac .dtm (pilih bersama file .str pasangannya), .obj, atau .dxf (3DFACE / polyface mesh). Beberapa file sekaligus boleh.")
                .clicked()
            {
                ui.close();
                self.dialog_impor_wf(ui.ctx(), None);
            }
        });
        ui.menu_button("Pemodelan", |ui| {
            gelap(ui);
            let ada = self.proj.is_some();
            if ui.add_enabled(ada, egui::Button::new("Pemodelan string (penampang)…")).on_hover_text("Panel solid: daftar, ujung, cabang, potong topografi / bidang, ekspor").clicked() {
                ui.close();
                self.ms.buka = true;
            }
            if ui.add_enabled(ada, egui::Button::new("Studio Implisit (vein RBF)")).on_hover_text("Domain vein dari flag interval bor, string HW / FW, selubung halo, serap wireframe → solid implisit").clicked() {
                ui.close();
                self.im.buka = true;
            }
            if ui.add_enabled(ada, egui::Button::new("Studio Pemodelan (F9)")).on_hover_text("Digitasi wireframe gaya CAD: alat V D I X T B C M, snap, Intip 3D").clicked() {
                ui.close();
                self.tab_vp = crate::TabVp::Studio;
            }
            if ui.add_enabled(ada, egui::Button::new("✎ Digit string di penampang (D)")).clicked() {
                ui.close();
                self.ms_digit_mulai();
            }
        });
        ui.menu_button("Plan bor", |ui| {
            gelap(ui);
            let ada = self.proj.is_some();
            if ui.add_enabled(ada, egui::Button::new("Plan bor…")).on_hover_text("Panel Plan bor: impor, parameter titik, alat 3D, daftar plan").clicked() {
                ui.close();
                self.pl.buka = true;
            }
            for (a, t) in [(crate::ui_plan::Alat::Titik, "Buat titik di 3D"), (crate::ui_plan::Alat::Garis, "Buat titik sepanjang garis"), (crate::ui_plan::Alat::Grid, "Buat grid titik dalam area")] {
                if ui.add_enabled(ada, egui::Button::new(t)).clicked() {
                    ui.close();
                    self.pl.buka = true;
                    self.pl_alat(Some(a));
                }
            }
        });
        ui.menu_button("Struktur", |ui| {
            gelap(ui);
            let ada = self.proj.is_some();
            if ui.add_enabled(ada, egui::Button::new("Struktur…")).on_hover_text("Panel Struktur: tampilan, titik struktur, bidang struktur").clicked() {
                ui.close();
                self.st.buka = true;
            }
            if ui.add_enabled(ada, egui::Button::new("Tambah titik struktur dari 3D")).clicked() {
                ui.close();
                self.st.buka = true;
                self.st.ambil = true;
                self.st.f_pesan = "Klik permukaan / wireframe / bidang di 3D.".into();
            }
        });
        ui.menu_button("Pemetaan", |ui| {
            gelap(ui);
            let ada = self.proj.is_some();
            if ui.add_enabled(ada, egui::Button::new("Pemetaan lapangan…")).on_hover_text("Panel Pemetaan lapangan: pick-up, fitur, impor DXF, ekspor").clicked() {
                ui.close();
                self.fm.buka = true;
            }
            if ui.add_enabled(ada, egui::Button::new("Studio Pemetaan (F8) — digit di plan 2D")).on_hover_text("Digitasi pemetaan di plan 2D: vein, channel, kontak, struktur, poligon, grab, strike/dip, observasi").clicked() {
                ui.close();
                self.sp_buka(true);
            }
            if ui.add_enabled(ada, egui::Button::new("Impor titik pick-up…")).clicked() {
                ui.close();
                self.fm.buka = true;
                self.fm_impor_pf();
            }
            if ui.add_enabled(ada, egui::Button::new("Layout peta (PNG / PDF)…")).on_hover_text("Lembar peta A4 / A3 dengan legenda, skala, grid, inset dan kop peta").clicked() {
                ui.close();
                self.ly_buka();
            }
        });
        for (nm, isi) in [
            ("Analisis", &["Penampang", "Studio pemodelan"][..]),
        ] {
            ui.menu_button(nm, |ui| {
                gelap(ui);
                if ui.add_enabled(self.proj.is_some(), egui::Button::new("Analisis (domain, long section, profil)…")).clicked() {
                    ui.close();
                    self.an.buka = true;
                }
                for t in isi {
                    ui.add_enabled(false, egui::Button::new(*t)).on_disabled_hover_text("Belum dimigrasikan: tahap berikutnya");
                }
            });
        }
        ui.menu_button("Bantuan", |ui| {
            gelap(ui);
            ui.menu_button("▶ Demo terpandu (data simulasi)", |ui| {
                if ui.button("Studio Pemetaan").on_hover_text("Pick-up, ortofoto, digit vein / channel / kontak / struktur / poligon / grab / strike-dip / observasi, edit dan muka dinding").clicked() {
                    ui.close();
                    self.demo_mulai("peta");
                }
                if ui.button("Analisis & folder Project Tree").on_hover_text("Wireframe vein simulasi, folder Leapfrog, folder aktif, lalu jendela Analisis").clicked() {
                    ui.close();
                    self.demo_mulai("ana");
                }
                ui.separator();
                ui.label(RichText::new("Pemodelan satu sistem vein:").size(12.0).color(tema::redup()));
                for (k, nm, desk) in self.demo_sistem() {
                    ui.horizontal(|ui| {
                        ui.label(&nm).on_hover_text(&desk);
                        if ui.small_button("▶ Eksplisit").on_hover_text("String penampang digambar di Studio Pemodelan").clicked() {
                            ui.close();
                            self.demo_mulai(&k);
                        }
                        if ui.small_button("▶ Implisit").on_hover_text("Flag interval + permukaan RBF di Studio Implisit").clicked() {
                            ui.close();
                            self.demo_mulai(&format!("{k}:imp"));
                        }
                    });
                }
            });
            ui.menu_button("🖱 Demo berkursor (klik & ketik asli, 2×)", |ui| {
                for (k, nm, tip) in [
                    ("vid-eks", "Wireframe eksplisit · En echelon + Silang", "Studio Pemodelan: impor data, atur sayatan, digit setiap string titik demi titik, cabang & level"),
                    ("vid-imp", "Wireframe implisit · Sigmoid + Bercabang Y", "Studio Implisit: flag dari kolom, cabang, Bangun, digit HW / FW dan poligon Y tertutup"),
                    ("vid-ana", "Studio Analisis lengkap", "Domain dari log geologi lalu semua tab Analisis dan lapisan 3D"),
                ] {
                    if ui.button(nm).on_hover_text(tip).clicked() {
                        ui.close();
                        self.demo_mulai(k);
                    }
                }
            });
            ui.separator();
            if ui.button("Tentang Ore Works (Rust)").clicked() {
                ui.close();
                self.tentang = true;
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let [muka, _, tepi] = tema::p().tombol_judul;
            let ix = crate::bahasa::indeks(&self.pref.bahasa);
            let (_, nm, kd) = crate::bahasa::BAHASA[ix];
            let mut pilih = None;
            egui::Frame::new().fill(muka).stroke(egui::Stroke::new(1.0, tepi)).corner_radius(5).outer_margin(egui::Margin::symmetric(0, 2)).inner_margin(egui::Margin::symmetric(4, 0)).show(ui, |ui| {
                ui.menu_button(RichText::new(format!("{kd} · {nm}")).color(Color32::WHITE).size(12.0), |ui| {
                    ui.visuals_mut().override_text_color = Some(tema::teks());
                    for (i, (k, nm, kd)) in crate::bahasa::BAHASA.iter().enumerate() {
                        if ui.radio(i == ix, format!("{kd} · {nm}")).clicked() {
                            pilih = Some(*k);
                            ui.close();
                        }
                    }
                    ui.separator();
                    ui.label(RichText::new("Tabel data & berkas ekspor tidak diterjemahkan.").small().color(tema::redup()));
                })
                .response
                .on_hover_text("Bahasa antarmuka");
            });
            if let Some(k) = pilih {
                self.pref.bahasa = k.into();
                crate::bahasa::pasang(k);
                self.pref.simpan();
                self.kotor = true;
            }
        });
    }

    pub(crate) fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let ada = self.proj.is_some();
            if tema::tombol_ikon(ui, Ikon::Buka, "Buka project (Ctrl+O)", true, false).clicked() {
                self.dialog_buka(ui.ctx());
            }
            if tema::tombol_ikon(ui, Ikon::Simpan, "Simpan project (Ctrl+S)", ada, self.belum_disimpan()).clicked() {
                self.simpan(None);
            }
            tema::pemisah_v(ui, tema::garis());
            if tema::tombol_ikon(ui, Ikon::Rumah, "Pas ke data", ada, false).clicked() {
                self.pas();
            }
            if tema::tombol_ikon(ui, Ikon::ZoomMasuk, "Perbesar", ada, false).clicked() {
                self.kam.zoom(300.0);
                self.kotor = true;
            }
            if tema::tombol_ikon(ui, Ikon::ZoomKeluar, "Perkecil", ada, false).clicked() {
                self.kam.zoom(-300.0);
                self.kotor = true;
            }
            tema::pemisah_v(ui, tema::garis());
            for (ik, t, k, tip) in [
                (Some(Ikon::Plan), "Plan", "plan", "Pandangan plan (dari atas)"),
                (None, "WSW", "wsw", "Dari WSW"),
                (None, "ENE", "ene", "Dari ENE"),
                (None, "NNW", "nnw", "Sepanjang NNW"),
                (Some(Ikon::Kubus), "Oblik", "sse", "Oblik SSE"),
            ] {
                if tema::tombol_teks(ui, ik, t, tip, ada, false).clicked() {
                    self.pandang(k);
                }
            }
            tema::pemisah_v(ui, tema::garis());
            ui.label(RichText::new("VE").color(tema::redup()).size(12.0));
            let mut ve = self.kam.ve;
            egui::ComboBox::from_id_salt("ve").width(46.0).selected_text(format!("{ve}×")).show_ui(ui, |ui| {
                for v in [1.0f32, 1.5, 2.0, 2.5, 3.0] {
                    ui.selectable_value(&mut ve, v, format!("{v}×"));
                }
            });
            if ve != self.kam.ve {
                self.kam.ve = ve;
                self.kotor = true;
            }
            ui.label(RichText::new("Unsur").color(tema::redup()).size(12.0));
            self.ue_combo(ui, "uel");
            if ada && ui.max_rect().width() > 1420.0 {
                self.ue_pita(ui);
            }
            tema::pemisah_v(ui, tema::garis());
            if tema::tombol_teks(ui, Some(Ikon::Label), "Label", "Label 3D", ada, self.label).clicked() {
                self.label = !self.label;
            }
            if tema::tombol_teks(ui, Some(Ikon::Legenda), "Legenda", "Legenda", ada, self.legenda).clicked() {
                self.legenda = !self.legenda;
            }
            let data_aktif = self.panel_kanan && self.tab == TabKanan::Data;
            if tema::tombol_teks(ui, Some(Ikon::Data), "Data", "Tabel data objek terpilih (panel kanan, tab DATA)", ada, data_aktif).clicked() {
                if data_aktif {
                    self.tab = TabKanan::Properti;
                } else {
                    self.panel_kanan = true;
                    self.tab = TabKanan::Data;
                }
            }
            if tema::tombol_teks(ui, Some(Ikon::Tabel), "Project", "Panel Project", true, self.panel_kiri).clicked() {
                self.panel_kiri = !self.panel_kiri;
            }
            tema::pemisah_v(ui, tema::garis());
            if tema::tombol_teks(ui, Some(Ikon::Slicing), "Slicing", "Slicing 2D / 3D: penampang / level, potong 3D, tarik garis sayatan", ada, self.sl.buka).clicked() {
                if self.sl.buka {
                    self.sl.buka = false;
                    self.sl.tarik = false;
                    self.kotor = true;
                } else {
                    self.slc_buka();
                }
            }
            if tema::tombol_teks(ui, Some(Ikon::Grafik), "Analisis", "Analisis", ada, self.an.buka).clicked() {
                self.an.buka = !self.an.buka;
            }
            if tema::tombol_teks(ui, Some(Ikon::Peta), "Layout peta", "Layout peta (PNG / PDF)", ada, self.ly.buka).clicked() {
                if self.ly.buka {
                    self.ly.buka = false;
                } else {
                    self.ly_buka();
                }
            }
            tema::pemisah_v(ui, tema::garis());
            if tema::tombol_ikon(ui, Ikon::Kamera, "Simpan gambar 3D (PNG)", ada, false).clicked() {
                self.minta_png = true;
            }
            let penuh = !self.panel_kiri && !self.panel_kanan;
            if tema::tombol_ikon(ui, Ikon::Layar, "Viewport penuh (sembunyikan panel)", true, penuh).clicked() {
                self.panel_kiri = penuh;
                self.panel_kanan = penuh;
            }
        });
    }

    pub(crate) fn bilah_status(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let garis = tema::p().tombol_judul[2];
            let seg = |ui: &mut egui::Ui, t: &str| {
                ui.add_space(10.0);
                ui.label(RichText::new(t).size(12.0).color(tema::teks_gelap()));
                ui.add_space(10.0);
                tema::pemisah_v(ui, garis);
            };
            let n = self.sibuk();
            ui.add_space(6.0);
            let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
            let warna = if n > 0 {
                Color32::from_rgb(0xf0, 0xb4, 0x29)
            } else if self.status == "Gagal" {
                Color32::from_rgb(0xe5, 0x48, 0x48)
            } else {
                Color32::from_rgb(0x34, 0xc7, 0x8a)
            };
            ui.painter().circle_filled(r.center(), 4.0, warna);
            ui.add_space(4.0);
            let st = if n > 0 { format!("Memuat ({n})") } else { self.status.clone() };
            ui.label(RichText::new(st).size(12.0).color(tema::teks_gelap()));
            ui.add_space(10.0);
            tema::pemisah_v(ui, garis);
            let k = match self.kursor {
                Some(k) => format!("E {} · N {} · RL {}", fmt_angka(k[0], 1), fmt_angka(k[1], 1), fmt_angka(k[2], 1)),
                None => "E — · N — · RL —".into(),
            };
            seg(ui, &k);
            if self.pesan != crate::BELUM_ADA_PESAN {
                seg(ui, &self.pesan.clone());
            }
            seg(ui, &format!("Pandang {:03.0}° · plunge {:.0}°", self.kam.azimut, self.kam.plunge));
            if self.kam.ve != 1.0 {
                seg(ui, &format!("VE {}×", self.kam.ve));
            }
            // tombol Batal muncul 12 s sesudah penghapusan (seperti status bar HTML)
            if let Some(t) = self.bt_waktu {
                if t.elapsed().as_secs_f32() < 12.0 && !self.bt.batal.is_empty() {
                    ui.add_space(6.0);
                    if ui.add(egui::Button::new(RichText::new("Batal (Ctrl+Z)").size(12.0).color(Color32::WHITE)).fill(Color32::from_rgb(0xc6, 0x28, 0x28))).on_hover_text("Batalkan penghapusan").clicked() {
                        self.bt_batal();
                    }
                    ui.add_space(6.0);
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
                } else {
                    self.bt_waktu = None;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                let nama = self.proj.as_ref().map(|p| format!("{} · ", p.nama)).unwrap_or_default();
                let tampil: usize = self.item.iter().filter(|(k, _)| self.tampil(**k)).map(|(_, i)| i.segitiga).sum();
                let gambar = format!("{} segitiga · render {:.1} ms", fmt_ribu(tampil), self.lama_render.as_secs_f64() * 1000.0);
                ui.label(RichText::new(format!("{nama}Ore Works (Rust) {VERSI}")).size(12.0).color(tema::teks_gelap())).on_hover_text(gambar);
            });
        });
    }
}
