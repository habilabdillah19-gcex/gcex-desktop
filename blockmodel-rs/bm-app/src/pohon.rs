//! Project Tree: node akar dengan urutan dan judul yang sama dengan HTML (web-src/ptree_bm.js), dan pelukis node bertingkat.
use crate::bahasa::tr;
use crate::rapi::{Status, ganti_nama, saring};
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
#[cfg(test)]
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
    /// titik status langkah
    pub status: Option<Status>,
    /// cocok dengan pencarian
    pub kena: bool,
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
            Menu::Judul(t) => drop(ui.colored_label(tema::redup(), tr(t))),
            Menu::Garis => drop(ui.separator()),
            Menu::Butir(t, on, f) => {
                if ui.add(egui::Button::selectable(on == Some(true), tr(t))).clicked() {
                    *lalu = Some(f);
                    ui.close();
                }
            }
        }
    }
}
struct Pena<'a> {
    pilih: &'a mut String,
    /// tindakan yang dijalankan sesudah pohon selesai dilukis
    lalu: &'a mut Option<Aksi>,
    tutup: &'a mut std::collections::BTreeSet<String>,
    ubah: bool,
    /// pencarian: semua cabang terbuka
    paksa: bool,
    ke_node: bool,
    buka_menu: bool,
    letak: Vec<(String, egui::Rect)>,
}
/// Satu node beserta anaknya.
fn lukis(ui: &mut egui::Ui, mut s: Simpul, dalam: usize, p: &mut Pena) {
    let buka = p.paksa || !p.tutup.contains(&s.id);
    let r = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(dalam as f32 * 14.0);
        if s.anak.is_empty() {
            ui.add_space(17.0);
        } else if ui.add(egui::Button::new(if buka { "▾" } else { "▸" }).frame(false).min_size(egui::vec2(14.0, 14.0))).on_hover_text(tr(if buka { "Tutup cabang" } else { "Buka cabang" })).clicked() {
            if buka { p.tutup.insert(s.id.clone()) } else { p.tutup.remove(&s.id) };
            p.ubah = true;
        }
        if let Some(st) = s.status {
            let (r, q) = ui.allocate_exact_size(egui::vec2(9.0, 14.0), egui::Sense::hover());
            if st == Status::Opsional { ui.painter().circle_stroke(r.center(), 3.0, egui::Stroke::new(1.0, st.warna())) } else { ui.painter().circle_filled(r.center(), 3.5, st.warna()) };
            q.on_hover_text(st.nama());
        }
        if let Some((mut on, f)) = s.centang.take()
            && ui.checkbox(&mut on, "").on_hover_text(tr("Tampilkan")).changed()
        {
            *p.lalu = Some(f);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let ini = *p.pilih == s.id;
            let mut m = Some(std::mem::take(&mut s.menu));
            if !m.as_ref().unwrap().is_empty() {
                let r = ui.menu_button("…", |ui| isi_menu(ui, m.take().unwrap_or_default(), p.lalu)).response;
                if ini && std::mem::take(&mut p.buka_menu) {
                    egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&r));
                }
                r.on_hover_text(tr("Menu (Shift+F10)"));
            }
            if !s.ket.is_empty() {
                ui.label(egui::RichText::new(tr(&s.ket)).small().color(tema::redup()));
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let t = if s.kena { tema::tebal(&s.teks).color(tema::pri()) } else { egui::RichText::new(tr(&s.teks)) };
                let t = if s.redup || s.klik.is_some() { t.color(tema::redup()) } else { t };
                let r = ui.add(egui::Button::selectable(ini, t).truncate());
                if ini && std::mem::take(&mut p.ke_node) {
                    r.scroll_to_me(None);
                }
                if r.double_clicked()
                    && let Some(f) = m.as_mut().and_then(ganti_nama)
                {
                    *p.lalu = Some(f);
                } else if r.clicked() {
                    match s.klik.take() {
                        Some(f) => *p.lalu = Some(f),
                        None => *p.pilih = s.id.clone(),
                    }
                }
                if let Some(m) = m.filter(|m| !m.is_empty()) {
                    r.context_menu(|ui| isi_menu(ui, m, p.lalu));
                }
            });
        });
    });
    p.letak.push((s.id.clone(), r.response.rect));
    if buka {
        s.anak.into_iter().for_each(|a| lukis(ui, a, dalam + 1, p));
    }
}

impl App {
    /// Isi pohon menurut keadaan project sekarang.
    pub fn simpul(&self) -> Vec<Simpul> {
        let st = self.status_langkah();
        AKAR.iter()
            .map(|&(id, t)| {
                let mut s = Simpul::baru(id, t);
                s.status = st.iter().find(|x| x.0 == id).map(|x| x.1);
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
        let q = self.rapi.cari.trim().to_lowercase();
        let mut l = self.simpul();
        if !q.is_empty() {
            l = saring(l, &q);
        }
        let mut lalu = self.papan_tik_pohon(&ui.ctx().clone(), &mut l);
        if l.is_empty() {
            ui.colored_label(tema::redup(), tr("Tidak ada yang cocok."));
        }
        let mut pilih = std::mem::take(&mut self.pilih);
        let mut tutup = std::mem::take(&mut self.rapi.tutup);
        let mut p = Pena { pilih: &mut pilih, lalu: &mut lalu, tutup: &mut tutup, ubah: false, paksa: !q.is_empty(), ke_node: std::mem::take(&mut self.rapi.ke_node), buka_menu: std::mem::take(&mut self.rapi.buka_menu), letak: vec![] };
        l.into_iter().for_each(|s| lukis(ui, s, 0, &mut p));
        let (ubah, letak) = (p.ubah, p.letak);
        self.pilih = pilih;
        self.rapi.tutup = tutup;
        if ubah {
            self.simpan_rapi();
        }
        if let Some(d) = &mut self.demo {
            d.letak.extend(letak.into_iter().map(|(id, r)| (format!("n:{id}"), r)));
        }
        if let Some(f) = lalu {
            f(self);
        }
    }
}
