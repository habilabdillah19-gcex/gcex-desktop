//! Edit pit → "Pilih pit untuk diedit" (a52 epw) dan muat pit impor (a6 edLoad): Pit final, Staging, pit final impor, desain
//! impor, atau berkas .str / .dxf menjadi pit yang bisa diperdalam, di-push back dan diedit titiknya.
use super::*;
use std::sync::Mutex;

/// parameter pit lama yang terbaca (estOld): tinggi bench, sudut muka, lebar berm, bench per berm; berm kosong = tanpa berm
#[derive(Clone, Copy)]
pub struct Terbaca {
    pub h: f64,
    pub a: f64,
    pub b: f64,
    pub n: f64,
    pub berm: bool,
}

impl Terbaca {
    /// syarat `ok` di edLoad: angka masuk akal untuk dipakai
    fn wajar(&self) -> bool {
        self.h.is_finite() && (2.0..=20.0).contains(&self.h) && (!self.a.is_finite() || (30.0..=85.0).contains(&self.a)) && (!self.berm || self.b <= 20.0)
    }
}

type Garis = Vec<Vec<[f64; 3]>>;
enum Sumber {
    String(String, Garis),
    Berkas(std::path::PathBuf),
}

impl App {
    /// Bilah atas "+ Desain baru": Pit final, bentuk awal terbuka. Tanpa project → project baru dulu.
    pub(super) fn ke_desain_baru(&mut self) {
        if self.pit.is_none() {
            self.pit_baru();
        }
        if self.pit.is_some() {
            self.pilih_jenis(false);
            self.pf.buka_bagian = Some("awal");
        }
    }

    pub(super) fn jendela_pilih_edit(&mut self, ctx: &egui::Context) {
        if !self.pf.pilih_edit {
            return;
        }
        let stg = self.staging();
        let (f, s) = if stg { (self.sg.lain.is_some(), self.pf.hasil.is_some()) } else { (self.pf.hasil.is_some(), self.sg.lain.is_some()) };
        let impor: Vec<(usize, String)> = self
            .lapisan
            .iter()
            .enumerate()
            .filter(|(_, l)| l.jenis == impor::Jenis::Desain && !l.garis.is_empty())
            .map(|(i, l)| (i, tr!("□ Pit impor: {}", l.nama)))
            .collect();
        let mut buka = true;
        let (mut jenis, mut sumber) = (None, None);
        egui::Window::new(t("Pilih pit untuk diedit")).open(&mut buka).collapsible(false).default_width(340.0).anchor(egui::Align2::CENTER_CENTER, [0.0, -60.0]).show(ctx, |ui| {
            ui.small(RichText::new(t("Pilih desain yang mau diubah: perdalam / sump, push back, Kuas Dinding, edit titik. Batalkan edit mengembalikan desain sebelumnya.")).color(redup()));
            ui.add_space(4.0);
            let mut b = |ui: &mut egui::Ui, nm: &str| ui.add_sized([ui.available_width(), 26.0], egui::Button::new(nm)).clicked();
            if f && b(ui, t("▲ Pit final (Desain baru)")) {
                jenis = Some(false);
            }
            if s && b(ui, t("▤ Staging")) {
                jenis = Some(true);
            }
            for (i, nm) in &impor {
                if b(ui, nm) {
                    sumber = Some(Sumber::String(self.lapisan[*i].nama.clone(), self.lapisan[*i].garis.clone()));
                }
            }
            if !f && !s && impor.is_empty() {
                ui.label(t("Belum ada desain di project ini."));
            }
            ui.separator();
            if b(ui, t("⇧ Impor pit jadi dari file (.str / .dxf)…"))
                && let Some(p) = rfd::FileDialog::new().add_filter(t("String Surpac / DXF"), &["str", "dxf"]).pick_file()
            {
                sumber = Some(Sumber::Berkas(p));
            }
        });
        if let Some(j) = jenis {
            self.pilih_jenis(j);
            if self.staging() == j {
                self.pf.buka_bagian = Some("edit");
                self.pf.pilih_edit = false;
            }
        } else if let Some(q) = sumber {
            self.muat_pit_impor(q);
        } else if !buka {
            self.pf.pilih_edit = false;
        }
    }

    /// kait uji `PITSTUDIO_EDIT_IMPOR=berkas` (`-` = hanya buka jendela pilihan)
    pub(super) fn edit_kait(&mut self, v: &str) {
        self.pf.pilih_edit = true;
        if v != "-" {
            self.muat_pit_impor(Sumber::Berkas(v.into()));
        }
    }

    fn muat_pit_impor(&mut self, q: Sumber) {
        self.pilih_jenis(false);
        if self.staging() || self.pf.jalan.is_some() || self.et.aktif {
            return;
        }
        let Some(pj) = self.pit_edit() else { return };
        self.pd_lepas();
        self.pf.pilih_edit = false;
        self.pf.terbaca = None;
        let k: super::pit_ui::Kerja = Arc::new(Mutex::new(None));
        let (k2, est) = (k.clone(), Arc::new(Mutex::new(None)));
        self.pf.terbaca_tunda = Some(est.clone());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| {
                let (nm, l) = match q {
                    Sumber::String(n, l) => (n, l),
                    Sumber::Berkas(p) => {
                        let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                        let l = std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| ps_core::berkas::baca_garis(&b, &nm))?.0;
                        (nm, l)
                    }
                };
                let (mut p, e) = ps_core::pit_final::muat(&pj, &l)?;
                let datar = e.s.iter().filter(|s| s.3).count();
                p.hasil.info = vec![tr!("{}: {} string ({} string bench, {} jalan / miring). Lantai RL {}.", nm, e.s.len(), datar, e.s.len() - datar, angka(e.zmin, 1))];
                let x = Terbaca { h: e.est.h, a: e.est.a, b: e.est.b, n: e.est.n, berm: !e.est.berms.is_empty() };
                p.hasil.info.push(if x.wajar() {
                    let mut s = tr!("Terbaca: tinggi bench {} m", angka(x.h, 1));
                    if x.a.is_finite() {
                        s += &tr!(", muka ±{}°", angka(x.a, 0));
                    }
                    s += &if x.berm { tr!(", berm ±{} m tiap {} bench", angka(x.b, 1), angka(if x.n.is_finite() { x.n } else { 1.0 }, 0)) } else { t(", tanpa berm").to_string() };
                    s
                } else {
                    t("Parameter pit lama tidak bisa dibaca otomatis dari file ini. Isi manual di Bentuk awal & parameter.").into()
                });
                if let Ok(mut g) = est.lock() {
                    *g = x.wajar().then_some(x);
                }
                Ok(p)
            })
            .unwrap_or_else(|_| Err(t("galat internal saat membaca pit impor").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.edit_jalan = true;
        self.pf.galat.clear();
        self.pf.buka_bagian = Some("edit");
        self.pilih = Pilih::PitFinal;
        self.pesan = t("Membaca pit impor…").into();
    }

    /// Tombol "Pakai parameter ini" (euse): tinggi bench, sudut muka dan berm pit impor menjadi parameter desain.
    pub(super) fn tombol_terbaca(&mut self, ui: &mut egui::Ui) {
        if self.pf.jalan.is_none()
            && let Some(k) = self.pf.terbaca_tunda.take()
        {
            self.pf.terbaca = k.lock().ok().and_then(|g| *g);
        }
        let Some(x) = self.pf.terbaca else { return };
        if ui.button(t("Pakai parameter ini")).on_hover_text(t("Tinggi bench, sudut muka dan berm pit impor disalin ke parameter desain.")).clicked() {
            self.prm_set("pH", Some(x.h));
            if x.a.is_finite() {
                self.prm_set("pA", Some(ps_core::desain::klip::js_round(x.a)));
            }
            if x.berm {
                self.prm_set("pB", Some(ps_core::desain::klip::js_round(x.b * 10.0) / 10.0));
                if x.n.is_finite() {
                    self.prm_set("pN", Some(x.n));
                }
            } else {
                self.prm_set("pB", Some(0.0));
            }
            self.pf.terbaca = None;
            self.pesan = t("Parameter pit impor dipakai.").into();
        }
    }
}
