#![cfg_attr(windows, windows_subsystem = "windows")]
//! Pit Studio (native) — satu .exe portable, tanpa instalasi.
//! Tata letak & UI/UX mengikuti Pit Studio HTML v24: bilah menu navy, bilah alat, Project Tree + Lapisan (kiri),
//! 3D (tengah) dengan kartu info, Properti (kanan), popup Pit Schedule 4 langkah, lini waktu periode, legenda,
//! bilah status.

mod alat;
mod cadangan_ui;
mod bm_muat;
mod i18n;
mod impor;
mod klik_ui;
mod kursor;
mod lapbm;
mod naskah;
mod naskah_jadwal;
mod naskah_pit;
mod naskah_pamer;
mod pit_ui;
mod pitshell_ui;
mod shell_lanjut;
mod unsur_ui;
mod catchment_ui;
mod ct_edit_ui;
mod cetak;
mod lapis_ui;
mod layout_ui;
mod warna_ui;
mod geotek_ui;
mod demo_bab;
mod demo_ui;
mod foto;
mod orto_ui;
mod rainbow_ui;
mod digit_ui;
mod edit_ui;
mod edtitik_ui;
mod front_ui;
mod pandu_ui;
mod manual_ui;
mod render3d;
mod sayatan_ui;
mod blok_ui;
mod aturan_ui;
mod autogt_ui;
mod bm3d_ui;
mod fase_ui;
mod jalur_ui;
mod staging_ui;
mod tema;
mod teras_ui;
mod penghubung_ui;
mod ramp_luar_ui;
mod rancang_ui;
mod rapi_ui;
mod cabang_ui;
mod muka_ui;
mod hauling_ui;
mod trim_ui;
mod zona_ui;
mod bentuk_area_ui;
mod jalan_area_ui;

use eframe::egui::{self, Color32, Frame, Margin, RichText, Stroke, Vec2};
use glam::{Mat4, Vec3, Vec4};
use i18n::{t, tr};
use ps_core::jadwal::{Fleet, InputJadwal, Pengaturan, PeriodeKal};
use ps_core::{Mesh, ModeWarna, Periode, Proyek, Tampilan, bangun_mesh_warna, raycast, rentang_bench};
use serde_json::json;
use std::sync::Arc;
use tema::*;

const VERSI: &str = env!("CARGO_PKG_VERSION");
const DEMO: &str = include_str!("../../data/demo_k.json");
const DEMO_JADWAL: &str = include_str!("../../data/jadwal/input.json");
const DEMO_CFG: &str = include_str!("../../data/jadwal/v_bawaan.json");

/// Tampilkan galat ke pengguna (kotak pesan) dan tulis log di samping .exe.
fn laporkan_galat(judul: &str, isi: &str) {
    let log = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("PitStudio_galat.txt"))).unwrap_or_else(|| "PitStudio_galat.txt".into());
    let teks = format!("Pit Studio {VERSI} — {judul}\n{isi}\n");
    let _ = std::fs::write(&log, &teks);
    let _ = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(t("Pit Studio — galat"))
        .set_description(tr!("{}\n\n{}\n\nLog disimpan di:\n{}", judul, isi, log.display()))
        .show();
}

fn main() {
    i18n::muat();
    std::panic::set_hook(Box::new(|info| {
        laporkan_galat(t("Aplikasi berhenti tak terduga"), &info.to_string());
    }));
    if let Err(e) = jalankan() {
        laporkan_galat(
            t("Gagal memulai tampilan grafis"),
            &tr!("{}\n\nCoba jalankan ulang; bila tetap gagal, kemungkinan driver grafis tidak mendukung DirectX 12/Vulkan/OpenGL.", e),
        );
    }
}

/// F11 / menu Tampilan: masuk atau keluar layar penuh (tanpa bilah judul & taskbar)
fn layar_penuh(ctx: &egui::Context) {
    let f = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!f));
}

fn jalankan() -> eframe::Result<()> {
    let opsi = eframe::NativeOptions {
        // PITSTUDIO_UKURAN="1920x1080" (kait video / tangkapan layar)
        viewport: egui::ViewportBuilder::default().with_title("Pit Studio").with_inner_size(
            std::env::var("PITSTUDIO_UKURAN").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some([a.parse().ok()?, b.parse().ok()?]))).unwrap_or([1600.0f32, 900.0]),
        ).with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../../../build/ps-icon.png")).expect("ikon")),
        depth_buffer: 32,
        // tepi blok, garis & alat halus (MSAA); harus sama dengan pipeline di render3d.rs
        multisampling: render3d::MSAA as u16,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native("Pit Studio", opsi, Box::new(|cc| Ok(Box::new(App::baru(cc)))))
}

// ---------------------------------------------------------------- jadwal

/// Data & pengaturan jadwal otomatis untuk proyek aktif.
struct DataJadwal {
    inp: InputJadwal,
    fleet: Vec<Fleet>,
    kal: Vec<PeriodeKal>,
    cfg: Pengaturan,
    kal_info: String,
    ringkas: String,
    peringatan: bool,
    ms: f64,
    /// Hasil jadwal terakhir (urutan gali per fleet untuk animasi alat).
    hasil: Option<ps_core::jadwal::HasilJadwal>,
}

impl DataJadwal {
    fn demo() -> Result<Self, String> {
        let inp: InputJadwal = serde_json::from_str(DEMO_JADWAL).map_err(|e| e.to_string())?;
        let v: serde_json::Value = serde_json::from_str(DEMO_CFG).map_err(|e| e.to_string())?;
        let obj = |k: &str| v[k].as_object().cloned().ok_or(format!("{k} hilang"));
        let mut kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).map_err(|e| e.to_string())?;
        if i18n::bahasa() == 1 {
            for q in &mut kal {
                for (a, b) in [("Mei", "May"), ("Agu", "Aug"), ("Okt", "Oct"), ("Des", "Dec")] {
                    q.lab = q.lab.replace(a, b);
                }
            }
        }
        let kal_info = tr!("per hari · mulai {} · {} periode tersedia", kal.first().map_or("", |k| k.lab.as_str()), kal.len());
        Ok(DataJadwal {
            inp,
            fleet: serde_json::from_value(v["fleet"].clone()).map_err(|e| e.to_string())?,
            kal,
            cfg: Pengaturan {
                tg: obj("tg")?,
                sq: {
                    // 0.1.42 `plCfgDef`: aturan tambang menyala di konfigurasi baru (drop cut dari jalan, lantai kerja 3 blok)
                    let mut sq = obj("sq")?;
                    sq.entry("ramp").or_insert(true.into());
                    sq.entry("lead2").or_insert(3.into());
                    sq
                },
            },
            kal_info,
            ringkas: String::new(),
            peringatan: false,
            ms: 0.0,
            hasil: None,
        })
    }
}

/// label kartu lini waktu yang muat 66 px: tanggal dibuang ("H1 DS · 01/12/2026" → "H1 DS"), RL bench ("Bench RL 350,0 → 340,0" → "RL 340,0")
fn singkat_lab(l: &str) -> String {
    match l.split_once(" → ") {
        Some((_, z)) => format!("RL {z}"),
        None => l.split(" · ").next().unwrap_or(l).to_string(),
    }
}
fn cfg_num(m: &serde_json::Map<String, serde_json::Value>, k: &str) -> f64 {
    let v = ps_core::jadwal::js_num(m.get(k));
    if v.is_nan() { 0.0 } else { v }
}
/// Tulis nilai ke pengaturan hanya bila berbeda dari nilai tampilannya (nilai asli seperti "" tidak diubah).
fn cfg_set<T: PartialEq + Into<serde_json::Value>>(m: &mut serde_json::Map<String, serde_json::Value>, k: &str, lama: T, baru: T) {
    if lama != baru {
        m.insert(k.into(), baru.into());
    }
}
fn cfg_bool(m: &serde_json::Map<String, serde_json::Value>, k: &str) -> bool {
    m.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}
fn cfg_str(m: &serde_json::Map<String, serde_json::Value>, k: &str) -> String {
    match m.get(k) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

const STRATEGI: [(&str, &str); 4] = [("ore", "Kejar ore"), ("lama", "Titik muat dinamis"), ("pusat", "Dari titik pusat"), ("tepi", "Dari tepi ke tengah")];
const ARAH: [(&str, &str); 9] = [
    ("", "bebas (titik muat dinamis)"),
    ("0", "Utara"),
    ("45", "Timur laut"),
    ("90", "Timur"),
    ("135", "Tenggara"),
    ("180", "Selatan"),
    ("225", "Barat daya"),
    ("270", "Barat"),
    ("315", "Barat laut"),
];

/// a106 `apSlopeDeg`: lereng kerja 1–88° (kosong = 25°)
fn lereng_kerja(sq: &serde_json::Map<String, serde_json::Value>) -> f64 {
    let a = cfg_num(sq, "slope");
    if a > 0.0 { a.clamp(1.0, 88.0) } else { 25.0 }
}

/// a106 `apAturHint` untuk cara Otomatis
fn petunjuk_aturan(sq: &serde_json::Map<String, serde_json::Value>, bh: f64, radial: bool) -> String {
    let (prec, acc) = (cfg_bool(sq, "prec"), cfg_bool(sq, "acc"));
    if !prec && !acc {
        return if radial {
            t("Aturan mati — lereng kerja di atas tetap dipakai untuk urutan kerucut dari titik pusat / dari tepi.")
        } else {
            t("Aturan mati: Otomatis hanya memakai beda bench maks.")
        }
        .into();
    }
    let mut h = Vec::new();
    if prec {
        let al = lereng_kerja(sq);
        h.push(tr!("Lereng kerja {}°: bench di atas harus sudah mundur ≥ {} m per bench ke segala arah (kerucut).", al, angka(bh / al.to_radians().tan(), 1)));
    }
    if acc {
        h.push(t("Akses: satu bukaan per bench lalu melebar ke blok tetangga.").to_string());
    }
    if radial {
        h.push(t("Lereng ini juga dipakai untuk urutan kerucut strategi dari titik pusat / dari tepi.").to_string());
    }
    h.join(" ")
}

/// pesan jadwal otomatis yang dihentikan kuncian (a68) + saran a106 `apSaranSR`: bila SR maks sudah ≥ SR sisa, penyebabnya urutan fisik
fn pesan_henti(s: &ps_core::jadwal::Berhenti, cfg: &Pengaturan) -> String {
    let f = |v: f64| if v.is_finite() { angka(v, 2) } else { "∞".into() };
    let (tg, sq) = (&cfg.tg, &cfg.sq);
    let n = |k: &str| cfg_num(tg, k);
    if s.lock != "sr" && !s.lock.is_empty() {
        let grade = s.lock == "grade";
        let apa = if grade { tr!("kadar {}–{} g/t", n("gmin"), if n("gmax") > 0.0 { n("gmax").to_string() } else { "∞".into() }) } else { tr!("sulfida {}% ± {}", n("sulf"), n("sulftol")) };
        let saran = if grade { t("lebarkan rentang kadar") } else { t("lebarkan toleransi atau ubah sasaran sulfida") };
        return tr!("⚠ Jadwal otomatis dihentikan di {}: {} meleset di {} periode (jatah {}). Sisa {} blok. Saran: {}, turunkan % wajib, atau perkecil area.", s.lab, apa, s.miss, s.allow, s.left, saran);
    }
    let kepala = tr!(
        "⚠ Jadwal otomatis dihentikan di {}: SR maks {} meleset di {} periode (jatah {}). Sisa {} blok: ore {} t, waste {} BCM → SR sisa {} (SR seluruh area {}).",
        s.lab,
        n("srmax"),
        s.miss,
        s.allow,
        s.left,
        angka(s.lo, 0),
        angka(s.lw, 0),
        f(s.sr_left),
        f(s.sr_all)
    );
    let perlu = s.sr_left.max(s.sr_all);
    let saran = if n("srmax") >= perlu {
        let mut a = Vec::new();
        if cfg_bool(sq, "prec") {
            a.push(tr!("perbesar lereng kerja (sekarang {}°)", lereng_kerja(sq)));
        }
        if cfg_bool(sq, "acc") {
            a.push(t("matikan aturan akses").to_string());
        }
        a.push(t("pakai periode lebih panjang").to_string());
        a.push(t("turunkan % wajib").to_string());
        tr!("Saran: SR sisa ({}) sudah di bawah SR maks {} — periode meleset karena urutan fisik (lereng / akses / beda bench) memaksa kupas waste lebih dulu. {}.", f(s.sr_left), n("srmax"), a.join(", "))
    } else {
        tr!("Saran: naikkan SR maks ke ≥ {}, turunkan % wajib, atau perkecil area / kupas waste lebih dulu.", f(perlu))
    };
    format!("{kepala} {saran}")
}

fn strategi_nama(v: &str) -> &'static str {
    STRATEGI.iter().find(|s| s.0 == v).map_or(t("Kejar ore"), |s| t(s.1))
}
fn strategi_hint(v: &str) -> &'static str {
    match v {
        "lama" => t("Titik muat dinamis: blok berikutnya dipilih dari semua blok yang boleh digali sesuai kebutuhan periode, tidak harus menyisir berurutan."),
        "pusat" => t(
            "Dari titik pusat: galian dibuka di titik pusat lalu diperdalam sambil melebar seperti kerucut — tiap bench mundur selebar lereng kerja, sehingga terbentuk teras. Ore dan waste tetap diambil bergantian menuju SR maks.",
        ),
        "tepi" => t("Dari tepi ke tengah: bench teratas di tepi batas lebih dulu, lalu bertahap ke tengah dan ke bawah mengikuti lereng kerja."),
        _ => t(
            "Kejar ore: front ore dibuka di zona ore, waste dikupas cincin demi cincin dari yang terdekat ke ore menuju tepi batas. Ore dan waste diambil bergantian dalam potongan kecil sehingga SR tiap periode mendekati SR maks.",
        ),
    }
}

// ---------------------------------------------------------------- kamera

#[derive(Clone, Copy)]
struct Kamera {
    yaw: f32,
    pitch: f32,
    jarak: f32,
    target: Vec3,
}

impl Kamera {
    fn mata(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        self.target + Vec3::new(cp * cy, cp * sy, sp) * self.jarak
    }
    fn vp(&self, aspek: f32) -> Mat4 {
        let proj = glam::camera::rh::proj::directx::perspective(40f32.to_radians(), aspek, self.jarak * 0.01, self.jarak * 20.0);
        proj * glam::camera::rh::view::look_at_mat4(self.mata(), self.target, Vec3::Z)
    }
}

// ---------------------------------------------------------------- aplikasi

#[derive(PartialEq, Clone, Copy)]
enum Pilih {
    Tidak,
    BlockModel,
    Jadwal,
    /// lapisan impor ke-i (topografi / desain / block model)
    Lapisan(usize),
    /// Desain → Pit final (Buat pit, volume, ekspor)
    PitFinal,
}

struct App {
    proyek: Proyek,
    nama_file: String,
    tampil: Tampilan,
    mesh: Mesh,
    verts: Arc<Vec<f32>>,
    garis: Arc<Vec<f32>>,
    versi: u64,
    kotor: bool,
    kam: Kamera,
    terpilih: Option<u32>,
    pesan: String,
    adapter: String,
    jadwal: Option<DataJadwal>,
    ps_buka: bool,
    langkah: u8,
    lini: bool,
    legenda: bool,
    putar: bool,
    t_putar: f64,
    pilih: Pilih,
    lapis_warna: bool,
    lapis_garis: bool,
    /// a78 + a75: label & keburaman blok, Hanya permukaan, letak legenda (diingat di samping .exe)
    lx: lapis_ui::LapisUi,
    /// vertex permukaan dalam `verts`; sisanya blok tambang
    n_padat: u32,
    /// label RL crest / lantai / simpang jalan di 3D
    lapis_label: bool,
    ada_hasil: bool,
    rect_3d: egui::Rect,
    /// tab tampilan area kerja: 0 3D · 1 Level plan · 2 Section · 3 Split · 4 Log
    vtab: u8,
    /// demo berkursor / perekam video (PITSTUDIO_NASKAH) dan letak kartu periode pertama di lini waktu
    naskah: Option<naskah::Naskah>,
    kartu0: Option<egui::Pos2>,
    /// jam bingkai lalu dan tambahan jam karena demo langsung dipercepat (dtk)
    jam: (f64, f64),
    /// tab panel kanan: 0 Properti · 1 Data
    ktab: u8,
    /// mode ambil titik frame lalu: digitasi, hauling, catchment, sayatan
    ambil: [bool; 4],
    say_tinggi: Option<f32>,
    plan_awal: bool,
    log: Vec<String>,
    log_akhir: String,
    /// Animasi alat (loader & hauler).
    alat: bool,
    alat_spd: f32,
    alat_rencana: Option<alat::Rencana>,
    alat_kunci: (u32, u64),
    alat_t0: f64,
    alat_selesai: bool,
    alat_gali: std::collections::HashSet<usize>,
    din: Arc<Vec<f32>>,
    gen_jadwal: u64,
    /// Lapisan impor (tahap 4) dan pembacaan yang sedang berjalan.
    lapisan: Vec<impor::Lapisan>,
    muat: Option<impor::Muat>,
    bm_pilih: Option<bm_muat::Pilihan>,
    /// antrean impor (kait uji `PITSTUDIO_IMPOR="topo:a.str;desain:b.str;bm:c.mdl"`)
    antre: Vec<(impor::Jenis, std::path::PathBuf)>,
    buat_tunda: bool,
    garis_warna: Arc<Vec<f32>>,
    /// Hitung cadangan (tahap 5): masukan siap (TIN dibangun sekali per proyek), aturan pilihan, ringkasan hasil.
    siap: Option<ps_core::cadangan::Siap>,
    aturan_ui: Option<ps_core::cadangan::Aturan>,
    /// preset kelas kadar GC-Ex yang terakhir dibaca
    preset_gc: Vec<ps_core::laporan_bm::Preset>,
    cadangan: Option<RingkasCadangan>,
    /// Laporan block model per bench (tahap 6).
    lap_bm: lapbm::LapBm,
    say: sayatan_ui::SayUi,
    ly: layout_ui::LyUi,
    psh: pitshell_ui::PshUi,
    un: unsur_ui::UnsurUi,
    ct: catchment_ui::CtUi,
    /// warna topografi (a59) & warna garis (a95)
    wr: warna_ui::Warna,
    lapis_string: bool,
    b3: bm3d_ui::B3Ui,
    ag: autogt_ui::AgUi,
    kk: klik_ui::KkUi,
    or: orto_ui::OrUi,
    /// tempelan ortofoto pada mesh sekarang
    foto: Arc<Vec<render3d::Foto>>,
    rb: rainbow_ui::RbUi,
    gt: geotek_ui::GtUi,
    demo: demo_ui::Demo,
    /// pit project latihan demo (dibuat sekali per sesi)
    demo_pit: Option<Arc<ps_core::pit_final::PitFinal>>,
    ter: teras_ui::TerUi,
    lnk: penghubung_ui::LnkUi,
    ro: ramp_luar_ui::RoUi,
    ra: rapi_ui::RaUi,
    rc: rancang_ui::RcUi,
    fr: front_ui::FrUi,
    pd: pandu_ui::PdUi,
    sg: staging_ui::StagingUi,
    /// blok tambang & jadwal dari pit project
    bt: blok_ui::BlokUi,
    jl: jalur_ui::JalurUi,
    trim: trim_ui::TrimUi,
    zn: zona_ui::ZonaUi,
    bed: bentuk_area_ui::BedUi,
    hr: hauling_ui::HrUi,
    et: edtitik_ui::EtUi,
    man: manual_ui::ManUi,
    dig: digit_ui::DigUi,
    dga: digit_ui::Dga,
    /// Project `.pit.json` yang terbuka (tahap 7): disimpan utuh, termasuk bagian yang belum dipakai versi native.
    pit: Option<serde_json::Value>,
    /// Permukaan topografi project `.pit.json` (TIN dari string topografi).
    permukaan: Option<ps_core::tin::Tin>,
    /// kait uji `PITSTUDIO_SIMPAN=berkas.pit.json`: simpan project setelah antrean impor selesai
    simpan_tunda: Option<std::path::PathBuf>,
    /// cadangan otomatis project (tahap 7)
    cad: cadangan_ui::Cadangan,
    /// pit final hasil "Buat pit" (tahap 8c) + opsi ekspor (tahap 11)
    pf: pit_ui::PitUi,
}

/// Ringkasan hitung cadangan terakhir.
struct RingkasCadangan {
    bm: String,
    n: usize,
    kelas: Vec<(String, f64, f64)>,
    ore: f64,
    g: f64,
    waste: f64,
    sr: f64,
    presisi: bool,
    proporsional: bool,
    ms: u128,
}

impl App {
    fn baru(cc: &eframe::CreationContext) -> Self {
        tema::pasang(&cc.egui_ctx, tema::muat_pref());
        let rs = cc.wgpu_render_state.as_ref().expect("renderer wgpu");
        render3d::pasang(rs);
        let info = rs.adapter.get_info();
        let mut a = App {
            proyek: Proyek::dari_json(DEMO).expect(t("data demo valid")),
            nama_file: "demo_k.json".into(),
            tampil: Tampilan { warna: ModeWarna::Bench, sampai_periode: 0, bench_min: 0, bench_maks: 0 },
            mesh: Mesh::default(),
            verts: Arc::new(Vec::new()),
            garis: Arc::new(Vec::new()),
            versi: 0,
            kotor: true,
            kam: Kamera { yaw: -0.9, pitch: 0.6, jarak: 900.0, target: Vec3::ZERO },
            terpilih: None,
            pesan: t("Siap.").into(),
            adapter: format!("{} ({:?})", info.name, info.backend),
            jadwal: DataJadwal::demo().ok(),
            ps_buka: true,
            langkah: 3,
            lini: true,
            legenda: true,
            putar: false,
            t_putar: 0.0,
            pilih: Pilih::Tidak,
            lapis_warna: true,
            lapis_string: true,
            wr: warna_ui::Warna::muat(),
            ly: Default::default(),
            lapis_garis: true,
            lx: lapis_ui::LapisUi::muat(),
            n_padat: 0,
            lapis_label: true,
            ada_hasil: false,
            rect_3d: egui::Rect::NOTHING,
            vtab: std::env::var("PITSTUDIO_VTAB").ok().and_then(|v| v.parse().ok()).unwrap_or(0),
            ambil: [false; 4],
            ktab: std::env::var("PITSTUDIO_KTAB").ok().and_then(|v| v.parse().ok()).unwrap_or(0),
            naskah: None,
            kartu0: None,
            jam: (0.0, 0.0),
            say_tinggi: None,
            plan_awal: false,
            log: Vec::new(),
            log_akhir: String::new(),
            alat: false,
            alat_spd: 1.0,
            alat_rencana: None,
            alat_kunci: (0, 0),
            alat_t0: 0.0,
            alat_selesai: false,
            alat_gali: Default::default(),
            din: Arc::new(Vec::new()),
            gen_jadwal: 0,
            lapisan: Vec::new(),
            muat: None,
            bm_pilih: std::env::var_os("PITSTUDIO_BM_JENDELA").and_then(|p| bm_muat::siapkan(p.into()).ok().flatten()),
            buat_tunda: false,
            antre: std::env::var("PITSTUDIO_IMPOR")
                .unwrap_or_default()
                .split(';')
                .filter_map(|x| {
                    let (j, p) = x.split_once(':')?;
                    let j = match j {
                        "topo" => impor::Jenis::Topo,
                        "desain" => impor::Jenis::Desain,
                        "bm" => impor::Jenis::Bm,
                        _ => return None,
                    };
                    Some((j, p.into()))
                })
                .rev()
                .collect(),
            garis_warna: Arc::new(Vec::new()),
            siap: None,
            aturan_ui: None,
            preset_gc: Vec::new(),
            cadangan: None,
            lap_bm: Default::default(),
            say: Default::default(),
            psh: Default::default(),
            un: Default::default(),
            ct: Default::default(),
            b3: bm3d_ui::B3Ui::muat(),
            kk: Default::default(),
            ag: Default::default(),
            or: Default::default(),
            foto: Default::default(),
            rb: Default::default(),
            gt: Default::default(),
            demo: Default::default(),
            demo_pit: None,
            ter: Default::default(),
            lnk: Default::default(),
            ro: Default::default(),
            ra: Default::default(),
            rc: Default::default(),
            fr: Default::default(),
            pd: Default::default(),
            sg: Default::default(),
            bt: Default::default(),
            jl: Default::default(),
            trim: Default::default(),
            zn: Default::default(),
            bed: Default::default(),
            hr: Default::default(),
            et: Default::default(),
            man: Default::default(),
            dig: Default::default(),
            dga: Default::default(),
            pit: None,
            permukaan: None,
            simpan_tunda: None,
            cad: Default::default(),
            pf: Default::default(),
        };
        a.set_proyek_awal();
        a.jalankan_jadwal(false);
        // kait uji tanpa dialog: buka project .pit.json saat mulai
        if let Ok(p) = std::env::var("PITSTUDIO_PIT") {
            a.buka_pit(Some(p.into()));
        }
        if std::env::var("PITSTUDIO_SHELL").is_ok_and(|v| v == "1") {
            a.buka_pitshell();
        }
        // kait uji: PITSTUDIO_DEMO=huruf bab (opsional :langkah, mis. L:5 → langsung ke langkah itu lalu jeda)
        if let Ok(v) = std::env::var("PITSTUDIO_DEMO") {
            let (b, i) = v.split_once(':').map_or((v.as_str(), 0), |(b, i)| (b, i.parse().unwrap_or(0)));
            if let Some(n) = demo_ui::BAB.iter().position(|q| q.0 == b) {
                a.mulai_demo(n);
                (a.demo.ke, a.demo.jeda) = (i.min(demo_ui::langkah(n).len() - 1), i > 0);
            }
        }
        // kait uji: PITSTUDIO_BATAS=berkas.str impor bentuk awal
        if let Ok(p) = std::env::var("PITSTUDIO_BATAS") {
            a.impor_batas(std::path::Path::new(&p));
        }
        // kait uji: PITSTUDIO_GEOTEK=1 buka jendela Geoteknik per bench / RL
        if std::env::var("PITSTUDIO_GEOTEK").is_ok() {
            a.gt.buka = true;
        }
        // kait uji: PITSTUDIO_ORTO=foto.jpg;foto.jgw impor ortofoto (buka jendelanya)
        if let Ok(v) = std::env::var("PITSTUDIO_ORTO") {
            a.or.buka = true;
            a.or_impor(v.split(';').filter(|q| !q.is_empty()).map(Into::into).collect());
        }
        // kait uji: PITSTUDIO_BM3D=1 buka Block model 3D (bersama PITSTUDIO_IMPOR="bm:…")
        if std::env::var_os("PITSTUDIO_BM3D").is_some() {
            a.b3_buka();
        }
        // kait uji: PITSTUDIO_RAINBOW=1 buka jendela, =2 buka + hitung (A = permukaan 0, B = 1)
        if let Ok(v) = std::env::var("PITSTUDIO_RAINBOW") {
            a.buka_rainbow();
            if v == "2" {
                a.rb_hitung();
            }
        }
        // kait uji: PITSTUDIO_CATCHMENT=1 buka jendela, =2 buka + hitung
        if let Ok(v) = std::env::var("PITSTUDIO_CATCHMENT") {
            a.buka_catchment();
            if v == "2" || v == "3" {
                a.ct_hitung();
            }
            // =3: poligon + mode edit
            if v == "3" {
                a.ct_poligon();
                a.ct_edit(true);
            }
        }
        if std::env::var_os("PITSTUDIO_LAYOUT").is_some() {
            a.buka_layout();
        }
        if std::env::var("PITSTUDIO_SAYATAN").is_ok_and(|v| v == "1" || v == "2") {
            a.buka_sayatan();
        }
        // kait uji: PITSTUDIO_PENGHUBUNG="e,n;e,n[|kemiringan]" → jalan penghubung dua lantai, aktif ("|pas" = pas ke RL bench)
        if let Ok(v) = std::env::var("PITSTUDIO_PENGHUBUNG") {
            a.lnk_kait(&v);
        }
        // kait uji: PITSTUDIO_TERAS="e,n;e,n;…" → sumbu Lantai bertingkat + jalan tengah, aktif
        if let Ok(v) = std::env::var("PITSTUDIO_TERAS") {
            let l: Vec<[f64; 2]> = v.split(';').filter_map(|q| {
                let mut it = q.split(',').map(|x| x.trim().parse::<f64>());
                Some([it.next()?.ok()?, it.next()?.ok()?])
            }).collect();
            if l.len() >= 2 {
                a.ter = teras_ui::TerUi { buka: true, line: Some(l), on: true, ..Default::default() };
            }
        }
        // kait uji: PITSTUDIO_TRIM="e,n;e,n;e,n[|dalam]" → batas trim, terapkan; PITSTUDIO_TRIM_EKSPOR=berkas.str
        if let Ok(v) = std::env::var("PITSTUDIO_TRIM") {
            let (r, md) = v.split_once('|').unwrap_or((&v, ""));
            let l: Vec<[f64; 2]> = r.split(';').filter_map(|q| {
                let mut it = q.split(',').map(|x| x.trim().parse::<f64>());
                Some([it.next()?.ok()?, it.next()?.ok()?])
            }).collect();
            a.trim = trim_ui::TrimUi { buka: true, ring: Some(l), buang_dalam: md == "dalam", ..Default::default() };
            a.trim_terapkan();
            if let Ok(f) = std::env::var("PITSTUDIO_TRIM_EKSPOR") {
                a.trim_ekspor(0, Some(f.into()));
            }
        }
        // demo berkursor (video): PITSTUDIO_NASKAH=jadwal, lihat naskah.rs
        a.lx.pasang(&cc.egui_ctx);
        if let Some(z) = std::env::var("PITSTUDIO_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()) {
            cc.egui_ctx.set_zoom_factor(z);
        }
        if std::env::var("PITSTUDIO_NASKAH").is_ok_and(|v| v == "jadwal") {
            a.siapkan_naskah();
        }
        // kait uji: PITSTUDIO_PAMER=pamer1 → Bantuan → Demo langsung
        if let Ok(v) = std::env::var("PITSTUDIO_PAMER") {
            a.demo.pamer = naskah_pamer::PAMER.iter().map(|q| q.0).find(|q| *q == v);
        }
        if let Ok(v) = std::env::var("PITSTUDIO_NASKAH") {
            a.siapkan_naskah_pamer(&v);
        }
        if std::env::var("PITSTUDIO_NASKAH").is_ok_and(|v| v == "pit") {
            a.siapkan_naskah_pit();
        }
        a.simpan_tunda = std::env::var("PITSTUDIO_SIMPAN").ok().map(Into::into);
        // kait uji: PITSTUDIO_BUAT=1 → "Buat pit" langsung setelah project dibuka
        if std::env::var("PITSTUDIO_BUAT").is_ok_and(|v| v == "1") && a.pit.is_some() {
            // bersama PITSTUDIO_IMPOR: menunggu impor selesai
            if a.antre.is_empty() {
                a.buat_pit();
            } else {
                a.buat_tunda = true;
            }
        }
        a
    }

    fn set_proyek_awal(&mut self) {
        self.siap = None;
        self.aturan_ui = None;
        self.cadangan = None;
        self.lap_bm = Default::default();
        let (k0, k1) = rentang_bench(&self.proyek);
        self.tampil.bench_min = k0;
        self.tampil.bench_maks = k1;
        self.tampil.sampai_periode = 0;
        self.terpilih = None;
        self.atur_kamera(-0.9, 0.6);
    }

    /// kamera yang memuat seluruh grid blok dari arah (yaw, pitch)
    fn kamera_utuh(&self, yaw: f32, pitch: f32) -> Kamera {
        let n = &self.proyek.nodes;
        let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for c in n.chunks(2) {
            x0 = x0.min(c[0]);
            x1 = x1.max(c[0]);
            y0 = y0.min(c[1]);
            y1 = y1.max(c[1]);
        }
        Kamera { yaw, pitch, jarak: ((x1 - x0).max(y1 - y0) * 1.4) as f32, target: Vec3::ZERO }
    }

    fn atur_kamera(&mut self, yaw: f32, pitch: f32) {
        self.kam = self.kamera_utuh(yaw, pitch);
        self.kotor = true;
    }

    fn muat_demo(&mut self) {
        self.tutup_pit();
        self.proyek = Proyek::dari_json(DEMO).expect("demo");
        self.nama_file = "demo_k.json".into();
        self.jadwal = DataJadwal::demo().ok();
        self.set_proyek_awal();
        self.jalankan_jadwal(false);
    }

    fn buka_file(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter(t("Proyek Pit Studio (JSON)"), &["json"]).pick_file() else {
            return;
        };
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Proyek::dari_json(&t)) {
            Ok(p) => {
                self.tutup_demo();
                self.tutup_pit();
                self.proyek = p;
                self.jadwal = None;
                self.ada_hasil = !self.proyek.periode.is_empty();
                self.nama_file = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                self.set_proyek_awal();
                self.pesan = tr!("Dibuka: {}", self.nama_file);
            }
            Err(e) => self.pesan = tr!("⚠ Gagal membuka file: {}", e),
        }
    }

    /// Lepas project `.pit.json` (lapisan string dari project ikut dilepas; lapisan impor lain tetap).
    fn tutup_pit(&mut self) {
        if self.pit.take().is_some() {
            self.lapisan.retain(|l| l.jenis == impor::Jenis::Bm);
            self.pilih = Pilih::Tidak;
        }
        self.permukaan = None;
        self.pf.hasil = None;
        self.pf.jalan = None;
        self.sg = Default::default();
        self.bt = Default::default();
        self.jl = Default::default();
        self.ro = Default::default();
        self.ra = Default::default();
        self.rc = Default::default();
        self.fr = Default::default();
        self.pd = Default::default();
        self.or = Default::default();
        self.kotor = true;
        self.pf.galat.clear();
    }

    /// File → Project baru (seperti HTML: semua dikosongkan kecuali block model yang sudah diimpor).
    fn pit_baru(&mut self) {
        let ok = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title("Pit Studio")
            .set_description(t("Mulai project baru? Data yang belum disimpan hilang."))
            .set_buttons(rfd::MessageButtons::OkCancel)
            .show();
        if ok != rfd::MessageDialogResult::Ok {
            return;
        }
        self.tutup_demo();
        self.tutup_pit();
        self.lapisan.retain(|l| l.jenis == impor::Jenis::Bm);
        self.pit = Some(ps_core::proyek_pit::susun(None, t("Pit baru"), &[], None));
        self.proyek = Proyek::kosong(-500.0, -500.0, 500.0, 500.0, 0.0, 0.0);
        self.jadwal = None;
        self.ada_hasil = false;
        self.nama_file = t("Pit baru").into();
        self.ps_buka = false;
        self.pilih = Pilih::Tidak;
        self.set_proyek_awal();
        self.pesan = t("Project baru. Impor topografi lewat File → Impor topografi.").into();
    }

    /// File → Buka project (.pit.json), port `pjo.onchange` (a7_out.js): project diperiksa dulu (`pjParse`); bila rusak,
    /// project yang terbuka tidak diubah.
    fn buka_pit(&mut self, path: Option<std::path::PathBuf>) {
        let Some(path) = path.or_else(|| rfd::FileDialog::new().add_filter(t("Project Pit Studio (.pit.json)"), &["json"]).pick_file()) else {
            return;
        };
        let nm = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let pj = match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| ps_core::proyek_pit::parse(&t)) {
            Ok(pj) => pj,
            Err(e) => {
                let m = tr!("Gagal membuka {}: {}\n\nProject yang sedang terbuka tidak diubah.", nm, e);
                self.pesan = tr!("⚠ Gagal membuka {}", nm);
                let _ = rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Pit Studio").set_description(m).show();
                return;
            }
        };
        // demo dibatalkan dulu supaya project pengguna yang dicadangkan, bukan project latihan
        self.tutup_demo();
        // bkSebelumBuka: keadaan sekarang dicadangkan sebelum project lain dibuka
        self.cadangkan(&format!("sebelum membuka {nm}"));
        self.pasang_pit(pj);
    }

    /// project `.pit.json` yang sudah diperiksa menjadi project aktif
    fn pasang_pit(&mut self, pj: serde_json::Value) {
        (self.zn.rl, self.zn.garis, self.bed) = (None, Vec::new(), Default::default());
        let isi = ps_core::proyek_pit::isi(&pj);
        self.tutup_pit();
        self.lapisan.retain(|l| l.jenis == impor::Jenis::Bm);
        for (i, s) in isi.topo.iter().enumerate() {
            self.lapisan.push(impor::Lapisan::dari_string(impor::Jenis::Topo, s, Some(i)));
        }
        // pit final / pit diedit dari project: ditandai asal (sudah ada di berkas, tidak ditulis ulang sebagai `fin`)
        for s in [&isi.fin, &isi.edit].into_iter().flatten() {
            self.lapisan.push(impor::Lapisan::dari_string(impor::Jenis::Desain, s, Some(usize::MAX)));
        }
        // permukaan topografi = topografi pertama yang tampil (HTML: topoZ memakai topografi aktif)
        let tp = isi.topo.iter().find(|s| s.tampil).or(isi.topo.first());
        self.permukaan = tp.and_then(|s| ps_core::tin::topografi(&s.l));
        let mut k = [f64::MAX, f64::MIN, f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        for l in self.lapisan.iter().filter(|l| l.jenis != impor::Jenis::Bm) {
            if let Some(b) = l.kotak() {
                for a in 0..3 {
                    k[2 * a] = k[2 * a].min(b[2 * a]);
                    k[2 * a + 1] = k[2 * a + 1].max(b[2 * a + 1]);
                }
            }
        }
        if k[0] > k[1] {
            k = [isi.o[0] - 500.0, isi.o[0] + 500.0, isi.o[1] - 500.0, isi.o[1] + 500.0, isi.o[2], isi.o[2]];
        }
        self.proyek = Proyek::kosong(k[0], k[2], k[1], k[3], k[4], k[5]);
        self.jadwal = None;
        self.ada_hasil = false;
        self.nama_file = isi.nama.clone();
        self.ct = Default::default();
        let mut pj = pj;
        self.or_buka(&mut pj);
        self.ct.tunda = pj.get("catch").filter(|c| c.get("V").is_some_and(|v| v.is_array())).cloned();
        ps_core::proyek_pit::sesudah_buka(&mut pj);
        self.wr.dari_project(&pj);
        self.psh_buka(pj.as_object_mut().and_then(|o| o.remove("pshell")));
        self.pit = Some(pj);
        self.bt_buka();
        self.jl_buka();
        self.ps_buka = false;
        self.pilih = Pilih::Tidak;
        self.set_proyek_awal();
        self.pesan = tr!("Dibuka: {} · {} topografi", isi.nama, isi.topo.len());
    }

    /// File → Simpan project (.pit.json): project yang dibuka disimpan dengan semua bagiannya; lapisan topografi /
    /// desain hasil impor ikut tersimpan seperti di HTML.
    fn simpan_pit(&mut self, path: Option<std::path::PathBuf>) {
        // a98 ctSave: catchment terhitung ikut tersimpan (format HTML)
        if let Some(c) = self.ct_simpan() {
            if let Some(p) = self.pit.as_mut() {
                p["catch"] = c;
            }
        }
        let mut pj = self.susun_pit();
        self.bt_simpan(&mut pj);
        pj["warna"] = self.wr.ke_project();
        self.or_simpan(&mut pj);
        if let Some(q) = self.psh_simpan() {
            pj["pshell"] = q;
        }
        let nama = pj["name"].as_str().unwrap_or_default().to_string();
        // pjName: nama project tanpa karakter terlarang
        let saran: String = nama.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
        let Some(path) = path.or_else(|| {
            rfd::FileDialog::new()
                .add_filter(t("Project Pit Studio (.pit.json)"), &["json"])
                .set_file_name(format!("{}.pit.json", if saran.is_empty() { "Pit" } else { &saran }))
                .save_file()
        }) else {
            return;
        };
        let teks = ps_core::proyek_pit::teks(&ps_core::proyek_pit::untuk_simpan(&pj));
        match std::fs::write(&path, &teks) {
            Ok(()) => {
                self.pesan = tr!("Disimpan: {}", path.display());
                // lapisan yang baru disimpan kini bagian dari project
                let mut k = 0;
                for l in self.lapisan.iter_mut().filter(|l| l.jenis == impor::Jenis::Topo) {
                    l.asal = Some(k);
                    k += 1;
                }
                pj.as_object_mut().map(|o| o.remove("orto"));
                self.pit = Some(pj);
                // Simpan project -> ikut dicadangkan (isi yang sama dengan berkas)
                if let Err(e) = self.gudang().taruh(&teks, "simpan", ps_core::cadangan_pit::sekarang_ms()) {
                    eprintln!("[Pit Studio] cadangan simpan gagal: {e}");
                }
            }
            Err(e) => laporkan_galat(t("Simpan project gagal"), &e.to_string()),
        }
    }

    /// Project yang terbuka dengan lapisan topografi yang tampil sekarang: topografi yang baru diimpor ikut dipakai
    /// *Buat pit* / Edit pit tanpa harus menyimpan project dulu.
    /// ada topografi, tetapi semua lapisannya dimatikan
    fn topo_mati(&self) -> bool {
        let mut tp = self.lapisan.iter().filter(|l| l.jenis == impor::Jenis::Topo).peekable();
        tp.peek().is_some() && tp.all(|l| !l.tampil)
    }

    fn pit_kini(&self) -> Option<serde_json::Value> {
        self.pit.is_some().then(|| self.susun_pit())
    }

    /// `pit_kini` untuk Edit pit: tanpa jepitan batas pit final (HTML: MODE = "edit")
    fn pit_edit(&self) -> Option<serde_json::Value> {
        self.pit_kini().map(|p| ps_core::proyek_pit::untuk_edit(&p))
    }

    /// Isi `.pit.json` keadaan sekarang (= isi tombol Simpan; dipakai juga cadangan otomatis).
    fn susun_pit(&self) -> serde_json::Value {
        let topo: Vec<ps_core::proyek_pit::Simpan> = self
            .lapisan
            .iter()
            .filter(|l| l.jenis == impor::Jenis::Topo)
            .map(|l| ps_core::proyek_pit::Simpan { nama: &l.nama, tampil: l.tampil, l: &l.garis, asal: l.asal })
            .collect();
        let fin = self.lapisan.iter().find(|l| l.jenis == impor::Jenis::Desain && l.asal.is_none()).map(|l| ps_core::proyek_pit::Simpan {
            nama: &l.nama,
            tampil: l.tampil,
            l: &l.garis,
            asal: None,
        });
        // nama project: dari project yang terbuka; tanpa project = "Pit baru" seperti HTML (bukan nama berkas demo)
        let nama = self.pit.as_ref().and_then(|p| p["name"].as_str()).unwrap_or(t("Pit baru")).to_string();
        ps_core::proyek_pit::susun(self.pit.as_ref(), &nama, &topo, fin.as_ref())
    }

    /// Jalankan jadwal otomatis (mesin Rust, identik v24) dan terapkan ke tampilan.
    fn jalankan_jadwal(&mut self, warnai: bool) {
        // 0.1.42 drop cut: titik string jalan pit final aktif (`apRampPts` = RES.S t='road')
        let jalan: Vec<[f64; 3]> = self.pf.hasil.as_ref().map_or(Vec::new(), |h| h.hasil.s.iter().filter(|q| q.t == "road").flat_map(|q| q.pts.iter().copied()).collect());
        if self.bt.dari_pit
            && let Err(e) = self.bt_siapkan_jalan()
        {
            self.pesan = format!("⚠ {e}");
            return;
        }
        let Some(jd) = self.jadwal.as_mut() else {
            return;
        };
        if !jalan.is_empty() {
            jd.inp.jalan = jalan;
        }
        let t0 = std::time::Instant::now();
        let man = self.bt.dari_pit && self.bt.a.manual;
        let hasil = if man {
            let k = &mut self.bt.klik;
            (k.man, k.isi_otomatis, k.n_antrean) = (true, self.bt.a.isi, k.antrean.len());
            ps_core::rencana::jalankan_pl(&jd.inp, &jd.cfg, &jd.fleet, &jd.kal, k).map(|h| h.ke_jadwal(&jd.inp, jd.fleet.len()))
        } else {
            ps_core::jadwal::jalankan_kunci(&jd.inp, &jd.cfg, &jd.fleet, &jd.kal, &self.bt.klik.kunci)
        };
        match hasil {
            Err(e) => {
                jd.ringkas = format!("⚠ {e}");
                jd.peringatan = true;
                self.pesan = jd.ringkas.clone();
            }
            Ok(h) => {
                jd.ms = t0.elapsed().as_secs_f64() * 1e3;
                let n_sel = h.selesai.iter().filter(|x| x.is_some()).count();
                jd.peringatan = h.stop.is_some();
                jd.ringkas = if let Some(s) = &h.stop {
                    pesan_henti(s, &jd.cfg)
                } else if man {
                    tr!("Rencana tambang (klik blok): {} blok selesai, {} belum.", n_sel, h.sisa.len())
                } else {
                    tr!(
                        "Rencana tambang (otomatis): {} blok selesai, {} belum{}.",
                        n_sel,
                        h.sisa.len(),
                        if h.lock_on { tr!(" · SR maks tercapai di {}% periode", h.ok_pct) } else { String::new() }
                    )
                };
                self.pesan = jd.ringkas.clone();
                self.pasang_hasil(h);
                // Klik blok: tetap di langkah 3 supaya kolom berikutnya bisa langsung diklik
                if warnai && man {
                    self.tampil.warna = ModeWarna::Periode;
                    self.un.warna = Default::default();
                    self.lini = true;
                } else if warnai {
                    self.tampil.warna = ModeWarna::Periode;
                    self.un.warna = Default::default();
                    self.langkah = 4;
                    self.lini = true;
                }
                self.kotor = true;
            }
        }
    }

    /// Hasil jadwal → periode tiap blok, kartu lini waktu dan animasi.
    fn pasang_hasil(&mut self, h: ps_core::jadwal::HasilJadwal) {
        let Some(jd) = self.jadwal.as_mut() else { return };
        let per: std::collections::HashMap<&str, u32> =
            jd.inp.blok.iter().zip(&h.selesai).filter_map(|(o, d)| d.map(|p| (o.key.as_str(), p as u32 + 1))).collect();
        for o in self.proyek.blok.iter_mut() {
            o.periode = per.get(o.key.as_str()).copied().unwrap_or(0);
        }
        self.proyek.periode = h
            .periode
            .iter()
            .map(|q| Periode {
                lab: q.lab.clone(),
                ore: q.ore,
                n: q.blok.len() as u32,
                g: q.g,
                sr: (q.ore > 0.0).then(|| q.wv / q.ore),
                meleset: q.miss || q.viol > 0,
                pakai: (q.cap > 0.0).then(|| q.vol / q.cap * 100.0),
            })
            .collect();
        jd.hasil = Some(h);
        self.gen_jadwal += 1;
        self.ada_hasil = true;
        self.tampil.sampai_periode = 0;
        self.kotor = true;
    }

    // ------------------------------------------------------------ impor berkas (tahap 4)

    fn impor_berkas(&mut self, jenis: impor::Jenis) {
        let d = match jenis {
            impor::Jenis::Bm => rfd::FileDialog::new().add_filter(t("Block model Surpac (.mdl)"), &["mdl"]),
            _ => rfd::FileDialog::new().add_filter(t("String Surpac / DXF"), &["str", "dxf"]),
        };
        let Some(path) = d.add_filter(t("Semua berkas"), &["*"]).pick_file() else {
            return;
        };
        if jenis == impor::Jenis::Bm && self.tahan_bm_besar(&path) {
            return;
        }
        let m = impor::mulai(jenis, path);
        self.pesan = tr!("Membaca {} …", m.nama);
        self.muat = Some(m);
    }

    /// Periksa pembacaan latar; pasang lapisan bila selesai.
    fn cek_muat(&mut self, ctx: &egui::Context) {
        self.cek_orto(ctx);
        self.jendela_bm(ctx);
        if self.muat.is_none()
            && self.antre.is_empty()
            && self.ct.tunda.is_none()
            && self.or.rx.is_none()
            && (self.psh.hasil.is_some() || std::env::var("PITSTUDIO_SHELL_ISI").is_err())
            && let Some(p) = self.simpan_tunda.take()
        {
            self.simpan_pit(Some(p));
        }
        if self.buat_tunda && self.muat.is_none() && self.antre.is_empty() {
            self.buat_tunda = false;
            self.buat_pit();
        }
        if self.muat.is_none()
            && let Some((j, p)) = self.antre.pop()
        {
            self.muat = Some(impor::mulai(j, p));
        }
        let Some(m) = &self.muat else { return };
        match m.ambil() {
            None => {
                self.pesan = if m.jenis == impor::Jenis::Bm { tr!("Membaca {} … {}%", m.nama, m.persen()) } else { tr!("Membaca {} …", m.nama) };
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            Some(Err(e)) => {
                self.muat = None;
                self.pesan = tr!("Gagal membaca: {}", e);
                laporkan_galat(t("Impor berkas gagal"), &e);
            }
            Some(Ok(l)) => {
                self.muat = None;
                self.pesan = match &l.bm {
                    Some(b) => tr!("Diimpor: {} · {} blok · {} ms", l.nama, angka(b.n as f64, 0), l.ms),
                    None => tr!("Diimpor: {} · {} string · {} titik · {} ms", l.nama, l.garis.len(), angka(l.n_titik() as f64, 0), l.ms),
                };
                if let Some(j) = &l.jendela {
                    self.pesan += &format!(" · {}: {j}", t("Hanya sebagian dimuat"));
                }
                if l.bad > 0 {
                    self.pesan += &tr!(" · {} titik tidak wajar dilewati", l.bad);
                }
                self.lapisan.push(l);
                let i = self.lapisan.len() - 1;
                self.pilih = Pilih::Lapisan(i);
                self.terpilih = None;
                self.zoom_lapisan(i);
            }
        }
    }

    fn zoom_lapisan(&mut self, i: usize) {
        let Some(k) = self.lapisan.get(i).and_then(|l| l.kotak()) else {
            return;
        };
        let o = self.proyek.pusat();
        let c = Vec3::new(((k[0] + k[1]) / 2.0 - o[0]) as f32, ((k[2] + k[3]) / 2.0 - o[1]) as f32, ((k[4] + k[5]) / 2.0 - o[2]) as f32);
        self.kam.target = c;
        self.kam.jarak = (((k[1] - k[0]).max(k[3] - k[2]) * 1.4) as f32).clamp(50.0, 50_000.0);
        self.kotor = true;
    }

    fn hapus_lapisan(&mut self, i: usize) {
        if i < self.lapisan.len() {
            let nm = self.lapisan.remove(i).nama;
            self.pilih = Pilih::Tidak;
            self.pesan = tr!("Lapisan dihapus: {}", nm);
            self.kotor = true;
        }
    }

    /// Bilah alat → Reset (a69): isi menurut yang sedang dikerjakan; yang belum ada tampil nonaktif.
    fn menu_reset(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(250.0);
        let edit = self.et.aktif;
        let mut baris = |ui: &mut egui::Ui, ada: bool, judul: &str, ket: &str| {
            let k = ui.add_enabled(ada, egui::Button::new(RichText::new(judul).color(BURUK)).frame(false)).clicked();
            ui.small(if ada { ket.to_owned() } else { format!("{ket} · {}", t("belum ada")) });
            k
        };
        if edit {
            if baris(ui, !self.et.undo.is_empty(), t("Batalkan semua edit"), t("kembali ke pit awal (masih bisa Ctrl+Y)")) {
                while !self.et.undo.is_empty() {
                    self.et_urung(false);
                }
                self.pesan = t("Semua edit dibatalkan. Ctrl+Y mengulangi satu per satu.").into();
                ui.close();
            }
            // a86
            if baris(ui, true, t("Tutup & buang pit ini"), t("pit dan riwayat editnya keluar dari layar")) {
                ui.close();
                if front_ui::tanya(t("Buang pit yang sedang diedit beserta riwayat editnya? Simpan project dulu bila masih diperlukan.")) {
                    self.et = Default::default();
                    self.man_lepas();
                    self.hapus_pit();
                    self.pesan = t("Pit yang diedit dibuang dari layar.").into();
                }
            }
        } else if baris(ui, self.pf.hasil.is_some(), if self.staging() { t("Hapus hasil Staging") } else { t("Hapus hasil Pit final") }, t("bentuk awal, geoteknik, jalan tetap")) {
            self.hapus_pit();
            self.pesan = if self.staging() {
                t("Hasil Staging dihapus. Bentuk awal, geoteknik dan jalan tetap: tekan ▶ Buat staging untuk membangun ulang.")
            } else {
                t("Hasil Pit final dihapus. Bentuk awal, geoteknik dan jalan tetap: tekan ▶ Buat pit untuk membangun ulang.")
            }
            .into();
            ui.close();
        }
        ui.separator();
        if baris(ui, self.ada_hasil, t("Hapus hasil jadwal"), t("jalur / urutan gali tetap")) {
            self.hapus_hasil();
            ui.close();
        }
        if baris(ui, self.jadwal_ada(), t("Kosongkan jadwal"), t("jalur, urutan, kunci & hasil dihapus · batas area tetap")) {
            ui.close();
            if front_ui::tanya(t("Kosongkan seluruh jalur, urutan gali dan hasil jadwal?")) {
                self.jadwal_kosongkan();
            }
        }
    }

    fn hapus_hasil(&mut self) {
        self.jl.hasil = None;
        if let Some(jd) = self.jadwal.as_mut() {
            // ringkasan & waktu hitung lama tidak boleh tersisa di panel Pit Schedule
            jd.ringkas.clear();
            jd.peringatan = false;
            jd.ms = 0.0;
        }
        for o in self.proyek.blok.iter_mut() {
            o.periode = 0;
        }
        self.proyek.periode.clear();
        self.ada_hasil = false;
        self.tampil.sampai_periode = 0;
        self.putar = false;
        if self.tampil.warna == ModeWarna::Periode {
            self.tampil.warna = ModeWarna::Bench;
            self.un.warna = Default::default();
        }
        self.pesan = t("Hasil jadwal dihapus.").into();
        self.kotor = true;
    }

    /// Animasi alat sedang menampilkan periode terpilih.
    fn alat_aktif(&self) -> bool {
        self.alat && self.ada_hasil && self.tampil.sampai_periode > 0 && self.jadwal.as_ref().is_some_and(|j| j.hasil.is_some())
    }

    fn bangun(&mut self) {
        self.un_kelas();
        let (un_warna, mut un_tutup) = self.un_mesh();
        let jalur = self.jl_tampil();
        self.mesh = if (self.jl.aktif && self.jl.hasil.is_some()) || self.mj_aktif() {
            Default::default()
        } else if self.alat_aktif() {
            // periode berjalan: blok periode ini tampil sampai selesai digali loader
            let t = Tampilan { sampai_periode: self.tampil.sampai_periode - 1, ..self.tampil };
            un_tutup.extend(&self.alat_gali);
            bangun_mesh_warna(&self.proyek, &t, &un_tutup, un_warna.as_deref())
        } else {
            bangun_mesh_warna(&self.proyek, &self.tampil, &un_tutup, un_warna.as_deref())
        };
        let mut mesh = std::mem::take(&mut self.mesh);
        // pit final: permukaan pit + topografi terpotong pit (cutTopo) menggantikan topografi utuh
        if !self.jl_mesh(&mut mesh, &self.proyek.pusat())
            && !self.mj_mesh(&mut mesh, &self.proyek.pusat())
            && !self.fr_mesh(&mut mesh, &self.proyek.pusat())
            && !self.mesh_pit(&mut mesh, &self.proyek.pusat())
            && let Some(tin) = &self.permukaan
        {
            ps_core::tambah_permukaan(&mut mesh, tin, &self.proyek.pusat());
        }
        if self.hr.permukaan
            && let Some(s) = self.hr.pakai().and_then(|j| j.surf.as_ref())
        {
            hauling_ui::mesh_jalan(&mut mesh, s, &self.proyek.pusat());
        }
        self.mesh_shell(&mut mesh, &self.proyek.pusat());
        self.mesh_catchment(&mut mesh, &self.proyek.pusat());
        self.mesh_rainbow(&mut mesh, &self.proyek.pusat());
        ps_core::topowarna::warnai(&mut mesh, &self.wr.topo);
        // lapisan Topografi dimatikan: permukaannya ikut hilang, bukan hanya garisnya
        if self.topo_mati() {
            impor::buang_topo(&mut mesh);
        }
        self.mesh = mesh;
        self.foto = Arc::new(self.or_mesh());
        let mut v = Vec::with_capacity(self.mesh.pos.len() * 9);
        // permukaan (topografi, pit, jadwal) selalu padat di depan; blok tambang di belakang mengikuti lapisan & keburamannya
        let nb = self.proyek.blok.len() as u32;
        self.n_padat = 0;
        for blok in [false, true] {
            if blok && !self.blok_tampil() {
                break;
            }
            for (i, p) in self.mesh.pos.iter().enumerate() {
                let k = self.mesh.tri_blok[i / 3];
                if (k < nb) != blok {
                    continue;
                }
                let mut c = self.mesh.col[i];
                if Some(k) == self.terpilih {
                    c = [1.0, 0.83, 0.23];
                }
                v.extend_from_slice(p);
                v.extend_from_slice(&self.mesh.nrm[i]);
                v.extend_from_slice(&c);
            }
            if !blok {
                self.n_padat = (v.len() / 9) as u32;
            }
        }
        self.verts = Arc::new(v);
        self.garis = Arc::new(if self.lapis_garis && !self.lx.solo { self.mesh.garis.iter().flatten().copied().collect() } else { Vec::new() });
        let mut gw = impor::vertex_garis(&self.lapisan, self.proyek.pusat(), &self.wr.topo, &|p| self.pit_tergali(p));
        if jalur {
            // kontur lama tidak melayang di atas galian; string pit tidak menutupi permukaannya
            self.jl_potong_garis(&mut gw, self.proyek.pusat());
            self.jl_kontur(&mut gw, self.proyek.pusat());
        } else {
            if self.lapis_string {
                self.garis_pit(&mut gw, self.proyek.pusat());
            }
            self.mj_garis(&mut gw, self.proyek.pusat());
        }
        self.garis_shell(&mut gw, self.proyek.pusat());
        self.garis_pangkas(&mut gw, self.proyek.pusat());
        let o = self.proyek.pusat();
        for s in self.hr.pakai().iter().flat_map(|j| &j.s) {
            let c = ps_core::hex(match s.0 { "xroad" => 0xd9480f, "xcut" => 0x862e9c, _ => 0xa0522d });
            for q in s.2.windows(2).flatten() {
                gw.extend_from_slice(&[(q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2] + 0.1) as f32]);
                gw.extend_from_slice(&c);
            }
        }
        self.garis_warna = Arc::new(gw);
        self.versi += 1;
        self.kotor = false;
    }

    // ------------------------------------------------------------ bilah menu (navy)

    fn bilah_menu(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = &mut ui.visuals_mut().widgets;
            for st in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
                st.fg_stroke.color = menu_tx();
                st.bg_stroke = Stroke::NONE;
            }
            w.inactive.weak_bg_fill = Color32::TRANSPARENT;
            w.hovered.weak_bg_fill = Color32::from_white_alpha(28);
            w.active.weak_bg_fill = Color32::from_white_alpha(40);
            w.open.weak_bg_fill = Color32::from_white_alpha(40);
            ui.label(tebal("▲ Pit Studio").color(Color32::WHITE).size(13.0));
            ui.add_space(6.0);
            ui.label(tebal(self.nama_file.as_str()).color(Color32::WHITE));
            ui.add_space(8.0);
            if ui.add(egui::Button::new(tebal(t("+ Desain baru")).color(Color32::WHITE)).fill(pri())).on_hover_text(t("Pit final dari bentuk awal: garis urat, poligon dasar / puncak, atau batas topo.")).clicked() {
                self.ke_desain_baru();
            }
            if ui
                .add_enabled(self.pit.is_some(), egui::Button::new(RichText::new(t("✎ Edit pit")).color(menu_tx())).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, redup())))
                .on_hover_text(t("Pilih pit untuk diedit: Pit final, Staging, atau pit impor."))
                .on_disabled_hover_text(t("Tersedia untuk pit dari project (data demo memakai jadwal otomatis)."))
                .clicked()
            {
                self.pf.pilih_edit = true;
            }
            ui.add_space(8.0);
            let m = |t: &str| RichText::new(format!("{t} ▾")).color(menu_tx());
            ui.menu_button(m(t("File")), |ui| {
                if ui.button(t("Project baru")).clicked() {
                    ui.close();
                    self.pit_baru();
                }
                if ui.button(t("Buka project (.pit.json)…")).clicked() {
                    ui.close();
                    self.buka_pit(None);
                }
                if ui.button(t("Simpan project (.pit.json)…")).clicked() {
                    ui.close();
                    self.simpan_pit(None);
                }
                if ui.button(t("Cadangan otomatis…")).clicked() {
                    ui.close();
                    self.cad.buka = true;
                    self.cad.pesan.clear();
                }
                ui.separator();
                if ui.button(t("Buka proyek (JSON)…")).clicked() {
                    ui.close();
                    self.buka_file();
                }
                if ui.button(t("Muat data demo")).clicked() {
                    ui.close();
                    self.tutup_demo();
                    self.muat_demo();
                }
                ui.separator();
                for (j, nm) in [
                    (impor::Jenis::Topo, t("Impor topografi (.str / .dxf)…")),
                    (impor::Jenis::Desain, t("Impor desain / string (.str / .dxf)…")),
                    (impor::Jenis::Bm, t("Impor block model (.mdl)…")),
                ] {
                    if ui.add_enabled(self.muat.is_none(), egui::Button::new(nm)).clicked() {
                        ui.close();
                        self.impor_berkas(j);
                    }
                }
                if ui.button(t("Ortofoto (gambar + world file / GeoTIFF)…")).clicked() {
                    ui.close();
                    self.or.buka = true;
                }
                ui.separator();
                if ui.button(t("Keluar")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button(m(t("Tampilan")), |ui| {
                if ui.button(t("Layar penuh (F11)")).clicked() {
                    layar_penuh(ui.ctx());
                    ui.close();
                }
                ui.separator();
                ui.label(tebal(t("Tema")));
                let g0 = tema::gelap();
                for (g, nm) in [(true, t("Gelap (gaya Pit Shell Optimization)")), (false, t("Terang (gaya HTML)"))] {
                    if ui.radio(g0 == g, nm).clicked() && g0 != g {
                        tema::pasang(ui.ctx(), g);
                        self.lx.pasang(ui.ctx());
                        tema::simpan_pref(g);
                        self.kotor = true;
                        ui.close();
                    }
                }
                ui.menu_button(t("Palet warna"), |ui| {
                    for (i, (_, nm, c)) in tema::PALET.iter().enumerate() {
                        ui.horizontal(|ui| {
                            for w in [c[1], c[0], c[5], c[8]] {
                                let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 14.0), egui::Sense::hover());
                                ui.painter().rect_filled(r, 0.0, bm3d_ui::warna32(w));
                            }
                            if ui.radio(!g0 && tema::palet() == i, i18n::t_opsi(nm).unwrap_or(nm)).clicked() {
                                tema::pasang_palet(ui.ctx(), i);
                                self.lx.pasang(ui.ctx());
                                self.kotor = true;
                                ui.close();
                            }
                        });
                    }
                    ui.small(RichText::new(t("Palet berlaku untuk tema terang. Warna data (topografi, blok, kadar) tidak berubah.")).color(redup()));
                });
                ui.separator();
                ui.menu_button(t("Ukuran tulisan"), |ui| {
                    for z in [0.9, 1.0, 1.1, 1.25, 1.35, 1.5] {
                        if ui.radio((self.lx.p.fz - z).abs() < 0.01, format!("{:.0} %", z * 100.0)).clicked() {
                            self.lx.p.fz = z;
                            self.lx.simpan();
                            self.lx.pasang(ui.ctx());
                            ui.close();
                        }
                    }
                });
                if ui.checkbox(&mut self.lx.p.tenang, t("Kurangi gerakan")).on_hover_text(t("Matikan animasi panel dan menu (berguna untuk mata yang mudah lelah / pusing)")).changed() {
                    self.lx.simpan();
                    self.lx.pasang(ui.ctx());
                }
                ui.separator();
                self.menu_pandangan(ui);
                ui.separator();
                ui.menu_button(t("Warna topografi"), |ui| self.menu_warna_topo(ui));
                if ui.button(t("Warna garis…")).clicked() {
                    self.wr.buka("Warna garis", warna_ui::STRING.iter().map(|x| x.0.to_string()).collect());
                    ui.close();
                }
                if ui.button(t("Block model 3D di dalam desain…")).clicked() {
                    self.b3_buka();
                    ui.close();
                }
                self.zn_menu(ui);
                ui.checkbox(&mut self.legenda, t("Legenda"));
                ui.add_enabled(self.ada_hasil, egui::Checkbox::new(&mut self.lini, t("Lini waktu periode")));
            });
            ui.menu_button(m(t("Desain")), |ui| {
                if ui.button(t("Pit final…")).clicked() {
                    ui.close();
                    self.pilih = Pilih::PitFinal;
                }
                if ui.button(t("▤ Desain terpandu (atas → bawah)…")).clicked() {
                    ui.close();
                    if self.pd.jalan() { self.pd.buka = true } else { self.pd.siap = true }
                }
                if ui.button(t("☰ Lantai bertingkat + jalan tengah…")).clicked() {
                    ui.close();
                    self.ter.buka = true;
                }
                if ui.button(t("⇄ Jalan penghubung dua lantai…")).clicked() {
                    ui.close();
                    self.lnk.buka = true;
                }
                if ui.add_enabled(self.pit.is_some(), egui::Button::new(t("↝ Bandingkan ramp di luar poligon…"))).clicked() {
                    ui.close();
                    self.ro_buka();
                }
                if ui.add_enabled(self.pit.is_some(), egui::Button::new(t("⚙ Rancang Otomatis…"))).clicked() {
                    ui.close();
                    self.rc.buka = true;
                }
                if ui.add_enabled(self.pit.is_some(), egui::Button::new(t("✓ Kerapian & rekomendasi…"))).clicked() {
                    ui.close();
                    self.ra.buka = true;
                }
                if ui.add_enabled(self.pit.is_some(), egui::Button::new(t("◭ Geoteknik per bench / RL…"))).clicked() {
                    ui.close();
                    self.gt.buka = true;
                }
                if ui.button(t("Hauling Road…")).clicked() {
                    ui.close();
                    self.hr_buka();
                }
                if ui.button(t("✂ Trim topografi…")).clicked() {
                    ui.close();
                    self.trim.buka = true;
                }
                if ui.add_enabled(self.pit.is_some(), egui::Button::new("Staging…")).clicked() {
                    ui.close();
                    self.pilih_jenis(true);
                }
            });
            ui.menu_button(m(t("Edit")), |ui| {
                if ui.add_enabled(self.pit.is_some(), egui::Button::new(t("▦ Front galian bulanan…"))).clicked() {
                    ui.close();
                    self.fr_buka();
                }
                ui.separator();
                if ui.add_enabled(!self.et.undo.is_empty(), egui::Button::new(t("Batalkan"))).clicked() {
                    self.et_urung(false);
                    ui.close();
                }
                if ui.add_enabled(!self.et.redo.is_empty(), egui::Button::new(t("Ulangi"))).clicked() {
                    self.et_urung(true);
                    ui.close();
                }
                ui.separator();
                if ui.add_enabled(self.pf.hasil.is_some() && !self.et.aktif && self.pf.jalan.is_none(), egui::Button::new(t("✎ Edit titik"))).clicked() {
                    self.pilih = Pilih::PitFinal;
                    self.et_mulai();
                    ui.close();
                }
            });
            ui.menu_button(m(t("Jadwal")), |ui| {
                if ui.button("Pit Schedule…").clicked() {
                    ui.close();
                    self.ps_buka = true;
                }
                if ui.add_enabled(self.jadwal.is_some(), egui::Button::new(t("▶ Jalankan jadwal otomatis"))).clicked() {
                    ui.close();
                    self.jalankan_jadwal(true);
                }
                if ui.add_enabled(self.ada_hasil, egui::Button::new(t("Hapus hasil jadwal"))).clicked() {
                    ui.close();
                    self.hapus_hasil();
                }
            });
            ui.menu_button(m(t("Laporan")), |ui| {
                if ui.add_enabled(self.ada_hasil, egui::Button::new(t("Hasil rencana"))).clicked() {
                    ui.close();
                    self.ps_buka = true;
                    self.langkah = 4;
                }
                if ui
                    .add_enabled(
                        if self.jl.aktif { self.jl.hasil.as_ref().is_some_and(|h| h.gt.is_some()) } else { !self.lap_bm.blok.is_empty() && self.ada_hasil },
                        egui::Button::new(t("Grade × tonase per periode")),
                    )
                    .on_disabled_hover_text(t("Hitung cadangan dari block model dulu (▶ Hitung cadangan), lalu jadwal otomatis."))
                    .clicked()
                {
                    ui.close();
                    self.lap_bm.per_periode = true;
                    self.lap_bm.buka = true;
                }
                if ui
                    .add_enabled(self.lap_bm.hasil.is_some(), egui::Button::new(t("Block model per bench")))
                    .on_disabled_hover_text(t("Pilih block model di Project Tree → Properti → ▶ Hitung laporan."))
                    .clicked()
                {
                    ui.close();
                    self.lap_bm.per_periode = false;
                    self.lap_bm.buka = true;
                }
            });
            ui.menu_button(m(t("Alat")), |ui| {
                if ui.button(t("Sayatan & Ukur…")).clicked() {
                    ui.close();
                    self.buka_sayatan();
                }
                if ui.selectable_label(self.kk.ukur.is_some(), t("Ukur di 3D")).clicked() {
                    ui.close();
                    self.ukur_3d(self.kk.ukur.is_none());
                }
                if ui.button(t("Layout peta…")).clicked() {
                    ui.close();
                    self.buka_layout();
                }
                if ui.button(t("Optimasi pit shell…")).clicked() {
                    ui.close();
                    self.buka_pitshell();
                }
                if ui.button(t("Catchment area…")).clicked() {
                    ui.close();
                    self.buka_catchment();
                }
                if ui.button(t("Rainbow Contour…")).clicked() {
                    ui.close();
                    self.buka_rainbow();
                }
            });
            ui.menu_button(m(t("Bantuan")), |ui| {
                ui.label(tebal(format!("Pit Studio native {VERSI}")));
                ui.small(t("Satu .exe portable · Rust + egui + wgpu"));
                ui.small(format!("GPU: {}", self.adapter));
                ui.separator();
                if ui.add(egui::Button::new(t("Pintasan keyboard & tetikus")).shortcut_text("F1")).clicked() {
                    ui.close();
                    self.kk.pintasan = true;
                }
                ui.separator();
                ui.label(tebal(t("Demo langsung (kursor bekerja sendiri)")));
                for (v, nm) in naskah_pamer::PAMER {
                    if ui.button(format!("▶ {}", nm[usize::from(i18n::bahasa() == 1)])).on_hover_text(t("±2–3 menit dengan data latihan fiktif. Project Anda kembali seperti semula sesudahnya; Esc = berhenti.")).clicked() {
                        ui.close();
                        self.demo.pamer = Some(v);
                    }
                }
                ui.separator();
                ui.label(tebal(t("Demo terpandu")));
                for (i, (id, nm)) in demo_ui::BAB.iter().enumerate() {
                    if ui.button(format!("▶ {id} · {}", nm[usize::from(i18n::bahasa() == 1)])).clicked() {
                        ui.close();
                        self.mulai_demo(i);
                    }
                }
                ui.separator();
                ui.label(tebal(t("Bahasa")));
                let b0 = i18n::bahasa();
                for (i, nm) in i18n::NAMA.iter().enumerate() {
                    if ui.radio(b0 == i, *nm).clicked() && b0 != i {
                        i18n::atur(i);
                        ui.close();
                    }
                }
            });
            ui.add_space(10.0);
            ui.label(RichText::new(tr!("▲ Bench: {} m", angka(self.proyek.bh, 0))).color(menu_tx()).small());
        });
    }

    fn menu_pandangan(&mut self, ui: &mut egui::Ui) {
        for (nm, yaw, pitch) in [
            (t("Isometrik"), -0.9f32, 0.6f32),
            (t("Atas (plan)"), -std::f32::consts::FRAC_PI_2, 1.55),
            (t("Dari selatan"), -std::f32::consts::FRAC_PI_2, 0.35),
            (t("Dari utara"), std::f32::consts::FRAC_PI_2, 0.35),
            (t("Dari timur"), 0.0, 0.35),
            (t("Dari barat"), std::f32::consts::PI, 0.35),
        ] {
            if ui.button(nm).clicked() {
                ui.close();
                self.atur_kamera(yaw, pitch);
            }
        }
    }

    // ------------------------------------------------------------ bilah alat

    fn bilah_alat(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.menu_button(t("☐ Pandangan ▾"), |ui| self.menu_pandangan(ui));
            ui.separator();
            let ada_pit = self.pit.is_some();
            if ui
                .add_enabled(ada_pit, egui::Button::selectable(self.pilih == Pilih::PitFinal && !self.staging(), t("▲ Pit final")))
                .on_disabled_hover_text(t("Buka project .pit.json dulu (File → Buka project)."))
                .clicked()
            {
                self.pilih_jenis(false);
            }
            if ui
                .add_enabled(ada_pit, egui::Button::selectable(self.pilih == Pilih::PitFinal && self.staging(), t("▦ Staging")))
                .on_hover_text(t("Tahap galian di dalam batas pit final, dengan bentuk awal dan hasil sendiri"))
                .on_disabled_hover_text(t("Buka project .pit.json dulu (File → Buka project)."))
                .clicked()
            {
                self.pilih_jenis(true);
            }
            ui.separator();
            if ui
                .add_enabled(ada_pit && self.pf.jalan.is_none(), egui::Button::selectable(false, if self.staging() { t("▶ Buat staging") } else { t("▶ Buat pit") }))
                .on_hover_text(t("Bentuk awal → bench-bench → permukaan pit & volume (mode dari dasar, tanpa jalan)"))
                .on_disabled_hover_text(t("Buka project .pit.json dulu (File → Buka project)."))
                .clicked()
            {
                self.pilih = Pilih::PitFinal;
                self.buat_pit();
            }
            self.tombol_solo(ui, t("☐ Permukaan"));
            if ui.add(egui::Button::selectable(self.legenda, t("☰ Legenda"))).clicked() {
                self.legenda = !self.legenda;
            }
            ui.separator();
            ui.menu_button(RichText::new(t("⟲ Reset")).color(BURUK), |ui| self.menu_reset(ui)).response.on_hover_text(t("Hapus hasil yang sudah dijalankan (jadwal, desain atau edit)"));
        });
    }

    // ------------------------------------------------------------ panel kiri

    fn item_tree(ui: &mut egui::Ui, nama: &str, kanan: &str, aktif: bool, bisa: bool) -> egui::Response {
        let w = ui.available_width();
        let b = egui::Button::selectable(aktif, RichText::new(format!("   {nama}")))
            .right_text(RichText::new(kanan).color(redup()).family(egui::FontFamily::Monospace))
            .min_size(Vec2::new(w, 22.0));
        let r = ui.add_enabled(bisa, b);
        if bisa { r } else { r.on_disabled_hover_text(t("Menyusul di versi native.")) }
    }

    fn panel_kiri(&mut self, ui: &mut egui::Ui) {
        let n_jenis = [impor::Jenis::Desain, impor::Jenis::Bm].iter().filter(|j| self.lapisan.iter().any(|l| l.jenis == **j)).count();
        let tinggi_lapis = 150.0 + 24.0 * (n_jenis as f32 + self.lx_baris());
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(judul_seksi("Project tree"));
        });
        ui.separator();
        let h_tree = (ui.available_height() - tinggi_lapis).max(120.0);
        egui::ScrollArea::vertical().id_salt("tree").max_height(h_tree).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            egui::CollapsingHeader::new(judul_seksi(t("Data"))).default_open(true).show_unindented(ui, |ui| {
                Self::item_tree(ui, &self.nama_file, t("proyek"), false, true);
                if Self::item_tree(ui, t("Block model 3D"), t("tampilkan"), self.pilih == Pilih::BlockModel, true).clicked() {
                    self.pilih = Pilih::BlockModel;
                    if self.lapisan.iter().any(|l| l.bm.is_some()) {
                        self.b3_buka();
                    }
                    self.terpilih = None;
                    self.kotor = true;
                }
                for i in 0..self.lapisan.len() {
                    let l = &self.lapisan[i];
                    let jenis = match l.jenis {
                        impor::Jenis::Topo => t("topografi"),
                        impor::Jenis::Desain => t("desain"),
                        impor::Jenis::Bm => ".mdl",
                    };
                    let r = Self::item_tree(ui, &l.nama, jenis, self.pilih == Pilih::Lapisan(i), true);
                    if r.clicked() {
                        self.pilih = Pilih::Lapisan(i);
                        self.terpilih = None;
                    }
                    if self.kk_lapisan(&r, i) {
                        break;
                    }
                }
            });
            egui::CollapsingHeader::new(judul_seksi(t("Desain"))).default_open(true).show_unindented(ui, |ui| {
                let kini = self.staging();
                for (stg, nm) in [(false, t("Pit final")), (true, "Staging")] {
                    let kanan = match if stg == kini { &self.pf.hasil } else { &self.sg.lain } {
                        Some(p) => tr!("{} bench", p.hasil.bench.len()),
                        None if stg == kini && self.pf.jalan.is_some() => t("membuat…").into(),
                        None => t("belum").into(),
                    };
                    if Self::item_tree(ui, nm, &kanan, self.pilih == Pilih::PitFinal && stg == kini, self.pit.is_some()).clicked() {
                        self.pilih_jenis(stg);
                    }
                }
            });
            egui::CollapsingHeader::new(judul_seksi(t("Jadwal (Pit Schedule)"))).default_open(true).show_unindented(ui, |ui| {
                let n = tr!("{} blok", self.proyek.blok.len());
                if Self::item_tree(ui, t("Fase 1"), &n, self.pilih == Pilih::Jadwal, true).clicked() {
                    self.pilih = Pilih::Jadwal;
                    self.ps_buka = true;
                }
            });
            egui::CollapsingHeader::new(judul_seksi(t("Keluaran"))).default_open(true).show_unindented(ui, |ui| {
                if Self::item_tree(ui, t("Sayatan"), "", self.say.buka, true).clicked() {
                    if self.say.buka {
                        self.say.buka = false;
                    } else {
                        self.buka_sayatan();
                    }
                }
                if Self::item_tree(ui, t("Layout peta"), "", self.ly.buka, true).clicked() {
                    if self.ly.buka {
                        self.ly.buka = false;
                    } else {
                        self.buka_layout();
                    }
                }
                if Self::item_tree(ui, t("Hasil & volume"), "", false, self.ada_hasil).clicked() {
                    self.ps_buka = true;
                    self.langkah = 4;
                }
                if Self::item_tree(ui, t("Ekspor"), "", false, self.pf.hasil.is_some()).clicked() {
                    self.pilih = Pilih::PitFinal;
                    self.terpilih = None;
                }
            });
        });
        // LAPISAN di bagian bawah, seperti HTML
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add_space(4.0);
            let mut ubah = false;
            if self.zn_ada() {
                let mut on = !self.zn.sembunyi;
                Self::lapis(ui, &mut on, Color32::from_rgb(0xae, 0x3e, 0xc9), t("Zona geoteknik"), true);
                self.zn.sembunyi = !on;
            }
            if self.jl.aktif && !self.jl.tugas.is_empty() {
                ubah |= Self::lapis(ui, &mut self.jl.garis, Color32::from_rgb(0xc9, 0xa7, 0x7a), t("Pit Schedule · jalur & batas"), true);
                ubah |= Self::lapis(ui, &mut self.jl.alat, Color32::from_rgb(0xf2, 0xb7, 0x05), t("Pit Schedule · alat & DT"), self.jl.hasil.is_some());
                let ada = self.jl.hasil.is_some();
                ubah |= Self::lapis(ui, &mut self.jl.kontur, Color32::from_rgb(0x3d, 0x26, 0x08), t("Pit Schedule · kontur teras"), ada && self.jl.tampil);
                ubah |= Self::lapis(ui, &mut self.jl.tampil, Color32::from_rgb(0xe8, 0x59, 0x0c), t("Pit Schedule · permukaan"), ada);
            }
            if self.say.buka && self.say.hasil.is_some() {
                Self::lapis(ui, &mut self.say.di_3d, Color32::from_rgb(0xe8, 0x59, 0x0c), t("Sayatan · garis A→B"), true);
            }
            if self.pf.hasil.is_some() {
                Self::lapis(ui, &mut self.lapis_label, tx(), t("Label RL"), true);
                ubah |= self.lapis_string(ui);
            }
            ubah |= Self::lapis(ui, &mut self.lapis_garis, tx(), t("Blok tambang · garis kerangka"), true);
            ubah |= Self::lapis(ui, &mut self.lapis_warna, Color32::from_rgb(0x7c, 0xc3, 0x5a), t("Blok tambang · warna"), true);
            for (j, warna, nm) in [
                (impor::Jenis::Bm, Color32::from_rgb(0xf0, 0x8c, 0x00), t("Block model · batas")),
                (impor::Jenis::Desain, Color32::from_rgb(0xe0, 0x31, 0x31), t("Desain / string")),
                (impor::Jenis::Topo, Color32::from_rgb(0x5f, 0x8a, 0x3a), t("Topografi")),
            ] {
                let ada = self.lapisan.iter().any(|l| l.jenis == j);
                if !ada && j != impor::Jenis::Topo {
                    continue;
                }
                let mut on = ada && self.lapisan.iter().any(|l| l.jenis == j && l.tampil);
                if Self::lapis(ui, &mut on, warna, nm, ada) {
                    self.lapisan.iter_mut().filter(|l| l.jenis == j).for_each(|l| l.tampil = on);
                    ubah = true;
                }
            }
            self.or_lapisan(ui);
            ubah |= self.lx_lapisan(ui);
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                ui.label(judul_seksi(t("Lapisan")));
            });
            ui.separator();
            if ubah {
                self.kotor = true;
            }
        });
    }

    fn lapis(ui: &mut egui::Ui, on: &mut bool, warna: Color32, nama: &str, bisa: bool) -> bool {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            let c = ui.add_enabled(bisa, egui::Checkbox::without_text(on));
            let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 12.0), egui::Sense::hover());
            ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(3.0, warna));
            let l = ui.add_enabled(bisa, egui::Label::new(nama));
            if !bisa {
                l.on_disabled_hover_text(t("Impor topografi lewat menu File."));
            }
            c.changed()
        })
        .inner
    }

    // ------------------------------------------------------------ panel kanan (Properti)

    fn panel_kanan(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            for (i, nm) in [(0u8, t("Properti")), (1, t("Data"))] {
                if ui.add(egui::Button::selectable(self.ktab == i, judul_seksi(nm))).clicked() {
                    self.ktab = i;
                }
            }
        });
        ui.separator();
        if self.ktab == 1 {
            egui::ScrollArea::vertical().id_salt("data").auto_shrink([false, false]).show(ui, |ui| {
                Frame::new().inner_margin(Margin::symmetric(10, 4)).show(ui, |ui| self.panel_data(ui));
            });
            return;
        }
        let pad = Frame::new().inner_margin(Margin::symmetric(10, 4));
        let tinggi = ui.available_height();
        egui::ScrollArea::vertical().id_salt("prop").auto_shrink([false, false]).show(ui, |ui| {
            pad.show(ui, |ui| {
                if let Some(o) = self.terpilih.and_then(|i| self.proyek.blok.get(i as usize)).cloned() {
                    ui.label(tebal(tr!("Blok tambang {}", o.key)));
                    ui.add_space(4.0);
                    egui::Grid::new("prop").num_columns(2).striped(true).spacing([14.0, 5.0]).show(ui, |ui| {
                        let mut baris = |k: &str, v: String| {
                            ui.label(RichText::new(k).color(redup()));
                            ui.label(v);
                            ui.end_row();
                        };
                        baris(t("Bench (k)"), o.k.to_string());
                        baris(t("Elevasi"), format!("RL {}–{}", angka(o.k as f64 * self.proyek.bh, 0), angka((o.k + 1) as f64 * self.proyek.bh, 0)));
                        baris(t("Strip / blok"), format!("{} / {}", o.s, o.b));
                        baris(t("Volume"), tr!("{} BCM", angka(o.vol, 0)));
                        baris("Ore", format!("{} t", angka(o.ore, 0)));
                        baris(t("Kadar"), o.g.map_or("–".into(), |g| format!("{} g/t", angka(g, 2))));
                        // waste & SR blok (tooltip blok HTML a54): dari masukan jadwal (hasil cadangan block model)
                        if let Some(wv) = self.jadwal.as_ref().and_then(|jd| jd.inp.blok.iter().find(|b| b.key == o.key)).and_then(|b| b.wv) {
                            baris("Waste", tr!("{} BCM", angka(wv, 0)));
                            if o.ore > 0.0 {
                                baris("SR", format!("{} BCM/t", angka(wv / o.ore, 2)));
                            }
                        }
                        let per = if o.periode == 0 { t("belum terjadwal").into() } else { self.proyek.periode[o.periode as usize - 1].lab.clone() };
                        baris(t("Periode tambang"), per);
                    });
                    ui.add_space(6.0);
                    if ui.button(t("Lepas pilihan")).clicked() {
                        self.terpilih = None;
                        self.kotor = true;
                    }
                } else if let Pilih::Lapisan(i) = self.pilih
                    && i < self.lapisan.len()
                {
                    self.properti_lapisan(ui, i);
                } else if self.pilih == Pilih::PitFinal {
                    self.properti_pit_final(ui);
                } else if self.pilih == Pilih::BlockModel {
                    ui.label(tebal(t("Block model 3D")));
                    ui.add_space(4.0);
                    ui.label(t("Warna blok"));
                    let w0 = self.tampil.warna;
                    for (m, nm) in [
                        (ModeWarna::Bench, t("Per bench")),
                        (ModeWarna::OreWaste, t("Ore / waste")),
                        (ModeWarna::Kadar, t("Kadar")),
                        (ModeWarna::Periode, t("Periode tambang")),
                    ] {
                        if ui.radio(self.un.warna == Default::default() && self.tampil.warna == m, nm).clicked() {
                            self.tampil.warna = m;
                            self.kotor |= std::mem::take(&mut self.un.warna) != Default::default();
                        }
                    }
                    self.un_properti(ui);
                    ui.add_space(4.0);
                    let (k0, k1) = rentang_bench(&self.proyek);
                    let b0 = (self.tampil.bench_min, self.tampil.bench_maks);
                    ui.label(t("Bench ditampilkan"));
                    ui.add(egui::Slider::new(&mut self.tampil.bench_min, k0..=k1).text(t("dari")));
                    ui.add(egui::Slider::new(&mut self.tampil.bench_maks, k0..=k1).text(t("sampai")));
                    if self.tampil.bench_min > self.tampil.bench_maks {
                        self.tampil.bench_maks = self.tampil.bench_min;
                    }
                    if w0 != self.tampil.warna || b0 != (self.tampil.bench_min, self.tampil.bench_maks) {
                        self.kotor = true;
                    }
                } else {
                    ui.add_space((tinggi - 90.0).max(0.0));
                    ui.label(RichText::new(t("Pilih objek di Project Tree atau perintah di menu — pengaturannya tampil di sini.")).color(redup()).small());
                    ui.add_space(6.0);
                    ui.label(RichText::new(t("Klik sebuah blok di 3D untuk melihat propertinya.")).color(redup()).small());
                }
            });
        });
    }

    /// Tab Data (gaya Pit Shell Optimization): ringkasan block model, berkas, tabel per bench & per periode (klik baris = sorot di 3D).
    fn panel_data(&mut self, ui: &mut egui::Ui) {
        let p = &self.proyek;
        ui.label(tebal(t("Blok tambang")));
        let (k0, k1) = rentang_bench(p);
        let vol: f64 = p.blok.iter().map(|o| o.vol).sum();
        let ore: f64 = p.blok.iter().map(|o| o.ore).sum();
        let met: f64 = p.blok.iter().map(|o| o.ore * o.g.unwrap_or(0.0)).sum();
        egui::Grid::new("dbm").num_columns(2).spacing([14.0, 3.0]).show(ui, |ui| {
            let mut b = |k: &str, v: String| {
                ui.label(RichText::new(k).color(redup()));
                ui.label(v);
                ui.end_row();
            };
            b(t("Jumlah blok"), angka(p.blok.len() as f64, 0));
            if !p.blok.is_empty() {
                b(t("Grid"), format!("{} × {}", p.nx, p.ny));
                b(t("Tinggi bench"), format!("{} m", angka(p.bh, 0)));
                b(t("Bench"), format!("{} (RL {}–{})", k1 - k0 + 1, angka(k0 as f64 * p.bh, 0), angka((k1 + 1) as f64 * p.bh, 0)));
                b(t("Volume"), tr!("{} BCM", angka(vol, 0)));
                b("Ore", format!("{} t @ {} g/t", angka(ore, 0), angka(if ore > 0.0 { met / ore } else { 0.0 }, 2)));
            }
        });
        ui.add_space(8.0);
        ui.label(tebal(t("Berkas data")));
        if self.lapisan.is_empty() {
            ui.label(RichText::new(t("belum ada berkas dimuat")).color(redup()).small());
        }
        let mut buka = None;
        egui::Grid::new("dfile").num_columns(2).striped(true).spacing([14.0, 3.0]).show(ui, |ui| {
            for (i, l) in self.lapisan.iter().enumerate() {
                let jn = match l.jenis {
                    impor::Jenis::Topo => t("topografi"),
                    impor::Jenis::Desain => t("desain"),
                    impor::Jenis::Bm => "block model",
                };
                ui.label(RichText::new(jn).color(redup()));
                // rinci: Properti lapisan itu
                if ui.add(egui::Label::new(l.nama.as_str()).truncate().sense(egui::Sense::click())).on_hover_text(t("Klik = rincian di Properti")).clicked() {
                    buka = Some(i);
                }
                ui.end_row();
            }
        });
        let ds: Vec<(&str, Option<&Arc<ps_core::pit_final::PitFinal>>)> = if self.staging() {
            vec![(t("Pit final"), self.sg.lain.as_ref()), ("Staging", self.pf.hasil.as_ref())]
        } else {
            vec![(t("Pit final"), self.pf.hasil.as_ref()), ("Staging", self.sg.lain.as_ref())]
        };
        if ds.iter().any(|d| d.1.is_some()) {
            ui.add_space(8.0);
            ui.label(tebal(t("Desain")));
            egui::Grid::new("ddesain").num_columns(4).striped(true).spacing([14.0, 3.0]).show(ui, |ui| {
                for h in ["", t("Bench"), t("Volume"), t("String")] {
                    ui.label(RichText::new(h).small().color(redup()));
                }
                ui.end_row();
                for (nm, p) in ds.iter().filter_map(|d| d.1.map(|p| (d.0, p))) {
                    ui.label(nm);
                    ui.label(p.hasil.bench.len().to_string());
                    ui.label(tr!("{} m³", angka(p.vol.tot, 0)));
                    ui.label(p.hasil.s.len().to_string());
                    ui.end_row();
                }
            });
        }
        if let Some(i) = buka {
            (self.pilih, self.ktab) = (Pilih::Lapisan(i), 0);
            return;
        }
        if p.blok.is_empty() {
            return;
        }
        ui.add_space(8.0);
        ui.label(tebal(t("Per bench")));
        ui.label(RichText::new(t("Klik baris = tampilkan bench itu saja di 3D; klik lagi = semua bench.")).color(redup()).small());
        let mut per: Vec<(i32, usize, f64, f64, f64)> = Vec::new();
        for k in (k0..=k1).rev() {
            let bs: Vec<_> = p.blok.iter().filter(|o| o.k == k).collect();
            if bs.is_empty() {
                continue;
            }
            let o: f64 = bs.iter().map(|o| o.ore).sum();
            let m: f64 = bs.iter().map(|o| o.ore * o.g.unwrap_or(0.0)).sum();
            per.push((k, bs.len(), bs.iter().map(|o| o.vol).sum(), o, if o > 0.0 { m / o } else { 0.0 }));
        }
        let bh = p.bh;
        let mut pilih_k = None;
        egui::Grid::new("dbench").num_columns(5).striped(true).spacing([10.0, 2.0]).show(ui, |ui| {
            for h in [t("Lantai RL"), t("Blok"), "BCM", t("Ore t"), "g/t"] {
                ui.label(RichText::new(h).small().color(redup()));
            }
            ui.end_row();
            for &(k, n, v, o, g) in &per {
                let aktif = self.tampil.bench_min == k && self.tampil.bench_maks == k;
                if ui.add(egui::Button::selectable(aktif, angka(k as f64 * bh, 0))).clicked() {
                    pilih_k = Some(k);
                }
                ui.label(n.to_string());
                ui.label(angka(v, 0));
                ui.label(angka(o, 0));
                ui.label(if o > 0.0 { angka(g, 2) } else { "–".into() });
                ui.end_row();
            }
        });
        if let Some(k) = pilih_k {
            if self.tampil.bench_min == k && self.tampil.bench_maks == k {
                self.tampil.bench_min = k0;
                self.tampil.bench_maks = k1;
            } else {
                self.tampil.bench_min = k;
                self.tampil.bench_maks = k;
            }
            self.kotor = true;
        }
        if self.ada_hasil && !self.proyek.periode.is_empty() {
            ui.add_space(8.0);
            ui.label(tebal(t("Per periode jadwal")));
            ui.label(RichText::new(t("Klik baris = tampilkan pit pada akhir periode itu.")).color(redup()).small());
            let mut pilih_p = None;
            egui::Grid::new("dper").num_columns(5).striped(true).spacing([10.0, 2.0]).show(ui, |ui| {
                for h in [t("Periode"), t("Blok"), t("Ore t"), "g/t", "SR"] {
                    ui.label(RichText::new(h).small().color(redup()));
                }
                ui.end_row();
                for (i, q) in self.proyek.periode.iter().enumerate() {
                    let aktif = self.tampil.sampai_periode == i as u32 + 1;
                    let teks = if q.meleset { RichText::new(&q.lab).color(BURUK) } else { RichText::new(&q.lab) };
                    if ui.add(egui::Button::selectable(aktif, teks)).clicked() {
                        pilih_p = Some(i as u32 + 1);
                    }
                    ui.label(q.n.to_string());
                    ui.label(angka(q.ore, 0));
                    ui.label(q.g.map_or("–".into(), |g| angka(g, 2)));
                    ui.label(q.sr.map_or("–".into(), |v| angka(v, 2)));
                    ui.end_row();
                }
            });
            if let Some(i) = pilih_p {
                self.tampil.sampai_periode = i;
                self.kotor = true;
            }
        }
    }

    fn properti_lapisan(&mut self, ui: &mut egui::Ui, i: usize) {
        let l = &self.lapisan[i];
        ui.label(tebal(l.nama.as_str()));
        ui.add_space(4.0);
        let baris = |ui: &mut egui::Ui, k: &str, v: String| {
            ui.label(RichText::new(k).color(redup()));
            ui.label(v);
            ui.end_row();
        };
        egui::Grid::new("prop_lap").num_columns(2).striped(true).spacing([14.0, 5.0]).show(ui, |ui| {
            let jenis = match l.jenis {
                impor::Jenis::Topo => t("Topografi"),
                impor::Jenis::Desain => t("Desain / string"),
                impor::Jenis::Bm => t("Block model Surpac (.mdl v4)"),
            };
            baris(ui, t("Jenis"), jenis.into());
            baris(ui, t("Ukuran berkas"), format!("{} KB", angka(l.ukuran as f64 / 1024.0, 0)));
            baris(ui, t("Waktu baca"), format!("{} ms", l.ms));
            if let Some(j) = &l.jendela {
                ui.label(RichText::new(t("Hanya sebagian dimuat")).color(egui::Color32::from_rgb(0xf0, 0x8c, 0x00)));
                ui.add(egui::Label::new(RichText::new(j).color(egui::Color32::from_rgb(0xf0, 0x8c, 0x00))).wrap());
                ui.end_row();
            }
            if let Some(m) = &l.bm {
                let k = &m.kepala;
                baris(ui, t("Nama model"), k.nama.clone());
                baris(ui, t("Blok"), angka(m.n as f64, 0));
                baris(ui, "Origin", format!("{} / {} / {}", angka(k.origin[0], 1), angka(k.origin[1], 1), angka(k.origin[2], 1)));
                baris(ui, t("Blok akar"), format!("{}×{}×{} m", k.root[0], k.root[1], k.root[2]));
                let s = m.sub_min();
                baris(ui, t("Sub-blok terkecil"), format!("{}×{}×{} m", s[0], s[1], s[2]));
                baris(ui, t("Ukuran blok"), impor::ukuran_blok(m));
                baris(ui, t("Level octree maks"), m.level_maks.to_string());
            } else {
                baris(ui, t("String"), l.garis.len().to_string());
                baris(ui, t("Titik"), angka(l.n_titik() as f64, 0));
                if l.bad > 0 {
                    baris(ui, t("Titik tidak wajar"), tr!("{} dilewati", l.bad));
                }
            }
            if let Some(k) = l.kotak() {
                baris(ui, "E", format!("{} – {}", angka(k[0], 1), angka(k[1], 1)));
                baris(ui, "N", format!("{} – {}", angka(k[2], 1), angka(k[3], 1)));
                baris(ui, "RL", format!("{} – {}", angka(k[4], 1), angka(k[5], 1)));
                baris(ui, t("Luas bentang"), format!("{} ha", angka((k[1] - k[0]) * (k[3] - k[2]) / 1e4, 1)));
            }
        });
        if !l.per_nomor.is_empty() {
            ui.add_space(6.0);
            ui.label(tebal(t("Nomor string")));
            egui::Grid::new("prop_sn").num_columns(4).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                for h in [t("No."), t("String"), t("Titik"), t("Deskripsi")] {
                    ui.label(RichText::new(h).color(redup()).small());
                }
                ui.end_row();
                for x in &l.per_nomor {
                    ui.label(if x.sn == 8 { tebal(x.sn.to_string()).color(BURUK) } else { RichText::new(x.sn.to_string()) });
                    ui.label(x.n_string.to_string());
                    ui.label(angka(x.n_titik as f64, 0));
                    ui.add(egui::Label::new(x.desk.as_str()).truncate());
                    ui.end_row();
                }
            });
            if l.per_nomor.iter().any(|x| x.sn == 8) {
                ui.small(t("String 8 = batas desain (merah)."));
            }
        }
        if let Some(m) = &l.bm {
            ui.add_space(6.0);
            ui.label(tebal(t("Atribut")));
            egui::Grid::new("prop_atr").num_columns(2).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                for a in &m.kepala.atribut {
                    let isi = l.atribut.iter().find(|x| x.0 == a.nama).map(|x| x.1.clone()).unwrap_or_default();
                    let nm = if a.kalkulasi { format!("{} ƒ", a.nama) } else { a.nama.clone() };
                    ui.label(RichText::new(nm).color(redup())).on_hover_text(if a.kalkulasi { a.ekspresi.as_str() } else { "" });
                    ui.add(egui::Label::new(isi).truncate());
                    ui.end_row();
                }
            });
            for c in &m.catatan {
                ui.small(RichText::new(c).color(BURUK));
            }
            if let Some(w) = &m.peringatan {
                ui.small(RichText::new(w).color(BURUK));
            }
            ui.small(t("Ditampilkan sebagai kotak batas."));
        }
        if l.bm.is_some() {
            self.properti_aturan(ui, i);
            self.properti_cadangan(ui, i);
            self.properti_lapbm(ui, i);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(t("Zoom ke data")).clicked() {
                self.zoom_lapisan(i);
            }
            if ui.button(RichText::new(t("Hapus lapisan")).color(BURUK)).clicked() {
                self.hapus_lapisan(i);
            }
        });
    }

    /// Bagian "Cadangan per blok tambang" di Properti block model.
    fn properti_cadangan(&mut self, ui: &mut egui::Ui, i: usize) {
        ui.add_space(8.0);
        ui.separator();
        ui.label(tebal(t("Cadangan per blok tambang")));
        if self.proyek.hitung.is_none() {
            ui.small(RichText::new(t("Proyek ini belum membawa data hitung cadangan (ekspor ulang dari Pit Studio HTML 0.1.39+).")).color(redup()));
            return;
        }
        if ui
            .button(tebal(t("▶ Hitung cadangan")))
            .on_hover_text(t("Ore, kadar dan waste tiap blok tambang dari block model ini; jadwal otomatis dijalankan ulang."))
            .clicked()
        {
            self.hitung_cadangan(i);
        }
        if let Some(r) = &self.cadangan {
            ui.add_space(4.0);
            egui::Grid::new("hasil_cad").num_columns(2).striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                let mut baris = |k: String, v: String| {
                    ui.label(RichText::new(k).color(redup()));
                    ui.label(v);
                    ui.end_row();
                };
                baris(t("Block model").into(), r.bm.clone());
                baris(t("Blok tambang").into(), r.n.to_string());
                for (nm, ton, g) in &r.kelas {
                    baris(nm.clone(), format!("{} t @ {} g/t", angka(*ton, 0), angka(*g, 2)));
                }
                baris(t("Total ore").into(), format!("{} t @ {} g/t", angka(r.ore, 0), angka(r.g, 2)));
                baris("Waste".into(), format!("{} BCM", angka(r.waste, 0)));
                baris("SR".into(), if r.sr.is_finite() { format!("{} BCM/t", angka(r.sr, 2)) } else { "–".into() });
                baris(t("Permukaan").into(), if r.presisi { t("TIN presisi (topografi & desain)").into() } else { t("grid kotak hitung").into() });
                baris(t("Cara").into(), if r.proporsional { t("Proporsional").into() } else { t("Cara pusat (Surpac)").into() });
                baris(t("Waktu hitung").into(), format!("{} ms", r.ms));
            });
        }
    }

    fn hitung_cadangan(&mut self, i: usize) {
        let t0 = std::time::Instant::now();
        if self.siap.is_none() {
            match ps_core::cadangan::siapkan(&self.proyek) {
                Ok(s) => self.siap = Some(s),
                Err(e) => {
                    laporkan_galat(t("Hitung cadangan gagal"), &e);
                    return;
                }
            }
        }
        let (Some(s), Some(l)) = (self.siap.as_mut(), self.lapisan.get(i)) else {
            return;
        };
        let Some(m) = l.bm.as_ref() else { return };
        if let Some(a) = &self.aturan_ui {
            s.aturan = a.clone();
        }
        let h = match s.hitung(Some(m)) {
            Ok(h) => h,
            Err(e) => {
                laporkan_galat(t("Hitung cadangan gagal"), &e);
                return;
            }
        };
        let kelas = &s.aturan.kelas;
        let nk = kelas.len();
        let (mut ore, mut met, mut wv) = (0.0, 0.0, 0.0);
        let mut kt = vec![(0.0, 0.0); nk];
        for o in &h.blok {
            ore += o.ore;
            met += o.met;
            wv += o.wv;
            for k in 0..nk {
                kt[k].0 += o.t[k];
                kt[k].1 += o.gt[k];
            }
        }
        // perbarui blok tambang (periode lama dipertahankan sampai jadwal dijalankan ulang) dan masukan jadwal
        let per: std::collections::HashMap<String, u32> = self.proyek.blok.iter().map(|o| (o.key.clone(), o.periode)).collect();
        self.proyek.blok = h
            .blok
            .iter()
            .map(|o| ps_core::Blok {
                key: o.key(),
                k: o.k,
                s: o.s,
                b: o.b,
                vol: o.vol,
                ore: o.ore,
                g: Some(o.g),
                periode: per.get(&o.key()).copied().unwrap_or(0),
            })
            .collect();
        if let Some(jd) = self.jadwal.as_mut() {
            let sa: std::collections::HashMap<String, Option<f64>> = jd.inp.blok.iter().map(|o| (o.key.clone(), o.s_attr)).collect();
            jd.inp.blok = h
                .blok
                .iter()
                .map(|o| ps_core::jadwal::BlokJ {
                    key: o.key(),
                    k: o.k,
                    s: o.s,
                    b: o.b,
                    vol: o.vol,
                    ore: o.ore,
                    met: o.met,
                    g: Some(o.g),
                    waste: o.waste,
                    wv: Some(o.wv),
                    i0: o.i0,
                    i1: o.i1,
                    j0: o.j0,
                    j1: o.j1,
                    s_attr: sa.get(&o.key()).copied().flatten(),
                })
                .collect();
        }
        self.lap_bm.blok = h.blok.clone();
        self.lap_bm.kelas = kelas.clone();
        self.lap_bm.bm = l.nama.clone();
        self.cadangan = Some(RingkasCadangan {
            bm: l.nama.clone(),
            n: h.blok.len(),
            kelas: kelas.iter().zip(&kt).map(|(k, (t, gt))| (k.nama.clone(), *t, if *t > 0.0 { gt / t } else { 0.0 })).collect(),
            ore,
            g: if ore > 0.0 { met / ore } else { 0.0 },
            waste: wv,
            sr: if ore > 0.0 { wv / ore } else { f64::INFINITY },
            presisi: h.presisi,
            proporsional: s.aturan.proporsional,
            ms: t0.elapsed().as_millis(),
        });
        self.terpilih = None;
        self.kotor = true;
        self.jalankan_jadwal(false);
        self.pesan = tr!(
            "Cadangan dihitung: {} blok tambang · {} t ore @ {} g/t · SR {} BCM/t — jadwal otomatis dijalankan ulang.",
            h.blok.len(),
            angka(ore, 0),
            angka(if ore > 0.0 { met / ore } else { 0.0 }, 2),
            if ore > 0.0 { angka(wv / ore, 2) } else { "–".into() }
        );
    }

    // ------------------------------------------------------------ 3D

    fn panel_3d(&mut self, ui: &mut egui::Ui) {
        let (rect, resp) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
        self.rect_3d = rect;
        let vp0 = self.kam.vp(rect.width() / rect.height().max(1.0));
        let et_pakai = self.bed_masukan(ui, &resp, rect, vp0) || self.kuas_masukan(ui, &resp, rect, vp0) || self.et_masukan(ui, &resp, rect, vp0) || self.pd_masukan(ui, &resp, rect, vp0) || self.ct_masukan(ui, &resp, rect, vp0);
        if !et_pakai && resp.dragged_by(egui::PointerButton::Primary) {
            let d = resp.drag_delta();
            self.kam.yaw -= d.x * 0.008;
            self.kam.pitch = (self.kam.pitch + d.y * 0.008).clamp(0.05, 1.55);
        }
        if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) {
            let d = resp.drag_delta();
            let s = self.kam.jarak * 0.0015;
            let (sy, cy) = self.kam.yaw.sin_cos();
            let kanan = Vec3::new(-sy, cy, 0.0);
            let maju = Vec3::new(-cy, -sy, 0.0);
            self.kam.target += (-kanan * d.x + maju * d.y) * s;
        }
        if resp.hovered() {
            let sc = ui.input(|i| i.smooth_scroll_delta.y);
            if sc != 0.0 {
                self.kam.jarak = (self.kam.jarak * (1.0 - sc * 0.0015)).clamp(20.0, 50_000.0);
            }
        }
        let aspek = rect.width() / rect.height().max(1.0);
        let vp = self.kam.vp(aspek);
        self.ambil_tunggal();
        // digitasi: garis karet mengikuti kursor (bidang RL, tanpa raycast per frame)
        if self.dig.aktif.is_some() {
            self.dig.hover = resp.hover_pos().and_then(|m| {
                let nx = (m.x - rect.left()) / rect.width() * 2.0 - 1.0;
                let ny = 1.0 - (m.y - rect.top()) / rect.height() * 2.0;
                let inv = vp.inverse();
                let a = inv * Vec4::new(nx, ny, 0.0, 1.0);
                let b = inv * Vec4::new(nx, ny, 1.0, 1.0);
                let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
                self.dig_titik(a, (b - a).normalize(), None)
            });
            let sh = ui.input(|i| i.modifiers.shift);
            self.dig.hover = self.dig.hover.map(|p| self.dga_terapkan(p, sh));
        }
        if !et_pakai
            && resp.clicked()
            && let Some(m) = resp.interact_pointer_pos()
        {
            let nx = (m.x - rect.left()) / rect.width() * 2.0 - 1.0;
            let ny = 1.0 - (m.y - rect.top()) / rect.height() * 2.0;
            let inv = vp.inverse();
            let a = inv * Vec4::new(nx, ny, 0.0, 1.0);
            let b = inv * Vec4::new(nx, ny, 1.0, 1.0);
            let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
            let arah = (b - a).normalize();
            let hit = raycast(&self.mesh, a, arah);
            if self.ukur_klik(m, rect, vp) {
            } else if self.hr.ambil.is_some() {
                if let Some(p) = self.dig_titik(a, arah, hit.map(|h| h.1)) {
                    self.hr_klik([p[0], p[1]]);
                }
            } else if self.dig.aktif.is_some() {
                if let Some(p) = self.dig_titik(a, arah, hit.map(|h| h.1)) {
                    self.dig_klik(p, resp.double_clicked(), ui.input(|i| i.modifiers.shift));
                }
            } else if self.ct.pilih {
                // titik keluaran: kena mesh, selain itu bidang datar z lokal 0
                let jt = hit.map(|h| h.1).or_else(|| (arah.z.abs() > 1e-6).then(|| -a.z / arah.z).filter(|&v| v > 0.0));
                if let Some(jt) = jt {
                    let q = a + arah * jt;
                    let o = self.proyek.pusat();
                    self.ct_klik_3d([q.x as f64 + o[0], q.y as f64 + o[1]]);
                }
            } else if self.say.pilih > 0 {
                // kena mesh → titik kena; selain itu perpotongan dengan bidang datar RL pusat (z lokal 0)
                let jt = hit.map(|h| h.1).or_else(|| (arah.z.abs() > 1e-6).then(|| -a.z / arah.z).filter(|&v| v > 0.0));
                if let Some(jt) = jt {
                    let q = a + arah * jt;
                    let o = self.proyek.pusat();
                    self.say_klik_3d([q.x as f64 + o[0], q.y as f64 + o[1]]);
                }
            } else {
                self.terpilih = hit.map(|x| x.0).filter(|&i| i < ps_core::TOPO && self.blok_tampil());
                if let Some(i) = self.terpilih {
                    self.bt_klik(i as usize, ui.input(|i| i.modifiers.shift));
                }
            }
            self.kotor = true;
            // panel Properti sudah digambar di frame ini — minta frame berikutnya agar langsung terisi
            ui.ctx().request_repaint();
        }
        self.langkah_alat(ui.ctx());
        if self.kotor {
            self.bangun();
        }
        self.b3_perbarui();
        self.ag_tick(ui.ctx());
        if !et_pakai {
            self.b3_kursor(&resp, rect, vp);
        }
        ui.painter().rect_filled(rect, 0.0, latar_3d());
        ui.painter().add(eframe::egui_wgpu::Callback::new_paint_callback(
            rect,
            render3d::Gambar {
                mvp: vp,
                versi: self.versi,
                verts: self.verts.clone(),
                n_padat: self.n_padat,
                blok_op: self.lx.p.op,
                garis: self.garis.clone(),
                dinamis: self.din.clone(),
                garis_warna: self.garis_warna.clone(),
                potong: self.potong_3d(),
                kotak: self.b3.inst.clone(),
                versi_kotak: self.b3.versi,
                kotak_atur: self.b3.gpu(self.lx.solo),
                foto: self.foto.clone(),
                foto_op: self.or_op(),
            },
        ));
        self.say_overlay_3d(ui, rect, vp);
        self.ct_overlay_3d(ui, rect, vp);
        self.dig_overlay_3d(ui, rect, vp);
        self.dig_keping(ui.ctx(), rect);
        self.et_overlay_3d(ui, rect, vp);
        self.man_overlay(ui, rect, vp);
        self.hr_overlay(ui, rect, vp);
        self.psh_overlay(ui, rect, vp);
        self.kk_overlay(ui, rect, vp);
        self.kk_menu(&resp, rect, vp);
        self.kartu_info(ui, rect);
    }

    /// Kartu ringkasan di pojok kiri atas 3D (seperti #agbar HTML).
    /// Area kerja bertab (gaya Pit Shell Optimization): 3D · Level plan · Section · Split · Log.
    /// a34: mode ambil titik di 3D saling eksklusif; yang baru dinyalakan mematikan yang lama
    fn ambil_tunggal(&mut self) {
        let a = [self.dig.aktif.is_some(), self.hr.ambil.is_some(), self.ct.pilih, self.say.pilih > 0];
        if a.iter().filter(|v| **v).count() > 1 {
            let baru = (0..4).find(|&i| a[i] && !self.ambil[i]).unwrap_or(0);
            let mati = |i: usize| i != baru && a[i];
            if mati(0) {
                self.dig_batal();
            }
            if mati(1) {
                self.hr.ambil = None;
            }
            if mati(2) {
                self.ct.pilih = false;
            }
            if mati(3) {
                self.say.pilih = 0;
            }
            self.ambil = std::array::from_fn(|i| i == baru);
        } else {
            self.ambil = a;
        }
    }

    fn area_kerja(&mut self, ui: &mut egui::Ui) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, panel());
        Frame::new().fill(toolbar()).stroke(Stroke::new(1.0, garis())).inner_margin(Margin::symmetric(6, 2)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                for (i, nm) in [(3u8, t("Split")), (1, t("Level plan")), (2, t("Section")), (0, "3D"), (4, t("Log"))] {
                    if ui.add(egui::Button::selectable(self.vtab == i, nm)).clicked() && self.vtab != i {
                        // sayatan yang dibuka oleh tab Section / Split ditutup lagi saat tabnya ditinggalkan
                        if matches!(self.vtab, 2 | 3) && !matches!(i, 2 | 3) {
                            self.say_tutup_tab();
                        }
                        self.vtab = i;
                        if i == 1 {
                            self.atur_kamera(-std::f32::consts::FRAC_PI_2, 1.55);
                        }
                    }
                }
            });
        });
        self.ps_dok(ui);
        if self.vtab == 1 && !self.plan_awal {
            self.plan_awal = true;
            self.atur_kamera(-std::f32::consts::FRAC_PI_2, 1.55);
        }
        let r = ui.available_rect_before_wrap();
        match self.vtab {
            2 => {
                Frame::new().fill(panel()).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    self.say_tab(ui);
                });
            }
            3 => {
                let kiri = egui::Rect::from_min_max(r.min, egui::pos2(r.center().x - 2.0, r.max.y));
                let kanan = egui::Rect::from_min_max(egui::pos2(r.center().x + 2.0, r.min.y), r.max);
                ui.scope_builder(egui::UiBuilder::new().max_rect(kiri), |ui| self.panel_3d(ui));
                ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(kiri.max.x, r.min.y), egui::pos2(kanan.min.x, r.max.y)), 0.0, garis());
                ui.scope_builder(egui::UiBuilder::new().max_rect(kanan), |ui| {
                    Frame::new().fill(panel()).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        self.say_tab(ui);
                    });
                });
            }
            4 => {
                Frame::new().fill(kotak()).inner_margin(Margin::same(8)).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                        if self.log.is_empty() {
                            ui.label(RichText::new(t("Belum ada pesan.")).color(redup()));
                        }
                        for l in &self.log {
                            ui.label(RichText::new(l).monospace().size(11.5));
                        }
                    });
                });
            }
            _ => self.panel_3d(ui),
        }
    }

    fn kartu_info(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let ag = self.ag_ada();
        if self.proyek.blok.is_empty() && !ag {
            return;
        }
        let (mut ore, mut met, mut vol) = (0.0, 0.0, 0.0);
        for o in &self.proyek.blok {
            ore += o.ore;
            met += o.ore * o.g.unwrap_or(0.0);
            vol += o.vol;
        }
        let (mut tw, mut to) = (0.0, 0.0);
        if let Some(jd) = &self.jadwal {
            for o in &jd.inp.blok {
                tw += o.wv.unwrap_or(o.vol);
                to += o.ore;
            }
        }
        let area = egui::Area::new(egui::Id::unique("agbar")).fixed_pos(rect.min + Vec2::new(8.0, 8.0)).order(egui::Order::Middle);
        area.show(ui.ctx(), |ui| {
            Frame::new()
                .fill(kotak().gamma_multiply(0.95))
                .stroke(Stroke::new(1.0, garis()))
                .corner_radius(3)
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    // tidak menimpa panel di sebelah area 3D yang sempit
                    ui.set_max_width((rect.width() - 34.0).max(160.0));
                    if ag {
                        self.ag_kartu(ui);
                    }
                    if self.proyek.blok.is_empty() {
                        return;
                    }
                    if ag {
                        ui.separator();
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label(tebal(t(if ag { "Blok tambang" } else { "Block model" })).color(pri()));
                        ui.label(tr!(" · {} blok · ", self.proyek.blok.len()));
                        ui.label(tebal(tr!("{} t ore", singkat(ore))));
                        if ore > 0.0 {
                            ui.label(format!(" @ {} g/t", angka(met / ore, 2)));
                        }
                        ui.label(tr!(" · {} BCM", singkat(vol)));
                        if to > 0.0 {
                            ui.label(tr!(" · SR {} BCM/t", angka(tw / to, 2)));
                        }
                    });
                    let lab = if self.tampil.sampai_periode == 0 {
                        t("sebelum menambang").to_string()
                    } else {
                        tr!("setelah periode {}", self.proyek.periode[self.tampil.sampai_periode as usize - 1].lab)
                    };
                    ui.label(RichText::new(tr!("tampilan: {} · klik blok = properti", lab)).small().color(redup()));
                });
        });
    }

    // ------------------------------------------------------------ legenda

    fn jendela_legenda(&mut self, ctx: &egui::Context) {
        // legenda bench / kadar / periode hanya bila ada blok tambang
        if !self.legenda || self.rect_3d == egui::Rect::NOTHING || (self.proyek.blok.is_empty() && !(self.b3.on && !self.b3.inst.is_empty()) && !self.shell_legenda_ada()) {
            return;
        }
        let area = egui::Area::new(egui::Id::unique("legenda")).order(egui::Order::Middle);
        // letak hasil seret diingat relatif terhadap sudut kiri atas 3D; bawaan pojok kanan bawah
        let area = match self.lx.p.lg {
            Some(p) => area.fixed_pos(self.rect_3d.min + Vec2::from(p)),
            None => area.pivot(egui::Align2::RIGHT_BOTTOM).fixed_pos(self.rect_3d.right_bottom() - Vec2::new(8.0, 8.0)),
        };
        let r = area.constrain_to(self.rect_3d).show(ctx, |ui| {
            Frame::new().fill(kotak()).stroke(Stroke::new(1.0, garis())).corner_radius(3).show(ui, |ui| {
                ui.set_width(if self.lx.p.lg_min { 130.0 } else { 212.0 });
                let kepala = Frame::new().fill(toolbar()).inner_margin(Margin::symmetric(8, 4)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(judul_seksi(t("Legenda")));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new("×").frame(false)).on_hover_text(t("Tutup (tampilkan lagi: tombol Legenda di bilah alat)")).clicked() {
                                self.legenda = false;
                            }
                            let (s, tip) = if self.lx.p.lg_min { ("▢", t("Buka legenda")) } else { ("–", t("Perkecil jadi strip")) };
                            if ui.add(egui::Button::new(s).frame(false)).on_hover_text(tip).clicked() {
                                self.lx.p.lg_min = !self.lx.p.lg_min;
                                self.lx.simpan();
                            }
                        });
                    });
                });
                let mut judul = kepala.response.rect;
                judul.max.x -= 50.0;
                let seret = ui.interact(judul, ui.id().with("seret"), egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::Move);
                if self.lx.p.lg_min {
                    return seret;
                }
                Frame::new().inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
                    let kotak = |ui: &mut egui::Ui, c: [f32; 3], t: &str| {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 11.0), egui::Sense::hover());
                            ui.painter().rect_filled(r, 1.0, Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8));
                            ui.label(RichText::new(t).small());
                        });
                    };
                    self.b3_legenda(ui);
                    self.shell_legenda(ui);
                    if self.proyek.blok.is_empty() {
                        return;
                    }
                    if !self.mj_aktif() && self.un_legenda(ui) {
                        return;
                    }
                    match self.tampil.warna {
                        ModeWarna::Periode if self.mj_aktif() => self.mj_legenda(&kotak, ui),
                        ModeWarna::Periode => {
                            let n = self.proyek.periode.len();
                            if n == 0 {
                                ui.small(t("Belum ada jadwal."));
                            } else {
                                kotak(ui, ps_core::palet_periode(0.0), &tr!("periode awal ({})", self.proyek.periode[0].lab));
                                kotak(ui, ps_core::palet_periode(0.5), t("tengah"));
                                kotak(ui, ps_core::palet_periode(1.0), &tr!("periode akhir ({})", self.proyek.periode[n - 1].lab));
                                kotak(ui, ps_core::hex(0x868e96), t("belum terjadwal"));
                            }
                        }
                        ModeWarna::OreWaste => {
                            kotak(ui, [0.92, 0.66, 0.12], "ore");
                            kotak(ui, [0.55, 0.52, 0.48], "waste");
                        }
                        ModeWarna::Kadar => {
                            kotak(ui, ps_core::palet(0.0), t("kadar rendah"));
                            kotak(ui, ps_core::palet(1.0), t("kadar tinggi"));
                            kotak(ui, [0.55, 0.52, 0.48], "waste");
                        }
                        ModeWarna::Bench => {
                            let (k0, k1) = rentang_bench(&self.proyek);
                            kotak(ui, ps_core::palet(1.0), &tr!("bench atas (RL {})", angka(((k1 + 1) as f64) * self.proyek.bh, 0)));
                            kotak(ui, ps_core::palet(0.5), t("bench tengah"));
                            kotak(ui, ps_core::palet(0.0), &tr!("bench bawah (RL {})", angka(k0 as f64 * self.proyek.bh, 0)));
                        }
                    }
                });
                seret
            })
            .inner
        });
        let seret = r.inner;
        if seret.dragged() {
            let p = r.response.rect.min - self.rect_3d.min + seret.drag_delta();
            self.lx.p.lg = Some(p.into());
        }
        if seret.drag_stopped() {
            self.lx.simpan();
        }
    }

    // ------------------------------------------------------------ Pit Schedule (popup 4 langkah)

    /// Pit Schedule didok di sisi kanan area kerja (gaya Pit Shell Optimization; dulu jendela terapung yang menutupi 3D).
    fn ps_dok(&mut self, ui: &mut egui::Ui) {
        let mut dok = self.ps_buka;
        let mut buka = true;
        egui::Panel::right("psdok")
            .default_size(560.0)
            .size_range(380.0..=900.0)
            .resizable(true)
            .frame(Frame::new().fill(panel()).stroke(Stroke::new(1.0, garis())))
            .drag_to_open(false)
            .show_collapsible(ui, &mut dok, |ui| {
                Frame::new().fill(navy()).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(tebal(t("◷ Pit Schedule")).color(menu_tx()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new(RichText::new("×").color(menu_tx())).frame(false)).clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                Frame::new().inner_margin(Margin::same(8)).show(ui, |ui| {
                    self.tab_langkah(ui);
                    ui.add_space(6.0);
                    ui.label(RichText::new(t("Ikuti langkah 1 → 4. Judul langkah menunjukkan apa yang perlu dilakukan.")).small().color(redup()));
                    if let Some(jd) = &self.jadwal
                        && !jd.ringkas.is_empty()
                    {
                        let (bg, bdw) = if jd.peringatan {
                            if tema::gelap() { (Color32::from_rgb(0x3A, 0x2E, 0x18), Color32::from_rgb(0xE0, 0xAA, 0x30)) } else { (Color32::from_rgb(0xFF, 0xF4, 0xE5), Color32::from_rgb(0xd9, 0x77, 0x06)) }
                        } else {
                            (kotak(), bd())
                        };
                        Frame::new().fill(bg).stroke(Stroke::new(1.0, bdw)).corner_radius(3).inner_margin(Margin::symmetric(8, 5)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(&jd.ringkas).small());
                        });
                    }
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.langkah {
                        1 => self.langkah_data(ui),
                        2 => self.langkah_blok(ui),
                        3 => self.langkah_urutan(ui),
                        _ => self.langkah_hasil(ui),
                    });
                });
            });
        self.ps_buka &= dok && buka;
    }

    fn tab_langkah(&mut self, ui: &mut egui::Ui) {
        let nb = self.proyek.blok.len();
        let ore: f64 = self.proyek.blok.iter().map(|o| o.ore).sum();
        let sub = [
            tr!("grid {} × {}", self.proyek.nx, self.proyek.ny),
            tr!("{} blok · {} t ore", nb, singkat(ore)),
            if self.ada_hasil { tr!("{} blok · {} periode", nb, self.proyek.periode.len()) } else { t("belum dijalankan").into() },
            if self.ada_hasil { tr!("selesai {}", self.proyek.periode.last().map_or("", |p| p.lab.as_str())) } else { "–".into() },
        ];
        let judul = [t("Data & area"), t("Blok tambang"), t("Urutan gali"), t("Hasil & laporan")];
        let selesai = [true, true, self.ada_hasil, self.ada_hasil];
        ui.columns(4, |cols| {
            for i in 0..4 {
                let ui = &mut cols[i];
                let aktif = self.langkah as usize == i + 1;
                let fr = Frame::new()
                    .fill(if aktif { kotak() } else { toolbar() })
                    .stroke(Stroke::new(1.0, if aktif { pri() } else { garis() }))
                    .corner_radius(3)
                    .inner_margin(Margin::symmetric(6, 4));
                let r = fr
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            egui::Frame::new().fill(pri()).corner_radius(2).inner_margin(Margin::symmetric(4, 0)).show(ui, |ui| {
                                ui.label(tebal((i + 1).to_string()).color(Color32::WHITE).size(11.0));
                            });
                            ui.label(tebal(judul[i]).size(11.5));
                            if selesai[i] {
                                ui.label(RichText::new("✓").color(OK));
                            }
                        });
                        ui.label(RichText::new(&sub[i]).size(10.0).color(redup()));
                    })
                    .response
                    .interact(egui::Sense::click());
                if r.clicked() {
                    self.langkah = i as u8 + 1;
                }
            }
        });
    }

    fn kartu(ui: &mut egui::Ui, isi: impl FnOnce(&mut egui::Ui)) {
        Frame::new().fill(kotak()).stroke(Stroke::new(1.0, bd())).corner_radius(3).inner_margin(Margin::same(8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            isi(ui)
        });
        ui.add_space(6.0);
    }

    fn langkah_data(&mut self, ui: &mut egui::Ui) {
        if self.pit.is_some() {
            self.bt_data(ui);
            return;
        }
        let p = &self.proyek;
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Data & area")));
            ui.label(tr!("Sumber: {}", self.nama_file));
            ui.label(tr!("Grid kotak hitung: {} × {} · tinggi bench {} m", p.nx, p.ny, angka(p.bh, 0)));
            ui.label(RichText::new(t("Batas fase dan topografi diambil dari data proyek (impor .str / .dtm menyusul di versi native).")).small().color(redup()));
        });
    }

    fn langkah_blok(&mut self, ui: &mut egui::Ui) {
        if self.pit.is_some() {
            self.bt_blok(ui);
            if self.proyek.blok.is_empty() {
                return;
            }
        }
        let (k0, k1) = rentang_bench(&self.proyek);
        let (mut ore, mut vol) = (0.0, 0.0);
        for o in &self.proyek.blok {
            ore += o.ore;
            vol += o.vol;
        }
        let n_ore = self.proyek.blok.iter().filter(|o| o.ore > 0.0).count();
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Blok tambang")));
            egui::Grid::new("blk").num_columns(2).spacing([14.0, 4.0]).show(ui, |ui| {
                for (k, v) in [
                    (t("Jumlah blok"), tr!("{} ({} blok ore)", self.proyek.blok.len(), n_ore)),
                    (t("Bench"), tr!("{} bench · RL {}–{}", k1 - k0 + 1, angka(k0 as f64 * self.proyek.bh, 0), angka((k1 + 1) as f64 * self.proyek.bh, 0))),
                    (t("Volume total"), tr!("{} BCM", angka(vol, 0))),
                    ("Ore", format!("{} t", angka(ore, 0))),
                ] {
                    ui.label(RichText::new(k).color(redup()));
                    ui.label(v);
                    ui.end_row();
                }
            });
        });
        if ui.button(t("Tampilkan pengaturan Block model 3D")).clicked() {
            self.pilih = Pilih::BlockModel;
        }
    }

    fn langkah_urutan(&mut self, ui: &mut egui::Ui) {
        let dari_pit = self.bt.dari_pit;
        if dari_pit || self.pit.is_some() {
            self.bt_urutan(ui);
            if self.jl.aktif {
                return;
            }
        }
        let man = dari_pit && self.bt.a.manual;
        let Some(jd) = self.jadwal.as_mut() else {
            Self::kartu(ui, |ui| {
                ui.label(t("Hitung blok tambang dulu di langkah 2."));
            });
            return;
        };
        let mut jalan = false;
        if !dari_pit {
            Self::kartu(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(tebal(t("Cara gali")));
                ui.add(egui::Button::selectable(true, t("Otomatis")));
                ui.add_enabled(false, egui::Button::selectable(false, t("Klik blok"))).on_disabled_hover_text(t("Menyusul di versi native."));
            });
            ui.label(RichText::new(tr!("Periode: {}", jd.kal_info)).small().color(redup()));
            });
        }
        let (tg, sq) = (&mut jd.cfg.tg, &mut jd.cfg.sq);
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Target per periode")));
            ui.label(RichText::new(t("(opsional — kosong = tanpa batas)")).small().color(redup()));
            let mut srmax = cfg_num(tg, "srmax");
            let mut pct = cfg_num(tg, "srpct");
            ui.horizontal(|ui| {
                ui.label(t("SR maks"));
                ui.add(egui::DragValue::new(&mut srmax).range(0.0..=50.0).speed(0.1).max_decimals(2));
                ui.label(RichText::new("BCM/t").small().color(redup()));
            });
            ui.horizontal(|ui| {
                ui.label(t("Kuncian SR maks wajib di"));
                ui.add(egui::DragValue::new(&mut pct).range(0.0..=100.0).speed(1.0).suffix(" %"));
                ui.label(t("periode"));
            });
            cfg_set(tg, "srmax", cfg_num(tg, "srmax"), srmax);
            cfg_set(tg, "srpct", cfg_num(tg, "srpct"), pct);
        });
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Aturan penggalian")));
            ui.label(RichText::new(t("urutan fisik · pengupasan · fleet")).small().color(redup()));
            // Klik blok: urutan mengikuti klik; strategi hanya untuk mode otomatis
            if man {
                for (k, nm) in [("prec", t("Lereng kerja: kerucut ke segala arah")), ("acc", t("Akses: bench yang dibuka melebar dari bukaan yang ada"))] {
                    let mut v = cfg_bool(sq, k);
                    ui.checkbox(&mut v, nm);
                    cfg_set(sq, k, cfg_bool(sq, k), v);
                }
                ui.label(RichText::new(t("Klik yang melanggar aturan tetap digali, periodenya ditandai merah di lini waktu.")).small().color(redup()));
                return;
            }
            let mut st = cfg_str(sq, "str");
            let st0 = st.clone();
            if st.is_empty() {
                st = "ore".into();
            }
            ui.horizontal(|ui| {
                ui.label(t("Strategi gali"));
                egui::ComboBox::from_id_salt("str").selected_text(strategi_nama(&st)).show_ui(ui, |ui| {
                    for (v, nm) in STRATEGI {
                        ui.selectable_value(&mut st, v.to_string(), t(nm));
                    }
                });
            });
            if st != st0 && !(st0.is_empty() && st == "ore") {
                sq.insert("str".into(), json!(st));
            }
            let radial = st == "pusat" || st == "tepi";
            let mut maxd = cfg_num(sq, "maxd").max(1.0) as i64;
            ui.horizontal_wrapped(|ui| {
                ui.label(t("Blok di atas harus habis dulu; beda bench antar blok tetangga maks"));
                ui.add(egui::DragValue::new(&mut maxd).range(1..=10));
            });
            cfg_set(sq, "maxd", cfg_num(sq, "maxd").max(1.0) as i64, maxd);
            let mut prec = cfg_bool(sq, "prec");
            ui.checkbox(&mut prec, t("Lereng kerja: kerucut ke segala arah"));
            cfg_set(sq, "prec", cfg_bool(sq, "prec"), prec);
            // a105: sudut lereng hanya tampil bila relevan (kerucut aktif atau strategi radial)
            if prec || radial {
                let sl0 = if cfg_num(sq, "slope") > 0.0 { cfg_num(sq, "slope") } else { 25.0 };
                let mut sl = sl0;
                ui.horizontal(|ui| {
                    ui.label(t("    lereng kerja maks"));
                    ui.add(egui::DragValue::new(&mut sl).range(1.0..=88.0).speed(0.5).suffix("°"));
                });
                cfg_set(sq, "slope", sl0, sl);
            }
            let mut acc = cfg_bool(sq, "acc");
            ui.checkbox(&mut acc, t("Akses: bench yang dibuka melebar dari bukaan yang ada"));
            cfg_set(sq, "acc", cfg_bool(sq, "acc"), acc);
            ui.label(RichText::new(petunjuk_aturan(sq, self.proyek.bh, radial)).small().color(redup()));
            // 0.1.42 aturan tambang: bench baru dibuka dari jalan angkut (drop cut) · lantai kerja bench atas
            let mut ramp = cfg_bool(sq, "ramp");
            ui.checkbox(&mut ramp, t("Bench baru dibuka dari jalan angkut (drop cut)"))
                .on_hover_text(t("Blok pertama sebuah bench harus dekat jalan pit pada elevasi bench itu — alat dan truk masuk lewat ramp. Bench tanpa jalan pada elevasinya tidak dibatasi."));
            cfg_set(sq, "ramp", cfg_bool(sq, "ramp"), ramp);
            let mut lead2 = cfg_num(sq, "lead2").max(0.0) as i64;
            ui.horizontal(|ui| {
                ui.label(t("Lantai kerja: bench bawah dibuka setelah bench atas tergali"))
                    .on_hover_text(t("Bench bawah baru dibuka setelah bench di atasnya tergali sekian blok (atau habis): cukup ruang untuk excavator dan dump truck."));
                ui.add(egui::DragValue::new(&mut lead2).range(0..=50));
                ui.label(RichText::new(t("blok (0 = mati)")).small().color(redup()));
            });
            cfg_set(sq, "lead2", cfg_num(sq, "lead2").max(0.0) as i64, lead2);
            let mut expo = cfg_num(sq, "expo");
            ui.horizontal(|ui| {
                ui.label(t("Stok ore terbuka min"));
                ui.add(egui::DragValue::new(&mut expo).range(0.0..=20.0).speed(0.1));
                ui.label(RichText::new(t("periode (0 = mati)")).small().color(redup()));
            });
            cfg_set(sq, "expo", cfg_num(sq, "expo"), expo);
            let mut sep = cfg_num(sq, "sep") as i64;
            ui.horizontal(|ui| {
                ui.label(t("Jarak aman antar fleet"));
                ui.add(egui::DragValue::new(&mut sep).range(0..=20));
                ui.label(t("blok"));
            });
            cfg_set(sq, "sep", cfg_num(sq, "sep") as i64, sep);
            // pola loading tidak dipakai pada strategi radial (sama dengan HTML)
            if !radial {
                let dir0 = cfg_str(sq, "dir");
                let mut dir = dir0.clone();
                ui.horizontal(|ui| {
                    ui.label(t("Pola loading dari arah"));
                    let nm = ARAH.iter().find(|a| a.0 == dir).map_or(t(ARAH[0].1), |a| t(a.1));
                    egui::ComboBox::from_id_salt("dir").selected_text(nm).show_ui(ui, |ui| {
                        for (v, n) in ARAH {
                            ui.selectable_value(&mut dir, v.to_string(), t(n));
                        }
                    });
                });
                cfg_set(sq, "dir", dir0, dir);
            }
            ui.add_space(4.0);
            ui.label(RichText::new(strategi_hint(&st)).small().color(redup()));
        });
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(tebal(t("▶ Jalankan")).color(Color32::WHITE)).fill(pri()).min_size(Vec2::new(110.0, 26.0))).clicked() {
                jalan = true;
            }
            if jd.ms > 0.0 {
                ui.label(RichText::new(tr!("dihitung dalam {} ms", angka(jd.ms, 0))).small().color(redup()));
            }
        });
        if jalan {
            self.jalankan_jadwal(true);
        }
        self.cb_panel(ui);
    }

    /// Laporan CSV hasil rencana (ps_core::laporan) → file pilihan pengguna.
    fn simpan_csv(&mut self) {
        let Some(jd) = &self.jadwal else { return };
        let Some(h) = &jd.hasil else { return };
        let nama = if self.nama_file.is_empty() { "rencana".to_string() } else { self.nama_file.trim_end_matches(".json").to_string() };
        let mut csv = ps_core::laporan::csv_rencana(&nama, h, &jd.inp, &jd.fleet);
        let fl: Vec<String> = (0..jd.fleet.len()).map(|i| self.bt.a.fleet.get(i).filter(|_| self.bt.dari_pit).map_or(format!("Fleet {}", i + 1), |f| f.nm.clone())).collect();
        csv += &format!("\n{}\n", ps_core::laporan::csv_blok(h, &jd.inp, &fl).replace("\r\n", "\n"));
        // kait uji / video: PITSTUDIO_CSV=berkas.csv → simpan tanpa dialog
        let pilih = std::env::var_os("PITSTUDIO_CSV").map(Into::into).or_else(|| {
            rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(format!("rencana_tambang_{nama}.csv")).save_file()
        });
        let Some(path) = pilih else {
            return;
        };
        // BOM UTF-8 agar Excel membaca huruf non-ASCII (—, ×) dengan benar
        match std::fs::write(&path, [&[0xEF, 0xBB, 0xBF][..], csv.as_bytes()].concat()) {
            Ok(()) => self.pesan = tr!("Laporan disimpan: {}", path.display()),
            Err(e) => self.pesan = tr!("⚠ Gagal menyimpan laporan: {}", e),
        }
    }

    fn langkah_hasil(&mut self, ui: &mut egui::Ui) {
        if !self.ada_hasil {
            Self::kartu(ui, |ui| {
                ui.label(t("Belum ada hasil. Atur di langkah 3 lalu ▶ Jalankan."));
            });
            return;
        }
        if self.jl.aktif && self.jl.hasil.is_some() {
            self.jl_hasil(ui);
            return;
        }
        Self::kartu(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(tebal(t("Tampilan 3D")));
                let muka = self.bt.muka;
                if ui.add(egui::Button::selectable(!muka && self.tampil.warna == ModeWarna::Periode, t("Blok"))).clicked() {
                    self.mj_set(false);
                }
                if ui.add(egui::Button::selectable(muka, t("Permukaan"))).clicked() {
                    self.mj_set(true);
                }
                ui.add_space(8.0);
                if ui.add(egui::Button::selectable(self.lini, t("lini waktu"))).clicked() {
                    self.lini = !self.lini;
                }
            });
            ui.label(
                RichText::new(if self.bt.muka {
                    t("Permukaan: topografi diturunkan oleh blok yang selesai sampai periode terpilih. Pilih periode di lini waktu atau tekan ▶ untuk memutar.")
                } else {
                    t("Blok: warna menurut urutan periode (awal biru → akhir merah); geser lini waktu untuk melihat galian tiap periode.")
                })
                    .small()
                    .color(redup()),
            );
        });
        let n_mel = self.proyek.periode.iter().filter(|p| p.meleset).count();
        Self::kartu(ui, |ui| {
            egui::CollapsingHeader::new(tebal(t("▦ Hasil rencana")).color(pri())).id_salt("hasil").default_open(false).show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    egui::Grid::new("tabel").num_columns(6).striped(true).spacing([12.0, 3.0]).show(ui, |ui| {
                        for h in [t("Periode"), t("Ore (t)"), t("Kadar"), "SR", t("Blok"), t("Kap.")] {
                            ui.label(tebal(h).size(11.0));
                        }
                        ui.end_row();
                        for p in &self.proyek.periode {
                            let c = if p.meleset { BURUK } else { tx() };
                            ui.label(RichText::new(&p.lab).color(c));
                            ui.label(angka(p.ore, 0));
                            ui.label(p.g.map_or("–".into(), |g| angka(g, 2)));
                            ui.label(RichText::new(p.sr.map_or("–".into(), |s| angka(s, 2))).color(c));
                            ui.label(p.n.to_string());
                            ui.label(p.pakai.map_or("–".into(), |u| format!("{}%", angka(u, 0))));
                            ui.end_row();
                        }
                    });
                });
            });
            ui.horizontal(|ui| {
                let ada = self.jadwal.as_ref().is_some_and(|j| j.hasil.is_some());
                if ui
                    .add_enabled(ada, egui::Button::new(t("⇩ CSV")))
                    .on_hover_text(t("Simpan laporan rencana (.csv): tabel per periode, produktivitas fleet, sisa cadangan"))
                    .on_disabled_hover_text(t("Jalankan rencana dulu (▶ Jalankan) untuk membuat laporan."))
                    .clicked()
                {
                    self.simpan_csv();
                }
                let sp = self.tampil.sampai_periode;
                for (n, nm, tip) in [
                    (1, "⇩ Face position (.str)", "Garis batas galian per bench sesudah periode terpilih; tanpa periode terpilih: semua periode, satu nomor string per periode (.str Surpac)"),
                    (2, "⇩ Permukaan periode (.dxf)", "Permukaan sesudah periode terpilih sebagai 3DFACE (.dxf)"),
                ] {
                    if ui.add_enabled(ada && (n == 1 || sp > 0), egui::Button::new(t(nm))).on_hover_text(t(tip)).on_disabled_hover_text(t("Pilih periode di lini waktu dulu.")).clicked() {
                        self.mj_ekspor(n, None);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(tr!("{} periode meleset target", n_mel)).small().color(if n_mel > 0 { BURUK } else { redup() }));
                });
            });
        });
        self.cb_panel(ui);
    }

    // ------------------------------------------------------------ lini waktu (bawah 3D)

    fn lini_waktu(&mut self, ui: &mut egui::Ui) {
        let np = self.proyek.periode.len() as u32;
        let mut sp = self.tampil.sampai_periode;
        // jalur alat: hasilnya selalu permukaan, tanpa blok / animasi loader
        let jalur = self.jl.aktif && self.jl.hasil.is_some();
        ui.horizontal(|ui| {
            if ui.add_enabled(sp > 0, egui::Button::new("◀").min_size(Vec2::new(30.0, 24.0))).clicked() {
                sp -= 1;
                self.putar = false;
            }
            let ik = if self.putar { "❚❚" } else { "▶" };
            if ui.add(egui::Button::new(ik).min_size(Vec2::new(30.0, 24.0))).on_hover_text(t("Putar / jeda")).clicked() {
                self.putar = !self.putar;
                if self.putar && sp >= np {
                    sp = 0;
                }
            }
            if ui.add(egui::Button::new("▶|").min_size(Vec2::new(30.0, 24.0))).on_hover_text(t("Ke periode terakhir")).clicked() {
                sp = np;
                self.putar = false;
            }
            let lab = if sp == 0 { t("Sebelum menambang").to_string() } else { tr!("Setelah {}", self.proyek.periode[sp as usize - 1].lab) };
            ui.label(tebal(lab));
            if ui.add_enabled(!jalur, egui::Button::selectable(!jalur && !self.bt.muka && self.tampil.warna == ModeWarna::Periode, t("Blok"))).clicked() {
                self.mj_set(false);
            }
            if jalur {
                let _ = ui.selectable_label(true, t("Permukaan"));
            } else if ui.add(egui::Button::selectable(self.bt.muka, t("Permukaan"))).clicked() {
                self.mj_set(true);
                sp = sp.max(1);
            }
            ui.separator();
            let klik = ui
                .selectable_label(if jalur { self.jl.alat } else { self.alat }, t("Animasi alat"))
                .on_hover_text(t("Loader & hauler bergerak mengikuti urutan gali periode terpilih"))
                .clicked();
            if klik && jalur {
                self.jl.alat = !self.jl.alat;
            } else if klik {
                self.alat = !self.alat;
                self.bt.muka = false;
                self.alat_kunci = (0, 0);
                self.alat_gali.clear();
                if self.alat && sp == 0 {
                    sp = 1;
                }
                self.tampil.warna = ModeWarna::Periode;
                self.un.warna = Default::default();
                self.kotor = true;
            }
            if (if jalur { self.jl.alat } else { self.alat }) && ui.button(format!("{}×", self.alat_spd)).on_hover_text(t("Kecepatan animasi")).clicked() {
                self.alat_spd = if self.alat_spd >= 4.0 { 1.0 } else { self.alat_spd * 2.0 };
                self.alat_kunci = (0, 0);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new("×").frame(false)).clicked() {
                    self.lini = false;
                }
                ui.label(RichText::new(t("garis merah = target tidak tercapai · klik periode = lihat di 3D")).small().color(redup()));
            });
        });
        // roda tetikus biasa menggulir lini waktu ke samping
        ui.style_mut().always_scroll_the_only_direction = true;
        egui::ScrollArea::horizontal().id_salt("kartu").auto_shrink([false, true]).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (i, p) in self.proyek.periode.iter().enumerate() {
                    let pilih = sp as usize == i + 1;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(66.0, 82.0), egui::Sense::click());
                    if i == 0 {
                        self.kartu0 = Some(r.center());
                    }
                    let pt = ui.painter();
                    pt.rect_filled(r, 2.0, if pilih { sorot() } else { kotak() });
                    pt.rect_stroke(
                        r,
                        2.0,
                        Stroke::new(
                            1.0,
                            if p.meleset {
                                BURUK
                            } else if pilih {
                                pri()
                            } else {
                                bd()
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                    pt.rect_filled(egui::Rect::from_min_size(r.min, Vec2::new(r.width(), 3.0)), 0.0, plc(i));
                    let f = egui::FontId::new(10.5, egui::FontFamily::Proportional);
                    let fb = egui::FontId::new(10.5, egui::FontFamily::Name(TEBAL.into()));
                    let baris = [
                        (p.lab.clone(), fb.clone(), tx()),
                        (format!("{} t ·", singkat(p.ore)), f.clone(), tx()),
                        (p.g.map_or("–".into(), |g| format!("{g:.2}")), f.clone(), tx()),
                        (format!("SR {} ·", p.sr.map_or("–".into(), |s| format!("{s:.2}"))), f.clone(), if p.meleset { BURUK } else { tx() }),
                        (p.pakai.map_or("–".into(), |u| format!("{u:.0}%")), f.clone(), redup()),
                    ];
                    let baris = match self.jl.hasil.as_ref().filter(|_| jalur).and_then(|h| h.baris.get(i)) {
                        Some(b) => {
                            let mut l = vec![(singkat_lab(&p.lab), fb.clone(), tx()), (format!("{} BCM", singkat(b.tot)), f.clone(), tx()), (format!("Σ {}", singkat(b.cum)), f.clone(), redup())];
                            l.extend(b.hh.iter().flatten().take(2).map(|h| (format!("{} DT", h.1), f.clone(), redup())));
                            l
                        }
                        None => baris.to_vec(),
                    };
                    for (j, (t, ff, c)) in baris.into_iter().enumerate() {
                        pt.text(r.min + Vec2::new(5.0, 7.0 + j as f32 * 14.5), egui::Align2::LEFT_TOP, t, ff, c);
                    }
                    if resp.clicked() {
                        sp = (i + 1) as u32;
                        self.putar = false;
                    }
                    if pilih && self.putar {
                        resp.scroll_to_me(Some(egui::Align::Center));
                    }
                    resp.on_hover_text(tr!("{} · {} blok · klik = lihat galian sampai periode ini", p.lab, p.n));
                }
            });
        });
        if sp != self.tampil.sampai_periode {
            self.tampil.sampai_periode = sp;
            // "klik periode = lihat di 3D": tampilkan warna periode seperti HTML
            self.tampil.warna = ModeWarna::Periode;
            self.un.warna = Default::default();
            self.kotor = true;
        }
    }

    /// Satu langkah animasi alat: susun rencana periode terpilih, hitung posisi loader & hauler, blok yang sudah digali.
    fn langkah_alat(&mut self, ctx: &egui::Context) {
        if self.jl_animasi(ctx) {
            return;
        }
        if !self.alat_aktif() {
            if !self.din.is_empty() {
                self.din = Arc::new(Vec::new());
            }
            return;
        }
        let per = self.tampil.sampai_periode;
        let jam = ctx.input(|i| i.time);
        if self.alat_kunci != (per, self.gen_jadwal) {
            self.alat_kunci = (per, self.gen_jadwal);
            self.alat_t0 = jam;
            self.alat_selesai = false;
            self.alat_gali.clear();
            self.kotor = true;
            self.alat_rencana = None;
            if let Some(jd) = &self.jadwal
                && let Some(h) = &jd.hasil
                && let Some(ph) = h.periode.get(per as usize - 1)
            {
                let idx: std::collections::HashMap<&str, usize> = self.proyek.blok.iter().enumerate().map(|(i, o)| (o.key.as_str(), i)).collect();
                let urut: Vec<Vec<usize>> =
                    ph.pos.iter().map(|u| u.iter().filter_map(|&q| jd.inp.blok.get(q).and_then(|b| idx.get(b.key.as_str()).copied())).collect()).collect();
                self.alat_rencana = alat::rencana(&self.proyek, per, &urut);
            }
        }
        let Some(rc) = &self.alat_rencana else {
            self.din = Arc::new(Vec::new());
            self.alat_selesai = true;
            return;
        };
        let lama = (rc.lama / self.alat_spd) as f64;
        let mut el = jam - self.alat_t0;
        if el >= lama {
            if self.putar {
                self.alat_selesai = true;
                el = lama - 1e-3;
            } else {
                self.alat_t0 = jam;
                el = 0.0;
            }
        }
        let u = (el / lama).clamp(0.0, 0.99999) as f32;
        let ukuran = 12.0;
        let mut v = Vec::with_capacity(40_000);
        let gali = rc.gambar(u, jam as f32, self.alat_spd, ukuran, &mut v);
        self.din = Arc::new(v);
        if gali != self.alat_gali {
            self.alat_gali = gali;
            self.kotor = true;
        }
        ctx.request_repaint();
    }

    fn tick_putar(&mut self, ctx: &egui::Context) {
        if !self.putar {
            return;
        }
        if self.alat {
            // periode berikut menunggu loader menyelesaikan periode ini
            let np = self.proyek.periode.len() as u32;
            if self.tampil.sampai_periode == 0 {
                self.tampil.sampai_periode = 1;
                self.kotor = true;
            } else if self.alat_selesai {
                if self.tampil.sampai_periode >= np {
                    self.putar = false;
                } else {
                    self.tampil.sampai_periode += 1;
                    self.alat_selesai = false;
                    self.kotor = true;
                }
            }
            ctx.request_repaint();
            return;
        }
        let t = ctx.input(|i| i.time);
        if t - self.t_putar > 0.08 {
            self.t_putar = t;
            let np = self.proyek.periode.len() as u32;
            if self.tampil.sampai_periode >= np {
                self.putar = false;
            } else {
                self.tampil.sampai_periode += 1;
                self.kotor = true;
            }
        }
        ctx.request_repaint();
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        // demo langsung berjalan 2×: jam aplikasi dipercepat, tidak pernah mundur
        if let Some(j) = raw.time.as_mut() {
            if let Some(n) = self.naskah.as_ref().filter(|n| n.langsung) {
                self.jam.1 += (*j - self.jam.0).clamp(0.0, 0.1) * (n.laju - 1.0);
            }
            self.jam.0 = *j;
            *j += self.jam.1;
        }
        if let Some(n) = &mut self.naskah {
            n.masukan(raw);
        }
    }

    fn output_hook(&mut self, _ctx: &egui::Context, o: &mut egui::FullOutput) {
        if let Some(n) = &mut self.naskah {
            n.terima_pohon(o);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(v) = self.demo.pamer.take() {
            self.mulai_pamer(v, &ctx);
        }
        self.tick_putar(&ctx);
        self.cek_muat(&ctx);
        self.cek_pit(&ctx);
        self.ct_cek_tunda();
        self.cadangan_otomatis(&ctx);
        egui::Panel::top("mbar").exact_size(30.0).frame(Frame::new().fill(navy()).inner_margin(Margin::symmetric(8, 0))).show(ui, |ui| self.bilah_menu(ui));
        egui::Panel::top("ptb")
            .exact_size(34.0)
            .frame(Frame::new().fill(toolbar()).stroke(Stroke::new(1.0, garis())).inner_margin(Margin::symmetric(8, 0)))
            .show(ui, |ui| self.bilah_alat(ui));
        egui::Panel::bottom("status").exact_size(22.0).frame(Frame::new().fill(navy()).inner_margin(Margin::symmetric(10, 0))).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let (k0, k1) = rentang_bench(&self.proyek);
                let vol: f64 = self.proyek.blok.iter().map(|o| o.vol).sum();
                let c = |t: String| RichText::new(t).color(menu_tx()).size(11.0);
                if self.proyek.blok.is_empty() {
                    let n = self.lapisan.iter().filter(|l| l.jenis == impor::Jenis::Topo).count();
                    ui.label(c(tr!("Project · {} topografi · belum ada blok tambang", n)));
                } else {
                    ui.label(c(tr!(
                        "Block model · {} bench · {} m³ · RL {}–{}",
                        k1 - k0 + 1,
                        angka(vol, 0),
                        angka(k0 as f64 * self.proyek.bh, 0),
                        angka((k1 + 1) as f64 * self.proyek.bh, 0)
                    )));
                }
                ui.separator();
                ui.add(egui::Label::new(c(self.pesan.clone())).truncate());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(c(format!("Pit Studio {VERSI} (native) · Created & Copyright © Habil")));
                });
            });
        });
        egui::Panel::left("kiri")
            .default_size(244.0)
            .size_range(180.0..=420.0)
            .resizable(true)
            .frame(Frame::new().fill(panel()).inner_margin(Margin::symmetric(0, 6)))
            .show(ui, |ui| self.panel_kiri(ui));
        egui::Panel::right("kanan")
            .default_size(300.0)
            .size_range(220.0..=480.0)
            .resizable(true)
            .frame(Frame::new().fill(panel()).inner_margin(Margin::symmetric(0, 6)))
            .show(ui, |ui| self.panel_kanan(ui));
        if self.lini && self.ada_hasil && !self.proyek.periode.is_empty() {
            egui::Panel::bottom("lini")
                .exact_size(128.0)
                .frame(
                    Frame::new()
                        .fill(kotak())
                        .stroke(Stroke::new(1.0, garis()))
                        .inner_margin(Margin::symmetric(8, 6)),
                )
                .show(ui, |ui| self.lini_waktu(ui));
        }
        if self.pesan != self.log_akhir {
            self.log_akhir = self.pesan.clone();
            if !self.pesan.is_empty() {
                self.log.push(self.pesan.clone());
            }
        }
        egui::CentralPanel::no_frame().show(ui, |ui| self.area_kerja(ui));
        self.jendela_legenda(&ctx);
        self.jendela_warna(&ctx);
        self.jendela_lapbm(&ctx);
        if !matches!(self.vtab, 2 | 3) {
            self.jendela_sayatan(&ctx);
        }
        self.jendela_layout(&ctx);
        self.jendela_pilih_edit(&ctx);
        self.jendela_pitshell(&ctx);
        self.ct_urung_frame(&ctx);
        self.jendela_catchment(&ctx);
        self.jendela_orto(&ctx);
        self.jendela_bm3d(&ctx);
        self.jendela_rainbow(&ctx);
        self.jendela_geotek(&ctx);
        self.tick_demo(&ctx);
        self.jendela_teras(&ctx);
        self.jendela_penghubung(&ctx);
        self.ro_cek(&ctx);
        self.jendela_ramp_luar(&ctx);
        self.ra_cek(&ctx);
        self.jendela_rapi(&ctx);
        self.mk_cek(&ctx);
        self.rc_cek(&ctx);
        self.jendela_rancang(&ctx);
        self.fr_cek(&ctx);
        self.jendela_front(&ctx);
        self.pd_cek(&ctx);
        self.jendela_pandu(&ctx);
        self.jendela_trim(&ctx);
        self.jendela_hauling(&ctx);
        self.dig_kunci(&ctx);
        self.kk_kunci(&ctx);
        self.jendela_pintasan(&ctx);
        self.et_kunci(&ctx);
        self.jendela_cadangan(&ctx);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F11)) {
            layar_penuh(&ctx);
        }
        self.tick_naskah(&ctx);
    }
}
