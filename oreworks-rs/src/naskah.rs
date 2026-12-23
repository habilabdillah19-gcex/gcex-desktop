//! **Naskah video demonstrasi** (demo berkursor, `ui_kursor.rs`): setiap langkah dikerjakan lewat klik, seret dan
//! ketikan asli di UI — menu, tombol, isian angka, titik digit satu per satu. Data bor & topografi = paket demo fiktif.
//!
//! - `vid-eks`: Studio Pemodelan, wireframe **eksplisit** — En echelon + penghubung, Silang landai–curam
//! - `vid-imp`: Studio Implisit, wireframe **implisit** — Sigmoid + ekor kuda, Bercabang vertikal (Y)
//! - `vid-ana`: Studio Analisis lengkap

use crate::ui_kursor::{teks, Op, Sasaran};
use crate::App;
use eframe::egui::{self, Key, Modifiers, Pos2};
use oreworks::demo::{Paket, Sistem};
use std::path::PathBuf;

/// penyusun naskah
pub(crate) struct N {
    pub ops: Vec<Op>,
}

impl N {
    pub fn baru() -> N {
        N { ops: Vec::new() }
    }
    pub fn kartu(&mut self, bab: &str, jd: &str, kl: &str) {
        self.ops.push(Op::Kartu(kartu_bahasa(bab), kartu_bahasa(jd), kartu_bahasa(kl)));
    }
    pub fn klik(&mut self, s: Sasaran) {
        self.ops.push(Op::Klik(s, Modifiers::NONE));
    }
    pub fn klik_t(&mut self, t: &str) {
        self.klik(teks(t));
    }
    pub fn ke(&mut self, s: Sasaran) {
        self.ops.push(Op::Ke(s));
    }
    pub fn diam(&mut self, ms: f64) {
        self.ops.push(Op::Diam(ms));
    }
    /// buka menu atas lalu pilih butirnya
    pub fn menu(&mut self, menu: &str, butir: &str) {
        self.klik_t(menu);
        self.diam(260.0);
        self.klik(Sasaran::Popup(butir.into()));
        self.diam(200.0);
    }
    /// isi angka / teks di isian sesudah label (klik, pilih semua, ketik, Enter)
    pub fn isi(&mut self, label: &str, nilai: &str) {
        self.klik(Sasaran::Sesudah(label.into(), 0));
        self.diam(120.0);
        self.ops.push(Op::Ketik(nilai.into(), true));
        self.ops.push(Op::Tombol(Key::Enter, Modifiers::NONE));
    }
    pub fn tombol(&mut self, k: Key) {
        self.ops.push(Op::Tombol(k, Modifiers::NONE));
    }
    pub fn jalan(&mut self, f: impl FnOnce(&mut App) + 'static) {
        self.ops.push(Op::Jalan(Box::new(f)));
    }
    pub fn tunggu(&mut self, f: impl Fn(&App) -> bool + 'static, maks: f64) {
        self.ops.push(Op::Tunggu(Box::new(f), maks));
    }
    pub fn rakit(&mut self, f: impl FnOnce(&mut App) -> Vec<Op> + 'static) {
        self.ops.push(Op::Rakit(Box::new(f)));
    }
}

/// tulis berkas demo ke folder sementara (dialog berkas demo memakai jalur ini)
fn berkas(nm: &str, isi: &str) -> PathBuf {
    let d = std::env::temp_dir().join("oreworks-demo");
    let _ = std::fs::create_dir_all(&d);
    let f = d.join(nm);
    let _ = std::fs::write(&f, isi);
    f
}

fn antre(f: PathBuf) -> impl FnOnce(&mut App) {
    move |_| {
        if let Ok(mut q) = crate::ui_kursor::BERKAS_DEMO.lock() {
            q.push_back(f);
        }
    }
}

fn f1(v: f64) -> String {
    let s = format!("{:.2}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".into() } else { s }
}

/// pusat viewport 3D (+ geser)
fn vp(dx: f32, dy: f32) -> Sasaran {
    Sasaran::Hitung(Box::new(move |a: &App| a.rect_vp_pub().is_positive().then(|| a.rect_vp_pub().center() + egui::vec2(dx, dy))))
}

/// Bab data: project baru, impor 4 CSV bor lewat slot "Pilih…", nama dataset, Proses, topografi, lihat di 3D
/// teks kartu penjelas (Indonesia) → bahasa antarmuka aktif: bab dipecah per " · ", lalu tabel kartu
/// (`KARTU_EN`), lalu kamus aplikasi; selain itu teks asli
fn kartu_bahasa(s: &str) -> String {
    if !matches!(crate::bahasa::aktif(), 1 | 2) {
        return s.to_string();
    }
    let satu = |x: &str| KARTU_EN.iter().find(|k| k.0 == x).map(|k| k.1.to_string()).unwrap_or_else(|| crate::bahasa::t(x));
    if let Some(v) = KARTU_EN.iter().find(|k| k.0 == s) {
        return v.1.to_string();
    }
    s.split(" · ").map(satu).collect::<Vec<_>>().join(" · ")
}

/// pilih teks sesuai bahasa antarmuka (Indonesia / Inggris) untuk kartu berisi angka
fn l(id: String, en: String) -> String {
    if matches!(crate::bahasa::aktif(), 1 | 2) { en } else { id }
}

const KARTU_EN: &[(&str, &str)] = &[
    ("Data", "Data"),
    ("Project baru", "New project"),
    ("Impor data bor", "Import drillhole data"),
    ("Impor topografi", "Import topography"),
    ("Permukaan tanah dimuat agar solid bisa dipotong di bawah topografi.", "The ground surface is loaded so solids can be clipped below topography."),
    ("Lihat lubang bor di 3D", "Drillholes in 3D"),
    ("Seret = putar, roda = zoom. Warna lubang = kadar Au; interval kadar tinggi = tempat bor menembus vein.", "Drag = rotate, wheel = zoom. Hole colour = Au grade; high-grade intervals mark where holes cut the vein."),
    ("Analisis", "Analysis"),
    ("Domain", "Domain"),
    ("Statistik", "Statistics"),
    ("Geometri", "Geometry"),
    ("Target", "Targeting"),
    ("Lapisan 3D", "3D layers"),
    ("Selesai", "Done"),
    ("Buka jendela Analisis", "Open the Analysis window"),
    ("Menu Analisis → Analisis (domain, long section, profil). Semua tab bekerja pada data bor yang sedang tampil.", "Analysis menu → Analysis (domain, long section, profile). Every tab works on the drillholes currently shown."),
    ("Domain dari log geologi", "Domains from the geology log"),
    ("Centang Domain dari kolom geologi dan pilih kolom Vein_Type: tiap kode vein menjadi satu domain, interval berurutan digabung menjadi intercept.", "Tick Domain from geology column and pick Vein_Type: each vein code becomes a domain, consecutive intervals merge into intercepts."),
    ("Ringkasan per domain", "Summary per domain"),
    ("Jumlah intercept, tebal sebenarnya, kadar × tebal (GT), rentang RL dan panjang strike tiap domain vein.", "Intercept count, true thickness, grade × thickness (GT), RL range and strike length of every vein domain."),
    ("Dashboard geokimia", "Geochemistry dashboard"),
    ("Statistik otomatis dari assay: jumlah sampel, rata-rata tertimbang panjang, top-cut P97,5, box plot, korelasi dan distribusi.", "Automatic assay statistics: sample count, length-weighted mean, P97.5 top-cut, box plot, correlation and distribution."),
    ("Saring per domain", "Filter by domain"),
    ("Domain = VS1: semua angka dan grafik dihitung ulang untuk vein itu saja; Log = sumbu logaritmik.", "Domain = VS1: every number and chart is recomputed for that vein only; Log = logarithmic axis."),
    ("Long section", "Long section"),
    ("Penampang memanjang sepanjang jurus: posisi intercept dan GT. Arahkan kursor ke titik untuk melihat lubang, RL dan kadar.", "Section along strike: intercept positions and GT. Hover a point to see hole, RL and grade."),
    ("Profil strike", "Strike profile"),
    ("Tebal dan GT di sepanjang jurus per bin; pilih satu domain di combo Domain.", "Thickness and GT along strike per bin; pick one domain in the Domain combo."),
    ("Pertemuan vein", "Vein intersections"),
    ("Zona tempat dua domain vein berdekatan di sepanjang lubang bor: kandidat kadar tinggi dan titik percabangan.", "Zones where two vein domains meet along a hole: high-grade candidates and branching points."),
    ("Profil vertikal", "Vertical profile"),
    ("Kadar terhadap RL atau kedalaman dari topografi, per kelas sampel.", "Grade against RL or depth below topography, per sample class."),
    ("Envelope kadar", "Grade envelope"),
    ("Selubung kadar di sekitar domain dari interval bor; tampil sebagai lapisan 3D transparan.", "Grade shell around each domain from drill intervals; shown as a transparent 3D layer."),
    ("Zona belum teruji GC", "Zones untested by GC"),
    ("Bagian domain di bawah dasar grade control yang belum ditembus bor: kandidat bor berikutnya.", "Parts of the domain below the grade-control base not yet drilled: candidates for the next holes."),
    ("Interpretasi struktur", "Structural interpretation"),
    ("Usulan struktur dari pergeseran batas domain antarlubang, lengkap dengan uji signifikansi.", "Structure proposals from domain-boundary offsets between holes, with a significance test."),
    ("Potensi terbuka", "Open potential"),
    ("Zona kadar yang masih terbuka ke arah tertentu (belum ditutup bor berkadar rendah).", "Grade zones still open in some direction (not yet closed off by low-grade holes)."),
    ("Peta level analisis", "Analysis level map"),
    ("Peta level hasil analisis pada RL terpilih, siap ditambahkan ke Layout peta.", "Level map of the analysis at a chosen RL, ready for Map layout."),
    ("Hasil analisis di 3D", "Analysis results in 3D"),
    ("Tutup jendela; envelope, pertemuan vein dan potensi terbuka tampil sebagai lapisan 3D.", "Close the window; envelope, vein intersections and open potential stay as 3D layers."),
    ("Demo selesai", "Demo finished"),
    ("Jendela Analisis bisa dibuka lagi kapan saja; semua tab menghitung ulang saat data berubah.", "The Analysis window can be reopened at any time; every tab recomputes when the data changes."),
];

fn bab_data(n: &mut N, y: &Sistem, bab: &str, pertama: bool) {
    n.kartu(bab, "Project baru", &l(format!("Sistem vein \"{}\": {}", y.nm, y.desk), format!("Vein system \"{}\" — fictitious drillholes, collar / survey / assay / geology.", crate::bahasa::t(&y.nm))));
    let _ = pertama;
    // project yang terbuka belum disimpan → dialog konfirmasi muncul: Jangan simpan
    n.rakit(|a| {
        let mut v = vec![Op::Klik(teks("Berkas"), Modifiers::NONE), Op::Diam(260.0), Op::Klik(Sasaran::Popup("Project baru".into()), Modifiers::NONE), Op::Diam(200.0)];
        if a.proj.is_some() && a.belum_disimpan() {
            v.push(Op::Klik(teks("Jangan simpan"), Modifiers::NONE));
        }
        v
    });
    n.tunggu(|a| a.proj_ada(), 4000.0);
    n.kartu(bab, "Impor data bor", &l(format!("{} lubang bor fiktif: collar, survey, assay dan log geologi — satu berkas CSV per slot.", y.nl), format!("{} fictitious drillholes: collar, survey, assay and geology log — one CSV file per slot.", y.nl)));
    n.menu("Data bor", "Impor collar / survey / assay");
    n.tunggu(|a| a.bor_buka(), 3000.0);
    let slot = [("collar", "Collar", &y.csv.collar), ("survey", "Survey", &y.csv.survey), ("assay", "Assay", &y.csv.assay), ("geologi", "Geologi", &y.csv.geologi)];
    for (i, (k, l, t)) in slot.iter().enumerate() {
        let f = berkas(&format!("{}_{k}.csv", y.pre), t);
        n.jalan(antre(f));
        n.klik(Sasaran::Sebaris((*l).into(), "Pilih…".into()));
        n.tunggu(move |a| a.bor_slot_terisi(i), 3000.0);
        n.diam(260.0);
    }
    n.isi("Nama", &y.pre);
    n.diam(300.0);
    n.klik_t("Proses dataset");
    n.tunggu(|a| a.dataset_ada(), 20000.0);
    n.diam(900.0);
    n.klik(Sasaran::Di("Close window".into(), "Impor data bor (CSV)".into()));
    n.kartu(bab, "Impor topografi", "Permukaan tanah dimuat agar solid bisa dipotong di bawah topografi.");
    let f = berkas(&format!("{}_topografi.str", y.pre), &y.topo);
    n.jalan(antre(f));
    n.menu("Permukaan", "Impor topografi");
    n.tunggu(|a| a.permukaan_ada(), 20000.0);
    n.diam(700.0);
    n.kartu(bab, "Lihat lubang bor di 3D", "Seret = putar, roda = zoom. Warna lubang = kadar Au; interval kadar tinggi = tempat bor menembus vein.");
    n.ops.push(Op::Seret(vec![vp(-160.0, 40.0), vp(40.0, 10.0), vp(200.0, -30.0)], 260.0));
    n.ke(vp(30.0, -20.0));
    n.ops.push(Op::Roda(1.0, 3));
    n.diam(500.0);
    n.ops.push(Op::Seret(vec![vp(120.0, 60.0), vp(-60.0, 20.0)], 220.0));
    n.diam(600.0);
}

/// geser / perkecil kanvas penampang (seret & roda asli) sampai semua titik tampak di area bebas
fn tampakkan(pts: Vec<[f64; 2]>, sisa: u32) -> Op {
    Op::Rakit(Box::new(move |a: &mut App| {
        let (Some(vis), Some(_)) = (a.pn_tampak(), a.pn.xf) else { return Vec::new() };
        let q: Vec<Pos2> = pts.iter().filter_map(|p| a.pn_layar_bebas(*p)).collect();
        if q.is_empty() {
            return Vec::new();
        }
        let bb = egui::Rect::from_points(&q);
        let jauh = (bb.center().x - vis.center().x).abs() > vis.width() * 0.25 || (bb.center().y - vis.center().y).abs() > vis.height() * 0.3;
        if pts.iter().all(|p| a.pn_layar(*p).is_some()) && !(jauh && sisa == 4) {
            return Vec::new();
        }
        if sisa == 0 {
            return Vec::new();
        }
        if bb.width() > vis.width() * 0.85 || bb.height() > vis.height() * 0.85 {
            return vec![Op::Ke(Sasaran::Layar(vis.center())), Op::Roda(-1.0, 1), Op::Diam(350.0), tampakkan(pts, sisa - 1)];
        }
        let d = vis.center() - bb.center();
        // seret dari titik kosong di kanvas (bukan di garis bor)
        let a0 = Pos2::new(vis.center().x - d.x * 0.5, vis.bottom() - 30.0).clamp(vis.min, vis.max);
        let a0 = Pos2::new(a0.x, (a0.y).min(vis.bottom() - 10.0));
        vec![Op::Seret(vec![Sasaran::Layar(a0), Sasaran::Layar(a0 + d * 0.55), Sasaran::Layar(a0 + d)], 300.0), Op::Diam(300.0), tampakkan(pts, sisa - 1)]
    }))
}

fn pusat_kanvas() -> Sasaran {
    Sasaran::Hitung(Box::new(|a: &App| a.ms.r_cv.map(|r| r.center() + egui::vec2(-80.0, 40.0))))
}

/// atur sayatan di bilah Penampang: mode, Az, pusat E / N, geser, tebal, langkah (diketik)
fn atur_vertikal(n: &mut N, az: f64, e: f64, nn: f64, off: f64, tebal: f64, langkah: f64, mode_dulu: bool) {
    n.klik_t("Penampang");
    n.diam(400.0);
    if mode_dulu {
        n.klik_t("Horizontal (level RL)");
        n.diam(250.0);
        n.klik_t("Vertikal (penampang)");
        n.diam(250.0);
    }
    n.isi("Az", &f1(az));
    n.isi("Pusat E", &f1(e));
    n.isi("N", &f1(nn));
    n.isi("Geser", &f1(off));
    n.isi("Tebal ±", &f1(tebal));
    n.isi("Langkah", &f1(langkah));
    n.diam(500.0);
}

fn atur_level(n: &mut N, rl: f64, tebal: f64, langkah: f64) {
    n.klik_t("Penampang");
    n.diam(400.0);
    n.klik_t("Vertikal (penampang)");
    n.diam(250.0);
    n.klik_t("Horizontal (level RL)");
    n.diam(300.0);
    n.isi("RL", &f1(rl));
    n.isi("Tebal ±", &f1(tebal));
    n.isi("Langkah", &f1(langkah));
    n.diam(500.0);
}

/// digit satu poligon: klik tiap titik (koordinat kanvas), lalu klik titik awal untuk menutup
fn digit(n: &mut N, pts: &[[f64; 2]]) {
    // bila poligon tidak muat di layar: tombol Pas dulu
    let semua = pts.to_vec();
    let semua2 = semua.clone();
    n.rakit(move |a| {
        if semua.iter().all(|p| a.pn_layar(*p).is_some()) {
            Vec::new()
        } else if a.tab_vp != crate::TabVp::Studio {
            vec![tampakkan(semua, 4)]
        } else {
            vec![Op::Ke(pusat_kanvas()), Op::Tombol(Key::F, Modifiers::NONE), Op::Diam(500.0)]
        }
    });
    // masih ada titik di tepi / di bawah Intip 3D: perkecil dengan roda sampai semua tampak
    n.ops.push(perkecil_studio(semua2, 4));
    for p in pts {
        n.klik(Sasaran::Pn(*p));
    }
    if let Some(p) = pts.first() {
        n.diam(120.0);
        n.klik(Sasaran::Pn(*p));
    }
    n.diam(350.0);
}

/// Studio: roda perkecil berpusat di kiri bawah kanvas (titik bergeser menjauhi Intip 3D di kanan atas),
/// diulang sampai semua titik tampak (maks `sisa` kali)
fn perkecil_studio(pts: Vec<[f64; 2]>, sisa: u32) -> Op {
    Op::Rakit(Box::new(move |a: &mut App| {
        if sisa == 0 || a.tab_vp != crate::TabVp::Studio || pts.iter().all(|p| a.pn_layar(*p).is_some()) {
            return Vec::new();
        }
        let Some((r, _, _)) = a.pn.xf else { return Vec::new() };
        let c = Pos2::new(r.left() + r.width() * 0.3, r.bottom() - r.height() * 0.3);
        vec![Op::Ke(Sasaran::Layar(c)), Op::Roda(-1.0, 1), Op::Diam(400.0), perkecil_studio(pts.clone(), sisa - 1)]
    }))
}

/// solid baru di Studio (+ Solid, ketik nama) — atau cabang (alat B: klik pertama membuat solid cabang)
fn solid_baru(n: &mut N, nm: &str) {
    n.klik_t("+ Solid");
    n.diam(300.0);
    n.isi("Nama", nm);
    n.diam(300.0);
}

fn pilih_solid(n: &mut N, nm: &str) {
    n.klik(Sasaran::Sesudah("Solid aktif".into(), 0));
    n.diam(260.0);
    n.klik(Sasaran::Popup(nm.into()));
    n.diam(260.0);
}

/// Bab hasil: tutup Studio, 3D, putar, tampilkan vein sebenarnya & bandingkan volume
fn bab_hasil(n: &mut N, y: &Sistem, bab: &str) {
    n.kartu(bab, "Hasil di 3D", "Solid hasil digit bersama lubang bor; seret untuk memutar model.");
    n.klik_t("✕ Tutup");
    n.diam(300.0);
    n.klik_t("3D");
    n.diam(500.0);
    n.klik_t("Oblik");
    n.diam(700.0);
    n.klik(Sasaran::Teks(format!("Tampilkan {}_topografi.str", y.pre), 0));
    n.diam(500.0);
    n.ops.push(Op::Seret(vec![vp(-160.0, 30.0), vp(0.0, 10.0), vp(140.0, 0.0)], 240.0));
    n.diam(400.0);
    n.ke(vp(0.0, 0.0));
    n.ops.push(Op::Roda(1.0, 2));
    n.diam(600.0);
    let y2 = y.clone();
    n.rakit(move |a| {
        let vol = a.vol_eksplisit();
        a.tambah_aktual(&y2);
        vec![Op::Kartu(n_bab(&y2), "Bandingkan dengan vein sebenarnya".into(), oreworks::demo::kalimat_banding(y2.vakt, vol))]
    });
    n.ops.push(Op::Seret(vec![vp(180.0, 20.0), vp(-40.0, 0.0), vp(-240.0, -20.0)], 200.0));
    n.diam(2500.0);
}

fn n_bab(y: &Sistem) -> String {
    format!("{} · Hasil", y.nm)
}

/// satu sistem vein eksplisit di Studio Pemodelan
fn eksplisit_sistem(n: &mut N, y: &Sistem, pertama: bool) {
    let b1 = format!("{} · Data", y.nm);
    let b2 = format!("{} · Penampang", y.nm);
    let b3 = format!("{} · Studio Pemodelan", y.nm);
    bab_data(n, y, &b1, pertama);
    let mut studio_buka = false;
    let mut kini: Option<String> = None; // mode sayatan terakhir
    for (j, s0) in y.sol.iter().enumerate() {
        let lv = s0.m == "h";
        let o0 = s0.s[0].o;
        {
            if studio_buka {
                n.kartu(&b2, &format!("Sayatan untuk {}", s0.nm), if lv { "Tubuh pendek & miring lebih pas digambar sebagai irisan mendatar (Level RL)." } else { "Tutup Studio sebentar, ketik arah & posisi sayatan di bilah Penampang, lalu kembali ke Studio (F9)." });
                n.klik_t("✕ Tutup");
                n.diam(300.0);
            } else {
                n.kartu(&b2, "Arah & jarak penampang", &format!("Penampang tegak lurus jurus vein (az {}°), tiap 20 m, slab ±10 m — diketik langsung di bilah Penampang.", f1(s0.az)));
            }
            if lv {
                atur_level(n, o0, 5.0, 10.0);
            } else {
                atur_vertikal(n, s0.az, y.e, y.n, o0, 10.0, 20.0, kini.as_deref() == Some("h"));
            }
            n.jalan(|a| a.ms_lewati_awal());
            n.tombol(Key::F9);
            n.tunggu(|a| a.studio_buka(), 3000.0);
            n.diam(600.0);
            if !studio_buka {
                n.kartu(&b3, "Studio Pemodelan", "Meja gambar penampang 2D gaya CAD: alat di kiri, solid & setelan di kanan, Intip 3D di pojok.");
                // geser Intip 3D ke pojok kanan atas kanvas agar tidak menutupi vein
                n.rakit(|a| match (a.ms_pip_kepala(), a.ms_pip_tujuan(0.5), a.ms_pip_tujuan(1.0)) {
                    (Some(p0), Some(p1), Some(p2)) => vec![Op::Seret(vec![Sasaran::Layar(p0), Sasaran::Layar(p1), Sasaran::Layar(p2)], 700.0)],
                    _ => Vec::new(),
                });
                n.diam(400.0);
            }
            studio_buka = true;
        }
        let cab = s0.par.clone();
        match &cab {
            Some(p) => {
                n.kartu(&b3, &format!("Cabang \"{}\" dari \"{}\"", s0.nm, p), "Alat B: klik pertama membuat solid cabang yang otomatis disatukan (union) dengan induknya.");
                pilih_solid(n, p);
                n.klik_t("B");
                n.diam(300.0);
            }
            None => {
                n.kartu(&b3, &format!("Solid baru \"{}\"", s0.nm), if j == 0 { "+ Solid, lalu ketik namanya di panel kanan. Satu solid = satu tubuh vein." } else { "Tubuh vein berikutnya = solid tersendiri." });
                solid_baru(n, &s0.nm);
                n.klik_t("D");
                n.diam(200.0);
            }
        }
        let tot = s0.s.len();
        for (k, st) in s0.s.iter().enumerate() {
            if k > 0 {
                n.klik_t("▶");
                n.diam(450.0);
            }
            n.kartu(&b3, &format!("{} · string {} dari {}{}", s0.nm, k + 1, tot, if lv { format!(" · RL {}", f1(st.o)) } else { format!(" · geser {} m", f1(st.o)) }), if k == 0 { "Klik titik-titik batas vein mengikuti kontak bor kadar tinggi (snap kontak bor), klik titik awal untuk menutup." } else { "▶ = penampang berikutnya; string langsung tersambung menjadi solid." });
            digit(n, &st.pts);
            if k == 0 && cab.is_some() {
                // solid cabang dibuat otomatis → beri nama
                n.isi("Nama", &s0.nm);
                n.diam(250.0);
            }
        }
        kini = Some(s0.m.clone());
        n.diam(500.0);
        let nm = s0.nm.clone();
        n.ke(Sasaran::Teks(nm, 0));
        n.diam(700.0);
    }
    n.kartu(&b3, "Union & volume", "Induk dan cabang disatukan (boolean union); panel kanan menghitung volume dan tonase.");
    n.tunggu(|a| !a.ms_sibuk(), 60000.0);
    n.diam(1500.0);
    bab_hasil(n, y, &n_bab(y));
}

pub fn naskah_eksplisit(p: &Paket) -> Vec<Op> {
    let mut n = N::baru();
    let mut pertama = true;
    for k in ["echelon", "silang"] {
        if let Some(y) = p.sistem.iter().find(|s| s.k == k) {
            eksplisit_sistem(&mut n, y, pertama);
            pertama = false;
        }
    }
    n.kartu("Selesai", "Demo selesai", "Data dan solid tetap terbuka untuk dijelajahi.");
    n.diam(2500.0);
    n.ops
}

// ============================================================ Studio Implisit

/// viewport dimaksimalkan (Ctrl+Shift+F) agar penampang & jendela Studio Implisit muat berdampingan; klik ganda = pas
fn ruang_implisit(n: &mut N) {
    n.ops.push(Op::Tombol(Key::F, Modifiers { ctrl: true, shift: true, command: true, ..Default::default() }));
    n.diam(500.0);
    n.ops.push(Op::KlikGanda(Sasaran::Hitung(Box::new(|a: &App| a.pn.xf.map(|x| x.0.center() + egui::vec2(-200.0, 120.0))))));
    n.diam(500.0);
}

/// buka Studio Implisit dari menu, geser jendelanya ke kanan agar penampang tetap terlihat
fn buka_implisit(n: &mut N, bab: &str, kl: &str) {
    n.kartu(bab, "Buka Studio Implisit", kl);
    n.menu("Pemodelan", "Studio Implisit");
    n.tunggu(|a| a.im.buka, 3000.0);
    n.diam(500.0);
    n.rakit(|a| match (a.im_judul(), a.im_judul_tujuan(0.5), a.im_judul_tujuan(1.0)) {
        (Some(p0), Some(p1), Some(p2)) => vec![Op::Seret(vec![Sasaran::Layar(p0), Sasaran::Layar(p1), Sasaran::Layar(p2)], 650.0)],
        _ => Vec::new(),
    });
    n.diam(400.0);
}

/// flag dari kolom log `Vein_Type`; `ganti` = kode yang dipetakan ke nama domain lain (diketik)
fn flag_kolom(n: &mut N, bab: &str, kl: &str, ganti: &[(&str, &str)]) {
    n.kartu(bab, "Flag dari kolom kode", kl);
    n.klik_t("▸ Flag");
    n.diam(350.0);
    // panel kiri ke atas dulu (posisi gulir diingat antar-project)
    n.ke(teks("▾ Flag"));
    n.ops.push(Op::Roda(1.0, 4));
    n.diam(300.0);
    // bagian lipat: buka hanya bila masih tertutup (keadaan lipat juga diingat)
    n.ops.push(Op::BilaTakAda("Kolom".into(), vec![Op::Klik(teks("Flag dari kolom kode"), Modifiers::NONE), Op::Diam(450.0)]));
    for (k, d) in ganti {
        n.klik(Sasaran::Sesudah((*k).into(), 1));
        n.diam(120.0);
        n.ops.push(Op::Ketik((*d).into(), true));
        n.diam(200.0);
    }
    n.ops.push(Op::BilaTakAda("Flag dari kolom".into(), vec![Op::Ke(teks("Flag dari kolom kode")), Op::Roda(-1.0, 2), Op::Diam(350.0)]));
    n.klik_t("Flag dari kolom");
    n.tunggu(|a| !a.im.data.doms.is_empty(), 8000.0);
    n.diam(900.0);
}

/// tab Domain + daftar domain cabang → pilih induk di combo "cabang dari"
fn cabang_dom(n: &mut N, bab: &str, l: &[(String, String)]) {
    n.kartu(bab, "Cabang dari induk", "Tiap domain cabang diikat ke induknya lewat combo \"cabang dari\": kontak induk terdekat menjadi titik percabangan, lalu induk + cabang disatukan (union).");
    n.klik_t("▸ Domain");
    n.diam(1100.0);
    for (k, p) in l {
        n.klik(Sasaran::Sesudah(k.clone(), 3));
        n.diam(260.0);
        n.klik(Sasaran::Popup(p.clone()));
        n.diam(600.0);
    }
}

/// digit string HW atau FW di penampang aktif: titik mengikuti kontak bor domain aktif (dihitung dari data)
fn digit_hwfw(n: &mut N, bab: &str, role: &'static str, no: usize) {
    n.kartu(bab, &format!("Digit string {role} · penampang {no}"), if role == "HW" { "Pilih HW, lalu klik kontak atap (hanging wall) dari bor ke bor; snap kontak membantu titik tepat di kontak. Enter = simpan." } else { "Ganti ke FW dan ulangi pada kontak lantai (foot wall)." });
    // combo peran: buka lalu pilih (bila belum)
    n.rakit(move |a| {
        if a.im.role == role {
            return Vec::new();
        }
        let lain = if role == "HW" { "FW" } else { "HW" };
        vec![Op::Klik(teks(lain), Modifiers::NONE), Op::Diam(250.0), Op::Klik(Sasaran::Popup(role.into()), Modifiers::NONE), Op::Diam(250.0)]
    });
    n.rakit(move |a| {
        let pts = a.im_kontak_pn(role);
        let mut v: Vec<Op> = vec![tampakkan(pts.clone(), 4)];
        v.extend(pts.into_iter().map(|p| Op::Klik(Sasaran::Pn(p), Modifiers::NONE)));
        v.push(Op::Diam(200.0));
        v.push(Op::Tombol(Key::Enter, Modifiers::NONE));
        v.push(Op::Diam(450.0));
        v
    });
}

fn implisit_sigmoid(n: &mut N, y: &Sistem, pertama: bool) {
    let b1 = format!("{} · Data", y.nm);
    let b2 = format!("{} · Studio Implisit", y.nm);
    let b3 = format!("{} · String HW / FW", y.nm);
    bab_data(n, y, &b1, pertama);
    let s0 = &y.sol[0];
    let k0 = s0.s.len() / 2;
    n.kartu(&b2, "Sayatan kerja", &format!("Penampang tegak lurus jurus vein induk (az {}°), slab ±10 m, langkah 20 m.", f1(s0.az)));
    atur_vertikal(n, s0.az, y.e, y.n, s0.s[k0].o, 10.0, 20.0, false);
    ruang_implisit(n);
    buka_implisit(n, &b2, "Menu Pemodelan → Studio Implisit: flag interval, string HW / FW dan permukaan RBF dalam satu jendela; penampang tetap bisa dipakai di belakangnya.");
    flag_kolom(n, &b2, "Kolom log Vein_Type: tiap kode menjadi satu domain dan interval bor ber-kode itu langsung ter-flag.", &[]);
    let cab: Vec<(String, String)> = y.sol.iter().filter_map(|s| s.par.clone().map(|p| (s.nm.clone(), p))).collect();
    if !cab.is_empty() {
        cabang_dom(n, &b2, &cab);
    }
    n.kartu(&b2, "Bangun semua domain", "Permukaan HW dan FW tiap domain dihitung RBF dari kontak bor, dipotong topografi lalu ditutup menjadi solid.");
    n.klik_t("Bangun semua");
    n.tunggu(|a| a.im_selesai(), 60000.0);
    n.diam(1500.0);
    // string kontrol di dua penampang
    n.kartu(&b3, "Domain aktif VS1", "Radio di kiri nama domain = domain aktif; alat Flag dan Digit bekerja pada domain ini.");
    n.klik(Sasaran::Sebelum("VS1".into(), 1));
    n.diam(400.0);
    n.klik_t("▸ String");
    n.diam(350.0);
    n.kartu(&b3, "Alat Digit", "String kontrol mengarahkan permukaan di antara bor. Geser kanvas agar kontak terlihat, lalu ✎ Digit dan pilih HW / FW.");
    n.rakit(|a| {
        let mut p = a.im_kontak_pn("HW");
        p.extend(a.im_kontak_pn("FW"));
        vec![tampakkan(p, 4)]
    });
    n.klik_t("✎ Digit");
    n.diam(300.0);
    digit_hwfw(n, &b3, "HW", 1);
    digit_hwfw(n, &b3, "FW", 1);
    n.kartu(&b3, "Penampang berikutnya", "Geser penampang 20 m (ketik di bilah Penampang), lalu digit lagi.");
    n.klik_t("✎ Digit");
    n.diam(250.0);
    n.isi("Geser", &f1(s0.s[k0].o + 20.0));
    n.diam(600.0);
    n.rakit(|a| {
        let mut p = a.im_kontak_pn("HW");
        p.extend(a.im_kontak_pn("FW"));
        vec![tampakkan(p, 4)]
    });
    n.klik_t("✎ Digit");
    n.diam(250.0);
    digit_hwfw(n, &b3, "HW", 2);
    digit_hwfw(n, &b3, "FW", 2);
    n.kartu(&b3, "Bangun ulang", "String baru ikut menjadi titik kendali RBF: bangun ulang semua domain.");
    n.klik_t("Bangun semua");
    n.tunggu(|a| a.im_selesai(), 60000.0);
    n.diam(1500.0);
    hasil_implisit(n, y);
}

fn implisit_splay(n: &mut N, y: &Sistem, pertama: bool) {
    let yp = y.yp.clone().unwrap_or_default();
    let az = y.az.unwrap_or(0.0);
    let m0 = yp.len() / 2;
    let b1 = format!("{} · Data", y.nm);
    let b2 = format!("{} · Satu domain", y.nm);
    let b3 = format!("{} · String tertutup Y", y.nm);
    bab_data(n, y, &b1, pertama);
    n.kartu(&b2, "Sayatan kerja", "Vein curam ini pecah ke atas menjadi dua lengan: di penampang tegak lurus jurus bentuknya huruf Y.");
    atur_vertikal(n, az, y.e, y.n, yp[m0].o, 10.0, 20.0, false);
    ruang_implisit(n);
    buka_implisit(n, &b2, "Studio Implisit untuk vein bercabang: batang + dua lengan dimodelkan sebagai satu domain.");
    let d = oreworks::demo::DOM_Y;
    flag_kolom(n, &b2, "Kode log VY1 (batang), VY2 dan VY3 (lengan) diketik ke satu domain VY: vein bercabang = satu tubuh, tanpa domain cabang.", &[("VY1", d), ("VY2", d), ("VY3", d)]);
    n.klik_t("▸ Domain");
    n.diam(400.0);
    n.kartu(&b2, "Bangun dari kontak bor saja", "Satu domain = satu pasang permukaan HW / FW. Ruang di antara kedua lengan tidak bisa dikosongkan: celah Y ikut terisi.");
    n.klik_t("Bangun semua");
    n.tunggu(|a| a.im_selesai(), 60000.0);
    n.diam(1800.0);
    n.kartu(&b3, "Sembunyikan solid", "Solid kontak-bor-saja disembunyikan selama digit, jadi poligon Y terlihat jelas.");
    n.klik(Sasaran::Sesudah(d.into(), 0));
    n.diam(500.0);
    n.klik_t("▸ String");
    n.diam(350.0);
    let semua: Vec<[f64; 2]> = yp.iter().flat_map(|s| s.pts.iter().copied()).collect();
    n.ops.push(tampakkan(semua, 4));
    n.klik_t("✎ Digit");
    n.diam(300.0);
    let urut = oreworks::demo::urut_y(yp.len());
    for (i, k) in urut.iter().enumerate() {
        let st = &yp[*k];
        if i > 0 {
            n.kartu(&b3, &format!("Penampang geser {} m", f1(st.o)), "Ketik posisi penampang berikutnya di bilah Penampang, lalu tutup poligon Y lagi.");
            n.isi("Geser", &f1(st.o));
            n.diam(500.0);
        } else {
            n.kartu(&b3, "Digit batas Y — string tertutup", "Klik batas vein mengelilingi batang dan kedua lengan, lalu klik titik awal untuk menutup poligon.");
        }
        digit(n, &st.pts);
    }
    n.kartu(&b3, "Bangun ulang: lajur otomatis", "Poligon disapu sepanjang sumbunya: 1 pasang tepi = batang, 2 pasang = dua lengan; tiap lajur dibangun RBF lalu disatukan (union).");
    n.klik_t("▸ Domain");
    n.diam(350.0);
    n.klik(Sasaran::Sesudah(d.into(), 0));
    n.diam(300.0);
    n.klik_t("Bangun semua");
    n.tunggu(|a| a.im_selesai(), 90000.0);
    n.diam(1800.0);
    hasil_implisit(n, y);
}

fn hasil_implisit(n: &mut N, y: &Sistem) {
    let bab = format!("{} · Hasil", y.nm);
    n.kartu(&bab, "Hasil di 3D", "Tutup Studio Implisit; solid implisit tampil bersama lubang bor.");
    n.klik(Sasaran::Di("✕".into(), "Vein".into()));
    n.diam(300.0);
    // klik kanvas kosong (lepas fokus isian), lalu Ctrl+Shift+F mengembalikan panel
    n.klik(Sasaran::Hitung(Box::new(|a: &App| a.pn.xf.map(|x| x.0.right_bottom() + egui::vec2(-160.0, -60.0)))));
    n.diam(200.0);
    n.ops.push(Op::Tombol(Key::F, Modifiers { ctrl: true, shift: true, command: true, ..Default::default() }));
    n.diam(400.0);
    n.klik_t("3D");
    n.diam(500.0);
    n.klik_t("Oblik");
    n.diam(700.0);
    n.klik(Sasaran::Teks(format!("Tampilkan {}_topografi.str", y.pre), 0));
    n.diam(500.0);
    n.ops.push(Op::Seret(vec![vp(-160.0, 30.0), vp(0.0, 10.0), vp(140.0, 0.0)], 240.0));
    n.diam(400.0);
    n.ke(vp(0.0, 0.0));
    n.ops.push(Op::Roda(1.0, 2));
    n.diam(600.0);
    let y2 = y.clone();
    n.rakit(move |a| {
        let vol = a.im_demo_vol();
        a.tambah_aktual(&y2);
        vec![Op::Kartu(n_bab(&y2), "Bandingkan dengan vein sebenarnya".into(), oreworks::demo::kalimat_banding(y2.vakt, vol))]
    });
    n.ops.push(Op::Seret(vec![vp(180.0, 20.0), vp(-40.0, 0.0), vp(-240.0, -20.0)], 200.0));
    n.diam(2500.0);
}

pub fn naskah_implisit(p: &Paket) -> Vec<Op> {
    let mut n = N::baru();
    if let Some(y) = p.sistem.iter().find(|s| s.k == "sigmoid") {
        implisit_sigmoid(&mut n, y, true);
    }
    if let Some(y) = p.sistem.iter().find(|s| s.yp.as_ref().is_some_and(|v| !v.is_empty())) {
        implisit_splay(&mut n, y, false);
    }
    n.kartu("Selesai", "Demo selesai", "Data, domain dan solid implisit tetap terbuka untuk dijelajahi.");
    n.diam(2500.0);
    n.ops
}
// ============================================================ Studio Analisis

fn tab_an(n: &mut N, bab: &str, tab: &str, jd: &str, kl: &str) {
    // hasil tab sebelumnya tetap terlihat sejenak
    n.diam(2200.0);
    n.kartu(bab, jd, kl);
    n.klik(Sasaran::Teks(tab.into(), 0));
    n.diam(900.0);
}

/// arahkan kursor menyusuri grafik (tooltip titik) di tengah jendela Analisis
fn susuri_grafik(n: &mut N) {
    n.rakit(|a| {
        let Some(r) = a.an.r_win else { return Vec::new() };
        let y = r.top() + r.height() * 0.62;
        let mut v = Vec::new();
        for f in [0.25f32, 0.45, 0.62, 0.78] {
            v.push(Op::Ke(Sasaran::Layar(Pos2::new(r.left() + r.width() * f, y + (f * 7.0).sin() * 40.0))));
            v.push(Op::Diam(450.0));
        }
        v
    });
}

/// CSV collar simulasi: kolom terakhir (Hole_Purpose) → "Grade_Control" untuk lubang sedalam ≤ `dmaks`
fn collar_gc(csv: &str, dmaks: f64) -> String {
    let mut b = csv.lines();
    let kepala = b.next().unwrap_or("");
    let kol: Vec<&str> = kepala.split(',').collect();
    let id = kol.iter().position(|k| k.eq_ignore_ascii_case("Max_Depth"));
    let mut out = vec![kepala.to_string()];
    for l in b {
        let mut f: Vec<String> = l.split(',').map(String::from).collect();
        let dangkal = id.and_then(|i| f.get(i)).and_then(|v| v.parse::<f64>().ok()).is_some_and(|d| d <= dmaks);
        if dangkal && f.len() == kol.len() {
            *f.last_mut().unwrap() = "Grade_Control".into();
        }
        out.push(f.join(","));
    }
    out.join("\n") + "\n"
}

pub fn naskah_analisis(p: &Paket) -> Vec<Op> {
    let mut n = N::baru();
    let Some(y0) = p.sistem.iter().find(|s| s.k == "sigmoid").or(p.sistem.first()) else { return n.ops };
    // lubang dangkal = grade control (data simulasi) agar tab "Belum teruji" punya dasar GC
    let mut y = y0.clone();
    y.csv.collar = collar_gc(&y0.csv.collar, 60.0);
    let y = &y;
    let b1 = format!("{} · Data", y.nm);
    bab_data(&mut n, y, &b1, true);
    let b2 = "Analisis · Domain".to_string();
    let b3 = "Analisis · Statistik".to_string();
    let b4 = "Analisis · Geometri".to_string();
    let b5 = "Analisis · Target".to_string();
    // ---- buka
    n.kartu(&b2, "Buka jendela Analisis", "Menu Analisis → Analisis (domain, long section, profil). Semua tab bekerja pada data bor yang sedang tampil.");
    n.menu("Analisis", "Analisis (domain");
    n.tunggu(|a| a.an.buka, 3000.0);
    n.diam(700.0);
    // ---- domain dari kolom geologi
    tab_an(&mut n, &b2, "Domain", "Domain dari log geologi", "Centang Domain dari kolom geologi dan pilih kolom Vein_Type: tiap kode vein menjadi satu domain, interval berurutan digabung menjadi intercept.");
    n.ops.push(Op::BilaTakAda("Vein_Type".into(), vec![Op::Klik(Sasaran::Sesudah("Domain dari kolom geologi".into(), 0), Modifiers::NONE), Op::Diam(300.0), Op::Klik(Sasaran::Popup("Vein_Type".into()), Modifiers::NONE), Op::Diam(300.0)]));
    n.rakit(|a| if a.an.jgeo { Vec::new() } else { vec![Op::Klik(teks("Domain dari kolom geologi"), Modifiers::NONE), Op::Diam(300.0)] });
    n.isi("Jarak gabung ≤", "2");
    n.diam(300.0);
    n.klik_t("Hitung ulang sekarang");
    n.diam(1800.0);
    tab_an(&mut n, &b2, "Ringkasan", "Ringkasan per domain", "Jumlah intercept, tebal sebenarnya, kadar × tebal (GT), rentang RL dan panjang strike tiap domain vein.");
    n.diam(1500.0);
    // ---- dashboard
    tab_an(&mut n, &b3, "Dashboard geokimia", "Dashboard geokimia", "Statistik otomatis dari assay: jumlah sampel, rata-rata tertimbang panjang, top-cut P97,5, box plot, korelasi dan distribusi.");
    n.rakit(|a| match a.an.r_win {
        Some(r) => vec![Op::Ke(Sasaran::Layar(r.center() + egui::vec2(0.0, 60.0))), Op::Roda(-1.0, 3), Op::Diam(1200.0), Op::Roda(-1.0, 3), Op::Diam(1200.0), Op::Roda(1.0, 8), Op::Diam(1200.0)],
        None => Vec::new(),
    });
    n.kartu(&b3, "Saring per domain", "Domain = VS1: semua angka dan grafik dihitung ulang untuk vein itu saja; Log = sumbu logaritmik.");
    n.klik(Sasaran::Sesudah("Kelompok".into(), 2));
    n.diam(300.0);
    n.klik(Sasaran::Popup("VS1".into()));
    n.diam(1200.0);
    n.klik_t("Log");
    n.diam(1400.0);
    n.klik_t("Log");
    n.diam(500.0);
    n.klik(Sasaran::Sesudah("Kelompok".into(), 2));
    n.diam(300.0);
    n.klik(Sasaran::Popup("Semua".into()));
    n.diam(900.0);
    // ---- geometri
    tab_an(&mut n, &b4, "Long section", "Long section", "Penampang memanjang sepanjang jurus: posisi intercept dan GT. Arahkan kursor ke titik untuk melihat lubang, RL dan kadar.");
    n.isi("· cut-off GT", "1.5");
    n.klik_t("Hitung");
    n.diam(900.0);
    susuri_grafik(&mut n);
    tab_an(&mut n, &b4, "Profil strike", "Profil strike", "Tebal dan GT di sepanjang jurus per bin; pilih satu domain di combo Domain.");
    n.klik(Sasaran::Sesudah("Domain".into(), 0));
    n.diam(300.0);
    n.klik(Sasaran::Popup("VS1".into()));
    n.diam(1200.0);
    susuri_grafik(&mut n);
    tab_an(&mut n, &b4, "Pertemuan vein", "Pertemuan vein", "Zona tempat dua domain vein berdekatan di sepanjang lubang bor: kandidat kadar tinggi dan titik percabangan.");
    n.klik_t("Pertemuan ≥ 2 vein");
    n.diam(1200.0);
    susuri_grafik(&mut n);
    tab_an(&mut n, &b4, "Profil vertikal", "Profil vertikal", "Kadar terhadap RL atau kedalaman dari topografi, per kelas sampel.");
    n.klik_t("RL");
    n.diam(300.0);
    n.klik(Sasaran::Popup("Kedalaman dari topografi".into()));
    n.diam(1500.0);
    n.klik_t("Kedalaman dari topografi");
    n.diam(300.0);
    n.klik(Sasaran::Popup("RL".into()));
    n.diam(900.0);
    tab_an(&mut n, &b4, "Envelope", "Envelope kadar", "Selubung kadar di sekitar domain dari interval bor; tampil sebagai lapisan 3D transparan.");
    n.klik_t("Hitung envelope sekarang");
    n.diam(2000.0);
    n.klik(Sasaran::Teks("Envelope".into(), 1));
    n.diam(900.0);
    // ---- target
    tab_an(&mut n, &b5, "Belum teruji", "Zona belum teruji GC", "Bagian domain di bawah dasar grade control yang belum ditembus bor: kandidat bor berikutnya.");
    n.isi("(ke kanan strike) · sampai RL", "120");
    n.isi("· bin", "20");
    n.klik_t("Hitung ulang");
    n.diam(1500.0);
    susuri_grafik(&mut n);
    tab_an(&mut n, &b5, "⚙ Interpretasi struktur", "Interpretasi struktur", "Usulan struktur dari pergeseran batas domain antarlubang, lengkap dengan uji signifikansi.");
    n.klik_t("▶ Hitung usulan struktur");
    n.diam(2500.0);
    susuri_grafik(&mut n);
    tab_an(&mut n, &b5, "⚑ Potensi terbuka", "Potensi terbuka", "Zona kadar yang masih terbuka ke arah tertentu (belum ditutup bor berkadar rendah).");
    n.klik_t("▶ Hitung potensi terbuka");
    n.diam(2500.0);
    n.klik_t("Lapisan 3D");
    n.diam(700.0);
    susuri_grafik(&mut n);
    tab_an(&mut n, &b5, "★ Peta level", "Peta level analisis", "Peta level hasil analisis pada RL terpilih, siap ditambahkan ke Layout peta.");
    n.klik_t("▶ Buat peta");
    n.diam(2500.0);
    susuri_grafik(&mut n);
    // ---- 3D
    let bab = format!("{} · Lapisan 3D", y.nm);
    n.kartu(&bab, "Hasil analisis di 3D", "Tutup jendela; envelope, pertemuan vein dan potensi terbuka tampil sebagai lapisan 3D.");
    n.klik(Sasaran::Di("Close window".into(), "Unsur aktif".into()));
    n.diam(400.0);
    n.klik_t("3D");
    n.diam(400.0);
    n.klik_t("Oblik");
    n.diam(600.0);
    n.klik(Sasaran::Teks(format!("Tampilkan {}_topografi.str", y.pre), 0));
    n.diam(500.0);
    n.ops.push(Op::Seret(vec![vp(-160.0, 30.0), vp(0.0, 10.0), vp(160.0, 0.0)], 240.0));
    n.diam(400.0);
    n.ke(vp(0.0, 0.0));
    n.ops.push(Op::Roda(1.0, 2));
    n.diam(800.0);
    n.ops.push(Op::Seret(vec![vp(180.0, 20.0), vp(-40.0, 0.0), vp(-220.0, -20.0)], 200.0));
    n.diam(1500.0);
    n.kartu("Selesai", "Demo selesai", "Jendela Analisis bisa dibuka lagi kapan saja; semua tab menghitung ulang saat data berubah.");
    n.diam(2500.0);
    n.ops
}

impl App {
    pub(crate) fn proj_ada(&self) -> bool {
        self.proj.is_some()
    }
    pub(crate) fn bor_buka(&self) -> bool {
        self.bor.buka
    }
    pub(crate) fn bor_slot_terisi(&self, i: usize) -> bool {
        self.bor.slot.get(i).is_some_and(|s| s.is_some())
    }
    pub(crate) fn dataset_ada(&self) -> bool {
        self.proj.as_ref().is_some_and(|p| !p.dataset.is_empty()) && !self.bor.proses
    }
    pub(crate) fn permukaan_ada(&self) -> bool {
        self.proj.as_ref().is_some_and(|p| !p.permukaan.is_empty())
    }
    pub(crate) fn rect_vp_pub(&self) -> egui::Rect {
        self.rect_vp
    }
    pub(crate) fn pas_pub(&mut self) {
        self.perlu_pas = true;
    }
    pub(crate) fn studio_buka(&self) -> bool {
        self.tab_vp == crate::TabVp::Studio
    }
    /// Studio memakai sayatan yang sudah diketik (tanpa setelan awal otomatis)
    pub(crate) fn ms_lewati_awal(&mut self) {
        if let Some(p) = &self.proj {
            self.ms.awal_sig = Some(format!("{}#{}", p.dataset.len(), p.dataset.iter().map(|d| d.lubang.len()).sum::<usize>()));
        }
        self.pn.siap = true;
    }
    pub(crate) fn ms_sibuk(&self) -> bool {
        self.ms.bst.values().any(|(s, _)| s.contains("menghitung"))
    }
    /// titik pegangan kepala Intip 3D (dekat teks judul)
    pub(crate) fn ms_pip_kepala(&self) -> Option<Pos2> {
        let r = self.ms.r_pip?;
        Some(Pos2::new(r.left() + 120.0, r.top() + 13.0))
    }
    /// tujuan seret Intip 3D: pojok kanan atas kanvas (f = bagian jalan)
    pub(crate) fn ms_pip_tujuan(&self, f: f32) -> Option<Pos2> {
        let (r, c) = (self.ms.r_pip?, self.ms.r_cv?);
        let a = Pos2::new(r.left() + 120.0, r.top() + 13.0);
        let b = Pos2::new(c.right() - r.width() - 12.0 + 120.0, c.top() + 14.0 + 13.0);
        Some(a + (b - a) * f + egui::vec2(0.0, -40.0 * (f * (1.0 - f)) * 4.0 * 0.5))
    }
    /// titik pegangan jendela Studio Implisit (judul) & tujuan seret: sisi kanan viewport
    pub(crate) fn im_judul(&self) -> Option<Pos2> {
        let r = self.im.r_win?;
        // area kosong di baris judul (label judul bisa dipilih → tidak memindah jendela)
        Some(Pos2::new(r.left() + r.width() * 0.62, r.top() + 14.0))
    }
    pub(crate) fn im_judul_tujuan(&self, f: f32) -> Option<Pos2> {
        let (r, v) = (self.im.r_win?, self.pn.xf?.0);
        let a = Pos2::new(r.left() + r.width() * 0.62, r.top() + 14.0);
        let b = Pos2::new(v.right() - r.width() - 6.0 + r.width() * 0.62, v.top() + 4.0 + 14.0);
        Some(a + (b - a) * f + egui::vec2(0.0, -30.0 * f * (1.0 - f)))
    }
    pub(crate) fn im_selesai(&self) -> bool {
        self.im.jadwal.is_none() && self.im.data.doms.iter().all(|d| self.im.res.contains_key(&d.id))
    }
    /// titik string HW / FW domain aktif di penampang aktif (koordinat kanvas), seperti tarik otomatis
    pub(crate) fn im_kontak_pn(&self, role: &str) -> Vec<[f64; 2]> {
        let q = self.pn.q.clone();
        let mut s = self.im.data.clone();
        s.str.clear();
        if self.im_dgn(|cx| s.tarik_otomatis(cx, &q, false)).is_none() {
            return Vec::new();
        }
        s.str.iter().find(|x| x.role == role).map(|x| x.pts.iter().map(|p| q.proj(p[0], p[1], p[2])).collect()).unwrap_or_default()
    }
    pub(crate) fn vol_eksplisit(&self) -> f64 {
        self.ms.data.l.iter().filter(|m| m.par.is_none()).filter_map(|m| self.ms.res.get(&m.id)).map(|r| r.vol).sum()
    }
    /// vein aktual simulasi (abu-abu transparan) — hanya diketahui di data demo
    pub(crate) fn tambah_aktual(&mut self, y: &Sistem) {
        let Some(arc) = self.proj.as_mut() else { return };
        let p = std::sync::Arc::make_mut(arc);
        let mut baru = Vec::new();
        for a in &y.akt {
            p.wireframe.push(oreworks::model::Wireframe {
                nm: format!("Aktual {} (simulasi)", a.k),
                on: true,
                warna: [0x8d, 0x96, 0xa3],
                opasitas: 0.28,
                v: a.absolut(y.e0, y.n0),
                t: a.t.clone(),
                dom: Some("aktual".into()),
                use_dom: None,
                dihapus: false,
                ganti: 0,
                ms: None,
                im: None,
            });
            baru.push(p.wireframe.len() - 1);
        }
        for i in baru {
            self.set_on(crate::Kunci::Wireframe(i), true);
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    fn hitung(ops: &[Op]) -> (usize, usize) {
        let kartu = ops.iter().filter(|o| matches!(o, Op::Kartu(..))).count();
        let pn = ops.iter().filter(|o| matches!(o, Op::Klik(Sasaran::Pn(_), _))).count();
        (kartu, pn)
    }

    #[test]
    fn collar_gc_hanya_lubang_dangkal() {
        let c = "Hole_ID,X,Y,Z,Max_Depth,Hole_Purpose\nA1,1,2,3,53,Exploration\nA2,1,2,3,86,Exploration\n";
        let r = collar_gc(c, 60.0);
        assert_eq!(r, "Hole_ID,X,Y,Z,Max_Depth,Hole_Purpose\nA1,1,2,3,53,Grade_Control\nA2,1,2,3,86,Exploration\n");
    }

    #[test]
    fn eksplisit_tiap_titik_string_diklik_dan_ditutup() {
        let p = oreworks::demo::paket().unwrap();
        let ops = naskah_eksplisit(&p);
        let (kartu, pn) = hitung(&ops);
        // setiap titik string = satu klik asli di kanvas, + satu klik titik awal untuk menutup poligon
        let harap: usize = p.sistem.iter().filter(|s| s.k == "echelon" || s.k == "silang").flat_map(|s| s.sol.iter()).flat_map(|s| s.s.iter()).map(|st| st.pts.len() + 1).sum();
        assert!(harap > 100, "data demo terlalu sedikit: {harap}");
        assert_eq!(pn, harap);
        assert!(kartu > 40, "kartu {kartu}");
        // tidak ada perubahan keadaan langsung kecuali yang diizinkan (antre berkas, lewati setelan awal, aktual)
        let jalan = ops.iter().filter(|o| matches!(o, Op::Jalan(_))).count();
        assert!(jalan <= 2 * 6 + 12, "op Jalan {jalan}");
    }

    #[test]
    fn implisit_poligon_y_lengkap_dan_analisis_semua_tab() {
        let p = oreworks::demo::paket().unwrap();
        let y = p.sistem.iter().find(|s| s.yp.as_ref().is_some_and(|v| !v.is_empty())).unwrap();
        let harap: usize = y.yp.as_ref().unwrap().iter().map(|s| s.pts.len() + 1).sum();
        let (_, pn) = hitung(&naskah_implisit(&p));
        // titik HW / FW sigmoid dihitung saat jalan (Rakit); poligon Y tertutup sudah tetap di naskah
        assert_eq!(pn, harap);
        let ops = naskah_analisis(&p);
        let tab: Vec<&str> = ops
            .iter()
            .filter_map(|o| match o {
                Op::Klik(Sasaran::Teks(t, 0), _) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        for t in ["Domain", "Ringkasan", "Dashboard geokimia", "Long section", "Profil strike", "Pertemuan vein", "Profil vertikal", "Envelope", "Belum teruji", "⚙ Interpretasi struktur", "⚑ Potensi terbuka", "★ Peta level"] {
            assert!(tab.contains(&t), "tab {t} tidak dikunjungi");
        }
    }
}
