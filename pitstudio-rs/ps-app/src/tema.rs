//! Tema visual: gelap (gaya Pit Shell Optimization native, bawaan) atau terang (meniru Pit Studio HTML v24). Font IBM Plex.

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
/// Palet terang (a73): kunci, nama, [aksen, bingkai, teks redup, latar, panel, bilah, garis, garis halus, sorot, teks bingkai, latar 3D, baris selang].
/// Dihasilkan dari `web-src-ps/a73_palet.js`; warna data (topografi, blok, kadar) tidak ikut berubah.
pub const PALET: [(&str, &str, [u32; 12]); 11] = [
    ("dasar", "Dasar (palet pertama Pit Studio)", [0x1D5FD1, 0x14234A, 0x5D6878, 0xF7F8FA, 0xFFFFFF, 0xEEF1F5, 0xD3D9E2, 0xE7EAEF, 0xE8F0FD, 0xE9EEF5, 0xEEF2F7, 0xFFFFFF]),
    ("industri", "Industri (grafit netral + satu aksen oker)", [0x9A620C, 0x22272E, 0x565C64, 0xEEEFF1, 0xF3F4F5, 0xE8EAEC, 0xC9CDD2, 0xE1E4E6, 0xF1E4C8, 0xE6E8EB, 0xE6E8EA, 0xF7F8F9]),
    ("malakit", "Malakit", [0x1E8C6E, 0x14322F, 0x5C6660, 0xF7F5F0, 0xFAF8F4, 0xF3F1EC, 0xD5D0C6, 0xE8E5E0, 0xD7EDE5, 0xE4EFEC, 0xE9EAE6, 0xFCFAF8]),
    ("oksida", "Oksida", [0xC4571E, 0x262321, 0x665E57, 0xF8F5F2, 0xFBF9F6, 0xF4F1ED, 0xD8D1C8, 0xEAE6E1, 0xF5E1D3, 0xF1ECE6, 0xECE9E5, 0xFCFBF9]),
    ("kuarsa", "Kuarsa-Emas", [0xA88412, 0x1F2328, 0x5D6168, 0xF6F6F4, 0xFAFAF8, 0xF2F2F0, 0xD3D3CF, 0xE7E7E5, 0xF1E7C4, 0xECEDEF, 0xE9EAE9, 0xFCFCFA]),
    ("azurit", "Azurit", [0x2F4BC4, 0x16205A, 0x5A5F75, 0xF7F7FB, 0xFAFAFD, 0xF3F4F9, 0xD2D5E4, 0xE6E8F0, 0xDCE2FA, 0xE6E9F7, 0xE8EBF2, 0xFCFCFE]),
    ("garnierit", "Garnierit", [0x4E9A3E, 0x1E3A2C, 0x5D6655, 0xF8F7F0, 0xFBFAF4, 0xF4F3EB, 0xD6D3C2, 0xE8E7DD, 0xE0EED3, 0xE8F1E6, 0xEBECE4, 0xFCFCF8]),
    ("garmal", "Garnierit-Malakit", [0x17806B, 0x1B3A30, 0x5A645B, 0xF8F7F1, 0xFBFAF5, 0xF4F3EC, 0xD4D2C3, 0xE7E6DE, 0xD5ECE4, 0xE6F0EA, 0xEAECE5, 0xFCFCF9]),
    ("gcex", "GC-Ex (seperti Drill Hole)", [0xB5893E, 0x1C2733, 0x5C6672, 0xF2F0EB, 0xF7F5F0, 0xEDEBE6, 0xD3CDC1, 0xE7E4DD, 0xF0E5CF, 0xE8ECF2, 0xEDEBE5, 0xFAF9F5]),
    ("bawaan", "Keluarga GC-Ex · aksen Pit Studio (bawaan)", [0x2B5F9E, 0x1C2733, 0x6C757D, 0xF2F0EB, 0xF7F5F0, 0xEDEBE6, 0xD3CDC1, 0xE7E4DD, 0xDBE7FB, 0xE8ECF1, 0xEDEBE5, 0xFAF9F5]),
    ("hp", "Hitam-putih", [0x2B2B2B, 0x141414, 0x5E5E5E, 0xF3F3F3, 0xF8F8F8, 0xEEEEEE, 0xCFCFCF, 0xE5E5E5, 0xE1E1E1, 0xF2F2F2, 0xE8E8E8, 0xFAFAFA]),
];
static P: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
/// indeks palet terang yang dipakai
pub fn palet() -> usize {
    P.load(std::sync::atomic::Ordering::Relaxed)
}
macro_rules! warna {
    ($($(#[$m:meta])* $n:ident = $t:expr, $g:expr;)*) => {$(
        $(#[$m])* pub fn $n() -> Color32 { if gelap() { h($g) } else { h($t) } }
    )*};
}
warna! {
    /// aksen (--pri / biru PSO)
    pri = PALET[palet()].2[0], 0x6E9FD9;
    /// bilah menu & status
    navy = PALET[palet()].2[1], 0x252525;
    tx = 0x32323A, 0xE2E2E2;
    redup = PALET[palet()].2[2], 0xA4A8AD;
    #[allow(dead_code)]
    bg = PALET[palet()].2[3], 0x1C1C1C;
    panel = PALET[palet()].2[4], 0x2A2A2A;
    toolbar = PALET[palet()].2[5], 0x2E2E2E;
    garis = PALET[palet()].2[6], 0x4A4A4A;
    bd = PALET[palet()].2[7], 0x3A3A3A;
    sorot = PALET[palet()].2[8], 0x34506F;
    #[allow(dead_code)]
    sorot_bd = 0xA0BCE8, 0x6E9FD9;
    menu_tx = PALET[palet()].2[9], 0xD0D0D0;
    latar_3d = PALET[palet()].2[10], 0x161616;
    kotak = 0xFFFFFF, 0x1F1F1F;
    halus = PALET[palet()].2[11], 0x323232;
}
fn berkas_pref() -> Option<std::path::PathBuf> {
    std::env::current_exe().ok().map(|p| p.with_file_name("PitStudio_tema.txt"))
}
/// Tema tersimpan di `PitStudio_tema.txt` di samping .exe (portable): `gelap` / `terang`, lalu kunci palet terang; bawaan gelap.
pub fn muat_pref() -> bool {
    let s = berkas_pref().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    let mut k = s.split_whitespace();
    let g = k.next() != Some("terang");
    if let Some(i) = k.next().and_then(|k| PALET.iter().position(|p| p.0 == k)) {
        P.store(i, std::sync::atomic::Ordering::Relaxed);
    }
    g
}
pub fn simpan_pref(gelap_: bool) {
    if let Some(f) = berkas_pref() {
        let _ = std::fs::write(f, format!("{} {}", if gelap_ { "gelap" } else { "terang" }, PALET[palet()].0));
    }
}
/// pakai palet terang ke-`i`
pub fn pasang_palet(ctx: &egui::Context, i: usize) {
    P.store(i, std::sync::atomic::Ordering::Relaxed);
    pasang(ctx, false);
    simpan_pref(false);
}
pub const OK: Color32 = Color32::from_rgb(0x16, 0xa3, 0x4a);
pub const BURUK: Color32 = Color32::from_rgb(0xdc, 0x26, 0x26);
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

/// Format angka gaya id-ID: ribuan '.', desimal ','.
pub fn angka(v: f64, d: usize) -> String {
    angka_b(v, d, crate::i18n::bahasa() == 1)
}

/// English: 1,234.56 — bahasa lain: 1.234,56
fn angka_b(v: f64, d: usize, en: bool) -> String {
    let (rb, ds) = if en { (',', '.') } else { ('.', ',') };
    if !v.is_finite() {
        return "∞".into();
    }
    let s = format!("{:.*}", d, v.abs());
    let (ip, fp) = s.split_once('.').map_or((s.as_str(), ""), |(a, b)| (a, b));
    let mut r = String::new();
    for (i, c) in ip.chars().enumerate() {
        if i > 0 && (ip.len() - i) % 3 == 0 {
            r.push(rb);
        }
        r.push(c);
    }
    if !fp.is_empty() {
        r.push(ds);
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
mod uji_palet {
    use super::*;
    /// teks terbaca di setiap palet terang (kontras WCAG)
    #[test]
    fn kontras_palet() {
        let l = |c: u32| {
            let f = |s: u32| {
                let v = ((c >> s) & 255) as f64 / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0)
        };
        let k = |a: u32, b: u32| (l(a).max(l(b)) + 0.05) / (l(a).min(l(b)) + 0.05);
        for (n, _, c) in PALET {
            assert!(k(0x32323A, c[4]) >= 7.0 && k(0x32323A, c[8]) >= 7.0, "{n}: teks");
            assert!(k(c[2], c[4]) >= 4.3 && k(c[9], c[1]) >= 7.0, "{n}: redup / bingkai");
        }
        assert_eq!(PALET[palet()].0, "industri");
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn format_id() {
        assert_eq!(angka(8891774.0, 0), "8.891.774");
        assert_eq!(angka(1.537, 2), "1,54");
        assert_eq!(angka_b(8891774.0, 0, true), "8,891,774");
        assert_eq!(angka_b(-1234.537, 2, true), "-1,234.54");
        assert_eq!(singkat(22200.0), "22,2 rb");
        assert_eq!(singkat(7_180_000.0), "7,18 jt");
        assert_eq!(singkat(950.0), "950");
    }
}

#[cfg(test)]
mod uji_huruf {
    /// Setiap huruf / simbol di teks antarmuka ada di font yang dikemas (kalau tidak, tampil sebagai kotak).
    /// Gagal → `python alat/subset_simbol.py <DejaVuSans.ttf>` atau ganti simbolnya.
    #[test]
    fn huruf_antarmuka_lengkap() {
        use skrifa::MetadataProvider;
        let simbol = skrifa::FontRef::new(include_bytes!("../fonts/DejaVuSans-simbol.ttf")).unwrap().charmap();
        let plex = [&include_bytes!("../fonts/IBMPlexSans-400.ttf")[..], include_bytes!("../fonts/IBMPlexSans-600.ttf")].map(|b| skrifa::FontRef::new(b).unwrap().charmap());
        let ada = |c: char| simbol.map(c).is_some() || plex.iter().all(|f| f.map(c).is_some());
        let mut kurang = std::collections::BTreeSet::new();
        for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
            let p = e.unwrap().path();
            let rs = p.extension().is_some_and(|x| x == "rs");
            for l in std::fs::read_to_string(&p).unwrap().lines() {
                let l = if rs { l.split("//").next().unwrap() } else { l };
                kurang.extend(l.chars().filter(|&c| c as u32 > 0x7f && !ada(c)).map(|c| format!("{c} U+{:04X} {}", c as u32, p.file_name().unwrap().display())));
            }
        }
        assert!(kurang.is_empty(), "tidak ada di font: {kurang:#?}");
    }
}
