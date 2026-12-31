//! Kanvas raster sederhana untuk lembar peta (Layout peta → pratinjau, PNG, PDF).
//!
//! Meniru bagian Canvas 2D yang dipakai `flRender` HTML: garis, poligon (even-odd), lingkaran, persegi,
//! teks (dengan halo / `strokeText` putih, rotasi, perataan), gambar (ortofoto / logo / inset) dan klip.
//! Dirender di CPU dengan `vello_cpu` (sudah dipakai epaint untuk huruf), jadi tidak butuh GPU dan
//! bisa diuji di CI. Huruf: Liberation Sans (metrik sama dengan Arial di HTML), dipangkas ke Latin.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use skrifa::{FontRef, GlyphId, MetadataProvider, instance::{LocationRef, Size}, outline::DrawSettings};
use vello_cpu::kurbo::{Affine, BezPath, Cap, Join, Rect, Shape, Stroke};
use vello_cpu::peniko::{Fill, ImageAlphaType, ImageQuality, ImageSampler};
use vello_cpu::{Image, ImageSource, PixelMetadata, Pixmap, RenderContext, Resources, color::AlphaColor};

pub type Rgba = [u8; 4];

static F_REG: &[u8] = include_bytes!("../aset/LiberationSans-Regular.ttf");
static F_BOLD: &[u8] = include_bytes!("../aset/LiberationSans-Bold.ttf");
static F_SIMBOL: &[u8] = include_bytes!("../aset/simbol.ttf");

/// Warna dari "#rrggbb" / "#rgb" / "#rrggbbaa"; galat → hitam.
pub fn hex(s: &str) -> Rgba {
    let t = s.trim().trim_start_matches('#');
    let h = |i: usize, n: usize| u8::from_str_radix(t.get(i..i + n).unwrap_or("0"), 16).unwrap_or(0);
    match t.len() {
        3 => [h(0, 1) * 17, h(1, 1) * 17, h(2, 1) * 17, 255],
        6 => [h(0, 2), h(2, 2), h(4, 2), 255],
        8 => [h(0, 2), h(2, 2), h(4, 2), h(6, 2)],
        _ => [0, 0, 0, 255],
    }
}

/// rgba(r,g,b,a) gaya CSS (a 0–1).
pub fn rgba(r: u8, g: u8, b: u8, a: f64) -> Rgba {
    [r, g, b, (a.clamp(0.0, 1.0) * 255.0).round() as u8]
}

fn warna(c: Rgba) -> AlphaColor<vello_cpu::color::Srgb> {
    AlphaColor::from_rgba8(c[0], c[1], c[2], c[3])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RataH {
    Kiri,
    Tengah,
    Kanan,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RataV {
    /// garis dasar (Canvas `alphabetic`)
    Dasar,
    Tengah,
    Atas,
    Bawah,
}

/// Gaya teks: ukuran px, tebal, warna, perataan, sudut (radian, searah jarum jam), halo (lebar, warna).
#[derive(Clone, Copy, Debug)]
pub struct Gaya {
    pub px: f64,
    pub tebal: bool,
    pub c: Rgba,
    pub h: RataH,
    pub v: RataV,
    pub rot: f64,
    pub halo: Option<(f64, Rgba)>,
}
impl Gaya {
    pub fn new(px: f64, c: Rgba) -> Self {
        Gaya { px, tebal: false, c, h: RataH::Kiri, v: RataV::Dasar, rot: 0.0, halo: None }
    }
    pub fn tebal(mut self, b: bool) -> Self {
        self.tebal = b;
        self
    }
    pub fn rata(mut self, h: RataH, v: RataV) -> Self {
        self.h = h;
        self.v = v;
        self
    }
    pub fn putar(mut self, a: f64) -> Self {
        self.rot = a;
        self
    }
    pub fn halo(mut self, w: f64, c: Rgba) -> Self {
        self.halo = Some((w, c));
        self
    }
}

struct Huruf {
    f: [FontRef<'static>; 3],
    upem: [f64; 3],
    asc: f64,
    desc: f64,
    /// (font, glyph) → (lintasan satuan-em, lebar maju satuan-em)
    cache: RefCell<HashMap<(u8, u32), (Arc<BezPath>, f64)>>,
}

impl Huruf {
    fn baru() -> Huruf {
        let f = [FontRef::new(F_REG).expect("font"), FontRef::new(F_BOLD).expect("font"), FontRef::new(F_SIMBOL).expect("font")];
        let m = f[0].metrics(Size::unscaled(), LocationRef::default());
        let upem = [0, 1, 2].map(|i| f[i].metrics(Size::unscaled(), LocationRef::default()).units_per_em.max(1) as f64);
        Huruf { asc: m.ascent as f64 / upem[0], desc: -m.descent as f64 / upem[0], upem, f, cache: RefCell::new(HashMap::new()) }
    }
    /// glyph untuk karakter: huruf utama (biasa/tebal), lalu cadangan simbol.
    fn glyph(&self, ch: char, tebal: bool) -> (u8, GlyphId) {
        let a = if tebal { 1u8 } else { 0 };
        for i in [a, 2] {
            if let Some(g) = self.f[i as usize].charmap().map(ch) {
                if g.to_u32() != 0 {
                    return (i, g);
                }
            }
        }
        (a, GlyphId::new(0))
    }
    fn ambil(&self, fi: u8, g: GlyphId) -> (Arc<BezPath>, f64) {
        if let Some(v) = self.cache.borrow().get(&(fi, g.to_u32())) {
            return v.clone();
        }
        let f = &self.f[fi as usize];
        let up = self.upem[fi as usize];
        let adv = f.glyph_metrics(Size::unscaled(), LocationRef::default()).advance_width(g).unwrap_or(0.0) as f64 / up;
        let mut p = BezPath::new();
        if let Some(o) = f.outline_glyphs().get(g) {
            let mut pen = Pena { p: &mut p, s: 1.0 / up };
            let _ = o.draw(DrawSettings::unhinted(Size::unscaled(), LocationRef::default()), &mut pen);
        }
        let v = (Arc::new(p), adv);
        self.cache.borrow_mut().insert((fi, g.to_u32()), v.clone());
        v
    }
    fn lebar(&self, t: &str, px: f64, tebal: bool) -> f64 {
        t.chars().map(|c| {
            let (fi, g) = self.glyph(c, tebal);
            self.ambil(fi, g).1
        }).sum::<f64>() * px
    }
}

struct Pena<'a> {
    p: &'a mut BezPath,
    s: f64,
}
impl skrifa::outline::OutlinePen for Pena<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.p.move_to((x as f64 * self.s, -y as f64 * self.s));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.p.line_to((x as f64 * self.s, -y as f64 * self.s));
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let s = self.s;
        self.p.quad_to((a as f64 * s, -b as f64 * s), (x as f64 * s, -y as f64 * s));
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let s = self.s;
        self.p.curve_to((a as f64 * s, -b as f64 * s), (c as f64 * s, -d as f64 * s), (x as f64 * s, -y as f64 * s));
    }
    fn close(&mut self) {
        self.p.close_path();
    }
}

thread_local! {
    static HURUF: Huruf = Huruf::baru();
}

/// Lebar teks (px) — padanan `measureText(t).width`.
pub fn lebar_teks(t: &str, px: f64, tebal: bool) -> f64 {
    let t = &*tj(t);
    HURUF.with(|h| h.lebar(t, px, tebal))
}

/// kait terjemahan teks lembar peta (dipasang `bahasa::pasang`)
pub static TERJEMAH: std::sync::RwLock<Option<fn(&str) -> Option<String>>> = std::sync::RwLock::new(None);

fn tj(t: &str) -> std::borrow::Cow<'_, str> {
    match TERJEMAH.read().ok().and_then(|f| *f).and_then(|f| f(t)) {
        Some(x) => x.into(),
        None => t.into(),
    }
}

/// Potong teks dengan "…" sampai muat `maks` px.
pub fn pangkas(t: &str, px: f64, tebal: bool, maks: f64) -> String {
    let t = &*tj(t);
    if lebar_teks(t, px, tebal) <= maks {
        return t.to_string();
    }
    let mut c: Vec<char> = t.chars().collect();
    while c.len() > 3 {
        c.truncate(c.len().saturating_sub(2));
        let s: String = c.iter().collect::<String>() + "…";
        if lebar_teks(&s, px, tebal) <= maks {
            return s;
        }
    }
    c.iter().collect::<String>() + "…"
}

/// Lintasan teks pada koordinat kanvas.
pub fn lintasan_teks(t: &str, x: f64, y: f64, g: &Gaya) -> BezPath {
    HURUF.with(|h| {
        let w = h.lebar(t, g.px, g.tebal);
        let dx = match g.h {
            RataH::Kiri => 0.0,
            RataH::Tengah => -w / 2.0,
            RataH::Kanan => -w,
        };
        // Canvas: middle = tengah em-box (asc−desc)/2 di atas garis dasar; top = ascent; bottom = descent.
        let dy = match g.v {
            RataV::Dasar => 0.0,
            RataV::Tengah => (h.asc - h.desc) / 2.0 * g.px,
            RataV::Atas => h.asc * g.px,
            RataV::Bawah => -h.desc * g.px,
        };
        let a = Affine::translate((x, y)) * Affine::rotate(g.rot) * Affine::translate((dx, dy));
        let mut out = BezPath::new();
        let mut pen = 0.0;
        for c in t.chars() {
            let (fi, gid) = h.glyph(c, g.tebal);
            let (p, adv) = h.ambil(fi, gid);
            let m = a * Affine::translate((pen, 0.0)) * Affine::scale(g.px);
            for el in p.elements() {
                out.push(m * *el);
            }
            pen += adv * g.px;
        }
        out
    })
}

fn bez(pts: &[[f64; 2]], tutup: bool) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in pts.iter().enumerate() {
        if !q[0].is_finite() || !q[1].is_finite() {
            continue;
        }
        if i == 0 {
            p.move_to((q[0], q[1]));
        } else {
            p.line_to((q[0], q[1]));
        }
    }
    if tutup && pts.len() > 2 {
        p.close_path();
    }
    p
}

/// Gaya garis.
#[derive(Clone, Debug)]
pub struct Pena2 {
    pub w: f64,
    pub c: Rgba,
    pub bulat: bool,
    pub putus: Vec<f64>,
}
impl Pena2 {
    pub fn new(w: f64, c: Rgba) -> Self {
        Pena2 { w, c, bulat: false, putus: vec![] }
    }
    pub fn bulat(mut self) -> Self {
        self.bulat = true;
        self
    }
    pub fn putus(mut self, d: &[f64]) -> Self {
        self.putus = d.to_vec();
        self
    }
}

pub struct Kanvas {
    ctx: RenderContext,
    pub w: u16,
    pub h: u16,
    klip: usize,
}

impl Kanvas {
    /// Kanvas baru berlatar putih (seperti `fillRect` putih di awal flRender).
    pub fn new(w: u32, h: u32) -> Kanvas {
        let (w, h) = (w.clamp(1, 16000) as u16, h.clamp(1, 16000) as u16);
        let set = vello_cpu::RenderSettings { num_threads: 0, ..Default::default() };
        let mut k = Kanvas { ctx: RenderContext::new_with(w, h, set), w, h, klip: 0 };
        k.persegi(0.0, 0.0, w as f64, h as f64, [255, 255, 255, 255]);
        k
    }

    fn stroke(&mut self, p: &Pena2) {
        let mut s = Stroke::new(p.w.max(0.01));
        if p.bulat {
            s = s.with_caps(Cap::Round).with_join(Join::Round);
        } else {
            s = s.with_caps(Cap::Butt).with_join(Join::Miter);
        }
        if !p.putus.is_empty() {
            s = s.with_dashes(0.0, p.putus.iter().copied());
        }
        self.ctx.set_stroke(s);
        self.ctx.set_paint(warna(p.c));
    }

    pub fn persegi(&mut self, x: f64, y: f64, w: f64, h: f64, c: Rgba) {
        self.ctx.set_paint(warna(c));
        self.ctx.fill_rect(&Rect::new(x, y, x + w, y + h));
    }
    pub fn bingkai(&mut self, x: f64, y: f64, w: f64, h: f64, p: &Pena2) {
        self.stroke(p);
        self.ctx.stroke_path(&Rect::new(x, y, x + w, y + h).to_path(0.1));
    }
    pub fn garis(&mut self, pts: &[[f64; 2]], p: &Pena2) {
        if pts.len() < 2 {
            return;
        }
        self.stroke(p);
        self.ctx.stroke_path(&bez(pts, false));
    }
    /// Banyak ruas sekaligus (satu warna): [x0,y0,x1,y1].
    pub fn ruas(&mut self, seg: &[[f64; 4]], p: &Pena2) {
        if seg.is_empty() {
            return;
        }
        let mut b = BezPath::new();
        for s in seg {
            b.move_to((s[0], s[1]));
            b.line_to((s[2], s[3]));
        }
        self.stroke(p);
        self.ctx.stroke_path(&b);
    }
    /// Poligon (cincin luar + lubang) dengan aturan even-odd.
    pub fn poligon(&mut self, cincin: &[Vec<[f64; 2]>], isi: Option<Rgba>, tepi: Option<&Pena2>) {
        let mut b = BezPath::new();
        for r in cincin {
            for el in bez(r, true).elements() {
                b.push(*el);
            }
        }
        if let Some(c) = isi {
            self.ctx.set_fill_rule(Fill::EvenOdd);
            self.ctx.set_paint(warna(c));
            self.ctx.fill_path(&b);
            self.ctx.set_fill_rule(Fill::NonZero);
        }
        if let Some(p) = tepi {
            self.stroke(p);
            self.ctx.stroke_path(&b);
        }
    }
    pub fn lingkaran(&mut self, x: f64, y: f64, r: f64, isi: Option<Rgba>, tepi: Option<&Pena2>) {
        let b = vello_cpu::kurbo::Circle::new((x, y), r.max(0.01)).to_path(0.05);
        if let Some(c) = isi {
            self.ctx.set_paint(warna(c));
            self.ctx.fill_path(&b);
        }
        if let Some(p) = tepi {
            self.stroke(p);
            self.ctx.stroke_path(&b);
        }
    }
    /// Lintasan bebas (mis. glyph struktur).
    pub fn isi_lintasan(&mut self, b: &BezPath, c: Rgba) {
        self.ctx.set_paint(warna(c));
        self.ctx.fill_path(b);
    }
    pub fn gores_lintasan(&mut self, b: &BezPath, p: &Pena2) {
        self.stroke(p);
        self.ctx.stroke_path(b);
    }

    /// Teks (fillText, dengan halo = strokeText dulu bila diminta). Mengembalikan lebar.
    pub fn teks(&mut self, t: &str, x: f64, y: f64, g: &Gaya) -> f64 {
        if t.is_empty() {
            return 0.0;
        }
        let t = &*tj(t);
        let b = lintasan_teks(t, x, y, g);
        if let Some((w, c)) = g.halo {
            self.stroke(&Pena2::new(w, c).bulat());
            self.ctx.stroke_path(&b);
        }
        self.ctx.set_paint(warna(g.c));
        self.ctx.fill_path(&b);
        lebar_teks(t, g.px, g.tebal)
    }

    /// Gambar RGBA (tidak premultiplied) dipetakan oleh `a` (piksel gambar → kanvas), digambar di dalam `tujuan`.
    pub fn gambar(&mut self, rgba: &[u8], iw: u32, ih: u32, a: Affine, alpha: f32) {
        if iw == 0 || ih == 0 || rgba.len() != (iw * ih * 4) as usize || iw > 65535 || ih > 65535 {
            return;
        }
        let pm = Pixmap::from_parts(rgba.to_vec(), iw as u16, ih as u16, PixelMetadata::new(ImageAlphaType::Alpha, true));
        let img = Image {
            image: ImageSource::Pixmap(Arc::new(pm)),
            sampler: ImageSampler { quality: ImageQuality::Medium, alpha, ..Default::default() },
        };
        self.ctx.set_transform(a);
        self.ctx.set_paint(img);
        self.ctx.set_paint_transform(Affine::IDENTITY);
        self.ctx.fill_rect(&Rect::new(0.0, 0.0, iw as f64, ih as f64));
        self.ctx.reset_transform();
    }
    /// Gambar kanvas lain di (x,y) ukuran asli.
    pub fn tempel(&mut self, k: Kanvas, x: f64, y: f64) {
        let (w, h) = (k.w as u32, k.h as u32);
        let d = k.selesai();
        self.gambar(&d, w, h, Affine::translate((x, y)), 1.0);
    }

    pub fn klip(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.ctx.push_clip_layer(&Rect::new(x, y, x + w, y + h).to_path(0.1));
        self.klip += 1;
    }
    /// Klip dengan lintasan bebas.
    pub fn klip_poli(&mut self, pts: &[[f64; 2]]) {
        self.ctx.push_clip_layer(&bez(pts, true));
        self.klip += 1;
    }
    pub fn opasitas(&mut self, a: f32) {
        self.ctx.push_opacity_layer(a);
        self.klip += 1;
    }
    /// Lepas klip / lapisan opasitas terakhir.
    pub fn lepas(&mut self) {
        if self.klip > 0 {
            self.ctx.pop_layer();
            self.klip -= 1;
        }
    }

    /// Render → RGBA 8-bit tidak premultiplied (w*h*4).
    pub fn selesai(mut self) -> Vec<u8> {
        while self.klip > 0 {
            self.lepas();
        }
        self.ctx.flush();
        let mut pm = Pixmap::new(self.w, self.h);
        let mut res = Resources::new();
        self.ctx.render(&mut pm, &mut res);
        let mut d = pm.data_as_u8_slice().to_vec();
        for p in d.chunks_exact_mut(4) {
            let a = p[3] as u32;
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        d
    }
}

/// PNG dari RGBA.
pub fn png(rgba: &[u8], w: u32, h: u32) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let img = image::RgbaImage::from_raw(w, h, rgba.to_vec()).ok_or("ukuran gambar salah")?;
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(out)
}

/// JPEG (kualitas 0–100) dari RGBA, latar putih.
pub fn jpeg(rgba: &[u8], w: u32, h: u32, q: u8) -> Result<Vec<u8>, String> {
    let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| {
        let a = p[3] as u32;
        [0, 1, 2].map(|i| ((p[i] as u32 * a + 255 * (255 - a)) / 255) as u8)
    }).collect();
    let mut out = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, q);
    enc.encode(&rgb, w, h, image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
    Ok(out)
}

/// PDF satu halaman berisi JPEG (port `flPdf`: DCTDecode, halaman = ukuran kertas dalam pt).
pub fn pdf_jpeg(jpg: &[u8], w: u32, h: u32, mm_w: f64, mm_h: f64) -> Vec<u8> {
    let pw = mm_w / 25.4 * 72.0;
    let ph = mm_h / 25.4 * 72.0;
    let isi = format!("q {:.2} 0 0 {:.2} 0 0 cm /Im0 Do Q", pw, ph);
    let mut o: Vec<u8> = Vec::new();
    let mut off = vec![0usize; 6];
    o.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let obj = |o: &mut Vec<u8>, off: &mut Vec<usize>, n: usize, s: &[u8]| {
        off[n] = o.len();
        o.extend_from_slice(format!("{} 0 obj\n", n).as_bytes());
        o.extend_from_slice(s);
        o.extend_from_slice(b"\nendobj\n");
    };
    obj(&mut o, &mut off, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    obj(&mut o, &mut off, 2, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    obj(&mut o, &mut off, 3, format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>", pw, ph).as_bytes());
    let mut im = format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", w, h, jpg.len()).into_bytes();
    im.extend_from_slice(jpg);
    im.extend_from_slice(b"\nendstream");
    obj(&mut o, &mut off, 4, &im);
    let mut c = format!("<< /Length {} >>\nstream\n", isi.len()).into_bytes();
    c.extend_from_slice(isi.as_bytes());
    c.extend_from_slice(b"\nendstream");
    obj(&mut o, &mut off, 5, &c);
    let xref = o.len();
    o.extend_from_slice(b"xref\n0 6\n0000000000 65535 f \n");
    for n in off.iter().skip(1) {
        o.extend_from_slice(format!("{:010} 00000 n \n", n).as_bytes());
    }
    o.extend_from_slice(format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n", xref).as_bytes());
    o
}

#[cfg(test)]
mod uji {
    use super::*;

    fn px(d: &[u8], w: u16, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * w as u32 + x) * 4) as usize;
        [d[i], d[i + 1], d[i + 2], d[i + 3]]
    }

    #[test]
    fn persegi_garis_klip() {
        let mut k = Kanvas::new(100, 60);
        k.persegi(10.0, 10.0, 20.0, 20.0, hex("#ff0000"));
        k.klip(50.0, 0.0, 50.0, 60.0);
        k.persegi(40.0, 40.0, 30.0, 10.0, hex("#0000ff"));
        k.lepas();
        k.garis(&[[0.0, 55.0], [100.0, 55.0]], &Pena2::new(2.0, hex("#00ff00")));
        let w = k.w;
        let d = k.selesai();
        assert_eq!(px(&d, w, 20, 20), [255, 0, 0, 255]);
        assert_eq!(px(&d, w, 5, 5), [255, 255, 255, 255]);
        assert_eq!(px(&d, w, 45, 45), [255, 255, 255, 255], "di luar klip tidak tergambar");
        assert_eq!(px(&d, w, 60, 45), [0, 0, 255, 255]);
        assert_eq!(px(&d, w, 30, 55)[1], 255);
    }

    #[test]
    fn teks_lebar_dan_tinta() {
        // Liberation Sans metriknya sama dengan Arial: "Ore Works" = 4,778 em (lebar maju Arial) × 13 px.
        let w = lebar_teks("Ore Works", 13.0, false);
        assert!((w - 62.114).abs() < 0.01, "lebar {w}");
        assert!(lebar_teks("Ore Works", 13.0, true) > w);
        let mut k = Kanvas::new(120, 40);
        k.teks("HHH", 10.0, 30.0, &Gaya::new(20.0, hex("#000")));
        let kw = k.w;
        let d = k.selesai();
        let gelap = (0..120u32).flat_map(|x| (0..40u32).map(move |y| (x, y))).filter(|&(x, y)| px(&d, kw, x, y)[0] < 100).count();
        assert!(gelap > 60, "teks harus menorehkan tinta ({gelap})");
        // tinta berada di atas garis dasar
        assert!(px(&d, kw, 12, 35)[0] > 200);
        assert_eq!(pangkas("Peta Pemetaan Lapangan", 12.0, false, 60.0).chars().last(), Some('…'));
    }

    #[test]
    fn gambar_dan_pdf() {
        let mut k = Kanvas::new(40, 40);
        let img = vec![0u8, 128, 0, 255].repeat(4);
        k.gambar(&img, 2, 2, Affine::translate((10.0, 10.0)) * Affine::scale(10.0), 1.0);
        let w = k.w;
        let d = k.selesai();
        assert_eq!(px(&d, w, 20, 20)[1], 128);
        assert_eq!(px(&d, w, 35, 35), [255, 255, 255, 255]);
        let j = jpeg(&d, 40, 40, 92).unwrap();
        assert_eq!(&j[..2], &[0xFF, 0xD8]);
        let p = pdf_jpeg(&j, 40, 40, 297.0, 210.0);
        let s = String::from_utf8_lossy(&p);
        assert!(s.starts_with("%PDF-1.4") && s.contains("/MediaBox [0 0 841.89 595.28]") && s.trim_end().ends_with("%%EOF"));
        // xref menunjuk tepat ke "1 0 obj"
        let x = p.windows(5).position(|w| w == b"xref\n").unwrap();
        let ek = String::from_utf8_lossy(&p[x..]).to_string();
        let o1: usize = ek.lines().nth(3).unwrap()[..10].parse().unwrap();
        assert!(p[o1..].starts_with(b"1 0 obj"), "offset xref harus byte, bukan karakter");
    }
}
