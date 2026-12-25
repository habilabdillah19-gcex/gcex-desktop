//! Kerapian jendela: pencarian dan papan tik di Project Tree, status langkah, posisi Properti, jendela pop-up,
//! panel Layer, teks penjelas, dan panduan langkah. Sumber HTML: ptree.js, shell_bm.js, popout.js, tutup.js, ui_layer.js, guide.js.
use crate::bahasa::tr;
use crate::pohon::{Menu, Simpul};
use crate::sesi::kunci;
use crate::ui_dig::catatan;
use crate::{App, tema};
use eframe::egui;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::cell::Cell;

thread_local! {
    // dipakai hanya oleh thread jendela
    static PENJELAS: Cell<bool> = const { Cell::new(false) };
}
/// Teks penjelas tetap. Disembunyikan bawaan, ditampilkan dengan tombol (i) di kepala Properti.
pub fn penjelas(ui: &mut egui::Ui, t: &'static str) {
    if PENJELAS.get() {
        catatan(ui, t);
    }
}
pub fn setel_penjelas(on: bool) {
    PENJELAS.set(on);
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Posisi {
    Kiri,
    #[default]
    Kanan,
    Lepas,
}
const POSISI: [(Posisi, &str, &str); 3] = [(Posisi::Kiri, "kiri", "Di bawah Project tree"), (Posisi::Kanan, "kanan", "Di kanan"), (Posisi::Lepas, "lepas", "Jendela lepas")];
pub const LATAR: [(&str, &str); 3] = [("polos", "Polos"), ("lembut", "Gradasi lembut"), ("navy", "Gradasi navy")];
/// Kotak di atas tampilan yang bisa ditutup
pub const KOTAK: [(&str, &str); 4] = [("slab", "Bilah sayatan"), ("legenda", "Legenda"), ("kompas", "Kompas"), ("skala", "Skala")];

pub struct Rapi {
    /// cabang pohon yang ditutup
    pub tutup: BTreeSet<String>,
    pub pohon: bool,
    pub posisi: Posisi,
    /// kelompok panel → tampil di jendela pop-up
    pub pop: serde_json::Map<String, Value>,
    /// jendela pop-up yang terbuka: (kelompok, node)
    pub buka: Vec<(String, String)>,
    pub latar: usize,
    pub penjelas: bool,
    /// kotak yang ditutup
    pub sembunyi: BTreeSet<String>,
    pub layer: bool,
    pub cari: String,
    /// papan tik mengendalikan pohon
    pub fokus: bool,
    pub kotak_pohon: egui::Rect,
    /// gulirkan pohon sampai node terpilih terlihat
    pub ke_node: bool,
    pub buka_menu: bool,
    /// koordinat di bawah kursor
    pub kursor: Option<[f64; 3]>,
}
impl Rapi {
    pub fn baca(v: &str) -> Rapi {
        let v: Value = serde_json::from_str(v).unwrap_or_default();
        let set = |k: &str| v[k].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
        let r = Rapi {
            tutup: set("tutup"),
            pohon: v["pohon"].as_bool().unwrap_or(true),
            posisi: POSISI.iter().find(|p| v["posisi"] == p.1).map_or(Posisi::Kanan, |p| p.0),
            pop: v["pop"].as_object().cloned().unwrap_or_default(),
            buka: vec![],
            latar: LATAR.iter().position(|l| v["latar"] == l.0).unwrap_or(0),
            penjelas: v["penjelas"].as_bool().unwrap_or(false),
            sembunyi: set("sembunyi"),
            layer: v["layer"].as_bool().unwrap_or(false),
            cari: String::new(),
            fokus: false,
            kotak_pohon: egui::Rect::NOTHING,
            ke_node: false,
            buka_menu: false,
            kursor: None,
        };
        setel_penjelas(r.penjelas);
        r
    }
    pub fn tulis(&self) -> String {
        // bilah sayatan hanya tertutup untuk sesi ini, seperti di HTML
        let sembunyi: Vec<_> = self.sembunyi.iter().filter(|k| *k != "slab").collect();
        json!({"tutup": self.tutup, "pohon": self.pohon, "posisi": POSISI.iter().find(|p| p.0 == self.posisi).unwrap().1, "pop": self.pop, "latar": LATAR[self.latar].0, "penjelas": self.penjelas, "sembunyi": sembunyi, "layer": self.layer}).to_string()
    }
    pub fn tampak(&self, k: &str) -> bool {
        !self.sembunyi.contains(k)
    }
    /// Panel kelompok ini tampil sebagai jendela. Bawaan: register as-mined, seperti di HTML.
    pub fn pop(&self, k: &str) -> bool {
        self.pop.get(k).and_then(Value::as_bool).unwrap_or(matches!(k, "reg" | "reg.db"))
    }
}

/// Kelompok panel yang berbagi satu jendela pop-up.
pub fn kelompok(id: &str) -> String {
    let b: Vec<&str> = id.split('.').collect();
    match b[..] {
        ["reg"] | ["reg", "fl", ..] => "reg".into(),
        ["rep"] | ["rep", "fl", ..] => "rep".into(),
        ["dig", "fl", ..] => "dig.fl".into(),
        ["am", "fl", ..] => "am.fl".into(),
        ["fl", "2d" | "ortho" | "list"] | ["fl"] => id.into(),
        ["fl", ..] => "fl.x".into(),
        ["sv", "p", _, s, ..] => format!("sv.{s}"),
        ["sv", "p", _] => "sv.p".into(),
        ["wf", ..] => "wf".into(),
        ["ref", ..] => "ref".into(),
        ["dig", "pst", _, ..] => "dig.pst".into(),
        _ => id.into(),
    }
}

// ---------- pohon ----------
/// Baris yang terlihat, dari atas ke bawah.
#[derive(Debug, Clone, PartialEq)]
pub struct Baris {
    pub id: String,
    pub dalam: usize,
    pub anak: bool,
    pub buka: bool,
}
pub fn baris(l: &[Simpul], tutup: &BTreeSet<String>, paksa: bool) -> Vec<Baris> {
    fn jalan(l: &[Simpul], tutup: &BTreeSet<String>, paksa: bool, dalam: usize, o: &mut Vec<Baris>) {
        for s in l.iter().filter(|s| s.klik.is_none()) {
            let buka = paksa || !tutup.contains(&s.id);
            o.push(Baris { id: s.id.clone(), dalam, anak: !s.anak.is_empty(), buka });
            if buka {
                jalan(&s.anak, tutup, paksa, dalam + 1, o);
            }
        }
    }
    let mut o = vec![];
    jalan(l, tutup, paksa, 0, &mut o);
    o
}
/// Hanya node yang cocok dengan pencarian beserta induknya; anak dari node yang cocok tidak ikut.
pub fn saring(l: Vec<Simpul>, q: &str) -> Vec<Simpul> {
    l.into_iter()
        .filter_map(|mut s| {
            s.anak = saring(std::mem::take(&mut s.anak), q);
            s.kena = s.klik.is_none() && (s.teks.to_lowercase().contains(q) || tr(&s.teks).to_lowercase().contains(q));
            (s.kena || !s.anak.is_empty()).then_some(s)
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    Selesai,
    Berikutnya,
    Belum,
    Opsional,
    Sebagian,
}
impl Status {
    pub fn nama(self) -> &'static str {
        match self {
            Status::Selesai => "selesai",
            Status::Berikutnya => "berikutnya",
            Status::Belum => "belum",
            Status::Opsional => "opsional",
            Status::Sebagian => "sebagian",
        }
    }
    pub fn warna(self) -> egui::Color32 {
        match self {
            Status::Selesai => tema::oke(),
            Status::Berikutnya => tema::pri(),
            Status::Sebagian => tema::awas(),
            Status::Belum | Status::Opsional => tema::garis(),
        }
    }
}
/// Node bernomor langkah, berurutan
pub const LANGKAH: [&str; 11] = ["proj", "sp", "bm", "ref", "wf", "fl", "dig", "rep", "out", "am", "reg"];

// ---------- panduan ----------
/// Pesan "belum … / … dulu" beserta tombol pintasnya (`GCG.isGuide`, `ACT`).
pub fn pintas(t: &str) -> Option<(&'static str, &'static str)> {
    let t = t.to_lowercase();
    let kata = |k: &str| t.split(|c: char| !c.is_alphanumeric()).any(|w| w == k);
    if ["gagal", "galat", "error", "rusak", "tidak dikenali", "tidak didukung"].iter().any(|k| t.contains(k)) || !(kata("belum") || kata("dulu") || kata("butuh") || t.contains("terlebih dahulu") || t.trim_start().starts_with("pilih ")) {
        return None;
    }
    [
        (&["import block model", "block model gc dulu", "belum ada block model", "buka block model"][..], ("Buka Block Model", "bm")),
        (&["as-mined"], ("Buka As-Mined", "am.3")),
        (&["dig block"], ("Buka Dig Block", "dig.auto")),
        (&["solid vein", "poligon vein"], ("Buka Solid Vein", "sv")),
        (&["folder proyek"], ("Buka Proyek", "proj")),
        (&["wireframe"], ("Buka Import Wireframe", "wf")),
        (&["data referensi"], ("Buka Data Referensi", "ref")),
        (&["topografi", "desain pit"], ("Buka Data Spasial", "sp")),
    ]
    .into_iter()
    .find(|(k, _)| k.iter().any(|k| t.contains(k)))
    .map(|x| x.1)
}

impl App {
    pub fn simpan_rapi(&self) {
        kunci(&self.pref).setel("rapi", json!(self.rapi.tulis()));
    }
    /// Status tiap langkah (`ptree_bm.js`); langkah wajib pertama yang belum selesai ditandai "berikutnya".
    pub fn status_langkah(&self) -> [(&'static str, Status); 11] {
        use Status::*;
        let ya = |b: bool, t: Status| if b { Selesai } else { t };
        let (n, hitung) = (self.tb.rinci.len(), self.tb.rinci.iter().filter(|r| r.ada).count());
        let d = self.proyek.as_ref().map(|p| p.data.clone());
        let sp = d.is_some_and(|d| crate::lapis::Spasial::ada_topo(&d) || crate::lapis::Spasial::ada_pit(&d)) || self.sp.orto.is_some();
        let dig = self.dig.l.iter().any(|g| g.db.is_some() && g.induk.is_none());
        let r = &self.sp.ruj;
        let mut l = [
            ya(self.folder.is_some(), Opsional),
            ya(sp, Opsional),
            ya(self.v.blok.is_some(), Belum),
            ya(r.muka.len() + r.titik.len() + r.tali.len() > 0, Opsional),
            Opsional,
            ya(self.flitch_aktif(), Belum),
            ya(dig, Belum),
            ya(dig, Belum),
            ya(!self.cetak.lembar().is_empty(), Belum),
            if n > 0 && hitung == n { Selesai } else if n > 0 { Sebagian } else { Belum },
            ya(hitung > 0, Belum),
        ];
        if let Some(i) = [2, 5, 6, 8, 9, 10].into_iter().find(|&i| l[i] != Selesai)
            && l[i] == Belum
        {
            l[i] = Berikutnya;
        }
        std::array::from_fn(|i| (LANGKAH[i], l[i]))
    }

    /// Kepala pohon: cari, buka / tutup semua cabang, sembunyikan.
    pub fn ui_kepala_pohon(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(tema::judul_seksi("Project tree"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("◀").on_hover_text(tr("Sembunyikan Project tree")).clicked() {
                    self.rapi.pohon = false;
                    self.simpan_rapi();
                }
                for (t, h, buka) in [("▸", "Tutup semua cabang", false), ("▾", "Buka semua cabang", true)] {
                    if ui.small_button(tr(t)).on_hover_text(tr(h)).clicked() {
                        self.semua_cabang(buka);
                    }
                }
            });
        });
        ui.horizontal(|ui| {
            let hapus = !self.rapi.cari.is_empty();
            let r = ui.add(egui::TextEdit::singleline(&mut self.rapi.cari).id(egui::Id::unique("cari_pohon")).hint_text(tr("Cari di Project tree…")).desired_width(ui.available_width() - if hapus { 34.0 } else { 6.0 }));
            let batal = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape));
            if (hapus && ui.small_button("✕").on_hover_text(tr("Hapus pencarian")).clicked()) || batal {
                self.rapi.cari.clear();
            }
        });
    }
    pub fn semua_cabang(&mut self, buka: bool) {
        fn cabang(l: &[Simpul], o: &mut BTreeSet<String>) {
            for s in l.iter().filter(|s| !s.anak.is_empty()) {
                o.insert(s.id.clone());
                cabang(&s.anak, o);
            }
        }
        self.rapi.tutup.clear();
        if !buka {
            let mut o = BTreeSet::new();
            cabang(&self.simpul(), &mut o);
            self.rapi.tutup = o;
        }
        self.simpan_rapi();
    }
    /// Panah, Spasi, F2, dan Shift+F10 selama pohon memegang papan tik.
    pub fn papan_tik_pohon(&mut self, ctx: &egui::Context, l: &mut [Simpul]) -> Option<crate::pohon::Aksi> {
        use egui::{Key, Modifiers};
        if ctx.input(|i| i.pointer.any_pressed()) {
            let di = ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| self.rapi.kotak_pohon.contains(p));
            self.rapi.fokus = di;
        }
        if !self.rapi.fokus || self.dialog.is_some() || self.demo.is_some() || self.mengetik(ctx) {
            return None;
        }
        let tekan = |m, k| ctx.input_mut(|i| i.consume_key(m, k));
        let b = baris(l, &self.rapi.tutup, !self.rapi.cari.trim().is_empty());
        let kini = b.iter().position(|x| x.id == self.pilih);
        let mut ke = None;
        if tekan(Modifiers::NONE, Key::ArrowDown) {
            ke = kini.map_or(Some(0), |i| Some(i + 1));
        } else if tekan(Modifiers::NONE, Key::ArrowUp) {
            ke = kini.and_then(|i| i.checked_sub(1));
        } else if let Some(i) = kini {
            if tekan(Modifiers::NONE, Key::ArrowRight) && b[i].anak {
                if b[i].buka { ke = Some(i + 1) } else { self.setel_cabang(&b[i].id, true) }
            } else if tekan(Modifiers::NONE, Key::ArrowLeft) {
                if b[i].anak && b[i].buka {
                    self.setel_cabang(&b[i].id, false);
                } else {
                    ke = b[..i].iter().rposition(|x| x.dalam < b[i].dalam);
                }
            } else if tekan(Modifiers::NONE, Key::Space) {
                return cari_mut(l, &self.pilih)?.centang.take().map(|c| c.1);
            } else if tekan(Modifiers::NONE, Key::F2) {
                return ganti_nama(&mut cari_mut(l, &self.pilih)?.menu);
            } else if tekan(Modifiers::SHIFT, Key::F10) {
                self.rapi.buka_menu = true;
            }
        }
        if let Some(t) = ke.and_then(|i| b.get(i)) {
            self.pilih = t.id.clone();
            self.rapi.ke_node = true;
        }
        None
    }
    pub fn setel_cabang(&mut self, id: &str, buka: bool) {
        if buka { self.rapi.tutup.remove(id) } else { self.rapi.tutup.insert(id.into()) };
        self.simpan_rapi();
    }

    // ---------- Properti ----------
    pub fn ui_properti(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(tema::judul_seksi("Properti"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button(tr("Letak"), |ui| {
                    for (p, _, t) in POSISI {
                        if ui.selectable_label(self.rapi.posisi == p, tr(t)).clicked() {
                            self.rapi.posisi = p;
                            self.simpan_rapi();
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text(tr("Letak panel Properti"));
                if ui.selectable_label(self.rapi.penjelas, " i ").on_hover_text(tr("Tampilkan atau sembunyikan teks penjelas di panel")).clicked() {
                    self.rapi.penjelas = !self.rapi.penjelas;
                    setel_penjelas(self.rapi.penjelas);
                    self.simpan_rapi();
                }
                let k = kelompok(&self.pilih);
                if !self.rapi.pop(&k) && ui.small_button(tr("Pop-up")).on_hover_text(tr("Tampilkan panel ini di jendela mengambang")).clicked() {
                    self.rapi.pop.insert(k, json!(true));
                    self.simpan_rapi();
                }
            });
        });
        ui.label(tema::tebal(self.judul_node()));
        egui::Panel::top("langkah").resizable(false).show(ui, |ui| self.ui_langkah(ui));
        let mut a = egui::ScrollArea::vertical().id_salt("isi_properti");
        if let Some(d) = &self.demo {
            a = a.vertical_scroll_offset(d.gulir);
        }
        a.show(ui, |ui| {
            let id = self.pilih.clone();
            let k = kelompok(&id);
            if self.rapi.pop(&k) {
                match self.rapi.buka.iter_mut().find(|b| b.0 == k) {
                    Some(b) => b.1 = id,
                    None => self.rapi.buka.push((k.clone(), id)),
                }
                catatan(ui, "Panel ini tampil di jendela pop-up.");
                if ui.button(tr("Kembalikan ke panel")).clicked() {
                    self.tutup_pop(&k);
                }
            } else {
                self.ui_isi(ui, &id);
            }
        });
    }
    pub fn tutup_pop(&mut self, k: &str) {
        self.rapi.pop.insert(k.into(), json!(false));
        self.rapi.buka.retain(|b| b.0 != k);
        self.simpan_rapi();
    }
    /// Jendela pop-up. Isinya panel node yang sama; perpindahan node dari dalam jendela berlaku untuk pohon.
    pub fn ui_pop(&mut self, ctx: &egui::Context) {
        let l = self.simpul();
        self.rapi.buka.retain(|b| l.iter().any(|s| s.cari(&b.1).is_some()));
        for (k, id) in self.rapi.buka.clone() {
            let judul = l.iter().find_map(|s| s.cari(&id)).map_or(String::new(), |s| tr(&s.teks));
            let mut buka = true;
            egui::Window::new(judul).id(egui::Id::unique("pop").with(&k)).open(&mut buka).default_size([620.0, 460.0]).default_pos([300.0, 150.0]).min_width(260.0).vscroll(true).hscroll(true).show(ctx, |ui| {
                let lama = std::mem::replace(&mut self.pilih, id.clone());
                self.ui_isi(ui, &id);
                if self.pilih == id {
                    self.pilih = lama;
                }
            });
            if !buka {
                self.tutup_pop(&k);
            }
        }
    }
    /// Node yang panelnya sedang terlihat: di Properti atau di jendela pop-up.
    pub fn node_terbuka(&self, f: impl Fn(&str) -> bool) -> bool {
        f(&self.pilih) || self.rapi.buka.iter().any(|b| f(&b.1))
    }
    /// Kotak isian memegang papan tik, termasuk pada Enter / Escape yang baru saja melepasnya.
    pub fn mengetik(&self, ctx: &egui::Context) -> bool {
        self.ketik || ctx.egui_wants_keyboard_input()
    }
    /// "Langkah i / n" dan pindah ke langkah sebelumnya / berikutnya.
    fn ui_langkah(&mut self, ui: &mut egui::Ui) {
        let l = self.status_langkah();
        let akar = self.pilih.split('.').next().unwrap_or("");
        let Some(i) = l.iter().position(|x| x.0 == akar) else { return };
        let nama = |i: usize| crate::pohon::AKAR.iter().find(|a| a.0 == l[i].0).unwrap().1;
        let mut ke = None;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr(format!("Langkah {} / {}", i + 1, l.len()))).small().color(tema::redup())).on_hover_text(tr(l[i].1.nama()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if i + 1 < l.len() && ui.small_button(tr("Berikutnya ▶")).on_hover_text(tr(nama(i + 1))).clicked() {
                    ke = Some(i + 1);
                }
                if i > 0 && ui.small_button(tr("◀ Sebelumnya")).on_hover_text(tr(nama(i - 1))).clicked() {
                    ke = Some(i - 1);
                }
            });
        });
        if let Some(i) = ke {
            self.pilih = l[i].0.into();
            self.rapi.ke_node = true;
        }
    }

    // ---------- panel Layer ----------
    /// (kunci, nama, tampil; None = belum ada data)
    pub fn layer(&self) -> Vec<(&'static str, &'static str, Option<bool>)> {
        let d = self.proyek.as_ref().map(|p| p.data.clone()).unwrap_or_default();
        let (r, u) = (&self.sp.ruj, &self.sp.atur);
        let muka = |surf: bool| {
            let mut l = r.muka.iter().filter(|m| m.permukaan == surf).map(|m| m.tampak).peekable();
            l.peek().is_some().then(|| l.any(|x| x))
        };
        let ada = |l: Vec<bool>| (!l.is_empty()).then(|| l.into_iter().any(|x| x));
        let blok = self.v.blok.is_some();
        vec![
            ("bx", "Block model", blok.then_some(self.v.tampak)),
            ("am", "As-mined di Penampang 2D", blok.then_some(self.tb.tampil)),
            ("sv", "Solid vein aktual", (!self.sv.d.periode.is_empty()).then_some(self.sv.tampil)),
            ("dg", "String dan dig block", ada(self.dig.l.iter().map(|g| g.tampil).collect())),
            ("wf", "Wireframe geologi", muka(false)),
            ("dt", "Permukaan DTM", muka(true)),
            ("pt", "Titik survey", ada(r.titik.iter().map(|t| t.tampak).collect())),
            ("st", "String Surpac / DXF", ada(r.tali.iter().map(|t| t.tampak).collect())),
            ("tp", "Topografi", crate::lapis::Spasial::ada_topo(&d).then_some(u.topo)),
            ("pi", "Desain pit", crate::lapis::Spasial::ada_pit(&d).then_some(u.pit)),
            ("or", "Orthofoto", self.sp.orto.is_some().then_some(u.orto)),
            ("sp", "Bidang sayatan (3D)", Some(self.v.say.bidang)),
            ("pf", "Profil topo / pit di sayatan", Some(self.v.say.profil)),
        ]
    }
    pub fn setel_layer(&mut self, k: &str, on: bool) {
        match k {
            "bx" => self.v.tampak = on,
            "am" => return self.tb.tampil = on,
            "sv" => return self.tampilkan_vein(on),
            "dg" => {
                self.dig.l.iter_mut().for_each(|g| g.tampil = on);
                return self.string_berubah();
            }
            "wf" | "dt" => {
                self.sp.ruj.muka.iter_mut().filter(|m| m.permukaan == (k == "dt")).for_each(|m| m.tampak = on);
                return self.rujukan_berubah();
            }
            "pt" => {
                self.sp.ruj.titik.iter_mut().for_each(|t| t.tampak = on);
                return self.rujukan_berubah();
            }
            "st" => {
                self.sp.ruj.tali.iter_mut().for_each(|t| t.tampak = on);
                return self.rujukan_berubah();
            }
            "tp" => self.sp.atur.topo = on,
            "pi" => self.sp.atur.pit = on,
            "or" => self.sp.atur.orto = on,
            "sp" => self.v.say.bidang = on,
            "pf" => self.v.say.profil = on,
            _ => {}
        }
        self.tampilan_berubah();
    }
    /// `lyrPreset`
    pub fn susunan_layer(&mut self, p: &str) {
        for (k, _, on) in self.layer() {
            let Some(kini) = on else { continue };
            let baru = match p {
                "semua" => k != "sp" || kini,
                "tambang" => ["bx", "am", "dg", "tp", "pi", "pf"].contains(&k),
                "referensi" => ["bx", "dg", "wf", "dt", "pt", "st"].contains(&k),
                _ => false,
            };
            if baru != kini {
                self.setel_layer(k, baru);
            }
        }
    }
    pub fn ui_layer(&mut self, ctx: &egui::Context) {
        if !self.rapi.layer {
            return;
        }
        let mut buka = true;
        let kanan = self.v.layar.right_top();
        egui::Window::new(tr("Layer")).id(egui::Id::unique("layer")).open(&mut buka).resizable(false).default_width(210.0).pivot(egui::Align2::RIGHT_TOP).default_pos(kanan + egui::vec2(-8.0, 8.0)).show(ctx, |ui| {
            for (k, t, on) in self.layer() {
                let mut v = on.unwrap_or(false);
                if ui.add_enabled(on.is_some(), egui::Checkbox::new(&mut v, tr(t))).on_disabled_hover_text(tr("Belum ada data")).changed() {
                    self.setel_layer(k, v);
                }
            }
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                for (p, t, h) in [("semua", "Semua", "Tampilkan semua layer"), ("tambang", "Tambang", "Block model, dig block, as-mined, topografi, dan pit"), ("referensi", "Referensi", "Block model, string, dan data referensi"), ("kosong", "Kosongkan", "Sembunyikan semua layer")] {
                    if ui.button(tr(t)).on_hover_text(tr(h)).clicked() {
                        self.susunan_layer(p);
                    }
                }
            });
        });
        if !buka {
            self.rapi.layer = false;
            self.simpan_rapi();
        }
    }
    /// Tombol tampilan di bilah alat: Layer, latar 3D, dan kotak yang ditutup.
    pub fn alat_rapi(&mut self, ui: &mut egui::Ui) {
        let mut ubah = ui.selectable_label(self.rapi.layer, tr("Layer")).on_hover_text(tr("Pilih data yang tampil")).clicked();
        if ubah {
            self.rapi.layer = !self.rapi.layer;
        }
        ui.menu_button(tr("Tampil"), |ui| {
            for (k, t) in KOTAK {
                let mut on = self.rapi.tampak(k);
                if ui.checkbox(&mut on, tr(t)).changed() {
                    if on { self.rapi.sembunyi.remove(k) } else { self.rapi.sembunyi.insert(k.into()) };
                    ubah = true;
                }
            }
            ui.separator();
            ui.colored_label(tema::redup(), tr("Latar 3D"));
            for (i, l) in LATAR.iter().enumerate() {
                ubah |= ui.radio_value(&mut self.rapi.latar, i, tr(l.1)).changed();
            }
        })
        .response
        .on_hover_text(tr("Kotak di atas tampilan dan latar 3D"));
        if ubah {
            self.simpan_rapi();
        }
    }
}
fn cari_mut<'a>(l: &'a mut [Simpul], id: &str) -> Option<&'a mut Simpul> {
    l.iter_mut().find_map(|s| if s.id == id { Some(s) } else { cari_mut(&mut s.anak, id) })
}
/// Butir "Ganti nama…" di menu node
pub fn ganti_nama(l: &mut Vec<Menu>) -> Option<crate::pohon::Aksi> {
    let i = l.iter().position(|m| matches!(m, Menu::Butir(t, ..) if t.starts_with("Ganti nama")))?;
    match l.remove(i) {
        Menu::Butir(_, _, f) => Some(f),
        _ => None,
    }
}
