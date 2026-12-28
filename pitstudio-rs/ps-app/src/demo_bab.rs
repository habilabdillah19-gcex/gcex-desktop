//! Bab demo terpandu A–I, K, M–W (padanan a24 / a28 / a32 / a63 / a82 / a89 / a93 / a95 / a96 / a97 / a99 / a99a / a99d). Setiap
//! langkah menjalankan mesin yang sama dengan tombol di aplikasi (*Buat pit*, staging, jadwal, …) pada project latihan fiktif;
//! tidak ada rekaman. Project pengguna disimpan utuh di memori selama demo (`Simpanan`) dan kembali saat demo ditutup.

use super::demo_ui::{Aksi, Langkah, l};
use super::*;
use Aksi::{Jalan, Kamera as Kam};
use std::io::Read;

const LATIHAN: &[u8] = include_bytes!("../../data/proyek/k.pit.json.gz");
const BM: &[u8] = include_bytes!("../../data/demo_k.mdl.gz");

pub(super) fn buka_gz(b: &[u8]) -> Vec<u8> {
    let mut o = Vec::new();
    flate2::read::GzDecoder::new(b).read_to_end(&mut o).expect("data latihan utuh");
    o
}

macro_rules! simpanan {
    (ambil: $($f:ident : $t:ty),* ; salin: $($g:ident : $u:ty),*) => {
        /// keadaan aplikasi milik pengguna selama demo berjalan
        pub struct Simpanan { proyek: Proyek, $($f: $t,)* $($g: $u,)* }
        impl App {
            pub(super) fn demo_simpan(&mut self) -> Simpanan {
                let v = self.b3.versi;
                let s = Simpanan {
                    proyek: std::mem::replace(&mut self.proyek, Proyek::kosong(-500.0, -500.0, 500.0, 500.0, 0.0, 0.0)),
                    $($f: std::mem::take(&mut self.$f),)*
                    $($g: self.$g.clone(),)*
                };
                self.b3.versi = v + 1;
                self.kotor = true;
                s
            }
            pub(super) fn demo_pulihkan(&mut self, s: Simpanan) {
                let v = self.b3.versi;
                self.proyek = s.proyek;
                $(self.$f = s.$f;)*
                $(self.$g = s.$g;)*
                // buffer GPU demo tidak dipakai lagi
                self.b3.versi = v + 1;
                self.kotor = true;
            }
        }
    };
}
simpanan! {
    ambil: nama_file: String, jadwal: Option<DataJadwal>, lapisan: Vec<impor::Lapisan>, muat: Option<impor::Muat>,
        antre: Vec<(impor::Jenis, std::path::PathBuf)>, buat_tunda: bool, siap: Option<ps_core::cadangan::Siap>,
        aturan_ui: Option<ps_core::cadangan::Aturan>, cadangan: Option<RingkasCadangan>, lap_bm: lapbm::LapBm,
        say: sayatan_ui::SayUi, ly: layout_ui::LyUi, psh: pitshell_ui::PshUi, un: unsur_ui::UnsurUi, ct: catchment_ui::CtUi,
        wr: warna_ui::Warna, b3: bm3d_ui::B3Ui, ag: autogt_ui::AgUi, kk: klik_ui::KkUi, or: orto_ui::OrUi, rb: rainbow_ui::RbUi,
        gt: geotek_ui::GtUi, ter: teras_ui::TerUi, lnk: penghubung_ui::LnkUi, ro: ramp_luar_ui::RoUi, ra: rapi_ui::RaUi,
        rc: rancang_ui::RcUi, fr: front_ui::FrUi, pd: pandu_ui::PdUi, sg: staging_ui::StagingUi, bt: blok_ui::BlokUi,
        jl: jalur_ui::JalurUi, trim: trim_ui::TrimUi, hr: hauling_ui::HrUi, et: edtitik_ui::EtUi, man: manual_ui::ManUi,
        dig: digit_ui::DigUi, dga: digit_ui::Dga, pit: Option<serde_json::Value>, permukaan: Option<ps_core::tin::Tin>,
        pf: pit_ui::PitUi, terpilih: Option<u32>, putar: bool, alat: bool;
    salin: tampil: Tampilan, kam: Kamera, pilih: Pilih, ps_buka: bool, langkah: u8, lini: bool, legenda: bool, vtab: u8, ktab: u8,
        lapis_warna: bool, lapis_garis: bool, lapis_label: bool, lapis_string: bool, ada_hasil: bool, lx: lapis_ui::LapisUi, pesan: String
}

/// tapak pit latihan (m): poligon persegi di sekitarnya
const PUSAT: [f64; 2] = [500_830.0, 9_100_570.0];
fn kotak_pit(dx: f64, dy: f64) -> Vec<[f64; 2]> {
    let [x, y] = PUSAT;
    vec![[x - dx, y - dy], [x + dx, y - dy], [x + dx, y + dy], [x - dx, y + dy]]
}

impl App {
    /// kerja latar yang ditunggu demo sebelum langkah berikutnya
    pub(super) fn demo_sibuk(&self) -> bool {
        self.pf.jalan.is_some()
            || self.ra.jalan.is_some()
            || self.ra.auto_jalan()
            || self.rc.jalan.is_some()
            || self.psh.jalan.is_some()
            || self.fr.jalan.is_some()
            || self.hr.jalan.is_some()
            || self.ro.jalan.is_some()
            || self.pd.kerja.is_some()
            || self.jl.muka.jalan.is_some()
            || self.or.rx.is_some()
            || self.muat.is_some()
            || !self.antre.is_empty()
            || self.buat_tunda
    }

    /// galat yang tampil pada langkah demo (kosong = tidak ada); dipakai kait uji
    pub(super) fn demo_galat(&self) -> String {
        [&self.pf.galat, &self.psh.galat, &self.rc.galat, &self.rb.galat, &self.ct.galat, &self.fr.galat, &self.hr.galat, &self.ro.galat]
            .into_iter()
            .filter(|g| !g.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// project latihan (topografi + garis urat fiktif); `bm` = block model fiktif juga dimuat, `buat` = Buat pit langsung
    pub(super) fn dm_siap(&mut self, bm: bool, buat: bool) {
        self.dm_tutup();
        self.lapisan.clear();
        self.aturan_ui = None;
        self.lap_bm = Default::default();
        let pj = String::from_utf8(buka_gz(LATIHAN)).map_err(|e| e.to_string()).and_then(|s| ps_core::proyek_pit::parse(&s)).expect("project latihan");
        self.pasang_pit(pj);
        (self.legenda, self.ps_buka, self.vtab) = (false, false, 0);
        self.pilih = Pilih::PitFinal;
        // area jadwal = seluruh tapak pit, bukan batas fase yang tersimpan di project latihan
        self.bt.bnd.clear();
        if bm {
            self.muat = Some(impor::mulai_data(impor::Jenis::Bm, "bm_latihan.mdl".into(), || buka_gz(BM)));
        }
        // pit latihan selalu sama: dibuat sekali per sesi, bab berikutnya langsung memakainya
        if buat && let Some(p) = self.demo_pit.clone() {
            p.pasang_jalan(None);
            self.pf.hasil = Some(p);
            self.kotor = true;
        } else if buat {
            self.buat_pit();
        }
        self.dm_kam(-0.9, 0.7, 900.0);
    }

    /// kamera ke tapak pit latihan
    fn dm_kam(&mut self, yaw: f32, pitch: f32, jarak: f32) {
        self.dm_kam_ke(PUSAT, yaw, pitch, jarak);
    }
    fn dm_kam_ke(&mut self, p: [f64; 2], yaw: f32, pitch: f32, jarak: f32) {
        let o = self.proyek.pusat();
        self.kam = Kamera { yaw, pitch, jarak, target: Vec3::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (290.0 - o[2]) as f32) };
        self.kotor = true;
    }

    /// semua jendela fitur ditutup (langkah berikutnya membuka jendelanya sendiri)
    fn dm_tutup(&mut self) {
        self.say_tutup_tab();
        (self.say.buka, self.ly.buka, self.psh.buka, self.ct.buka, self.rb.buka) = (false, false, false, false, false);
        (self.or.buka, self.b3.buka, self.gt.buka, self.ter.buka, self.lnk.buka) = (false, false, false, false, false);
        (self.ra.buka, self.rc.buka, self.fr.buka, self.pd.buka, self.trim.buka) = (false, false, false, false, false);
        (self.hr.buka, self.man.buka, self.lap_bm.buka, self.cad.buka, self.ps_buka) = (false, false, false, false, false);
        (self.pf.pilih_edit, self.kk.pintasan, self.kk.clip) = (false, false, None);
        self.vtab = 0;
    }

    /// string crest terpanjang di RL `z` (indeks string hasil pit)
    fn dm_crest(&self, z: f64) -> Option<usize> {
        let l: Vec<Vec<[f64; 3]>> = self.pf.hasil.as_ref()?.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let n = |i: usize| l[i].len();
        ps_core::desain::edit::daftar_bench(&l).iter().filter(|x| !x.3 && (l[x.0][0][2] - z).abs() < 0.1).map(|x| x.0).max_by_key(|&i| n(i))
    }

    fn dm_topo(&mut self, tampil: bool) {
        self.lapisan.iter_mut().filter(|l| l.jenis == impor::Jenis::Topo).for_each(|l| l.tampil = tampil);
        self.kotor = true;
    }

    fn dm_base(&mut self, b: serde_json::Value) {
        if let Some(p) = self.pit.as_mut() {
            p["base"] = b;
        }
        self.kotor = true;
    }

    /// blok teratas yang paling dekat ujung atas jalan pit diklik lebih dulu, lalu tetangganya: drop cut lalu melebar
    fn dm_klik(&mut self, n: usize) {
        let Some(h) = self.pf.hasil.clone() else { return };
        let ujung = h.hasil.s.iter().filter(|s| s.t == "road").flat_map(|s| s.pts.iter()).max_by(|a, b| a[2].total_cmp(&b[2])).copied().unwrap_or([PUSAT[0], PUSAT[1], 0.0]);
        self.bt.a.manual = true;
        self.langkah = 3;
        let km = self.proyek.blok.iter().map(|b| b.k).max().unwrap_or(0);
        // pusat kolom blok (strip, blok) dari sel grid
        let mut pusat: std::collections::HashMap<(i32, i32), [f64; 3]> = Default::default();
        let (p, nx) = (&self.proyek, self.proyek.nx);
        for (c, (s, b)) in p.strip.iter().zip(&p.blokx).enumerate().filter_map(|(c, (s, b))| Some((c, ((*s)?, (*b)?)))) {
            let n = 2 * ((c / nx) * (nx + 1) + c % nx);
            let q = pusat.entry((s, b)).or_default();
            (q[0], q[1], q[2]) = (q[0] + p.nodes[n], q[1] + p.nodes[n + 1], q[2] + 1.0);
        }
        let sel = |b: &ps_core::Blok| pusat.get(&(b.s, b.b)).map_or([f64::MAX; 2], |q| [q[0] / q[2], q[1] / q[2]]);
        let mut q: Vec<(f64, usize)> = (0..self.proyek.blok.len())
            .filter(|&i| self.proyek.blok[i].k >= km - 2)
            .map(|i| {
                let b = &self.proyek.blok[i];
                let c = sel(b);
                (f64::from(km - b.k) * 1e6 + (c[0] - ujung[0]).hypot(c[1] - ujung[1]), i)
            })
            .collect();
        q.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i) in q.into_iter().take(n) {
            self.bt_klik(i, false);
        }
        self.kotor = true;
    }

    fn dm_periode(&mut self, n: u32) {
        self.ps_buka = false;
        self.tampil.warna = ModeWarna::Periode;
        self.un.warna = Default::default();
        self.tampil.sampai_periode = n.min(self.proyek.periode.len() as u32);
        self.kotor = true;
    }

    /// foto udara latihan buatan (tajuk, jalur jalan, area terbuka) dengan world file di tapak pit
    fn dm_orto(&mut self) {
        let (w, h, px) = (900usize, 700usize, 0.8);
        let acak = |x: usize, y: usize, s: usize| {
            let q = ((x / s) as u32).wrapping_mul(374_761_393) ^ ((y / s) as u32).wrapping_mul(668_265_263);
            ((q ^ (q >> 13)).wrapping_mul(1_274_126_177) >> 24) as f32 / 255.0
        };
        let mut rgba = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let n = 0.5 * acak(x, y, 9) + 0.3 * acak(x, y, 3) + 0.2 * acak(x, y, 31);
                let jalan = (y as f32 - 210.0 - 90.0 * (x as f32 / 140.0).sin()).abs() < 9.0;
                let buka = ((x as f32 - 470.0) / 190.0).powi(2) + ((y as f32 - 390.0) / 120.0).powi(2) < 0.8 + 0.4 * n;
                let c = if jalan { [196.0, 170.0, 130.0] } else if buka { [168.0, 128.0, 88.0] } else { [52.0, 92.0, 44.0] };
                rgba.extend(c.map(|v: f32| (v * (0.75 + 0.5 * n)).clamp(0.0, 255.0) as u8));
                rgba.push(255);
            }
        }
        let aff = [px, 0.0, 0.0, -px, PUSAT[0] - px * w as f64 / 2.0, PUSAT[1] + px * h as f64 / 2.0];
        self.or_latihan(foto::Gambar { nm: "foto_latihan.jpg".into(), w, h, rgba: Arc::new(rgba), aff, full: String::new(), catatan: String::new() });
        self.or.buka = true;
    }

    fn dm_lap(&mut self) {
        if let Some(i) = self.lapisan.iter().position(|l| l.bm.is_some()) {
            self.hitung_lapbm(i);
        }
    }

    fn dm_warna(&mut self, sk: ps_core::topowarna::Skema, hs: bool) {
        (self.wr.topo.sk, self.wr.topo.hs, self.wr.topo.kontur) = (sk, hs, true);
        self.kotor = true;
    }
}

/// langkah yang hasil pit-nya disimpan untuk bab lain
pub const SIAP: &str = "Menyiapkan pit latihan";
fn siap(judul: &'static str, bm: bool) -> Langkah {
    let (id, en) = if bm {
        ("Project latihan fiktif: topografi, garis urat dan block model kecil. Pit final dibuat sekarang oleh mesin yang sama dengan tombol Buat pit. Project Anda disimpan dan kembali saat demo ditutup.",
         "Fictitious practice project: topography, a vein line and a small block model. The final pit is being built now by the same engine as the Build pit button. Your own project is kept and returns when the demo closes.")
    } else {
        ("Project latihan fiktif: topografi dan garis urat. Pit final dibuat sekarang oleh mesin yang sama dengan tombol Buat pit. Project Anda disimpan dan kembali saat demo ditutup.",
         "Fictitious practice project: topography and a vein line. The final pit is being built now by the same engine as the Build pit button. Your own project is kept and returns when the demo closes.")
    };
    l(judul, [SIAP, "Preparing the practice pit"], [id, en], 6.0, if bm { Jalan(|a, _| a.dm_siap(true, true)) } else { Jalan(|a, _| a.dm_siap(false, true)) })
}

fn akhir(id: &'static str, en: &'static str) -> Langkah {
    l("Selesai", ["Ringkasnya", "In short"], [id, en], 7.0, Jalan(|a, _| a.dm_tutup()))
}

pub fn langkah(bab: &str) -> Vec<Langkah> {
    match bab {
        "A" => vec![
            l("A · Persiapan", ["Topografi latihan", "Practice topography"],
              ["Topografi adalah dasar semua desain: File → Impor topografi (.str / .dxf). Data ini fiktif. Project Anda disimpan dan kembali saat demo ditutup.",
               "Topography is the basis of every design: File → Import topography (.str / .dxf). This data is fictitious. Your own project is kept and returns when the demo closes."], 7.0,
              Jalan(|a, _| { a.dm_siap(false, false); a.dm_base(serde_json::Value::Null); a.atur_kamera(-0.9, 0.7); })),
            l("A · Persiapan", ["Tampak atas", "Plan view"],
              ["Pandangan → Atas untuk memeriksa cakupan data: topografi harus melebihi rencana bukaan pit di semua sisi, supaya dinding bisa naik sampai permukaan.",
               "View → Top to check data coverage: topography must extend beyond the planned pit opening on all sides so walls can daylight."], 6.0, Kam(-std::f32::consts::FRAC_PI_2, 1.55, 1.0)),
            l("A · Trim topografi", ["Potong dengan poligon", "Trim with a polygon"],
              ["Desain baru → Trim topografi: gambar batas, pilih bagian yang disimpan, Terapkan. Hasilnya lapisan baru \"…_trim\"; topografi asal tidak berubah.",
               "New design → Trim topography: draw the boundary, choose the part to keep, Apply. The result is a new \"…_trim\" layer; the original is unchanged."], 9.0,
              Jalan(|a, _| { a.atur_kamera(-0.9, 0.7); a.trim = trim_ui::TrimUi { buka: true, ring: Some(kotak_pit(420.0, 330.0)), ..Default::default() }; a.trim_terapkan(); })),
            l("A · Trim topografi", ["Kembalikan", "Undo the trim"],
              ["Trim bisa dikembalikan kapan saja. Untuk desain pit, pakai topografi penuh kecuali datanya terlalu besar.",
               "A trim can be undone at any time. For pit design keep the full topography unless the data is too large."], 5.0,
              Jalan(|a, _| { a.trim_kembalikan(); a.dm_tutup(); })),
            akhir("Impor topografi → periksa cakupan → trim bila perlu. Lanjut ke bab B untuk mendesain pit.",
                  "Import topography → check coverage → trim if needed. Continue with chapter B to design the pit."),
        ],
        "B" => vec![
            l("B · 1 Bentuk awal", ["Garis urat di RL lantai", "Vein line at floor RL"],
              ["Mode Dasar pit: sumbu bijih digambar di RL 240 dengan lebar dasar 20 m. Pit dibangun dari dasar ke atas, jadi lantai mengikuti bijih, bukan sebaliknya.",
               "Pit-bottom mode: the ore axis is drawn at RL 240 with a 20 m base width. The pit is built upwards from the floor, so the floor follows the ore."], 8.0, Jalan(|a, _| a.dm_siap(true, false))),
            l("B · 2 Geoteknik", ["Lereng per bench / RL", "Slope per bench / RL"],
              ["Bench 5 m, muka 65°, berm 4 m tiap 3 bench. Bench tertentu punya aturannya sendiri (mis. catch berm 8 m di RL 270 dan 300, muka 55° dekat permukaan).",
               "5 m benches, 65° face, 4 m berm every 3 benches. Individual benches carry their own rules (e.g. 8 m catch berms at RL 270 and 300, 55° face near surface)."], 9.0, Jalan(|a, _| a.gt.buka = true)),
            l("B · 3 Jalan & Buat pit", ["Jalan 12 m, 10 %", "12 m ramp at 10 %"],
              ["Buat pit: bench disusun dari lantai sampai bertemu topografi, jalan masuk sebagai bagian dinding, bukan ditempel sesudahnya.",
               "Build pit: benches are stacked from the floor until they daylight, with the ramp as part of the wall rather than added afterwards."], 8.0, Jalan(|a, _| { a.dm_tutup(); a.buat_pit(); a.dm_kam(-0.9, 0.7, 900.0); })),
            l("B · 4 Kerapian", ["Empat tolok ukur", "Four quality checks"],
              ["Menggantung, silang, tidak dipatuhi, bergelombang: keempatnya diperiksa otomatis. Targetnya 0; pit latihan ini belum, jadi Properti menawarkan Buka rekomendasi untuk mencari pengaturan jalan yang lebih rapi.",
               "Hanging, crossing, non-compliant and wavy strings are checked automatically. The target is zero; this practice pit is not there yet, so Properties offers Open recommendations to look for a cleaner ramp setting."], 8.0, Jalan(|a, _| a.pilih = Pilih::PitFinal)),
            l("B · Hasil", ["Denah string", "String plan"],
              ["Topografi disembunyikan: crest, toe, jalan dan lantai. Periksa lebar jalan di tikungan dan kesinambungan catch berm.",
               "Topography hidden: crest, toe, ramp and floor. Check ramp width in the bends and continuity of the catch berms."], 8.0, Jalan(|a, _| { a.dm_topo(false); a.dm_kam(-std::f32::consts::FRAC_PI_2, 1.55, 900.0); })),
            l("B · Hasil", ["Pit final di topografi", "Final pit in topography"],
              ["Hasil & volume per bench ada di Properti; File → Ekspor menulis string .str / .dxf, permukaan .dxf dan tabel volume .csv.",
               "Result and volume per bench are in Properties; File → Export writes .str / .dxf strings, a .dxf surface and a .csv volume table."], 8.0, Jalan(|a, _| { a.dm_topo(true); a.dm_kam(-0.6, 0.6, 810.0); a.putar = false; })),
            akhir("Bentuk awal → geoteknik → jalan → Buat pit → periksa kerapian → ekspor.", "Starting shape → geotechnics → ramp → Build pit → check quality → export."),
        ],
        "C" => vec![
            siap("C · Staging", false),
            l("C · Staging", ["Batas = pit final", "Limit = final pit"],
              ["Jenis desain Staging: tahap galian tidak boleh melewati dinding pit final, supaya dinding akhir tidak terpotong oleh pushback awal.",
               "Design type Staging: a stage may never cut past the final wall, so early pushbacks do not damage the ultimate slope."], 7.0, Jalan(|a, _| { a.pilih_jenis(true); a.sg_pakai_hasil(); })),
            l("C · Buat staging", ["Tahap 1 sampai RL 280", "Stage 1 down to RL 280"],
              ["Poligon tahap 1 digambar di RL 280 di sisi barat, lalu Buat staging. Dinding yang bertemu batas final berhenti tepat di sana.",
               "The stage 1 polygon is drawn at RL 280 on the west side, then Build stage. Walls that meet the final limit stop exactly there."], 9.0,
              Jalan(|a, _| { a.sg_kait("rl=280;poly=500760,9100500/500900,9100540/500890,9100640/500750,9100600;buat"); a.dm_kam(-0.9, 0.75, 810.0); })),
            l("C · Hasil", ["Bandingkan dengan pit final", "Compare with the final pit"],
              ["Topografi disembunyikan: staging di dalam garis batas pit final. Bentuk awal, RL dan hasil staging terpisah dari Pit final.",
               "Topography hidden: the stage sits inside the final-pit outline. Its shape, RL and result are kept separate from the final pit."], 8.0, Jalan(|a, _| { a.dm_topo(false); a.dm_kam(-std::f32::consts::FRAC_PI_2, 1.55, 900.0); })),
            akhir("Pit final jadi batas → poligon tahap → Buat staging. Ulangi untuk tahap berikutnya.", "Final pit as limit → stage polygon → Build stage. Repeat for the next stage."),
        ],
        "D" => vec![
            siap("D · Hauling Road", false),
            l("D · Hauling Road", ["Dari mulut jalan pit", "From the pit exit"],
              ["Jalan disambung dari ujung atas jalan pit ke tujuan (dump / crusher). Beberapa alinyemen dihitung; yang timbunan, potongan dan panjangnya paling masuk akal dipilih.",
               "The road continues from the top of the pit ramp to its destination (dump / crusher). Several alignments are computed and the best trade-off of cut, fill and length is chosen."], 10.0,
              Jalan(|a, _| { a.hr_kait("berkelok;501250,9100800"); a.dm_kam(-1.1, 0.8, 900.0); })),
            l("D · Hauling Road", ["Badan jalan, potong & timbun", "Road body, cut & fill"],
              ["Kemiringan maksimum, volume potong dan timbun tampil di jendela. Volume yang seimbang mengurangi material angkut untuk konstruksi.",
               "Maximum grade, cut and fill volumes are listed in the window. A balanced cut and fill means less construction haulage."], 8.0, Jalan(|a, _| a.dm_kam(-1.3, 0.5, 940.0))),
            l("D · Hauling Road bebas", ["Titik awal & akhir bebas", "Free start & end points"],
              ["Mode bebas: awal dan tujuan diklik sendiri, tidak tersambung ke jalan pit. Berguna untuk jalan akses tambang atau antar-dump.",
               "Free mode: pick any start and end, not connected to the pit ramp. Useful for site access or dump-to-dump roads."], 9.0, Jalan(|a, _| { a.hr_kait("berkelok;501300,9100300;501050,9100850"); a.dm_kam(-1.1, 0.9, 950.0); })),
            akhir("Pilih pola → tujuan → Buat → pilih varian. Jalan ikut diekspor bersama pit.", "Choose pattern → destination → Build → pick a variant. The road is exported together with the pit."),
        ],
        "E" => vec![
            l("E · Lantai bertingkat", ["Pit di lereng", "Pit on a hillside"],
              ["Contoh desain terpisah: batas pit digambar sebagai Batas topo di lereng. Satu lantai datar akan membuang banyak waste di sisi atas.",
               "A separate design example: the pit limit is drawn as a topographic limit on a slope. A single flat floor would strip far too much waste on the uphill side."], 8.0,
              Jalan(|a, _| {
                  a.dm_siap(false, false);
for (k, v) in [("pH", 10.0), ("pN", 1.0), ("rG", 12.0), ("pZmin", 290.0)] {
                      a.prm_set(k, Some(v));
                  }
                  a.prm_set("srl", None);
                  if let Some(p) = a.pit.as_mut() {
                      p["ovr"] = serde_json::json!([]);
                  }
                  a.dm_base(serde_json::json!({"kind":"poly","src":[[500882.5,9100737.3],[501356.2,9100368.8],[501239.6,9100218.9],[500765.9,9100587.3]],"z":0.0,"mode":"topo","extra":[]}));
                  a.dm_kam_ke([501_060.0, 9_100_470.0], -0.9, 0.7, 1000.0);
              })),
            l("E · Sumbu jalan tengah", ["Lantai turun mengikuti jalan", "Floor steps down along the road"],
              ["Sumbu jalan digambar dari atas ke bawah lereng. Jalan menjadi taji batuan di tengah; lantai di kiri-kanannya turun bertingkat.",
               "The road axis is drawn from the top of the slope down. The road stays as a rock spur in the middle while the floor steps down on both sides."], 9.0,
              Jalan(|a, _| { a.ter = teras_ui::TerUi { buka: true, line: Some(vec![[500_840.0, 9_100_650.0], [501_290.0, 9_100_300.0]]), land: 10.0, on: true, ..Default::default() }; a.buat_pit(); a.dm_kam_ke([501_060.0, 9_100_470.0], -2.2, 0.75, 850.0); })),
            l("E · Hasil", ["Denah lantai bertingkat", "Stepped floor plan"],
              ["Tiap tingkat lantai bisa dicapai dari jalan tengah tanpa ramp spiral di dinding.", "Every floor step is reached from the centre road without a spiral ramp in the wall."], 8.0,
              Jalan(|a, _| { a.dm_tutup(); a.dm_topo(false); a.dm_kam_ke([501_060.0, 9_100_470.0], -std::f32::consts::FRAC_PI_2, 1.55, 850.0); })),
            akhir("Batas topo → sumbu jalan tengah → Buat pit. Cocok untuk pit dangkal di lereng.", "Topographic limit → centre road axis → Build pit. Suited to shallow hillside pits."),
        ],
        "F" => vec![
            siap("F · Edit pit", true),
            l("F · Geser string bench", ["Bench lain mengikuti", "Other benches follow"],
              ["Edit pit → Bentuk ulang bench: crest RL 300 digeser 6 m, bench di bawahnya dibangun ulang dengan geoteknik yang sama. Sudut lereng tetap dipatuhi.",
               "Edit pit → Reshape bench: the RL 300 crest is moved 6 m and the benches below are rebuilt with the same geotechnics, so slope angles are still honoured."], 9.0,
              Jalan(|a, _| { a.pf.be_sel = a.dm_crest(300.0); a.pf.be_d = 6.0; a.bentuk_ulang_pit(); })),
            l("F · Push back per zona", ["Hanya dinding di dalam poligon", "Only the wall inside the polygon"],
              ["Push back 12 m di sisi barat: berguna saat bijih menerus ke satu arah saja, tanpa menambah waste di sisi lain.",
               "A 12 m pushback on the west side: useful when ore continues in one direction only, without adding waste elsewhere."], 9.0,
              Jalan(|a, _| { a.pf.zona = Some(vec![[500_640.0, 9_100_425.0, 0.0], [500_800.0, 9_100_425.0, 0.0], [500_800.0, 9_100_700.0, 0.0], [500_640.0, 9_100_700.0, 0.0]]); a.ubah_ukuran_pit(true, 12.0); })),
            l("F · Perdalam", ["Lantai baru RL 230", "New floor RL 230"],
              ["Lantai diturunkan dua bench di bawah lantai lama. Lantai terbawah harus masih cukup lebar untuk alat muat; bila tidak, mesin menolak dan memberi tahu.",
               "The floor drops two benches below the old one. The new floor must still be wide enough for the loader; if not, the engine refuses and says so."], 9.0,
              Jalan(|a, _| { a.pf.zona = None; a.perdalam_pit(230.0); })),
            l("F · Dampak ke cadangan", ["Ore, kadar, waste, SR", "Ore, grade, waste, SR"],
              ["Setiap edit dihitung ulang terhadap block model: ringkasan di pojok 3D memberi tahu ore yang bertambah dan waste yang ikut terkupas.",
               "Every edit is re-evaluated against the block model: the summary in the 3D corner shows added ore and the waste stripped to get it."], 8.0, Jalan(|a, _| a.dm_kam(-0.6, 0.6, 810.0))),
            akhir("Geser bench · push back per zona · perdalam. Batalkan edit selalu tersedia.", "Reshape bench · zone pushback · deepen. Undo edit is always available."),
        ],
        "G" => vec![
            siap("G · Edit Manual", false),
            l("G · Edit Manual", ["Alat string", "String tools"],
              ["Edit Manual bekerja langsung pada string: pilih, offset, geser, sambung, putus, trim, potong overcut. Ctrl+Z membatalkan setiap langkah.",
               "Manual editing works directly on strings: select, offset, move, join, break, trim, cut overcut. Ctrl+Z undoes every step."], 7.0, Jalan(|a, _| { a.man_kait("pilih:5"); a.man.buka = true; })),
            l("G · Offset", ["String terpilih 5 m", "Selected string by 5 m"],
              ["Satu string digeser 5 m. Bench lain belum mengikuti: dipakai untuk penyesuaian lokal, mis. menghindari zona lemah.",
               "One string is offset by 5 m. Other benches do not follow yet: meant for local adjustments, e.g. avoiding a weak zone."], 7.0, Jalan(|a, _| a.man_kait("pilih:5;offset:5,0,0"))),
            l("G · Batalkan", ["Ctrl+Z", "Ctrl+Z"], ["Offset tadi hanya peragaan; string kembali ke bentuk semula.", "The offset was only a demonstration; the string returns to its original shape."], 5.0, Jalan(|a, _| a.et_urung(false))),
            l("G · Kuas Dinding", ["Dorong dinding dengan kuas", "Push the wall with a brush"],
              ["Sapuan kuas mendorong dinding 5 m dengan jari-jari 25 m; bench di sekitarnya menyesuaikan sehingga lereng tetap sah.",
               "A brush stroke pushes the wall 5 m within a 25 m radius; neighbouring benches adjust so the slope stays valid."], 9.0,
              Jalan(|a, _| { a.et = Default::default(); a.man_kait("kuas:5,25,0,500650,9100465,500700,9100500"); a.dm_kam(-1.6, 0.8, 700.0); })),
            akhir("Offset untuk satu string, Kuas Dinding untuk dinding, Perbarui untuk menyusun ulang permukaan.", "Offset for one string, the Wall Brush for a wall, Update to rebuild the surface."),
        ],
        "H" => vec![
            siap("H · Layout peta", false),
            l("H · Layout peta", ["Halaman siap cetak", "Print-ready page"],
              ["Judul, skala, grid koordinat, arah utara dan legenda terisi dari project. Skala dan kertas bisa diganti; ekspor PNG / PDF.",
               "Title, scale, coordinate grid, north arrow and legend come from the project. Scale and paper can be changed; export to PNG / PDF."], 11.0, Jalan(|a, _| a.buka_layout())),
            akhir("Peta selalu mengikuti desain yang sedang tampil.", "The map always follows the design currently shown."),
        ],
        "I" => vec![
            l("I · Pit dua lantai", ["Dua badan bijih", "Two orebodies"],
              ["Contoh desain terpisah: dua lantai di RL 260, digambar sebagai area pit utama dan tambahan. Dinding di antaranya menyatu sendiri di atas.",
               "A separate design example: two floors drawn as a main and an extra pit area. The wall between them merges by itself higher up."], 8.0,
              Jalan(|a, _| {
                  a.dm_siap(false, false);
                  let lk = |x: f64, y: f64, r: f64| (0..10).map(|i| f64::from(i) * std::f64::consts::TAU / 10.0).map(|w| serde_json::json!([x + r * w.cos(), y + r * 0.78 * w.sin()])).collect::<Vec<_>>();
                  a.dm_base(serde_json::json!({"kind":"poly","src":lk(500_740.0, 9_100_560.0, 45.0),"z":260.0,"mode":"bot","extra":[{"kind":"poly","src":lk(500_960.0, 9_100_620.0, 45.0),"z":260.0}]}));
                  a.buat_pit();
              })),
            l("I · Jalan penghubung", ["Lantai ke lantai", "Floor to floor"],
              ["Jalan penghubung dua lantai memotong punggungan di tengah. Alat berpindah antar-lantai tanpa keluar pit, dan salah satu ramp bisa menjadi cadangan.",
               "A connecting road cuts through the ridge between the floors. Equipment moves between floors without leaving the pit and one ramp becomes a backup."], 10.0,
              Jalan(|a, _| { a.lnk_kait("500784,9100572;500917,9100608|pas"); a.buat_pit(); a.dm_kam(-1.2, 0.9, 900.0); })),
            l("I · Hasil", ["Denah string", "String plan"], ["Topografi disembunyikan: dua lantai, jalan masing-masing, dan jalan penghubung.", "Topography hidden: two floors, their ramps and the connecting road."], 8.0,
              Jalan(|a, _| { a.dm_tutup(); a.dm_topo(false); a.dm_kam(-std::f32::consts::FRAC_PI_2, 1.55, 930.0); })),
            akhir("Bentuk awal → tambah area pit → jalan penghubung → Buat pit.", "Starting shape → add pit area → connecting road → Build pit."),
        ],
        "K" => vec![
            siap("K · Kasus 1", true),
            l("K · Blok tambang", ["Bench 10 × strip 20 × blok 20 m", "Bench 10 × strip 20 × block 20 m"],
              ["Area = tapak pit. Tiap blok membawa volume, ton ore, kadar dan waste dari block model.", "Area = pit footprint. Every block carries volume, ore tonnes, grade and waste from the block model."], 8.0, Jalan(|a, _| a.bt_perintah("10,20,20,90;lap=2"))),
            l("K · Turun per bench", ["Satu bench habis dulu", "One bench at a time"],
              ["Kasus 1: pit digali bench demi bench. Laporan Grade × Tonnage per bench menunjukkan kapan ore mulai terbuka dan berapa waste yang harus didahulukan.",
               "Case 1: the pit is mined bench by bench. The grade × tonnage report per bench shows when ore is exposed and how much waste comes first."], 10.0, Jalan(|a, _| a.bt_perintah("-;turun;gt=kelas"))),
            l("K · Jalur gali per fleet", ["Dua fleet, dua jalur", "Two fleets, two paths"],
              ["Kasus 2: tiap fleet punya jalur gali sendiri dengan jarak aman antar-alat. Kapasitas per jam menentukan sejauh mana jalur itu selesai.",
               "Case 2: each fleet follows its own dig path with safe spacing between units. Hourly capacity decides how far each path gets."], 10.0,
              Jalan(|a, _| { a.dm_tutup(); a.bt_perintah("-;jalur=500740,9100560/500960,9100600+500740,9100575/500960,9100615;lap=3"); })),
            l("K · Laporan per fleet", ["Ton @ g/t, waste, SR", "Tonnes @ g/t, waste, SR"], ["Laporan yang sama dirinci per fleet dan per periode; bisa diekspor CSV.", "The same report split per fleet and per period; exportable to CSV."], 9.0, Jalan(|a, _| a.bt_perintah("-;gt=fleet"))),
            akhir("Kasus 1: turun per bench → laporan per bench. Kasus 2: jalur gali per fleet → laporan per periode / fleet.", "Case 1: bench by bench → report per bench. Case 2: dig paths per fleet → report per period / fleet."),
        ],
        "M" => vec![
            siap("M · Pit Schedule", true),
            l("M · Langkah 1–2", ["Data & blok tambang", "Data & mining blocks"],
              ["Desain acuan dan block model sudah ada. Batas area diambil dari tapak pit, lalu blok bench 10 × strip 20 × 40 m dihitung lengkap dengan kadar.",
               "Design reference and block model are ready. The area comes from the pit footprint, then 10 × 20 × 40 m blocks are computed with grades."], 8.0, Jalan(|a, _| { a.bt_perintah("10,20,40,0;lap=2"); a.dm_kam(-0.9, 0.8, 900.0); })),
            l("M · Langkah 3 · Klik blok", ["Mulai dari mulut jalan", "Start at the ramp entrance"],
              ["Urutan klik = urutan gali. Blok pertama di bench teratas dekat ujung jalan (drop cut), lalu bench itu dilebarkan. Blok yang sama tidak bisa dipilih dua kali.",
               "Click order = dig order. The first block is on the top bench next to the ramp exit (drop cut), then that bench is widened. A block cannot be picked twice."], 9.0, Jalan(|a, _| { a.ps_buka = true; a.dm_klik(10); })),
            l("M · ▶ Jalankan", ["Periode dari kapasitas fleet", "Periods from fleet capacity"],
              ["Hanya blok yang diklik yang dijadwalkan; lama periode mengalir dari volume dan kapasitas alat. Setelah itu klik blok berikutnya, satu bench lebih rendah.",
               "Only the clicked blocks are scheduled; durations follow from volume and equipment capacity. Then click the next blocks, one bench lower."], 8.0, Jalan(|a, _| a.jalankan_jadwal(true))),
            l("M · Otomatis", ["Sisa pit dijadwalkan mesin", "The engine schedules the rest"],
              ["Mode Otomatis memakai aturan yang sama: dari atas, lewat jalan, dengan lantai kerja cukup sebelum bench di bawahnya dibuka.",
               "Automatic mode applies the same rules: top down, via the ramp, with enough working floor before the next bench opens."], 8.0, Jalan(|a, _| a.bt_perintah("-;auto;lap=4"))),
            l("M · Langkah 4", ["Putar per periode", "Play period by period"], ["Blok tergali menghilang periode demi periode; tabel hasil memuat ore, kadar, waste, SR dan pemakaian fleet.", "Mined blocks disappear period by period; the result table lists ore, grade, waste, SR and fleet use."], 12.0, Aksi::Putar),
            akhir("1 Data & area → 2 Blok tambang → 3 Urutan gali (Klik blok / Otomatis / Tarik jalur) → ▶ Jalankan → 4 Hasil & laporan.", "1 Data & area → 2 Mining blocks → 3 Dig order (Click blocks / Automatic / Draw path) → ▶ Run → 4 Results & report."),
        ],
        "N" => vec![
            siap("N · Tampilan", true),
            l("N · Warna topografi", ["Skema elevasi + hillshade", "Elevation scheme + hillshade"],
              ["Tampilan → Warna topografi: skema, arah dan tinggi matahari, garis kontur. Hillshade membantu melihat alur air dan punggungan sebelum menaruh jalan.",
               "Display → Topography colour: scheme, sun direction and height, contours. Hillshade helps spot drainage lines and ridges before placing roads."], 8.0, Jalan(|a, _| { a.dm_warna(ps_core::topowarna::Skema::Spektrum, true); a.dm_kam(-0.9, 0.7, 1200.0); })),
            l("N · Block model 3D", ["Blok di dalam pit", "Blocks inside the pit"],
              ["Hanya blok yang pusatnya di antara topografi dan pit yang tampil: aturan yang sama dengan laporan cadangan, jadi yang terlihat = yang dihitung.",
               "Only blocks whose centre lies between topography and pit are shown: the same rule as the reserve report, so what you see is what is counted."], 9.0, Jalan(|a, _| { a.dm_warna(ps_core::topowarna::Skema::Alami, true); a.dm_topo(false); a.b3_buka(); a.dm_kam(-0.9, 0.6, 750.0); })),
            l("N · Gradasi & filter RL", ["Sayat mendatar di RL 290", "Horizontal slice at RL 290"],
              ["Warna gradasi kadar au dan filter sampai RL 290: terlihat apakah bijih berkadar tinggi menerus ke bawah lantai.",
               "Au grade gradient and a filter up to RL 290: shows whether high grade continues towards the floor."], 9.0, Jalan(|a, _| a.b3_gradasi("au", Some(290.0)))),
            l("N · Putus & sambung", ["Edit string instan", "Instant string edits"], ["Edit titik: B memutus string di titik terpilih, J menyambung dua ujung, I menyisipkan titik. Semua bisa dibatalkan.", "Vertex edit: B breaks a string at the selected vertex, J joins two ends, I inserts a vertex. All can be undone."], 8.0,
              Jalan(|a, _| { a.b3.on = false; a.dm_tutup(); a.et_mulai(); a.et.sel = Some((5, 3)); a.et_putus(); })),
            akhir("Warna & hillshade topografi, Block model 3D, Putus & Sambung.", "Topography colour & hillshade, 3D block model, Break & Join."),
        ],
        "O" => vec![
            siap("O · Antarmuka", true),
            l("O · Kerangka", ["Menu · Project tree · Properti", "Menu · Project tree · Properties"],
              ["Menu di atas, data dan desain di Project tree kiri, pengaturan objek terpilih di Properti kanan. Pilih objek di kiri, isiannya muncul di kanan.",
               "Menu on top, data and designs in the Project tree on the left, settings of the selected object in Properties on the right."], 8.0, Jalan(|a, _| a.pilih = Pilih::PitFinal)),
            l("O · Tab Data", ["Ringkasan angka", "Figures at a glance"], ["Tab Data di Properti merangkum topografi, block model dan desain tanpa membuka jendela laporan.", "The Data tab in Properties summarises topography, block model and design without opening a report window."], 7.0, Jalan(|a, _| a.ktab = 1)),
            l("O · Tab kerja", ["Split: 3D + penampang", "Split: 3D + section"], ["Tab di atas area kerja: Split, Level plan, Section, 3D, Log. Split menampilkan 3D dan penampang berdampingan.", "Tabs above the work area: Split, Level plan, Section, 3D, Log. Split shows 3D and the section side by side."], 9.0, Jalan(|a, _| { a.ktab = 0; a.buka_sayatan(); a.say.buka = false; a.vtab = 3; })),
            l("O · Pintasan", ["F1", "F1"], ["F1 menampilkan semua pintasan keyboard dan tetikus.", "F1 lists every keyboard and mouse shortcut."], 7.0, Jalan(|a, _| { a.dm_tutup(); a.kk.pintasan = true; })),
            akhir("Tema gelap / terang, palet warna dan bahasa (ID / EN / ES / SU) ada di menu Tampilan dan Bantuan.", "Dark / light theme, colour palettes and language (ID / EN / ES / SU) are in the Display and Help menus."),
        ],
        "P" => vec![
            siap("P · Laporan block model", true),
            l("P · Seluruh desain", ["Ton, kadar, waste, SR per bench", "Tonnes, grade, waste, SR per bench"],
              ["Blok dihitung bila pusatnya di antara topografi dan pit. Tabel dan grafik per bench × kelas kadar.", "A block counts when its centre is between topography and pit. Table and chart per bench × grade class."], 9.0, Jalan(|a, _| a.dm_lap())),
            l("P · Batas poligon", ["Di dalam", "Inside"], ["Poligon membatasi laporan ke satu area kerja, seperti constraint di perangkat lunak tambang lain.", "A polygon limits the report to one working area, like a constraint in other mining packages."], 8.0,
              Jalan(|a, _| { a.lap_bm.bebas = vec![("Area latihan".into(), vec![[500_640.0, 9_100_425.0], [500_830.0, 9_100_425.0], [500_830.0, 9_100_700.0], [500_640.0, 9_100_700.0]])]; a.dm_lap(); })),
            l("P · Batas poligon", ["Di luar", "Outside"], ["\"Di luar\" menghitung sisanya. Dalam + luar = seluruh desain; pemeriksaan cepat bahwa tidak ada blok yang hilang.", "\"Outside\" counts the remainder. Inside + outside = the whole design; a quick check that no block is lost."], 8.0, Jalan(|a, _| { a.lap_bm.luar = true; a.dm_lap(); })),
            l("P · Kategori ore", ["Oxide / Sulfide", "Oxide / Sulphide"], ["Kategori dari atribut sxs: setiap bench mendapat baris ↳ Oxide dan ↳ Sulfide yang jumlahnya sama dengan baris induknya. Penting karena rute pengolahannya berbeda.", "Categories from attribute sxs: each bench gets ↳ Oxide and ↳ Sulphide rows that add up to the parent row. It matters because the processing routes differ."], 9.0,
              Jalan(|a, _| { a.lap_bm.bebas.clear(); a.lap_bm.luar = false; a.bt_perintah("-;rinci=sxs:0.6:sxs"); a.ps_buka = false; a.dm_lap(); })),
            akhir("Seluruh desain → batas poligon dalam / luar → kategori ore → ekspor CSV.", "Whole design → polygon inside / outside → ore categories → CSV export."),
        ],
        "Q" => vec![
            siap("Q · Rainbow Contour", false),
            l("Q · Selisih dua permukaan", ["Topografi − pit final", "Topography − final pit"],
              ["Peta warna selisih tinggi per rentang, lengkap dengan luas dan volume tiap kelas. Dipakai untuk kemajuan galian (topo bulan lalu vs sekarang) dan kepatuhan desain.",
               "Colour map of the height difference per range, with area and volume for each class. Used for mining progress (last month vs now) and design compliance."], 10.0, Jalan(|a, _| { a.buka_rainbow(); a.rb_hitung(); })),
            l("Q · Kelas sendiri", ["Batas kelas ditentukan", "Custom class limits"], ["Batas kelas sendiri, mis. −1; 1; 10; 25; 50 m: rentang ±1 m menunjukkan area yang sudah sesuai desain.", "Your own class limits, e.g. −1; 1; 10; 25; 50 m: the ±1 m range shows the area already on design."], 9.0,
              Jalan(|a, _| { a.rb.o.kelas_sendiri = true; a.rb.o.batas = "-1; 1; 10; 25; 50".into(); a.rb_hitung(); })),
            akhir("Selisih dua permukaan apa pun menjadi peta warna per rentang, lengkap dengan luas dan volume.", "The difference of any two surfaces becomes a colour map per range, with area and volume."),
        ],
        "R" => vec![
            siap("R · Warna garis", false),
            l("R · Warna string", ["Crest & toe diganti", "Crest & toe recoloured"], ["Klik kotak warna lapisan untuk mengganti warnanya: menyamakan dengan standar gambar perusahaan. Pilihan ikut tersimpan di project.", "Click a layer's colour box to change it, e.g. to match your drawing standard. The choice is saved with the project."], 8.0,
              Jalan(|a, _| { a.dm_topo(false); a.wr.demo_garis(&[("str:crest", 0xe8590c), ("str:toe", 0x0ca678)]); a.kotor = true; })),
            l("R · Warna topografi", ["Abu-abu untuk latar", "Grey as background"], ["Topografi abu-abu membuat garis desain lebih menonjol di laporan.", "Grey topography makes the design lines stand out in reports."], 7.0, Jalan(|a, _| { a.dm_topo(true); a.dm_warna(ps_core::topowarna::Skema::Abu, true); })),
            akhir("Warna string dan topografi diatur dari kotak warna lapisannya; warna data jadwal dan kadar tidak berubah.", "String and topography colours are set from their layer colour box; schedule and grade colours do not change."),
        ],
        "S" => vec![
            siap("S · Ortofoto", false),
            l("S · Ortofoto", ["Foto udara menempel di topografi", "Aerial photo draped on topography"], ["JPG / PNG dengan world file atau GeoTIFF ditempel di permukaan. Foto latihan ini buatan. Berguna untuk memeriksa jalan eksisting, sungai dan batas bukaan lahan.", "JPG / PNG with a world file or GeoTIFF is draped on the surface. This practice photo is synthetic. Useful to check existing roads, rivers and clearing limits."], 10.0,
              Jalan(|a, _| { a.dm_orto(); a.dm_kam(-1.2, 0.8, 900.0); })),
            l("S · Dengan pit", ["Tampak atas", "Plan view"], ["Pit di atas foto: mudah melihat bangunan atau jalan yang terkena bukaan.", "The pit over the photo: easy to see which structures or roads are affected."], 8.0, Jalan(|a, _| { a.or.buka = false; a.dm_kam(-std::f32::consts::FRAC_PI_2, 1.55, 800.0); })),
            akhir("Ortofoto menjadi lapisan sendiri, ikut di Layout peta dan tersimpan di project.", "The orthophoto is its own layer, appears in the map layout and is saved with the project."),
        ],
        "T" => vec![
            siap("T · Catchment area", false),
            l("T · Setelah digali", ["Air yang masuk ke pit", "Water reaching the pit"], ["Permukaan = topografi + pit final. Tiap warna satu daerah tangkapan; luas × hujan × koefisien = limpasan untuk ukuran sump dan pompa.", "Surface = topography + final pit. Each colour is one catchment; area × rainfall × coefficient gives the runoff for sump and pump sizing."], 11.0,
              Jalan(|a, _| { a.buka_catchment(); a.ct.src = 1; a.ct_hitung(); a.dm_kam(-1.2, 0.9, 1100.0); })),
            l("T · Poligon", ["Batas bisa diedit", "Editable boundaries"], ["Batas catchment dijadikan poligon dan titiknya bisa digeser, mis. untuk saluran pengelak yang belum ada di topografi. Luas dan limpasan ikut dihitung ulang.", "Catchment boundaries become polygons with movable vertices, e.g. for a diversion drain that is not in the topography yet. Area and runoff are recomputed."], 9.0, Jalan(|a, _| { a.ct_poligon(); a.ct_edit(true); })),
            akhir("Catchment → limpasan → ukuran sump / pompa / saluran pengelak.", "Catchment → runoff → sump, pump and diversion drain sizing."),
        ],
        "U" => vec![
            siap("U · Jadwal otomatis", true),
            l("U · Blok & aturan", ["Bench demi bench", "Bench by bench"], ["Blok dihitung dari tapak pit. Aturan: preseden dari atas, akses lewat jalan, lantai kerja minimal 3 blok.", "Blocks come from the pit footprint. Rules: top-down precedence, access via the ramp, at least 3 blocks of working floor."], 8.0, Jalan(|a, _| a.bt_perintah("10,20,40,0;auto;lap=3"))),
            l("U · Kuncian SR", ["SR maksimum wajib", "Mandatory maximum SR"], ["Satu sasaran dikunci (SR, kadar, atau oksida-sulfida) dan harus dipenuhi di persentase periode tertentu. Bila urutan fisik tidak memungkinkan, jadwal berhenti dan menyebutkan sebabnya.", "One target is locked (SR, grade, or oxide-sulphide) and must be met in a given share of periods. If the physical sequence cannot do it, the schedule stops and says why."], 10.0,
              Jalan(|a, _| {
                  if let Some(j) = a.jadwal.as_mut() {
                      for (k, v) in [("lock", serde_json::json!("sr")), ("srmax", serde_json::json!(12)), ("srpct", serde_json::json!(80))] {
                          j.cfg.tg.insert(k.into(), v);
                      }
                  }
                  a.jalankan_jadwal(true);
                  a.ps_buka = true;
              })),
            l("U · Hasil", ["Setengah jadwal", "Halfway through"], ["Tampilan sampai pertengahan jadwal: bench atas sudah habis atau melebar sebelum bench bawah dibuka.", "The view halfway through: upper benches are finished or widened before lower ones open."], 8.0, Jalan(|a, _| { let n = a.proyek.periode.len() as u32 / 2; a.dm_periode(n); })),
            akhir("Kuncian wajib dipenuhi; sasaran lain hanya diarahkan. Lewat jatah meleset → jadwal berhenti dan memberi tahu.", "The locked target must be met; the others are only steered. Beyond the allowed misses the schedule stops and tells you."),
        ],
        "V" => vec![
            siap("V · Cadangan otomatis", false),
            l("V · Cadangan", ["Tiap 3 menit, 3 terakhir", "Every 3 minutes, last 3"], ["Project dicadangkan otomatis ke folder di samping aplikasi, juga sebelum project lain dibuka. Semua di komputer ini, tanpa internet.", "The project is backed up automatically to a folder next to the application, and before another project is opened. Everything stays on this computer, no internet."], 9.0, Jalan(|a, _| a.cad.buka = true)),
            l("V · Project rusak", ["Ditolak, data tetap aman", "Rejected, your data is safe"], ["Berkas project yang terpotong ditolak dengan sebabnya dan project yang terbuka tidak berubah. Contoh pesannya ada di bilah status.", "A truncated project file is rejected with the reason and the open project is left untouched. See the status bar for a sample message."], 8.0,
              Jalan(|a, _| { a.dm_tutup(); if let Err(e) = ps_core::proyek_pit::parse("{\"app\":\"PitStudio\",\"topo\":[") { a.pesan = e; } })),
            l("V · Log", ["Riwayat pesan & galat", "Message & error history"], ["Tab Log menyimpan pesan dan galat sesi ini untuk dikirim saat melapor.", "The Log tab keeps this session's messages and errors to send along with a report."], 7.0, Jalan(|a, _| a.vtab = 4)),
            akhir("File → Pulihkan cadangan untuk kembali ke salinan mana pun.", "File → Restore backup returns to any saved copy."),
        ],
        "W" => vec![
            siap("W · Pit shell", true),
            l("W · Optimasi", ["Lantai mana yang paling bernilai?", "Which floor is worth most?"], ["Harga, recovery, biaya dan sudut lereng menilai setiap blok; mesin max-closure mencari pendalaman / pushback bernilai tertinggi dari pit sekarang.", "Price, recovery, costs and slope angle value every block; the max-closure engine finds the most valuable deepening / pushback of the current pit."], 10.0, Jalan(|a, _| { a.buka_pitshell(); (a.psh.p.b, a.psh.p.d) = (10.0, 30.0); a.mulai_pitshell(); a.dm_topo(false); })),
            l("W · Pilih shell", ["Permukaan berwarna nilai", "Surface coloured by value"], ["Shell terbaik terpilih sendiri. Warna permukaan = nilai kolom (USD/m²): biru membayar pengupasannya, merah tidak.", "The best shell is selected. Surface colour = column value (USD/m²): blue pays for its stripping, red does not."], 9.0, Jalan(|a, _| { a.psh.buka = false; a.dm_kam(-0.9, 0.6, 810.0); })),
            l("W · Jadikan desain", ["Shell bukan desain", "A shell is not a design"], ["Shell belum punya bench, berm dan jalan. Lantainya dijadikan bentuk awal lalu Buat pit membentuk pit yang bisa ditambang; nilainya biasanya turun sedikit dari shell.", "A shell has no benches, berms or ramp. Its floor becomes the starting shape and Build pit turns it into a mineable design, usually at a slightly lower value."], 10.0, Jalan(|a, _| { a.dm_topo(true); a.psh.cara_push = false; a.jadikan_desain_shell(); })),
            l("W · Bandingkan", ["Desain vs shell", "Design vs shell"], ["Jendela Pit shell menampilkan nilai desain di samping shell: selisihnya adalah biaya jalan, berm dan lebar kerja.", "The Pit shell window shows the design value next to the shell: the gap is the cost of ramp, berms and working width."], 9.0, Jalan(|a, _| { a.psh.sembunyi = true; a.psh.buka = true; })),
            akhir("Block model → pit shell → desain dari lantai shell → bandingkan nilainya.", "Block model → pit shell → design from the shell floor → compare the value."),
        ],
        _ => Vec::new(),
    }
}
