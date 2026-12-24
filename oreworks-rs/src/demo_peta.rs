//! Demo Studio Pemetaan & Demo Analisis (HTML 0.35 `skPeta`, `skAna`, `petaGeo`, `petaPickCsv`, `petaOrto`):
//! geometri singkapan vein fiktif dari vein aktual paket demo, CSV pick-up, ortofoto bayangan topografi,
//! titik-titik digit tiap alat, dan daftar langkah. Pemutar ada di `ui_demo.rs` aplikasi.

use crate::demo::{Aksi, Langkah, Sistem};

/// garis tengah singkapan: pusat, arah jurus `u`, normal `n`, setengah panjang `l`, azimut jurus
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geo {
    pub c: [f64; 2],
    pub u: [f64; 2],
    pub n: [f64; 2],
    pub l: f64,
    pub az: f64,
}

impl Geo {
    /// titik plan pada jarak `t` sepanjang jurus dan `o` meter ke samping (berkelok 5 m, seperti HTML)
    pub fn at(&self, t: f64, o: f64) -> [f64; 2] {
        let w = o + 5.0 * (t / 35.0).sin();
        [self.c[0] + self.u[0] * t + self.n[0] * w, self.c[1] + self.u[1] * t + self.n[1] * w]
    }
}

/// `petaGeo`: sumbu utama (PCA) bagian atas vein aktual di plan
pub fn geo(y: &Sistem) -> Geo {
    let v: Vec<[f64; 3]> = y.akt.iter().flat_map(|a| a.absolut(y.e0, y.n0).chunks_exact(3).map(|q| [q[0], q[1], q[2]]).collect::<Vec<_>>()).collect();
    let zmax = v.iter().map(|q| q[2]).fold(f64::NEG_INFINITY, f64::max);
    let zmin = v.iter().map(|q| q[2]).fold(f64::INFINITY, f64::min);
    let cut = zmax - 0.3 * (zmax - zmin);
    let mut p: Vec<[f64; 2]> = v.iter().filter(|q| q[2] >= cut).map(|q| [q[0], q[1]]).collect();
    if p.len() < 4 {
        p = v.iter().map(|q| [q[0], q[1]]).collect();
    }
    if p.is_empty() {
        p.push([y.e, y.n]);
    }
    let k = p.len() as f64;
    let mx = p.iter().map(|q| q[0]).sum::<f64>() / k;
    let my = p.iter().map(|q| q[1]).sum::<f64>() / k;
    let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
    for q in &p {
        let (dx, dy) = (q[0] - mx, q[1] - my);
        a += dx * dx;
        b += dx * dy;
        c += dy * dy;
    }
    let th = 0.5 * (2.0 * b).atan2(a - c);
    let u = [th.cos(), th.sin()];
    let n = [-u[1], u[0]];
    let (mut t0, mut t1) = (f64::INFINITY, f64::NEG_INFINITY);
    for q in &p {
        let t = (q[0] - mx) * u[0] + (q[1] - my) * u[1];
        t0 = t0.min(t);
        t1 = t1.max(t);
    }
    let l = ((t1 - t0) / 2.0).clamp(40.0, 110.0);
    let l = if l.is_finite() { l } else { 40.0 };
    Geo { c: [mx, my], u, n, l, az: (u[0].atan2(u[1]).to_degrees() + 360.0) % 360.0 }
}

/// `petaPickCsv`: titik pick-up batas atas & bawah vein tiap 10 m (ID, East, North, RL, Code)
pub fn csv_pickup(g: &Geo, z: &dyn Fn(f64, f64) -> f64) -> String {
    let mut r = vec!["ID,East,North,RL,Code".to_string()];
    let mut k = 1;
    let mut t = -g.l;
    while t <= g.l + 0.1 {
        for o in [0.9, -0.9] {
            let p = g.at(t, o);
            let zz = z(p[0], p[1]);
            if !zz.is_finite() {
                continue;
            }
            r.push(format!("PU{:03},{:.3},{:.3},{:.3},VN", k, p[0], p[1], zz));
            k += 1;
        }
        t += 10.0;
    }
    r.join("\n")
}

/// `petaOrto`: ortofoto 320×320 dari bayangan topografi → (w, h, rgba, world file [A, D, B, E, C, F])
pub fn orto_bayang(g: &Geo, z: &dyn Fn(f64, f64) -> f64) -> (u32, u32, Vec<u8>, [f64; 6]) {
    let (w, h) = (320u32, 320u32);
    let e0 = g.c[0] - g.l * 1.6;
    let n1 = g.c[1] + g.l * 1.6;
    let px = g.l * 3.2 / w as f64;
    let mut im = vec![0u8; (w * h * 4) as usize];
    for j in 0..h {
        for i in 0..w {
            let e = e0 + (i as f64 + 0.5) * px;
            let n = n1 - (j as f64 + 0.5) * px;
            let (a, b, c, d) = (z(e - px, n), z(e + px, n), z(e, n - px), z(e, n + px));
            let mut v = 200.0;
            if a.is_finite() && b.is_finite() && c.is_finite() && d.is_finite() {
                let dx = (b - a) / (2.0 * px);
                let dy = (d - c) / (2.0 * px);
                let sh = (-dx * 0.6 + dy * 0.6 + 1.0) / (dx * dx + dy * dy + 1.0).sqrt();
                v = (120.0 + 110.0 * sh).clamp(60.0, 250.0);
            }
            let q = ((j * w + i) * 4) as usize;
            let tt = ((i * 7 + j * 13) % 17) as f64 / 17.0 * 10.0;
            im[q] = (v * 0.86 + tt).min(255.0) as u8;
            im[q + 1] = (v * 0.8 + tt).min(255.0) as u8;
            im[q + 2] = (v * 0.62 + tt).min(255.0) as u8;
            im[q + 3] = 255;
        }
    }
    (w, h, im, [px, 0.0, 0.0, -px, e0 + px / 2.0, n1 - px / 2.0])
}

/// titik plan untuk alat digit demo (`skPeta` bab 3), tanpa RL
pub fn titik(g: &Geo, k: &str) -> Vec<[f64; 2]> {
    let l = g.l;
    match k {
        "vein" => {
            let mut p = Vec::new();
            let mut t = -l;
            while t <= l + 0.1 {
                p.push(g.at(t, 0.9));
                t += 20.0;
            }
            p
        }
        "ch" => vec![g.at(-15.0, -9.0), g.at(-15.0, 9.0)],
        "kon" => [-1.0, -0.5, 0.0, 0.5, 1.0].iter().map(|&k: &f64| g.at(k * l * 0.9, -28.0 + 6.0 * k * k)).collect(),
        "sl" => {
            let c = g.at(l * 0.35, 0.0);
            vec![
                [c[0] + g.n[0] * 45.0 + g.u[0] * 12.0, c[1] + g.n[1] * 45.0 + g.u[1] * 12.0],
                [c[0] - g.n[0] * 45.0 - g.u[0] * 12.0, c[1] - g.n[1] * 45.0 - g.u[1] * 12.0],
            ]
        }
        "pol" => [[-0.7, 14.0], [0.1, 16.0], [0.7, 12.0], [0.6, -12.0], [-0.1, -15.0], [-0.7, -12.0]].iter().map(|&[k, o]| g.at(k * l, o)).collect(),
        "grab" => vec![g.at(-l * 0.45, 0.5), g.at(l * 0.55, -0.4)],
        "sd" => {
            let p = g.at(l * 0.1, 0.0);
            vec![p, [p[0] + g.u[0] * 14.0, p[1] + g.u[1] * 14.0]]
        }
        "obs" => vec![g.at(-l * 0.2, -20.0)],
        "wl" => vec![g.at(-l * 0.8, 3.5), g.at(l * 0.8, 3.5)],
        _ => Vec::new(),
    }
}

/// titik kontak di muka dinding: (E, N, kedalaman di bawah topografi)
pub fn titik_dinding(g: &Geo) -> Vec<([f64; 2], f64)> {
    let w = titik(g, "wl");
    let (a, b) = (w[0], w[1]);
    let len = (b[0] - a[0]).hypot(b[1] - a[1]);
    let (ux, uy) = ((b[0] - a[0]) / len, (b[1] - a[1]) / len);
    [-0.6, -0.2, 0.2, 0.6]
        .iter()
        .map(|&k: &f64| {
            let u = len * (0.5 + k * 0.8);
            ([a[0] + u * ux, a[1] + u * uy], 6.0 + 8.0 * (k + 0.6))
        })
        .collect()
}

pub const P1: &str = "Bab 1 · Data lapangan";
pub const P2: &str = "Bab 2 · Studio Pemetaan";
pub const P3: &str = "Bab 3 · Digit di plan";
pub const P4: &str = "Bab 4 · Edit";
pub const P5: &str = "Bab 5 · Muka dinding";
pub const P6: &str = "Bab 6 · Hasil";

/// `skPeta`
pub fn skenario_peta(y: &Sistem) -> Vec<Langkah> {
    let mut l = vec![Langkah { bab: P1, jd: "Memuat data bor simulasi".into(), kl: format!("{} lubang bor fiktif sebagai latar: collar, survey, assay dan log geologi.", y.nl), aksi: Aksi::MuatBor, min: 3000.0 }];
    let mut st = |bab: &'static str, jd: &str, kl: &str, aksi: Aksi, min: f64| l.push(Langkah { bab, jd: jd.into(), kl: kl.into(), aksi, min });
    st(P1, "Topografi", "Permukaan tanah: Studio Pemetaan otomatis membuat kontur dari topografi dan memakai RL-nya untuk tiap titik digit.", Aksi::MuatTopo, 3000.0);
    st(P1, "Titik pick-up singkapan vein", "Titik survei batas atas & bawah vein dari lapangan (CSV: ID, East, North, RL). Garis vein nanti menempel ke titik-titik ini.", Aksi::PetaPickup, 3000.0);
    st(P1, "Ortofoto", "Gambar udara ber-georeferensi (PNG + PGW) menjadi latar peta. Di sini dibuat dari bayangan topografi.", Aksi::PetaOrto, 3000.0);
    st(P2, "Buka Studio Pemetaan", "Meja gambar 2D tampak atas (plan). Semua fitur pemetaan didigit di sini, hasilnya langsung tampil di 3D. Pintasan: F8.", Aksi::PetaBuka, 3000.0);
    st(P2, "Latar & lapisan", "☰ Latar: kontur, ortofoto, pick-up, lubang bor dan fitur bisa dinyalakan / dimatikan tanpa keluar studio. Intip 3D di pojok kiri bawah ikut menampilkan hasil.", Aksi::PetaLatar, 3000.0);
    st(P2, "RL titik dari topografi", "Bawaan: tiap titik yang diklik mengambil RL dari topografi (atau dari pick-up bila menempel). Filter RL hanya untuk pit bertingkat.", Aksi::PetaRl, 3000.0);
    st(P3, "Digit vein (1)", "Klik titik demi titik di sepanjang singkapan; kursor menempel (snap) ke titik pick-up. Enter = selesai.", Aksi::PetaDigit("vein"), 3000.0);
    st(P3, "Channel sampling (2)", "Garis channel memotong vein. Interval sampel dibuat otomatis; kadar diisi lewat Editor lengkap atau impor CSV assay.", Aksi::PetaDigit("ch"), 3000.0);
    st(P3, "Kontak geologi (3)", "Batas litologi digambar sebagai garis kontak.", Aksi::PetaDigit("kon"), 3000.0);
    st(P3, "Jejak struktur (4)", "Sesar / shear dipetakan sebagai jejak struktur; arah dip dan nilainya diisi di panel atribut.", Aksi::PetaDigit("sl"), 3000.0);
    st(P3, "Poligon alterasi (5)", "Zona alterasi di sekitar vein; klik titik pertama lagi untuk menutup poligon.", Aksi::PetaDigit("pol"), 3000.0);
    st(P3, "Grab sample (6)", "Satu klik = satu titik grab. Sample_ID dan kadar diisi di panel atribut.", Aksi::PetaDigit("grab"), 3000.0);
    st(P3, "Strike / dip (7)", "Klik kiri di lokasi untuk menambah titik (seperti Grab). Dip dan strike dari bilah atas; strike kosong = strike titik terakhir. Ctrl+seret dari titik = strike ke arah seret.", Aksi::PetaDigit("sd"), 3000.0);
    st(P3, "Stasiun observasi (8)", "Titik observasi / foto lapangan; foto dan catatan dilampirkan lewat Editor lengkap.", Aksi::PetaDigit("obs"), 3000.0);
    st(P4, "Pilih & ubah atribut (V)", "Alat Pilih: klik fitur, lalu isi atributnya di panel kanan — di sini tebal dan dip vein.", Aksi::PetaPilih, 3000.0);
    st(P4, "Seret titik & urungkan", "Seret titik untuk memindah, Ctrl+klik garis untuk menyisip titik, Ctrl+Z untuk mengurungkan.", Aksi::PetaSeret, 3000.0);
    st(P5, "Garis dinding (W)", "Untuk memetakan dinding: klik dua titik sejajar dinding di plan; tampilan berganti ke penampang tegak sejajar garis itu.", Aksi::PetaDinding, 3000.0);
    st(P5, "Digit di muka dinding", "Di tampilan ini titik jatuh di bidang dinding: sumbu datar = jarak sepanjang dinding, sumbu tegak = RL.", Aksi::PetaDigitDinding, 3000.0);
    st(P5, "Kembali ke plan", "Tombol Plan / Muka dinding di bilah atas berpindah antar tampilan kapan saja.", Aksi::PetaPlan, 3000.0);
    st(P6, "Lihat hasil di 3D", "Tutup studio (F8): semua fitur sudah ada di 3D, panel Data, Layout peta dan ikut tersimpan di project.", Aksi::PetaHasil, 5000.0);
    l
}

pub const A1: &str = "Bab 1 · Data simulasi";
pub const A2: &str = "Bab 2 · Folder di Project Tree";
pub const A3: &str = "Bab 3 · Geokimia";
pub const A4: &str = "Bab 4 · Domain & geometri";
pub const A5: &str = "Bab 5 · Struktur & target";
pub const A6: &str = "Bab 6 · Peta & selesai";

/// nama folder demo Analisis
pub const FOLDER_ANA: &str = "Model vein 2026";

/// `skAna`
pub fn skenario_ana(y: &Sistem) -> Vec<Langkah> {
    let mut l = vec![Langkah { bab: A1, jd: "Memuat data bor simulasi".into(), kl: format!("{} lubang bor fiktif: collar, survey, assay dan log geologi.", y.nl), aksi: Aksi::MuatBor, min: 3000.0 }];
    let mut st = |bab: &'static str, jd: &str, kl: &str, aksi: Aksi, min: f64| l.push(Langkah { bab, jd: jd.into(), kl: kl.into(), aksi, min });
    st(A1, "Topografi", "Permukaan tanah dimuat untuk peta dan penampang.", Aksi::MuatTopo, 3000.0);
    st(A1, "Wireframe vein = domain", "Model tiap vein (simulasi) dimuat sebagai wireframe. Setiap wireframe menjadi satu domain di analisis.", Aksi::AnaWf, 4000.0);
    st(A2, "Project Tree", "Semua data tersusun per kelompok di panel Project (kiri): Data bor, Permukaan, Wireframe, Solid, Struktur, Pemetaan.", Aksi::AnaPohon, 3000.0);
    st(A2, "Klik kanan → Folder baru", "Seperti Leapfrog: klik kanan nama kelompok lalu Folder baru… Folder bisa bersarang dan hanya berisi objek sejenis.", Aksi::AnaFolder, 3000.0);
    st(A2, "Pindahkan objek ke folder", "Klik kanan objek → Pindahkan ke ▸. Di sini semua vein kecuali satu masuk folder; satu vein dibiarkan di luar.", Aksi::AnaPindah, 3000.0);
    st(A2, "Klik folder = folder aktif", "Folder aktif dipakai Analisis (domain wireframe) dan Studio; objek baru juga masuk ke folder ini. Klik nama kelompok untuk melepas.", Aksi::AnaAktif, 3000.0);
    st(A2, "Klik kanan objek", "Menu objek: Ganti nama…, Properti…, Pindahkan ke ▸, Hapus… (ekspor lewat panel Properti).", Aksi::AnaMenu, 3000.0);
    st(A3, "Buka jendela Analisis", "Tombol Analisis di bilah alat (atau menu Analisis → Jendela Analisis…).", Aksi::AnaTab("sum"), 3000.0);
    st(A3, "Dashboard geokimia", "Statistik otomatis dari assay: jumlah sampel, rata-rata tertimbang panjang, top-cut P97,5, box plot, korelasi, distribusi.", Aksi::AnaTab("gd"), 4500.0);
    st(A3, "Saring per domain", "Pilih Domain = satu vein; semua angka dan grafik dihitung ulang untuk vein itu saja.", Aksi::AnaDom, 3000.0);
    st(A3, "Label folder aktif", "Header panel Project menyebut folder aktif: analisis hanya memakai wireframe di folder itu.", Aksi::AnaLabel, 3000.0);
    st(A4, "Pertemuan vein", "Zona tempat dua domain vein berdekatan di sepanjang lubang bor (kandidat kadar tinggi / percabangan).", Aksi::AnaTab("jn"), 3000.0);
    st(A4, "Long section", "Penampang memanjang sepanjang jurus: sebaran intercept dan kadar × tebal.", Aksi::AnaTab("ls"), 3000.0);
    st(A4, "Envelope", "Selubung kadar di sekitar domain; dihitung dari interval bor di folder aktif.", Aksi::AnaTab("env"), 3000.0);
    st(A5, "Interpretasi struktur", "Usulan struktur dari pergeseran batas domain antarlubang, lengkap dengan uji signifikansi.", Aksi::AnaTab("si"), 4000.0);
    st(A5, "Target pemboran", "Belum teruji: bagian domain yang belum ditembus bor GC; Potensi terbuka: zona yang masih terbuka ke arah tertentu.", Aksi::AnaTab("op"), 3000.0);
    st(A6, "Peta analisis", "Peta level hasil analisis, siap ditambah ke Layout peta.", Aksi::AnaTab("pt"), 3000.0);
    st(A6, "Lepas folder aktif", "Klik nama kelompok Wireframe: analisis kembali memakai semua wireframe (termasuk vein di luar folder).", Aksi::AnaLepas, 3000.0);
    st(A6, "Demo selesai", "Data tetap terbuka: coba buat folder sendiri, ganti folder aktif, atau ekspor objek lewat panel Properti.", Aksi::Tunggu, 3000.0);
    l
}

#[cfg(test)]
mod uji {
    use super::*;

    fn g0() -> Geo {
        Geo { c: [1000.0, 2000.0], u: [0.0, 1.0], n: [-1.0, 0.0], l: 60.0, az: 0.0 }
    }

    #[test]
    fn geo_dari_paket_dan_titik_alat() {
        let p = crate::demo::paket().unwrap();
        let y = &p.sistem[0];
        let g = geo(y);
        assert!((40.0..=110.0).contains(&g.l), "setengah panjang {}", g.l);
        assert!((g.u[0].hypot(g.u[1]) - 1.0).abs() < 1e-9);
        assert!((g.u[0] * g.n[0] + g.u[1] * g.n[1]).abs() < 1e-9, "normal tegak lurus jurus");
        // pusat singkapan dekat pusat sistem (dalam 500 m)
        assert!((g.c[0] - y.e).hypot(g.c[1] - y.n) < 500.0);
        for k in ["vein", "ch", "kon", "sl", "pol", "grab", "sd", "obs", "wl"] {
            assert!(!titik(&g, k).is_empty(), "{k}");
        }
        assert_eq!(titik(&g, "pol").len(), 6);
        assert_eq!(skenario_peta(y).len(), 21);
        let a = skenario_ana(y);
        assert_eq!(a.len(), 20);
        assert!(a.iter().any(|l| l.aksi == Aksi::AnaTab("si")));
        // implisit: data bor, topografi, putar, lalu Studio Implisit; sistem bercabang punya langkah Cabang
        let im = crate::demo::skenario_imp(y);
        assert_eq!(im[0].aksi, Aksi::MuatBor);
        assert_eq!(im[3].aksi, Aksi::ImBuka);
        assert!(im.iter().any(|l| l.aksi == Aksi::ImCabang));
        assert_eq!(im.last().unwrap().aksi, Aksi::Tunggu);
        // sistem Y (splay): skenario khusus dengan string tertutup
        let ys = p.sistem.iter().find(|s| s.yp.is_some()).expect("paket punya sistem Y");
        assert!(ys.az.is_some() && ys.yp.as_ref().unwrap().len() >= 3);
        let sy = crate::demo::skenario_imp(ys);
        assert!(sy.iter().any(|l| l.aksi == Aksi::YDigit(false)) && sy.iter().any(|l| l.aksi == Aksi::YBangun(true)));
        assert!(!sy.iter().any(|l| l.aksi == Aksi::ImCabang), "Y = satu domain, tanpa cabang");
        assert_eq!(crate::demo::urut_y(5), vec![2, 3, 4, 1, 0]);
        assert_eq!(crate::demo::kalimat_y(1000.0, 1300.0, 1050.0), "Abu-abu = vein sebenarnya: 1.000 m³. Kontak bor saja: 1.300 m³ (130%, celah Y terisi); string tertutup Y: 1.050 m³ (105%).");
    }

    #[test]
    fn pickup_csv_dan_orto_bayang() {
        let g = g0();
        let t = csv_pickup(&g, &|_, _| 100.0);
        let ls: Vec<&str> = t.lines().collect();
        assert_eq!(ls[0], "ID,East,North,RL,Code");
        // -60..60 tiap 10 m = 13 posisi × 2 sisi
        assert_eq!(ls.len(), 1 + 26);
        assert!(ls[1].starts_with("PU001,") && ls[1].ends_with(",100.000,VN"));
        // RL tak terhingga dilewati
        assert_eq!(csv_pickup(&g, &|_, _| f64::NAN).lines().count(), 1);
        let (w, h, px, aff) = orto_bayang(&g, &|e, _| e * 0.1);
        assert_eq!((w, h, px.len()), (320, 320, 320 * 320 * 4));
        assert!(px.chunks_exact(4).all(|q| q[3] == 255));
        assert!((aff[0] - 0.6).abs() < 1e-9 && (aff[3] + 0.6).abs() < 1e-9);
        // kedalaman titik dinding naik 6 → 15,6 m
        let d = titik_dinding(&g);
        assert_eq!(d.len(), 4);
        assert!((d[0].1 - 6.0).abs() < 1e-9 && (d[3].1 - 15.6).abs() < 1e-9);
    }
}
