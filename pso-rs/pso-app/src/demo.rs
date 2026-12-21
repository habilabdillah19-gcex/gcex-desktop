//! Demo terpandu (port `DEMO_LANGKAH` HTML, 21 langkah): proyek, block model, permukaan, ekonomi, lereng, wilayah, mode,
//! optimasi, tabel, kandidat, NPV, peta, penampang, 3D, ekspor, .mdl, Lengkapi grid, block model konseptual, tampilan, selesai.
//! Versi native memakai model sintetis bawaan (fiktif) — tidak butuh berkas `.owproj` pengguna. Animasi kamera / putar 3D
//! dan aksi bertahap dijalankan per bingkai oleh `demo_animasi` menurut waktu langkah (dikali laju).
use crate::*;
use eframe::egui::{self, RichText};
use pso_core::bm::{bangun_bm, DomBm, EPar, Konsep};
use pso_core::buat::{model_dari_csv, Nilai, PetaKolom};
use pso_core::ekspor::{bangun_mdl, fmt_fixed};
use pso_core::mdl::mdl_ke_tabel;
use pso_core::model::Grid;
use pso_core::sesi::fmt_id;
use pso_core::tabel::baca_csv;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::Instant;

pub struct Demo {
    pub langkah: usize, pub mulai: Instant, pub jeda: bool, pub laju: f64, pub masuk: bool,
    pub tema_awal: tema::Tema, pub bhs_awal: Bahasa, pub latar_awal: tema::Latar,
    /// teks penjelasan langkah aktif (ID, EN)
    pub teks: (String, String),
    /// aksi bertahap yang sudah dijalankan pada langkah aktif
    pub fase: usize,
    /// waktu langkah yang sudah berlalu (detik, sudah dikali laju)
    pub t: f64,
    /// awal & tujuan animasi kamera
    pub anim: Option<Anim>,
    /// catatan hasil tiap langkah (diuji)
    pub hasil: BTreeMap<String, Value>,
    pub riwayat: Vec<usize>,
}

#[derive(Clone, Copy)]
pub enum Anim { Peta([f64; 3], [f64; 3], f64, f64), Pen([f64; 3], [f64; 3], f64, f64), Putar(f64, f64, f64, f64, f64) }

pub struct Langkah { pub id: &'static str, pub en: &'static str, pub detik: f64 }
pub const LANGKAH: [Langkah; 21] = [
    Langkah { id: "Selamat datang", en: "Welcome", detik: 4.5 },
    Langkah { id: "Proyek", en: "Project", detik: 4.0 },
    Langkah { id: "Block model", en: "Block model", detik: 5.0 },
    Langkah { id: "Permukaan", en: "Surfaces", detik: 5.0 },
    Langkah { id: "Ekonomi", en: "Economics", detik: 5.0 },
    Langkah { id: "Lereng", en: "Slopes", detik: 4.5 },
    Langkah { id: "Wilayah", en: "Area", detik: 6.0 },
    Langkah { id: "Mode optimasi", en: "Optimization mode", detik: 4.5 },
    Langkah { id: "Jalankan optimasi", en: "Run optimization", detik: 4.5 },
    Langkah { id: "Tabel hasil", en: "Results table", detik: 4.5 },
    Langkah { id: "Kandidat lantai", en: "Floor candidates", detik: 4.5 },
    Langkah { id: "NPV & sensitivitas", en: "NPV & sensitivity", detik: 7.5 },
    Langkah { id: "Peta denah", en: "Plan map", detik: 6.0 },
    Langkah { id: "Penampang", en: "Section", detik: 6.5 },
    Langkah { id: "Tampilan 3D", en: "3D view", detik: 7.5 },
    Langkah { id: "Ekspor ke Surpac", en: "Export to Surpac", detik: 4.5 },
    Langkah { id: "Block model .mdl", en: ".mdl block model", detik: 6.0 },
    Langkah { id: "Lengkapi grid", en: "Complete the grid", detik: 6.0 },
    Langkah { id: "Block model konseptual", en: "Conceptual block model", detik: 6.0 },
    Langkah { id: "Tampilan", en: "Display", detik: 13.0 },
    Langkah { id: "Selesai", en: "Finished", detik: 4.0 },
];

/// Kadar model mini fiktif (`demoKadarMini` HTML).
fn kadar_mini(x: f64, y: f64, z: f64) -> f64 { (3.0 - 0.1 * ((x - 1120.0) * 0.8 + (z - 170.0) * 0.45).abs()).max(0.0) * if y < 2100.0 { 1.0 } else { 0.6 } }
fn r3(v: f64) -> f64 { fmt_fixed(v, 3).parse().unwrap_or(0.0) }
/// Model mini 24×20×12 fiktif (`demoMiniModel` HTML).
pub fn model_mini() -> Grid {
    let (nx, ny, nz, dx, dy, dz, x0, y0, z0) = (24usize, 20usize, 12usize, 10.0, 10.0, 10.0, 1000.0, 2000.0, 100.0);
    let c = nx * ny;
    let mut grade = vec![0f32; c * nz];
    for k in 0..nz { for j in 0..ny { for i in 0..nx {
        grade[i + nx * j + c * k] = r3(kadar_mini(x0 + (i as f64 + 0.5) * dx, y0 + (j as f64 + 0.5) * dy, z0 + (k as f64 + 0.5) * dz)) as f32;
    } } }
    Grid { nx, ny, nz, dx, dy, dz, x0, y0, z0, grade, topo: vec![z0 + nz as f64 * dz - 5.0; c], ..Default::default() }
}
fn sr_sat(s: &str) -> &'static str { if s == "bcmt" { "bcm/t" } else { "t/t" } }
fn lerp(a: f64, b: f64, e: f64) -> f64 { a + (b - a) * e }
fn mulus(e: f64) -> f64 { let e = e.clamp(0.0, 1.0); e * e * (3.0 - 2.0 * e) }

impl App {
    pub fn mulai_demo(&mut self, _ctx: &egui::Context) {
        if self.demo.is_some() { return; }
        if self.sibuk() { self.s.set_status("Tunggu optimasi yang sedang berjalan selesai sebelum memulai demo.", Jenis::Galat); return; }
        self.presentasi = false; self.kiri = true; self.kanan = true;
        self.demo = Some(Demo { langkah: 0, mulai: Instant::now(), jeda: false, laju: 1.0, masuk: false, tema_awal: self.tema, bhs_awal: self.bhs, latar_awal: self.latar,
            teks: Default::default(), fase: 0, t: 0.0, anim: None, hasil: BTreeMap::new(), riwayat: vec![] });
        self.s.catat("Demo terpandu dimulai (model sintetis fiktif).");
    }
    pub fn demo_selesai(&mut self) {
        if let Some(d) = self.demo.take() {
            self.s.catat(format!("Demo terpandu {} ({} dari {} langkah).", if d.langkah + 1 >= LANGKAH.len() { "selesai" } else { "dihentikan" }, d.riwayat.len(), LANGKAH.len()));
            self.demo_terakhir = Some(d.hasil);
        }
    }
    fn dk(&mut self, id: String, en: String) { if let Some(d) = &mut self.demo { d.teks = (id, en); } }
    fn dh(&mut self, k: &str, v: Value) { if let Some(d) = &mut self.demo { d.hasil.insert(k.into(), v); } }
    fn pilih_grup_demo(&mut self, g: &str, butir: Option<&str>) {
        self.grup = g.into(); self.simpul = format!("grup:{g}"); self.kanan = true; self.tab_kanan = TabKanan::Prop;
        self.fokus_butir = butir.map(String::from);
    }

    /// Kotak shell terpilih di denah: (x1, x2, y1, y2).
    fn kotak_shell(&self) -> Option<[f64; 4]> {
        let (m, h) = (self.s.model.as_ref()?, self.s.hasil.as_ref()?);
        let sh = h.k.shell.get(self.s.shell_pilih.max(0) as usize)?;
        let c = m.nx * m.ny;
        let (mut a, mut b, mut cc, mut d) = (usize::MAX, 0, usize::MAX, 0);
        for q in 0..sh.mask.len() { if sh.mask[q] != 0 { let r = q % c; let (i, j) = (r % m.nx, r / m.nx); a = a.min(i); b = b.max(i); cc = cc.min(j); d = d.max(j); } }
        (a != usize::MAX).then(|| [m.x0 + a as f64 * m.dx, m.x0 + (b + 1) as f64 * m.dx, m.y0 + cc as f64 * m.dy, m.y0 + (d + 1) as f64 * m.dy])
    }
    /// Kamera peta yang membingkai kotak (isi = bagian layar).
    fn kam_kotak(&self, k: [f64; 4], isi: f64) -> [f64; 3] {
        let m = self.s.model.as_ref().unwrap();
        let (lx, ly) = (m.nx as f64 * m.dx, m.ny as f64 * m.dy);
        let z = (isi * (lx / (k[1] - k[0]).max(m.dx)).min(ly / (k[3] - k[2]).max(m.dy))).clamp(1.0, 20.0);
        [z, (k[0] + k[1]) / 2.0, (k[2] + k[3]) / 2.0]
    }
    fn kam_peta_kini(&self) -> [f64; 3] {
        let m = self.s.model.as_ref().unwrap();
        [self.kam_peta.z, self.kam_peta.cx.unwrap_or(m.x0 + m.nx as f64 * m.dx / 2.0), self.kam_peta.cy.unwrap_or(m.y0 + m.ny as f64 * m.dy / 2.0)]
    }
    /// Penampang lewat titik tengah shell (`demoPosisiShell`) + kamera ke profil shell.
    fn demo_posisi_shell(&mut self) -> Option<[f64; 3]> {
        let (m, h) = (self.s.model.clone()?, self.s.hasil.as_ref()?);
        let sh = h.k.shell.get(self.s.shell_pilih.max(0) as usize)?;
        let c = m.nx * m.ny;
        let (mut s, mut n) = (0usize, 0usize);
        for q in 0..sh.mask.len() { if sh.mask[q] != 0 { let r = q % c; s += if self.arah_ew { r / m.nx } else { r % m.nx }; n += 1; } }
        if n == 0 { return None; }
        self.posisi = ((s as f64 / n as f64).round() as usize).min(self.maks_posisi());
        let (mut a, mut b, mut kz0, mut kz1) = (usize::MAX, 0, usize::MAX, 0);
        for q in 0..sh.mask.len() { if sh.mask[q] != 0 { let r = q % c; let (i, j, k) = (r % m.nx, r / m.nx, q / c);
            let (p, hh) = if self.arah_ew { (j, i) } else { (i, j) };
            if p == self.posisi { a = a.min(hh); b = b.max(hh); kz0 = kz0.min(k); kz1 = kz1.max(k); } } }
        if a == usize::MAX { return None; }
        let nh = if self.arah_ew { m.nx } else { m.ny } as f64;
        let u = (a + b + 1) as f64 / 2.0 / nh;
        let v = ((kz0 + kz1 + 1) as f64 / 2.0 / m.nz as f64).clamp(0.0, 1.0);
        let z = (0.8 * nh / (b - a + 1) as f64).clamp(1.0, 6.0);
        Some([z, u, v])
    }

    /// Aksi saat masuk langkah `i`. Mengembalikan false bila langkah dilewati.
    fn demo_masuk(&mut self, ctx: &egui::Context, i: usize) -> bool {
        let n = self.s.n();
        match i {
            0 => {
                self.baru_proyek(); self.vp = Vp::Bagi; self.tab_kanan = TabKanan::Prop;
                self.s.nilai.insert("namaProyek".into(), json!("Demo fiktif"));
                self.dk("Demo menjalankan alur lengkap dengan model sintetis fiktif: data, parameter, optimasi, lalu membaca hasil. Esc atau Berhenti menghentikan demo kapan saja; tombol + / − mengatur kecepatan.".into(),
                    "The demo runs the full workflow on a fictitious synthetic model: data, parameters, optimization, then reading the results. Esc or Stop ends the demo at any time; the + / − buttons set the pace.".into());
            }
            1 => {
                self.pilih_grup_demo("Proyek", Some("namaProyek")); self.simpul = "proyek".into();
                self.dk("Nama proyek tampil di bilah judul dan project tree, dan menjadi nama berkas .owproj saat disimpan. Proyek menyimpan parameter, berkas masukan asli, wilayah dan hasil.".into(),
                    "The project name appears in the title bar and the project tree, and becomes the .owproj file name when saved. A project stores parameters, the original input files, the area and the results.".into());
            }
            2 => {
                self.pilih_grup_demo("Block model", Some("sumber"));
                let _ = self.s.bangun_model(&|_, _| {}); self.cache3 = None;
                let Some(m) = self.s.model.as_ref() else { self.dk("Model tidak terbentuk.".into(), "The model was not built.".into()); return true };
                let isi = (0..m.nx * m.ny * m.nz).filter(|&q| if m.dom.is_empty() { m.frac.as_ref().map_or(m.grade[q] > 0.0, |f| f[q] > 0.0) } else { m.dom.iter().any(|d| d.frac.as_ref().map_or(d.grade[q] > 0.0, |f| f[q] > 0.0)) }).count();
                let (nx, ny, nz, dx, dy, dz) = (m.nx, m.ny, m.nz, m.dx, m.dy, m.dz);
                self.dh("model", json!([nx, ny, nz]));
                let src = match n.s("sumber").as_str() { "csv" => ("block model CSV", "block model CSV"), "proyek" => ("data bor + wireframe", "drillholes + wireframes"), _ => ("model sintetis", "synthetic model") };
                self.dk(format!("Sumber: {}. Model dibangun: {nx} × {ny} × {nz} blok {} × {} × {} m, {} blok berisi ore.", src.0, fmt_id(dx, 1), fmt_id(dy, 1), fmt_id(dz, 1), fmt_id(isi as f64, 0)),
                    format!("Source: {}. Model built: {nx} × {ny} × {nz} blocks {} × {} × {} m, {} blocks contain ore.", src.1, fmt_id(dx, 1), fmt_id(dy, 1), fmt_id(dz, 1), fmt_id(isi as f64, 0)));
            }
            3 => {
                self.pilih_grup_demo("Permukaan", Some("modeTopo"));
                self.dk(format!("Topografi: {}. Pit eksisting / pit final acuan: {}. Blok di atas topografi tidak dihitung; blok di dalam pit eksisting dianggap sudah tergali.", n.s("modeTopo"), n.s("modePit")),
                    format!("Topography: {}. Existing pit / reference final pit: {}. Blocks above the topography are ignored; blocks inside the existing pit count as already mined.", n.s("modeTopo"), n.s("modePit")));
            }
            4 => {
                self.pilih_grup_demo("Ekonomi", Some("harga"));
                let co = if n.s("modeCutoff") == "manual" { fmt_id(n.f("cutoff"), 2) } else { "otomatis".into() };
                self.dk(format!("Harga {} USD/{}, recovery {} %, biaya proses {} USD/t ore, tambang {} / {} USD/t, cut-off {co}. Blok bernilai positif menarik shell, blok waste menahannya.", fmt_id(n.f("harga"), 0), n.s("satHarga"), fmt_id(n.f("recovery"), 1), fmt_id(n.f("biayaProses"), 2), fmt_id(n.f("biayaTambangOre"), 2), fmt_id(n.f("biayaTambangWaste"), 2)),
                    format!("Price {} USD/{}, recovery {} %, processing cost {} USD/t ore, mining {} / {} USD/t, cut-off {}. Positive-value blocks pull the shell out, waste blocks hold it back.", fmt_id(n.f("harga"), 0), n.s("satHarga"), fmt_id(n.f("recovery"), 1), fmt_id(n.f("biayaProses"), 2), fmt_id(n.f("biayaTambangOre"), 2), fmt_id(n.f("biayaTambangWaste"), 2), if co == "otomatis" { "automatic".into() } else { co.clone() }));
            }
            5 => {
                let glob = n.s("modeLereng") == "global";
                self.pilih_grup_demo("Lereng", Some(if glob { "sudut" } else { "sektor" }));
                let s = if glob { format!("{}°", fmt_id(n.f("sudut"), 0)) } else { format!("per sektor ({})", n.s("sektor")) };
                self.dk(format!("Sudut lereng {s} membentuk pola precedence (kedalaman pola {} level): untuk menggali satu blok, blok di atasnya dalam kerucut lereng ikut tergali.", n.s("levelPola")),
                    format!("The slope angle {s} forms the precedence pattern (pattern depth {} levels): to mine one block, the blocks above it inside the slope cone are mined too.", n.s("levelPola")));
            }
            6 => {
                self.vp = Vp::Peta;
                // poligon wilayah demo: segi-6 di tengah model (fiktif), seolah didigitasi
                if let Some(m) = self.s.model.clone() {
                    let (cx, cy, rx, ry) = (m.x0 + m.nx as f64 * m.dx / 2.0, m.y0 + m.ny as f64 * m.dy / 2.0, m.nx as f64 * m.dx * 0.42, m.ny as f64 * m.dy * 0.42);
                    let p: Vec<[f64; 2]> = (0..6).map(|k| { let a = k as f64 * std::f64::consts::PI / 3.0 + 0.3; [cx + rx * a.cos(), cy + ry * a.sin()] }).collect();
                    let ok = self.s.set_wilayah_poligon(p).is_ok();
                    self.s.model_kotor(); self.cache3 = None;
                    self.dh("wilayah", json!(ok));
                    if let Some(k) = self.s.bbox_wilayah() { let tuju = self.kam_kotak([k.x1, k.x2, k.y1, k.y2], 0.8); self.mulai_anim(Anim::Peta(self.kam_peta_kini(), tuju, 0.5, 1.8)); }
                }
                self.dk("Perluasan dibatasi ke wilayah poligon (garis ungu). Wilayah dibuat dengan tombol Poligon (digitasi titik di peta), Wilayah (seret persegi), atau impor poligon STR. Demo membuat segi enam fiktif di tengah model.".into(),
                    "Expansion is limited to the polygon area (purple line). An area is made with the Polygon button (digitize points on the map), Area (drag a rectangle), or by importing an STR polygon. The demo draws a fictitious hexagon in the middle of the model.".into());
            }
            7 => {
                self.vp = Vp::Bagi; self.pilih_grup_demo("Mode optimasi", Some("mode"));
                let (id, en) = match n.s("mode").as_str() {
                    "pushback" => (format!("Pushback dengan lantai minimum: pit eksisting dianggap sudah tergali; setiap RL dicoba sebagai lantai baru selebar minimal {} m dengan stripping ratio di bawah {} {}.", fmt_id(n.f("lebarLantai"), 0), fmt_id(n.f("srMaks"), 1), sr_sat(&n.s("srSatuan"))),
                        format!("Pushback with minimum floor: the existing pit counts as mined; every RL is tried as a new floor at least {} m wide with a stripping ratio below {} {}.", fmt_id(n.f("lebarLantai"), 0), fmt_id(n.f("srMaks"), 1), sr_sat(&n.s("srSatuan")))),
                    "bersarang" => (format!("Shell bersarang: optimasi diulang pada revenue factor {}; hasilnya shell yang saling bersarang.", n.s("rf")), format!("Nested shells: the optimization is repeated at revenue factors {}; the result is a set of nested shells.", n.s("rf"))),
                    _ => ("Ultimate pit: satu shell optimal pada harga yang diisi.".into(), "Ultimate pit: one optimal shell at the price entered.".into()),
                };
                self.dk(id, en);
            }
            8 => {
                self.dk("Mesin max-closure (potongan minimum / min-cut) menghitung shell optimal. Model besar butuh beberapa menit; kemajuan tampil di bilah status.".into(),
                    "The max-closure engine (minimum cut) computes the optimal shell. Large models take a few minutes; progress shows in the status bar.".into());
                self.jalankan(ctx);
                if let Some(d) = &mut self.demo { d.fase = 0; }
            }
            9 => {
                self.kanan = true; self.tab_kanan = TabKanan::Data;
                self.dk("Tab Data merangkum tiap shell: tonase total & ore, kadar, logam, stripping ratio, dan nilai. Klik baris untuk memilih shell.".into(),
                    "The Data tab summarises each shell: total & ore tonnage, grade, metal, stripping ratio and value. Click a row to select a shell.".into());
            }
            10 => {
                let nk = self.s.hasil.as_ref().map_or(0, |h| h.k.kandidat.len());
                if nk == 0 { return false; }
                self.tab_kanan = TabKanan::Data;
                self.dk("Pada pushback, tabel kandidat mencantumkan RL lantai, luas, tonase, SR dan nilai tiap kandidat; kandidat terbaik menjadi shell pushback.".into(),
                    "For a pushback, the candidate table lists the floor RL, area, tonnage, SR and value of each candidate; the best candidate becomes the pushback shell.".into());
            }
            11 => {
                self.vp = Vp::Grafik;
                self.dh("npv", json!(self.s.npv.as_ref().is_some_and(|v| !v.is_empty())));
                self.dk("Grafik shell memperlihatkan ore / waste dan nilai tiap shell; klik batang untuk memilih. Lalu tab Sensitivitas NPV menunjukkan pengaruh harga, biaya, diskonto dan kapasitas. Kapasitas dan diskonto diubah di Jadwal & NPV tanpa menjalankan ulang optimasi.".into(),
                    "The shell chart shows ore / waste and value per shell; click a bar to select it. Then the NPV sensitivity tab shows the effect of price, costs, discount rate and capacity. Capacity and discount rate are changed under Schedule & NPV without re-running the optimization.".into());
            }
            12 => {
                self.vp = Vp::Peta; self.lap = Lapisan::Shell;
                if let Some(k) = self.kotak_shell() { let tuju = self.kam_kotak(k, 0.75); self.mulai_anim(Anim::Peta(self.kam_peta_kini(), tuju, 0.4, 1.8)); }
                self.dk("Peta menampilkan shell di atas topografi; garis kuning = crest shell terpilih. Putar roda tetikus untuk zoom, klik ganda untuk kembali ke seluruh model.".into(),
                    "The map shows the shell over the topography; the yellow line is the crest of the selected shell. Turn the mouse wheel to zoom, double-click to return to the whole model.".into());
            }
            13 => {
                self.vp = Vp::Penampang;
                if let Some(t) = self.demo_posisi_shell() { self.dh("posisi", json!(self.posisi)); let a = [self.kam_pen.z, self.kam_pen.u, self.kam_pen.v]; self.mulai_anim(Anim::Pen(a, t, 0.6, 1.8)); }
                self.dk("Penampang memotong model melalui tengah shell: profil shell (blok tergali), topografi dan blok ore yang tersisa.".into(),
                    "The section cuts the model through the middle of the shell: shell profile (mined blocks), topography and the remaining ore blocks.".into());
            }
            14 => {
                self.vp = Vp::D3; self.l3_topo = true; self.l3_shell = true; self.cache3 = None;
                let k = (self.kam3.yaw, self.kam3.pitch, self.kam3.jarak);
                self.mulai_anim(Anim::Putar(k.0, k.1, k.2, 0.5, 5.0));
                self.dk("Tampilan 3D memperlihatkan shell, blok ore di dalamnya, topografi, pit eksisting, wireframe dan sampel bor. Seret untuk memutar, roda untuk zoom, klik ganda untuk pandangan awal.".into(),
                    "The 3D view shows the shell, the ore blocks inside it, the topography, the existing pit, wireframes and drillhole samples. Drag to rotate, wheel to zoom, double-click for the home view.".into());
            }
            15 => {
                self.vp = Vp::Bagi; self.kanan = true; self.tab_kanan = TabKanan::Data;
                let t = aksi::tanggal_sekarang();
                let n_str = self.s.ekspor_str(&t).map_or(0, |v| v.len());
                let n_out = self.s.ekspor_outline(&t).map_or(0, |v| v.len());
                self.dh("ekspor", json!([n_str, n_out]));
                self.dk("Permukaan shell (STR + DTM), outline crest & lantai (STR), blok tergali, block model .mdl dan ringkasan (CSV) diekspor dari tab Data atau menu Berkas → Ekspor. (Demo menyiapkan berkasnya di memori saja; tidak ada berkas yang ditulis.)".into(),
                    "The shell surface (STR + DTM), crest & floor outline (STR), mined blocks, the .mdl block model and the summary (CSV) are exported from the Data tab or File → Export. (The demo prepares the files in memory only; nothing is written.)".into());
            }
            16 => {
                let mm = model_mini();
                let (_, u8, n_eks) = bangun_mdl(&mm, &[], -1, "Demo fiktif", 2.5);
                match mdl_ke_tabel(&u8, "demo_fiktif.mdl", 2_000_000) {
                    Ok(t) => {
                        self.dh("mdl", json!({"nEkspor": n_eks, "nImpor": t.n, "blok": t.blok, "atribut": t.atribut}));
                        self.dk(format!("Model mini fiktif {}×{}×{} blok ditulis ke .mdl ({} blok), lalu dibaca kembali dengan pembaca yang sama: {} blok beraturan {}×{}×{} m. Pada proyek Anda: Berkas → Impor → Block model (CSV / .mdl), lalu pilih kolom kadar dan densitas.", mm.nx, mm.ny, mm.nz, fmt_id(n_eks as f64, 0), fmt_id(t.n as f64, 0), t.blok[0], t.blok[1], t.blok[2]),
                            format!("A fictitious {}×{}×{} mini model was written to .mdl ({} blocks) and read back with the same reader: {} regular blocks of {}×{}×{} m. In your project: File → Import → Block model (CSV / .mdl), then pick the grade and density columns.", mm.nx, mm.ny, mm.nz, fmt_id(n_eks as f64, 0), fmt_id(t.n as f64, 0), t.blok[0], t.blok[1], t.blok[2]));
                        if let Some(d) = &mut self.demo { d.hasil.insert("_mdl_teks".into(), json!(t.teks)); }
                    }
                    Err(e) => self.dk(format!(".mdl demo gagal: {e}"), format!(".mdl demo failed: {e}")),
                }
            }
            17 => {
                self.pilih_grup_demo("Block model", Some("lengkapi"));
                let teks = self.demo.as_ref().and_then(|d| d.hasil.get("_mdl_teks")).and_then(|v| v.as_str()).map(String::from).unwrap_or_default();
                let (_, baris) = baca_csv(&teks);
                let pk = PetaKolom { x: 0, y: 1, z: 2, kadar: 3, dens: Some(4), frac: None };
                let par = |o: Value| { let mut v = Value::Object(self.s.nilai.clone()); v["sumber"] = json!("csv"); v["modeTopo"] = json!("puncak"); for (k, x) in o.as_object().unwrap() { v[k] = x.clone(); } Nilai(v) };
                let a = model_dari_csv(&par(json!({"lengkapi": "tidak"})), &baris, &pk, None, "puncak");
                let b = model_dari_csv(&par(json!({"lengkapi": "ya", "lengkapiBuffer": 60, "lengkapiBawah": 2, "lengkapiAtas": 0})), &baris, &pk, None, "puncak");
                match (a, b) {
                    (Ok((a, _)), Ok((b, _))) => {
                        self.dh("lengkapi", json!({"sebelum": [a.nx, a.ny, a.nz], "sesudah": [b.nx, b.ny, b.nz]}));
                        let (s1, s2) = (format!("{}×{}×{}", a.nx, a.ny, a.nz), format!("{}×{}×{}", b.nx, b.ny, b.nz));
                        self.dk(format!("Model CSV / .mdl biasanya hanya memuat selubung bijih, sehingga shell terpotong di tepi model. Lengkapi grid di luar data memperluas grid; blok baru berkadar 0 (limbah). Pada model mini fiktif: grid {s1} menjadi {s2} blok (perluasan horizontal 60 m, 2 blok ke bawah)."),
                            format!("CSV / .mdl models usually hold only the ore envelope, so shells are cut off at the model edge. Complete the grid beyond the data extends the grid; new blocks have grade 0 (waste). On the fictitious mini model: the grid {s1} becomes {s2} blocks (60 m horizontal extension, 2 blocks downward)."));
                    }
                    (Err(e), _) | (_, Err(e)) => self.dk(format!("Lengkapi grid demo gagal: {e}"), format!("Complete-grid demo failed: {e}")),
                }
            }
            18 => {
                self.pilih_grup_demo("Block model konseptual", Some("kbmCutoff"));
                let mm = model_mini();
                let mut sm = vec![];
                let mut x = 1020.0; while x <= 1220.0 { let mut y = 2020.0; while y <= 2180.0 { for f in 0..115 { let z = mm.z0 + mm.nz as f64 * mm.dz - 5.0 - f as f64 - 0.5; sm.extend_from_slice(&[x, y, z, r3(kadar_mini(x, y, z))]); } y += 40.0; } x += 40.0; }
                let v = |k: &str, d: f64| { let x = n.f(k); if x.is_finite() && x != 0.0 { x } else { d } };
                let kc = Konsep { cutoff: { let c = n.f("kbmCutoff"); if c.is_finite() { c } else { 0.5 } }, radius: v("kbmJarak", 25.0), min_s: v("kbmMinSampel", 3.0), k: v("kbmK", 16.0), pangkat: { let c = n.f("kbmPangkat"); if c.is_finite() { c } else { 2.0 } } };
                let (cut, rad) = (kc.cutoff, kc.radius);
                let g = Grid { topo: vec![], grade: vec![], ..mm.clone() };
                let dom = DomBm { nama: "KBM".into(), solids: vec![], sampel: sm.clone(), konsep: Some(kc) };
                let e = EPar { nsub: 1.0, pangkat: 2.0, k: 16.0, radius: 25.0, min_s: 3.0, cap_pct: 100.0, vein: None };
                let r = bangun_bm(&g, &[dom], &e, &|_, _| {});
                let nb = r.first().map_or(0, |d| d.frac.iter().filter(|f| **f > 0.0).count());
                self.dh("kbm", json!({"blok": nb, "sampel": sm.len() / 4, "total": g.nx * g.ny * g.nz}));
                self.dk(format!("Block model konseptual dibuat langsung dari sampel bor, tanpa wireframe: kadar diestimasi IDW, subcell di atas cut-off dan dekat sampel menjadi selubung bijih. Dari {} sampel 30 lubang bor fiktif pada model mini: {} blok menjadi selubung bijih (cut-off {}, jarak pengaruh {} m).", fmt_id((sm.len() / 4) as f64, 0), fmt_id(nb as f64, 0), fmt_id(cut, 2), fmt_id(rad, 0)),
                    format!("The conceptual block model is built straight from drillhole samples, without wireframes: grades are estimated by IDW, and subcells above the cut-off and close to samples form the ore envelope. From {} samples of 30 fictitious drillholes on the mini model: {} blocks form the ore envelope (cut-off {}, influence distance {} m).", fmt_id((sm.len() / 4) as f64, 0), fmt_id(nb as f64, 0), fmt_id(cut, 2), fmt_id(rad, 0)));
            }
            19 => {
                self.vp = Vp::Bagi;
                self.dk("Tombol « dan » di ujung bilah alat (atau Ctrl+B / Ctrl+Shift+B) menutup project tree dan panel properti agar viewport lebih luas. Ctrl+Shift+F = mode presentasi, F11 = layar penuh. Bahasa (EN / ID), latar grafik dan tema dapat diganti kapan saja.".into(),
                    "The « and » buttons at the ends of the toolbar (or Ctrl+B / Ctrl+Shift+B) close the project tree and the properties panel to enlarge the viewport. Ctrl+Shift+F = presentation mode, F11 = full screen. Language (EN / ID), chart background and theme can be changed at any time.".into());
            }
            _ => {
                self.vp = Vp::Bagi;
                self.mulai_anim(Anim::Peta(self.kam_peta_kini(), self.kam_awal_peta(), 0.0, 1.6));
                self.kam_pen = KamPen { z: 1.0, u: 0.5, v: 0.5 };
                self.dk("Hasil demo tetap di layar untuk dijelajahi atau disimpan (Ctrl+S). Shell adalah hasil optimasi, bukan desain pit.".into(),
                    "The demo result stays on screen to explore or save (Ctrl+S). A shell is an optimization result, not a pit design.".into());
            }
        }
        true
    }
    fn kam_awal_peta(&self) -> [f64; 3] { let m = self.s.model.as_ref().unwrap(); [1.0, m.x0 + m.nx as f64 * m.dx / 2.0, m.y0 + m.ny as f64 * m.dy / 2.0] }
    fn mulai_anim(&mut self, a: Anim) { if let Some(d) = &mut self.demo { d.anim = Some(a); } }

    /// Aksi bertahap & animasi per bingkai (t = detik langkah, sudah dikali laju).
    fn demo_animasi(&mut self, i: usize, t: f64) {
        let Some(d) = &self.demo else { return };
        let (fase, anim) = (d.fase, d.anim);
        // animasi kamera
        if let Some(a) = anim {
            match a {
                Anim::Peta(s, e, t0, dur) => { let k = mulus((t - t0) / dur); if t >= t0 && self.s.model.is_some() { self.kam_peta = KamPeta { z: lerp(s[0], e[0], k), cx: Some(lerp(s[1], e[1], k)), cy: Some(lerp(s[2], e[2], k)) }; } if t >= t0 + dur { self.dh(&format!("zoomPeta{i}"), json!(self.kam_peta.z)); if let Some(d) = &mut self.demo { d.anim = None; } } }
                Anim::Pen(s, e, t0, dur) => { let k = mulus((t - t0) / dur); if t >= t0 { self.kam_pen = KamPen { z: lerp(s[0], e[0], k), u: lerp(s[1], e[1], k), v: lerp(s[2], e[2], k) }; } if t >= t0 + dur { self.dh("zoomPen", json!(self.kam_pen.z)); if let Some(d) = &mut self.demo { d.anim = None; } } }
                Anim::Putar(yaw, pitch, jarak, t0, dur) => {
                    let e = ((t - t0) / dur).clamp(0.0, 1.0);
                    if t >= t0 { let s = (e * std::f64::consts::PI).sin(); self.kam3.yaw = yaw + e * std::f64::consts::PI * 0.9; self.kam3.pitch = pitch + s * 0.25; self.kam3.jarak = jarak * (1.0 - 0.25 * s); }
                    if e >= 1.0 { self.dh("putar3d", json!((self.kam3.yaw - yaw).abs())); if let Some(d) = &mut self.demo { d.anim = None; } }
                }
            }
        }
        // aksi bertahap: (langkah, waktu, aksi)
        let jadwal: &[f64] = match i { 3 => &[3.0], 11 => &[3.5], 14 => &[6.5], 19 => &[0.5, 1.4, 3.2, 4.0, 5.0, 7.2, 8.0, 9.8, 10.4, 12.2, 12.8], _ => &[] };
        let mut f = fase;
        while f < jadwal.len() && t >= jadwal[f] {
            match (i, f) {
                (3, 0) => self.vp = Vp::Peta,
                (11, 0) => self.vp = Vp::Sens,
                (14, 0) => self.vp = Vp::Bagi,
                (19, 0) => { self.kiri = false; self.dh("kiri", json!(true)); }
                (19, 1) => { self.kanan = false; self.dh("kanan", json!(true)); }
                (19, 2) => { self.kiri = true; }
                (19, 3) => { self.kanan = true; }
                (19, 4) => { self.bhs = if self.bhs == Bahasa::Id { Bahasa::En } else { Bahasa::Id }; self.dh("bahasa", json!(true)); }
                (19, 5) => { if let Some(d) = &self.demo { self.bhs = d.bhs_awal; } }
                (19, 6) => { self.latar = tema::Latar::Putih; self.dh("latar", json!(true)); }
                (19, 7) => { if let Some(d) = &self.demo { self.latar = d.latar_awal; } }
                (19, 8) => { self.tema_demo(if self.tema == tema::Tema::Terang { tema::Tema::Gelap } else { tema::Tema::Terang }); self.dh("tema", json!(true)); }
                (19, 9) => { if let Some(d) = &self.demo { let t = d.tema_awal; self.tema_demo(t); } }
                _ => {}
            }
            f += 1;
        }
        if let Some(d) = &mut self.demo { d.fase = f; }
    }
    fn tema_demo(&mut self, t: tema::Tema) { self.tema = t; self.tema_kotor = true; self.cache3 = None; }

    pub fn demo_langkah(&mut self, ctx: &egui::Context) {
        if self.tema_kotor { tema::pasang(ctx, self.tema); self.tema_kotor = false; }
        let Some(d) = &self.demo else { return };
        let (i, masuk, jeda, laju) = (d.langkah, d.masuk, d.jeda, d.laju);
        if i >= LANGKAH.len() { self.demo_selesai(); return; }
        if !masuk {
            if let Some(d) = &mut self.demo { d.masuk = true; d.fase = 0; d.t = 0.0; d.anim = None; d.mulai = Instant::now(); d.riwayat.push(i + 1); }
            if !self.demo_masuk(ctx, i) { self.demo_maju(); }
            return;
        }
        // tunggu optimasi (langkah 8) selesai, lalu laporkan hasilnya
        if self.sibuk() { if let Some(d) = &mut self.demo { d.mulai = Instant::now(); } return; }
        if i == 8 && self.demo.as_ref().is_some_and(|d| !d.hasil.contains_key("n")) { self.demo_lapor_optimasi(); }
        let dt = self.demo.as_ref().map_or(0.0, |d| d.mulai.elapsed().as_secs_f64());
        if let Some(d) = &mut self.demo { d.mulai = Instant::now(); if !jeda { d.t += dt * laju; } }
        let t = self.demo.as_ref().map_or(0.0, |d| d.t);
        self.demo_animasi(i, t);
        let anim_jalan = self.demo.as_ref().is_some_and(|d| d.anim.is_some());
        if !jeda && t >= LANGKAH[i].detik && !anim_jalan { self.demo_maju(); }
    }
    #[cfg(test)]
    pub fn demo_maju_uji(&mut self) { self.demo_maju(); }
    fn demo_maju(&mut self) {
        // pastikan semua aksi bertahap langkah ini sudah berjalan sebelum pindah (laju tinggi / tombol lewati)
        if let Some(i) = self.demo.as_ref().map(|d| d.langkah) {
            if let Some(d) = &mut self.demo { d.t = 1e9; }
            self.demo_animasi(i, 1e9);
        }
        if let Some(d) = &mut self.demo { d.langkah += 1; d.masuk = false; }
    }
    fn demo_lapor_optimasi(&mut self) {
        let Some(h) = &self.s.hasil else { self.dh("n", json!(0)); self.dk("Optimasi tidak menghasilkan shell.".into(), "The optimization produced no shell.".into()); return };
        let (nsh, nk) = (h.k.shell.len(), h.k.kandidat.len());
        let s = h.k.shell.last().cloned();
        let detik = h.detik;
        self.dh("n", json!(nsh)); self.dh("kandidat", json!(nk));
        match s {
            Some(s) => self.dk(format!("Selesai dalam {} detik: {}, total {} kt, ore {} kt @ {}, SR {}, nilai {} juta USD.", fmt_id(detik, 1), s.label, fmt_id(s.st.tot / 1e3, 0), fmt_id(s.st.ore / 1e3, 1), fmt_id(s.st.kadar, 2), fmt_id(s.st.sr, 2), fmt_id(s.st.nilai / 1e6, 2)),
                format!("Finished in {} s: {}, total {} kt, ore {} kt @ {}, SR {}, value {} million USD.", fmt_id(detik, 1), terjemah(Bahasa::En, &s.label), fmt_id(s.st.tot / 1e3, 0), fmt_id(s.st.ore / 1e3, 1), fmt_id(s.st.kadar, 2), fmt_id(s.st.sr, 2), fmt_id(s.st.nilai / 1e6, 2))),
            None => self.dk("Selesai: tidak ada shell yang memenuhi syarat.".into(), "Finished: no shell meets the criteria.".into()),
        }
    }

    pub fn kartu_demo(&mut self, ctx: &egui::Context) {
        let Some(d) = &self.demo else { return };
        let (i, jeda, laju) = (d.langkah.min(LANGKAH.len() - 1), d.jeda, d.laju);
        let teks = if self.bhs == Bahasa::En { d.teks.1.clone() } else { d.teks.0.clone() };
        let l = &LANGKAH[i];
        let w = self.w();
        let (mut jd, mut lw, mut hn, mut maju) = (jeda, laju, false, false);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) { hn = true; }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Plus) || i.consume_key(egui::Modifiers::NONE, egui::Key::Equals)) { lw = (lw * 2.0).min(8.0); }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Minus)) { lw = (lw / 2.0).max(0.25); }
        egui::Area::new(egui::Id::unique("kartu_demo")).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -36.0]).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(w.kotak).stroke(egui::Stroke::new(1.5, w.aksen)).inner_margin(12).show(ui, |ui| {
                ui.set_width(600.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} {}/{}", self.dwi("Demo", "Demo"), i + 1, LANGKAH.len())).color(w.redup));
                    ui.label(RichText::new(self.dwi(l.id, l.en)).strong().size(15.0).color(w.aksen));
                });
                ui.label(teks);
                if self.sibuk() { if let Some(k) = &self.kerja { ui.add(egui::ProgressBar::new(k.f as f32).text(self.t(&k.teks))); } }
                ui.add(egui::ProgressBar::new((i + 1) as f32 / LANGKAH.len() as f32).desired_height(4.0));
                ui.horizontal(|ui| {
                    if ui.button(if jd { self.dwi("▶ Lanjut", "▶ Resume") } else { self.dwi("⏸ Jeda", "⏸ Pause") }).clicked() { jd = !jd; }
                    if ui.button(self.dwi("⏭ Lewati", "⏭ Skip")).clicked() { maju = true; }
                    ui.separator();
                    ui.label(self.dwi("Laju", "Speed"));
                    if ui.small_button("−").clicked() { lw = (lw / 2.0).max(0.25); }
                    ui.label(format!("{lw}×"));
                    if ui.small_button("+").clicked() { lw = (lw * 2.0).min(8.0); }
                    ui.separator();
                    if ui.button(format!("■ {}", self.dwi("Berhenti", "Stop"))).clicked() { hn = true; }
                });
            });
        });
        if hn { if let Some(d) = &self.demo { let (t, b, l) = (d.tema_awal, d.bhs_awal, d.latar_awal); self.tema_demo(t); self.bhs = b; self.latar = l; } self.demo_selesai(); return; }
        if let Some(d) = &mut self.demo { d.jeda = jd; d.laju = lw; }
        if maju && !self.sibuk() { self.demo_maju(); }
    }
}
