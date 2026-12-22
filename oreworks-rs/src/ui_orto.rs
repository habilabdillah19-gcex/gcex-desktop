//! Permukaan → **Impor ortofoto (GeoTIFF / .jpg / .png + world file)** (port `#orf` HTML): gambar + world file
//! dipasangkan menurut nama, GeoTIFF dibaca turun-resolusi (`oreworks::orto`), gambar tanpa world file meminta
//! batas koordinat (`#orx`, tombol **Terapkan batas**). Panel properti ortofoto (`orList`): drape ke permukaan /
//! datar di RL, opasitas, relief, kualitas GeoTIFF, hapus.
use crate::{App, Kunci, Pesan, Pilihan};
use eframe::egui;
use oreworks::lapangan::Ortofoto;
use oreworks::model::JenisPermukaan;
use oreworks::orto::{self, Citra};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Hasil pekerja impor ortofoto.
pub struct HasilOrto {
    /// citra siap (sumber JPEG sudah dibuat)
    pub jadi: Vec<(Citra, String)>,
    /// pesan per berkas (`true` = galat)
    pub pesan: Vec<(String, bool)>,
    /// gambar terakhir tanpa world file (`ORPEND`)
    pub tunda: Option<(String, image::RgbaImage)>,
    /// GeoTIFF asli per nama ortofoto (untuk tile Tajam)
    pub gt: Vec<(String, PathBuf)>,
}

/// Gambar tanpa world file yang menunggu batas manual.
#[derive(Default)]
pub struct DialogBatas {
    pub tunda: Option<(String, image::RgbaImage)>,
    pub v: [f64; 4],
}

fn ext(p: &Path) -> String {
    p.extension().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn dasar(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn nama(p: &Path) -> String {
    p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Pekerja: urutan & pesan seperti `#orf.onchange` (GeoTIFF dulu, lalu gambar).
fn proses(fs: Vec<PathBuf>, origin: [f64; 3], ada_data: bool) -> HasilOrto {
    let wfs: Vec<&PathBuf> = fs.iter().filter(|f| orto::EXT_WORLD.contains(&ext(f).as_str())).collect();
    let ims: Vec<&PathBuf> = fs.iter().filter(|f| orto::EXT_GAMBAR.contains(&ext(f).as_str())).collect();
    let tifs: Vec<&PathBuf> = fs.iter().filter(|f| orto::EXT_TIFF.contains(&ext(f).as_str())).collect();
    let mut h = HasilOrto { jadi: Vec::new(), pesan: Vec::new(), tunda: None, gt: Vec::new() };
    let jauh = |c: &Citra| {
        let d = orto::jarak_pusat(&c.aff, c.w, c.h, origin);
        if d > 5000.0 && ada_data {
            format!(" (berjarak {} km dari data, cek sistem koordinat)", (d / 1000.0).round())
        } else {
            String::new()
        }
    };
    let baca_wf = |p: &Path| -> anyhow::Result<[f64; 6]> { orto::world(&std::fs::read_to_string(p)?) };
    for f in &tifs {
        let r = (|| -> anyhow::Result<(Citra, String)> {
            let wf = wfs.iter().find(|x| dasar(x) == dasar(f));
            let aff = match wf {
                Some(w) => Some(baca_wf(w)?),
                None => None,
            };
            let mut c = orto::baca_geotiff(f, aff)?;
            let src = orto::src_jpeg(&c.rgba)?;
            c.rgba = image::RgbaImage::new(0, 0);
            Ok((c, src))
        })();
        match r {
            Ok((c, src)) => {
                h.pesan.push((
                    format!(
                        "{}: GeoTIFF {} → ditampilkan {}×{} px, piksel {} m{}{}",
                        c.nm,
                        c.full.clone().unwrap_or_default(),
                        c.w,
                        c.h,
                        crate::fmt_angka(orto::piksel(&c.aff), 2),
                        if c.note.is_empty() { String::new() } else { format!(" · {}", c.note) },
                        jauh(&c)
                    ),
                    false,
                ));
                h.gt.push((c.nm.clone(), (*f).clone()));
                h.jadi.push((c, src));
            }
            Err(e) => h.pesan.push((format!("{}: {e:#}", nama(f)), true)),
        }
    }
    for f in &ims {
        let r = (|| -> anyhow::Result<()> {
            let im = orto::baca_gambar(f)?;
            let wf = wfs.iter().find(|x| dasar(x) == dasar(f)).or(if wfs.len() == 1 && ims.len() == 1 { wfs.first() } else { None });
            match wf {
                Some(w) => {
                    let aff = baca_wf(w)?;
                    let src = orto::src_jpeg(&im)?;
                    let c = Citra { nm: nama(f), w: im.width(), h: im.height(), aff, rgba: image::RgbaImage::new(0, 0), full: None, note: String::new(), gt: None, alpha: false };
                    h.pesan.push((format!("{} + {}: {}×{} px, piksel {} m{}", c.nm, nama(w), c.w, c.h, crate::fmt_angka(orto::piksel(&aff), 2), jauh(&c)), false));
                    h.jadi.push((c, src));
                }
                None => {
                    h.pesan.push((format!("{}: tanpa world file — isi batas koordinat (sudut kiri bawah & kanan atas) lalu Terapkan.", nama(f)), false));
                    h.tunda = Some((nama(f), im));
                }
            }
            Ok(())
        })();
        if let Err(e) = r {
            h.pesan.push((format!("{}: {e:#}", nama(f)), true));
        }
    }
    if ims.is_empty() && !wfs.is_empty() && tifs.is_empty() {
        h.pesan.push(("Pilih juga file gambarnya (bersamaan dengan world file).".into(), true));
    }
    h
}

impl App {
    pub(crate) fn dialog_impor_orto(&mut self, ctx: &egui::Context) {
        // OW_UJI_ORTO: daftar berkas (dipisah ';') tanpa dialog (hanya untuk uji GUI otomatis)
        let uji = std::env::var("OW_UJI_ORTO").ok().map(|v| v.split(';').map(PathBuf::from).collect::<Vec<_>>());
        let mut semua: Vec<&str> = orto::EXT_GAMBAR.to_vec();
        semua.extend(orto::EXT_TIFF);
        semua.extend(orto::EXT_WORLD);
        let Some(fs) = uji.or_else(|| {
            rfd::FileDialog::new()
                .set_title("Impor ortofoto (GeoTIFF / .jpg / .png + world file)")
                .add_filter("Ortofoto + world file", &semua)
                .pick_files()
        }) else {
            return;
        };
        if self.proj.is_none() {
            self.project_baru();
        }
        let Some(p) = &self.proj else { return };
        let ada_data = !p.permukaan.is_empty() || !p.dataset.is_empty();
        let (tx, ctx, angkatan, origin) = (self.tx.clone(), ctx.clone(), self.angkatan, p.origin);
        self.pesan = format!("Membaca {} berkas ortofoto…", fs.len());
        std::thread::spawn(move || {
            let hasil = proses(fs, origin, ada_data);
            let _ = tx.send(Pesan::ImporOrto { angkatan, hasil });
            ctx.request_repaint();
        });
    }

    /// Sasaran drape bawaan (`orAdd`): topografi pertama yang tampil, lalu permukaan apa pun, lalu datar.
    fn tg_bawaan(&self) -> String {
        let Some(p) = &self.proj else { return "flat".into() };
        let on = |i: usize| self.on.get(&Kunci::Permukaan(i)).copied().unwrap_or(false);
        p.permukaan
            .iter()
            .enumerate()
            .find(|(i, s)| s.jenis == JenisPermukaan::Topo && on(*i))
            .or_else(|| p.permukaan.iter().enumerate().find(|(i, _)| on(*i)))
            .or_else(|| p.permukaan.iter().enumerate().find(|(_, s)| s.jenis == JenisPermukaan::Topo))
            .map(|(_, s)| s.nm.clone())
            .unwrap_or_else(|| "flat".into())
    }

    /// Tambahkan ortofoto (`orAdd`); project tanpa data apa pun memakai pusat citra sebagai titik acuan.
    pub(crate) fn tambah_orto(&mut self, c: Citra, src: String) {
        let tg = self.tg_bawaan();
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        let kosong = p.permukaan.is_empty() && p.dataset.is_empty() && p.wireframe.is_empty() && p.lap.orto.iter().all(|o| o.dihapus);
        if kosong && p.origin == [0.0; 3] {
            let k = orto::sudut(&c.aff, c.w, c.h);
            let cx = k.iter().map(|q| q[0]).sum::<f64>() / 4.0;
            let cy = k.iter().map(|q| q[1]).sum::<f64>() / 4.0;
            p.origin = oreworks::impor::origin_dari([cx, cy, 0.0]);
        }
        let rl = if tg == "flat" { (p.origin[2] + 0.5).floor() } else { f64::NAN };
        p.lap.orto.push(c.ke_ortofoto(src, tg, rl));
        let i = p.lap.orto.len() - 1;
        self.on.insert(Kunci::Orto(i), true);
        self.pilih = Pilihan::Objek(Kunci::Orto(i));
        self.perlu_pas = true;
        self.kotor = true;
    }

    pub(crate) fn terima_orto(&mut self, h: HasilOrto) {
        let n = h.jadi.len();
        self.ot.gt.extend(h.gt);
        for (c, src) in h.jadi {
            self.tambah_orto(c, src);
        }
        if let Some((nm, im)) = h.tunda {
            let b = self.batas_permukaan();
            self.batas.v = b.unwrap_or([f64::NAN; 4]);
            self.batas.tunda = Some((nm, im));
        }
        let galat = h.pesan.iter().filter(|x| x.1).count();
        let teks: Vec<String> = h.pesan.into_iter().map(|(t, g)| if g { format!("✗ {t}") } else { t }).collect();
        self.pesan = teks.join(" · ");
        if galat > 0 && n == 0 && self.batas.tunda.is_none() {
            rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Impor ortofoto").set_description(self.pesan.clone()).show();
        }
    }

    /// `orBBox`: batas titik semua permukaan (E min, N min, E max, N max).
    fn batas_permukaan(&self) -> Option<[f64; 4]> {
        let p = self.proj.as_ref()?;
        let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for q in p.permukaan.iter().flat_map(|s| s.garis.iter().flatten()) {
            b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])];
        }
        b[0].is_finite().then_some(b)
    }

    /// Jendela batas manual (`#orx`).
    pub(crate) fn jendela_batas_orto(&mut self, ctx: &egui::Context) {
        let Some((nm, im)) = &self.batas.tunda else { return };
        let (nm, w, h) = (nm.clone(), im.width(), im.height());
        let mut buka = true;
        let mut terapkan = false;
        egui::Window::new("Batas koordinat ortofoto").open(&mut buka).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label(format!("{nm} ({w}×{h} px): tanpa world file — isi batas koordinat (sudut kiri bawah & kanan atas) lalu Terapkan."));
            let v = &mut self.batas.v;
            egui::Grid::new("orx").num_columns(4).show(ui, |ui| {
                for (k, (a, b)) in [("E min", "N min"), ("E max", "N max")].into_iter().enumerate() {
                    ui.label(a);
                    ui.add(egui::DragValue::new(&mut v[k * 2]).speed(1.0).max_decimals(3));
                    ui.label(b);
                    ui.add(egui::DragValue::new(&mut v[k * 2 + 1]).speed(1.0).max_decimals(3));
                    ui.end_row();
                }
            });
            terapkan = ui.button("Terapkan batas").clicked();
        });
        if terapkan {
            let v = [self.batas.v[0], self.batas.v[1], self.batas.v[2], self.batas.v[3]];
            match orto::aff_batas(v, w, h) {
                Err(e) => {
                    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Batas ortofoto").set_description(e.to_string()).show();
                }
                Ok(aff) => {
                    let (nm, im) = self.batas.tunda.take().unwrap();
                    match orto::src_jpeg(&im) {
                        Ok(src) => {
                            let c = Citra { nm: nm.clone(), w, h, aff, rgba: image::RgbaImage::new(0, 0), full: None, note: String::new(), gt: None, alpha: false };
                            self.tambah_orto(c, src);
                            self.pesan = format!("{nm}: batas manual diterapkan.");
                        }
                        Err(e) => self.pesan = format!("{nm}: {e:#}"),
                    }
                }
            }
        } else if !buka {
            self.batas.tunda = None;
        }
    }

    /// Panel properti ortofoto (kontrol `orList` HTML). Perubahan diterapkan sesudah panel digambar.
    pub(crate) fn properti_orto(&mut self, ui: &mut egui::Ui, o: &Ortofoto, i: usize, nama_sf: &[(String, JenisPermukaan)]) {
        use crate::ui_kanan::{kv, seksi};
        let mut b = o.clone();
        let mut hapus = false;
        let baris = |ui: &mut egui::Ui, k: &str, isi: &mut dyn FnMut(&mut egui::Ui)| {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.add_sized([110.0, 22.0], egui::Label::new(k));
                isi(ui);
            });
        };
        seksi(ui, "Drape");
        baris(ui, "Drape ke", &mut |ui| {
            let teks = |t: &str| -> String {
                if t == "flat" {
                    return "Datar di RL".into();
                }
                match nama_sf.iter().find(|x| x.0 == t) {
                    Some((n, j)) => format!("{}{n}", if *j == JenisPermukaan::Pit { "Pit: " } else { "Topo: " }),
                    None => t.to_string(),
                }
            };
            egui::ComboBox::from_id_salt(("o-tg", i)).width(170.0).selected_text(teks(&b.target)).show_ui(ui, |ui| {
                for (n, _) in nama_sf {
                    ui.selectable_value(&mut b.target, n.clone(), teks(n));
                }
                ui.selectable_value(&mut b.target, "flat".to_string(), "Datar di RL");
            });
        });
        if b.target == "flat" {
            if !b.rl.is_finite() {
                b.rl = self.proj.as_ref().map(|p| (p.origin[2] + 0.5).floor()).unwrap_or(0.0);
            }
            baris(ui, "RL bidang datar", &mut |ui| {
                let mut v = self.orto_tmp.filter(|x| x.0 == i && x.1 == "rl").map(|x| x.2).unwrap_or(b.rl);
                let r = ui.add(egui::DragValue::new(&mut v).speed(0.5).max_decimals(2));
                if r.is_pointer_button_down_on() {
                    self.orto_tmp = Some((i, "rl", v)); // diterapkan saat dilepas
                } else if self.orto_tmp.is_some_and(|x| x.0 == i && x.1 == "rl") || r.changed() {
                    b.rl = v;
                    self.orto_tmp = None;
                }
            });
        }
        baris(ui, "Opasitas", &mut |ui| {
            let mut v = self.orto_tmp.filter(|x| x.0 == i && x.1 == "op").map(|x| x.2).unwrap_or(orto::tetap(b.op));
            let r = ui.add(egui::Slider::new(&mut v, 0.1..=1.0).step_by(0.05));
            if r.is_pointer_button_down_on() {
                self.orto_tmp = Some((i, "op", v));
            } else if self.orto_tmp.is_some_and(|x| x.0 == i && x.1 == "op") || r.changed() {
                b.op = v as f32;
                self.orto_tmp = None;
            }
        });
        baris(ui, "Relief", &mut |ui| {
            ui.checkbox(&mut b.shade, "bayangan relief");
        });
        let tif = o.gt.is_some();
        let mut sambung = false;
        baris(ui, "Kualitas", &mut |ui| {
            let mut m = b.mode.clone().unwrap_or_else(|| "seimbang".into());
            egui::ComboBox::from_id_salt(("o-q", i)).width(170.0).selected_text(if m == "tajam" { "Tajam (ber-tile)" } else { "Seimbang (1 tekstur)" }).show_ui(ui, |ui| {
                ui.selectable_value(&mut m, "seimbang".to_string(), "Seimbang (1 tekstur)");
                ui.add_enabled_ui(tif, |ui| ui.selectable_value(&mut m, "tajam".to_string(), "Tajam (ber-tile)"));
            });
            if Some(&m) != b.mode.as_ref() && !(b.mode.is_none() && m == "seimbang") {
                b.mode = Some(m);
            }
        });
        let piks = orto::piksel(&o.aff);
        let cm = |v: f64| if v < 1.0 { format!("{} cm", crate::fmt_angka(v * 100.0, if v < 0.1 { 1 } else { 0 })) } else { format!("{} m", crate::fmt_angka(v, 2)) };
        let ket = match o.gt {
            Some((gw, _)) => {
                let asli = piks * o.w as f64 / gw as f64;
                let mut t = format!("Asli {} · dasar {}", cm(asli), cm(piks));
                if o.mode.as_deref() == Some("tajam") {
                    if self.ot.gt.contains_key(&o.nm) {
                        let n = self.ot.pilih.iter().filter(|k| k.0 == i).count();
                        t += &format!(" · tile aktif {n} (maks {}), zoom dekat untuk detail", oreworks::orto_tile::MAXT);
                        if o.op < 0.999 && !o.alpha {
                            t += " · tile hanya untuk opasitas 1";
                        }
                    } else {
                        t += " · berkas GeoTIFF asli belum tersambung di sesi ini (tampil sebagai Seimbang)";
                    }
                } else if asli < piks * 0.7 {
                    t += " · pilih Tajam agar zoom dekat setajam aslinya";
                }
                t
            }
            None => format!("Tampil {} (tile hanya untuk GeoTIFF)", cm(piks)),
        };
        kv(ui, "Resolusi", &ket);
        if o.mode.as_deref() == Some("tajam") && !self.ot.gt.contains_key(&o.nm) {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                if ui.button("Sambungkan GeoTIFF asli…").on_hover_text("Berkas GeoTIFF asli hanya diingat selama sesi; pilih lagi berkasnya agar tile Tajam aktif").clicked() {
                    sambung = true;
                }
            });
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            if ui.button(egui::RichText::new("✕ Hapus ortofoto").color(egui::Color32::from_rgb(0xc6, 0x28, 0x28))).clicked() {
                hapus = rfd::MessageDialog::new()
                    .set_title("Hapus ortofoto")
                    .set_description(format!("Hapus ortofoto \"{}\"?", o.nm))
                    .set_buttons(rfd::MessageButtons::OkCancel)
                    .show()
                    == rfd::MessageDialogResult::Ok;
            }
        });
        ui.add_space(6.0);
        if hapus {
            b.dihapus = true;
        }
        let berubah = b.target != o.target || b.rl.to_bits() != o.rl.to_bits() || b.op != o.op || b.shade != o.shade || b.mode != o.mode || b.dihapus;
        if b.mode != o.mode {
            self.ot.buang(i);
            self.ot.kosongkan_kam();
        }
        if berubah {
            self.orto_ubah = Some((i, b));
        }
        if sambung {
            self.ot_sambung(i);
        }
    }

    /// Terapkan suntingan panel ortofoto ke project (sesudah panel selesai digambar).
    pub(crate) fn terapkan_orto(&mut self) {
        let Some((i, b)) = self.orto_ubah.take() else { return };
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        if let Some(o) = p.lap.orto.get_mut(i) {
            let hapus = b.dihapus;
            *o = b;
            if hapus {
                o.on = false;
                self.on.insert(Kunci::Orto(i), false);
                self.item.remove(&Kunci::Orto(i));
                self.pilih = Pilihan::Project;
                self.pesan = format!("Ortofoto \"{}\" dihapus (simpan project untuk menghapus dari berkas).", o.nm);
            }
        }
        self.kotor = true;
    }
}

#[cfg(test)]
mod uji {
    use crate::{App, Konteks, Kunci};
    use oreworks::format::Mentah;
    use oreworks::model::Project;
    use oreworks::orto::Citra;

    /// Bug 0.8.0: ortofoto yang sasaran drape-nya berubah (dipindah ke topo gabungan / disunting di panel) tidak
    /// dibangun ulang karena tanda tangan bangunan tidak memuat properti ortofoto.
    #[test]
    fn ortofoto_dibangun_ulang_saat_properti_berubah() {
        let mut p = Project::dari_mentah(Mentah { info: Default::default(), bagian: oreworks::simpan::templat_bagian() }).unwrap();
        let c = Citra { nm: "a.jpg".into(), w: 4, h: 4, aff: [1.0, 0.0, 0.0, -1.0, 0.5, 3.5], rgba: image::RgbaImage::new(0, 0), full: None, note: String::new(), gt: None, alpha: false };
        p.lap.orto.push(c.ke_ortofoto("data:image/jpeg;base64,".into(), "topo1".into(), f64::NAN));
        let kx = Konteks { ue: None, an: Default::default(), stp: Default::default(), st_lab: true, fm_gaya: Default::default(), gis_pudar: true, gaya: Default::default(), kp_on: vec![], gc: true, pdh: true, drape: vec![], maks_tex: 4096, fl: Default::default(), f2: Default::default(), ds_on: vec![], km: None, wie: false, sisi_dtm: false, fk: None };
        let k = Kunci::Orto(0);
        let s0 = App::sig(k, &kx, &p);
        let ubah = |f: &dyn Fn(&mut oreworks::lapangan::Ortofoto)| {
            let mut q = p.clone();
            f(&mut q.lap.orto[0]);
            App::sig(k, &kx, &q)
        };
        assert_ne!(ubah(&|o| o.target = "Topo gabungan (2 periode)".into()), s0, "sasaran drape");
        assert_ne!(ubah(&|o| o.target = "flat".into()), s0, "datar");
        assert_ne!(ubah(&|o| o.rl = 100.0), s0, "RL");
        assert_ne!(ubah(&|o| o.op = 0.5), s0, "opasitas");
        assert_ne!(ubah(&|o| o.shade = false), s0, "relief");
    }
}
