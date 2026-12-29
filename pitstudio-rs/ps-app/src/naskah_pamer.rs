//! Naskah empat video pamer (Inggris), semuanya pada satu tambang latihan fiktif:
//!   pamer1 = pit final + edit pit · pamer2 = Pit Schedule dari pit itu · pamer3 = penampang + rainbow contour ·
//!   pamer4 = pit lama dari string saja (perdalam, push back, sump) lalu garis urat → pit dan ramp dalam / luar.
//! Garis digambar titik demi titik dan angka diketik lewat masukan asli; angka di kartu dibaca dari hasil hitungan saat itu.

use super::*;
use crate::naskah::{Op, Sasaran};
use crate::naskah_jadwal::{isi, k, klik, periode, seret};
use egui::{Key, PointerButton, Pos2};

/// sumbu urat di RL 240 (E, N): garis lantai pit
const URAT: [[f64; 2]; 5] = [[500_650.50, 9_100_465.32], [500_739.45, 9_100_533.24], [500_853.31, 9_100_574.17], [500_929.01, 9_100_634.25], [501_002.58, 9_100_662.70]];
const LANTAI: f64 = 240.0;
/// pit lama pamer4 (fiktif): lantai RL 270, bench 5 m, muka 60°, berm 5 m tiap 2 bench, jalan 12 m switchback
const PIT_LAMA: &[u8] = include_bytes!("../../data/pamer/pit_lama.str.gz");
const BERKAS_LAMA: &str = "OLD_PIT.str";
const TENGAH: [f64; 3] = [500_830.0, 9_100_575.0, 290.0];

/// teks kartu: Inggris bila antarmuka English, selain itu Indonesia (sama dengan demo terpandu)
fn d(en: &'static str, id: &'static str) -> &'static str {
    if i18n::bahasa() == 1 { en } else { id }
}
/// seperti `d` untuk teks berangka (cetakan `format!`)
macro_rules! dw {
    ($en:literal, $id:literal $(, $a:expr)* $(,)?) => {
        if i18n::bahasa() == 1 { format!($en $(, $a)*) } else { format!($id $(, $a)*) }
    };
}

/// Bantuan → Demo langsung: (naskah, [Indonesia, English])
pub const PAMER: [(&str, [&str; 2]); 4] = [
    ("pamer1", ["Pit final & Edit pit", "Final pit & Pit edit"]),
    ("pamer2", ["Pit Schedule", "Pit Schedule"]),
    ("pamer3", ["Penampang & Rainbow Contour", "Cross-section & Rainbow contour"]),
    ("pamer4", ["Edit pit lama & pilihan ramp", "Old pit edit & ramp options"]),
];

fn di(f: impl Fn(&App) -> Option<Pos2> + 'static) -> Sasaran {
    Sasaran::Hitung(Box::new(f))
}
fn klik_di(f: impl Fn(&App) -> Option<Pos2> + 'static) -> Op {
    Op::Klik(di(f))
}
fn isi_ke(label: &str, n: usize, v: &str) -> Vec<Op> {
    vec![Op::Klik(Sasaran::IsianKe(label.into(), n, 0.0)), Op::Ketik(v.into()), Op::Tombol(Key::Enter)]
}
/// kamera ke titik dunia
fn kw(p: [f64; 3], yaw: f32, pitch: f32, jarak: f32, ms: f64) -> Op {
    Op::Kamera(
        Box::new(move |a| {
            let o = a.proyek.pusat();
            // area 3D yang sempit (Split / panel jadwal) dipandang dari lebih jauh
            let s = a.rect_3d.width() / a.rect_3d.height().max(1.0);
            Kamera { yaw, pitch, jarak: jarak * (1.25 / s).max(1.0), target: Vec3::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32) }
        }),
        ms,
    )
}
fn jalan(f: impl FnOnce(&mut App) + 'static) -> Op {
    Op::Jalan(Box::new(f))
}
fn rakit(f: impl FnOnce(&mut App) -> Vec<Op> + 'static) -> Op {
    Op::Rakit(Box::new(f))
}
fn tunggu_pit() -> Op {
    Op::Tunggu(Box::new(|a| a.pf.hasil.is_some() && a.pf.jalan.is_none()), 900_000.0)
}
/// roda di panel kanan (px; negatif = ke bawah)
fn gulir(n: i32) -> Vec<Op> {
    vec![
        Op::Ke(di(|a| Some(Pos2::new(a.rect_3d.right() + 150.0, a.rect_3d.center().y)))),
        Op::Roda(if n < 0 { -60.0 } else { 60.0 }, n.unsigned_abs()),
    ]
}
/// persegi miring searah urat (0,5 rad) di sekitar titik
fn persegi(x: f64, y: f64, a: f64, b: f64) -> [[f64; 2]; 4] {
    let (s, c) = 0.5f64.sin_cos();
    [[-a, -b], [a, -b], [a, b], [-a, b]].map(|[u, v]| [x + u * c - v * s, y + u * s + v * c])
}

/// ringkasan "Cek jalan: … tersambung" tanpa catatan ⚠ = jalan baik, bukan peringatan
fn jalan_baik(w: &str) -> bool {
    w.starts_with("Cek jalan:") && w.contains("tersambung") && !w.contains('⚠')
}

impl App {
    /// RL permukaan yang tampak di (E, N): pit bila di bawah topografi
    fn z_muka(&self, e: f64, n: f64) -> f64 {
        let zt = self.lap_bm.topo.as_ref().map_or(TENGAH[2], |s| s.raster.z(e, n));
        let zp = self.pf.hasil.as_ref().map_or(f64::NAN, |h| ps_core::tin_pit::grid_z(&h.surf.g, e, n));
        if zp < zt { zp } else { zt }
    }
    fn layar_muka(&self, e: f64, n: f64) -> Option<Pos2> {
        self.layar3(e, n, self.z_muka(e, n))
    }
    /// (jarak, RL) pada penampang → layar; sama dengan skala *pas* di `say_gambar`
    fn layar_sayat(&self, d: f64, z: f64) -> Option<Pos2> {
        let (r, q) = (self.say.hasil.as_ref()?, self.say.rect_png?);
        let (a, b) = r.out.iter().flat_map(|q| &q.z).filter(|z| z.is_finite()).fold((f64::MAX, f64::MIN), |(a, b), &z| (a.min(z), b.max(z)));
        let pad = (b - a) * 0.08 + 1.0;
        let (z0, z1) = (a - pad, b + pad);
        let (pw, ph) = (q.width() - 74.0, q.height() - 36.0);
        Some(Pos2::new(q.left() + 58.0 + (d / r.geo.l) as f32 * pw, q.top() + 10.0 + ((z1 - z) / (z1 - z0)) as f32 * ph))
    }
    /// dinding sisi A pada penampang: (jarak, RL) kaki lantai dan bibir pit
    fn lereng_a(&self) -> Option<[[f64; 2]; 2]> {
        let r = self.say.hasil.as_ref()?;
        let (tp, ds) = (r.out.iter().find(|q| q.topo)?, r.out.iter().find(|q| !q.topo)?);
        let zmin = ds.z.iter().copied().filter(|z| z.is_finite()).fold(f64::MAX, f64::min);
        let i = (0..r.d.len()).find(|&i| ds.z[i] < tp.z[i] - 0.3)?;
        let j = (i..r.d.len()).find(|&j| ds.z[j] < zmin + 0.6)?;
        Some([[r.d[j], ds.z[j]], [r.d[i], ds.z[i]]])
    }
    /// blok ore terdalam pada penampang (≥ 0,4 g/t): (jarak, RL bawah)
    fn ore_dalam(&self) -> Option<[f64; 2]> {
        let q = self.say.blok.iter().filter(|q| q.g >= 0.4).min_by(|a, b| a.z0.total_cmp(&b.z0))?;
        Some([(q.d0 + q.d1) / 2.0, q.z0])
    }
    /// bibir pit: (titik terendah, titik tertinggi)
    fn bibir(&self) -> Option<([f64; 3], [f64; 3])> {
        let h = self.pf.hasil.as_ref()?;
        let p = || h.day.iter().flat_map(|s| s.pts.iter().copied());
        Some((p().min_by(|a, b| a[2].total_cmp(&b[2]))?, p().max_by(|a, b| a[2].total_cmp(&b[2]))?))
    }
    /// ujung atas jalan pit = pintu masuk
    fn mulut_jalan(&self) -> Option<[f64; 3]> {
        self.pf.hasil.as_ref()?.hasil.s.iter().filter(|s| s.t == "road").flat_map(|s| s.pts.iter().copied()).max_by(|a, b| a[2].total_cmp(&b[2]))
    }
    /// catatan mesin yang bukan sekadar informasi
    fn peringatan(&self) -> usize {
        self.pf.hasil.as_ref().map_or(9, |h| h.hasil.warn.iter().filter(|w| !w.trim_start_matches(['⚠', ' ']).starts_with('ℹ') && !jalan_baik(w)).count() + h.hasil.info.iter().filter(|w| w.starts_with('⚠')).count())
    }

    /// mesin membuang sudut lantai yang lebih sempit dari lantai minimum (aturan yang diketik, bukan kesalahan desain)
    fn sudut_sempit(&self) -> bool {
        self.pf.hasil.as_ref().is_some_and(|h| h.hasil.warn.iter().any(|w| w.contains("sebagian lantai lebih sempit")))
    }

    /// Bantuan → Demo langsung: naskah video yang sama diputar di jendela pengguna; project pengguna kembali sesudahnya
    pub(super) fn mulai_pamer(&mut self, v: &str, ctx: &egui::Context) {
        self.tutup_demo();
        self.demo = Default::default();
        self.demo.simpan = Some(Box::new(self.demo_simpan()));
        // titik awal sama dengan aplikasi yang baru dibuka
        self.tampil = Tampilan { warna: ModeWarna::Bench, sampai_periode: 0, bench_min: 0, bench_maks: 0 };
        self.lx = lapis_ui::LapisUi { p: lapis_ui::Pref { fz: self.lx.p.fz, tenang: self.lx.p.tenang, ..Default::default() }, solo: false };
        (self.langkah, self.lini, self.ktab, self.ps_buka, self.ada_hasil) = (3, true, 0, false, false);
        (self.lapis_warna, self.lapis_garis, self.lapis_string) = (true, true, true);
        let ingat = ctx.data_mut(std::mem::take);
        ctx.memory_mut(|m| m.reset_areas());
        self.siapkan_naskah_pamer(v);
        if let Some(n) = &mut self.naskah {
            (n.langsung, n.laju, n.ingat) = (true, 2.0, Some(ingat));
        }
    }

    pub(super) fn siapkan_naskah_pamer(&mut self, v: &str) {
        let (ops, buat) = match v {
            "pamer1" => (video1(), false),
            "pamer2" => (video2(), true),
            "pamer3" => (video3(), true),
            "pamer4" => (video4(), false),
            // adegan pembuka di desktop Windows (alat/rekam_desktop.ps1): keadaan yang sama dengan bingkai pertama video 4
            "pamer4_awal" => (vec![kw(TENGAH, -2.2, 0.6, 1200.0, 50.0), Op::TungguKamera], false),
            "uji_celah" => (uji_celah(), true),
            _ => return,
        };
        self.dm_siap(true, false);
        if let Some(p) = self.pit.as_mut() {
            p["ovr"] = json!([]);
            // kriteria demo 1–3 (muka 65°, berm 4 m tiap 3 bench) memang lebih curam dari 55° bawaan
            p["prm"]["pO"] = json!("65");
            if !buat {
                p["base"] = serde_json::Value::Null;
                for (k, v) in [("pH", "10"), ("pA", "60"), ("pB", "6"), ("pN", "1"), ("rW", "20"), ("rG", "8"), ("vw", "10"), ("srl", "")] {
                    p["prm"][k] = json!(v);
                }
            }
        }
        // titik jatuh tepat di tempat yang diklik; hanya ore yang tampil di block model 3D
        (self.dga.st, self.dga.sx) = (false, false);
        self.man.snap = manual_ui::Snap::Mati;
        self.nama_file = d("Demo mine (fictitious)", "Tambang demo (fiktif)").into();
        (self.legenda, self.vtab, self.lapis_label) = (false, 0, false);
        self.kam = Kamera { yaw: -2.2, pitch: 0.5, jarak: 1500.0, target: Vec3::ZERO };
        self.bt.a.kal.start = "2027-01-04".into();
        if v.starts_with("pamer4") {
            // pit lama = berkas .str biasa: hanya garis, tanpa jenis string dan tanpa parameter; garisnya disembunyikan supaya pembukaan bersih
            let l = ps_core::berkas::baca_garis(&demo_bab::buka_gz(PIT_LAMA), BERKAS_LAMA).expect("pit lama").0;
            self.lapisan.push(impor::Lapisan::dari_string(impor::Jenis::Desain, &ps_core::proyek_pit::SetString { nama: BERKAS_LAMA.into(), tampil: false, l }, None));
            if let Some(p) = self.pit.as_mut() {
                for (k, v) in [("rW", "12"), ("rG", "10"), ("vw", "20"), ("pO", "55")] {
                    p["prm"][k] = json!(v);
                }
            }
        }
        if v == "pamer1" {
            // hillshade TIN topografi ditonjolkan, kontur 5 m tipis; warna pengguna kembali saat demo ditutup (`Simpanan.wr`)
            self.wr.topo = ps_core::topowarna::TopoWarna { k: 1.0, alt: 40.0, kc: 0x7f8763, ..Default::default() };
        }
        if v.starts_with("pamer4") {
            // permintaan pemilik 29 Des 2026: hillshade harus jelas; bukitnya landai, jadi matahari rendah dan satu warna tanah terang
            self.wr.topo = ps_core::topowarna::TopoWarna { sk: ps_core::topowarna::Skema::Satu, satu: 0xfff4dc, k: 1.0, alt: 27.0, kc: 0x6e6450, ..Default::default() };
        }
        if buat {
            self.buat_pit();
        }
        let mut awal = vec![
            Op::Tunggu(Box::new(move |a| !a.demo_sibuk() && a.lapisan.iter().any(|l| l.bm.is_some()) && (!buat || a.pf.hasil.is_some())), 900_000.0),
            jalan(|a| {
                a.lapisan.iter_mut().filter(|l| l.jenis == impor::Jenis::Bm).for_each(|l| l.tampil = false);
                a.b3_hanya_ore("au");
                a.b3.on = false;
                a.ra.buka = false;
                a.kotor = true;
            }),
        ];
        awal.extend(ops);
        let mut n = naskah::Naskah::baru(awal);
        n.kartu_min = if v == "pamer4" { 4_200.0 } else { 6_500.0 };
        n.lepas = v == "pamer4_awal";
        self.naskah = Some(n);
    }
}

// ==================================================================== 1 · pit final + edit

fn video1() -> Vec<Op> {
    let b = d("PIT STUDIO · FINAL PIT", "PIT STUDIO · PIT FINAL");
    let mut v = vec![
        kw(TENGAH, -2.2, 0.55, 1250.0, 50.0),
        Op::Diam(100.0),
        Op::Judul(d("Final Pit Design & Pit Edit", "Desain Pit Final & Edit Pit").into(), d("From block model to a pit that trucks can reach", "Dari block model sampai pit yang bisa dilalui truk").into(), 6000.0),
        k(b, d("Start from the ground", "Mulai dari permukaan tanah"), d("The topography TIN is hillshaded, so every slope reads at a glance. All data in this demo is fictitious.", "TIN topografi diberi hillshade, jadi setiap lereng langsung terbaca. Semua data di demo ini fiktif.")),
        kw(TENGAH, -1.5, 0.75, 1150.0, 9000.0),
        Op::TungguKamera,
        // ------------------------------------------------------------ ore
        k(d("1 · READ THE ORE", "1 · BACA BADAN BIJIH"), d("Look at the orebody first", "Lihat badan bijih dulu"), d("Hide the ground: a steep, narrow vein striking north-east. The pit floor has to sit on this ore, so its shape decides where the pit goes.", "Topografi disembunyikan: urat sempit dan curam berarah timur laut. Lantai pit harus duduk di ore ini, jadi bentuknya menentukan letak pit.")),
        Op::Klik(Sasaran::Di("Block model 3D".into(), 0.0, 0.14)),
        Op::Diam(500.0),
        klik("semua di bawah topografi"),
        Op::Diam(500.0),
        Op::Klik(Sasaran::Lapis("Topografi".into())),
        Op::Diam(500.0),
        klik_di(|a| Some(a.rect_3d.min + Vec2::new(344.5, 55.5))),
        Op::Periksa("ore tampil, topografi tersembunyi", |a| a.b3.on && !a.b3.buka && !a.b3.inst.is_empty() && a.lapisan.iter().all(|l| l.jenis != impor::Jenis::Topo || !l.tampil)),
        kw([TENGAH[0], TENGAH[1], 270.0], -1.25, 0.35, 900.0, 5000.0),
        Op::TungguKamera,
        seret(&[[0.66, 0.62], [0.5, 0.58], [0.38, 0.62]], 260.0),
        Op::Diam(900.0),
        // ------------------------------------------------------------ parameter
        k(d("2 · DESIGN CRITERIA", "2 · KRITERIA DESAIN"), d("Floor at RL 240", "Lantai di RL 240"), d("Type the bottom RL, then the bench: 5 m high, 65° face, a 4 m berm every 3 benches.", "Ketik RL dasar, lalu bench: tinggi 5 m, lereng 65°, berm 4 m tiap 3 bench.")),
        kw([TENGAH[0], TENGAH[1], 240.0], -std::f32::consts::FRAC_PI_2, 1.5, 820.0, 4200.0),
        klik("Pit final"),
        Op::Diam(400.0),
        Op::Klik(Sasaran::IsianKe("RL dasar".into(), 0, 16.0)),
        Op::Diam(200.0),
    ];
    for (l, x) in [("RL dasar", "240"), ("Tinggi bench", "5"), ("Sudut lereng bench", "65"), ("Lebar berm", "4"), ("Berm setiap", "3")] {
        v.extend(isi(l, x));
    }
    v.push(k(d("2 · DESIGN CRITERIA", "2 · KRITERIA DESAIN"), d("Haul road before the walls", "Jalan angkut sebelum dinding"), d("Road 12 m wide at 10 % grade, floor 20 m wide so an excavator and trucks can work. The road is part of the design from the first bench.", "Jalan 12 m dengan kemiringan 10 %, lantai 20 m supaya excavator dan truk bisa bekerja. Jalan ikut didesain sejak bench pertama.")));
    for (l, x) in [("Lebar jalan", "12"), ("Kemiringan jalan", "10"), ("Lebar dasar urat", "20")] {
        v.extend(isi(l, x));
    }
    v.extend([
        // ------------------------------------------------------------ garis lantai
        k(d("3 · DRAW THE FLOOR", "3 · GAMBAR LANTAI"), d("Along the ore, on RL 240", "Mengikuti ore, di RL 240"), d("The view is sliced at RL 240, so only ore at and below the floor shows. Click along the strike; Enter finishes the line.", "Tampilan disayat di RL 240, jadi hanya ore di lantai ke bawah yang terlihat. Klik sepanjang jurus; Enter menutup garis.")),
        klik("Gambar garis urat"),
        Op::Diam(300.0),
        klik_di(|a| Some(a.rect_3d.min + Vec2::new(25.0, 67.0))),
        Op::Periksa("tampilan disayat di RL dasar", |a| a.dga.sayat),
        Op::TungguKamera,
        Op::Diam(900.0),
    ]);
    for q in URAT {
        v.push(klik_di(move |a| a.layar3(q[0], q[1], LANTAI)));
        v.push(Op::Diam(220.0));
    }
    v.extend([
        Op::Diam(400.0),
        Op::Tombol(Key::Enter),
        Op::Periksa("garis lantai 5 titik di RL 240", |a| a.pit.as_ref().is_some_and(|p| p["base"]["src"].as_array().is_some_and(|s| s.len() == 5) && p["base"]["z"] == json!(240.0))),
        Op::Diam(900.0),
        // ------------------------------------------------------------ bangun
        k(d("4 · BUILD THE PIT", "4 · BANGUN PIT"), d("From the floor up", "Dari lantai ke atas"), d("Pit Studio projects every bench upward from the floor and fits the haul road as it climbs, with a switchback where a straight ramp no longer fits.", "Pit Studio memproyeksikan tiap bench dari lantai ke atas sambil memasang jalan angkut, dengan switchback bila ramp lurus tidak muat lagi.")),
        Op::Klik(Sasaran::Lapis("Block model 3D".into())),
        Op::Klik(Sasaran::Lapis("Topografi".into())),
        Op::Periksa("topografi tampil lagi", |a| a.lapisan.iter().any(|l| l.jenis == impor::Jenis::Topo && l.tampil)),
        kw(TENGAH, 1.9, 0.75, 1000.0, 3500.0),
        jalan(|a| a.pf.sampai = Some(1e9)),
        klik("Buat pit"),
        tunggu_pit(),
        jalan(|a| a.ra.buka = false),
        rakit(gali),
    ]);
    v
}

fn gali(a: &mut App) -> Vec<Op> {
    let (Some((lo, hi)), Some(m), Some(h)) = (a.bibir(), a.mulut_jalan(), a.pf.hasil.clone()) else { return vec![Op::Periksa("pit tidak jadi", |_| false)] };
    let dalam = hi[2] - h.hasil.zmin;
    eprintln!("pit: {:.0} m³ · {} bench · bibir {:.1}–{:.1} · mulut jalan {m:?} · bibir terendah {lo:?} · peringatan {:?}", h.vol.tot, h.hasil.bench.len(), lo[2], hi[2], h.hasil.warn);
    eprintln!("garis {} · rapi {:?}", a.pit.as_ref().map_or(json!(null), |p| p["base"]["src"].clone()), h.rapi.as_ref().map(|n| (n.gantung, n.silang, n.tak_patuh, n.gelombang, n.tepi)));
    let atas = hi[2];
    let u = move |f: f64| atas + (LANTAI - atas) * f;
    let mut v = vec![
        Op::Periksa("pit tanpa peringatan, string rapi", |a| a.peringatan() == 0 && a.pf.hasil.as_ref().is_some_and(|h| h.rapi.as_ref().is_some_and(|n| n.rapi()))),
        k(d("4 · BUILD THE PIT", "4 · BANGUN PIT"), d("Mined top-down, bench by bench", "Digali dari atas, bench demi bench"), d("The upper benches cut the hillside. Trucks still leave straight from the surface.", "Bench atas memotong lereng bukit. Truk masih keluar langsung dari permukaan.")),
        Op::Gali(atas, u(0.38), 9000.0),
        kw([TENGAH[0], TENGAH[1], 300.0], 1.55, 0.85, 930.0, 9000.0),
        Op::TungguKamera,
        k(d("4 · BUILD THE PIT", "4 · BANGUN PIT"), d("Then the ramp takes over", "Lalu ramp mengambil alih"), d("Below the rim, access is by the ramp only: 10 % down along the wall, one switchback, all the way to the floor.", "Di bawah bibir pit, akses hanya lewat ramp: turun 10 % menyusuri dinding, satu switchback, sampai ke lantai.")),
        Op::Gali(u(0.38), LANTAI, 13_000.0),
        kw([TENGAH[0], TENGAH[1], 275.0], 1.2, 0.95, 780.0, 13_000.0),
        Op::TungguKamera,
        jalan(|a| (a.pf.sampai, a.kotor) = (None, true)),
        k(
            d("5 · CHECK THE ACCESS", "5 · PERIKSA AKSES"),
            d("Ramp exits at the lowest rim", "Ramp keluar di bibir terendah"),
            &dw!("The pit rim runs from RL {:.0} to RL {:.0}. The ramp daylights at RL {:.0}, on the low side, so loaded trucks climb no more than they have to.", "Bibir pit ada di RL {:.0} sampai RL {:.0}. Ramp keluar di RL {:.0}, di sisi rendah, supaya truk bermuatan tidak menanjak lebih dari yang perlu.", lo[2], hi[2], m[2]),
        ),
        kw([m[0], m[1], m[2] - 15.0], 1.35, 0.72, 420.0, 6500.0),
        Op::TungguKamera,
        Op::Ke(di(move |a| a.layar3(m[0], m[1], m[2]))),
        Op::Diam(1600.0),
        kw([TENGAH[0] - 40.0, TENGAH[1], 265.0], -2.6, 0.8, 620.0, 7000.0),
        Op::TungguKamera,
        k(
            d("5 · CHECK THE ACCESS", "5 · PERIKSA AKSES"),
            d("Numbers behind the shape", "Angka di balik bentuknya"),
            &dw!("{} benches, {:.0} m deep, {} million m³ of excavation, no design warnings. This is the base case for the edits.", "{} bench, dalam {:.0} m, galian {} juta m³, tanpa peringatan desain. Inilah dasar untuk edit berikutnya.", h.hasil.bench.len(), dalam, angka(h.vol.tot / 1e6, 2)),
        ),
        klik("Bentuk awal & parameter"),
        Op::Diam(600.0),
        klik("Volume per bench"),
    ];
    v.extend(gulir(-9));
    v.extend([Op::Diam(1500.0)]);
    v.extend(gulir(12));
    v.extend([klik("Volume per bench"), Op::Diam(300.0), klik("Edit pit"), Op::Diam(400.0), rakit(dorong)]);
    v
}

/// zona digambar di 3D dari atas, lalu Selesai
fn zona(q: [[f64; 2]; 4]) -> Vec<Op> {
    let mut v = gulir(-14);
    v.extend([klik("Gambar zona"), Op::Diam(300.0)]);
    for p in q {
        v.push(klik_di(move |a| a.layar_muka(p[0], p[1])));
        v.push(Op::Diam(200.0));
    }
    v.extend([Op::Diam(300.0), Op::Tombol(Key::Enter), Op::Periksa("zona 4 titik", |a| a.pf.zona.as_ref().is_some_and(|z| z.len() == 4)), Op::Diam(500.0)]);
    v
}

fn sump(a: &mut App) -> Vec<Op> {
    let v0 = a.pf.hasil.as_ref().map_or(0.0, |h| h.vol.tot);
    let mut v = vec![
        k(d("7 · EDIT: SUMP", "7 · EDIT: SUMP"), d("Water runs to the lowest point", "Air mengalir ke titik terendah"), d("So the sump goes on the lowest floor, well away from the main ramp landing and its traffic. Outline the zone on the floor.", "Karena itu sump diletakkan di lantai terendah, jauh dari kaki ramp utama dan lalu lintasnya. Gambar zonanya di lantai.")),
        kw([500_900.0, 9_100_615.0, 245.0], -std::f32::consts::FRAC_PI_2, 1.5, 420.0, 4500.0),
        Op::TungguKamera,
    ];
    v.extend(zona(persegi(500_900.0, 9_100_615.0, 60.0, 40.0)));
    v.push(k(d("7 · EDIT: SUMP", "7 · EDIT: SUMP"), d("One bench deeper, still accessible", "Satu bench lebih dalam, tetap terjangkau"), d("Sump floor at RL 235, never narrower than 6 m, with its own ramp so the pump and an excavator can get in and out.", "Lantai sump di RL 235, tidak pernah lebih sempit dari 6 m, dengan ramp sendiri supaya pompa dan excavator bisa keluar masuk.")));
    v.extend(isi("Lantai sump min", "6"));
    v.extend([rakit(|a| if a.pf.sump_jalan { Vec::new() } else { vec![klik("Jalan ke sump")] })]);
    v.extend(isi("RL lantai baru", "235"));
    v.extend([
        klik("Perdalam"),
        Op::Tunggu(Box::new(|a| a.pf.jalan.is_none()), 900_000.0),
        Op::Periksa("sump sampai RL 235, paling banyak sudut sempit dibuang", |a| a.pf.hasil.as_ref().is_some_and(|h| (h.hasil.zmin - 235.0).abs() < 0.1) && a.pf.galat.is_empty() && a.peringatan() <= usize::from(a.sudut_sempit())),
        kw([500_900.0, 9_100_615.0, 238.0], -1.2, 1.1, 300.0, 5500.0),
        Op::TungguKamera,
        rakit(move |a| {
            let h = a.pf.hasil.clone().expect("pit");
            eprintln!("sump: {:+.0} m³ · {:?} · {:?}", h.vol.tot - v0, h.hasil.info, h.hasil.warn);
            vec![k(d("7 · EDIT: SUMP", "7 · EDIT: SUMP"), d("Only the floor changed", "Hanya lantai yang berubah"), &dw!("{} m³ of extra digging. Walls, berms and the main ramp stay exactly as designed.", "Tambahan galian {} m³. Dinding, berm dan ramp utama tetap seperti desain.", ribu(h.vol.tot - v0)))]
        }),
        kw([500_900.0, 9_100_615.0, 238.0], 0.5, 0.85, 340.0, 8000.0),
        Op::TungguKamera,
        klik("Hapus zona"),
        rakit(titik),
    ]);
    v
}

fn dorong(a: &mut App) -> Vec<Op> {
    let v0 = a.pf.hasil.as_ref().map_or(0.0, |h| h.vol.tot);
    let mut v = vec![
        k(d("6 · EDIT: PUSH BACK", "6 · EDIT: PUSH BACK"), d("Widen the north wall only", "Lebarkan dinding utara saja"), d("The haul road is on the south wall, so this side can move without touching it. Draw the zone, type 10 m.", "Jalan angkut ada di dinding selatan, jadi sisi ini bisa digeser tanpa menyentuhnya. Gambar zona, ketik 10 m.")),
        kw([500_900.0, 9_100_650.0, 290.0], -std::f32::consts::FRAC_PI_2, 1.5, 760.0, 4500.0),
        Op::TungguKamera,
    ];
    v.extend(zona(persegi(500_870.0, 9_100_680.0, 90.0, 80.0)));
    v.extend(isi("Jarak", "10"));
    v.extend([
        kw([500_880.0, 9_100_650.0, 290.0], -2.1, 0.8, 560.0, 3500.0),
        Op::TungguKamera,
        klik("Push Back"),
        Op::Tunggu(Box::new(|a| a.pf.jalan.is_none()), 900_000.0),
        Op::Periksa("push back tanpa peringatan", |a| a.pf.galat.is_empty() && a.peringatan() == 0),
        Op::Diam(1200.0),
        rakit(move |a| {
            let h = a.pf.hasil.clone().expect("pit");
            eprintln!("push back: {:+.0} m³ · {:?} · {:?}", h.vol.tot - v0, h.hasil.info, h.hasil.warn);
            vec![k(d("6 · EDIT: PUSH BACK", "6 · EDIT: PUSH BACK"), d("Parallel shift, same bench geometry", "Geser sejajar, geometri bench tetap"), &dw!("{} m³. Every crest and toe in the zone moves out 10 m; bench height, face angle and berms are unchanged.", "{} m³. Semua crest dan toe di zona bergeser 10 m ke luar; tinggi bench, sudut lereng dan berm tidak berubah.", ribu(h.vol.tot - v0)))]
        }),
        kw([500_880.0, 9_100_650.0, 285.0], -1.35, 0.9, 520.0, 8000.0),
        Op::TungguKamera,
        klik("Hapus zona"),
        rakit(sump),
    ]);
    v
}

/// titik crest yang diseret: crest teratas (tepat di bawah topografi, tidak ada bench di atasnya), titik di tikungan paling tajam
fn titik(a: &mut App) -> Vec<Op> {
    let Some(h) = a.pf.hasil.clone() else { return Vec::new() };
    let mut pilih: Option<(f64, [f64; 3], [f64; 2])> = None;
    for s in h.hasil.s.iter().filter(|s| (s.t == "crest" || s.t == "old") && s.pts.first().is_some_and(|p| p[2] > 300.0)) {
        for w in s.pts.windows(3) {
            let [p, q, r] = [w[0], w[1], w[2]];
            let (a1, a2) = ([q[0] - p[0], q[1] - p[1]], [r[0] - q[0], r[1] - q[1]]);
            let (l1, l2) = (a1[0].hypot(a1[1]), a2[0].hypot(a2[1]));
            let atas = h.topo_z(q[0], q[1]) - q[2];
            if !(7.0..20.0).contains(&l1) || !(7.0..20.0).contains(&l2) || !(0.5..3.0).contains(&atas) {
                continue;
            }
            let sudut = ((a1[0] * a2[0] + a1[1] * a2[1]) / (l1 * l2)).clamp(-1.0, 1.0).acos();
            // arah keluar = tegak lurus tali busur, menjauhi pusat pit
            let (cx, cy) = (r[0] - p[0], r[1] - p[1]);
            let c = cx.hypot(cy).max(0.1);
            let mut n = [cy / c, -cx / c];
            if n[0] * (q[0] - TENGAH[0]) + n[1] * (q[1] - TENGAH[1]) < 0.0 {
                n = [-n[0], -n[1]];
            }
            if sudut < 1.2 && pilih.is_none_or(|b| sudut > b.0) {
                pilih = Some((sudut, q, n));
            }
        }
    }
    let Some((sd, q, n)) = pilih else { return vec![Op::Periksa("titik crest untuk diseret", |_| false)] };
    eprintln!("titik diseret: {q:?} sudut {:.0}° arah {n:?}", sd.to_degrees());
    let v0 = h.vol.tot;
    let ke = [q[0] + n[0] * 3.0, q[1] + n[1] * 3.0, q[2]];
    let mut v = vec![
        k(d("8 · EDIT: SINGLE POINT", "8 · EDIT: SATU TITIK"), d("Fine-tune a crest", "Haluskan satu crest"), d("For local fixes, open the strings. Grab one point on the top crest and drag it 3 m outward: only ground sits above it, and its RL stays locked.", "Untuk perbaikan setempat, buka string-nya. Ambil satu titik di crest teratas dan seret 3 m ke luar: di atasnya hanya tanah asli, dan RL-nya tetap terkunci.")),
        kw(q, -std::f32::consts::FRAC_PI_2, 1.4, 150.0, 4500.0),
        Op::TungguKamera,
    ];
    v.extend(gulir(14));
    v.extend([
        klik("✎ Edit titik"),
        Op::Diam(600.0),
        Op::Klik(Sasaran::Di("Titik".into(), 0.72, 1.0)),
        Op::Diam(300.0),
        klik_di(move |a| a.layar3(q[0], q[1], q[2])),
        Op::Periksa("titik crest terpilih", |a| a.et.sel.is_some()),
        Op::Diam(700.0),
        rakit(move |a| {
            let (Some(p), Some(r)) = (a.layar3(q[0], q[1], q[2]), a.layar3(ke[0], ke[1], ke[2])) else { return Vec::new() };
            vec![Op::Seret(vec![p, p + (r - p) * 0.5 + Vec2::new(3.0, 2.0), r], 25.0, PointerButton::Primary)]
        }),
        Op::Periksa("titik benar-benar pindah", |a| a.et.ubah),
        Op::Diam(700.0),
        klik("Perbarui permukaan"),
        Op::Tunggu(Box::new(|a| a.pf.jalan.is_none()), 900_000.0),
        Op::Periksa("permukaan sesudah edit titik", |a| a.pf.galat.is_empty() && a.pf.hasil.is_some()),
        Op::Diam(900.0),
        klik("Selesai"),
        rakit(move |a| {
            let h = a.pf.hasil.clone().expect("pit");
            eprintln!("edit titik: {:+.0} m³ · {:?}", h.vol.tot - v0, h.hasil.warn);
            vec![k(
                d("PIT STUDIO · FINAL PIT", "PIT STUDIO · PIT FINAL"),
                d("Ready for scheduling", "Siap dijadwalkan"),
                &dw!("Final pit: {} million m³, sump at RL {:.0}, ramp out at the lowest rim. Next: turn it into a mine schedule.", "Pit final: {} juta m³, sump di RL {:.0}, ramp keluar di bibir terendah. Berikutnya: jadikan jadwal tambang.", angka(h.vol.tot / 1e6, 2), h.hasil.zmin),
            )]
        }),
        jalan(|a| (a.lapis_label, a.kotor) = (false, true)),
        kw(TENGAH, -2.0, 0.8, 1000.0, 5500.0),
        Op::TungguKamera,
        kw(TENGAH, -1.1, 0.7, 950.0, 8000.0),
        Op::TungguKamera,
        Op::Diam(500.0),
    ]);
    v
}

fn ribu(v: f64) -> String {
    let s = angka(v.abs(), 0);
    if v < 0.0 { format!("−{s}") } else { format!("+{s}") }
}

// ==================================================================== 2 · jadwal

struct Ringkas {
    minggu: usize,
    bench: usize,
    sumur: usize,
    jauh: usize,
    jarak: usize,
    sr: f64,
    kena: i64,
}
/// ukuran mutu jadwal: bench yang dibuka terlalu cepat, letak bukaan terhadap jalan, SR mingguan tertinggi
fn ringkas(a: &App) -> Ringkas {
    let j = a.jadwal.as_ref().expect("jadwal");
    let h = j.hasil.as_ref().expect("hasil");
    let (b, g, bh) = (&j.inp.blok, &j.inp.grid, j.inp.bh);
    let (mut jauh, mut jarak) = (0, 0);
    for q in &h.buka {
        let Some((_, i)) = b.iter().enumerate().filter(|(_, o)| o.k == q.k).filter_map(|(i, _)| h.selesai[i].map(|p| (p, i))).min() else { continue };
        let c = (b[i].j0 + b[i].j1) as usize / 2 * g.nx as usize + (b[i].i0 + b[i].i1) as usize / 2;
        let (Some(Some(x)), Some(Some(y))) = (g.cx.get(c), g.cy.get(c)) else { continue };
        let z = q.k as f64 * bh;
        let d = j.inp.jalan.iter().filter(|p| p[2] >= z - 0.5 && p[2] <= z + bh + 0.5).map(|p| (p[0] - x).hypot(p[1] - y)).fold(f64::MAX, f64::min);
        if d < f64::MAX {
            jarak += 1;
            jauh += usize::from(d > 100.0);
        }
    }
    Ringkas {
        minggu: h.periode.len(),
        bench: h.buka.len(),
        sumur: h.buka.iter().filter(|q| q.ada_atas > 0 && q.atas < 3).count(),
        jauh,
        jarak,
        sr: h.periode.iter().filter(|p| p.ore > 0.0).map(|p| p.wv / p.ore).fold(0.0, f64::max),
        kena: h.ok_pct as i64,
    }
}
fn kr(b: &'static str, j: &'static str, f: impl Fn(&Ringkas) -> String + 'static) -> Op {
    rakit(move |a| {
        let x = ringkas(a);
        eprintln!("jadwal: {} minggu · {} dari {} bench sumur · {} dari {} bukaan > 100 m dari jalan · SR maks {:.2} · kena {}%", x.minggu, x.sumur, x.bench, x.jauh, x.jarak, x.sr, x.kena);
        vec![k(b, j, &f(&x))]
    })
}

fn video2() -> Vec<Op> {
    let mut v = vec![
        kw(TENGAH, -2.0, 0.6, 1200.0, 50.0),
        Op::Diam(100.0),
        Op::Judul(d("Pit Scheduling", "Pit Schedule").into(), d("From a final pit to a week-by-week mine plan", "Dari pit final ke rencana tambang per minggu").into(), 6000.0),
        k(d("PIT STUDIO · SCHEDULING", "PIT STUDIO · PIT SCHEDULE"), d("Start from the final pit", "Mulai dari pit final"), d("The designed pit, its haul road and the block model are the only inputs. All data in this demo is fictitious.", "Masukannya hanya pit yang sudah didesain, jalan angkutnya, dan block model. Semua data di demo ini fiktif.")),
        kw(TENGAH, -1.2, 0.85, 900.0, 9000.0),
        Op::TungguKamera,
        // ------------------------------------------------------------ batas & blok
        k(d("1 · AREA", "1 · AREA"), d("Phase boundary from the pit", "Batas fase dari pit"), d("The schedule area is taken from the pit footprint, so no block is planned outside the design.", "Area jadwal diambil dari tapak pit, jadi tidak ada blok yang direncanakan di luar desain.")),
        klik("Fase 1"),
        Op::Diam(600.0),
        kw(TENGAH, -std::f32::consts::FRAC_PI_2, 1.1, 950.0, 4000.0),
        klik("Data & area"),
        Op::Diam(500.0),
        klik("Dari tapak galian pit"),
        Op::Periksa("batas fase dari pit", |a| a.bt.bnd.len() > 3),
        Op::TungguKamera,
        Op::Diam(1200.0),
        k(d("2 · MINING BLOCKS", "2 · BLOK TAMBANG"), d("Blocks sized for the equipment", "Ukuran blok mengikuti alat"), d("10 m benches, 40 × 40 m blocks. Strips are turned to azimuth 61° so the working face runs along the ore.", "Bench 10 m, blok 40 × 40 m. Strip diputar ke azimut 61° supaya muka kerja sejajar dengan ore.")),
        Op::Klik(Sasaran::Di("Blok tambang".into(), 0.4, 0.98)),
        Op::Diam(500.0),
    ];
    v.extend(isi("Tinggi bench", "10"));
    v.extend(isi_ke("Tinggi bench", 1, "61"));
    v.extend(isi("Lebar strip", "40"));
    v.extend(isi_ke("Lebar strip", 1, "40"));
    v.extend([
        klik("▶ Hitung blok tambang"),
        Op::Periksa("blok tambang jadi", |a| a.proyek.blok.len() > 100),
        Op::Diam(900.0),
        rakit(|a| {
            let n = a.proyek.blok.len();
            let (vol, ore) = a.proyek.blok.iter().fold((0.0, 0.0), |q, o| (q.0 + o.vol, q.1 + o.ore));
            eprintln!("blok: {n} · {vol:.0} BCM · {ore:.0} t");
            vec![k(d("2 · MINING BLOCKS", "2 · BLOK TAMBANG"), d("Ore in yellow, waste in grey", "Ore kuning, waste abu-abu"), &dw!("{n} blocks, {} million BCM, {} million t of ore. Tonnes and grade come straight from the block model.", "{n} blok, {} juta BCM, {} juta t ore. Tonase dan kadar langsung dari block model.", angka(vol / 1e6, 2), angka(ore / 1e6, 2)))]
        }),
        kw(TENGAH, -0.9, 0.7, 900.0, 5000.0),
        Op::TungguKamera,
        klik("Tampilkan pengaturan Block model 3D"),
        Op::Diam(300.0),
        klik("Kadar"),
        Op::Diam(700.0),
        klik_di(|a| a.blok_tampak()),
        Op::Diam(2200.0),
        klik("Lepas pilihan"),
        // ------------------------------------------------------------ armada
        k(d("3 · FLEET & CALENDAR", "3 · FLEET & KALENDER"), d("Two 120 t excavators, weekly periods", "Dua excavator 120 t, periode mingguan"), d("Capacity is worked out from bucket, cycle time and availability. It decides how many blocks fit in one week.", "Kapasitas dihitung dari bucket, cycle time dan availability. Ini yang menentukan berapa blok muat dalam seminggu.")),
        klik("Urutan gali"),
        Op::Diam(500.0),
        klik("Otomatis"),
        klik("minggu"),
    ]);
    v.extend(isi_ke("Fleet A1", 1, "2"));
    v.extend([
        Op::Periksa("dua unit, mingguan, otomatis", |a| a.bt.a.fleet[0].n == 2 && a.bt.a.kal.t == "minggu" && !a.bt.a.manual),
        Op::Diam(500.0),
        // ------------------------------------------------------------ tanpa aturan
        k(d("4 · FIRST RUN, NO RULES", "4 · COBA TANPA ATURAN"), d("What if access is ignored?", "Bagaimana bila akses diabaikan?"), d("Drop cut off, working floor 0. The scheduler may open any bench anywhere, just to see what goes wrong.", "Drop cut dimatikan, lantai kerja 0. Mesin jadwal boleh membuka bench di mana saja, untuk melihat apa yang salah.")),
    ]);
    v.extend(gulir(-12));
    v.push(klik("Bench baru dibuka dari jalan angkut (drop cut)"));
    v.extend(isi("Lantai kerja: bench bawah dibuka setelah bench atas tergali", "0"));
    v.extend([
        Op::Periksa("aturan dimatikan", |a| a.jadwal.as_ref().is_some_and(|j| !cfg_bool(&j.cfg.sq, "ramp") && cfg_num(&j.cfg.sq, "lead2") == 0.0)),
        klik("▶ Jalankan"),
        kw(TENGAH, -0.9, 0.95, 820.0, 3500.0),
        Op::Diam(900.0),
        kr(d("4 · FIRST RUN, NO RULES", "4 · COBA TANPA ATURAN"), d("Benches opened far from the road", "Bench dibuka jauh dari jalan"), |x| {
            dw!("{} of {} ramp-access benches open more than 100 m from the haul road. The blocks fit the calendar, but no truck could reach them.", "{} dari {} bench yang diakses ramp dibuka lebih dari 100 m dari jalan angkut. Bloknya muat di kalender, tetapi truk tidak bisa mencapainya.", x.jauh, x.jarak)
        }),
        periode(3),
        Op::Diam(700.0),
        periode(5),
        Op::Diam(700.0),
        periode(7),
        Op::Diam(900.0),
        seret(&[[0.35, 0.45], [0.5, 0.5], [0.64, 0.47]], 260.0),
        Op::Diam(700.0),
        // ------------------------------------------------------------ aturan
        k(d("5 · MINING RULES", "5 · ATURAN TAMBANG"), d("Road first, then the lowest point", "Jalan dulu, baru titik terendah"), d("Drop cut on: each new bench starts as close to the haul road as it can, at its own RL. And 6 blocks above must be gone first, so there is room to load and turn.", "Drop cut menyala: tiap bench baru dimulai sedekat mungkin dengan jalan angkut pada RL-nya. Enam blok di atasnya harus habis dulu, supaya ada ruang memuat dan berputar.")),
        klik("Urutan gali"),
        Op::Diam(400.0),
    ]);
    v.extend(gulir(-12));
    v.push(klik("Bench baru dibuka dari jalan angkut (drop cut)"));
    v.extend(isi("Lantai kerja: bench bawah dibuka setelah bench atas tergali", "6"));
    v.extend([
        Op::Periksa("aturan menyala", |a| a.jadwal.as_ref().is_some_and(|j| cfg_bool(&j.cfg.sq, "ramp") && cfg_num(&j.cfg.sq, "lead2") == 6.0)),
        klik("▶ Jalankan"),
        Op::Diam(900.0),
        kr(d("5 · MINING RULES", "5 · ATURAN TAMBANG"), d("Benches now open next to the road", "Bench kini dibuka di dekat jalan"), |x| {
            dw!(
                "Same fleet, still {} weeks. Openings far from the road drop to {} of {}, and {} benches are opened too early.",
                "Fleet sama, tetap {} minggu. Bukaan yang jauh dari jalan turun menjadi {} dari {}, dan {} bench yang dibuka terlalu cepat.",
                x.minggu, x.jauh, x.jarak, if x.sumur == 0 { d("no", "tidak ada").to_string() } else { x.sumur.to_string() }
            )
        }),
        Op::Periksa("tidak ada sumur", |a| ringkas(a).sumur == 0),
        periode(3),
        Op::Diam(700.0),
        periode(5),
        Op::Diam(700.0),
        periode(7),
        Op::Diam(900.0),
        seret(&[[0.62, 0.46], [0.48, 0.52], [0.36, 0.47]], 260.0),
        Op::Diam(600.0),
        // ------------------------------------------------------------ SR
        kr(d("6 · STRIP RATIO", "6 · STRIP RATIO"), d("Now smooth the waste", "Sekarang ratakan waste"), |x| dw!("The order is safe, but one week peaks at SR {}. Type a limit of 2 BCM per tonne and lock it in 90 % of the weeks.", "Urutannya aman, tetapi ada minggu dengan SR {}. Ketik batas 2 BCM per ton dan kunci di 90 % minggu.", angka(x.sr, 1))),
        klik("Urutan gali"),
        Op::Diam(400.0),
    ]);
    v.extend(isi("SR maks", "2"));
    v.extend(isi("Kuncian SR maks wajib di", "90"));
    v.extend(gulir(-12));
    v.extend([
        klik("▶ Jalankan"),
        Op::Diam(900.0),
        kr(d("6 · STRIP RATIO", "6 · STRIP RATIO"), d("Ore and waste move together", "Ore dan waste bergerak bersama"), |x| {
            dw!("Highest weekly strip ratio is now {}, and the target is met in {} % of the weeks. Waste is stripped before it blocks the ore.", "SR mingguan tertinggi kini {}, dan target tercapai di {} % minggu. Waste dikupas sebelum menghalangi ore.", angka(x.sr, 1), x.kena)
        }),
        Op::Periksa("batas SR 2 berlaku", |a| ringkas(a).sr < 2.05),
        Op::Ke(di(|a| a.kartu0.map(|p| p + Vec2::new(300.0, 0.0)))),
        Op::Roda(-55.0, 26),
        Op::Diam(1200.0),
        Op::Roda(110.0, 20),
        Op::Diam(500.0),
        // ------------------------------------------------------------ putar
        k(d("7 · PLAY THE PLAN", "7 · PUTAR RENCANA"), d("Down to the lowest point", "Turun ke titik terendah"), d("Week by week the pit steps down along the ramp. The floor at RL 240 comes last, with the upper benches already clear.", "Minggu demi minggu pit turun mengikuti ramp. Lantai RL 240 digali terakhir, saat bench di atasnya sudah bersih.")),
        Op::Klik(Sasaran::Di("×".into(), 0.5, 0.98)),
        // tunggu panel jadwal benar-benar tertutup: tombol "Permukaan" juga ada di sana
        Op::Diam(300.0),
        klik("Permukaan"),
        kw(TENGAH, 1.9, 0.8, 900.0, 3500.0),
        Op::TungguKamera,
        Op::Periksa("diputar sebagai permukaan, tanpa alat", |a| a.bt.muka && !a.alat),
        klik("▶"),
        kw([TENGAH[0], TENGAH[1], 270.0], 1.35, 0.95, 960.0, 24_000.0),
        Op::Ke(di(|a| Some(a.rect_3d.min + Vec2::new(a.rect_3d.width() * 0.93, a.rect_3d.height() * 0.8)))),
        Op::Tunggu(Box::new(|a| a.tampil.sampai_periode as usize >= a.proyek.periode.len()), 60_000.0),
        Op::TungguKamera,
        Op::Diam(1200.0),
        // ------------------------------------------------------------ alat
        k(d("8 · EQUIPMENT", "8 · ALAT"), d("One week at the face", "Satu minggu di muka gali"), d("The excavator follows the digging order and trucks haul out. Useful to explain a plan to the crew, not just to the office.", "Excavator mengikuti urutan gali dan truk mengangkut ke luar. Berguna untuk menjelaskan rencana ke kru lapangan, bukan hanya ke kantor.")),
        klik("Blok"),
        // lini masa masih di minggu terakhir: gulir kembali ke awal
        Op::Ke(di(|a| a.kartu0.map(|p| Pos2::new(a.rect_3d.center().x, p.y)))),
        Op::Roda(150.0, 28),
        periode(2),
        Op::Periksa("minggu 2 terpilih", |a| a.tampil.sampai_periode == 2),
        kw([500_800.0, 9_100_630.0, 345.0], -0.9, 0.65, 360.0, 3500.0),
        klik("Animasi alat"),
        Op::Diam(500.0),
        klik("▶"),
        Op::Diam(4200.0),
        // putaran satu minggu bisa sudah selesai sendiri
        rakit(|a| if a.putar { vec![klik("❚❚")] } else { Vec::new() }),
        klik("Animasi alat"),
        // ------------------------------------------------------------ hasil
        k(d("9 · RESULTS", "9 · HASIL"), d("One row per week", "Satu baris per minggu"), d("Ore, grade, strip ratio, blocks and fleet use for every period, ready to compare with the next scenario.", "Ore, kadar, strip ratio, blok dan pemakaian fleet tiap periode, siap dibandingkan dengan skenario berikutnya.")),
        klik("Hasil & volume"),
        jalan(|a| a.tampil.sampai_periode = 0),
        kw(TENGAH, -0.9, 0.85, 900.0, 4500.0),
        klik("▦ Hasil rencana"),
        Op::Diam(700.0),
        Op::Ke(di(|a| Some(Pos2::new(a.rect_3d.right() + 200.0, a.rect_3d.top() + 330.0)))),
        Op::Roda(-60.0, 22),
        Op::Diam(1200.0),
        kr(d("PIT STUDIO · SCHEDULING", "PIT STUDIO · PIT SCHEDULE"), d("Access, floor space, strip ratio", "Akses, lantai kerja, strip ratio"), |x| {
            dw!("{} weeks from first cut to final floor. Three rules a mine planner checks on every bench, now built into the run.", "{} minggu dari galian pertama sampai lantai akhir. Tiga hal yang selalu diperiksa mine planner di tiap bench, kini ikut dihitung.", x.minggu)
        }),
        Op::Klik(Sasaran::Di("×".into(), 0.5, 0.98)),
        // tunggu panel jadwal benar-benar tertutup: tombol "Permukaan" juga ada di sana
        Op::Diam(300.0),
        jalan(|a| a.tampil.sampai_periode = a.proyek.periode.len() as _),
        klik("Permukaan"),
        kw([TENGAH[0], TENGAH[1], 270.0], 1.7, 0.85, 900.0, 8000.0),
        Op::TungguKamera,
        Op::Diam(500.0),
    ]);
    v
}

// ==================================================================== 3 · penampang + rainbow

/// garis A–B memotong tegak lurus urat lewat tengah pit: jarak dari sumbu (m)
fn silang(d: f64) -> [f64; 2] {
    let u = [-0.480, 0.877];
    [500_853.58 + u[0] * d, 9_100_574.07 + u[1] * d]
}

fn video3() -> Vec<Op> {
    let mut v = vec![
        kw(TENGAH, -2.2, 0.6, 1200.0, 50.0),
        Op::Diam(100.0),
        Op::Judul(d("Cross-Section & Rainbow Contour", "Penampang & Rainbow Contour").into(), d("Check a pit design from the side and from above", "Periksa desain pit dari samping dan dari atas").into(), 6000.0),
        k(d("PIT STUDIO · DESIGN CHECK", "PIT STUDIO · PERIKSA DESAIN"), d("A pit is not finished until it is checked", "Pit belum selesai sebelum diperiksa"), d("The final pit, topography and block model. All data in this demo is fictitious.", "Pit final, topografi dan block model. Semua data di demo ini fiktif.")),
        kw(TENGAH, -1.4, 0.85, 950.0, 9000.0),
        Op::TungguKamera,
        // ------------------------------------------------------------ garis
        k(d("1 · CROSS-SECTION", "1 · PENAMPANG"), d("Cut across the strike", "Potong tegak lurus jurus"), d("3D on the left, section on the right. Click A on one side, stretch the line across the orebody and drop B on the other.", "3D di kiri, penampang di kanan. Klik A di satu sisi, tarik garis melintasi badan bijih, lalu letakkan B di sisi lain.")),
        klik("Split"),
        kw([TENGAH[0], TENGAH[1], 300.0], -std::f32::consts::FRAC_PI_2, 1.35, 900.0, 3500.0),
        Op::TungguKamera,
        klik("Pilih A–B di 3D"),
        Op::Diam(300.0),
        klik_di(|a| { let p = silang(-215.0); a.layar_muka(p[0], p[1]) }),
        Op::Diam(300.0),
        klik_di(|a| { let p = silang(215.0); a.layar_muka(p[0], p[1]) }),
        Op::Periksa("garis A-B terpasang", |a| (a.say.b[0] - silang(215.0)[0]).abs() < 3.0 && a.say.pilih == 0),
        Op::Diam(1500.0),
        rakit(|a| {
            let q = a.ore_dalam().unwrap_or_default();
            let zl = a.pf.hasil.as_ref().map_or(0.0, |h| h.hasil.zmin);
            eprintln!("penampang: ore terdalam {q:?} · lantai {zl}");
            vec![
                k(d("1 · CROSS-SECTION", "1 · PENAMPANG"), d("Does the pit reach the ore?", "Apakah pit mencapai ore?"), &dw!("Coloured blocks are ore, grey is waste; blocks inside the pit are brighter. The floor sits at RL {zl:.0}, right on the vein. Move along the section to read RL and cut depth.", "Blok berwarna = ore, abu-abu = waste; blok di dalam pit lebih terang. Lantai ada di RL {zl:.0}, tepat di urat. Gerakkan kursor di penampang untuk membaca RL dan dalam galian.")),
                Op::Ke(di(move |a| { let l = a.lereng_a()?; a.layar_sayat(l[1][0], l[1][1]) })),
                Op::Ke(di(move |a| { let l = a.lereng_a()?; a.layar_sayat(l[0][0] + 8.0, zl + 12.0) })),
                Op::Diam(900.0),
                Op::Ke(di(move |a| { let l = a.lereng_a()?; a.layar_sayat(l[0][0] + 60.0, zl + 45.0) })),
                Op::Diam(900.0),
            ]
        }),
        // ------------------------------------------------------------ ukur
        k(d("2 · MEASURE THE WALL", "2 · UKUR DINDING"), d("Overall slope, toe to crest", "Lereng keseluruhan, toe ke crest"), d("Two clicks: floor toe, then pit crest. Distance, height difference and slope angle appear under the section.", "Dua klik: kaki lantai, lalu bibir pit. Jarak, beda tinggi dan sudut lereng muncul di bawah penampang.")),
        klik("Ukur"),
        Op::Diam(300.0),
        klik_di(|a| { let l = a.lereng_a()?; a.layar_sayat(l[0][0], l[0][1]) }),
        Op::Diam(300.0),
        klik_di(|a| { let l = a.lereng_a()?; a.layar_sayat(l[1][0], l[1][1]) }),
        Op::Periksa("dua titik ukur", |a| a.say.ms.len() == 2),
        Op::Diam(900.0),
        rakit(|a| {
            let m = &a.say.ms;
            let (dx, dz) = if m.len() == 2 { ((m[1][0] - m[0][0]).abs(), m[1][1] - m[0][1]) } else { (1.0, 0.0) };
            let s = dz.atan2(dx).to_degrees();
            eprintln!("lereng keseluruhan {s:.1}° tinggi {dz:.1} m");
            vec![k(d("2 · MEASURE THE WALL", "2 · UKUR DINDING"), &dw!("{s:.0}° overall", "{s:.0}° keseluruhan"), &dw!("{dz:.0} m of wall at {s:.0}°, below the 55° limit set for this pit. The 65° bench faces are flattened by berms and the haul road.", "Dinding {dz:.0} m dengan sudut {s:.0}°, di bawah batas 55° untuk pit ini. Lereng bench 65° dilandaikan oleh berm dan jalan angkut."))]
        }),
        Op::Periksa("lereng di bawah 55°", |a| a.say.ms.len() == 2 && (a.say.ms[1][1] - a.say.ms[0][1]).atan2((a.say.ms[1][0] - a.say.ms[0][0]).abs()).to_degrees() < 55.0),
        Op::Diam(2500.0),
        klik("Ukur"),
        // ------------------------------------------------------------ geser
        k(d("3 · STEP THROUGH", "3 · GESER PENAMPANG"), d("One section is never enough", "Satu penampang tidak pernah cukup"), d("Type an offset and the section moves parallel along the strike. The key map shows where you are.", "Ketik jarak geser dan penampang bergerak sejajar sepanjang jurus. Peta kecil menunjukkan letaknya.")),
    ];
    for x in ["40", "80", "-60"] {
        v.extend(isi("Geser", x));
        v.push(Op::Diam(1100.0));
    }
    v.extend(isi("Geser", "0"));
    v.extend([
        k(d("3 · STEP THROUGH", "3 · GESER PENAMPANG"), d("Slice the model open", "Belah modelnya"), d("View in 3D cuts the pit along A–B and turns the camera square to the section: benches, berms and floor against the ground.", "Lihat di 3D memotong pit di A–B dan memutar kamera tegak lurus penampang: bench, berm dan lantai terhadap permukaan tanah.")),
        klik("Lihat di 3D"),
        Op::Diam(3600.0),
        klik("Lihat di 3D"),
        Op::Diam(900.0),
        klik("3D"),
        // ------------------------------------------------------------ rainbow
        k(d("4 · RAINBOW CONTOUR", "4 · RAINBOW CONTOUR"), d("Topography minus final pit", "Topografi dikurangi pit final"), d("Two surfaces, one map of the difference. Surface A is the ground, B is the pit, so positive means depth of cut.", "Dua permukaan, satu peta selisih. Permukaan A = tanah, B = pit, jadi nilai positif berarti dalam galian.")),
        kw(TENGAH, -std::f32::consts::FRAC_PI_2, 1.1, 1000.0, 3500.0),
        klik("Alat"),
        Op::Diam(300.0),
        klik("Rainbow Contour…"),
        Op::Diam(600.0),
        // jendela digeser ke atas panel Properti supaya pit tetap terlihat
        rakit(|a| {
            let p = a.rect_3d.right_top() + Vec2::new(-120.0, 91.0);
            vec![Op::Seret(vec![p, p + Vec2::new(110.0, -8.0), p + Vec2::new(225.0, -12.0)], 220.0, PointerButton::Primary)]
        }),
        Op::Diam(300.0),
        Op::Ke(Sasaran::Isian("Permukaan A".into())),
        Op::Diam(400.0),
        Op::Ke(Sasaran::Isian("Permukaan B".into())),
        Op::Diam(300.0),
    ]);
    v.extend(isi("Interval kelas", "10"));
    v.extend(isi("abaikan <", "1"));
    v.extend([
        rakit(|_| vec![klik(&format!("▶ {}", t("Hitung & tampilkan")))]),
        Op::Periksa("rainbow berhasil", |a| a.rb.hasil.is_some() && a.rb.galat.is_empty()),
        kw([TENGAH[0] + 15.0, TENGAH[1], 290.0], -1.9, 0.8, 900.0, 5000.0),
        Op::TungguKamera,
        rakit(|a| {
            let (h, v) = (a.rb.hasil.as_ref().expect("rainbow"), a.pf.hasil.as_ref().map_or(1.0, |h| h.vol.tot));
            let s = (h.vp - v) / v * 100.0;
            eprintln!("rainbow: {:.0} m³ vs pit {v:.0} ({s:+.2} %) · selisih {:.1} … {:.1}", h.vp, h.lo, h.hi);
            vec![k(d("4 · RAINBOW CONTOUR", "4 · RAINBOW CONTOUR"), d("Red marks the deepest cut", "Merah = galian terdalam"), &dw!("Up to {:.0} m below ground. The class table adds up to {} million m³, within {} % of the pit volume: an independent check on the design.", "Sampai {:.0} m di bawah tanah. Jumlah tabel kelas {} juta m³, selisih di bawah {} % dari volume pit: pemeriksaan mandiri atas desain.", h.hi, angka(h.vp / 1e6, 2), angka((s.abs() * 10.0).ceil().max(1.0) / 10.0, 1)))]
        }),
        Op::Periksa("volume rainbow cocok dengan volume pit (±2 %)", |a| a.rb.hasil.as_ref().zip(a.pf.hasil.as_ref()).is_some_and(|(r, p)| ((r.vp - p.vol.tot) / p.vol.tot).abs() < 0.02)),
        kw([TENGAH[0] + 15.0, TENGAH[1], 280.0], -1.1, 0.9, 780.0, 9000.0),
        Op::TungguKamera,
        // ------------------------------------------------------------ kelas sendiri
        k(d("5 · YOUR OWN CLASSES", "5 · KELAS SENDIRI"), d("Group by what matters", "Kelompokkan sesuai kebutuhan"), d("Switch to custom limits and type them: 5, 15, 30, 60, 90. Shallow cut for free-dig, deeper classes for drill and blast.", "Pakai batas sendiri dan ketik: 5, 15, 30, 60, 90. Galian dangkal untuk free-dig, kelas lebih dalam untuk drill and blast.")),
        klik("Kelas sendiri (diskret)"),
        Op::Diam(300.0),
    ]);
    v.extend(isi("Batas kelas (m)", "5, 15, 30, 60, 90"));
    v.extend([
        rakit(|_| vec![klik(&format!("▶ {}", t("Hitung & tampilkan")))]),
        Op::Periksa("kelas sendiri terpakai", |a| a.rb.hasil.as_ref().is_some_and(|h| h.br.len() == 5)),
        kw([TENGAH[0] + 15.0, TENGAH[1], 290.0], -std::f32::consts::FRAC_PI_2, 1.5, 950.0, 4500.0),
        Op::TungguKamera,
        Op::Diam(1200.0),
        k(d("5 · YOUR OWN CLASSES", "5 · KELAS SENDIRI"), d("Draped or flat", "Ditempel atau mendatar"), d("Drape the colours on the pit walls, or lay them flat above the ground for a clean plan view.", "Tempelkan warna di dinding pit, atau bentangkan mendatar di atas tanah untuk tampak atas yang bersih.")),
        klik("Tempel di permukaan"),
        Op::Diam(1800.0),
        klik("Tempel di permukaan"),
        kw([TENGAH[0] + 15.0, TENGAH[1], 290.0], -2.0, 0.75, 850.0, 4500.0),
        Op::TungguKamera,
        k(d("PIT STUDIO · DESIGN CHECK", "PIT STUDIO · PERIKSA DESAIN"), d("Side view, top view, same answer", "Dari samping, dari atas, jawabannya sama"), d("Section for slope and ore, rainbow for depth and volume. Both read the same surfaces, on one offline computer.", "Penampang untuk lereng dan ore, rainbow untuk kedalaman dan volume. Keduanya membaca permukaan yang sama, di satu komputer offline.")),
        klik("✕"),
        kw(TENGAH, -1.1, 0.7, 950.0, 8000.0),
        Op::TungguKamera,
        Op::Diam(500.0),
    ]);
    v
}

// ==================================================================== 4 · pit lama + pilihan ramp

const B4: [&str; 2] = ["PIT STUDIO · AUTOMATED DESIGN", "PIT STUDIO · DESAIN OTOMATIS"];
/// garis batas di permukaan untuk pembanding ramp: 240 × 180 m, ramp luar menambah lantai ±21 % dengan galian ±2 % (stabil terhadap geseran klik)
fn batas4() -> [[f64; 2]; 4] {
    [[500_706.4, 9_100_484.6], [500_945.7, 9_100_485.3], [500_946.35, 9_100_664.65], [500_705.75, 9_100_665.25]]
}
fn tunggu_edit() -> Op {
    Op::Tunggu(Box::new(|a| a.pf.jalan.is_none()), 900_000.0)
}
/// overall slope paling curam masih dalam batas pO
fn lereng_aman(a: &App) -> bool {
    let b = a.prm_f("pO").unwrap_or(0.0);
    a.pf.hasil.as_ref().and_then(|h| h.lereng_total()).is_some_and(|l| l.curam <= b + 0.5)
}

fn video4() -> Vec<Op> {
    vec![
        kw(TENGAH, -2.2, 0.6, 1200.0, 50.0),
        Op::Diam(100.0),
        Op::Judul(d("Automated Pit Design", "Desain Pit Otomatis").into(), d("Edit an old pit from its strings, then compare ramp options", "Edit pit lama dari string-nya, lalu bandingkan pilihan ramp").into(), 6000.0),
        k(d(B4[0], B4[1]), d("Start from an old pit file", "Mulai dari berkas pit lama"), d("A hillshaded topography TIN and one .str file: old crest, toe and road lines. No parameters, no design history. All data is fictitious.", "TIN topografi dengan hillshade dan satu berkas .str: garis crest, toe dan jalan lama. Tanpa parameter, tanpa riwayat desain. Semua data fiktif.")),
        kw(TENGAH, -1.4, 0.85, 900.0, 9000.0),
        Op::TungguKamera,
        // ------------------------------------------------------------ baca pit lama
        k(d("1 · READ THE OLD PIT", "1 · BACA PIT LAMA"), d("Strings become an editable pit", "String menjadi pit yang bisa diedit"), d("Pick the imported strings. Pit Studio rebuilds the surface and measures the old design.", "Pilih string impornya. Pit Studio membangun permukaannya dan mengukur desain lamanya.")),
        klik("✎ Edit pit"),
        Op::Diam(700.0),
        rakit(|_| vec![klik(&tr!("□ Pit impor: {}", BERKAS_LAMA))]),
        tunggu_pit(),
        Op::Diam(600.0),
        Op::Periksa("lapisan string pit lama tersembunyi", |a| a.lapisan.iter().all(|l| l.jenis != impor::Jenis::Desain || !l.tampil)),
        Op::Tunggu(Box::new(|a| a.pf.terbaca.is_some()), 10_000.0),
        rakit(lama_terbaca),
    ]
}

fn lama_terbaca(a: &mut App) -> Vec<Op> {
    let (Some(h), Some(x)) = (a.pf.hasil.clone(), a.pf.terbaca) else { return vec![Op::Periksa("pit lama terbaca", |_| false)] };
    let l = h.lereng_total();
    eprintln!("pit lama: {:.0} m³ · lantai {} · H {} A {} B {} N {} · lereng {l:?}", h.vol.tot, h.hasil.zmin, x.h, x.a, x.b, x.n);
    vec![
        Op::Periksa("parameter pit lama terbaca benar", |a| a.pf.terbaca.is_some_and(|x| (x.h - 5.0).abs() < 0.1 && (x.a - 60.0).abs() < 1.5 && (x.b - 5.0).abs() < 0.2 && x.n == 2.0)),
        Op::Periksa("overall slope pit lama dalam batas", lereng_aman),
        k(
            d("1 · READ THE OLD PIT", "1 · BACA PIT LAMA"),
            d("Bench parameters, estimated", "Parameter bench, diperkirakan"),
            &dw!("Read from the lines alone: benches {} m high, face about {}°, a {} m berm every {} benches. Floor at RL {}.", "Dibaca dari garisnya saja: bench {} m, muka sekitar {}°, berm {} m tiap {} bench. Lantai di RL {}.", angka(x.h, 1), angka(x.a, 0), angka(x.b, 1), angka(x.n, 0), angka(h.hasil.zmin, 0)),
        ),
        kw([TENGAH[0], TENGAH[1], 300.0], -0.2, 0.85, 900.0, 6500.0),
        Op::TungguKamera,
        klik("Pakai parameter ini"),
        Op::Periksa("parameter dipakai", |a| a.prm_f("pH") == Some(5.0) && a.prm_f("pA").is_some_and(|x| (x - 60.0).abs() < 1.5) && a.prm_f("pN") == Some(2.0)),
        Op::Diam(700.0),
        rakit(dalam4),
    ]
}

fn dalam4(a: &mut App) -> Vec<Op> {
    let Some(h) = a.pf.hasil.clone() else { return Vec::new() };
    let v0 = h.vol.tot;
    let mut v = vec![
        k(d("2 · DEEPEN", "2 · PERDALAM"), d("15 m deeper, one command", "15 m lebih dalam, satu perintah"), d("Type the new floor, RL 255. New benches follow the old geometry, the wall is pushed back where they need room, and the old road is measured and continued.", "Ketik lantai baru, RL 255. Bench baru mengikuti geometri lama, dinding didorong bila kurang tempat, dan jalan lama diukur lalu diteruskan.")),
        kw([500_850.0, 9_100_590.0, 280.0], 1.0, 0.9, 760.0, 5500.0),
        Op::TungguKamera,
    ];
    v.extend(isi("RL lantai baru", "255"));
    v.extend([
        klik("Perdalam"),
        tunggu_edit(),
        Op::Periksa("lantai RL 255 dan jalan lama diteruskan", |a| a.pf.galat.is_empty() && a.pf.hasil.as_ref().is_some_and(|h| (h.hasil.zmin - 255.0).abs() < 0.1 && h.hasil.s.iter().any(|s| s.t == "road" && s.pts.iter().any(|p| p[2] < 256.0)))),
        Op::Periksa("jalan baru menyambung ujung jalan lama di RL 270", |a| {
            a.pf.hasil.as_ref().and_then(|h| ps_core::desain::edit::celah_jalan(h.hasil.s.iter().map(|q| (q.t.as_str(), &q.pts[..])), 270.0)).is_some_and(|c| c < 0.5)
        }),
        Op::Periksa("overall slope sesudah diperdalam dalam batas", lereng_aman),
        rakit(move |a| {
            let h = a.pf.hasil.clone().expect("pit");
            eprintln!("perdalam: {:+.0} m³ · {:?} · {:?}", h.vol.tot - v0, h.hasil.info, h.hasil.warn);
            let c = h.lereng_total().map_or(0.0, |l| l.curam);
            vec![k(
                d("2 · DEEPEN", "2 · PERDALAM"),
                d("The old road carries on", "Jalan lama berlanjut"),
                &dw!("Same width, same grade, down to the new floor. {} m³ of digging, steepest overall slope {}° against a 55° limit.", "Lebar sama, kemiringan sama, sampai ke lantai baru. Galian {} m³, overall slope paling curam {}° dari batas 55°.", ribu(h.vol.tot - v0), angka(c, 0)),
            )]
        }),
        kw([500_850.0, 9_100_590.0, 270.0], 1.6, 1.0, 640.0, 9000.0),
        Op::TungguKamera,
        rakit(dorong4),
    ]);
    v
}

fn dorong4(a: &mut App) -> Vec<Op> {
    let v0 = a.pf.hasil.as_ref().map_or(0.0, |h| h.vol.tot);
    let mut v = vec![
        k(d("3 · PUSH BACK ONE WALL", "3 · PUSH BACK SATU DINDING"), d("Draw a zone, type 10 m", "Gambar zona, ketik 10 m"), d("Only the wall inside the zone moves. The rest of the pit stays exactly where it is.", "Hanya dinding di dalam zona yang bergeser. Bagian pit lainnya tetap di tempatnya.")),
        kw([500_870.0, 9_100_640.0, 290.0], -std::f32::consts::FRAC_PI_2, 1.5, 800.0, 4500.0),
        Op::TungguKamera,
    ];
    v.extend(zona(persegi(500_870.0, 9_100_680.0, 90.0, 80.0)));
    v.extend(isi("Jarak", "10"));
    v.extend([
        kw([500_880.0, 9_100_640.0, 285.0], -2.1, 0.9, 760.0, 3500.0),
        Op::TungguKamera,
        klik("Push Back"),
        tunggu_edit(),
        Op::Periksa("push back zona", |a| a.pf.galat.is_empty() && lereng_aman(a)),
        rakit(move |a| {
            let h = a.pf.hasil.clone().expect("pit");
            eprintln!("push back: {:+.0} m³ · {:?} · {:?}", h.vol.tot - v0, h.hasil.info, h.hasil.warn);
            vec![k(d("3 · PUSH BACK ONE WALL", "3 · PUSH BACK SATU DINDING"), d("Benches and road move together", "Bench dan jalan bergeser bersama"), &dw!("{} m³. Crests, toes and berms in the zone shift as one, so the design stays connected.", "{} m³. Crest, toe dan berm di zona bergeser bersama, jadi desainnya tetap menyambung.", ribu(h.vol.tot - v0)))]
        }),
        kw([500_880.0, 9_100_640.0, 285.0], -1.3, 0.95, 720.0, 7000.0),
        Op::TungguKamera,
        klik("Hapus zona"),
        rakit(sump4),
    ]);
    v
}

fn sump4(a: &mut App) -> Vec<Op> {
    let v0 = a.pf.hasil.as_ref().map_or(0.0, |h| h.vol.tot);
    let mut v = vec![
        k(d("4 · ADD A SUMP", "4 · TAMBAH SUMP"), d("Same command, inside a zone", "Perintah yang sama, di dalam zona"), d("Outline part of the floor and deepen again: 5 m lower, with its own ramp for the pump.", "Gambar sebagian lantai lalu perdalam lagi: 5 m lebih rendah, dengan ramp sendiri untuk pompa.")),
        kw([500_900.0, 9_100_615.0, 256.0], -std::f32::consts::FRAC_PI_2, 1.5, 420.0, 4500.0),
        Op::TungguKamera,
    ];
    v.extend(zona(persegi(500_900.0, 9_100_615.0, 60.0, 40.0)));
    v.extend(isi("Lantai sump min", "6"));
    v.push(rakit(|a| if a.pf.sump_jalan { Vec::new() } else { vec![klik("Jalan ke sump")] }));
    v.extend(isi("RL lantai baru", "250"));
    v.extend([
        klik("Perdalam"),
        tunggu_edit(),
        Op::Periksa("sump RL 250", |a| a.pf.galat.is_empty() && a.pf.hasil.as_ref().is_some_and(|h| (h.hasil.zmin - 250.0).abs() < 0.1)),
        rakit(move |a| {
            let h = a.pf.hasil.clone().expect("pit");
            eprintln!("sump: {:+.0} m³ · {:?} · {:?}", h.vol.tot - v0, h.hasil.info, h.hasil.warn);
            vec![k(d("4 · ADD A SUMP", "4 · TAMBAH SUMP"), d("From old lines to a new plan", "Dari garis lama ke rencana baru"), &dw!("Sump at RL 250, {} m³. Three edits, and every wall still follows the old bench geometry.", "Sump di RL 250, {} m³. Tiga kali edit, dan semua dinding tetap mengikuti geometri bench lama.", ribu(h.vol.tot - v0)))]
        }),
        kw([500_900.0, 9_100_615.0, 253.0], -1.0, 1.05, 440.0, 5500.0),
        Op::TungguKamera,
        kw(TENGAH, -1.7, 0.75, 850.0, 6000.0),
        Op::TungguKamera,
        klik("Hapus zona"),
        rakit(urat4),
    ]);
    v
}

/// garis urat → pit dari lantai ke atas
fn urat4(_: &mut App) -> Vec<Op> {
    let mut v = vec![
        k(d("5 · VEIN LINE TO PIT", "5 · GARIS URAT JADI PIT"), d("Bottom-up: start from the ore", "Bawah ke atas: mulai dari ore"), d("A new design this time. Remove the old pit, hide the ground, slice at RL 250 and trace the vein. That line is the only shape you draw.", "Kali ini desain baru. Keluarkan pit lama, sembunyikan topografi, sayat di RL 250, lalu ikuti uratnya. Hanya garis itu yang digambar.")),
    ];
    v.extend(gulir(40));
    v.extend([
        klik("Hapus hasil"),
        Op::Diam(300.0),
        Op::Periksa("hasil lama dihapus", |a| a.pf.hasil.is_none()),
        // selama pit impor masih termuat, block model 3D hanya menampilkan kotak pit itu
        Op::Klik(Sasaran::Di(BERKAS_LAMA.into(), 0.0, 0.1)),
        Op::Diam(300.0),
    ]);
    v.extend(gulir(-60));
    v.extend([
        klik("Hapus lapisan"),
        Op::Diam(200.0),
        Op::Periksa("pit lama dikeluarkan", |a| a.lapisan.iter().all(|l| l.nama != BERKAS_LAMA)),
        klik("+ Desain baru"),
        Op::Diam(500.0),
    ]);
    v.extend(gulir(14));
    v.extend([
        jalan(|a| {
            a.b3_semua();
            a.kotor = true;
        }),
        Op::Klik(Sasaran::Lapis("Topografi".into())),
        kw([TENGAH[0], TENGAH[1], 250.0], -std::f32::consts::FRAC_PI_2, 1.5, 820.0, 4200.0),
        Op::Klik(Sasaran::IsianKe("RL dasar".into(), 0, 16.0)),
        Op::Diam(200.0),
    ]);
    v.extend(isi("RL dasar", "250"));
    v.extend(isi("Sudut lereng bench", "60"));
    v.extend([
        klik("Gambar garis urat"),
        Op::Diam(300.0),
        klik_di(|a| Some(a.rect_3d.min + Vec2::new(25.0, 67.0))),
        Op::Periksa("tampilan disayat di RL dasar", |a| a.dga.sayat),
        Op::TungguKamera,
        Op::Diam(700.0),
    ]);
    for q in URAT {
        v.push(klik_di(move |a| a.layar3(q[0], q[1], 250.0)));
        v.push(Op::Diam(200.0));
    }
    v.extend([
        Op::Diam(300.0),
        Op::Tombol(Key::Enter),
        Op::Periksa("garis urat 5 titik di RL 250", |a| a.pit.as_ref().is_some_and(|p| p["base"]["src"].as_array().is_some_and(|s| s.len() == 5) && p["base"]["z"] == json!(250.0))),
        jalan(|a| (a.b3.on, a.kotor) = (false, true)),
        Op::Klik(Sasaran::Lapis("Topografi".into())),
        kw(TENGAH, 1.9, 0.8, 1000.0, 3500.0),
        jalan(|a| a.pf.sampai = Some(1e9)),
        klik("Buat pit"),
        tunggu_pit(),
        jalan(|a| a.ra.buka = false),
        rakit(gali4),
    ]);
    v
}

fn gali4(a: &mut App) -> Vec<Op> {
    let (Some((lo, hi)), Some(m), Some(h)) = (a.bibir(), a.mulut_jalan(), a.pf.hasil.clone()) else { return vec![Op::Periksa("pit tidak jadi", |_| false)] };
    eprintln!("urat: {:.0} m³ · bibir {:.1}–{:.1} · mulut jalan {m:?} · {:?}", h.vol.tot, lo[2], hi[2], h.hasil.warn);
    vec![
        Op::Periksa("pit urat tanpa peringatan", |a| a.peringatan() == 0 && lereng_aman(a)),
        Op::Periksa("ramp keluar di seperempat terendah bibir pit", |a| a.bibir().zip(a.mulut_jalan()).is_some_and(|((lo, hi), m)| m[2] < lo[2] + 0.25 * (hi[2] - lo[2]))),
        Op::Gali(hi[2], 250.0, 9000.0),
        kw([TENGAH[0], TENGAH[1], 295.0], 1.3, 0.9, 900.0, 9000.0),
        Op::TungguKamera,
        jalan(|a| (a.pf.sampai, a.kotor) = (None, true)),
        k(
            d("5 · VEIN LINE TO PIT", "5 · GARIS URAT JADI PIT"),
            d("The ramp finds the low side", "Ramp memilih sisi rendah"),
            &dw!("The rim runs from RL {:.0} to RL {:.0}. The ramp exits at RL {:.0}, on the low side of the topography, so loaded trucks climb less.", "Bibir pit ada di RL {:.0} sampai RL {:.0}. Ramp keluar di RL {:.0}, di sisi rendah topografi, supaya tanjakan truk bermuatan lebih pendek.", lo[2], hi[2], m[2]),
        ),
        kw([m[0], m[1], m[2] - 15.0], 1.35, 0.75, 450.0, 6500.0),
        Op::TungguKamera,
        Op::Ke(di(move |a| a.layar3(m[0], m[1], m[2]))),
        Op::Diam(1500.0),
        rakit(batas_topo4),
    ]
}

/// batas di permukaan → pit dari atas ke bawah → ramp di dalam vs di luar batas
fn batas_topo4(_: &mut App) -> Vec<Op> {
    let mut v = vec![
        k(d("6 · RAMP INSIDE OR OUTSIDE?", "6 · RAMP DI DALAM ATAU DI LUAR?"), d("Top-down: start from a surface limit", "Atas ke bawah: mulai dari batas permukaan"), d("Now the limit is on the surface. Click its corners on the topography and the pit is built downward from there.", "Sekarang batasnya ada di permukaan. Klik sudut-sudutnya di topografi, lalu pit dibangun turun dari situ.")),
        klik("+ Desain baru"),
        Op::Diam(400.0),
    ];
    v.extend(gulir(14));
    v.extend([klik("Batas topo"), Op::Diam(300.0)]);
    v.extend(isi("RL acuan bench", "330"));
    v.extend([Op::Klik(Sasaran::IsianKe("RL bawah galian".into(), 0, 16.0)), Op::Diam(200.0)]);
    v.extend(isi("RL bawah galian", "310"));
    v.push(Op::Periksa("RL bawah galian 310", |a| a.prm_f("pZmin") == Some(310.0)));
    v.extend([kw(TENGAH, -std::f32::consts::FRAC_PI_2, 1.5, 800.0, 4000.0), Op::TungguKamera, klik("Gambar poligon"), Op::Diam(300.0)]);
    for p in batas4() {
        v.push(klik_di(move |a| a.layar_muka(p[0], p[1])));
        v.push(Op::Diam(200.0));
    }
    v.extend([
        Op::Diam(300.0),
        Op::Tombol(Key::Enter),
        Op::Diam(200.0),
        Op::Periksa("poligon batas topo", |a| a.pit.as_ref().is_some_and(|p| p["base"]["mode"] == "topo" && p["base"]["kind"] == "poly")),
        klik("Buat pit"),
        tunggu_pit(),
        jalan(|a| a.ra.buka = false),
        kw([TENGAH[0], TENGAH[1], 310.0], -2.1, 0.85, 560.0, 6000.0),
        Op::TungguKamera,
        k(d("6 · RAMP INSIDE OR OUTSIDE?", "6 · RAMP DI DALAM ATAU DI LUAR?"), d("The ramp takes floor space", "Ramp memakan ruang lantai"), d("Cut inside the limit, the ramp narrows the floor. Ask for a comparison with the ramp pushed outside.", "Bila dipotong ke dalam batas, ramp menyempitkan lantai. Minta pembanding dengan ramp didorong ke luar.")),
        rakit(|_| vec![klik(&format!("{} ▾", t("Desain")))]),
        Op::Diam(500.0),
        klik("↝ Bandingkan ramp di luar poligon…"),
        Op::Tunggu(Box::new(|a| a.ro.banding().is_some() || !a.ro.galat.is_empty()), 900_000.0),
        rakit(ramp4),
    ]);
    v
}

fn ramp4(a: &mut App) -> Vec<Op> {
    let Some(b) = a.ro.banding() else { return vec![Op::Periksa("pembanding ramp", |_| false)] };
    let (i, o, out) = (b.dalam, b.luar, b.keluar);
    eprintln!("ramp: dalam {i:?} luar {o:?} keluar {out:.1} saran {:?}", b.saran());
    // sarannya peka pada bentuk batas: naskah mengikuti kata aplikasi, bukan memaksakan satu jawaban
    let pakai = b.saran() == ps_core::desain::ramp_luar::Saran::Pakai;
    let mut v = vec![
        Op::Periksa("kedua ramp sampai ke lantai", |a| a.ro.banding().is_some_and(|b| b.dalam.buntu.is_none() && b.luar.buntu.is_none())),
        k(
            d("6 · RAMP INSIDE OR OUTSIDE?", "6 · RAMP DI DALAM ATAU DI LUAR?"),
            d("Both designs, side by side", "Dua desain, berdampingan"),
            &dw!("Ramp outside: floor {} → {} m² at RL {}. The price: {} m³ more digging and up to {} m beyond the limit.", "Ramp di luar: lantai {} → {} m² di RL {}. Harganya: galian bertambah {} m³ dan keluar batas sampai {} m.", angka(i.luas_lantai, 0), angka(o.luas_lantai, 0), angka(o.z_lantai, 0), angka(o.vol - i.vol, 0), angka(out, 0)),
        ),
        Op::Ke(crate::naskah::teks("Luas lantai")),
        Op::Diam(2500.0),
        Op::Ke(crate::naskah::teks("Volume galian")),
        Op::Diam(2500.0),
    ];
    if pakai {
        v.extend([
            klik("✓ Pakai ramp di luar"),
            Op::Tunggu(Box::new(|a| a.pf.hasil.is_some() && a.pf.jalan.is_none()), 900_000.0),
            Op::Periksa("ramp luar dipakai tanpa peringatan", |a| a.pf.galat.is_empty() && a.pf.hasil.is_some() && a.peringatan() == 0),
        ]);
    }
    v.extend([
        jalan(|a| (a.ro.buka, a.ra.buka) = (false, false)),
        kw([TENGAH[0], TENGAH[1], 310.0], -1.2, 0.85, 560.0, 7000.0),
        Op::TungguKamera,
        k(d(B4[0], B4[1]), d("The engineer decides, the software drafts", "Engineer memutuskan, software menggambar"), d("Bottom-up, top-down, or from an old pit: each edit takes one input and shows its cost. Final checks on geotechnics and permits stay with you.", "Dari bawah, dari atas, atau dari pit lama: tiap edit cukup satu masukan dan langsung terlihat biayanya. Pemeriksaan akhir geoteknik dan izin tetap di tangan Anda.")),
        kw(TENGAH, -0.6, 0.7, 850.0, 9000.0),
        Op::TungguKamera,
        Op::Diam(500.0),
    ]);
    v
}

/// Uji klik (bukan video) fitur 0.9.5: `PITSTUDIO_NASKAH=uji_celah` → jalan ke-2/ke-3 per area, overall slope, Bangun ulang bench.
fn uji_celah() -> Vec<Op> {
    fn rx(a: &App) -> usize {
        a.pit.as_ref().and_then(|p| p["base"]["rx"].as_array().map(Vec::len)).unwrap_or(0)
    }
    let tarik = |p: [f64; 2], q: [f64; 2]| {
        vec![
            klik("✚ Jalan berikutnya"),
            Op::Diam(300.0),
            klik_di(move |a| a.layar_muka(p[0], p[1])),
            Op::Diam(700.0),
            klik_di(move |a| a.layar_muka(q[0], q[1])),
            Op::Diam(700.0),
        ]
    };
    let mut v = vec![klik("Pit final"), Op::Diam(300.0), Op::Klik(Sasaran::Teks("Hapus hasil".into(), 0)), Op::Diam(300.0), kw(TENGAH, -std::f32::consts::FRAC_PI_2, 1.5, 1000.0, 300.0), Op::TungguKamera];
    v.extend(tarik([500_700.0, 9_100_700.0], [500_780.0, 9_100_740.0]));
    v.push(Op::Periksa("jalan A2 tersimpan", |a| rx(a) == 1));
    v.extend(tarik([500_960.0, 9_100_480.0], [500_900.0, 9_100_450.0]));
    v.push(Op::Periksa("jalan A3 tersimpan", |a| rx(a) == 2));
    v.extend([
        klik("⇄ Balik"),
        Op::Diam(300.0),
        Op::Periksa("jalan A2 dibalik", |a| a.pit.as_ref().is_some_and(|p| p["base"]["rx"][0]["flip"] == true)),
        klik("⇄ Balik"),
        Op::Diam(300.0),
        Op::Klik(Sasaran::Teks("✕".into(), 1)),
        Op::Diam(300.0),
        Op::Periksa("jalan A3 terhapus", |a| rx(a) == 1),
        klik("Buat pit"),
        Op::Diam(300.0),
        tunggu_pit(),
        jalan(|a| eprintln!("dua jalan: {:?}", a.pf.hasil.as_ref().map(|h| h.hasil.warn.clone()))),
        // dua mulut jalan di bibir pit yang berjauhan
        Op::Periksa("pit punya dua jalan", |a| {
            let Some(h) = a.pf.hasil.as_ref() else { return false };
            let atas = |s: &ps_core::desain::Str| s.pts.iter().copied().max_by(|a, b| a[2].total_cmp(&b[2]));
            let m: Vec<[f64; 3]> = h.hasil.s.iter().filter(|s| s.t == "road").filter_map(atas).filter(|p| p[2] > 300.0).collect();
            m.iter().any(|p| m.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > 100.0))
        }),
        Op::Periksa("overall slope dihitung", |a| a.pf.hasil.as_ref().is_some_and(|h| h.lereng_total().is_some())),
        // sisanya diuji pada pit satu jalan yang rapi
        jalan(|a| a.ra.buka = false),
        Op::Klik(Sasaran::Teks("✕".into(), 0)),
        Op::Diam(300.0),
        Op::Periksa("jalan A2 terhapus", |a| rx(a) == 0),
        klik("Buat pit"),
        Op::Diam(300.0),
        tunggu_pit(),
        rakit(uji_bench),
    ]);
    v
}
fn uji_bench(a: &mut App) -> Vec<Op> {
    let Some(h) = a.pf.hasil.clone() else { return Vec::new() };
    let l: Vec<Vec<[f64; 3]>> = h.hasil.s.iter().map(|q| q.pts.clone()).collect();
    let b = ps_core::desain::edit::daftar_bench(&l);
    // titik paling utara dari string bench tertutup di tengah tinggi pit
    let Some(p) = b.get(b.len() / 2).and_then(|x| l[x.0].iter().copied().max_by(|a, b| a[1].total_cmp(&b[1]))) else { return vec![Op::Periksa("string bench ada", |_| false)] };
    let v0 = h.vol.tot;
    let mut v = vec![kw(p, -std::f32::consts::FRAC_PI_2, 1.5, 160.0, 300.0), Op::TungguKamera];
    v.push(jalan(|a| a.ra.buka = false));
    v.extend(gulir(-40));
    v.extend([
        klik("Edit pit"),
        Op::Diam(500.0),
        klik("✎ Edit titik"),
        Op::Diam(400.0),
        klik("Titik"),
        Op::Diam(300.0),
        klik_di(move |a| a.layar3(p[0], p[1], p[2])),
        Op::Diam(400.0),
        rakit(move |a| {
            let (Some(q), Some(r)) = (a.layar3(p[0], p[1], p[2]), a.layar3(p[0], p[1] + 8.0, p[2])) else { return vec![Op::Periksa("titik tampak", |_| false)] };
            vec![Op::Seret(vec![q, r], 200.0, PointerButton::Primary)]
        }),
        Op::Diam(400.0),
        Op::Periksa("titik bergeser", |a| a.et.ubah),
        klik("Bangun ulang bench"),
        Op::Diam(400.0),
        tunggu_pit(),
        rakit(move |a| {
            let v1 = a.pf.hasil.as_ref().map_or(0.0, |h| h.vol.tot);
            eprintln!("bangun ulang bench: {v0:.0} → {v1:.0} m³ · {:?} · {}", a.pf.hasil.as_ref().map(|h| h.hasil.info.clone()), a.pesan);
            vec![if (v1 - v0).abs() > 50.0 { Op::Periksa("volume berubah", |a| a.pf.galat.is_empty()) } else { Op::Periksa("volume berubah", |_| false) }]
        }),
    ]);
    v
}
