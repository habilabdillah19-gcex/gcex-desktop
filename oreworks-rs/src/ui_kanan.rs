//! Panel kanan: tab PROPERTI (tabel kunci–nilai bergaya HTML) dan DATA (tabel atribut).

use crate::tema;
use crate::{fmt_angka, App, Kunci, Pilihan, Status, TabKanan};
use eframe::egui::{self, Color32, Rect, RichText, Stroke};
use oreworks::fmt_ribu;
use oreworks::lapangan::{fmk, stat_lubang, teks_nilai, Kelas};
use oreworks::model::Project;

pub(crate) fn seksi(ui: &mut egui::Ui, judul: &str) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 0.0, tema::seksi());
    for dx in [0.0, 0.5] {
        ui.painter().text(egui::pos2(r.left() + 10.0 + dx, r.center().y), egui::Align2::LEFT_CENTER, crate::bahasa::t(judul), egui::FontId::proportional(12.5), tema::teks());
    }
}

pub(crate) fn kv(ui: &mut egui::Ui, k: &str, v: &str) {
    let w = ui.available_width();
    let kol = (w * 0.42).max(110.0);
    let font = egui::FontId::proportional(12.5);
    // nilai juga lewat kamus (ya / tidak / satu warna / "# segitiga · kontur …"); nama & angka data tidak cocok, tetap asli
    let mut job = egui::text::LayoutJob::simple(crate::bahasa::t(v), font.clone(), tema::teks(), (w - kol - 12.0).max(40.0));
    job.wrap.max_rows = 4;
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let h = (g.size().y + 9.0).max(25.0);
    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let mut jk = egui::text::LayoutJob::simple_singleline(crate::bahasa::t(k), font, tema::teks());
    jk.wrap = egui::text::TextWrapping { max_width: (kol - 16.0).max(20.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let gk = ui.fonts_mut(|f| f.layout_job(jk));
    let p = ui.painter();
    p.galley(egui::pos2(r.left() + 10.0, r.top() + 12.5 - gk.size().y / 2.0), gk, tema::teks());
    p.galley(egui::pos2(r.left() + kol, r.top() + 4.5), g, tema::teks());
    p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, tema::garis_halus()));
    resp.on_hover_text(v);
}

pub fn judul_objek(ui: &mut egui::Ui, nama: &str, jenis: &str) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::hover());
    let mut job = egui::text::LayoutJob::simple_singleline(nama.to_string(), egui::FontId::proportional(13.0), tema::teks());
    job.wrap = egui::text::TextWrapping { max_width: (r.width() - 120.0).max(40.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let g = ui.fonts_mut(|x| x.layout_job(job));
    let pos = egui::pos2(r.left() + 10.0, r.center().y - g.size().y / 2.0);
    ui.painter().galley(pos, g.clone(), tema::teks());
    ui.painter().galley(pos + egui::vec2(0.5, 0.0), g, tema::teks());
    ui.painter().text(egui::pos2(r.right() - 10.0, r.center().y), egui::Align2::RIGHT_CENTER, crate::bahasa::t(jenis), egui::FontId::proportional(12.5), tema::redup());
}

pub fn swatch(ui: &mut egui::Ui, c: Color32, t: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(13.0, 13.0), egui::Sense::hover());
        ui.painter().rect(r, 2.0, c, Stroke::new(1.0, Color32::from_black_alpha(50)), egui::StrokeKind::Inside);
        ui.add(egui::Label::new(RichText::new(t).size(12.0)).truncate());
    });
}

fn ya(b: bool) -> String {
    if b { "ya" } else { "tidak" }.to_string()
}

impl App {
    fn tab_kanan(&mut self, ui: &mut egui::Ui) {
        let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::hover());
        ui.painter().rect_filled(r, 0.0, tema::toolbar());
        ui.painter().line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, tema::garis()));
        let mut x = r.left();
        for (t, nm) in [(TabKanan::Properti, "Properti"), (TabKanan::Data, "Data")] {
            let rt = Rect::from_min_size(egui::pos2(x, r.top()), egui::vec2(86.0, r.height()));
            let aktif = self.tab == t;
            if aktif {
                ui.painter().rect_filled(rt, 0.0, tema::kertas());
                ui.painter().line_segment([rt.right_top(), rt.right_bottom()], Stroke::new(1.0, tema::garis()));
                ui.painter().text(rt.center() + egui::vec2(0.5, 0.0), egui::Align2::CENTER_CENTER, crate::bahasa::t(nm).to_uppercase(), egui::FontId::proportional(12.0), tema::teks());
            }
            ui.painter().text(rt.center(), egui::Align2::CENTER_CENTER, crate::bahasa::t(nm).to_uppercase(), egui::FontId::proportional(12.0), if aktif { tema::teks() } else { tema::redup() });
            if ui.interact(rt, ui.scope_id().with(nm), egui::Sense::click()).clicked() {
                self.tab = t;
            }
            x += 86.0;
        }
    }

    fn info_bangun(&self, k: Kunci) -> String {
        match self.item.get(&k) {
            Some(i) => match &i.status {
                Status::Siap => format!("{} · {:.0} ms", i.info, i.lama.as_secs_f64() * 1000.0),
                Status::Proses => "sedang dibangun…".into(),
                Status::Gagal(e) => format!("gagal: {e}"),
                Status::Belum => "tersembunyi · dibangun saat ditampilkan".into(),
            },
            None => "tersembunyi · dibangun saat ditampilkan".into(),
        }
    }

    pub(crate) fn properti(&mut self, ui: &mut egui::Ui) {
        self.tab_kanan(ui);
        let Some(p) = self.proj.clone() else {
            ui.add_space(10.0);
            ui.vertical_centered(|ui| ui.label(RichText::new("Buka project untuk melihat properti.").color(tema::redup())));
            return;
        };
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if self.tab == TabKanan::Data {
                self.tab_data(ui, &p);
            } else {
                self.isi_properti(ui, &p);
            }
        });
    }

    fn isi_properti(&mut self, ui: &mut egui::Ui, p: &Project) {
        let l = &p.lap;
        match self.pilih {
            Pilihan::Project => {
                judul_objek(ui, &p.nama, "Proyek");
                seksi(ui, "Umum");
                let o = p.origin;
                kv(ui, "Nama", &p.nama);
                kv(ui, "Aplikasi", p.aplikasi.trim());
                kv(ui, "Unsur aktif", &self.ue_nama_satuan());
                kv(ui, "Titik acuan lokal", &format!("E {} · N {} · RL {}", fmt_angka(o[0], 0), fmt_angka(o[1], 0), fmt_angka(o[2], 0)));
                if !p.dibuat.is_empty() {
                    kv(ui, "Dibuat", &p.dibuat);
                }
                seksi(ui, "Isi project");
                let n_lubang: usize = p.dataset.iter().map(|d| d.lubang.len()).sum();
                let n_assay: usize = p.dataset.iter().map(|d| d.n_assay).sum();
                kv(ui, "Dataset bor", &format!("{} ({} lubang)", p.dataset.len(), fmt_ribu(n_lubang)));
                kv(ui, "Interval assay", &fmt_ribu(n_assay));
                kv(ui, "Permukaan", &p.permukaan.len().to_string());
                kv(ui, "Ortofoto / georef", &format!("{} / 0", l.orto.iter().filter(|o| !o.dihapus).count()));
                kv(ui, "Wireframe", &p.wireframe.iter().filter(|w| !w.dihapus).count().to_string());
                kv(ui, "Solid Studio", &self.ms.data.l.len().to_string());
                kv(ui, "Bidang / titik struktur", &format!("{} / {}", l.struktur.len(), l.titik_struktur.len()));
                kv(ui, "Fitur pemetaan", &l.pemetaan.fitur.len().to_string());
                kv(ui, "Tabel GIS", &l.gis.len().to_string());
            }
            Pilihan::Kampanye(i) => {
                let c = &l.kampanye.list[i];
                judul_objek(ui, &c.nm, "Kampanye");
                seksi(ui, "Umum");
                kv(ui, "Nama", &c.nm);
                kv(ui, "Jenis", if c.jenis == "EKS" { "Eksplorasi" } else { "GC" });
                kv(ui, "Tampil", &ya(self.kp_on[i]));
                kv(ui, "Lubang", &fmt_ribu(*self.kp_jumlah.get(i).unwrap_or(&0)));
                let tur = if c.ids.is_some() {
                    "dibekukan (daftar Hole ID)".to_string()
                } else if !c.par.is_empty() {
                    format!("tautan ke {}", c.par.join(", "))
                } else {
                    "kampanye dasar".to_string()
                };
                kv(ui, "Turunan", &tur);
                seksi(ui, "Warna collar");
                kv(ui, "Mode", &l.kampanye.judul_warna());
            }
            Pilihan::Objek(k) => {
                let bangun = self.info_bangun(k);
                let tampil = ya(self.tampil(k));
                match k {
                    Kunci::Stp => {
                        let t = &l.titik_struktur;
                        judul_objek(ui, "Titik struktur", "Pengukuran lapangan");
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Titik", &fmt_ribu(t.len()));
                        kv(ui, "Geologi / vein", &format!("{} / {}", t.iter().filter(|p| p.kat == "geologi").count(), t.iter().filter(|p| p.kat == "vein").count()));
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                    }
                    Kunci::Permukaan(i) => {
                        let s = &p.permukaan[i];
                        judul_objek(ui, &s.nm, s.jenis.nama());
                        seksi(ui, "Umum");
                        let n_titik: usize = s.garis.iter().map(|l| l.len()).sum();
                        kv(ui, "Jenis", s.jenis.nama());
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Polyline / titik", &format!("{} / {}", fmt_ribu(s.garis.len()), fmt_ribu(n_titik)));
                        let me = if s.max_e > 0.0 { format!("{} m ({})", s.max_e, s.max_em.clone().unwrap_or("semua".into())) } else { "tidak ada".into() };
                        kv(ui, "Batas sisi (maxE)", &me);
                        kv(ui, "Opasitas", &format!("{:.2}", s.opasitas));
                        kv(ui, "Warna", if s.warna_elev { "menurut elevasi" } else { "satu warna" });
                        kv(ui, "Segitiga tersimpan", if s.tri.is_some() { "ya (tanpa triangulasi ulang)" } else { "tidak" });
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                    }
                    Kunci::Wireframe(i) => {
                        let w = &p.wireframe[i];
                        judul_objek(ui, &w.nm, "Wireframe");
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Verteks", &fmt_ribu(w.v.len() / 3));
                        kv(ui, "Segitiga", &fmt_ribu(w.t.len() / 3));
                        let (z0, z1) = w.v.chunks_exact(3).fold((f64::INFINITY, f64::NEG_INFINITY), |a, q| (a.0.min(q[2]), a.1.max(q[2])));
                        if z0.is_finite() {
                            kv(ui, "Rentang RL", &format!("{} – {}", fmt_angka(z0, 1), fmt_angka(z1, 1)));
                        }
                        kv(ui, "Domain", &w.dom.clone().unwrap_or_else(|| std::path::Path::new(&w.nm).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                        self.properti_wf(ui, w, i);
                    }
                    Kunci::Dataset(i) => {
                        let d = &p.dataset[i];
                        judul_objek(ui, &d.nm, "Dataset bor");
                        seksi(ui, "Umum");
                        let total: f64 = d.lubang.iter().map(|h| h.kedalaman()).sum();
                        let dengan_au = d.lubang.iter().filter(|h| h.au.iter().any(|v| v.is_finite())).count();
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Lubang", &fmt_ribu(d.lubang.len()));
                        kv(ui, "Total panjang", &format!("{} m", fmt_angka(total, 1)));
                        kv(ui, "Lubang ber-assay Au", &fmt_ribu(dengan_au));
                        kv(ui, "Interval assay", &fmt_ribu(d.n_assay));
                        if d.pemetaan {
                            kv(ui, "Catatan", "dataset pemetaan (channel): tampil lewat Pemetaan");
                        }
                        if !d.pemetaan && !d.lubang.is_empty() {
                            ui.horizontal(|ui| {
                                ui.add_space(10.0);
                                if ui.button("Pindahkan ke kampanye…").on_hover_text("Semua lubang dataset ini dipindah ke satu kampanye dasar").clicked() {
                                    let h = d.lubang.iter().map(|l| (i, l.id.clone())).collect();
                                    self.buka_pindah(h, format!("Semua lubang dataset \"{}\"", d.nm));
                                }
                            });
                        }
                        if d.ada_raw {
                            ui.horizontal(|ui| {
                                ui.add_space(10.0);
                                if ui.button("▦ Validasi & edit tabel").on_hover_text("Validasi & edit tabel asli dataset ini").clicked() {
                                    self.buka_tabel_bor(crate::ui_tabel_bor::Sumber::Ds(i), None);
                                }
                            });
                        }
                        seksi(ui, "Gaya lubang bor");
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            ui.checkbox(&mut self.gaya.trj, "Trajektori (garis lubang)");
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            ui.checkbox(&mut self.gaya.col, "Collar (titik awal lubang)");
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            ui.checkbox(&mut self.gaya.label, "Label collar (Hole ID)");
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            ui.label("Bentuk lubang");
                            egui::ComboBox::from_id_salt("hshp").selected_text(if self.gaya.garis { "Garis" } else { "Silinder" }).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.gaya.garis, false, "Silinder");
                                ui.selectable_value(&mut self.gaya.garis, true, "Garis");
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            ui.label("Bentuk collar");
                            egui::ComboBox::from_id_salt("cshp").selected_text(if self.gaya.collar_titik { "Titik" } else { "Bola" }).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.gaya.collar_titik, false, "Bola");
                                ui.selectable_value(&mut self.gaya.collar_titik, true, "Titik");
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            ui.add(egui::Slider::new(&mut self.gaya.r_lubang, 0.05..=5.0).text("radius lintasan (m)"));
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            ui.add(egui::Slider::new(&mut self.gaya.r_collar, 0.1..=8.0).text("radius collar (m)"));
                        });
                        ui.add_space(4.0);
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                    }
                    Kunci::Orto(i) => {
                        let o = &l.orto[i];
                        judul_objek(ui, &o.nm, "Ortofoto");
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Ukuran", &format!("{} × {} px", fmt_ribu(o.w as usize), fmt_ribu(o.h as usize)));
                        kv(ui, "Resolusi", &format!("{} m/px", fmt_angka(o.aff[0].abs(), 3)));
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                        let sf: Vec<(String, oreworks::model::JenisPermukaan)> = p.permukaan.iter().map(|s| (s.nm.clone(), s.jenis)).collect();
                        self.properti_orto(ui, o, i, &sf);
                    }
                    Kunci::Analisis(a) => {
                        judul_objek(ui, ["Pertemuan ≥ 2 vein", "Zona belum teruji GC", "Envelope adaptif", "Dasar oksida", "Puncak sulfida", "Potensi terbuka"][a.min(5) as usize], "Analisis");
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Status", &bangun);
                    }
                    Kunci::GeoV(i) => {
                        let v = l.geov[i].clone();
                        judul_objek(ui, &v.nm, "Penampang geofisika");
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                        self.properti_geov(ui, &v, i);
                    }
                    Kunci::Struktur(i) => {
                        let s = &l.struktur[i];
                        judul_objek(ui, &s.nm, "Bidang struktur");
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Status", if s.usulan { "usulan" } else { "diterima" });
                        kv(ui, "Pusat", &format!("E {} · N {} · RL {}", fmt_angka(s.e, 1), fmt_angka(s.n, 1), fmt_angka(s.z, 1)));
                        kv(ui, "Strike / dip", &format!("{}° / {}°", fmt_angka(s.strike, 0), fmt_angka(s.dip, 0)));
                        kv(ui, "Panjang × tinggi", &format!("{} × {} m", fmt_angka(s.l, 1), fmt_angka(s.h, 1)));
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                    }
                    Kunci::Fitur(i) => {
                        let f = &l.pemetaan.fitur[i];
                        judul_objek(ui, &f.nm, fmk(&f.k).0);
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Jenis", fmk(&f.k).0);
                        kv(ui, "Titik", &fmt_ribu(f.pts.len()));
                        if !f.iv.is_empty() {
                            kv(ui, "Interval", &f.iv.len().to_string());
                        }
                        seksi(ui, "Atribut");
                        for k in f.a.keys().filter(|k| *k != "v") {
                            kv(ui, k, &f.attr_s(k));
                        }
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                    }
                    Kunci::Titik(i) => {
                        let t = &l.pemetaan.titik[i];
                        judul_objek(ui, &t.nm, "Titik pick-up");
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Titik", &t.p.len().to_string());
                        let lab = match t.lab.as_str() {
                            "z" => "RL",
                            "code" => "kode",
                            "none" => "tidak ada",
                            _ => "ID titik",
                        };
                        kv(ui, "Label", lab);
                        kv(ui, "Garis penghubung", &ya(t.garis));
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                    }
                    Kunci::Gis(i) => {
                        let t = &l.gis[i];
                        judul_objek(ui, &t.nm, "Tabel GIS");
                        seksi(ui, "Umum");
                        kv(ui, "Tampil", &tampil);
                        kv(ui, "Objek", &fmt_ribu(t.jumlah_objek()));
                        kv(ui, "Kolom", &t.kolom.len().to_string());
                        kv(ui, "Warna menurut", if t.ck.is_empty() { "satu warna" } else { &t.ck });
                        kv(ui, "Label", if t.lk.is_empty() { "tidak ada" } else { &t.lk });
                        let el = t.kz.map(|k| format!("kolom {}", t.kolom[k])).unwrap_or("dari topografi tampil (+0,5 m)".into());
                        kv(ui, "Elevasi", &el);
                        kv(ui, "Isi poligon", &ya(t.isi));
                        if let Some(Kelas::Angka(k)) = &t.kelas {
                            seksi(ui, &format!("Kelas {}", t.ck));
                            ui.add_space(3.0);
                            for (a, b, c) in k {
                                let s = if *a < -1e299 {
                                    format!("< {}", fmt_angka(*b, 3))
                                } else if *b > 1e299 {
                                    format!("≥ {}", fmt_angka(*a, 3))
                                } else {
                                    format!("{} – {}", fmt_angka(*a, 3), fmt_angka(*b, 3))
                                };
                                ui.horizontal(|ui| {
                                    ui.add_space(10.0);
                                    swatch(ui, Color32::from_rgb(c[0], c[1], c[2]), &s);
                                });
                            }
                            ui.add_space(3.0);
                        }
                        seksi(ui, "Geometri");
                        kv(ui, "Status", &bangun);
                    }
                }
            }
        }
    }

    fn tab_data(&mut self, ui: &mut egui::Ui, p: &Project) {
        let l = &p.lap;
        let tabel = |ui: &mut egui::Ui, id: &str, kepala: Vec<String>, baris: Vec<Vec<String>>, total: usize| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                let t = if total > baris.len() { format!("{} baris (ditampilkan {})", fmt_ribu(total), fmt_ribu(baris.len())) } else { format!("{} baris", fmt_ribu(total)) };
                ui.label(RichText::new(t).color(tema::redup()).size(12.0));
            });
            ui.add_space(4.0);
            egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
                egui::Grid::new(id).striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                    for k in &kepala {
                        ui.label(RichText::new(k).strong().size(12.0));
                    }
                    ui.end_row();
                    for b in &baris {
                        for v in b {
                            ui.label(RichText::new(v).size(12.0));
                        }
                        ui.end_row();
                    }
                });
            });
        };
        let s = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<String>>();
        match self.pilih {
            Pilihan::Objek(Kunci::Dataset(i)) => {
                let d = &p.dataset[i];
                judul_objek(ui, &d.nm, "Lubang");
                let baris: Vec<Vec<String>> = d
                    .lubang
                    .iter()
                    .take(1000)
                    .map(|h| {
                        let st = stat_lubang(h, 0.5, 1.0);
                        let c = h.p.first().copied().unwrap_or([0.0; 3]);
                        vec![
                            h.id.clone(),
                            h.src.clone(),
                            fmt_angka(c[0] + p.origin[0], 1),
                            fmt_angka(c[1] + p.origin[1], 1),
                            fmt_angka(h.collar_rl, 1),
                            fmt_angka(h.kedalaman(), 1),
                            if st.max.is_finite() { fmt_angka(st.max, 2) } else { "—".into() },
                        ]
                    })
                    .collect();
                tabel(ui, "dt-ds", s(&["Hole ID", "Jenis", "E", "N", "RL", "Kedalaman", "Au maks"]), baris, d.lubang.len());
            }
            Pilihan::Objek(Kunci::Gis(i)) => {
                let t = &l.gis[i];
                judul_objek(ui, &t.nm, "Tabel atribut");
                let baris: Vec<Vec<String>> = t.baris.iter().enumerate().filter(|(j, _)| t.geom.get(*j).is_some_and(|g| g.is_some())).take(500).map(|(_, r)| r.iter().map(teks_nilai).collect()).collect();
                tabel(ui, "dt-gis", t.kolom.clone(), baris, t.jumlah_objek());
            }
            Pilihan::Objek(Kunci::Fitur(i)) if !l.pemetaan.fitur[i].iv.is_empty() => {
                let f = &l.pemetaan.fitur[i];
                judul_objek(ui, &f.nm, "Interval channel");
                let mut kol: Vec<String> = Vec::new();
                for v in &f.iv {
                    for k in v.v.keys() {
                        if !kol.contains(k) {
                            kol.push(k.clone());
                        }
                    }
                }
                let baris = f
                    .iv
                    .iter()
                    .map(|v| [v.sid.clone(), fmt_angka(v.f, 2), fmt_angka(v.t, 2)].into_iter().chain(kol.iter().map(|k| v.v.get(k).map(|x| fmt_angka(*x, 3)).unwrap_or_default())).collect())
                    .collect();
                let kepala = s(&["Sample ID", "Dari", "Sampai"]).into_iter().chain(kol.iter().cloned()).collect();
                tabel(ui, "dt-ch", kepala, baris, f.iv.len());
            }
            Pilihan::Objek(Kunci::Titik(i)) => {
                let t = &l.pemetaan.titik[i];
                judul_objek(ui, &t.nm, "Titik pick-up");
                let baris = t.p.iter().map(|(id, q, k)| vec![id.clone(), fmt_angka(q[0], 3), fmt_angka(q[1], 3), fmt_angka(q[2], 3), k.clone()]).collect();
                tabel(ui, "dt-pf", s(&["ID", "E", "N", "RL", "Kode"]), baris, t.p.len());
            }
            _ => {
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(10.0);
                    ui.label(RichText::new("Pilih dataset bor, tabel GIS, channel atau titik pick-up di panel Project untuk melihat datanya.").color(tema::redup()));
                });
            }
        }
    }
}
