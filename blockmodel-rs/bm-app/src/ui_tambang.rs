//! Node As-Mined dan Register: isi pohon, panel Properti, gambar di plan, jendela laporan periode, dan bilah mode kerja.
use crate::bahasa::tr;
use crate::rapi::penjelas;
use crate::pohon::{Menu, Simpul, butir};
use crate::tambang::{LETAK, Rinci, UNGU, jumlah, letak_z, mode_dari};
use crate::ui_blok::{angka, id as angka_id, isi_elemen, warna};
use crate::ui_dig::{angka_boleh, catatan, kode, nama_rl, pilih_teks, teks_tunda};
use crate::{App, tema};
use bm_core::asmined::hitung::sg_teks;
use bm_core::asmined::kunci::{self as kunci_am, Periode, Saring};
use bm_core::asmined::periode::{Grup, Rentang};
use bm_core::asmined::register::{Konteks, Rekap, cara_teks, f, tanggal_teks};
use bm_core::asmined::sampel::{Cara, Isi};
use bm_core::asmined::{Atap, Kelas, Param, Register, Tujuan};
use bm_core::js;
use bm_core::pilih::rgb;
use bm_core::strdb::sama;
use bm_core::tonase::fmt;
use bm_core::xlsx::Status;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, vec2};

const SHIFT: [(&str, &str); 2] = [("DS", "DS · Siang"), ("NS", "NS · Malam")];
const HIJAU: Color32 = Color32::from_rgb(0x2f, 0x9e, 0x44);

fn awas(ui: &mut egui::Ui, t: impl Into<String>) {
    ui.add(egui::Label::new(egui::RichText::new(tr(t)).small().color(tema::awas())).wrap());
}
pub fn pilihan<T: PartialEq + Copy>(ui: &mut egui::Ui, id: &str, v: &mut T, l: &[(T, &str)], lebar: f32) {
    let t = l.iter().find(|x| x.0 == *v).map_or("", |x| x.1);
    egui::ComboBox::from_id_salt(id).selected_text(tr(t)).width(lebar).show_ui(ui, |ui| {
        for (x, n) in l {
            ui.selectable_value(v, *x, tr(*n));
        }
    });
}
fn shift(ui: &mut egui::Ui, id: &str, v: &mut String) -> bool {
    let mut k = usize::from(v == "NS");
    let lama = k;
    pilihan(ui, id, &mut k, &[(0, SHIFT[0].1), (1, SHIFT[1].1)], 90.0);
    let ubah = k != lama;
    if ubah {
        *v = SHIFT[k].0.into();
    }
    ubah
}
/// Isian tanggal TTTT-BB-HH; tanggal yang tidak ada di kalender ditolak
pub fn tanggal(ui: &mut egui::Ui, id: &str, v: &mut String) -> bool {
    let mut t = v.clone();
    if !teks_tunda(ui, id, &mut t, "TTTT-BB-HH", 86.0) || !(t.is_empty() || tanggal_sah(&t)) {
        return false;
    }
    *v = t;
    true
}
pub fn tanggal_sah(t: &str) -> bool {
    let p: Vec<&str> = t.split('-').collect();
    let n = |i: usize, k: usize| p.get(i).filter(|q| q.len() == k && q.bytes().all(|b| b.is_ascii_digit())).and_then(|q| q.parse::<u32>().ok());
    let (Some(a), Some(b), Some(h), 3) = (n(0, 4), n(1, 2), n(2, 2), p.len()) else { return false };
    let kabisat = a % 4 == 0 && (a % 100 != 0 || a % 400 == 0);
    let hari = match b {
        2 => 28 + kabisat as u32,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=hari).contains(&h)
}
fn ton_kadar(t: f64, g: f64) -> String {
    format!("{} t @ {}", angka_id(t, 0), f(g, 2))
}

impl App {
    // ---------- pohon ----------
    /// Flitch yang punya dig block atau poligon as-mined, dari atas ke bawah
    fn flitch_tambang(&self) -> Vec<[f64; 2]> {
        let mut l = self.tb.am.data.flitch();
        for (b, _) in self.flitch_semua() {
            if !l.iter().any(|q| sama(*q, b)) {
                l.push(b);
            }
        }
        l.sort_by(|a, b| b[0].total_cmp(&a[0]).then(b[1].total_cmp(&a[1])));
        l
    }
    /// Ton, kadar, dan banyaknya dig block flitch `b`
    fn ton_rencana(&self, b: [f64; 2]) -> Option<(usize, f64, f64)> {
        let r = self.dig.rekap.as_ref()?;
        let it = &r.semua.iter().find(|x| sama(x.0, b))?.1;
        let g = bm_core::tonase::Gabung::dari(it.iter());
        (g.n > 0).then(|| (g.n, g.ton, g.kadar_ton()))
    }
    fn rinci_di(&self, b: [f64; 2]) -> Vec<&Rinci> {
        self.tb.rinci.iter().filter(|r| sama(r.b, b)).collect()
    }
    /// Selisih aktual terhadap rencana, persen; hanya bila semua poligon aktif flitch itu sudah dihitung
    fn beda_rencana(&self, b: [f64; 2]) -> Option<String> {
        let (_, t, _) = self.ton_rencana(b)?;
        let (n, a, _) = jumlah(self.rinci_di(b));
        (n > 0 && t > 0.0).then(|| format!("Δ {}{}%", if a >= t { "+" } else { "" }, js::to_fixed((a / t - 1.0) * 100.0, 0)))
    }
    fn menu_poligon(r: &Rinci) -> Vec<Menu> {
        let (a, b, c) = (r.id.clone(), r.id.clone(), r.id.clone());
        vec![
            butir("Buka di Register poligon as-mined", move |x| x.buka_poligon(&a)),
            butir("Edit bentuk…", move |x| x.edit_poligon(&b)),
            Menu::Garis,
            butir("Hapus poligon as-mined…", move |x| x.tanya_hapus_poligon(&c)),
        ]
    }
    pub fn simpul_poligon(r: &Rinci, id: String) -> Simpul {
        let k = if r.ada { format!("{} t", angka_id(r.ton, 0)) } else { "belum dihitung".into() };
        Simpul::baru(id, &r.kode).ket(k).redup(!r.aktif).menu(Self::menu_poligon(r))
    }
    pub fn buka_poligon(&mut self, id: &str) {
        self.pilih = "reg.1".into();
        self.tb.sorot = id.into();
    }
    pub fn simpul_am(&self, s: Simpul) -> Simpul {
        if self.v.blok.is_none() {
            return s.anak(vec![]);
        }
        let t = &self.tb;
        let n = t.rinci.iter().filter(|r| r.ada).count();
        let d = &t.am.data;
        let titik = d.lantai.len() + d.atap.len();
        let mut anak = vec![
            Simpul::baru("am.1", "Setup register, model & kelas"),
            Simpul::baru("am.2", "Sampel (collar / assay)").ket(if t.sampel.lubang.is_empty() { String::new() } else { format!("{} lubang", js::ribuan(t.sampel.lubang.len())) }),
            Simpul::baru("am.3", "Flitch, poligon, lantai & atap").ket(if titik > 0 { format!("{} titik", js::ribuan(titik)) } else { String::new() }),
            Simpul::baru("am.4", "Parameter estimasi"),
        ];
        let l = self.flitch_tambang();
        if !l.is_empty() {
            let kids = l
                .iter()
                .map(|&b| {
                    let (id, p) = (format!("am.fl.{}", kode(b)), self.rinci_di(b));
                    let (nh, ton, kadar) = jumlah(p.iter().copied());
                    let beda = self.beda_rencana(b);
                    let r = self.ton_rencana(b).map_or("belum ada dig block".into(), |(_, t, g)| ton_kadar(t, g));
                    let a = if p.is_empty() {
                        "belum ada poligon".into()
                    } else if nh == 0 {
                        "belum dihitung".into()
                    } else {
                        ton_kadar(ton, kadar)
                    };
                    let mut m = vec![butir("Buka flitch ini (Penampang 2D)", move |a| a.buka_flitch(b))];
                    if !p.is_empty() {
                        m.extend([Menu::Garis, butir("Hapus semua poligon as-mined di flitch ini…", move |a| a.tanya_hapus_poligon_flitch(b))]);
                    }
                    let pol = p.iter().map(|r| Self::simpul_poligon(r, format!("{id}.a.{}", r.id))).collect();
                    Simpul::baru(&id, nama_rl(b))
                        .ket(beda.unwrap_or(if p.is_empty() { "rencana".into() } else { format!("{} pol", p.len()) }))
                        .menu(vec![butir("Buka flitch ini (Penampang 2D)", move |a| a.buka_flitch(b)), butir("Hitung flitch ini", move |a| a.hitung_flitch(b))])
                        .anak(vec![Simpul::baru(format!("{id}.r"), "Rencana (dig block)").ket(r), Simpul::baru(format!("{id}.a"), "Aktual (as-mined)").ket(a).menu(m).anak(pol)])
                })
                .collect();
            anak.push(Simpul::baru("am.fl", format!("Per flitch ({})", l.len())).anak(kids));
        }
        s.ket(if t.rinci.is_empty() { String::new() } else { format!("{n}/{} poligon", t.rinci.len()) }).centang(t.tampil, |a, on| a.tb.tampil = on).anak(anak)
    }
    pub fn simpul_reg(&self, s: Simpul) -> Simpul {
        if self.v.blok.is_none() {
            return s;
        }
        let t = &self.tb;
        let l = t.am.data.flitch();
        let belum = self.belum_dihitung().len();
        let rp = |r: Rentang, n: &str| butir(n, move |a| a.buka_periode(Some(r)));
        let fl = l
            .iter()
            .map(|&b| {
                let p = self.rinci_di(b);
                let (n, ton, g) = jumlah(p.iter().copied());
                let ket = if n > 0 { format!("{} pol · {}", p.len(), ton_kadar(ton, g)) } else { format!("{} pol", p.len()) };
                Simpul::baru(format!("reg.fl.{}", kode(b)), nama_rl(b)).ket(ket).menu(vec![butir("Buka flitch ini (Penampang 2D)", move |a| a.buka_flitch(b)), butir("Hitung flitch ini", move |a| a.hitung_flitch(b))])
            })
            .collect();
        let mut anak = vec![Simpul::baru("reg.1", "Register poligon")];
        if !l.is_empty() {
            anak.push(Simpul::baru("reg.fl", format!("Per flitch ({})", l.len())).anak(fl));
        }
        anak.extend([
            Simpul::baru("reg.2", "Layout as-mined"),
            Simpul::baru("reg.db", "Register untuk database"),
            Simpul::baru("reg.3d", "3D hasil kerja").centang(t.tiga_d.on, |a, on| a.setel_3d_hasil(on)),
            Simpul::baru("reg.puz", "Rekap semua flitch").menu(vec![butir("Hitung semua flitch", |a| a.hitung_semua())]),
            Simpul::baru("reg.exp", "Ekspor As-Mined").menu(vec![
                butir("Report rekonsiliasi (PDF)…", |a| a.ekspor_rekon()),
                butir("Block model as-mined (.mdl)…", |a| a.ekspor_mdl()),
                butir("Sub-blok semua flitch (CSV)…", |a| a.ekspor_tambang(|h| h.gabungan_csv().map(|c| vec![c]))),
                butir("Kirim register ke Excel…", |a| a.pilih = "reg.db".into()),
            ]),
            Simpul::baru("reg.prd", "Laporan periode").ket(if belum > 0 { format!("{belum} flitch belum dihitung") } else { String::new() }).menu(vec![
                butir("Buka laporan periode…", |a| a.buka_periode(None)),
                rp(Rentang::Minggu, "Minggu ini"),
                rp(Rentang::MingguLalu, "Minggu lalu"),
                rp(Rentang::Bulan, "Bulan ini"),
                rp(Rentang::BulanLalu, "Bulan lalu"),
                Menu::Garis,
                butir(&format!("Hitung flitch yang belum dihitung ({belum})"), |a| a.hitung_belum()),
                butir("Export CSV…", |a| a.ekspor_periode()),
            ]),
        ]);
        s.menu(vec![
            butir("Kirim register ke Excel…", |a| a.pilih = "reg.db".into()),
            butir("Salin register ke Excel", |a| a.tb.papan = a.salin_register()),
            butir("Register (CSV)…", |a| a.register_csv()),
            Menu::Garis,
            butir("Report rekonsiliasi (PDF)…", |a| a.ekspor_rekon()),
            butir("Rekonsiliasi (CSV)…", |a| a.ekspor_tambang(|h| (!h.hasil.is_empty()).then(|| vec![h.rekon_csv()]))),
            butir("Block model as-mined (.mdl)…", |a| a.ekspor_mdl()),
        ])
        .anak(anak)
    }

    // ---------- panel ----------
    /// Ubah setelan register dan parameter; `true` = ada yang berubah
    fn atur_tambang(&mut self, ui: &mut egui::Ui, f: impl FnOnce(&mut Self, &mut egui::Ui, &mut Register, &mut Param)) -> bool {
        let (r0, p0) = (self.tb.am.reg.clone(), self.tb.am.par.clone());
        let (mut r, mut p) = (r0.clone(), p0.clone());
        f(self, ui, &mut r, &mut p);
        let ubah = r != r0 || p != p0;
        if ubah {
            (self.tb.am.reg, self.tb.am.par) = (r, p);
            self.tambang_berubah();
        }
        ubah
    }
    fn kolom_angka(&self) -> Vec<String> {
        self.v.model().map(|m| m.num.keys().cloned().collect()).unwrap_or_default()
    }
    fn tanpa_model(&self, ui: &mut egui::Ui) -> bool {
        if self.v.blok.is_none() {
            catatan(ui, "Buka block model resmi (file .mdl Surpac atau CSV) dulu. As-mined dihitung dari bloknya.");
        }
        self.v.blok.is_none()
    }
    /// Kemajuan dan pesan hitungan
    fn ui_pesan(&self, ui: &mut egui::Ui) {
        if let Some(b) = self.tb.hitung_jalan() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr(format!("Menghitung {}…", nama_rl(b))));
            });
        }
        if !self.tb.pesan.is_empty() {
            if self.tb.pesan_awas { awas(ui, &self.tb.pesan) } else { catatan(ui, &self.tb.pesan) }
        }
    }
    pub fn ui_tambang(&mut self, ui: &mut egui::Ui) {
        if self.tanpa_model(ui) {
            return;
        }
        let id = self.pilih.clone();
        if let Some(r) = id.strip_prefix("am.fl") {
            return self.ui_am_flitch(ui, r);
        }
        match id.as_str() {
            "am.1" => self.ui_setup(ui),
            "am.2" => self.ui_sampel(ui),
            "am.3" => self.ui_poligon(ui),
            "am.4" => self.ui_parameter(ui),
            _ => {
                penjelas(ui, "Urutannya: atur register dan kelas, muat sampel bila ada, buat poligon aktual, periksa parameter, lalu hitung di Register.");
                for (n, t) in [("am.1", "1. Setup register & kelas"), ("am.2", "2. Sampel (boleh dilewati)"), ("am.3", "3. Flitch & poligon aktual"), ("am.4", "4. Parameter estimasi"), ("reg.1", "5. Hitung & register"), ("reg.2", "6. Layout & ekspor"), ("reg.db", "7. Register untuk database")] {
                    if ui.button(tr(t)).clicked() {
                        self.pilih = n.into();
                    }
                }
            }
        }
    }
    fn ui_am_flitch(&mut self, ui: &mut egui::Ui, r: &str) {
        let l = self.flitch_tambang();
        let Some(b) = l.iter().copied().find(|b| r.strip_prefix('.').and_then(|r| r.strip_prefix(&kode(*b))).is_some_and(|s| s.is_empty() || s.starts_with('.'))) else {
            penjelas(ui, "Rencana (dig block) dan aktual (as-mined) tiap flitch.");
            for b in l {
                let t = self.beda_rencana(b).map_or(String::new(), |d| format!(" · {d}"));
                if ui.button(format!("{}{t}", nama_rl(b))).clicked() {
                    self.pilih = format!("am.fl.{}", kode(b));
                }
            }
            return;
        };
        if let Some(p) = self.rinci_di(b).into_iter().find(|p| r.ends_with(&format!(".a.{}", p.id))).cloned() {
            ui.label(tema::tebal_data(&p.kode));
            self.ui_rincian(ui, &p);
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Buka flitch ini")).clicked() {
                self.buka_flitch(b);
            }
            if ui.button(tr("Hitung flitch ini")).clicked() {
                self.hitung_flitch(b);
            }
        });
        let (rn, ak) = (self.ton_rencana(b), jumlah(self.rinci_di(b)));
        egui::Grid::new("ra").striped(true).show(ui, |ui| {
            for t in ["", "Blok", "Ton", "Kadar"] {
                ui.label(tema::tebal(t));
            }
            ui.end_row();
            for (n, v) in [("Rencana", rn), ("Aktual", (ak.0 > 0).then_some(ak))] {
                ui.label(n);
                match v {
                    Some((n, t, g)) => {
                        ui.monospace(n.to_string());
                        ui.monospace(angka_id(t, 0));
                        ui.monospace(f(g, 2));
                    }
                    None => drop(ui.colored_label(tema::redup(), tr("belum ada"))),
                }
                ui.end_row();
            }
        });
        if let Some(d) = self.beda_rencana(b) {
            catatan(ui, format!("Tonase aktual {} terhadap rencana.", d.trim_start_matches("Δ ")));
        }
        self.ui_pesan(ui);
        if r.ends_with(".r") {
            self.ui_butir_flitch(ui, b);
        } else {
            self.ui_daftar_register(ui, b);
        }
    }
    fn ui_setup(&mut self, ui: &mut egui::Ui) {
        let Some(m) = self.v.model().cloned() else { return };
        let d = self.tb.kisi.d;
        catatan(ui, format!("Model resmi: {} · {} blok · grid as-mined {} × {} × {} m", m.nama, js::ribuan(m.n), fmt(d[0]), fmt(d[1]), fmt(d[2])));
        ui.label(tema::judul_seksi("Default poligon baru"));
        let contoh = self.tb.contoh.clone();
        self.atur_tambang(ui, |_, ui, r, _| {
            ui_bawaan(ui, r);
            ui.label(tr("Templat kode poligon"));
            teks_tunda(ui, "templat", &mut r.templat, "", ui.available_width());
            catatan(ui, format!("Token: {{PIT}} {{RL}} {{BLOCK}} {{DDMM}} {{SHIFT}} {{ORE}} {{DEST}}, juga {{TOP}} {{BOT}} {{DATE}} {{SID}}. Contoh: {contoh}"));
        });
        if ui.button(tr("Terapkan ke flitch ini")).on_hover_text(tr("Pit, tanggal, dan shift default dipakai semua poligon flitch aktif")).clicked() {
            self.terapkan_bawaan();
        }
        ui.label(tema::judul_seksi("Kelas ore"));
        catatan(ui, format!("Kelas dari kadar {} as-mined tiap poligon. Nomor string dan warnanya dipakai di peta, STR, dan PDF.", self.tb.am.par.attr));
        if !self.tb.am.reg.sumber_kelas.is_empty() {
            catatan(ui, format!("Batas kelas dari {}.", self.tb.am.reg.sumber_kelas));
        }
        let kolom = self.kolom_angka();
        self.atur_tambang(ui, |_, ui, r, _| {
            let mut hapus = None;
            egui::Grid::new("kelas").num_columns(6).show(ui, |ui| {
                for t in ["Kode", "Dari", "s/d <", "Str", "", ""] {
                    ui.colored_label(tema::redup(), tr(t));
                }
                ui.end_row();
                let n = r.kelas.len();
                for (i, k) in r.kelas.iter_mut().chain(std::iter::once(&mut r.waste)).enumerate() {
                    if teks_tunda(ui, ("k", i), &mut k.kode, "", 44.0) {
                        k.kode = k.kode.to_uppercase();
                    }
                    if i < n {
                        angka_boleh(ui, ("lo", i), &mut k.lo, "", 44.0);
                        angka_boleh(ui, ("hi", i), &mut k.hi, "maks", 44.0);
                    } else {
                        ui.colored_label(tema::redup(), tr("waste"));
                        ui.label("");
                    }
                    let mut no = k.no as f64;
                    if angka(ui, &mut no, 1.0, 1.0..=32000.0) {
                        k.no = no.round() as i64;
                    }
                    if let Some(w) = warna(ui, rgb(&k.warna)) {
                        k.warna = w;
                    }
                    if i < n && ui.small_button("✕").on_hover_text(tr("Hapus kelas ini")).clicked() {
                        hapus = Some(i);
                    }
                    ui.end_row();
                }
            });
            for k in &r.kelas {
                if let Some((a, p, b)) = &k.syarat {
                    catatan(ui, format!("{} hanya bila {a} {p} {b} (dari rumus block model).", k.kode));
                }
            }
            if let Some(i) = hapus {
                r.kelas.remove(i);
            }
            if ui.button(tr("+ Kelas")).clicked() {
                r.kelas.push(Kelas { kode: "MG".into(), lo: Some(15.0), hi: None, no: 15, warna: "#f08c00".into(), syarat: None });
            }
        });
        if ui.button(tr("Samakan batas kelas dengan aturan block model")).clicked() {
            self.samakan_kelas();
        }
        ui.label(tema::judul_seksi("Oksidasi & tujuan"));
        self.atur_tambang(ui, |_, ui, r, _| {
            egui::Grid::new("oks").num_columns(2).show(ui, |ui| {
                ui.label(tr("Kolom Ag"));
                pilih_teks(ui, "ag", &mut r.ag, "(tidak ada)", &kolom, 130.0);
                ui.end_row();
                ui.label(tr("Kolom SxS"));
                pilih_teks(ui, "sxs", &mut r.sulfida, "(tidak ada)", &kolom, 130.0);
                ui.end_row();
                ui.label(tr("TR bila SxS ≥"));
                let mut b = r.batas_transisi.unwrap_or(r.batas_sulfida);
                if angka(ui, &mut b, 0.05, 0.0..=100.0) {
                    r.batas_transisi = Some(b);
                }
                ui.end_row();
                ui.label(tr("SF bila SxS >"));
                angka(ui, &mut r.batas_sulfida, 0.05, 0.0..=100.0);
                ui.end_row();
            });
            penjelas(ui, "Kode ore = kelas + oksidasi, mis. LG + SF = LGSF. OX = oksida, TR = transisi, SF = sulfida. Tanpa kolom SxS, akhiran oksidasi dikosongkan.");
            penjelas(ui, "Tujuan dumping per kode ore, dibaca dari atas. * = bebas.");
            let mut hapus = None;
            egui::Grid::new("tujuan").num_columns(5).show(ui, |ui| {
                for t in ["Kode ore", "Kode", "Lokasi", "Jenis", ""] {
                    ui.colored_label(tema::redup(), tr(t));
                }
                ui.end_row();
                for (i, q) in r.tujuan.iter_mut().enumerate() {
                    if teks_tunda(ui, ("o", i), &mut q.pola, "", 48.0) {
                        q.pola = q.pola.to_uppercase();
                    }
                    teks_tunda(ui, ("d", i), &mut q.kode, "", 40.0);
                    teks_tunda(ui, ("l", i), &mut q.lokasi, "", 74.0);
                    teks_tunda(ui, ("j", i), &mut q.jenis, "", 54.0);
                    if ui.small_button("✕").on_hover_text(tr("Hapus aturan ini")).clicked() {
                        hapus = Some(i);
                    }
                    ui.end_row();
                }
            });
            if let Some(i) = hapus {
                r.tujuan.remove(i);
            }
            if ui.button(tr("+ Aturan tujuan")).clicked() {
                r.tujuan.push(Tujuan::default());
            }
        });
    }
    fn ui_sampel(&mut self, ui: &mut egui::Ui) {
        let info = self.tb.sampel.info.clone();
        for (k, judul) in ["Channel sampling", "Bor grade control"].into_iter().enumerate() {
            let ch = k == 0;
            ui.label(tema::judul_seksi(judul));
            let mut impor = None;
            let mut ubah = false;
            let mut hapus = false;
            {
                let d = &mut self.tb.am.data;
                let s = if ch { &mut d.channel } else { &mut d.bor };
                ui.horizontal_wrapped(|ui| {
                    for j in Isi::SEMUA {
                        let ada = !s.berkas[j as usize].is_empty();
                        let n = if j == Isi::Survey { "Survey (opsional)" } else { j.label() };
                        let r = ui.button(tr(format!("{n}{}", if ada { " (ada)" } else { "…" }))).on_hover_text(tr(if ada { s.berkas[j as usize].as_str() } else { "Pilih berkas .csv / .txt / .tsv" }));
                        if r.clicked() {
                            impor = Some(j);
                        }
                    }
                    if s.tabel.iter().any(Option::is_some) && ui.button(tr("Hapus data")).clicked() {
                        hapus = true;
                    }
                });
                egui::Grid::new(("sampel", k)).num_columns(2).show(ui, |ui| {
                    let mut c = s.cara();
                    ui.label(tr("Cara impor"));
                    pilihan(ui, &format!("cara{k}"), &mut c, &Cara::SEMUA.map(|c| (c.0, c.1)), 130.0);
                    ui.end_row();
                    if c != s.cara() {
                        s.cara = Some(c);
                        ubah = true;
                    }
                    if let Some(a) = &s.tabel[Isi::Assay as usize] {
                        ui.label(tr("Kolom kadar"));
                        ubah |= pilih_teks(ui, ("kadar", k), &mut s.kadar, "(dicari otomatis)", &a.h, 130.0);
                        ui.end_row();
                    }
                });
                catatan(ui, Cara::SEMUA.iter().find(|c| c.0 == s.cara()).map_or("", |c| c.2));
            }
            if !info[k].0.is_empty() {
                if info[k].1 { awas(ui, &info[k].0) } else { catatan(ui, &info[k].0) }
            }
            if ubah {
                self.sampel_berubah();
            }
            if hapus {
                self.dialog = Some(crate::sesi::Dialog::Tanya(
                    format!("Hapus data {}?", judul.to_lowercase()),
                    "Collar, assay, dan survey kelompok ini dihapus dari project. Berkas aslinya tidak berubah.".into(),
                    "Hapus data".into(),
                    Box::new(move |a| {
                        let d = &mut a.tb.am.data;
                        *(if ch { &mut d.channel } else { &mut d.bor }) = Default::default();
                        a.sampel_berubah();
                    }),
                ));
            }
            if let Some(j) = impor {
                self.pilih_sampel(ch, j);
            }
        }
        ui.label(tema::judul_seksi("Komposit"));
        let ubah = self.atur_tambang(ui, |_, ui, _, p| {
            egui::Grid::new("komp").num_columns(2).show(ui, |ui| {
                ui.label(tr("Panjang komposit (m)"));
                angka(ui, &mut p.komposit, 0.1, 0.05..=100.0);
                ui.end_row();
                ui.label(tr("Konvensi dip"));
                pilihan(ui, "dip", &mut p.dip_neg, &[(true, "Negatif = ke bawah (Surpac)"), (false, "Positif = ke bawah")], 150.0);
                ui.end_row();
            });
        });
        if ubah {
            self.sampel_berubah();
        }
        let s = &self.tb.sampel;
        catatan(ui, format!("Total: {} lubang / channel, {} komposit. Tanpa data sampel, kadar poligon = model GC.", js::ribuan(s.lubang.len()), js::ribuan(s.komposit.len())));
        penjelas(ui, "Collar: HoleID, East, North, RL, Azimuth, Dip, Depth. Assay: HoleID, From, To, kadar. Channel = lubang dengan dip 0.");
    }
    fn ui_poligon(&mut self, ui: &mut egui::Ui) {
        let b = self.bangku();
        ui.label(tema::judul_seksi("Flitch"));
        self.atur_dig(ui, |_, ui, s| {
            egui::Grid::new("amfl").num_columns(2).show(ui, |ui| {
                ui.label(tr("Tinggi flitch (m)"));
                angka(ui, &mut s.tinggi, 0.1, 0.1..=100.0);
                ui.end_row();
                ui.label(tr("RL atas"));
                if angka_boleh(ui, "atas", &mut s.atas, &fmt(b[0]), 90.0) {
                    s.bawah = None;
                }
                ui.end_row();
                ui.label(tr("RL bawah"));
                angka_boleh(ui, "bawah", &mut s.bawah, &fmt(b[1]), 90.0);
                ui.end_row();
            });
        });
        if self.flitch_aktif() && self.v.dua_d {
            catatan(ui, "Flitch aktif di Penampang 2D.");
        } else if ui.button(tr("Terapkan flitch (buka Penampang 2D)")).clicked() {
            self.terapkan_flitch();
        }
        self.ui_titik(ui, false);
        self.ui_lantai(ui, b);
        self.ui_titik(ui, true);
        self.ui_atap(ui, b);
        ui.label(tema::judul_seksi("Poligon aktual"));
        self.atur_tambang(ui, |_, ui, r, _| ui_bawaan(ui, r));
        if self.dig.digit.as_ref().is_some_and(|d| d.am) {
            ui.colored_label(tema::pri(), tr("Sedang mendigit poligon. Klik di Penampang 2D, klik titik pertama untuk menutup."));
        } else {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tema::tebal("Digit poligon as-mined")).clicked() {
                    self.digit_poligon();
                }
                if ui.button(tr("Import boundary…")).on_hover_text(tr(".str / .dxf / .csv pick-up")).clicked() {
                    self.pilih_boundary();
                }
                if ui.button(tr("Ambil dari Digitasi")).on_hover_text(tr("Salin string tertutup dan dig block di flitch ini")).clicked() {
                    self.ambil_dari_digitasi();
                }
            });
        }
        if !self.tb.pesan_poligon.is_empty() {
            if self.tb.pesan_awas { awas(ui, &self.tb.pesan_poligon) } else { catatan(ui, &self.tb.pesan_poligon) }
        }
        let l: Vec<Rinci> = self.rinci_di(b).into_iter().cloned().collect();
        if l.is_empty() {
            catatan(ui, format!("Belum ada poligon di {}. Isi Block, lalu klik Digit poligon atau Import boundary.", nama_rl(b)));
        }
        if !l.is_empty() && ui.button(tr("Dekatkan ke poligon flitch ini")).clicked() {
            self.zoom_poligon(false);
        }
        for r in &l {
            ui.horizontal(|ui| {
                let mut on = r.aktif;
                if ui.checkbox(&mut on, "").on_hover_text(tr("Dipakai dalam hitungan")).changed() {
                    self.aktifkan_poligon(&r.id, on);
                }
                kotak_nomor(ui, r);
                if ui.link(&r.kode).on_hover_text(tr("Buka di register")).clicked() {
                    self.buka_poligon(&r.id);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text(tr("Hapus poligon")).clicked() {
                        self.tanya_hapus_poligon(&r.id);
                    }
                });
            });
            let mut t = format!("{} m²", js::to_fixed(r.luas, 1));
            if r.ada {
                t += &format!(" · {} t @ {}", angka_id(r.ton, 0), f(r.ga, 2));
            }
            if r.nominal {
                t += " · lantai nominal (titik < 3)";
            }
            if r.terkunci {
                t += " · terkunci";
            }
            catatan(ui, t);
        }
        self.ui_pesan(ui);
    }
    /// Impor, hapus, dan tampilan titik pick-up lantai / atap
    fn ui_titik(&mut self, ui: &mut egui::Ui, atap: bool) {
        let apa = if atap { "atap" } else { "lantai" };
        ui.label(tema::judul_seksi(&format!("Titik pick-up {}", apa.to_uppercase())));
        let d = &self.tb.am.data;
        let n = if atap { d.atap.len() } else { d.lantai.len() };
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr(format!("Import pick-up {apa}…"))).on_hover_text(tr(".csv / .txt / .str / .dxf")).clicked() {
                self.pilih_pickup(atap);
            }
            if n > 0 && ui.button(tr(format!("Hapus titik {apa}"))).clicked() {
                self.hapus_titik_pickup(atap);
            }
        });
        if n == 0 {
            catatan(ui, if atap { "Pick-up poligon ore hari sebelumnya, disimpan terpisah dari titik lantai." } else { "Hasil survey lantai penggalian. CSV: ID, X/East, Y/North, Z/RL, Kode." });
            return;
        }
        let d = &mut self.tb.am.data;
        let mut ubah = false;
        ui.horizontal_wrapped(|ui| {
            ubah |= ui.checkbox(if atap { &mut d.tampil_atap } else { &mut d.tampil_lantai }, tr("Tampil")).on_hover_text(tr("Titik yang disembunyikan juga tidak ditempeli saat digitasi. Hitungan tidak berubah.")).changed();
            ubah |= ui.checkbox(&mut d.label, tr("Label ID")).changed();
            ubah |= ui.checkbox(&mut d.semua_rl, tr("Semua RL")).changed();
            ubah |= ui.checkbox(&mut d.snap, tr("Tempel saat digitasi")).changed();
        });
        if !atap && !d.semua_rl {
            ui.horizontal(|ui| {
                ui.label(tr("Tampilkan ± m dari flitch"));
                ubah |= angka_boleh(ui, "tol", &mut d.toleransi, "3", 50.0);
            });
        }
        if ubah {
            self.tambang_berubah();
        }
    }
    fn ui_lantai(&mut self, ui: &mut egui::Ui, b: [f64; 2]) {
        let l: Vec<f64> = self.tb.titik_tampil().iter().filter(|q| !q.atap).map(|q| q.z).collect();
        if !l.is_empty() {
            let mut z: Vec<f64> = l.iter().copied().filter(|z| z.is_finite()).collect();
            z.sort_by(f64::total_cmp);
            catatan(ui, format!("{} titik lantai, {} tampil di flitch ini.", js::ribuan(self.tb.am.data.lantai.len()), js::ribuan(l.len())));
            if !z.is_empty() {
                let m = if z.len() % 2 == 1 { z[z.len() / 2] } else { (z[z.len() / 2 - 1] + z[z.len() / 2]) / 2.0 };
                ui.label(tr(format!("Median Z {} ({}{} m dari RL bawah)", js::to_fixed(m, 2), if m >= b[1] { "+" } else { "" }, js::to_fixed(m - b[1], 2))));
            }
            ui.horizontal_wrapped(|ui| {
                for (w, t) in LETAK {
                    let n = l.iter().filter(|z| letak_z(**z, b).1 == t).count();
                    if n > 0 {
                        let (r, _) = ui.allocate_exact_size(vec2(9.0, 9.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, 2.0, w);
                        ui.small(format!("{t} {n}"));
                    }
                }
            });
        }
        let mut hitung = false;
        self.atur_tambang(ui, |a, ui, r, _| {
            let lama = (r.lantai_pickup, r.fl_bawah, r.fl_atas, r.fl_jarak, r.fl_kode.clone());
            egui::Grid::new("lantai").num_columns(2).show(ui, |ui| {
                ui.label(tr("Volume as-mined"));
                pilihan(ui, "floor", &mut r.lantai_pickup, &[(true, "Lantai pick-up (TIN, Surpac)"), (false, "Tebal flitch penuh (lama)")], 150.0);
                ui.end_row();
                ui.label(tr("Boundary impor ke"));
                pilihan(ui, "bndz", &mut r.flitch_dari_z, &[(true, "Menurut elevasi string"), (false, "Flitch aktif (abaikan Z)")], 150.0);
                ui.end_row();
            });
            if r.lantai_pickup {
                let p = a.tb.am.pita_lantai(b);
                egui::CollapsingHeader::new(tr("Setelan lanjutan lantai")).show(ui, |ui| {
                    egui::Grid::new("pl").num_columns(2).show(ui, |ui| {
                        // pita bawaan ditampilkan sebagai petunjuk
                        let d = |x: f64| fmt(js::r_fixed(x, 2));
                        ui.label(tr("Di bawah RL bawah (m)"));
                        angka_boleh(ui, "fb", &mut r.fl_bawah, &d(b[1] - p.lo), 60.0);
                        ui.end_row();
                        ui.label(tr("Di atas RL bawah (m)"));
                        angka_boleh(ui, "fa", &mut r.fl_atas, &d(p.hi - b[1]), 60.0);
                        ui.end_row();
                        ui.label(tr("Jarak dari poligon (m)"));
                        angka_boleh(ui, "fj", &mut r.fl_jarak, &d(p.jarak), 60.0);
                        ui.end_row();
                        ui.label(tr("Hanya kode / ID"));
                        teks_tunda(ui, "fk", &mut r.fl_kode, "mis. TOE|FLOOR", 110.0);
                        ui.end_row();
                    });
                });
                catatan(ui, format!("Titik yang dipakai: Z antara RL {} dan {}, di dalam atau sampai {} m dari poligon. Lantai lebih rendah dari RL bawah (overdig) ikut terhitung, lebih tinggi (underdig) dikurangi. Poligon dengan kurang dari 3 titik memakai RL bawah flitch.", js::to_fixed(p.lo, 2), js::to_fixed(p.hi, 2), fmt(p.jarak)));
            }
            hitung = lama != (r.lantai_pickup, r.fl_bawah, r.fl_atas, r.fl_jarak, r.fl_kode.clone());
        });
        if hitung {
            self.hitung_otomatis(b);
        }
    }
    fn ui_atap(&mut self, ui: &mut egui::Ui, b: [f64; 2]) {
        let mut hitung = false;
        let permukaan: Vec<String> = self.sp.ruj.muka.iter().map(|m| m.m.nama.clone()).collect();
        let jepit = self.tb.hasil_di(b).map_or(0.0, |h| h.jepit);
        self.atur_tambang(ui, |a, ui, r, _| {
            let kunci = |r: &Register| (r.atap, r.rf_atas, r.rf_bawah, r.rf_jarak, r.rf_kode.clone(), r.rf_rerata, r.rf_model.clone());
            let lama = kunci(r);
            if !a.tb.am.data.atap.is_empty() {
                let (q, p) = (a.tb.am.ringkas_titik(true, b), a.tb.am.pita_atap(b));
                let luar = q.semua - q.di_pita;
                catatan(ui, format!("{} titik atap, {} di dalam pita RL {} – {}{}.", js::ribuan(q.semua), js::ribuan(q.di_pita), js::to_fixed(p.lo, 2), js::to_fixed(p.hi, 2), if luar > 0 { format!("; {} di luar pita atau tanpa Z (tidak dipakai)", js::ribuan(luar)) } else { String::new() }));
                if let Some([med, rata, lo, hi]) = q.z {
                    let n = |v: f64| js::to_fixed(v, 2);
                    catatan(ui, format!("Median Z {} · rata-rata {} · rentang {} – {} · selisih median dengan RL atas {}{} m", n(med), n(rata), n(lo), n(hi), if med >= b[0] { "+" } else { "" }, n(med - b[0])));
                    if (med - rata).abs() > 0.05 {
                        awas(ui, format!("Median dan rata-rata berbeda {} m: kemungkinan ada titik yang salah. Periksa sebelum dipakai.", n((med - rata).abs())));
                    }
                }
            }
            egui::Grid::new("atap").num_columns(2).show(ui, |ui| {
                ui.label(tr("Batas atas"));
                pilihan(ui, "roof", &mut r.atap, &Atap::SEMUA.map(|a| (a.0, a.2)), 150.0);
                ui.end_row();
                if r.atap == Atap::Dtm {
                    ui.label(tr("Permukaan"));
                    pilih_teks(ui, "rfm", &mut r.rf_model, "(pilih)", &permukaan, 150.0);
                    ui.end_row();
                }
            });
            if r.atap == Atap::Dtm && (permukaan.is_empty() || !permukaan.contains(&r.rf_model)) {
                awas(ui, "Muat permukaannya di Model Rujukan lalu pilih di sini. Selama kosong, RL atas flitch yang dipakai.");
            }
            if matches!(r.atap, Atap::PickUp | Atap::Rata) {
                let p = a.tb.am.pita_atap(b);
                egui::CollapsingHeader::new(tr("Setelan lanjutan atap")).show(ui, |ui| {
                    egui::Grid::new("pa").num_columns(2).show(ui, |ui| {
                        let d = |x: f64| fmt(js::r_fixed(x, 2));
                        ui.label(tr("Di bawah RL atas (m)"));
                        angka_boleh(ui, "rb", &mut r.rf_bawah, &d(b[0] - p.lo), 60.0);
                        ui.end_row();
                        ui.label(tr("Di atas RL atas (m)"));
                        angka_boleh(ui, "ra", &mut r.rf_atas, &d(p.hi - b[0]), 60.0);
                        ui.end_row();
                        ui.label(tr("Jarak dari poligon (m)"));
                        angka_boleh(ui, "rj", &mut r.rf_jarak, &d(p.jarak), 60.0);
                        ui.end_row();
                        ui.label(tr("Hanya kode / ID"));
                        teks_tunda(ui, "rk", &mut r.rf_kode, "mis. CREST", 110.0);
                        ui.end_row();
                    });
                    if r.atap == Atap::Rata {
                        ui.checkbox(&mut r.rf_rerata, tr("Pakai rata-rata, bukan median"));
                    }
                });
            }
            hitung = lama != kunci(r);
        });
        if jepit > 0.01 {
            awas(ui, format!("Perhitungan terakhir: {} m² luas yang atapnya berada di bawah atau sama dengan lantai, volumenya nol.", js::to_fixed(jepit, 1)));
        }
        if hitung {
            self.hitung_otomatis(b);
        }
    }
    fn ui_parameter(&mut self, ui: &mut egui::Ui) {
        let Some(m) = self.v.model().cloned() else { return };
        ui.label(tr("Metode tonase (sama dengan dig block)"));
        self.atur_dig(ui, |_, ui, s| pilihan(ui, "surpac", &mut s.surpac, &[(true, "Seperti Surpac (blok utuh)"), (false, "Presisi GC-Ex (dipotong di boundary)")], 230.0));
        catatan(ui, format!("{}. Diubah di Block Model, bagian Filter & SG.", sg_teks(&self.v.atur, &m)));
        let kolom = self.kolom_angka();
        self.atur_tambang(ui, |_, ui, _, p| {
            ui.label(tr("Metode as-mined"));
            pilihan(ui, "metode", &mut p.penuh, &[(false, "Perbarui model GC dengan data baru"), (true, "Estimasi ulang penuh (OK)")], 230.0);
            catatan(ui, if p.penuh { "Kadar sub-blok diestimasi ulang dengan Ordinary Kriging hanya dari data yang diimpor. Yang tidak terjangkau mewarisi model GC." } else { "Sub-blok mewarisi kadar model GC. Di sekitar data baru, selisih (data baru − model GC) dikriging lalu ditambahkan." });
            egui::Grid::new("par").num_columns(2).show(ui, |ui| {
                ui.label(tr("Atribut kadar"));
                egui::ComboBox::from_id_salt("attr").selected_text(p.attr.as_str()).width(110.0).show_ui(ui, |ui| {
                    for k in &kolom {
                        ui.selectable_value(&mut p.attr, k.clone(), k);
                    }
                });
                ui.end_row();
                ui.label(tr("Top-cut"));
                angka_boleh(ui, "tc", &mut p.top_cut, "tidak", 70.0);
                ui.end_row();
                let bulat = |ui: &mut egui::Ui, n: &str, v: &mut f64, maks: f64| {
                    ui.label(n);
                    if angka(ui, v, 1.0, 1.0..=maks) {
                        *v = v.round();
                    }
                    ui.end_row();
                };
                bulat(ui, "Diskretisasi / sumbu", &mut p.nd, 10.0);
                ui.label(tr("Radius search (m)"));
                angka(ui, &mut p.radius, 0.5, 0.1..=10000.0);
                ui.end_row();
                bulat(ui, "Min sampel", &mut p.min, 100.0);
                bulat(ui, "Maks sampel", &mut p.maks, 100.0);
                for (n, v, r) in [("Nugget C0", &mut p.c0, 0.0..=1e6), ("Sill C1 (sferis)", &mut p.c1, 0.0..=1e6), ("Range a (m)", &mut p.a, 0.1..=10000.0)] {
                    ui.label(n);
                    angka(ui, v, 0.05, r);
                    ui.end_row();
                }
            });
        });
        penjelas(ui, "Variogram isotropik satu zona. Ag dan SxS poligon diambil dari model GC. Perubahan di sini baru dipakai setelah flitch dihitung ulang di Register.");
    }

    // ---------- register ----------
    pub fn ui_register(&mut self, ui: &mut egui::Ui) {
        if self.tanpa_model(ui) {
            return;
        }
        let id = self.pilih.clone();
        if let Some(b) = id.strip_prefix("reg.fl.").and_then(|k| self.tb.am.data.flitch().into_iter().find(|b| kode(*b) == k)) {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Buka flitch ini")).clicked() {
                    self.buka_flitch(b);
                }
                if ui.button(tr("Hitung flitch ini")).clicked() {
                    self.hitung_flitch(b);
                }
            });
            self.ui_pesan(ui);
            return self.ui_daftar_register(ui, b);
        }
        match id.as_str() {
            "reg.2" => self.ui_layout(ui),
            "reg.exp" => self.ui_ekspor(ui),
            "reg.db" => self.ui_database(ui),
            "reg.3d" => self.ui_3d(ui),
            "reg.puz" => self.ui_rekap(ui),
            "reg.prd" => {
                penjelas(ui, "Rekap as-mined mingguan atau bulanan menurut tanggal poligon, dengan target dan perbandingan periode sebelumnya.");
                if ui.button(tr("Buka laporan periode")).clicked() {
                    self.buka_periode(None);
                }
            }
            _ => self.ui_register_semua(ui),
        }
    }
    fn ui_register_semua(&mut self, ui: &mut egui::Ui) {
        let b = self.bangku();
        let ada = self.tb.am.data.di_flitch(b).any(|x| x.aktif);
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(ada, egui::Button::new(tema::tebal(format!("Hitung flitch {}", nama_rl(b))))).on_disabled_hover_text(tr("Belum ada poligon as-mined aktif di flitch ini")).clicked() {
                self.hitung_flitch(b);
            }
        });
        self.atur_tambang(ui, |_, ui, r, _| drop(ui.checkbox(&mut r.otomatis, tr("Hitung otomatis bila poligon atau lantai / atap berubah"))));
        ui.checkbox(&mut self.tb.tampil, tr("Tampilkan poligon, label & sub-blok di Penampang 2D"));
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(self.tb.hasil_di(b).is_some(), egui::Button::new(tr("Hapus hasil hitung flitch ini"))).on_disabled_hover_text(tr("Flitch ini belum punya hasil hitung")).on_hover_text(tr("Buang sub-blok hasil hitung; poligon tetap")).clicked() {
                self.tanya_buang_hasil(Some(b));
            }
            if ui.add_enabled(!self.tb.hasil.is_empty(), egui::Button::new(tr("Semua flitch"))).on_disabled_hover_text(tr("Belum ada flitch yang dihitung")).clicked() {
                self.tanya_buang_hasil(None);
            }
        });
        self.ui_pesan(ui);
        let l = self.tb.am.data.flitch();
        if l.is_empty() {
            catatan(ui, "Belum ada poligon. Digit atau impor boundary di As-Mined, bagian Flitch, poligon, lantai & atap.");
            return;
        }
        for q in l {
            ui.horizontal(|ui| {
                ui.label(tema::judul_seksi(&format!("Flitch {}", nama_rl(q))));
                if sama(q, b) {
                    ui.small("(aktif)");
                } else if ui.small_button(tr("Buka")).clicked() {
                    self.buka_flitch(q);
                }
            });
            self.ui_daftar_register(ui, q);
        }
        let (n, t, g) = jumlah(&self.tb.rinci);
        ui.separator();
        ui.label(tema::tebal(format!("Total register ({n} poligon): {} t @ {}{}", angka_id(t, 0), f(g, 3), self.satuan_am())));
    }
    fn ui_daftar_register(&mut self, ui: &mut egui::Ui, b: [f64; 2]) {
        let l: Vec<Rinci> = self.rinci_di(b).into_iter().cloned().collect();
        for r in &l {
            let cetak = self.tb.cari(&r.id).is_some_and(|i| self.tb.am.data.poligon[i].cetak);
            ui.horizontal(|ui| {
                let mut on = cetak;
                if ui.checkbox(&mut on, "").on_hover_text(tr("Ikut layout & ekspor")).changed() {
                    self.ubah_poligon(&r.id, true, |x| x.cetak = on);
                }
                kotak_nomor(ui, r);
                if ui.selectable_label(self.tb.sorot == r.id, egui::RichText::new(&r.kode).strong()).on_hover_text(tr("Buka / tutup rincian")).clicked() {
                    self.tb.sorot = if self.tb.sorot == r.id { String::new() } else { r.id.clone() };
                }
            });
            let mut t = if r.ada { format!("{} t @ {}{} · {} → {}", angka_id(r.ton, 0), f(r.ga, 2), self.satuan_am(), r.ore, [&r.lokasi, &r.tujuan].into_iter().find(|t| !t.is_empty()).map_or("?", |t| t)) } else { "belum dihitung".into() };
            if r.terkunci {
                t += " · terkunci";
            }
            if !r.aktif {
                t += " · tidak dipakai";
            }
            catatan(ui, t);
            if r.ada && r.n == 0 {
                awas(ui, "Volume hasil hitung nol, jadi tonasenya 0 t. Periksa lantai, atap, dan letak poligonnya.");
            }
            if r.kembar {
                awas(ui, "Kode kembar dengan poligon lain.");
            }
            if r.lama {
                awas(ui, "Metode tonase atau SG sudah berubah: hitung ulang.");
            }
            if self.tb.sorot == r.id {
                egui::Frame::new().fill(tema::kotak()).inner_margin(6).corner_radius(3).show(ui, |ui| self.ui_rincian(ui, r));
            }
        }
        let (_, t, g) = jumlah(&l);
        ui.label(tr(format!("Total flitch: {} t @ {}{}", angka_id(t, 0), f(g, 2), self.satuan_am())));
    }
    /// Isian register dan hasil satu poligon
    fn ui_rincian(&mut self, ui: &mut egui::Ui, r: &Rinci) {
        let Some(i) = self.tb.cari(&r.id) else { return };
        let mut x = self.tb.am.data.poligon[i].clone();
        let reg = &self.tb.am.reg;
        let mut ore: Vec<String> = vec![];
        for k in reg.kelas.iter().chain([&reg.waste]) {
            ore.extend(["SF", "TR", "OX", ""].map(|o| format!("{}{o}", k.kode)));
        }
        let mut tujuan: Vec<String> = vec![];
        for t in reg.tujuan.iter().map(|t| &t.kode).filter(|t| !t.is_empty()) {
            if !tujuan.contains(t) {
                tujuan.push(t.clone());
            }
        }
        // `penting` mengubah angka yang dilaporkan; `ringan` tidak
        let (mut penting, mut ringan) = (false, false);
        if r.terkunci {
            awas(ui, "Terkunci: laporan tanggal dan shift ini sudah keluar. Hanya warna, nomor string, dan centang cetak yang bisa diubah.");
        }
        egui::Grid::new(("rinci", &r.id)).num_columns(2).show(ui, |ui| {
            let kunci = r.terkunci;
            let mut baris = |ui: &mut egui::Ui, n: &str, bebas: bool, f: &mut dyn FnMut(&mut egui::Ui) -> bool| {
                ui.label(n);
                let u = ui.add_enabled_ui(bebas || !kunci, |ui| f(ui)).inner;
                if bebas { ringan |= u } else { penting |= u }
                ui.end_row();
            };
            baris(ui, "Pit", false, &mut |ui| teks_tunda(ui, "pit", &mut x.pit, "", 110.0));
            baris(ui, "Block", false, &mut |ui| teks_tunda(ui, "blok", &mut x.blok, "", 110.0));
            baris(ui, "Shift", false, &mut |ui| shift(ui, "shift", &mut x.shift));
            baris(ui, "Tanggal", false, &mut |ui| tanggal(ui, "tgl", &mut x.tanggal));
            baris(ui, "Kode ore", false, &mut |ui| pilih_teks(ui, "ore", &mut x.ore, &format!("otomatis ({})", r.ore_otomatis), &ore, 130.0));
            baris(ui, "Tujuan", false, &mut |ui| pilih_teks(ui, "tujuan", &mut x.tujuan, "otomatis", &tujuan, 130.0));
            baris(ui, "Densitas", false, &mut |ui| angka_boleh(ui, "dens", &mut x.dens, &format!("model {}", f(r.sg, 2)), 90.0));
            baris(ui, "Kode manual", false, &mut |ui| teks_tunda(ui, "kode", &mut x.kode, "otomatis", 110.0));
            baris(ui, "Keterangan", false, &mut |ui| teks_tunda(ui, "ket", &mut x.ket, "", 110.0));
            let mut no = x.no.map(|n| n as f64);
            baris(ui, "Nomor string", true, &mut |ui| angka_boleh(ui, "no", &mut no, &r.no.to_string(), 60.0));
            x.no = no.map(|n| n.round() as i64).filter(|n| *n > 0);
            baris(ui, "Warna", true, &mut |ui| {
                ui.horizontal(|ui| {
                    let mut u = false;
                    if let Some(w) = warna(ui, rgb(&r.warna)) {
                        x.warna = w;
                        u = true;
                    }
                    if !x.warna.is_empty() && ui.small_button(tr("Otomatis")).on_hover_text(tr("Kembali ke warna kode ore")).clicked() {
                        x.warna.clear();
                        u = true;
                    }
                    u
                })
                .inner
            });
        });
        if penting || ringan {
            self.ubah_poligon(&r.id, !penting, move |y| *y = x);
        }
        if r.ada {
            let mut l = vec![
                ("Luas".to_string(), format!("{} m²", js::to_fixed(r.luas, 1))),
                ("BCM".into(), js::to_fixed(r.bcm, 1)),
                ("Densitas".into(), f(r.dens, 2)),
                ("Ton".into(), js::to_fixed(r.ton, 1)),
                (format!("{} as-mined", self.tb.am.par.attr), f(r.ga, 3)),
                (format!("{} model", self.tb.am.par.attr), f(r.go, 3)),
            ];
            let reg = &self.tb.am.reg;
            for (n, v) in [(&reg.ag, r.ag), (&reg.sulfida, r.sx)] {
                if !n.is_empty() {
                    l.push((n.clone(), f(v, 2)));
                }
            }
            l.extend(r.el.iter().filter(|e| e.0 != self.tb.am.par.attr && e.0 != reg.ag && e.0 != reg.sulfida).map(|(n, v)| (n.clone(), f(*v, 3))));
            l.extend([
                ("Jenis ore".into(), r.jenis.clone()),
                ("Lokasi".into(), format!("{} {}", r.lokasi, r.jenis_lokasi).trim().into()),
                ("Sub-blok".into(), js::ribuan(r.n)),
                ("Data baru".into(), format!("{}% ton", js::to_fixed(r.pct, 0))),
            ]);
            egui::Grid::new(("hasil", &r.id)).num_columns(4).striped(true).show(ui, |ui| {
                for p in l.chunks(2) {
                    for (n, v) in p {
                        ui.colored_label(tema::redup(), n);
                        ui.monospace(v);
                    }
                    ui.end_row();
                }
            });
        }
        ui.horizontal(|ui| {
            if ui.button(tr("Edit bentuk…")).clicked() {
                self.edit_poligon(&r.id);
            }
            if ui.button(tr("Hapus poligon…")).clicked() {
                self.tanya_hapus_poligon(&r.id);
            }
        });
    }
    fn ui_layout(&mut self, ui: &mut egui::Ui) {
        let n = self.siap_cetak();
        self.atur_tambang(ui, |_, ui, r, _| {
            pilihan(ui, "cakupan", &mut r.ly_semua, &[(false, "Flitch aktif saja"), (true, "Semua flitch di register")], 200.0);
            ui.checkbox(&mut r.ly_blok, tr("Blok BM (warna kadar)"));
            ui.checkbox(&mut r.ly_pit, tr("Garis desain pit"));
            ui.checkbox(&mut r.ly_topo, tr("Kontur topografi"));
        });
        catatan(ui, format!("{n} poligon tercentang dan sudah dihitung. Kertas, skala, dan kop mengikuti Output, bagian Layout PDF."));
        self.ui_basi(ui);
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(n > 0, egui::Button::new(tr("Pratinjau"))).on_disabled_hover_text(tr("Belum ada poligon tercentang yang sudah dihitung")).clicked() {
                self.buka_pratinjau(true);
            }
            if ui.add_enabled(n > 0, egui::Button::new(tema::tebal("Simpan PDF…"))).on_disabled_hover_text(tr("Belum ada poligon tercentang yang sudah dihitung")).clicked() {
                self.simpan_pdf(true);
            }
        });
        if n == 0 {
            catatan(ui, "Hitung poligonnya dulu di Register poligon.");
        }
        ui.label(tema::judul_seksi("Elemen di laporan"));
        self.ui_elemen_tambang(ui);
    }
    fn ui_elemen_tambang(&mut self, ui: &mut egui::Ui) {
        let Some(m) = self.v.model().cloned() else { return };
        let mut u = self.v.atur.clone();
        if isi_elemen(ui, &m, &mut u) {
            self.v.atur = u;
            self.atur_berubah();
        }
    }
    fn ui_basi(&self, ui: &mut egui::Ui) {
        let n = self.tb.rinci.iter().filter(|r| r.ada && r.lama).count();
        if n > 0 {
            awas(ui, format!("{n} poligon dihitung dengan metode atau SG lama. Hitung ulang sebelum diekspor."));
        }
    }
    fn ui_ekspor(&mut self, ui: &mut egui::Ui) {
        let Some(m) = self.v.model().cloned() else { return };
        let (ada, hasil) = (self.tb.rinci.iter().any(|r| r.ada), !self.tb.hasil.is_empty());
        self.ui_basi(ui);
        catatan(ui, format!("Metode aktif: {} · {}", cara_teks(self.dig.s.surpac), sg_teks(&self.v.atur, &m)));
        self.atur_tambang(ui, |_, ui, _, p| {
            ui.horizontal(|ui| {
                ui.label(tr("Periode / nama"));
                teks_tunda(ui, "periode", &mut p.periode, "mis. 2026-10", 110.0);
            });
        });
        ui.label(tema::judul_seksi("Poligon"));
        ui.horizontal_wrapped(|ui| {
            for (n, dxf) in [("String (.str)…", false), ("String (.dxf)…", true)] {
                if ui.add_enabled(ada, egui::Button::new(tr(n))).on_disabled_hover_text(tr("Belum ada poligon as-mined")).clicked() {
                    self.ekspor_garis_tambang(dxf);
                }
            }
            if ui.add_enabled(ada, egui::Button::new(tr("Audit blok per poligon (CSV)…"))).on_disabled_hover_text(tr("Belum ada poligon as-mined")).clicked() {
                self.ekspor_tambang(|h| h.audit_csv().map(|c| vec![c]));
            }
        });
        ui.label(tema::judul_seksi("Rekonsiliasi"));
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(hasil, egui::Button::new(tr("Report (PDF)…"))).on_disabled_hover_text(tr("Hitung flitch dulu")).clicked() {
                self.ekspor_rekon();
            }
            if ui.add_enabled(hasil, egui::Button::new(tr("Rekonsiliasi (CSV)…"))).on_disabled_hover_text(tr("Hitung flitch dulu")).clicked() {
                self.ekspor_tambang(|h| Some(vec![h.rekon_csv()]));
            }
        });
        ui.label(tema::judul_seksi("Block model as-mined"));
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(hasil, egui::Button::new(tr("Block model (.mdl)…"))).on_disabled_hover_text(tr("Hitung flitch dulu")).clicked() {
                self.ekspor_mdl();
            }
            if ui.add_enabled(hasil, egui::Button::new(tr("Sub-blok (CSV)…"))).on_disabled_hover_text(tr("Hitung flitch dulu")).clicked() {
                self.ekspor_tambang(|h| Some(vec![h.sel_csv()]));
            }
            if ui.add_enabled(hasil, egui::Button::new(tr("Sub-blok semua flitch (CSV)…"))).on_disabled_hover_text(tr("Hitung flitch dulu")).clicked() {
                self.ekspor_tambang(|h| h.gabungan_csv().map(|c| vec![c]));
            }
        });
        if !hasil {
            penjelas(ui, "Rekonsiliasi dan block model butuh sub-blok hasil hitung. Sub-blok tidak disimpan di project: pakai Hitung semua flitch sesudah project dibuka.");
            if ui.button(tr("Hitung semua flitch")).clicked() {
                self.hitung_semua();
            }
        }
        self.ui_pesan(ui);
    }
    fn ui_rekap(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(tema::tebal("Hitung semua flitch")).clicked() {
                self.hitung_semua();
            }
            let on = self.tb.tiga_d.on;
            if ui.button(tr(if on { "Sembunyikan 3D" } else { "Lihat 3D hasil kerja" })).clicked() {
                self.setel_3d_hasil(!on);
            }
        });
        self.ui_pesan(ui);
        let l = self.tb.flitch_aktif();
        if l.is_empty() {
            catatan(ui, "Belum ada poligon as-mined.");
            return;
        }
        let u = self.v.atur.satuan();
        let attr = self.tb.am.par.attr.clone();
        egui::Grid::new("rekap").striped(true).show(ui, |ui| {
            for t in ["Flitch RL", "Pol.", "Sub-blok", "Ton", attr.as_str()] {
                ui.label(tema::tebal(t));
            }
            ui.end_row();
            let baris = |ui: &mut egui::Ui, n: String, np: usize, r: Option<&Rekap>| {
                ui.label(n);
                ui.monospace(np.to_string());
                match r {
                    Some(r) => {
                        ui.monospace(js::ribuan(r.n));
                        ui.monospace(angka_id(r.t, 0));
                        ui.monospace(bm_core::satuan::el_f(&attr, r.ga, &u));
                    }
                    None => drop(ui.colored_label(tema::redup(), tr("belum"))),
                }
                ui.end_row();
            };
            for (b, n) in &l {
                baris(ui, format!("{} – {}", fmt(b[0]), fmt(b[1])), *n, self.tb.rekap.iter().find(|r| sama(r.b, *b)));
            }
            if !self.tb.rekap.is_empty() {
                baris(ui, "Gabungan".into(), l.iter().map(|f| f.1).sum(), Some(&Rekap::total(&self.tb.rekap)));
            }
        });
    }
    fn ui_3d(&mut self, ui: &mut egui::Ui) {
        let mut on = self.tb.tiga_d.on;
        if ui.checkbox(&mut on, tr("Tampilkan di 3D")).changed() {
            self.setel_3d_hasil(on);
        }
        ui.add_enabled_ui(on, |ui| {
            let t = &mut self.tb.tiga_d;
            ui.checkbox(&mut t.db, tr("Dig block (rencana), garis putus"));
            ui.checkbox(&mut t.am, tr("Poligon as-mined"));
            ui.checkbox(&mut t.dalam, tr("Block model as-mined (kelas register)"));
            ui.checkbox(&mut t.sel, tr("Sub-blok utuh (kelas block model)"));
            let mut gc = t.gc;
            if ui.checkbox(&mut gc, tr("Block model GC (konteks)")).changed() {
                self.setel_konteks_gc(gc);
            }
            if ui.button(tr("Dekatkan ke semua poligon")).clicked() {
                self.zoom_poligon(true);
            }
        });
        penjelas(ui, "Block model as-mined dipotong di garis poligon, lantai, dan atapnya, sesuai volume yang dihitung.");
        if self.tb.hasil.is_empty() {
            catatan(ui, "Belum ada hasil as-mined. Klik Hitung semua flitch.");
            if ui.button(tr("Hitung semua flitch")).clicked() {
                self.hitung_semua();
            }
        }
        self.ui_pesan(ui);
    }

    // ---------- register untuk database ----------
    fn ui_database(&mut self, ui: &mut egui::Ui) {
        self.ui_laporan_harian(ui);
        let n = self.tabel_harian().map_or(0, |h| h.1);
        ui.label(tema::judul_seksi("Salin / simpan register"));
        self.atur_tambang(ui, |_, ui, r, _| {
            ui.label(tr("Format angka"));
            pilihan(ui, "sep", &mut r.sep_id, &[(true, "Indonesia ( ; dan desimal koma)"), (false, "Internasional ( , dan desimal titik)")], 220.0);
        });
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(n > 0, egui::Button::new(tema::tebal("Salin ke Excel"))).on_disabled_hover_text(tr("Belum ada baris untuk disalin")).on_hover_text(tr("Kolom isian A–H tanpa judul, untuk ditempel ke sheet register")).clicked() {
                self.tb.papan = self.salin_register();
            }
            if ui.add_enabled(n > 0, egui::Button::new(tr("Register CSV…"))).on_disabled_hover_text(tr("Belum ada baris untuk disalin")).clicked() {
                self.register_csv();
            }
        });
        catatan(ui, format!("{n} poligon siap. Salin ke Excel memuat kolom isian A–H saja, supaya kolom rumus tidak tertimpa. Register CSV memuat semua kolom."));
        self.ui_excel(ui, n);
    }
    /// Tabel laporan harian dan banyak poligon yang siap dilaporkan; disusun ulang hanya bila isinya berubah
    fn tabel_harian(&mut self) -> Option<(std::sync::Arc<Tabel>, usize)> {
        let k = format!("{}|{:?}", self.tb.kunci_rinci, self.tb.saring);
        if self.tb.harian.as_ref().is_none_or(|h| h.0 != k) {
            let s = &self.tb.saring;
            self.tb.harian = self.dengan_am(|h| (Tabel::dari(h, s).into(), h.register(s).len())).map(|(t, n)| (k, t, n));
        }
        self.tb.harian.as_ref().map(|h| (h.1.clone(), h.2))
    }
    fn ui_laporan_harian(&mut self, ui: &mut egui::Ui) {
        ui.label(tema::judul_seksi("Laporan as-mined"));
        let mut s = self.tb.saring.clone();
        let mut tgl: Vec<String> = self.tb.am.data.poligon.iter().map(|x| x.tanggal.clone()).filter(|t| !t.is_empty()).collect();
        tgl.sort_by(|a, b| b.cmp(a));
        tgl.dedup();
        egui::Grid::new("saring").num_columns(2).show(ui, |ui| {
            ui.label(tr("Periode"));
            pilihan(ui, "per", &mut s.periode, &Periode::SEMUA, 140.0);
            ui.end_row();
            ui.label(tr("Shift"));
            let mut k = match s.shift.as_str() {
                "DS" => 1,
                "NS" => 2,
                _ => 0,
            };
            pilihan(ui, "sh", &mut k, &[(0, "DS + NS"), (1, "DS"), (2, "NS")], 140.0);
            s.shift = ["", "DS", "NS"][k].into();
            ui.end_row();
            ui.label(tr(if s.periode == Periode::Rentang { "Dari" } else { "Tanggal" }));
            ui.horizontal(|ui| {
                tanggal(ui, "tg", &mut s.tanggal);
                pilih_teks(ui, "tgp", &mut s.tanggal, "Semua", &tgl, 90.0);
            });
            ui.end_row();
            if s.periode == Periode::Rentang {
                ui.label(tr("Sampai"));
                tanggal(ui, "tg2", &mut s.sampai);
                ui.end_row();
            }
        });
        if s != self.tb.saring {
            self.tb.saring = s;
            // cakupannya berubah: hasil periksa workbook yang lama tidak berlaku
            self.tb.xl = Default::default();
        }
        let s = self.tb.saring.clone();
        if s.tanggal.is_empty() {
            penjelas(ui, "Semua tanggal: salin dan kirim memakai seluruh register dan tidak mengunci. Pilih tanggal untuk laporan harian yang mengunci poligonnya.");
            return;
        }
        let Some((t, _)) = self.tabel_harian() else { return };
        let mut buka = None;
        if self.harian_saja() {
            for k in &t.shift {
                ui.horizontal_wrapped(|ui| {
                    ui.label(&k.teks);
                    if let Some(x) = &k.kunci
                        && ui.small_button(tr("Buka kunci…")).clicked()
                    {
                        buka = Some(x.clone());
                    }
                });
                if k.akan > 0 {
                    catatan(ui, format!("{} poligon{} akan terkunci saat laporannya disalin, disimpan CSV, atau dikirim ke workbook.", k.akan, if k.kunci.is_some() { " baru" } else { "" }));
                }
            }
        } else if t.belum_lapor > 0 {
            awas(ui, format!("{} poligon di periode ini belum dilaporkan harian. Laporan mingguan dan bulanan tidak mengunci.", t.belum_lapor));
        }
        if let Some(k) = buka {
            self.tanya_buka_kunci(&k);
        }
        if t.n == 0 {
            catatan(ui, "Tidak ada poligon di periode ini.");
            return;
        }
        egui::ScrollArea::horizontal().id_salt("laporan").show(ui, |ui| {
            egui::Grid::new("laporan").striped(true).show(ui, |ui| {
                for j in ["Shift · block", "RL", "Ton"].into_iter().chain(t.elemen.iter().map(String::as_str)) {
                    ui.label(tema::tebal(j));
                }
                ui.end_row();
                for (tebal, b) in &t.baris {
                    for (i, x) in b.iter().enumerate() {
                        let x = egui::RichText::new(x);
                        let x = if *tebal { x.strong() } else { x };
                        ui.label(if i > 0 { x.monospace() } else { x });
                    }
                    ui.end_row();
                }
            });
        });
        for a in &t.awas {
            awas(ui, a);
        }
        catatan(ui, format!("{} poligon ({} terkunci). Kadar tertimbang tonase.", t.n, t.terkunci));
        if ui.button(tr("Simpan tabel ini (CSV)…")).clicked() {
            self.laporan_csv();
        }
    }
    fn ui_excel(&mut self, ui: &mut egui::Ui, n: usize) {
        ui.label(tema::judul_seksi("Kirim langsung ke workbook"));
        let lama = self.tb.am.reg.xl_perbarui;
        self.atur_tambang(ui, |_, ui, r, _| {
            ui.label(tr("Kode yang sudah ada di workbook"));
            pilihan(ui, "xlu", &mut r.xl_perbarui, &[(false, "Lewati (tidak diubah)"), (true, "Perbarui kolom isiannya")], 200.0);
        });
        if lama != self.tb.am.reg.xl_perbarui {
            self.kirim_excel(false);
        }
        let p = std::path::PathBuf::from(&self.tb.am.reg.xl_berkas);
        let nama = p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Pilih workbook…")).clicked() {
                self.pilih_workbook();
            }
            if ui.add_enabled(n > 0 && !nama.is_empty() && !self.tb.xl.sibuk, egui::Button::new(tr("Periksa"))).on_disabled_hover_text(tr("Pilih workbook dulu, dan harus ada baris untuk dikirim")).on_hover_text(tr("Membaca saja, workbook tidak diubah")).clicked() {
                self.kirim_excel(false);
            }
        });
        if !nama.is_empty() {
            catatan(ui, format!("{nama}{}", if self.tb.am.reg.xl_sheet.is_empty() { String::new() } else { format!(" · sheet {}", self.tb.am.reg.xl_sheet) }));
        }
        let x = &self.tb.xl;
        if !x.galat.is_empty() {
            awas(ui, x.galat.clone());
        }
        let Some(r) = &x.rencana else {
            penjelas(ui, "Barisnya ditambahkan di bawah data terakhir pada sheet yang punya kolom Kode Poligon GC. Kolom rumus tidak disentuh.");
            return;
        };
        let (b, u) = (r.baru(), r.diperbarui());
        if x.selesai {
            ui.colored_label(HIJAU, tr(format!("{b} baris baru dan {u} diperbarui ditulis ke {}{}.", r.sheet, r.baris.iter().map(|q| q.baris).min().zip(r.baris.iter().map(|q| q.baris).max()).map_or(String::new(), |(a, z)| format!(" baris {a} – {z}")))));
            if let Some(c) = &r.cadangan {
                catatan(ui, format!("Cadangan: {}. Buka workbook di Excel, rumusnya dihitung ulang saat dibuka.", c.display()));
            }
            return;
        }
        ui.label(tr(format!("Sheet {} · judul di baris {} · kunci kolom {}", r.sheet, r.baris_header, r.kolom_kunci)));
        ui.label(tema::tebal(format!("{b} baris baru, {u} diperbarui, {} dilewati", r.lewat.len())));
        for (s, judul) in [(Status::Ditulis, "Diisi"), (Status::Rumus, "Kolom rumus, tidak ditimpa"), (Status::TidakAda, "Tidak ada di sheet, dilewati")] {
            let l: Vec<String> = r.peta.iter().filter(|q| q.2 == s).map(|q| if q.1.is_empty() { q.0.clone() } else { format!("{} → {}", q.0, q.1) }).collect();
            if !l.is_empty() {
                catatan(ui, format!("{judul}: {}", l.join(", ")));
            }
        }
        egui::CollapsingHeader::new(tr(format!("Baris yang ditulis ({})", r.baris.len()))).show(ui, |ui| {
            for q in r.baris.iter().take(40) {
                ui.small(format!("baris {} · {} · {}", q.baris, q.kode, if q.baru { "baru" } else { "diperbarui" }));
            }
            if r.baris.len() > 40 {
                ui.small(format!("… dan {} baris lagi", r.baris.len() - 40));
            }
        });
        for (k, a) in r.lewat.iter().take(12) {
            ui.small(format!("dilewati: {k} ({a})"));
        }
        for a in &r.peringatan {
            awas(ui, a.clone());
        }
        if b + u > 0 && ui.button(tema::tebal(format!("Kirim {} baris…", b + u))).clicked() {
            self.tanya_kirim_excel();
        }
    }

    // ---------- laporan periode ----------
    pub fn ui_periode(&mut self, ctx: &egui::Context) {
        if let Some(t) = self.tb.papan.take() {
            ctx.copy_text(t);
        }
        if !self.tb.jendela_periode || self.v.blok.is_none() {
            return;
        }
        let mut buka = true;
        let layar = ctx.content_rect().size();
        egui::Window::new(tr("Laporan periode")).id(egui::Id::unique("periode")).open(&mut buka).default_pos([layar.x * 0.22, 110.0]).default_size([(layar.x * 0.5).max(480.0), (layar.y * 0.7).max(360.0)]).max_size(layar).collapsible(false).show(ctx, |ui| {
            let a = &mut self.tb.periode;
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Periode"));
                pilihan(ui, "rp", &mut a.rentang, &Rentang::SEMUA, 110.0);
                ui.label(tr("Kelompokkan"));
                pilihan(ui, "rg", &mut a.grup, &Grup::SEMUA.map(|g| (g.0, g.2)), 150.0);
                if a.rentang == Rentang::Kustom {
                    ui.label(tr("Dari"));
                    tanggal(ui, "d1", &mut a.dari);
                    ui.label(tr("Sampai"));
                    tanggal(ui, "d2", &mut a.sampai);
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Target ton"));
                angka_boleh(ui, "tt", &mut a.target, "tidak ada", 80.0);
                ui.label(tr("Target kadar"));
                angka_boleh(ui, "tk", &mut a.target_kadar, "tidak ada", 80.0);
                ui.checkbox(&mut a.banding, tr("Bandingkan periode sebelumnya"));
                ui.checkbox(&mut a.tren, tr("Grafik tren"));
            });
            ui.separator();
            let (target_kadar, tren) = (a.target_kadar, a.tren);
            let Some((_, l)) = self.tb.laporan.clone() else {
                ui.spinner();
                return;
            };
            ui.label(tema::tebal(format!("{} · {} s/d {}", l.nama, tanggal_teks(&l.batas[0]), tanggal_teks(&l.batas[1]))));
            let mut hitung = false;
            if l.belum[0] > 0 {
                egui::Frame::new().fill(tema::awas_latar()).inner_margin(6).corner_radius(3).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr(format!("{} poligon di {} flitch belum punya tonase, jadi belum ikut dijumlahkan.", l.belum[0], l.belum[1])));
                        hitung = ui.button(tr("Hitung sekarang")).clicked();
                    });
                });
            }
            if l.total.n == 0 {
                catatan(ui, "Belum ada poligon as-mined yang sudah dihitung di periode ini.");
            } else {
                let u = self.v.atur.satuan();
                egui::ScrollArea::vertical().max_height(ui.available_height() - 40.0).show(ui, |ui| {
                    egui::Grid::new("prd").striped(true).show(ui, |ui| {
                        for t in ["Grup", "Poligon", "Ton", "BCM"].into_iter().chain(l.elemen.iter().map(String::as_str)) {
                            ui.label(tema::tebal(t));
                        }
                        ui.end_row();
                        for (k, j) in l.baris.iter().map(|b| (b.0.as_str(), &b.1)).chain([("TOTAL", &l.total)]) {
                            ui.label(if k == "TOTAL" { tema::tebal(k) } else { k.into() });
                            ui.monospace(j.n.to_string());
                            ui.monospace(angka_id(j.ton, 0));
                            ui.monospace(angka_id(j.bcm, 0));
                            for e in &l.elemen {
                                ui.monospace(bm_core::satuan::el_f(e, j.kadar(e), &u));
                            }
                            ui.end_row();
                        }
                    });
                    if let Some((r, j)) = &l.banding {
                        let d = l.total.ton - j.ton;
                        let p = if j.ton > 0.0 { format!(" ({}{}%)", if d >= 0.0 { "+" } else { "" }, angka_id(100.0 * d / j.ton, 1)) } else { String::new() };
                        ui.label(tr(format!("Periode sebelumnya {} s/d {}: {} t, {} poligon. Selisih {}{} t{p}.", tanggal_teks(&r[0]), tanggal_teks(&r[1]), angka_id(j.ton, 0), j.n, if d >= 0.0 { "+" } else { "" }, angka_id(d, 0))));
                    }
                    if let Some([t, p, d]) = l.capai {
                        let w = if p >= 100.0 { HIJAU } else if p >= 90.0 { Color32::from_rgb(0xe8, 0x59, 0x0c) } else { tema::awas() };
                        ui.colored_label(w, tr(format!("Target {} t: tercapai {}%, {} {} t.", angka_id(t, 0), angka_id(p, 1), if d >= 0.0 { "lebih" } else { "kurang" }, angka_id(d.abs(), 0))));
                    }
                    if let Some(t) = target_kadar.filter(|t| *t > 0.0) {
                        let g = l.total.kadar(&self.tb.am.par.attr);
                        if g.is_finite() {
                            ui.colored_label(if g >= t { HIJAU } else { tema::awas() }, tr(format!("Target kadar {}: aktual {}.", fmt(t), js::to_fixed(g, 2))));
                        }
                    }
                    if tren && l.tren.len() > 1 {
                        ui.label(tema::tebal(if l.per_minggu { "Ton per minggu" } else { "Ton per tanggal" }));
                        batang(ui, &l.tren);
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(l.total.n > 0, egui::Button::new(tr("Export CSV…"))).on_disabled_hover_text(tr("Laporan ini kosong")).clicked() {
                    self.ekspor_periode();
                }
                if self.tb.menghitung() {
                    ui.spinner();
                }
            });
            if hitung {
                self.hitung_belum();
            }
        });
        self.tb.jendela_periode = buka;
    }

    // ---------- plan ----------
    fn layar_tambang(&self, p: bm_core::poligon::P2) -> Pos2 {
        self.v.p2.ke_layar(p, self.v.layar, self.v.zx)
    }
    /// Label poligon dan titik pick-up; sub-blok dan garisnya digambar lewat GPU
    pub fn lukis_tambang(&self, p: &egui::Painter) {
        if !self.plan_tambang() {
            return;
        }
        let l = self.v.layar;
        let huruf = FontId::proportional(11.0);
        let teks = |di: Pos2, a: Align2, t: &str, w: Color32| {
            let g = p.layout_no_wrap(t.to_string(), huruf.clone(), w);
            let r = a.anchor_size(di, g.size());
            p.rect_filled(r.expand(2.0), 2.0, tema::panel().gamma_multiply(0.8));
            p.galley(r.min, g, w);
        };
        for q in self.tb.titik_tampil() {
            let di = self.layar_tambang(q.p);
            if !l.contains(di) {
                continue;
            }
            if q.atap {
                for s in [vec2(4.0, 4.0), vec2(4.0, -4.0)] {
                    p.line_segment([di - s, di + s], Stroke::new(2.0, UNGU));
                }
            } else {
                p.circle(di, 3.5, q.warna, Stroke::new(1.0, Color32::from_gray(20)));
            }
            if !q.label.is_empty() {
                teks(di + vec2(6.0, -4.0), Align2::LEFT_BOTTOM, &q.label, tema::tx());
            }
        }
        let b = self.bangku();
        let sedang = self.dig.edit.as_ref().and_then(|e| e.am.as_ref());
        for r in self.rinci_di(b).into_iter().filter(|r| r.aktif && Some(&r.id) != sedang) {
            let Some(i) = self.tb.cari(&r.id) else { continue };
            let di = self.layar_tambang(bm_core::lembar::titik_label(&self.tb.am.data.poligon[i].titik));
            if !l.contains(di) {
                continue;
            }
            teks(di, Align2::CENTER_BOTTOM, &r.kode, tema::tx());
            if r.ada {
                teks(di + vec2(0.0, 4.0), Align2::CENTER_TOP, &format!("{} t @ {}", angka_id(r.ton, 0), f(r.ga, 2)), tema::tx());
            }
        }
    }
    /// Titik pick-up, lalu poligon, di bawah kursor
    pub fn keterangan_tambang(&self, k: Pos2) -> Option<String> {
        if !self.plan_tambang() || self.dig.digit.is_some() || self.dig.edit.is_some() {
            return None;
        }
        let t = self.tb.titik_tampil().iter().map(|q| ((self.layar_tambang(q.p) - k).length(), q)).filter(|q| q.0 < 8.0).min_by(|a, b| a.0.total_cmp(&b.0));
        t.map(|q| q.1.ket.clone()).or_else(|| self.keterangan_poligon(self.v.p2.dari_layar(k, self.v.layar, self.v.zx)))
    }

    // ---------- mode kerja ----------
    pub fn bilah_mode(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let kini = mode_dari(&self.pilih);
            for (k, n, ket) in [(0, "Dig Block", "Alt+1: buka panel dig block terakhir, sembunyikan poligon as-mined"), (1, "As-Mined", "Alt+2: buka panel as-mined terakhir, tampilkan poligon as-mined")] {
                if ui.selectable_label(kini == Some(k), n).on_hover_text(ket).clicked() {
                    self.ke_mode(k);
                }
            }
            ui.separator();
            if ui.button(tr("Nol & simpan")).on_hover_text(tr("Alt+0: simpan project, lepas alat, kosongkan tampilan")).clicked() {
                self.nol_dan_simpan();
            }
        });
    }
    /// Tampilan dikosongkan sampai mode atau panel dipilih lagi
    pub fn ui_nol(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.4);
                ui.label(tema::tebal("Tampilan dikosongkan"));
                ui.label(tr(if self.v.kotor { "Project belum tersimpan." } else { "Project sudah disimpan." }));
                if ui.button(tr("Tampilkan lagi")).clicked() {
                    self.tb.nol = false;
                }
            });
        });
    }
}

fn ui_bawaan(ui: &mut egui::Ui, r: &mut Register) {
    egui::Grid::new("bawaan").num_columns(2).show(ui, |ui| {
        ui.label(tr("Pit / zona"));
        teks_tunda(ui, "pit", &mut r.pit, "mis. Z4", 110.0);
        ui.end_row();
        ui.label(tr("Tanggal"));
        tanggal(ui, "tgl", &mut r.tanggal);
        ui.end_row();
        ui.label(tr("Shift"));
        shift(ui, "shift", &mut r.shift);
        ui.end_row();
        ui.label(tr("Block"));
        teks_tunda(ui, "blok", &mut r.blok, "mis. 15", 110.0);
        ui.end_row();
    });
}
fn kotak_nomor(ui: &mut egui::Ui, r: &Rinci) {
    let c = rgb(&r.warna);
    let latar = Color32::from_rgb(c[0], c[1], c[2]);
    let (q, _) = ui.allocate_exact_size(vec2(24.0, 15.0), egui::Sense::hover());
    ui.painter().rect_filled(q, 2.0, latar);
    let gelap = c[0] as u32 * 299 + c[1] as u32 * 587 + c[2] as u32 * 114 < 128_000;
    ui.painter().text(q.center(), Align2::CENTER_CENTER, r.no, FontId::proportional(10.5), if gelap { Color32::WHITE } else { Color32::BLACK });
}
/// Diagram batang tonase
fn batang(ui: &mut egui::Ui, l: &[(String, f64)]) {
    let maks = l.iter().fold(0.0f64, |a, b| a.max(b.1)).max(1e-9);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 130.0), egui::Sense::hover());
    let lebar = (r.width() / l.len() as f32).min(80.0);
    let p = ui.painter();
    p.line_segment([egui::pos2(r.left(), r.bottom() - 16.0), egui::pos2(r.left() + lebar * l.len() as f32, r.bottom() - 16.0)], Stroke::new(1.0, tema::garis()));
    for (i, (n, t)) in l.iter().enumerate() {
        let x = r.left() + lebar * (i as f32 + 0.5);
        let h = (r.height() - 34.0) * (t / maks) as f32;
        let q = Rect::from_min_max(egui::pos2(x - lebar * 0.35, r.bottom() - 16.0 - h), egui::pos2(x + lebar * 0.35, r.bottom() - 16.0));
        p.rect_filled(q, 1.0, tema::pri());
        if lebar > 34.0 {
            p.text(q.center_top() - vec2(0.0, 2.0), Align2::CENTER_BOTTOM, angka_id(*t, 0), FontId::proportional(10.0), tema::tx());
            p.text(egui::pos2(x, r.bottom()), Align2::CENTER_BOTTOM, n.split_once('-').map_or(n.as_str(), |x| x.1), FontId::proportional(10.0), tema::redup());
        }
    }
}

struct Giliran {
    teks: String,
    /// `tanggal|shift` bila sudah terkunci
    kunci: Option<String>,
    akan: usize,
}
/// Isi tabel laporan as-mined yang siap ditampilkan
pub struct Tabel {
    shift: Vec<Giliran>,
    elemen: Vec<String>,
    /// tebal, isi
    pub baris: Vec<(bool, Vec<String>)>,
    pub awas: Vec<String>,
    pub n: usize,
    pub terkunci: usize,
    belum_lapor: usize,
}
impl Tabel {
    pub fn dari(h: &Konteks, s: &Saring) -> Tabel {
        let l = h.laporan(s);
        let elemen: Vec<String> = kunci_am::elemen_dari(&l).into_iter().take(3).collect();
        let harian = s.periode == Periode::Harian;
        let giliran = ["DS", "NS"].into_iter().filter(|x| s.shift.is_empty() || s.shift == *x).map(|x| {
            let k = format!("{}|{x}", s.tanggal);
            let q = h.am.data.kunci.get(&k);
            let p: Vec<_> = l.iter().filter(|i| i.x.shift == x).collect();
            let teks = match q {
                Some(q) => format!("{x} terkunci {}{}", bm_core::waktu::tampil_iso(&q.waktu), if q.lewat.is_empty() { String::new() } else { format!(" · {}", q.lewat) }),
                None if p.is_empty() => format!("{x}: tidak ada poligon"),
                None => format!("{x}: belum dilaporkan"),
            };
            Giliran { teks, akan: p.iter().filter(|i| !i.terkunci && i.st().is_some()).count(), kunci: q.map(|_| k) }
        });
        let shift = giliran.collect();
        let mut baris = vec![];
        let total = |n: String, l: &[bm_core::asmined::register::Info]| {
            let (t, _, g) = kunci_am::jumlah(l, &elemen);
            (true, [n, String::new(), angka_id(t, 1)].into_iter().chain(g.into_iter().map(|g| f(g, 3))).collect::<Vec<_>>())
        };
        let mut grup: Vec<String> = vec![];
        let kunci = |i: &bm_core::asmined::register::Info| if harian { i.x.shift.clone() } else { i.x.tanggal.clone() };
        for k in l.iter().map(kunci) {
            if !grup.contains(&k) {
                grup.push(k);
            }
        }
        for g in &grup {
            let p: Vec<_> = l.iter().filter(|i| &kunci(i) == g).cloned().collect();
            for i in &p {
                let blok = if i.x.blok.is_empty() { &i.kode } else { &i.x.blok };
                let t = if harian { String::new() } else { format!("{} ", tanggal_teks(&i.x.tanggal)) };
                let mut b = vec![format!("{t}{} · {}{}", i.x.shift, blok.chars().take(14).collect::<String>(), if i.terkunci { " (terkunci)" } else { "" }), fmt(i.x.b[0]), if i.st().is_some() { angka_id(i.ton, 1) } else { "belum dihitung".into() }];
                b.extend(elemen.iter().map(|e| if i.st().is_some() { f(i.el(e), 3) } else { "-".into() }));
                baris.push((false, b));
            }
            if grup.len() > 1 || !harian {
                baris.push(total(format!("Subtotal {}", if harian { g.clone() } else { tanggal_teks(g) }), &p));
            }
        }
        baris.push(total("TOTAL".into(), &l));
        let mut awas = vec![];
        let hit = |f: &dyn Fn(&bm_core::asmined::register::Info) -> bool| l.iter().filter(|i| f(i)).count();
        let n = hit(&|i| !i.x.tampal.is_empty());
        if n > 0 {
            awas.push(format!("{n} poligon bertampalan dengan poligon terkunci dan tidak dikurangkan."));
        }
        let n = hit(&|i| i.nominal());
        if n > 0 {
            awas.push(format!("{n} poligon memakai lantai nominal (RL bawah flitch) karena titik pick-up lantainya kurang dari 3. Tebalnya bisa terlalu besar bila lantai asli lebih tinggi."));
        }
        let n = hit(&|i| i.st().is_none());
        if n > 0 {
            awas.push(format!("{n} poligon belum dihitung, jadi tidak masuk total dan register."));
        }
        let (terkunci, belum_lapor) = (hit(&|i| i.terkunci), hit(&|i| i.st().is_some() && !i.terkunci));
        Tabel { shift, baris, awas, n: l.len(), terkunci, belum_lapor, elemen }
    }
}
/// Menu "tambah" untuk node dig block: jadikan poligon as-mined
pub fn butir_pindah(id: &str) -> Menu {
    let id = id.to_string();
    butir("Pindahkan ke As-Mined…", move |a| a.pindahkan_ke_asmined(&id))
}
/// Anak node flitch: poligon as-mined di flitch itu
pub fn simpul_flitch_am(a: &App, b: [f64; 2], id: &str) -> Option<Simpul> {
    let l = a.rinci_di(b);
    (!l.is_empty()).then(|| Simpul::baru(format!("{id}.am"), format!("As-mined ({})", l.len())).anak(l.iter().map(|r| App::simpul_poligon(r, format!("{id}.am.{}", r.id))).collect()))
}
