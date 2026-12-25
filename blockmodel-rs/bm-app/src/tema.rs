//! Tema visual: gelap (bawaan) atau terang, sama dengan Pit Studio native. Font IBM Plex.

use crate::bahasa::tr;
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, Stroke, TextStyle};
use std::sync::Arc;

/// Tema aktif (0.1.x native, 22 Des 2026): gelap = gaya Pit Shell Optimization (bawaan), terang = gaya HTML v24.
static GELAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub fn gelap() -> bool {
    GELAP.load(std::sync::atomic::Ordering::Relaxed)
}
/// (kunci, nama, aksen, sorot, panel, kotak, garis, redup, latar 3D); `None` = warna native bawaan
type Palet = (&'static str, &'static str, Option<[u32; 7]>);
/// Sepuluh palet HTML (`palet.js`), didahului palet native.
pub const PALET: [Palet; 11] = [
    ("native", "GC-Ex native (bawaan)", None),
    ("dasar", "Dasar (palet pertama Block Model)", Some([0xB5893E, 0xE2E5EA, 0xE7E4DD, 0xF8F6F1, 0xD3CDC1, 0x62656A, 0xF8F6F1])),
    ("malakit", "Malakit", Some([0x1E8C6E, 0xD7EDE5, 0xF3F1EC, 0xFAF8F4, 0xD5D0C6, 0x5C6660, 0xEEF1EE])),
    ("oksida", "Oksida", Some([0xC4571E, 0xF5E1D3, 0xF4F1ED, 0xFBF9F6, 0xD8D1C8, 0x665E57, 0xF1EFEC])),
    ("kuarsa", "Kuarsa-Emas", Some([0xA88412, 0xF1E7C4, 0xF2F2F0, 0xFAFAF8, 0xD3D3CF, 0x5D6168, 0xEFF0F0])),
    ("azurit", "Azurit", Some([0x2F4BC4, 0xDCE2FA, 0xF3F4F9, 0xFAFAFD, 0xD2D5E4, 0x5A5F75, 0xEEF0F6])),
    ("garnierit", "Garnierit", Some([0x4E9A3E, 0xE0EED3, 0xF4F3EB, 0xFBFAF4, 0xD6D3C2, 0x5D6655, 0xF0F2EC])),
    ("garmal", "Garnierit-Malakit", Some([0x17806B, 0xD5ECE4, 0xF4F2EC, 0xFBFAF5, 0xD4D2C3, 0x5A645B, 0xEFF2EE])),
    ("gcex", "GC-Ex (seperti Drill Hole)", Some([0x2C3B57, 0xF0E5CF, 0xEDEBE6, 0xF7F5F0, 0xD3CDC1, 0x5C6672, 0xF8F6F1])),
    ("bawaan", "Keluarga GC-Ex (aksen Block Model)", Some([0x9C5522, 0xF3E3D3, 0xEDEBE6, 0xF7F5F0, 0xD3CDC1, 0x5C6672, 0xF8F6F1])),
    ("hp", "Hitam-putih", Some([0x2B2B2B, 0xE1E1E1, 0xEEEEEE, 0xF8F8F8, 0xCFCFCF, 0x5E5E5E, 0xFAFAFA])),
];
static PILIHAN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn palet() -> usize {
    PILIHAN.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn setel_palet(i: usize) {
    PILIHAN.store(i.min(PALET.len() - 1), std::sync::atomic::Ordering::Relaxed);
}
fn terang(c: Color32) -> f64 {
    let f = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
}
pub fn kontras(a: Color32, b: Color32) -> f64 {
    let (x, y) = (terang(a), terang(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}
/// Geser `c` ke arah `ke` sampai terbaca di atas `latar`.
pub fn terbaca(mut c: Color32, latar: Color32, ke: Color32) -> Color32 {
    for _ in 0..30 {
        if kontras(c, latar) >= 4.9 {
            break;
        }
        c = c.lerp_to_gamma(ke, 0.08);
    }
    c
}
/// Warna ke-`k` palet. Tema gelap hanya mengganti aksen (`k` = 0) dan sorot.
fn dari_palet(k: usize) -> Option<Color32> {
    let p = PALET[palet()].2?;
    match (gelap(), k) {
        (false, 0) => Some(terbaca(h(p[0]), h(p[2]), Color32::BLACK)),
        (true, 0) => Some(terbaca(h(p[0]), h(0x2A2A2A), Color32::WHITE)),
        (true, 1) => Some(h(0x1F1F1F).lerp_to_gamma(h(p[0]), 0.35)),
        (true, _) => None,
        (false, k) => Some(h(p[k])),
    }
}
const fn h(x: u32) -> Color32 {
    Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8)
}
macro_rules! warna {
    ($($(#[$m:meta])* $n:ident = $t:expr, $g:expr $(, $p:expr)?;)*) => {$(
        $(#[$m])* pub fn $n() -> Color32 { $(if let Some(c) = dari_palet($p) { return c; })? if gelap() { h($g) } else { h($t) } }
    )*};
}
warna! {
    /// aksen (--pri / biru PSO)
    pri = 0x9A620C, 0x6E9FD9, 0;
    tx = 0x32323A, 0xE2E2E2;
    redup = 0x50576C, 0xA4A8AD, 5;
    panel = 0xF3F4F5, 0x2A2A2A, 2;
    garis = 0xC9CDD2, 0x4A4A4A, 4;
    bd = 0xE5E6E8, 0x3A3A3A;
    sorot = 0xF1E4C8, 0x34506F, 1;
    latar_3d = 0xECEDEF, 0x161616, 6;
    kotak = 0xFFFFFF, 0x1F1F1F, 3;
    halus = 0xF7F7F8, 0x323232;
    awas = 0x9A3412, 0xF2A65A;
    awas_latar = 0xFCE9D6, 0x4A3018;
    oke = 0x256B3C, 0x7CC48F;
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
    RichText::new(tr(t)).family(FontFamily::Name(TEBAL.into()))
}

/// Tebal tanpa diterjemahkan: nama dan isian pemakai
pub fn tebal_data(t: impl Into<String>) -> RichText {
    RichText::new(t).family(FontFamily::Name(TEBAL.into()))
}

/// Judul seksi gaya HTML: huruf kapital kecil, tebal, renggang.
pub fn judul_seksi(t: &str) -> RichText {
    let s: String = crate::bahasa::tr(t).to_uppercase().chars().flat_map(|c| [c, '\u{2009}']).collect();
    RichText::new(s.trim_end()).family(FontFamily::Name(TEBAL.into())).size(10.5).color(redup())
}

/// Teks biasa, teks redup, dan aksen harus terbaca di atas panel.
#[cfg(test)]
pub fn uji_kontras(_: &egui::Context, g: bool, i: usize) {
    use std::sync::Mutex;
    static K: Mutex<()> = Mutex::new(());
    let _k = K.lock().unwrap_or_else(|e| e.into_inner());
    let (lama, pl) = (gelap(), palet());
    GELAP.store(g, std::sync::atomic::Ordering::Relaxed);
    setel_palet(i);
    let r = [tx(), redup(), pri()].map(|c| kontras(c, panel()));
    GELAP.store(lama, std::sync::atomic::Ordering::Relaxed);
    setel_palet(pl);
    assert!(r.iter().all(|r| *r >= 4.4), "{} gelap={g}: {r:?}", PALET[i].1);
}
