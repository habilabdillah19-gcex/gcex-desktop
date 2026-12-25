//! Panel Reporting block model, Per desain pit & progres, Ringkasan per RL, dan Topo × Pit.
use crate::bahasa::tr;
use crate::rapi::penjelas;
use crate::lapor::{Jadi, Slot};
use crate::pohon::{Menu, Simpul, butir};
use crate::ui_blok::angka;
use crate::ui_dig::{angka_boleh, catatan, pilih_teks, teks_tunda};
use crate::ui_spasial::pilih;
use crate::{App, tema};
use bm_core::reporting::{self as rp, Asal, Banding, Batas, Domain, Gaya, Hasil, Kelompok, Tabel};
use bm_core::satuan::el_f;
use bm_core::{js, topopit as tp, waktu};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, pos2, vec2};

pub const BATAS_BLOK: [(&str, &str); 3] = [("", "Semua blok"), ("bawah", "Di bawah topo × pit (sisa in-situ)"), ("pit", "Di antara topo & pit (yang akan ditambang)")];
const BIRU: Color32 = Color32::from_rgb(0x4a, 0x6f, 0xc4);
const JINGGA: Color32 = Color32::from_rgb(0xe8, 0x59, 0x0c);

fn awas(ui: &mut egui::Ui, t: impl Into<String>) {
    ui.add(egui::Label::new(egui::RichText::new(tr(t)).small().color(tema::awas())).wrap());
}
fn judul(ui: &mut egui::Ui, t: &str) {
    ui.label(tema::judul_seksi(t));
}
/// Pilihan dari daftar (nilai, teks); `true` = berganti
pub fn daftar<T: PartialEq + Clone>(ui: &mut egui::Ui, id: &str, v: &mut T, l: &[(T, String)], kosong: &str, lebar: f32) -> bool {
    let t = l.iter().find(|x| x.0 == *v).map_or(kosong, |x| &x.1);
    let mut ubah = false;
    egui::ComboBox::from_id_salt(id).selected_text(tr(t)).width(lebar).truncate().show_ui(ui, |ui| {
        for (x, n) in l {
            ubah |= ui.selectable_value(v, x.clone(), tr(n)).changed();
        }
    });
    ubah
}
/// RL boleh kosong, disimpan sebagai teks seperti HTML
fn rl_boleh(ui: &mut egui::Ui, id: &str, v: &mut String) {
    let mut n = Some(js::number(v)).filter(|n| !v.trim().is_empty() && n.is_finite());
    if angka_boleh(ui, id, &mut n, "tanpa batas", 90.0) {
        *v = n.map_or(String::new(), js::angka);
    }
}
pub fn tabel(ui: &mut egui::Ui, id: &str, t: &Tabel, kiri: usize) {
    let tinggi = ui.spacing().interact_size.y;
    egui::ScrollArea::both().id_salt(id).max_height(420.0).auto_shrink([false, true]).show(ui, |ui| {
        egui::Grid::new(id).striped(true).min_row_height(tinggi).show(ui, |ui| {
            for k in &t.kepala {
                ui.label(tema::tebal(k));
            }
            ui.end_row();
            for (g, b) in &t.isi {
                for (i, x) in b.iter().enumerate() {
                    let x = egui::RichText::new(x);
                    let x = match g {
                        Gaya::Jumlah => x.strong(),
                        Gaya::Samar => x.color(tema::redup()),
                        Gaya::Biasa => x,
                    };
                    if i < kiri {
                        ui.label(x);
                    } else {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(x.monospace()));
                    }
                }
                ui.end_row();
            }
        });
    });
}
/// Tonase dan kadar per cut-off: dua baris dengan sumbu cut-off yang sama
fn grafik(ui: &mut egui::Ui, h: &Hasil) {
    let k = h.atribut.iter().position(|a| *a == h.kadar).unwrap_or(0);
    let d: Vec<(f64, f64, f64)> = h.cut.iter().zip(&h.baris).map(|(c, g)| { let t = rp::total(g); (*c, t.ton, if t.s.is_empty() { f64::NAN } else { t.kadar(k) }) }).collect();
    let n = d.len();
    if n < 2 {
        return;
    }
    let w = ui.available_width().min(460.0);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 210.0), Sense::hover());
    let p = ui.painter_at(r);
    let (f, lebar) = (FontId::proportional(10.0), r.width() / n as f32);
    let x = |i: usize| r.left() + (i as f32 + 0.5) * lebar;
    let atas = Rect::from_min_max(r.min + vec2(0.0, 30.0), pos2(r.right(), r.top() + 112.0));
    let bawah = Rect::from_min_max(pos2(r.left(), r.top() + 150.0), pos2(r.right(), r.bottom() - 20.0));
    p.text(r.left_top(), Align2::LEFT_TOP, "Tonase (kt)", f.clone(), BIRU);
    p.text(pos2(r.left(), atas.bottom() + 6.0), Align2::LEFT_TOP, format!("Kadar {} ({})", h.kadar, h.satuan.get(k).map_or("", String::as_str)), f.clone(), JINGGA);
    let maks = d.iter().map(|q| q.1).fold(0.0, f64::max);
    let sah = |v: f64| v.is_finite();
    let (g0, g1) = d.iter().filter(|q| sah(q.2)).fold((f64::MAX, f64::MIN), |a, q| (a.0.min(q.2), a.1.max(q.2)));
    let y = |v: f64| bawah.bottom() - if g1 > g0 { ((v - g0) / (g1 - g0)) as f32 * bawah.height() } else { bawah.height() / 2.0 };
    p.line_segment([atas.left_bottom(), atas.right_bottom()], Stroke::new(1.0, tema::garis()));
    // label rapat dijarangkan
    let tiap = (44.0 / lebar).ceil().max(1.0) as usize;
    for (i, q) in d.iter().enumerate() {
        let t = if maks > 0.0 { (q.1 / maks) as f32 * atas.height() } else { 0.0 };
        let b = (lebar * 0.62).min(46.0);
        p.rect_filled(Rect::from_min_max(pos2(x(i) - b / 2.0, atas.bottom() - t), pos2(x(i) + b / 2.0, atas.bottom())), 1.0, BIRU);
        if i > 0 && sah(q.2) && sah(d[i - 1].2) {
            p.line_segment([pos2(x(i - 1), y(d[i - 1].2)), pos2(x(i), y(q.2))], Stroke::new(2.0, JINGGA));
        }
        if sah(q.2) {
            p.circle_filled(pos2(x(i), y(q.2)), 3.0, JINGGA);
        }
        if i % tiap == 0 {
            p.text(pos2(x(i), atas.bottom() - t - 1.0), Align2::CENTER_BOTTOM, js::ribuan_id(q.1 / 1000.0, 1), f.clone(), tema::tx());
            p.text(pos2(x(i), r.bottom()), Align2::CENTER_BOTTOM, format!("≥ {}", js::angka(q.0)), f.clone(), tema::redup());
            if sah(q.2) {
                p.text(pos2(x(i), y(q.2) - 4.0), Align2::CENTER_BOTTOM, js::ribuan_id(q.2, 3), f.clone(), tema::tx());
            }
        }
    }
    if let Some(q) = resp.hover_pos().and_then(|q| d.get(((q.x - r.left()) / lebar) as usize)) {
        resp.on_hover_text(tr(format!("≥ {}: {} t · kadar {}", js::angka(q.0), js::ribuan_id(q.1, 0), js::ribuan_id(q.2, 3))));
    }
}

impl App {
    // ---------- pohon ----------
    pub fn simpul_blok(&self, s: Simpul) -> Simpul {
        let impor = butir("Import block model dari file (.mdl / CSV)…", |a: &mut App| a.pilih_impor());
        let Some(m) = self.v.model() else { return s.menu(vec![impor]) };
        let l = &self.lp;
        let rep = Simpul::baru("bm.rep", "Laporan model dalam constraint").ket(l.hasil.as_ref().map_or(String::new(), |h| format!("{} blok", js::ribuan(h.h.n[0])))).anak(vec![
            Simpul::baru("bm.rep.1", "Atribut & ringkasan per RL"),
            Simpul::baru("bm.rep.2", "Constraint"),
            Simpul::baru("bm.rep.3", "Hasil grade × tonase"),
            Simpul::baru("bm.rep.m", "Metode tonase: Surpac dan GC-Ex"),
            Simpul::baru("rep.x", "Per desain pit & progres topo-ke-topo")
                .ket(l.pit.as_ref().map_or(String::new(), |h| if h.h.topo.is_some() { format!("{} pit", h.h.baris.len()) } else { "progres".into() }))
                .menu(vec![
                    butir("Laporan per desain pit", |a| a.buka_progres(false)),
                    butir("Progres penambangan topo-ke-topo", |a| a.buka_progres(true)),
                    Menu::Garis,
                    butir("Hitung ulang", |a| {
                        a.pilih = "rep.x".into();
                        a.jalankan_progres();
                    }),
                    butir("Export CSV hasil terakhir…", |a| a.lapor_csv(2)),
                ]),
        ]);
        s.ket(format!("{} blok", js::ribuan(m.n)))
            .centang(self.v.tampak, |a, on| {
                a.v.tampak = on;
                a.tampilan_berubah();
            })
            .menu(vec![
                impor,
                butir("Laporan grade × tonase model (dalam constraint)", |a| a.pilih = "bm.rep".into()),
                butir("Ringkasan seluruh model per RL…", |a| a.pilih = "bm.rl".into()),
                Menu::Garis,
                butir("Hapus block model…", |a| a.dialog = Some(crate::sesi::Dialog::HapusBlok)),
            ])
            .anak(vec![rep, Simpul::baru("bm.rl", "Ringkasan seluruh model per RL")])
    }
    fn buka_progres(&mut self, topo: bool) {
        self.pilih = "rep.x".into();
        self.lp.prog.topo_mode = topo;
    }
    pub fn simpul_topopit(&self) -> Simpul {
        let i = tp::letak(&self.sp.ruj);
        let s = Simpul::baru("sp.tp", tp::NAMA).redup(i.is_none());
        let Some(i) = i else { return s.menu(vec![butir("Gabungkan topografi × desain pit", |a| a.gabungkan())]) };
        let m = &self.sp.ruj.muka[i];
        let garis = tp::garis_tampil(m);
        s.ket(if self.tp_usang() { "usang".into() } else { format!("{} segitiga", js::ribuan(m.m.t.len())) })
            .centang(m.tampak, move |a, on| {
                a.sp.ruj.muka[i].tampak = on;
                a.rujukan_berubah();
            })
            .menu(vec![
                butir("Hitung ulang dari topografi & desain pit", |a| a.gabungkan()),
                butir("Ekspor DTM + STR…", |a| a.ekspor_gabungan()),
                Menu::Butir("Garis kontur topografi & jenjang pit".into(), Some(garis), crate::pohon::aksi(move |a| a.setel_garis_gabungan(!garis))),
                Menu::Garis,
                butir("Hapus permukaan gabungan…", |a| a.tanya_hapus_gabungan()),
            ])
    }

    // ---------- batas permukaan blok ----------
    /// `TP.uiRow`; `true` = berubah
    pub fn ui_batas_blok(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.sumber_lapor() else { return };
        let [t, p] = self.kunci_tp(&s);
        let p = p.filter(|p| t.as_ref() != Some(p));
        let mut v = self.batas_blok().to_string();
        let lama = v.clone();
        ui.label(tr("Batas permukaan"));
        ui.add_enabled_ui(t.is_some() || !v.is_empty(), |ui| {
            let l: Vec<_> = BATAS_BLOK.iter().filter(|x| x.0 != "pit" || p.is_some() || v == "pit").map(|x| (x.0.to_string(), x.1.to_string())).collect();
            daftar(ui, "tpb", &mut v, &l, "", 250.0);
        });
        if v != lama {
            self.setel_batas_blok(&v);
        }
        if t.is_none() {
            catatan(ui, "Belum ada topografi di Data Spasial.");
            if !v.is_empty() {
                awas(ui, "Tanpa topografi tidak ada blok yang lolos batas ini.");
            }
        } else {
            catatan(ui, format!("Titik pusat blok terhadap {} × {}. Bekerja bersama cut-off dan kelas di atas. Tonase dig block ikut hanya bila \"Hanya blok yang lolos filter\" menyala; tonase as-mined tidak pernah ikut.", tp::nama(t.as_deref()), tp::nama(p.as_deref())));
        }
        if self.lp.hanya {
            awas(ui, "Hanya blok terlapor yang tampil. Tonase dig block ikut hanya bila \"Hanya blok yang lolos filter\" menyala; tonase as-mined tidak pernah ikut.");
            if ui.button(tr("Tampilkan semua blok")).clicked() {
                self.tampilkan_terlapor(false);
            }
        }
    }

    // ---------- Topo × Pit ----------
    fn tp_usang(&self) -> bool {
        // sumber yang sudah disusun saja: pohon dilukis tiap frame
        let Some(m) = tp::letak(&self.sp.ruj).map(|i| &self.sp.ruj.muka[i]) else { return false };
        self.lp.sumber_siap().is_some_and(|s| tp::usang(s, m))
    }
    pub fn ui_topopit(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.sumber_lapor() else {
            catatan(ui, "Menyusun permukaan…");
            return;
        };
        let k = self.kunci_tp(&s);
        let l = tp::daftar(&s);
        for (i, n) in ["Topografi", "Desain pit"].into_iter().enumerate() {
            ui.label(n);
            let mut v = k[i].clone().unwrap_or_default();
            if daftar(ui, n, &mut v, &l, "(belum ada)", 250.0) {
                self.lp.sumber_tp[i] = v;
            }
        }
        let i = tp::letak(&self.sp.ruj);
        let siap = k.iter().all(Option::is_some) && !self.lp.gabung_jalan;
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(siap, egui::Button::new(tr(if i.is_some() { "Hitung ulang" } else { "Gabungkan topografi × desain pit" }))).on_disabled_hover_text(tr("Pilih topografi dan desain pit dulu")).clicked() {
                self.gabungkan();
            }
            if i.is_some() && ui.button(tr("Ekspor DTM + STR…")).clicked() {
                self.ekspor_gabungan();
            }
        });
        if self.lp.gabung_jalan {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr("Menggabungkan…"));
            });
        }
        if let Some(i) = i {
            let m = &mut self.sp.ruj.muka[i];
            let mut garis = tp::garis_tampil(m);
            let mut ubah = ui.checkbox(&mut m.tampak, tr("Tampilkan permukaan gabungan")).changed();
            let g = ui.checkbox(&mut garis, tr("Garis kontur topografi & jenjang pit")).changed();
            ui.horizontal(|ui| {
                ui.label(tr("Opasitas"));
                ubah |= ui.add(egui::Slider::new(&mut m.op, 0.1..=1.0).step_by(0.05)).changed();
            });
            if g {
                self.setel_garis_gabungan(garis);
            } else if ubah {
                self.rujukan_berubah();
            }
        }
        penjelas(ui, "Permukaan yang lebih rendah antara topografi dan desain pit; garis potongnya dihitung tepat. Bawaannya Data Spasial, sama dengan Reporting. Permukaan DTM atau survei di Data Referensi juga bisa dipilih.");
        let kurang: Vec<&str> = [(&k[0], "topografi"), (&k[1], "desain pit")].iter().filter(|x| x.0.is_none()).map(|x| x.1).collect();
        if !kurang.is_empty() {
            awas(ui, format!("Belum ada {}.", kurang.join(" dan ")));
        }
        if self.tp_usang() {
            awas(ui, "Topografi atau desain pit sudah berganti. Klik Hitung ulang.");
        }
        let (t, w) = &self.lp.pesan_tp;
        if !t.is_empty() {
            if *w { awas(ui, t) } else { catatan(ui, t) }
        }
    }

    // ---------- Reporting ----------
    fn ui_jalan(&mut self, ui: &mut egui::Ui) {
        if let Some((_, n)) = self.lp.jalan {
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.label(self.lp.maju.clone().unwrap_or(format!("{n}…")));
            });
        }
        if !self.lp.galat.is_empty() {
            awas(ui, self.lp.galat.clone());
        }
    }
    fn ui_hasil_basi(&self, ui: &mut egui::Ui, j: usize) {
        if self.basi()[j] {
            awas(ui, "Setelan atau datanya berubah sesudah hasil ini dihitung. Hitung lagi untuk angka terbaru.");
        }
    }
    pub fn ui_reporting(&mut self, ui: &mut egui::Ui) {
        self.siapkan_lapor();
        let Some(m) = self.v.model().cloned() else {
            catatan(ui, "Belum ada block model. Import dulu di node Block Model.");
            return;
        };
        let id = self.pilih.clone();
        if id == "bm.rl" {
            return self.ui_ringkas(ui);
        }
        let kini = match id.as_str() {
            "bm.rep" => if self.lp.hasil.is_some() { "bm.rep.3" } else { "bm.rep.1" },
            x => x,
        };
        ui.horizontal_wrapped(|ui| {
            for (n, t) in [("bm.rep.1", "Atribut"), ("bm.rep.2", "Constraint"), ("bm.rep.3", "Hasil"), ("rep.x", "Pit & progres"), ("bm.rep.m", "Metode tonase")] {
                if ui.selectable_label(kini == n, tr(t)).clicked() {
                    self.pilih = n.into();
                }
            }
        });
        ui.separator();
        self.ui_jalan(ui);
        match kini {
            "bm.rep.1" => {
                catatan(ui, format!("Tonase × kadar block model {} ({} blok dimuat) di dalam constraint. Blok dinilai dari titik pusatnya, seperti Surpac; blok induk octree dipecah dulu ke ukuran sub-blok minimum.", m.nama, js::ribuan(m.n)));
                if self.rl_dari_berkas() {
                    awas(ui, "Hanya sebagian blok yang dimuat saat import, jadi hanya bagian itu yang dihitung di sini.");
                }
                self.ui_rep_atribut(ui, &m);
            }
            "bm.rep.2" => self.ui_rep_batas(ui, &m),
            "rep.x" => self.ui_progres(ui),
            "bm.rep.m" => self.ui_metode(ui, &m),
            _ => self.ui_rep_hasil(ui),
        }
    }
    fn ui_rep_atribut(&mut self, ui: &mut egui::Ui, m: &bm_core::model::Model) {
        let flitch = self.v.flitch.map(|f| f.1);
        let u = &self.v.atur;
        let Some(o) = self.lp.atur.as_mut() else { return };
        judul(ui, "Atribut yang dilaporkan");
        penjelas(ui, "Logam: g/t dan ppm menjadi gram, % menjadi ton logam.");
        for a in m.num.keys() {
            let mut on = o.atribut.contains(a);
            ui.horizontal(|ui| {
                if ui.checkbox(&mut on, a).changed() {
                    o.centang(a, on, u);
                }
                if on {
                    let mut s = o.satuan_dari(a).to_string();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if daftar(ui, a, &mut s, &["g/t", "ppm", "ppb", "%"].map(|s| (s.to_string(), s.to_string())), "", 60.0) {
                            o.satuan.insert(a.clone(), s);
                        }
                    });
                }
            });
        }
        let num: Vec<String> = m.num.keys().cloned().collect();
        egui::Grid::new("rep1").num_columns(2).show(ui, |ui| {
            ui.label(tr("Atribut untuk cut-off"));
            daftar(ui, "rep_gr", &mut o.kadar, &num.iter().map(|a| (a.clone(), a.clone())).collect::<Vec<_>>(), "", 130.0);
            ui.end_row();
            ui.label(tr("Cut-off"));
            teks_tunda(ui, "rep_cut", &mut o.cutoff, "0, 0.3, 0.5, 1, 2", 130.0);
            ui.end_row();
        });
        catatan(ui, format!("Densitas: {}. Diatur di node Block Model, bagian Filter & SG.", if u.sg_kol.is_empty() { format!("SG tetap {}", js::angka(u.sg)) } else { format!("kolom {}", u.sg_kol) }));
        judul(ui, "Pengelompokan");
        let mut l = vec![(Kelompok::Tanpa, "Tanpa grup".to_string()), (Kelompok::Bench, "Per RL (bench / flitch)".into())];
        if !m.kat.is_empty() {
            l.push((Kelompok::Kategori, "Per atribut kategori".into()));
        }
        daftar(ui, "rep_grp", &mut o.grup, &l, "", 200.0);
        if o.grup == Kelompok::Kategori {
            let l: Vec<_> = m.kat.keys().map(|k| (k.clone(), k.clone())).collect();
            if !m.kat.contains_key(&o.kat_attr) {
                o.kat_attr = l.first().map_or(String::new(), |k| k.0.clone());
            }
            daftar(ui, "rep_kat", &mut o.kat_attr, &l, "", 200.0);
        }
        if o.grup == Kelompok::Bench {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Tinggi (m)"));
                angka(ui, &mut o.tinggi, 0.5, 0.0..=1000.0);
                ui.label(tr("RL acuan"));
                angka(ui, &mut o.acuan, 1.0, -10000.0..=10000.0);
                if ui.add_enabled(flitch.is_some(), egui::Button::new(tr("Samakan dengan flitch aktif"))).on_disabled_hover_text(tr("Belum ada flitch aktif")).clicked()
                    && let Some(f) = flitch
                {
                    (o.tinggi, o.acuan) = (js::r_fixed(f[0] - f[1], 3), f[0]);
                }
            });
            penjelas(ui, "Batas RL = RL acuan ± kelipatan tinggi. Blok masuk RL menurut titik pusatnya.");
        }
        if m.num.contains_key("sb_frac") {
            ui.checkbox(&mut o.frac, tr("Timbang volume dan tonase dengan proporsi sub-blok (sb_frac)"));
            penjelas(ui, "Dinyalakan: blok di perbatasan solid dihitung sebagian, sama dengan laporan di GC-Ex Drill Hole. Dimatikan (bawaan): dihitung utuh menurut titik pusatnya, cara Surpac.");
        }
        if ui.button(tr("Lanjut ke constraint")).clicked() {
            self.pilih = "bm.rep.2".into();
        }
    }
    fn ui_rep_batas(&mut self, ui: &mut egui::Ui, m: &bm_core::model::Model) {
        let Some(s) = self.sumber_lapor() else {
            catatan(ui, "Menyusun permukaan…");
            return;
        };
        let poli = self.poligon_lapor();
        let semua = s.daftar();
        let ada = [Asal::Topo, Asal::Pit].map(|a| semua.contains(&a));
        let muka: Vec<(usize, String)> = s.ruj.muka.iter().enumerate().map(|(i, w)| (i, w.m.nama.clone())).collect();
        let Some(o) = self.lp.atur.as_mut() else { return };
        judul(ui, "Domain / volume");
        let mut l = vec![(Domain::Semua, "Semua blok (tanpa batas domain)".to_string())];
        l.extend(m.kat.keys().map(|k| (Domain::Kategori(k.clone()), format!("Atribut kategori: {k}"))));
        l.extend(muka.iter().map(|(i, n)| (Domain::Solid(*i), format!("Di dalam wireframe: {n}"))));
        if daftar(ui, "rep_dom", &mut o.domain, &l, "", 260.0) {
            o.kat_mati.clear();
        }
        if let Domain::Kategori(k) = &o.domain
            && let Some(c) = m.kat.get(k)
        {
            egui::ScrollArea::vertical().id_salt("rep_kat").max_height(180.0).show_rows(ui, ui.spacing().interact_size.y, c.kamus.len(), |ui, r| {
                for i in r {
                    let d = &c.kamus[i];
                    let mut on = !o.kat_mati.contains(d);
                    if ui.checkbox(&mut on, tr(format!("{} ({})", if d.is_empty() { "(kosong)" } else { d }, js::ribuan(c.jumlah[i])))).changed() {
                        if on { o.kat_mati.retain(|x| x != d) } else { o.kat_mati.push(d.clone()) }
                    }
                }
            });
        }
        judul(ui, "Permukaan");
        daftar(ui, "rep_surf", &mut o.batas, &[(Batas::Tidak, "Tanpa batas permukaan".into()), (Batas::Topo, "Di bawah topografi (sisa / remaining)".into()), (Batas::Pit, "Di dalam desain pit (antara pit & topografi)".into())], "", 260.0);
        let kurang: Vec<&str> = [(o.batas != Batas::Tidak && !ada[0], "topografi"), (o.batas == Batas::Pit && !ada[1], "desain pit")].iter().filter(|x| x.0).map(|x| x.1).collect();
        if !kurang.is_empty() {
            awas(ui, format!("Belum ada {}. Import di node Data Spasial.", kurang.join(" dan ")));
        } else if o.batas != Batas::Tidak {
            let l: Vec<&str> = [(Asal::Topo, "topografi"), (Asal::Pit, "desain pit")].iter().filter(|x| (x.0 == Asal::Topo || o.batas == Batas::Pit) && s.bukan_dtm(x.0)).map(|x| x.1).collect();
            if l.is_empty() {
                penjelas(ui, "Permukaannya berupa segitiga DTM, sama dengan yang dipakai Surpac. Blok di luar jangkauannya tidak dilaporkan.");
            } else {
                awas(ui, format!("Untuk rekonsiliasi: {} berasal dari string / titik, bukan DTM. Segitiganya dibuat sendiri (string dirapatkan 2 m), jadi di tepi pit dan breakline hasilnya bisa sedikit berbeda dari report Surpac. Untuk angka yang sama persis, import DTM Surpac yang sama.", l.join(" dan ")));
            }
        }
        judul(ui, "Batas DTM tambahan");
        if o.dtm.is_empty() {
            penjelas(ui, "Misalnya di bawah batas oksidasi, atau di atas survei akhir bulan (DTM di Data Referensi).");
        }
        let mut hapus = None;
        for (i, (k, di_atas)) in o.dtm.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                daftar(ui, &format!("sx{i}"), k, &muka, "(tidak ada)", 140.0);
                daftar(ui, &format!("sy{i}"), di_atas, &[(false, "di bawah".into()), (true, "di atas".into())], "", 70.0);
                if ui.small_button("✕").on_hover_text(tr("Hapus batas ini")).clicked() {
                    hapus = Some(i);
                }
            });
        }
        if let Some(i) = hapus {
            o.dtm.remove(i);
        }
        if ui.add_enabled(!muka.is_empty(), egui::Button::new(tr("Tambah batas DTM"))).on_disabled_hover_text(tr("Belum ada permukaan di Data Referensi")).clicked() {
            o.dtm.push((muka[0].0, false));
        }
        if o.batas != Batas::Tidak || !o.dtm.is_empty() {
            judul(ui, "Blok di batas permukaan");
            daftar(ui, "rep_sf", &mut o.proporsi, &[(false, "Cara Surpac: titik pusat blok (bawaan)".into()), (true, "Cara GC-Ex: proporsi volume blok".into())], "", 260.0);
            if o.proporsi {
                daftar(ui, "rep_sfn", &mut o.kolom, &[2, 4, 6, 8].map(|n| (n, format!("{n} × {n} kolom per blok"))), "", 160.0);
                awas(ui, "Blok yang terpotong permukaan dihitung sebagian. Angkanya tidak sama dengan report Surpac; untuk audit pakai cara Surpac.");
            }
        }
        judul(ui, "Elevasi & area");
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("RL min"));
            rl_boleh(ui, "z0", &mut o.z0);
            ui.label(tr("RL maks"));
            rl_boleh(ui, "z1", &mut o.z1);
        });
        let mut l = vec![(String::new(), "Tanpa poligon".to_string())];
        l.extend(poli.iter().map(|p| (p.id.clone(), p.label.clone())));
        if !l.iter().any(|x| x.0 == o.poligon) {
            o.poligon.clear();
        }
        ui.horizontal(|ui| {
            daftar(ui, "rep_poli", &mut o.poligon, &l, "", 180.0);
            daftar(ui, "rep_pl", &mut o.poli_luar, &[(false, "di dalam".into()), (true, "di luar".into())], "", 70.0);
        });
        judul(ui, "Filter atribut");
        ui.horizontal(|ui| {
            pilih_teks(ui, "rep_fa", &mut o.f_attr, "(tanpa filter)", &m.num.keys().cloned().collect::<Vec<_>>(), 110.0);
            if !o.f_attr.is_empty() {
                daftar(ui, "rep_fo", &mut o.f_op, &[(Banding::Ge, "≥".into()), (Banding::Le, "≤".into()), (Banding::Eq, "=".into())], "", 40.0);
                rl_boleh(ui, "fv", &mut o.f_nilai);
            }
        });
        let mut string = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Import string…")).on_hover_text(tr("String Surpac / DXF untuk poligon area")).clicked() {
                string = true;
            }
        });
        let mut hanya = self.lp.hanya;
        if ui.checkbox(&mut hanya, tr("Tampilkan hanya blok terlapor")).changed() {
            self.tampilkan_terlapor(hanya);
        }
        if string {
            self.pilih_tali();
        }
        if ui.add_enabled(self.lp.jalan.is_none(), egui::Button::new(tr("Hitung reporting"))).on_disabled_hover_text(tr("Tunggu hitungan yang sedang berjalan")).clicked() {
            self.jalankan_reporting(hanya);
        }
    }
    fn ui_cutoff(ui: &mut egui::Ui, id: &str, h: &Hasil, ci: &mut usize) {
        if h.cut.len() > 1 {
            ui.horizontal(|ui| {
                ui.label(tr(format!("Cut-off {}", h.kadar)));
                daftar(ui, id, ci, &h.cut.iter().enumerate().map(|(i, c)| (i, format!("≥ {}", js::angka(*c)))).collect::<Vec<_>>(), "", 90.0);
            });
        }
    }
    fn ui_rep_hasil(&mut self, ui: &mut egui::Ui) {
        let Some(Jadi { h, jam, .. }) = &self.lp.hasil else {
            catatan(ui, "Belum ada hasil. Atur atribut dan constraint, lalu klik Hitung reporting.");
            if ui.button(tr("Buka constraint")).clicked() {
                self.pilih = "bm.rep.2".into();
            }
            return;
        };
        let (h, jam) = (h.clone(), *jam);
        self.ui_hasil_basi(ui, 0);
        ui.label(tema::tebal(format!("{} dari {} blok memenuhi constraint", js::ribuan(h.n[0]), js::ribuan(h.n[1]))));
        catatan(ui, format!("{} · {}", h.deskripsi(), waktu::tampil(jam)));
        catatan(ui, format!("Dikeluarkan: {}", h.dikeluarkan()));
        judul(ui, "Grade × tonase per cut-off");
        tabel(ui, "rep_t", &h.tabel_cutoff(), 1);
        grafik(ui, &h);
        if h.grup != Kelompok::Tanpa {
            judul(ui, if h.grup == Kelompok::Bench { "Ringkasan per RL" } else { "Per kategori" });
            Self::ui_cutoff(ui, "rep_ci", &h, &mut self.lp.ci);
            tabel(ui, "rep_g", &h.tabel_grup(self.lp.ci), 1);
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Export CSV…")).clicked() {
                self.lapor_csv(0);
            }
            let on = self.lp.hanya;
            if ui.button(tr(if on { "Tampilkan semua blok" } else { "Tampilkan hanya blok terlapor" })).clicked() {
                self.tampilkan_terlapor(!on);
            }
        });
    }
    fn ui_metode(&mut self, ui: &mut egui::Ui, m: &bm_core::model::Model) {
        let Some(o) = &self.lp.atur else { return };
        penjelas(ui, "Atribut, cut-off, domain, poligon, permukaan, dan SG diambil dari Atribut dan Constraint. Yang dibandingkan hanya aturan blok perbatasan.");
        penjelas(ui, "Cara Surpac (bawaan, untuk audit): blok dihitung utuh menurut titik pusatnya.");
        let a = rp::attr_frac(m);
        let batas = o.batas != Batas::Tidak || !o.dtm.is_empty();
        let l: Vec<String> = a.map(|a| format!("di dalam solid (atribut {a})")).into_iter().chain(batas.then(|| format!("terhadap permukaan ({0} × {0} kolom)", o.kolom))).collect();
        if l.is_empty() {
            awas(ui, "Block model ini tidak punya atribut sb_frac, dan tidak ada batas permukaan di Constraint. Kedua metode akan menghasilkan angka yang sama.");
        } else {
            catatan(ui, format!("Cara GC-Ex: blok perbatasan ditimbang proporsi volumenya {}.", l.join(" dan ")));
        }
        if ui.add_enabled(self.lp.jalan.is_none(), egui::Button::new(tr("Hitung kedua metode"))).on_disabled_hover_text(tr("Tunggu hitungan yang sedang berjalan")).clicked() {
            self.jalankan_metode();
        }
        let Some(Jadi { h, jam, .. }) = &self.lp.metode else { return };
        let (h, jam) = (h.clone(), *jam);
        self.ui_hasil_basi(ui, 1);
        judul(ui, "Hasil");
        catatan(ui, format!("{} · {} · {}", h.surpac.label, h.surpac.sg, waktu::tampil(jam)));
        if let Some(p) = h.gcex.as_ref().filter(|_| h.ada_batas) {
            catatan(ui, format!("{} blok di batas permukaan dihitung sebagian pada cara GC-Ex. Blok yang titik pusatnya di luar batas tetapi sebagian volumenya di dalam ikut terhitung, jadi jumlah bloknya bisa bertambah.", js::ribuan(p.sebagian[1])));
        }
        if let Some(r) = h.rinci.as_ref().filter(|_| h.gcex.is_some()) {
            catatan(ui, format!("Atribut {} di {} blok: {} seluruhnya di dalam solid, {} di perbatasan, {} seluruhnya di luar{}.", r.attr, js::ribuan(r.n), js::ribuan(r.penuh), js::ribuan(r.tepi), js::ribuan(r.nol), if r.lain > 0 { format!(", {} tanpa nilai", js::ribuan(r.lain)) } else { String::new() }));
        }
        tabel(ui, "met_t", &h.tabel(), 2);
        if ui.button(tr("Export CSV…")).clicked() {
            self.lapor_csv(1);
        }
    }
    fn ui_progres(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.sumber_lapor() else {
            catatan(ui, "Menyusun permukaan…");
            return;
        };
        penjelas(ui, "Atribut, cut-off, pengelompokan, domain, poligon, dan SG diambil dari Atribut dan Constraint. Yang diganti di sini hanya permukaan atas dan bawah.");
        let l: Vec<(Option<Asal>, String)> = s.daftar().into_iter().map(|a| (Some(a), s.label(a))).collect();
        let p = &mut self.lp.prog;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut p.topo_mode, false, tr("Per desain pit"));
            ui.selectable_value(&mut p.topo_mode, true, tr("Progres topo-ke-topo"));
        });
        p.topo = p.topo.or(l.first().and_then(|x| x.0));
        p.atas = p.atas.or(l.first().and_then(|x| x.0));
        p.bawah = p.bawah.or(l.get(1).and_then(|x| x.0));
        let mut file = None;
        const TOMBOL: &str = "Pilih file (STR / DXF / CSV / DTM)…";
        if p.topo_mode {
            for (id, t, v, sl) in [("ta", "Topografi atas (lebih awal)", &mut p.atas, Slot::Atas), ("tb", "Topografi bawah (lebih baru)", &mut p.bawah, Slot::Bawah)] {
                judul(ui, t);
                daftar(ui, id, v, &l, "(belum ada)", 260.0);
                if ui.push_id(id, |ui| ui.button(TOMBOL).clicked()).inner {
                    file = Some(sl);
                }
            }
            ui.checkbox(&mut p.semua, tr("Laporkan semua atribut kadar, bukan hanya yang dicentang di Atribut"));
            penjelas(ui, "Material tergali di antara dua survei = blok di bawah topografi atas dan di atas topografi bawah. Untuk rekonsiliasi bulanan: atas = akhir bulan lalu, bawah = akhir bulan ini.");
        } else {
            judul(ui, "Topografi (sama untuk semua pit)");
            daftar(ui, "ptopo", &mut p.topo, &l, "(belum ada)", 260.0);
            judul(ui, "Desain pit yang dilaporkan");
            for (a, n) in &l {
                let a = a.unwrap();
                let urut = p.pit.iter().position(|x| *x == a);
                let mut on = urut.is_some();
                if ui.checkbox(&mut on, format!("{}{n}", urut.map_or(String::new(), |i| format!("{}. ", i + 1)))).changed() {
                    if on { p.pit.push(a) } else { p.pit.retain(|x| *x != a) }
                }
            }
            if ui.button(TOMBOL).clicked() {
                file = Some(Slot::Pit);
            }
            penjelas(ui, "Tiap pit dihitung dari blok di bawah topografi dan di atas desain pit itu. Centang dari pit terkecil ke terbesar supaya baris tambahan bermakna; hanya benar untuk pit bersarang.");
        }
        if let Some(sl) = file
            && let Some(f) = pilih("Pilih file permukaan", "Permukaan", &["str", "dxf", "csv", "txt", "xyz", "dtm"]).into_iter().next()
        {
            self.impor_survei(sl, f);
        }
        if ui.add_enabled(self.lp.jalan.is_none(), egui::Button::new(tr(if self.lp.prog.topo_mode { "Hitung progres" } else { "Hitung per pit" }))).on_disabled_hover_text(tr("Tunggu hitungan yang sedang berjalan")).clicked() {
            self.jalankan_progres();
        }
        let Some(Jadi { h, jam, .. }) = &self.lp.pit else { return };
        let (h, jam) = (h.clone(), *jam);
        self.ui_hasil_basi(ui, 2);
        let r = &h.baris[0].1;
        judul(ui, "Hasil");
        catatan(ui, format!("{} · {}", h.keterangan(), waktu::tampil(jam)));
        catatan(ui, [&r.label, &r.sg, &r.frac].into_iter().filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join(" · "));
        Self::ui_cutoff(ui, "pit_ci", r, &mut self.lp.ci_pit);
        tabel(ui, "pit_t", &h.tabel(self.lp.ci_pit), 1);
        if let Some(t) = h.tabel_grup(self.lp.ci_pit) {
            tabel(ui, "pit_g", &t, 1);
        }
        if ui.button(tr("Export CSV…")).clicked() {
            self.lapor_csv(2);
        }
    }

    // ---------- ringkasan per RL ----------
    fn ui_ringkas(&mut self, ui: &mut egui::Ui) {
        let berkas = self.rl_dari_berkas();
        let ada = self.proyek.as_ref().map_or([false; 2], |p| [crate::lapis::Spasial::ada_pit(&p.data), crate::lapis::Spasial::ada_topo(&p.data)]);
        let el = self.elemen_rl();
        catatan(ui, if berkas { "Dihitung dari seluruh file .mdl, bukan hanya blok yang dimuat." } else { "Dihitung dari seluruh blok yang dimuat." });
        let Some(o) = self.lp.rl.as_mut() else { return };
        egui::Grid::new("rl_atur").num_columns(2).show(ui, |ui| {
            ui.label(tr("Tinggi bench (m)"));
            angka(ui, &mut o.tinggi, 0.5, 0.0..=1000.0);
            ui.end_row();
            ui.label(tr("RL acuan (batas bench)"));
            angka(ui, &mut o.acuan, 1.0, -10000.0..=10000.0);
            ui.end_row();
            ui.label(tr("Cut-off"));
            ui.horizontal(|ui| {
                daftar(ui, "rl_a", &mut o.cut_attr, &el.iter().map(|a| (a.clone(), a.clone())).collect::<Vec<_>>(), "", 80.0);
                ui.label("≥");
                let mut n = Some(js::number(&o.cut)).filter(|n| !o.cut.trim().is_empty() && n.is_finite());
                if angka_boleh(ui, "rl_c", &mut n, "semua blok", 80.0) {
                    o.cut = n.map_or(String::new(), js::angka);
                }
            });
            ui.end_row();
        });
        ui.checkbox(&mut o.sembunyi_nol, tr("Sembunyikan bench 0 ton"));
        for (v, a, t, n) in [(&mut o.pit, ada[0], "Hanya di dalam desain pit", "desain pit"), (&mut o.topo, ada[1], "Hanya di bawah topografi", "topografi")] {
            *v &= a;
            ui.add_enabled(a, egui::Checkbox::new(v, tr(t))).on_disabled_hover_text(tr(format!("Belum ada {n}")));
        }
        let nol = o.sembunyi_nol;
        catatan(ui, format!("Elemen: {} (daftar Elemen laporan). Blok masuk bench menurut titik tengahnya; blok induk octree dipecah dulu ke ukuran sub-blok minimum.", el.join(", ")));
        ui.horizontal(|ui| {
            if ui.add_enabled(self.lp.jalan.is_none(), egui::Button::new(tr("Hitung"))).on_disabled_hover_text(tr("Tunggu hitungan yang sedang berjalan")).clicked() {
                self.jalankan_ringkas();
            }
            if self.lp.jalan.is_some() && berkas && ui.button(tr("Batalkan")).clicked() {
                self.lp.batal.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        });
        self.ui_jalan(ui);
        let Some(Jadi { h, .. }) = &self.lp.ringkas else { return };
        let h = h.clone();
        self.ui_hasil_basi(ui, 3);
        let batas: Vec<&str> = [(h.atur.pit, "di dalam desain pit"), (h.atur.topo, "di bawah topografi")].iter().filter(|x| x.0).map(|x| x.1).collect();
        if !batas.is_empty() {
            catatan(ui, format!("Batas: {} (titik tengah blok, cara Surpac) · {} blok diperiksa, {} masuk", batas.join(" + "), js::ribuan(h.n), js::ribuan(h.total.n)));
        }
        let s = self.v.atur.satuan();
        let b = |awal: [String; 2], r: &bm_core::ringkas::Baris| awal.into_iter().chain([js::ribuan(r.n), js::ribuan_id(r.vol, 0), js::ribuan_id(r.ton, 0)]).chain(h.atribut.iter().enumerate().map(|(k, a)| r.kadar(k).map_or("-".into(), |v| el_f(a, v, &s)))).collect::<Vec<_>>();
        let mut isi: Vec<_> = h.baris.iter().filter(|r| !nol || r.2.ton > 0.0).map(|(a, z, r)| (Gaya::Biasa, b([js::angka(*a), js::angka(*z)], r))).collect();
        isi.push((Gaya::Jumlah, b(["Total".into(), String::new()], &h.total)));
        let kepala = ["RL atas", "RL bawah", "Blok", "Volume (m³)", "Ton"].map(String::from).into_iter().chain(h.atribut.clone()).collect();
        tabel(ui, "rl_t", &Tabel { kepala, isi }, 0);
        if ui.button(tr("Export CSV…")).clicked() {
            self.lapor_csv(3);
        }
    }
}
