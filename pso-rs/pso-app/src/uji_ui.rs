//! Uji asap UI tanpa layar: setiap viewport / panel dilukis sekali lewat `egui::Context::run_ui` tanpa panik.
use crate::*;
use eframe::egui;

fn tunggu(a: &mut App, ctx: &egui::Context) { for _ in 0..6000 { a.terima_kerja(ctx); if !a.sibuk() { return; } std::thread::sleep(std::time::Duration::from_millis(10)); } panic!("kerja tak selesai"); }

fn lukis(a: &mut App, ctx: &egui::Context) {
    let mut raw = egui::RawInput::default();
    raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1480.0, 900.0)));
    let _ = ctx.run_ui(raw, |ui| {
        egui::Panel::top("m").show(ui, |ui| a.bilah_menu(ui));
        egui::Panel::top("a").show(ui, |ui| a.bilah_alat(ui));
        egui::Panel::bottom("s").show(ui, |ui| a.bilah_status(ui));
        egui::Panel::left("l").show(ui, |ui| a.pohon(ui));
        egui::Panel::right("r").show(ui, |ui| a.properti(ui));
        egui::CentralPanel::no_frame().show(ui, |ui| a.viewport(ui));
    });
    a.kartu_demo(ctx);
}

#[test]
fn semua_viewport_terlukis() {
    let ctx = egui::Context::default();
    let mut a = App::baru();
    a.siapkan_model_awal();
    for vp in [Vp::Bagi, Vp::Peta, Vp::Penampang, Vp::Grafik, Vp::Log, Vp::D3, Vp::Sens] { a.vp = vp; lukis(&mut a, &ctx); lukis(&mut a, &ctx); }
    a.jalankan(&ctx); tunggu(&mut a, &ctx);
    assert!(a.ada_hasil(), "optimasi harus menghasilkan shell");
    for lap in [Lapisan::Topo, Lapisan::Kadar, Lapisan::Shell] { a.lap = lap; for vp in [Vp::Bagi, Vp::Grafik, Vp::D3, Vp::Sens] { a.vp = vp; lukis(&mut a, &ctx); } }
    for b in [Blok3::Tidak, Blok3::Semua, Blok3::Shell] { a.blok3 = b; a.vp = Vp::D3; lukis(&mut a, &ctx); }
    a.arah_ew = false; a.posisi = 3; a.vp = Vp::Penampang; lukis(&mut a, &ctx);
    a.tab_kanan = TabKanan::Data; lukis(&mut a, &ctx);
    for g in a.s.skema.iter().map(|g| g.grup.clone()).collect::<Vec<_>>() { a.grup = g; a.tab_kanan = TabKanan::Prop; lukis(&mut a, &ctx); }
    a.grup = "*".into(); lukis(&mut a, &ctx);
    a.bhs = pso_core::i18n::Bahasa::En; lukis(&mut a, &ctx);
}

#[test]
fn demo_berjalan_sampai_selesai() {
    let ctx = egui::Context::default();
    let mut a = App::baru();
    a.siapkan_model_awal();
    let (tema0, bhs0, latar0) = (a.tema, a.bhs, a.latar);
    a.mulai_demo(&ctx);
    assert!(a.demo.is_some());
    for _ in 0..4000 {
        if let Some(d) = &mut a.demo { d.laju = 8.0; d.t += 0.5; }
        lukis(&mut a, &ctx);
        a.demo_langkah(&ctx);
        if a.sibuk() { tunggu(&mut a, &ctx); }
        if a.demo.is_none() { break; }
    }
    assert!(a.demo.is_none(), "demo harus selesai");
    let h = a.demo_terakhir.clone().expect("hasil demo");
    let g = |k: &str| h.get(k).cloned().unwrap_or(serde_json::Value::Null);
    println!("hasil demo: {}", serde_json::to_string(&h.iter().filter(|(k, _)| !k.starts_with('_')).collect::<std::collections::BTreeMap<_, _>>()).unwrap());
    assert!(g("model").as_array().is_some_and(|v| v.len() == 3), "langkah Block model");
    assert_eq!(g("wilayah"), serde_json::json!(true), "wilayah poligon demo");
    assert!(g("n").as_u64().unwrap_or(0) >= 1, "optimasi menghasilkan shell");
    assert!(a.ada_hasil());
    assert!(g("zoomPeta12").as_f64().unwrap_or(0.0) > 1.0, "kamera peta zoom ke shell");
    assert!(g("zoomPeta6").as_f64().unwrap_or(0.0) >= 1.0, "kamera peta ke wilayah");
    assert!(g("zoomPen").as_f64().unwrap_or(0.0) > 1.0, "kamera penampang ke shell");
    assert_eq!(g("npv"), serde_json::json!(true));
    assert!(g("putar3d").as_f64().unwrap_or(0.0) > 2.0, "3D diputar");
    let e = g("ekspor"); assert!(e[0].as_u64().unwrap_or(0) >= 1 && e[1].as_u64().unwrap_or(0) >= 1, "ekspor STR & outline disiapkan");
    let m = g("mdl"); assert_eq!(m["nEkspor"], m["nImpor"], ".mdl bolak-balik"); assert_eq!(m["nImpor"], serde_json::json!(24 * 20 * 12));
    let l = g("lengkapi"); let (s1, s2) = (l["sebelum"].as_array().unwrap(), l["sesudah"].as_array().unwrap());
    assert!(s2[0].as_u64() > s1[0].as_u64() && s2[2].as_u64() > s1[2].as_u64(), "Lengkapi grid memperluas grid: {l}");
    let k = g("kbm"); assert!(k["blok"].as_u64().unwrap_or(0) > 0 && k["blok"].as_u64() < k["total"].as_u64(), "KBM: {k}");
    for x in ["kiri", "kanan", "bahasa", "latar", "tema"] { assert_eq!(g(x), serde_json::json!(true), "langkah Tampilan: {x}"); }
    assert_eq!((a.tema, a.bhs, a.latar, a.kiri, a.kanan), (tema0, bhs0, latar0, true, true), "tampilan dipulihkan sesudah demo");
}

#[test]
fn demo_dapat_dihentikan_dan_dilewati() {
    let ctx = egui::Context::default();
    let mut a = App::baru();
    a.mulai_demo(&ctx);
    a.demo_langkah(&ctx);
    if let Some(d) = &mut a.demo { d.jeda = true; }
    for _ in 0..5 { a.demo_langkah(&ctx); }
    assert_eq!(a.demo.as_ref().unwrap().langkah, 0, "jeda menahan langkah");
    a.demo_maju_uji(); a.demo_langkah(&ctx);
    assert_eq!(a.demo.as_ref().unwrap().langkah, 1, "lewati");
    a.demo_selesai();
    assert!(a.demo.is_none());
}

#[test]
fn gerbang_syarat_dan_lisensi() {
    use base64::Engine;
    use crate::gerbang::{Gerbang, Lis};
    use pso_core::lisensi::{self, Penyimpan};
    let d: serde_json::Value = serde_json::from_str(include_str!("../../data/mesin/lisensi_k.json")).unwrap();
    let der = base64::engine::general_purpose::STANDARD.decode(d["pub_spki"].as_str().unwrap()).unwrap();
    let pk = ed25519_dalek::VerifyingKey::from_bytes(der[der.len() - 32..].try_into().unwrap()).unwrap();
    let dir = std::env::temp_dir().join(format!("pso_gerbang_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let hari = d["hari"].as_str().unwrap().to_string();
    let p = Penyimpan::dengan(&dir, d["mid"].as_str().unwrap().into(), pk, Box::new(move || hari.clone()));
    let ctx = egui::Context::default();
    let mut a = App::baru();
    a.lis = Some(Lis::dengan(p, dir.clone()));
    a.hitung_gerbang();
    assert_eq!(a.gerbang, Gerbang::Syarat, "syarat belum disetujui");
    let gambar = |a: &mut App| { let mut raw = egui::RawInput::default(); raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 800.0))); let _ = ctx.run_ui(raw, |ui| a.tampil_gerbang(ui)); };
    gambar(&mut a);
    lisensi::setujui_syarat(&dir, "2026-01-01T00:00:00.000Z").unwrap();
    a.hitung_gerbang();
    assert_eq!(a.gerbang, Gerbang::Aktivasi, "belum ada lisensi");
    gambar(&mut a);
    let l = a.lis.as_mut().unwrap();
    let r = l.p.aktifkan(d["kunci"]["lain_app"].as_str().unwrap(), lisensi::KODE_APP);
    assert!(!r.ok && r.alasan.contains("tidak berlaku untuk Pit Shell Optimization"));
    assert!(l.p.aktifkan(d["kunci"]["sah"].as_str().unwrap(), lisensi::KODE_APP).ok);
    a.hitung_gerbang();
    assert_eq!(a.gerbang, Gerbang::Buka, "lisensi sah membuka aplikasi");
    // dialog Bantuan > Lisensi terlukis; hapus lisensi mengembalikan gerbang aktivasi
    a.dialog = Some(Dialog::Lisensi);
    lukis(&mut a, &ctx);
    a.dialog_aktif(&ctx);
    a.lis.as_ref().unwrap().p.hapus();
    a.hitung_gerbang();
    assert_eq!(a.gerbang, Gerbang::Aktivasi);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ikon_jendela_terbaca() {
    let i = crate::ikon_jendela();
    assert_eq!((i.width, i.height), (256, 256));
    assert_eq!(i.rgba.len(), 256 * 256 * 4);
}

/// 3D: wireframe GC dari pasangan .str + .dtm (permukaan shell hasil ekspor dipakai sebagai solid sintetis) dan sampel bor.
#[test]
fn wireframe_dan_bor_di_3d() {
    let ctx = egui::Context::default();
    let mut a = App::baru();
    a.jalankan(&ctx); tunggu(&mut a, &ctx);
    let berkas = a.s.ekspor_str("21-Dec-26").expect("ekspor STR+DTM");
    assert_eq!(berkas.len(), 2);
    a.s.set_berkas("wfGC", berkas.clone()).expect("wireframe GC termuat");
    a.s.sampel = vec![1000.0, 2000.0, 150.0, 1.2, 1010.0, 2010.0, 140.0, 0.3];
    a.vp = Vp::D3;
    for wf in [true, false] { a.l3_wf = wf; lukis(&mut a, &ctx); }
    let n = a.s.wireframe()[0].1.t.len() / 3;
    assert!(n > 0 && a.segitiga_vein() == n, "semua segitiga wireframe GC ikut dilukis");
}

/// Panduan pengguna tertanam di exe dan tampil lewat F1 / Bantuan > Panduan pengguna (0.1.3).
#[test]
fn panduan_tertanam_dan_tampil() {
    assert!(crate::ui_atas::PANDUAN.starts_with("# Panduan Penggunaan"));
    for kata in ["Pemasangan", "lisensi", "Demo terpandu", "Pintasan papan ketik", "F1"] { assert!(crate::ui_atas::PANDUAN.contains(kata), "{kata}"); }
    let ctx = egui::Context::default();
    let mut a = App::baru();
    let mut raw = egui::RawInput::default();
    raw.events.push(egui::Event::Key { key: egui::Key::F1, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
    let _ = ctx.run_ui(raw, |ui| a.pintasan(ui.ctx()));
    assert_eq!(a.dialog, Some(Dialog::Panduan), "F1 membuka panduan");
    lukis(&mut a, &ctx);
    let _ = ctx.run_ui(egui::RawInput::default(), |ui| a.dialog_aktif(ui.ctx())); // dialog panduan dilukis tanpa panik
    assert_eq!(a.dialog, Some(Dialog::Panduan));
}

/// Setiap teks di layar punya glyph (egui 0.38 memindah fon simbol ke fitur `monochrome_emoji_fonts`; tanpa itu tombol
/// ◧ ◨ ⛶ ◐ ▶ tampil sebagai kotak kosong di exe). Harness kittest memakai MissingGlyphPolicy::Panic.
#[test]
fn semua_glyph_tersedia() {
    use egui_kittest::Harness;
    let mut a = App::baru();
    { let c = egui::Context::default(); a.jalankan(&c); tunggu(&mut a, &c); }
    let mut h = Harness::builder().with_size(egui::vec2(1480.0, 900.0)).with_context_setup(crate::tema::pasang_fon).build_ui_state(|ui, app: &mut App| app.tampil(ui), a);
    for vp in [Vp::Bagi, Vp::Peta, Vp::Penampang, Vp::Grafik, Vp::Log, Vp::D3, Vp::Sens] { h.state_mut().vp = vp; h.run_steps(2); }
    for d in [Dialog::Lisensi, Dialog::Panduan, Dialog::Tentang, Dialog::Pintasan, Dialog::Konfirmasi(Tunda::Baru), Dialog::Galat("x".into()), Dialog::Nama] { h.state_mut().dialog = Some(d); h.run_steps(2); }
    h.state_mut().dialog = None;
    h.state_mut().bhs = Bahasa::En; h.run_steps(2);
    for g in [gerbang::Gerbang::Syarat, gerbang::Gerbang::Aktivasi] { h.state_mut().gerbang = g; h.run_steps(2); }
}

/// Panel Properti tidak boleh melebar sendiri: satuan panjang ("USD/t per bench") dulu membuat isian + satuan lebih lebar
/// dari panel, panel ikut melebar tiap bingkai sampai batas 620 px dan label di kiri terpotong.
#[test]
fn panel_properti_tidak_melebar() {
    use egui_kittest::{Harness, kittest::Queryable};
    let mut h = Harness::builder().with_size(egui::vec2(1480.0, 900.0)).with_context_setup(crate::tema::pasang_fon).build_ui_state(|ui, app: &mut App| app.tampil(ui), App::baru());
    let mut kiri = Vec::new();
    for g in ["Ekonomi", "Topografi", "Jadwal & NPV", "Jenis optimasi", "*"] {
        h.state_mut().pilih_grup(g, None);
        h.run_steps(30);
        let l = h.query_all_by_label("Properti").map(|n| n.rect().left()).fold(f32::MAX, f32::min);
        kiri.push((g, l));
    }
    for (g, l) in kiri { assert!(l >= 1480.0 - 340.0, "grup {g}: panel Properti melebar, tepi kiri {l} (bawaan 330 px)"); }
}

/// Saat aplikasi dibuka (dan Proyek baru) jendela tampilan kosong: tidak ada block model sintetis bawaan.
#[test]
fn tampilan_kosong_saat_mulai() {
    let mut a = App::baru();
    assert!(a.s.model.is_none(), "model bawaan dibangun saat mulai");
    a.siapkan_model_awal();
    assert!(a.s.model.is_some());
    a.baru_proyek();
    assert!(a.s.model.is_none(), "Proyek baru menyisakan model");
}

/// Hillshade topografi: lereng menghadap cahaya (barat laut) lebih terang dari datar, datar lebih terang dari lereng
/// membelakangi cahaya (tenggara); tekstur peta tidak lagi rata per warna ketinggian.
#[test]
fn hillshade_topografi() {
    use crate::ui_vp::hillshade;
    let (az, alt) = (315f64.to_radians(), 45f64.to_radians());
    let datar = hillshade(0.0, 0.0, az, alt);
    let ke_bl = hillshade(0.5, -0.5, az, alt); // naik ke timur & turun ke utara = menghadap barat laut
    let ke_tg = hillshade(-0.5, 0.5, az, alt);
    assert!((datar - alt.sin()).abs() < 1e-9);
    assert!(ke_bl > datar && datar > ke_tg, "{ke_bl} {datar} {ke_tg}");
    // peta dilukis dengan tekstur hillshade tanpa galat
    let mut a = App::baru(); a.siapkan_model_awal(); a.vp = Vp::Peta;
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1480.0, 900.0)).with_context_setup(crate::tema::pasang_fon).build_ui_state(|ui, app: &mut App| app.tampil(ui), a);
    h.run_steps(3);
}

/// Bahasa Inggris: label yang tampil (bilah alat, tab viewport, project tree, status, panel properti setiap grup) tidak
/// boleh tertinggal berbahasa Indonesia. Dulu "Baru / Buka / Simpan / Muat parameter", tab "Bagi / Peta level", lencana
/// "proyek" dan status "Siap." tidak diterjemahkan.
#[test]
fn label_inggris_lengkap() {
    use egui_kittest::kittest::{NodeT, Queryable};
    let indo = ["Baru", "Buka", "Simpan", "Muat", "Bagi", "Peta", "proyek", "sintetis", "Siap", "Penampang", "Grafik", "Pilih", "berkas", "Hapus",
        "Tidak", "dan", "Lapisan", "blok", "Jalankan", "Selesai", "Wilayah", "Sumber", "Sembunyikan", "Semua", "Tampilan", "Kadar", "Kedalaman", "Termuat", "Logam", "Blok", "Nilai", "Umur", "terbaik", "lantai", "layak"];
    let mut a = App::baru(); a.bhs = pso_core::i18n::Bahasa::En;
    // dengan hasil optimasi: tab Data (tabel shell) dan kendali 3D ikut diperiksa
    let ctx = egui::Context::default(); a.siapkan_model_awal(); a.jalankan(&ctx); tunggu(&mut a, &ctx); assert!(a.ada_hasil());
    let grup: Vec<String> = a.s.skema.iter().map(|g| g.grup.clone()).collect();
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1480.0, 900.0)).with_context_setup(crate::tema::pasang_fon).build_ui_state(|ui, app: &mut App| app.tampil(ui), a);
    let mut salah = std::collections::BTreeSet::new();
    let mut periksa = |h: &mut egui_kittest::Harness<App>| {
        h.run_steps(2);
        for n in h.query_all(egui_kittest::kittest::By::new().predicate(|_| true)) {
            let an = n.accesskit_node();
            for l in [an.label(), an.value()].into_iter().flatten() {
                if l.split(|c: char| !c.is_alphanumeric()).any(|w| indo.contains(&w)) { salah.insert(l.to_string()); }
            }
        }
    };
    for vp in [Vp::Bagi, Vp::Peta, Vp::D3] { h.state_mut().vp = vp; periksa(&mut h); }
    h.state_mut().tab_kanan = TabKanan::Data; periksa(&mut h); h.state_mut().tab_kanan = TabKanan::Prop;
    for g in grup { h.state_mut().grup = g; periksa(&mut h); }
    h.state_mut().s.nilai.insert("sumber".into(), serde_json::json!("proyek"));
    h.state_mut().s.set_berkas("collarGC", vec![("c.csv".into(), b"HOLEID,X,Y,Z\nA,1,2,3\n".to_vec())]).unwrap();
    h.state_mut().grup = "Data bor & wireframe".into(); periksa(&mut h);
    // pushback: tabel kandidat lantai (dulu "RL lantai" dan "(tak layak)" tertinggal)
    let mut b = App::baru(); b.bhs = pso_core::i18n::Bahasa::En; b.siapkan_model_awal();
    b.s.nilai.insert("mode".into(), serde_json::json!("pushback")); b.s.nilai.insert("lebarLantai".into(), serde_json::json!(15));
    b.jalankan(&ctx); tunggu(&mut b, &ctx); assert!(b.s.hasil.as_ref().is_some_and(|x| !x.k.kandidat.is_empty()), "pushback tanpa kandidat");
    b.tab_kanan = TabKanan::Data;
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1480.0, 900.0)).with_context_setup(crate::tema::pasang_fon).build_ui_state(|ui, app: &mut App| app.tampil(ui), b);
    periksa(&mut h);
    for t in ["Siap.", "proyek", "sintetis", "Topografi", "Kadar maks. kolom", "Kedalaman shell", "tak layak"] { if pso_core::i18n::terjemah(pso_core::i18n::Bahasa::En, t) == t { salah.insert(t.to_string()); } }
    assert!(salah.is_empty(), "label belum diterjemahkan: {salah:?}");
    // angka mengikuti bahasa seperti HTML toLocaleString (dulu selalu gaya Indonesia: 1.296.000 / 195,0)
    use pso_core::sesi::fmt_angka;
    assert_eq!((fmt_angka(1296000.0, 0, true), fmt_angka(195.0, 1, true), fmt_angka(-1234.56, 2, true)), ("1,296,000".into(), "195.0".into(), "-1,234.56".into()));
    assert_eq!((fmt_angka(1296000.0, 0, false), fmt_angka(195.0, 1, false)), ("1.296.000".into(), "195,0".into()));
}

/// Digitasi poligon: klik ganda untuk menutup sesudah klik-klik titik yang cepat. Dulu poligon tidak tertutup karena egui
/// menghitung klik kedua sebagai klik TIGA kali (jeda klik sebelumnya < 0,3 s, tanpa melihat jarak) sehingga
/// `double_clicked()` salah; klik cepat di tempat berbeda tetap titik terpisah.
#[test]
fn digitasi_klik_cepat_bukan_klik_ganda() {
    use egui::{Event, PointerButton, Modifiers, pos2};
    let mut a = App::baru(); a.siapkan_model_awal(); a.vp = Vp::Peta;
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1480.0, 900.0)).with_step_dt(1.0 / 60.0).with_context_setup(crate::tema::pasang_fon).build_ui_state(|ui, app: &mut App| app.tampil(ui), a);
    h.run_steps(3);
    h.state_mut().alat_wilayah(AlatPeta::Poligon);
    h.run_steps(2);
    let c = h.state().peta_layar.expect("peta tampil").0.center();
    let klik = |h: &mut egui_kittest::Harness<App>, p: egui::Pos2| {
        h.input_mut().events.push(Event::PointerMoved(p)); h.step();
        h.input_mut().events.push(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }); h.step();
        h.input_mut().events.push(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }); h.step();
    };
    let titik = [pos2(c.x - 120.0, c.y - 80.0), pos2(c.x + 110.0, c.y - 90.0), pos2(c.x + 130.0, c.y + 90.0), pos2(c.x - 100.0, c.y + 100.0)];
    for p in titik { klik(&mut h, p); }
    let n = h.state().digit.as_ref().map(|d| d.p.len());
    assert_eq!(n, Some(4), "klik cepat di tempat berbeda menutup poligon (titik: {n:?}, wilayah: {:?})", h.state().s.wilayah.is_some());
    h.state_mut().kam_peta.z = 2.0;
    let pos0 = h.state().posisi;
    // klik titik terakhir > 0,3 s sesudah titik sebelumnya: egui menghitung klik ganda penutup sebagai klik ganda biasa
    h.run_steps(30);
    let akhir = pos2(c.x - 140.0, c.y + 10.0);
    klik(&mut h, akhir); klik(&mut h, akhir);
    h.run_steps(2);
    assert!(h.state().digit.is_none(), "klik ganda di satu tempat tidak menutup poligon: {:?} {:?}", h.state().digit.as_ref().map(|d| d.p.len()), h.state().s.status.0);
    let w = h.state().s.wilayah.as_ref().expect("wilayah poligon terbentuk");
    assert_eq!(w["P"].as_array().map(|p| p.len()), Some(5), "{w}");
    assert_eq!(h.state().kam_peta.z, 2.0, "klik ganda penutup poligon ikut mereset zoom peta");
    assert_eq!(h.state().posisi, pos0, "klik penutup poligon ikut memindah garis penampang");
}

/// Audit menu 0.1.7 (= HTML 0.1.14): impor dari menu Data bekerja di setiap sumber data. Dulu item yang isiannya tersembunyi
/// (mis. Collar GC saat sumber sintetis, Pit eksisting saat mode pit "Tidak ada") hanya memberi galat "Berkas ini tidak
/// dipakai pada pilihan sekarang". Sekarang pilihan yang dibutuhkan disesuaikan; ganti sumber data meminta konfirmasi dulu.
#[test]
fn impor_menu_data_setiap_sumber() {
    let ids = ["collarGC", "surveyGC", "assayGC", "collarEXP", "surveyEXP", "assayEXP", "wfGC", "wfEXP", "csvBM", "dtmTopo", "dtmPit", "strKoridor", "strWilayah"];
    let mut gagal = vec![];
    for sumber in ["sintetis", "proyek", "csv"] {
        for id in ids {
            let mut a = App::baru();
            a.set_nilai_teks("sumber", sumber); a.set_nilai_teks("modePit", "tidak"); a.set_nilai_teks("veinAktif", "tidak");
            a.impor_menu(id);
            // ganti sumber data: konfirmasi diminta, lalu dijawab "Ya"
            if let Some(Dialog::Konfirmasi(Tunda::Impor(t))) = a.dialog.clone() { assert_eq!(t, id); a.dialog = None; a.impor_lanjut(id); }
            let terlihat = a.s.skema.iter().flat_map(|g| g.item.iter()).find(|i| i.id == id).is_some_and(|i| i.terlihat(&a.s.nilai));
            if !terlihat || a.s.status.0.contains("tidak dipakai") { gagal.push(format!("{sumber}:{id}")); }
        }
    }
    assert!(gagal.is_empty(), "impor menu gagal: {gagal:?}");
    // sumber sudah sesuai: tanpa konfirmasi; mode pit disetel ke STR + DTM dan grup Pit eksisting terbuka
    let mut a = App::baru(); a.set_nilai_teks("modePit", "tidak");
    a.impor_menu("dtmPit");
    assert!(a.dialog.is_none() && a.s.s("modePit") == "dtm" && a.grup == "Pit eksisting", "{:?} {} {}", a.dialog, a.s.s("modePit"), a.grup);
    let mut a = App::baru(); a.set_nilai_teks("sumber", "sintetis");
    a.impor_menu("collarGC");
    assert!(matches!(a.dialog, Some(Dialog::Konfirmasi(Tunda::Impor(_)))) && a.s.s("sumber") == "sintetis", "sumber diganti tanpa konfirmasi");
}

/// Grup yang tidak punya isian pada pilihan sekarang disembunyikan dari tree dan nonaktif di menu Model; grup data
/// (bor & wireframe, topografi, pit, CSV) tidak lagi ganda di cabang parameter.
#[test]
fn grup_tree_sesuai_sumber() {
    let mut a = App::baru();
    a.set_nilai_teks("sumber", "sintetis");
    assert!(a.grup_tampil("Sumber & grid block model") && !a.grup_tampil("Estimasi kadar") && !a.grup_tampil("Vein konseptual"));
    a.set_nilai_teks("sumber", "proyek");
    assert!(a.grup_tampil("Estimasi kadar") && a.grup_tampil("Vein konseptual") && a.grup_tampil("Data bor & wireframe"));
    for g in crate::ui_pohon::TREE_PEMODELAN.iter().chain(crate::ui_pohon::TREE_OPTIMASI.iter()) {
        assert!(a.s.skema.iter().any(|x| x.grup == *g), "grup {g} tidak ada di skema");
        assert!(!["Data bor & wireframe", "Topografi", "Pit eksisting", "Block model (CSV / .mdl)"].contains(g), "grup data {g} ganda di cabang parameter");
    }
    // dialog konfirmasi impor terlukis tanpa galat (ID / EN)
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1480.0, 900.0)).with_context_setup(crate::tema::pasang_fon).build_ui_state(|ui, app: &mut App| app.tampil(ui), App::baru());
    h.state_mut().dialog = Some(Dialog::Konfirmasi(Tunda::Impor("csvBM".into()))); h.run_steps(2);
    h.state_mut().bhs = pso_core::i18n::Bahasa::En; h.run_steps(2);
}

/// Kedalaman kamera 3D: titik yang lebih dekat ke pengamat bernilai lebih BESAR (dipakai uji z-buffer).
#[test]
fn kamera_3d_dekat_lebih_besar() {
    let k = ui_3d::buat_kamera(&Kam3 { yaw: 0.0, pitch: 0.5, jarak: 1.0, t: [0.0; 3] }, egui::Pos2::ZERO, 100.0, 100.0);
    // yaw 0 = melihat ke utara dari selatan-atas: titik selatan & titik tinggi lebih dekat
    assert!(k.proy([0.0, -10.0, 0.0]).1 > k.proy([0.0, 10.0, 0.0]).1);
    assert!(k.proy([0.0, 0.0, 10.0]).1 > k.proy([0.0, 0.0, -10.0]).1);
}

/// Berkas latihan demo langsung: skenario terbaca, semua berkasnya ada, dan isinya fiktif (tanpa data perusahaan di repo publik).
#[test]
fn skenario_demo_lengkap_dan_fiktif() {
    let (sk, b) = naskah_pushback::skenario_uji();
    for n in sk.topo.iter().chain(&sk.pit).chain(&sk.wf).chain(&sk.wf2).chain(&sk.koridor).chain([&sk.collar, &sk.survey, &sk.assay]) { assert!(b.contains_key(n), "{n}"); }
    assert!(sk.asal[0].contains("fictitious") && sk.asal[1].contains("fiktif"));
    let c = String::from_utf8(b[&sk.collar].clone()).unwrap();
    assert!(c.lines().skip(1).all(|l| l.starts_with("LT") && l.split(',').nth(1).unwrap().starts_with("50")), "Hole ID & koordinat latihan");
}

/// Topografi, pit dan bor tampil begitu dimuat (≤ 0.1.7: viewport kosong sampai optimasi dijalankan); lepas berkas = kosong lagi.
#[test]
fn berkas_termuat_langsung_tampil() {
    let (sk, b) = naskah_pushback::skenario_uji();
    let f = |l: &[String]| l.iter().map(|n| (n.clone(), b[n].clone())).collect::<Vec<_>>();
    let ctx = egui::Context::default();
    let mut a = App::baru();
    assert!(a.model_tampil().is_none());
    for (k, v) in [("sumber", "proyek"), ("modeTopo", "dtm"), ("modePit", "dtm"), ("kolomKadar", "AU_PPM")] { a.s.nilai.insert(k.into(), v.into()); }
    a.s.set_berkas("dtmTopo", f(&sk.topo)).unwrap();
    let m = a.model_tampil().expect("topografi tampil");
    assert!(m.topo.iter().filter(|z| z.is_finite()).count() > m.topo.len() * 9 / 10 && m.pit.is_none());
    a.s.set_berkas("dtmPit", f(&sk.pit)).unwrap();
    let m = a.model_tampil().unwrap();
    assert!(m.pit.as_ref().unwrap().iter().zip(&m.topo).any(|(p, t)| p < &(t - 50.0)), "pit terlihat di bawah topografi");
    a.s.set_berkas("collarEXP", f(&[sk.collar.clone()])).unwrap(); a.s.set_berkas("assayEXP", f(&[sk.assay.clone()])).unwrap();
    a.model_tampil(); assert!(!a.s.sampel.is_empty() && !a.s.lubang.is_empty(), "bor tampil");
    for vp in [Vp::D3, Vp::Peta] { a.vp = vp; lukis(&mut a, &ctx); }
    for id in ["dtmTopo", "dtmPit", "collarEXP", "assayEXP"] { a.s.hapus_berkas(id); }
    assert!(a.model_tampil().is_none());
}

/// Baris project tree punya nama & peran di pohon aksesibilitas (pembaca layar dan naskah demo mencarinya dari teksnya).
#[test]
fn project_tree_terbaca_aksesibilitas() {
    use egui_kittest::kittest::Queryable;
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1480.0, 900.0)).with_context_setup(crate::tema::pasang_fon).build_ui_state(|ui, app: &mut App| app.tampil(ui), App::baru());
    h.run_steps(3);
    h.get_by_label("Lereng").click();
    h.run_steps(3);
    assert_eq!(h.state().grup, "Lereng");
}

/// Demo langsung dijalankan dengan jam buatan sampai data termuat, lalu Esc: tanpa langkah gagal, dan proyek pengguna kembali utuh.
#[test]
fn demo_langsung_memuat_data_dan_mengembalikan_proyek() {
    let mut a = App::baru();
    a.s.nilai.insert("namaProyek".into(), "Milik pengguna".into());
    a.s.nilai.insert("harga".into(), serde_json::json!(1234.0));
    a.pamer = Some("pushback");
    let ctx = egui::Context::default();
    tema::pasang_fon(&ctx);
    let mut jam = 0.0;
    let mut langkah = |a: &mut App, esc: bool| {
        jam += 0.05;
        let mut raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1536.0, 864.0))), time: Some(jam), ..Default::default() };
        if esc { raw.events.push(egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }); }
        eframe::App::raw_input_hook(a, &ctx, &mut raw);
        let mut o = ctx.run_ui(raw, |ui| a.tampil(ui));
        eframe::App::output_hook(a, &ctx, &mut o);
    };
    for _ in 0..4000 {
        langkah(&mut a, false);
        if a.s.f("harga") == 3000.0 { break; }
    }
    assert_eq!(a.s.f("harga"), 3000.0, "kursor mengetik harga sesudah semua berkas dimuat");
    assert_eq!(a.s.berkas.len(), 6);
    assert!(a.naskah.as_ref().unwrap().gagal.is_empty(), "{:?}", a.naskah.as_ref().unwrap().gagal);
    langkah(&mut a, true);
    for _ in 0..5 { langkah(&mut a, false); }
    assert!(a.naskah.is_none() && a.lama.is_none());
    assert_eq!((a.s.nama_proyek().as_str(), a.s.f("harga"), a.s.berkas.len()), ("Milik pengguna", 1234.0, 0));
}

/// Popup berkas demo: isi folder sesuai jenis berkas, banyak berkas lewat Ctrl+A, dan yang dipilih benar-benar termuat; ekspor dan
/// simpan proyek juga memakai popup (dialog sistem tidak dibuka, tidak ada yang ditulis). Log Inggris tidak menyisakan teks Indonesia.
#[test]
fn popup_berkas_demo() {
    let ctx = egui::Context::default();
    let mut a = App::baru();
    a.bhs = Bahasa::En;
    a.siapkan_pamer(&ctx, "pushback");
    let (sk, b) = naskah_pushback::skenario_uji();
    a.isi_disk(&sk, &b);
    for (k, v) in [("sumber", "proyek"), ("modeTopo", "dtm")] { a.s.nilai.insert(k.into(), v.into()); }
    a.impor("collarEXP");
    let d = a.dialog_demo.clone().expect("popup terbuka");
    assert!(d.folder.ends_with("Drillholes") && d.isi.len() == 3 && a.s.berkas.is_empty());
    a.dialog_demo = None;
    a.impor("wfEXP");
    let n = a.dialog_demo.as_ref().unwrap().isi.len();
    assert_eq!(n, sk.wf.len());
    a.dialog_demo.as_mut().unwrap().isi[0].2 = true;
    let mut langkah = |a: &mut App, ev: Vec<egui::Event>| {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1536.0, 864.0))), events: ev, ..Default::default() };
        let _ = ctx.run_ui(raw, |ui| { let c = ui.ctx().clone(); a.vp_rect = c.content_rect(); a.tampil_dialog_demo(&c); });
    };
    for _ in 0..3 { langkah(&mut a, vec![]); }
    langkah(&mut a, vec![egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND }]);
    assert!(a.dialog_demo.as_ref().unwrap().isi.iter().all(|q| q.2), "Ctrl+A memilih semua");
    let p = a.dialog_demo.as_ref().unwrap().oke.center();
    let t = |d| egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: d, modifiers: Default::default() };
    langkah(&mut a, vec![egui::Event::PointerMoved(p)]); langkah(&mut a, vec![t(true)]); langkah(&mut a, vec![t(false)]);
    assert!(a.dialog_demo.is_none());
    assert_eq!(a.s.berkas["wfEXP"].files.len(), n);
    a.simpan_proyek();
    assert!(a.dialog_demo.is_some() && a.path_proyek.is_none());
    for l in ["Pit Shell Optimization siap.", "Pengaturan disesuaikan untuk impor: modePit = dtm."] { let e = a.t(l); assert!(!e.contains("siap") && !e.contains("disesuaikan"), "{e}"); }
}

/// Bor di 3D: semua interval assay digambar (≤ 0.1.7 hanya ±12.000), collar GC dan eksplorasi dibedakan, yang sudah tergali tidak digambar.
#[test]
fn bor_gc_dan_exp_tampil_semua() {
    let mut a = App::baru();
    let baris = |x: f64| (0..200).map(|h| format!("H{x}_{h},{},{},100,100\n", x + (h % 20) as f64, 1000 + h)).collect::<String>();
    for (set, x) in [("GC", 500.0), ("EXP", 540.0)] {
        a.s.set_berkas(&format!("collar{set}"), vec![("c.csv".into(), format!("HOLE_ID,EAST,NORTH,RL,EOH\n{}", baris(x)).into_bytes())]).unwrap();
        let t: String = (0..200).flat_map(|h| (0..100).map(move |i| format!("H{x}_{h},{i},{},1.0\n", i + 1))).collect();
        a.s.set_berkas(&format!("assay{set}"), vec![("a.csv".into(), format!("HOLE_ID,FROM,TO,Au\n{t}").into_bytes())]).unwrap();
    }
    a.s.nilai.insert("sumber".into(), "proyek".into());
    let mut m = a.model_tampil().unwrap();
    a.siapkan_3d(&m);
    assert_eq!(a.titik_bor(), (40_000, 200, 200));
    m.topo = vec![50.0; m.nx * m.ny];   // permukaan sekarang RL 50: separuh atas lubang sudah tergali
    a.siapkan_3d(&m);
    let (n, gc, exp) = a.titik_bor();
    assert!((20_000..24_000).contains(&n) && gc == 0 && exp == 0, "{n} {gc} {exp}");
}
