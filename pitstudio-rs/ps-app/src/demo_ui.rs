//! Demo terpandu (Bantuan → Demo terpandu) — padanan bab J & L demo Pit Studio HTML 0.1.43/0.1.44 (a32 / a114) dengan
//! logika mine planner: drop cut dari ujung jalan angkut, bench demi bench dari atas, lantai kerja minimal 3 blok sebelum
//! bench di bawahnya dibuka (bukan sumur sempit 3 bench). Data = demo K (topografi, block model fiktif, jalan angkut pit
//! final, 631 blok tambang 5 × 5 m, bench 10 m). Keterangan: Bahasa Inggris bila bahasa aplikasi English, selain itu
//! Indonesia (seperti a114). Setiap langkah = aksi nyata ke mesin jadwal (`ps_core::jadwal`), bukan rekaman.

use super::*;
use ps_core::jadwal::HasilJadwal;

/// Masukan jadwal demo K dengan titik jalan angkut pit final (kunci paritas `data/jadwal_tambang/input.json`).
const DEMO_JALAN: &str = include_str!("../../data/jadwal_tambang/input.json");

#[derive(Clone, Copy)]
pub enum Aksi {
    Tidak,
    /// muat demo K + jalan angkut
    Muat,
    /// kamera (yaw, pitch, faktor jarak)
    Kamera(f32, f32, f32),
    /// panel Pit Schedule dibuka
    Panel,
    /// jalankan jadwal otomatis dengan aturan ramp / lead2; simpan ringkasan pembukaan bench ke slot 0 / 1
    Jalankan { ramp: bool, lead2: i64, slot: usize },
    /// tampilkan sampai periode n (0 = semua)
    Periode(u32),
    /// putar per periode + animasi alat
    Putar,
    /// panel kanan tab Data (tabel periode)
    Data,
    /// langkah bab A–W: fungsi aplikasi (demo_bab.rs)
    Jalan(fn(&mut App, &egui::Context)),
}

pub struct Langkah {
    pub judul: &'static str,
    pub sub: [&'static str; 2],
    pub teks: [&'static str; 2],
    pub dur: f64,
    pub aksi: Aksi,
}

pub const fn l(judul: &'static str, sub: [&'static str; 2], teks: [&'static str; 2], dur: f64, aksi: Aksi) -> Langkah {
    Langkah { judul, sub, teks, dur, aksi }
}

pub const BAB: [(&str, [&str; 2]); 23] = [
    ("A", ["Persiapan: topografi & trim", "Preparation: topography & trim"]),
    ("B", ["Pit final dari garis urat", "Final pit from a vein line"]),
    ("C", ["Staging di dalam pit final", "Staging inside the final pit"]),
    ("D", ["Hauling Road di luar pit", "Hauling road outside the pit"]),
    ("E", ["Lantai bertingkat + jalan tengah", "Stepped floor + centre road"]),
    ("F", ["Edit pit: bentuk ulang, push back, perdalam", "Edit pit: reshape, pushback, deepen"]),
    ("G", ["Edit Manual & Kuas Dinding", "Manual edit & Wall Brush"]),
    ("H", ["Layout peta", "Map layout"]),
    ("I", ["Pit dua lantai + jalan penghubung", "Two-floor pit + connecting road"]),
    ("J", ["Pit Schedule — jadwal per fleet dengan logika tambang", "Pit Schedule — fleet schedule with mine planning logic"]),
    ("K", ["Tutorial: pit jadi → laporan per bench / fleet", "Tutorial: finished pit → report per bench / fleet"]),
    ("L", ["Blok tambang: drop cut & lantai kerja, tanpa sumur 3 bench", "Mining blocks: drop cut & working floor, no 3-bench sump"]),
    ("M", ["Pit Schedule dalam 4 langkah", "Pit Schedule in 4 steps"]),
    ("N", ["Warna topografi, Block model 3D, Putus & Sambung", "Topography colour, 3D block model, Break & Join"]),
    ("O", ["Mengenal antarmuka", "Interface tour"]),
    ("P", ["Laporan block model", "Block model report"]),
    ("Q", ["Rainbow Contour", "Rainbow Contour"]),
    ("R", ["Warna garis", "Line colours"]),
    ("S", ["Ortofoto", "Orthophoto"]),
    ("T", ["Catchment area", "Catchment area"]),
    ("U", ["Jadwal otomatis & kuncian SR", "Automatic schedule & SR lock"]),
    ("V", ["Cadangan otomatis & log", "Automatic backup & log"]),
    ("W", ["Pit shell → desain", "Pit shell → design"]),
];

pub fn langkah(bab: usize) -> Vec<Langkah> {
    use Aksi::*;
    match BAB[bab].0 {
        "J" => vec![
            l("J · Pit Schedule", ["Menyiapkan data latihan", "Preparing the practice data"],
              ["Bab J memakai demo K: topografi, block model dan jalan angkut pit final fiktif. Area pit dibagi menjadi 631 blok tambang 5 × 5 m, tinggi bench 10 m.",
               "Chapter J uses demo K: fictitious topography, block model and final-pit haul road. The pit area is divided into 631 mining blocks of 5 × 5 m with 10 m benches."], 6.0, Muat),
            l("J · 1 Blok tambang", ["Bench × blok, warna per bench", "Bench × block, coloured by bench"],
              ["Tiap blok membawa lantai RL bench-nya sendiri, sehingga galian rata per bench. Jalan angkut pit final masuk dari timur laut.",
               "Each block carries its own bench floor RL, so the excavation is flat per bench. The final-pit haul road enters from the north-east."], 6.0, Kamera(-0.6, 0.75, 1.0)),
            l("J · 2 Aturan tambang", ["Drop cut dari jalan angkut + lantai kerja", "Drop cut from the haul road + working floor"],
              ["Aturan penggalian: blok pertama tiap bench harus dekat titik jalan angkut pada RL bench itu (drop cut), dan bench di bawahnya baru dibuka bila bench atas sudah tergali minimal 3 blok — lantai kerja untuk excavator & DT.",
               "Digging rules: the first block of each bench must sit next to the haul road at that bench RL (drop cut), and the bench below opens only after at least 3 blocks of the bench above are mined — a working floor for excavator and trucks."], 9.0, Panel),
            l("J · 3 Jalankan", ["Jadwal otomatis per fleet", "Automatic schedule per fleet"],
              ["Mesin jadwal mengisi tiap periode sesuai kapasitas fleet, target kadar dan SR, mengikuti aturan tadi.",
               "The scheduler fills each period from fleet capacity, grade and strip-ratio targets, following those rules."], 6.0, Jalankan { ramp: true, lead2: 3, slot: 1 }),
            l("J · 4 Drop cut", ["Periode pertama", "First period"],
              ["Penggalian dimulai di bench teratas, di ujung jalan angkut. Bench itu dilebarkan dulu sebelum turun.",
               "Mining starts on the top bench at the end of the haul road. That bench is widened first before going down."], 6.0, Periode(3)),
            l("J · 5 Bench demi bench", ["Putar per periode", "Play period by period"],
              ["Loader menggali blok periode ini, DT mengangkut ke luar pit; periode berikutnya menunggu periode ini selesai. Bench turun bertahap dari kaki ramp.",
               "The loader digs this period's blocks and trucks haul them out of the pit; the next period waits for this one. Benches step down from the ramp toe."], 16.0, Putar),
            l("J · 6 Hasil", ["Tabel per periode", "Per-period table"],
              ["Tab Data: ore, kadar, waste, SR dan pemakaian kapasitas tiap periode. Warna blok = periode gali.",
               "Data tab: ore, grade, waste, strip ratio and capacity use per period. Block colour = mining period."], 8.0, Data),
            l("Selesai", ["Demo bab J selesai", "Chapter J finished"],
              ["Data → aturan tambang → Jalankan → putar & tabel. Tekan ■ untuk menutup demo.",
               "Data → mining rules → Run → playback & table. Press ■ to close the demo."], 5.0, Tidak),
        ],
        "L" => vec![
            l("L · Blok tambang", ["Menyiapkan data latihan", "Preparing the practice data"],
              ["Bab L membandingkan urutan gali tanpa dan dengan aturan tambang pada blok demo K yang sama.",
               "Chapter L compares the digging sequence without and with mining rules on the same demo K blocks."], 5.0, Muat),
            l("L · 1 Tanpa aturan", ["Gali blok terbaik dulu", "Best block first"],
              ["Tanpa aturan, mesin mengambil blok terbaik di mana pun: bench dibuka walau bench di atasnya belum tergali satu blok pun — sumur sempit yang tidak bisa dilalui alat.",
               "Without rules the scheduler takes the best block anywhere: a bench opens although not a single block above it is mined — a narrow sump no equipment can reach."], 9.0, Jalankan { ramp: false, lead2: 0, slot: 0 }),
            l("L · 1 Tanpa aturan", ["Lihat 8 periode pertama", "First 8 periods"], ["", ""], 7.0, Periode(8)),
            l("L · 2 Aturan tambang", ["Drop cut + lantai kerja 3 blok", "Drop cut + 3-block working floor"],
              ["Dengan aturan: bench teratas dibuka di ujung jalan angkut, dilebarkan minimal 3 blok, baru drop cut satu bench di kaki ramp.",
               "With rules: the top bench opens at the end of the haul road, is widened by at least 3 blocks, then a one-bench drop cut at the ramp toe."], 9.0, Jalankan { ramp: true, lead2: 3, slot: 1 }),
            l("L · 2 Aturan tambang", ["Lihat 8 periode pertama", "First 8 periods"], ["", ""], 7.0, Periode(8)),
            l("L · 3 Bandingkan", ["Blok bench atas saat bench baru dibuka", "Blocks mined above when a bench opens"], ["", ""], 12.0, Tidak),
            l("Selesai", ["Demo bab L selesai", "Chapter L finished"],
              ["Aturan menyala di konfigurasi baru (Pit Schedule → Aturan penggalian). Tekan ■ untuk menutup demo.",
               "The rules are on in new configurations (Pit Schedule → Digging rules). Press ■ to close the demo."], 5.0, Tidak),
        ],
        b => super::demo_bab::langkah(b),
    }
}

/// Ringkasan pembukaan bench (urutan `buka`): "RL 370 (0) → RL 360 (3) → …" = RL lantai atas bench, blok bench atas yang
/// sudah tergali saat bench dibuka.
pub fn ringkas_buka(h: &HasilJadwal, bh: f64, n: usize) -> (String, usize) {
    let s: Vec<String> = h.buka.iter().take(n).map(|b| format!("RL {:.0} ({})", (b.k + 1) as f64 * bh, b.atas)).collect();
    let sumur = h.buka.iter().filter(|b| b.ada_atas > 0 && b.atas < 3).count();
    (s.join(" → "), sumur)
}

#[derive(Default)]
pub struct Demo {
    pub aktif: bool,
    pub bab: usize,
    pub i: usize,
    pub t0: f64,
    pub jeda: bool,
    /// ringkasan pembukaan bench: [tanpa aturan, dengan aturan]
    pub catat: [Option<(String, usize)>; 2],
    /// langkah tujuan: langkah sebelumnya dijalankan berurutan tanpa jeda (mundur, kait uji)
    pub ke: usize,
    /// detik langkah yang sudah berjalan (tetap selama dijeda)
    el: f64,
    /// keadaan aplikasi pengguna, kembali saat demo ditutup
    pub simpan: Option<Box<super::demo_bab::Simpanan>>,
    /// demo langsung yang dipilih di menu; dimulai sebelum panel bingkai berikutnya digambar
    pub pamer: Option<&'static str>,
}

fn en() -> usize {
    usize::from(i18n::bahasa() == 1)
}

impl App {
    pub(super) fn mulai_demo(&mut self, bab: usize) {
        self.tutup_demo();
        let s = Some(Box::new(self.demo_simpan()));
        self.demo = Demo { aktif: true, bab, t0: -1.0, simpan: s, ..Default::default() };
        self.jadwal = None;
        self.ada_hasil = false;
        self.pilih = Pilih::Tidak;
    }

    /// demo ditutup: project dan tampilan pengguna kembali seperti sebelum demo
    pub(super) fn tutup_demo(&mut self) {
        self.demo.aktif = false;
        if let Some(s) = self.demo.simpan.take() {
            self.demo_pulihkan(*s);
        }
    }

    /// data demo K + titik jalan angkut pit final
    pub(super) fn demo_muat(&mut self) {
        self.muat_demo();
        if let Some(jd) = self.jadwal.as_mut()
            && let Ok(inp) = serde_json::from_str::<InputJadwal>(DEMO_JALAN)
        {
            jd.inp = inp;
        }
        self.putar = false;
        self.alat = false;
        self.ps_buka = false;
        self.legenda = false;
        self.tampil.sampai_periode = 0;
        self.atur_kamera(-0.6, 0.9);
    }

    fn demo_aksi(&mut self, a: Aksi, ctx: &egui::Context) {
        match a {
            Aksi::Tidak => {}
            Aksi::Jalan(f) => f(self, ctx),
            Aksi::Muat => self.demo_muat(),
            Aksi::Kamera(y, p, f) => {
                self.atur_kamera(y, p);
                self.kam.jarak *= f;
            }
            Aksi::Panel => self.ps_buka = true,
            Aksi::Jalankan { ramp, lead2, slot } => {
                if let Some(jd) = self.jadwal.as_mut() {
                    jd.cfg.sq.insert("ramp".into(), ramp.into());
                    jd.cfg.sq.insert("lead2".into(), lead2.into());
                }
                self.jalankan_jadwal(false);
                if let Some(jd) = &self.jadwal
                    && let Some(h) = &jd.hasil
                {
                    self.demo.catat[slot] = Some(ringkas_buka(h, jd.inp.bh, 5));
                }
                self.putar = false;
                self.tampil.sampai_periode = 0;
            }
            Aksi::Periode(n) => {
                self.putar = false;
                self.ps_buka = false;
                self.tampil.warna = ModeWarna::Periode;
                self.un.warna = Default::default();
                self.tampil.sampai_periode = n.min(self.proyek.periode.len() as u32);
            }
            Aksi::Putar => {
                self.ps_buka = false;
                self.tampil.warna = ModeWarna::Periode;
                self.un.warna = Default::default();
                self.alat = true;
                self.alat_selesai = false;
                self.tampil.sampai_periode = 0;
                self.putar = true;
            }
            Aksi::Data => {
                self.putar = false;
                self.alat = false;
                self.ktab = 1;
                self.ps_buka = false;
                self.tampil.warna = ModeWarna::Periode;
                self.un.warna = Default::default();
                self.tampil.sampai_periode = 0;
            }
        }
        self.kotor = true;
    }

    /// Teks langkah; langkah tanpa teks tetap memakai catatan perbandingan.
    fn demo_teks(&self, s: &Langkah) -> String {
        let e = en();
        let c = |k: usize| self.demo.catat[k].as_ref();
        let baris = |k: usize| {
            c(k).map_or(String::new(), |(r, n)| {
                if e == 1 { format!("{r}   · benches opened with < 3 blocks mined above: {n}") } else { format!("{r}   · bench dibuka dengan < 3 blok atas tergali: {n}") }
            })
        };
        if !s.teks[e].is_empty() {
            return s.teks[e].to_string();
        }
        match (s.judul, e) {
            ("L · 3 Bandingkan", 1) => format!(
                "RL bench (blocks of the bench above already mined when it opened):\nWithout rules: {}\nWith rules:    {}\nWithout rules the pit sinks as a sump; with rules every bench gets a working floor first.",
                baris(0),
                baris(1)
            ),
            ("L · 3 Bandingkan", _) => format!(
                "RL bench (blok bench atas yang sudah tergali saat bench dibuka):\nTanpa aturan:  {}\nDengan aturan: {}\nTanpa aturan pit turun seperti sumur; dengan aturan tiap bench mendapat lantai kerja dulu.",
                baris(0),
                baris(1)
            ),
            (j, 1) if j.contains("Tanpa") => format!("Bench opening order: {}", baris(0)),
            (j, _) if j.contains("Tanpa") => format!("Urutan pembukaan bench: {}", baris(0)),
            (_, 1) => format!("Bench opening order: {}", baris(1)),
            _ => format!("Urutan pembukaan bench: {}", baris(1)),
        }
    }

    /// Jalankan langkah demo dan gambar kotak keterangan di bawah area 3D.
    pub(super) fn tick_demo(&mut self, ctx: &egui::Context) {
        if !self.demo.aktif {
            return;
        }
        let ls = langkah(self.demo.bab);
        let jam = ctx.input(|i| i.time);
        if self.demo.t0 < 0.0 {
            self.demo.t0 = jam;
            self.demo_aksi(ls[self.demo.i].aksi, ctx);
        }
        let s = &ls[self.demo.i];
        // jam langkah menunggu hitungan latar
        let sibuk = self.demo_sibuk();
        if sibuk {
            self.demo.t0 = jam;
        }
        if !sibuk && self.demo_pit.is_none() && s.sub[0] == super::demo_bab::SIAP {
            self.demo_pit = self.pf.hasil.clone();
        }
        if self.demo.jeda && self.demo.i >= self.demo.ke {
            self.demo.t0 = jam - self.demo.el;
        }
        let el = jam - self.demo.t0;
        self.demo.el = el;
        let (mut maju, mut mundur, mut henti) = (false, false, false);
        let e = en();
        let teks = self.demo_teks(s);
        let r = self.rect_3d;
        egui::Area::new(egui::Id::new("demo_ket"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(r.left() + 16.0, r.bottom() - 16.0))
            .pivot(egui::Align2::LEFT_BOTTOM)
            .show(ctx, |ui| {
                // tembus pandang dan tanpa bingkai mencolok: pit di belakangnya tetap terlihat
                let [pr, pg, pb, _] = panel().to_array();
                let isi = Color32::from_rgba_unmultiplied(pr, pg, pb, 150);
                Frame::new().fill(isi).stroke(Stroke::new(1.0, tx().gamma_multiply(0.12))).corner_radius(8).inner_margin(Margin::symmetric(12, 9)).show(ui, |ui| {
                    ui.set_width((r.width() - 32.0).min(560.0));
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let wg = &mut ui.visuals_mut().widgets;
                    for w in [&mut wg.inactive, &mut wg.noninteractive] {
                        (w.weak_bg_fill, w.bg_fill, w.bg_stroke) = (Color32::TRANSPARENT, Color32::TRANSPARENT, Stroke::NONE);
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.small(RichText::new(s.judul).color(redup()));
                        ui.label(RichText::new(s.sub[e]).strong());
                    });
                    ui.label(RichText::new(teks).size(12.5));
                    if matches!(s.aksi, Aksi::Jalan(_)) && !self.pesan.is_empty() {
                        ui.small(RichText::new(if sibuk { t("Menghitung…") } else { &self.pesan }).color(redup()));
                    }
                    // video: tombol kendali tidak perlu tampil
                    if self.naskah.is_some() {
                        return;
                    }
                    ui.horizontal(|ui| {
                        mundur = ui.add_enabled(self.demo.i > 0, egui::Button::new("|◀")).on_hover_text(t("Langkah sebelumnya")).clicked();
                        let ik = if self.demo.jeda { "▶" } else { "❚❚" };
                        if ui.button(ik).on_hover_text(t("Putar / jeda")).clicked() {
                            self.demo.jeda = !self.demo.jeda;
                        }
                        maju = ui.add_enabled(!sibuk, egui::Button::new("▶|")).on_hover_text(t("Langkah berikutnya")).clicked();
                        henti = ui.button("■").on_hover_text(t("Tutup demo")).clicked();
                        ui.small(RichText::new(format!("{}/{}", self.demo.i + 1, ls.len())).color(redup()));
                        let u = (el / s.dur).clamp(0.0, 1.0) as f32;
                        ui.add(egui::ProgressBar::new(u).desired_height(3.0).fill(tx().gamma_multiply(0.35)));
                    });
                });
            });
        let kejar = self.demo.i < self.demo.ke;
        if kejar {
            maju = !sibuk;
        } else if !self.demo.jeda && el >= s.dur {
            maju = true;
        }
        // kait uji PITSTUDIO_DEMO_LOG=1: hasil & galat tiap langkah
        if maju && std::env::var_os("PITSTUDIO_DEMO_LOG").is_some() {
            println!("DEMO {} {}/{} {} → {} {}", BAB[self.demo.bab].0, self.demo.i + 1, ls.len(), s.sub[0], self.pesan, self.demo_galat());
        }
        if henti || (maju && self.demo.i + 1 >= ls.len()) {
            self.tutup_demo();
            // tanpa ini kartu demo tertinggal di layar sampai ada gerakan tetikus
            ctx.request_repaint();
            return;
        }
        if maju || mundur {
            self.demo.i = if maju { self.demo.i + 1 } else { self.demo.i - 1 };
            self.demo.t0 = -1.0;
            // mundur: langkah dari awal diulang supaya keadaan project cocok
            if mundur {
                (self.demo.ke, self.demo.i) = (self.demo.i, 0);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use ps_core::jadwal::{Fleet, Pengaturan, PeriodeKal, jalankan};

    fn hasil(ramp: bool, lead2: i64) -> (HasilJadwal, f64) {
        let inp: InputJadwal = serde_json::from_str(DEMO_JALAN).unwrap();
        let v: serde_json::Value = serde_json::from_str(DEMO_CFG).unwrap();
        let mut sq = v["sq"].as_object().unwrap().clone();
        sq.insert("ramp".into(), ramp.into());
        sq.insert("lead2".into(), lead2.into());
        let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq };
        let fleet: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
        let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
        (jalankan(&inp, &cfg, &fleet, &kal).unwrap(), inp.bh)
    }

    /// Bab L: tanpa aturan ada bench yang dibuka sebelum bench atasnya tergali 3 blok (sumur); dengan aturan tidak ada,
    /// dan bench pertama yang dibuka = bench teratas.
    #[test]
    fn bab_l_aturan_menghapus_sumur() {
        let (a, bh) = hasil(false, 0);
        let (b, _) = hasil(true, 3);
        let (ra, na) = ringkas_buka(&a, bh, 5);
        let (rb, nb) = ringkas_buka(&b, bh, 5);
        println!("tanpa: {ra} · {na}\ndengan: {rb} · {nb}");
        assert!(na > 0, "tanpa aturan harus ada sumur");
        assert_eq!(nb, 0, "dengan aturan tidak boleh ada sumur");
        let k_top = b.buka.iter().map(|q| q.k).max().unwrap();
        assert_eq!(b.buka[0].k, k_top);
        assert_eq!(b.buka[0].ada_atas, 0);
    }

    #[test]
    fn langkah_lengkap_dwibahasa() {
        let id: String = BAB.iter().map(|b| b.0).collect();
        assert_eq!(id, "ABCDEFGHIJKLMNOPQRSTUVW", "bab demo sama dengan HTML 0.1.45");
        for b in 0..BAB.len() {
            let ls = langkah(b);
            assert!(ls.len() >= 3, "{}", BAB[b].0);
            for s in &ls {
                assert!(s.dur > 0.0 && !s.sub[0].is_empty() && !s.sub[1].is_empty());
                assert_eq!(s.teks[0].is_empty(), s.teks[1].is_empty(), "{}", s.judul);
            }
        }
    }
}
