//! Fase jadwal jalur alat (a31 schPhGo / schPhNext / schPhUnlock): fase berikut memakai topografi akhir fase sebelumnya dan
//! nomor shift-nya bersambung. Juga "Desain dari face position": hasil akhir fase dijadikan pit berbench (`ps_core::desain::muka`).

use super::*;
use crate::jalur_ui::Hasil;
use ps_core::desain::muka::{self, Muka};
use ps_core::jalur::{self, Tugas};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[derive(Default)]
pub struct Fase {
    pub nm: String,
    pub tugas: Vec<Tugas>,
    pub bnd: Vec<[f64; 2]>,
    /// jumlah shift fase-fase sebelumnya
    pub off: usize,
    pub kunci: bool,
    /// lapisan topografi awal (nama)
    pub dasar: Option<Vec<String>>,
    /// lapisan topografi akhir yang dibuat saat dikunci
    pub akhir: Option<String>,
    pub hasil: Option<Hasil>,
}

/// simulasi face position di utas latar
pub(super) struct Kerja {
    hasil: Arc<Mutex<Option<Result<Vec<Muka>, String>>>>,
    maju: Arc<AtomicUsize>,
    batal: Arc<AtomicBool>,
    t0: std::time::Instant,
}

#[derive(Default)]
pub struct MukaUi {
    pub(super) jalan: Option<Kerja>,
    res: Vec<Muka>,
    vs: f64,
    dtk: f32,
    galat: String,
    dipakai: Option<usize>,
}

fn nama_pola(s: &str) -> String {
    s.split(" · ").map(t_teks).collect::<Vec<_>>().join(" · ")
}
pub(super) fn t_teks(s: &str) -> String {
    i18n::t_opsi(s).map_or(s.to_string(), String::from)
}

impl App {
    /// semua fase dari project (fase aktif dipasang ke daftar jalur & batas); hasil dihitung ulang dengan Jalankan
    pub(super) fn fs_buka(&mut self) {
        let Some(pj) = &self.pit else { return };
        let s = &pj["sched"];
        let nama = |v: &serde_json::Value| v.as_array().map(|a| a.iter().filter_map(|q| q.as_str().map(String::from)).collect());
        self.jl.fase = s["phs"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(i, f)| Fase {
                nm: f["nm"].as_str().map_or(format!("{} {}", t("Fase"), i + 1), String::from),
                tugas: f["tasks"].as_array().into_iter().flatten().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect(),
                bnd: f["bnd"].as_array().into_iter().flatten().filter_map(|q| Some([q[0].as_f64()?, q[1].as_f64()?])).collect(),
                off: f["off"].as_u64().unwrap_or(0) as usize,
                dasar: nama(&f["base"]),
                akhir: f["out"].as_str().map(String::from),
                ..Default::default()
            })
            .collect();
        if self.jl.fase.is_empty() {
            self.jl.fase.push(Fase { nm: format!("{} 1", t("Fase")), ..Default::default() });
        }
        self.jl.ph = (s["ph"].as_u64().unwrap_or(0) as usize).min(self.jl.fase.len() - 1);
        self.fs_pasang();
    }

    fn fs_pasang(&mut self) {
        let f = &mut self.jl.fase[self.jl.ph];
        self.jl.tugas = std::mem::take(&mut f.tugas);
        self.bt.bnd = std::mem::take(&mut f.bnd);
        self.jl.hasil = f.hasil.take();
        self.jl.pilih = None;
    }

    /// keadaan fase aktif dikembalikan ke daftar fase (`schPhSave`)
    fn fs_titip(&mut self) {
        let ph = self.jl.ph;
        if let Some(f) = self.jl.fase.get_mut(ph) {
            f.tugas = std::mem::take(&mut self.jl.tugas);
            f.bnd = std::mem::take(&mut self.bt.bnd);
            f.hasil = self.jl.hasil.take();
        }
    }

    pub(super) fn fs_simpan(&self, pj: &mut serde_json::Value) {
        let lama = pj["sched"]["phs"].as_array().cloned().unwrap_or_default();
        let l: Vec<serde_json::Value> = self
            .jl
            .fase
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let kini = i == self.jl.ph;
                let (tugas, bnd) = if kini { (&self.jl.tugas, &self.bt.bnd) } else { (&f.tugas, &f.bnd) };
                let mut o = lama.get(i).filter(|o| o.is_object()).cloned().unwrap_or(json!({}));
                o["nm"] = f.nm.clone().into();
                o["off"] = f.off.into();
                o["lock"] = f.kunci.into();
                o["bnd"] = if bnd.is_empty() { json!(null) } else { json!(bnd.iter().map(|q| [q[0], q[1], 0.0]).collect::<Vec<_>>()) };
                o["base"] = json!(f.dasar);
                o["out"] = json!(f.akhir);
                o["tasks"] = json!(tugas);
                o
            })
            .collect();
        if !l.is_empty() {
            pj["sched"]["phs"] = l.into();
            pj["sched"]["ph"] = self.jl.ph.into();
        }
    }

    pub(super) fn topo_aktif(&self) -> Vec<String> {
        self.lapisan.iter().filter(|l| l.jenis == impor::Jenis::Topo && l.tampil).map(|l| l.nama.clone()).collect()
    }

    /// nyalakan hanya lapisan topografi `nm`; pit dipotong ulang bila berubah
    pub(super) fn topo_pakai(&mut self, nm: &[String]) {
        if self.topo_aktif() == nm || !self.lapisan.iter().any(|l| l.jenis == impor::Jenis::Topo && nm.contains(&l.nama)) {
            return;
        }
        self.lapisan.iter_mut().filter(|l| l.jenis == impor::Jenis::Topo).for_each(|l| l.tampil = nm.contains(&l.nama));
        let g: Vec<Vec<[f64; 3]>> = self.lapisan.iter().filter(|l| l.jenis == impor::Jenis::Topo && l.tampil).flat_map(|l| l.garis.iter().cloned()).collect();
        self.permukaan = ps_core::tin::topografi(&g);
        if self.pf.hasil.is_some() {
            self.buat_pit();
        }
        self.kotor = true;
    }

    /// `schPhGo(i)`
    fn fs_ke(&mut self, i: usize) {
        self.fs_titip();
        self.jl.ph = i;
        self.fs_pasang();
        self.jl.muka = Default::default();
        if self.jl.hasil.is_some() {
            self.jl_periode();
        } else {
            self.jl_lepas();
        }
        if let Some(d) = self.jl.fase[i].dasar.clone() {
            self.topo_pakai(&d);
        }
    }

    /// `schPhNext`: kunci fase ini, permukaan akhirnya = topografi awal fase berikut
    pub(super) fn fs_lanjut(&mut self) {
        let Some(h) = &self.jl.hasil else { return };
        let (np, akhir) = (h.sim.np, h.sim.np - 1);
        let ph = self.jl.ph;
        let nama = format!("{} {} ({})", t("Akhir"), self.jl.fase[ph].nm, jalur::label(&h.sim.a, akhir, false).replace('·', "-"));
        if self.jl.fase[ph].dasar.is_none() {
            self.jl.fase[ph].dasar = Some(self.topo_aktif());
        }
        if !self.jl_topo_baru(akhir, &nama) {
            return;
        }
        let n = self.jl.fase.len() + 1;
        let f = &mut self.jl.fase[ph];
        (f.kunci, f.akhir) = (true, Some(nama.clone()));
        let off = f.off + np;
        let lama = f.nm.clone();
        self.jl.fase.push(Fase { nm: format!("{} {n}", t("Fase")), off, dasar: Some(vec![nama]), ..Default::default() });
        self.fs_ke(ph + 1);
        self.langkah = 3;
        self.pesan = tr!("{} dikunci. Topografi awal {} = permukaan akhirnya; shift berlanjut.", lama, self.jl.fase[ph + 1].nm);
    }

    /// `schPhUnlock`: fase sesudahnya dihapus (lapisan topografinya dibiarkan)
    fn fs_buka_kunci(&mut self) {
        let ph = self.jl.ph;
        let isi = self.jl.fase[ph + 1..].iter().any(|f| !f.tugas.is_empty() || !f.bnd.is_empty());
        if isi && !std::mem::replace(&mut self.jl.yakin, true) {
            let nm: Vec<&str> = self.jl.fase[ph + 1..].iter().map(|f| f.nm.as_str()).collect();
            self.pesan = tr!("⚠ Fase sesudahnya ({}) akan dihapus. Klik Buka kunci sekali lagi untuk melanjutkan.", nm.join(", "));
            return;
        }
        self.jl.yakin = false;
        self.jl.fase.truncate(ph + 1);
        let f = &mut self.jl.fase[ph];
        (f.kunci, f.akhir) = (false, None);
        self.pesan = tr!("{} dibuka.", f.nm);
        self.kotor = true;
    }

    /// jalur & batas fase sebelumnya disalin ke fase aktif
    pub(super) fn fs_salin(&mut self) {
        let Some(l) = self.jl.ph.checked_sub(1) else { return };
        let id = self.jl.fase.iter().flat_map(|f| &f.tugas).map(|t| t.id).fold(0.0, f64::max);
        let mut q = self.jl.fase[l].tugas.clone();
        q.iter_mut().enumerate().for_each(|(k, t)| t.id = id + 1.0 + k as f64);
        self.jl.tugas = q;
        if self.bt.bnd.is_empty() {
            self.bt.bnd = self.jl.fase[l].bnd.clone();
        }
    }

    pub(super) fn fs_terkunci(&self) -> bool {
        self.jl.fase.get(self.jl.ph).is_some_and(|f| f.kunci)
    }

    /// baris fase di langkah 3 dan 4
    pub(super) fn fs_panel(&mut self, ui: &mut egui::Ui) {
        let (ph, n) = (self.jl.ph, self.jl.fase.len());
        let mut ke = None;
        let (mut lanjut, mut buka, mut salin) = (false, false, false);
        let jl = &self.jl;
        let sim = |i: usize| if i == ph { jl.hasil.as_ref() } else { jl.fase[i].hasil.as_ref() };
        Self::kartu(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, f) in jl.fase.iter().enumerate() {
                    let nm = if f.kunci { format!("{} ✓", f.nm) } else { f.nm.clone() };
                    let tip = match sim(i) {
                        Some(h) => format!("{} → {} · {} BCM", jalur::label(&h.sim.a, 0, false), jalur::label(&h.sim.a, h.sim.np - 1, false), angka(h.sim.vtot, 0)),
                        None => t("belum dijalankan").into(),
                    };
                    if ui.selectable_label(i == ph, nm).on_hover_text(tip).clicked() && i != ph {
                        ke = Some(i);
                    }
                }
                let f = &jl.fase[ph];
                if f.kunci {
                    buka = ui.button(t("Buka kunci")).on_hover_text(t("Fase ini bisa diubah lagi; fase sesudahnya dihapus.")).clicked();
                } else if ph + 1 == n && jl.hasil.is_some() {
                    lanjut = ui.button(t("Kunci & lanjut fase")).on_hover_text(t("Kunci fase ini; permukaan akhirnya menjadi topografi awal fase berikut.")).clicked();
                }
                if ph > 0 && !f.kunci && jl.tugas.is_empty() {
                    salin = ui.button(tr!("Salin jalur {}", jl.fase[ph - 1].nm)).on_hover_text(t("Jalur, alat, dan batas fase sebelumnya disalin, misalnya untuk lanjut lebih dalam.")).clicked();
                }
            });
            if n > 1 {
                let (tot, k) = (0..n).filter_map(sim).fold((0.0, 0), |a, h| (a.0 + h.sim.vtot, a.1 + 1));
                if k > 0 {
                    ui.label(RichText::new(tr!("Total {} fase: {} BCM", k, angka(tot, 0))).small().color(redup()));
                }
            }
            if let Some(d) = jl.fase[ph].dasar.as_ref().filter(|_| jl.hasil.is_some())
                && *d != self.topo_aktif()
                && !jl.fase[ph].kunci
            {
                ui.colored_label(BURUK, t("Lapisan topografi aktif berubah sejak simulasi: hasil memakai topografi lama. Jalankan ulang."));
            }
        });
        if !buka && (ke.is_some() || lanjut || salin) {
            self.jl.yakin = false;
        }
        if salin {
            self.fs_salin();
        }
        if let Some(i) = ke {
            self.fs_ke(i);
        }
        if lanjut {
            self.fs_lanjut();
        }
        if buka {
            self.fs_buka_kunci();
        }
    }

    // ---------- desain dari face position ----------

    pub(super) fn mk_mulai(&mut self) {
        let (Some(h), Some(pj)) = (&self.jl.hasil, self.pit_kini()) else { return };
        let k = match ps_core::desain::Konteks::dari_pit(&pj) {
            Ok(k) => k,
            Err(e) => {
                self.jl.muka.galat = e;
                return;
            }
        };
        let sim = h.sim.clone();
        let vs = sim.vtot;
        let hasil = Arc::new(Mutex::new(None));
        let (maju, batal) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
        let (h2, m2, b2) = (hasil.clone(), maju.clone(), batal.clone());
        // sisakan satu inti untuk tampilan
        let utas = std::thread::available_parallelism().map_or(2, |x| x.get()).saturating_sub(1).clamp(1, 4);
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| muka::jalankan(&k, &sim, utas, &m2, &b2))).unwrap_or_else(|_| Err("galat internal".into()));
            if let Ok(mut g) = h2.lock() {
                *g = Some(r);
            }
        });
        self.jl.muka = MukaUi { jalan: Some(Kerja { hasil, maju, batal, t0: std::time::Instant::now() }), vs, ..Default::default() };
    }

    pub(super) fn mk_cek(&mut self, ctx: &egui::Context) {
        let m = &mut self.jl.muka;
        let Some(k) = &m.jalan else { return };
        let Some(r) = k.hasil.lock().ok().and_then(|mut g| g.take()) else {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
            return;
        };
        m.dtk = k.t0.elapsed().as_secs_f32();
        m.jalan = None;
        match r {
            Ok(r) => m.res = r,
            Err(e) => m.galat = t_teks(&e),
        }
        // kait uji `muka=2`: langsung pakai rekomendasi
        if self.jl.muka_pakai && !self.jl.muka.res.is_empty() {
            self.jl.muka_pakai = false;
            self.mk_pakai(0);
        }
    }

    /// Pakai sebagai desain: pit final diganti, bentuk awal project = batas face position
    fn mk_pakai(&mut self, i: usize) {
        let (Some(m), Some(pj)) = (self.jl.muka.res.get(i).cloned(), self.pit_kini()) else { return };
        if self.pf.jalan.is_some() {
            return;
        }
        let label = nama_pola(m.nama);
        self.pf_latar(
            move |m: &Muka| {
                ps_core::pit_final::muka(&pj, m).map(|mut p| {
                    p.hasil.info = vec![tr!("Dari face position: {}.", label)];
                    p
                })
            },
            m.clone(),
        );
        if let Some(pj) = self.pit.as_mut() {
            m.ke_project(pj);
        }
        self.jl.muka.dipakai = Some(i);
        // topo awal: desainnya terlihat, bukan permukaan jadwal
        self.tampil.sampai_periode = 0;
        self.kotor = true;
    }

    pub(super) fn mk_panel(&mut self, ui: &mut egui::Ui) {
        let (mut mulai, mut pakai) = (false, None);
        let staging = self.staging();
        let sibuk = self.pf.jalan.is_some();
        let m = &self.jl.muka;
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Desain dari face position")));
            ui.label(RichText::new(t("Hasil akhir jadwal ini dibuat menjadi pit berbench: batas dari kotak tergali, lantai dari RL yang paling luas, volume disamakan, lalu 4 pola jalan dibandingkan.")).small().color(redup()));
            if let Some(k) = &m.jalan {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr!("{} simulasi selesai…", k.maju.load(Ordering::Relaxed)));
                    if ui.button(t("Batal")).clicked() {
                        k.batal.store(true, Ordering::Relaxed);
                    }
                });
            } else {
                mulai = ui.add_enabled(!staging, egui::Button::new(t("▶ Buat & bandingkan"))).on_disabled_hover_text(t("Pindah ke jenis desain Pit final dulu.")).clicked();
            }
            if !m.galat.is_empty() {
                ui.colored_label(BURUK, &m.galat);
            }
            if m.res.is_empty() {
                return;
            }
            ui.label(RichText::new(tr!("Volume jadwal {} BCM · {} pola dalam {} dtk. ★ = rekomendasi.", angka(m.vs, 0), m.res.len(), angka(m.dtk as f64, 1))).small().color(redup()));
            egui::Grid::new("mktab").striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                for n in ["Pola jalan", "Batas", "Lantai", "Volume", "Selisih", "Skor", ""] {
                    ui.label(tebal(t(n)).size(11.0));
                }
                ui.end_row();
                for (i, r) in m.res.iter().enumerate() {
                    ui.label(format!("{}{}", if i == 0 { "★ " } else { "" }, nama_pola(r.nama)));
                    match &r.nilai {
                        Err(e) => {
                            ui.colored_label(BURUK, t_teks(e));
                        }
                        Ok(n) => {
                            ui.label(format!("{}{} m", if r.o > 0.0 { "+" } else { "" }, angka(r.o, 1)));
                            ui.label(format!("RL {}", angka(n.lantai, 1)));
                            ui.label(angka(n.vol, 0));
                            let s = format!("{}{}%", if r.dv > 0.0 { "+" } else { "" }, angka(r.dv, 1));
                            if r.dv.abs() <= 3.0 { ui.label(s) } else { ui.colored_label(BURUK, s) };
                            ui.label(tebal(angka(r.skor, 0)));
                            let b = egui::Button::selectable(m.dipakai == Some(i), t("Pakai")).small();
                            if ui.add_enabled(!sibuk, b).on_hover_text(t("Jadikan pit final (mengganti pit yang ada), lalu ekspor atau edit seperti biasa.")).clicked() {
                                pakai = Some(i);
                            }
                        }
                    }
                    ui.end_row();
                }
            });
        });
        if mulai {
            self.mk_mulai();
        }
        if let Some(i) = pakai {
            self.mk_pakai(i);
        }
    }
}
