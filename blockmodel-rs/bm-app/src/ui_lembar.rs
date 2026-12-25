//! Node Laporan Grade × Tonnage dan Layout & Ekspor Dig Plan: tabel, setelan lembar, pratinjau, dan PDF.
use crate::bahasa::tr;
use crate::rapi::penjelas;
use crate::pohon::{Menu, Simpul, butir};
use crate::tampil::versi;
use crate::ui_blok::{angka, id, isi_elemen, warna};
use crate::ui_dig::{angka_boleh, catatan, kode, nama_rl, pilih_teks};
use crate::{App, tema};
use bm_core::ekspor::Bahan as BahanEkspor;
use bm_core::lembar::{self, Catatan, GayaGrid, Halaman, Harian, Huruf, Jangkar, KERTAS, Lembar, Op, Tata};
use bm_core::pilih::rgb;
use bm_core::poligon::P2;
use bm_core::satuan::{el_f, el_met_f, el_met_u, el_unit};
use bm_core::strdb;
use bm_core::tonase::{Butir, Gabung, fmt, kelompok};
use bm_core::{js, permukaan, waktu};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, pos2, vec2};
use std::sync::Arc;

type Garis2 = Arc<[Vec<Vec<P2>>; 2]>;
#[derive(Clone, PartialEq)]
struct Kunci {
    model: (u64, u64),
    dig: u64,
    data: u64,
    b: [f64; 2],
    /// isi as-mined; None = lembar dig block
    am: Option<u64>,
}
#[derive(Default)]
pub struct Cetak {
    pub tata: Tata,
    /// jendela pratinjau terbuka
    pub buka: bool,
    pub hal: usize,
    /// yang dipratinjau layout as-mined, bukan dig block
    pub am: bool,
    /// alasan halaman kosong
    galat: String,
    susunan: Option<Arc<Vec<Lembar>>>,
    jalan: bool,
    /// keadaan yang terakhir disusun; bila gagal tidak dicoba lagi sampai isinya berubah
    dicoba: Option<Kunci>,
    /// garis topografi dan pit relatif ke acuan project
    garis: Option<((u64, u64), Garis2)>,
    /// unsur yang sedang diseret dan geserannya, mm
    seret: Option<(String, P2)>,
    tekstur: Option<(usize, egui::TextureHandle)>,
    /// letak lembar di jendela
    pub layar: Option<Rect>,
}
impl Cetak {
    pub fn bersihkan_macet(&mut self) {
        self.jalan = false;
    }
    pub fn lembar(&self) -> &[Lembar] {
        self.susunan.as_ref().map_or(&[], |s| s)
    }
}

const TANPA_DIG: &str = "Belum ada dig block yang dicentang di flitch aktif.";
fn ton_kadar(g: &Gabung) -> String {
    crate::dig::ton_kadar(g.ton, g.kadar_ton())
}
/// Kunci node laporan: material → tujuan
fn kunci_bahan(ket: &str, tujuan: &str) -> String {
    let t = |t: &str| if t.is_empty() { "-".into() } else { t.to_string() };
    format!("{} → {}", t(ket), t(tujuan))
}
fn warna32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
fn isian(ui: &mut egui::Ui, judul: &str, v: &mut String, petunjuk: &str) {
    ui.label(tr(judul));
    ui.add(egui::TextEdit::singleline(v).desired_width(170.0).hint_text(petunjuk));
    ui.end_row();
}
fn combo<T: PartialEq + Copy>(ui: &mut egui::Ui, judul: &str, v: &mut T, l: &[(T, &str)]) {
    ui.label(tr(judul));
    egui::ComboBox::from_id_salt(judul).selected_text(tr(l.iter().find(|x| x.0 == *v).map_or("", |x| x.1))).width(170.0).show_ui(ui, |ui| {
        for (k, t) in l {
            ui.selectable_value(v, *k, tr(*t));
        }
    });
    ui.end_row();
}

impl App {
    // ---------- pohon ----------
    pub fn simpul_laporan(&self, s: Simpul) -> Simpul {
        let b = self.bangku();
        let mut anak = vec![
            Simpul::baru("rep.run", "Running grade & tonnage"),
            Simpul::baru("rep.el", "Elemen laporan, satuan & kadar tonase"),
            Simpul::tindakan("rep.csv", "Tabel dig block flitch aktif (CSV)…", move |a| a.ekspor_csv(move |h| (!h.string_dig(b).is_empty()).then(|| h.ringkasan_csv(b)))),
            Simpul::baru("rep.day", "Ringkasan harian (flitch aktif)").menu(vec![butir("Buka ringkasan harian", |a| a.pilih = "rep.day".into()), butir("Export CSV…", |a| a.ekspor_harian())]),
        ];
        let r = self.dig.rekap.as_ref().filter(|r| !r.semua.is_empty() && !self.dig.l.is_empty());
        if let Some(r) = r {
            let kids = r
                .semua
                .iter()
                .map(|(b, l)| {
                    let (b, id) = (*b, format!("rep.fl.{}", kode(*b)));
                    let g = kelompok(l, |q| kunci_bahan(&r.l[q.i].ket, &q.tujuan));
                    let mut k: Vec<_> = g.iter().collect();
                    k.sort_by(|a, b| a.0.cmp(b.0));
                    Simpul::baru(&id, nama_rl(b)).ket(ton_kadar(&Gabung::dari(l))).menu(vec![butir("Buka flitch ini (Penampang 2D)", move |a| a.buka_flitch(b))]).anak(k.into_iter().map(|(k, g)| Simpul::baru(format!("{id}.{k}"), k).ket(format!("{} DB · {}", g.n, ton_kadar(g)))).collect())
                })
                .collect();
            anak.push(Simpul::baru("rep.fl", format!("Per flitch ({})", r.semua.len())).anak(kids));
            anak.push(Simpul::tindakan("rep.all", "Rekap semua flitch (CSV)…", |a| a.ekspor_csv(|h| Some(h.rekap_csv()))));
        }
        s.anak(anak)
    }
    pub fn simpul_lembar(&self, s: Simpul) -> Simpul {
        s.anak(vec![
            Simpul::baru("out.ly", "Layout & plot PDF").menu(vec![butir("Pratinjau", |a| a.pratinjau_lembar()), butir("Simpan PDF…", |a| a.simpan_pdf(false)), Menu::Garis, butir("Kembalikan semua posisi unsur", |a| a.ubah_tata(|t| t.letak.clear()))]),
            Simpul::baru("out.str", "Export STR / DXF (Surpac)"),
            Simpul::tindakan("out.png", "Simpan gambar PNG…", |a| a.v.minta_png = true),
        ])
    }

    // ---------- laporan ----------
    pub fn ui_laporan(&mut self, ui: &mut egui::Ui) {
        let pilih = self.pilih.clone();
        if self.v.blok.is_none() {
            catatan(ui, "Import block model dulu. Tonase dan kadar dihitung dari bloknya.");
            return;
        }
        match pilih.as_str() {
            "rep.el" => return self.ui_elemen(ui),
            "rep.day" => return self.ui_harian(ui),
            _ => {}
        }
        if self.dig.l.is_empty() {
            catatan(ui, "Belum ada dig block. Buat dulu di node Dig Block.");
            return;
        }
        let Some(r) = self.dig.rekap.clone() else {
            ui.spinner();
            return;
        };
        if self.dig.menghitung() {
            ui.spinner();
        }
        let dari = |id: &str| r.semua.iter().map(|x| x.0).find(|b| pilih.strip_prefix(id).and_then(|p| p.strip_prefix(&kode(*b))).is_some_and(|s| s.is_empty() || s.starts_with('.')));
        if matches!(pilih.as_str(), "rep" | "rep.fl") {
            for (b, l) in &r.semua {
                if ui.link(tema::tebal(nama_rl(*b))).clicked() {
                    self.pilih = format!("rep.fl.{}", kode(*b));
                }
                catatan(ui, format!("{} dig block · {}", l.len(), ton_kadar(&Gabung::dari(l))));
            }
            // string tertutup tanpa tanda flitch bisa muncul di dua flitch; jumlahnya sekali saja
            let mut ada = std::collections::BTreeSet::new();
            let semua: Vec<&Butir> = r.semua.iter().flat_map(|x| &x.1).filter(|q| ada.insert(q.i)).collect();
            ui.separator();
            ui.label(tema::tebal(format!("Semua flitch: {} dig block · {}", semua.len(), ton_kadar(&Gabung::dari(semua.iter().copied())))));
            return;
        }
        let b = dari("rep.fl.").unwrap_or(self.bangku());
        let bahan = pilih.strip_prefix(&format!("rep.fl.{}.", kode(b))).map(String::from);
        ui.horizontal(|ui| {
            ui.colored_label(tema::pri(), nama_rl(b));
            if !strdb::sama(b, self.bangku()) && ui.small_button(tr("Jadikan flitch aktif")).clicked() {
                self.buka_flitch(b);
            }
        });
        let Some((_, l)) = r.semua.iter().find(|x| strdb::sama(x.0, b)) else {
            catatan(ui, "Belum ada dig block di flitch ini.");
            return;
        };
        let l: Vec<&Butir> = l.iter().filter(|q| bahan.as_ref().is_none_or(|b| kunci_bahan(&r.l[q.i].ket, &q.tujuan) == *b)).collect();
        self.ui_tabel_dig(ui, &r, &l);
        self.ui_tabel_elemen(ui, &r, &l);
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Tabel flitch ini (CSV)…")).on_hover_text(tr("Dig block yang dicentang")).clicked() {
                self.ekspor_csv(move |h| Some(h.ringkasan_csv(b)));
            }
            if ui.button(tr("Rekap semua flitch (CSV)…")).clicked() {
                self.ekspor_csv(|h| Some(h.rekap_csv()));
            }
        });
    }
    /// Satu baris per dig block; centang = ikut dicetak dan diekspor.
    fn ui_tabel_dig(&mut self, ui: &mut egui::Ui, r: &crate::dig::Rekap, l: &[&Butir]) {
        let u = self.v.atur.satuan();
        let cetak = |a: &App, q: &Butir| r.l[q.i].tampil && a.dig.s.cetak.get(&r.l[q.i].kunci()) != Some(&false);
        ui.horizontal(|ui| {
            for (t, on) in [("Centang semua", true), ("Kosongkan", false)] {
                if ui.small_button(tr(t)).clicked() {
                    for q in l {
                        self.dig.s.cetak.insert(r.l[q.i].kunci(), on);
                    }
                    self.dig_berubah();
                }
            }
        });
        let mut ubah = None;
        let mut buka = None;
        egui::ScrollArea::both().id_salt("run").max_height(330.0).auto_shrink([false, true]).show_rows(ui, 18.0, l.len() + 1, |ui, b| {
            egui::Grid::new("run").striped(true).start_row(b.start).show(ui, |ui| {
                for k in b {
                    let Some(q) = k.checked_sub(1).map(|k| l[k]) else {
                        for t in ["", "Nama", "Ton"].into_iter().map(String::from).chain(r.elemen.iter().map(|a| kepala(a, &el_unit(a, &u)))).chain(["Material", "Tujuan", "Luas (m²)", "Volume (m³)"].map(String::from)) {
                            ui.label(tema::tebal(t));
                        }
                        ui.end_row();
                        continue;
                    };
                    let g = &r.l[q.i];
                    let mut on = cetak(self, q);
                    if ui.add_enabled(g.tampil, egui::Checkbox::without_text(&mut on)).on_hover_text(tr("Ikut dicetak dan diekspor")).on_disabled_hover_text(tr("String ini disembunyikan")).changed() {
                        ubah = Some((g.kunci(), on));
                    }
                    if ui.link(&q.nama).clicked() {
                        buka = Some(format!("dig.fl.{}.{}", kode(g.db.unwrap_or(r.b)), g.id));
                    }
                    let t = q.ton.clone().unwrap_or_default();
                    ui.monospace(id(t.ton, 1));
                    for a in &r.elemen {
                        ui.monospace(el_f(a, t.kadar_el(a), &u));
                    }
                    ui.label(&g.ket);
                    ui.label(&q.tujuan);
                    ui.monospace(id(q.luas, 1));
                    ui.monospace(id(t.vol, 1));
                    ui.end_row();
                }
            });
        });
        if let Some((k, on)) = ubah {
            self.dig.s.cetak.insert(k, on);
            self.dig_berubah();
        }
        if let Some(p) = buka {
            self.pilih = p;
        }
        let g = Gabung::dari(l.iter().copied());
        let c = Gabung::dari(l.iter().copied().filter(|q| cetak(self, q)));
        ui.label(tema::tebal(format!("Total {} dig block · {} m² · {}", g.n, id(g.luas, 1), ton_kadar(&g))));
        if c.n != g.n {
            ui.label(tr(format!("Dicentang {} dig block · {} m² · {}", c.n, id(c.luas, 1), ton_kadar(&c))));
        }
        let mut n = std::collections::BTreeMap::<&str, Gabung>::new();
        for q in l {
            for f in q.ton.iter().flat_map(|t| &t.flag) {
                n.entry(f).or_default().tambah(q);
            }
        }
        for (f, g) in n {
            catatan(ui, format!("⚑ {f}: {} dig block · {}", g.n, ton_kadar(&g)));
        }
    }
    /// `elDbTbl`: kadar tiap elemen per material, per tujuan, total, dan metal
    fn ui_tabel_elemen(&self, ui: &mut egui::Ui, r: &crate::dig::Rekap, l: &[&Butir]) {
        let u = self.v.atur.satuan();
        ui.separator();
        ui.label(tema::judul_seksi("Per material dan tujuan"));
        let g = |f: &dyn Fn(&Butir) -> String| kelompok(l.iter().copied(), f);
        let t = Gabung::dari(l.iter().copied());
        egui::ScrollArea::horizontal().id_salt("elt").show(ui, |ui| {
            egui::Grid::new("elt").striped(true).show(ui, |ui| {
                for t in ["Kelompok".to_string(), "Ton".into()].into_iter().chain(r.elemen.iter().map(|a| kepala(a, &el_unit(a, &u)))) {
                    ui.label(tema::tebal(t));
                }
                ui.end_row();
                let baris = |ui: &mut egui::Ui, n: egui::RichText, g: &Gabung| {
                    ui.label(n);
                    ui.monospace(fmt(g.ton));
                    for a in &r.elemen {
                        ui.monospace(el_f(a, g.kadar(a), &u));
                    }
                    ui.end_row();
                };
                for (k, g) in g(&|q| r.l[q.i].ket.clone()) {
                    baris(ui, format!("{k} ({})", g.n).into(), &g);
                }
                for (k, g) in g(&|q| q.tujuan.clone()) {
                    baris(ui, format!("→ {k} ({})", g.n).into(), &g);
                }
                baris(ui, tema::tebal("Total"), &t);
                ui.label(tema::tebal("Metal total"));
                ui.label("");
                for a in &r.elemen {
                    ui.monospace(format!("{} {}", el_met_f(a, t.logam(a, &u), &u), el_met_u(a, &u)));
                }
                ui.end_row();
            });
        });
    }
    fn ui_elemen(&mut self, ui: &mut egui::Ui) {
        let Some(m) = self.v.model().cloned() else { return };
        ui.label(tema::judul_seksi("Kadar tonase"));
        let nums: Vec<String> = m.num.keys().cloned().collect();
        self.atur_dig(ui, |_, ui, s| {
            ui.horizontal(|ui| {
                ui.label(tr("Kadar untuk tonase"));
                pilih_teks(ui, "rep_g", &mut s.kadar, "otomatis", &nums, 110.0);
            });
        });
        ui.separator();
        ui.label(tema::judul_seksi("Elemen laporan & satuannya"));
        penjelas(ui, "Yang dicentang tampil di tabel, CSV, dan PDF. Satuan menentukan cara metal dihitung: g/t × t = g, % × t / 100 = t.");
        if isi_elemen(ui, &m, &mut self.v.atur) {
            self.atur_berubah();
        }
    }
    /// Rekap flitch aktif dari tonase yang sudah dihitung
    fn harian(&self) -> Option<Harian> {
        let (r, b) = (self.dig.rekap.as_ref()?, self.bangku());
        let (b, l) = r.semua.iter().find(|x| strdb::sama(x.0, b))?;
        Some(Harian { aktual: self.aktual(*b), ..Harian::dari(*b, r.elemen.clone(), l, &r.l) })
    }
    pub fn ekspor_harian(&mut self) {
        match self.harian() {
            Some(h) => self.simpan_hasil(vec![h.csv(waktu::sekarang())]),
            None => self.kabar("Belum ada dig block di flitch aktif.", true),
        }
    }
    fn ui_harian(&mut self, ui: &mut egui::Ui) {
        let Some(h) = self.harian() else {
            catatan(ui, format!("Belum ada dig block di flitch aktif ({}). Buat dulu di node Dig Block.", nama_rl(self.bangku())));
            return;
        };
        let u = self.v.atur.satuan();
        ui.colored_label(tema::pri(), nama_rl(h.b));
        for (judul, l) in [("Material", &h.bahan), ("Tujuan", &h.tujuan)] {
            ui.label(tema::tebal(format!("Per {}", judul.to_lowercase())));
            egui::ScrollArea::horizontal().id_salt(judul).show(ui, |ui| {
                egui::Grid::new(judul).striped(true).show(ui, |ui| {
                    for t in [judul, "Blok", "Ton"].into_iter().chain(h.elemen.iter().map(String::as_str)) {
                        ui.label(tema::tebal(t));
                    }
                    ui.end_row();
                    let total = (judul == "Material").then(|| ("TOTAL RENCANA".to_string(), h.total.clone()));
                    for (k, g) in l.iter().chain(&total) {
                        ui.label(k);
                        ui.monospace(g.n.to_string());
                        ui.monospace(id(g.ton, 0));
                        for a in &h.elemen {
                            ui.monospace(el_f(a, g.kadar(a), &u));
                        }
                        ui.end_row();
                    }
                });
            });
        }
        match &h.aktual {
            None => catatan(ui, "Perbandingan rencana dengan aktual muncul di sini sesudah as-mined flitch ini dihitung."),
            Some(a) => {
                ui.label(tema::tebal("Rencana dan aktual (as-mined)"));
                let beda = a.ton - h.total.ton;
                let tanda = if beda >= 0.0 { "+" } else { "" };
                egui::ScrollArea::horizontal().id_salt("aktual").show(ui, |ui| {
                    egui::Grid::new("aktual").striped(true).show(ui, |ui| {
                        for t in ["", "Blok", "Ton"].into_iter().chain(h.elemen.iter().map(String::as_str)) {
                            ui.label(tema::tebal(t));
                        }
                        ui.end_row();
                        for (n, g) in [("Rencana (dig block)", &h.total), ("Aktual (as-mined)", a)] {
                            ui.label(n);
                            ui.monospace(g.n.to_string());
                            ui.monospace(id(g.ton, 0));
                            for e in &h.elemen {
                                ui.monospace(el_f(e, g.kadar(e), &u));
                            }
                            ui.end_row();
                        }
                        ui.label(tr("Selisih"));
                        ui.monospace((a.n as i64 - h.total.n as i64).to_string());
                        ui.monospace(format!("{tanda}{}", id(beda, 0)));
                        ui.end_row();
                    });
                });
                if h.total.ton > 0.0 {
                    catatan(ui, format!("Selisih tonase {tanda}{}% dari rencana.", id(100.0 * beda / h.total.ton, 1)));
                }
            }
        }
        if ui.button(tr("Export CSV…")).clicked() {
            self.ekspor_harian();
        }
    }

    // ---------- layout & ekspor ----------
    /// Ubah tata letak lembar; dicatat ke project hanya bila benar berbeda.
    pub fn ubah_tata(&mut self, f: impl FnOnce(&mut Tata)) {
        let mut t = self.cetak.tata.clone();
        f(&mut t);
        self.pasang_tata(t);
    }
    fn pasang_tata(&mut self, t: Tata) {
        if t == self.cetak.tata {
            return;
        }
        if self.v.blok.is_some() {
            let l = self.v.atur.lain_mut().entry("lay").or_insert_with(|| serde_json::json!({}));
            if let Some(l) = l.as_object_mut() {
                t.catat(l);
            }
        }
        self.cetak.tata = t;
        self.dig.versi_tata = versi();
        self.tampilan_berubah();
    }
    pub fn ui_keluaran(&mut self, ui: &mut egui::Ui) {
        match self.pilih.as_str() {
            "out" => {
                for (k, t) in [("out.ly", "Layout & plot PDF"), ("out.str", "Export STR / DXF (Surpac)")] {
                    if ui.link(tr(t)).clicked() {
                        self.pilih = k.into();
                    }
                }
            }
            "out.str" => {
                ui.colored_label(tema::pri(), nama_rl(self.bangku()));
                self.ui_ekspor_dig(ui);
                self.ui_gaya_ssi(ui);
            }
            _ => self.ui_tata(ui),
        }
    }
    fn ui_tata(&mut self, ui: &mut egui::Ui) {
        if self.v.blok.is_none() {
            catatan(ui, "Import block model dulu.");
            return;
        }
        let b = self.bangku();
        let n = self.dig.rekap.as_ref().and_then(|r| r.semua.iter().find(|x| strdb::sama(x.0, b)).map(|x| bm_core::digblock::dicetak(&self.dig.s, &r.l, &x.1).len())).unwrap_or(0);
        catatan(ui, format!("Mencetak {n} dig block yang dicentang di Running grade & tonnage, {}.", nama_rl(b)));
        ui.horizontal(|ui| {
            if ui.add_enabled(n > 0, egui::Button::new(tr("Pratinjau"))).on_disabled_hover_text(tr("Belum ada dig block yang dicentang di flitch ini")).clicked() {
                self.pratinjau_lembar();
            }
            if ui.add_enabled(n > 0, egui::Button::new(tema::tebal("Simpan PDF…"))).on_disabled_hover_text(tr("Belum ada dig block yang dicentang di flitch ini")).clicked() {
                self.simpan_pdf(false);
            }
            if ui.add_enabled(n > 0, egui::Button::new(tr("Ringkasan CSV…"))).on_disabled_hover_text(tr("Belum ada dig block yang dicentang di flitch ini")).clicked() {
                self.ekspor_csv(move |h| Some(h.ringkasan_csv(b)));
            }
        });
        let zona = self.zona();
        egui::CollapsingHeader::new(tr("Penamaan")).show(ui, |ui| {
            self.atur_dig(ui, |_, ui, s| {
                egui::Grid::new("nm").num_columns(2).show(ui, |ui| {
                    isian(ui, "Templat nama", &mut s.templat, "{DATE}{SHIFT}_{ZONE}_{MAT}_{TOP}-{BOT}_{DEST}_{NO}");
                    isian(ui, "Zona / area", &mut s.zona, &zona);
                    isian(ui, "Tanggal", &mut s.tanggal, "YYMMDD");
                    isian(ui, "Shift", &mut s.shift, "D / N");
                    isian(ui, "Tujuan bila kosong", &mut s.tujuan, "");
                });
            });
            penjelas(ui, "Token: {DATE} {SHIFT} {ZONE} {MAT} {TOP} {BOT} {DEST} {NO} = urut semua, {NOM} = urut per material, {STR} = nomor string.");
        });
        let mut t = self.cetak.tata.clone();
        let t = &mut t;
        egui::CollapsingHeader::new(tr("Kertas & skala")).default_open(true).show(ui, |ui| {
            egui::Grid::new("kertas").num_columns(2).show(ui, |ui| {
                let mut k = KERTAS.iter().position(|k| k.0 == t.kertas).unwrap_or(0);
                combo(ui, "Kertas", &mut k, &KERTAS.iter().enumerate().map(|(i, k)| (i, k.0)).collect::<Vec<_>>());
                t.kertas = KERTAS[k].0.into();
                combo(ui, "Orientasi", &mut t.mendatar, &[(true, "Landscape"), (false, "Portrait")]);
                combo(ui, "Halaman", &mut t.halaman, &[(Halaman::Gabung, "Gabung yang berdempet"), (Halaman::Satuan, "1 per dig block"), (Halaman::Semua, "Semua 1 halaman")]);
                if t.halaman == Halaman::Gabung {
                    ui.label(tr("Jarak gabung (m)"));
                    angka(ui, &mut t.jarak, 0.1, 0.0..=1000.0);
                    ui.end_row();
                }
                ui.label(tr("Skala 1 :"));
                angka_boleh(ui, "skala", &mut t.skala, "otomatis", 90.0);
                ui.end_row();
                ui.label(tr("Grid (m)"));
                angka_boleh(ui, "grid", &mut t.grid, "otomatis", 90.0);
                ui.end_row();
                combo(ui, "Warna garis", &mut t.warna_string, &[(true, "Ikut nomor string"), (false, "Seragam")]);
                if !t.warna_string {
                    ui.label(tr("Warna seragam"));
                    if let Some(c) = warna(ui, rgb(&t.warna)) {
                        t.warna = c;
                    }
                    ui.end_row();
                }
                ui.label(tr("Tebal garis (mm)"));
                angka(ui, &mut t.tebal, 0.05, 0.1..=5.0);
                ui.end_row();
            });
            // skala dan grid nol tidak ada artinya: kembali otomatis
            t.skala = t.skala.filter(|v| *v > 0.0).map(|v| v.max(1.0));
            t.grid = t.grid.filter(|v| *v > 0.0).map(|v| v.max(0.5));
        });
        egui::CollapsingHeader::new(tr("Isi lembar")).show(ui, |ui| {
            for (v, n) in [
                (&mut t.titik, "Nomor titik"),
                (&mut t.blok, "Blok (warna block model)"),
                (&mut t.pit, "Desain pit"),
                (&mut t.topo, "Kontur topografi"),
                (&mut t.orto, "Ortofoto"),
                (&mut t.bor, "Collar bor"),
                (&mut t.lain, "String lain"),
                (&mut t.legenda, "Legenda"),
                (&mut t.utara, "Panah utara"),
                (&mut t.batang, "Skala batang"),
                (&mut t.label_elemen, "Elemen tambahan di label"),
                (&mut t.ringkasan, "Halaman ringkasan"),
            ] {
                ui.checkbox(v, n);
            }
        });
        egui::CollapsingHeader::new(tr("Kop gambar")).show(ui, |ui| {
            egui::Grid::new("kop").num_columns(2).show(ui, |ui| {
                isian(ui, "Judul", &mut t.judul, "Peta Oreblock {ZONE} {TOP} - {BOT}");
                isian(ui, "Perusahaan", &mut t.perusahaan, "");
                isian(ui, "Departemen", &mut t.departemen, "");
                isian(ui, "Plan No.", &mut t.nomor, "nomor halaman");
                isian(ui, "Teks logo", &mut t.logo, "GC-Ex");
                if t.kaya && t.kop {
                    isian(ui, "Dibuat", &mut t.dibuat, "");
                    isian(ui, "Diperiksa", &mut t.diperiksa, "");
                    isian(ui, "Disetujui", &mut t.disetujui, "");
                    isian(ui, "Revisi", &mut t.revisi, "0");
                    isian(ui, "Sistem koordinat", &mut t.koordinat, "mis. UTM zona …");
                    isian(ui, "Sumber data", &mut t.sumber, "otomatis: nama block model");
                }
            });
        });
        egui::CollapsingHeader::new(tr("Pengayaan lembar")).show(ui, |ui| {
            ui.checkbox(&mut t.kaya, tr("Pakai pengayaan lembar"));
            ui.add_enabled_ui(t.kaya, |ui| {
                ui.checkbox(&mut t.inset, tr("Inset lokasi"));
                ui.checkbox(&mut t.kop, tr("Kop lengkap"));
                ui.checkbox(&mut t.label_dalam, tr("Label di dalam dig block"));
                ui.checkbox(&mut t.patok, tr("Tabel koordinat patok"));
                ui.checkbox(&mut t.geser, tr("Geser unsur di pratinjau"));
                egui::Grid::new("kaya").num_columns(2).show(ui, |ui| {
                    combo(ui, "Isi inset", &mut t.inset_topo, &[(false, "Desain pit"), (true, "Topografi")]);
                    combo(ui, "Gaya grid", &mut t.gaya_grid, &[(GayaGrid::Garis, "Garis"), (GayaGrid::Tambah, "Tanda +"), (GayaGrid::Tepi, "Tepi saja")]);
                });
                ui.label(tema::tebal("Catatan & panah"));
                let mut hapus = None;
                for (i, c) in t.catatan.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut c.teks).desired_width(150.0).hint_text(tr("Catatan")));
                        ui.checkbox(&mut c.panah, tr("panah"));
                        if ui.small_button("✕").on_hover_text(tr("Hapus catatan ini")).clicked() {
                            hapus = Some(i);
                        }
                    });
                }
                if let Some(i) = hapus {
                    t.catatan.remove(i);
                }
                if ui.button(tr("+ Catatan")).on_hover_text(tr("Muncul di tengah halaman pratinjau, lalu bisa diseret")).clicked() {
                    let p = self.cetak.lembar().get(self.cetak.hal).or(self.cetak.lembar().first()).and_then(|l| l.bidang.as_ref()).map(|b| b.x).or_else(|| self.pusat_dig());
                    if let Some(x) = p {
                        let (cx, cy) = ((x[0] + x[1]) / 2.0, (x[2] + x[3]) / 2.0);
                        t.catatan.push(Catatan { teks: "Catatan".into(), di: [cx, cy], ujung: [cx + (x[1] - x[0]) * 0.08, cy - (x[3] - x[2]) * 0.08], panah: true });
                    }
                }
                if !t.letak.is_empty() && ui.button(tr("Kembalikan semua posisi unsur")).clicked() {
                    t.letak.clear();
                }
            });
        });
        let t = t.clone();
        self.pasang_tata(t);
    }
    /// Jangkauan dig block flitch aktif: E min, E maks, N min, N maks
    fn pusat_dig(&self) -> Option<[f64; 4]> {
        let (b, off) = (self.bangku(), self.v.area.off);
        let p: Vec<P2> = self.dig.l.iter().filter(|g| g.di_flitch(b)).flat_map(|g| g.cincin(off)).collect();
        (!p.is_empty()).then(|| bm_core::poligon::batas(&p))
    }
    fn kunci_lembar(&self) -> Kunci {
        Kunci { model: self.v.kunci_model(), dig: self.dig.versi.max(self.dig.versi_tata), data: self.sp.versi_data, b: self.bangku(), am: self.cetak.am.then_some(self.tb.versi) }
    }
    /// Pekerjaan menyusun halaman, bebas dari jendela.
    fn susun_lembar(&mut self, am: bool) -> Option<(impl FnOnce() -> (Result<Vec<Lembar>, String>, Garis2) + Send + 'static, (u64, u64))> {
        let (m, z) = self.v.bahan()?;
        let kg = (self.nomor, self.sp.versi_data);
        let garis = self.cetak.garis.as_ref().filter(|g| g.0 == kg).map(|g| g.1.clone());
        let data = self.proyek.as_ref()?.data.clone();
        let (u, s, l, t, zona, off) = (self.v.atur.clone(), self.dig.s.clone(), self.dig.l.clone(), self.cetak.tata.clone(), self.zona(), self.v.area.off);
        let (orto, k) = (self.sp.orto.clone().filter(|_| self.cetak.tata.orto), self.kunci_lembar());
        let am = am.then(|| self.bahan_lembar_tambang());
        Some((
            move || {
                let g = garis.unwrap_or_else(|| Arc::new(["topoData", "pitData"].map(|k| permukaan::garis(data.get(k)).into_iter().map(|p| p.into_iter().map(|q| [0, 1].map(|i| q[i] - off[i] + off[i])).collect()).collect())));
                let e = BahanEkspor { m: &m, u: &u, s: &s, zix: z.as_ref().as_ref(), l: &l, off, zona: &zona };
                let bor = if t.bor { crate::tambang::collar(&data) } else { vec![] };
                let a = lembar::Bahan { e, t: &t, b: k.b, topo: &g[0], pit: &g[1], bor: &bor, orto: orto.as_deref(), sumber: format!("BM {}", m.nama), jam: waktu::sekarang() };
                let lembar = match am {
                    Some(q) => q.susun(&a, &m, &u, &s, &zona),
                    None => Some(lembar::susun(&a)).filter(|l| !l.is_empty()).ok_or(TANPA_DIG.to_string()),
                };
                (lembar, g)
            },
            kg,
        ))
    }
    pub fn pratinjau_lembar(&mut self) {
        let b = self.bangku();
        if self.dengan_bahan(|h| h.string_dig(b).is_empty()).unwrap_or(true) {
            self.kabar("Belum ada dig block yang dicentang di flitch aktif.", true);
            return;
        }
        self.buka_pratinjau(false);
    }
    pub fn buka_pratinjau(&mut self, am: bool) {
        let c = &mut self.cetak;
        if c.am != am {
            (c.susunan, c.tekstur) = (None, None);
        }
        (c.buka, c.hal, c.am) = (true, 0, am);
        if c.susunan.is_none() {
            c.dicoba = None;
        }
    }
    /// Selama pratinjau terbuka, halaman disusun ulang di latar setiap isinya berubah.
    pub fn perbarui_lembar(&mut self) {
        if !self.cetak.buka || self.cetak.jalan || self.lp.menunggu_batas() || self.cetak.dicoba.as_ref() == Some(&self.kunci_lembar()) {
            return;
        }
        let Some((f, kg)) = self.susun_lembar(self.cetak.am) else { return };
        let nomor = self.nomor;
        self.cetak.jalan = true;
        self.cetak.dicoba = Some(self.kunci_lembar());
        self.kerja.terpisah(move |_| {
            let (s, g) = f();
            Box::new(move |a: &mut App| {
                if a.nomor == nomor {
                    let c = &mut a.cetak;
                    c.jalan = false;
                    c.galat = s.as_ref().err().cloned().unwrap_or_default();
                    let s = s.unwrap_or_default();
                    c.hal = c.hal.min(s.len().saturating_sub(1));
                    c.garis = Some((kg, g));
                    c.susunan = Some(Arc::new(s));
                    c.tekstur = None;
                    c.seret = None;
                }
            })
        });
    }
    pub fn simpan_pdf(&mut self, am: bool) {
        if self.tolak_selagi_menyaring() {
            return;
        }
        let Some((f, _)) = self.susun_lembar(am) else { return self.kabar("Import block model dulu.", true) };
        let zona = self.zona();
        let nama = if am { self.nama_layout_tambang() } else { lembar::nama_pdf(&zona, self.bangku()) };
        self.latar("Menyusun PDF…".into(), move || {
            let l = f().0;
            let isi = l.map(|l| (l.len(), lembar::pdf(&l, &zona)));
            Box::new(move |a: &mut App| match isi {
                Ok((n, isi)) => {
                    a.kabar(format!("{n} halaman PDF siap disimpan ({} KB).", js::ribuan(isi.len() / 1024)), false);
                    a.simpan_hasil(vec![(nama, isi)]);
                }
                Err(e) => a.kabar(e, true),
            })
        });
    }
    /// `LX.move`: geser unsur `el` sejauh `d` mm di lembar
    pub fn geser_unsur(&mut self, el: &str, d: P2) {
        let Some(b) = self.cetak.lembar().get(self.cetak.hal).and_then(|l| l.bidang.clone()) else { return };
        self.ubah_tata(|t| {
            let nomor = |a: &str| el.strip_prefix(a).and_then(|n| n.parse::<usize>().ok());
            let tambah = |p: &mut P2, k: P2| *p = [p[0] + d[0] / k[0], p[1] + d[1] / k[1]];
            if let Some(c) = nomor("note:").and_then(|i| t.catatan.get_mut(i)) {
                tambah(&mut c.di, [b.k; 2]);
            } else if let Some(c) = nomor("tip:").and_then(|i| t.catatan.get_mut(i)) {
                tambah(&mut c.ujung, [b.k; 2]);
            } else {
                tambah(t.letak.entry(el.into()).or_insert([0.0; 2]), [b.f[2], b.f[3]]);
            }
        });
    }
    pub fn ui_pratinjau(&mut self, ctx: &egui::Context) {
        if !self.cetak.buka || self.proyek.is_none() {
            return;
        }
        let mut buka = true;
        let layar = ctx.content_rect().size();
        egui::Window::new(tr("Pratinjau PDF")).id(egui::Id::unique("pratinjau")).open(&mut buka).default_size([(layar.x * 0.72).max(500.0), (layar.y * 0.8).max(400.0)]).max_size(layar).collapsible(false).show(ctx, |ui| {
            let n = self.cetak.lembar().len();
            ui.horizontal(|ui| {
                if ui.add_enabled(self.cetak.hal > 0, egui::Button::new("◀")).on_disabled_hover_text(tr("Ini halaman pertama")).on_hover_text(tr("Halaman sebelumnya")).clicked() {
                    self.cetak.hal -= 1;
                }
                if ui.add_enabled(self.cetak.hal + 1 < n, egui::Button::new("▶")).on_disabled_hover_text(tr("Ini halaman terakhir")).on_hover_text(tr("Halaman berikutnya")).clicked() {
                    self.cetak.hal += 1;
                }
                if n > 0 {
                    let s = self.cetak.lembar()[self.cetak.hal].skala;
                    ui.label(tr(format!("Halaman {} / {n}{}", self.cetak.hal + 1, if s > 0.0 { format!(" · skala 1 : {}", js::angka(s)) } else { String::new() })));
                }
                if ui.button(tema::tebal("Simpan PDF…")).clicked() {
                    self.simpan_pdf(self.cetak.am);
                }
                if self.cetak.jalan {
                    ui.spinner();
                }
            });
            let Some(s) = self.cetak.susunan.clone() else { return };
            let Some(l) = s.get(self.cetak.hal) else {
                catatan(ui, self.cetak.galat.clone());
                return;
            };
            let geser = self.cetak.tata.kaya && self.cetak.tata.geser && l.bidang.is_some();
            if geser {
                catatan(ui, "Seret panah utara, skala batang, legenda, inset, tabel koordinat, atau catatan. Klik dua kali = posisi bawaan.");
            }
            let luas = ui.available_size().max(vec2(200.0, 150.0));
            let k = (luas.x as f64 / l.w).min(luas.y as f64 / l.h);
            let (r, e) = ui.allocate_exact_size(vec2((l.w * k) as f32, (l.h * k) as f32), egui::Sense::click_and_drag());
            self.cetak.layar = Some(r);
            self.lukis_lembar(ui, r, l, k);
            if !geser {
                return;
            }
            let mm = |p: Pos2| [(p.x - r.left()) as f64 / k, l.h - (p.y - r.top()) as f64 / k];
            if let Some(p) = e.hover_pos()
                && unsur_di(l, mm(p)).is_some()
            {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
            }
            if e.drag_started()
                && !self.cetak.jalan
                && let Some(el) = ui.input(|i| i.pointer.press_origin()).and_then(|p| unsur_di(l, mm(p)))
            {
                self.cetak.seret = Some((el, [0.0; 2]));
            }
            if let Some((_, d)) = &mut self.cetak.seret {
                let g = e.drag_delta();
                *d = [d[0] + g.x as f64 / k, d[1] - g.y as f64 / k];
            }
            // geserannya tetap digambar sampai halaman baru selesai disusun
            if e.drag_stopped()
                && let Some((el, d)) = self.cetak.seret.clone()
            {
                if d[0].hypot(d[1]) < 0.8 { self.cetak.seret = None } else { self.geser_unsur(&el, d) }
            }
            if e.double_clicked()
                && let Some(el) = e.interact_pointer_pos().and_then(|p| unsur_di(l, mm(p)))
            {
                self.ubah_tata(|t| t.letak.retain(|k, _| *k != el));
            }
        });
        self.cetak.buka = buka;
        if !buka {
            (self.cetak.susunan, self.cetak.tekstur, self.cetak.seret) = (None, None, None);
        }
    }
    fn lukis_lembar(&mut self, ui: &egui::Ui, r: Rect, l: &Lembar, k: f64) {
        let seret = self.cetak.seret.clone();
        let dasar = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        dasar.rect_filled(r, 0.0, Color32::WHITE);
        let mut p = dasar.clone();
        for u in &l.isi {
            let d = seret.as_ref().filter(|s| !u.el.is_empty() && s.0 == u.el).map_or([0.0; 2], |s| s.1);
            let ke = |q: P2| pos2(r.left() + ((q[0] + d[0]) * k) as f32, r.top() + ((l.h - q[1] - d[1]) * k) as f32);
            let kotak = |q: &[f64; 4]| Rect::from_two_pos(ke([q[0], q[1]]), ke([q[0] + q[2], q[1] + q[3]]));
            let garis = |t: f64, c| Stroke::new(((t * k) as f32).max(0.5), warna32(c));
            match &u.op {
                Op::Kotak { r, isi, alfa, tepi } => {
                    if let Some(c) = isi {
                        p.rect_filled(kotak(r), 0.0, warna32(*c).gamma_multiply(alfa.unwrap_or(1.0) as f32));
                    }
                    if let Some((c, t)) = tepi {
                        p.rect_stroke(kotak(r), 0.0, garis(*t, *c), egui::StrokeKind::Middle);
                    }
                }
                Op::Petak { r, isi, alfa } => {
                    let c = Color32::from_rgba_unmultiplied(isi[0], isi[1], isi[2], (alfa * 255.0) as u8);
                    let mut m = egui::Mesh::default();
                    r.iter().for_each(|r| m.add_colored_rect(kotak(r), c));
                    p.add(m);
                }
                Op::Garis { p: q, warna, tebal, putus, .. } => {
                    let t: Vec<Pos2> = q.iter().map(|q| ke(*q)).collect();
                    match putus {
                        Some(d) => p.extend(egui::Shape::dashed_line(&t, garis(*tebal, *warna), (d[0] * k) as f32, (d[1] * k) as f32)),
                        None => drop(p.add(egui::Shape::line(t, garis(*tebal, *warna)))),
                    }
                }
                Op::Poli { p: q, isi } => {
                    let mut m = egui::Mesh::default();
                    q.iter().for_each(|q| m.colored_vertex(ke(*q), warna32(*isi)));
                    (2..q.len() as u32).for_each(|i| m.add_triangle(0, i - 1, i));
                    p.add(m);
                }
                Op::Lingkar { p: q, r, isi } => drop(p.circle_filled(ke(*q), (r * k) as f32, warna32(*isi))),
                Op::Jepit(q) => p = dasar.with_clip_rect(kotak(q).intersect(dasar.clip_rect())),
                Op::Lepas => p = dasar.clone(),
                Op::Gambar { r, g } => {
                    if self.cetak.tekstur.as_ref().is_none_or(|t| t.0 != self.cetak.hal) {
                        let c = egui::ColorImage::from_rgb([g.w, g.h], &g.rgb);
                        self.cetak.tekstur = Some((self.cetak.hal, ui.ctx().load_texture("lembar", c, egui::TextureOptions::LINEAR)));
                    }
                    if let Some((_, t)) = &self.cetak.tekstur {
                        p.image(t.id(), kotak(r), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                    }
                }
                Op::Teks(t) => {
                    let s = (t.s * k * 0.95) as f32;
                    if s < 1.0 || t.t.is_empty() {
                        continue;
                    }
                    let f = if t.huruf == Huruf::Courier { egui::FontId::monospace(s) } else { egui::FontId::proportional(s) };
                    let tulis = |c: Color32, g: egui::Vec2| {
                        let j = p.layout_no_wrap(t.t.clone(), f.clone(), c);
                        let dx = match t.jangkar {
                            Jangkar::Awal => 0.0,
                            Jangkar::Tengah => -j.size().x / 2.0,
                            Jangkar::Akhir => -j.size().x,
                        };
                        // garis dasar huruf kira-kira 80% tinggi baris
                        let a = -t.putar.to_radians() as f32;
                        let o = egui::emath::Rot2::from_angle(a) * vec2(dx, -j.size().y * 0.8);
                        p.add(egui::epaint::TextShape::new(ke(t.p) + o + g, j, c).with_angle(a));
                    };
                    if t.halo {
                        let h = (s * 0.1).max(0.8);
                        [vec2(h, 0.0), vec2(-h, 0.0), vec2(0.0, h), vec2(0.0, -h)].into_iter().for_each(|g| tulis(Color32::WHITE, g));
                    }
                    let c = warna32(t.warna);
                    tulis(c, egui::Vec2::ZERO);
                    if matches!(t.huruf, Huruf::Tebal | Huruf::TimesTebal) {
                        tulis(c, vec2((s * 0.035).max(0.25), 0.0));
                    }
                }
            }
        }
    }
}
fn kepala(a: &str, s: &str) -> String {
    if s.is_empty() { a.into() } else { format!("{a} ({s})") }
}
/// Unsur yang bisa diseret di titik `p` (mm lembar), yang paling atas dulu
pub fn unsur_di(l: &Lembar, p: P2) -> Option<String> {
    let f = l.bidang.as_ref()?.f;
    let kena = |k: [f64; 4]| p[0] >= k[0] - 1.0 && p[0] <= k[1] + 1.0 && p[1] >= k[2] - 1.0 && p[1] <= k[3] + 1.0;
    let batas = |v: &[P2]| bm_core::poligon::batas(v);
    l.isi.iter().rev().filter(|u| !u.el.is_empty()).find(|u| match &u.op {
        Op::Kotak { r, .. } | Op::Gambar { r, .. } => kena([r[0], r[0] + r[2], r[1], r[1] + r[3]]),
        Op::Poli { p, .. } => kena(batas(p)),
        Op::Garis { p: q, .. } => u.el != "inset" && kena(batas(q)) && p[0] >= f[0],
        Op::Lingkar { p: q, r, .. } => kena([q[0] - r, q[0] + r, q[1] - r, q[1] + r]),
        Op::Teks(t) => {
            let w = t.t.chars().count() as f64 * t.s * 0.55;
            let x = match t.jangkar {
                Jangkar::Awal => t.p[0],
                Jangkar::Tengah => t.p[0] - w / 2.0,
                Jangkar::Akhir => t.p[0] - w,
            };
            kena([x, x + w, t.p[1], t.p[1] + t.s])
        }
        _ => false,
    }).map(|u| u.el.clone())
}
