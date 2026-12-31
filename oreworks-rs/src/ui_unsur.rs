//! Unsur aktif (pemilih di toolbar & jendela Analisis; HTML `UESet` / `UOpts`).
use crate::{App, Kunci};
use eframe::egui;
use std::collections::HashMap;
use std::sync::Arc;

pub type PetaUnsur = Arc<HashMap<String, Vec<f64>>>;

/// nama unsur aktif untuk label teks di fungsi gambar (diset oleh `ue_set`)
static NAMA: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());

/// nama dan satuan kadar utama dataset aktif bila bukan emas (`UTM`; diset tiap frame oleh `ue_segarkan_utama`)
static UTAMA: std::sync::RwLock<Option<(String, String)>> = std::sync::RwLock::new(None);

/// unsur aktif = kadar utama (`UEL()==='Au'`)
fn bawaan() -> bool {
    NAMA.read().map(|s| s.is_empty() || *s == "Au").unwrap_or(true)
}
/// `UTM`: nama dan satuan kadar utama; Au (g/t) bila kolomnya emas
pub fn utama() -> (String, String) {
    UTAMA.read().ok().and_then(|u| u.clone()).unwrap_or_else(|| ("Au".into(), "g/t".into()))
}
/// kadar utama dengan satuannya, mis. "Au (g/t)" / "Ni (%)"
pub fn utama_satuan() -> String {
    let (n, s) = utama();
    n + " (" + &s + ")"
}
/// satuan unsur aktif dengan awalan (mis. " g/t"); kosong bila unsur aktif bukan kadar utama
pub fn satuan(awalan: &str) -> String {
    if bawaan() { awalan.to_string() + &utama().1 } else { String::new() }
}
/// `UNS`
pub fn uns() -> String {
    if bawaan() { utama().0 } else { NAMA.read().map(|s| s.clone()).unwrap_or_default() }
}
/// `UNS` + satuan bila kadar utama (mis. "Au med (g/t)" / "Cu med")
pub fn gt(teks: &str) -> String {
    if bawaan() { format!("{teks} (g/t)").replacen("(g/t)", &("(".to_string() + &utama().1 + ")"), 1) } else { teks.to_string() }
}
/// `UGTU`
pub fn gtu() -> String {
    format!("{}·m", if bawaan() { utama().1 } else { uns() })
}

#[derive(Default)]
pub struct StateUnsur {
    /// "Au" = kadar bawaan
    pub el: String,
    /// kelas peta level tersimpan per unsur (`UE.cls`)
    pub cls: HashMap<String, String>,
    cache: Option<(u64, Option<PetaUnsur>)>,
    /// peta nilai unsur filter kadar (panel Filter) bila bukan Au: (tanda, unsur, peta)
    fk: Option<(u64, String, Option<PetaUnsur>)>,
}

impl StateUnsur {
    pub fn baru() -> Self {
        StateUnsur { el: "Au".into(), ..Default::default() }
    }
}

impl App {
    pub(crate) fn ue_el(&self) -> &str {
        if self.ue.el.is_empty() { "Au" } else { &self.ue.el }
    }
    /// `UNM`
    pub(crate) fn ue_nama_satuan(&self) -> String {
        if self.ue_el() == "Au" { gt(&utama().0) } else { self.ue_el().to_string() }
    }
    /// kadar utama dataset aktif pertama yang kolomnya bukan emas → nama & satuan di semua label
    pub(crate) fn ue_segarkan_utama(&self) {
        let u = self.proj.as_ref().and_then(|p| p.dataset.iter().enumerate().find_map(|(i, d)| d.utama.clone().filter(|_| self.on_(Kunci::Dataset(i)))));
        if UTAMA.read().map(|l| *l != u).unwrap_or(false) {
            if let Ok(mut l) = UTAMA.write() {
                *l = u;
            }
        }
    }
    /// `UCL` (lo, hi, cut)
    pub(crate) fn ue_skala(&self) -> (f64, f64, f64) {
        let el = self.ue_el();
        oreworks::unsur::skala(el, &oreworks::peta_level::kelas(&self.an.pt.cls))
    }

    pub(crate) fn ue_sig(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.ue_el().hash(&mut h);
        if let Some(p) = &self.proj {
            (Arc::as_ptr(p) as usize).hash(&mut h);
            for (i, d) in p.dataset.iter().enumerate() {
                (self.on_(Kunci::Dataset(i)), d.versi, d.lubang.len(), Arc::as_ptr(&d.ael) as usize).hash(&mut h);
            }
        }
        h.finish()
    }

    /// nilai unsur aktif per segmen per Hole_ID (`UEV`); `None` bila Au
    pub(crate) fn ue_peta(&mut self) -> Option<PetaUnsur> {
        if self.ue_el() == "Au" {
            return None;
        }
        let s = self.ue_sig();
        if let Some((k, m)) = &self.ue.cache {
            if *k == s {
                return m.clone();
            }
        }
        let p = self.proj.clone()?;
        let on = |i: usize| self.on_(Kunci::Dataset(i));
        let m = oreworks::unsur::peta(&p, &on, self.ue_el()).map(Arc::new);
        self.ue.cache = Some((s, m.clone()));
        m
    }

    /// nilai per segmen untuk unsur filter kadar (`gfVal`), dihitung bila unsur ≠ Au
    pub(crate) fn fk_siapkan(&mut self) {
        let Some(el) = self.fl.el_kadar().map(str::to_string) else { return };
        let s = self.ue_sig();
        if self.ue.fk.as_ref().is_some_and(|c| c.0 == s && c.1 == el) {
            return;
        }
        let m = self.proj.clone().and_then(|p| oreworks::unsur::peta(&p, &|i| self.on_(Kunci::Dataset(i)), &el)).map(Arc::new);
        self.ue.fk = Some((s, el, m));
    }
    pub(crate) fn fk_tersimpan(&self) -> Option<PetaUnsur> {
        let el = self.fl.el_kadar()?;
        self.ue.fk.as_ref().filter(|c| c.1 == el).and_then(|c| c.2.clone())
    }

    /// peta unsur yang sudah dihitung (untuk renderer)
    pub(crate) fn ue_tersimpan(&self) -> Option<(String, PetaUnsur, f64, f64)> {
        if self.ue_el() == "Au" {
            return None;
        }
        let m = self.ue.cache.as_ref()?.1.clone()?;
        let (lo, hi, _) = self.ue_skala();
        Some((self.ue_el().to_string(), m, lo, hi))
    }

    /// `UOpts`: daftar pilihan (Au + kolom assay dataset aktif)
    pub(crate) fn ue_pilihan(&self) -> Vec<String> {
        let mut o = vec!["Au".to_string()];
        if let Some(p) = &self.proj {
            o.extend(oreworks::unsur::pilihan(p, &|i| self.on_(Kunci::Dataset(i))));
        }
        o
    }

    /// `UESet`
    pub(crate) fn ue_set(&mut self, el: String) {
        if el == self.ue_el() {
            return;
        }
        let lama = self.ue_el().to_string();
        self.ue.cls.insert(lama, self.an.pt.cls.clone());
        self.ue.el = el.clone();
        if let Ok(mut n) = NAMA.write() {
            *n = el.clone();
        }
        self.an.pt.cls = match self.ue.cls.get(&el) {
            Some(c) => c.clone(),
            None => match &self.proj {
                Some(p) => oreworks::unsur::kelas_bawaan(p, &|i| self.on_(Kunci::Dataset(i)), &el),
                None => "0.4; 0.5; 1; 3".into(),
            },
        };
        // warna lubang, penampang, analisis & peta level dihitung ulang
        self.ue.cache = None;
        self.an.paksa = true;
        self.an.pt.c = None;
        self.pn.cache = None;
    }

    /// pemilih unsur (combo)
    pub(crate) fn ue_combo(&mut self, ui: &mut egui::Ui, id: &str) {
        let mut l = self.ue_pilihan();
        let cur = self.ue_el().to_string();
        if !l.contains(&cur) {
            self.ue_set("Au".into());
            l = self.ue_pilihan();
        }
        let mut pilih = None;
        let bawaan_teks = "Au (kadar bawaan)".replacen("Au", &utama().0, 1);
        egui::ComboBox::from_id_salt(id)
            .selected_text(if cur == "Au" { bawaan_teks.clone() } else { cur.clone() })
            .show_ui(ui, |ui| {
                for e in &l {
                    if ui.selectable_label(*e == cur, if e == "Au" { &bawaan_teks } else { e }).clicked() {
                        pilih = Some(e.clone());
                    }
                }
            })
            .response
            .on_hover_text("Unsur aktif untuk warna lubang, penampang, peta level, long section, profil & envelope");
        if let Some(e) = pilih {
            self.ue_set(e);
        }
    }

    /// skala warna unsur aktif di toolbar: batas bawah, pita, batas atas
    pub(crate) fn ue_pita(&mut self, ui: &mut egui::Ui) {
        let (lo, hi, _) = self.ue_skala();
        let huruf = egui::FontId::proportional(11.0);
        let teks = |t: String| ui.painter().layout_no_wrap(t, huruf.clone(), crate::tema::redup());
        let (a, b) = (teks(format!("≤{}", oreworks::unsur::fmt(lo))), teks(format!("≥{}", oreworks::unsur::fmt(hi))));
        let (r, resp) = ui.allocate_exact_size(egui::vec2(a.size().x + b.size().x + 96.0, 24.0), egui::Sense::hover());
        let (xa, xb) = (r.left() + 6.0, r.right() - 4.0 - b.size().x);
        let pita = egui::Rect::from_min_max(egui::pos2(xa + a.size().x + 5.0, r.center().y - 4.0), egui::pos2(xb - 5.0, r.center().y + 4.0));
        crate::ui_viewport::pita_kadar(ui.painter(), pita, lo, hi);
        ui.painter().galley(egui::pos2(xa, r.center().y - a.size().y / 2.0), a, crate::tema::redup());
        ui.painter().galley(egui::pos2(xb, r.center().y - b.size().y / 2.0), b, crate::tema::redup());
        resp.on_hover_text(self.ue_nama_satuan());
    }
}

/// nilai per segmen lubang untuk unsur aktif (Au bila peta kosong)
pub fn nilai(m: &Option<PetaUnsur>, h: &oreworks::model::Lubang) -> Vec<f64> {
    match m {
        None => h.au.clone(),
        Some(m) => m.get(&h.id).cloned().unwrap_or_else(|| vec![f64::NAN; h.au.len()]),
    }
}
