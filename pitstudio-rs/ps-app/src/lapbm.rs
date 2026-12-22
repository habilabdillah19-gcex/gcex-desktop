//! Laporan block model per bench (tahap 6) — padanan jendela "Block model" Pit Studio HTML 0.1.39:
//! batas bawah desain (topografi → desain) atau tanpa desain (di bawah topografi), batas poligon dalam / luar
//! (string 8 = batas desain), tabel per bench × kelas kadar, ekspor CSV. Mesin: `ps_core::laporan_bm`.

use super::*;
use ps_core::laporan_bm::{self as lb, OpsiLaporan, Permukaan, Raster, Ringkasan};
use ps_core::tin::Tin;

/// Satu permukaan siap pakai: raster HTML (`gridOf`) + TIN presisi.
pub struct Surf {
    pub nama: String,
    pub raster: Raster,
    pub tin: Option<Tin>,
}

#[derive(Default)]
pub struct LapBm {
    pub tanpa_desain: bool,
    /// tinggi bench laporan (0 = bawaan dari proyek)
    pub hb: f64,
    /// indeks lapisan desain impor sumber batas poligon (string 8)
    pub poli: Option<usize>,
    pub luar: bool,
    /// cache permukaan: kunci sumber → (topografi, desain)
    kunci: String,
    pub(super) topo: Option<Surf>,
    pub(super) des: Option<Surf>,
    pub hasil: Option<Hasil>,
    pub buka: bool,
    /// tampilan per periode (jadwal × cadangan)
    pub per_periode: bool,
    /// blok tambang hasil cadangan block model terakhir (untuk grade × tonase per periode)
    pub blok: Vec<ps_core::cadangan::BlokCadangan>,
    pub kelas: Vec<ps_core::cadangan::Kelas>,
    pub bm: String,
}

pub struct Hasil {
    pub judul: String,
    pub ket: String,
    pub kelas: Vec<ps_core::cadangan::Kelas>,
    pub r: Ringkasan,
    pub catatan: Vec<String>,
}

fn garis_opsi(l: &[Vec<[Option<f64>; 3]>]) -> Vec<Vec<[f64; 3]>> {
    l.iter().map(|g| g.iter().map(|p| p.map(|v| v.unwrap_or(f64::NAN))).collect()).collect()
}

pub(super) fn origin(l: &[Vec<[f64; 3]>]) -> [f64; 2] {
    l.iter().flatten().next().map_or([0.0, 0.0], |p| [(p[0] + 0.5).floor(), (p[1] + 0.5).floor()])
}

/// Permukaan dari string: TIN presisi `dari_string` (dirapatkan 2 m) + raster `gridOf(tinFrom(L, maxE), cell)`.
pub(super) fn dari_string(nama: &str, l: &[Vec<[f64; 3]>], o: [f64; 2], max_e: f64, cell: Option<f64>) -> Option<Surf> {
    let (x, y, z, t) = lb::tin_html(l, o, max_e)?;
    Some(Surf { nama: nama.into(), raster: Raster::dari_tin(&x, &y, &z, &t, cell), tin: ps_core::tin::dari_string(l) })
}

impl LapBm {
    /// kunci sumber permukaan (berubah bila topografi / desain berganti)
    pub fn kunci_pub(&self) -> &str {
        &self.kunci
    }
}

impl App {
    /// Sumber permukaan: lapisan impor (topografi / desain pertama) bila ada, selain itu data hitung proyek.
    pub(super) fn lapbm_permukaan(&mut self) {
        // topo yang tampil lebih dulu (trim menyembunyikan asal), lalu yang pertama
        let it = |j: impor::Jenis| {
            self.lapisan.iter().position(|l| l.jenis == j && l.tampil).or_else(|| self.lapisan.iter().position(|l| l.jenis == j))
        };
        let (it_t, it_d) = (it(impor::Jenis::Topo), it(impor::Jenis::Desain));
        let kunci = format!(
            "{}|{:?}:{}|{:?}:{}",
            self.nama_file,
            it_t,
            it_t.map_or(0, |i| self.lapisan[i].n_titik()),
            it_d,
            it_d.map_or(0, |i| self.lapisan[i].n_titik())
        );
        if kunci == self.lap_bm.kunci {
            return;
        }
        let dh = self.proyek.hitung.as_ref();
        let topo_l: Option<(String, Vec<Vec<[f64; 3]>>)> = match it_t {
            Some(i) => Some((self.lapisan[i].nama.clone(), self.lapisan[i].garis.clone())),
            None => dh.and_then(|d| d.topo_l.as_ref()).map(|l| (t("Topografi proyek").to_string(), garis_opsi(l))),
        };
        let o = topo_l.as_ref().map_or([0.0, 0.0], |(_, l)| origin(l));
        let topo = topo_l.and_then(|(nm, l)| dari_string(&nm, &l, o, 0.0, None));
        let des = match it_d {
            Some(i) => dari_string(&self.lapisan[i].nama, &self.lapisan[i].garis, o, 30.0, Some(1.0)),
            None => dh.and_then(|d| d.desain.as_ref()).and_then(|ds| match (&ds.l, &ds.tin) {
                (Some(l), _) => dari_string(&ds.nama, &garis_opsi(l), o, 30.0, Some(1.0)),
                (None, Some(tn)) => Some(Surf {
                    nama: ds.nama.clone(),
                    raster: Raster::dari_tin(&tn.x, &tn.y, &tn.z, &tn.t, Some(1.0)),
                    tin: ps_core::tin::tinz_tri(&tn.x, &tn.y, &tn.z, &tn.t),
                }),
                _ => None,
            }),
        };
        self.lap_bm.kunci = kunci;
        self.lap_bm.topo = topo;
        self.lap_bm.des = des;
    }

    /// Bagian "Laporan block model (per bench)" di Properti block model.
    pub(super) fn properti_lapbm(&mut self, ui: &mut egui::Ui, i: usize) {
        ui.add_space(8.0);
        ui.separator();
        ui.label(tebal(t("Laporan block model (per bench)")));
        if self.lap_bm.hb <= 0.0 {
            self.lap_bm.hb = self.proyek.hitung.as_ref().and_then(|d| d.hb).unwrap_or(self.proyek.bh);
        }
        let desain: Vec<(usize, String)> =
            self.lapisan.iter().enumerate().filter(|(_, l)| l.jenis == impor::Jenis::Desain && l.sn.contains(&8)).map(|(j, l)| (j, l.nama.clone())).collect();
        if self.lap_bm.poli.is_some_and(|p| !desain.iter().any(|d| d.0 == p)) {
            self.lap_bm.poli = None;
        }
        let s = &mut self.lap_bm;
        egui::Grid::new("atur_lapbm").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
            ui.label(RichText::new(t("Batas bawah")).color(redup())).on_hover_text(t(
                "Desain: blok di antara topografi dan permukaan desain. Tanpa desain: semua blok di bawah topografi (bisa dibatasi poligon).",
            ));
            egui::ComboBox::from_id_salt("lapbm_md").selected_text(if s.tanpa_desain { t("tanpa desain (di bawah topografi)") } else { t("desain") }).show_ui(
                ui,
                |ui| {
                    ui.selectable_value(&mut s.tanpa_desain, false, t("desain"));
                    ui.selectable_value(&mut s.tanpa_desain, true, t("tanpa desain (di bawah topografi)"));
                },
            );
            ui.end_row();
            ui.label(RichText::new(t("Tinggi bench")).color(redup()));
            ui.add(egui::DragValue::new(&mut s.hb).speed(0.5).range(0.5..=100.0).suffix(" m"));
            ui.end_row();
            ui.label(RichText::new(t("Batas poligon")).color(redup()))
                .on_hover_text(t("Hanya blok yang pusatnya di dalam (atau di luar) poligon batas — string 8 dari desain yang diimpor."));
            let lab = s.poli.and_then(|p| desain.iter().find(|d| d.0 == p)).map_or(t("(tanpa batas)").to_string(), |d| tr!("string 8 · {}", d.1));
            egui::ComboBox::from_id_salt("lapbm_poli").selected_text(lab).show_ui(ui, |ui| {
                ui.selectable_value(&mut s.poli, None, t("(tanpa batas)"));
                for (j, nm) in &desain {
                    ui.selectable_value(&mut s.poli, Some(*j), tr!("string 8 · {}", nm));
                }
            });
            ui.end_row();
        });
        if desain.is_empty() {
            ui.small(RichText::new(t("Batas poligon: impor desain (.str / .dxf) yang memuat string 8 (batas desain).")).color(redup()));
        }
        if s.poli.is_some() {
            ui.horizontal(|ui| {
                ui.radio_value(&mut s.luar, false, t("di dalam"));
                ui.radio_value(&mut s.luar, true, t("di luar"));
            });
        }
        ui.small(RichText::new(t("Atribut, SG, kelas kadar dan cara (pusat / proporsional) mengikuti pengaturan cadangan di atas.")).color(redup()));
        ui.horizontal(|ui| {
            if ui.button(tebal(t("▶ Hitung laporan"))).on_hover_text(t("Ton & kadar per bench dan per kelas kadar dari block model ini.")).clicked() {
                self.hitung_lapbm(i);
            }
            if ui.add_enabled(self.lap_bm.hasil.is_some(), egui::Button::new(t("Tampilkan tabel"))).clicked() {
                self.lap_bm.buka = true;
            }
        });
    }

    fn hitung_lapbm(&mut self, i: usize) {
        let t0 = std::time::Instant::now();
        self.lapbm_permukaan();
        let Some(m) = self.lapisan.get(i).and_then(|l| l.bm.as_ref()) else { return };
        let Some(a) = self.aturan_ui.clone() else {
            laporkan_galat(t("Laporan block model gagal"), t("Atur atribut kadar dulu (bagian Cadangan per blok tambang)."));
            return;
        };
        let s = &self.lap_bm;
        let Some(tp) = s.topo.as_ref() else {
            laporkan_galat(t("Laporan block model gagal"), t("Muat topografi dulu (File → Impor topografi), atau buka proyek yang membawa topografi."));
            return;
        };
        let poli: Vec<Vec<[f64; 2]>> = s
            .poli
            .and_then(|p| self.lapisan.get(p))
            .map(|l| l.garis.iter().zip(&l.sn).filter(|(_, n)| **n == 8).map(|(g, _)| g.iter().map(|q| [q[0], q[1]]).collect()).collect())
            .unwrap_or_default();
        let o = OpsiLaporan { hb: s.hb, poli, luar: s.luar, presisi: true };
        let topo = Permukaan { raster: &tp.raster, tin: tp.tin.as_ref() };
        let (h, nama_des) = if s.tanpa_desain {
            (lb::laporan_topo(m, topo, &a, &o), None)
        } else {
            let Some(d) = s.des.as_ref() else {
                laporkan_galat(t("Laporan block model gagal"), t("Belum ada desain. Impor desain (.str / .dxf) atau pilih \"tanpa desain\"."));
                return;
            };
            (lb::laporan_desain(m, topo, Permukaan { raster: &d.raster, tin: d.tin.as_ref() }, &a, &o), Some(d.nama.clone()))
        };
        let h = match h {
            Ok(h) => h,
            Err(e) => {
                laporkan_galat(t("Laporan block model gagal"), &e);
                return;
            }
        };
        let r = lb::agregasi(&h, a.kelas.len());
        let batas = if o.poli.is_empty() {
            String::new()
        } else if o.luar {
            t(" (di luar poligon batas)").to_string()
        } else {
            t(" (dalam poligon batas)").to_string()
        };
        let judul = match &nama_des {
            Some(d) => format!("{d}{batas}"),
            None => format!("{}{batas}", t("Block model di bawah topografi")),
        };
        let mut catatan = vec![
            tr!("{} blok · bench {} m", angka(h.n_in as f64, 0), angka(o.hb, 1)),
            if a.proporsional {
                t("proporsional 4 × 4 kolom (cara GC-Ex)").to_string()
            } else {
                t("pusat blok, blok induk dipecah ke sub-blok (cara Surpac)").to_string()
            },
            match (h.presisi, nama_des.is_some()) {
                (true, true) => t("permukaan TIN presisi (topografi & desain)"),
                (true, false) => t("permukaan TIN presisi (topografi)"),
                _ => t("permukaan raster"),
            }
            .to_string(),
        ];
        if h.unc > 0.5 {
            catatan.push(tr!("termasuk {} BCM ruang galian di luar block model (waste, SG {})", angka(h.unc, 0), angka(a.sgc, 2)));
        }
        if h.n_ext > 0 {
            catatan.push(tr!("{} blok di luar cakupan DTM topografi tidak dilaporkan", angka(h.n_ext as f64, 0)));
        }
        let ket = format!(
            "{} · {} vs {} · {} {} · SG {} · {}",
            self.lapisan[i].nama,
            nama_des.clone().unwrap_or_else(|| t("tanpa desain").into()),
            tp.nama,
            t("kadar"),
            a.attr,
            a.sg.clone().unwrap_or_else(|| tr!("konstanta {}", a.sgc)),
            catatan.join(" · ")
        );
        let ms = t0.elapsed().as_millis();
        self.pesan = tr!(
            "Laporan block model: {} t ore @ {} g/t · waste {} BCM · SR {} BCM/t ({} ms)",
            angka(r.total.ore(), 0),
            r.total.kadar().map_or("–".into(), |g| angka(g, 2)),
            angka(r.total.waste(), 0),
            r.total.sr().map_or("–".into(), |v| angka(v, 2)),
            ms
        );
        self.lap_bm.hasil = Some(Hasil { judul, ket, kelas: a.kelas.clone(), r, catatan });
        self.lap_bm.buka = true;
        self.lap_bm.per_periode = false;
    }

    /// Tabel yang sedang ditampilkan: per bench (laporan block model) atau per periode (jadwal × cadangan).
    fn tabel_lapbm(&self) -> Option<Tabel> {
        if self.lap_bm.per_periode {
            let b = &self.lap_bm.blok;
            let jd = self.jadwal.as_ref()?;
            let hj = jd.hasil.as_ref()?;
            if b.is_empty() || hj.periode.is_empty() {
                return None;
            }
            let k = self.lap_bm.kelas.len();
            // indeks blok jadwal → indeks blok cadangan (menurut kunci); fraksi galian per periode dari jadwal
            let idx: std::collections::HashMap<String, usize> = b.iter().enumerate().map(|(i, o)| (o.key(), i)).collect();
            let alok: Vec<Vec<(usize, f64)>> = hj
                .periode
                .iter()
                .map(|q| q.frac.iter().filter_map(|&(i, f)| jd.inp.blok.get(i).and_then(|o| idx.get(&o.key)).map(|&c| (c, f))).collect())
                .collect();
            let (rows, sisa, total) = lb::per_periode(b, k, &alok);
            let mut baris: Vec<(String, lb::Jumlah)> = hj.periode.iter().map(|q| q.lab.clone()).zip(rows).collect();
            if sisa.ore() + sisa.t[k] > 0.0 {
                baris.push((t("belum terjadwal").to_string(), sisa));
            }
            let judul = t("Grade × tonase per periode").to_string();
            return Some(Tabel {
                kol0: t("Periode").to_string(),
                kol0_csv: "Periode",
                catatan: tr!("{} blok tambang dari cadangan block model · periode dari jadwal otomatis", angka(b.len() as f64, 0)),
                ket: format!("{judul} · {}", self.lap_bm.bm),
                total_lab: format!("Total {}", t("rencana")),
                judul,
                baris,
                total,
                kelas: self.lap_bm.kelas.clone(),
            });
        }
        let h = self.lap_bm.hasil.as_ref()?;
        Some(Tabel {
            kol0: t("Bench").to_string(),
            kol0_csv: "Bench",
            judul: h.judul.clone(),
            catatan: h.catatan.join(" · "),
            ket: h.ket.clone(),
            baris: h.r.baris.iter().map(|b| (lb::label_bench(b), b.j.clone())).collect(),
            total_lab: format!("Total {}", h.judul),
            total: h.r.total.clone(),
            kelas: h.kelas.clone(),
        })
    }

    fn simpan_lapbm_csv(&mut self, tb: &Tabel) {
        let rows: Vec<(String, &lb::Jumlah)> = tb.baris.iter().map(|(l, j)| (l.clone(), j)).collect();
        let csv = lb::csv_tabel(tb.kol0_csv, &rows, (&tb.total_lab, &tb.total), &tb.kelas, &tb.ket);
        let nama: String = tb.judul.chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect();
        let Some(path) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(format!("laporan_{nama}.csv")).save_file() else {
            return;
        };
        match std::fs::write(&path, csv.as_bytes()) {
            Ok(()) => self.pesan = tr!("Laporan disimpan: {}", path.display()),
            Err(e) => self.pesan = tr!("⚠ Gagal menyimpan laporan: {}", e),
        }
    }

    /// Jendela tabel laporan block model (per bench) / grade × tonase per periode.
    pub(super) fn jendela_lapbm(&mut self, ctx: &egui::Context) {
        if !self.lap_bm.buka {
            return;
        }
        let ada_periode = !self.lap_bm.blok.is_empty() && self.jadwal.as_ref().is_some_and(|j| j.hasil.is_some());
        if !ada_periode {
            self.lap_bm.per_periode = false;
        }
        if self.lap_bm.hasil.is_none() && ada_periode {
            self.lap_bm.per_periode = true;
        }
        let Some(tb) = self.tabel_lapbm() else {
            self.lap_bm.buka = false;
            return;
        };
        let mut buka = true;
        let mut csv = false;
        let mut per = self.lap_bm.per_periode;
        let ada_bench = self.lap_bm.hasil.is_some();
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(260.0, 140.0) } else { self.rect_3d.left_top() + Vec2::new(8.0, 72.0) };
        egui::Window::new(t("Laporan block model"))
            .id(egui::Id::unique("lapbm"))
            .title_bar(false)
            .default_pos(pos)
            .default_width(880.0)
            .resizable(true)
            .frame(Frame::window(&ctx.global_style()).inner_margin(0).fill(panel()))
            .show(ctx, |ui| {
                Frame::new().fill(navy()).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(tebal(t("Laporan block model")).color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new(RichText::new("×").color(Color32::WHITE)).frame(false)).clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                Frame::new().inner_margin(Margin::same(8)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(ada_bench, |ui| ui.selectable_value(&mut per, false, t("Per bench")))
                            .inner
                            .on_disabled_hover_text(t("Pilih block model → Properti → ▶ Hitung laporan."));
                        ui.add_enabled_ui(ada_periode, |ui| ui.selectable_value(&mut per, true, t("Per periode")))
                            .inner
                            .on_disabled_hover_text(t("Hitung cadangan dari block model dulu (▶ Hitung cadangan), lalu jadwal otomatis."));
                    });
                    ui.add_space(4.0);
                    let tot = &tb.total;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tebal(&tb.judul));
                        ui.label(format!(
                            "· {} t ore @ {} g/t ({} oz) · waste {} BCM · SR {} BCM/t",
                            angka(tot.ore(), 0),
                            tot.kadar().map_or("–".into(), |g| angka(g, 2)),
                            angka(tot.logam() / 31.1035, 0),
                            angka(tot.waste(), 0),
                            tot.sr().map_or("–".into(), |v| angka(v, 2))
                        ));
                    });
                    ui.add(egui::Label::new(RichText::new(&tb.catatan).small().color(redup())).wrap());
                    ui.add_space(4.0);
                    let tg = |t: f64, gt: f64| if t > 0.0 { format!("{} @ {}", angka(t, 0), angka(gt / t, 2)) } else { String::new() };
                    let k = tb.kelas.len();
                    let sel = |ui: &mut egui::Ui, j: &lb::Jumlah, tebal_: bool| {
                        let tx = |s: String| if tebal_ { tebal(s) } else { RichText::new(s) };
                        for c in 0..k {
                            ui.label(tx(tg(j.t[c], j.gt[c])));
                        }
                        ui.label(tebal(tg(j.ore(), j.logam())));
                        ui.label(tx(if j.waste() > 0.0 { angka(j.waste(), 0) } else { String::new() }));
                        ui.label(tx(j.sr().map_or("–".into(), |v| angka(v, 2))));
                        ui.label(tx(angka(j.logam(), 0)));
                        ui.label(tx(angka(j.logam() / 31.1035, 0)));
                        ui.end_row();
                    };
                    egui::ScrollArea::both().max_height(360.0).auto_shrink([false, true]).show(ui, |ui| {
                        egui::Grid::new("tab_lapbm").striped(true).num_columns(k + 6).spacing([16.0, 4.0]).show(ui, |ui| {
                            ui.label(tebal(&tb.kol0));
                            for c in &tb.kelas {
                                ui.label(tebal(format!("{} t @ g/t", c.nama)));
                            }
                            ui.label(tebal(t("Total ore t @ g/t")));
                            ui.label(tebal("Waste BCM"));
                            ui.label(tebal("SR (BCM/t)"));
                            ui.label(tebal(t("Logam g")));
                            ui.label(tebal("oz"));
                            ui.end_row();
                            for (lab, j) in &tb.baris {
                                if j.ore() + j.t[k] > 0.0 {
                                    ui.label(lab.as_str());
                                    sel(ui, j, false);
                                }
                            }
                            ui.label(tebal(&tb.total_lab));
                            sel(ui, tot, true);
                        });
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button(t("⇩ CSV")).on_hover_text(t("Tabel dan total (.csv), format sama dengan Pit Studio HTML.")).clicked() {
                            csv = true;
                        }
                        ui.add(egui::Label::new(RichText::new(&tb.ket).small().color(redup())).truncate()).on_hover_text(&tb.ket);
                    });
                });
            });
        self.lap_bm.buka = buka;
        self.lap_bm.per_periode = per;
        if csv {
            self.simpan_lapbm_csv(&tb);
        }
    }
}

/// Isi jendela laporan.
pub struct Tabel {
    pub kol0: String,
    pub kol0_csv: &'static str,
    pub judul: String,
    pub catatan: String,
    pub ket: String,
    pub baris: Vec<(String, lb::Jumlah)>,
    pub total_lab: String,
    pub total: lb::Jumlah,
    pub kelas: Vec<ps_core::cadangan::Kelas>,
}
