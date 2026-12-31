//! Tema & ikon antarmuka — bingkai keluarga GC-Ex, sama dengan GC-Ex Block Model (`block-model/web-src/keluarga_bm.css`):
//! bilah navy bergaris aksen, panel abu hangat, tombol bertepi bawah gelap. Pembeda tiap aplikasi hanya warna aksen;
//! Ore Works = malakit #17806B.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

// ------------------------------------------------------------------ palet (sistem desain HTML 0.37: tema + aksen)

/// Tema antarmuka (HTML `TEMA`: Terang / Gelap / Kontras tinggi) + **Gelap ringkas** (padat, gaya Pit Shell
/// Optimization: panel gelap kebiruan, huruf 12 px, jarak rapat) + **GC-Ex native** (bawaan): abu arang netral dengan
/// aksen biru baja, sama dengan Pit Studio native dan `block-model/blockmodel-rs/bm-app/src/tema.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tema {
    #[default]
    Native,
    Terang,
    Gelap,
    Kontras,
    GelapRingkas,
}

pub const TEMA: [(Tema, &str, &str); 5] = [
    (Tema::Native, "native", "GC-Ex native"),
    (Tema::Terang, "terang", "Terang"),
    (Tema::Gelap, "gelap", "Gelap"),
    (Tema::Kontras, "kontras", "Kontras tinggi"),
    (Tema::GelapRingkas, "ringkas", "Gelap ringkas"),
];

/// Warna aksen (HTML `AKSEN`)
pub const AKSEN_PIL: [(&str, &str, [u8; 3]); 6] = [
    ("baja", "Biru baja", [0x6e, 0x9f, 0xd9]),
    ("teal", "Teal", [0x17, 0x80, 0x6b]),
    ("biru", "Biru", [0x1f, 0x5f, 0xbf]),
    ("hijau", "Hijau", [0x2e, 0x7d, 0x32]),
    ("oranye", "Oranye", [0xb4, 0x53, 0x0f]),
    ("abu", "Abu-abu", [0x4a, 0x55, 0x61]),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palet {
    pub tema: Tema,
    pub gelap: Color32,
    pub teks_gelap: Color32,
    pub toolbar: Color32,
    pub panel: Color32,
    pub garis: Color32,
    pub garis_halus: Color32,
    pub seksi: Color32,
    pub teks: Color32,
    pub redup: Color32,
    pub aksen: Color32,
    pub aksen_teks: Color32,
    pub aksen_muda: Color32,
    pub langit_atas: Color32,
    pub langit_bawah: Color32,
    /// permukaan isian / kartu (putih di tema terang)
    pub kertas: Color32,
    /// baris selang-seling tabel
    pub belang: Color32,
    pub ikon: Color32,
    /// tombol di bilah judul: muka, sorot, tepi
    pub tombol_judul: [Color32; 3],
}

/// tombol di bilah navy (Block Model `--bs-btn`, `--bs-btnhv`, `--bs-btnln`)
const BILAH_NAVY: [Color32; 3] = [Color32::from_rgb(0x2c, 0x3b, 0x57), Color32::from_rgb(0x36, 0x47, 0x6a), Color32::from_rgb(0x41, 0x51, 0x6f)];

fn c(h: [u8; 3]) -> Color32 {
    Color32::from_rgb(h[0], h[1], h[2])
}
fn campur(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    [0, 1, 2].map(|i| (a[i] as f64 + (b[i] as f64 - a[i] as f64) * t).round().clamp(0.0, 255.0) as u8)
}
fn lum(h: [u8; 3]) -> f64 {
    let f = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(h[0]) + 0.7152 * f(h[1]) + 0.0722 * f(h[2])
}
/// rasio kontras WCAG
pub fn kontras(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}
/// geser warna `h` ke arah `ke` sampai kontras dengan `lawan` ≥ min (HTML `geser`)
fn geser(h: [u8; 3], ke: [u8; 3], lawan: [u8; 3], min: f64) -> [u8; 3] {
    let mut x = h;
    for _ in 0..60 {
        if kontras(x, lawan) >= min {
            break;
        }
        x = campur(x, ke, 0.04);
    }
    x
}

impl Palet {
    pub fn buat(tema: Tema, aksen: [u8; 3]) -> Palet {
        let (hitam, putih) = ([0u8; 3], [255u8; 3]);
        match tema {
            Tema::Native => {
                let panel = [0x2a, 0x2a, 0x2a];
                Palet {
                    tema,
                    gelap: c([0x25, 0x25, 0x25]),
                    teks_gelap: c([0xe2, 0xe2, 0xe2]),
                    toolbar: c([0x2e, 0x2e, 0x2e]),
                    panel: c(panel),
                    garis: c([0x4a, 0x4a, 0x4a]),
                    garis_halus: c([0x3a, 0x3a, 0x3a]),
                    seksi: c([0x32, 0x32, 0x32]),
                    teks: c([0xe2, 0xe2, 0xe2]),
                    redup: c([0xa4, 0xa8, 0xad]),
                    aksen: c(geser(aksen, hitam, putih, 4.6)),
                    aksen_teks: c(geser(aksen, putih, panel, 5.0)),
                    aksen_muda: c(campur(aksen, [0x1f; 3], 0.65)),
                    langit_atas: c([0x16, 0x16, 0x16]),
                    langit_bawah: c([0x16, 0x16, 0x16]),
                    kertas: c([0x2e, 0x2e, 0x2e]),
                    belang: c([0x32, 0x32, 0x32]),
                    ikon: c([0xd6, 0xd6, 0xd6]),
                    tombol_judul: [c([0x32, 0x32, 0x32]), c([0x3e, 0x3e, 0x3e]), c([0x4a, 0x4a, 0x4a])],
                }
            }
            Tema::Terang | Tema::Kontras => {
                let kuat = tema == Tema::Kontras;
                let muka = if kuat { putih } else { [0xed, 0xeb, 0xe6] };
                let ac = geser(aksen, hitam, putih, if kuat { 7.0 } else { 4.6 });
                Palet {
                    tema,
                    gelap: if kuat { Color32::BLACK } else { c([0x1c, 0x27, 0x33]) },
                    teks_gelap: if kuat { Color32::WHITE } else { c([0xe8, 0xec, 0xf2]) },
                    toolbar: if kuat { Color32::WHITE } else { c([0xf7, 0xf5, 0xf0]) },
                    panel: c(muka),
                    garis: if kuat { Color32::BLACK } else { c([0xd3, 0xcd, 0xc1]) },
                    garis_halus: if kuat { c([0x55, 0x55, 0x55]) } else { c([0xdd, 0xd7, 0xcc]) },
                    seksi: if kuat { c([0xe8, 0xe8, 0xe8]) } else { c([0xe3, 0xdf, 0xd6]) },
                    teks: if kuat { Color32::BLACK } else { c([0x1c, 0x27, 0x33]) },
                    redup: if kuat { c([0x22, 0x22, 0x22]) } else { c([0x5c, 0x66, 0x72]) },
                    aksen: c(ac),
                    aksen_teks: c(geser(aksen, hitam, muka, if kuat { 7.0 } else { 4.6 })),
                    aksen_muda: c(campur(aksen, putih, if kuat { 0.75 } else { 0.84 })),
                    langit_atas: if kuat { Color32::WHITE } else { c([0xd9, 0xd6, 0xcc]) },
                    langit_bawah: if kuat { Color32::WHITE } else { c([0xf8, 0xf6, 0xf1]) },
                    kertas: if kuat { Color32::WHITE } else { c([0xfc, 0xfb, 0xf8]) },
                    belang: if kuat { c([0xf0, 0xf0, 0xf0]) } else { c([0xf4, 0xee, 0xe6]) },
                    ikon: if kuat { Color32::BLACK } else { c([0x1c, 0x27, 0x33]) },
                    tombol_judul: BILAH_NAVY,
                }
            }
            Tema::Gelap | Tema::GelapRingkas => {
                let r = tema == Tema::GelapRingkas;
                let surf = if r { [0x23, 0x28, 0x2f] } else { [0x1a, 0x21, 0x29] };
                Palet {
                    tema,
                    gelap: c(if r { [0x14, 0x17, 0x1b] } else { [0x0d, 0x12, 0x17] }),
                    teks_gelap: c([0xdd, 0xe3, 0xea]),
                    toolbar: c(if r { [0x1c, 0x20, 0x25] } else { [0x1f, 0x26, 0x2e] }),
                    panel: c(if r { [0x1f, 0x23, 0x29] } else { [0x16, 0x1c, 0x22] }),
                    garis: c(if r { [0x3a, 0x41, 0x4a] } else { [0x36, 0x3f, 0x49] }),
                    garis_halus: c(if r { [0x2c, 0x32, 0x39] } else { [0x26, 0x2e, 0x37] }),
                    seksi: c(if r { [0x2a, 0x30, 0x37] } else { [0x22, 0x2a, 0x33] }),
                    teks: c([0xe3, 0xe8, 0xed]),
                    redup: c([0x9a, 0xa5, 0xb1]),
                    aksen: c(geser(aksen, hitam, putih, 4.6)),
                    aksen_teks: c(geser(aksen, putih, surf, 4.8)),
                    aksen_muda: c(campur(aksen, surf, 0.62)),
                    langit_atas: c(if r { [0x1a, 0x1e, 0x23] } else { [0x0f, 0x15, 0x1a] }),
                    langit_bawah: c(if r { [0x2c, 0x32, 0x3a] } else { [0x2a, 0x33, 0x3d] }),
                    kertas: c(surf),
                    belang: c(campur(surf, putih, 0.04)),
                    ikon: c([0xc8, 0xd0, 0xd8]),
                    tombol_judul: BILAH_NAVY,
                }
            }
        }
    }
    pub fn gelap_mode(&self) -> bool {
        matches!(self.tema, Tema::Native | Tema::Gelap | Tema::GelapRingkas)
    }
}

/// tinta tetap untuk kanvas "kertas" putih (penampang, grafik, grid data) — tidak ikut tema
pub const TINTA: Color32 = Color32::from_rgb(0x1c, 0x27, 0x33);
pub const TINTA_REDUP: Color32 = Color32::from_rgb(0x5c, 0x66, 0x72);

static PALET: std::sync::RwLock<Option<Palet>> = std::sync::RwLock::new(None);

/// palet aktif
pub fn p() -> Palet {
    PALET.read().ok().and_then(|g| *g).unwrap_or_else(|| Palet::buat(Tema::default(), AKSEN_PIL[0].2))
}
pub fn gelap() -> Color32 { p().gelap }
pub fn teks_gelap() -> Color32 { p().teks_gelap }
pub fn toolbar() -> Color32 { p().toolbar }
pub fn panel() -> Color32 { p().panel }
pub fn garis() -> Color32 { p().garis }
pub fn garis_halus() -> Color32 { p().garis_halus }
pub fn seksi() -> Color32 { p().seksi }
pub fn teks() -> Color32 { p().teks }
pub fn redup() -> Color32 { p().redup }
pub fn aksen() -> Color32 { p().aksen }
pub fn aksen_muda() -> Color32 { p().aksen_muda }
pub fn langit_atas() -> Color32 { p().langit_atas }
pub fn langit_bawah() -> Color32 { p().langit_bawah }
pub fn kertas() -> Color32 { p().kertas }
pub fn belang() -> Color32 { p().belang }

/// kunci tema / aksen → nilai (tak dikenal = bawaan, seperti HTML)
pub fn tema_dari(k: &str) -> Tema {
    TEMA.iter().find(|t| t.1 == k).map(|t| t.0).unwrap_or_default()
}
pub fn aksen_dari(k: &str) -> [u8; 3] {
    AKSEN_PIL.iter().find(|a| a.0 == k).unwrap_or(&AKSEN_PIL[0]).2
}

/// kunci aksen bawaan sebuah tema: biru baja untuk GC-Ex native, malakit (teal) untuk yang lain
pub fn aksen_bawaan(k: &str) -> &'static str {
    if tema_dari(k) == Tema::Native { "baja" } else { "teal" }
}

/// Teks merek dan tautan di bilah judul.
pub fn merek() -> Color32 {
    if p().tema == Tema::Native { p().aksen_teks } else { Color32::from_rgb(0x6f, 0xd3, 0xb2) }
}

/// Hitam dan abu tua netral diangkat supaya terlihat di tema gelap (sama dengan `angkat` di shader `render3d.rs`).
pub fn angkat(w: Color32) -> Color32 {
    let (a, b) = (w.r().max(w.g()).max(w.b()), w.r().min(w.g()).min(w.b()));
    if p().gelap_mode() && a - b < 20 && a < TERANG_MIN { Color32::from_gray(TERANG_MIN) } else { w }
}
pub const TERANG_MIN: u8 = 128;

/// Warna pesan (merah, hijau, jingga) diterangkan di tema gelap sampai kontras 4,5 terhadap panel.
pub fn jelas(w: Color32) -> Color32 {
    let k = p().kertas;
    if p().gelap_mode() { c(geser([w.r(), w.g(), w.b()], [255; 3], [k.r(), k.g(), k.b()], 4.5)) } else { w }
}

/// Pakai warna tema Terang untuk isi kartu "kertas" putih, apa pun tema aplikasinya.
pub fn mode_kertas(ui: &mut egui::Ui) {
    let a = p().aksen;
    *ui.visuals_mut() = visual(&Palet::buat(Tema::Terang, [a.r(), a.g(), a.b()]));
}

pub fn pasang(ctx: &egui::Context, tema: Tema, aksen: [u8; 3]) {
    let pl = Palet::buat(tema, aksen);
    if let Ok(mut g) = PALET.write() {
        *g = Some(pl);
    }
    ctx.set_visuals(visual(&pl));
    pasang_font(ctx);
    let r = tema == Tema::GelapRingkas;
    ctx.global_style_mut(|s| {
        use egui::{FontFamily::Proportional, FontId, TextStyle};
        let k = if r { 12.0 / 13.0 } else { 1.0 };
        s.text_styles.insert(TextStyle::Body, FontId::new(13.0 * k, Proportional));
        s.text_styles.insert(TextStyle::Button, FontId::new(13.0 * k, Proportional));
        s.text_styles.insert(TextStyle::Small, FontId::new(if r { 10.5 } else { 11.0 }, Proportional));
        s.text_styles.insert(TextStyle::Heading, FontId::new(if r { 14.0 } else { 15.0 }, Proportional));
        s.spacing.item_spacing = if r { egui::vec2(5.0, 2.0) } else { egui::vec2(6.0, 3.0) };
        s.spacing.button_padding = if r { egui::vec2(5.0, 2.0) } else { egui::vec2(6.0, 3.0) };
        s.spacing.interact_size.y = if r { 18.0 } else { 22.0 };
    });
}

fn visual(pl: &Palet) -> egui::Visuals {
    let tema = pl.tema;
    let gelap = pl.gelap_mode();
    let mut v = if gelap { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = pl.panel;
    v.window_fill = pl.kertas;
    v.extreme_bg_color = if tema == Tema::Native { c([0x1f, 0x1f, 0x1f]) } else if gelap { campur_c(pl.kertas, Color32::BLACK, 0.25) } else { pl.kertas };
    v.faint_bg_color = pl.belang;
    v.override_text_color = Some(pl.teks);
    v.selection.bg_fill = pl.aksen_muda;
    v.selection.stroke = Stroke::new(1.0, if gelap { pl.teks } else { pl.aksen });
    v.hyperlink_color = pl.aksen_teks;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pl.garis);
    v.widgets.noninteractive.bg_fill = pl.kertas;
    v.widgets.noninteractive.weak_bg_fill = pl.kertas;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = egui::CornerRadius::same(4);
    }
    v.widgets.inactive.weak_bg_fill = if tema == Tema::Native { v.extreme_bg_color } else if gelap { campur_c(pl.kertas, Color32::WHITE, 0.06) } else { pl.toolbar };
    v.widgets.inactive.bg_fill = v.widgets.inactive.weak_bg_fill;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, if gelap { pl.garis } else { Color32::from_rgb(0xc4, 0xbd, 0xaf) });
    v.widgets.hovered.weak_bg_fill = if gelap { campur_c(pl.kertas, Color32::WHITE, 0.12) } else { Color32::WHITE };
    v.widgets.hovered.bg_fill = v.widgets.hovered.weak_bg_fill;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, pl.aksen);
    v.widgets.active.bg_stroke = Stroke::new(1.0, pl.aksen);
    // kepala jendela & kotak pilihan yang terbuka
    v.widgets.open.weak_bg_fill = pl.seksi;
    if tema == Tema::Kontras {
        v.widgets.inactive.bg_stroke = Stroke::new(1.5, Color32::BLACK);
        v.widgets.hovered.bg_stroke = Stroke::new(2.0, pl.aksen);
    }
    v.window_corner_radius = egui::CornerRadius::same(4);
    v.window_stroke = Stroke::new(1.0, pl.garis);
    v
}

fn campur_c(a: Color32, b: Color32, t: f64) -> Color32 {
    c(campur([a.r(), a.g(), a.b()], [b.r(), b.g(), b.b()], t))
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
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(w * 0.72)), 1.5, angkat(cw));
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

/// Muka tombol bilah alat: kotak padat dengan tepi bawah lebih gelap (Block Model `skin_bm_solid.css`).
fn muka_tombol(p: &egui::Painter, r: Rect, aktif: bool, sorot: bool) {
    let pl = self::p();
    let (isi, tepi) = if aktif { (pl.aksen_muda, pl.aksen) } else if sorot { (pl.kertas, pl.aksen) } else { (pl.toolbar, pl.garis) };
    let r = r.shrink(1.0);
    p.rect(r, 4.0, isi, Stroke::new(1.0, tepi), egui::StrokeKind::Inside);
    p.line_segment([r.left_bottom() + egui::vec2(3.0, -0.5), r.right_bottom() + egui::vec2(-3.0, -0.5)], Stroke::new(1.0, campur_c(tepi, Color32::BLACK, 0.25)));
}

/// Huruf tebal (Liberation Sans Bold).
pub fn tebal(ukuran: f32) -> egui::FontId {
    egui::FontId::new(ukuran, egui::FontFamily::Name("tebal".into()))
}

/// Judul panel / bagian: huruf biasa, tebal.
pub fn judul_bagian(p: &egui::Painter, pos: Pos2, judul: &str) {
    p.text(pos, egui::Align2::LEFT_CENTER, crate::bahasa::t(judul), tebal(12.0), redup());
}

/// Garis aksen setebal 2 px di tepi bilah judul dan bilah status.
pub fn garis_aksen(ui: &mut egui::Ui, panel: egui::Panel) {
    panel.frame(egui::Frame::new().fill(aksen())).exact_size(2.0).resizable(false).show_separator_line(false).show(ui, |_| {});
}

/// Tombol ikon persegi (toolbar). `aktif` = berbingkai aksen seperti tombol yang menyala di versi HTML.
pub fn tombol_ikon(ui: &mut egui::Ui, ik: Ikon, tip: &str, bisa: bool, aktif: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(26.0, 24.0), if bisa { egui::Sense::click() } else { egui::Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, bisa, tip));
    let p = ui.painter();
    let pl = self::p();
    muka_tombol(p, r, aktif && bisa, bisa && resp.hovered());
    let w = if !bisa { Color32::from_gray(if pl.gelap_mode() { 100 } else { 160 }) } else if aktif { pl.aksen_teks } else { pl.ikon };
    gambar(p, Rect::from_center_size(r.center(), Vec2::splat(15.0)), ik, w);
    resp.on_hover_text(tip)
}

/// Tombol ikon + teks (Plan, WSW, Label, …).
pub fn tombol_teks(ui: &mut egui::Ui, ik: Option<Ikon>, teks: &str, tip: &str, bisa: bool, aktif: bool) -> egui::Response {
    let teks = &crate::bahasa::t(teks);
    let galley = ui.painter().layout_no_wrap(teks.to_string(), egui::FontId::proportional(12.5), self::teks());
    let kiri = if ik.is_some() { 25.0 } else { 8.0 };
    let lebar = kiri + 6.0 + galley.size().x;
    let (r, resp) = ui.allocate_exact_size(egui::vec2(lebar, 24.0), if bisa { egui::Sense::click() } else { egui::Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, bisa, teks));
    let p = ui.painter();
    let pl = self::p();
    muka_tombol(p, r, aktif && bisa, bisa && resp.hovered());
    let w = if !bisa { Color32::from_gray(if pl.gelap_mode() { 100 } else { 160 }) } else if aktif { pl.aksen_teks } else { pl.ikon };
    if let Some(ik) = ik {
        gambar(p, Rect::from_center_size(egui::pos2(r.left() + 13.0, r.center().y), Vec2::splat(14.0)), ik, w);
    }
    let tw = if bisa { pl.teks } else { Color32::from_gray(if pl.gelap_mode() { 100 } else { 150 }) };
    p.text(egui::pos2(r.left() + kiri, r.center().y), egui::Align2::LEFT_CENTER, teks, egui::FontId::proportional(12.5), tw);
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

/// Teks berhalo yang berlawanan dengan terang hurufnya: terbaca di kanvas putih maupun di 3D gelap.
pub fn teks_halo(p: &egui::Painter, pos: Pos2, align: egui::Align2, s: &str, font: egui::FontId, warna: Color32) -> Rect {
    let g = p.layout_no_wrap(s.to_string(), font.clone(), warna);
    let r = align.anchor_size(pos, g.size());
    let halo = if warna.intensity() > 0.55 { Color32::from_rgba_unmultiplied(10, 14, 18, 215) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 215) };
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
        p.text(r.min + egui::vec2(dx, dy), egui::Align2::LEFT_TOP, s, font.clone(), halo);
    }
    p.galley(r.min, g, warna);
    r
}

/// Huruf antarmuka Liberation Sans (metrik Arial, seperti GC-Ex Block Model; `aset/LISENSI-Liberation.txt`) dan
/// font cadangan simbol (subset DejaVu Sans, lisensi bebas — `aset/LISENSI-DejaVu.txt`): font bawaan egui
/// tidak memuat panah (→), ≈, ≤, ≥, ✓, ▲ … yang dipakai teks HTML.
fn pasang_font(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("simbol".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../aset/simbol.ttf"))));
    for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        f.families.entry(fam).or_default().push("simbol".into());
    }
    let mut cadangan = f.families[&egui::FontFamily::Proportional].clone();
    for (nama, isi, fam) in [
        ("huruf", &include_bytes!("../aset/LiberationSans-Regular.ttf")[..], egui::FontFamily::Proportional),
        ("tebal", &include_bytes!("../aset/LiberationSans-Bold.ttf")[..], egui::FontFamily::Name("tebal".into())),
    ] {
        f.font_data.insert(nama.into(), std::sync::Arc::new(egui::FontData::from_static(isi)));
        cadangan.insert(0, nama.into());
        f.families.insert(fam, cadangan.clone());
        cadangan.remove(0);
    }
    let _ = egui::TEBAL.set(egui::FontFamily::Name("tebal".into()));
    ctx.set_fonts(f);
}

#[cfg(test)]
mod uji {
    use super::*;
    fn h(c: Color32) -> [u8; 3] {
        [c.r(), c.g(), c.b()]
    }
    /// Bingkai & panel tema Terang = keluarga GC-Ex (`block-model/web-src/keluarga_bm.css`), aksen = malakit Ore Works.
    #[test]
    fn terang_memakai_bingkai_keluarga_gcex() {
        let p = Palet::buat(Tema::Terang, aksen_dari("teal"));
        for (nama, warna, acuan) in [
            ("--top", p.gelap, [0x1c, 0x27, 0x33]),
            ("--toptx", p.teks_gelap, [0xe8, 0xec, 0xf2]),
            ("--bg", p.panel, [0xed, 0xeb, 0xe6]),
            ("--sf", p.toolbar, [0xf7, 0xf5, 0xf0]),
            ("--bd", p.garis, [0xd3, 0xcd, 0xc1]),
            ("--tx", p.teks, [0x1c, 0x27, 0x33]),
            ("--mu", p.redup, [0x5c, 0x66, 0x72]),
            ("aksen malakit", p.aksen, [0x17, 0x80, 0x6b]),
        ] {
            assert_eq!(h(warna), acuan, "{nama}");
        }
        for latar in [p.panel, p.toolbar, p.kertas] {
            for (nama, t) in [("teks", p.teks), ("redup", p.redup), ("aksen_teks", p.aksen_teks)] {
                assert!(kontras(h(t), h(latar)) >= 4.5, "{nama} di atas {latar:?}: {:.2}", kontras(h(t), h(latar)));
            }
        }
    }
    /// Tema bawaan = palet native keluarga GC-Ex (`warna!` tema gelap di `bm-app/src/tema.rs`, sama dengan Pit Studio).
    #[test]
    fn bawaan_memakai_palet_gcex_native() {
        assert_eq!(Tema::default(), Tema::Native);
        assert_eq!(aksen_bawaan("native"), "baja");
        assert_eq!(aksen_bawaan("terang"), "teal");
        let p = Palet::buat(Tema::default(), aksen_dari("baja"));
        for (nama, warna, acuan) in [
            ("pri", p.aksen_teks, [0x6e, 0x9f, 0xd9]),
            ("tx", p.teks, [0xe2, 0xe2, 0xe2]),
            ("redup", p.redup, [0xa4, 0xa8, 0xad]),
            ("panel", p.panel, [0x2a, 0x2a, 0x2a]),
            ("garis", p.garis, [0x4a, 0x4a, 0x4a]),
            ("bd", p.garis_halus, [0x3a, 0x3a, 0x3a]),
            ("latar_3d", p.langit_atas, [0x16, 0x16, 0x16]),
            ("halus", p.belang, [0x32, 0x32, 0x32]),
            ("kotak", visual(&p).extreme_bg_color, [0x1f, 0x1f, 0x1f]),
        ] {
            assert_eq!(h(warna), acuan, "{nama}");
        }
        assert!(kontras(h(p.teks), h(p.aksen_muda)) >= 4.5, "teks di baris terpilih");
    }
    #[test]
    fn kontras_palet_semua_tema_aksen() {
        for (t, k, _) in TEMA {
            assert_eq!(tema_dari(k), t);
            for (ak, _, a) in AKSEN_PIL {
                let p = Palet::buat(t, a);
                let min = if t == Tema::Kontras { 7.0 } else { 4.5 };
                assert!(kontras(h(p.teks), h(p.kertas)) >= min, "{k}/{ak} teks");
                assert!(kontras(h(p.teks), h(p.panel)) >= min, "{k}/{ak} teks panel");
                assert!(kontras(h(p.aksen), [255; 3]) >= 4.5, "{k}/{ak} tombol aksen + teks putih");
                assert!(kontras(h(p.aksen_teks), h(p.kertas)) >= 4.5, "{k}/{ak} aksen sebagai teks");
                assert!(kontras(h(p.teks_gelap), h(p.gelap)) >= 7.0, "{k}/{ak} bilah judul");
            }
        }
        assert_eq!(tema_dari("tak-dikenal"), Tema::Native);
        assert_eq!(aksen_dari("x"), AKSEN_PIL[0].2);
        // malakit pada tema terang = warna HTML apa adanya
        assert_eq!(Palet::buat(Tema::Terang, aksen_dari(aksen_bawaan("terang"))).aksen, Color32::from_rgb(0x17, 0x80, 0x6b));
    }
}
