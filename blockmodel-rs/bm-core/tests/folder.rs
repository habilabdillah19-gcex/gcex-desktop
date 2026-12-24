//! Aturan folder proyek: kunci, konflik, cadangan, pemulihan. Folder awal ditulis HTML asli.
mod umum;
use bm_core::folder::{Folder, Hasil, Isi, Saya};
use bm_core::lokal::{Lokal, Pref};
use bm_core::{json, kemas, proyek::Proyek};
use serde_json::json;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering::SeqCst};
use umum::Sementara;

struct Uji {
    d: Sementara,
    jam: Arc<AtomicI64>,
}
impl Uji {
    fn html(nama: &str) -> Uji {
        let d = Sementara::baru(nama);
        umum::folder_html(&d.0);
        Uji { d, jam: Arc::new(AtomicI64::new(1_796_200_000_000)) }
    }
    fn orang(&self, nama: &str) -> Folder {
        let j = self.jam.clone();
        Folder::baru(&self.d.0, Saya { nama: nama.into(), sesi: format!("s-{nama}"), perangkat: format!("d-{nama}") }, Arc::new(move || j.load(SeqCst)))
    }
    fn maju(&self, ms: i64) {
        self.jam.fetch_add(ms, SeqCst);
    }
    fn berkas(&self, d: &str, awal: &str) -> Vec<String> {
        let mut l: Vec<_> = fs::read_dir(self.d.0.join(d)).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| n.starts_with(awal)).collect();
        l.sort();
        l
    }
    fn utama(&self) -> kemas::Isi {
        kemas::buka(&fs::read_to_string(self.d.0.join("gcex_project.json")).unwrap()).unwrap()
    }
}
fn buka(f: &mut Folder) -> Proyek {
    let Isi::Ada(i) = f.intip().unwrap() else { panic!("folder tidak berisi proyek") };
    let data = f.muat_data(&i).expect("data spasial");
    f.pasang(i, data)
}

#[test]
fn buka_folder_html_lalu_simpan() {
    let u = Uji::html("simpan");
    let mut f = u.orang("Budi");
    let mut p = buka(&mut f);
    assert_eq!((p.nama.as_str(), f.base), ("VeinA_Simulasi", 2));
    // membuka saja tidak menulis apa pun
    let asal = fs::read(u.d.0.join("gcex_project.json")).unwrap();
    assert_eq!(f.simpan(&p, false, "otomatis").unwrap(), Hasil::TidakBerubah);
    assert!(fs::read(u.d.0.join("gcex_project.json")).unwrap() == asal);
    p.setel_site("Site Baru 測");
    assert_eq!(f.simpan(&p, false, "otomatis").unwrap(), Hasil::Tersimpan);
    let i = u.utama();
    assert_eq!((json::bulat(&i.meta, "rev"), json::teks(&i.meta, "savedBy")), (3, "Budi"));
    assert_eq!(i.body["work"]["site"], "Site Baru 測");
    // selain site, isinya sama dengan tulisan HTML
    let mut w = i.body["work"].clone();
    w["site"] = kemas::buka(std::str::from_utf8(&asal).unwrap()).unwrap().body["work"]["site"].clone();
    assert_eq!(w, kemas::buka(std::str::from_utf8(&asal).unwrap()).unwrap().body["work"]);
    assert_eq!(u.berkas("backup", "gcex_project_").len(), 3, "simpanan pertama sesi ini dicadangkan");
    // dalam 10 menit tidak ada cadangan baru, kecuali simpan manual
    p.setel_site("b");
    u.maju(5_000);
    f.simpan(&p, false, "otomatis").unwrap();
    assert_eq!(u.berkas("backup", "gcex_project_").len(), 3);
    u.maju(5_000);
    assert_eq!(f.simpan(&p, true, "simpan manual").unwrap(), Hasil::Tersimpan);
    assert_eq!(u.berkas("backup", "gcex_project_").len(), 4);
    assert_eq!(f.base, 5);
    assert_eq!(u.berkas("backup/data", "").len(), 1, "data spasial tidak berubah, tidak ditulis ulang");
    assert!(u.berkas("", "").iter().all(|n| !n.ends_with(".tmp")));
}

#[test]
fn dua_orang_tidak_saling_menimpa() {
    let u = Uji::html("konflik");
    let (mut a, mut b) = (u.orang("Ani"), u.orang("Budi"));
    let (mut pa, mut pb) = (buka(&mut a), buka(&mut b));
    assert_eq!(a.detak(), None);
    // kunci Ani hidup: Budi tidak bisa menulis
    assert_eq!(b.dipakai().unwrap().nama, "Ani");
    pb.setel_site("milik Budi");
    assert_eq!(b.simpan(&pb, true, "x").unwrap(), Hasil::HanyaBaca("Ani".into()));
    assert!(b.hanya_baca && b.simpan(&pb, true, "x").unwrap() == Hasil::HanyaBaca("Ani".into()));
    b.lepas_kunci();
    assert!(u.d.0.join("gcex.lock").exists(), "kunci orang lain tidak dihapus");
    // Ani menyimpan lalu diam > 3 menit; Budi mengambil alih dengan versi lama → konflik, folder tidak tertimpa
    pa.setel_site("milik Ani");
    a.simpan(&pa, false, "otomatis").unwrap();
    u.maju(181_000);
    let mut b = u.orang("Budi");
    b.sambung(&pb, 2).unwrap();
    let k = b.konflik.clone().expect("folder lebih baru harus jadi konflik");
    assert_eq!(json::teks(&k, "savedBy"), "Ani");
    assert_eq!(b.simpan(&pb, true, "x").unwrap(), Hasil::Konflik);
    assert_eq!(u.utama().body["work"]["site"], "milik Ani");
    // pakai versi saya: versi Ani diamankan
    assert_eq!(b.pakai_versi_saya(&pb).unwrap(), Hasil::Tersimpan);
    assert_eq!(u.utama().body["work"]["site"], "milik Budi");
    assert_eq!(b.base, 4);
    let s = u.berkas("backup", "SEBELUM_TIMPA_");
    assert_eq!(s.len(), 1);
    let i = kemas::buka(&fs::read_to_string(u.d.0.join("backup").join(&s[0])).unwrap()).unwrap();
    assert_eq!(i.body["work"]["site"], "milik Ani");
    // Ani (kunci basi milik Budi belum ada) menyimpan lagi tanpa tahu: konflik saat menyimpan, versinya ke KONFLIK_
    u.maju(1000);
    pa.setel_site("milik Ani 2");
    assert_eq!(a.simpan(&pa, false, "otomatis").unwrap(), Hasil::Konflik);
    assert_eq!(u.utama().body["work"]["site"], "milik Budi");
    let s = u.berkas("backup", "KONFLIK_");
    let i = kemas::buka(&fs::read_to_string(u.d.0.join("backup").join(&s[0])).unwrap()).unwrap();
    assert_eq!((s.len(), &i.body["work"]["site"]), (1, &json!("milik Ani 2")));
}

#[test]
fn sambung_lagi_isi_sama_bukan_konflik() {
    let u = Uji::html("sama");
    let mut f = u.orang("Budi");
    let p = buka(&mut f);
    let mut g = u.orang("Budi");
    g.sambung(&p, 1).unwrap();
    assert!(g.konflik.is_none() && g.base == 2);
    assert_eq!(g.simpan(&p, false, "otomatis").unwrap(), Hasil::TidakBerubah);
}

#[test]
fn kunci_basi_perangkat_sama_dan_ambil_alih() {
    let u = Uji::html("kunci");
    let (mut a, mut b) = (u.orang("Ani"), u.orang("Budi"));
    a.detak();
    // batas 3 menit: 179 detik masih dianggap dipakai, lewat 180 detik dianggap ditinggalkan
    u.maju(179_000);
    assert_eq!(b.dipakai().unwrap().menit, 3);
    u.maju(2_000);
    assert!(b.dipakai().is_none());
    a.detak();
    b.ambil_alih();
    assert_eq!(b.detak(), None);
    // Ani kembali: mengetahui kuncinya diambil, beralih hanya-baca
    assert_eq!(a.detak(), Some("Budi".into()));
    assert!(a.hanya_baca);
    // sesi lain di komputer yang sama bukan orang lain
    let mut c = u.orang("Budi");
    c.saya.sesi = "lain".into();
    assert!(c.dipakai().is_none());
    c.detak();
    b.lepas_kunci();
    assert!(u.d.0.join("gcex.lock").exists());
    c.lepas_kunci();
    assert!(!u.d.0.join("gcex.lock").exists());
    // kunci rusak tidak menghalangi
    fs::write(u.d.0.join("gcex.lock"), "{").unwrap();
    assert!(a.dipakai().is_none());
}

#[test]
fn berkas_rusak_ditawarkan_cadangan() {
    let u = Uji::html("rusak");
    let f = u.orang("Budi");
    let p = u.d.0.join("gcex_project.json");
    let t = fs::read_to_string(&p).unwrap();
    fs::write(&p, &t[..t.len() / 2]).unwrap();
    let Isi::Rusak(e, Some((n, i))) = f.intip().unwrap() else { panic!() };
    assert!(!e.is_empty() && n.contains("_r000002_") && json::bulat(&i.meta, "rev") == 2);
    // cadangan terbaru ikut rusak → yang sebelumnya
    fs::write(u.d.0.join("backup").join(&n), "{}").unwrap();
    let Isi::Rusak(_, Some((n, _))) = f.intip().unwrap() else { panic!() };
    assert!(n.contains("_r000001_"));
    fs::remove_dir_all(u.d.0.join("backup")).unwrap();
    assert!(matches!(f.intip().unwrap(), Isi::Rusak(_, None)));
    fs::remove_file(&p).unwrap();
    assert!(matches!(f.intip().unwrap(), Isi::Kosong));
    let mut g = u.orang("x");
    g.dir = u.d.0.join("tidak-ada");
    assert!(g.intip().is_err(), "folder tidak terjangkau bukan folder kosong");
}

#[test]
fn data_rusak_diambil_dari_cadangan() {
    let u = Uji::html("data");
    fs::write(u.d.0.join("gcex_data.json"), "rusak").unwrap();
    let mut f = u.orang("Budi");
    let p = buka(&mut f);
    assert!(!p.data["topoData"].as_array().unwrap().is_empty());
    // simpanan berikutnya memperbaiki berkas utamanya
    f.simpan(&p, false, "otomatis").unwrap();
    assert!(kemas::buka(&fs::read_to_string(u.d.0.join("gcex_data.json")).unwrap()).is_ok());
    fs::write(u.d.0.join("gcex_data.json"), "rusak").unwrap();
    fs::remove_dir_all(u.d.0.join("backup")).unwrap();
    let Isi::Ada(i) = f.intip().unwrap() else { panic!() };
    assert!(f.muat_data(&i).is_none());
}

#[test]
fn pulihkan_dari_cadangan() {
    let u = Uji::html("pulih");
    let mut f = u.orang("Budi");
    let mut p = buka(&mut f);
    let site = p.site().to_string();
    p.setel_site("salah");
    f.simpan(&p, false, "otomatis").unwrap();
    Arc::make_mut(&mut p.work)["bx"] = json!({"n": 1});
    u.maju(60_000);
    let l = f.daftar_cadangan();
    assert!(l.len() >= 4 && l.windows(2).all(|w| json::teks(&w[0].meta, "savedAt") >= json::teks(&w[1].meta, "savedAt")));
    let c = l.iter().find(|c| json::bulat(&c.meta, "rev") == 2 && c.jenis == "versi").unwrap();
    assert_eq!(f.pulihkan(&mut p, c).unwrap(), Hasil::Tersimpan);
    assert_eq!(p.site(), site);
    assert_eq!(p.work["bx"]["n"], 1, "block model yang terbuka tidak berubah");
    assert_eq!(json::teks(&u.utama().meta, "why"), "pulih dari rev 2");
    assert!(f.daftar_cadangan().iter().any(|c| json::teks(&c.meta, "why") == "sebelum pulih"));
}

#[test]
fn cadangan_dipangkas() {
    let u = Uji::html("pangkas");
    let b = u.d.0.join("backup");
    for i in 0..60 {
        fs::write(b.join(format!("gcex_project_20250101-0000{i:02}_r000000_x.json")), "{}").unwrap();
        fs::write(b.join("harian").join(format!("gcex_project_2025{:02}{:02}.json", 1 + i / 28, 1 + i % 28)), "{}").unwrap();
        fs::write(b.join("harian").join(format!("gcex_project_2024{:02}{:02}.json", 1 + i / 28, 1 + i % 28)), "{}").unwrap();
    }
    fs::write(b.join("KONFLIK_20250101-000000_x.json"), "{}").unwrap();
    let mut f = u.orang("Budi");
    let p = buka(&mut f);
    f.simpan(&p, true, "simpan manual").unwrap();
    assert_eq!(u.berkas("backup", "gcex_project_").len(), 40);
    assert_eq!(u.berkas("backup/harian", "").len(), 90);
    assert_eq!(u.berkas("backup", "KONFLIK_").len(), 1);
    assert!(u.berkas("backup", "gcex_project_").iter().any(|n| n.contains("_r000003_Budi")));
}

#[test]
fn folder_terputus_tidak_dibuat_ulang() {
    let u = Uji::html("putus");
    let mut f = u.orang("Budi");
    let mut p = buka(&mut f);
    p.setel_site("x");
    let lain = u.d.0.with_extension("pindah");
    fs::rename(&u.d.0, &lain).unwrap();
    assert!(f.simpan(&p, true, "simpan manual").is_err() && !f.galat.is_empty());
    assert!(!u.d.0.exists());
    fs::rename(&lain, &u.d.0).unwrap();
    assert_eq!(f.simpan(&p, false, "coba lagi").unwrap(), Hasil::Tersimpan);
    assert!(f.galat.is_empty());
}

#[test]
fn proyek_baru_di_folder_kosong_sama_dengan_html() {
    let u = Uji::html("baru");
    let mut f = u.orang("Budi");
    let p = buka(&mut f);
    let d2 = Sementara::baru("baru2");
    let mut g = u.orang("Budi");
    g.dir = d2.0.clone();
    assert_eq!(g.simpan(&p, true, "proyek baru di folder").unwrap(), Hasil::Tersimpan);
    for n in ["gcex_data.json", "BACA_SAYA.txt", "gcex_project.json", "backup/harian", "backup/data"] {
        assert!(d2.0.join(n).exists(), "{n}");
    }
    assert!(fs::read(d2.0.join("BACA_SAYA.txt")).unwrap() == fs::read(u.d.0.join("BACA_SAYA.txt")).unwrap());
    let h = |d: &Path| json::teks(&kemas::meta_saja(&fs::read_to_string(d.join("gcex_data.json")).unwrap()).unwrap(), "hash").to_string();
    assert_eq!(h(&d2.0), h(&u.d.0));
}

#[test]
fn file_sumber_dicari_dan_disalin() {
    let u = Uji::html("sumber");
    let f = u.orang("Budi");
    let tulis = |j: &str, n: usize| {
        let p = u.d.0.join(j);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![b'x'; n]).unwrap();
    };
    tulis("backup/m.csv", 5);
    assert!(f.cari_sumber("m.csv", 5).is_none() && f.cari_dalam("m.csv", 5).is_none());
    tulis("a/b/c/m.csv", 5);
    assert!(f.cari_sumber("m.csv", 5).is_none());
    assert!(!f.cari_dalam("m.csv", 5).unwrap().1);
    assert!(f.cari_dalam("m.csv", 9).unwrap().1, "ukuran berbeda ditandai");
    let mut n = 0;
    let p = f.salin_sumber(&mut &vec![b'y'; 3_000_000][..], 3_000_000, "m.csv", &mut |a, _| { n = a; true }).unwrap();
    assert!(p == f.cari_sumber("m.csv", 3_000_000).unwrap() && n == 3_000_000);
    assert!(f.salin_sumber(&mut &b"zz"[..], 2, "m.csv", &mut |_, _| false).is_err());
    assert_eq!(fs::metadata(&p).unwrap().len(), 3_000_000, "batal tidak merusak salinan lama");
    let p = f.salin_sumber(&mut &b"zz"[..], 2, "../../luar.csv", &mut |_, _| true).unwrap();
    assert!(p.starts_with(u.d.0.join("sumber")));
    assert!(f.salin_ekspor("a.csv", b"1").unwrap().unwrap().starts_with("export/20"));
    assert!(f.salin_ekspor("a.dh3d", b"1").unwrap().is_none());
}

#[test]
fn simpanan_lokal() {
    let d = Sementara::baru("lokal");
    let k = umum::json("proyek/folder_k.json");
    let mut p = Proyek::dari_dh3d(std::str::from_utf8(&umum::b64(&k["berkas"]["VeinA_Simulasi.dh3d"])).unwrap()).unwrap();
    let (mut l, mut f) = (Lokal::buka(&d.0), Pref::buka(&d.0));
    let dev = f.teks("perangkat").to_string();
    l.simpan(&p, 1).unwrap();
    p.setel_site("berubah");
    l.simpan(&p, 2).unwrap();
    f.setel_folder(&p.nama, Some((Path::new("/x/y"), 7)));
    let (mut l, f) = (Lokal::buka(&d.0), Pref::buka(&d.0));
    assert_eq!(f.teks("perangkat"), dev);
    let e = l.daftar(&f);
    assert_eq!((e.len(), e[0].nama.as_str(), e[0].folder.as_deref()), (1, "VeinA_Simulasi", Some(Path::new("/x/y"))));
    let q = l.muat("VeinA_Simulasi").unwrap();
    assert_eq!(q.site(), "berubah");
    assert_eq!((&q.data, &q.work["bx"], q.tanggal), (&p.data, &p.work["bx"], p.tanggal));
    l.hapus("VeinA_Simulasi").unwrap();
    assert!(l.daftar(&f).is_empty());
}

#[test]
fn project_senama_yang_belum_masuk_folder_tidak_tertimpa() {
    let d = Sementara::baru("senama");
    let mut l = Lokal::buka(&d.0);
    let buka = |l: &mut Lokal, site: &str, n: u64| {
        l.mulai();
        l.simpan(&Proyek::baru("A".into(), String::new(), json!({"topoData": []}), json!({"site": site})), n).unwrap()
    };
    assert_eq!(buka(&mut l, "lama", 1), None);
    assert_eq!(buka(&mut l, "lama", 2), None, "isi sama: tidak digandakan");
    let geser = buka(&mut l, "baru", 3).expect("yang lama diamankan");
    assert_eq!((l.muat(&geser).unwrap().site(), l.muat("A").unwrap().site()), ("lama", "baru"));
    // yang sudah ada di folder proyek boleh diganti; tanda untuk perubahan yang lebih lama diabaikan
    l.di_folder("A", 3);
    assert_eq!(buka(&mut l, "dari folder", 4), None);
    l.di_folder("A", 3);
    assert!(buka(&mut l, "x", 5).is_some());
}

/// Bila project lama tidak bisa diamankan, simpanan-simpanan berikutnya tidak boleh menimpanya.
#[test]
fn gagal_mengamankan_tidak_menimpa() {
    let d = Sementara::baru("gagalaman");
    let p = |s: &str| Proyek::baru("A".into(), String::new(), json!({}), json!({"site": s}));
    let mut l = Lokal::buka(&d.0);
    l.simpan(&p("lama"), 1).unwrap();
    l.mulai();
    // rename folder digagalkan: folder "proyek" dibuat hanya-baca tidak berlaku untuk root, jadi dipakai titik kait berupa mount
    let dir = fs::read_dir(d.0.join("proyek")).unwrap().next().unwrap().unwrap().path();
    if !std::process::Command::new("mount").args(["--bind".as_ref(), dir.as_os_str(), dir.as_os_str()]).status().is_ok_and(|s| s.success()) {
        eprintln!("mount tidak tersedia; kasus ini tidak diuji di sini");
        return;
    }
    let r = (l.simpan(&p("baru"), 2), l.simpan(&p("baru 2"), 3), l.muat("A").unwrap().site().to_string());
    std::process::Command::new("umount").arg(&dir).status().unwrap();
    assert!(r.0.is_err() && r.1.is_err());
    assert_eq!(r.2, "lama");
    assert!(l.simpan(&p("baru 3"), 4).unwrap().is_some(), "berhasil begitu penghalangnya hilang");
}

/// Project yang dibaca sebelum simpanan sesi ini sendiri masuk: tetap konflik, bukan menimpa.
#[test]
fn versi_lama_dari_sesi_sendiri_tetap_konflik() {
    let u = Uji::html("sendiri");
    let (mut a, mut b) = (u.orang("Budi"), u.orang("Budi"));
    let (mut p, mut q) = (buka(&mut a), buka(&mut b));
    p.setel_site("pekerjaan saya");
    a.simpan(&p, false, "otomatis").unwrap();
    q.setel_site("dari isi lama");
    assert_eq!(b.simpan(&q, false, "otomatis").unwrap(), Hasil::Konflik);
    assert_eq!(u.utama().body["work"]["site"], "pekerjaan saya");
}

#[test]
fn separuh_emoji_dari_js_terbaca() {
    let u = Uji::html("surogat");
    let f = u.d.0.join("gcex_project.json");
    let t = fs::read_to_string(&f).unwrap();
    let i = t.find(",\"body\":").unwrap();
    // nama pengguna terpotong di tengah emoji, dan site juga
    let body = t[i + 8..t.len() - 1].trim_end().replacen("\"site\":\"", "\"site\":\"\\ud83d \\ud83d\\ude00 \\\\ud83d ", 1);
    let meta = json!({"format": "gcex-project", "version": 2, "name": "V", "rev": 9, "savedAt": "2026-12-01T00:00:00.000Z", "savedBy": "@@", "session": "z"});
    fs::write(&f, kemas::kemas(meta, &body).replace("@@", "Ani \\ud83d")).unwrap();
    let mut a = u.orang("Budi");
    let p = buka(&mut a);
    assert_eq!(a.base, 9);
    assert!(p.site().starts_with("\u{fffd} 😀 \\ud83d "), "{}", p.site());
    // meta seperti itu juga dikenali saat menyimpan: rev 9 tidak ditimpa oleh versi lama
    let mut b = u.orang("Cici");
    b.base = 2;
    assert_eq!(b.simpan(&p, true, "x").unwrap(), Hasil::Konflik);
}
