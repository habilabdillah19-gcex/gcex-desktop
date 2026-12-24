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
        a.pilih = id;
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
