//! Palet warna (variabel CSS HTML: tema terang / gelap + latar grafik hitam / putih / ikut tema) dan gaya egui.
use eframe::egui::{self, Color32};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tema { Terang, Gelap }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Latar { Hitam, Putih, Tema }

#[derive(Clone, Copy)]
pub struct Warna {
    pub aksen: Color32, pub aksen_muda: Color32, pub pilih: Color32, pub pilih_teks: Color32,
    pub latar: Color32, pub panel: Color32, pub panel2: Color32, pub kotak: Color32, pub garis: Color32, pub garis2: Color32,
    pub teks: Color32, pub redup: Color32, pub galat: Color32, pub oke: Color32, pub amber: Color32,
    pub menu: Color32, pub status: Color32, pub status_teks: Color32,
}

/// Warna grafik (`--kv-*` dan `--g-*`).
#[derive(Clone, Copy)]
pub struct Kv {
    pub latar: Color32, pub kosong: Color32, pub teks: Color32, pub teks2: Color32, pub topo: Color32, pub pit: Color32, pub garis_p: Color32,
    pub gc: Color32, pub exp: Color32, pub wilayah: Color32, pub limbah: Color32, pub tergali: Color32, pub sampel: Color32,
    pub topo_a: [u8; 3], pub topo_b: [u8; 3], pub shell: Color32,
    pub g_ore: Color32, pub g_waste: Color32, pub g_teks: Color32, pub g_pilih: Color32, pub g_nilai: Color32,
}

pub const fn rgb(h: u32) -> Color32 { Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8) }

pub fn warna(t: Tema) -> Warna {
    match t {
        Tema::Terang => Warna { aksen: rgb(0x2A5A96), aksen_muda: rgb(0xDDE6F1), pilih: rgb(0xC7D8EE), pilih_teks: rgb(0x0A1A30), latar: rgb(0xC9CBCE), panel: rgb(0xECECEC), panel2: rgb(0xE0E0E0),
            kotak: rgb(0xFFFFFF), garis: rgb(0xA3A6AA), garis2: rgb(0xCDCFD2), teks: rgb(0x141414), redup: rgb(0x4C5157), galat: rgb(0xA61B12), oke: rgb(0x2D7A3E), amber: rgb(0xA87400),
            menu: rgb(0xF2F2F2), status: rgb(0xDADADA), status_teks: rgb(0x1E1E1E) },
        Tema::Gelap => Warna { aksen: rgb(0x6E9FD9), aksen_muda: rgb(0x2B3643), pilih: rgb(0x34506F), pilih_teks: rgb(0xF0F4F8), latar: rgb(0x1C1C1C), panel: rgb(0x2A2A2A), panel2: rgb(0x323232),
            kotak: rgb(0x1F1F1F), garis: rgb(0x4A4A4A), garis2: rgb(0x3A3A3A), teks: rgb(0xE2E2E2), redup: rgb(0xA4A8AD), galat: rgb(0xF08070), oke: rgb(0x6CC283), amber: rgb(0xE0AA30),
            menu: rgb(0x2E2E2E), status: rgb(0x252525), status_teks: rgb(0xD0D0D0) },
    }
}

pub fn kv(t: Tema, l: Latar) -> Kv {
    let putih = Kv { latar: rgb(0xFFFFFF), kosong: rgb(0xEBEBEB), teks: rgb(0x1E1E1E), teks2: rgb(0x555A60), topo: rgb(0x3A3A3A), pit: rgb(0x0077AA), garis_p: Color32::from_rgba_unmultiplied(200, 30, 30, 217),
        gc: rgb(0x000000), exp: rgb(0x0050C8), wilayah: rgb(0xB000B0), limbah: rgb(0xC9C9C9), tergali: rgb(0xF2F2F2), sampel: rgb(0x8A8A8A), topo_a: [110, 110, 110], topo_b: [238, 238, 238], shell: rgb(0xD08A00),
        g_ore: rgb(0x2A5A96), g_waste: rgb(0xB9BCC0), g_teks: rgb(0x4C5157), g_pilih: rgb(0x141414), g_nilai: rgb(0x8A5A00) };
    let hitam = Kv { latar: rgb(0x000000), kosong: rgb(0x141414), teks: rgb(0xE6E6E6), teks2: rgb(0xA8A8A8), topo: rgb(0xFFFFFF), pit: rgb(0x00D8FF), garis_p: Color32::from_rgba_unmultiplied(255, 235, 0, 217),
        gc: rgb(0xFFFFFF), exp: rgb(0x00FF66), wilayah: rgb(0xFF40FF), limbah: rgb(0x333333), tergali: rgb(0x0E0E0E), sampel: rgb(0x7A7A7A), topo_a: [28, 28, 28], topo_b: [165, 165, 165], shell: rgb(0xFFD000),
        g_ore: rgb(0x4F8FE0), g_waste: rgb(0x4A4A4A), g_teks: rgb(0xB0B0B0), g_pilih: rgb(0xFFFFFF), g_nilai: rgb(0xFFC233) };
    let gelap = Kv { latar: rgb(0x161616), kosong: rgb(0x242424), teks: rgb(0xD6D6D6), teks2: rgb(0x9A9A9A), topo: rgb(0xE0E0E0), pit: rgb(0x33CCFF), garis_p: Color32::from_rgba_unmultiplied(255, 230, 0, 204),
        gc: rgb(0xFFFFFF), exp: rgb(0x33FF66), wilayah: rgb(0xFF44FF), limbah: rgb(0x3A3A3A), tergali: rgb(0x1E1E1E), sampel: rgb(0x8C8C8C), topo_a: [40, 40, 40], topo_b: [175, 175, 175], shell: rgb(0xFFD000),
        g_ore: rgb(0x6E9FD9), g_waste: rgb(0x555555), g_teks: rgb(0xA4A8AD), g_pilih: rgb(0xF0F0F0), g_nilai: rgb(0xE0AA30) };
    match (l, t) { (Latar::Hitam, _) => hitam, (Latar::Putih, _) => putih, (Latar::Tema, Tema::Terang) => putih, (Latar::Tema, Tema::Gelap) => gelap }
}

/// `rampKadar`: biru tua → hijau → kuning pucat.
pub fn ramp_kadar(t: f64) -> Color32 {
    let st: [(f64, [f64; 3]); 4] = [(0.0, [44.0, 74.0, 122.0]), (0.35, [33.0, 145.0, 140.0]), (0.7, [122.0, 196.0, 92.0]), (1.0, [246.0, 232.0, 140.0])];
    let t = t.clamp(0.0, 1.0);
    for i in 1..st.len() {
        if t <= st[i].0 {
            let (a, ca) = st[i - 1]; let (b, cb) = st[i]; let u = (t - a) / (b - a);
            let f = |x: usize| (ca[x] + (cb[x] - ca[x]) * u).round() as u8;
            return Color32::from_rgb(f(0), f(1), f(2));
        }
    }
    Color32::from_rgb(246, 232, 140)
}
pub fn ramp_topo(k: &Kv, t: f64) -> Color32 { let f = |x: usize| (k.topo_a[x] as f64 + (k.topo_b[x] as f64 - k.topo_a[x] as f64) * t).round() as u8; Color32::from_rgb(f(0), f(1), f(2)) }
/// `rampShell`: kuning survei → jingga.
pub fn ramp_shell(t: usize, n: usize) -> Color32 {
    let (a, b) = ([242.0, 194.0, 48.0], [232.0, 112.0, 40.0]);
    let u = if n > 1 { t as f64 / (n - 1) as f64 } else { 0.0 };
    let f = |x: usize| (a[x] + (b[x] - a[x]) * u).round() as u8;
    Color32::from_rgb(f(0), f(1), f(2))
}

pub fn pasang(ctx: &egui::Context, t: Tema) {
    let w = warna(t);
    let mut v = if t == Tema::Gelap { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = w.panel;
    v.window_fill = w.menu;
    v.extreme_bg_color = w.kotak;
    v.faint_bg_color = w.panel2;
    v.override_text_color = Some(w.teks);
    v.selection.bg_fill = w.pilih;
    v.selection.stroke = egui::Stroke::new(1.0, w.aksen);
    v.hyperlink_color = w.aksen;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, w.garis2);
    v.widgets.inactive.weak_bg_fill = w.kotak;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, w.garis);
    v.widgets.hovered.weak_bg_fill = w.pilih;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, w.aksen);
    v.widgets.active.weak_bg_fill = w.pilih;
    for s in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] { s.corner_radius = egui::CornerRadius::same(2); }
    v.window_corner_radius = egui::CornerRadius::same(3);
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        use egui::{FontFamily::Proportional, FontId, TextStyle};
        s.text_styles.insert(TextStyle::Body, FontId::new(12.5, Proportional));
        s.text_styles.insert(TextStyle::Button, FontId::new(12.5, Proportional));
        s.text_styles.insert(TextStyle::Small, FontId::new(11.0, Proportional));
        s.text_styles.insert(TextStyle::Heading, FontId::new(14.0, Proportional));
        s.spacing.item_spacing = egui::vec2(6.0, 3.0);
        s.spacing.button_padding = egui::vec2(6.0, 2.0);
        s.spacing.interact_size.y = 20.0;
    });
}

/// Fon: Ubuntu (teks) + fon simbol bawaan egui sebagai cadangan. Sejak egui 0.38 simbol tombol (◧ ◨ ◐ ▶ ⛶ ⏸ ⏭) hanya ada di
/// Hack / NotoEmoji / emoji-icon-font (fitur `monochrome_emoji_fonts`), dan Hack tidak masuk keluarga Proportional.
pub fn pasang_fon(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    for (n, b) in [("Hack", epaint_default_fonts::HACK_REGULAR), ("NotoEmoji-Regular", epaint_default_fonts::NOTO_EMOJI_REGULAR), ("emoji-icon-font", epaint_default_fonts::EMOJI_ICON)] {
        f.font_data.entry(n.into()).or_insert_with(|| std::sync::Arc::new(egui::FontData::from_static(b)));
    }
    let prop = f.families.entry(egui::FontFamily::Proportional).or_default();
    for n in ["Hack", "NotoEmoji-Regular", "emoji-icon-font"] { if !prop.iter().any(|x| x == n) && f.font_data.contains_key(n) { prop.push(n.into()); } }
    let mono = f.families.entry(egui::FontFamily::Monospace).or_default();
    for n in ["Ubuntu-Light", "NotoEmoji-Regular", "emoji-icon-font"] { if !mono.iter().any(|x| x == n) && f.font_data.contains_key(n) { mono.push(n.into()); } }
    ctx.set_fonts(f);
}
