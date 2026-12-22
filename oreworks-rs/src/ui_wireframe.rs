//! Wireframe → **Impor wireframe (.msh / .dtm + .str / .obj / .dxf)** (port `#wif` HTML) dan panel properti
//! wireframe (`wiList`): warna, opasitas, domain analisis, centang "analisis", ⟳ ganti berkas, ✕ hapus.
//! Pembaca berkas ada di `oreworks::wireframe` (paritas dengan `readMsh` / `readDtm` / `readObj` / `readDxfMesh`).
use crate::{App, Kunci, Pesan, Pilihan};
use eframe::egui;
use oreworks::model::Wireframe;
use oreworks::wireframe::{self as wf, Mesh};
use std::path::PathBuf;
use std::sync::Arc;

/// Hasil pekerja impor / ganti wireframe.
pub struct HasilWf {
    /// per berkas wireframe: (nama berkas, mesh) atau pesan galat
    pub jadi: Vec<Result<(String, Mesh), String>>,
    /// hanya berkas .str yang dipilih
    pub str_saja: bool,
    /// `Some(i)`: ganti geometri wireframe ke-i (⟳), bukan menambah
    pub ganti: Option<usize>,
}

/// Suntingan panel yang menunggu diterapkan (tanpa menyalin verteks).
#[derive(Clone, PartialEq)]
pub struct UbahWf {
    pub warna: [u8; 3],
    pub op: f32,
    pub dom: Option<String>,
    pub use_dom: Option<bool>,
    pub dihapus: bool,
}

impl UbahWf {
    pub fn dari(w: &Wireframe) -> Self {
        UbahWf { warna: w.warna, op: w.opasitas, dom: w.dom.clone(), use_dom: w.use_dom, dihapus: w.dihapus }
    }
}

const EXT: [&str; 5] = ["msh", "dtm", "str", "obj", "dxf"];

/// Pekerja: baca semua berkas non-.str; .dtm dipasangkan dengan .str yang dipilih bersamanya.
fn proses(fs: Vec<PathBuf>, ganti: Option<usize>) -> HasilWf {
    let nama = |p: &PathBuf| p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let strs: Vec<(String, Vec<u8>)> = fs.iter().filter(|f| wf::ext(&nama(f)) == "str").filter_map(|f| Some((nama(f), std::fs::read(f).ok()?))).collect();
    let mut jadi = Vec::new();
    let utama: Vec<&PathBuf> = fs.iter().filter(|f| wf::ext(&nama(f)) != "str").collect();
    // ⟳ ganti: hanya berkas wireframe pertama (`fs.find`)
    let utama = if ganti.is_some() { utama.into_iter().take(1).collect() } else { utama };
    for f in utama {
        let nm = nama(f);
        let r = std::fs::read(f).map_err(|e| format!("{nm}: {e}")).and_then(|b| wf::baca(&nm, &b, &strs).map_err(|e| e.to_string()));
        jadi.push(r.map(|m| (nm, m)));
    }
    let str_saja = !strs.is_empty() && fs.iter().all(|f| wf::ext(&nama(f)) == "str");
    HasilWf { jadi, str_saja, ganti }
}

impl App {
    /// Dialog impor (`ganti = None`) atau ⟳ ganti berkas wireframe ke-i.
    pub(crate) fn dialog_impor_wf(&mut self, ctx: &egui::Context, ganti: Option<usize>) {
        // OW_UJI_WF: daftar berkas (dipisah ';') tanpa dialog (hanya untuk uji GUI otomatis)
        let uji = std::env::var("OW_UJI_WF").ok().map(|v| v.split(';').map(PathBuf::from).collect::<Vec<_>>());
        let Some(fs) = uji.or_else(|| {
            rfd::FileDialog::new()
                .set_title(if ganti.is_some() { "Ganti wireframe dengan file baru" } else { "Impor wireframe (.msh / .dtm + .str / .obj / .dxf)" })
                .add_filter("Wireframe", &EXT)
                .pick_files()
        }) else {
            return;
        };
        if self.proj.is_none() {
            self.project_baru();
        }
        let (tx, ctx, angkatan) = (self.tx.clone(), ctx.clone(), self.angkatan);
        self.pesan = format!("Membaca {} file…", fs.len());
        std::thread::spawn(move || {
            let hasil = proses(fs, ganti);
            let _ = tx.send(Pesan::ImporWf { angkatan, hasil });
            ctx.request_repaint();
        });
    }

    pub(crate) fn terima_wf(&mut self, h: HasilWf) {
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        let mut msg = Vec::new();
        if let Some(i) = h.ganti {
            // `wiReplace`: nama & geometri baru, warna / opasitas / domain tetap
            match h.jadi.into_iter().next() {
                Some(Ok((nm, m))) => {
                    if let Some(w) = p.wireframe.get_mut(i) {
                        w.nm = nm.clone();
                        w.v = m.v;
                        w.t = m.t;
                        w.ganti += 1;
                        msg.push(format!("{nm}: diganti · {}", wf::info(&Mesh { v: w.v.clone(), t: w.t.clone() })));
                    }
                }
                Some(Err(e)) => {
                    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Ganti wireframe").set_description(&e).show();
                    msg.push(format!("✗ {e}"));
                }
                None => {
                    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Ganti wireframe").set_description("Pilih file wireframe (.msh / .dtm + .str / .obj / .dxf).").show();
                }
            }
            self.pesan = msg.join(" · ");
            self.kotor = true;
            return;
        }
        let mut n = 0;
        for r in h.jadi {
            match r {
                Ok((nm, m)) => {
                    // OSETF: project yang dibuat kosong memakai verteks pertama sebagai titik acuan
                    let kosong = p.permukaan.is_empty()
                        && p.dataset.is_empty()
                        && p.wireframe.iter().all(|w| w.dihapus)
                        && p.lap.orto.iter().all(|o| o.dihapus);
                    if kosong && p.origin == [0.0; 3] && m.v.len() >= 3 {
                        p.origin = oreworks::impor::origin_dari([m.v[0], m.v[1], m.v[2]]);
                    }
                    let nv = (m.v.len() / 3).max(1) as f64;
                    let (cx, cy) = m.v.chunks_exact(3).fold((0.0, 0.0), |a, q| (a.0 + q[0], a.1 + q[1]));
                    let jauh = ((cx / nv - p.origin[0]).powi(2) + (cy / nv - p.origin[1]).powi(2)).sqrt();
                    let k = p.wireframe.iter().filter(|w| !w.dihapus).count();
                    let warna = oreworks::lapangan::hex_rgb(wf::WPAL[k % wf::WPAL.len()]).unwrap_or([0x1e, 0x88, 0xe5]);
                    let mut t = format!("{nm}: {}", wf::info(&m));
                    if jauh > 5000.0 {
                        t += &format!(" (berjarak {} km dari data bor, cek koordinat)", (jauh / 1000.0).round());
                    }
                    msg.push(t);
                    p.wireframe.push(Wireframe { nm, on: true, warna, opasitas: 0.55, v: m.v, t: m.t, dom: None, use_dom: None, dihapus: false, ganti: 0, ms: None, im: None });
                    let i = p.wireframe.len() - 1;
                    self.on.insert(Kunci::Wireframe(i), true);
                    self.pilih = Pilihan::Objek(Kunci::Wireframe(i));
                    n += 1;
                }
                Err(e) => msg.push(format!("✗ {e}")),
            }
        }
        if h.str_saja {
            msg.push("✗ File .str saja tidak membentuk wireframe: pilih juga file .dtm-nya. (Untuk topografi/pit pakai menu Permukaan.)".into());
        }
        self.pesan = msg.join(" · ");
        if n > 0 {
            self.perlu_pas = true;
            self.kotor = true;
        } else if !msg.is_empty() {
            rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Impor wireframe").set_description(self.pesan.clone()).show();
        }
    }

    /// Panel properti wireframe (kontrol `wiList`). Perubahan diterapkan sesudah panel digambar.
    pub(crate) fn properti_wf(&mut self, ui: &mut egui::Ui, w: &Wireframe, i: usize) {
        use crate::ui_kanan::seksi;
        let mut b = UbahWf::dari(w);
        let mut ganti = false;
        let baris = |ui: &mut egui::Ui, k: &str, isi: &mut dyn FnMut(&mut egui::Ui)| {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.add_sized([110.0, 22.0], egui::Label::new(k));
                isi(ui);
            });
        };
        seksi(ui, "Tampilan");
        baris(ui, "Warna", &mut |ui| {
            ui.color_edit_button_srgb(&mut b.warna);
        });
        baris(ui, "Opasitas", &mut |ui| {
            let mut v = self.wf_tmp.filter(|x| x.0 == i).map(|x| x.1).unwrap_or(oreworks::orto::tetap(b.op));
            let r = ui.add(egui::Slider::new(&mut v, 0.1..=1.0).step_by(0.05));
            if r.is_pointer_button_down_on() {
                self.wf_tmp = Some((i, v)); // diterapkan saat dilepas (klik tunggal juga)
            } else if self.wf_tmp.is_some_and(|x| x.0 == i) || r.changed() {
                b.op = v as f32;
                self.wf_tmp = None;
            }
        });
        seksi(ui, "Analisis");
        let bawaan = std::path::Path::new(&w.nm).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        baris(ui, "Domain", &mut |ui| {
            let mut s = match &self.wf_dom {
                Some((j, s)) if *j == i => s.clone(),
                _ => w.dom.clone().unwrap_or_else(|| bawaan.clone()),
            };
            let r = ui.add(egui::TextEdit::singleline(&mut s).desired_width(140.0));
            if r.changed() || r.has_focus() {
                self.wf_dom = Some((i, s.clone()));
            }
            if r.lost_focus() {
                self.wf_dom = None;
                let t = s.trim().to_string();
                if Some(&t) != w.dom.as_ref() && !(w.dom.is_none() && t == bawaan) {
                    b.dom = Some(t);
                }
            }
        });
        baris(ui, "", &mut |ui| {
            let mut u = b.use_dom != Some(false);
            if ui.checkbox(&mut u, "dipakai di analisis").changed() {
                b.use_dom = Some(u);
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ganti = ui.button("↻ Ganti file…").on_hover_text("Ganti dengan file baru (warna, opasitas & domain tetap)").clicked();
            if ui.button(egui::RichText::new("✕ Hapus wireframe").color(egui::Color32::from_rgb(0xc6, 0x28, 0x28))).clicked() {
                b.dihapus = rfd::MessageDialog::new()
                    .set_title("Hapus wireframe")
                    .set_description(format!("Hapus wireframe \"{}\" dari tampilan?", w.nm))
                    .set_buttons(rfd::MessageButtons::OkCancel)
                    .show()
                    == rfd::MessageDialogResult::Ok;
            }
        });
        ui.add_space(6.0);
        if ganti {
            self.wf_ganti = Some(i);
        }
        if b != UbahWf::dari(w) {
            self.wf_ubah = Some((i, b));
        }
    }

    /// Terapkan suntingan panel wireframe (sesudah panel selesai digambar).
    pub(crate) fn terapkan_wf(&mut self, ctx: &egui::Context) {
        if let Some(i) = self.wf_ganti.take() {
            self.dialog_impor_wf(ctx, Some(i));
        }
        let Some((i, b)) = self.wf_ubah.take() else { return };
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        let Some(w) = p.wireframe.get_mut(i) else { return };
        w.warna = b.warna;
        w.opasitas = b.op;
        w.dom = b.dom;
        w.use_dom = b.use_dom;
        if b.dihapus {
            w.dihapus = true;
            w.on = false;
            self.on.insert(Kunci::Wireframe(i), false);
            self.item.remove(&Kunci::Wireframe(i));
            self.pilih = Pilihan::Project;
            self.pesan = format!("Wireframe \"{}\" dihapus (simpan project untuk menghapus dari berkas).", w.nm);
        }
        self.kotor = true;
    }
}

#[cfg(test)]
mod uji {
    use crate::{App, Konteks, Kunci};
    use oreworks::format::Mentah;
    use oreworks::model::{Project, Wireframe};

    /// Fitur 0.10.0: warna / opasitas / ganti berkas wireframe yang disunting di panel harus membangun ulang mesh-nya.
    #[test]
    fn wireframe_dibangun_ulang_saat_properti_berubah() {
        let mut p = Project::dari_mentah(Mentah { info: Default::default(), bagian: oreworks::simpan::templat_bagian() }).unwrap();
        p.wireframe.push(Wireframe { nm: "a.msh".into(), on: true, warna: [1, 2, 3], opasitas: 0.55, v: vec![0.0; 9], t: vec![0, 1, 2], dom: None, use_dom: None, dihapus: false, ganti: 0, ms: None, im: None });
        let kx = Konteks { ue: None, an: Default::default(), stp: Default::default(), st_lab: true, fm_gaya: Default::default(), gis_pudar: true, gaya: Default::default(), kp_on: vec![], gc: true, pdh: true, drape: vec![], maks_tex: 4096, fl: Default::default(), f2: Default::default(), ds_on: vec![], km: None, wie: false, sisi_dtm: false, fk: None };
        let k = Kunci::Wireframe(0);
        let s0 = App::sig(k, &kx, &p);
        let ubah = |f: &dyn Fn(&mut Wireframe)| {
            let mut q = p.clone();
            f(&mut q.wireframe[0]);
            App::sig(k, &kx, &q)
        };
        assert_ne!(ubah(&|w| w.warna = [9, 9, 9]), s0, "warna");
        assert_ne!(ubah(&|w| w.opasitas = 1.0), s0, "opasitas");
        assert_ne!(ubah(&|w| w.ganti = 1), s0, "ganti berkas");
        assert_eq!(ubah(&|w| w.dom = Some("x".into())), s0, "domain tidak mengubah mesh");
        // garis segitiga wireframe (`wie`): sakelar membangun ulang & menambah mesh garis sisi
        let kx2 = Konteks { wie: true, ..kx };
        assert_ne!(App::sig(k, &kx2, &p), s0, "wie");
        let c = crate::Cache::baru(0);
        assert_eq!(crate::bangun(&p, &c, k, &kx2).unwrap().mesh.len(), 2);
    }
}
