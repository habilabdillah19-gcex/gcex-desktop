//! Laporan block model per bench (tahap 6) — padanan jendela "Block model" Pit Studio HTML 0.1.39:
//! batas bawah desain (topografi → desain) atau tanpa desain (di bawah topografi), batas poligon dalam / luar
//! (string 8 = batas desain), tabel per bench × kelas kadar, ekspor CSV. Mesin: `ps_core::laporan_bm`.

use super::*;
use super::bm3d_ui::warna32;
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
    /// batas laporan yang dipilih / digambar di 3D (klik kanan, *Digit batas*): (nama, titik)
    pub bebas: Vec<(String, Vec<[f64; 2]>)>,
    /// cache permukaan: kunci sumber → (topografi, desain)
    kunci: String,
    pub(super) topo: Option<Arc<Surf>>,
    pub(super) des: Option<Arc<Surf>>,
    /// desain laporan: urutan `b3_desain` (jenis aktif, jenis lain, impor)
    pub sumber: usize,
    pub hasil: Option<Hasil>,
    pub buka: bool,
    /// tampilan per periode (jadwal × cadangan)
    pub per_periode: bool,
    /// rinci per armada (jadwal jalur alat)
    pub per_fleet: bool,
    /// hanya grafik
    pub ringkas: bool,
    /// kategori ore hanya di baris Total
    pub kat_total: bool,
    /// aturan laporan per bench terakhir (hitung ulang bila berubah)
    pub aturan: String,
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
    pub isi: lb::Isi,
    pub tujuan: Vec<(String, f64, &'static str)>,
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
        self.lap_bm.topo = topo.map(Arc::new);
        self.lap_bm.des = des.map(Arc::new);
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
        let sumber: Vec<String> = self.b3_desain().into_iter().map(|d| d.0).collect();
        let mut digit = false;
        let s = &mut self.lap_bm;
        s.sumber = s.sumber.min(sumber.len().saturating_sub(1));
        egui::Grid::new("atur_lapbm").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
            ui.label(RichText::new(t("Batas bawah")).color(redup())).on_hover_text(t(
                "Desain: blok di antara topografi dan permukaan desain. Tanpa desain: semua blok di bawah topografi (bisa dibatasi poligon).",
            ));
            egui::ComboBox::from_id_salt("lapbm_md").selected_text(if s.tanpa_desain { t("tanpa desain (di bawah topografi)") } else { sumber.get(s.sumber).map_or(t("desain"), |s| s.as_str()) }).show_ui(
                ui,
                |ui| {
                    for (j, nm) in sumber.iter().enumerate() {
                        if ui.selectable_label(!s.tanpa_desain && s.sumber == j, nm).clicked() {
                            (s.tanpa_desain, s.sumber) = (false, j);
                        }
                    }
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
        ui.horizontal_wrapped(|ui| {
            if ui.button(t("Digit batas di 3D")).on_hover_text(t("Gambar poligon batas laporan di 3D. String pit / desain juga bisa dijadikan batas lewat klik kanan di 3D.")).clicked() {
                digit = true;
            }
            for (_, q) in &s.bebas {
                ui.small(tr!("{} titik", q.len()));
            }
            if !s.bebas.is_empty() && ui.small_button(t("✕ hapus batas")).clicked() {
                s.bebas.clear();
            }
        });
        if s.poli.is_some() || !s.bebas.is_empty() {
            ui.horizontal(|ui| {
                ui.radio_value(&mut s.luar, false, t("di dalam"));
                ui.radio_value(&mut s.luar, true, t("di luar"));
            });
        }
        if digit {
            self.dig_mulai("glb");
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

    /// `gtRedo`: laporan per bench yang sudah ada dihitung ulang bila aturan kadar berubah
    pub(super) fn lap_bm_ulang(&mut self, i: usize) {
        if self.lap_bm.hasil.is_none() || self.lap_bm.aturan == format!("{:?}", self.aturan_ui) {
            return;
        }
        let (b, p) = (self.lap_bm.buka, self.lap_bm.per_periode);
        self.hitung_lapbm(i);
        (self.lap_bm.buka, self.lap_bm.per_periode) = (b, p);
    }

    pub(super) fn hitung_lapbm(&mut self, i: usize) {
        let t0 = std::time::Instant::now();
        self.lapbm_permukaan();
        let Some(m) = self.lapisan.get(i).and_then(|l| l.bm.as_ref()) else { return };
        let a = self.b3_aturan(m);
        let s = &self.lap_bm;
        let Some(tp) = s.topo.as_ref() else {
            laporkan_galat(t("Laporan block model gagal"), t("Muat topografi dulu (File → Impor topografi), atau buka proyek yang membawa topografi."));
            return;
        };
        let mut poli: Vec<Vec<[f64; 2]>> = s
            .poli
            .and_then(|p| self.lapisan.get(p))
            .map(|l| l.garis.iter().zip(&l.sn).filter(|(_, n)| **n == 8).map(|(g, _)| g.iter().map(|q| [q[0], q[1]]).collect()).collect())
            .unwrap_or_default();
        poli.extend(s.bebas.iter().map(|b| b.1.clone()));
        let o = OpsiLaporan { hb: s.hb, poli, luar: s.luar, presisi: true };
        let topo = Permukaan { raster: &tp.raster, tin: tp.tin.as_ref() };
        let (h, nama_des) = if s.tanpa_desain {
            (lb::laporan_topo(m, topo, &a, &o), None)
        } else {
            let daftar = self.b3_desain();
            let Some((nama, pf)) = daftar.get(s.sumber.min(daftar.len().saturating_sub(1))) else {
                laporkan_galat(t("Laporan block model gagal"), t("Belum ada desain. Impor desain (.str / .dxf) atau pilih \"tanpa desain\"."));
                return;
            };
            let h = match (pf, &s.des) {
                (Some(p), _) => {
                    let q = &p.surf.tin;
                    lb::laporan_desain(m, topo, Permukaan { raster: &(&p.surf.g).into(), tin: ps_core::tin::tinz_tri(&q.x, &q.y, &q.z, &q.t).as_ref() }, &a, &o)
                }
                (None, Some(d)) => lb::laporan_desain(m, topo, Permukaan { raster: &d.raster, tin: d.tin.as_ref() }, &a, &o),
                _ => unreachable!("desain impor"),
            };
            (h, Some(nama.clone()))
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
        self.lap_bm.aturan = format!("{:?}", self.aturan_ui);
        let tujuan = lb::tujuan(&h.rek, &h.isi, &a);
        self.lap_bm.hasil = Some(Hasil { judul, ket, kelas: a.kelas.clone(), r, catatan, isi: h.isi, tujuan });
        self.lap_bm.buka = true;
        self.lap_bm.per_periode = false;
    }

    /// Tabel yang sedang ditampilkan: per bench (laporan block model) atau per periode (jadwal × cadangan).
    fn tabel_lapbm(&self) -> Option<Tabel> {
        if self.lap_bm.per_periode && self.jl.aktif {
            return self.tabel_jalur();
        }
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
                n_lompat: hj.periode.len(),
                ..Default::default()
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
            isi: h.isi.clone(),
            tujuan: h.tujuan.clone(),
            ..Default::default()
        })
    }

    /// `gtBigDraw`: grade × tonnage jadwal jalur alat per periode, dengan kumulatif dan rincian armada
    fn tabel_jalur(&self) -> Option<Tabel> {
        let h = self.jl.hasil.as_ref()?;
        let g = h.gt.as_ref()?.1.as_ref().ok()?;
        let l = self.lapisan.iter().find(|l| l.bm.is_some())?;
        let a = self.b3_aturan(l.bm.as_ref()?);
        let nk = a.kelas.len();
        let (rows, total) = g.agregasi(&h.r, h.sim.np, nk, 1);
        let fleet = if self.lap_bm.per_fleet {
            let (r, _) = g.agregasi(&h.r, h.sim.np, nk, h.sim.ts.len().max(2));
            r.into_iter().enumerate().flat_map(|(i, j)| j.into_iter().zip(&h.sim.ts).map(move |(j, s)| (i, s.nm.clone(), j))).collect()
        } else {
            Vec::new()
        };
        let fase = self.jl.fase.get(self.jl.ph).map_or("Fase 1", |f| f.nm.as_str());
        let mut catatan = tr!("{} blok terhitung", angka(g.n_in as f64, 0));
        if g.unc > 0.5 {
            catatan = format!("{catatan} · {}", tr!("termasuk {} BCM ruang galian di luar block model (waste, SG {})", angka(g.unc, 0), angka(a.sgc, 2)));
        }
        Some(Tabel {
            kol0: t("Periode").to_string(),
            kol0_csv: "Periode",
            judul: format!("{} — {fase}", t("Laporan Grade × Tonnage")),
            catatan,
            // baris keterangan `gtCsvX`
            ket: format!(
                "Block model: {} · kadar {} · SG {} · aturan {} · kelas: {}",
                l.nama,
                a.attr,
                a.sg.clone().unwrap_or_else(|| format!("konstanta {}", a.sgc)),
                if a.proporsional { "proporsional" } else { "pusat blok (cara Surpac)" },
                a.kelas.iter().map(|k| format!("{} ≥ {}", k.nama, k.lo)).collect::<Vec<_>>().join(", ")
            ),
            baris: h.r.iter().zip(rows).map(|(r, mut j)| (r.lab.clone(), j.remove(0))).collect(),
            total_lab: format!("Total {fase}"),
            total,
            isi: g.isi.clone(),
            tujuan: lb::tujuan(&g.rek, &g.isi, &a),
            kelas: a.kelas,
            n_lompat: h.r.len(),
            selesai: h.r.iter().map(|r| ps_core::jalur::label(&h.sim.a, r.b, false)).collect(),
            fleet,
        })
    }

    fn simpan_lapbm_csv(&mut self, tb: &Tabel) {
        let csv = if tb.fleet.is_empty() {
            let r: Vec<([&str; 1], &lb::Jumlah)> = tb.baris.iter().map(|(l, j)| ([l.as_str()], j)).collect();
            lb::csv_kolom([tb.kol0_csv], &r, ([&tb.total_lab], &tb.total), &tb.kelas, &tb.isi, &tb.tujuan, &tb.ket)
        } else {
            let f: Vec<([&str; 2], &lb::Jumlah)> = tb.fleet.iter().map(|(i, n, j)| ([tb.baris[*i].0.as_str(), n.as_str()], j)).collect();
            lb::csv_kolom([tb.kol0_csv, "Fleet"], &f, ([&tb.total_lab, ""], &tb.total), &tb.kelas, &tb.isi, &tb.tujuan, &tb.ket)
        };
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
        if self.jl.aktif && self.lap_bm.per_periode {
            self.jl_gt();
        }
        let ada_periode = if self.jl.aktif {
            self.jl.hasil.as_ref().is_some_and(|h| h.gt.as_ref().is_some_and(|g| g.1.is_ok()))
        } else {
            !self.lap_bm.blok.is_empty() && self.jadwal.as_ref().is_some_and(|j| j.hasil.is_some())
        };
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
        let kat_total = self.lap_bm.kat_total;
        let (mut csv, mut rinci) = (false, false);
        let mut per = self.lap_bm.per_periode;
        let ada_bench = self.lap_bm.hasil.is_some();
        let (mut fl, mut ringkas) = (self.lap_bm.per_fleet, self.lap_bm.ringkas);
        let sp = self.tampil.sampai_periode as usize;
        let mut ke = None;
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(260.0, 140.0) } else { self.rect_3d.left_top() + Vec2::new(8.0, 72.0) };
        egui::Window::new(t("Laporan block model"))
            .id(egui::Id::unique("lapbm"))
            .title_bar(false)
            .default_pos(pos)
            .default_size([880.0, 720.0])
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
                        if per {
                            ui.separator();
                            if self.jl.aktif {
                                ui.checkbox(&mut fl, t("per fleet"));
                            }
                            ui.toggle_value(&mut ringkas, t("ringkas")).on_hover_text(t("Ringkas: hanya grafik (agar 3D terlihat) / lengkap"));
                        }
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
                    if tb.n_lompat > 0 {
                        ke = grafik(ui, &tb, sp);
                        if ringkas {
                            return;
                        }
                    }
                    if !tb.tujuan.is_empty() {
                        let l: Vec<String> = tb.tujuan.iter().map(|(d, v, s)| format!("{d} {} {s}", angka(*v, 0))).collect();
                        ui.add(egui::Label::new(RichText::new(format!("{} {}", t("Tujuan:"), l.join(" · "))).small()).wrap());
                    }
                    ui.horizontal(|ui| {
                        if ui.button(t("⇩ CSV")).on_hover_text(t("Tabel dan total (.csv), format sama dengan Pit Studio HTML.")).clicked() {
                            csv = true;
                        }
                        if !tb.isi.kat.is_empty() {
                            rinci = ui.selectable_label(!kat_total, t("rinci kategori")).on_hover_text(t("Mati = rincian kategori hanya di baris Total")).clicked();
                        }
                        ui.add(egui::Label::new(RichText::new(&tb.ket).small().color(redup())).truncate()).on_hover_text(&tb.ket);
                    });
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
                        for (e, n) in tb.isi.unsur.iter().enumerate() {
                            let r = ui.label(tx(unsur(j.unsur(e, None))));
                            let per: Vec<String> = tb.kelas.iter().enumerate().map(|(c, q)| format!("{} {}", q.nama, unsur(j.unsur(e, Some(c))))).collect();
                            r.on_hover_text(format!("{n}: {}", per.join(", ")));
                        }
                    };
                    // baris anak per kategori ore yang berisi
                    let kolom2 = !tb.fleet.is_empty();
                    let anak = |ui: &mut egui::Ui, j: &lb::Jumlah| {
                        for (n, q) in tb.isi.kat.iter().zip(&j.kat).filter(|q| q.1.ore() + q.1.t[k] > 0.0) {
                            ui.label(RichText::new(format!("    → {n}")).color(redup()));
                            if kolom2 {
                                ui.label("");
                            }
                            sel(ui, q, false);
                            ui.end_row();
                        }
                    };
                    egui::ScrollArea::both().auto_shrink([false, true]).show(ui, |ui| {
                        egui::Grid::new("tab_lapbm").striped(true).num_columns(k + 6 + tb.isi.unsur.len() + usize::from(!tb.fleet.is_empty()) + if tb.n_lompat > 0 { 4 } else { 0 }).spacing([16.0, 4.0]).show(ui, |ui| {
                            ui.label(tebal(&tb.kol0));
                            if !tb.fleet.is_empty() {
                                ui.label(tebal("Fleet"));
                            }
                            for c in &tb.kelas {
                                ui.label(tebal(format!("{} t @ g/t", c.nama)));
                            }
                            ui.label(tebal(t("Total ore t @ g/t")));
                            ui.label(tebal("Waste BCM"));
                            ui.label(tebal("SR (BCM/t)"));
                            ui.label(tebal(t("Logam g")));
                            ui.label(tebal("oz"));
                            for n in &tb.isi.unsur {
                                ui.label(tebal(format!("{n} ore"))).on_hover_text(t("Kadar rata-rata tertimbang tonase, seluruh kelas ore"));
                            }
                            let kum = tb.fleet.is_empty() && tb.n_lompat > 0;
                            if kum {
                                for h in ["Σ ore t", "Σ g/t", "Σ SR"] {
                                    ui.label(tebal(h));
                                }
                                if !tb.selesai.is_empty() {
                                    ui.label(tebal(t("selesai")));
                                }
                            }
                            ui.end_row();
                            let (mut co, mut cm, mut cw) = (0.0, 0.0, 0.0);
                            for (i, (lab, j)) in tb.baris.iter().enumerate() {
                                (co, cm, cw) = (co + j.ore(), cm + j.logam(), cw + j.waste());
                                if !(j.ore() + j.t[k] > 0.0) {
                                    continue;
                                }
                                let label = |ui: &mut egui::Ui, ke: &mut Option<usize>| {
                                    if i < tb.n_lompat {
                                        if ui.selectable_label(sp == i + 1, lab.as_str()).clicked() {
                                            *ke = Some(i);
                                        }
                                    } else {
                                        ui.label(lab.as_str());
                                    }
                                };
                                if !tb.fleet.is_empty() {
                                    for (_, n, j) in tb.fleet.iter().filter(|f| f.0 == i && f.2.ore() + f.2.t[k] > 0.0) {
                                        label(ui, &mut ke);
                                        ui.label(n.as_str());
                                        sel(ui, j, false);
                                        ui.end_row();
                                        if !kat_total {
                                            anak(ui, j);
                                        }
                                    }
                                    continue;
                                }
                                label(ui, &mut ke);
                                sel(ui, j, false);
                                if kum && i < tb.n_lompat {
                                    let r = |v: f64| if co > 0.0 { angka(v / co, 2) } else { "–".into() };
                                    ui.label(angka(co, 0));
                                    ui.label(r(cm));
                                    ui.label(r(cw));
                                    if let Some(s) = tb.selesai.get(i) {
                                        ui.label(RichText::new(s).color(redup()));
                                    }
                                }
                                ui.end_row();
                                if !kat_total {
                                    anak(ui, j);
                                }
                            }
                            ui.label(tebal(&tb.total_lab));
                            if !tb.fleet.is_empty() {
                                ui.label("");
                            }
                            sel(ui, tot, true);
                            ui.end_row();
                            anak(ui, tot);
                        });
                    });
                });
            });
        self.lap_bm.buka = buka;
        self.lap_bm.per_periode = per;
        (self.lap_bm.per_fleet, self.lap_bm.ringkas) = (fl, ringkas);
        if let Some(i) = ke {
            self.tampil.sampai_periode = i as u32 + 1;
            (self.putar, self.kotor) = (false, true);
        }
        self.lap_bm.kat_total ^= rinci;
        if csv {
            self.simpan_lapbm_csv(&tb);
        }
    }
}

/// `gtExFmt`: desimal menurut besarnya nilai
fn unsur(v: Option<f64>) -> String {
    v.map_or("–".into(), |v| angka(v, match v.abs() {
        x if x >= 100.0 => 0,
        x if x >= 10.0 => 1,
        x if x >= 0.1 => 2,
        _ => 3,
    }))
}
/// batas sumbu yang bulat (`gtNice`)
fn bulat(v: f64) -> f64 {
    if !(v > 0.0) {
        return 1.0;
    }
    let e = 10f64.powf(v.log10().floor());
    let m = v / e;
    [1.0, 2.0, 2.5, 5.0].into_iter().find(|b| m <= *b).unwrap_or(10.0) * e
}
/// Grafik per periode: batang ton per kelas + waste, garis kadar ore (sumbu kanan). Mengembalikan periode yang diklik.
fn grafik(ui: &mut egui::Ui, tb: &Tabel, sp: usize) -> Option<usize> {
    let r = &tb.baris[..tb.n_lompat.min(tb.baris.len())];
    let (n, k) = (r.len(), tb.kelas.len());
    let (re, resp) = {
        let (id, re) = ui.allocate_space(Vec2::new(ui.available_width().max(420.0), 220.0));
        (re, ui.interact(re, id, egui::Sense::click()))
    };
    if n == 0 {
        return None;
    }
    let p = ui.painter_at(re);
    let f = egui::FontId::proportional(10.0);
    let label = |l: &str| l.replacen("Bench RL ", "", 1).replace(",0", "");
    // label miring bila tidak muat mendatar
    let lebar = r.iter().map(|q| p.layout_no_wrap(label(&q.0), f.clone(), redup()).size().x).fold(0.0, f32::max);
    let miring = lebar + 6.0 > (re.width() - 110.0) / n as f32;
    let pl = egui::Rect::from_min_max(re.min + Vec2::new(62.0, 10.0), re.max - Vec2::new(48.0, if miring { 58.0 } else { 26.0 }));
    let tm = bulat(r.iter().map(|q| q.1.t.iter().sum::<f64>()).fold(0.0, f64::max));
    let gm = bulat(r.iter().filter_map(|q| q.1.kadar()).fold(0.0, f64::max) * 1.1);
    let y = |v: f64, m: f64| pl.bottom() - (v / m) as f32 * pl.height();
    let xc = |i: usize| pl.left() + (i as f32 + 0.5) * pl.width() / n as f32;
    let bw = (pl.width() / n as f32 * 0.72).min(54.0);
    let merah = Color32::from_rgb(0xe6, 0x49, 0x80);
    for i in 0..5 {
        let v = i as f64 / 4.0;
        let yy = y(v, 1.0);
        p.hline(pl.x_range(), yy, Stroke::new(1.0, garis()));
        p.text(egui::pos2(pl.left() - 5.0, yy), egui::Align2::RIGHT_CENTER, singkat(tm * v), f.clone(), redup());
        p.text(egui::pos2(pl.right() + 5.0, yy), egui::Align2::LEFT_CENTER, angka(gm * v, 2), f.clone(), merah);
    }
    let warna = |c: usize| if c == k { warna32(0xa1887f) } else { warna32(ps_core::bm3d::warna_utama(c)) };
    let tiap = if miring { n.div_ceil(30) } else { 1 };
    let (mut g, mut nilai) = (Vec::new(), Vec::new());
    for (i, (lab, j)) in r.iter().enumerate() {
        let mut a = 0.0;
        for c in std::iter::once(k).chain(0..k) {
            if j.t[c] > 0.0 {
                let kotak = egui::Rect::from_x_y_ranges(xc(i) - bw / 2.0..=xc(i) + bw / 2.0, y(a + j.t[c], tm)..=y(a, tm));
                p.rect_filled(kotak, 0.0, warna(c));
                a += j.t[c];
            }
        }
        if i + 1 == sp {
            p.rect_stroke(egui::Rect::from_x_y_ranges(xc(i) - bw / 2.0 - 3.0..=xc(i) + bw / 2.0 + 3.0, pl.y_range()), 0.0, Stroke::new(1.6, warna32(0xf08c00)), egui::StrokeKind::Outside);
        }
        if let Some(v) = j.kadar() {
            let q = egui::pos2(xc(i), y(v, gm));
            if n <= 16 {
                // alas agar terbaca di atas batang
                let gl = p.layout_no_wrap(angka(v, 2), f.clone(), merah);
                let k = egui::Align2::CENTER_BOTTOM.anchor_size(q - Vec2::new(0.0, 7.0), gl.size());
                nilai.push((k, gl));
            }
            g.push(q);
        }
        if i % tiap == 0 {
            let s = label(lab);
            if miring {
                let gl = p.layout_no_wrap(s, f.clone(), redup());
                // ujung kanan teks di bawah batang, miring 40°
                let (w, sd) = (gl.size().x, 40f32.to_radians());
                let mut t = egui::epaint::TextShape::new(egui::pos2(xc(i) - w * sd.cos(), pl.bottom() + 6.0 + w * sd.sin()), gl, redup());
                t.angle = -sd;
                p.add(t);
            } else {
                p.text(egui::pos2(xc(i), pl.bottom() + 5.0), egui::Align2::CENTER_TOP, s, f.clone(), redup());
            }
        }
    }
    p.hline(pl.x_range(), pl.bottom(), Stroke::new(1.0, redup()));
    for q in &g {
        p.circle_filled(*q, 2.6, merah);
    }
    p.add(egui::Shape::line(g, Stroke::new(1.6, merah)));
    for (k, gl) in nilai {
        p.rect_filled(k.expand2(Vec2::new(3.0, 0.0)), 2.0, panel());
        p.galley(k.min, gl, merah);
    }
    ui.horizontal_wrapped(|ui| {
        for c in 0..=k {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 0.0, warna(c));
            ui.small(if c == k { "Waste".to_string() } else { format!("{} ({}{})", tb.kelas[c].nama, tb.kelas[c].lo, tb.kelas[c].hi.map_or("+".into(), |h| format!("–{h}"))) });
        }
        ui.small(RichText::new(t("— kadar ore (sumbu kanan)")).color(merah));
        ui.small(RichText::new(t("klik batang / baris = lihat periode itu di 3D")).color(redup()));
    });
    let i = |q: egui::Pos2| pl.x_range().contains(q.x).then(|| (((q.x - pl.left()) / pl.width() * n as f32) as usize).min(n - 1));
    if let Some(i) = resp.hover_pos().and_then(i) {
        let j = &r[i].1;
        resp.clone().on_hover_text_at_pointer(format!("{}\n{} t ore @ {} g/t · waste {} BCM · SR {}", r[i].0, angka(j.ore(), 0), j.kadar().map_or("–".into(), |g| angka(g, 2)), angka(j.waste(), 0), j.sr().map_or("–".into(), |v| angka(v, 2))));
    }
    resp.clicked().then(|| resp.interact_pointer_pos().and_then(i)).flatten()
}

/// Isi jendela laporan.
#[derive(Default)]
pub struct Tabel {
    /// baris ke-0 … n−1 = periode jadwal (grafik, kumulatif, klik = lihat di 3D)
    pub n_lompat: usize,
    /// label saat tiap periode selesai (jadwal jalur)
    pub selesai: Vec<String>,
    /// rincian armada: (baris, armada, jumlah)
    pub fleet: Vec<(usize, String, lb::Jumlah)>,
    /// unsur lain & kategori ore
    pub isi: lb::Isi,
    /// jumlah per tujuan material
    pub tujuan: Vec<(String, f64, &'static str)>,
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
