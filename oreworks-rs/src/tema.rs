//! Tema & ikon antarmuka — meniru tampilan Ore Works HTML (bilah gelap, panel abu muda, aksen hijau tosca).

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

pub const GELAP: Color32 = Color32::from_rgb(0x1b, 0x23, 0x2c);
pub const TEKS_GELAP: Color32 = Color32::from_rgb(0xdd, 0xe3, 0xea);
pub const TOOLBAR: Color32 = Color32::from_rgb(0xe8, 0xe9, 0xea);
pub const PANEL: Color32 = Color32::from_rgb(0xf4, 0xf4, 0xf4);
pub const GARIS: Color32 = Color32::from_rgb(0xc8, 0xca, 0xcc);
pub const GARIS_HALUS: Color32 = Color32::from_rgb(0xe2, 0xe3, 0xe5);
pub const SEKSI: Color32 = Color32::from_rgb(0xe6, 0xe7, 0xe8);
pub const TEKS: Color32 = Color32::from_rgb(0x1c, 0x27, 0x33);
pub const REDUP: Color32 = Color32::from_rgb(0x5c, 0x66, 0x72);
pub const AKSEN: Color32 = Color32::from_rgb(0x17, 0x80, 0x6b);
pub const AKSEN_MUDA: Color32 = Color32::from_rgb(0xd5, 0xec, 0xe4);
pub const LANGIT_ATAS: Color32 = Color32::from_rgb(0xd8, 0xdc, 0xe0);
pub const LANGIT_BAWAH: Color32 = Color32::from_rgb(0xe6, 0xe8, 0xeb);

pub fn pasang(ctx: &egui::Context) {
    let mut v = egui::Visuals::light();
    v.panel_fill = PANEL;
    v.window_fill = Color32::WHITE;
    v.extreme_bg_color = Color32::WHITE;
    v.faint_bg_color = Color32::from_rgb(0xf7, 0xf7, 0xf7);
    v.override_text_color = Some(TEKS);
    v.selection.bg_fill = AKSEN_MUDA;
    v.selection.stroke = Stroke::new(1.0, AKSEN);
    v.hyperlink_color = AKSEN;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, GARIS);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(3);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(3);
    v.widgets.active.corner_radius = egui::CornerRadius::same(3);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xf9, 0xf9, 0xf9);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0xc4, 0xc7, 0xcb));
    v.widgets.hovered.weak_bg_fill = Color32::WHITE;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, AKSEN);
    v.window_corner_radius = egui::CornerRadius::same(4);
    ctx.set_visuals(v);
    pasang_font(ctx);
    ctx.global_style_mut(|s| {
        use egui::{FontFamily::Proportional, FontId, TextStyle};
        s.text_styles.insert(TextStyle::Body, FontId::new(13.0, Proportional));
        s.text_styles.insert(TextStyle::Button, FontId::new(13.0, Proportional));
        s.text_styles.insert(TextStyle::Small, FontId::new(11.0, Proportional));
        s.text_styles.insert(TextStyle::Heading, FontId::new(15.0, Proportional));
        s.spacing.item_spacing = egui::vec2(6.0, 3.0);
        s.spacing.button_padding = egui::vec2(6.0, 3.0);
        s.spacing.interact_size.y = 20.0;
    });
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ikon {
    Buka,
    Simpan,
    Rumah,
    ZoomMasuk,
    ZoomKeluar,
    Plan,
    Garis3,
    Kubus,
    Label,
    Legenda,
    Data,
    Tabel,
    Slicing,
    Grafik,
    Peta,
    Kamera,
    Layar,
    Bor,
    Titik,
    Permukaan(Color32),
    Gambar,
    Wireframe,
    Solid,
    Struktur,
    Pin,
    Pemetaan,
    Folder,
    Kotak(Color32),
    Globe(Color32),
    Dunia,
}

/// Gambar ikon kecil (garis 1,4 px) dalam kotak r.
pub fn gambar(p: &egui::Painter, r: Rect, ik: Ikon, warna: Color32) {
    let s = Stroke::new(1.4, warna);
    let c = r.center();
    let w = r.width().min(r.height());
    let k = |x: f32, y: f32| Pos2::new(c.x + x * w * 0.5, c.y + y * w * 0.5);
    let poli = |pts: &[(f32, f32)], tutup: bool| {
        let mut v: Vec<Pos2> = pts.iter().map(|&(x, y)| k(x, y)).collect();
        if tutup {
            v.push(v[0]);
        }
        p.line(v, s);
    };
    match ik {
        Ikon::Buka | Ikon::Folder => {
            let wf = if ik == Ikon::Folder { Color32::from_rgb(0xe0, 0xa8, 0x2e) } else { warna };
            let s2 = Stroke::new(1.4, wf);
            let v: Vec<Pos2> = [(-0.9, -0.6), (-0.3, -0.6), (-0.1, -0.35), (0.9, -0.35), (0.9, 0.7), (-0.9, 0.7), (-0.9, -0.6)].iter().map(|&(x, y)| k(x, y)).collect();
            p.line(v, s2);
        }
        Ikon::Simpan => {
            poli(&[(-0.8, -0.8), (0.5, -0.8), (0.8, -0.5), (0.8, 0.8), (-0.8, 0.8)], true);
            p.rect_stroke(Rect::from_min_max(k(-0.45, -0.8), k(0.35, -0.3)), 0.0, s, egui::StrokeKind::Middle);
        }
        Ikon::Rumah => poli(&[(-0.85, -0.05), (0.0, -0.85), (0.85, -0.05), (0.6, -0.05), (0.6, 0.8), (-0.6, 0.8), (-0.6, -0.05)], true),
        Ikon::ZoomMasuk | Ikon::ZoomKeluar => {
            p.circle_stroke(k(-0.15, -0.15), w * 0.33, s);
            p.line_segment([k(0.3, 0.3), k(0.85, 0.85)], Stroke::new(2.0, warna));
            p.line_segment([k(-0.4, -0.15), k(0.1, -0.15)], s);
            if ik == Ikon::ZoomMasuk {
                p.line_segment([k(-0.15, -0.4), k(-0.15, 0.1)], s);
            }
        }
        Ikon::Plan => {
            p.rect_stroke(Rect::from_min_max(k(-0.75, -0.8), k(0.75, 0.8)), 1.0, s, egui::StrokeKind::Middle);
            p.line_segment([k(0.0, -0.45), k(0.0, 0.45)], s);
            p.line_segment([k(0.0, -0.45), k(-0.25, -0.15)], s);
            p.line_segment([k(0.0, -0.45), k(0.25, -0.15)], s);
        }
        Ikon::Garis3 => poli(&[(-0.9, 0.5), (-0.4, -0.2), (0.0, 0.2), (0.4, -0.5), (0.9, 0.0)], false),
        Ikon::Kubus | Ikon::Wireframe => {
            poli(&[(0.0, -0.85), (0.8, -0.4), (0.8, 0.45), (0.0, 0.9), (-0.8, 0.45), (-0.8, -0.4)], true);
            poli(&[(-0.8, -0.4), (0.0, 0.05), (0.8, -0.4)], false);
            p.line_segment([k(0.0, 0.05), k(0.0, 0.9)], s);
        }
        Ikon::Label => {
            p.rect_stroke(Rect::from_min_max(k(-0.85, -0.45), k(0.85, 0.45)), 2.0, s, egui::StrokeKind::Middle);
            p.line_segment([k(-0.5, 0.0), k(0.4, 0.0)], s);
        }
        Ikon::Legenda | Ikon::Data => {
            for (i, y) in [-0.6f32, 0.0, 0.6].iter().enumerate() {
                p.rect_filled(Rect::from_center_size(k(-0.6, *y), Vec2::splat(w * 0.18)), 1.0, warna);
                let _ = i;
                p.line_segment([k(-0.25, *y), k(0.85, *y)], s);
            }
        }
        Ikon::Tabel => {
            p.rect_stroke(Rect::from_min_max(k(-0.85, -0.75), k(0.85, 0.75)), 1.0, s, egui::StrokeKind::Middle);
            p.line_segment([k(-0.85, -0.25), k(0.85, -0.25)], s);
            p.line_segment([k(-0.85, 0.25), k(0.85, 0.25)], s);
            p.line_segment([k(-0.2, -0.75), k(-0.2, 0.75)], s);
        }
        Ikon::Slicing => {
            p.line_segment([k(-0.8, 0.8), k(0.8, -0.8)], s);
            p.circle_stroke(k(-0.45, -0.45), w * 0.2, s);
            p.circle_stroke(k(0.45, 0.45), w * 0.2, s);
        }
        Ikon::Grafik => {
            for (x, h) in [(-0.6f32, 0.5f32), (0.0, 1.1), (0.6, 0.8)] {
                p.rect_filled(Rect::from_min_max(k(x - 0.18, 0.8 - h), k(x + 0.18, 0.8)), 0.0, warna);
            }
        }
        Ikon::Peta => {
            poli(&[(-0.85, -0.6), (-0.3, -0.85), (0.3, -0.6), (0.85, -0.85), (0.85, 0.6), (0.3, 0.85), (-0.3, 0.6), (-0.85, 0.85)], true);
            p.line_segment([k(-0.3, -0.85), k(-0.3, 0.6)], s);
            p.line_segment([k(0.3, -0.6), k(0.3, 0.85)], s);
        }
        Ikon::Kamera => {
            p.rect_stroke(Rect::from_min_max(k(-0.85, -0.45), k(0.85, 0.75)), 2.0, s, egui::StrokeKind::Middle);
            p.circle_stroke(k(0.0, 0.15), w * 0.22, s);
            p.line_segment([k(-0.3, -0.45), k(-0.15, -0.7)], s);
            p.line_segment([k(-0.15, -0.7), k(0.3, -0.7)], s);
        }
        Ikon::Layar => {
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                p.line_segment([k(0.85 * sx, 0.85 * sy), k(0.4 * sx, 0.85 * sy)], s);
                p.line_segment([k(0.85 * sx, 0.85 * sy), k(0.85 * sx, 0.4 * sy)], s);
            }
        }
        Ikon::Bor => {
            p.line_segment([k(0.0, -0.9), k(0.0, 0.9)], s);
            for y in [-0.45f32, 0.0, 0.45] {
                p.line_segment([k(-0.3, y), k(0.3, y)], s);
            }
        }
        Ikon::Titik => {
            p.circle_filled(c, w * 0.18, warna);
        }
        Ikon::Permukaan(cw) => {
            let s2 = Stroke::new(1.4, cw);
            let v: Vec<Pos2> = [(-0.95, 0.5), (-0.4, -0.3), (0.0, 0.2), (0.45, -0.55), (0.95, 0.5)].iter().map(|&(x, y)| k(x, y)).collect();
            p.line(v, s2);
            p.line_segment([k(-0.95, 0.75), k(0.95, 0.75)], s2);
        }
        Ikon::Gambar => {
            p.rect_stroke(Rect::from_min_max(k(-0.85, -0.7), k(0.85, 0.7)), 1.0, s, egui::StrokeKind::Middle);
            poli(&[(-0.85, 0.5), (-0.3, -0.05), (0.1, 0.3), (0.45, 0.0), (0.85, 0.4)], false);
        }
        Ikon::Solid => {
            poli(&[(0.0, -0.85), (0.85, 0.7), (-0.85, 0.7)], true);
        }
        Ikon::Struktur => {
            p.line_segment([k(-0.8, 0.8), k(0.8, -0.8)], Stroke::new(1.8, warna));
        }
        Ikon::Pin => {
            p.line_segment([k(0.0, -0.3), k(0.0, 0.9)], s);
            p.line_segment([k(-0.5, -0.3), k(0.5, -0.3)], s);
            p.line_segment([k(-0.35, -0.75), k(0.35, -0.75)], s);
            p.line_segment([k(-0.35, -0.75), k(-0.5, -0.3)], s);
            p.line_segment([k(0.35, -0.75), k(0.5, -0.3)], s);
        }
        Ikon::Pemetaan => {
            p.rect_stroke(Rect::from_min_max(k(-0.85, -0.75), k(0.85, 0.75)), 2.0, s, egui::StrokeKind::Middle);
            poli(&[(-0.85, 0.2), (-0.2, -0.3), (0.3, 0.3), (0.85, -0.2)], false);
        }
        Ikon::Kotak(cw) => {
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(w * 0.72)), 1.5, cw);
        }
        Ikon::Globe(_) | Ikon::Dunia => {
            let cw = if let Ikon::Globe(x) = ik { x } else { warna };
            let s2 = Stroke::new(1.3, cw);
            p.circle_stroke(c, w * 0.43, s2);
            p.line_segment([k(-0.86, 0.0), k(0.86, 0.0)], s2);
            p.line_segment([k(0.0, -0.86), k(0.0, 0.86)], s2);
            let e = Rect::from_center_size(c, egui::vec2(w * 0.4, w * 0.86));
            p.add(egui::Shape::ellipse_stroke(e.center(), e.size() * 0.5, s2));
        }
    }
}

/// Tombol ikon persegi (toolbar). `aktif` = berbingkai aksen seperti tombol yang menyala di versi HTML.
pub fn tombol_ikon(ui: &mut egui::Ui, ik: Ikon, tip: &str, bisa: bool, aktif: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(26.0, 24.0), if bisa { egui::Sense::click() } else { egui::Sense::hover() });
    let p = ui.painter();
    if aktif {
        p.rect(r.shrink(1.0), 3.0, AKSEN_MUDA, Stroke::new(1.2, AKSEN), egui::StrokeKind::Inside);
    } else if bisa && resp.hovered() {
        p.rect_filled(r.shrink(1.0), 3.0, Color32::WHITE);
    }
    let w = if !bisa { Color32::from_gray(160) } else if aktif { AKSEN } else { Color32::from_rgb(0x33, 0x3d, 0x48) };
    gambar(p, Rect::from_center_size(r.center(), Vec2::splat(15.0)), ik, w);
    resp.on_hover_text(tip)
}

/// Tombol ikon + teks (Plan, WSW, Label, …).
pub fn tombol_teks(ui: &mut egui::Ui, ik: Ikon, teks: &str, tip: &str, bisa: bool, aktif: bool) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(teks.to_string(), egui::FontId::proportional(12.5), TEKS);
    let lebar = 26.0 + galley.size().x;
    let (r, resp) = ui.allocate_exact_size(egui::vec2(lebar, 24.0), if bisa { egui::Sense::click() } else { egui::Sense::hover() });
    let p = ui.painter();
    if aktif {
        p.rect(r.shrink(1.0), 3.0, AKSEN_MUDA, Stroke::new(1.2, AKSEN), egui::StrokeKind::Inside);
    } else if bisa && resp.hovered() {
        p.rect_filled(r.shrink(1.0), 3.0, Color32::WHITE);
    }
    let w = if !bisa { Color32::from_gray(160) } else if aktif { AKSEN } else { Color32::from_rgb(0x33, 0x3d, 0x48) };
    gambar(p, Rect::from_center_size(egui::pos2(r.left() + 13.0, r.center().y), Vec2::splat(14.0)), ik, w);
    let tw = if bisa { TEKS } else { Color32::from_gray(150) };
    p.text(egui::pos2(r.left() + 23.0, r.center().y), egui::Align2::LEFT_CENTER, teks, egui::FontId::proportional(12.5), tw);
    resp.on_hover_text(tip)
}

pub fn pemisah_v(ui: &mut egui::Ui, warna: Color32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(9.0, 20.0), egui::Sense::hover());
    ui.painter().line_segment([egui::pos2(r.center().x, r.top()), egui::pos2(r.center().x, r.bottom())], Stroke::new(1.0, warna));
}

/// Segitiga kecil buka/tutup (▸ / ▾) untuk pohon.
pub fn panah(p: &egui::Painter, c: Pos2, buka: bool, warna: Color32) {
    let s = 3.5;
    let pts = if buka { vec![c + egui::vec2(-s, -s * 0.5), c + egui::vec2(s, -s * 0.5), c + egui::vec2(0.0, s * 0.7)] } else { vec![c + egui::vec2(-s * 0.5, -s), c + egui::vec2(-s * 0.5, s), c + egui::vec2(s * 0.7, 0.0)] };
    p.add(egui::Shape::convex_polygon(pts, warna, Stroke::NONE));
}

/// Logo gunung hijau di bilah judul.
pub fn logo(p: &egui::Painter, kiri_tengah: Pos2) {
    let b = kiri_tengah;
    let hijau = Color32::from_rgb(0x2f, 0xb3, 0x8f);
    let hijau2 = Color32::from_rgb(0x1f, 0x8a, 0x6c);
    p.add(egui::Shape::convex_polygon(vec![b + egui::vec2(0.0, 7.0), b + egui::vec2(8.0, -5.0), b + egui::vec2(16.0, 7.0)], hijau2, Stroke::NONE));
    p.add(egui::Shape::convex_polygon(vec![b + egui::vec2(7.0, 7.0), b + egui::vec2(14.0, -2.0), b + egui::vec2(22.0, 7.0)], hijau, Stroke::NONE));
}

/// Teks dengan halo putih (label 3D).
pub fn teks_halo(p: &egui::Painter, pos: Pos2, align: egui::Align2, s: &str, font: egui::FontId, warna: Color32) -> Rect {
    let g = p.layout_no_wrap(s.to_string(), font.clone(), warna);
    let r = align.anchor_size(pos, g.size());
    let halo = Color32::from_rgba_unmultiplied(255, 255, 255, 215);
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
        p.text(r.min + egui::vec2(dx, dy), egui::Align2::LEFT_TOP, s, font.clone(), halo);
    }
    p.galley(r.min, g, warna);
    r
}

/// Font cadangan simbol (subset DejaVu Sans, lisensi bebas — `aset/LISENSI-DejaVu.txt`): font bawaan egui
/// tidak memuat panah (→), ≈, ≤, ≥, ✓, ▲ … yang dipakai teks HTML.
fn pasang_font(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("simbol".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../aset/simbol.ttf"))));
    for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        f.families.entry(fam).or_default().push("simbol".into());
    }
    ctx.set_fonts(f);
}
