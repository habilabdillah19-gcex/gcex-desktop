//! Demo terpandu (HTML 0.26.0+ "Demo Studio Pemodelan", paket `#ow-demo`): data bor & topografi **fiktif** tertanam
//! (`aset/demo.json.gz`, dibuat ulang dengan `alat/demo_dari_html.py`) + skenario langkah (bab, judul, kalimat, aksi).
//! Mesin pemutar (jam virtual, jeda, lompat, kecepatan) ada di `ui_demo.rs` aplikasi.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct StrDemo {
    /// offset penampang (vertikal) atau RL (level)
    pub o: f64,
    /// titik di bidang penampang [jarak sepanjang garis, RL]
    pub pts: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SolDemo {
    pub nm: String,
    /// "v" vertikal / "h" level
    pub m: String,
    pub az: f64,
    /// induk (cabang)
    pub par: Option<String>,
    #[serde(rename = "S")]
    pub s: Vec<StrDemo>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Csv {
    pub collar: String,
    pub survey: String,
    pub assay: String,
    pub geologi: String,
}

/// vein aktual (hanya diketahui di data simulasi): verteks desimeter relatif (E0, N0, 0)
#[derive(Clone, Debug, Deserialize)]
pub struct Aktual {
    pub k: String,
    pub v: Vec<f64>,
    pub t: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Sistem {
    pub k: String,
    pub nm: String,
    pub desk: String,
    pub pre: String,
    #[serde(rename = "E0")]
    pub e0: f64,
    #[serde(rename = "N0")]
    pub n0: f64,
    #[serde(rename = "E")]
    pub e: f64,
    #[serde(rename = "N")]
    pub n: f64,
    /// jumlah lubang
    pub nl: usize,
    /// volume vein aktual (m³)
    pub vakt: f64,
    pub csv: Csv,
    pub topo: String,
    pub sol: Vec<SolDemo>,
    pub akt: Vec<Aktual>,
    /// sistem Y (splay): poligon batas vein per penampang [jarak, RL] dan azimut penampang (`Y.yp`, `Y.az`)
    #[serde(default)]
    pub yp: Option<Vec<StrDemo>>,
    #[serde(default)]
    pub az: Option<f64>,
}

impl Aktual {
    /// verteks absolut (E, N, RL) datar
    pub fn absolut(&self, e0: f64, n0: f64) -> Vec<f64> {
        self.v.chunks_exact(3).flat_map(|q| [q[0] / 10.0 + e0, q[1] / 10.0 + n0, q[2] / 10.0]).collect()
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Paket {
    pub sistem: Vec<Sistem>,
}

static GZ: &[u8] = include_bytes!("../aset/demo.json.gz");

/// paket demo tertanam
pub fn paket() -> anyhow::Result<Paket> {
    use std::io::Read;
    let mut s = String::new();
    flate2::read::GzDecoder::new(GZ).read_to_string(&mut s)?;
    Ok(serde_json::from_str(&s)?)
}

/// aksi satu langkah (dijalankan bertahap oleh pemutar)
#[derive(Clone, Debug, PartialEq)]
pub enum Aksi {
    MuatBor,
    MuatTopo,
    /// putar kamera (derajat, ms)
    Putar(f64, f64),
    BukaStudio,
    AturPenampang,
    /// solid ke-j (baru / cabang)
    SolidBaru(usize),
    ModeLevel,
    /// string k0..k1 solid ke-j; `cepat` = dipercepat
    Digit { j: usize, k0: usize, k1: usize, cepat: u8 },
    Volume,
    Union,
    Hasil3D,
    Aktual,
    Tunggu,
    // Demo Studio Pemetaan (`demo_peta.rs`)
    PetaPickup,
    PetaOrto,
    PetaBuka,
    PetaLatar,
    PetaRl,
    /// alat digit: vein, ch, kon, sl, pol, grab, sd, obs
    PetaDigit(&'static str),
    PetaPilih,
    PetaSeret,
    PetaDinding,
    PetaDigitDinding,
    PetaPlan,
    PetaHasil,
    // Demo Analisis & folder Project Tree
    AnaWf,
    AnaPohon,
    AnaFolder,
    AnaPindah,
    AnaAktif,
    AnaMenu,
    /// buka jendela Analisis pada tab: gd, jn, ls, env, si, op, pt
    AnaTab(&'static str),
    AnaDom,
    AnaLabel,
    AnaLepas,
    // Demo Implisit (HTML `DM.skImp`)
    ImBuka,
    ImTampilan,
    ImFlagKolom,
    ImFlag,
    ImCabang,
    ImBangun,
    ImVolume,
    ImString,
    ImSayatan,
    ImLevel,
    // Demo Implisit sistem Y (HTML `skSplay`)
    YBuka,
    YFlag,
    /// bangun domain VY; `true` = sesudah string tertutup Y
    YBangun(bool),
    /// digit poligon Y: `false` = penampang tengah, `true` = penampang lain (dipercepat)
    YDigit(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Langkah {
    pub bab: &'static str,
    pub jd: String,
    pub kl: String,
    pub aksi: Aksi,
    /// lama minimum (ms, jam virtual)
    pub min: f64,
}

pub fn fmt(v: f64, d: usize) -> String {
    let s = format!("{:.*}", d, v);
    let (a, b) = s.split_once('.').map(|(a, b)| (a.to_string(), Some(b.to_string()))).unwrap_or((s.clone(), None));
    let neg = a.starts_with('-');
    let a = a.trim_start_matches('-');
    let mut r = String::new();
    for (i, c) in a.chars().enumerate() {
        if i > 0 && (a.len() - i) % 3 == 0 {
            r.push('.');
        }
        r.push(c);
    }
    let b = b.map(|b| b.trim_end_matches('0').to_string()).filter(|b| !b.is_empty());
    format!("{}{}{}", if neg { "-" } else { "" }, r, b.map(|b| format!(",{b}")).unwrap_or_default())
}

pub const B1: &str = "Bab 1 · Data simulasi";
pub const B2: &str = "Bab 2 · Penampang";
pub const B3: &str = "Bab 3 · Digit string";
pub const B4: &str = "Bab 4 · Cabang & ujung";
pub const B5: &str = "Bab 5 · Hasil";

/// skenario (`skenario(Y)` HTML)
pub fn skenario(y: &Sistem) -> Vec<Langkah> {
    let mut l = Vec::new();
    let mut st = |bab: &'static str, jd: String, kl: String, aksi: Aksi, min: f64| l.push(Langkah { bab, jd, kl, aksi, min });
    st(B1, "Memuat data bor simulasi".into(), format!("{} lubang bor fiktif menembus sistem vein \"{}\": collar, survey, assay dan log geologi.", y.nl, y.nm), Aksi::MuatBor, 3200.0);
    st(B1, "Topografi".into(), "Permukaan tanah ikut dimuat agar solid bisa dipotong di bawah topografi.".into(), Aksi::MuatTopo, 3200.0);
    st(B1, "Lihat lubang bor di 3D".into(), "Warna lubang = kadar Au; interval kadar tinggi adalah tempat bor menembus vein.".into(), Aksi::Putar(70.0, 7000.0), 4000.0);
    st(B2, "Buka Studio Pemodelan".into(), "Studio adalah meja gambar penampang 2D bergaya CAD; jendela 3D kecil di pojok ikut menampilkan hasilnya.".into(), Aksi::BukaStudio, 3200.0);
    let az0 = y.sol.first().map(|s| s.az).unwrap_or(0.0);
    st(B2, "Arah & jarak penampang".into(), format!("Penampang dibuat tegak lurus jurus vein (az {}°), tiap 20 m dengan tebal irisan ±10 m.", fmt(az0, 1)), Aksi::AturPenampang, 3200.0);
    for (j, s0) in y.sol.iter().enumerate() {
        let cab = s0.par.is_some();
        let pertama = j == 0;
        let lv = s0.m == "h";
        let (bab, jd, kl) = if cab {
            (B4, format!("Cabang \"{}\" dari \"{}\"", s0.nm, s0.par.as_deref().unwrap_or("")), "Alat B membuat solid cabang yang otomatis disatukan (union) dengan induknya.".to_string())
        } else {
            (B3, format!("Solid baru \"{}\"", s0.nm), if pertama { "Satu solid = satu tubuh vein; namanya diketik di panel kanan." } else { "Tubuh vein berikutnya digambar sebagai solid tersendiri." }.to_string())
        };
        st(bab, jd, kl, Aksi::SolidBaru(j), if cab { 3600.0 } else { 3000.0 });
        if lv {
            st(B4, "Mode Level (RL)".into(), "Tubuh pendek dan miring (jog) lebih pas digambar sebagai irisan mendatar di beberapa RL.".into(), Aksi::ModeLevel, 3400.0);
        }
        let n = s0.s.len();
        let n_pel = if pertama { 2.min(n) } else { 0 };
        for k in 0..n_pel {
            let jd = format!("String {} dari {}{}", k + 1, n, if lv { format!(" · RL {}", fmt(s0.s[k].o, 0)) } else { String::new() });
            let kl = if k == 0 { "Klik titik-titik batas vein mengikuti kontak bor kadar tinggi; klik titik awal untuk menutup poligon." } else { "Pindah ke penampang berikutnya (▶) lalu gambar lagi; string langsung tersambung menjadi solid." };
            st(B3, jd, kl.into(), Aksi::Digit { j, k0: k, k1: k + 1, cepat: 0 }, 3200.0);
        }
        if n > n_pel {
            let jd = if n_pel > 0 { format!("String {}–{} · {}", n_pel + 1, n, s0.nm) } else { format!("String {} penampang · {}", n, s0.nm) };
            let kl = if n_pel > 0 {
                "Sisa penampang digambar dengan cara yang sama (dipercepat); garis kuning menandai lubang yang memotong vein miring."
            } else if cab {
                "String cabang digambar di penampang yang memotongnya."
            } else if lv {
                "Satu poligon per RL, dari atas ke bawah."
            } else {
                "String digambar di tiap penampang yang memotong vein ini."
            };
            st(if cab { B4 } else { B3 }, jd, kl.into(), Aksi::Digit { j, k0: n_pel, k1: n, cepat: if j >= 2 { 2 } else { 1 } }, 2500.0);
        }
        if !cab && pertama {
            st(B3, "Volume & kerapatan".into(), "Panel kanan menghitung volume dan tonase; label hijau/kuning menilai rapat penampang terhadap tebal vein.".into(), Aksi::Volume, 4200.0);
        }
    }
    st(B5, "Union & pemeriksaan".into(), "Solid induk dan cabangnya disatukan (boolean union); panel memberi peringatan bila ada bagian yang tidak menyambung.".into(), Aksi::Union, 4200.0);
    st(B5, "Hasil di 3D".into(), "Solid hasil digit (berwarna) bersama lubang bor; kamera berputar mengelilingi model.".into(), Aksi::Hasil3D, 5000.0);
    st(B5, "Bandingkan dengan vein sebenarnya".into(), String::new(), Aksi::Aktual, 5000.0);
    st(B5, "Demo selesai".into(), "Data dan solid tetap terbuka: coba sendiri — geser titik (V), tambah string, atau ubah ujung solid.".into(), Aksi::Tunggu, 3500.0);
    l
}

/// skenario **Implisit** (`DM.skImp`): tiga langkah data dari skenario eksplisit, lalu Studio Implisit
pub fn skenario_imp(y: &Sistem) -> Vec<Langkah> {
    if y.yp.as_ref().is_some_and(|v| !v.is_empty()) {
        return skenario_splay(y);
    }
    let mut l: Vec<Langkah> = skenario(y).into_iter().take(3).collect();
    let mut st = |bab: &'static str, jd: &str, kl: &str, aksi: Aksi, min: f64| l.push(Langkah { bab, jd: jd.into(), kl: kl.into(), aksi, min });
    const I2: &str = "Bab 2 · Studio Implisit";
    const I3: &str = "Bab 3 · Flag interval";
    const I4: &str = "Bab 4 · Permukaan RBF";
    const I5: &str = "Bab 5 · String & sayatan";
    const I6: &str = "Bab 6 · Hasil";
    st(I2, "Buka Studio Implisit", "Menu Pemodelan → Studio Implisit: geomodeller GC-Ex (flag interval, string HW / FW, permukaan RBF) dalam satu jendela.", Aksi::ImBuka, 3200.0);
    st(I2, "Tampilan penampang & 3D", "Penampang · 3D · Belah: jendela Studio Implisit tetap terbuka sementara viewport berganti tampilan.", Aksi::ImTampilan, 3600.0);
    st(I3, "Flag dari kolom kode", "Kolom log Vein_Type: tiap kode menjadi satu domain, interval bor ber-kode itu langsung ter-flag.", Aksi::ImFlagKolom, 4200.0);
    st(I3, "Flag di penampang", "Mode ✎ Flag: klik interval untuk menandai atau melepas, tarik sepanjang lubang = rentang, Shift + tarik = kotak, Ctrl+Z urungkan.", Aksi::ImFlag, 4200.0);
    if y.sol.iter().any(|s| s.par.is_some()) {
        st(I4, "Cabang dari induk", "Domain cabang diikat ke induknya: kontak induk di dekatnya menjadi titik percabangan, lalu induk + cabang disatukan (union).", Aksi::ImCabang, 4000.0);
    }
    st(I4, "Bangun semua domain", "Permukaan HW dan FW tiap domain dihitung dengan RBF dari kontak bor, dipotong topografi, lalu ditutup menjadi solid.", Aksi::ImBangun, 4600.0);
    st(I4, "Volume & Vein System", "Panel kanan: volume dan tonase domain aktif; tabel Vein System menjumlahkan semua domain. Parameter lain ada di Lanjutan.", Aksi::ImVolume, 4200.0);
    st(I5, "String kontrol HW / FW", "Tarik otomatis menyambung kontak HW dan FW di penampang ini menjadi string; string bisa disunting untuk mengarahkan permukaan di antara bor.", Aksi::ImString, 4400.0);
    st(I5, "Pindah sayatan", "Penampang lain melintang vein: string dan kontak ikut berganti; tombol ◀ ▶ menggeser sejauh langkah.", Aksi::ImSayatan, 3800.0);
    st(I5, "Shift + klik = penampang Level", "Di penampang vertikal, Shift + klik pada RL yang diinginkan langsung membuka penampang mendatar (Level).", Aksi::ImLevel, 3600.0);
    st(I6, "Hasil di 3D", "Solid implisit tiap domain bersama lubang bor; kamera berputar mengelilingi model.", Aksi::Hasil3D, 5000.0);
    st(I6, "Dibandingkan dengan vein sebenarnya", "", Aksi::Aktual, 5000.0);
    st(I6, "Demo selesai", "Coba sendiri: ubah parameter di panel kanan, flag interval di penampang, atau pilih Stratified / Laterit untuk endapan berlapis.", Aksi::Tunggu, 3500.0);
    l
}

/// nama domain tunggal demo Y
pub const DOM_Y: &str = "VY";

/// `skSplay`: vein curam yang pecah ke atas (Y) dimodelkan sebagai satu domain dengan string tertutup
pub fn skenario_splay(y: &Sistem) -> Vec<Langkah> {
    let mut l: Vec<Langkah> = skenario(y).into_iter().take(3).collect();
    let mut st = |bab: &'static str, jd: &str, kl: &str, aksi: Aksi, min: f64| l.push(Langkah { bab, jd: jd.into(), kl: kl.into(), aksi, min });
    const Y2: &str = "Bab 2 · Studio Implisit";
    const Y3: &str = "Bab 3 · Satu domain";
    const Y4: &str = "Bab 4 · String tertutup Y";
    const Y5: &str = "Bab 5 · Hasil";
    st(Y2, "Buka Studio Implisit", "Vein curam ini pecah ke atas menjadi dua lengan: di penampang tegak lurus jurus bentuknya huruf Y.", Aksi::YBuka, 4200.0);
    st(Y3, "Satu domain untuk batang + dua lengan", "Kode log VY1 (batang), VY2 dan VY3 (lengan) di-flag ke satu domain VY: vein bercabang dimodelkan sebagai satu tubuh, tanpa domain cabang.", Aksi::YFlag, 5200.0);
    st(Y3, "Bangun dari kontak bor saja", "Satu domain = satu pasang permukaan HW / FW. Ruang di antara kedua lengan tidak bisa dikosongkan: celah Y ikut terisi.", Aksi::YBangun(false), 5200.0);
    st(Y4, "Digit batas Y — string tertutup", "Solid kontak bor saja disembunyikan selama digit, jadi yang tampak hanya poligon Y. Alat Digit sama dengan HW / FW: klik batas vein, lalu klik titik awal untuk menutup.", Aksi::YDigit(false), 4000.0);
    st(Y4, "Penampang lain (dipercepat)", "Pindah penampang (▶) lalu tutup poligon Y lagi. Penampang tanpa celah cukup digambar sebagai poligon biasa.", Aksi::YDigit(true), 3000.0);
    st(Y4, "Bangun ulang: lajur otomatis", "Poligon disapu sepanjang sumbunya: 1 pasang tepi = batang, 2 pasang = dua lengan. Tiap lajur dibangun RBF HW / FW lalu disatukan (union) menjadi satu solid.", Aksi::YBangun(true), 5600.0);
    st(Y4, "Volume & lajur", "Panel parameter: volume domain VY dari solid gabungan; peringatan muncul bila lajur tidak menyatu.", Aksi::ImVolume, 4200.0);
    st(Y5, "Hasil di 3D", "Satu solid VY: batang di bawah, dua lengan menuju permukaan.", Aksi::Hasil3D, 5000.0);
    st(Y5, "Dibandingkan dengan vein sebenarnya", "", Aksi::Aktual, 5000.0);
    st(Y5, "Demo selesai", "Coba sendiri: geser titik poligon (klik-tarik), tambah poligon di penampang lain, atau digit HW / FW terbuka di domain yang sama.", Aksi::Tunggu, 3500.0);
    l
}

/// urutan penampang digit Y: tengah dulu, lalu ke kanan, lalu ke kiri (`ord` HTML)
pub fn urut_y(n: usize) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    let m = n / 2;
    let mut o = vec![m];
    o.extend(m + 1..n);
    o.extend((0..m).rev());
    o
}

/// kalimat perbandingan demo Y
pub fn kalimat_y(vakt: f64, v0: f64, v: f64) -> String {
    let p = |x: f64| fmt((100.0 * x / vakt.max(1e-9)).round(), 0);
    format!(
        "Abu-abu = vein sebenarnya: {} m³. Kontak bor saja: {} m³ ({}%, celah Y terisi); string tertutup Y: {} m³ ({}%).",
        fmt(vakt.round(), 0),
        fmt(v0.round(), 0),
        p(v0),
        fmt(v.round(), 0),
        p(v)
    )
}

/// kalimat perbandingan volume (`kalimatBanding`)
pub fn kalimat_banding(vakt: f64, vol_model: f64) -> String {
    format!(
        "Abu-abu = vein sebenarnya (hanya diketahui di data simulasi): {} m³; model dari bor: {} m³ ({}%).",
        fmt(vakt.round(), 0),
        fmt(vol_model.round(), 0),
        fmt((100.0 * vol_model / vakt.max(1e-9)).round(), 0)
    )
}

/// `ease` HTML (kubik masuk-keluar)
pub fn ease(p: f64) -> f64 {
    if p < 0.5 { 4.0 * p * p * p } else { 1.0 - (-2.0 * p + 2.0).powi(3) / 2.0 }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn paket_dan_skenario() {
        let p = paket().unwrap();
        assert_eq!(p.sistem.iter().map(|s| s.k.as_str()).collect::<Vec<_>>(), ["sigmoid", "echelon", "silang", "splay"]);
        let y = &p.sistem[0];
        assert_eq!(y.nl, 41);
        assert!(y.csv.collar.starts_with("Hole_ID,X,Y,Z"));
        // data fiktif: koordinat sistem lokal simulasi
        assert_eq!((y.e0, y.n0), (70000.0, 30000.0));
        let l = skenario(y);
        assert_eq!(l[0].aksi, Aksi::MuatBor);
        assert!(l[0].kl.starts_with("41 lubang bor fiktif"));
        assert_eq!(l.last().unwrap().jd, "Demo selesai");
        // semua string semua solid tercakup tepat sekali oleh langkah Digit
        for (j, s) in y.sol.iter().enumerate() {
            let mut n = 0;
            for x in &l {
                if let Aksi::Digit { j: jj, k0, k1, .. } = x.aksi {
                    if jj == j {
                        n += k1 - k0;
                    }
                }
            }
            assert_eq!(n, s.s.len(), "solid {}", s.nm);
        }
        // sistem dengan solid level punya langkah "Mode Level (RL)"
        let e = p.sistem.iter().find(|s| s.k == "echelon").unwrap();
        assert!(skenario(e).iter().any(|x| x.aksi == Aksi::ModeLevel));
        // vein aktual → koordinat absolut
        let a = &y.akt[0];
        let v = a.absolut(y.e0, y.n0);
        assert_eq!(v.len(), a.v.len());
        assert!((v[0] - (a.v[0] / 10.0 + 70000.0)).abs() < 1e-9);
    }

    #[test]
    fn format_angka() {
        assert_eq!(fmt(88.19, 1), "88,2");
        assert_eq!(fmt(49458.3, 0), "49.458");
        assert_eq!(fmt(20.0, 1), "20");
        assert_eq!(kalimat_banding(1000.0, 905.0), "Abu-abu = vein sebenarnya (hanya diketahui di data simulasi): 1.000 m³; model dari bor: 905 m³ (91%).");
        assert!((ease(0.5) - 0.5).abs() < 1e-12 && ease(0.0) == 0.0 && ease(1.0) == 1.0);
    }
}
