//! Blok tambang: warna menurut unsur / SR / ton ore dan filter unsur (a84 + a40 `mbColor`). Nilai unsur per blok = rata-rata tertimbang
//! tonase (`BlokCadangan::xa`); kelas unsur & kelas filter sama dengan Block model 3D (`bm3d_ui`).
use super::*;
use crate::bm3d_ui::{baris_saring, nama_bawah, pilih_unsur, rentang, warna32};
use ps_core::bm3d::{self as b3, KelasUnsur, Saring};
use ps_core::cadangan::BlokCadangan;

/// warna blok tambang dari cadangan (menggantikan `ModeWarna`)
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum WarnaBlok {
    #[default]
    Tidak,
    /// unsur · per kelas (`ukls`)
    Kelas,
    /// unsur · gradasi (`ugrad`)
    Gradasi,
    /// SR · per selang
    Sr,
    /// ton ore · 4 selang
    Ore,
    /// kelas dominan (ton)
    Dominan,
}
const NAMA: [(WarnaBlok, &str); 5] =
    [(WarnaBlok::Kelas, "Unsur · per kelas"), (WarnaBlok::Gradasi, "Unsur · gradasi"), (WarnaBlok::Sr, "SR · per selang"), (WarnaBlok::Ore, "Ton ore · 4 selang"), (WarnaBlok::Dominan, "Kelas dominan (ton)")];
/// `MBSR` (BCM/t) dan `MBQ` (viridis)
const SR: [(f64, u32); 5] = [(0.5, 0x2f9e44), (1.0, 0x94d82d), (2.0, 0xfcc419), (4.0, 0xf76707), (f64::INFINITY, 0xc92a2a)];
const Q: [u32; 4] = [0x440154, 0x3b528b, 0x21918c, 0x5ec962];
const TANPA_ORE: u32 = 0x5c4033;

#[derive(Default)]
pub struct UnsurUi {
    pub warna: WarnaBlok,
    pub ue: String,
    pub saring: Vec<Saring>,
}

/// rentang warna semua blok: ton ore terbesar, nilai unsur terendah & tertinggi
fn skala(l: &[BlokCadangan], ue: &str) -> (f64, [f64; 2]) {
    let v = l.iter().filter_map(|o| o.xa.get(ue)).filter(|v| v.is_finite()).fold([f64::INFINITY, f64::NEG_INFINITY], |r, &v| [r[0].min(v), r[1].max(v)]);
    let om = l.iter().filter(|o| o.ore > 0.0).map(|o| o.ore).fold(0.0, f64::max);
    (if om > 0.0 { om } else { 1.0 }, if v[1] >= v[0] { v } else { [0.0, 1.0] })
}

fn warna_blok(m: WarnaBlok, o: &BlokCadangan, ue: &str, kls: &KelasUnsur, (om, u): (f64, [f64; 2])) -> [f32; 3] {
    let nilai = o.xa.get(ue).copied().unwrap_or(f64::NAN);
    let c = match m {
        WarnaBlok::Kelas => kls.get(ue).and_then(|r| r.get(usize::try_from(b3::kelas_dari(r, nilai)).ok()?)).map(|k| k.c),
        WarnaBlok::Gradasi if nilai.is_finite() => {
            let d = u[1] - u[0];
            return b3::Skema::Viridis.warna((nilai - u[0]) / if d == 0.0 { 1.0 } else { d });
        }
        WarnaBlok::Sr if o.ore > 0.0 => SR.iter().find(|q| o.sr < q.0).map(|q| q.1),
        WarnaBlok::Sr => Some(TANPA_ORE),
        WarnaBlok::Ore if o.ore > 0.0 => Some(Q[((o.ore / om * 4.0) as usize).min(3)]),
        WarnaBlok::Dominan => usize::try_from(o.dom).ok().map(b3::warna_utama),
        _ => None,
    };
    ps_core::hex(c.unwrap_or(b3::WASTE))
}

impl App {
    /// nama unsur yang punya nilai per blok
    fn un_nama(&self) -> Vec<String> {
        self.lap_bm.blok.iter().find(|o| !o.xa.is_empty()).map_or(Vec::new(), |o| o.xa.keys().cloned().collect())
    }

    /// kait uji: PITSTUDIO_UNSUR="kelas|gradasi|sr|ore|dominan[;unsur[;min..]]" setelah blok tambang dihitung
    pub(super) fn un_kait(&mut self) {
        let Ok(v) = std::env::var("PITSTUDIO_UNSUR") else { return };
        let q: Vec<&str> = v.split(';').collect();
        self.un.warna = match q[0] {
            "kelas" => WarnaBlok::Kelas,
            "gradasi" => WarnaBlok::Gradasi,
            "sr" => WarnaBlok::Sr,
            "ore" => WarnaBlok::Ore,
            _ => WarnaBlok::Dominan,
        };
        self.un.ue = q.get(1).unwrap_or(&"").to_string();
        if let Some(lo) = q.get(2).and_then(|x| x.parse().ok()) {
            self.un.saring = vec![Saring { a: self.un.ue.clone(), lo: Some(lo), ..Default::default() }];
        }
        self.pilih = Pilih::BlockModel;
        self.kotor = true;
    }

    pub(super) fn un_kelas(&mut self) {
        let perlu: Vec<String> = std::iter::once(self.un.ue.clone()).chain(self.un.saring.iter().map(|f| f.a.clone())).filter(|a| !a.is_empty()).collect();
        self.b3_siapkan_kelas(&perlu);
    }

    /// warna & blok tersembunyi untuk mesh: (warna per blok proyek, blok yang tidak lolos filter)
    pub(super) fn un_mesh(&self) -> (Option<Vec<[f32; 3]>>, std::collections::HashSet<usize>) {
        let (l, u) = (&self.lap_bm.blok, &self.un);
        if l.is_empty() || (u.warna == WarnaBlok::Tidak && u.saring.is_empty()) {
            return Default::default();
        }
        let kls = self.b3.kelas_unsur();
        let m: std::collections::HashMap<(i32, i32, i32), &BlokCadangan> = l.iter().map(|o| ((o.k, o.s, o.b), o)).collect();
        let cari = |b: &ps_core::Blok| m.get(&(b.k, b.s, b.b)).copied();
        let sk = skala(l, &u.ue);
        let warna = (u.warna != WarnaBlok::Tidak).then(|| self.proyek.blok.iter().map(|b| cari(b).map_or(ps_core::hex(b3::WASTE), |o| warna_blok(u.warna, o, &u.ue, kls, sk))).collect());
        let lolos = |b: &ps_core::Blok| cari(b).is_none_or(|o| b3::lolos(&u.saring, kls, |a| o.xa.get(a).copied().unwrap_or(f64::NAN)));
        (warna, self.proyek.blok.iter().enumerate().filter(|(_, b)| !lolos(b)).map(|(i, _)| i).collect())
    }

    /// pilihan warna & filter unsur di Properti Block model 3D (blok tambang)
    pub(super) fn un_properti(&mut self, ui: &mut egui::Ui) {
        let nm = self.un_nama();
        if self.lap_bm.blok.is_empty() {
            return;
        }
        if !nm.contains(&self.un.ue) {
            let u = self.un_utama();
            self.un.ue = if nm.contains(&u) { u } else { nm.first().cloned().unwrap_or_default() };
        }
        // kelas otomatis unsur tersedia tanpa membuka jendela Block model 3D
        self.un_kelas();
        let lama = (self.un.warna, self.un.ue.clone(), self.un.saring.clone());
        for (m, s) in NAMA {
            if matches!(m, WarnaBlok::Kelas | WarnaBlok::Gradasi) && nm.is_empty() {
                continue;
            }
            if ui.radio(self.un.warna == m, t(s)).clicked() {
                self.un.warna = m;
            }
        }
        let utama = self.un_utama();
        if matches!(self.un.warna, WarnaBlok::Kelas | WarnaBlok::Gradasi) {
            ui.horizontal(|ui| {
                ui.label(t("Unsur"));
                pilih_unsur(ui, "unue", &mut self.un.ue, &nm);
                if self.un.warna == WarnaBlok::Kelas && ui.small_button(t("atur kelas")).clicked() {
                    self.b3.edit = Some(self.un.ue.clone());
                }
            });
        }
        if !nm.is_empty() {
            egui::CollapsingHeader::new(t("Filter unsur")).default_open(!self.un.saring.is_empty()).show(ui, |ui| {
                if let Some(a) = baris_saring(ui, &mut self.un.saring, &nm, self.b3.kelas_unsur(), &utama) {
                    self.b3.edit = Some(a);
                }
            });
        }
        let kini = (self.un.warna, self.un.ue.clone(), self.un.saring.clone());
        if lama != kini {
            self.kotor = true;
        }
    }

    /// legenda; true bila menggantikan legenda `ModeWarna`
    pub(super) fn un_legenda(&self, ui: &mut egui::Ui) -> bool {
        let (l, u) = (&self.lap_bm.blok, &self.un);
        if l.is_empty() {
            return false;
        }
        let kls = self.b3.kelas_unsur();
        if !u.saring.is_empty() {
            let n = l.iter().filter(|o| b3::lolos(&u.saring, kls, |a| o.xa.get(a).copied().unwrap_or(f64::NAN))).count();
            ui.small(RichText::new(tr!("Filter unsur aktif: {} dari {} blok tambang tampil.", n, l.len())).color(Color32::from_rgb(0xb3, 0x5c, 0x00)));
        }
        let kotak = |ui: &mut egui::Ui, c: u32, s: String| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 11.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 1.0, warna32(c));
                ui.label(RichText::new(s).small());
            });
        };
        let (om, v) = skala(l, &u.ue);
        match u.warna {
            WarnaBlok::Tidak => return false,
            WarnaBlok::Kelas => {
                ui.small(tebal(u.ue.as_str()));
                for k in kls.get(&u.ue).into_iter().flatten() {
                    kotak(ui, k.c, format!("{} {}", k.m, rentang(k)));
                }
                kotak(ui, b3::WASTE, nama_bawah(&u.ue, &self.un_utama()).into());
            }
            WarnaBlok::Gradasi => {
                ui.small(tebal(u.ue.as_str()));
                crate::bm3d_ui::pita(ui, b3::Skema::Viridis, 160.0);
                ui.small(format!("{} – {}", angka(v[0], 2), angka(v[1], 2)));
            }
            WarnaBlok::Sr => {
                let mut a = 0.0;
                for (i, (b, c)) in SR.iter().enumerate() {
                    kotak(ui, *c, if i == 0 { format!("SR < {b}") } else if b.is_finite() { format!("{a}–{b}") } else { format!("{a}+") });
                    a = *b;
                }
                kotak(ui, TANPA_ORE, t("tanpa ore").into());
            }
            WarnaBlok::Ore => {
                for (i, c) in Q.iter().enumerate() {
                    let f = |k: usize| angka(om * k as f64 / 4e3, 1);
                    kotak(ui, *c, format!("{}–{} kt ore", f(i), f(i + 1)));
                }
                kotak(ui, b3::WASTE, t("tanpa ore").into());
            }
            WarnaBlok::Dominan => {
                for (i, k) in self.lap_bm.kelas.iter().enumerate() {
                    kotak(ui, b3::warna_utama(i), k.nama.clone());
                }
                kotak(ui, b3::WASTE, "waste".into());
            }
        }
        if matches!(u.warna, WarnaBlok::Kelas | WarnaBlok::Gradasi) {
            ui.small(RichText::new(t("rata-rata tertimbang tonase blok")).color(redup()));
        }
        true
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    fn blok(g: f64, ore: f64, sr: f64) -> BlokCadangan {
        let mut b = BlokCadangan::default();
        (b.ore, b.sr, b.dom) = (ore, sr, if ore > 0.0 { 1 } else { -1 });
        b.xa.insert("ag".to_string(), g);
        b
    }
    #[test]
    fn warna_menurut_unsur() {
        let l = [blok(1.0, 0.0, f64::INFINITY), blok(5.0, 100.0, 1.0), blok(f64::NAN, 400.0, 9.0)];
        let k = |lo, hi, c| b3::Kelas { m: "K".into(), lo, hi, c };
        let kls: KelasUnsur = [("ag".to_string(), vec![k(2.0, Some(6.0), 0x112233), k(6.0, None, 0x445566)])].into_iter().collect();
        let sk = skala(&l, "ag");
        assert_eq!(sk, (400.0, [1.0, 5.0]));
        let w = |m, i: usize| warna_blok(m, &l[i], "ag", &kls, sk);
        let h = ps_core::hex;
        assert_eq!([0, 1, 2].map(|i| w(WarnaBlok::Kelas, i)), [h(b3::WASTE), h(0x112233), h(b3::WASTE)]);
        assert_eq!([0, 1, 2].map(|i| w(WarnaBlok::Sr, i)), [h(TANPA_ORE), h(0xfcc419), h(0xc92a2a)]);
        assert_eq!([0, 1, 2].map(|i| w(WarnaBlok::Ore, i)), [h(b3::WASTE), h(Q[1]), h(Q[3])]);
        assert_eq!(w(WarnaBlok::Dominan, 1), h(b3::warna_utama(1)));
        assert_eq!((w(WarnaBlok::Gradasi, 0), w(WarnaBlok::Gradasi, 2)), (b3::Skema::Viridis.warna(0.0), h(b3::WASTE)));
    }
}
