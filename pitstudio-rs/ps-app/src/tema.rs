//! Tema visual yang meniru Pit Studio HTML v24 (CSS :root): font IBM Plex, palet coklat/navy, latar terang.

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Stroke, TextStyle};
use std::sync::Arc;

pub const PRI: Color32 = Color32::from_rgb(0x9A, 0x62, 0x0C); // --pri
pub const NAVY: Color32 = Color32::from_rgb(0x22, 0x27, 0x2E); // --navy
pub const TX: Color32 = Color32::from_rgb(0x32, 0x32, 0x3A); // --tx
pub const MUT: Color32 = Color32::from_rgb(0x50, 0x57, 0x6C); // --mut
#[allow(dead_code)]
pub const BG: Color32 = Color32::from_rgb(0xEE, 0xEF, 0xF0); // --bg
pub const PANEL: Color32 = Color32::from_rgb(0xF3, 0xF4, 0xF5); // panel samping
pub const TOOLBAR: Color32 = Color32::from_rgb(0xE8, 0xEA, 0xEC); // #ptb
pub const GARIS: Color32 = Color32::from_rgb(0xC9, 0xCD, 0xD2); // border #ptb
pub const BD: Color32 = Color32::from_rgb(0xE5, 0xE6, 0xE8); // --bd
pub const SOROT: Color32 = Color32::from_rgb(0xF1, 0xE4, 0xC8); // --dk-hl (item aktif)
#[allow(dead_code)]
pub const SOROT_BD: Color32 = Color32::from_rgb(0xA0, 0xBC, 0xE8); // --dk-hlb
pub const MENU_TX: Color32 = Color32::from_rgb(0xE6, 0xE8, 0xEB); // teks #mbar
pub const OK: Color32 = Color32::from_rgb(0x16, 0xa3, 0x4a);
pub const BURUK: Color32 = Color32::from_rgb(0xdc, 0x26, 0x26);
pub const LATAR_3D: Color32 = Color32::from_rgb(0xEC, 0xED, 0xEF);
/// Palet kartu periode (PLC di HTML).
pub const PLC: [u32; 12] = [0x1c7ed6, 0xf08c00, 0x2f9e44, 0xae3ec9, 0xe03131, 0x0ca678, 0xf59f00, 0x4263eb, 0xd6336c, 0x74b816, 0x1098ad, 0xfd7e14];

pub fn plc(i: usize) -> Color32 {
    let h = PLC[i % PLC.len()];
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}

/// Warna PLC sebagai RGB 0..1 (untuk model 3D).
pub fn plc_rgb(i: usize) -> [f32; 3] {
    let h = PLC[i % PLC.len()];
    [((h >> 16) & 255) as f32 / 255.0, ((h >> 8) & 255) as f32 / 255.0, (h & 255) as f32 / 255.0]
}

pub const TEBAL: &str = "plex-600";
pub const MONO_TEBAL: &str = "mono-600";

pub fn pasang(ctx: &egui::Context) {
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

    ctx.set_theme(egui::Theme::Light);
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
        *v = egui::Visuals::light();
        v.override_text_color = Some(TX);
        v.panel_fill = PANEL;
        v.window_fill = PANEL;
        v.extreme_bg_color = Color32::WHITE;
        v.faint_bg_color = Color32::from_rgb(0xF7, 0xF7, 0xF8);
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(0x9A, 0xA3, 0xAD));
        v.window_corner_radius = 3.into();
        v.menu_corner_radius = 3.into();
        v.hyperlink_color = PRI;
        v.selection.bg_fill = SOROT;
        v.selection.stroke = Stroke::new(1.0, PRI);
        let w = &mut v.widgets;
        for st in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            st.corner_radius = 3.into();
        }
        w.noninteractive.bg_stroke = Stroke::new(1.0, BD);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TX);
        w.inactive.bg_fill = Color32::WHITE;
        w.inactive.weak_bg_fill = Color32::WHITE;
        w.inactive.bg_stroke = Stroke::new(1.0, GARIS);
        w.inactive.fg_stroke = Stroke::new(1.0, TX);
        w.hovered.bg_fill = SOROT;
        w.hovered.weak_bg_fill = SOROT;
        w.hovered.bg_stroke = Stroke::new(1.0, PRI);
        w.hovered.fg_stroke = Stroke::new(1.0, NAVY);
        w.active.bg_fill = SOROT;
        w.active.weak_bg_fill = SOROT;
        w.active.bg_stroke = Stroke::new(1.0, PRI);
        w.active.fg_stroke = Stroke::new(1.0, NAVY);
        w.open.weak_bg_fill = SOROT;
    });
}

/// Teks tebal (IBM Plex Sans 600).
pub fn tebal(t: impl Into<String>) -> RichText {
    RichText::new(t).family(FontFamily::Name(TEBAL.into()))
}

/// Judul seksi gaya HTML: huruf kapital kecil, tebal, renggang.
pub fn judul_seksi(t: &str) -> RichText {
    let s: String = t.to_uppercase().chars().flat_map(|c| [c, '\u{2009}']).collect();
    RichText::new(s.trim_end()).family(FontFamily::Name(TEBAL.into())).size(10.5).color(MUT)
}

/// Format angka gaya id-ID: ribuan '.', desimal ','.
pub fn angka(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return "∞".into();
    }
    let s = format!("{:.*}", d, v.abs());
    let (ip, fp) = s.split_once('.').map_or((s.as_str(), ""), |(a, b)| (a, b));
    let mut r = String::new();
    for (i, c) in ip.chars().enumerate() {
        if i > 0 && (ip.len() - i) % 3 == 0 {
            r.push('.');
        }
        r.push(c);
    }
    if !fp.is_empty() {
        r.push(',');
        r.push_str(fp);
    }
    if v < 0.0 { format!("-{r}") } else { r }
}

/// gtShort HTML: 1,2 jt / 22,2 rb / 950.
pub fn singkat(v: f64) -> String {
    if v >= 1e6 {
        format!("{} {}", angka(v / 1e6, 2), crate::i18n::t("jt"))
    } else if v >= 1e3 {
        format!("{} {}", angka(v / 1e3, if v >= 1e5 { 0 } else { 1 }), crate::i18n::t("rb"))
    } else {
        angka(v, 0)
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn format_id() {
        assert_eq!(angka(8891774.0, 0), "8.891.774");
        assert_eq!(angka(1.537, 2), "1,54");
        assert_eq!(singkat(22200.0), "22,2 rb");
        assert_eq!(singkat(7_180_000.0), "7,18 jt");
        assert_eq!(singkat(950.0), "950");
    }
}
