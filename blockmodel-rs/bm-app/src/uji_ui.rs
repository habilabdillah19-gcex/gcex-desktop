//! Uji UI tanpa layar: jendela dilukis lewat `egui::Context::run_ui`, tidak boleh panik.
use crate::{App, judul, pohon};
use eframe::egui;

fn lukis(a: &mut App, ctx: &egui::Context, w: f32, h: f32) {
    let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h))), ..Default::default() };
    ctx.run_ui(raw, |ui| a.lukis(ui)).textures_delta.clear();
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
        m.ctx.run_ui(raw, |ui| a.lukis(ui)).textures_delta.clear();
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
        m.ctx.run_ui(raw, |ui| a.lukis(ui)).textures_delta.clear();
    };
    // isian nama site ada di bawah judul panel Properti; cari dengan Tab sampai huruf masuk
    for _ in 0..200 {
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
fn data_tidak_wajar_diperingatkan_saat_import() {
    let m = Meja::baru("bmwajar");
    let t = fs::read_to_string(csv(&m, "a.csv", 0.0)).unwrap();
    let t: Vec<String> = t.lines().enumerate().map(|(i, b)| format!("{b},{}", if i == 0 { "ZNPCT" } else if i == 5 { "2050" } else { "0.4" })).collect();
    let p = m.d.join("zn.csv");
    fs::write(&p, t.join("\n")).unwrap();
    let mut a = m.app("Budi");
    impor(&m, &mut a, p);
    assert!(ada_kabar(&a, "ZNPCT: 1 blok bernilai di atas 100"));
    assert!(a.v.model().unwrap().awas.as_ref().unwrap().contains("ZNPCT"), "tetap terbaca di Properti");
    assert!(a.proyek.as_ref().unwrap().work["bx"]["warn"].as_str().unwrap().contains("ZNPCT"), "ikut tersimpan");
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
/// 100 × 100 × 20 blok 10 m tanpa kolom ukuran: HTML sebelum 0.24.126 melihat jarak X 40 m dari cuplikannya, jadi volumenya 4 kali.
#[test]
fn ukuran_blok_dari_semua_baris_dan_project_lama_dikoreksi() {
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
    m.selesai(&mut a);
    assert!(a.impor.is_none(), "{}", a.impor.as_ref().unwrap().pesan);
    let vol = |a: &App| a.v.hasil.as_ref().unwrap_or_else(|| panic!("{}", a.v.alasan)).stat.total.vol;
    assert_eq!(vol(&a), 200_000.0 * 1000.0);
    a.catat_tampilan();
    // project tanpa blok tersimpan, dibaca ulang dari CSV; `isian` = ukuran yang diketik pengguna
    let buka = |a: &mut App, nama: &str, isian: Option<serde_json::Value>| {
        let w = std::sync::Arc::make_mut(&mut a.proyek.as_mut().unwrap().work);
        w.as_object_mut().unwrap().shift_remove("bx");
        w["src"]["cfg"]["sxv"] = serde_json::json!(40);
        if let Some(i) = isian {
            w["src"]["cfg"]["isian"] = i;
        }
        let f = m.d.join(nama);
        a.simpan_prj(f.clone(), Some(("kisi.csv".into(), a.sumber.clone())));
        m.selesai(a);
        let mut b = m.app(nama);
        b.buka_berkas(f);
        m.selesai(&mut b);
        b
    };
    let b = buka(&mut a, "lama.prj", None);
    assert_eq!(vol(&b), 200_000.0 * 1000.0);
    let awas = b.v.blok.as_ref().unwrap().m.awas.clone().unwrap();
    assert!(awas.starts_with("Ukuran blok dikoreksi dari X 40 m menjadi X 10 m: "), "{awas}");
    let w = &b.proyek.as_ref().unwrap().work;
    assert_eq!((&w["src"]["cfg"]["sxv"], &w["src"]["name"]), (&serde_json::json!(10), &serde_json::json!("kisi.csv")), "tercatat benar, jadi tidak diperingatkan lagi");
    let c = buka(&mut a, "isian.prj", Some(serde_json::json!([true, false, false])));
    assert_eq!((vol(&c), c.v.blok.as_ref().unwrap().m.awas.clone()), (200_000.0 * 4000.0, None), "ukuran isian pengguna dipakai apa adanya");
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

/// Pembuat proyek contoh untuk tangkapan layar: `CONTOH_DIR=<folder> cargo test --features contoh contoh_layar`.
#[cfg(feature = "contoh")]
#[test]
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
    // flitch aktif dengan dig block otomatis dan satu yang didigit
    (a.dig.s.tinggi, a.dig.s.atas, a.dig.s.bawah) = (5.0, Some(110.0), None);
    a.dig.s.ganda = true;
    a.dig_otomatis();
    m.selesai(&mut a);
    a.pilih = "dig.auto".into();
    simpan(&mut a, "e.prj");
    // as-mined: tiga poligon di dua flitch, pick-up lantai, dan satu channel
    a.tb.am.reg.tanggal = "2025-12-01".into();
    (a.tb.am.reg.pit, a.tb.am.reg.blok) = ("P1".into(), "15".into());
    let mut t = String::from("ID,X,Y,Z,KODE\n");
    for i in 0..30 {
        t += &format!("T{i},{},{},{:.2},TOE\n", 500_004.0 + 9.0 * (i % 6) as f64, 9_000_004.0 + 8.0 * (i / 6) as f64, 105.0 + 0.2 * (i % 5) as f64);
    }
    fs::write(m.d.join("lantai.csv"), t).unwrap();
    a.impor_pickup(vec![m.d.join("lantai.csv")], false);
    m.selesai(&mut a);
    for p in [[[3.0, 2.0], [28.0, 4.0], [26.0, 22.0], [5.0, 20.0]], [[28.0, 4.0], [52.0, 3.0], [50.0, 24.0], [26.0, 22.0]]] {
        digit_am(&m, &mut a, &p);
        a.tb.am.reg.blok = "16".into();
        a.tb.am.reg.shift = "NS".into();
    }
    a.tb.saring.tanggal = "2025-12-01".into();
    a.tb.sorot = a.tb.am.data.poligon[0].id.clone();
    a.pilih = "am.3".into();
    simpan(&mut a, "f.prj");
    // permukaan gabungan Topo × Pit dengan blok yang akan ditambang
    let mut a = m.app("Budi");
    a.buka_berkas(d.join("a.prj"));
    m.selesai(&mut a);
    a.sp.ruj.muka.iter_mut().for_each(|m| m.tampak = false);
    a.sp.atur.orto = false;
    a.gabungkan();
    m.selesai(&mut a);
    a.setel_batas_blok("pit");
    simpan(&mut a, "g.prj");
    // solid vein dua flitch dengan titik atap, wireframe model, dan rekonsiliasi
    a.tambah_periode();
    let titik = |z: f64| (0..60).map(|i| format!("A{i},{:.2},{:.2},{:.2},ATAP\n", 500_008.0 + 4.0 * (i % 10) as f64, 9_000_006.0 + 4.0 * (i / 10) as f64, z + 0.5 * ((i % 7) as f64 / 7.0))).collect::<String>();
    for (n, z) in [("atap_110_105.csv", 110.0), ("atap_105_100.csv", 105.0)] {
        fs::write(m.d.join(n), format!("ID,X,Y,Z,KODE\n{}", titik(z))).unwrap();
        a.impor_titik_vein(vec![m.d.join(n)]);
        m.selesai(&mut a);
    }
    for (b, p) in [([105.0, 100.0], [[8.0, 6.0], [36.0, 8.0], [42.0, 20.0], [12.0, 22.0]]), ([110.0, 105.0], [[10.0, 8.0], [38.0, 6.0], [44.0, 22.0], [14.0, 24.0]])] {
        a.buka_flitch_vein(b);
        digit_urat(&m, &mut a, &p);
    }
    a.bangun_vein();
    m.selesai(&mut a);
    a.impor_model(false, vec![str_kubus(&m, "ore.obj", [18.0, 50.0, 4.0, 20.0, 101.0, 110.0])]);
    m.selesai(&mut a);
    let n = a.model_vein().iter().map(|m| m.nama.clone()).collect();
    a.sv.d.per_mut().unwrap().rek.model = n;
    a.vein_berubah();
    a.hitung_rek();
    m.selesai(&mut a);
    let k = a.sv.d.per().unwrap().id.clone();
    for s in ["pts", "poly", "par", "rep", "res"] {
        a.pilih = format!("sv.p.{k}.{s}");
        if s == "par" {
            a.lihat_vein();
            m.selesai(&mut a);
        }
        simpan(&mut a, &format!("v_{s}.prj"));
    }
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

// ---------- tahap 4: flitch & dig block ----------
/// Block model 60 × 40 × 15 m dengan flitch aktif RL 110 – 105.
fn meja_flitch(nama: &str) -> (Meja, App) {
    let m = Meja::baru(nama);
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    a.v.atur.sg_kol = "SG".into();
    a.atur_berubah();
    (a.dig.s.tinggi, a.dig.s.atas, a.dig.s.bawah) = (5.0, Some(110.0), None);
    a.terapkan_flitch();
    m.selesai(&mut a);
    (m, a)
}
/// Titik lapangan (E, N) di layar Penampang 2D
fn di(a: &App, x: f64, y: f64) -> egui::Pos2 {
    a.v.p2.ke_layar([500_000.0 + x, 9_000_000.0 + y], a.v.layar, a.v.zx)
}
fn digit(m: &Meja, a: &mut App, bahan: &str, p: &[[f64; 2]]) -> String {
    a.dig.s.bahan = bahan.into();
    a.digit_mulai(true);
    m.selesai(a);
    for q in p {
        let q = di(a, q[0], q[1]);
        assert!(a.klik_dig(q, false, false));
    }
    a.digit_selesai(true);
    m.selesai(a);
    a.dig.akhir.clone()
}
fn ton(a: &App, id: &str) -> f64 {
    a.butir(id).and_then(|b| b.ton.as_ref()).map_or(0.0, |t| t.ton)
}

#[test]
fn flitch_diterapkan_dan_dig_block_otomatis() {
    let (m, mut a) = meja_flitch("flitch");
    assert!(a.flitch_aktif() && a.v.dua_d && a.v.say.potong);
    assert_eq!((a.v.say.pos, a.v.say.tebal, a.bangku()), (107.5, 5.0, [110.0, 105.0]));
    // satu lapis blok: 24 blok, dan gambarnya komposit flitch
    assert_eq!(a.v.hasil.as_ref().unwrap().pilihan.idx.len(), 24);
    let f = a.komposit_2d().expect("komposit").clone();
    assert_eq!((f.periksa.kena, f.stat.as_ref().unwrap().total.ton), (24, 24.0 * 500.0 * 2.5));
    a.dig_otomatis();
    m.selesai(&mut a);
    let r = a.dig.rekap.clone().unwrap();
    assert!(!r.butir.is_empty() && r.butir.len() == a.dig.l.iter().filter(|g| g.induk.is_none()).count(), "{}", a.dig.pesan);
    assert!(a.dig.l.iter().all(|g| g.titik.iter().all(|t| t[2] == 105.0)));
    // sayatan digeser: flitch tidak aktif lagi, pemilihan kembali ke sayatan
    a.geser_sayatan(1.0);
    m.selesai(&mut a);
    assert!(!a.flitch_aktif() && a.v.flitch.is_none() && a.komposit_2d().is_none());
    // kembali ke flitch lewat pohon
    a.buka_flitch([110.0, 105.0]);
    m.selesai(&mut a);
    assert!(a.flitch_aktif());
    // semua node dilukis, juga anak-anaknya
    fn id(s: &pohon::Simpul, o: &mut Vec<String>) {
        o.push(s.id.clone());
        s.anak.iter().for_each(|x| id(x, o));
    }
    let mut l = vec![];
    a.simpul().iter().for_each(|s| id(s, &mut l));
    assert!(l.iter().any(|i| i == "fl.110_105.db") && l.iter().any(|i| i.starts_with("dig.fl.110_105.")));
    for i in l.iter().filter(|i| i.starts_with("fl") || i.starts_with("dig")) {
        a.pilih = i.clone();
        m.selesai(&mut a);
    }
    // hapus semua, urungkan
    let n = a.dig.l.len();
    a.tanya_hapus_flitch([110.0, 105.0]);
    setuju(&mut a);
    m.selesai(&mut a);
    assert!(a.dig.l.is_empty());
    a.urungkan_hapus();
    m.selesai(&mut a);
    assert_eq!(a.dig.l.len(), n);
}

#[test]
fn dig_block_untuk_rentang_rl() {
    // tiga lapis blok 5 m, RL 115 – 100; kelas menurut AU dan DUA (tinggi di dua baris utara)
    let m = Meja::baru("rentang");
    let f = csv(&m, "a.csv", 0.0);
    let t: Vec<String> = fs::read_to_string(&f).unwrap().lines().enumerate().map(|(i, b)| format!("{b},{}", match i { 0 => "DUA", _ if (i - 1) / 6 % 4 > 1 => "0.9", _ => "0.1" })).collect();
    fs::write(&f, t.join("\n")).unwrap();
    let mut a = m.app("Budi");
    impor(&m, &mut a, f);
    a.v.atur.sg_kol = "SG".into();
    a.atur_berubah();
    (a.dig.s.tinggi, a.dig.s.atas, a.dig.s.bawah) = (5.0, Some(110.0), None);
    a.terapkan_flitch();
    m.selesai(&mut a);
    a.dig.s.attr_kelas2 = "DUA".into();
    a.dig.s.satu_tubuh = false;
    let k = |lo: f64, hi, lo2, hi2, no, b: &str| bm_core::setelan::Kelas { lo: Some(lo), hi, lo2, hi2, no, warna: "#112233".into(), bahan: b.into() };
    a.dig.s.kelas = vec![k(0.4, Some(1.0), None, Some(0.5), 14, "LG"), k(1.0, None, None, Some(0.5), 17, "HG"), k(0.4, Some(1.0), Some(0.5), None, 11, "LGHZ"), k(1.0, None, Some(0.5), None, 16, "HGHZ")];
    a.dig_berubah();
    m.selesai(&mut a);
    a.dig.rentang = [Some(115.0), None];
    a.dig_rentang();
    assert!(a.dig.maju.is_some(), "dihitung di latar, jendela tidak tertahan");
    m.selesai(&mut a);
    assert!(a.dig.maju.is_none() && a.dialog.is_none(), "{}", a.dig.pesan);
    let n = a.dig.l.len();
    let bahan: std::collections::BTreeSet<&str> = a.dig.l.iter().map(|g| g.ket.as_str()).collect();
    assert_eq!(bahan, std::collections::BTreeSet::from(["HG", "HGHZ", "LG", "LGHZ"]), "{}", a.dig.pesan);
    for r in [[115.0, 110.0], [110.0, 105.0], [105.0, 100.0]] {
        assert_eq!(a.dig.l.iter().filter(|g| g.db == Some(r)).count() * 3, n, "{r:?}");
    }
    assert!(a.dig.l.iter().all(|g| g.titik.iter().all(|t| t[2] == g.db.unwrap()[1]) && (g.bidang["pos"].as_f64().unwrap() - g.db.unwrap()[1] - 2.5).abs() < 1e-9));
    // sudah ada dig block otomatis: tanya dulu, lalu bisa diurungkan
    let lama = a.dig.l.clone();
    a.dig_rentang();
    assert!(a.dig.maju.is_none() && matches!(&a.dialog, Some(Dialog::Tanya(j, ..)) if j.contains(&n.to_string())));
    setuju(&mut a);
    m.selesai(&mut a);
    assert_eq!(a.dig.l.len(), n);
    assert!(a.dig.l.iter().all(|g| !lama.iter().any(|q| q.id == g.id)));
    a.urungkan_hapus();
    m.selesai(&mut a);
    assert_eq!(a.dig.l.iter().map(|g| &g.id).collect::<std::collections::BTreeSet<_>>(), lama.iter().map(|g| &g.id).collect());
    // string yang berubah selama dihitung tidak ditimpa
    a.dig_rentang();
    setuju(&mut a);
    let id = a.dig.l[0].id.clone();
    a.hapus_string(&std::collections::BTreeSet::from([id]));
    m.selesai(&mut a);
    assert_eq!(a.dig.l.len(), n - 1);
    assert!(ada_kabar(&a, "berubah selama"));
    // RL terbalik ditolak dengan penjelasan
    a.dig.rentang = [Some(100.0), Some(110.0)];
    a.dig_rentang();
    m.selesai(&mut a);
    assert!(a.dig.l.len() == n - 1 && a.dig.pesan.contains("RL"), "{}", a.dig.pesan);
}

#[test]
fn digit_manual_menempel_ke_sudut_blok() {
    let (m, mut a) = meja_flitch("digit");
    // klik meleset 1 m dari sudut blok: titiknya tepat di sudut
    let id = digit(&m, &mut a, "HG", &[[11.0, 0.5], [31.0, 0.5], [30.5, 19.0], [9.5, 20.5]]);
    let g = a.dig.l[a.dig.cari(&id).unwrap()].clone();
    let off = a.v.area.off;
    let p: Vec<[f64; 2]> = g.titik.iter().map(|q| [q[0] + off[0] - 500_000.0, q[1] + off[1] - 9_000_000.0]).collect();
    assert_eq!(p, [[10.0, 0.0], [30.0, 0.0], [30.0, 20.0], [10.0, 20.0]]);
    assert_eq!((g.db, g.manual, g.ket.as_str(), g.no), (Some([110.0, 105.0]), true, "HG", a.dig.s.nomor_warna("HG").0));
    // 4 blok 10 × 10 × 5 m SG 2,5
    assert_eq!(ton(&a, &id), 4.0 * 1250.0);
    // klik titik awal menutup string
    a.digit_mulai(true);
    for q in [[40.0, 0.0], [50.0, 0.0], [50.0, 10.0], [40.0, 0.0]] {
        let q = di(&a, q[0], q[1]);
        a.klik_dig(q, false, false);
    }
    assert!(a.dig.digit.is_none() && a.dig.l.len() == 2);
    m.selesai(&mut a);

    // edit bentuk: titik (30, 20) ditarik ke (30, 30), lalu diurungkan, lalu ditarik lagi
    a.edit_mulai(&id);
    m.selesai(&mut a);
    let tarik = |a: &mut App| {
        let (x, y) = (di(a, 30.0, 20.0), di(a, 30.4, 29.5));
        assert!(a.edit_tekan(x));
        a.edit_geser(y);
        a.edit_lepas();
    };
    tarik(&mut a);
    m.selesai(&mut a);
    assert_eq!(ton(&a, &id), 5000.0 + 1250.0);
    a.edit_undo();
    m.selesai(&mut a);
    assert_eq!(ton(&a, &id), 5000.0);
    // titik tengah garis atas = titik baru; Shift+klik menghapusnya
    let t = di(&a, 20.0, 20.0);
    assert!(a.edit_tekan(t));
    a.edit_lepas();
    assert_eq!(a.dig.l[0].titik.len(), 5);
    a.klik_dig(t, false, true);
    assert_eq!(a.dig.l[0].titik.len(), 4);
    a.edit_selesai();
    m.selesai(&mut a);

    // klik garis: jendela kecil; Ctrl+klik: pilih; kotak Shift: pilih semua
    let t = di(&a, 20.0, 0.0);
    a.klik_dig(t, false, false);
    assert!(a.dig.popup.is_some() && a.dig.sorot == id);
    m.selesai(&mut a);
    a.klik_dig(t, true, false);
    assert_eq!(a.dig.pilih.len(), 1);
    a.dig.kotak = Some([di(&a, -5.0, -5.0), di(&a, 65.0, 45.0)]);
    a.kotak_selesai();
    assert_eq!(a.dig.pilih.len(), 2);
    a.tanya_hapus_terpilih();
    setuju(&mut a);
    assert!(a.dig.l.is_empty() && a.dig.urung.as_ref().unwrap().n == 2);
}

#[test]
fn dig_block_tersimpan_dan_terbuka_lagi() {
    let (m, mut a) = meja_flitch("digsimpan");
    let id = digit(&m, &mut a, "HG", &[[10.0, 0.0], [30.0, 0.0], [30.0, 20.0], [10.0, 20.0]]);
    a.dig.s.ganda = true;
    a.dig.nama_preset = "Shift siang".into();
    a.simpan_preset();
    let t = ton(&a, &id);
    tunggu_simpan(&m, &mut a);
    let mut b = m.app("Budi");
    b.buka_lokal(&b.daftar[0].clone());
    m.selesai(&mut b);
    assert_eq!(b.dig.l, a.dig.l);
    assert_eq!(b.dig.s, a.dig.s);
    assert!(b.flitch_aktif() && b.v.flitch.is_some());
    assert_eq!((ton(&b, &id), b.preset().len()), (t, 1));
    // satuan elemen pilihan pengguna
    b.v.atur.setel_satuan("AU", "ppm");
    assert_eq!(bm_core::satuan::el_unit("AU", &b.v.atur.satuan()), "ppm");
    // preset dipakai kembali
    b.dig.s.kelas.clear();
    b.dig_berubah();
    b.pakai_preset("Shift siang");
    setuju(&mut b);
    assert_eq!(b.dig.s.kelas, a.dig.s.kelas);
    // project ditutup: tidak ada sisa dig block di project berikutnya
    kosong(&m, &mut b);
    assert!(b.dig.l.is_empty() && !b.dig.nyala);
}

#[test]
fn ekspor_dig_block_dan_nomor_bentrok() {
    let (m, mut a) = meja_flitch("digekspor");
    digit(&m, &mut a, "HG", &[[10.0, 0.0], [30.0, 0.0], [30.0, 20.0], [10.0, 20.0]]);
    digit(&m, &mut a, "LG", &[[40.0, 0.0], [50.0, 0.0], [50.0, 20.0], [40.0, 20.0]]);
    let h = a.dengan_bahan(|h| h.dig(a.bangku(), bm_core::ekspor::Bentuk::StrTeks, bm_core::waktu::sekarang())).unwrap();
    assert!(h[0].0.starts_with("DigPlan_a_110-105") && h[0].0.ends_with(".str"), "{}", h[0].0);
    let f = m.d.join("hasil.str");
    let n = h.len();
    a.tulis_hasil(f.clone(), h, Box::new(|_| ()));
    m.selesai(&mut a);
    assert!(fs::read_to_string(&f).unwrap().contains("500010.000"));
    assert!(n == 1 || m.d.join("DigPlan_a_110-105.ssi").exists());
    assert!(ada_kabar(&a, "hasil.str"));
    // dua warna untuk satu nomor: ditanya dulu, tidak langsung menulis
    a.dig.l[1].no = a.dig.l[0].no;
    a.ekspor_string(bm_core::ekspor::Bentuk::StrTeks, true);
    assert!(matches!(&a.dialog, Some(Dialog::Pilih(_, t, l)) if t.contains("String ") && l.len() == 2));
    m.selesai(&mut a);
    a.dialog = None;
    // pemeriksaan
    a.dig.l[0].tujuan.clear();
    a.dig.s.tujuan.clear();
    a.dig.s.aturan.clear();
    a.string_berubah();
    a.periksa_dig(false);
    let q = a.dig.periksa.clone().unwrap();
    assert_eq!((q.dig, q.temuan.iter().filter(|t| t.apa == "tanpa tujuan material").count()), (2, 2));
    m.selesai(&mut a);
}

#[test]
fn string_bebas_dan_string_rujukan_menjadi_dig_block() {
    let (m, mut a) = meja_flitch("digstr");
    // digitasi di sayatan tegak: string biasa, bukan dig block
    a.v.say.setel_garis(&a.v.area.clone(), [500_000.0, 9_000_010.0, 500_060.0, 9_000_010.0], 90.0);
    a.sayatan_berubah(true);
    m.selesai(&mut a);
    a.digit_mulai(false);
    a.dig.snap_titik = false;
    for q in [[5.0, 101.0], [25.0, 101.0], [25.0, 112.0]] {
        let q = a.v.p2.ke_layar(q, a.v.layar, a.v.zx);
        a.klik_dig(q, false, false);
    }
    a.digit_selesai(true);
    m.selesai(&mut a);
    let g = a.dig.l[0].clone();
    assert!(g.db.is_none() && !g.datar() && (g.luas().unwrap() - 110.0).abs() < 0.1, "{:?} {g:?}", g.luas());
    // "Buka bidang" mengembalikan sayatan itu
    a.mode_sayatan(Mode::Datar);
    m.selesai(&mut a);
    a.buka_bidang(&g.id);
    m.selesai(&mut a);
    assert_eq!((a.v.say.mode, a.v.say.garis), (Mode::Garis, Some([500_000.0, 9_000_010.0, 500_060.0, 9_000_010.0])));
    // string rujukan di dalam flitch
    a.buka_flitch([110.0, 105.0]);
    let p = m.d.join("batas.str");
    fs::write(&p, "batas,24-Dec-26,,ssi_styles:styles.ssi\n0, 0.000, 0.000, 0.000,\n17, 9000000.000, 500010.000, 107.000,\n17, 9000000.000, 500030.000, 107.000,\n17, 9000020.000, 500030.000, 107.000,\n17, 9000020.000, 500010.000, 107.000,\n17, 9000000.000, 500010.000, 107.000,\n0, 0.000, 0.000, 0.000,\n0, 0.000, 0.000, 0.000, END\n").unwrap();
    a.impor_tali(vec![p]);
    m.selesai(&mut a);
    a.dialog = None;
    a.tali_ke_dig(0);
    m.selesai(&mut a);
    let g = a.dig.l.last().unwrap().clone();
    assert_eq!((g.no, g.db, g.titik.len()), (17, Some([110.0, 105.0]), 4));
    assert_eq!(ton(&a, &g.id), 5000.0);
    // hapus block model: string tetap ada
    a.hapus_blok();
    m.selesai(&mut a);
    assert!(a.dig.l.len() == 2 && !a.flitch_aktif());
}

#[test]
fn dig_block_masuk_database_proyek() {
    use bm_core::projdb;
    let (m, mut a) = meja_flitch("digdb");
    let id = digit(&m, &mut a, "HG", &[[10.0, 0.0], [30.0, 0.0], [30.0, 20.0], [10.0, 20.0]]);
    let f = m.d.join("Folder Db");
    fs::create_dir_all(&f).unwrap();
    a.sambungkan(bm_core::folder::Folder::baru(&f, a.saya(), std::sync::Arc::new(bm_core::waktu::sekarang)), 0, true);
    m.selesai(&mut a);
    a.dialog = None;
    tunggu_simpan(&m, &mut a);
    let isi = || {
        let c = rusqlite::Connection::open(f.join(projdb::NAMA)).unwrap();
        let q = |s: &str| c.prepare(s).unwrap().query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))).unwrap().map(Result::unwrap).collect::<Vec<_>>();
        (q("SELECT id, ton FROM digblock"), q("SELECT aksi, id FROM riwayat WHERE tabel='digblock' ORDER BY id"), q("SELECT 'r', ton_rencana FROM rekap_flitch"))
    };
    let (d, r, v) = isi();
    assert_eq!((d, r.len(), v), (vec![(id.clone(), 5000.0)], 1, vec![("r".to_string(), 5000.0)]));
    // tidak ada yang berubah pada dig block: tidak ada riwayat baru
    ganti_site(&mut a, "Site Y");
    tunggu_simpan(&m, &mut a);
    assert_eq!(isi().1.len(), 1);
    // dihapus: tercatat di riwayat
    a.hapus_string(&[id].into());
    m.selesai(&mut a);
    tunggu_simpan(&m, &mut a);
    let (d, r, _) = isi();
    assert_eq!((d.len(), r.last().unwrap().0.as_str()), (0, "hapus"));
    // berkas rusak: diberitahukan, tidak ditimpa
    fs::write(f.join(projdb::NAMA), b"bukan sqlite").unwrap();
    digit(&m, &mut a, "LG", &[[40.0, 0.0], [50.0, 0.0], [50.0, 20.0], [40.0, 20.0]]);
    tunggu_simpan(&m, &mut a);
    assert!(ada_kabar(&a, "gcex_proyek.db tidak diperbarui") && !a.belum_aman());
    assert_eq!(fs::read(f.join(projdb::NAMA)).unwrap(), b"bukan sqlite");
}

// ---------- tahap 5: laporan, layout & PDF ----------
/// Lukis satu frame dengan masukan mouse.
fn gerak(m: &Meja, a: &mut App, t: f64, e: Vec<egui::Event>) {
    let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))), time: Some(t), events: e, ..Default::default() };
    m.ctx.run_ui(raw, |ui| a.lukis(ui)).textures_delta.clear();
}
fn tombol(p: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }
}
#[test]
fn laporan_grade_tonase_dan_ringkasan_harian() {
    let (m, mut a) = meja_flitch("laporan");
    a.dig_otomatis();
    m.selesai(&mut a);
    fn id(s: &pohon::Simpul, o: &mut Vec<String>) {
        o.push(s.id.clone());
        s.anak.iter().for_each(|x| id(x, o));
    }
    let mut l = vec![];
    a.simpul().iter().for_each(|s| id(s, &mut l));
    let l: Vec<String> = l.into_iter().filter(|i| i.starts_with("rep") || i.starts_with("out")).collect();
    for k in ["rep.run", "rep.el", "rep.csv", "rep.day", "rep.fl.110_105", "rep.all", "out.ly", "out.str", "out.png"] {
        assert!(l.iter().any(|i| i == k), "{k}: {l:?}");
    }
    assert!(l.iter().any(|i| i.starts_with("rep.fl.110_105.")), "node per material");
    for i in &l {
        a.pilih = i.clone();
        m.selesai(&mut a);
    }
    let b = [110.0, 105.0];
    let n = |a: &App| a.dengan_bahan(|h| h.string_dig(b).len()).unwrap();
    let induk: Vec<_> = a.dig.l.iter().filter(|g| g.induk.is_none()).cloned().collect();
    let awal = n(&a);
    a.dig.s.cetak.insert(induk[0].kunci(), false);
    a.dig_berubah();
    m.selesai(&mut a);
    assert!(n(&a) < awal);
    let r = a.dig.rekap.clone().unwrap();
    let h = bm_core::lembar::Harian::dari(b, r.elemen.clone(), &r.semua[0].1, &r.l);
    assert_eq!((h.total.n, h.total.ton), (r.semua[0].1.len(), crate::dig::jumlah(&r.semua[0].1).0));
    assert!(String::from_utf8(h.csv(0).1).unwrap().contains("Total,RENCANA"));
}
#[test]
fn pratinjau_lembar_unsur_diseret_dan_tersimpan() {
    let (m, mut a) = meja_flitch("lembar");
    a.pratinjau_lembar();
    assert!(!a.cetak.buka, "belum ada dig block");
    a.dig_otomatis();
    m.selesai(&mut a);
    a.pilih = "out.ly".into();
    a.pratinjau_lembar();
    m.selesai(&mut a);
    let n = a.cetak.lembar().len();
    assert!(n >= 2, "halaman dan ringkasan: {n}");
    for h in 0..n {
        a.cetak.hal = h;
        m.selesai(&mut a);
    }
    assert!(bm_core::lembar::pdf(a.cetak.lembar(), "x").starts_with(b"%PDF-1.4"));
    // seret panah utara 40 titik ke kiri
    a.cetak.hal = 0;
    m.selesai(&mut a);
    let (l, r) = (a.cetak.lembar()[0].clone(), a.cetak.layar.unwrap());
    let k = r.width() as f64 / l.w;
    let q = l.isi.iter().find_map(|u| if let bm_core::lembar::Op::Poli { p, .. } = &u.op { (u.el == "north").then_some([p[0][0], p[0][1] - 4.0]) } else { None }).unwrap();
    assert_eq!(crate::ui_lembar::unsur_di(&l, q).as_deref(), Some("north"));
    let p = egui::pos2(r.left() + (q[0] * k) as f32, r.top() + ((l.h - q[1]) * k) as f32);
    gerak(&m, &mut a, 10.0, vec![egui::Event::PointerMoved(p)]);
    gerak(&m, &mut a, 10.1, vec![tombol(p, true)]);
    for i in 1..=4 {
        gerak(&m, &mut a, 10.1 + i as f64 * 0.1, vec![egui::Event::PointerMoved(p - egui::vec2(i as f32 * 10.0, 0.0))]);
    }
    gerak(&m, &mut a, 11.0, vec![tombol(p - egui::vec2(40.0, 0.0), false)]);
    m.selesai(&mut a);
    let g = a.cetak.tata.letak["north"];
    let f = a.cetak.lembar()[0].bidang.as_ref().unwrap().f;
    assert!((g[0] + 40.0 / k / f[2]).abs() < 1e-3 && g[1].abs() < 1e-6, "{g:?}");
    let q2 = a.cetak.lembar()[0].isi.iter().find_map(|u| if let bm_core::lembar::Op::Poli { p, .. } = &u.op { (u.el == "north").then_some(p[0][0]) } else { None }).unwrap();
    assert!((q2 - q[0] + 40.0 / k).abs() < 0.1, "halaman disusun ulang di tempat barunya");
    // tersimpan di project dan terbaca lagi
    a.ubah_tata(|t| (t.kertas, t.skala) = ("A3".into(), Some(250.0)));
    a.catat_tampilan();
    a.baca_tampilan();
    assert_eq!((a.cetak.tata.kertas.as_str(), a.cetak.tata.skala, a.cetak.tata.letak["north"]), ("A3", Some(250.0), g));
    assert_eq!(a.dig.s.tinggi, 5.0, "setelan flitch tidak ikut hilang");
}

// ---------- temuan pemeriksa tahap 4 ----------
const K1: [[f64; 2]; 4] = [[10.0, 0.0], [30.0, 0.0], [30.0, 20.0], [10.0, 20.0]];
const K2: [[f64; 2]; 4] = [[40.0, 0.0], [50.0, 0.0], [50.0, 20.0], [40.0, 20.0]];
fn baris_db(f: &std::path::Path) -> i64 {
    rusqlite::Connection::open(f.join(bm_core::projdb::NAMA)).unwrap().query_row("SELECT COUNT(*) FROM digblock", [], |r| r.get(0)).unwrap()
}
fn sambung_folder(m: &Meja, a: &mut App) -> PathBuf {
    let f = m.d.join("Folder Db");
    fs::create_dir_all(&f).unwrap();
    a.sambungkan(bm_core::folder::Folder::baru(&f, a.saya(), std::sync::Arc::new(bm_core::waktu::sekarang)), 0, true);
    m.selesai(a);
    a.dialog = None;
    tunggu_simpan(m, a);
    f
}
#[test]
fn urungkan_hapus_tidak_membuang_kerja_sesudahnya() {
    let (m, mut a) = meja_flitch("p4a");
    a.dig_otomatis();
    let lama: Vec<String> = a.dig.l.iter().map(|g| g.id.clone()).collect();
    a.dig_otomatis();
    m.selesai(&mut a);
    let ganti: Vec<String> = a.dig.l.iter().map(|g| g.id.clone()).collect();
    a.buka_flitch([115.0, 110.0]);
    m.selesai(&mut a);
    let (x, y) = (digit(&m, &mut a, "HG", &K1), digit(&m, &mut a, "LG", &K2));
    a.urungkan_hapus();
    m.selesai(&mut a);
    assert!(a.dig.cari(&x).is_some() && a.dig.cari(&y).is_some(), "dig block baru hilang");
    assert!(lama.iter().all(|i| a.dig.cari(i).is_some()) && ganti.iter().all(|i| a.dig.cari(i).is_none()));
}
#[test]
fn acuan_tidak_bergeser_bila_string_belum_tersimpan() {
    let m = Meja::baru("p5a");
    let mut a = m.app("Budi");
    kosong(&m, &mut a);
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "a.str", 499_500.0, 112.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    a.dialog = None;
    (a.dig.s.tinggi, a.dig.s.atas, a.dig.s.bawah) = (5.0, Some(110.0), None);
    a.terapkan_flitch();
    m.selesai(&mut a);
    a.dig_otomatis();
    m.selesai(&mut a);
    let q = |a: &App| (a.dig.l.iter().map(|g| g.titik[0][0] + a.v.area.off[0]).collect::<Vec<_>>(), a.dig.rekap.as_ref().unwrap().butir.iter().map(|b| b.ton.as_ref().map_or(0.0, |t| t.ton)).collect::<Vec<_>>());
    let awal = q(&a);
    assert!(awal.1[0] > 0.0);
    hapus_topo(&mut a);
    m.selesai(&mut a);
    assert_eq!(q(&a), awal);
}
#[test]
fn tutup_menunggu_database_proyek() {
    let (m, mut a) = meja_flitch("p5b");
    digit(&m, &mut a, "HG", &K1);
    let f = sambung_folder(&m, &mut a);
    let g0 = a.dig.l[0].clone();
    for k in 0..1500 {
        let mut g = g0.clone();
        g.id = format!("z{k}");
        a.dig.l.push(g);
    }
    a.string_berubah();
    a.minta_tutup();
    let t = Instant::now();
    while !a.boleh_tutup && t.elapsed().as_secs() < 60 {
        lukis(&mut a, &m.ctx, 1280.0, 800.0);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(a.boleh_tutup);
    assert_eq!(baris_db(&f), 1501);
}
#[test]
fn pakai_versi_saya_memperbarui_database() {
    let (m, mut a) = meja_flitch("p5c");
    digit(&m, &mut a, "HG", &K1);
    let f = sambung_folder(&m, &mut a);
    let i = kemas::buka(&fs::read_to_string(f.join("gcex_project.json")).unwrap()).unwrap();
    let mut meta = i.meta.clone();
    meta["rev"] = serde_json::json!(99);
    meta["session"] = serde_json::json!("lain");
    fs::write(f.join("gcex_project.json"), kemas::kemas(meta, &j::tulis(&i.body))).unwrap();
    digit(&m, &mut a, "LG", &K2);
    tunggu_simpan(&m, &mut a);
    assert!(a.tampak.konflik.is_some());
    a.pakai_versi_saya();
    m.selesai(&mut a);
    m.selesai(&mut a);
    assert_eq!(baris_db(&f), 2);
}
#[test]
fn string_html_tanpa_id_tetap_bernama_dan_tidak_tercetak() {
    let (m, mut a) = meja_flitch("p4d");
    let x = digit(&m, &mut a, "HG", &K1);
    let i = a.dig.cari(&x).unwrap();
    a.dig.l.truncate(i + 1);
    a.dig.l[i].id.clear();
    let k = a.dig.l[i].kunci();
    a.dig.s.nama.insert(k.clone(), "NAMA-HTML".into());
    a.dig.s.cetak.insert(k, false);
    a.dig_berubah();
    m.selesai(&mut a);
    let dg = bm_core::strdb::ke_json(&a.dig.l);
    a.catat_tampilan();
    std::sync::Arc::make_mut(&mut a.proyek.as_mut().unwrap().work)["dg"] = dg;
    a.kotor();
    tunggu_simpan(&m, &mut a);
    let mut id = vec![];
    for s in 0..2 {
        let mut b = m.app("Budi");
        b.buka_lokal(&b.daftar[0].clone());
        m.selesai(&mut b);
        assert_eq!(b.dig.rekap.as_ref().unwrap().butir[0].nama, "NAMA-HTML", "sesi {s}");
        assert_eq!(b.dengan_bahan(|h| h.string_dig([110.0, 105.0]).len()).unwrap(), 0);
        id.push(b.dig.l[0].id.clone());
        ganti_site(&mut b, &format!("S{s}"));
        tunggu_simpan(&m, &mut b);
    }
    assert_eq!(id[0], id[1]);
}
#[test]
fn garis_ganda_mengikuti_flitch_stringnya() {
    let (m, mut a) = meja_flitch("p4f");
    a.dig.s.ganda = true;
    a.dig.s.flag = vec![];
    let md = a.v.model().unwrap().clone();
    a.dig.s.tambah_flag(&md);
    a.dig.s.flag[0].attr = "AU".into();
    a.dig.s.flag[0].batas = Some(0.0);
    a.dig_berubah();
    let x = digit(&m, &mut a, "HG", &K1);
    a.edit_mulai(&x);
    m.selesai(&mut a);
    let (p, q) = (di(&a, 30.0, 20.0), di(&a, 30.4, 29.5));
    assert!(a.edit_tekan(p));
    a.edit_geser(q);
    a.edit_lepas();
    a.dig.s.atas = Some(115.0);
    a.dig.s.bawah = None;
    a.dig_berubah();
    m.selesai(&mut a);
    a.edit_selesai();
    m.selesai(&mut a);
    let luas = |g: bool| a.dig.l.iter().find(|s| s.induk.is_some() == g).unwrap().luas().unwrap();
    assert!(luas(false) > 450.0 && luas(true) > 400.0, "{} {}", luas(false), luas(true));
}
#[test]
fn hasil_pemeriksaan_basi_diketahui() {
    let (m, mut a) = meja_flitch("p4e");
    let x = digit(&m, &mut a, "HG", &K1);
    a.periksa_dig(false);
    let n = a.dig.periksa.as_ref().unwrap().temuan.len();
    assert!(!a.periksa_basi());
    let i = a.dig.cari(&x).unwrap();
    a.dig.l[i].titik.iter_mut().skip(2).for_each(|q| q[1] -= 19.8);
    a.string_berubah();
    m.selesai(&mut a);
    assert!(a.periksa_basi());
    a.periksa_dig(false);
    assert!(!a.periksa_basi() && a.dig.periksa.as_ref().unwrap().temuan.len() > n);
}
/// Material diketik huruf demi huruf di panel string: spasi di tengah tetap ada, dipakai saat pindah fokus.
#[test]
fn material_boleh_berspasi() {
    let (m, mut a) = meja_flitch("p5d");
    let x = digit(&m, &mut a, "HG", &K1);
    let mut v = "HG".to_string();
    let layar = |v: &mut String, ev: Vec<egui::Event>| {
        let mut ubah = false;
        m.ctx.run_ui(egui::RawInput { events: ev, focused: true, ..Default::default() }, |ui| {
            ubah = crate::ui_dig::teks_tunda(ui, "uji", v, "", 100.0);
        }).textures_delta.clear();
        ubah
    };
    let tombol = |k| egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
    layar(&mut v, vec![tombol(egui::Key::Tab)]);
    layar(&mut v, vec![tombol(egui::Key::End)]);
    for h in " GRADE".chars() {
        assert!(!layar(&mut v, vec![egui::Event::Text(h.to_string())]));
        assert_eq!(v, "HG");
    }
    let mut ubah = layar(&mut v, vec![tombol(egui::Key::Enter)]);
    ubah |= layar(&mut v, vec![]);
    assert!(ubah, "Enter memakai isian");
    assert_eq!(v, "HG GRADE");
    let i = a.dig.cari(&x).unwrap();
    bm_core::digblock::setel_kelas(&mut a.dig.l, i, None, None, Some(v));
    assert_eq!(a.dig.l[i].ket, "HG GRADE");
}

/// Semua teks yang tergambar di jendela.
fn teks_layar(m: &Meja, a: &mut App) -> String {
    let mut o = String::new();
    for _ in 0..3 {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1800.0, 1400.0))), ..Default::default() };
        let mut f = m.ctx.run_ui(raw, |ui| a.lukis(ui));
        f.textures_delta.clear();
        o.clear();
        fn j(s: &egui::Shape, o: &mut String) {
            match s {
                egui::Shape::Text(t) => { o.push_str(t.galley.text()); o.push('\n') }
                egui::Shape::Vec(v) => v.iter().for_each(|s| j(s, o)),
                _ => {}
            }
        }
        f.shapes.iter().for_each(|s| j(&s.shape, &mut o));
    }
    o
}
fn ganda_nyala(a: &mut App) {
    a.dig.s.ganda = true;
    a.dig.s.flag = vec![];
    let md = a.v.model().unwrap().clone();
    a.dig.s.tambah_flag(&md);
    a.dig.s.flag[0].attr = "AU".into();
    a.dig.s.flag[0].batas = Some(0.0);
    a.dig_berubah();
}
#[test]
fn node_laporan_tanpa_material_tetap_berisi() {
    let (m, mut a) = meja_flitch("px2");
    let x = digit(&m, &mut a, "HG", &K1);
    let i = a.dig.cari(&x).unwrap();
    a.dig.l[i].ket.clear();
    a.string_berubah();
    m.selesai(&mut a);
    fn id(s: &pohon::Simpul, o: &mut Vec<String>) { o.push(s.id.clone()); s.anak.iter().for_each(|x| id(x, o)); }
    let mut l = vec![];
    a.simpul().iter().for_each(|s| id(s, &mut l));
    let n: Vec<_> = l.iter().filter(|i| i.starts_with("rep.fl.110_105.")).cloned().collect();
    a.pilih = n[0].clone();
    m.selesai(&mut a);
    let t = teks_layar(&m, &mut a);
    let t: Vec<_> = t.lines().filter(|l| l.contains("Total")).collect();
    assert!(t.iter().any(|l| l.contains("Total 1 dig block")));
}
#[test]
fn urungkan_hapus_tidak_menggandakan_garis_ganda() {
    let (m, mut a) = meja_flitch("px3");
    ganda_nyala(&mut a);
    let x = digit(&m, &mut a, "HG", &K1);
    let y = digit(&m, &mut a, "LG", &K2);
    let anak = |a: &App, x: &str| a.dig.l.iter().filter(|g| g.induk.as_deref() == Some(x)).count();
    a.dig_otomatis();
    m.selesai(&mut a);
    a.dig_otomatis(); // menggantikan otomatis pertama
    m.selesai(&mut a);
    digit(&m, &mut a, "MG", &[[32.0, 0.0], [38.0, 0.0], [38.0, 20.0], [32.0, 20.0]]);
    a.urungkan_hapus();
    m.selesai(&mut a);
    assert_eq!((anak(&a, &x), anak(&a, &y)), (1, 1));
}
#[test]
fn string_tanpa_titik_tidak_menggagalkan_lembar() {
    let (m, mut a) = meja_flitch("px4");
    digit(&m, &mut a, "HG", &K1);
    let g = bm_core::strdb::dari_json(Some(&serde_json::json!([{"no": 3, "d": "x", "closed": true, "vis": true, "id": "k", "pts": [], "pl": {"m": "H", "pos": 107.5, "thick": 5.0}}])));
    assert_eq!(g.len(), 1);
    a.dig.l.extend(g);
    a.string_berubah();
    m.selesai(&mut a);
    a.pratinjau_lembar();
    for _ in 0..4 { lukis(&mut a, &m.ctx, 1280.0, 800.0); std::thread::sleep(Duration::from_millis(300)); }
    assert!(!a.cetak.lembar().is_empty());
}
#[test]
fn jumlah_semua_flitch_tidak_menghitung_dua_kali() {
    let (m, mut a) = meja_flitch("px5");
    digit(&m, &mut a, "HG", &K2);
    let x = digit(&m, &mut a, "HG", &K1);
    let i = a.dig.cari(&x).unwrap();
    a.dig.l[i].db = None;
    a.dig.l[i].bidang = serde_json::json!({"m": "H", "pos": 107.5, "thick": 1.0});
    a.dig.l[i].titik.iter_mut().for_each(|q| q[2] = 107.5);
    a.string_berubah();
    m.selesai(&mut a);
    a.pilih = "rep".into();
    let t = teks_layar(&m, &mut a);
    let s = crate::dig::jumlah(&a.dig.rekap.clone().unwrap().butir).0;
    let jml = t.lines().find(|l| l.contains("Semua flitch: ")).unwrap().to_string();
    assert!(jml.contains(&format!("2 dig block · {} t", bm_core::js::ribuan(s.round() as usize))), "{jml}");
}
#[test]
fn panel_layout_menghitung_yang_tercetak() {
    let (m, mut a) = meja_flitch("jumlah_cetak");
    ganda_nyala(&mut a);
    digit(&m, &mut a, "HG", &K1);
    let y = digit(&m, &mut a, "LG", &K2);
    let i = a.dig.cari(&y).unwrap();
    a.dig.l[i].tampil = false;
    a.string_berubah();
    m.selesai(&mut a);
    a.pilih = "out.ly".into();
    let t = teks_layar(&m, &mut a);
    assert!(t.contains("Mencetak 1 dig block"), "{t}");
}
#[test]
fn kadar_flitch_sama_di_laporan_dan_dig_block() {
    let m = Meja::baru("kadar_sama");
    let mut a = m.app("Budi");
    let mut t = String::from("X,Y,Z,XINC,YINC,ZINC,AU,SG\n");
    for i in 0..24 { t += &format!("{},{},107.5,10,10,5,{},2.5\n", 500_005 + 10 * (i % 6), 9_000_005 + 10 * (i / 6), if i % 6 < 2 { "2" } else { "" }); }
    let p = m.d.join("k.csv");
    fs::write(&p, t).unwrap();
    impor(&m, &mut a, p);
    (a.dig.s.tinggi, a.dig.s.atas, a.dig.s.bawah) = (5.0, Some(110.0), None);
    a.terapkan_flitch();
    m.selesai(&mut a);
    digit(&m, &mut a, "HG", &K1);
    digit(&m, &mut a, "HG", &K2);
    fn ket(s: &pohon::Simpul, i: &str) -> Option<String> {
        if s.id == i { Some(s.ket.clone()) } else { s.anak.iter().find_map(|x| ket(x, i)) }
    }
    let s = a.simpul();
    let k = |i: &str| s.iter().find_map(|s| ket(s, i)).unwrap();
    let (r, d) = (k("rep.fl.110_105"), k("dig.fl.110_105"));
    assert!(d.ends_with(&r), "{r} / {d}");
}

// ---------- tahap 6: As-Mined ----------
use bm_core::asmined::sampel::Isi as IsiSampel;
/// Flitch 110 – 105, tanggal 1 Des 2025 shift DS
fn meja_tambang(nama: &str) -> (Meja, App) {
    let (m, mut a) = meja_flitch(nama);
    let r = &mut a.tb.am.reg;
    (r.tanggal, r.shift, r.blok, r.pit) = ("2025-12-01".into(), "DS".into(), "15".into(), "P1".into());
    a.tb.saring.tanggal = "2025-12-01".into();
    a.tambang_berubah();
    (m, a)
}
fn digit_am(m: &Meja, a: &mut App, p: &[[f64; 2]]) -> String {
    let lama = a.tb.am.data.poligon.len();
    a.digit_poligon();
    m.selesai(a);
    for q in p {
        let q = di(a, q[0], q[1]);
        assert!(a.klik_dig(q, false, false));
    }
    a.digit_selesai(false);
    m.selesai(a);
    a.tb.am.data.poligon.get(lama).map_or(String::new(), |x| x.id.clone())
}
fn ton_am(a: &App, id: &str) -> f64 {
    a.tb.rinci(id).filter(|r| r.ada).map_or(f64::NAN, |r| r.ton)
}
/// Pilihan ke-`i` pada dialog yang terbuka
fn jawab(a: &mut App, i: usize) {
    let Some(Dialog::Pilih(_, _, mut l)) = a.dialog.take() else { panic!("tidak ada pilihan") };
    (l.remove(i).1)(a);
}
const B0: [f64; 2] = [110.0, 105.0];

#[test]
fn poligon_asmined_didigit_dihitung_dan_tersimpan() {
    let (m, mut a) = meja_tambang("am1");
    let id = digit_am(&m, &mut a, &K1);
    assert!(a.dig.l.is_empty(), "bukan dig block");
    let r = a.tb.rinci(&id).expect("ada di register").clone();
    // 4 blok 10 × 10 × 5 m, SG 2,5; kadar 0,7 dan 1,2
    assert_eq!((r.ada, r.ton, r.bcm, r.luas), (true, 5000.0, 2000.0, 400.0));
    assert!((r.ga - 0.95).abs() < 1e-6, "{}", r.ga);
    assert!(r.kode.starts_with("P1_") && r.kode.contains("0112DS"), "{}", r.kode);
    assert!(a.tb.pesan.starts_with("1 poligon dihitung"), "{}", a.tb.pesan);
    assert!(!a.tb.gambar.muka.is_empty() && a.legenda_lapis().iter().any(|l| l.0.contains("Sub-blok")));
    // bentuk yang sama persis ditolak
    assert_eq!(digit_am(&m, &mut a, &K1), "");
    assert_eq!(a.tb.am.data.poligon.len(), 1);
    assert!(ada_kabar(&a, "tidak ditambahkan dua kali"));
    let data = a.tb.am.data.clone();
    let f = m.d.join("am1.prj");
    a.catat_tampilan();
    a.simpan_prj(f.clone(), None);
    m.selesai(&mut a);
    let mut b = m.app("Sari");
    b.buka_berkas(f);
    m.selesai(&mut b);
    // NaN tidak sama dengan dirinya sendiri, jadi dibandingkan sebagai teks
    assert_eq!(format!("{:?}", b.tb.am.data), format!("{data:?}"));
    assert_eq!(b.tb.am.reg, a.tb.am.reg);
    assert_eq!(b.tb.saring.tanggal, "2025-12-01");
    // sub-blok tidak disimpan: angka register tetap, hasilnya dihitung lagi
    assert!(b.tb.hasil.is_empty() && ton_am(&b, &id) == 5000.0);
    b.hitung_semua();
    m.selesai(&mut b);
    assert!(b.tb.hasil_di(B0).is_some() && b.tb.pesan.starts_with("1 flitch dihitung ulang"), "{}", b.tb.pesan);
}
#[test]
fn hitungan_basi_tidak_menimpa_perubahan() {
    let (m, mut a) = meja_tambang("am2");
    let id = digit_am(&m, &mut a, &K1);
    a.hitung_flitch(B0);
    lukis(&mut a, &m.ctx, 1280.0, 800.0);
    assert!(a.tb.hitung_jalan().is_some());
    // densitas diubah selagi flitch-nya dihitung
    a.ubah_poligon(&id, false, |x| x.dens = Some(3.0));
    m.selesai(&mut a);
    assert_eq!((ton_am(&a, &id), a.tb.am.data.poligon[0].dens), (6000.0, Some(3.0)));
    assert!(!a.tb.menghitung());
}
#[test]
fn poligon_terkunci_tidak_bisa_diubah_sampai_dibuka() {
    let (m, mut a) = meja_tambang("am3");
    let id = digit_am(&m, &mut a, &K1);
    // tanggal kosong: disalin tanpa mengunci
    a.tb.saring.tanggal.clear();
    assert!(a.salin_register().is_some());
    assert!(a.tb.am.data.kunci.is_empty());
    a.tb.saring.tanggal = "2025-12-01".into();
    let t = a.salin_register().expect("ada baris");
    assert!(t.contains(&a.tb.rinci(&id).unwrap().kode));
    m.selesai(&mut a);
    assert!(a.tb.rinci(&id).unwrap().terkunci);
    let asli = format!("{:?}", a.tb.am.data.poligon);
    a.ubah_poligon(&id, false, |x| x.blok = "99".into());
    a.aktifkan_poligon(&id, false);
    a.edit_poligon(&id);
    a.tanya_hapus_poligon(&id);
    a.hapus_poligon(&std::collections::BTreeSet::from([id.clone()]));
    assert!(a.dig.edit.is_none() && a.dialog.is_none());
    a.terapkan_bawaan();
    assert_eq!(format!("{:?}", a.tb.am.data.poligon), asli);
    // warna dan centang cetak tidak mengubah angka yang dilaporkan
    a.ubah_poligon(&id, true, |x| x.warna = "#112233".into());
    assert_eq!(a.tb.am.data.poligon[0].warna, "#112233");
    // metode berubah: angka terkunci tetap
    a.dig.s.surpac = false;
    a.tb.am.reg.lantai_pickup = false;
    a.hitung_flitch(B0);
    m.selesai(&mut a);
    assert_eq!(ton_am(&a, &id), 5000.0);
    assert!(a.tb.pesan.contains("terkunci tidak dihitung ulang"), "{}", a.tb.pesan);
    a.tanya_buka_kunci("2025-12-01|DS");
    setuju(&mut a);
    m.selesai(&mut a);
    a.ubah_poligon(&id, false, |x| x.blok = "99".into());
    assert_eq!(a.tb.am.data.poligon[0].blok, "99");
}
#[test]
fn bentuk_poligon_asmined_disunting() {
    let (m, mut a) = meja_tambang("am4");
    let id = digit_am(&m, &mut a, &K1);
    a.edit_poligon(&id);
    m.selesai(&mut a);
    let v = a.dig.versi;
    // dua titik kanan (E 30) ditarik ke E 40
    for n in [0.0, 20.0] {
        let p = di(&a, 30.0, n);
        assert!(a.edit_tekan(p));
        let q = di(&a, 40.0, n);
        a.edit_geser(q);
        a.edit_lepas();
    }
    assert_eq!(ton_am(&a, &id), 5000.0, "belum disimpan");
    a.edit_undo();
    assert_eq!(a.garis_edit().unwrap().titik.iter().filter(|t| (t[0] - a.dig.sementara.as_ref().unwrap().titik[0][0]).abs() > 25.0).count(), 1);
    let (p, q) = (di(&a, 30.0, 20.0), di(&a, 40.0, 20.0));
    assert!(a.edit_tekan(p));
    a.edit_geser(q);
    a.edit_selesai();
    m.selesai(&mut a);
    assert_eq!(ton_am(&a, &id), 7500.0);
    assert_eq!((a.tb.am.data.poligon.len(), a.dig.versi, a.dig.sementara.is_none()), (1, v, true));
    // selesai tanpa mengubah apa pun: tidak dihitung ulang
    a.edit_poligon(&id);
    let v = a.tb.versi;
    a.edit_selesai();
    assert_eq!(a.tb.versi, v);
}
#[test]
fn tampalan_dengan_poligon_terkunci_ditanyakan() {
    let (m, mut a) = meja_tambang("am5");
    digit_am(&m, &mut a, &K1);
    a.salin_register();
    a.tb.am.reg.shift = "NS".into();
    let geser = |p: [[f64; 2]; 4], x: f64| p.map(|q| [q[0] + x, q[1]]);
    let b = digit_am(&m, &mut a, &geser(K1, 10.0));
    jawab(&mut a, 0);
    m.selesai(&mut a);
    assert_eq!(ton_am(&a, &b), 2500.0, "{}", a.tb.pesan_poligon);
    a.hapus_poligon(&std::collections::BTreeSet::from([b]));
    let b = digit_am(&m, &mut a, &geser(K1, 10.0));
    jawab(&mut a, 1);
    m.selesai(&mut a);
    assert_eq!(ton_am(&a, &b), 5000.0);
    assert!(a.tb.am.data.poligon[1].tampal.starts_with("200.0 m²"), "{}", a.tb.am.data.poligon[1].tampal);
}
#[test]
fn dig_block_dipindah_dan_disalin_ke_asmined() {
    let (m, mut a) = meja_tambang("am6");
    let x = digit(&m, &mut a, "HG", &K1);
    digit(&m, &mut a, "LG", &K2);
    a.pindahkan_ke_asmined(&x);
    setuju(&mut a);
    m.selesai(&mut a);
    assert!(a.dig.cari(&x).is_none() && a.dig.l.len() == 1);
    assert_eq!((a.tb.am.data.poligon[0].sumber.as_str(), a.tb.am.data.poligon[0].b), ("dig block #17", B0));
    a.ambil_dari_digitasi();
    m.selesai(&mut a);
    assert_eq!((a.tb.am.data.poligon.len(), a.dig.l.len()), (2, 1));
    a.ambil_dari_digitasi();
    assert!(a.tb.pesan_awas && a.tb.am.data.poligon.len() == 2);
    // yang sudah ada di as-mined: dig block tidak dihapus
    let y = a.dig.l[0].id.clone();
    a.pindahkan_ke_asmined(&y);
    setuju(&mut a);
    assert_eq!(a.dig.l.len(), 1);
}
#[test]
fn titik_lantai_dipakai_volume_dan_ditempeli() {
    let (m, mut a) = meja_tambang("am7");
    a.dig.s.surpac = false; // dipotong tepat di lantai, bukan blok utuh
    let mut t = String::from("ID,X,Y,Z,KODE\n");
    for (i, (x, y)) in [(15.0, 5.0), (25.0, 5.0), (25.0, 15.0), (15.0, 15.0), (21.3, 9.7)].iter().enumerate() {
        t += &format!("T{i},{},{},106.0,TOE\n", 500_000.0 + x, 9_000_000.0 + y);
    }
    let f = m.d.join("lantai.csv");
    fs::write(&f, t).unwrap();
    a.impor_pickup(vec![f], false);
    m.selesai(&mut a);
    assert_eq!(a.tb.titik_tampil().len(), 5);
    let id = digit_am(&m, &mut a, &K1);
    // tebal 110 – 106 = 4 m
    assert_eq!(ton_am(&a, &id), 4000.0);
    // klik 8 poin dari titik pick-up menempel ke titiknya
    a.digit_poligon();
    let p = di(&a, 21.3, 9.7) + egui::vec2(6.0, 5.0);
    a.klik_dig(p, false, false);
    let q = a.dig.digit.as_ref().unwrap().titik[0];
    assert!((q[0] + a.v.area.off[0] - 500_021.3).abs() < 1e-6 && (q[1] + a.v.area.off[1] - 9_000_009.7).abs() < 1e-6, "{q:?}");
    a.dig.digit = None;
    // titik yang disembunyikan tidak ditempeli
    a.tb.am.data.tampil_lantai = false;
    a.tambang_berubah();
    m.selesai(&mut a);
    assert!(a.tempel_pickup(p).is_none() && a.tb.titik_tampil().is_empty());
    assert_eq!(ton_am(&a, &id), 4000.0);
    a.hapus_titik_pickup(false);
    setuju(&mut a);
    m.selesai(&mut a);
    assert_eq!(ton_am(&a, &id), 5000.0);
}
#[test]
fn sampel_channel_memperbarui_kadar() {
    let (m, mut a) = meja_tambang("am8");
    let id = digit_am(&m, &mut a, &K1);
    fs::write(m.d.join("c.csv"), format!("HoleID,East,North,RL,Azimuth,Dip,Depth\nC1,{},{},107.5,90,0,10\n", 500_012.0, 9_000_005.0)).unwrap();
    fs::write(m.d.join("s.csv"), "HoleID,From,To,AU\nC1,0,5,9\nC1,5,10,9\n").unwrap();
    a.impor_sampel(true, IsiSampel::Collar, m.d.join("c.csv"));
    m.selesai(&mut a);
    a.impor_sampel(true, IsiSampel::Assay, m.d.join("s.csv"));
    m.selesai(&mut a);
    assert_eq!((a.tb.sampel.lubang.len(), a.tb.sampel.komposit.len()), (1, 10));
    let lama = a.tb.rinci(&id).unwrap().ga;
    assert!((lama - 0.95).abs() < 1e-6, "sampel tidak menghitung sendiri");
    a.hitung_flitch(B0);
    m.selesai(&mut a);
    let r = a.tb.rinci(&id).unwrap();
    assert!(r.ga > 2.0 && r.pct > 0.0 && (r.go - 0.95).abs() < 1e-6, "{} {}", r.ga, r.pct);
    a.impor_sampel(false, IsiSampel::Assay, m.d.join("tidak-ada.csv"));
    m.selesai(&mut a);
    assert!(a.kabar.iter().any(|k| k.awas));
}
#[test]
fn tiga_d_hasil_kerja_menyembunyikan_block_model_sementara() {
    let (m, mut a) = meja_tambang("am9");
    digit(&m, &mut a, "HG", &K2);
    let id = digit_am(&m, &mut a, &K1);
    a.setel_3d_hasil(true);
    m.selesai(&mut a);
    assert!(!a.v.dua_d && !a.v.tampak && !a.v.say.potong);
    let l = a.legenda_lapis();
    assert!(l.iter().any(|l| l.0.starts_with("Dig block, rencana")) && l.iter().any(|l| l.0.starts_with("Block model as-mined")), "{l:?}");
    assert!(!a.tb.gambar.muka.is_empty() && !a.tb.gambar.ruas.is_empty());
    // tersimpan seperti sebelum tampilan ini dibuka
    a.tampilan_berubah();
    a.catat_tampilan();
    let u = &a.proyek.as_ref().unwrap().work["ui"]["v"];
    assert_eq!((u["bxShow"].as_bool(), u["sliceClip"].as_bool()), (Some(true), Some(true)));
    a.setel_konteks_gc(true);
    assert!(a.v.tampak);
    a.setel_konteks_gc(false);
    // kembali ke 2D: block model tampil lagi
    a.buka_2d(true);
    m.selesai(&mut a);
    assert!(a.v.tampak && a.v.say.potong && !a.tb.tiga_d.on);
    assert!(a.tb.gambar.legenda.iter().any(|l| l.0.contains("As-mined")) && ton_am(&a, &id) == 5000.0);
}
#[test]
fn mode_kerja_mengingat_panel() {
    let (m, mut a) = meja_tambang("am10");
    a.pilih = "dig.str".into();
    a.ke_mode(1);
    assert_eq!((a.pilih.as_str(), a.tb.tampil), ("am.3", true));
    a.pilih = "reg.puz".into();
    a.ke_mode(0);
    assert_eq!((a.pilih.as_str(), a.tb.tampil), ("dig.str", false));
    a.ke_mode(1);
    assert_eq!((a.pilih.as_str(), a.tb.tampil), ("reg.puz", true));
    // panel yang sudah tidak ada kembali ke bawaan
    a.tb.ingat[0] = "dig.fl.x.hilang".into();
    a.ke_mode(0);
    assert_eq!(a.pilih, "dig.auto");
    a.nol_dan_simpan();
    m.selesai(&mut a);
    assert!(a.tb.nol && teks_layar(&m, &mut a).contains("Tampilkan lagi"));
    a.ke_mode(1);
    assert!(!a.tb.nol);
}
#[test]
fn block_model_diganti_atau_dihapus_data_asmined_tetap() {
    let (m, mut a) = meja_tambang("am11");
    let id = digit_am(&m, &mut a, &K1);
    a.v.atur.sg_kol.clear();
    a.v.atur.sg = 9.0;
    a.atur_berubah();
    impor(&m, &mut a, csv(&m, "b.csv", 0.0));
    // setelan block model lama tidak terbawa, seperti di HTML
    assert!(a.v.atur.sg != 9.0);
    assert_eq!((a.tb.am.data.poligon.len(), a.tb.am.reg.pit.as_str()), (1, "P1"));
    assert!(ada_kabar(&a, "Block model diganti") && a.tb.hasil.is_empty());
    a.hapus_blok();
    m.selesai(&mut a);
    let f = m.d.join("tanpa.prj");
    a.simpan_prj(f.clone(), None);
    m.selesai(&mut a);
    let mut b = m.app("Sari");
    b.buka_berkas(f);
    m.selesai(&mut b);
    impor(&m, &mut b, csv(&m, "c.csv", 0.0));
    assert_eq!(ton_am(&b, &id), 5000.0);
}
#[test]
fn layout_dan_perbandingan_harian() {
    let (m, mut a) = meja_tambang("am12");
    digit(&m, &mut a, "HG", &K1);
    assert_eq!(a.siap_cetak(), 0);
    a.simpan_pdf(true);
    m.selesai(&mut a);
    assert!(a.kabar.iter().any(|k| k.awas), "layout kosong diberi tahu");
    digit_am(&m, &mut a, &[[10.0, 0.0], [40.0, 0.0], [40.0, 20.0], [10.0, 20.0]]);
    assert_eq!(a.siap_cetak(), 1);
    let g = a.aktual(B0).unwrap();
    assert_eq!((g.n, g.ton), (1, 7500.0));
    assert!((g.kadar_ton() - 1.2).abs() < 1e-6 && (g.kadar("AU") - 1.2).abs() < 1e-6);
    a.pilih = "rep.day".into();
    let t = teks_layar(&m, &mut a);
    assert!(t.contains("Aktual (as-mined)") && t.contains("+50"), "{t}");
    a.buka_pratinjau(true);
    m.selesai(&mut a);
    assert!(!a.cetak.lembar().is_empty());
    let n = a.cetak.lembar().len();
    // pratinjau dig block menggantikannya
    a.pratinjau_lembar();
    m.selesai(&mut a);
    assert!(!a.cetak.am && !a.cetak.lembar().is_empty(), "{n}");
    assert!(a.nama_layout_tambang().ends_with(".pdf"));
}
#[test]
fn laporan_periode_dan_flitch_belum_dihitung() {
    let (m, mut a) = meja_tambang("am13");
    a.tb.am.reg.otomatis = false;
    digit_am(&m, &mut a, &K1);
    a.tb.periode.rentang = bm_core::asmined::periode::Rentang::Kustom;
    (a.tb.periode.dari, a.tb.periode.sampai) = ("2025-12-01".into(), "2025-12-07".into());
    a.tb.periode.target = Some(4000.0);
    a.buka_periode(None);
    m.selesai(&mut a);
    assert_eq!(a.tb.laporan.as_ref().unwrap().1.belum, [1, 1]);
    a.hitung_belum();
    m.selesai(&mut a);
    lukis(&mut a, &m.ctx, 1280.0, 800.0);
    let l = &a.tb.laporan.as_ref().unwrap().1;
    assert_eq!((l.total.ton, l.belum, l.capai.unwrap()[1]), (5000.0, [0, 0], 125.0));
    assert!(teks_layar(&m, &mut a).contains("tercapai 125"));
}
#[test]
fn hasil_dihapus_poligon_tetap() {
    let (m, mut a) = meja_tambang("am14");
    let id = digit_am(&m, &mut a, &K1);
    a.tanya_buang_hasil(Some(B0));
    setuju(&mut a);
    m.selesai(&mut a);
    assert!(a.tb.hasil.is_empty() && a.tb.am.data.poligon.len() == 1, "{}", a.tb.pesan);
    assert!(a.tb.pesan.contains("sub-blok). Poligon tetap ada"), "{}", a.tb.pesan);
    // dihapus dari daftar: hasil flitch-nya ikut dibuang
    a.hitung_flitch(B0);
    m.selesai(&mut a);
    a.tanya_hapus_poligon_flitch(B0);
    setuju(&mut a);
    m.selesai(&mut a);
    assert!(a.tb.cari(&id).is_none() && a.tb.hasil.is_empty());
}
#[test]
fn tabel_asmined_ikut_ke_database_proyek() {
    let (m, mut a) = meja_tambang("am15");
    digit_am(&m, &mut a, &K1);
    let f = sambung_folder(&m, &mut a);
    let baca = || rusqlite::Connection::open(f.join(bm_core::projdb::NAMA)).unwrap().query_row("SELECT COUNT(*), TOTAL(ton) FROM asmined", [], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1)?))).unwrap();
    assert_eq!(baca(), (1, 5000.0));
    digit_am(&m, &mut a, &K2);
    tunggu_simpan(&m, &mut a);
    assert_eq!(baca(), (2, 7500.0));
}
#[test]
fn semua_panel_asmined_terlukis() {
    let (m, mut a) = meja_tambang("am16");
    digit(&m, &mut a, "HG", &K1);
    let id = digit_am(&m, &mut a, &K1);
    a.tb.sorot = id.clone();
    a.tb.am.reg.atap = bm_core::asmined::Atap::Rata;
    let mut l = vec![];
    fn kumpul(s: &pohon::Simpul, l: &mut Vec<String>) {
        l.push(s.id.clone());
        s.anak.iter().for_each(|a| kumpul(a, l));
    }
    a.simpul().iter().filter(|s| ["am", "reg", "fl"].contains(&s.id.as_str())).for_each(|s| kumpul(s, &mut l));
    assert!(l.contains(&format!("am.fl.110_105.a.{id}")) && l.contains(&format!("fl.110_105.am.{id}")), "{l:?}");
    for n in l {
        a.pilih = n.clone();
        let t = teks_layar(&m, &mut a);
        assert!(!t.contains("Belum dipindahkan"), "{n}");
    }
}
#[test]
fn tanggal_yang_tidak_ada_ditolak() {
    let ya = crate::ui_tambang::tanggal_sah;
    assert!(ya("2024-02-29") && ya("2025-12-31"));
    for t in ["2025-02-29", "2025-13-01", "2025-00-10", "2025-1-1", "31-12-2025", "2025-12-01-1", ""] {
        assert!(!ya(t), "{t}");
    }
}
/// Workbook register buatan penguji (kolom input + satu kolom rumus)
fn workbook(m: &Meja) -> PathBuf {
    use base64::Engine;
    use std::io::Read;
    let mut t = String::new();
    flate2::read::GzDecoder::new(&include_bytes!("../../data/asmined/xlsx_k.json.gz")[..]).read_to_string(&mut t).unwrap();
    let k: serde_json::Value = serde_json::from_str(&t).unwrap();
    let p = m.d.join("register.xlsx");
    fs::write(&p, base64::engine::general_purpose::STANDARD.decode(k[0]["file"].as_str().unwrap()).unwrap()).unwrap();
    p
}
#[test]
fn register_dikirim_ke_workbook_lalu_terkunci() {
    let (m, mut a) = meja_tambang("am17");
    let id = digit_am(&m, &mut a, &K1);
    let p = workbook(&m);
    let awal = fs::read(&p).unwrap();
    a.pakai_workbook(p.clone());
    m.selesai(&mut a);
    let r = a.tb.xl.rencana.as_ref().unwrap_or_else(|| panic!("{}", a.tb.xl.galat));
    assert_eq!((r.baru(), r.diperbarui()), (1, 0));
    assert!(fs::read(&p).unwrap() == awal && a.tb.am.data.kunci.is_empty(), "memeriksa saja");
    a.pilih = "reg.db".into();
    a.tutup_pop("reg.db"); // di panel seluruh isinya terlihat
    assert!(teks_layar(&m, &mut a).contains("1 baris baru, 0 diperbarui, 0 dilewati"));
    a.tanya_kirim_excel();
    setuju(&mut a);
    m.selesai(&mut a);
    assert!(a.tb.xl.selesai && fs::read(&p).unwrap() != awal && a.tb.rinci(&id).unwrap().terkunci);
    assert!(m.d.join("_backup_gcex").is_dir());
    // sekali lagi: kodenya sudah ada, dilewati
    a.kirim_excel(false);
    m.selesai(&mut a);
    let r = a.tb.xl.rencana.as_ref().unwrap();
    assert_eq!((r.baru(), r.lewat.len(), a.tb.xl.selesai), (0, 1, false));
    // gagal tulis: tidak ada yang terkunci
    a.tb.am.buka_kunci("2025-12-01|DS", 0);
    fs::write(&p, b"bukan xlsx").unwrap();
    a.kirim_excel(true);
    m.selesai(&mut a);
    assert!(!a.tb.xl.galat.is_empty() && a.tb.am.data.kunci.is_empty());
}
#[test]
fn register_csv_mengunci_hanya_bila_tersimpan() {
    let (m, mut a) = meja_tambang("am18");
    digit_am(&m, &mut a, &K1);
    let kunci = |a: &mut App| {
        let h = ("Register.csv".to_string(), b"x".to_vec());
        let l = a.dengan_am(|h| h.register(&a.tb.saring).len()).unwrap();
        assert_eq!(l, 1);
        h
    };
    let h = kunci(&mut a);
    // folder tujuan tidak ada: berkas gagal ditulis, tindakan sesudahnya tidak jalan
    a.tulis_hasil(m.d.join("tidak/ada/r.csv"), vec![h.clone()], Box::new(|a| a.tb.pesan = "jalan".into()));
    m.selesai(&mut a);
    assert_ne!(a.tb.pesan, "jalan");
    a.tulis_hasil(m.d.join("r.csv"), vec![h], Box::new(|a| a.tb.pesan = "jalan".into()));
    m.selesai(&mut a);
    assert_eq!(a.tb.pesan, "jalan");
}
/// Titik pick-up kisi 5 × 5 di atas K1 pada elevasi `z`
fn pickup(m: &Meja, a: &mut App, z: f64, atap: bool) {
    let mut t = String::from("ID,X,Y,Z\n");
    for i in 0..25 {
        t += &format!("T{i},{},{},{z}\n", 500_010.0 + 5.0 * (i % 5) as f64, 9_000_000.0 + 5.0 * (i / 5) as f64);
    }
    let f = m.d.join(format!("p{z}{atap}.csv"));
    fs::write(&f, t).unwrap();
    a.impor_pickup(vec![f], atap);
    m.selesai(a);
}
#[test]
fn jarak_bawaan_titik_lantai_dua_meter() {
    // overdig 1,8 m ikut terhitung (6,8 m), 2,1 m di luar pita sehingga lantainya nominal (5 m)
    for (z, ton) in [(103.2, 6800.0), (102.9, 5000.0)] {
        let (m, mut a) = meja_tambang(&format!("am19{ton}"));
        a.dig.s.surpac = false;
        pickup(&m, &mut a, z, false);
        let id = digit_am(&m, &mut a, &K1);
        assert!((ton_am(&a, &id) - ton).abs() < 1e-3, "{z}: {}", ton_am(&a, &id));
        assert_eq!(a.tb.rinci(&id).unwrap().nominal, ton == 5000.0);
    }
}
#[test]
fn atap_di_bawah_lantai_dilaporkan() {
    let (m, mut a) = meja_tambang("am20");
    a.dig.s.surpac = false;
    a.tb.am.reg.atap = bm_core::asmined::Atap::PickUp;
    a.tb.am.reg.rf_bawah = Some(10.0);
    pickup(&m, &mut a, 106.0, false);
    pickup(&m, &mut a, 105.5, true);
    let id = digit_am(&m, &mut a, &K1);
    let h = a.tb.hasil_di(B0).unwrap();
    assert!((h.jepit - 400.0).abs() < 1e-3, "{}", h.jepit);
    // HTML menulis luas × tebal flitch (5.200 t); pemilik memutuskan volume nol = 0 t
    assert_eq!((h.jum.t, h.sel.len(), ton_am(&a, &id)), (0.0, 0, 0.0));
    assert_eq!(a.tb.rinci(&id).unwrap().bcm, 0.0);
    a.pilih = "am.3".into();
    assert!(teks_layar(&m, &mut a).contains("400.0 m² luas yang atapnya"));
    a.pilih = "reg.1".into();
    assert!(teks_layar(&m, &mut a).contains("Volume hasil hitung nol"));
}

// ---------- temuan pemeriksa tahap 6 ----------
/// Poligon `id` diperlebar 10 m ke timur (400 → 600 m²) selagi modus edit terbuka
fn perlebar(m: &Meja, a: &mut App, id: &str) {
    a.edit_poligon(id);
    m.selesai(a);
    for n in [0.0, 20.0] {
        let (p, q) = (di(a, 30.0, n), di(a, 40.0, n));
        assert!(a.edit_tekan(p));
        a.edit_geser(q);
        a.edit_lepas();
    }
}
#[test]
fn laporan_ditolak_selagi_tonase_dihitung() {
    let (m, mut a) = meja_tambang("amp1");
    let id = digit_am(&m, &mut a, &K1);
    perlebar(&m, &mut a, &id);
    a.edit_selesai();
    lukis(&mut a, &m.ctx, 1280.0, 800.0);
    assert!(a.salin_register().is_none(), "angka lama tidak boleh dilaporkan");
    a.register_csv();
    m.selesai(&mut a);
    let r = a.tb.rinci(&id).unwrap();
    assert_eq!((r.ton, r.terkunci), (7500.0, false));
    assert!(a.salin_register().is_some());
}
#[test]
fn angka_yang_berubah_sesudah_dilaporkan_tidak_dikunci() {
    let (m, mut a) = meja_tambang("amp1b");
    let id = digit_am(&m, &mut a, &K1);
    let hari = a.tb.am.data.poligon[0].hari_shift();
    let s = a.tb.saring.clone();
    a.kunci_sesudah(&[(hari.clone(), id.clone(), 4999.0)], &s, "dikirim ke workbook");
    assert!(a.tb.am.data.kunci.is_empty());
    a.kunci_sesudah(&[(hari, id, 5000.0)], &s, "dikirim ke workbook");
    assert_eq!(a.tb.am.data.kunci.len(), 1);
}
#[test]
fn hapus_model_yang_belum_termuat_menyimpan_data_asmined() {
    let (m, mut a) = meja_tambang("amp2");
    digit_am(&m, &mut a, &K1);
    a.catat_tampilan();
    let p = a.proyek.as_mut().unwrap();
    std::sync::Arc::make_mut(&mut p.work).as_object_mut().unwrap().shift_remove("bx");
    let f = m.d.join("x.prj");
    a.simpan_prj(f.clone(), None);
    m.selesai(&mut a);
    for e in fs::read_dir(&m.d).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "csv")) {
        fs::remove_file(e.path()).unwrap();
    }
    let mut b = m.app("Sari");
    b.buka_berkas(f);
    m.selesai(&mut b);
    assert!(b.v.blok.is_none());
    b.hapus_blok();
    let w = &b.proyek.as_ref().unwrap().work;
    assert_eq!(w["bxui"]["amData"]["bnd"].as_array().map(Vec::len), Some(1));
}
#[test]
fn poligon_yang_terkunci_selagi_diedit_tidak_berubah() {
    let (m, mut a) = meja_tambang("amp3");
    let id = digit_am(&m, &mut a, &K1);
    perlebar(&m, &mut a, &id);
    a.salin_register();
    m.selesai(&mut a);
    assert!(a.tb.rinci(&id).unwrap().terkunci);
    a.edit_selesai();
    m.selesai(&mut a);
    let r = a.tb.rinci(&id).unwrap();
    assert_eq!((r.ton, r.luas), (5000.0, 400.0));
}
#[test]
fn tampalan_yang_tidak_bisa_dikurangkan_ditandai() {
    let (m, mut a) = meja_tambang("amp4");
    a.dig.s.snap = false;
    digit_am(&m, &mut a, &[[20.0, 5.0], [30.0, 5.0], [30.0, 15.0], [20.0, 15.0]]);
    a.salin_register();
    m.selesai(&mut a);
    let b = digit_am(&m, &mut a, &[[10.0, 0.0], [50.0, 0.0], [50.0, 20.0], [10.0, 20.0]]);
    jawab(&mut a, 0);
    m.selesai(&mut a);
    let i = a.tb.cari(&b).unwrap();
    assert!(a.tb.am.data.poligon[i].tampal.contains("m² dengan poligon terkunci"), "{:?}", a.tb.am.data.poligon[i].tampal);
}
#[test]
fn edit_ke_dalam_poligon_terkunci_mengembalikan_bentuk_lama() {
    let (m, mut a) = meja_tambang("amp5");
    digit_am(&m, &mut a, &K1);
    a.salin_register();
    m.selesai(&mut a);
    let b = digit_am(&m, &mut a, &K2);
    let ton = ton_am(&a, &b);
    a.edit_poligon(&b);
    m.selesai(&mut a);
    for (x, n, y) in [(40.0, 0.0, 12.0), (40.0, 20.0, 12.0), (50.0, 0.0, 28.0), (50.0, 20.0, 28.0)] {
        let (p, q) = (di(&a, x, n), di(&a, y, n));
        assert!(a.edit_tekan(p));
        a.edit_geser(q);
        a.edit_lepas();
    }
    a.edit_selesai();
    jawab(&mut a, 0);
    m.selesai(&mut a);
    assert_eq!(ton_am(&a, &b), ton, "{}", a.tb.pesan_poligon);
}
#[test]
fn panel_register_tetap_lancar_dengan_ribuan_poligon() {
    let (m, mut a) = meja_tambang("amp6");
    digit_am(&m, &mut a, &K1);
    let x = a.tb.am.data.poligon[0].clone();
    a.tb.am.data.poligon.extend((0..3000).map(|k| {
        let z = (k % 30) as f64 * 5.0;
        let mut y = x.clone();
        (y.id, y.blok, y.b, y.tanggal) = (format!("p{k}"), k.to_string(), [110.0 + z, 105.0 + z], format!("2025-11-{:02}", k % 28 + 1));
        y
    }));
    a.tb.am.reg.otomatis = false;
    a.tambang_berubah();
    a.pilih = "reg.db".into();
    m.selesai(&mut a);
    // waktu CPU utas ini, supaya proses lain tidak ikut terukur; tanpa /proc memakai jam dinding
    let mulai = Instant::now();
    let cpu = || std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|t| t.split(' ').next()?.parse::<f64>().ok()).map_or(mulai.elapsed().as_secs_f64(), |n| n / 1e9);
    // frame tercepat: tundaan sesaat karena mesin sibuk tidak menggagalkan uji, layar yang benar-benar lambat tetap
    let t = (0..5).fold(f64::MAX, |t, _| {
        let awal = cpu();
        lukis(&mut a, &m.ctx, 1280.0, 800.0);
        t.min(cpu() - awal)
    });
    // build debug: batasnya longgar, dulu 20× di atasnya
    assert!(t < 0.5, "{t} detik per frame");
}
#[test]
fn titik_nyasar_tidak_menggantung_hitungan() {
    let (m, mut a) = meja_tambang("amp7");
    let id = digit_am(&m, &mut a, &K1);
    a.tb.am.data.poligon[0].titik.push([0.0, 0.0]);
    a.tambang_berubah();
    a.hitung_flitch(B0);
    m.selesai(&mut a);
    assert!(a.tb.hitung_jalan().is_none() && a.tb.pesan_awas && a.tb.pesan.contains("titik"), "{}", a.tb.pesan);
    assert!(!id.is_empty());
}

// ---------- tahap 7: reporting, ringkasan per RL, Topo × Pit ----------
use crate::lapor::Slot;
use bm_core::reporting::{Asal, Batas, Domain, Grup, Kelompok};

/// Permukaan datar yang melewati tepi block model
fn str_rata(m: &Meja, nama: &str, x0: f64, z: f64) -> PathBuf {
    let mut t = String::from("fiktif,1-Jan-26,,\n0, 0.000, 0.000, 0.000,\n");
    for j in 0..7 {
        for i in 0..9 {
            t += &format!("{}, {:.3}, {:.3}, {z:.3},\n", j + 1, 8_999_990.0 + 10.0 * j as f64, x0 - 10.0 + 10.0 * i as f64);
        }
        t += "0, 0.000, 0.000, 0.000,\n";
    }
    berkas(m, nama, (t + "0, 0.000, 0.000, 0.000,END\n").as_bytes())
}
/// Model 72 blok (pusat RL 102,5 / 107,5 / 112,5), topografi RL 112, desain pit RL 105
fn meja_lapor(nama: &str) -> (Meja, App) {
    let m = Meja::baru(nama);
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    a.v.atur.sg_kol = "SG".into();
    a.atur_berubah();
    a.impor_garis(Peran::Topo, false, vec![str_rata(&m, "topo.str", 500_000.0, 112.0)]);
    m.selesai(&mut a);
    a.impor_garis(Peran::Pit, false, vec![str_rata(&m, "pit.str", 500_000.0, 105.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    a.siapkan_lapor();
    (m, a)
}
fn tampil_blok(a: &App) -> usize {
    a.v.hasil.as_ref().unwrap().pilihan.idx.len()
}
#[test]
fn reporting_dihitung_disembunyikan_dan_basi() {
    let (m, mut a) = meja_lapor("rep1");
    let o = a.lp.atur.as_mut().unwrap();
    assert_eq!((o.batas, o.grup, o.kadar.as_str()), (Batas::Topo, Kelompok::Bench, "AU"));
    o.cutoff = "0, 1".into();
    a.pilih = "bm.rep.2".into();
    a.jalankan_reporting(true);
    m.selesai(&mut a);
    m.selesai(&mut a);
    let h = a.lp.hasil.as_ref().expect(&a.lp.galat).h.clone();
    // 48 blok di bawah topografi, 500 m³ × 2,5
    let t = bm_core::reporting::total(&h.baris[0]);
    assert_eq!((h.n, t.n, t.ton), ([48, 72], 48, 48.0 * 1250.0));
    assert!(h.baris[0].keys().all(|k| matches!(k, Grup::Bench(_))) && h.baris[0].len() == 2);
    assert_eq!((a.pilih.as_str(), tampil_blok(&a)), ("bm.rep.3", 48));
    assert_eq!(a.basi()[0], false);
    // setelan yang berubah menandai hasilnya basi, bukan menghapusnya
    a.lp.atur.as_mut().unwrap().z0 = "105".into();
    assert!(a.basi()[0]);
    a.tampilkan_terlapor(false);
    m.selesai(&mut a);
    assert_eq!(tampil_blok(&a), 72);
    // galat disebut, hasil lama tetap ada
    a.lp.atur.as_mut().unwrap().kadar = "TIDAK".into();
    a.jalankan_reporting(false);
    m.selesai(&mut a);
    assert!(!a.lp.galat.is_empty() && a.lp.hasil.is_some());
    // metode tonase, dan block model lain: setelan dan hasil lama tidak terbawa
    a.lp.atur = None;
    a.siapkan_lapor();
    a.jalankan_metode();
    m.selesai(&mut a);
    assert!(a.lp.metode.as_ref().unwrap().h.gcex.is_some());
    a.jalankan_reporting(true);
    m.selesai(&mut a);
    impor(&m, &mut a, csv(&m, "b.csv", 0.0));
    a.siapkan_lapor();
    m.selesai(&mut a);
    assert!(a.lp.hasil.is_none() && a.v.atur.topeng.is_none() && !a.lp.hanya);
    assert_eq!(tampil_blok(&a), 72);
}
#[test]
fn batas_permukaan_menyaring_blok_dan_ikut_tersimpan() {
    let (m, mut a) = meja_lapor("tpb");
    a.v.atur.f_attr = String::new();
    for (t, n) in [("bawah", 24), ("pit", 24), ("", 72)] {
        a.setel_batas_blok(t);
        m.selesai(&mut a);
        m.selesai(&mut a);
        assert_eq!(tampil_blok(&a), n, "{t}");
    }
    a.setel_batas_blok("pit");
    m.selesai(&mut a);
    m.selesai(&mut a);
    let z: Vec<f64> = a.v.hasil.as_ref().unwrap().pilihan.idx.iter().map(|&i| a.v.model().unwrap().z[i as usize]).collect();
    assert!(z.iter().all(|z| *z == 107.5));
    // bekerja bersama blok terlapor: RL 105 ke atas di dalam laporan, di antara topo & pit
    let o = a.lp.atur.as_mut().unwrap();
    (o.batas, o.z1) = (Batas::Tidak, "105".into());
    a.jalankan_reporting(true);
    m.selesai(&mut a);
    m.selesai(&mut a);
    assert_eq!(tampil_blok(&a), 0);
    a.tampilkan_terlapor(false);
    a.catat_tampilan();
    let f = m.d.join("x.prj");
    a.simpan_prj(f.clone(), None);
    m.selesai(&mut a);
    let mut b = m.app("Sari");
    b.buka_berkas(f);
    m.selesai(&mut b);
    m.selesai(&mut b);
    assert_eq!((b.batas_blok(), tampil_blok(&b)), ("pit", 24));
    // pit diganti: batasnya dihitung ulang
    b.impor_garis(Peran::Pit, true, vec![str_rata(&m, "pit2.str", 500_000.0, 101.0)]);
    m.selesai(&mut b);
    m.selesai(&mut b);
    assert_eq!(tampil_blok(&b), 48);
}
#[test]
fn topo_pit_digabung_diekspor_tersimpan_dan_dihapus() {
    let (m, mut a) = meja_lapor("tp");
    a.gabungkan();
    m.selesai(&mut a);
    m.selesai(&mut a);
    assert!(!a.lp.pesan_tp.1, "{}", a.lp.pesan_tp.0);
    assert_eq!((a.sp.atur.topo, a.sp.atur.pit, a.sp.ruj.muka.len()), (false, false, 1));
    let l: Vec<String> = a.legenda_lapis().into_iter().map(|l| l.0).collect();
    assert!(l.contains(&"Desain pit (gabungan)".to_string()) && l.contains(&"Garis jenjang pit".to_string()), "{l:?}");
    let ruas = a.sp.potongan.ruas.len();
    assert!(ruas > 0);
    a.setel_garis_gabungan(false);
    m.selesai(&mut a);
    assert_eq!(a.sp.potongan.ruas.len(), 0);
    // digabung lagi: satu permukaan saja, setelannya tetap
    a.sp.ruj.muka[0].op = 0.5;
    a.gabungkan();
    m.selesai(&mut a);
    assert_eq!((a.sp.ruj.muka.len(), a.sp.ruj.muka[0].op), (1, 0.5));
    let f = m.d.join("x.prj");
    a.catat_tampilan();
    a.simpan_prj(f.clone(), None);
    m.selesai(&mut a);
    let mut b = m.app("Sari");
    b.buka_berkas(f);
    m.selesai(&mut b);
    m.selesai(&mut b);
    let ket = |a: &App| a.simpul().iter().find_map(|s| s.cari("sp.tp").map(|s| s.ket.clone())).unwrap();
    assert!(ket(&b).ends_with(" segitiga"), "{}", ket(&b));
    b.impor_garis(Peran::Pit, true, vec![str_rata(&m, "pit2.str", 500_000.0, 101.0)]);
    m.selesai(&mut b);
    m.selesai(&mut b);
    assert_eq!(ket(&b), "usang");
    b.dialog = None;
    b.tanya_hapus_gabungan();
    setuju(&mut b);
    assert!(b.sp.ruj.muka.is_empty());
}
#[test]
fn survei_diimpor_untuk_progres_dan_pilihan_bergeser_saat_permukaan_dihapus() {
    let (m, mut a) = meja_lapor("prog");
    for (n, z, s) in [("juni.str", 111.0, Slot::Atas), ("juli.str", 106.0, Slot::Bawah), ("fase.str", 104.0, Slot::Pit)] {
        a.impor_survei(s, str_rata(&m, n, 500_000.0, z));
        m.selesai(&mut a);
    }
    assert_eq!((a.lp.prog.atas, a.lp.prog.bawah, a.lp.prog.pit.clone()), (Some(Asal::Muka(0)), Some(Asal::Muka(1)), vec![Asal::Muka(2)]));
    a.lp.prog.topo_mode = true;
    a.jalankan_progres();
    m.selesai(&mut a);
    let n = |a: &App| a.lp.pit.as_ref().expect(&a.lp.galat).h.baris.iter().map(|b| b.1.n[0]).collect::<Vec<_>>();
    assert_eq!(n(&a), [24]);
    // survei yang sama diimpor lagi mengganti yang lama
    a.impor_survei(Slot::Atas, str_rata(&m, "juni.str", 500_000.0, 118.0));
    m.selesai(&mut a);
    assert_eq!(a.sp.ruj.muka.len(), 3);
    assert!(a.basi()[2]);
    a.jalankan_progres();
    m.selesai(&mut a);
    assert_eq!(n(&a), [48]);
    a.lp.atur.as_mut().unwrap().dtm = vec![(0, false), (2, true)];
    a.lp.atur.as_mut().unwrap().domain = Domain::Solid(0);
    a.tanya_hapus_rujukan(crate::ui_spasial::Jenis::Muka, 0);
    setuju(&mut a);
    let o = a.lp.atur.as_ref().unwrap();
    assert_eq!((a.lp.prog.atas, a.lp.prog.bawah, a.lp.prog.pit.clone(), o.dtm.clone(), o.domain.clone()), (None, Some(Asal::Muka(0)), vec![Asal::Muka(1)], vec![(1, true)], Domain::Semua));
    a.lp.atur.as_mut().unwrap().dtm.clear();
    // per pit: fase 104 lalu pit aktif 105
    a.lp.prog.topo_mode = false;
    a.lp.prog.topo = Some(Asal::Topo);
    a.lp.prog.pit.push(Asal::Pit);
    a.jalankan_progres();
    m.selesai(&mut a);
    assert_eq!(n(&a), [24, 24]);
}
#[test]
fn ringkasan_per_rl_dari_model_dan_dari_file() {
    let (m, mut a) = meja_lapor("rl");
    // daftar Elemen laporan kosong: memakai atribut yang tampil
    let b = a.v.model().unwrap().clone();
    a.v.atur.setel_centang(&b, vec![]);
    assert_eq!(a.elemen_rl(), ["AU"]);
    a.lp.rl.as_mut().unwrap().tinggi = 5.0;
    a.lp.rl.as_mut().unwrap().acuan = 100.0;
    a.jalankan_ringkas();
    m.selesai(&mut a);
    let h = a.lp.ringkas.as_ref().expect(&a.lp.galat).h.clone();
    assert_eq!((h.baris.len(), h.total.n, h.total.ton, h.berkas), (3, 72, 90_000.0, false));
    a.lp.rl.as_mut().unwrap().topo = true;
    assert!(a.basi()[3]);
    a.jalankan_ringkas();
    m.selesai(&mut a);
    assert_eq!(a.lp.ringkas.as_ref().unwrap().h.total.n, 48);

    // .mdl yang dimuat sebagian: dihitung dari filenya, dan bisa dibatalkan
    use base64::Engine;
    use std::io::Read;
    let mut t = String::new();
    flate2::read::GzDecoder::new(&include_bytes!("../../data/reporting/lapor_k.json.gz")[..]).read_to_string(&mut t).unwrap();
    let k: serde_json::Value = serde_json::from_str(&t).unwrap();
    let f = m.d.join("fiktif.mdl");
    fs::write(&f, base64::engine::general_purpose::STANDARD.decode(k["d"]["mdl"].as_str().unwrap()).unwrap()).unwrap();
    let mut b = m.app("Sari");
    impor(&m, &mut b, f.clone());
    let penuh = b.v.model().unwrap().n;
    std::sync::Arc::make_mut(&mut b.v.blok.as_mut().unwrap().m).mdl["flt"] = "RL 100 – 105".into();
    b.siapkan_lapor();
    b.jalankan_ringkas();
    m.selesai(&mut b);
    let h = b.lp.ringkas.as_ref().expect(&b.lp.galat).h.clone();
    assert_eq!((h.berkas, h.n), (true, penuh));
    b.lp.ringkas = None;
    fs::remove_file(&f).unwrap();
    b.jalankan_ringkas();
    m.selesai(&mut b);
    assert!(b.lp.ringkas.is_none() && !b.lp.galat.is_empty() && b.lp.jalan.is_none());
}
#[test]
fn semua_panel_reporting_terlukis() {
    let (m, mut a) = meja_lapor("lukis7");
    let node = ["sp.tp", "bm", "bm.rep", "bm.rep.1", "bm.rep.2", "bm.rep.3", "bm.rep.m", "rep.x", "bm.rl"];
    let semua = |a: &mut App| {
        for id in node {
            a.pilih = id.into();
            lukis(a, &m.ctx, 1480.0, 900.0);
            lukis(a, &m.ctx, 800.0, 500.0);
        }
    };
    semua(&mut a);
    a.gabungkan();
    m.selesai(&mut a);
    a.jalankan_reporting(true);
    m.selesai(&mut a);
    a.jalankan_metode();
    m.selesai(&mut a);
    a.lp.prog.pit = vec![Asal::Pit];
    a.lp.prog.topo = Some(Asal::Topo);
    a.jalankan_progres();
    m.selesai(&mut a);
    a.jalankan_ringkas();
    m.selesai(&mut a);
    assert!(a.lp.hasil.is_some() && a.lp.metode.is_some() && a.lp.pit.is_some() && a.lp.ringkas.is_some(), "{}", a.lp.galat);
    let o = a.lp.atur.as_mut().unwrap();
    (o.grup, o.proporsi, o.batas) = (Kelompok::Kategori, true, Batas::Pit);
    (o.domain, o.f_attr) = (Domain::Kategori("DOMAIN".into()), "AU".into());
    o.dtm.push((0, true));
    a.lp.prog.topo_mode = true;
    a.v.legenda_kecil = true;
    semua(&mut a);
    a.lepas_blok();
    semua(&mut a);
    let tsv = include_str!("../../data/inventaris/tahap.tsv");
    for id in ["bm.rep", "bm.rep.1", "bm.rep.2", "bm.rep.3", "bm.rl", "rep.x", "sp.tp"] {
        assert!(tsv.lines().any(|l| l.starts_with(&format!("node\t{id}\t"))), "{id}");
    }
}
/// Aturan di tepat batasnya: titik pusat blok yang persis di permukaan ikut, dan DTM yang bertumpuk dinilai dari permukaan terluarnya.
#[test]
fn blok_tepat_di_permukaan_dan_dtm_bertumpuk() {
    let (m, mut a) = meja_lapor("tepat");
    a.impor_garis(Peran::Topo, true, vec![str_rata(&m, "t.str", 500_000.0, 107.5)]);
    m.selesai(&mut a);
    a.jalankan_reporting(false);
    m.selesai(&mut a);
    let n = |a: &App| a.lp.hasil.as_ref().expect(&a.lp.galat).h.n[0];
    assert_eq!(n(&a), 48);
    let kotak = |z: f64| [[499_000.0, 8_999_000.0, z], [502_000.0, 8_999_000.0, z], [499_000.0, 9_003_000.0, z], [502_000.0, 9_003_000.0, z]];
    let dtm = bm_core::mesh::Mesh { nama: "lipat".into(), v: [kotak(105.0), kotak(110.0)].concat(), t: vec![[0, 1, 2], [1, 3, 2], [4, 5, 6], [5, 7, 6]], ..Default::default() };
    a.sp.ruj.muka.push(bm_core::rujukan::Muka::baru(dtm, true, 0));
    a.rujukan_berubah();
    a.lp.atur.as_mut().unwrap().batas = Batas::Tidak;
    for (atas, harap) in [(false, 48), (true, 48)] {
        a.lp.atur.as_mut().unwrap().dtm = vec![(0, atas)];
        a.jalankan_reporting(false);
        m.selesai(&mut a);
        assert_eq!(n(&a), harap, "di atas: {atas}");
    }
}

// ---------- temuan pemeriksa tahap 7 ----------
#[test]
fn lapor_batas_dihitung_lagi_sesudah_ganti_project() {
    let (m, mut a) = meja_lapor("tj1");
    a.setel_batas_blok("pit");
    a.catat_tampilan();
    let f = m.d.join("x.prj");
    a.simpan_prj(f.clone(), None);
    m.selesai(&mut a);
    a.setel_batas_blok("bawah");
    a.perbarui_lapor();
    assert!(a.lp.menunggu_batas());
    // project dibuka selagi batas masih dihitung
    let mut p = a.proyek.clone().unwrap();
    std::sync::Arc::make_mut(&mut p.work)["bxui"]["tpB"] = "bawah".into();
    a.mulai(p, None);
    m.selesai(&mut a);
    m.selesai(&mut a);
    assert!(a.v.model().is_some());
    let z: std::collections::BTreeSet<String> = a.v.hasil.as_ref().unwrap().pilihan.idx.iter().map(|&i| format!("{}", a.v.model().unwrap().z[i as usize])).collect();
    assert!(!a.lp.menunggu_batas(), "macet: pilihan {:?} RL tampil {z:?}", a.batas_blok());
}
#[test]
fn lapor_gabung_jalan_lagi_sesudah_ganti_project() {
    let (m, mut a) = meja_lapor("tj2");
    a.gabungkan();
    let p = a.proyek.clone().unwrap();
    a.mulai(p, None);
    m.selesai(&mut a);
    m.selesai(&mut a);
    a.siapkan_lapor();
    a.gabungkan();
    m.selesai(&mut a);
    assert_eq!(a.sp.ruj.muka.len(), 1, "gabung_jalan {}", a.lp.gabung_jalan);
}
#[test]
fn lapor_hitung_jalan_lagi_sesudah_impor_ulang() {
    let (m, mut a) = meja_lapor("tj3b");
    a.buka_berkas(csv(&m, "a.csv", 0.0));
    m.selesai(&mut a);
    a.jalankan_reporting(false);
    let hitungan = a.kerja.tunggu(); // hitungan lama belum sampai ke jendela
    a.jalankan_impor();
    m.selesai(&mut a);
    hitungan(&mut a);
    a.pilih = "bm.rep.2".into();
    m.selesai(&mut a);
    a.siapkan_lapor();
    assert!(a.lp.jalan.is_none());
}
#[test]
fn lapor_poligon_lepas_saat_string_dihapus() {
    let (m, mut a) = meja_lapor("tj4");
    let s = |n: &str, x0: f64, w: f64| {
        let t = format!("fiktif,1-Jan-26,,\n0, 0.000, 0.000, 0.000,\n1, 9000000.0, {x0}, 100.0,\n1, 9000000.0, {}, 100.0,\n1, 9000040.0, {}, 100.0,\n1, 9000040.0, {x0}, 100.0,\n1, 9000000.0, {x0}, 100.0,\n0, 0.000, 0.000, 0.000,\n0, 0.000, 0.000, 0.000,END\n", x0 + w, x0 + w);
        berkas(&m, n, t.as_bytes())
    };
    a.impor_tali(vec![s("blokA.str", 500_000.0, 10.0)]);
    m.selesai(&mut a);
    a.impor_tali(vec![s("blokB.str", 500_000.0, 40.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    a.lp.atur.as_mut().unwrap().poligon = "st:0:*".into();
    a.lp.atur.as_mut().unwrap().batas = Batas::Tidak;
    a.jalankan_reporting(false);
    m.selesai(&mut a);
    let n0 = a.lp.hasil.as_ref().expect(&a.lp.galat).h.n[0];
    a.tanya_hapus_rujukan(crate::ui_spasial::Jenis::Tali, 0);
    setuju(&mut a);
    a.pilih = "bm.rep.2".into();
    m.selesai(&mut a);
    let basi = a.basi()[0];
    let pol = a.lp.atur.as_ref().unwrap().poligon.clone();
    a.jalankan_reporting(false);
    m.selesai(&mut a);
    assert!(basi, "hasil lama harus ditandai basi");
    assert_eq!((n0, pol.as_str()), (12, ""));
    assert_eq!(a.lp.hasil.as_ref().unwrap().h.n[0], a.v.model().unwrap().n);
}
#[test]
fn lapor_kosong_di_project_lain() {
    let (m, mut a) = meja_lapor("tj5");
    a.lp.prog.pit = vec![Asal::Pit];
    a.lp.prog.topo = Some(Asal::Topo);
    a.jalankan_progres();
    a.jalankan_reporting(false);
    m.selesai(&mut a);
    a.lp.jalan = None;
    a.jalankan_progres();
    m.selesai(&mut a);
    let ada = a.lp.pit.is_some();
    let mut p = a.proyek.clone().unwrap();
    p.nama = "LAIN".into();
    a.mulai(p, None);
    m.selesai(&mut a);
    let ket = a.simpul().iter().find_map(|s| s.cari("rep.x").map(|s| s.ket.clone())).unwrap_or_default();
    assert!(ada);
    assert!(ket.is_empty() || ket == "0 pit", "{ket}");
    assert!(a.lp.pit.is_none() && a.lp.hasil.is_none());
}
#[test]
fn lapor_terlapor_lepas_saat_model_diimpor_ulang() {
    let (m, mut a) = meja_lapor("tj6");
    a.jalankan_reporting(true);
    m.selesai(&mut a);
    m.selesai(&mut a);
    let n0 = tampil_blok(&a);
    // model revisi senama: baris terbalik, jumlah blok sama
    let t = fs::read_to_string(m.d.join("a.csv")).unwrap();
    let mut l: Vec<&str> = t.lines().collect();
    l[1..].reverse();
    fs::write(m.d.join("a.csv"), l.join("\n") + "\n").unwrap();
    impor(&m, &mut a, m.d.join("a.csv"));
    m.selesai(&mut a);
    a.siapkan_lapor();
    let mo = a.v.model().unwrap().clone();
    let z: Vec<f64> = a.v.hasil.as_ref().unwrap().pilihan.idx.iter().map(|&i| mo.z[i as usize]).collect();
    let salah = z.iter().filter(|z| **z > 112.0).count();
    assert!(n0 > 0 && !a.lp.hanya && a.lp.terlapor.is_none());
    assert_eq!((z.len(), salah > 0), (mo.n, true));
}
#[test]
fn lapor_rl_dari_berkas_tanpa_atribut_kalkulasi() {
    use base64::Engine;
    use std::io::Read;
    let m = Meja::baru("tj7");
    let mut t = String::new();
    flate2::read::GzDecoder::new(&include_bytes!("../../data/reporting/lapor_k.json.gz")[..]).read_to_string(&mut t).unwrap();
    let k: serde_json::Value = serde_json::from_str(&t).unwrap();
    let f = m.d.join("fiktif.mdl");
    fs::write(&f, base64::engine::general_purpose::STANDARD.decode(k["d"]["mdl"].as_str().unwrap()).unwrap()).unwrap();
    let mut b = m.app("Sari");
    impor(&m, &mut b, f.clone());
    {
        let mm = std::sync::Arc::make_mut(&mut b.v.blok.as_mut().unwrap().m);
        mm.mdl["flt"] = "RL 100 – 105".into();
        let v = mm.num.values().next().unwrap().clone();
        mm.num.insert("AUEQ".into(), v);
    }
    let mo = b.v.model().unwrap().clone();
    let mut l = b.elemen_rl();
    l.push("auf".into());
    b.v.atur.setel_centang(&mo, l);
    b.siapkan_lapor();
    b.jalankan_ringkas();
    m.selesai(&mut b);
    assert!(b.lp.galat.is_empty(), "{}", b.lp.galat);
    assert!(b.lp.ringkas.is_some() && !b.elemen_rl().is_empty() && !b.elemen_rl().contains(&"auf".to_string()));
}
#[test]
fn dig_menunggu_batas_permukaan() {
    use bm_core::projdb;
    let (m, mut a) = meja_flitch("tj8");
    let id = digit(&m, &mut a, "HG", &[[10.0, 0.0], [30.0, 0.0], [30.0, 20.0], [10.0, 20.0]]);
    a.impor_garis(Peran::Topo, false, vec![str_rata(&m, "topo.str", 500_000.0, 106.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    let f = m.d.join("Folder Db");
    fs::create_dir_all(&f).unwrap();
    a.sambungkan(bm_core::folder::Folder::baru(&f, a.saya(), std::sync::Arc::new(bm_core::waktu::sekarang)), 0, true);
    m.selesai(&mut a);
    a.dialog = None;
    tunggu_simpan(&m, &mut a);
    let isi = || rusqlite::Connection::open(f.join(projdb::NAMA)).unwrap().query_row("SELECT ton FROM digblock", [], |r| r.get::<_, f64>(0)).unwrap();
    let awal = isi();
    a.dig.s.lolos_saja = true;
    a.dig_berubah();
    m.selesai(&mut a);
    a.setel_batas_blok("bawah");
    a.perbarui_lapor();
    a.perbarui_dig();
    assert!(a.lp.menunggu_batas() && !a.dig.menghitung(), "tonase tidak boleh dihitung dengan saringan lama");
    assert!(a.tolak_selagi_menyaring(), "ekspor dig block menunggu");
    a.dialog = None;
    m.selesai(&mut a);
    tunggu_simpan(&m, &mut a);
    assert!(awal > 0.0);
    assert_eq!((isi(), ton(&a, &id)), (0.0, 0.0));
}

// ---------------------------------------------------------------- Solid Vein Aktual
/// Titik lapangan → poligon vein lewat klik di plan flitch kerja
fn digit_urat(m: &Meja, a: &mut App, p: &[[f64; 2]]) {
    a.digit_vein();
    m.selesai(a);
    assert!(a.dig.digit.as_ref().is_some_and(|d| d.vein.is_some()));
    for q in p {
        let q = di(a, q[0], q[1]);
        assert!(a.klik_dig(q, false, false));
    }
    a.digit_selesai(true);
    m.selesai(a);
}
/// Satu periode, satu poligon 20 × 20 m di flitch 110–105, solid sudah dibangun: 2000 m³
fn meja_urat(nama: &str) -> (Meja, App) {
    let (m, mut a) = meja_flitch(nama);
    a.tambah_periode();
    m.selesai(&mut a);
    a.atur_flitch_vein(1, 110.0);
    a.atur_flitch_vein(2, 105.0);
    digit_urat(&m, &mut a, &K1);
    a.bangun_vein();
    m.selesai(&mut a);
    (m, a)
}
fn hasil_urat(a: &App) -> &bm_core::vein::Hasil {
    a.sv.d.per().unwrap().hasil.as_ref().expect("solid belum dibangun")
}
fn terdaftar(a: &App) -> Vec<(String, bool)> {
    a.sp.ruj.muka.iter().filter(|m| m.lain.contains_key("sv")).map(|m| (m.m.nama.clone(), m.tampak)).collect()
}
fn str_kubus(m: &Meja, nama: &str, k: [f64; 6]) -> PathBuf {
    let mut t = String::new();
    for z in [k[4], k[5]] {
        for (x, y) in [(k[0], k[2]), (k[1], k[2]), (k[1], k[3]), (k[0], k[3])] {
            t += &format!("v {} {} {z}\n", 500_000.0 + x, 9_000_000.0 + y);
        }
    }
    for f in ["1 3 2", "1 4 3", "5 6 7", "5 7 8", "1 2 6", "1 6 5", "2 3 7", "2 7 6", "3 4 8", "3 8 7", "4 1 5", "4 5 8"] {
        t += &format!("f {f}\n");
    }
    berkas(m, nama, t.as_bytes())
}
#[test]
fn vein_digit_bangun_dan_terdaftar() {
    let (m, mut a) = meja_urat("sv1");
    let p = a.sv.d.per().unwrap();
    assert_eq!((p.poligon.len(), p.poligon[0].label().to_string(), p.poligon[0].b), (1, "V1".into(), [110.0, 105.0]));
    let l = (K1[1][0] - K1[0][0]).abs() * (K1[2][1] - K1[1][1]).abs();
    let v = hasil_urat(&a).volume();
    assert!((v / (l * 5.0) - 1.0).abs() < 0.01, "{v} vs {}", l * 5.0);
    assert_eq!(terdaftar(&a), [("Vein aktual Periode 1 #1".to_string(), true)]);
    assert!(!a.sv.d.per().unwrap().basi);
    // solid ikut proses simpan → buka dan geometrinya tersusun lagi tanpa diminta
    let k = a.sv.d.per().unwrap().id.clone();
    a.nama_periode(&k, "Nov W1");
    assert_eq!(terdaftar(&a)[0].0, "Vein aktual Nov W1 #1");
    a.tampilkan_vein(false);
    assert!(!terdaftar(&a)[0].1);
    a.tampilkan_vein(true);
    a.sv.d.per_mut().unwrap().par.daftar = false;
    a.daftar_vein_berubah();
    m.selesai(&mut a);
    assert!(terdaftar(&a).is_empty());
    a.lihat_vein();
    m.selesai(&mut a);
    assert_eq!(a.sv.muka().len(), 1, "solid tak terdaftar tetap tampil di 3D");
}
#[test]
fn vein_tersimpan_dan_terbuka_lagi() {
    let (m, mut a) = meja_urat("sv2");
    a.sv.d.per_mut().unwrap().dari = "2026-11-02".into();
    a.vein_berubah();
    let v = a.sv.d.ke();
    let f = m.d.join("urat.prj");
    a.simpan_prj(f.clone(), None);
    m.selesai(&mut a);
    let mut b = m.app("Budi");
    b.buka_berkas(f);
    m.selesai(&mut b);
    b.dialog = None;
    assert_eq!(b.sv.d.ke(), v);
    assert!(!b.sv.d.per().unwrap().basi);
    assert_eq!(terdaftar(&b).len(), 1, "solid terdaftar tersusun ulang di latar");
    // project tanpa solid di wireframe geologi: didaftarkan ulang dari poligonnya
    b.sp.ruj.muka.retain(|m| !m.lain.contains_key("sv"));
    b.rujukan_berubah();
    let g = m.d.join("tanpa.prj");
    b.simpan_prj(g.clone(), None);
    m.selesai(&mut b);
    let mut c = m.app("Budi");
    c.buka_berkas(g);
    m.selesai(&mut c);
    c.dialog = None;
    assert_eq!(terdaftar(&c), [("Vein aktual Periode 1 #1".to_string(), true)]);
    // block model dihapus: poligon tetap di isi project
    let sisa = b.sisa_tambang().unwrap();
    assert_eq!(sisa["sv"]["per"].as_array().map(Vec::len), Some(1));
}
#[test]
fn vein_basi_sampai_masukannya_kembali() {
    let (m, mut a) = meja_urat("sv3");
    let x = a.sv.d.per().unwrap().poligon[0].id.clone();
    a.edit_vein(&x);
    m.selesai(&mut a);
    let (p, q) = (di(&a, K1[2][0], K1[2][1]), di(&a, K1[2][0] + 4.0, K1[2][1] + 4.0));
    assert!(a.edit_tekan(p));
    a.edit_geser(q);
    a.edit_lepas();
    let lama = a.sv.d.per().unwrap().poligon[0].p.clone();
    a.edit_batal();
    m.selesai(&mut a);
    assert_eq!(a.sv.d.per().unwrap().poligon[0].p, lama);
    assert!(!a.sv.d.per().unwrap().basi);
    a.edit_vein(&x);
    m.selesai(&mut a);
    assert!(a.edit_tekan(p));
    a.edit_geser(q);
    a.edit_lepas();
    a.edit_selesai();
    m.selesai(&mut a);
    assert!(a.sv.d.per().unwrap().basi && a.sv.d.per().unwrap().poligon[0].p != lama);
    a.sv.d.per_mut().unwrap().poligon[0].p = lama;
    a.vein_berubah();
    assert!(!a.sv.d.per().unwrap().basi, "bentuk kembali seperti saat dibangun");
    // titik atap baru juga menandai solid lama
    a.sv.d.saring.z = [Some(0.0), Some(1.0)];
    let f = berkas(&m, "atap_110_105.csv", b"ID,X,Y,Z,KODE\n1,500012,9000002,111,A\n2,500025,9000003,111.5,A\n3,500018,9000015,110.5,A\n");
    a.impor_titik_vein(vec![f]);
    m.selesai(&mut a);
    assert_eq!(a.sv.d.titik.len(), 3);
    assert!(a.sv.d.per().unwrap().basi);
}
#[test]
fn vein_impor_titik_membuka_flitchnya() {
    let (m, mut a) = meja_flitch("sv4");
    a.tambah_periode();
    let f = berkas(&m, "atap_115_110.csv", b"ID,X,Y,Z,KODE\n1,500012,9000002,114,A\n2,500016,9000002,114.5,A\n3,500016,9000006,115.5,A\n4,500012,9000006,115,A\n");
    let g = berkas(&m, "lain.csv", b"ID,X,Y,Z,KODE\n1,500012,9000002,114,A\n");
    a.impor_titik_vein(vec![f, g]);
    m.selesai(&mut a);
    assert_eq!((a.flitch_vein(), a.flitch_vein_tampil(), a.bangku()), ([115.0, 110.0], true, [110.0, 105.0]));
    assert!(!a.sv.pesan_titik[0].1 && a.sv.pesan_titik[1].1, "{:?}", a.sv.pesan_titik);
    a.garis_luar_vein();
    m.selesai(&mut a);
    let p = a.sv.d.per().unwrap();
    assert_eq!((p.poligon.len(), p.poligon[0].sumber.as_str(), p.poligon[0].luas().round()), (1, "auto", 16.0));
    // mengulang meminta izin dan tidak menggandakan
    a.garis_luar_vein();
    setuju(&mut a);
    assert_eq!(a.sv.d.per().unwrap().poligon.len(), 1);
    // digit menempel ke titik atap
    a.digit_vein();
    m.selesai(&mut a);
    let q = di(&a, 12.0, 2.0) + egui::vec2(5.0, 3.0);
    let t = a.tempel_atap_vein(q).expect("titik atap dalam 9 poin");
    assert!((t[0] - 500_012.0).abs() < 1e-6 && (t[1] - 9_000_002.0).abs() < 1e-6);
}
#[test]
fn vein_pindah_flitch_membatalkan_digit() {
    let (m, mut a) = meja_urat("sv5");
    a.digit_vein();
    m.selesai(&mut a);
    let q = di(&a, 2.0, 2.0);
    a.klik_dig(q, false, false);
    a.buka_flitch_vein([115.0, 110.0]);
    m.selesai(&mut a);
    assert!(a.dig.digit.is_none() && a.sv.d.per().unwrap().poligon.len() == 1);
    // periode baru: digit lama tidak boleh jatuh ke periode ini
    a.digit_vein();
    a.tambah_periode();
    m.selesai(&mut a);
    assert!(a.dig.digit.is_none(), "digit milik periode sebelumnya");
}
#[test]
fn vein_report_dan_layar() {
    let (m, mut a) = meja_urat("sv6");
    let k = a.sv.d.per().unwrap().id.clone();
    for s in ["", ".pts", ".poly", ".par", ".res", ".lv.110.000", ".isl.1"] {
        a.pilih = format!("sv.p.{k}{s}");
        m.selesai(&mut a);
        teks_layar(&m, &mut a);
    }
    a.pilih = format!("sv.p.{k}.rep");
    a.sv.cuts = "0, 1".into();
    m.selesai(&mut a);
    let r = a.sv.rep.as_ref().unwrap().1.clone();
    // 4 blok 10 × 10 × 5 titik pusatnya di dalam 20 × 20 × 5
    assert_eq!((r.semua.n, r.semua.vol, r.semua.ton, r.cutoff.len()), (4, 2000.0, 5000.0, 2));
    let t: String = teks_layar(&m, &mut a).chars().filter(|c| c.is_alphanumeric()).collect();
    assert!(t.contains("4blokdidalamsolid") && t.contains("PERFLITCHRL"), "{t}");
}
#[test]
fn vein_rekonsiliasi_kubus() {
    let (m, mut a) = meja_urat("sv7");
    a.atur_berubah();
    let f = str_kubus(&m, "ore.obj", [20.0, 40.0, 0.0, 20.0, 105.0, 110.0]);
    a.impor_model(false, vec![f]);
    m.selesai(&mut a);
    a.dialog = None;
    let n: Vec<String> = a.model_vein().iter().map(|m| m.nama.clone()).collect();
    assert_eq!(n.len(), 1, "solid vein sendiri tidak ditawarkan");
    let p = a.sv.d.per_mut().unwrap();
    (p.rek.model, p.rek.lebar) = (n, 3.0);
    a.vein_berubah();
    a.hitung_rek();
    m.selesai(&mut a);
    let r = a.sv.d.per().unwrap().hasil_rek.clone().unwrap_or_else(|| panic!("{}", a.sv.rek_galat));
    // aktual x 10–30, model x 20–40, zona 3 m: tergali 1000, dilusi 1000, hilang 300
    for (q, v) in r.bagian.iter().zip([1000.0, 1000.0, 300.0]) {
        assert!((q.vol - v).abs() < 0.5, "{} vs {v}", q.vol);
    }
    assert!(a.rek_kini().is_some());
    a.sv.d.per_mut().unwrap().rek.lebar = 5.0;
    a.vein_berubah();
    assert!(a.rek_kini().is_none(), "zona berubah: hasil lama tidak digambar");
}
#[test]
fn vein_hapus_periode_melepas_solidnya() {
    let (m, mut a) = meja_urat("sv8");
    let k = a.sv.d.per().unwrap().id.clone();
    a.tanya_hapus_periode(&k);
    assert_eq!(a.sv.d.periode.len(), 1);
    setuju(&mut a);
    m.selesai(&mut a);
    assert!(a.sv.d.periode.is_empty() && terdaftar(&a).is_empty());
}

// ---------- tahap 9: pohon, pop-up, layer, bahasa, demo ----------
/// Satu bingkai dengan kejadian tertentu; hasilnya semua teks yang terlukis beserta letaknya.
fn bingkai(a: &mut App, ctx: &egui::Context, ev: Vec<egui::Event>) -> Vec<(String, egui::Rect)> {
    let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1480.0, 900.0))), events: ev, ..Default::default() };
    let mut o = ctx.run_ui(raw, |ui| a.lukis(ui));
    o.textures_delta.clear();
    fn kumpul(s: &egui::Shape, o: &mut Vec<(String, egui::Rect)>) {
        match s {
            egui::Shape::Text(t) => o.push((t.galley.text().into(), egui::Rect::from_min_size(t.pos, t.galley.size()))),
            egui::Shape::Vec(l) => l.iter().for_each(|s| kumpul(s, o)),
            _ => {}
        }
    }
    let mut l = vec![];
    o.shapes.iter().for_each(|s| kumpul(&s.shape, &mut l));
    l
}
fn teks(a: &mut App, ctx: &egui::Context) -> Vec<(String, egui::Rect)> {
    bingkai(a, ctx, vec![]);
    bingkai(a, ctx, vec![])
}
fn ada(l: &[(String, egui::Rect)], t: &str) -> bool {
    l.iter().any(|x| x.0 == t)
}
fn klik_teks(a: &mut App, ctx: &egui::Context, t: &str) {
    let l = teks(a, ctx);
    let p = l.iter().find(|x| x.0 == t).unwrap_or_else(|| panic!("\"{t}\" tidak terlihat: {:?}", l.iter().map(|x| &x.0).collect::<Vec<_>>())).1.center();
    klik_di(a, ctx, p);
}
fn klik_di(a: &mut App, ctx: &egui::Context, p: egui::Pos2) {
    for ditekan in [true, false] {
        bingkai(a, ctx, vec![egui::Event::PointerMoved(p), egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: ditekan, modifiers: Default::default() }]);
    }
    bingkai(a, ctx, vec![]);
}
fn tekan(a: &mut App, ctx: &egui::Context, k: egui::Key, m: egui::Modifiers) {
    let e = |pressed| egui::Event::Key { key: k, physical_key: None, pressed, repeat: false, modifiers: m };
    bingkai(a, ctx, vec![egui::Event::ModifiersChanged(m), e(true), e(false)]);
    bingkai(a, ctx, vec![egui::Event::ModifiersChanged(Default::default())]);
}

#[test]
fn pohon_dengan_papan_tik_dan_pencarian() {
    use egui::{Key, Modifiers};
    let (m, mut a) = meja_flitch("pohon9");
    let t = |a: &mut App, k| tekan(a, &m.ctx, k, Modifiers::NONE);
    a.pilih = "proj".into();
    t(&mut a, Key::ArrowDown);
    assert_eq!(a.pilih, "proj", "pohon belum diklik: panah bukan untuk pohon");
    klik_teks(&mut a, &m.ctx, "Block Model");
    assert_eq!((a.pilih.as_str(), a.rapi.fokus), ("bm", true));
    // kiri menutup cabang, kanan membuka lalu masuk ke anak pertama, kiri kembali ke induk
    t(&mut a, Key::ArrowLeft);
    assert!(a.rapi.tutup.contains("bm"));
    t(&mut a, Key::ArrowRight);
    assert!(!a.rapi.tutup.contains("bm") && a.pilih == "bm");
    t(&mut a, Key::ArrowRight);
    let anak = a.pilih.clone();
    assert!(anak.starts_with("bm."), "{anak}");
    t(&mut a, Key::ArrowLeft);
    if a.pilih == anak {
        t(&mut a, Key::ArrowLeft); // anak itu sendiri punya cabang yang tertutup dulu
    }
    assert_eq!(a.pilih, "bm");
    t(&mut a, Key::ArrowUp);
    t(&mut a, Key::ArrowDown);
    assert_eq!(a.pilih, "bm");
    let v = a.v.tampak;
    t(&mut a, Key::Space);
    assert_eq!(a.v.tampak, !v, "Spasi = centang tampil");
    t(&mut a, Key::Space);
    tekan(&mut a, &m.ctx, Key::F10, Modifiers::SHIFT);
    assert!(ada(&teks(&mut a, &m.ctx), "Import ulang…") && egui::Popup::is_any_open(&m.ctx), "Shift+F10 membuka menu node");
    t(&mut a, Key::Escape);
    // pencarian: cocok beserta induknya, cabang yang tertutup ikut tampil, keadaan cabang tidak berubah
    a.semua_cabang(false);
    let tutup = a.rapi.tutup.clone();
    assert!(tutup.contains("dig") && !ada(&teks(&mut a, &m.ctx), "Pemeriksaan dig block"));
    a.rapi.cari = "PRESET".into();
    let l = teks(&mut a, &m.ctx);
    assert!(ada(&l, "Preset kelas kadar & tujuan") && ada(&l, "Dig Block") && !ada(&l, "Data Spasial"), "{:?}", l.iter().map(|x| &x.0).collect::<Vec<_>>());
    a.rapi.cari = "tidak ada yang begini".into();
    assert!(ada(&teks(&mut a, &m.ctx), "Tidak ada yang cocok."));
    a.rapi.cari.clear();
    assert_eq!(a.rapi.tutup, tutup);
    // keadaan cabang diingat di komputer ini
    let b = m.app("Budi");
    assert_eq!(b.rapi.tutup, tutup);
    a.semua_cabang(true);
    assert!(a.rapi.tutup.is_empty());
    // node yang dituju papan tik selalu digulir ke layar
    klik_teks(&mut a, &m.ctx, "Block Model");
    for _ in 0..60 {
        t(&mut a, Key::ArrowDown);
    }
    for _ in 0..30 {
        teks(&mut a, &m.ctx);
    }
    let baris = a.simpul().iter().find_map(|s| s.cari(&a.pilih)).unwrap().teks.clone();
    let l = teks(&mut a, &m.ctx);
    assert!(l.iter().any(|x| x.0 == baris && x.1.left() < 300.0), "\"{baris}\" ({}) tidak terlihat", a.pilih);
}

#[test]
fn status_langkah_mengikuti_pekerjaan() {
    use crate::rapi::Status::*;
    let (m, mut a) = meja_flitch("langkah9");
    let s = |a: &App, id: &str| a.status_langkah().iter().find(|x| x.0 == id).unwrap().1;
    assert_eq!((s(&a, "proj"), s(&a, "bm"), s(&a, "fl"), s(&a, "dig"), s(&a, "am"), s(&a, "wf")), (Opsional, Selesai, Selesai, Berikutnya, Belum, Opsional));
    a.dig_otomatis();
    m.selesai(&mut a);
    assert_eq!((s(&a, "dig"), s(&a, "rep")), (Selesai, Selesai));
    a.matikan_flitch();
    assert_eq!(s(&a, "fl"), Berikutnya);
    a.pilih = "bm".into();
    klik_teks(&mut a, &m.ctx, "Berikutnya ▶");
    assert_eq!(a.pilih, "ref");
    klik_teks(&mut a, &m.ctx, "◀ Sebelumnya");
    assert_eq!(a.pilih, "bm");
    // langkah terakhir ada di luar layar bila semua cabang terbuka: pohon ikut bergulir ke sana
    a.semua_cabang(true);
    let akhir = crate::pohon::AKAR.iter().find(|x| x.0 == a.status_langkah()[10].0).unwrap().1;
    a.pilih = a.status_langkah()[9].0.into();
    let di_pohon = |a: &mut App| teks(a, &m.ctx).iter().any(|x| x.0 == akhir && x.1.left() < 300.0);
    assert!(!di_pohon(&mut a), "uji ini butuh pohon yang lebih panjang dari layar");
    klik_teks(&mut a, &m.ctx, "Berikutnya ▶");
    assert!((0..30).any(|_| di_pohon(&mut a)), "\"{akhir}\" tidak terlihat di pohon");
}

#[test]
fn panel_pop_up_dan_letak_properti() {
    let (m, mut a) = meja_flitch("pop9");
    a.pilih = "dig.dest".into();
    assert!(!ada(&teks(&mut a, &m.ctx), "Panel ini tampil di jendela pop-up."));
    klik_teks(&mut a, &m.ctx, "Pop-up");
    let l = teks(&mut a, &m.ctx);
    assert!(ada(&l, "Panel ini tampil di jendela pop-up.") && ada(&l, "+ Aturan tujuan"));
    // jendela tetap terbuka saat node lain dipilih, dan memilih node lain tidak mengganti isinya
    a.pilih = "bm".into();
    let l = teks(&mut a, &m.ctx);
    assert!(ada(&l, "+ Aturan tujuan") && ada(&l, "Jumlah blok") && a.pilih == "bm");
    let b = m.app("Budi");
    assert!(b.rapi.pop("dig.dest") && b.rapi.pop("reg") && !b.rapi.pop("bm"), "pilihan diingat; register pop-up bawaan");
    a.pilih = "dig.dest".into();
    klik_teks(&mut a, &m.ctx, "Kembalikan ke panel");
    let l = teks(&mut a, &m.ctx);
    assert!(a.rapi.buka.is_empty() && ada(&l, "+ Aturan tujuan") && !ada(&l, "Panel ini tampil di jendela pop-up."));
    // register: isi jendela mengikuti flitch yang dipilih
    a.pilih = "reg".into();
    teks(&mut a, &m.ctx);
    assert_eq!(a.rapi.buka, [("reg".to_string(), "reg".to_string())]);
    for p in [crate::rapi::Posisi::Kiri, crate::rapi::Posisi::Lepas, crate::rapi::Posisi::Kanan] {
        a.rapi.posisi = p;
        a.simpan_rapi();
        a.pilih = "bm".into();
        let l = teks(&mut a, &m.ctx);
        let x = l.iter().find(|x| x.0.replace('\u{2009}', "") == "PROPERTI").unwrap().1.left();
        assert!(if p == crate::rapi::Posisi::Kiri { x < 200.0 } else if p == crate::rapi::Posisi::Kanan { x > 1000.0 } else { (250.0..1000.0).contains(&x) }, "{p:?} {x}");
        assert_eq!(m.app("Budi").rapi.posisi, p);
    }
    a.rapi.pohon = false;
    assert!(!ada(&teks(&mut a, &m.ctx), "Data Spasial"));
}

#[test]
fn panel_layer_dan_susunannya() {
    let (m, mut a) = meja_flitch("layer9");
    a.dig_otomatis();
    m.selesai(&mut a);
    let v = |a: &App, k: &str| a.layer().iter().find(|x| x.0 == k).unwrap().2;
    assert_eq!((v(&a, "bx"), v(&a, "dg"), v(&a, "tp"), v(&a, "or")), (Some(true), Some(true), None, None));
    klik_teks(&mut a, &m.ctx, "Layer");
    assert!(a.rapi.layer);
    klik_teks(&mut a, &m.ctx, "Kosongkan");
    assert!(a.layer().iter().all(|x| x.2 != Some(true)), "{:?}", a.layer());
    assert!(a.dig.l.iter().all(|g| !g.tampil));
    klik_teks(&mut a, &m.ctx, "Referensi");
    assert_eq!((v(&a, "bx"), v(&a, "dg"), v(&a, "am")), (Some(true), Some(true), Some(false)));
    klik_teks(&mut a, &m.ctx, "Tambang");
    assert_eq!((v(&a, "am"), v(&a, "pf"), v(&a, "sp")), (Some(true), Some(true), Some(false)));
    klik_teks(&mut a, &m.ctx, "Semua");
    assert_eq!(v(&a, "sp"), Some(false), "bidang sayatan tidak dipaksa menyala");
}

#[test]
fn kabar_belum_diberi_tombol_pintas() {
    use crate::rapi::pintas;
    assert_eq!(pintas("Import block model dulu.").unwrap().1, "bm");
    assert_eq!(pintas("Belum ada dig block yang dicentang di flitch aktif.").unwrap().1, "dig.auto");
    assert_eq!(pintas("Gagal menyimpan: block model belum terbaca"), None);
    assert_eq!(pintas("Tersimpan di folder A"), None);
    let (m, mut a) = meja_flitch("pintas9");
    a.pilih = "proj".into();
    a.kabar("Belum ada dig block di flitch ini.", true);
    klik_teks(&mut a, &m.ctx, "Buka Dig Block");
    assert_eq!(a.pilih, "dig.auto");
    assert!(!ada_kabar(&a, "Belum ada dig block"));
}

#[test]
fn penjelas_dan_kotak_yang_ditutup_diingat() {
    let (m, mut a) = meja_flitch("jelas9");
    a.pilih = "fl".into();
    let t = "SG blok yang ≤ 0 diatur di Block Model.";
    assert!(!ada(&teks(&mut a, &m.ctx), t));
    klik_teks(&mut a, &m.ctx, " i ");
    assert!(ada(&teks(&mut a, &m.ctx), t));
    assert!(ada(&teks(&mut a, &m.ctx), "Legenda"));
    a.rapi.sembunyi = ["legenda", "slab"].map(String::from).into();
    a.rapi.latar = 2;
    a.simpan_rapi();
    a.buka_2d(false);
    let l = teks(&mut a, &m.ctx);
    assert!(!ada(&l, "Legenda") && !ada(&l, "Potong data"));
    let b = m.app("Budi");
    assert!(b.rapi.penjelas && !b.rapi.tampak("legenda") && b.rapi.tampak("slab") && b.rapi.latar == 2, "bilah sayatan muncul lagi di sesi berikutnya");
    crate::rapi::setel_penjelas(false);
}

/// Seluruh demo di atas data latihan yang ditanam di dalam exe.
#[test]
fn demo_penuh_dengan_data_latihan_lalu_project_kembali_persis() {
    let m = Meja::baru("demo9");
    let mut a = m.app("Budi");
    a.muat_latihan();
    m.selesai(&mut a);
    assert!(a.dialog.is_none(), "{}", isi_pesan(&mut a).1);
    assert_eq!((a.proyek.as_ref().unwrap().nama.as_str(), a.sp.ruj.muka.len()), ("Latihan_BM", 4));
    a.simpan(true, "uji");
    m.selesai(&mut a);
    a.pilih = "dig.dest".into();
    a.rapi.cari = "tujuan".into();
    a.catat_tampilan();
    let foto = |a: &App| (a.proyek.as_ref().unwrap().work.clone(), a.v.kam.clone(), a.v.p2.clone(), a.v.dua_d, a.pilih.clone(), a.rapi.cari.clone(), a.rapi.tutup.clone(), a.ubah, a.kotor_sejak, a.v.say.clone(), a.v.atur.ke_json());
    let semula = foto(&a);
    let kunci = a.v.kunci_model();
    // semua berkas di folder data aplikasi beserta jam tulisnya
    let isi_lokal = || {
        fn jalan(d: &Path, o: &mut Vec<(PathBuf, u64, std::time::SystemTime)>) {
            for e in fs::read_dir(d).unwrap().flatten() {
                let x = e.metadata().unwrap();
                if x.is_dir() { jalan(&e.path(), o) } else { o.push((e.path(), x.len(), x.modified().unwrap())) }
            }
        }
        let mut o = vec![];
        jalan(&m.d, &mut o);
        o.sort();
        o
    };
    let lokal = isi_lokal();
    let n = a.susun_demo();
    assert!(n.len() >= 34, "{}", n.len());
    assert!(crate::demo::BAGIAN.iter().all(|b| n.iter().any(|l| l.bagian == *b)), "setiap bagian punya langkah");
    let mut perlu: Vec<(&str, String)> = n.iter().flat_map(|l| l.sasaran.iter().map(|s| (s.1, l.judul.clone()))).collect();
    let langkah = n.len();
    assert!(a.demo_mulai(None));
    a.proyek.as_mut().unwrap().nama = "diubah selama demo".into();
    let mut hasil = std::collections::BTreeMap::new();
    let mut lewat = std::collections::BTreeSet::new();
    let mulai = Instant::now();
    while a.demo.is_some() {
        lukis(&mut a, &m.ctx, 1480.0, 900.0);
        // seolah tidak ada jeda simpan: tetap tidak boleh ada yang tersimpan
        a.kotor_sejak = a.kotor_sejak.and(Instant::now().checked_sub(Duration::from_secs(9)));
        let Some(d) = &a.demo else { break };
        lewat.insert(d.ke);
        perlu.retain(|p| !(d.tampak.contains(p.0)));
        let l = &d.langkah[d.ke];
        if !d.teks_hasil.is_empty() {
            hasil.insert(l.judul.clone(), d.teks_hasil.clone());
        }
        assert!(a.dialog.is_none(), "{}", isi_pesan(&mut a).1);
        assert!(mulai.elapsed() < Duration::from_secs(300), "demo macet di {}", a.demo.as_ref().map_or(0, |d| d.ke));
        if a.kerja.sibuk() {
            let b = a.kerja.tunggu();
            b(&mut a);
        } else {
            a.demo_maju(0.1);
        }
    }
    assert_eq!(lewat.len(), langkah, "setiap langkah pernah tampil");
    assert_eq!(perlu, vec![], "sasaran yang tidak pernah terlihat");
    for (j, awal) in [("Dig block otomatis", "dig block"), ("Reporting block model", "blok"), ("Beberapa desain pit sekaligus", "fase1"), ("Progres topo ke topo", " t")] {
        assert!(hasil.get(j).is_some_and(|h| h.contains(awal)), "{j}: {hasil:?}");
    }
    println!("{hasil:#?}");
    assert_eq!(isi_lokal(), lokal, "tidak ada yang tersimpan selama demo");
    let akhir = foto(&a);
    assert_eq!((a.proyek.as_ref().unwrap().nama.as_str(), a.v.kunci_model()), ("Latihan_BM", kunci));
    assert_eq!((&akhir.0, &akhir.4, &akhir.5, &akhir.6, akhir.7, akhir.8, akhir.3), (&semula.0, &semula.4, &semula.5, &semula.6, semula.7, semula.8, semula.3));
    assert_eq!((akhir.1, akhir.2, akhir.9, akhir.10), (semula.1, semula.2, semula.9, semula.10));
    a.v.kotor = true;
    a.catat_tampilan();
    assert_eq!(a.proyek.as_ref().unwrap().work, semula.0, "setelan yang terpasang juga kembali");
    // data latihan dimuat lagi = proyek yang sama dibuka, bukan salinan kedua
    a.segarkan_daftar();
    m.selesai(&mut a);
    let k = a.daftar.len();
    a.muat_latihan();
    m.selesai(&mut a);
    a.segarkan_daftar();
    m.selesai(&mut a);
    assert_eq!((a.daftar.len(), a.dialog.is_none()), (k, true));
}

#[test]
fn demo_dihentikan_pekerjaan_lain_dan_tombolnya() {
    use egui::{Key, Modifiers};
    let (m, mut a) = meja_flitch("henti9");
    a.dig_otomatis();
    m.selesai(&mut a);
    a.jalankan_reporting(false);
    m.selesai(&mut a);
    a.catat_tampilan();
    let semula = a.proyek.as_ref().unwrap().work.clone();
    let lap = a.lp.hasil.as_ref().map(|h| std::sync::Arc::as_ptr(&h.h));
    assert!(lap.is_some() && a.demo_mulai(Some("Dig block")));
    let ke = a.demo.as_ref().unwrap().ke;
    assert_eq!(a.demo.as_ref().unwrap().langkah[ke].bagian, "Dig block");
    let t = |a: &mut App, k| tekan(a, &m.ctx, k, Modifiers::NONE);
    t(&mut a, Key::ArrowRight);
    assert_eq!(a.demo.as_ref().unwrap().ke, ke + 1);
    t(&mut a, Key::ArrowLeft);
    assert_eq!(a.demo.as_ref().unwrap().ke, ke);
    t(&mut a, Key::Space);
    assert!(a.demo.as_ref().unwrap().jeda);
    let w = a.demo.as_ref().unwrap().t;
    a.demo_maju(5.0);
    assert_eq!(a.demo.as_ref().unwrap().t, w, "jeda");
    // klik di luar bilah demo tidak sampai ke aplikasi, tombol lain juga tidak
    let p = teks(&mut a, &m.ctx).iter().find(|x| x.0 == "As-Mined").unwrap().1.center();
    let pilih = a.pilih.clone();
    klik_di(&mut a, &m.ctx, p);
    assert_eq!(a.pilih, pilih);
    a.demo_lompat(3);
    t(&mut a, Key::Escape);
    assert!(a.demo.is_none());
    m.selesai(&mut a);
    assert_eq!(a.proyek.as_ref().unwrap().work, semula);
    assert_eq!((a.lp.hasil.as_ref().map(|h| std::sync::Arc::as_ptr(&h.h)), a.basi()[0]), (lap, false), "laporan pengguna tidak hilang dan tidak dianggap basi");
    // menyimpan atau menutup: demo berhenti dulu, yang tersimpan adalah pekerjaan pengguna
    assert!(a.demo_mulai(Some("Dig block")));
    a.demo_lompat(5);
    a.minta_tutup();
    m.selesai(&mut a);
    assert!(a.demo.is_none() && a.boleh_tutup);
    assert_eq!(a.proyek.as_ref().unwrap().work, semula);
}

#[test]
fn bahasa_diganti_dan_diingat() {
    let (m, mut a) = meja_flitch("bahasa9");
    kunci(&a.pref).setel("bahasa", serde_json::json!("en-GB"));
    let _b = m.app("Budi");
    let l = teks(&mut a, &m.ctx);
    crate::bahasa::setel("id");
    assert!(ada(&l, "Project") && ada(&l, "View") && !ada(&l, "Tampilan"), "{:?}", l.iter().map(|x| &x.0).take(12).collect::<Vec<_>>());
}

// ---------- pemeriksaan tahap 8 ----------
#[test]
fn vein_flitch_diganti_membatalkan_digit() {
    let (m, mut a) = meja_urat("p81");
    a.digit_vein();
    m.selesai(&mut a);
    a.atur_flitch_vein(1, 120.0);
    assert!(a.dig.digit.is_none() && a.flitch_vein() == [120.0, 115.0], "poligon tidak jatuh ke flitch lain");
}
fn meja_rek(n: &str) -> (Meja, App) {
    let (m, mut a) = meja_urat(n);
    let f = str_kubus(&m, "ore.obj", [20.0, 40.0, 0.0, 20.0, 105.0, 110.0]);
    a.impor_model(false, vec![f]);
    m.selesai(&mut a);
    a.dialog = None;
    let n: Vec<String> = a.model_vein().iter().map(|m| m.nama.clone()).collect();
    a.sv.d.per_mut().unwrap().rek.model = n;
    a.vein_berubah();
    a.hitung_rek();
    m.selesai(&mut a);
    (m, a)
}
#[test]
fn vein_rekonsiliasi_basi_saat_sg_block_model_berubah() {
    let (m, mut a) = meja_rek("p82");
    assert!(a.rek_kini().is_some());
    a.v.atur.sg_kol = String::new();
    a.v.atur.sg = 1.0;
    a.atur_berubah();
    m.selesai(&mut a);
    assert!(a.rek_kini().is_none(), "tonase blok memakai SG lama");
    a.hitung_rek();
    m.selesai(&mut a);
    assert!(a.rek_kini().is_some());
}
/// Project disimpan sebagai .prj lalu dibuka di aplikasi baru
fn buka_lagi(m: &Meja, a: &mut App, n: &str) -> App {
    let f = m.d.join(n);
    a.simpan_prj(f.clone(), None);
    m.selesai(a);
    let mut b = m.app("Budi");
    b.buka_berkas(f);
    m.selesai(&mut b);
    b.dialog = None;
    b
}
/// Periode aktif (tanpa terdaftar) dan satu periode kedua yang juga bersolid; geometrinya belum disusun
fn dua_periode(n: &str) -> (Meja, App, String, String) {
    let (m, mut a) = meja_urat(n);
    let p1 = a.sv.d.per().unwrap().id.clone();
    a.sv.d.per_mut().unwrap().par.daftar = false;
    a.daftar_vein_berubah();
    a.tambah_periode();
    let p2 = a.sv.d.per().unwrap().id.clone();
    a.sv.d.per_mut().unwrap().par.daftar = false;
    a.buka_flitch_vein([110.0, 105.0]);
    digit_urat(&m, &mut a, &[[50.0, 0.0], [70.0, 0.0], [70.0, 20.0], [50.0, 20.0]]);
    a.bangun_vein();
    m.selesai(&mut a);
    let mut b = buka_lagi(&m, &mut a, "dua.prj");
    b.v.dua_d = true;
    b.sv.lupakan_geo();
    (m, b, p1, p2)
}
#[test]
fn vein_ekspor_tetap_periode_yang_diklik() {
    let (m, mut b, p1, p2) = dua_periode("p84");
    b.pilih_periode(&p1);
    let hasil = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let h = hasil.clone();
    b.dengan_solid(move |a, id| *h.borrow_mut() = a.isi_ekspor_vein(id, 1));
    b.pilih_periode(&p2);
    m.selesai(&mut b);
    let n = b.sv.d.periode[0].nama.replace(' ', "_");
    let l: Vec<String> = hasil.borrow().iter().map(|h| h.0.clone()).collect();
    assert!(l.len() == 1 && l[0].contains(&n), "{l:?} bukan {n}");
}
#[test]
fn vein_daftar_dinyalakan_lalu_dimatikan() {
    let (m, mut b, p1, _) = dua_periode("p89");
    b.pilih_periode(&p1);
    for on in [true, false] {
        b.sv.d.per_mut().unwrap().par.daftar = on;
        b.vein_berubah();
        b.daftar_vein_berubah();
    }
    m.selesai(&mut b);
    assert!(b.sv.geo(&p1).is_some() && terdaftar(&b).is_empty(), "{:?}", terdaftar(&b));
}
#[test]
fn vein_basi_dibuka_lagi_tidak_disusun_dari_poligon_baru() {
    let (m, mut a) = meja_urat("p86");
    a.sv.d.per_mut().unwrap().par.daftar = false;
    a.daftar_vein_berubah();
    digit_urat(&m, &mut a, &[[50.0, 0.0], [70.0, 0.0], [70.0, 20.0], [50.0, 20.0]]);
    let id = a.sv.d.per().unwrap().id.clone();
    let vol = hasil_urat(&a).volume();
    let mut b = buka_lagi(&m, &mut a, "z.prj");
    b.v.dua_d = false;
    b.pilih = format!("sv.p.{id}.rep");
    m.selesai(&mut b);
    assert!(b.sv.d.per().unwrap().basi && hasil_urat(&b).volume() == vol);
    assert!(b.sv.geo(&id).is_none(), "bentuk baru dengan angka lama");
    let n = b.kabar.len();
    b.ekspor_vein(0);
    assert!(b.kabar.len() == n + 1 && b.kabar[n].teks.contains("Bangun solid lagi"));
    b.bangun_vein();
    m.selesai(&mut b);
    assert!(hasil_urat(&b).volume() > vol && b.sv.geo(&id).is_some());
}
#[test]
fn vein_wireframe_terdaftar_dihapus_tetap_tampil() {
    let (m, mut a) = meja_urat("p87");
    let k = a.sp.ruj.muka.iter().position(|m| m.lain.contains_key("sv")).unwrap();
    a.sp.ruj.muka.remove(k);
    a.lp.hapus_muka(k);
    a.rujukan_berubah();
    a.lihat_vein();
    m.selesai(&mut a);
    assert!(terdaftar(&a).is_empty() && a.sv.muka().len() == 1);
}
#[test]
fn vein_bangun_selagi_sibuk_diberi_tahu() {
    let (m, mut b, p1, _) = dua_periode("p91");
    b.pilih_periode(&p1);
    b.dengan_solid(|_, _| {});
    b.perbarui_vein();
    assert!(b.sv.jalan.is_some());
    let n = b.kabar.len();
    b.bangun_vein();
    assert_eq!(b.kabar.len(), n + 1);
    m.selesai(&mut b);
}
#[test]
fn vein_hapus_periode_lain_menyimpan_suntingan() {
    let (m, mut a) = meja_urat("p92");
    let p1 = a.sv.d.per().unwrap().id.clone();
    a.tambah_periode();
    let p2 = a.sv.d.per().unwrap().id.clone();
    m.selesai(&mut a);
    a.pilih = format!("sv.p.{p1}");
    m.selesai(&mut a);
    let x = a.sv.d.per().unwrap().poligon[0].id.clone();
    a.edit_vein(&x);
    m.selesai(&mut a);
    let (p, q) = (di(&a, K1[2][0], K1[2][1]), di(&a, K1[2][0] + 4.0, K1[2][1] + 4.0));
    assert!(a.edit_tekan(p));
    a.edit_geser(q);
    a.edit_lepas();
    let l0 = a.sv.d.per().unwrap().poligon[0].luas();
    a.tanya_hapus_periode(&p2);
    setuju(&mut a);
    m.selesai(&mut a);
    assert!(a.sv.d.periode.len() == 1 && a.sv.d.per().unwrap().poligon[0].luas() != l0, "suntingan periode lain tidak dibuang");
}
#[test]
fn vein_titik_diimpor_ulang_tidak_membuat_basi() {
    let (m, mut a) = meja_urat("p93");
    let isi = |z: &str| format!("ID,X,Y,Z,KODE\n1,500012,9000002,111,A\n2,500025,9000003,111.5,A\n3,500018,9000015,{z},A\n");
    let f = berkas(&m, "a_110_105.csv", isi("110.5").as_bytes());
    let g = berkas(&m, "b_110_105.csv", b"ID,X,Y,Z,KODE\n1,500014,9000004,111,A\n");
    a.impor_titik_vein(vec![f.clone(), g]);
    m.selesai(&mut a);
    a.bangun_vein();
    m.selesai(&mut a);
    a.impor_titik_vein(vec![f.clone()]);
    m.selesai(&mut a);
    assert!(!a.sv.d.per().unwrap().basi, "isinya sama");
    fs::write(&f, isi("110.6")).unwrap();
    a.impor_titik_vein(vec![f]);
    m.selesai(&mut a);
    assert!(a.sv.d.per().unwrap().basi, "satu titik berubah");
}
#[test]
fn vein_poligon_belum_tersimpan_menahan_acuan() {
    let m = Meja::baru("p94");
    let mut a = m.app("Budi");
    kosong(&m, &mut a);
    a.impor_garis(Peran::Topo, false, vec![str_rata(&m, "topo.str", 499_900.0, 120.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    impor(&m, &mut a, csv(&m, "a.csv", 0.0));
    a.dialog = None;
    tunggu_simpan(&m, &mut a);
    a.tambah_periode();
    a.buka_flitch_vein([110.0, 105.0]);
    digit_urat(&m, &mut a, &K1);
    let dunia = |a: &App| { let q = a.sv.d.per().unwrap().poligon[0].p[0]; [q[0] + a.v.area.off[0], q[1] + a.v.area.off[1]] };
    let x = dunia(&a);
    hapus_topo(&mut a);
    m.selesai(&mut a);
    assert_eq!(dunia(&a), x);
}

// ---------- temuan pemeriksa tahap 9 dan 10 ----------
#[test]
fn periksa_csv_dijatuhkan_selagi_demo() {
    let (m, mut a) = meja_flitch("pk1");
    a.catat_tampilan();
    a.simpan(true, "uji");
    m.selesai(&mut a);
    let (work, n0) = (a.proyek.as_ref().unwrap().work.clone(), a.v.model().unwrap().ext);
    assert!(a.demo_mulai(None));
    a.demo.as_mut().unwrap().jeda = true;
    a.nanti = Some(csv(&m, "lain.csv", 1000.0));
    m.selesai(&mut a);
    assert!(a.demo.is_none(), "demo berhenti sebelum berkas dibuka");
    klik_teks(&mut a, &m.ctx, "Import");
    m.selesai(&mut a);
    let w = &a.proyek.as_ref().unwrap().work;
    assert_eq!((a.v.model().unwrap().nama.as_str(), &w["bxName"], &w["src"]["name"]), ("lain", &serde_json::json!("lain"), &serde_json::json!("lain.csv")));
    assert_ne!(a.v.model().unwrap().ext, n0);
    assert_ne!(*w, work);
}
#[test]
fn periksa_excel_ditulis_selagi_demo() {
    let (m, mut a) = meja_tambang("pk2");
    let id = digit_am(&m, &mut a, &K1);
    let p = workbook(&m);
    let awal = fs::read(&p).unwrap();
    a.pakai_workbook(p.clone());
    m.selesai(&mut a);
    a.tanya_kirim_excel();
    setuju(&mut a);
    assert!(!a.membaca.is_empty() && !a.demo_mulai(None) && ada_kabar(&a, "Tunggu berkas"));
    m.selesai(&mut a);
    assert!(fs::read(&p).unwrap() != awal);
    assert!(a.tb.rinci(&id).unwrap().terkunci, "angka sudah di Excel tetapi poligon tidak terkunci");
}
#[test]
fn periksa_import_rujukan_selagi_demo() {
    let (m, mut a) = meja_flitch("pk3");
    let p = csv(&m, "b.csv", 0.0);
    a.buka_impor(p, None);
    assert!(!a.demo_mulai(None));
    m.selesai(&mut a);
    assert!(a.impor.is_some(), "hasil baca berkas hilang tanpa kabar");
}
#[test]
fn periksa_latihan_dua_kali() {
    let m = Meja::baru("pk4");
    let mut a = m.app("Budi");
    a.muat_latihan();
    m.selesai(&mut a);
    a.simpan(true, "uji");
    m.selesai(&mut a);
    ganti_site(&mut a, "KERJA SAYA");
    a.muat_latihan();
    m.selesai(&mut a);
    assert!(ada_kabar(&a, "sudah terbuka") && a.dialog.is_none());
    // project lain dibuka, daftar di layar awal belum disegarkan
    a.simpan(true, "uji");
    m.selesai(&mut a);
    a.daftar.clear();
    a.proyek.as_mut().unwrap().nama = "Lain".into();
    a.muat_latihan();
    m.selesai(&mut a);
    let p = a.proyek.as_ref().unwrap();
    assert_eq!((p.nama.as_str(), p.site().to_string().as_str()), ("Latihan_BM", "KERJA SAYA"), "yang ada dibuka lagi");
}
fn periksa_digit(nama: &str, k: egui::Key) -> (usize, Option<usize>) {
    let (m, mut a) = meja_flitch(nama);
    a.pilih = "dig.man".into();
    a.digit_mulai(true);
    m.selesai(&mut a);
    for q in [[10.0, 10.0], [30.0, 10.0], [30.0, 30.0]] {
        let q = di(&a, q[0], q[1]);
        assert!(a.klik_dig(q, false, false));
    }
    teks(&mut a, &m.ctx);
    m.ctx.memory_mut(|q| q.request_focus(egui::Id::unique("cari_pohon")));
    bingkai(&mut a, &m.ctx, vec![]);
    bingkai(&mut a, &m.ctx, vec![egui::Event::Text("tujuan".into())]);
    assert_eq!(a.rapi.cari, "tujuan");
    tekan(&mut a, &m.ctx, k, Default::default());
    (a.dig.l.len(), a.dig.digit.as_ref().map(|d| d.titik.len()))
}
#[test]
fn periksa_enter_di_pencarian_selagi_digit() {
    let r = periksa_digit("pk5", egui::Key::Enter);
    assert_eq!(r, (0, Some(3)), "Enter di kotak cari menutup poligon");
}
#[test]
fn periksa_escape_di_pencarian_selagi_digit() {
    let r = periksa_digit("pk6", egui::Key::Escape);
    assert_eq!(r, (0, Some(3)), "Escape di kotak cari membuang digit");
}
#[test]
fn periksa_id_bentrok_pop() {
    let (m, mut a) = meja_flitch("pk7");
    a.dig_otomatis();
    m.selesai(&mut a);
    fn semua(l: &[crate::pohon::Simpul], o: &mut Vec<String>) {
        for s in l.iter().filter(|s| s.klik.is_none()) {
            o.push(s.id.clone());
            semua(&s.anak, o);
        }
    }
    let mut id = vec![];
    semua(&a.simpul(), &mut id);
    let akar = |s: &str| s.split('.').next().unwrap().to_string();
    let mut buruk = std::collections::BTreeSet::new();
    for x in id.clone() {
        a.rapi.pop.clear();
        a.rapi.buka.clear();
        a.rapi.pop.insert("reg".into(), false.into());
        a.rapi.pop.insert("reg.db".into(), false.into());
        a.rapi.pop.insert(crate::rapi::kelompok(&x), true.into());
        a.pilih = x.clone();
        teks(&mut a, &m.ctx);
        for y in id.iter().filter(|y| akar(y) == akar(&x) && crate::rapi::kelompok(y) != crate::rapi::kelompok(&x)) {
            a.pilih = y.clone();
            let l = teks(&mut a, &m.ctx);
            if a.pilih != *y {
                buruk.insert(format!("PILIH {y} -> {} (pop {x})", a.pilih));
            }
            if l.iter().any(|t| t.0.contains(" use of ") || t.0.contains("Double use")) {
                buruk.insert(format!("ID pop {x} panel {y}"));
            }
        }
    }
    assert!(buruk.is_empty());
}
#[test]
fn periksa_report_vein_di_pop() {
    for pop in [false, true] {
        let (m, mut a) = meja_urat(if pop { "pk8b" } else { "pk8a" });
        let id = a.sv.d.per().unwrap().id.clone();
        a.pilih = format!("sv.p.{id}.rep");
        if pop {
            a.rapi.pop.insert("sv.rep".into(), true.into());
        }
        m.selesai(&mut a);
        assert!(a.sv.rep.is_some());
        let t0 = a.sv.rep.as_ref().unwrap().1.semua.ton;
        if pop {
            a.pilih = "bm".into();
        }
        a.v.atur.sg_kol = String::new();
        a.v.atur.sg = 5.0;
        a.atur_berubah();
        m.selesai(&mut a);
        teks(&mut a, &m.ctx);
        m.selesai(&mut a);
        assert!((a.sv.rep.as_ref().unwrap().1.semua.ton - 2.0 * t0).abs() < 1.0, "report di layar memakai SG lama");
    }
}
#[test]
fn periksa_flitch_di_pop() {
    let (m, mut a) = meja_flitch("pk9");
    a.matikan_flitch();
    a.rapi.pop.insert("fl".into(), true.into());
    a.pilih = "fl".into();
    m.selesai(&mut a);
    teks(&mut a, &m.ctx);
    a.pilih = "bm".into();
    (a.dig.s.atas, a.dig.s.bawah) = (Some(200.0), None);
    a.dig_berubah();
    let lama = |a: &mut App| teks(a, &m.ctx).iter().any(|x| x.0.contains("blok menyentuh flitch ini"));
    assert!(!lama(&mut a), "jumlah milik flitch sebelumnya tidak dipasang di flitch baru");
    m.selesai(&mut a);
    let l = teks(&mut a, &m.ctx);
    assert!(l.iter().any(|x| x.0.starts_with("Tidak ada blok BM di RL 200")), "{:?}", l.iter().map(|x| &x.0).collect::<Vec<_>>());
}
/// P08: ukuran sub-blok minimum dipilih di panel Block Model, dipakai dan disebut di Reporting BM, dan membuat hasil lama basi.
#[test]
fn sub_blok_minimum_dipilih_di_panel() {
    let (m, mut a) = meja_lapor("rep_sub");
    a.pilih = "bm".into();
    let ada = |a: &mut App, t: &str| teks(a, &m.ctx).iter().any(|x| x.0.contains(t));
    assert!(ada(&mut a, "Sub-blok minimum"));
    assert!(ada(&mut a, "Otomatis: 10×10×5 m (blok terkecil di model)"));
    a.lp.atur.as_mut().unwrap().cutoff = "0".into();
    a.jalankan_reporting(false);
    m.selesai(&mut a);
    assert!(!a.basi()[0]);
    a.v.atur.setel_sub_cara("isi");
    a.v.atur.setel_sub_isian([10.0, 10.0, 1.25]);
    a.atur_berubah();
    assert!(a.basi()[0], "ukuran minimum memengaruhi angka laporan");
    assert!(ada(&mut a, "Isi sendiri"));
    a.jalankan_reporting(false);
    m.selesai(&mut a);
    let h = a.lp.hasil.as_ref().expect(&a.lp.galat).h.clone();
    // blok RL 110–115 dipotong topografi RL 112: dua dari empat lapis 1,25 m masuk
    assert_eq!((h.n[0], bm_core::reporting::total(&h.baris[0]).ton), (72, 48.0 * 1250.0 + 24.0 * 625.0));
    assert!(h.frac.contains("sub-blok minimum 10×10×1,25 m (isian pemakai)"), "{}", h.frac);
}

// ---------- perbaikan P11 (docs/PANDUAN_INSTALL.md bagian 411) ----------
#[test]
fn profil_topografi_dari_permukaan_dan_nama_berkasnya_tercatat() {
    let m = Meja::baru("p11-profil");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    a.impor_garis(Peran::Topo, false, vec![str_bidang(&m, "topo.str", 500_000.0, 112.0)]);
    m.selesai(&mut a);
    a.impor_garis(Peran::Pit, false, vec![str_bidang(&m, "pit.str", 500_000.0, 101.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    // penampang barat-timur di antara dua string yang juga barat-timur: tidak satu pun string terpotong
    a.v.say.setel_garis(&a.v.area.clone(), [500_000.0, 9_000_015.0, 500_060.0, 9_000_015.0], 90.0);
    a.sayatan_berubah(true);
    m.selesai(&mut a);
    let n = |w: [u8; 3]| a.sp.potongan.ruas.iter().filter(|r| r.1 == w).count();
    assert!(n([0x6d, 0x4c, 0x41]) >= 5, "topografi {}", n([0x6d, 0x4c, 0x41]));
    assert!(n(crate::lapis::GARIS_PIT) >= 5, "pit {}", n(crate::lapis::GARIS_PIT));
    let nama = |a: &App| a.proyek.as_ref().unwrap().data["spNama"].clone();
    assert_eq!(nama(&a), serde_json::json!({"topo": ["topo.str"], "pit": ["pit.str"]}));
    a.impor_garis(Peran::Topo, true, vec![str_bidang(&m, "baru.str", 500_000.0, 113.0)]);
    m.selesai(&mut a);
    a.dialog = None;
    assert_eq!(nama(&a)["topo"], serde_json::json!(["baru.str"]));
    hapus_topo(&mut a);
    m.selesai(&mut a);
    assert_eq!(nama(&a)["topo"], serde_json::json!([]));
}
#[test]
fn kolom_koordinat_kembar_ditanyakan() {
    let m = Meja::baru("p11-kolom");
    let mut a = m.app("Budi");
    impor(&m, &mut a, csv(&m, "blok.csv", 0.0));
    a.impor_titik(vec![berkas(&m, "ukur.csv", b"ID,X,Y,Z,X,KODE,KODE\nA1,500010,9000010,105,500030,toe,a\nA2,500012,9000015,106,500032,crest,b\n")]);
    m.selesai(&mut a);
    assert!(a.sp.ruj.titik.is_empty(), "belum dimuat sebelum dijawab");
    assert!(matches!(&a.dialog, Some(Dialog::Pilih(_, t, l)) if t.contains("Easting") && l.len() == 2 && l[1].0.contains("500030")));
    jawab(&mut a, 1);
    m.selesai(&mut a);
    let t = &a.sp.ruj.titik[0].t;
    assert_eq!(t.x[0], 500_030.0);
    assert_eq!((&t.kategori["KODE"], &t.kategori["KODE (2)"]), (&vec!["toe".to_string(), "crest".into()], &vec!["a".to_string(), "b".into()]));
}
#[test]
fn kode_poligon_terkunci_dibekukan() {
    let (m, mut a) = meja_tambang("p11-beku");
    let id = digit_am(&m, &mut a, &K1);
    let asli = a.tb.rinci(&id).unwrap().kode.clone();
    a.salin_register().expect("ada baris");
    a.tb.am.reg.templat = "{ORE}-{RL}".into();
    a.tb.am.reg.pit = "P9".into();
    a.tambang_berubah();
    m.selesai(&mut a);
    a.perbarui_tambang();
    assert_eq!(a.tb.rinci(&id).unwrap().kode, asli);
    a.tanya_buka_kunci("2025-12-01|DS");
    setuju(&mut a);
    m.selesai(&mut a);
    a.perbarui_tambang();
    assert_ne!(a.tb.rinci(&id).unwrap().kode, asli, "kunci dibuka: mengikuti templat lagi");
}
#[test]
fn baris_yang_dilewati_workbook_tidak_ikut_terkunci() {
    let (m, mut a) = meja_tambang("p11-lewat");
    let x = digit_am(&m, &mut a, &K1);
    let p = workbook(&m);
    a.pakai_workbook(p);
    m.selesai(&mut a);
    a.kirim_excel(true);
    m.selesai(&mut a);
    a.tb.am.buka_kunci("2025-12-01|DS", 0);
    a.tambang_berubah();
    let y = digit_am(&m, &mut a, &K2);
    a.kirim_excel(true);
    m.selesai(&mut a);
    let r = a.tb.xl.rencana.as_ref().unwrap();
    assert_eq!((r.baru(), r.lewat.len(), a.tb.xl.selesai), (1, 1, true));
    let k = |id: &str| a.tb.rinci(id).unwrap().terkunci;
    assert_eq!((k(&x), k(&y)), (false, true), "hanya baris yang ditulis yang dikunci");
}
