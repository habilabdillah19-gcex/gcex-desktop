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
