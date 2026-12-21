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
    a.mulai_demo(&ctx);
    assert!(a.demo.is_some());
    for _ in 0..40 {
        lukis(&mut a, &ctx);
        a.demo_langkah(&ctx);
        if a.sibuk() { tunggu(&mut a, &ctx); }
        if let Some(d) = &mut a.demo { d.laju = 1e6; }
        if a.demo.is_none() { break; }
    }
    assert!(a.demo.is_none(), "demo harus selesai");
    assert!(a.ada_hasil());
}

/// Gerbang syarat → aktivasi → aplikasi terbuka, memakai kunci UJI (tools/ekspor_lisensi.js), bukan kunci penerbit.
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
