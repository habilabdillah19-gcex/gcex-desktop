//! Unsur aktif (pemilih di toolbar & jendela Analisis; HTML `UESet` / `UOpts`).
use crate::{App, Kunci};
use eframe::egui;
use std::collections::HashMap;
use std::sync::Arc;

pub type PetaUnsur = Arc<HashMap<String, Vec<f64>>>;

/// nama unsur aktif untuk label teks di fungsi gambar (diset oleh `ue_set`)
static NAMA: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());

/// `UNS`
pub fn uns() -> String {
    let n = NAMA.read().map(|s| s.clone()).unwrap_or_default();
    if n.is_empty() { "Au".into() } else { n }
}
/// `UNS` + satuan g/t bila Au (mis. "Au med (g/t)" / "Cu med")
pub fn gt(teks: &str) -> String {
    if uns() == "Au" { format!("{teks} (g/t)") } else { teks.to_string() }
}
/// `UGTU`
pub fn gtu() -> String {
    if uns() == "Au" { "g/t·m".into() } else { format!("{}·m", uns()) }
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
        if self.ue_el() == "Au" { "Au (g/t)".into() } else { self.ue_el().to_string() }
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
        egui::ComboBox::from_id_salt(id)
            .selected_text(if cur == "Au" { "Au (kadar bawaan)".to_string() } else { cur.clone() })
            .show_ui(ui, |ui| {
                for e in &l {
                    if ui.selectable_label(*e == cur, if e == "Au" { "Au (kadar bawaan)" } else { e }).clicked() {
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
}

/// nilai per segmen lubang untuk unsur aktif (Au bila peta kosong)
pub fn nilai(m: &Option<PetaUnsur>, h: &oreworks::model::Lubang) -> Vec<f64> {
    match m {
        None => h.au.clone(),
        Some(m) => m.get(&h.id).cloned().unwrap_or_else(|| vec![f64::NAN; h.au.len()]),
    }
}
