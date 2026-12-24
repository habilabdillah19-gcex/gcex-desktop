//! Tema visual: gelap (bawaan) atau terang, sama dengan Pit Studio native. Font IBM Plex.

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Stroke, TextStyle};
use std::sync::Arc;

/// Tema aktif (0.1.x native, 22 Des 2026): gelap = gaya Pit Shell Optimization (bawaan), terang = gaya HTML v24.
static GELAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub fn gelap() -> bool {
    GELAP.load(std::sync::atomic::Ordering::Relaxed)
}
const fn h(x: u32) -> Color32 {
    Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8)
}
macro_rules! warna {
    ($($(#[$m:meta])* $n:ident = $t:expr, $g:expr;)*) => {$(
        $(#[$m])* pub fn $n() -> Color32 { if gelap() { h($g) } else { h($t) } }
    )*};
}
warna! {
    /// aksen (--pri / biru PSO)
    pri = 0x9A620C, 0x6E9FD9;
    tx = 0x32323A, 0xE2E2E2;
    redup = 0x50576C, 0xA4A8AD;
    panel = 0xF3F4F5, 0x2A2A2A;
    garis = 0xC9CDD2, 0x4A4A4A;
    bd = 0xE5E6E8, 0x3A3A3A;
    sorot = 0xF1E4C8, 0x34506F;
    latar_3d = 0xECEDEF, 0x161616;
    kotak = 0xFFFFFF, 0x1F1F1F;
    halus = 0xF7F7F8, 0x323232;
}
fn berkas_pref() -> Option<std::path::PathBuf> {
    std::env::current_exe().ok().map(|p| p.with_file_name("GCEx-BlockModel_tema.txt"))
}
/// Tema tersimpan di `GCEx-BlockModel_tema.txt` di samping .exe (portable); bawaan gelap.
pub fn muat_pref() -> bool {
    berkas_pref().and_then(|f| std::fs::read_to_string(f).ok()).map_or(true, |k| k.trim() != "terang")
}
pub fn simpan_pref(gelap_: bool) {
    if let Some(f) = berkas_pref() {
        let _ = std::fs::write(f, if gelap_ { "gelap" } else { "terang" });
    }
}
pub const TEBAL: &str = "plex-600";
pub const MONO_TEBAL: &str = "mono-600";

pub fn pasang(ctx: &egui::Context, gelap_: bool) {
    GELAP.store(gelap_, std::sync::atomic::Ordering::Relaxed);
    let mut f = FontDefinitions::default();
    let tambah = |f: &mut FontDefinitions, nm: &str, data: &'static [u8]| {
        f.font_data.insert(nm.to_owned(), Arc::new(FontData::from_static(data)));
    };
    tambah(&mut f, "plex-400", include_bytes!("../fonts/IBMPlexSans-400.ttf"));
    tambah(&mut f, TEBAL, include_bytes!("../fonts/IBMPlexSans-600.ttf"));
    tambah(&mut f, "mono-400", include_bytes!("../fonts/IBMPlexMono-400.ttf"));
    tambah(&mut f, MONO_TEBAL, include_bytes!("../fonts/IBMPlexMono-600.ttf"));
    // subset simbol DejaVu Sans (panah, bentuk geometri, dingbat) — glyph ▾ ✓ ▶ → tidak ada di subset Plex
    tambah(&mut f, "simbol", include_bytes!("../fonts/DejaVuSans-simbol.ttf"));
    // font bawaan egui tetap sebagai cadangan untuk simbol (→ ✓ ▶ dsb.)
    let mut cad_p = vec!["simbol".to_owned()];
    cad_p.extend(f.families[&FontFamily::Proportional].iter().cloned());
    let mut cad_m = vec!["simbol".to_owned()];
    cad_m.extend(f.families[&FontFamily::Monospace].iter().cloned());
    let mut p = vec!["plex-400".to_owned()];
    p.extend(cad_p.iter().cloned());
    let mut b = vec![TEBAL.to_owned()];
    b.extend(cad_p.iter().cloned());
    let mut m = vec!["mono-400".to_owned()];
    m.extend(cad_m.iter().cloned());
    let mut mb = vec![MONO_TEBAL.to_owned()];
    mb.extend(cad_m.iter().cloned());
    f.families.insert(FontFamily::Proportional, p);
    f.families.insert(FontFamily::Name(TEBAL.into()), b);
    f.families.insert(FontFamily::Monospace, m);
    f.families.insert(FontFamily::Name(MONO_TEBAL.into()), mb);
    ctx.set_fonts(f);

    ctx.set_theme(if gelap_ { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, FontId::new(13.0, FontFamily::Name(TEBAL.into()))),
            (TextStyle::Body, FontId::new(12.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(12.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(11.5, FontFamily::Monospace)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(7.0, 3.0);
        s.spacing.interact_size.y = 22.0;
        let v = &mut s.visuals;
        *v = if gelap_ { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.override_text_color = Some(tx());
        v.panel_fill = panel();
        v.window_fill = if gelap_ { h(0x2E2E2E) } else { panel() };
        v.extreme_bg_color = kotak();
        v.faint_bg_color = halus();
        v.window_stroke = Stroke::new(1.0, if gelap_ { h(0x4A4A4A) } else { h(0x9AA3AD) });
        v.window_corner_radius = 3.into();
        v.menu_corner_radius = 3.into();
        v.hyperlink_color = pri();
        v.selection.bg_fill = sorot();
        v.selection.stroke = Stroke::new(1.0, pri());
        let w = &mut v.widgets;
        for st in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            st.corner_radius = 3.into();
        }
        w.noninteractive.bg_stroke = Stroke::new(1.0, bd());
        w.noninteractive.fg_stroke = Stroke::new(1.0, tx());
        w.inactive.bg_fill = kotak();
        w.inactive.weak_bg_fill = kotak();
        w.inactive.bg_stroke = Stroke::new(1.0, garis());
        w.inactive.fg_stroke = Stroke::new(1.0, tx());
        w.hovered.bg_fill = sorot();
        w.hovered.weak_bg_fill = sorot();
        w.hovered.bg_stroke = Stroke::new(1.0, pri());
        w.hovered.fg_stroke = Stroke::new(1.0, tx());
        w.active.bg_fill = sorot();
        w.active.weak_bg_fill = sorot();
        w.active.bg_stroke = Stroke::new(1.0, pri());
        w.active.fg_stroke = Stroke::new(1.0, tx());
        w.open.weak_bg_fill = sorot();
    });
}

/// Teks tebal (IBM Plex Sans 600).
pub fn tebal(t: impl Into<String>) -> RichText {
    RichText::new(t).family(FontFamily::Name(TEBAL.into()))
}

/// Judul seksi gaya HTML: huruf kapital kecil, tebal, renggang.
pub fn judul_seksi(t: &str) -> RichText {
    let s: String = t.to_uppercase().chars().flat_map(|c| [c, '\u{2009}']).collect();
    RichText::new(s.trim_end()).family(FontFamily::Name(TEBAL.into())).size(10.5).color(redup())
}
