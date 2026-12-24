//! Uji UI tanpa layar: jendela dilukis lewat `egui::Context::run_ui`, tidak boleh panik.
use crate::{App, judul, pohon};
use eframe::egui;

fn lukis(a: &mut App, ctx: &egui::Context, w: f32, h: f32) {
    let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h))), ..Default::default() };
    let _ = ctx.run_ui(raw, |ui| a.lukis(ui));
}

/// Urutan node akar = Project Tree HTML (INVENTARIS.md); judulnya dicocokkan dengan data/inventaris/tahap.tsv.
#[test]
fn akar_pohon_sama_html() {
    let id: Vec<&str> = pohon::AKAR.iter().map(|n| n.0).collect();
    assert_eq!(id.join(" "), "proj sp bm ref wf fl dig rep out am reg sv set");
    let tsv = include_str!("../../data/inventaris/tahap.tsv");
    for (id, t) in pohon::AKAR {
        let l = tsv.lines().find(|l| l.starts_with(&format!("node\t{id}\t"))).unwrap_or_else(|| panic!("{id} tidak ada di inventaris"));
        let k: Vec<&str> = l.split('\t').collect();
        assert_eq!(k[2], t, "judul {id}");
        assert_eq!(k[3], pohon::tahap(id), "tahap {id}");
    }
}

#[test]
fn jendela_terlukis_tanpa_panik() {
    let m = Meja::baru("lukis");
    let (_, p) = m.proyek_html();
    let mut a = m.app("Budi");
    lukis(&mut a, &m.ctx, 800.0, 500.0);
    a.buka_berkas(p);
    m.selesai(&mut a);
    for (id, _) in pohon::AKAR {
        a.pilih = id.into();
        lukis(&mut a, &m.ctx, 1480.0, 900.0);
        lukis(&mut a, &m.ctx, 800.0, 500.0);
    }
}

#[test]
fn judul_memuat_versi() {
    assert_eq!(judul(), format!("GC-Ex Block Model {} (prototipe native)", env!("CARGO_PKG_VERSION")));
}

#[test]
fn pesan_tanpa_grafis_berbahasa_indonesia() {
    let p = crate::pesan_grafis("no adapter");
    assert!(p.contains("Perbarui driver kartu grafis") && p.contains("no adapter"));
}

// ---------- project ----------
use crate::sesi::{Dialog, LetakSumber, kunci};
use bm_core::{json as j, kemas};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct Meja {
    d: PathBuf,
    ctx: egui::Context,
}
impl Meja {
    fn baru(nama: &str) -> Meja {
        let d = std::env::temp_dir().join(format!("bmui_{nama}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let ctx = egui::Context::default();
        crate::tema::pasang(&ctx, true);
        Meja { d, ctx }
    }
    fn app(&self, orang: &str) -> App {
        let mut a = App::baru(&self.d.join(format!("appdata-{orang}")), None);
        if !orang.is_empty() {
            a.setel_pengguna(orang);
        }
        self.selesai(&mut a);
        a
    }
    /// Folder proyek tulisan HTML asli + file .dh3d-nya.
    fn proyek_html(&self) -> (PathBuf, PathBuf) {
        use base64::Engine;
        use std::io::Read;
        let mut t = String::new();
        flate2::read::GzDecoder::new(&include_bytes!("../../data/proyek/folder_k.json.gz")[..]).read_to_string(&mut t).unwrap();
        let k: serde_json::Value = serde_json::from_str(&t).unwrap();
        let isi = |v: &serde_json::Value| base64::engine::general_purpose::STANDARD.decode(v.as_str().unwrap()).unwrap();
        let f = self.d.join("Proyek Uji");
        for (n, v) in k["folder"].as_object().unwrap() {
            fs::create_dir_all(f.join(n).parent().unwrap()).unwrap();
            fs::write(f.join(n), isi(v)).unwrap();
        }
        let p = self.d.join("a.prj");
        fs::write(&p, isi(&k["berkas"]["VeinA_Simulasi.prj"])).unwrap();
        (f, p)
    }
    /// Jalankan semua pekerjaan latar sampai habis, sambil melukis jendela di setiap langkah.
    fn selesai(&self, a: &mut App) {
        lukis(a, &self.ctx, 1280.0, 800.0);
        while a.kerja.sibuk() {
            let b = a.kerja.tunggu();
            b(a);
            lukis(a, &self.ctx, 1280.0, 800.0);
        }
    }
}
impl Drop for Meja {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.d);
    }
}
fn utama(f: &Path) -> kemas::Isi {
    kemas::buka(&fs::read_to_string(f.join("gcex_project.json")).unwrap()).unwrap()
}
fn ganti_site(a: &mut App, s: &str) {
    a.proyek.as_mut().unwrap().setel_site(s);
    a.kotor();
}
/// Seolah 4 detik berlalu sejak perubahan terakhir.
fn tunggu_simpan(m: &Meja, a: &mut App) {
    a.kotor_sejak = Instant::now().checked_sub(Duration::from_secs(4));
    m.selesai(a);
}

#[test]
fn buka_folder_ubah_simpan_otomatis_tutup() {
    let m = Meja::baru("alur");
    let (f, _) = m.proyek_html();
    let mut a = m.app("");
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    assert!(matches!(a.dialog, Some(Dialog::Nama(_, Some(_)))), "nama ditanya dulu");
    a.dialog = None;
    a.setel_pengguna("Budi");
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    assert_eq!((a.tampak.base, a.tampak.hanya_baca), (2, false));
    assert!(f.join("gcex.lock").exists());
    assert!(matches!(a.dialog, Some(Dialog::Sambungkan { .. })), "file sumber tidak ada di folder");
    a.dialog = None;
    ganti_site(&mut a, "Site X");
    m.selesai(&mut a);
    assert_eq!(a.tampak.base, 2, "belum 3 detik");
    tunggu_simpan(&m, &mut a);
    assert_eq!((a.tampak.base, utama(&f).body["work"]["site"].as_str().unwrap()), (3, "Site X"));
    assert!(!a.belum_aman());
    // perubahan tepat sebelum menutup ikut tersimpan, kunci dilepas
    ganti_site(&mut a, "Site Y");
    a.minta_tutup();
    m.selesai(&mut a);
    assert!(a.boleh_tutup && a.dialog.is_none());
    assert_eq!(utama(&f).body["work"]["site"], "Site Y");
    assert!(!f.join("gcex.lock").exists());
}

#[test]
fn folder_sama_dibuka_lagi_tidak_membuang_perubahan() {
    let m = Meja::baru("ulang");
    let (f, _) = m.proyek_html();
    let mut a = m.app("Budi");
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    a.dialog = None;
    ganti_site(&mut a, "baru saja diketik");
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    assert_eq!(a.proyek.as_ref().unwrap().site(), "baru saja diketik");
    assert!(f.join("gcex.lock").exists(), "kunci sesi ini tetap ada sesudah dibuka ulang");
}

#[test]
fn folder_terputus_lalu_kembali() {
    let m = Meja::baru("putus");
    let (f, _) = m.proyek_html();
    let mut a = m.app("Budi");
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    a.dialog = None;
    let lain = m.d.join("pindah");
    fs::rename(&f, &lain).unwrap();
    ganti_site(&mut a, "saat putus");
    tunggu_simpan(&m, &mut a);
    assert!(!a.tampak.galat.is_empty() && a.belum_aman() && !f.exists());
    // menutup saat gagal: ditanya, tidak hilang diam-diam
    a.minta_tutup();
    m.selesai(&mut a);
    assert!(!a.boleh_tutup && matches!(a.dialog, Some(Dialog::BelumAman(..))));
    a.dialog = None;
    fs::rename(&lain, &f).unwrap();
    tunggu_simpan(&m, &mut a);
    assert!(a.tampak.galat.is_empty() && !a.belum_aman());
    assert_eq!(utama(&f).body["work"]["site"], "saat putus");
    // dibuka dari daftar ketika folder terputus: salinan lokal, lalu tersambung lagi dan perubahannya masuk folder
    a.ke_layar_awal();
    m.selesai(&mut a);
    fs::rename(&f, &lain).unwrap();
    let e = a.daftar[0].clone();
    a.buka_lokal(&e);
    m.selesai(&mut a);
    assert_eq!(a.proyek.as_ref().unwrap().site(), "saat putus");
    assert!(a.folder.is_none() && a.tertunda.is_some());
    ganti_site(&mut a, "dikerjakan di rumah");
    tunggu_simpan(&m, &mut a);
    fs::rename(&lain, &f).unwrap();
    a.hubungkan();
    m.selesai(&mut a);
    tunggu_simpan(&m, &mut a);
    assert!(a.tampak.konflik.is_none() && a.tertunda.is_none());
    assert_eq!(utama(&f).body["work"]["site"], "dikerjakan di rumah");
}

#[test]
fn dua_orang_hanya_baca_dan_konflik() {
    let m = Meja::baru("dua");
    let (f, _) = m.proyek_html();
    let (mut a, mut b) = (m.app("Ani"), m.app("Budi"));
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    a.dialog = None;
    b.buka_folder(f.clone());
    m.selesai(&mut b);
    let Some(Dialog::Dipakai(mut bk, l)) = b.dialog.take() else { panic!("harus ditanya") };
    assert_eq!(l.nama, "Ani");
    bk.folder.hanya_baca = true;
    b.baca_data(bk);
    m.selesai(&mut b);
    b.dialog = None;
    ganti_site(&mut b, "Budi tidak boleh masuk");
    tunggu_simpan(&m, &mut b);
    assert_eq!(json_rev(&f), 2);
    // Budi mengambil alih, Ani tetap mengetik: Ani beralih hanya-baca, folder berisi versi Budi
    b.buka_folder(f.clone());
    m.selesai(&mut b);
    let Some(Dialog::Dipakai(mut bk, _)) = b.dialog.take() else { panic!() };
    bk.folder.ambil_alih();
    b.baca_data(bk);
    m.selesai(&mut b);
    b.dialog = None;
    assert_eq!(b.daftar_lokal(), 2, "perubahan hanya-baca milik Budi diamankan, tidak tertimpa versi folder");
    ganti_site(&mut b, "versi Budi");
    tunggu_simpan(&m, &mut b);
    ganti_site(&mut a, "versi Ani");
    tunggu_simpan(&m, &mut a);
    assert!(a.tampak.hanya_baca);
    assert_eq!(utama(&f).body["work"]["site"], "versi Budi");
    // Budi selesai; Ani menghubungkan lagi dengan versi lama → konflik, lalu memilih versinya sendiri
    b.minta_tutup();
    m.selesai(&mut b);
    a.ke_layar_awal();
    m.selesai(&mut a);
    let mut e = a.daftar[0].clone();
    e.folder = None;
    a.buka_lokal(&e);
    m.selesai(&mut a);
    assert!(a.tampak.konflik.is_some() && a.belum_aman());
    a.pakai_versi_saya();
    m.selesai(&mut a);
    assert!(a.tampak.konflik.is_none());
    assert_eq!(utama(&f).body["work"]["site"], "versi Ani");
    let lama = fs::read_dir(f.join("backup")).unwrap().flatten().find(|e| e.file_name().to_string_lossy().starts_with("SEBELUM_TIMPA_")).unwrap();
    assert_eq!(kemas::buka(&fs::read_to_string(lama.path()).unwrap()).unwrap().body["work"]["site"], "versi Budi");
}
fn json_rev(f: &Path) -> i64 {
    j::bulat(&utama(f).meta, "rev")
}
impl App {
    fn daftar_lokal(&self) -> usize {
        kunci(&self.lokal).daftar(&kunci(&self.pref)).len()
    }
}

#[test]
fn prj_dibuka_disimpan_dan_sumbernya_disalin() {
    let m = Meja::baru("prj");
    let (_, p) = m.proyek_html();
    let mut a = m.app("Budi");
    a.buka_berkas(p.clone());
    m.selesai(&mut a);
    assert!(a.folder.is_none() && matches!(a.sumber, LetakSumber::Arsip(..)));
    let nama = a.proyek.as_ref().unwrap().nama.clone();
    let s = a.proyek.as_ref().unwrap().sumber().unwrap();
    // disimpan lagi berikut sumbernya
    let q = m.d.join("b.prj");
    a.simpan_prj(q.clone(), Some((s.nama.clone(), a.sumber.clone())));
    m.selesai(&mut a);
    a.simpan_dh3d(m.d.join("b.dh3d"));
    m.selesai(&mut a);
    let mut b = m.app("Ani");
    b.buka_berkas(q);
    m.selesai(&mut b);
    assert!(b.proyek.as_ref().unwrap().ke_dh3d() == fs::read_to_string(m.d.join("b.dh3d")).unwrap());
    // ke folder kosong, lalu sumbernya disalin dan ditemukan lagi
    let f = m.d.join("kosong");
    fs::create_dir(&f).unwrap();
    b.buka_folder(f.clone());
    m.selesai(&mut b);
    assert_eq!(utama(&f).meta["name"], nama.as_str());
    assert!(matches!(b.dialog, Some(Dialog::SalinSumber(_))));
    b.dialog = None;
    b.salin_sumber(s.clone(), b.sumber.clone());
    m.selesai(&mut b);
    assert_eq!(b.sumber, LetakSumber::Berkas(f.join("sumber").join(&s.nama)));
    assert_eq!(fs::metadata(f.join("sumber").join(&s.nama)).unwrap().len(), s.ukuran);
    assert!(!fs::read_dir(b.akar.join("sementara")).unwrap().any(|_| true), "salinan sementara dibuang");
    // file bukan project: pesan, project yang terbuka tetap ada
    fs::write(m.d.join("x.prj"), "bukan zip").unwrap();
    b.buka_berkas(m.d.join("x.prj"));
    m.selesai(&mut b);
    assert!(matches!(b.dialog, Some(Dialog::Pesan(..))) && b.proyek.is_some());
}

#[test]
fn pulihkan_dan_semua_jendela_terlukis() {
    let m = Meja::baru("jendela");
    let (f, _) = m.proyek_html();
    let mut a = m.app("Budi");
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    a.dialog = None;
    let asal = a.proyek.as_ref().unwrap().site().to_string();
    ganti_site(&mut a, "salah");
    tunggu_simpan(&m, &mut a);
    a.lihat_cadangan();
    m.selesai(&mut a);
    let Some(Dialog::Cadangan(l, _)) = a.dialog.take() else { panic!() };
    a.pulihkan(l.into_iter().find(|c| j::bulat(&c.meta, "rev") == 2).unwrap());
    m.selesai(&mut a);
    assert_eq!(a.proyek.as_ref().unwrap().site(), asal);
    let s = a.proyek.as_ref().unwrap().sumber().unwrap();
    for d in [
        Dialog::Pesan("a".into(), "b".into()),
        Dialog::Nama("x".into(), None),
        Dialog::Cadangan(vec![], None),
        Dialog::Sambungkan { s: s.clone(), salin: true, pesan: "p".into(), beda: Some(f.clone()) },
        Dialog::SalinSumber(s.clone()),
        Dialog::PrjSumber(s, true),
        Dialog::Database(Box::default()),
        Dialog::Lepas,
        Dialog::Hapus("x".into()),
        Dialog::Lisensi,
        Dialog::Syarat,
        Dialog::Tentang,
    ] {
        a.dialog = Some(d);
        for (w, h) in [(1280.0, 800.0), (800.0, 500.0)] {
            lukis(&mut a, &m.ctx, w, h);
        }
        assert!(a.dialog.is_some());
        // Esc membatalkan jendela apa pun
        let mut raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))), ..Default::default() };
        raw.events.push(egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() });
        let _ = m.ctx.run_ui(raw, |ui| a.lukis(ui));
        assert!(a.dialog.is_none());
    }
}

/// Mengetik di isian sungguhan: spasi di tengah pengetikan tidak hilang.
#[test]
fn nama_site_bisa_diketik_dengan_spasi() {
    let m = Meja::baru("site");
    let (_, p) = m.proyek_html();
    let mut a = m.app("Budi");
    a.buka_berkas(p);
    m.selesai(&mut a);
    a.proyek.as_mut().unwrap().setel_site("");
    let layar = |a: &mut App, ev: Vec<egui::Event>| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))), events: ev, focused: true, ..Default::default() };
        let _ = m.ctx.run_ui(raw, |ui| a.lukis(ui));
    };
    // isian nama site ada di bawah judul panel Properti; cari dengan Tab sampai huruf masuk
    for _ in 0..60 {
        layar(&mut a, vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
        layar(&mut a, vec![egui::Event::Text("P".into())]);
        if a.proyek.as_ref().unwrap().site() == "P" {
            break;
        }
    }
    for h in ["i", "t", " ", "U", "t", "a", "r", "a"] {
        layar(&mut a, vec![egui::Event::Text(h.into())]);
    }
    assert_eq!(a.proyek.as_ref().unwrap().site(), "Pit Utara");
    assert!(a.kotor_sejak.is_some());
}

#[test]
fn gerbang_syarat_lalu_aktivasi() {
    use crate::gerbang::{Gerbang, Lisensi};
    use bm_core::lisensi::{Penyimpan, kunci_publik, setujui_syarat};
    let m = Meja::baru("gerbang");
    let lis = || {
        let p = Penyimpan::dengan(&m.d, "UJI".into(), kunci_publik(), Box::new(|| "2026-12-01".into()));
        Some(Lisensi { p, appdata: m.d.clone(), teks: String::new(), pesan: None })
    };
    let mut a = App::baru(&m.d, lis());
    assert_eq!(a.gerbang, Gerbang::Syarat);
    m.selesai(&mut a);
    setujui_syarat(&m.d, "2026-12-01T00:00:00.000Z").unwrap();
    let mut a = App::baru(&m.d, lis());
    assert_eq!(a.gerbang, Gerbang::Aktivasi, "tanpa lisensi tidak bisa masuk");
    // berkas dari baris perintah menunggu gerbang terbuka, dan jendela tetap bisa ditutup
    a.nanti = Some(m.d.clone());
    m.selesai(&mut a);
    assert!(a.nanti.is_some() && a.sibuk.is_none());
    a.minta_tutup();
    m.selesai(&mut a);
    assert!(a.boleh_tutup);
}

/// Folder jaringan menggantung: simpanan berikutnya macet sampai `lepas` dijalankan.
fn macetkan(a: &mut App) -> impl FnOnce() + use<> {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let f = a.folder.clone();
    a.kerja.antri(move || {
        let _g = f.as_ref().map(|f| kunci(f));
        let _ = rx.recv_timeout(Duration::from_secs(60));
        Box::new(|_| {})
    });
    move || drop(tx)
}
/// Lukis sampai syarat terpenuhi, paling lama 5 detik.
fn sampai(m: &Meja, a: &mut App, ok: impl Fn(&App) -> bool) {
    let t = Instant::now();
    while !ok(a) {
        assert!(t.elapsed() < Duration::from_secs(5), "tidak tercapai");
        lukis(a, &m.ctx, 1280.0, 800.0);
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn lewati_batas(a: &mut App) {
    a.tunda.as_mut().expect("sedang menunggu").mundurkan(Duration::from_secs(21));
}
fn site_lokal(m: &Meja, orang: &str) -> String {
    let p = bm_core::lokal::Lokal::buka(&bm_core::lokal::akar(&m.d.join(format!("appdata-{orang}")))).muat("VeinA_Simulasi").unwrap();
    p.site().to_string()
}
fn terbuka(m: &Meja, f: &Path) -> App {
    let mut a = m.app("Budi");
    a.buka_folder(f.to_path_buf());
    m.selesai(&mut a);
    a.dialog = None;
    a
}

#[test]
fn jaringan_menggantung_tidak_menahan_simpanan_lokal() {
    let m = Meja::baru("macet");
    let (f, _) = m.proyek_html();
    let mut a = terbuka(&m, &f);
    let lepas = macetkan(&mut a);
    ganti_site(&mut a, "satu");
    a.simpan(false, "otomatis");
    ganti_site(&mut a, "dua");
    assert!(a.belum_aman(), "status tidak boleh berbunyi tersimpan");
    a.minta_tutup();
    sampai(&m, &mut a, |a| !a.belum_lokal());
    assert!(!a.boleh_tutup && a.dialog.is_none());
    lewati_batas(&mut a);
    lukis(&mut a, &m.ctx, 1280.0, 800.0);
    let Some(Dialog::BelumAman(_, t)) = a.dialog.take() else { panic!("harus ditanya") };
    assert_eq!(site_lokal(&m, "Budi"), "dua");
    a.lanjut_tanpa_aman(t);
    sampai(&m, &mut a, |a| a.boleh_tutup);
    lepas();
}

#[test]
fn menutup_kedua_kali_menunggu_simpanannya_sendiri() {
    let m = Meja::baru("duakali");
    let (f, _) = m.proyek_html();
    let mut a = terbuka(&m, &f);
    let lepas = macetkan(&mut a);
    ganti_site(&mut a, "satu");
    a.minta_tutup();
    lewati_batas(&mut a);
    lukis(&mut a, &m.ctx, 1280.0, 800.0);
    assert!(matches!(a.dialog.take(), Some(Dialog::BelumAman(..))));
    ganti_site(&mut a, "dua");
    a.minta_tutup();
    lepas();
    sampai(&m, &mut a, |a| a.boleh_tutup);
    assert_eq!(utama(&f).body["work"]["site"], "dua");
}

#[test]
fn simpanan_lokal_gagal_ditanya_saat_menutup() {
    let m = Meja::baru("lokalgagal");
    let (_, p) = m.proyek_html();
    let mut a = m.app("Budi");
    a.buka_berkas(p);
    m.selesai(&mut a);
    a.dialog = None;
    let d = a.akar.join("proyek");
    fs::remove_dir_all(&d).unwrap();
    fs::write(&d, "bukan folder").unwrap();
    ganti_site(&mut a, "tidak ada di mana pun");
    a.minta_tutup();
    m.selesai(&mut a);
    assert!(!a.boleh_tutup && a.belum_lokal() && matches!(a.dialog.take(), Some(Dialog::BelumAman(..))));
    fs::remove_file(&d).unwrap();
    a.minta_tutup();
    m.selesai(&mut a);
    assert!(a.boleh_tutup);
    assert_eq!(site_lokal(&m, "Budi"), "tidak ada di mana pun");
}

#[test]
fn meninggalkan_project_yang_gagal_tersimpan_ditanya() {
    let m = Meja::baru("tinggal");
    let (f, p) = m.proyek_html();
    let mut a = terbuka(&m, &f);
    let lain = m.d.join("pindah");
    fs::rename(&f, &lain).unwrap();
    ganti_site(&mut a, "belum masuk folder");
    a.ke_layar_awal();
    m.selesai(&mut a);
    assert!(a.proyek.is_some() && matches!(a.dialog.take(), Some(Dialog::BelumAman(..))));
    a.buka_berkas(p);
    m.selesai(&mut a);
    assert_eq!(a.proyek.as_ref().unwrap().site(), "belum masuk folder");
    assert!(matches!(a.dialog.take(), Some(Dialog::BelumAman(..))));
}

#[test]
fn menutup_saat_menyalin_dan_versi_folder() {
    let m = Meja::baru("salin");
    let (f, _) = m.proyek_html();
    let mut a = terbuka(&m, &f);
    a.salin = Some("Menyimpan x.prj…".into());
    a.minta_tutup();
    m.selesai(&mut a);
    assert!(!a.boleh_tutup && matches!(a.dialog.take(), Some(Dialog::BelumAman(..))));
    a.salin = None;
    // orang lain menulis rev lebih baru → konflik → muat versi folder: tombol tertahan selama versi kita diamankan
    let mut b = bm_core::folder::Folder::baru(&f, bm_core::folder::Saya { nama: "Ani".into(), sesi: "x".into(), perangkat: "y".into() }, std::sync::Arc::new(bm_core::waktu::sekarang));
    let bm_core::folder::Isi::Ada(i) = b.intip().unwrap() else { panic!() };
    let d = b.muat_data(&i).unwrap();
    let mut q = b.pasang(i, d);
    q.setel_site("versi Ani");
    b.ambil_alih();
    b.simpan(&q, true, "x").unwrap();
    ganti_site(&mut a, "versi Budi");
    tunggu_simpan(&m, &mut a);
    assert!(a.tampak.konflik.is_some());
    a.muat_versi_folder();
    assert!(a.sibuk.is_some());
    m.selesai(&mut a);
    assert_eq!(a.proyek.as_ref().unwrap().site(), "versi Ani");
    assert!(a.folder.is_some() && !a.belum_folder());
}

#[test]
fn folder_macet_bisa_dibatalkan() {
    let m = Meja::baru("batal");
    let (f, p) = m.proyek_html();
    let mut a = m.app("Budi");
    let lepas = macetkan(&mut a);
    a.buka_folder(f);
    assert!(a.sibuk.is_some());
    a.sibuk.as_mut().unwrap().1 = Instant::now().checked_sub(Duration::from_secs(9)).unwrap();
    lukis(&mut a, &m.ctx, 1280.0, 800.0);
    a.batalkan_sibuk();
    a.buka_berkas(p);
    m.selesai(&mut a);
    assert!(a.proyek.is_some(), "aplikasi tetap bisa dipakai");
    lepas();
}

#[test]
fn folder_rusak_dibuka_dari_cadangan_lalu_disimpan() {
    let m = Meja::baru("rusak");
    let (f, _) = m.proyek_html();
    let u = f.join("gcex_project.json");
    let t = fs::read_to_string(&u).unwrap();
    fs::write(&u, &t[..t.len() / 2]).unwrap();
    let mut a = m.app("Budi");
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    let Some(Dialog::Rusak(b, ..)) = a.dialog.take() else { panic!("harus ditawarkan") };
    a.buka_dari_cadangan(b);
    m.selesai(&mut a);
    a.dialog = None;
    ganti_site(&mut a, "sesudah pulih");
    tunggu_simpan(&m, &mut a);
    assert_eq!((json_rev(&f), utama(&f).body["work"]["site"].as_str().unwrap()), (3, "sesudah pulih"));
    // data spasial hilang sama sekali: ditanya dulu
    a.minta_tutup();
    m.selesai(&mut a);
    fs::remove_file(f.join("gcex_data.json")).unwrap();
    fs::remove_dir_all(f.join("backup/data")).unwrap();
    let mut a = m.app("Budi");
    a.buka_folder(f);
    m.selesai(&mut a);
    assert!(matches!(a.dialog, Some(Dialog::TanpaData(_))));
}

#[test]
fn hanya_satu_jendela() {
    use crate::titipan::Titipan;
    let m = Meja::baru("satu");
    let (_, p) = m.proyek_html();
    let mut a = m.app("Budi");
    a.titipan = Titipan::pegang(&a.akar).ok().unwrap();
    let Err(kedua) = Titipan::pegang(&a.akar) else { panic!("jendela kedua harus ditolak") };
    kedua.titip(Some(&p));
    m.selesai(&mut a);
    assert!(a.proyek.is_some() && a.fokus);
}

// ---------- tahap 2: block model ----------
use crate::impor::Isi as IsiImpor;
use crate::tampil::Alat;
use bm_core::sayatan::Mode;

/// 6 × 4 × 3 blok 10 × 10 × 5 m; kadar naik ke timur, satu atribut teks.
fn csv(m: &Meja, nama: &str, geser: f64) -> PathBuf {
    let mut t = String::from("X,Y,Z,XINC,YINC,ZINC,AU,SG,DOMAIN\n");
    for i in 0..72 {
        let (x, y, z) = (i % 6, i / 6 % 4, i / 24);
        t += &format!("{},{},{},10,10,5,{},2.5,{}\n", 500_005.0 + geser + 10.0 * x as f64, 9_000_005.0 + 10.0 * y as f64, 102.5 + 5.0 * z as f64, 0.2 + 0.5 * x as f64, ["OX", "FR"][z / 2]);
    }
    let p = m.d.join(nama);
    fs::write(&p, t).unwrap();
    p
}
fn impor(m: &Meja, a: &mut App, p: PathBuf) {
    a.buka_berkas(p);
    m.selesai(a);
    assert!(a.impor.is_some(), "jendela pilihan import terbuka");
    a.jalankan_impor();
    m.selesai(a);
    assert!(a.impor.is_none(), "{}", a.impor.as_ref().map_or("", |i| &i.pesan));
}
fn ada_kabar(a: &App, t: &str) -> bool {
    a.kabar.iter().any(|k| k.teks.contains(t))
}

#[test]
fn proyek_baru_dari_csv_setelan_tersimpan_dan_terbuka_lagi() {
    let m = Meja::baru("bmcsv");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok uji.csv", 0.0));
    let p = a.proyek.as_ref().unwrap();
    assert_eq!((p.nama.as_str(), &p.work["bxName"], &p.work["hasBx"], a.pilih.as_str()), ("blok uji", &serde_json::json!("blok uji"), &serde_json::json!(true), "bm"));
    assert_eq!(a.v.model().unwrap().n, 72);
    let h = a.v.hasil.clone().unwrap();
    assert_eq!((h.pilihan.idx.len(), h.stat.total.n, h.kotak.len()), (72, 72, 72));
    assert_eq!(h.stat.total.vol, 72.0 * 500.0);

    // setelan warna, filter, sayatan, dan eksagerasi
    assert!(a.v.atur.kelas_batas("0.5; 1.5"));
    a.v.atur.setel_warna(1, "#123456".into());
    a.v.atur.f_attr = "AU".into();
    a.v.atur.f_nilai = "1".into();
    a.atur_berubah();
    a.v.zx = 2.0;
    a.mode_sayatan(Mode::Datar);
    a.v.say.setel_pos(&a.v.area.clone(), 102.5);
    a.v.say.tebal = 2.0;
    a.v.say.potong = true;
    a.sayatan_berubah(false);
    m.selesai(&mut a);
    let h = a.v.hasil.clone().unwrap();
    // AU ≥ 1 → 4 dari 6 kolom, hanya lantai terbawah
    assert_eq!(h.stat.total.n, 16);
    let (atur, say) = (a.v.atur.ke_json(), a.v.say.clone());
    tunggu_simpan(&m, &mut a);
    assert!(!a.belum_aman());
    let bx = a.proyek.as_ref().unwrap().work["bx"].clone();

    // dari simpanan komputer ini: blok, warna, dan sayatan identik
    let mut b = m.app("Budi");
    let e = b.daftar[0].clone();
    b.buka_lokal(&e);
    m.selesai(&mut b);
    assert_eq!(b.proyek.as_ref().unwrap().work["bx"], bx);
    assert_eq!((b.v.atur.ke_json(), &b.v.say, b.v.zx), (atur.clone(), &say, 2.0));
    assert_eq!(b.v.hasil.as_ref().unwrap().stat.total.n, 16);
    assert!(!b.belum_aman(), "membuka saja tidak menandai perubahan");

    // .prj membawa blok; dibuka di komputer lain
    let f = m.d.join("kirim.prj");
    b.simpan_prj(f.clone(), None);
    m.selesai(&mut b);
    let mut c = m.app("Citra");
    c.buka_berkas(f);
    m.selesai(&mut c);
    assert_eq!(c.v.hasil.as_ref().unwrap().stat.total.n, 16);
    assert_eq!(c.v.atur.ke_json(), atur);
}

#[test]
fn import_ulang_mempertahankan_data_lain_dan_hapus() {
    let m = Meja::baru("bmulang");
    let (_, p) = m.proyek_html();
    let mut a = m.app("Budi");
    a.buka_berkas(p);
    m.selesai(&mut a);
    a.dialog = None;
    let lama = a.proyek.clone().unwrap();
    impor(&m, &mut a, csv(&m, "baru.csv", 0.0));
    let q = a.proyek.as_ref().unwrap();
    assert_eq!(q.nama, lama.nama);
    assert_eq!(q.work["bxName"], "baru");
    for (k, v) in lama.work.as_object().unwrap().iter().filter(|x| !["bx", "bxui", "bxName", "src", "hasBx", "ui"].contains(&x.0.as_str())) {
        assert_eq!(&q.work[k], v, "{k} berubah");
    }
    a.hapus_blok();
    m.selesai(&mut a);
    let w = &a.proyek.as_ref().unwrap().work;
    assert!(a.v.blok.is_none() && w.get("bx").is_none() && w.get("src").is_none());
    assert!(a.v.memuat.is_none(), "blok yang dihapus tidak dimuat lagi");
}

#[test]
fn folder_kosong_menjadi_proyek_baru() {
    let m = Meja::baru("bmfolder");
    let f = m.d.join("Folder Tim");
    fs::create_dir_all(&f).unwrap();
    let mut a = m.app("Budi");
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    assert!(matches!(&a.dialog, Some(Dialog::ProyekBaru(d)) if *d == f));
    a.dialog = None;
    a.buka_impor(csv(&m, "b.csv", 0.0), Some(f.clone()));
    m.selesai(&mut a);
    assert_eq!(a.impor.as_ref().unwrap().proyek.as_deref(), Some("Folder Tim"));
    a.jalankan_impor();
    m.selesai(&mut a);
    assert_eq!(j::teks(&utama(&f).meta, "name"), "Folder Tim");
    assert!(matches!(a.dialog, Some(Dialog::SalinSumber(_))), "ditawari menyalin file sumber ke folder");
    let s = a.proyek.as_ref().unwrap().sumber().unwrap();
    a.dialog = None;
    let l = a.sumber.clone();
    a.salin_sumber(s, l);
    m.selesai(&mut a);
    tunggu_simpan(&m, &mut a);

    // rekan membuka folder itu: blok dibaca ulang dari file sumber
    a.dialog = None;
    a.ke_layar_awal();
    m.selesai(&mut a);
    let mut b = m.app("Citra");
    b.buka_folder(f);
    m.selesai(&mut b);
    assert_eq!(b.v.model().unwrap().n, 72, "{}", b.v.alasan);
    assert_eq!(b.v.hasil.as_ref().unwrap().stat.total.n, 72);
}

#[test]
fn impor_salah_isian_dan_galat_tidak_mengganti_model() {
    let m = Meja::baru("bmgalat");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    let lama = a.proyek.as_ref().unwrap().work["bx"].clone();
    a.buka_berkas(csv(&m, "b.csv", 0.0));
    m.selesai(&mut a);
    let i = a.impor.as_mut().unwrap();
    let IsiImpor::Csv { a: atur, .. } = &mut i.isi else { panic!() };
    atur.kol[2] = None;
    a.jalankan_impor();
    assert_eq!(a.impor.as_ref().unwrap().pesan, "Pilih kolom X, Y, dan Z.");
    let IsiImpor::Csv { a: atur, rot, .. } = &mut a.impor.as_mut().unwrap().isi else { panic!() };
    atur.kol[2] = Some(8); // kolom teks: semua koordinat Z tidak valid
    rot.on = true;
    rot.b = "dua".into();
    a.jalankan_impor();
    assert_eq!(a.impor.as_ref().unwrap().pesan, "Bearing: \"dua\" bukan angka.");
    let IsiImpor::Csv { rot, .. } = &mut a.impor.as_mut().unwrap().isi else { panic!() };
    rot.on = false;
    a.jalankan_impor();
    m.selesai(&mut a);
    let i = a.impor.as_ref().unwrap();
    assert!(!i.jalan && i.pesan.contains("tidak valid"), "{}", i.pesan);
    assert_eq!(a.proyek.as_ref().unwrap().work["bx"], lama);
    // batal di tengah jalan
    let IsiImpor::Csv { a: atur, .. } = &mut a.impor.as_mut().unwrap().isi else { panic!() };
    atur.kol[2] = Some(2);
    a.jalankan_impor();
    a.batal_baca();
    m.selesai(&mut a);
    assert_eq!(a.proyek.as_ref().unwrap().work["bxName"], "a");
    assert!(a.impor.as_ref().unwrap().pesan.starts_with("Dibatalkan."));
    // tanpa atribut tidak ada yang bisa diwarnai
    let IsiImpor::Csv { a: atur, .. } = &mut a.impor.as_mut().unwrap().isi else { panic!() };
    atur.atribut.clear();
    a.jalankan_impor();
    assert_eq!(a.impor.as_ref().unwrap().pesan, "Pilih minimal satu atribut.");
}

#[test]
fn berkas_bukan_block_model_ditolak() {
    let m = Meja::baru("bmbukan");
    let p = m.d.join("rusak.mdl");
    fs::write(&p, "bukan block model").unwrap();
    let mut a = m.app("Budi");
    a.buka_berkas(p);
    m.selesai(&mut a);
    assert!(a.impor.is_none() && matches!(&a.dialog, Some(Dialog::Pesan(j, _)) if j.contains("tidak terbaca")));
}

/// Klik dan tarik di layar 3D / 2D seperti pengguna.
#[test]
fn ukur_dan_garis_sayatan_di_layar() {
    let m = Meja::baru("bmalat");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    a.v.kam.az = 180.0;
    a.v.kam.miring = 90.0;
    m.selesai(&mut a);
    let l = a.v.layar;
    a.v.alat = Alat::Ukur(bm_core::ukur::Ukur { d3: true, p: vec![] });
    a.klik(l.center());
    a.klik(l.left_top() + egui::vec2(3.0, 3.0));
    let Alat::Ukur(u) = &a.v.alat else { panic!() };
    assert_eq!(u.p.len(), 1, "klik di luar blok bukan titik");
    // dari atas, permukaan teratas = puncak blok z 115; sudut blok ada di tengah model
    assert!((u.p[0][2] - 115.0).abs() < 1e-6, "{:?}", u.p);
    assert!(!a.v.pesan_alat.is_empty());

    // garis timur-barat dari atas → penampang tegak strike 90°
    a.garis_selesai(l.center() - egui::vec2(120.0, 0.0), l.center() + egui::vec2(120.0, 0.0));
    m.selesai(&mut a);
    assert!(a.v.dua_d && a.v.say.mode == Mode::Garis && a.v.say.potong);
    let g = a.v.say.geom(&a.v.area);
    assert!((g.az - 90.0).abs() < 0.2 && g.dip == 90.0, "{} {}", g.az, g.dip);
    assert!(a.v.hasil.as_ref().unwrap().stat.total.n > 0);

    // ukur di 2D memakai sumbu penampang
    a.v.alat = Alat::Ukur(bm_core::ukur::Ukur { d3: false, p: vec![] });
    a.klik(a.v.layar.center());
    a.klik(a.v.layar.center() + egui::vec2(0.0, -40.0));
    let Alat::Ukur(u) = &a.v.alat else { panic!() };
    assert!((u.ruas()[0].d - 40.0 * a.v.p2.mpp).abs() < 1e-6);
    for id in ["bm", "set", "proj"] {
        a.pilih = id.into();
        a.v.slicer = true;
        lukis(&mut a, &m.ctx, 1480.0, 900.0);
        lukis(&mut a, &m.ctx, 800.0, 500.0);
    }
}

#[test]
fn blok_terlalu_jauh_dari_data_diberi_tahu() {
    let m = Meja::baru("bmjauh");
    let (_, p) = m.proyek_html();
    let mut a = m.app("Budi");
    a.buka_berkas(p);
    m.selesai(&mut a);
    a.dialog = None;
    impor(&m, &mut a, csv(&m, "jauh.csv", 200_000.0));
    let awas = a.v.model().unwrap().awas.clone();
    assert!(awas.is_some_and(|w| w.contains("tidak overlap")) || matches!(&a.dialog, Some(Dialog::Pesan(j, _)) if j.contains("Acuan")));
    assert!(ada_kabar(&a, "terpasang"));
}

#[test]
fn palet_terbaca_di_kedua_tema() {
    let ctx = egui::Context::default();
    for g in [true, false] {
        for i in 0..crate::tema::PALET.len() {
            crate::tema::uji_kontras(&ctx, g, i);
        }
    }
}

#[test]
fn png_bisa_dibaca_lagi() {
    let m = Meja::baru("png");
    let p = m.d.join("g.png");
    let g = egui::ColorImage::filled([3, 2], egui::Color32::from_rgb(10, 20, 30));
    crate::pandang::tulis_png(&p, &g).unwrap();
    let mut r = png::Decoder::new(std::io::BufReader::new(fs::File::open(&p).unwrap())).read_info().unwrap();
    let mut b = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut b).unwrap();
    assert_eq!((i.width, i.height, &b[..4]), (3, 2, &[10, 20, 30, 255][..]));
}

// ---------- temuan pemeriksa tahap 2 ----------
/// 100 × 100 × 20 blok 10 m tanpa kolom ukuran: cuplikan HTML melihat jarak X 40 m, jadi volumenya 4 kali.
#[test]
fn ukuran_blok_yang_meragukan_harus_dipilih() {
    use std::fmt::Write;
    let m = Meja::baru("bmukuran");
    let mut a = m.app("Budi");
    let mut t = String::from("X,Y,Z,AU\n");
    for i in 0..200_000 {
        writeln!(t, "{},{},{},1", 5 + 10 * (i % 100), 5 + 10 * (i / 100 % 100), 5 + 10 * (i / 10_000)).unwrap();
    }
    let p = m.d.join("kisi.csv");
    fs::write(&p, t).unwrap();
    a.buka_berkas(p);
    m.selesai(&mut a);
    a.jalankan_impor();
    assert!(a.impor.as_ref().unwrap().pesan.starts_with("Pilih ukuran blok"));
    let IsiImpor::Csv { a: atur, uk, .. } = &mut a.impor.as_mut().unwrap().isi else { panic!() };
    assert_eq!(uk[&0], (40.0, 10.0));
    atur.ukuran = [Some(10.0); 3];
    a.jalankan_impor();
    m.selesai(&mut a);
    assert_eq!(a.v.hasil.as_ref().unwrap().stat.total.vol, 200_000.0 * 1000.0);
    // pilihan itu tercatat untuk pembacaan ulang dari file sumber
    let cfg = &a.proyek.as_ref().unwrap().work["src"]["cfg"];
    assert_eq!(bm_core::bmcsv::Atur::dari_json(cfg).ukuran, [Some(10.0); 3]);
}

#[test]
fn berkas_kedua_menunggu_import_pertama() {
    let m = Meja::baru("bmdua");
    let mut a = m.app("Budi");
    let (p, q) = (csv(&m, "satu.csv", 0.0), csv(&m, "dua.csv", 0.0));
    a.buka_berkas(p.clone());
    m.selesai(&mut a);
    a.jalankan_impor();
    a.nanti = Some(q);
    lukis(&mut a, &m.ctx, 1280.0, 800.0);
    m.selesai(&mut a);
    assert_eq!(a.proyek.as_ref().unwrap().work["src"]["name"], "satu.csv");
    assert_eq!(a.sumber, LetakSumber::Berkas(p));
    assert!(a.impor.as_ref().is_some_and(|i| i.berkas.ends_with("dua.csv") && !i.jalan), "file kedua dibuka sesudahnya");
}

#[test]
fn model_lebih_luas_bisa_disayat_seluruhnya() {
    let m = Meja::baru("bmluas");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    let t = fs::read_to_string(m.d.join("a.csv")).unwrap() + "500005,9000005,452.5,10,10,5,3,2.5,OX\n";
    fs::write(m.d.join("b.csv"), t).unwrap();
    let anch = a.proyek.as_ref().unwrap().data["anch"].clone();
    impor(&m, &mut a, m.d.join("b.csv"));
    assert_eq!(a.proyek.as_ref().unwrap().data["anch"], anch, "acuan koordinat tetap");
    a.mode_sayatan(Mode::Datar);
    a.v.say.setel_pos(&a.v.area.clone(), 452.5);
    a.v.say.tebal = 2.0;
    a.buka_2d(true);
    a.sayatan_berubah(false);
    m.selesai(&mut a);
    assert_eq!((a.v.say.pos, a.v.hasil.as_ref().unwrap().stat.total.n), (452.5, 1));
}

#[test]
fn import_batal_saat_model_masih_dimuat() {
    let m = Meja::baru("bmmuat");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    tunggu_simpan(&m, &mut a);
    let mut b = m.app("Budi");
    b.buka_lokal(&b.daftar[0].clone());
    m.selesai(&mut b);
    b.buka_berkas(m.d.join("a.csv"));
    m.selesai(&mut b);
    // model project seolah masih dimuat ketika import dimulai
    b.v.blok = None;
    b.v.hasil = None;
    b.jalankan_impor();
    b.batal_baca();
    m.selesai(&mut b);
    b.impor = None;
    m.selesai(&mut b);
    assert_eq!(b.v.model().map(|m| m.n), Some(72));
}

#[test]
fn pulihkan_cadangan_mengembalikan_block_model() {
    let m = Meja::baru("bmpulih");
    let f = m.d.join("tim");
    fs::create_dir_all(&f).unwrap();
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    a.buka_folder(f.clone());
    m.selesai(&mut a);
    a.dialog = None;
    let s = a.proyek.as_ref().unwrap().sumber().unwrap();
    let l = a.sumber.clone();
    a.salin_sumber(s, l);
    m.selesai(&mut a);
    a.simpan(true, "simpan manual");
    m.selesai(&mut a);
    a.hapus_blok();
    a.simpan(true, "simpan manual");
    m.selesai(&mut a);
    a.lihat_cadangan();
    m.selesai(&mut a);
    let Some(Dialog::Cadangan(l, _)) = a.dialog.take() else { panic!() };
    let c = l.into_iter().find(|c| j::bulat(&c.meta, "rev") == a.tampak.base - 1).unwrap();
    a.pulihkan(c);
    m.selesai(&mut a);
    assert_eq!(a.v.model().map(|m| m.n), Some(72), "{} {:?}", a.v.alasan, a.sumber);
}

#[test]
fn galat_latar_tidak_mengunci_jendela_import() {
    let m = Meja::baru("bmmacet");
    let mut a = m.app("Budi");
    a.buka_berkas(csv(&m, "a.csv", 0.0));
    m.selesai(&mut a);
    a.impor.as_mut().unwrap().jalan = true;
    a.v.memuat = Some("Membaca…".into());
    a.galat_kerja();
    assert!(a.v.memuat.is_none() && !a.impor.as_ref().unwrap().jalan);
}

#[test]
fn ganti_proyek_melepas_block_model_dan_ukuran_2d_dibuang() {
    let m = Meja::baru("bmganti");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    a.buka_2d(true);
    a.v.alat = Alat::Ukur(bm_core::ukur::Ukur { d3: false, p: vec![[1.0, 2.0, 0.0]] });
    a.mode_sayatan(Mode::Datar);
    assert!(matches!(&a.v.alat, Alat::Ukur(u) if u.p.is_empty()));
    a.ke_layar_awal();
    m.selesai(&mut a);
    assert!(a.v.blok.is_none() && a.v.hasil.is_none() && a.v.alat == Alat::Tidak);
}

#[test]
fn angka_dengan_koma() {
    use crate::ui_blok::baca_angka;
    assert_eq!([baca_angka("2,65"), baca_angka("2.65 m"), baca_angka("-3"), baca_angka("abc")], [Some(2.65), Some(2.65), Some(-3.0), None]);
}

/// Satu lapis blok setinggi 25 m di plan dengan tebal 1 m: sisi atas blok harus di dalam jangkauan gambar.
#[test]
fn blok_tebal_tidak_terpotong_di_2d() {
    let m = Meja::baru("bmtebal");
    let mut a = m.app("Budi");
    let p = m.d.join("t.csv");
    fs::write(&p, "X,Y,Z,XINC,YINC,ZINC,AU\n5,5,50,10,10,25,1\n15,5,50,10,10,25,1\n").unwrap();
    impor(&m, &mut a, p);
    a.mode_sayatan(Mode::Datar);
    a.v.say.tebal = 1.0;
    a.buka_2d(true);
    a.sayatan_berubah(false);
    m.selesai(&mut a);
    let mvp = a.mvp_2d(a.v.layar).0;
    for z in [37.5, 62.5] {
        let q = mvp * glam::DVec4::new(5.0, 5.0, z, 1.0);
        assert!((0.0..=1.0).contains(&q.z), "z {z}: {}", q.z);
    }
}

// ---------- data spasial & data referensi ----------
use crate::lapis::{Id, Wujud};
use crate::ui_spasial::Peran;

/// Bidang miring 6 × 5 titik di sekitar blok uji, sebagai string STR (urutan Y, X, Z).
fn str_bidang(m: &Meja, nama: &str, x0: f64, z0: f64) -> PathBuf {
    let mut t = String::from("fiktif,1-Jan-26,,\n0, 0.000, 0.000, 0.000,\n");
    for j in 0..5 {
        for i in 0..6 {
            t += &format!("{}, {:.3}, {:.3}, {:.3},\n", j + 1, 9_000_000.0 + 10.0 * j as f64 + (i % 2) as f64, x0 + 12.0 * i as f64, z0 + i as f64 * (1.0 + 0.2 * j as f64));
        }
        t += "0, 0.000, 0.000, 0.000,\n";
    }
    t += "0, 0.000, 0.000, 0.000,END\n";
    let p = m.d.join(nama);
    fs::write(&p, t).unwrap();
    p
}
fn berkas(m: &Meja, nama: &str, isi: &[u8]) -> PathBuf {
    let p = m.d.join(nama);
    fs::write(&p, isi).unwrap();
    p
}
fn isi_pesan(a: &mut App) -> (String, String) {
    match a.dialog.take() {
        Some(Dialog::Pesan(j, t)) => (j, t),
        _ => panic!("jendela pesan tidak terbuka"),
    }
}
fn n_segitiga(a: &App, id: Id) -> usize {
    a.muka_tampil().iter().find(|m| m.id == id).map_or(0, |m| m.isi.segitiga.len() / 3)
}
const OBJ: &[u8] = b"v 500010 9000010 100\nv 500050 9000010 100\nv 500030 9000030 100\nv 500030 9000020 118\nf 1 2 4\nf 2 3 4\nf 3 1 4\nf 1 3 2\n";

#[test]
fn topo_pit_diimpor_tampil_disimpan_dan_terbuka_lagi() {
    let m = Meja::baru("spasial");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "topo.str", 500_000.0, 112.0)]);
    m.selesai(&mut a);
    let (j, t) = isi_pesan(&mut a);
    assert_eq!(j, "Topografi ditambah");
    assert!(t.starts_with("topo.str: ") && t.contains(" titik"), "{t}");
    assert_eq!((a.pilih.as_str(), a.sp.atur.topo), ("sp.topo", true));
    a.impor_garis(Peran::Pit, false, vec![str_bidang(&m, "pit.str", 500_000.0, 101.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    let penuh = n_segitiga(&a, Id::Topo);
    assert!(penuh >= 30 && n_segitiga(&a, Id::Pit) >= 30);

    // wujud garis: permukaannya hilang, garisnya muncul
    a.sp.atur.topo_wujud = Wujud::Garis;
    a.tampilan_berubah();
    m.selesai(&mut a);
    assert_eq!(n_segitiga(&a, Id::Topo), 0);
    assert!(a.sp.potongan.ruas.len() >= 20);
    // buka atap: topografi di atas blok yang tampil disembunyikan
    a.sp.atur.topo_wujud = Wujud::Dua;
    a.sp.atur.buka = true;
    a.tampilan_berubah();
    m.selesai(&mut a);
    let sisa = n_segitiga(&a, Id::Topo);
    assert!(sisa < penuh, "{sisa} < {penuh}");

    // file jauh dari area ditolak, data lama utuh
    let n = a.proyek.as_ref().unwrap().data["topoData"].as_array().unwrap().len();
    a.impor_garis(Peran::Topo, true, vec![str_bidang(&m, "jauh.str", 700_000.0, 112.0), berkas(&m, "foto.tif", b"x")]);
    m.selesai(&mut a);
    let (j, t) = isi_pesan(&mut a);
    assert_eq!(j, "Topografi tidak berubah");
    assert!(t.contains("jauh.str: tidak overlap") && t.contains("foto.tif: file raster masuk ke Orthofoto"), "{t}");
    let ada = |a: &App| a.proyek.as_ref().unwrap().data["topoData"].as_array().unwrap().len();
    assert_eq!(ada(&a), n);
    // ditambah: dua kali lipat (dipisah null); diganti: kembali
    for (ganti, harap) in [(false, 2 * n + usize::from(!a.proyek.as_ref().unwrap().data["topoData"][n - 1].is_null())), (true, n)] {
        a.impor_garis(Peran::Topo, ganti, vec![str_bidang(&m, "topo.str", 500_000.0, 112.0)]);
        m.selesai(&mut a);
        a.dialog = None;
        assert_eq!(ada(&a), harap);
    }

    // penampang tegak: garis profil topografi dan pit
    a.mode_sayatan(Mode::Slicer);
    (a.v.say.dip, a.v.say.dip_az) = (90.0, 90.0);
    a.v.say.setel_pos(&a.v.area.clone(), 1.0);
    m.selesai(&mut a);
    a.v.say.profil = false;
    a.sayatan_berubah(false);
    m.selesai(&mut a);
    let tanpa = a.sp.potongan.ruas.len();
    a.v.say.profil = true;
    a.sayatan_berubah(false);
    m.selesai(&mut a);
    assert!(a.sp.potongan.ruas.len() > tanpa, "profil tampil");

    tunggu_simpan(&m, &mut a);
    let (atur, data) = (a.sp.atur.clone(), a.proyek.as_ref().unwrap().data.clone());
    let mut b = m.app("Budi");
    let e = b.daftar[0].clone();
    b.buka_lokal(&e);
    m.selesai(&mut b);
    assert_eq!((&b.sp.atur, &b.proyek.as_ref().unwrap().data), (&atur, &data));
    assert_eq!(n_segitiga(&b, Id::Topo), sisa);
    assert!(!b.belum_aman(), "membuka saja tidak menandai perubahan");
}

#[test]
fn topo_di_proyek_kosong_menjadi_acuan_koordinat() {
    let m = Meja::baru("acuan");
    let mut a = m.app("Budi");
    a.mulai(bm_core::proyek::Proyek::baru("Kosong".into(), bm_core::waktu::iso(bm_core::waktu::sekarang()), serde_json::json!({}), serde_json::json!({})), None);
    m.selesai(&mut a);
    // ortofoto belum bisa: areanya belum diketahui
    a.impor_orto(vec![berkas(&m, "o.png", b"x")]);
    assert_eq!(isi_pesan(&mut a).0, "Orthofoto belum bisa diimport");
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "topo.str", 500_000.0, 112.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    assert!(a.proyek.as_ref().unwrap().data["anch"].is_array());
    assert!((a.v.area.g[1] + a.v.area.off[0] - 500_060.0).abs() < 100.0, "{:?}", a.v.area);
    assert!(n_segitiga(&a, Id::Topo) > 0);
}

#[test]
fn ortofoto_diimpor_dan_dihapus() {
    let m = Meja::baru("orto");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    let mut png = vec![];
    {
        let mut e = png::Encoder::new(&mut png, 40, 30);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&(0..40 * 30 * 3).map(|i| (i * 7 % 251) as u8).collect::<Vec<_>>()).unwrap();
    }
    a.impor_orto(vec![berkas(&m, "o.png", &png), berkas(&m, "o.pgw", b"2\n0\n0\n-2\n499991\n9000049\n")]);
    m.selesai(&mut a);
    assert_eq!(isi_pesan(&mut a).0, "Orthofoto diganti");
    let tek = |a: &App| a.muka_tampil().iter().find(|m| matches!(m.id, Id::Orto | Id::Orto2d)).map_or(0, |m| m.isi.tekstur.as_ref().unwrap().1.len());
    assert_eq!(tek(&a), 6, "tanpa topografi: bidang datar");
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "topo.str", 500_000.0, 112.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    assert!(tek(&a) > 60, "dibentangkan di topografi");
    a.mode_sayatan(Mode::Datar);
    a.buka_2d(true);
    m.selesai(&mut a);
    assert_eq!(tek(&a), 6, "latar plan 2D");
    // kembali dari simpanan
    tunggu_simpan(&m, &mut a);
    let mut b = m.app("Budi");
    let e = b.daftar[0].clone();
    b.buka_lokal(&e);
    m.selesai(&mut b);
    assert!(b.sp.orto.is_some() && b.sp.atur.orto);
    // berkas rusak: ortofoto lama tetap
    b.impor_orto(vec![berkas(&m, "rusak.tif", b"bukan tiff")]);
    m.selesai(&mut b);
    assert_eq!(isi_pesan(&mut b).0, "Orthofoto tidak berubah");
    assert!(b.sp.orto.is_some());
}

#[test]
fn rujukan_diimpor_dipindah_dihapus() {
    let m = Meja::baru("rujukan");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    a.impor_model(false, vec![berkas(&m, "vein.obj", OBJ)]);
    m.selesai(&mut a);
    let (_, t) = isi_pesan(&mut a);
    assert_eq!((t.as_str(), a.pilih.as_str()), ("vein: 4 titik, 4 segitiga", "wf.0.vein"));
    assert_eq!(n_segitiga(&a, Id::Model(0)), 4);
    a.impor_titik(vec![berkas(&m, "ukur.csv", b"ID,X,Y,Z,KODE\nA1,500010,9000010,101,toe\nA2,500020,9000015,104,crest\n")]);
    m.selesai(&mut a);
    a.dialog = None;
    a.impor_tali(vec![str_bidang(&m, "batas.str", 500_000.0, 103.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    assert_eq!((a.sp.potongan.titik.len(), a.sp.potongan.label.len(), a.sp.potongan.ruas.len()), (2, 2, 25));
    assert_ne!(a.sp.potongan.titik[0].warna, a.sp.potongan.titik[1].warna, "warna menurut KODE");

    // dipindah ke Data Referensi, ikut terlihat di pohon
    a.sp.ruj.muka[0].permukaan = true;
    a.rujukan_berubah();
    a.pilih = "ref".into();
    m.selesai(&mut a);
    let ada = |a: &App, id: &str| a.simpul().iter().any(|s| s.cari(id).is_some());
    assert!(ada(&a, "ref.models.0.vein") && !ada(&a, "wf.0.vein"));

    // penampang memotong: hanya irisan; solid tembus bila diminta
    a.mode_sayatan(Mode::Datar);
    a.v.say.setel_pos(&a.v.area.clone(), 105.0);
    a.v.say.tebal = 2.0;
    a.v.say.potong = true;
    a.sp.atur.solid = false;
    a.sayatan_berubah(false);
    m.selesai(&mut a);
    assert_eq!(n_segitiga(&a, Id::Model(0)), 0);
    assert!(a.sp.potongan.titik.len() == 1 && !a.sp.potongan.ruas.is_empty(), "{}", a.sp.potongan.titik.len());
    a.sp.atur.solid = true;
    a.tampilan_berubah();
    m.selesai(&mut a);
    assert!(a.muka_tampil().iter().any(|x| x.id == Id::Model(0) && x.op <= 0.25));

    tunggu_simpan(&m, &mut a);
    let mut b = m.app("Budi");
    let e = b.daftar[0].clone();
    b.buka_lokal(&e);
    m.selesai(&mut b);
    assert_eq!(b.sp.ruj.ke_json(), a.sp.ruj.ke_json());
    assert!(b.sp.ruj.muka[0].permukaan && !b.belum_aman());

    // berkas yang salah tidak menambah apa pun
    b.impor_tali(vec![berkas(&m, "x.txt", b"halo")]);
    m.selesai(&mut b);
    assert_eq!(isi_pesan(&mut b), ("String tidak terbaca".into(), "x.txt: hanya .str atau .dxf".into()));
    assert_eq!(b.sp.ruj.tali.len(), 1);
}

/// Pembuat proyek contoh untuk tangkapan layar: `CONTOH_DIR=<folder> cargo test contoh_layar -- --ignored`.
#[test]
#[ignore]
fn contoh_layar() {
    let d = PathBuf::from(std::env::var_os("CONTOH_DIR").expect("CONTOH_DIR"));
    let m = Meja::baru("contoh");
    let mut a = m.app("Budi");
    let f = |n: &str| vec![d.join(n)];
    impor(&m, &mut a, d.join("blok.csv"));
    let simpan = |a: &mut App, n: &str| {
        a.tampilan_berubah();
        a.catat_tampilan();
        a.simpan_prj(d.join(n), None);
        m.selesai(a);
        a.dialog = None;
    };
    a.impor_garis(Peran::Topo, false, f("topo.str"));
    m.selesai(&mut a);
    a.impor_garis(Peran::Pit, false, f("pit.str"));
    m.selesai(&mut a);
    a.impor_model(false, f("vein.obj"));
    m.selesai(&mut a);
    a.impor_titik(f("titik.csv"));
    m.selesai(&mut a);
    simpan(&mut a, "a.prj");
    a.impor_orto(vec![d.join("foto.png"), d.join("foto.pgw")]);
    m.selesai(&mut a);
    a.sp.atur.buka = true;
    a.sp.atur.pit_wujud = Wujud::Dua;
    simpan(&mut a, "b.prj");
    a.mode_sayatan(Mode::Datar);
    a.v.say.setel_pos(&a.v.area.clone(), 107.0);
    a.buka_2d(true);
    simpan(&mut a, "c.prj");
    a.v.say.mode = Mode::Slicer;
    (a.v.say.dip, a.v.say.dip_az) = (90.0, 0.0);
    a.v.say.pusat = [Some(500050.0), Some(9000030.0), Some(110.0)];
    a.v.say.setel_pos(&a.v.area.clone(), 0.0);
    simpan(&mut a, "d.prj");
}

// ---------- temuan pemeriksa tahap 3 ----------
/// Jawab "Hapus" pada dialog yang terbuka.
fn setuju(a: &mut App) {
    let Some(Dialog::Tanya(_, _, _, f)) = a.dialog.take() else { panic!("tidak ada pertanyaan") };
    f(a);
}
fn hapus_topo(a: &mut App) {
    a.tanya_hapus_spasial("topoData", "topografi");
    setuju(a);
}
fn n_topo(a: &App) -> usize {
    a.proyek.as_ref().unwrap().data["topoData"].as_array().map_or(0, Vec::len)
}
fn kosong(m: &Meja, a: &mut App) {
    a.mulai(bm_core::proyek::Proyek::baru("Kosong".into(), bm_core::waktu::iso(bm_core::waktu::sekarang()), serde_json::json!({}), serde_json::json!({})), None);
    m.selesai(a);
}
#[test]
fn topografi_salah_koordinat_tidak_mengunci_proyek() {
    let m = Meja::baru("kunci-acuan");
    let mut a = m.app("Budi");
    let topo = |a: &mut App, ganti: bool, n: &str, e: f64| {
        a.impor_garis(Peran::Topo, ganti, vec![str_bidang(&m, n, e, 112.0)]);
        m.selesai(a);
        isi_pesan(a).0
    };
    kosong(&m, &mut a);
    topo(&mut a, false, "salah.str", 700_000.0);
    // langsung diganti dengan yang benar
    assert_eq!(topo(&mut a, true, "benar.str", 500_000.0), "Topografi diganti");
    assert!((a.v.area.off[0] - 500_000.0).abs() < 1500.0, "{:?}", a.v.area);
    // dihapus dulu
    topo(&mut a, true, "salah.str", 700_000.0);
    hapus_topo(&mut a);
    assert_eq!(topo(&mut a, false, "benar.str", 500_000.0), "Topografi ditambah");
    // salah 50 km, dihapus, block model benar masuk, topografi yang menempel di block model diterima
    topo(&mut a, true, "salah.str", 550_000.0);
    hapus_topo(&mut a);
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    assert_eq!(topo(&mut a, false, "benar.str", 500_000.0), "Topografi ditambah");
}
#[test]
fn string_digitasi_menahan_acuan() {
    // koordinat string relatif terhadap acuan: acuannya tidak boleh bergeser
    let m = Meja::baru("acuan-string");
    let mut a = m.app("Budi");
    kosong(&m, &mut a);
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "a.str", 550_000.0, 112.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    std::sync::Arc::make_mut(&mut a.proyek.as_mut().unwrap().work)["dg"] = serde_json::json!([{"no": 1, "d": "ORE", "pts": [[0.0, 0.0, 1.0]], "closed": false}]);
    let off = a.v.area.off;
    hapus_topo(&mut a);
    m.selesai(&mut a);
    assert_eq!(a.v.area.off, off);
}
#[test]
fn titik_tanpa_z_memakai_topografi_terkini() {
    let m = Meja::baru("z-topo");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "rendah.str", 500_000.0, 112.0)]);
    m.selesai(&mut a);
    a.impor_garis(Peran::Topo, true, vec![str_bidang(&m, "tinggi.str", 500_000.0, 162.0)]);
    a.kerja.tunggu()(&mut a);
    a.dialog = None;
    // permukaan topografi yang baru belum disusun
    a.impor_titik(vec![berkas(&m, "ukur.csv", b"ID,X,Y\nA1,500010,9000010\nA2,500020,9000015\n")]);
    m.selesai(&mut a);
    let z = &a.sp.ruj.titik[0].t.z;
    assert!(z.iter().all(|z| *z > 155.0), "{z:?}");
}
#[test]
fn yang_dihapus_selama_import_tidak_kembali() {
    let m = Meja::baru("hapus-selama-import");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    a.impor_garis(Peran::Pit, false, vec![str_bidang(&m, "pit.str", 500_000.0, 101.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "topo.str", 500_000.0, 112.0)]);
    a.tanya_hapus_spasial("pitData", "desain pit");
    setuju(&mut a);
    m.selesai(&mut a);
    a.dialog = None;
    assert!(n_topo(&a) > 0);
    assert!(!crate::lapis::Spasial::ada_pit(&a.proyek.as_ref().unwrap().data), "desain pit yang dihapus kembali");
}
#[test]
fn import_berjalan_walau_ada_salinan_dan_import_lain() {
    let m = Meja::baru("import-serentak");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    a.salin = Some("Menyimpan x.prj…".into());
    a.impor_tali(vec![str_bidang(&m, "batas.str", 500_000.0, 103.0)]);
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "topo.str", 500_000.0, 112.0)]);
    a.impor_garis(Peran::Pit, false, vec![str_bidang(&m, "pit.str", 500_000.0, 101.0)]);
    m.selesai(&mut a);
    let d = a.proyek.as_ref().unwrap().data.clone();
    assert!(a.sp.ruj.tali.len() == 1 && n_topo(&a) > 0 && crate::lapis::Spasial::ada_pit(&d));
    assert!(a.salin.is_some(), "import tidak membuka kunci salinan");
}
#[test]
fn setelan_overlay_tidak_terbawa_ke_proyek_lain() {
    let m = Meja::baru("overlay-bersih");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    (a.sp.atur.batas, a.sp.atur.topo_op, a.sp.atur.buka) = (false, 0.1, true);
    // wujud topografi yang dimatikan tetap diingat
    a.sp.atur.topo_wujud = Wujud::Garis;
    a.tampilan_berubah();
    m.selesai(&mut a);
    a.catat_tampilan();
    a.baca_tampilan();
    assert_eq!((a.sp.atur.topo, a.sp.atur.topo_wujud), (false, Wujud::Garis));
    a.ke_layar_awal();
    tunggu_simpan(&m, &mut a);
    assert!(a.proyek.is_none());
    impor(&m, &mut a, csv(&m, "lain.csv", 0.0));
    let u = &a.sp.atur;
    assert_eq!((u.batas, u.topo_op, u.buka), (true, 0.5, false));
}
#[test]
fn satu_file_rusak_tidak_membatalkan_yang_lain() {
    let m = Meja::baru("satu-rusak");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    a.impor_tali(vec![berkas(&m, "x.str", b"halo"), str_bidang(&m, "batas.str", 500_000.0, 103.0)]);
    m.selesai(&mut a);
    let (_, t) = isi_pesan(&mut a);
    assert!(a.sp.ruj.tali.len() == 1 && t.contains("x.str: ") && t.contains("batas.str: "), "{t}");
    a.impor_titik(vec![berkas(&m, "ukur.csv", b"ID,X,Y,Z\nA1,500010,9000010,101\n"), berkas(&m, "y.csv", b"halo\n")]);
    m.selesai(&mut a);
    let (_, t) = isi_pesan(&mut a);
    assert!(a.sp.ruj.titik.len() == 1 && t.contains("y.csv: ") && t.contains("ukur: 1 titik"), "{t}");
}
