//! Jenis desain Staging (a8 / a66, tab Staging HTML): bentuk awal, isian RL dan hasil sendiri di samping Pit final; batas pit
//! final (hasil Pit final / impor), jarak tangkap, jalan menuju jalan pit final. Penukaran isi project di
//! `ps_core::proyek_pit::pilih_staging`; semua alat desain bekerja pada jenis desain yang aktif.

use super::*;
use ps_core::proyek_pit;
use serde_json::{Value, json};

#[derive(Default)]
pub struct StagingUi {
    /// hasil jenis desain yang sedang tidak tampil (`STG` / `RES`)
    pub lain: Option<Arc<ps_core::pit_final::PitFinal>>,
    /// ringkasan batas pit final: (kunci isi, hasil `ringkas_fin`)
    fin: Option<(String, Option<(usize, f64, f64)>)>,
}

impl App {
    pub(super) fn staging(&self) -> bool {
        self.pit.as_ref().is_some_and(proyek_pit::staging_aktif)
    }

    pub(super) fn nama_jenis(&self) -> &'static str {
        if self.staging() { "Staging" } else { t("Pit final") }
    }

    /// klik Pit final / Staging di bilah alat, Desain, Project Tree
    pub(super) fn pilih_jenis(&mut self, stg: bool) {
        self.pilih = Pilih::PitFinal;
        self.terpilih = None;
        if self.staging() == stg || self.pit.is_none() {
            return;
        }
        if self.pf.jalan.is_some() || self.rc.jalan.is_some() || self.ra.jalan.is_some() {
            self.pesan = t("Tunggu hitungan selesai dulu, lalu ganti jenis desain.").into();
            return;
        }
        if self.et.aktif {
            self.pesan = t("Selesaikan Edit titik dulu, lalu ganti jenis desain.").into();
            return;
        }
        if self.pd.jalan() {
            self.pd_buang();
        }
        self.dig_batal();
        if let Some(pj) = self.pit.as_mut() {
            proyek_pit::pilih_staging(pj, stg);
        }
        std::mem::swap(&mut self.pf.hasil, &mut self.sg.lain);
        self.pf.sebelum = None;
        self.pf.galat.clear();
        self.pf.be_sel = None;
        self.ro = Default::default();
        self.kotor = true;
        self.hr_pit_baru();
        self.pesan = if stg { t("Jenis desain: Staging. Bentuk awal, isian RL dan hasilnya terpisah dari Pit final.") } else { t("Jenis desain: Pit final.") }.into();
    }

    /// batas pit final baru di project + lapisannya (`finFromL`); None = dihapus
    fn sg_pasang_final(&mut self, fin: Option<(String, Vec<Vec<[f64; 3]>>)>) {
        let Some(pj) = self.pit.as_mut() else { return };
        let lama = proyek_pit::isi(pj).fin;
        if let Some(f) = &lama {
            self.lapisan.retain(|l| !(l.jenis == impor::Jenis::Desain && l.asal == Some(usize::MAX) && l.nama == f.nama));
        }
        pj["fin"] = fin.as_ref().map_or(Value::Null, |(nm, l)| json!({ "nm": nm, "L": l }));
        if let Some(f) = proyek_pit::isi(pj).fin {
            self.lapisan.push(impor::Lapisan::dari_string(impor::Jenis::Desain, &f, Some(usize::MAX)));
        }
        // hasil staging lama dibuat dengan batas yang lama
        if self.staging() { self.pf.hasil = None } else { self.sg.lain = None }
        self.sg.fin = None;
        self.kotor = true;
    }

    /// "Impor pit final (.str / .dxf)": batas Staging & front bulanan
    pub(super) fn sg_impor_final(&mut self) {
        let Some(p) = rfd::FileDialog::new().add_filter("STR / DXF / CSV / TXT", &["str", "dxf", "csv", "txt"]).pick_file() else { return };
        let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let r = std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| ps_core::berkas::baca_garis(&b, &nm)).map(|q| q.0);
        match r {
            Ok(l) if !l.is_empty() => {
                self.pesan = tr!("Pit final dimuat: {} ({} string).", nm, l.len());
                self.sg_pasang_final(Some((nm, l)));
            }
            Ok(_) => self.pesan = tr!("⚠ {}: tidak ada string berkoordinat", nm),
            Err(e) => self.pesan = format!("⚠ {nm}: {e}"),
        }
    }

    /// "Pakai hasil Pit final" (`sfuse`)
    pub(super) fn sg_pakai_hasil(&mut self) {
        let h = if self.staging() { self.sg.lain.clone() } else { self.pf.hasil.clone() };
        let Some(h) = h else {
            self.pesan = t("Belum ada pit final. Buat dulu di Pit final, atau impor file pit final (.str).").into();
            return;
        };
        self.sg_pasang_final(Some((t("Hasil Pit final").into(), h.hasil.s.iter().map(|q| q.pts.clone()).collect())));
        self.pesan = t("Batas staging = hasil Pit final. Gambar bentuk awal staging, lalu tekan Buat staging.").into();
    }

    /// Staging tanpa batas pit final harus disetujui dulu (runNew a5)
    pub(super) fn sg_boleh_buat(&mut self) -> bool {
        if !self.staging() || self.sg_ringkas().is_some() {
            return true;
        }
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title("Pit Studio")
            .set_description(t("Belum ada batas pit final. Lanjutkan staging TANPA batas pit final?"))
            .set_buttons(rfd::MessageButtons::OkCancel)
            .show()
            == rfd::MessageDialogResult::Ok
    }

    fn sg_ringkas(&mut self) -> Option<(usize, f64, f64)> {
        let pj = self.pit.as_ref()?;
        let l = pj["fin"]["L"].as_array().filter(|l| !l.is_empty())?;
        let kunci = format!("{}|{}|{}", pj["fin"]["nm"], l.len(), l.iter().map(|s| s.as_array().map_or(0, |a| a.len())).sum::<usize>());
        if self.sg.fin.as_ref().is_none_or(|f| f.0 != kunci) {
            self.sg.fin = Some((kunci, ps_core::desain::batas::ringkas_fin(pj)));
        }
        self.sg.fin.as_ref()?.1
    }

    /// Properti → Staging: "Batas pit final (staging)"
    pub(super) fn sg_panel_batas(&mut self, ui: &mut egui::Ui) {
        if !self.staging() {
            return;
        }
        let ringkas = self.sg_ringkas();
        let fin = self.pit.as_ref().and_then(|p| proyek_pit::isi(p).fin.map(|f| f.nama));
        let mut aksi = 0;
        egui::CollapsingHeader::new(t("Batas pit final")).default_open(true).show(ui, |ui| {
            ui.small(RichText::new(t("Staging tidak boleh melewati pit final. Bagian batas staging yang lebih dekat dari jarak tangkap ke dinding final mengikuti string pit final; bagian lain tetap mengikuti desain staging.")).color(redup()));
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(self.sg.lain.is_some(), egui::Button::new(t("✓ Pakai hasil Pit final"))).on_disabled_hover_text(t("Belum ada pit final. Buat dulu di Pit final, atau impor file pit final (.str).")).clicked() {
                    aksi = 1;
                }
                if ui.button(t("▣ Muat pit final…")).clicked() {
                    aksi = 2;
                }
            });
            match (&fin, ringkas) {
                (Some(nm), Some((n, a, b))) => {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr!("{}: {} level RL ({} – {})", nm, n, angka(a, 1), angka(b, 1)));
                        if ui.small_button("✕").on_hover_text(t("Hapus batas")).clicked() {
                            aksi = 3;
                        }
                    });
                    if let Some(l) = self.lapisan.iter_mut().find(|l| l.jenis == impor::Jenis::Desain && l.asal == Some(usize::MAX) && l.nama == *nm)
                        && ui.checkbox(&mut l.tampil, t("Tampilkan pit final di 3D")).changed()
                    {
                        self.kotor = true;
                    }
                }
                (Some(nm), None) => {
                    ui.colored_label(BURUK, tr!("{}: tidak ada string bench tertutup, tidak bisa menjadi batas.", nm));
                }
                (None, _) => {
                    ui.label(RichText::new(t("Batas pit final belum dimuat.")).color(redup()));
                }
            }
            let Some(pj) = self.pit.as_mut() else { return };
            let mut snap = pj.get("snap").and_then(|v| v.as_f64().or_else(|| v.as_str().map(|s| s.trim().parse().unwrap_or(0.0)))).unwrap_or(12.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Jarak tangkap ke final")).color(redup()));
                if ui.add(egui::DragValue::new(&mut snap).range(0.0..=200.0).speed(0.5).suffix(" m")).on_hover_text(t("Bagian batas staging yang berjarak kurang dari ini ke tapak pit final mengikuti string pit final dari atas sampai bawah; selebihnya hasil simulasi. 0 = mati.")).changed() {
                    pj["snap"] = format!("{snap}").into();
                }
            });
            let mut sf = pj.get("sfroad") != Some(&Value::Bool(false));
            if ui.checkbox(&mut sf, t("Jalan staging menuju jalan pit final (otomatis)")).on_hover_text(t("Bila jalan pit final ada di dalam staging, jalan staging direncanakan mundur dari ujung atas jalan final sehingga keduanya tersambung.")).changed() {
                pj["sfroad"] = sf.into();
            }
        });
        match aksi {
            1 => self.sg_pakai_hasil(),
            2 => self.sg_impor_final(),
            3 => {
                let ok = rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Pit Studio").set_description(t("Hapus batas pit final?")).set_buttons(rfd::MessageButtons::OkCancel).show();
                if ok == rfd::MessageDialogResult::Ok {
                    self.sg_pasang_final(None);
                }
            }
            _ => {}
        }
    }

    /// keterangan hasil (`stgInfo`): RL yang menempel, bagian batas yang ikut string pit final
    pub(super) fn sg_info(&self, ui: &mut egui::Ui, p: &ps_core::pit_final::PitFinal) {
        if !p.staging {
            return;
        }
        let Some(i) = &p.hasil.stg else {
            ui.small(RichText::new(t("⚠ Tanpa batas pit final.")).color(Color32::from_rgb(0xb3, 0x5c, 0x00)));
            return;
        };
        if i.kena.is_empty() {
            ui.small(t("Staging seluruhnya di dalam pit final (belum menyentuh dinding final)."));
        } else {
            ui.small(tr!("Menempel / dipotong pit final pada RL: {}", i.kena.iter().map(|z| ps_core::desain::klip::js_angka(*z)).collect::<Vec<_>>().join(", ")));
        }
        if let (Some(a), Some(b)) = (i.tak_utuh.first(), i.tak_utuh.last()) {
            ui.small(tr!("Ikut string pit final per sektor tidak dipakai: bench atas pit final terbuka ke lereng (cincin RL {}–{} tidak utuh).", ps_core::desain::klip::js_angka(*a), ps_core::desain::klip::js_angka(*b)));
        }
        if let Some((n, dari)) = i.sektor {
            ui.small(tr!("Ikut string pit final pada {}% batas staging; sisanya hasil simulasi.", (100.0 * n as f64 / dari as f64).round()));
        }
    }

    /// kait uji `PITSTUDIO_STAGING="hasil;poly=e,n/e,n/…;buat"` sesudah *Buat pit* pertama selesai
    pub(super) fn sg_kait(&mut self, v: &str) {
        self.pilih_jenis(true);
        for q in v.split(';') {
            match q.split_once('=').unwrap_or((q, "")) {
                ("hasil", _) => self.sg_pakai_hasil(),
                ("final", _) => self.pilih_jenis(false),
                ("buat", _) => self.buat_pit(),
                (k @ ("mode" | "snap" | "sfroad"), x) => {
                    if let Some(pj) = self.pit.as_mut() {
                        match k {
                            "mode" => pj["smode"] = x.into(),
                            "sfroad" => pj[k] = (x != "0").into(),
                            _ => pj[k] = x.into(),
                        }
                    }
                }
                ("rl", x) => self.prm_set("srl", x.parse().ok()),
                ("poly", x) => {
                    let p: Vec<[f64; 2]> = x.split('/').filter_map(|a| a.split_once(',')).filter_map(|(a, b)| Some([a.trim().parse().ok()?, b.trim().parse().ok()?])).collect();
                    let (z, m) = (self.prm_f("srl").unwrap_or(0.0), self.mode_dig());
                    self.pasang_base("poly", &p, z, &m);
                }
                _ => {}
            }
        }
    }
}
