//! Jendela Desain → Bandingkan ramp di luar poligon (a18 roOpen): `ps_core::pit_final::ramp_luar` di utas latar, tabel
//! pembanding, saran, Pakai (cara A = hasil jadi; cara B = batas poligon diganti lalu Buat pit) dan Kembali.
use super::*;
use ps_core::desain::ramp_luar::{Banding, Rapi, Saran, Sisi};
use ps_core::pit_final::PitFinal;
use std::sync::Mutex;

type Kerja = Arc<Mutex<Option<Result<(Banding, Option<PitFinal>), String>>>>;

#[derive(Default)]
pub struct RoUi {
    pub(super) buka: bool,
    pub(super) jalan: Option<Kerja>,
    hasil: Option<(Banding, Option<Arc<PitFinal>>)>,
    pub(super) galat: String,
    /// sebelum "Pakai": bentuk awal project (cara B) dan pit
    semula: Option<(serde_json::Value, Option<Arc<PitFinal>>)>,
    /// bentuk awal saat dihitung / dipakai: bila project berubah, hasil & "Kembali" tidak berlaku lagi
    dasar: serde_json::Value,
    /// kait uji: langsung dipakai begitu selesai
    pub pakai_nanti: bool,
}

impl RoUi {
    pub fn awal(&self) -> bool {
        self.jalan.is_none() && self.hasil.is_none() && self.semula.is_none()
    }
    /// pembanding yang sudah selesai dihitung
    pub fn banding(&self) -> Option<&Banding> {
        self.hasil.as_ref().map(|h| &h.0)
    }
}

fn teks_rapi(r: Option<Rapi>) -> String {
    r.map_or("–".into(), |r| format!("{} / {} / {}", r.d, r.x, r.n))
}

/// selisih b terhadap a dalam persen, bertanda
fn persen(b: f64, a: f64) -> String {
    if a == 0.0 { "–".into() } else { format!("{}{}", if b >= a { "+" } else { "" }, angka((b - a) / a * 100.0, 1)) }
}

impl App {
    pub(super) fn ro_buka(&mut self) {
        self.ro.buka = true;
        if self.ro.jalan.is_none() && self.ro.semula.is_none() {
            self.ro_hitung();
        }
    }

    fn ro_hitung(&mut self) {
        let Some(pj) = self.pit_kini() else { return };
        self.ro.dasar = pj["base"].clone();
        self.ro.hasil = None;
        self.ro.galat.clear();
        let k: Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| ps_core::pit_final::ramp_luar(&pj)).unwrap_or_else(|_| Err(t("galat internal saat membandingkan ramp").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.ro.jalan = Some(k);
    }

    pub(super) fn ro_cek(&mut self, ctx: &egui::Context) {
        let Some(k) = &self.ro.jalan else { return };
        let Some(r) = k.lock().ok().and_then(|mut g| g.take()) else {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        };
        self.ro.jalan = None;
        match r {
            Ok((b, p)) => {
                self.ro.hasil = Some((b, p.map(Arc::new)));
                if std::mem::take(&mut self.ro.pakai_nanti) {
                    self.ro_pakai();
                }
            }
            Err(e) => self.ro.galat = i18n::t_opsi(&e).map_or(e, String::from),
        }
    }

    /// `roApply`
    fn ro_pakai(&mut self) {
        let Some((b, p)) = &self.ro.hasil else { return };
        let base = self.pit.as_ref().map_or(serde_json::Value::Null, |v| v["base"].clone());
        if let Some((ring, pintu)) = b.batas.clone() {
            let Some(pj) = self.pit.as_mut() else { return };
            if pj["base"]["mode"] == "topo" {
                // titik di luar data topografi diberi teks, bukan null (isFinite(null) = true di HTML)
                let tz = |p: &[f64; 2]| self.lap_bm.topo.as_ref().map(|t| t.raster.z(p[0], p[1])).filter(|z| z.is_finite());
                let q: Vec<serde_json::Value> = ps_core::desain::ramp_luar::rapat(&ring).iter().map(|p| serde_json::json!([p[0], p[1], tz(p).map_or("-".into(), serde_json::Value::from)])).collect();
                pj["base"]["src3"] = q.into();
            }
            pj["base"]["src"] = serde_json::json!(ring);
            if let Some(e) = pintu {
                pj["base"]["rs"] = serde_json::json!(e);
                pj["base"]["lockEntry"] = true.into();
            }
            if let Some(o) = pj["base"].as_object_mut().filter(|_| pintu.is_none()) {
                o.remove("lockEntry");
            }
            self.ro.semula = Some((base, self.pf.hasil.clone()));
            self.buat_pit();
        } else if let Some(p) = p.clone() {
            self.ro.semula = Some((serde_json::Value::Null, self.pf.hasil.clone()));
            self.pf.sebelum = self.pf.hasil.take();
            self.pf.hasil = Some(p);
            self.hr_pit_baru();
        } else {
            return;
        }
        self.ro.dasar = self.pit.as_ref().map_or(serde_json::Value::Null, |v| v["base"].clone());
        self.pilih = Pilih::PitFinal;
        self.kotor = true;
        self.pesan = t("Ramp di luar poligon dipakai.").into();
    }

    /// `roBack`
    fn ro_kembali(&mut self) {
        let Some((base, pit)) = self.ro.semula.take() else { return };
        if !base.is_null()
            && let Some(pj) = self.pit.as_mut()
        {
            pj["base"] = base;
        }
        self.ro.dasar = self.pit.as_ref().map_or(serde_json::Value::Null, |v| v["base"].clone());
        self.pf.hasil = pit;
        self.pf.sebelum = None;
        self.hr_pit_baru();
        self.kotor = true;
        self.pesan = t("Kembali ke ramp di dalam poligon.").into();
    }

    pub(super) fn jendela_ramp_luar(&mut self, ctx: &egui::Context) {
        if !self.ro.buka {
            return;
        }
        if self.ro.jalan.is_none() && (self.ro.hasil.is_some() || self.ro.semula.is_some()) && self.pit.as_ref().is_none_or(|v| v["base"] != self.ro.dasar) {
            self.ro.hasil = None;
            self.ro.semula = None;
        }
        let mut buka = true;
        let (mut pakai, mut kembali, mut ulang) = (false, false, false);
        let merah = Color32::from_rgb(0xc9, 0x2a, 0x2a);
        egui::Window::new(t("Desain › Ramp di luar poligon")).open(&mut buka).default_pos([252.0, 104.0]).default_width(460.0).resizable(false).show(ctx, |ui| {
            ui.small(RichText::new(t("Bandingkan jalan yang dipotong ke dalam dinding (lantai menyempit) dengan jalan yang mendorong dinding keluar poligon (lantai tetap terluas).")).color(redup()));
            ui.add_space(4.0);
            if self.ro.jalan.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t("Menghitung desain tanpa jalan & desain ramp di luar…"));
                });
                return;
            }
            if !self.ro.galat.is_empty() {
                ui.label(RichText::new(format!("⚠ {}", self.ro.galat)).color(merah));
            }
            if let Some((b, _)) = &self.ro.hasil {
                let (i, o) = (&b.dalam, &b.luar);
                egui::Grid::new("ro_tabel").num_columns(3).striped(true).spacing([18.0, 4.0]).show(ui, |ui| {
                    ui.label("");
                    ui.label(tebal(t("Ramp di dalam")));
                    ui.label(tebal(t("Ramp di luar")));
                    ui.end_row();
                    let baris: [(&str, fn(&Sisi) -> String); 7] = [
                        ("Volume galian", |s| format!("{} m³", angka(s.vol, 0))),
                        ("Luas lantai", |s| format!("{} m²", angka(s.luas_lantai, 0))),
                        ("RL lantai", |s| angka(s.z_lantai, 1)),
                        ("RL crest teratas", |s| angka(s.z_atas, 1)),
                        ("Jalan sampai lantai", |s| match s.buntu {
                            None => t("ya").into(),
                            Some(z) if z.is_finite() => tr!("tidak, berhenti RL {}", angka(z, 1)),
                            Some(_) => t("tidak ada jalan").into(),
                        }),
                        ("Panjang jalan", |s| format!("{} m", angka(s.panjang, 0))),
                        ("Kerapian (gantung / silang / tak dipatuhi)", |s| teks_rapi(s.rapi)),
                    ];
                    for (n, f) in baris {
                        ui.label(t(n));
                        ui.label(f(i));
                        ui.label(f(o));
                        ui.end_row();
                    }
                });
                ui.add_space(4.0);
                let kecil = |ui: &mut egui::Ui, s: String| {
                    ui.small(RichText::new(s).color(redup()));
                };
                if b.batas.is_some() {
                    kecil(ui, t("Cara: poligon diperluas hanya di jalur jalan, lalu dirancang ulang. Pakai = batas poligon diganti batas baru.").into());
                } else {
                    kecil(ui, tr!("Cara: pit dibangun dari lantai terluas ke atas. Jalan: {} (paling rapi dari {} kombinasi).", b.label, b.coba));
                }
                if let Some((l, r, _)) = b.lain {
                    kecil(ui, tr!("Cara lainnya: lantai {} m², kerapian {}.", angka(l, 0), teks_rapi(r)));
                }
                ui.label(tr!("Dinding keluar dari pit sekarang paling jauh {} m (hanya di jalur jalan). Lantai {}%, volume {}%.", angka(b.keluar, 1), persen(o.luas_lantai, i.luas_lantai), persen(o.vol, i.vol)));
                if b.belum_sebanding() {
                    ui.label(RichText::new(t("⚠ Desain ramp di luar belum mencapai bibir pit di semua sisi — angka volume belum sebanding.")).color(merah));
                }
                let (s, c) = match b.saran() {
                    Saran::Pakai => (t("Rekomendasi: ramp di luar poligon. Pastikan lahan di luar poligon boleh digali (batas IUP, infrastruktur).").to_string(), Color32::from_rgb(0x2b, 0x8a, 0x3e)),
                    Saran::KurangRapi => (t("Belum disarankan: desain ramp di luar kurang rapi. Saran: ubah arah, titik awal, atau pola jalan, lalu bandingkan lagi.").to_string(), merah),
                    Saran::JalanPutus => (tr!("Belum disarankan: jalan tidak sampai ke bibir pit (berhenti RL {}, bibir RL {}). Saran: ubah arah / titik awal jalan.", angka(b.z_jalan, 1), angka(o.z_atas, 1)), merah),
                    Saran::JalanBuntu => (tr!("Belum disarankan: jalan tidak sampai ke lantai (berhenti RL {}, lantai RL {}). Saran: naikkan RL lantai, atau ubah arah / pola jalan.", angka(o.buntu.unwrap_or(f64::NAN), 1), angka(o.z_lantai, 1)), merah),
                    Saran::CukupDalam => (t("Perbedaan lantai kecil — ramp di dalam poligon sudah memadai.").to_string(), tx()),
                };
                ui.label(RichText::new(s).color(c));
                for w in b.warn.iter().take(3) {
                    let w = w.trim_start_matches(['⚠', ' ']);
                    // catatan biasa (ℹ) bukan peringatan
                    let (tanda, isi, c) = w.strip_prefix('ℹ').map_or(("⚠", w, merah), |x| ("ℹ", x.trim(), crate::redup()));
                    ui.small(RichText::new(format!("{tanda} {}", crate::i18n::catatan(isi))).color(c));
                }
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let sibuk = self.pf.jalan.is_some();
                let dipakai = self.ro.semula.is_some();
                if self.ro.hasil.is_some() && ui.add_enabled(!sibuk && !dipakai, egui::Button::new(t("✓ Pakai ramp di luar"))).clicked() {
                    pakai = true;
                }
                if dipakai && ui.add_enabled(!sibuk, egui::Button::new(t("↺ Kembali ke ramp di dalam"))).clicked() {
                    kembali = true;
                }
                if !dipakai && ui.add_enabled(!sibuk, egui::Button::new(t("↻ Hitung ulang"))).clicked() {
                    ulang = true;
                }
            });
        });
        if pakai {
            self.ro_pakai();
        }
        if kembali {
            self.ro_kembali();
        }
        if ulang {
            self.ro_hitung();
        }
        self.ro.buka = buka;
    }
}
