//! Project Tree: node akar dengan urutan dan judul yang sama dengan HTML (web-src/ptree_bm.js), dan pelukis node bertingkat.
use crate::{App, tema};
use eframe::egui;

/// (id, judul)
pub const AKAR: [(&str, &str); 13] = [
    ("proj", "Proyek"),
    ("sp", "Data Spasial"),
    ("bm", "Block Model"),
    ("ref", "Data Referensi (DTM, titik, string)"),
    ("wf", "Import Wireframe Geologi"),
    ("fl", "Flitch Aktif"),
    ("dig", "Dig Block"),
    ("rep", "Laporan Grade × Tonnage"),
    ("out", "Layout & Ekspor Dig Plan"),
    ("am", "As-Mined"),
    ("reg", "Register & Laporan As-Mined"),
    ("sv", "Solid Vein Aktual (trial)"),
    ("set", "Pengaturan tampilan"),
];

/// Tahap migrasi yang mengisi node ini (sama dengan data/inventaris/tahap.tsv).
pub fn tahap(id: &str) -> &'static str {
    match id {
        "proj" => "1",
        "bm" | "set" => "2",
        "sp" | "ref" | "wf" => "3",
        "fl" | "dig" => "4",
        "rep" | "out" => "5",
        "am" | "reg" => "6",
        "sv" => "8",
        _ => "?",
    }
}

pub type Aksi = Box<dyn FnOnce(&mut App)>;
pub fn aksi(f: impl FnOnce(&mut App) + 'static) -> Aksi {
    Box::new(f)
}
pub enum Menu {
    Judul(&'static str),
    Garis,
    /// teks, sedang aktif (pilihan) atau bukan pilihan, tindakan
    Butir(String, Option<bool>, Aksi),
}
pub fn butir(t: impl Into<String>, f: impl FnOnce(&mut App) + 'static) -> Menu {
    Menu::Butir(t.into(), None, aksi(f))
}
#[derive(Default)]
pub struct Simpul {
    pub id: String,
    pub teks: String,
    /// keterangan pendek di kanan
    pub ket: String,
    pub redup: bool,
    pub centang: Option<(bool, Aksi)>,
    pub menu: Vec<Menu>,
    /// baris tindakan ("+ Import topografi…"): diklik langsung menjalankannya
    pub klik: Option<Aksi>,
    pub anak: Vec<Simpul>,
}
impl Simpul {
    pub fn baru(id: impl Into<String>, teks: impl Into<String>) -> Simpul {
        Simpul { id: id.into(), teks: teks.into(), ..Default::default() }
    }
    pub fn tindakan(id: &str, teks: &str, f: impl FnOnce(&mut App) + 'static) -> Simpul {
        Simpul { klik: Some(aksi(f)), ..Simpul::baru(id, teks) }
    }
    pub fn ket(mut self, k: impl Into<String>) -> Simpul {
        self.ket = k.into();
        self
    }
    pub fn redup(mut self, r: bool) -> Simpul {
        self.redup = r;
        self
    }
    /// Kotak centang; `f` menerima keadaan barunya.
    pub fn centang(mut self, on: bool, f: impl FnOnce(&mut App, bool) + 'static) -> Simpul {
        self.centang = Some((on, aksi(move |a| f(a, !on))));
        self
    }
    pub fn menu(mut self, m: Vec<Menu>) -> Simpul {
        self.menu = m;
        self
    }
    pub fn anak(mut self, a: Vec<Simpul>) -> Simpul {
        self.anak = a;
        self
    }
    pub fn cari(&self, id: &str) -> Option<&Simpul> {
        if self.id == id { Some(self) } else { self.anak.iter().find_map(|a| a.cari(id)) }
    }
}

fn isi_menu(ui: &mut egui::Ui, m: Vec<Menu>, lalu: &mut Option<Aksi>) {
    for b in m {
        match b {
            Menu::Judul(t) => drop(ui.colored_label(tema::redup(), t)),
            Menu::Garis => drop(ui.separator()),
            Menu::Butir(t, on, f) => {
                if ui.add(egui::Button::selectable(on == Some(true), t)).clicked() {
                    *lalu = Some(f);
                    ui.close();
                }
            }
        }
    }
}
/// Kunci keadaan buka / tutup cabang `id`
pub fn kunci_cabang(id: &str) -> egui::Id {
    egui::Id::unique("pohon").with(id)
}
/// Satu node beserta anaknya. `lalu` = tindakan yang dijalankan sesudah pohon selesai dilukis.
fn lukis(ui: &mut egui::Ui, s: Simpul, dalam: usize, pilih: &mut String, lalu: &mut Option<Aksi>) {
    let kunci = kunci_cabang(&s.id);
    let mut buka = ui.data_mut(|d| *d.get_persisted_mut_or(kunci, true));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(dalam as f32 * 14.0);
        if s.anak.is_empty() {
            ui.add_space(17.0);
        } else if ui.add(egui::Button::new(if buka { "▾" } else { "▸" }).frame(false).min_size(egui::vec2(14.0, 14.0))).on_hover_text(if buka { "Tutup cabang" } else { "Buka cabang" }).clicked() {
            buka = !buka;
            ui.data_mut(|d| d.insert_persisted(kunci, buka));
        }
        if let Some((mut on, f)) = s.centang
            && ui.checkbox(&mut on, "").on_hover_text("Tampilkan").changed()
        {
            *lalu = Some(f);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut m = Some(s.menu);
            if !m.as_ref().unwrap().is_empty() {
                ui.menu_button("…", |ui| isi_menu(ui, m.take().unwrap_or_default(), lalu)).response.on_hover_text("Menu");
            }
            if !s.ket.is_empty() {
                ui.label(egui::RichText::new(&s.ket).small().color(tema::redup()));
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let t = egui::RichText::new(&s.teks);
                let t = if s.redup || s.klik.is_some() { t.color(tema::redup()) } else { t };
                let r = ui.add(egui::Button::selectable(*pilih == s.id, t).truncate());
                if r.clicked() {
                    match s.klik {
                        Some(f) => *lalu = Some(f),
                        None => *pilih = s.id,
                    }
                }
                if let Some(m) = m.filter(|m| !m.is_empty()) {
                    r.context_menu(|ui| isi_menu(ui, m, lalu));
                }
            });
        });
    });
    if buka {
        s.anak.into_iter().for_each(|a| lukis(ui, a, dalam + 1, pilih, lalu));
    }
}

impl App {
    /// Isi pohon menurut keadaan project sekarang.
    pub fn simpul(&self) -> Vec<Simpul> {
        AKAR.iter()
            .map(|&(id, t)| {
                let s = Simpul::baru(id, t);
                match id {
                    "sp" => self.simpul_spasial(s),
                    "bm" => self.simpul_blok(s),
                    "ref" => self.simpul_rujukan(s),
                    "wf" => self.simpul_wireframe(s),
                    "fl" => self.simpul_flitch(s),
                    "dig" => self.simpul_dig(s),
                    "am" => self.simpul_am(s),
                    "reg" => self.simpul_reg(s),
                    "rep" => self.simpul_laporan(s),
                    "out" => self.simpul_lembar(s),
                    "sv" => self.simpul_vein(s),
                    "set" => s.anak(vec![Simpul::baru("set.o", "Overlay"), Simpul::baru("set.v", "Tampilan & performa")]),
                    _ => s,
                }
            })
            .collect()
    }
    pub fn ui_pohon(&mut self, ui: &mut egui::Ui) {
        let mut lalu = None;
        let mut pilih = std::mem::take(&mut self.pilih);
        self.simpul().into_iter().for_each(|s| lukis(ui, s, 0, &mut pilih, &mut lalu));
        self.pilih = pilih;
        if let Some(f) = lalu {
            f(self);
        }
    }
}
