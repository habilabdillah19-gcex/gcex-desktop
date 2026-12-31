//! Jendela **Validasi & edit tabel** (`vgOpen` HTML): tabel collar / survey / assay / geologi
//! dalam grid gaya spreadsheet — sel bermasalah disorot, bisa diedit, diekspor, lalu dataset
//! diproses (slot impor) atau dibangun ulang (dataset dengan tabel mentah tersimpan).

use crate::ui_bor::Slot;
use crate::{tema, App, Kunci};
use eframe::egui;
use egui::{Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, Vec2};
use oreworks::bor::Csv;
use oreworks::format::V;
use oreworks::model::dataset_dari;
use oreworks::tabel_bor::{self as tb, Mentah};
use oreworks::validasi::{self as vg, HasilCek, KS};
use serde_json::Value as J;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

const MERAH: Color32 = Color32::from_rgb(0xc6, 0x28, 0x28);
const JINGGA: Color32 = Color32::from_rgb(0xb2, 0x6a, 0x00);
const HIJAU: Color32 = Color32::from_rgb(0x2e, 0x7d, 0x32);
const BIRU: Color32 = Color32::from_rgb(0x1f, 0x6f, 0xeb);
const BIRU_TUA: Color32 = Color32::from_rgb(0x18, 0x49, 0xa9);
const H_BARIS: f32 = 22.0;
const H_KEPALA: f32 = 36.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sumber {
    /// tabel yang dipilih di jendela impor (belum diproses)
    Slot,
    /// tabel mentah dataset ke-i
    Ds(usize),
}

enum Aksi {
    /// sel diubah: (baris, kolom, nilai lama)
    Sel { k: usize, b: Vec<(usize, usize, String)> },
    /// baris dihapus: (indeks, isi, kolom yang pernah diedit)
    Hapus { k: usize, del: Vec<(usize, Vec<String>, Vec<usize>)> },
    /// baris disisipkan
    Sisip { k: usize, at: usize },
}

struct Sunting {
    i: usize,
    c: usize,
    teks: String,
    baru: bool,
    /// isi lama dipilih semua (edit lewat Enter / F2 / klik dua kali)
    semua: bool,
}

pub struct Editor {
    pub sumber: Sumber,
    /// tabel mentah dataset (sumber `Ds`)
    pub raw: Mentah,
    /// objek dataset lama (nm, mode, on, fm) untuk bangun ulang
    dsj: J,
    nm_ds: String,
    k: usize,
    r: HashMap<&'static str, HasilCek>,
    /// kolom yang sudah diedit per baris (sejajar `rows`)
    ed: [Vec<Vec<usize>>; 4],
    view: Vec<usize>,
    sel: (usize, usize),
    rs: BTreeSet<usize>,
    anchor: Option<usize>,
    urut: Option<(usize, bool)>,
    rule: Option<&'static str>,
    undo: Vec<Aksi>,
    pub dirty: bool,
    cari: String,
    hanya: bool,
    edit: Option<Sunting>,
    gulir: bool,
    pub perlu_cek: bool,
    perlu_view: bool,
    lebar: Vec<f32>,
    /// konfirmasi hapus banyak baris
    tanya_hapus: Option<usize>,
    pesan: String,
    /// grid menerima papan ketik
    aktif: bool,
}

fn tabel<'a>(raw: &'a Mentah, sumber: Sumber, slot: &'a [Option<Slot>; 4], k: usize) -> Option<(&'a str, &'a Csv, &'a [String])> {
    match sumber {
        Sumber::Slot => slot[k].as_ref().map(|s| (s.name.as_str(), &s.tb, s.map.as_slice())),
        Sumber::Ds(_) => raw.t[k].as_ref().map(|t| (t.name.as_str(), &t.tb, t.map.as_slice())),
    }
}

fn tabel_mut<'a>(raw: &'a mut Mentah, sumber: Sumber, slot: &'a mut [Option<Slot>; 4], k: usize) -> Option<(&'a mut Csv, &'a mut Vec<String>)> {
    match sumber {
        Sumber::Slot => slot[k].as_mut().map(|s| (&mut s.tb, &mut s.map)),
        Sumber::Ds(_) => raw.t[k].as_mut().map(|t| (&mut t.tb, &mut t.map)),
    }
}

fn ribu(n: usize) -> String {
    oreworks::fmt_ribu(n)
}

impl Editor {
    fn baru(sumber: Sumber, raw: Mentah, dsj: J, nm_ds: String) -> Self {
        Editor {
            sumber,
            raw,
            dsj,
            nm_ds,
            k: 0,
            r: HashMap::new(),
            ed: Default::default(),
            view: Vec::new(),
            sel: (0, 0),
            rs: BTreeSet::new(),
            anchor: None,
            urut: None,
            rule: None,
            undo: Vec::new(),
            dirty: false,
            cari: String::new(),
            hanya: false,
            edit: None,
            gulir: true,
            perlu_cek: true,
            perlu_view: true,
            lebar: Vec::new(),
            tanya_hapus: None,
            pesan: String::new(),
            aktif: true,
        }
    }

    /// `layout`: lebar kolom dari header, nama kategori & 300 baris pertama
    fn atur_lebar(&mut self, tb: &Csv, map: &[String]) {
        self.lebar = tb
            .hd0
            .iter()
            .enumerate()
            .map(|(c, h)| {
                let rn = map.get(c).map(|r| vg::nama_peran(r)).unwrap_or("");
                let mut m = (h.chars().count() as f32).max(rn.chars().count() as f32 * 0.8);
                for r in tb.rows.iter().take(300) {
                    m = m.max(r.get(c).map_or(0, |v| v.chars().count()) as f32);
                }
                (m * 7.0 + 14.0).clamp(58.0, 260.0).round()
            })
            .collect();
    }

    fn ed_sejajar(&mut self, k: usize, n: usize) {
        if self.ed[k].len() != n {
            self.ed[k].resize(n, Vec::new());
        }
    }
}

impl App {
    /// `vgOpen(src, k)`
    pub(crate) fn buka_tabel_bor(&mut self, sumber: Sumber, k: Option<usize>) {
        let (raw, dsj, nm) = match sumber {
            Sumber::Slot => (Mentah::default(), J::Null, String::new()),
            Sumber::Ds(i) => {
                let Some(d) = self.proj.as_ref().and_then(|p| p.dataset.get(i)) else { return };
                let j = match &d.baru {
                    Some(b) => (**b).clone(),
                    None => match self.path.as_ref().and_then(|p| oreworks::format::baca_owproj(p).ok()) {
                        Some(m) => m.bagian.get("dataset").and_then(|x| x.items().get(i).map(V::ke_json)).unwrap_or(J::Null),
                        None => J::Null,
                    },
                };
                match j.get("raw").and_then(Mentah::dari_json) {
                    Some(r) => (r, j, d.nm.clone()),
                    None => {
                        self.pesan = "Belum ada tabel untuk diperiksa.".into();
                        return;
                    }
                }
            }
        };
        let mut e = Editor::baru(sumber, raw, dsj, nm);
        let ada: Vec<usize> = (0..4).filter(|&x| tabel(&e.raw, sumber, &self.bor.slot, x).is_some()).collect();
        if ada.is_empty() {
            self.pesan = "Belum ada tabel untuk diperiksa.".into();
            return;
        }
        self.cek_editor(&mut e);
        e.k = match k.filter(|x| ada.contains(x)) {
            Some(x) => x,
            None => ada.iter().copied().find(|&x| e.r.get(KS[x]).is_some_and(|r| r.iss.iter().any(|q| q.lv == 'E'))).unwrap_or(ada[0]),
        };
        if let Some((_, t, m)) = tabel(&e.raw, sumber, &self.bor.slot, e.k) {
            let (t, m) = (t.clone(), m.to_vec());
            e.atur_lebar(&t, &m);
        }
        self.ted = Some(e);
    }

    /// `revalidate`: validasi ulang semua tabel; slot impor ikut diperbarui
    fn cek_editor(&mut self, e: &mut Editor) {
        let prev = self.id_aktif();
        let t: HashMap<&str, vg::TabelPeta> = (0..4).filter_map(|i| tabel(&e.raw, e.sumber, &self.bor.slot, i).map(|(_, tb, m)| (KS[i], vg::TabelPeta { tb, map: m }))).collect();
        e.r = vg::vg_check(&t, &prev);
        if e.sumber == Sumber::Slot {
            for i in 0..4 {
                let v = e.r.get(KS[i]).map(|o| o.jumlah());
                if let Some(s) = self.bor.slot[i].as_mut() {
                    s.n = s.tb.rows.len();
                    s.err = vg::vg_err(KS[i], &s.map);
                    s.au = s.map.iter().position(|r| r == "au");
                    if let Some(v) = v {
                        s.vs = v;
                    }
                }
            }
        }
        e.perlu_cek = false;
        e.perlu_view = true;
    }

    pub(crate) fn jendela_tabel_bor(&mut self, ctx: &egui::Context) {
        let Some(mut e) = self.ted.take() else { return };
        if e.perlu_cek {
            self.cek_editor(&mut e);
        }
        if e.perlu_view {
            if let Some((_, t, _)) = tabel(&e.raw, e.sumber, &self.bor.slot, e.k) {
                e.view = tb::susun_tampil(t, e.r.get(KS[e.k]), &e.cari, e.hanya, e.rule, e.urut);
                if e.sel.0 >= e.view.len() {
                    e.sel.0 = e.view.len().saturating_sub(1);
                }
            }
            e.perlu_view = false;
        }
        let mut buka = true;
        let mut aksi = Tombol::default();
        let judul_src = match e.sumber {
            Sumber::Slot => "· tabel yang dipilih untuk diimpor (belum diproses)".to_string(),
            Sumber::Ds(_) => format!("· dataset \"{}\"", e.nm_ds),
        };
        let layar = ctx.content_rect();
        egui::Window::new("Validasi & edit tabel")
            .id(egui::Id::unique("vgw"))
            .order(egui::Order::Foreground)
            .open(&mut buka)
            .resizable(true)
            .collapsible(false)
            .default_size([layar.width() * 0.9, layar.height() * 0.82])
            .default_pos(layar.min + Vec2::new(layar.width() * 0.03, layar.height() * 0.05))
            .min_size([640.0, 320.0])
            .show(ctx, |ui| {
                ui.visuals_mut().override_text_color = Some(tema::teks());
                ui.label(egui::RichText::new(judul_src).small().color(tema::redup()));
                self.bilah_editor(ui, &mut e, &mut aksi);
                ui.separator();
                let tinggi = ui.available_height() - 24.0;
                ui.horizontal_top(|ui| {
                    let w = (ui.available_width() - 308.0).max(200.0);
                    let lay = egui::Layout::top_down(egui::Align::LEFT);
                    ui.allocate_ui_with_layout(Vec2::new(w, tinggi), lay, |ui| {
                        ui.set_min_size(Vec2::new(w, tinggi));
                        self.grid_editor(ui, &mut e, &mut aksi);
                    });
                    ui.allocate_ui_with_layout(Vec2::new(300.0, tinggi), lay, |ui| {
                        ui.set_min_size(Vec2::new(300.0, tinggi));
                        ui.set_max_width(300.0);
                        self.sisi_editor(ui, &mut e);
                    });
                });
                self.status_editor(ui, &e);
            });
        if let Some(n) = e.tanya_hapus {
            let mut ya = false;
            let mut batal = false;
            egui::Window::new("Hapus baris").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.label(format!("Hapus {n} baris dari tabel {}?", tb::nama_tabel(KS[e.k])));
                ui.horizontal(|ui| {
                    ya = ui.button("Hapus").clicked();
                    batal = ui.button("Batal").clicked();
                });
            });
            if ya {
                e.tanya_hapus = None;
                self.hapus_baris(&mut e, true);
            } else if batal {
                e.tanya_hapus = None;
            }
        }
        let tutup = self.jalankan_tombol(&mut e, aksi, ctx);
        if tutup {
            return;
        }
        if !buka {
            self.selesai_edit(&mut e);
            if e.sumber == Sumber::Slot {
                self.cek_slot_bor();
            }
            return;
        }
        if self.ted.is_none() {
            self.ted = Some(e);
        }
    }

    fn bilah_editor(&mut self, ui: &mut egui::Ui, e: &mut Editor, a: &mut Tombol) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for i in 0..4 {
                if tabel(&e.raw, e.sumber, &self.bor.slot, i).is_none() {
                    continue;
                }
                let (ne, nw) = e.r.get(KS[i]).map(|r| r.jumlah()).unwrap_or((0, 0));
                let mut job = egui::text::LayoutJob::default();
                let on = i == e.k;
                let fg = if on { Color32::WHITE } else { tema::teks() };
                job.append(tb::nama_tabel(KS[i]), 0.0, egui::TextFormat::simple(FontId::proportional(12.5), fg));
                let lencana = |job: &mut egui::text::LayoutJob, t: String, bg: Color32| {
                    job.append(&format!(" {t} "), 4.0, egui::TextFormat { font_id: FontId::proportional(10.5), color: Color32::WHITE, background: bg, ..Default::default() });
                };
                if ne > 0 {
                    lencana(&mut job, ribu(ne), MERAH);
                }
                if nw > 0 {
                    lencana(&mut job, ribu(nw), Color32::from_rgb(0xe0, 0x9a, 0x00));
                }
                if ne == 0 && nw == 0 {
                    lencana(&mut job, "✔".into(), HIJAU);
                }
                let b = egui::Button::new(job).fill(if on { Color32::from_rgb(0x1f, 0x2d, 0x6b) } else { ui.visuals().widgets.inactive.weak_bg_fill });
                if ui.add(b).clicked() && !on {
                    a.tab = Some(i);
                }
            }
            ui.add_space(6.0);
            let r = ui.add(egui::TextEdit::singleline(&mut e.cari).desired_width(130.0).hint_text("Cari Hole_ID / nilai"));
            if r.changed() {
                e.sel.0 = 0;
                e.perlu_view = true;
                e.gulir = true;
            }
            if ui.checkbox(&mut e.hanya, "Hanya baris bermasalah").changed() {
                e.sel.0 = 0;
                e.perlu_view = true;
                e.gulir = true;
            }
            a.kolom |= ui.button("Kolom…").on_hover_text("Atur kategori tiap kolom").clicked();
            a.sisip |= ui.button("+ Baris").on_hover_text("Sisipkan baris di bawah sel terpilih").clicked();
            a.hapus |= ui.button("Hapus baris").on_hover_text("Hapus baris terpilih (klik nomor baris; Shift+klik = rentang)").clicked();
            a.undo |= ui.button("↶ Batal").on_hover_text("Batalkan edit terakhir (Ctrl+Z)").clicked();
            ui.add_space(10.0);
            a.ekspor |= ui.button("↓ CSV tabel ini").on_hover_text("Ekspor tabel ini ke CSV (header & pemisah asli)").clicked();
            a.ekspor_semua |= ui.button("↓ Semua tabel").on_hover_text("Ekspor semua tabel").clicked();
            a.laporan |= ui.button("↓ Laporan masalah").on_hover_text("Ekspor daftar masalah").clicked();
            let (t, tip) = match e.sumber {
                Sumber::Slot => ("Proses dataset", "Tutup dan proses dataset dengan tabel yang sudah diedit"),
                Sumber::Ds(_) => ("Bangun ulang dataset", "Bangun ulang lubang bor dataset ini dari tabel yang sudah diedit"),
            };
            a.go |= ui.add(egui::Button::new(egui::RichText::new(t).color(Color32::WHITE)).fill(tema::aksen())).on_hover_text(tip).clicked();
        });
        if !e.pesan.is_empty() {
            ui.label(egui::RichText::new(&e.pesan).color(crate::tema::jelas(MERAH)));
        }
    }

    fn status_editor(&self, ui: &mut egui::Ui, e: &Editor) {
        let Some((_, t, _)) = tabel(&e.raw, e.sumber, &self.bor.slot, e.k) else { return };
        let (ne, nw) = e.r.get(KS[e.k]).map(|r| r.jumlah()).unwrap_or((0, 0));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let n = t.rows.len();
            ui.label(format!("{} baris{} · ", ribu(n), if e.view.len() != n { format!(" (tampil {})", ribu(e.view.len())) } else { String::new() }));
            ui.label(egui::RichText::new(format!("{} galat", ribu(ne))).color(crate::tema::jelas(MERAH)));
            ui.label(" · ");
            ui.label(egui::RichText::new(format!("{} peringatan", ribu(nw))).color(crate::tema::jelas(JINGGA)));
            if let Some(&i) = e.view.get(e.sel.0) {
                ui.label(format!(" · baris {}, kolom {}", i + 2, t.hd0.get(e.sel.1).map(String::as_str).unwrap_or("")));
            }
            if !e.rs.is_empty() {
                ui.label(format!(" · {} baris dipilih", e.rs.len()));
            }
            if e.dirty && matches!(e.sumber, Sumber::Ds(_)) {
                ui.label(egui::RichText::new(" · ada perubahan, klik Bangun ulang dataset").strong().color(crate::tema::jelas(BIRU_TUA)));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("Klik dua kali / ketik = edit · Enter = simpan · Esc = batal · Ctrl+V dari Excel · Ctrl+Z = batal").small().color(tema::redup()));
            });
        });
    }

    fn sisi_editor(&mut self, ui: &mut egui::Ui, e: &mut Editor) {
        let Some((_, t, _)) = tabel(&e.raw, e.sumber, &self.bor.slot, e.k) else { return };
        let Some(r) = e.r.get(KS[e.k]) else { return };
        ui.label(egui::RichText::new("Ringkasan (klik = saring)").strong().small());
        let mut rl: Vec<&(&'static str, char, usize)> = r.rule.iter().collect();
        rl.sort_by(|a, b| ((a.1 != 'E') as u8).cmp(&((b.1 != 'E') as u8)).then(b.2.cmp(&a.2)));
        let mut pilih_rule: Option<Option<&'static str>> = None;
        let mut ke: Option<(usize, usize)> = None;
        egui::Frame::new().stroke(Stroke::new(1.0, tema::garis_halus())).inner_margin(4.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("vgrules").max_height(ui.available_height() * 0.38).auto_shrink([false, true]).show(ui, |ui| {
                if rl.is_empty() {
                    ui.label(egui::RichText::new("✔ Tidak ada masalah di tabel ini.").color(crate::tema::jelas(HIJAU)));
                }
                for (k, lv, n) in rl {
                    let mut job = egui::text::LayoutJob::default();
                    job.append(&ribu(*n), 0.0, egui::TextFormat::simple(FontId::proportional(12.0), if *lv == 'E' { MERAH } else { JINGGA }));
                    job.append(k, 6.0, egui::TextFormat::simple(FontId::proportional(12.0), tema::teks()));
                    if ui.add(egui::Button::selectable(e.rule == Some(*k), job).frame_when_inactive(false)).clicked() {
                        pilih_rule = Some(Some(*k));
                    }
                }
                if e.rule.is_some() && ui.link("✕ hapus saringan").clicked() {
                    pilih_rule = Some(None);
                }
            });
        });
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Daftar masalah (klik = ke sel)").strong().small());
        let l: Vec<&vg::Isu> = r.iss.iter().filter(|q| e.rule.is_none_or(|ru| q.rule == ru)).collect();
        const M: usize = 1500;
        egui::Frame::new().stroke(Stroke::new(1.0, tema::garis_halus())).inner_margin(4.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("vgiss").auto_shrink([false, false]).show_rows(ui, 18.0, l.len().min(M) + (l.len() > M) as usize, |ui, rg| {
                for j in rg {
                    if j >= M {
                        ui.label(egui::RichText::new(format!("… {} lainnya (pakai saringan / Ekspor laporan)", ribu(l.len() - M))).small().color(tema::redup()));
                        continue;
                    }
                    let q = l[j];
                    let mut job = egui::text::LayoutJob::default();
                    job.append(if q.lv == 'E' { "G" } else { "P" }, 0.0, egui::TextFormat::simple(FontId::proportional(11.5), if q.lv == 'E' { MERAH } else { JINGGA }));
                    job.append(&format!("Baris {} · {}: {}", q.r + 2, t.hd0.get(q.c).map(String::as_str).unwrap_or(""), q.msg), 5.0, egui::TextFormat::simple(FontId::proportional(11.5), tema::teks()));
                    job.wrap = egui::text::TextWrapping::truncate_at_width(ui.available_width());
                    if ui.add(egui::Button::new(job).frame_when_inactive(false)).on_hover_text(&q.msg).clicked() {
                        ke = Some((q.r, q.c));
                    }
                }
            });
        });
        if let Some(x) = pilih_rule {
            e.rule = x;
            e.sel.0 = 0;
            e.perlu_view = true;
            e.gulir = true;
        }
        if let Some((r, c)) = ke {
            let t = t.clone();
            Self::ke_sel(&t, e, r, c);
        }
    }

    /// `goCell`: saringan dilepas bila baris tidak tampil
    fn ke_sel(t: &Csv, e: &mut Editor, r: usize, c: usize) {
        if !e.view.contains(&r) {
            e.hanya = false;
            e.rule = None;
            e.cari.clear();
            e.view = tb::susun_tampil(t, e.r.get(KS[e.k]), "", false, None, e.urut);
        }
        if let Some(vi) = e.view.iter().position(|&x| x == r) {
            e.sel = (vi, c);
            e.gulir = true;
        }
    }

    fn grid_editor(&mut self, ui: &mut egui::Ui, e: &mut Editor, a: &mut Tombol) {
        // tabel mentah dipinjam terpisah dari status editor selama menggambar
        let raw = std::mem::take(&mut e.raw);
        self.grid_isi(ui, e, a, &raw);
        e.raw = raw;
    }

    fn grid_isi(&mut self, ui: &mut egui::Ui, e: &mut Editor, a: &mut Tombol, raw: &Mentah) {
        let Some((_, t, map)) = tabel(raw, e.sumber, &self.bor.slot, e.k) else { return };
        let nc = t.hd0.len();
        if e.lebar.len() != nc {
            let (tt, mm) = (t.clone(), map.to_vec());
            e.atur_lebar(&tt, &mm);
        }
        let n_baris = t.rows.len();
        e.ed_sejajar(e.k, n_baris);
        let rnw = (((n_baris + 1).to_string().len() * 8 + 14) as f32).max(46.0);
        let lebar = e.lebar.clone();
        let total_w = rnw + lebar.iter().sum::<f32>();
        let total_h = H_KEPALA + e.view.len() as f32 * H_BARIS + 2.0;
        let id = ui.make_persistent_id("vggrid");
        let font = FontId::proportional(12.0);
        let hasil = e.r.get(KS[e.k]);
        let mut klik: Option<(Pos2, egui::Modifiers, bool)> = None;
        let mut fokus_grid = false;
        let mut commit_edit: Option<(bool, i32, i32)> = None; // (simpan, dr, dc)
        egui::Frame::new().stroke(Stroke::new(1.0, Color32::from_rgb(0xb9, 0xc0, 0xcc))).fill(Color32::WHITE).show(ui, |ui| {
            egui::ScrollArea::both().id_salt("vggrid_sc").auto_shrink([false, false]).show_viewport(ui, |ui, vp| {
                let o = ui.max_rect().min;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w.max(vp.width()), total_h.max(vp.height())), Sense::click());
                let o = Pos2::new(rect.min.x.min(o.x), rect.min.y.min(o.y));
                let p = ui.painter().clone();
                let kiri = o.x + vp.min.x;
                let atas = o.y + vp.min.y;
                let v0 = ((vp.min.y) / H_BARIS).floor().max(0.0) as usize;
                let v1 = (((vp.max.y) / H_BARIS).ceil() as usize + 1).min(e.view.len());
                let garis = Stroke::new(1.0, Color32::from_rgb(0xd6, 0xda, 0xe1));
                // x kolom
                let mut xs = Vec::with_capacity(nc + 1);
                let mut x = o.x + rnw;
                for w in &lebar {
                    xs.push(x);
                    x += w;
                }
                xs.push(x);
                let tampak = |c: usize| xs[c + 1] >= kiri + rnw && xs[c] <= o.x + vp.max.x;
                for vi in v0..v1 {
                    let i = e.view[vi];
                    let y = o.y + H_KEPALA + vi as f32 * H_BARIS;
                    let row = &t.rows[i];
                    let edc = &e.ed[e.k][i];
                    for c in (0..nc).filter(|&c| tampak(c)) {
                        let cr = Rect::from_min_max(Pos2::new(xs[c], y), Pos2::new(xs[c + 1], y + H_BARIS));
                        let q = hasil.and_then(|h| h.cell.get(&(i, c)));
                        let bg = match q.map(|q| q.0) {
                            Some('E') => Color32::from_rgb(0xff, 0xd6, 0xd6),
                            Some(_) => Color32::from_rgb(0xff, 0xf0, 0xb8),
                            None => Color32::WHITE,
                        };
                        p.rect_filled(cr, 0.0, bg);
                        if e.rs.contains(&i) {
                            p.rect_filled(cr, 0.0, Color32::from_rgba_unmultiplied(0x1f, 0x6f, 0xeb, 0x1c));
                        }
                        p.rect_stroke(cr, 0.0, garis, egui::StrokeKind::Inside);
                        let editing = e.edit.as_ref().is_some_and(|s| s.i == i && s.c == c);
                        if !editing {
                            if let Some(v) = row.get(c).filter(|v| !v.is_empty()) {
                                let col = if edc.contains(&c) { BIRU_TUA } else { tema::TINTA };
                                p.with_clip_rect(cr.shrink(2.0)).text(Pos2::new(cr.min.x + 4.0, cr.center().y), Align2::LEFT_CENTER, v, font.clone(), col);
                            }
                        }
                        if vi == e.sel.0 && c == e.sel.1 {
                            p.rect_stroke(cr.shrink(1.0), 0.0, Stroke::new(2.0, BIRU), egui::StrokeKind::Inside);
                        }
                    }
                    // nomor baris (lengket di kiri)
                    let rr = Rect::from_min_size(Pos2::new(kiri, y), Vec2::new(rnw, H_BARIS));
                    let (bg, fg) = match hasil.and_then(|h| h.rows.get(&i)) {
                        Some('E') => (MERAH, Color32::WHITE),
                        Some(_) => (Color32::from_rgb(0xe0, 0x9a, 0x00), Color32::WHITE),
                        None => (Color32::from_rgb(0xee, 0xf1, 0xf6), Color32::from_rgb(0x66, 0x70, 0x85)),
                    };
                    p.rect_filled(rr, 0.0, bg);
                    p.rect_stroke(rr, 0.0, garis, egui::StrokeKind::Inside);
                    p.text(Pos2::new(rr.max.x - 4.0, rr.center().y), Align2::RIGHT_CENTER, (i + 2).to_string(), FontId::proportional(11.0), fg);
                }
                // kepala kolom (lengket di atas)
                let kp = Rect::from_min_size(Pos2::new(kiri, atas), Vec2::new(vp.width(), H_KEPALA));
                p.rect_filled(kp, 0.0, Color32::from_rgb(0xee, 0xf1, 0xf6));
                for c in (0..nc).filter(|&c| tampak(c)) {
                    let cr = Rect::from_min_max(Pos2::new(xs[c], atas), Pos2::new(xs[c + 1], atas + H_KEPALA));
                    p.rect_stroke(cr, 0.0, garis, egui::StrokeKind::Inside);
                    let pc = p.with_clip_rect(cr.shrink(2.0));
                    let h = if t.hd0[c].is_empty() { "(tanpa nama)" } else { t.hd0[c].as_str() };
                    let panah = match e.urut {
                        Some((uc, dn)) if uc == c => if dn { " ▼" } else { " ▲" },
                        _ => "",
                    };
                    pc.text(Pos2::new(cr.min.x + 4.0, cr.min.y + 3.0), Align2::LEFT_TOP, format!("{h}{panah}"), FontId::proportional(12.0), Color32::from_rgb(0x1f, 0x2d, 0x6b));
                    pc.text(Pos2::new(cr.min.x + 4.0, cr.min.y + 20.0), Align2::LEFT_TOP, vg::nama_peran(map.get(c).map(String::as_str).unwrap_or("")), FontId::proportional(10.0), Color32::from_rgb(0x66, 0x70, 0x85));
                }
                let rn = Rect::from_min_size(Pos2::new(kiri, atas), Vec2::new(rnw, H_KEPALA));
                p.rect_filled(rn, 0.0, Color32::from_rgb(0xee, 0xf1, 0xf6));
                p.rect_stroke(rn, 0.0, garis, egui::StrokeKind::Inside);
                p.text(rn.center(), Align2::CENTER_CENTER, "#", FontId::proportional(11.0), Color32::from_rgb(0x66, 0x70, 0x85));
                // kotak edit
                if let Some(s) = e.edit.as_mut() {
                    if let (Some(vi), true) = (e.view.iter().position(|&x| x == s.i), s.c < nc) {
                        let y = o.y + H_KEPALA + vi as f32 * H_BARIS;
                        let cr = Rect::from_min_max(Pos2::new(xs[s.c], y), Pos2::new(xs[s.c + 1], y + H_BARIS)).shrink(1.0);
                        let tid = id.with("ed");
                        ui.input_mut(|inp| {
                            if inp.consume_key(egui::Modifiers::NONE, Key::Tab) {
                                commit_edit = Some((true, 0, 1));
                            } else if inp.consume_key(egui::Modifiers::SHIFT, Key::Tab) {
                                commit_edit = Some((true, 0, -1));
                            }
                        });
                        if s.baru {
                            // fokus & kursor diatur sebelum kotak digambar agar ketikan berikutnya tidak hilang
                            ui.memory_mut(|m| m.request_focus(tid));
                            let mut st = egui::TextEdit::load_state(ui.ctx(), tid).unwrap_or_default();
                            let n = s.teks.chars().count();
                            let r = if s.semua { egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(n)) } else { egui::text::CCursorRange::one(egui::text::CCursor::new(n)) };
                            st.cursor.set_char_range(Some(r));
                            st.store(ui.ctx(), tid);
                        }
                        let r = ui.put(cr, egui::TextEdit::singleline(&mut s.teks).id(tid).frame(egui::Frame::NONE).font(font.clone()).margin(Vec2::new(3.0, 2.0)).background_color(Color32::WHITE).text_color(tema::TINTA));
                        if s.baru {
                            s.baru = false;
                        } else if r.lost_focus() && commit_edit.is_none() {
                            let (enter, esc, shift) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape), i.modifiers.shift));
                            commit_edit = Some(if esc { (false, 0, 0) } else if enter { (true, if shift { -1 } else { 1 }, 0) } else { (true, 0, 0) });
                        }
                    } else {
                        commit_edit = Some((true, 0, 0));
                    }
                }
                if e.gulir {
                    if !e.view.is_empty() && e.sel.1 < nc {
                        let y = o.y + H_KEPALA + e.sel.0 as f32 * H_BARIS;
                        let cr = Rect::from_min_max(Pos2::new(xs[e.sel.1] - rnw, y - H_KEPALA), Pos2::new(xs[e.sel.1 + 1], y + H_BARIS));
                        ui.scroll_to_rect(cr, None);
                    } else {
                        ui.scroll_to_rect(Rect::from_min_size(o, Vec2::splat(1.0)), None);
                    }
                    e.gulir = false;
                }
                // tooltip isu sel
                if let Some(hp) = resp.hover_pos() {
                    if hp.y > atas + H_KEPALA && hp.x > kiri + rnw {
                        let vi = ((hp.y - o.y - H_KEPALA) / H_BARIS).floor() as usize;
                        let c = xs.windows(2).position(|w| hp.x >= w[0] && hp.x < w[1]);
                        if let (Some(&i), Some(c)) = (e.view.get(vi), c) {
                            let tip = match hasil.and_then(|h| h.cell.get(&(i, c))) {
                                Some(q) => Some(q.1.join("\n")),
                                None => t.rows[i].get(c).filter(|v| v.chars().count() > 12).cloned(),
                            };
                            if let Some(tip) = tip {
                                resp.clone().on_hover_text_at_pointer(tip);
                            }
                        }
                    }
                }
                if resp.clicked() || resp.double_clicked() {
                    if let Some(pp) = resp.interact_pointer_pos() {
                        klik = Some((pp, ui.input(|i| i.modifiers), resp.double_clicked()));
                    }
                }
                // pemetaan posisi → sel dipakai di luar closure
                if let Some((pp, m, dbl)) = klik {
                    fokus_grid = true;
                    if pp.y < atas + H_KEPALA {
                        if let Some(c) = xs.windows(2).position(|w| pp.x >= w[0] && pp.x < w[1]).filter(|_| pp.x > kiri + rnw) {
                            a.urut = Some(c);
                        }
                    } else {
                        let vi = ((pp.y - o.y - H_KEPALA) / H_BARIS).floor() as usize;
                        if vi < e.view.len() {
                            if pp.x < kiri + rnw {
                                a.pilih_baris = Some((vi, m));
                            } else if let Some(c) = xs.windows(2).position(|w| pp.x >= w[0] && pp.x < w[1]) {
                                a.pilih_sel = Some((vi, c, dbl));
                            }
                        }
                    }
                }
                // grid aktif sejak diklik sampai klik di luarnya; widget lain yang fokus (kotak cari) didahulukan
                if fokus_grid {
                    e.aktif = true;
                    ui.memory_mut(|m| {
                        if let Some(f) = m.focused() {
                            m.surrender_focus(f);
                        }
                    });
                } else if ui.input(|i| i.pointer.any_pressed()) && !resp.hovered() {
                    e.aktif = false;
                }
                a.fokus = e.aktif && ui.memory(|m| m.focused().is_none());
                a.hal = ((vp.height() - H_KEPALA) / H_BARIS).floor().max(2.0) as i32 - 1;
            });
        });
        if let Some(c) = commit_edit {
            a.commit = Some(c);
        }
    }

    /// Simpan isian sel yang sedang diedit (`commit`)
    fn selesai_edit(&mut self, e: &mut Editor) {
        if let Some(s) = e.edit.take() {
            self.setel_sel(e, &[(s.i, s.c, s.teks)]);
        }
    }

    /// `setCell` untuk beberapa sel sekaligus → satu langkah batal. `true` = ada yang berubah.
    fn setel_sel(&mut self, e: &mut Editor, sel: &[(usize, usize, String)]) -> bool {
        let k = e.k;
        let Some((t, _)) = tabel_mut(&mut e.raw, e.sumber, &mut self.bor.slot, k) else { return false };
        let n = t.rows.len();
        if e.ed[k].len() != n {
            e.ed[k].resize(n, Vec::new());
        }
        let mut b = Vec::new();
        for (i, c, v) in sel {
            let Some(row) = t.rows.get_mut(*i) else { continue };
            while row.len() <= *c {
                row.push(String::new());
            }
            if row[*c] == *v {
                continue;
            }
            b.push((*i, *c, std::mem::replace(&mut row[*c], v.clone())));
            if !e.ed[k][*i].contains(c) {
                e.ed[k][*i].push(*c);
            }
        }
        if b.is_empty() {
            return false;
        }
        e.undo.push(Aksi::Sel { k, b });
        e.dirty = true;
        e.perlu_cek = true;
        true
    }

    fn hapus_baris(&mut self, e: &mut Editor, yakin: bool) {
        let k = e.k;
        let mut rs: Vec<usize> = e.rs.iter().copied().collect();
        if rs.is_empty() {
            if let Some(&i) = e.view.get(e.sel.0) {
                rs.push(i);
            }
        }
        if rs.is_empty() {
            return;
        }
        if rs.len() > 1 && !yakin {
            e.tanya_hapus = Some(rs.len());
            return;
        }
        let Some((t, _)) = tabel_mut(&mut e.raw, e.sumber, &mut self.bor.slot, k) else { return };
        let n = t.rows.len();
        e.ed[k].resize(n, Vec::new());
        rs.sort_unstable_by(|a, b| b.cmp(a));
        let del: Vec<(usize, Vec<String>, Vec<usize>)> = rs.iter().filter(|&&i| i < n).map(|&i| (i, t.rows.remove(i), e.ed[k].remove(i))).collect();
        let m = del.len();
        e.undo.push(Aksi::Hapus { k, del });
        e.rs.clear();
        e.dirty = true;
        e.perlu_cek = true;
        self.pesan = format!("{m} baris dihapus · Ctrl+Z untuk membatalkan");
    }

    fn batal(&mut self, e: &mut Editor) {
        let Some(u) = e.undo.pop() else {
            self.pesan = "Tidak ada edit untuk dibatalkan.".into();
            return;
        };
        let k = match &u {
            Aksi::Sel { k, .. } | Aksi::Hapus { k, .. } | Aksi::Sisip { k, .. } => *k,
        };
        let Some((t, _)) = tabel_mut(&mut e.raw, e.sumber, &mut self.bor.slot, k) else { return };
        e.ed[k].resize(t.rows.len(), Vec::new());
        match u {
            Aksi::Sel { b, .. } => {
                for (i, c, old) in b.into_iter().rev() {
                    if let Some(x) = t.rows.get_mut(i).and_then(|r| r.get_mut(c)) {
                        *x = old;
                    }
                }
            }
            Aksi::Hapus { mut del, .. } => {
                del.sort_by_key(|d| d.0);
                for (i, r, ed) in del {
                    let i = i.min(t.rows.len());
                    t.rows.insert(i, r);
                    e.ed[k].insert(i, ed);
                }
            }
            Aksi::Sisip { at, .. } => {
                if at < t.rows.len() {
                    t.rows.remove(at);
                    e.ed[k].remove(at);
                }
            }
        }
        if e.k != k {
            e.k = k;
            e.lebar.clear();
        }
        e.dirty = true;
        e.perlu_cek = true;
    }

    fn jalankan_tombol(&mut self, e: &mut Editor, a: Tombol, ctx: &egui::Context) -> bool {
        let mut tutup = false;
        if let Some((simpan, dr, dc)) = a.commit {
            if simpan {
                self.selesai_edit(e);
            } else {
                e.edit = None;
            }
            gerak(e, dr, dc, self.n_kolom(e));
        }
        if let Some(i) = a.tab {
            self.selesai_edit(e);
            e.k = i;
            e.sel = (0, 0);
            e.rs.clear();
            e.urut = None;
            e.rule = None;
            e.lebar.clear();
            e.perlu_view = true;
            e.gulir = true;
        }
        if let Some(c) = a.urut {
            self.selesai_edit(e);
            e.urut = match e.urut {
                Some((uc, dn)) if uc == c => if dn { None } else { Some((c, true)) },
                _ => Some((c, false)),
            };
            e.perlu_view = true;
        }
        if let Some((vi, m)) = a.pilih_baris {
            self.selesai_edit(e);
            let i = e.view[vi];
            if m.shift && e.anchor.is_some() {
                let an = e.anchor.unwrap();
                let (x, y) = (an.min(vi), an.max(vi));
                if !m.command {
                    e.rs.clear();
                }
                for v in x..=y {
                    e.rs.insert(e.view[v]);
                }
            } else if m.command {
                if !e.rs.remove(&i) {
                    e.rs.insert(i);
                }
                e.anchor = Some(vi);
            } else {
                e.rs.clear();
                e.rs.insert(i);
                e.anchor = Some(vi);
            }
            e.sel.0 = vi;
        }
        if let Some((vi, c, dbl)) = a.pilih_sel {
            if e.edit.as_ref().is_some_and(|s| Some(&s.i) == e.view.get(vi) && s.c == c) {
                // klik di kotak edit
            } else {
                self.selesai_edit(e);
                e.rs.clear();
                e.sel = (vi, c);
                if dbl {
                    self.mulai_edit(e, None);
                }
            }
        }
        if a.fokus && e.edit.is_none() && a.commit.is_none() {
            self.tombol_grid(e, ctx, a.hal);
        }
        if a.kolom {
            self.selesai_edit(e);
            if let Some((_, _, m)) = tabel(&e.raw, e.sumber, &self.bor.slot, e.k) {
                self.bor.kolom = Some(crate::ui_bor::DialogKolom { slot: e.k, m: m.to_vec(), konfirmasi: false, ds: matches!(e.sumber, Sumber::Ds(_)) });
            }
        }
        if a.sisip {
            self.selesai_edit(e);
            let k = e.k;
            let cur = e.view.get(e.sel.0).copied();
            let (sumber, raw, slot) = (e.sumber, &mut e.raw, &mut self.bor.slot);
            let ok = match sumber {
                Sumber::Slot => slot[k].as_mut().map(|s| {
                    let mut t = tb::Tabel { name: String::new(), tb: std::mem::replace(&mut s.tb, Csv { sep: ',', hd0: vec![], hd: vec![], rows: vec![] }), map: std::mem::take(&mut s.map) };
                    let r = tb::sisip_baris(&mut t, cur);
                    s.tb = t.tb;
                    s.map = t.map;
                    (r, s.tb.hd0.len(), s.tb.rows.len())
                }),
                Sumber::Ds(_) => raw.t[k].as_mut().map(|t| {
                    let r = tb::sisip_baris(t, cur);
                    (r, t.tb.hd0.len(), t.tb.rows.len())
                }),
            };
            if let Some(((at, c), nc, n)) = ok {
                e.ed[k].resize(n - 1, Vec::new());
                e.ed[k].insert(at, (0..nc).collect());
                e.undo.push(Aksi::Sisip { k, at });
                e.urut = None;
                e.rule = None;
                e.hanya = false;
                e.cari.clear();
                e.dirty = true;
                self.cek_editor(e);
                if let Some((_, t, _)) = tabel(&e.raw, e.sumber, &self.bor.slot, k) {
                    e.view = tb::susun_tampil(t, e.r.get(KS[k]), "", false, None, None);
                    let t = t.clone();
                    Self::ke_sel(&t, e, at, c);
                }
            }
        }
        if a.hapus {
            self.selesai_edit(e);
            self.hapus_baris(e, false);
        }
        if a.undo {
            self.selesai_edit(e);
            self.batal(e);
        }
        if a.ekspor || a.ekspor_semua || a.laporan {
            self.selesai_edit(e);
            self.ekspor_tabel(e, a.ekspor, a.ekspor_semua, a.laporan);
        }
        if a.go {
            self.selesai_edit(e);
            if e.perlu_cek {
                self.cek_editor(e);
            }
            match e.sumber {
                Sumber::Slot => {
                    // jendela ditutup, dataset diproses dengan tabel yang sudah diedit
                    self.cek_slot_bor();
                    self.bor.buka = true;
                    self.proses_bor(ctx);
                    tutup = true;
                }
                Sumber::Ds(i) => self.bangun_ulang_ds(e, i),
            }
        }
        if e.perlu_cek {
            self.cek_editor(e);
        }
        tutup
    }

    fn n_kolom(&self, e: &Editor) -> usize {
        tabel(&e.raw, e.sumber, &self.bor.slot, e.k).map_or(0, |t| t.1.hd0.len())
    }

    fn mulai_edit(&mut self, e: &mut Editor, awal: Option<String>) {
        let Some(&i) = e.view.get(e.sel.0) else { return };
        let Some((_, t, _)) = tabel(&e.raw, e.sumber, &self.bor.slot, e.k) else { return };
        let semua = awal.is_none();
        let teks = awal.unwrap_or_else(|| t.rows[i].get(e.sel.1).cloned().unwrap_or_default());
        e.edit = Some(Sunting { i, c: e.sel.1, teks, baru: true, semua });
    }

    /// Papan ketik grid (`keydown` / `copy` / `paste` HTML)
    fn tombol_grid(&mut self, e: &mut Editor, ctx: &egui::Context, hal: i32) {
        let ev: Vec<egui::Event> = ctx.input_mut(|i| {
            // Tab dipakai grid, bukan pindah fokus widget
            let ev = i.events.clone();
            i.consume_key(egui::Modifiers::NONE, Key::Tab);
            i.consume_key(egui::Modifiers::SHIFT, Key::Tab);
            ev
        });
        let nc = self.n_kolom(e);
        for x in ev {
            match x {
                egui::Event::Key { key, pressed: true, modifiers: m, .. } => {
                    if m.command && key == Key::Z {
                        self.batal(e);
                        continue;
                    }
                    if m.command || m.alt {
                        continue;
                    }
                    match key {
                        Key::ArrowDown => gerak(e, 1, 0, nc),
                        Key::ArrowUp => gerak(e, -1, 0, nc),
                        Key::ArrowRight => gerak(e, 0, 1, nc),
                        Key::Tab if !m.shift => gerak(e, 0, 1, nc),
                        Key::ArrowLeft => gerak(e, 0, -1, nc),
                        Key::Tab => gerak(e, 0, -1, nc),
                        Key::PageDown => gerak(e, hal, 0, nc),
                        Key::PageUp => gerak(e, -hal, 0, nc),
                        Key::Home => {
                            e.sel.1 = 0;
                            gerak(e, 0, 0, nc);
                        }
                        Key::End => {
                            e.sel.1 = nc.saturating_sub(1);
                            gerak(e, 0, 0, nc);
                        }
                        Key::Enter | Key::F2 => self.mulai_edit(e, None),
                        Key::Delete => {
                            if !e.rs.is_empty() {
                                self.hapus_baris(e, false);
                            } else if let Some(&i) = e.view.get(e.sel.0) {
                                let c = e.sel.1;
                                self.setel_sel(e, &[(i, c, String::new())]);
                            }
                        }
                        Key::Backspace => self.mulai_edit(e, Some(String::new())),
                        _ => {}
                    }
                    if e.edit.is_some() {
                        break;
                    }
                }
                egui::Event::Text(s) if !s.is_empty() => {
                    self.mulai_edit(e, Some(s));
                    break;
                }
                egui::Event::Copy => {
                    if let Some((_, t, _)) = tabel(&e.raw, e.sumber, &self.bor.slot, e.k) {
                        let txt = if !e.rs.is_empty() {
                            e.rs.iter().filter_map(|&i| t.rows.get(i)).map(|r| r.join("\t")).collect::<Vec<_>>().join("\n")
                        } else {
                            e.view.get(e.sel.0).and_then(|&i| t.rows[i].get(e.sel.1)).cloned().unwrap_or_default()
                        };
                        ctx.copy_text(txt);
                    }
                }
                egui::Event::Paste(s) => {
                    let txt = s.replace('\r', "");
                    let txt = txt.strip_suffix('\n').unwrap_or(&txt);
                    if txt.is_empty() || e.view.is_empty() {
                        continue;
                    }
                    let mut sel = Vec::new();
                    for (dr, l) in txt.split('\n').enumerate() {
                        let Some(&i) = e.view.get(e.sel.0 + dr) else { break };
                        for (dc, v) in l.split('\t').enumerate() {
                            let c = e.sel.1 + dc;
                            if c < nc {
                                sel.push((i, c, v.trim().to_string()));
                            }
                        }
                    }
                    let n = sel.len();
                    if self.setel_sel(e, &sel) {
                        self.pesan = format!("{n} sel ditempel.");
                    }
                }
                _ => {}
            }
        }
    }

    fn ekspor_tabel(&mut self, e: &Editor, ini: bool, semua: bool, lap: bool) {
        let uji = std::env::var_os("OW_UJI_EKSPOR").map(std::path::PathBuf::from);
        let tulis = |nama: &str, isi: &str, dir: Option<&std::path::Path>| -> Option<String> {
            let t = match (&uji, dir) {
                (Some(d), _) => Some(d.join(nama)),
                (None, Some(d)) => Some(d.join(nama)),
                (None, None) => rfd::FileDialog::new().set_file_name(nama).add_filter("CSV", &["csv"]).save_file(),
            }?;
            Some(match std::fs::write(&t, format!("\u{feff}{isi}")) {
                Ok(()) => format!("Tersimpan: {}", t.display()),
                Err(er) => format!("Gagal menulis {}: {er}", t.display()),
            })
        };
        if ini {
            if let Some((nm, t, _)) = tabel(&e.raw, e.sumber, &self.bor.slot, e.k) {
                if let Some(m) = tulis(&format!("{}_valid.csv", tb::dasar(nm)), &tb::ke_csv(t), None) {
                    self.pesan = m;
                }
            }
        }
        if semua {
            let dir = if uji.is_some() { None } else { rfd::FileDialog::new().set_title("Folder ekspor semua tabel").pick_folder() };
            if uji.is_some() || dir.is_some() {
                let mut n = 0;
                for k in 0..4 {
                    if let Some((nm, t, _)) = tabel(&e.raw, e.sumber, &self.bor.slot, k) {
                        tulis(&format!("{}_valid.csv", tb::dasar(nm)), &tb::ke_csv(t), dir.as_deref());
                        n += 1;
                    }
                }
                self.pesan = format!("{n} tabel diekspor.");
            }
        }
        if lap {
            let t: [Option<tb::Tabel>; 4] = std::array::from_fn(|k| tabel(&e.raw, e.sumber, &self.bor.slot, k).map(|(n, t, m)| tb::Tabel { name: n.to_string(), tb: t.clone(), map: m.to_vec() }));
            let nm = match e.sumber {
                Sumber::Ds(_) => Some(e.nm_ds.as_str()),
                Sumber::Slot => None,
            };
            if let Some(m) = tulis(&tb::nama_laporan(nm), &tb::laporan(&t, &e.r), None) {
                self.pesan = m;
            }
        }
    }

    /// Tombol "Bangun ulang dataset"
    fn bangun_ulang_ds(&mut self, e: &mut Editor, i: usize) {
        let prev = self.lubang_lama(Some(i));
        let Some(origin) = self.proj.as_ref().map(|p| p.origin) else { return };
        match tb::bangun_ulang(&e.dsj, &e.raw, origin, &prev) {
            Err(m) => {
                e.pesan = m.clone();
                rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Bangun ulang dataset").set_description(m).show();
            }
            Ok(mut j) => {
                let on = self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(true);
                j["on"] = J::Bool(on);
                let mut ds = dataset_dari(&V::dari_json(&j), origin);
                let n = ds.lubang.len();
                ds.baru = Some(Arc::new(j.clone()));
                let Some(arc) = self.proj.as_mut() else { return };
                let p = Arc::make_mut(arc);
                if i >= p.dataset.len() {
                    return;
                }
                p.dataset[i] = ds;
                if i < self.tersimpan.n_dataset {
                    self.ds_ganti.insert(i);
                }
                let l = &p.lap;
                self.kp_jumlah = l
                    .kampanye
                    .list
                    .iter()
                    .map(|c| p.dataset.iter().filter(|d| !d.pemetaan).flat_map(|d| d.lubang.iter()).filter(|h| l.kampanye.anggota(c, h, 0)).count())
                    .collect();
                e.dsj = j;
                e.dirty = false;
                e.pesan.clear();
                self.kotor = true;
                self.pesan = format!("Dataset \"{}\" dibangun ulang: {} lubang.", e.nm_ds, ribu(n));
            }
        }
    }
}

fn gerak(e: &mut Editor, dr: i32, dc: i32, nc: usize) {
    let nv = e.view.len() as i32;
    e.sel.0 = (e.sel.0 as i32 + dr).clamp(0, (nv - 1).max(0)) as usize;
    e.sel.1 = (e.sel.1 as i32 + dc).clamp(0, (nc as i32 - 1).max(0)) as usize;
    e.gulir = true;
}

#[derive(Default)]
struct Tombol {
    tab: Option<usize>,
    kolom: bool,
    sisip: bool,
    hapus: bool,
    undo: bool,
    ekspor: bool,
    ekspor_semua: bool,
    laporan: bool,
    go: bool,
    urut: Option<usize>,
    pilih_baris: Option<(usize, egui::Modifiers)>,
    pilih_sel: Option<(usize, usize, bool)>,
    commit: Option<(bool, i32, i32)>,
    fokus: bool,
    hal: i32,
}
