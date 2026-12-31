//! Menu **Plan bor** (panel Plan bor HTML): impor CSV, plan baru, plan aktif, parameter titik, alat Titik / Garis /
//! Grid area di 3D, terapkan ke semua, nomori ulang, hapus semua, jarak min. ke lubang lama, daftar plan, dan
//! jendela **Editor plan bor** (`plEdit`). Logika murni ada di `oreworks::plan`.
use crate::{App, Kunci};
use eframe::egui::{self, Color32, RichText};
use oreworks::plan::{self, Baris, Plan};
use oreworks::saring::js_angka as parse_js;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alat {
    Titik,
    Garis,
    Grid,
}

pub struct StatePlan {
    pub buka: bool,
    pub list: Vec<Plan>,
    /// plan aktif (`plact`)
    pub akt: Option<usize>,
    pub pesan: String,
    // parameter titik (isian teks seperti input HTML)
    pub bench: String,
    pub seq: String,
    pub fmt: String,
    pub az: String,
    pub dip: String,
    pub td: String,
    pub z_topo: bool,
    pub rl: String,
    pub dist: String,
    pub ext: String,
    pub lift: String,
    pub drift: String,
    pub cm: String,
    pub bulat: bool,
    pub su: String,
    pub sv: String,
    pub zigzag: bool,
    pub min: String,
    pub pad: usize,
    // alat 3D
    pub alat: Option<Alat>,
    pub poly: Vec<[f64; 2]>,
    pub garis_a: Option<[f64; 2]>,
    pub kursor: Option<[f64; 2]>,
    /// posisi layar saat tombol kiri ditekan (`dn`)
    pub tekan: Option<egui::Pos2>,
    pub geser: Option<usize>,
    pub hint: String,
    /// editor plan (`PLE`) dan isian sel yang sedang disunting
    pub ed: Option<usize>,
    pub ed_sel: Option<(usize, usize, String)>,
    pub d_e: String,
    pub d_n: String,
    pub d_z: String,
    pub ed_pesan: String,
}

impl Default for StatePlan {
    fn default() -> Self {
        StatePlan {
            buka: false,
            list: Vec::new(),
            akt: None,
            pesan: String::new(),
            bench: String::new(),
            seq: String::new(),
            fmt: "{BENCH}_{NO}".into(),
            az: String::new(),
            dip: String::new(),
            td: String::new(),
            z_topo: true,
            rl: String::new(),
            dist: "10".into(),
            ext: "0".into(),
            lift: "0".into(),
            drift: "0".into(),
            cm: String::new(),
            bulat: true,
            su: "10".into(),
            sv: "10".into(),
            zigzag: true,
            min: "3".into(),
            pad: 2,
            alat: None,
            poly: Vec::new(),
            garis_a: None,
            kursor: None,
            tekan: None,
            geser: None,
            hint: String::new(),
            ed: None,
            ed_sel: None,
            d_e: "0".into(),
            d_n: "0".into(),
            d_z: "0".into(),
            ed_pesan: String::new(),
        }
    }
}

/// `pnum(id, d)`
fn pnum(s: &str, d: f64) -> f64 {
    let v = parse_js(s);
    if v.is_finite() {
        v
    } else {
        d
    }
}

fn r3(x: f64) -> f64 {
    format!("{x:.3}").parse().unwrap_or(x)
}

fn ribu1(x: f64) -> String {
    crate::fmt_angka(x, 1).trim_end_matches(",0").to_string()
}

/// `plStat`
pub fn stat(p: &Plan) -> String {
    format!("{} lubang · {} m", p.rows.len(), ribu1(p.total()))
}

/// `plTgl`: dd-mm-yyyy
fn tgl() -> String {
    let w = crate::ui_impor::waktu_iso();
    format!("{}-{}-{}", &w[8..10], &w[5..7], &w[0..4])
}

impl App {
    fn pl_nama_plan_baru(&self) -> String {
        format!("Plan {}{}", tgl(), if self.pl.bench.is_empty() { String::new() } else { format!(" · {}", self.pl.bench) })
    }

    /// `plInitDef`: isi parameter yang masih kosong dari lubang GC aktif
    pub(crate) fn pl_init_def(&mut self) {
        let Some(p) = &self.proj else { return };
        let hs: Vec<_> = oreworks::ekspor::lubang_aktif(p, &|i| self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(true)).into_iter().map(|x| x.0).collect();
        let b = plan::bawaan(hs.into_iter(), p.origin);
        let s = &mut self.pl;
        s.pad = b.pad;
        let isi = |f: &mut String, v: f64| {
            if f.is_empty() {
                *f = oreworks::bor::js_angka(v);
            }
        };
        isi(&mut s.az, b.az);
        isi(&mut s.dip, b.dip);
        isi(&mut s.td, b.td);
        isi(&mut s.rl, b.rl);
        isi(&mut s.seq, 1.0);
    }

    fn pl_nama(&self, s: i64) -> String {
        plan::nama_titik(&self.pl.fmt, &self.pl.bench, s, self.pl.pad)
    }

    /// `plZf`: elevasi collar titik baru
    pub(crate) fn pl_zf(&self, e: f64, n: f64, dr: &oreworks::medan::Drape) -> f64 {
        if self.pl.z_topo {
            let z = dr.z_topo_min(e, n);
            if z.is_finite() {
                return r3(z);
            }
        }
        let r = parse_js(&self.pl.rl);
        if r.is_finite() {
            r
        } else {
            self.proj.as_ref().map(|p| p.origin[2]).unwrap_or(0.0)
        }
    }

    /// `plAct`: plan aktif (dibuat bila belum ada)
    fn pl_act(&mut self) -> usize {
        match self.pl.akt.filter(|&i| i < self.pl.list.len()) {
            Some(i) => i,
            None => {
                let nm = self.pl_nama_plan_baru();
                self.pl.list.push(Plan::baru(nm, self.pl.list.len()));
                self.pl.akt = Some(self.pl.list.len() - 1);
                self.pl.list.len() - 1
            }
        }
    }

    /// `plNewPt` untuk banyak titik sekaligus
    pub(crate) fn pl_titik_baru(&mut self, pts: &[[f64; 2]]) {
        let dr = self.drape_sekarang();
        let i = self.pl_act();
        for q in pts {
            let s = (parse_js(&self.pl.seq) as i64).max(0);
            let s = if s == 0 { 1 } else { s };
            let ps = &self.pl;
            let x = vec![
                ("Lift Rate".to_string(), oreworks::bor::js_angka(pnum(&ps.lift, 0.0))),
                ("Drift Rate".to_string(), oreworks::bor::js_angka(pnum(&ps.drift, 0.0))),
                ("Distance".to_string(), oreworks::bor::js_angka(pnum(&ps.dist, 10.0))),
                ("Extension".to_string(), oreworks::bor::js_angka(pnum(&ps.ext, 0.0))),
                ("Comment".to_string(), ps.cm.clone()),
            ];
            let r = Baris { id: self.pl_nama(s), e: r3(q[0]), n: r3(q[1]), z: self.pl_zf(q[0], q[1], &dr), az: pnum(&ps.az, 0.0), dip: pnum(&ps.dip, 60.0), dep: pnum(&ps.td, 20.0), x, mentah: None };
            self.pl.seq = (s + 1).to_string();
            let p = &mut self.pl.list[i];
            p.rows.push(r);
            p.edited = Some(true);
        }
        self.kotor = true;
    }

    /// collar lubang lama aktif (`plCols`): (Hole_ID, E, N)
    fn pl_cols(&self) -> Vec<(String, f64, f64)> {
        let Some(p) = &self.proj else { return Vec::new() };
        let o = p.origin;
        oreworks::ekspor::lubang_aktif(p, &|i| self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(true))
            .into_iter()
            .filter_map(|(h, _)| h.p.first().map(|q| (h.id.clone(), q[0] + o[0], q[1] + o[1])))
            .collect()
    }

    fn pl_impor(&mut self, fs: Vec<PathBuf>) {
        let mut msg = Vec::new();
        let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
        for f in fs {
            let nm = f.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let txt = match std::fs::read(&f) {
                Ok(b) => String::from_utf8_lossy(&b).into_owned(),
                Err(e) => {
                    msg.push((false, format!("{nm}: {e}")));
                    continue;
                }
            };
            match plan::baca_csv(&txt, &nm) {
                Err(e) => msg.push((false, e)),
                Ok((hd, rows)) => {
                    let far = rows.iter().map(|q| (q.e - o[0]).hypot(q.n - o[1])).fold(0.0, f64::max);
                    msg.push((true, format!("{nm}: {} lubang{}", rows.len(), if far > 5000.0 { " (jauh dari data, cek koordinat)" } else { "" })));
                    let col = plan::PPAL[self.pl.list.len() % plan::PPAL.len()].to_string();
                    self.pl.list.push(Plan { nm, on: true, col, hd, rows, edited: None });
                }
            }
        }
        if self.pl.akt.is_none_or(|i| i >= self.pl.list.len()) && !self.pl.list.is_empty() {
            self.pl.akt = Some(self.pl.list.len() - 1);
        }
        self.pl.pesan = msg.iter().map(|m| m.1.clone()).collect::<Vec<_>>().join("\n");
        self.kotor = true;
    }

    /// Jendela Plan bor.
    pub(crate) fn jendela_plan(&mut self, ctx: &egui::Context) {
        if !self.pl.buka || self.proj.is_none() {
            return;
        }
        let mut buka = true;
        let mut impor = false;
        let mut ubah_param = false;
        let mut aksi: Option<&str> = None;
        let mut per: Option<(usize, &str)> = None;
        let cols = self.pl_cols();
        egui::Window::new("Plan bor").open(&mut buka).resizable(true).default_width(380.0).default_height((ctx.content_rect().height() - 140.0).min(820.0)).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let s = &mut self.pl;
                ui.label(RichText::new("Impor & plan aktif").strong());
                ui.label(RichText::new("Impor rencana bor (CSV: Drillhole Name / Hole_ID, Easting, Northing, Elevation, Azimuth, Dip, Target Depth). Bisa beberapa file; tiap plan bisa diedit dan diekspor lagi.").small().color(crate::tema::redup()));
                ui.horizontal(|ui| {
                    if ui.button("⇧ Impor plan bor (.csv)…").clicked() {
                        impor = true;
                    }
                    if ui.button("+ Plan baru (hari ini)").clicked() {
                        aksi = Some("baru");
                    }
                });
                if !s.pesan.is_empty() {
                    ui.label(RichText::new(&s.pesan).small());
                }
                ui.horizontal(|ui| {
                    ui.label("Plan aktif");
                    let teks = match s.akt.and_then(|i| s.list.get(i)) {
                        Some(p) => format!("{} ({})", p.nm, p.rows.len()),
                        None => "(belum ada, dibuat otomatis)".into(),
                    };
                    egui::ComboBox::from_id_salt("plact").width(240.0).selected_text(teks).show_ui(ui, |ui| {
                        for (i, p) in s.list.iter().enumerate() {
                            ui.selectable_value(&mut s.akt, Some(i), format!("{} ({})", p.nm, p.rows.len()));
                        }
                    });
                });
                ui.add_space(6.0);
                ui.label(RichText::new("Parameter titik bor").strong());
                let isian = |ui: &mut egui::Ui, v: &mut String, w: f32| ui.add(egui::TextEdit::singleline(v).desired_width(w)).changed();
                ui.horizontal(|ui| {
                    ui.label("Bench");
                    ubah_param |= isian(ui, &mut s.bench, 70.0);
                    ui.label("No. berikut");
                    ubah_param |= isian(ui, &mut s.seq, 60.0);
                });
                ui.horizontal(|ui| {
                    ui.label("Format nama");
                    ubah_param |= isian(ui, &mut s.fmt, 200.0);
                });
                let s_no = (parse_js(&s.seq) as i64).max(0);
                let contoh = plan::nama_titik(&s.fmt, &s.bench, if s_no == 0 { 1 } else { s_no }, s.pad);
                ui.label(RichText::new(format!("Nama titik berikut: {contoh}")).small().color(crate::tema::redup()));
                ui.horizontal(|ui| {
                    ui.label("Az");
                    isian(ui, &mut s.az, 50.0);
                    ui.label("Dip");
                    isian(ui, &mut s.dip, 50.0);
                    ui.label("Depth");
                    isian(ui, &mut s.td, 50.0);
                    ui.label("m");
                });
                ui.horizontal(|ui| {
                    ui.label("Elevasi collar");
                    egui::ComboBox::from_id_salt("plZs").width(130.0).selected_text(if s.z_topo { "Dari topografi" } else { "Nilai tetap" }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut s.z_topo, true, "Dari topografi");
                        ui.selectable_value(&mut s.z_topo, false, "Nilai tetap");
                    });
                    ui.label("RL");
                    isian(ui, &mut s.rl, 60.0);
                });
                egui::CollapsingHeader::new("Kolom lain (Distance, Extension, Lift, Drift, Comment)").id_salt("plko").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Distance");
                        isian(ui, &mut s.dist, 50.0);
                        ui.label("Extension");
                        isian(ui, &mut s.ext, 50.0);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Lift rate");
                        isian(ui, &mut s.lift, 50.0);
                        ui.label("Drift rate");
                        isian(ui, &mut s.drift, 50.0);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Comment");
                        isian(ui, &mut s.cm, 200.0);
                    });
                    ui.checkbox(&mut s.bulat, "Bulatkan elevasi ke meter (ekspor)");
                });
                ui.add_space(6.0);
                ui.label(RichText::new("Buat titik di 3D").strong());
                ui.horizontal(|ui| {
                    for (a, t) in [(Alat::Titik, "Titik"), (Alat::Garis, "Garis"), (Alat::Grid, "Grid area")] {
                        if ui.selectable_label(s.alat == Some(a), t).clicked() {
                            aksi = Some(match a {
                                Alat::Titik => "alat_t",
                                Alat::Garis => "alat_g",
                                Alat::Grid => "alat_r",
                            });
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Spasi");
                    isian(ui, &mut s.su, 40.0);
                    ui.label("m · antar baris");
                    isian(ui, &mut s.sv, 40.0);
                    ui.label("m");
                    ui.checkbox(&mut s.zigzag, "zigzag");
                });
                ui.label(RichText::new("Titik: klik untuk menambah, tarik titik untuk memindah, Shift+klik untuk menghapus. Garis: tekan–tarik–lepas, titik tiap spasi. Grid: klik sudut-sudut area, klik ganda / klik titik pertama untuk selesai (baris searah azimuth). Esc = selesai. Paling mudah dari tampilan Plan.").small().color(crate::tema::redup()));
                ui.horizontal(|ui| {
                    if ui.button("Terapkan ke semua").on_hover_text("Terapkan Az, Dip, Depth dan elevasi di atas ke semua titik plan aktif").clicked() {
                        aksi = Some("semua");
                    }
                    if ui.button("Nomori ulang").clicked() {
                        aksi = Some("nomor");
                    }
                    if ui.button("Hapus semua titik").clicked() {
                        aksi = Some("hapus_semua");
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Jarak min. ke lubang lama");
                    isian(ui, &mut s.min, 50.0);
                    ui.label("m");
                });
                // plSum2
                match s.akt.and_then(|i| s.list.get(i)) {
                    None => {
                        ui.label(RichText::new("Belum ada plan aktif. Pakai alat di atas, impor CSV, atau + Plan baru.").small().color(crate::tema::redup()));
                    }
                    Some(p) => {
                        let mn = pnum(&s.min, 3.0);
                        let w = p.rows.iter().filter(|r| plan::terdekat(&cols, r.e, r.n).is_some_and(|d| d.0 < mn)).count();
                        ui.label(RichText::new(format!("{}: {} titik · total {} m", p.nm, p.rows.len(), ribu1(p.total()))).small());
                        if w > 0 {
                            ui.label(RichText::new(format!("⚠ {w} titik < {} m dari lubang lama", oreworks::bor::js_angka(mn))).small().color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28))));
                        }
                    }
                }
                ui.add_space(6.0);
                ui.label(RichText::new("Daftar titik plan").strong());
                if s.list.is_empty() {
                    ui.label(RichText::new("Belum ada plan bor.").small().color(crate::tema::redup()));
                }
                for (i, p) in s.list.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut p.on, "").changed() {
                            per = Some((i, "on"));
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&p.nm).strong());
                            ui.label(RichText::new(stat(p)).small().color(crate::tema::redup()));
                            ui.horizontal(|ui| {
                                let mut c = oreworks::lapangan::hex_rgb(&p.col).unwrap_or([255, 109, 0]);
                                if ui.color_edit_button_srgb(&mut c).changed() {
                                    p.col = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
                                    per = Some((i, "warna"));
                                }
                                if ui.button("✎ Edit").clicked() {
                                    per = Some((i, "edit"));
                                }
                                if ui.button("Ekspor").clicked() {
                                    per = Some((i, "ekspor"));
                                }
                            });
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            if ui.small_button("✕").on_hover_text("Hapus plan ini").clicked() {
                                per = Some((i, "hapus"));
                            }
                        });
                    });
                    ui.separator();
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Usulan dari potensi terbuka: ikut modul Analisis (tahap berikutnya).").small().color(crate::tema::redup()));
            });
        });
        if !buka {
            self.pl.buka = false;
            self.pl_alat(None);
        }
        let _ = ubah_param;
        if impor {
            let fs = match std::env::var("OW_UJI_PLAN") {
                Ok(v) => Some(v.split(';').map(PathBuf::from).collect()),
                Err(_) => rfd::FileDialog::new().add_filter("CSV", &["csv", "txt"]).pick_files(),
            };
            if let Some(fs) = fs {
                self.pl_impor(fs);
                self.perlu_pas = true;
            }
        }
        match aksi {
            Some("baru") => {
                let nm = self.pl_nama_plan_baru();
                self.pl.list.push(Plan::baru(nm, self.pl.list.len()));
                self.pl.akt = Some(self.pl.list.len() - 1);
                self.pl_init_def();
                self.pl.ed = self.pl.akt;
                self.kotor = true;
            }
            Some("alat_t") => self.pl_alat(Some(Alat::Titik)),
            Some("alat_g") => self.pl_alat(Some(Alat::Garis)),
            Some("alat_r") => self.pl_alat(Some(Alat::Grid)),
            Some("semua") => {
                let dr = self.drape_sekarang();
                if let Some(i) = self.pl.akt.filter(|&i| i < self.pl.list.len()) {
                    let (az, dip, td) = (self.pl.az.clone(), self.pl.dip.clone(), self.pl.td.clone());
                    let zs: Vec<f64> = self.pl.list[i].rows.iter().map(|r| self.pl_zf(r.e, r.n, &dr)).collect();
                    let p = &mut self.pl.list[i];
                    for (r, z) in p.rows.iter_mut().zip(zs) {
                        r.az = pnum(&az, r.az);
                        r.dip = pnum(&dip, r.dip);
                        r.dep = pnum(&td, r.dep);
                        r.z = z;
                    }
                    p.edited = Some(true);
                    self.kotor = true;
                }
            }
            Some("nomor") => {
                if let Some(i) = self.pl.akt.filter(|&i| i < self.pl.list.len() && !self.pl.list[i].rows.is_empty()) {
                    let mn = self.pl.list[i].rows.iter().filter_map(|r| plan::nomor_akhir(&r.id)).fold(f64::INFINITY, f64::min);
                    let mn = if mn.is_finite() { mn as i64 } else { (parse_js(&self.pl.seq) as i64).max(1) };
                    let n = self.pl.list[i].rows.len();
                    let nama: Vec<String> = (0..n).map(|k| self.pl_nama(mn + k as i64)).collect();
                    let p = &mut self.pl.list[i];
                    for (r, nm) in p.rows.iter_mut().zip(nama) {
                        r.id = nm;
                    }
                    p.edited = Some(true);
                    self.pl.seq = (mn + n as i64).to_string();
                    self.kotor = true;
                }
            }
            Some("hapus_semua") => {
                if let Some(i) = self.pl.akt.filter(|&i| i < self.pl.list.len() && !self.pl.list[i].rows.is_empty()) {
                    let p = &self.pl.list[i];
                    let ya = rfd::MessageDialog::new().set_title("Plan bor").set_description(format!("Hapus semua {} titik di \"{}\"?", p.rows.len(), p.nm)).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
                    if ya {
                        let mn = p.rows.iter().filter_map(|r| plan::nomor_akhir(&r.id)).fold(f64::INFINITY, f64::min);
                        if mn.is_finite() {
                            self.pl.seq = (mn as i64).to_string();
                        }
                        let p = &mut self.pl.list[i];
                        p.rows.clear();
                        p.edited = Some(true);
                        self.kotor = true;
                    }
                }
            }
            _ => {}
        }
        match per {
            Some((i, "edit")) => {
                self.pl.ed = Some(i);
                self.pl.ed_sel = None;
            }
            Some((i, "ekspor")) => self.pl_ekspor(i),
            Some((i, "hapus")) => {
                let nm = self.pl.list[i].nm.clone();
                let ya = rfd::MessageDialog::new().set_title("Plan bor").set_description(format!("Hapus plan \"{nm}\"?")).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
                if ya {
                    self.pl.list.remove(i);
                    self.pl.ed = match self.pl.ed {
                        Some(e) if e == i => None,
                        Some(e) if e > i => Some(e - 1),
                        x => x,
                    };
                    self.pl.akt = match self.pl.akt {
                        _ if self.pl.list.is_empty() => None,
                        Some(a) if a >= self.pl.list.len() => Some(self.pl.list.len() - 1),
                        x => x,
                    };
                    self.kotor = true;
                }
            }
            Some(_) => self.kotor = true,
            None => {}
        }
        self.jendela_editor_plan(ctx, &cols);
    }

    pub(crate) fn pl_alat(&mut self, a: Option<Alat>) {
        let a = if a.is_some() && self.pl.alat == a { None } else { a };
        self.pl.alat = a;
        self.pl.poly.clear();
        self.pl.garis_a = None;
        self.pl.geser = None;
        self.pl.hint = match a {
            Some(Alat::Titik) => "Plan bor · Titik: klik = tambah · tarik titik = pindah · Shift+klik = hapus · Esc = selesai".into(),
            Some(Alat::Garis) => format!("Plan bor · Garis: tekan–tarik–lepas, titik tiap {} m · Esc = selesai", oreworks::bor::js_angka(pnum(&self.pl.su, 10.0))),
            Some(Alat::Grid) => "Plan bor · Grid: klik sudut-sudut area, klik ganda / klik titik pertama = selesai · Esc = selesai".into(),
            None => String::new(),
        };
        if a.is_some() {
            self.pl_init_def();
        }
        self.kotor = true;
    }

    fn pl_ekspor(&mut self, i: usize) {
        let Some(p) = self.pl.list.get(i) else { return };
        let isi = p.ekspor_csv(self.pl.bulat);
        let nama = p.nama_ekspor();
        let tujuan = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(PathBuf::from(d).join(&nama)),
            None => rfd::FileDialog::new().set_file_name(&nama).add_filter("CSV", &["csv"]).save_file(),
        };
        let Some(t) = tujuan else { return };
        self.pesan = match std::fs::write(&t, isi) {
            Ok(()) => format!("Tersimpan: {}", t.display()),
            Err(e) => format!("Gagal menulis {}: {e}", t.display()),
        };
    }

    /// Jendela Editor plan bor (`plEdit`).
    fn jendela_editor_plan(&mut self, ctx: &egui::Context, cols: &[(String, f64, f64)]) {
        let Some(i) = self.pl.ed.filter(|&i| i < self.pl.list.len()) else {
            self.pl.ed = None;
            return;
        };
        let mut buka = true;
        let mut aksi: Option<&str> = None;
        let mut hapus: Option<usize> = None;
        let mut ubah = false;
        let mn = pnum(&self.pl.min, 3.0);
        let nm = self.pl.list[i].nm.clone();
        egui::Window::new(format!("Editor plan bor: {nm}")).id(egui::Id::unique("plw")).open(&mut buka).resizable(true).default_width(820.0).default_height(360.0).show(ctx, |ui| {
            let s = &mut self.pl;
            ui.horizontal_wrapped(|ui| {
                if ui.button("+ Tambah baris").clicked() {
                    aksi = Some("tambah");
                }
                if ui.button("RL dari topografi").on_hover_text("Elevasi collar = topografi yang dicentang (permukaan terendah)").clicked() {
                    aksi = Some("rl");
                }
                ui.label("Geser semua E");
                ui.add(egui::TextEdit::singleline(&mut s.d_e).desired_width(50.0));
                ui.label("N");
                ui.add(egui::TextEdit::singleline(&mut s.d_n).desired_width(50.0));
                ui.label("RL");
                ui.add(egui::TextEdit::singleline(&mut s.d_z).desired_width(50.0));
                if ui.button("Terapkan").clicked() {
                    aksi = Some("geser");
                }
                if ui.button("Ekspor CSV").clicked() {
                    aksi = Some("ekspor");
                }
                let p = &s.list[i];
                let t = if s.ed_pesan.is_empty() { stat(p) } else { format!("{} · {}", stat(p), s.ed_pesan) };
                ui.label(RichText::new(t).small().color(crate::tema::redup()));
            });
            ui.separator();
            const KOL: [&str; 7] = ["Hole ID", "Easting", "Northing", "Elevasi", "Azimuth", "Dip", "Kedalaman"];
            let lebar = [110.0, 95.0, 95.0, 70.0, 60.0, 50.0, 70.0];
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                egui::Grid::new("plt").striped(true).num_columns(10).spacing([6.0, 3.0]).show(ui, |ui| {
                    ui.label(RichText::new("#").strong());
                    for k in KOL {
                        ui.label(RichText::new(k).strong());
                    }
                    ui.label(RichText::new("Jrk lama (m)").strong()).on_hover_text("Jarak ke collar lama terdekat");
                    ui.label("");
                    ui.end_row();
                    let p = &mut s.list[i];
                    for (j, r) in p.rows.iter_mut().enumerate() {
                        ui.label((j + 1).to_string());
                        for c in 0..7 {
                            let nilai = match c {
                                0 => r.id.clone(),
                                _ => oreworks::bor::js_angka([0.0, r.e, r.n, r.z, r.az, r.dip, r.dep][c]),
                            };
                            let sedang = matches!(&s.ed_sel, Some((a, b, _)) if *a == j && *b == c);
                            let mut t = if sedang { s.ed_sel.as_ref().unwrap().2.clone() } else { nilai };
                            let resp = ui.add_sized([lebar[c], 20.0], egui::TextEdit::singleline(&mut t));
                            if resp.gained_focus() || (resp.has_focus() && !sedang) {
                                s.ed_sel = Some((j, c, t.clone()));
                            }
                            if resp.changed() {
                                s.ed_sel = Some((j, c, t.clone()));
                                // `inp.oninput`: id = teks, angka = parseFloat || 0
                                match c {
                                    0 => r.id = t.clone(),
                                    _ => {
                                        let v = parse_js(&t);
                                        let v = if v.is_finite() { v } else { 0.0 };
                                        match c {
                                            1 => r.e = v,
                                            2 => r.n = v,
                                            3 => r.z = v,
                                            4 => r.az = v,
                                            5 => r.dip = v,
                                            _ => r.dep = v,
                                        }
                                    }
                                }
                                ubah = true;
                            }
                            if resp.lost_focus() && sedang {
                                s.ed_sel = None;
                            }
                        }
                        match plan::terdekat(cols, r.e, r.n) {
                            Some((d, id)) => {
                                let t = RichText::new(format!("{d:.1}"));
                                let t = if d < mn { t.color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28))).strong() } else { t };
                                ui.label(t).on_hover_text(id);
                            }
                            None => {
                                ui.label("–");
                            }
                        }
                        if ui.small_button("✕").on_hover_text("Hapus baris").clicked() {
                            hapus = Some(j);
                        }
                        ui.end_row();
                    }
                });
            });
        });
        if !buka {
            self.pl.ed = None;
            self.pl.ed_sel = None;
            return;
        }
        if ubah {
            self.pl.list[i].edited = Some(true);
            self.pl.ed_pesan.clear();
            self.kotor = true;
        }
        if let Some(j) = hapus {
            let p = &mut self.pl.list[i];
            p.rows.remove(j);
            p.edited = Some(true);
            self.pl.ed_sel = None;
            self.kotor = true;
        }
        match aksi {
            Some("tambah") => {
                let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
                let p = &mut self.pl.list[i];
                let r = match p.rows.last() {
                    Some(l) => Baris { id: plan::id_berikut(&l.id), mentah: None, ..l.clone() },
                    None => Baris { id: "PLAN_01".into(), e: o[0], n: o[1], z: o[2], az: 0.0, dip: 60.0, dep: 20.0, x: Vec::new(), mentah: None },
                };
                p.rows.push(r);
                p.edited = Some(true);
                self.kotor = true;
            }
            Some("rl") => {
                let dr = self.drape_sekarang();
                let p = &mut self.pl.list[i];
                let mut n = 0;
                for r in p.rows.iter_mut() {
                    let z = dr.z_topo_min(r.e, r.n);
                    if z.is_finite() {
                        r.z = r3(z);
                        n += 1;
                    }
                }
                if n == 0 {
                    rfd::MessageDialog::new().set_title("Plan bor").set_description("Tidak ada topografi tercentang yang menutupi collar plan ini.").show();
                } else {
                    p.edited = Some(true);
                    self.pl.ed_pesan = format!("{n} RL diambil dari topografi");
                    self.kotor = true;
                }
            }
            Some("geser") => {
                let (de, dn, dz) = (pnum(&self.pl.d_e, 0.0), pnum(&self.pl.d_n, 0.0), pnum(&self.pl.d_z, 0.0));
                if de != 0.0 || dn != 0.0 || dz != 0.0 {
                    let p = &mut self.pl.list[i];
                    for r in p.rows.iter_mut() {
                        r.e += de;
                        r.n += dn;
                        r.z += dz;
                    }
                    p.edited = Some(true);
                    self.kotor = true;
                }
            }
            Some("ekspor") => self.pl_ekspor(i),
            _ => {}
        }
    }
}

impl App {
    /// proyeksi titik absolut ke layar
    pub(crate) fn pl_layar(&self, rect: egui::Rect, jangkau: f32) -> impl Fn(f64, f64, f64) -> Option<egui::Pos2> + '_ {
        let o = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
        let vp = self.kam.view_proj(rect.width() / rect.height(), jangkau);
        move |e: f64, n: f64, z: f64| {
            let c = vp * glam::Vec4::new((e - o[0]) as f32, (n - o[1]) as f32, (z - o[2]) as f32, 1.0);
            (c.w > 0.0).then(|| egui::pos2(rect.left() + (c.x / c.w * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - c.y / c.w * 0.5) * rect.height()))
        }
    }

    /// `plDraw`: garis putus-putus collar → ujung dan titik collar tiap plan menyala (plan aktif tebal);
    /// garis bantu alat yang sedang dipakai (`plRub`) dan petunjuk (`plhint`).
    pub(crate) fn plan_di_3d(&self, p: &egui::Painter, rect: egui::Rect, jangkau: f32) {
        if self.pl.list.iter().all(|q| !q.on || q.rows.is_empty()) && self.pl.alat.is_none() {
            return;
        }
        let ke = self.pl_layar(rect, jangkau);
        for (pi, q) in self.pl.list.iter().enumerate() {
            if !q.on || q.rows.is_empty() {
                continue;
            }
            let akt = self.pl.akt == Some(pi);
            let c = oreworks::lapangan::hex_rgb(&q.col).unwrap_or([255, 109, 0]);
            let col = if akt { Color32::from_rgb(c[0], c[1], c[2]) } else { Color32::from_rgba_unmultiplied(c[0], c[1], c[2], 140) };
            for r in &q.rows {
                let u = r.ujung();
                // putus-putus 1,2 m garis + 0,8 m celah (`LineDashedMaterial`)
                let n = ((r.dep / 2.0).ceil() as usize).clamp(1, 400);
                for k in 0..n {
                    let (t0, t1) = (k as f64 / n as f64, (k as f64 + 0.6) / n as f64);
                    let a = ke(r.e + (u[0] - r.e) * t0, r.n + (u[1] - r.n) * t0, r.z + (u[2] - r.z) * t0);
                    let b = ke(r.e + (u[0] - r.e) * t1, r.n + (u[1] - r.n) * t1, r.z + (u[2] - r.z) * t1);
                    if let (Some(a), Some(b)) = (a, b) {
                        p.line_segment([a, b], egui::Stroke::new(1.5, col));
                    }
                }
                if let Some(s) = ke(r.e, r.n, r.z) {
                    p.circle_filled(s, if akt { 5.0 } else { 3.5 }, col);
                }
            }
        }
        if self.pl.alat.is_some() {
            let dr = self.drape_sekarang();
            let mut t: Vec<[f64; 2]> = match self.pl.alat {
                Some(Alat::Garis) => self.pl.garis_a.into_iter().chain(self.pl.garis_a.and(self.pl.kursor)).collect(),
                Some(Alat::Grid) => self.pl.poly.iter().copied().chain(if self.pl.poly.is_empty() { None } else { self.pl.kursor }).collect(),
                _ => Vec::new(),
            };
            if matches!(self.pl.alat, Some(Alat::Grid)) && t.len() > 2 {
                t.push(t[0]);
            }
            let rl = parse_js(&self.pl.rl);
            let o2 = self.proj.as_ref().map(|p| p.origin[2]).unwrap_or(0.0);
            let z = |e: f64, n: f64| {
                let zt = dr.z_topo_min(e, n);
                if self.pl.z_topo && zt.is_finite() {
                    zt + 0.5
                } else if rl.is_finite() {
                    rl + 0.5
                } else {
                    o2 + 0.5
                }
            };
            let pts: Vec<egui::Pos2> = t.iter().filter_map(|q| ke(q[0], q[1], z(q[0], q[1]))).collect();
            let mg = Color32::from_rgb(0xd6, 0x24, 0x9f);
            if pts.len() >= 2 {
                p.add(egui::Shape::line(pts.clone(), egui::Stroke::new(1.5, mg)));
            }
            for q in &pts {
                p.circle_filled(*q, 3.5, mg);
            }
            if !self.pl.hint.is_empty() {
                crate::tema::teks_halo(p, rect.center_top() + egui::vec2(0.0, 14.0), egui::Align2::CENTER_TOP, &self.pl.hint, egui::FontId::proportional(12.5), crate::tema::teks());
            }
        }
    }

    /// `plPick`: posisi datar di bawah kursor: permukaan menyala yang terkena sinar, kalau tidak bidang setinggi RL.
    fn pl_pick(&self, pos: egui::Pos2, rect: egui::Rect, jangkau: f32, dr: &oreworks::medan::Drape) -> Option<[f64; 2]> {
        let o = self.proj.as_ref()?.origin;
        let inv = self.kam.view_proj(rect.width() / rect.height(), jangkau).inverse();
        let x = (pos.x - rect.left()) / rect.width() * 2.0 - 1.0;
        let y = 1.0 - (pos.y - rect.top()) / rect.height() * 2.0;
        let a = inv * glam::Vec4::new(x, y, 0.0, 1.0);
        let b = inv * glam::Vec4::new(x, y, 1.0, 1.0);
        let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
        let abs = |v: glam::Vec3| [v.x as f64 + o[0], v.y as f64 + o[1], v.z as f64 + o[2]];
        if let Some(q) = dr.potong_sinar(abs(a), abs(b)) {
            return Some([q[0], q[1]]);
        }
        let rl = parse_js(&self.pl.rl);
        let zr = (if rl.is_finite() { rl } else { o[2] } - o[2]) as f32;
        if (b.z - a.z).abs() < 1e-9 {
            return None;
        }
        let t = (zr - a.z) / (b.z - a.z);
        (t > 0.0).then(|| {
            let q = a + (b - a) * t;
            [q.x as f64 + o[0], q.y as f64 + o[1]]
        })
    }

    /// `plHit`: titik plan aktif dalam 12 px dari kursor
    fn pl_hit(&self, pos: egui::Pos2, rect: egui::Rect, jangkau: f32) -> Option<usize> {
        let q = self.pl.list.get(self.pl.akt?)?;
        let ke = self.pl_layar(rect, jangkau);
        let mut best: Option<(usize, f32)> = None;
        for (i, r) in q.rows.iter().enumerate() {
            if let Some(s) = ke(r.e, r.n, r.z) {
                let d = s.distance(pos);
                if d < 12.0 && best.is_none_or(|b| d < b.1) {
                    best = Some((i, d));
                }
            }
        }
        best.map(|b| b.0)
    }

    fn pl_buat_grid(&mut self, poly: Vec<[f64; 2]>) {
        let pts = plan::titik_grid(&poly, pnum(&self.pl.az, 0.0), pnum(&self.pl.su, 10.0), pnum(&self.pl.sv, 10.0), self.pl.zigzag);
        if pts.len() > 2000 {
            let ya = rfd::MessageDialog::new().set_title("Plan bor").set_description(format!("{} titik akan dibuat. Lanjutkan?", pts.len())).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
            if !ya {
                return;
            }
        }
        self.pl_titik_baru(&pts);
    }

    /// Masukan alat Titik / Garis / Grid area di viewport 3D.
    pub(crate) fn alat_plan_input(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, jangkau: f32) {
        let Some(alat) = self.pl.alat else { return };
        let (tekan, lepas, turun, pos, shift) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released(), i.pointer.primary_down(), i.pointer.interact_pos(), i.modifiers.shift));
        let hover = ui.input(|i| i.pointer.hover_pos());
        let dr = self.drape_sekarang();
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        if let Some(h) = hover.filter(|h| rect.contains(*h)) {
            self.pl.kursor = self.pl_pick(h, rect, jangkau, &dr);
            if alat == Alat::Garis {
                if let (Some(a), Some(w)) = (self.pl.garis_a, self.pl.kursor) {
                    let lh = (w[0] - a[0]).hypot(w[1] - a[1]);
                    let n = (lh / pnum(&self.pl.su, 10.0).max(0.5) + 1e-6).floor() as usize + 1;
                    self.pl.hint = format!("Garis {lh:.1} m → {n} titik · lepas untuk membuat");
                }
            }
        }
        let _ = resp;
        if tekan {
            if let Some(pos) = pos.filter(|p| rect.contains(*p) && ui.ctx().layer_id_at(*p) == Some(ui.layer_id())) {
                self.pl.tekan = Some(pos);
                if let Some(w) = self.pl_pick(pos, rect, jangkau, &dr) {
                    match alat {
                        Alat::Titik => {
                            let hi = self.pl_hit(pos, rect, jangkau);
                            if shift {
                                if let (Some(h), Some(a)) = (hi, self.pl.akt) {
                                    self.pl.list[a].rows.remove(h);
                                    self.pl.list[a].edited = Some(true);
                                    self.kotor = true;
                                }
                            } else if hi.is_some() {
                                self.pl.geser = hi;
                            } else {
                                self.pl_titik_baru(&[w]);
                            }
                        }
                        Alat::Garis => self.pl.garis_a = Some(w),
                        Alat::Grid => {}
                    }
                }
            }
        }
        if turun {
            if let (Alat::Titik, Some(g), Some(pos), Some(a)) = (alat, self.pl.geser, pos, self.pl.akt) {
                if let Some(w) = self.pl_pick(pos, rect, jangkau, &dr) {
                    let z = self.pl_zf(w[0], w[1], &dr);
                    if let Some(r) = self.pl.list.get_mut(a).and_then(|p| p.rows.get_mut(g)) {
                        r.e = r3(w[0]);
                        r.n = r3(w[1]);
                        r.z = z;
                    }
                    self.pl.list[a].edited = Some(true);
                    self.kotor = true;
                }
            }
        }
        if lepas {
            let pindah = matches!((self.pl.tekan, pos), (Some(a), Some(b)) if a.distance(b) > 4.0);
            match alat {
                Alat::Titik => self.pl.geser = None,
                Alat::Garis => {
                    if let Some(a) = self.pl.garis_a.take() {
                        let w = pos.and_then(|p| self.pl_pick(p, rect, jangkau, &dr)).unwrap_or(a);
                        let pts = plan::titik_garis(a, w, pnum(&self.pl.su, 10.0));
                        self.pl_titik_baru(&pts);
                        self.pl_alat(None);
                        self.pl_alat(Some(Alat::Garis));
                    }
                }
                Alat::Grid => {
                    if !pindah && self.pl.tekan.is_some() {
                        if let Some(pos) = pos {
                            if let Some(w) = self.pl_pick(pos, rect, jangkau, &dr) {
                                let tutup = self.pl.poly.len() >= 3 && {
                                    let q = self.pl.poly[0];
                                    let z = self.pl_zf(q[0], q[1], &dr);
                                    let ke = self.pl_layar(rect, jangkau);
                                    ke(q[0], q[1], z).is_some_and(|s| s.distance(pos) < 12.0)
                                };
                                if tutup {
                                    let poly = std::mem::take(&mut self.pl.poly);
                                    self.pl_buat_grid(poly);
                                } else {
                                    self.pl.poly.push(w);
                                    self.pl.hint = format!("Grid: {} sudut · klik ganda / klik titik pertama = selesai · Esc = batal", self.pl.poly.len());
                                }
                            }
                        }
                    }
                }
            }
            self.pl.tekan = None;
        }
        if alat == Alat::Grid && resp.double_clicked() && self.pl.poly.len() >= 3 {
            let mut poly = std::mem::take(&mut self.pl.poly);
            if poly.len() > 3 {
                poly.pop();
            }
            self.pl_buat_grid(poly);
        }
        if ui.ctx().memory(|m| m.focused().is_none()) && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            if !self.pl.poly.is_empty() || self.pl.garis_a.is_some() {
                self.pl_alat(None);
                self.pl_alat(Some(alat));
            } else {
                self.pl_alat(None);
            }
        }
        self.kotor = true;
    }
}
