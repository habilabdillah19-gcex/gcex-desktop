//! Grade × tonnage desain otomatis (a46): begitu block model dimuat, setiap desain (Pit final, Staging, desain impor) dihitung
//! ulang di utas latar tiap kali permukaannya, topografinya, atau aturan kadarnya berubah. Ringkasan tampil di kiri atas 3D bersama
//! selisih terhadap hitungan sebelumnya; klik baris = rincian per bench. Mesin: `ps_core::laporan_bm::ringkas_pit`.

use super::*;
use ps_core::laporan_bm::{self as lb, Permukaan, RingkasDesain};
use ps_core::pit_final::PitFinal;
use std::sync::Mutex;

type Jawab = Arc<Mutex<Option<Result<RingkasDesain, String>>>>;

struct Baris {
    nama: String,
    /// model, aturan, topografi, tinggi bench
    kunci: String,
    /// desain yang dihitung (None = desain impor)
    pit: Option<Arc<PitFinal>>,
    hasil: Option<Result<RingkasDesain, String>>,
    /// hitungan sebelumnya dan saat selisihnya muncul
    lama: Option<(RingkasDesain, std::time::Instant)>,
}

#[derive(Default)]
pub struct AgUi {
    baris: Vec<Baris>,
    /// nama, kunci, desain, jawaban
    jalan: Option<(String, String, Option<Arc<PitFinal>>, Jawab)>,
}

fn sama(a: &Option<Arc<PitFinal>>, b: Option<&Arc<PitFinal>>) -> bool {
    a.as_ref().map(Arc::as_ptr) == b.map(Arc::as_ptr)
}

/// `agDelta`: selisih ore, kadar, waste, SR (teks, warna: baik / buruk / netral)
fn selisih(a: &RingkasDesain, b: &RingkasDesain) -> Vec<(String, Option<bool>)> {
    let sg = |v: f64| if v > 0.0 { "+" } else { "−" };
    let (o, w) = (b.ore - a.ore, b.waste - a.waste);
    let nilai = |v: f64, naik_baik: bool| (v != 0.0).then_some((v > 0.0) == naik_baik);
    let mut p = vec![(format!("ore {}{} t", sg(o), singkat(o.abs())), nilai(o, true))];
    if a.ore > 0.0 {
        p[0].0 += &format!(" ({}{}%)", sg(o), angka(100.0 * o.abs() / a.ore, 1));
    }
    if (b.kadar - a.kadar).abs() >= 0.005 {
        p.push((tr!("kadar {} → {} g/t", angka(a.kadar, 2), angka(b.kadar, 2)), None));
    }
    p.push((format!("waste {}{} BCM", sg(w), singkat(w.abs())), nilai(w, false)));
    if let (Some(x), Some(y)) = (a.sr, b.sr) {
        p.push((format!("SR {} → {}", angka(x, 2), angka(y, 2)), if y > x + 0.005 { Some(false) } else if y < x - 0.005 { Some(true) } else { None }));
    }
    p
}

impl App {
    /// `agTick`: pasangkan jawaban utas, tandai desain yang berubah, hitung satu per satu
    pub(super) fn ag_tick(&mut self, ctx: &egui::Context) {
        if let Some((nm, kunci, pit, j)) = &self.ag.jalan {
            let Some(r) = j.lock().unwrap().take() else {
                ctx.request_repaint_after(std::time::Duration::from_millis(150));
                return;
            };
            if let Some(b) = self.ag.baris.iter_mut().find(|b| &b.nama == nm) {
                if let (Some(Ok(a)), Ok(n)) = (&b.hasil, &r) {
                    b.lama = a.beda(n).then(|| (a.clone(), std::time::Instant::now()));
                    if b.lama.is_some() {
                        let s: Vec<String> = selisih(a, n).into_iter().map(|q| q.0).collect();
                        self.pesan = tr!("{} berubah: {}", nm, s.join(" · "));
                    }
                }
                (b.kunci, b.pit, b.hasil) = (kunci.clone(), pit.clone(), Some(r));
            }
            self.ag.jalan = None;
        }
        let Some(i) = self.lapisan.iter().position(|l| l.bm.is_some()) else {
            self.ag.baris.clear();
            return;
        };
        if !self.lx.p.auto_gt || self.pf.jalan.is_some() {
            return;
        }
        self.lapbm_permukaan();
        let daftar: Vec<(String, Option<Arc<PitFinal>>)> = self.b3_desain().into_iter().map(|(n, p)| (n, p.cloned())).collect();
        let nama: Vec<String> = daftar.iter().map(|d| d.0.clone()).collect();
        let l = &self.lapisan[i];
        let m = l.bm.as_ref().expect("bm");
        let a = self.b3_aturan(m);
        let hb = if self.lap_bm.hb > 0.0 { self.lap_bm.hb } else { 10.0 };
        let kunci = format!("{}|{}|{}|{hb}|{a:?}", self.lap_bm.kunci_pub(), l.nama, m.n);
        let mut baru = None;
        for (nm, p) in &daftar {
            let k = self.ag.baris.iter().position(|b| &b.nama == nm).unwrap_or_else(|| {
                self.ag.baris.push(Baris { nama: nm.clone(), kunci: String::new(), pit: None, hasil: None, lama: None });
                self.ag.baris.len() - 1
            });
            let b = &self.ag.baris[k];
            if baru.is_none() && (b.kunci != kunci || !sama(&b.pit, p.as_ref())) {
                baru = Some((nm.clone(), p.clone()));
            }
        }
        self.ag.baris.retain(|b| nama.contains(&b.nama));
        self.ag.baris.sort_by_key(|b| nama.iter().position(|n| *n == b.nama));
        let (Some((nm, pit)), Some(tp)) = (baru, self.lap_bm.topo.clone()) else { return };
        let (m, des, j) = (m.clone(), self.lap_bm.des.clone(), Jawab::default());
        self.ag.jalan = Some((nm, kunci, pit.clone(), j.clone()));
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let topo = Permukaan { raster: &tp.raster, tin: tp.tin.as_ref() };
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match (&pit, &des) {
                (Some(p), _) => lb::ringkas_pit(&m, topo, &p.surf, &a, hb),
                (None, Some(d)) => lb::ringkas_desain(&m, topo, Permukaan { raster: &d.raster, tin: d.tin.as_ref() }, &a, hb),
                _ => Err(String::new()),
            }));
            *j.lock().unwrap() = Some(r.unwrap_or_else(|_| Err("panic".into())));
            ctx.request_repaint();
        });
    }

    pub(super) fn ag_ada(&self) -> bool {
        self.lapisan.iter().any(|l| l.bm.is_some()) && (!self.lx.p.auto_gt || !self.ag.baris.is_empty())
    }

    /// `agDraw`: baris ringkasan di kartu kiri atas 3D
    pub(super) fn ag_kartu(&mut self, ui: &mut egui::Ui) {
        let mut buka = None;
        let mut ganti = false;
        if self.lx.p.auto_gt {
            for (i, b) in self.ag.baris.iter().enumerate() {
                let hitung = self.ag.jalan.as_ref().is_some_and(|j| j.0 == b.nama);
                let isi = match &b.hasil {
                    _ if hitung => t("menghitung…").to_string(),
                    None => t("menghitung…").to_string(),
                    Some(Err(e)) => t(e_statis(e)).to_string(),
                    Some(Ok(r)) => {
                        let luar = if r.luar > 0.5 { tr!(" (+{} BCM di luar BM)", singkat(r.luar)) } else { String::new() };
                        tr!("{} t ore @ {} g/t · waste {} BCM · SR {} BCM/t{} · {} oz", singkat(r.ore), angka(r.kadar, 2), singkat(r.waste), r.sr.map_or("–".into(), |v| angka(v, 2)), luar, singkat(r.oz))
                    }
                };
                let s = ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.add(egui::Label::new(tebal(b.nama.as_str()).color(pri())).sense(egui::Sense::click())).union(ui.add(egui::Label::new(isi).sense(egui::Sense::click())))
                });
                if s.inner.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t("Klik = rincian per bench")).clicked() {
                    buka = Some(i);
                }
                if let (false, Some((a, t0)), Some(Ok(r))) = (hitung, &b.lama, &b.hasil) {
                    let baru = t0.elapsed().as_secs() < 8;
                    if baru {
                        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
                    }
                    Frame::new().fill(if baru { sorot() } else { Color32::TRANSPARENT }).inner_margin(Margin::symmetric(4, 1)).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.small("→");
                            for (s, w) in selisih(a, r) {
                                ui.small(RichText::new(s).color(match w {
                                    Some(true) => OK,
                                    Some(false) => BURUK,
                                    None => redup(),
                                }));
                            }
                        })
                    })
                    .response
                    .on_hover_text(t("Perubahan terhadap hitungan sebelumnya"));
                }
            }
        }
        ui.horizontal_wrapped(|ui| {
            let on = self.lx.p.auto_gt;
            ui.small(RichText::new(if on { t("otomatis dari block model tiap desain berubah") } else { t("Grade × tonnage desain otomatis: mati") }).color(redup()));
            ganti = ui.add(egui::Button::new(RichText::new(if on { t("matikan") } else { t("nyalakan") }).small().color(pri())).frame(false)).clicked();
        });
        if ganti {
            self.lx.p.auto_gt = !self.lx.p.auto_gt;
            self.lx.simpan();
        }
        if let (Some(k), Some(i)) = (buka, self.lapisan.iter().position(|l| l.bm.is_some())) {
            (self.lap_bm.sumber, self.lap_bm.tanpa_desain, self.lap_bm.poli) = (k, false, None);
            self.hitung_lapbm(i);
        }
    }
}

/// pesan mesin yang ada di kamus
fn e_statis(e: &str) -> &'static str {
    if e.starts_with("Desain tidak memotong") { "Desain tidak memotong topografi aktif." } else { "gagal dihitung" }
}

#[cfg(test)]
mod uji {
    use super::*;
    /// urutan & isi selisih = `agDelta` (kunci `data/gt_desain`: ore +500 t (+50,0%) · waste −500 BCM · SR 2.00 → 1.00)
    #[test]
    fn selisih_seperti_html() {
        let r = |ore, kadar, waste, sr| RingkasDesain { ore, kadar, waste, sr, ..Default::default() };
        let s = |a, b| selisih(&a, &b).into_iter().map(|q| q.0).collect::<Vec<_>>().join(" · ");
        assert_eq!(s(r(1000.0, 1.2, 2000.0, Some(2.0)), r(1500.0, 1.204, 1500.0, Some(1.0))), "ore +500 t (+50,0%) · waste −500 BCM · SR 2,00 → 1,00");
        assert_eq!(s(r(0.0, 0.0, 1.0, None), r(2.5e6, 2.5, 12345.0, Some(0.5))), "ore +2,50 jt t · kadar 0,00 → 2,50 g/t · waste +12,3 rb BCM");
        let w: Vec<_> = selisih(&r(1000.0, 1.0, 10.0, Some(1.0)), &r(900.0, 1.0, 20.0, Some(2.0))).into_iter().map(|q| q.1).collect();
        assert_eq!(w, [Some(false), Some(false), Some(false)]);
    }
}
