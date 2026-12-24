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
    let ctx = egui::Context::default();
    let mut a = App::baru();
    lukis(&mut a, &ctx, 1480.0, 900.0);
    for (id, _) in pohon::AKAR {
        a.pilih = id;
        lukis(&mut a, &ctx, 1480.0, 900.0);
        lukis(&mut a, &ctx, 800.0, 500.0);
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
