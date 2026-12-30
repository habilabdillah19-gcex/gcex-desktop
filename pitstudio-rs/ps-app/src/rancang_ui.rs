//! Jendela Desain → Rancang Otomatis (a11 auCheck / auRender / auUse): tiap pola jalan dirancang penuh di utas latar
//! (`ps_core::desain::rancang`), dinilai, lalu yang dipilih menjadi pit final.
use super::*;
use ps_core::desain::klip::js_round;
use ps_core::desain::rancang::{self, Baris, Kandidat, Pilihan};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub struct Kerja {
    hasil: Arc<Mutex<Option<Result<Vec<Baris>, String>>>>,
    maju: Arc<AtomicUsize>,
    batal: Arc<AtomicBool>,
    n: usize,
    t0: std::time::Instant,
}

#[derive(Default)]
pub struct RcUi {
    pub buka: bool,
    pilih: Pilihan,
    pub jalan: Option<Kerja>,
    hasil: Vec<Baris>,
    skor: Vec<Option<f64>>,
    terbaik: Option<usize>,
    dtk: f32,
    dipakai: Option<usize>,
    pub(super) galat: String,
    /// bentuk awal + isian saat dihitung: bila berubah, tabel tidak berlaku lagi
    dasar: serde_json::Value,
}

fn dasar(pj: &serde_json::Value) -> serde_json::Value {
    serde_json::json!([pj["base"], pj["prm"], pj["dir"], pj["psm"], pj["cor"], pj["psb"], pj["rL"], pj["rR"], pj["ovr"], pj["sect"], pj["saz"], pj["sazl"], pj["rFold"]])
}

/// nama kandidat diterjemahkan per bagian
fn nama(s: &str) -> String {
    s.split(" · ").map(|b| i18n::t_opsi(b).map_or(b.to_string(), String::from)).collect::<Vec<_>>().join(" · ")
}

impl App {
    pub(super) fn rc_mulai(&mut self) {
        let Some(pj) = self.pit_kini() else { return };
        self.rc.galat.clear();
        self.rc.hasil.clear();
        self.rc.dipakai = None;
        self.rc.dasar = dasar(&pj);
        let k = match ps_core::desain::Konteks::dari_pit(&pj) {
            Ok(k) => k,
            Err(e) => {
                self.rc.galat = e;
                return;
            }
        };
        let p = self.rc.pilih;
        let n = rancang::kandidat(&k, &p).len();
        if n == 0 {
            self.rc.galat = t("Pilih minimal satu pola.").into();
            return;
        }
        let hasil = Arc::new(Mutex::new(None));
        let (maju, batal) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
        let (h2, m2, b2) = (hasil.clone(), maju.clone(), batal.clone());
        // sisakan satu inti untuk tampilan
        let utas = std::thread::available_parallelism().map_or(2, |x| x.get()).saturating_sub(1).clamp(1, 4);
        std::thread::spawn(move || {
            let r = rancang::jalankan(&k, &p, utas, &m2, &b2);
            if let Ok(mut g) = h2.lock() {
                *g = Some(r);
            }
        });
        self.rc.jalan = Some(Kerja { hasil, maju, batal, n, t0: std::time::Instant::now() });
    }

    pub(super) fn rc_cek(&mut self, ctx: &egui::Context) {
        let Some(k) = &self.rc.jalan else { return };
        let Some(r) = k.hasil.lock().ok().and_then(|mut g| g.take()) else {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
            return;
        };
        let batal = k.batal.load(Ordering::Relaxed);
        self.rc.dtk = k.t0.elapsed().as_secs_f32();
        self.rc.jalan = None;
        match r {
            _ if batal => {}
            Ok(b) => {
                let g = self.prm_f("rG").unwrap_or(10.0) / 100.0;
                (self.rc.skor, self.rc.terbaik) = rancang::skor_semua(&b, g);
                self.rc.hasil = b;
                // kait uji: PITSTUDIO_RANCANG=2 → pakai yang terbaik
                if std::env::var("PITSTUDIO_RANCANG").is_ok_and(|v| v == "2")
                    && let Some(i) = self.rc.terbaik
                {
                    self.rc_pakai(i);
                }
            }
            Err(e) => self.rc.galat = i18n::t_opsi(&e).map_or(e, String::from),
        }
    }

    /// `auUse(i)`
    fn rc_pakai(&mut self, i: usize) {
        let Some(c) = self.rc.hasil.get(i).map(|b| b.k.clone()) else { return };
        let Some(pj) = self.pit_kini() else { return };
        let label = nama(&c.nama);
        self.pf_latar(
            move |c: &Kandidat| {
                ps_core::pit_final::rancang(&pj, c).map(|mut p| {
                    p.hasil.info = vec![tr!("Dari Rancang Otomatis: {}.", label)];
                    p
                })
            },
            c.clone(),
        );
        if let Some(pj) = self.pit.as_mut() {
            rancang::ke_project(&c, pj);
        }
        self.rc.dasar = self.pit_kini().as_ref().map_or(serde_json::Value::Null, dasar);
        self.rc.dipakai = Some(i);
        self.kotor = true;
    }

    /// satu pekerjaan *Buat pit* di utas latar (hasil diambil `cek_pit`)
    pub(super) fn pf_latar<A: Send + 'static>(&mut self, f: impl FnOnce(&A) -> Result<ps_core::pit_final::PitFinal, String> + Send + 'static, a: A) {
        let k = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&a))).unwrap_or_else(|_| Err(t("galat internal saat membuat pit").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.edit_jalan = false;
        self.pf.galat.clear();
        self.pesan = t("Membuat pit…").into();
    }

    pub(super) fn jendela_rancang(&mut self, ctx: &egui::Context) {
        if !self.rc.buka {
            return;
        }
        let kini = self.pit_kini();
        if self.rc.jalan.is_none() && !self.rc.hasil.is_empty() && kini.as_ref().map(dasar).as_ref() != Some(&self.rc.dasar) {
            self.rc.hasil.clear();
        }
        let (mut buka, mut mulai, mut batal, mut pakai) = (true, false, false, None);
        let (merah, hijau) = (Color32::from_rgb(0xc9, 0x2a, 0x2a), Color32::from_rgb(0x2b, 0x8a, 0x3e));
        egui::Window::new(t("Desain › Rancang Otomatis")).open(&mut buka).default_pos([252.0, 104.0]).default_size([1010.0, 600.0]).min_width(520.0).vscroll(true).show(ctx, |ui| {
            // auCheck: daftar periksa
            let b = kini.as_ref().map(|p| &p["base"]);
            let topo = kini.as_ref().and_then(|p| p["topo"].as_array()).is_some_and(|a| !a.is_empty());
            let batas = b.is_some_and(|b| b["mode"] == "topo");
            let baris = |ui: &mut egui::Ui, ok: bool, s: String| {
                ui.label(RichText::new(format!("{} {s}", if ok { "✓" } else { "⚠" })).color(if ok { hijau } else { merah }));
            };
            baris(ui, topo, t("Topografi dimuat").into());
            baris(ui, batas, t("Batas terluar mode Batas topo (atas → bawah) sudah digambar").into());
            let f = |id: &str| angka(self.prm_f(id).unwrap_or(0.0), 1);
            ui.small(tr!("Geoteknik: tinggi bench {} m, muka {}°, berm {} m tiap {} bench", f("pH"), f("pA"), f("pB"), f("pN")));
            ui.small(tr!("Jalan: lebar {} m · kemiringan {}%", f("rW"), f("rG")));
            ui.small(match b.and_then(|b| b["rv"].as_array()) {
                Some(_) => t("Pintu masuk ramp: sesuai tarikan (titik 1 di luar → titik 2 di dalam)"),
                None => t("Pintu masuk ramp belum ditarik: dipakai titik otomatis"),
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let p = &mut self.rc.pilih;
                ui.checkbox(&mut p.spiral, t("Spiral (dua arah)"));
                ui.checkbox(&mut p.zig, t("Lurus + switchback (dua arah)"));
                ui.checkbox(&mut p.lurus, t("Lurus dari bibir ke dasar"))
                    .on_hover_text(t("Satu ramp lurus dari bibir pit langsung ke dasar. Pintu masuk dan arah dicari otomatis. Batas bukaan tetap, ramp memakan ke dalam."));
                ui.checkbox(&mut p.acuan, t("Acuan tanpa jalan")).on_hover_text(t("Pit tanpa jalan sebagai acuan: dasar pit & volume maksimum"));
                ui.checkbox(&mut p.empat_sisi, t("Pintu masuk dari 4 sisi batas")).on_hover_text(t("Batas bukaan tetap, lalu jalan dicoba masuk dari 4 sisi keliling batas (dua arah putar). Kolom Volume menunjukkan berapa persen volume berkurang dibanding acuan tanpa jalan."));
            });
            if let Some(k) = &self.rc.jalan {
                let m = k.maju.load(Ordering::Relaxed);
                ui.add(egui::ProgressBar::new(m as f32 / k.n.max(1) as f32).text(tr!("Merancang {}/{}", m, k.n)));
                if ui.button(t("Batal")).clicked() {
                    batal = true;
                }
                return;
            }
            let bebas = self.pf.jalan.is_none();
            if ui.add_enabled(topo && batas && bebas, egui::Button::new(t("▶ Jalankan & bandingkan"))).clicked() {
                mulai = true;
            }
            if !self.rc.galat.is_empty() {
                ui.label(RichText::new(format!("⚠ {}", self.rc.galat)).color(merah));
            }
            let r = &self.rc.hasil;
            if r.is_empty() {
                return;
            }
            ui.small(tr!("Selesai: {} kandidat dalam {} dtk. ★ = skor terbaik.", r.len(), angka(self.rc.dtk as f64, 1)));
            let acuan = r.iter().find(|b| b.k.mode.is_none()).and_then(|b| b.nilai.as_ref().ok()).map(|n| n.vol).filter(|v| *v > 0.0);
            egui::ScrollArea::horizontal().min_scrolled_height(420.0).show(ui, |ui| {
                egui::Grid::new("rc_tabel").striped(true).spacing([8.0, 4.0]).show(ui, |ui| {
                    for h in ["Pola jalan", "Dasar pit", "Akses jalan s/d", "Jalan", "Kemiringan maks", "Switchback", "Bertumpuk", "Tidak rata", "Volume", "Skor", ""] {
                        ui.small(tebal(t(h)));
                    }
                    ui.end_row();
                    for (i, b) in r.iter().enumerate() {
                        let baik = self.rc.terbaik == Some(i);
                        let nm = format!("{}{}", if baik { "★ " } else { "" }, nama(&b.k.nama));
                        ui.small(if baik { tebal(&nm).color(hijau) } else { RichText::new(nm) });
                        let n = match &b.nilai {
                            Ok(n) => n,
                            Err(e) => {
                                ui.small(RichText::new(tr!("gagal: {}", i18n::t_opsi(e).unwrap_or(e))).color(merah));
                                ui.end_row();
                                continue;
                            }
                        };
                        ui.small(format!("RL {}", angka(n.lantai, 1)));
                        let kosong = |ui: &mut egui::Ui, k: usize| {
                            for _ in 0..k {
                                ui.label("");
                            }
                        };
                        if let Some(zl) = n.langsung {
                            ui.small(RichText::new(tr!("langsung (bibir RL {})", angka(zl, 1))).color(hijau)).on_hover_text(t("Alat masuk langsung dari permukaan di sisi rendah: tanpa ramp"));
                            kosong(ui, 5);
                        } else if b.k.mode.is_some() {
                            let z = if n.zr.is_finite() { format!("RL {}", angka(n.zr, 1)) } else { "–".into() };
                            if n.tanpa_akses > 0.0 {
                                ui.small(RichText::new(tr!("{} ({} bench tanpa akses)", z, n.tanpa_akses)).color(merah));
                            } else {
                                ui.small(format!("{z} ✓"));
                            }
                            let mut s = format!("{} m", angka(n.panjang, 0));
                            if n.putus > 0 {
                                s += &tr!(" · {} putus", n.putus);
                            }
                            ui.small(if n.putus > 0 { RichText::new(s).color(merah) } else { RichText::new(s) });
                            ui.small(format!("{}%", angka(n.grade, 1)));
                            ui.small(n.sb.to_string());
                            ui.small(n.tumpuk.to_string());
                            ui.small(format!("{}%", js_round(n.off)));
                        } else {
                            ui.small(RichText::new(t("tanpa jalan")).color(redup()));
                            kosong(ui, 5);
                        }
                        let pct = acuan.filter(|_| b.k.mode.is_some()).map_or(String::new(), |a| format!(" ({}%)", angka(100.0 * (n.vol - a) / a, 1)));
                        ui.small(format!("{} rb m³{pct}", angka(n.vol / 1000.0, 0)));
                        ui.small(tebal(&self.rc.skor.get(i).copied().flatten().map_or("–".into(), |s| angka(s, 0))));
                        if self.rc.dipakai == Some(i) {
                            ui.small(RichText::new(t("dipakai")).color(redup()));
                        } else if ui.add_enabled(bebas, egui::Button::new(if b.k.mode.is_some() { t("Pakai") } else { t("Lihat") }).small()).clicked() {
                            pakai = Some(i);
                        }
                        ui.end_row();
                    }
                });
            });
            ui.small(t("Skor 100 dikurangi: 12 per bench dasar tanpa akses jalan, 25 per sambungan putus, 1,2 per switchback, titik bertumpuk, persen badan jalan tidak rata, dan kehilangan volume di atas 5% dari acuan."));
        });
        if mulai {
            self.rc_mulai();
        }
        if batal && let Some(k) = &self.rc.jalan {
            k.batal.store(true, Ordering::Relaxed);
        }
        if let Some(i) = pakai {
            self.rc_pakai(i);
        }
        self.rc.buka = buka;
    }
}
