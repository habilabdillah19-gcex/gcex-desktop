//! Pit Schedule › Kunci & cabang rencana (a54 "Detail & aturan"): kunci blok ke periode lini waktu (`PL.lock`) dan
//! menyimpan beberapa hasil rencana untuk dibandingkan (`PL.br`). Seperti di HTML, keduanya hanya hidup selama sesi.

use super::*;
use ps_core::jadwal::HasilJadwal;

/// satu cabang rencana: hasil, kunci dan pengaturannya
pub struct Cabang {
    pub nm: String,
    hasil: HasilJadwal,
    kunci: Vec<(String, usize)>,
    cfg: Pengaturan,
    atur: blok_ui::Atur,
    fleet: Vec<Fleet>,
    kal: Vec<PeriodeKal>,
    ringkas: String,
    peringatan: bool,
    /// ore t, logam g, waste BCM, blok sisa, periode meleset
    jml: (f64, f64, f64, usize, usize),
}

impl App {
    /// klik blok saat mode kunci: kunci ke periode terpilih di lini waktu (Shift = lepas). `key` = kunci blok "k|s|b"
    pub(super) fn cb_klik(&mut self, key: &str, nm: &str, shift: bool) {
        let k = &mut self.bt.klik.kunci;
        if shift {
            k.retain(|q| q.0 != key);
            self.pesan = tr!("{} dilepas dari kunci.", nm);
            return;
        }
        let p = (self.tampil.sampai_periode as usize).saturating_sub(1);
        match k.iter_mut().find(|q| q.0 == key) {
            Some(q) => q.1 = p,
            None => k.push((key.into(), p)),
        }
        self.pesan = tr!("{} dikunci ke periode {}. Tekan ▶ Jalankan untuk menjadwalkan ulang.", nm, p + 1);
    }

    pub(super) fn cb_simpan(&mut self) {
        let Some(j) = &self.jadwal else { return };
        let Some(h) = &j.hasil else {
            self.pesan = t("Belum ada hasil. Atur di langkah 3 lalu ▶ Jalankan.").into();
            return;
        };
        let pintar = !(self.bt.dari_pit && self.bt.a.manual);
        let s = |f: fn(&ps_core::jadwal::PeriodeHasil) -> f64| h.periode.iter().map(f).sum::<f64>();
        // huruf berikutnya yang belum dipakai
        let nm = (0..)
            .map(|i: u32| match char::from_u32(65 + i).filter(|_| i < 26) {
                Some(c) => format!("{} {c}", t("Rencana")),
                None => format!("{} {}", t("Rencana"), i + 1),
            })
            .find(|n| self.bt.cabang.iter().all(|c| &c.nm != n))
            .unwrap_or_default();
        self.pesan = tr!("{} disimpan sebagai cabang.", nm);
        let c = Cabang {
            nm,
            jml: (s(|q| q.ore), s(|q| q.met), s(|q| q.wv), h.sisa.len(), h.meleset(&j.cfg.tg, pintar)),
            hasil: h.clone(),
            kunci: self.bt.klik.kunci.clone(),
            cfg: j.cfg.clone(),
            atur: self.bt.a.clone(),
            fleet: j.fleet.clone(),
            kal: j.kal.clone(),
            ringkas: j.ringkas.clone(),
            peringatan: j.peringatan,
        };
        self.bt.cabang.push(c);
    }

    pub(super) fn cb_pakai(&mut self, i: usize) {
        let (Some(j), Some(c)) = (&mut self.jadwal, self.bt.cabang.get(i)) else { return };
        (j.cfg, j.fleet, j.kal) = (c.cfg.clone(), c.fleet.clone(), c.kal.clone());
        (j.ringkas, j.peringatan) = (c.ringkas.clone(), c.peringatan);
        self.bt.klik.kunci = c.kunci.clone();
        // ukuran blok tetap: cabang dihapus setiap kali blok dihitung ulang
        self.bt.a = c.atur.clone();
        self.pesan = tr!("Memakai cabang {}.", c.nm);
        let h = c.hasil.clone();
        self.pasang_hasil(h);
        self.tampil.warna = ModeWarna::Periode;
        self.un.warna = Default::default();
        self.lini = true;
    }

    pub(super) fn cb_panel(&mut self, ui: &mut egui::Ui) {
        if self.jadwal.is_none() {
            return;
        }
        let ada = self.jadwal.as_ref().is_some_and(|j| j.hasil.is_some());
        let (mut simpan, mut pakai, mut hapus) = (false, None, None);
        Self::kartu(ui, |ui| {
            let bt = &mut self.bt;
            ui.label(tebal(t("Kunci & cabang rencana")));
            ui.horizontal(|ui| {
                if ui.toggle_value(&mut bt.kunci_on, t("Kunci blok ke periode")).changed() && bt.kunci_on && bt.muka {
                    // blok harus tampak supaya bisa diklik
                    bt.muka = false;
                    self.kotor = true;
                }
                let n = bt.klik.kunci.len();
                if n > 0 {
                    ui.label(RichText::new(tr!("{} blok dikunci", n)).small());
                    if ui.button(t("Lepas semua kunci")).clicked() {
                        bt.klik.kunci.clear();
                    }
                }
            });
            ui.label(RichText::new(t("Pilih periode di lini waktu, lalu klik blok di 3D = dikunci ke periode itu (Shift + klik = lepas). Jalankan lagi untuk menyusun ulang.")).small().color(redup()));
            simpan = ui.add_enabled(ada, egui::Button::new(t("+ Simpan rencana ini"))).on_disabled_hover_text(t("Belum ada hasil. Atur di langkah 3 lalu ▶ Jalankan.")).clicked();
            if bt.cabang.is_empty() {
                return;
            }
            egui::Grid::new("cabang").num_columns(7).striped(true).spacing([8.0, 3.0]).show(ui, |ui| {
                for h in [t("Cabang"), t("Ore (t)"), "g/t", "SR", t("sisa"), t("meleset"), ""] {
                    ui.label(tebal(h).size(11.0));
                }
                ui.end_row();
                for (i, c) in bt.cabang.iter_mut().enumerate() {
                    let (o, m, w, sisa, mel) = c.jml;
                    let r = |v: f64| if o > 0.0 { angka(v / o, 2) } else { "–".into() };
                    ui.add_sized([96.0, 18.0], egui::TextEdit::singleline(&mut c.nm));
                    ui.label(singkat(o));
                    ui.label(r(m));
                    ui.label(r(w));
                    ui.label(sisa.to_string());
                    ui.label(RichText::new(mel.to_string()).color(if mel > 0 { BURUK } else { tx() }));
                    ui.horizontal(|ui| {
                        if ui.small_button(t("Pakai")).clicked() {
                            pakai = Some(i);
                        }
                        if ui.small_button("×").on_hover_text(t("Hapus")).clicked() {
                            hapus = Some(i);
                        }
                    });
                    ui.end_row();
                }
            });
        });
        if simpan {
            self.cb_simpan();
        }
        if let Some(i) = pakai {
            self.cb_pakai(i);
        }
        if let Some(i) = hapus {
            self.bt.cabang.remove(i);
        }
    }
}
