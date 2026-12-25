//! Render lembar Layout peta: [`Op`] → gambar (pratinjau & PNG, tiny-skia) dan PDF vektor satu halaman. Huruf memakai font yang
//! dikemas (Plex Sans, simbol DejaVu) sebagai garis luar, jadi PDF tidak bergantung font di komputer pembaca.
use ps_core::layout::{Cat, Op, Rata};
use skrifa::{FontRef, GlyphId, MetadataProvider, instance::LocationRef, instance::Size, outline::DrawSettings, outline::OutlinePen};
use std::io::Write;
use std::sync::OnceLock;
use tiny_skia as ts;

/// potongan jalur dalam piksel lembar
#[derive(Clone, Copy)]
enum Seg {
    M([f64; 2]),
    L([f64; 2]),
    C([f64; 2], [f64; 2], [f64; 2]),
    Z,
}

struct Huruf {
    f: [FontRef<'static>; 3],
}
fn huruf() -> &'static Huruf {
    static H: OnceLock<Huruf> = OnceLock::new();
    H.get_or_init(|| {
        let b: [&'static [u8]; 3] = [include_bytes!("../fonts/IBMPlexSans-400.ttf"), include_bytes!("../fonts/IBMPlexSans-600.ttf"), include_bytes!("../fonts/DejaVuSans-simbol.ttf")];
        Huruf { f: b.map(|b| FontRef::new(b).expect("font kemasan")) }
    })
}
impl Huruf {
    /// (font, glyph, lebar maju) tiap huruf; huruf yang tidak ada di kedua font dilewati
    fn glyph(&self, s: &str, sz: f64, tebal: bool) -> Vec<(usize, GlyphId, f64)> {
        s.chars()
            .filter_map(|c| {
                [usize::from(tebal), 2].into_iter().find_map(|i| {
                    let g = self.f[i].charmap().map(c)?;
                    let w = self.f[i].glyph_metrics(Size::new(sz as f32), LocationRef::default()).advance_width(g)?;
                    Some((i, g, w as f64))
                })
            })
            .collect()
    }
}
/// lebar teks (piksel lembar)
pub fn lebar(s: &str, sz: f64, tebal: bool) -> f64 {
    huruf().glyph(s, sz, tebal).iter().map(|g| g.2).sum()
}

/// kumpulkan garis luar glyph; `ke` memindahkan titik huruf (y ke atas) ke lembar
struct Pena<'a, F: Fn(f64, f64) -> [f64; 2]> {
    o: &'a mut Vec<Seg>,
    ke: F,
    p: [f64; 2],
}
impl<F: Fn(f64, f64) -> [f64; 2]> Pena<'_, F> {
    fn k(&self, x: f32, y: f32) -> [f64; 2] {
        (self.ke)(x as f64, y as f64)
    }
}
impl<F: Fn(f64, f64) -> [f64; 2]> OutlinePen for Pena<'_, F> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.p = self.k(x, y);
        self.o.push(Seg::M(self.p));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.p = self.k(x, y);
        self.o.push(Seg::L(self.p));
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let (a, c, b) = (self.p, self.k(cx, cy), self.k(x, y));
        let t = |p: [f64; 2]| [p[0] + (c[0] - p[0]) * 2.0 / 3.0, p[1] + (c[1] - p[1]) * 2.0 / 3.0];
        self.o.push(Seg::C(t(a), t(b), b));
        self.p = b;
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        let q = [self.k(ax, ay), self.k(bx, by), self.k(x, y)];
        self.o.push(Seg::C(q[0], q[1], q[2]));
        self.p = q[2];
    }
    fn close(&mut self) {
        self.o.push(Seg::Z);
    }
}

fn teks(s: &str, p: [f64; 2], sz: f64, tebal: bool, rata: Rata, tegak: bool, tengah: bool) -> Vec<Seg> {
    let h = huruf();
    let g = h.glyph(s, sz, tebal);
    let w: f64 = g.iter().map(|g| g.2).sum();
    let mut x = match rata {
        Rata::Kiri => 0.0,
        Rata::Tengah => -w / 2.0,
        Rata::Kanan => -w,
    };
    // `tengah`: tengah tinggi huruf besar di p
    let dy = if tengah { sz * 0.35 } else { 0.0 };
    let mut o = Vec::new();
    for (i, id, maju) in g {
        let ke = |gx: f64, gy: f64| {
            let (a, b) = (x + gx, dy - gy);
            if tegak { [p[0] + b, p[1] - a] } else { [p[0] + a, p[1] + b] }
        };
        if let Some(q) = h.f[i].outline_glyphs().get(id) {
            let _ = q.draw(DrawSettings::unhinted(Size::new(sz as f32), LocationRef::default()), &mut Pena { o: &mut o, ke, p: p });
        }
        x += maju;
    }
    o
}
fn jalur(j: &[Vec<[f64; 2]>]) -> Vec<Seg> {
    let mut o = Vec::new();
    for p in j {
        // titik awal = akhir → ditutup, supaya sudutnya tersambung
        let tutup = p.len() > 3 && p.first() == p.last();
        let q = if tutup { &p[..p.len() - 1] } else { &p[..] };
        o.extend(q.iter().enumerate().map(|(i, &v)| if i == 0 { Seg::M(v) } else { Seg::L(v) }));
        if tutup {
            o.push(Seg::Z);
        }
    }
    o
}
fn lingkaran(c: [f64; 2], r: f64) -> Vec<Seg> {
    let k = r * 0.552_284_75;
    let p = |x: f64, y: f64| [c[0] + x, c[1] + y];
    vec![
        Seg::M(p(r, 0.0)),
        Seg::C(p(r, k), p(k, r), p(0.0, r)),
        Seg::C(p(-k, r), p(-r, k), p(-r, 0.0)),
        Seg::C(p(-r, -k), p(-k, -r), p(0.0, -r)),
        Seg::C(p(k, -r), p(r, -k), p(r, 0.0)),
        Seg::Z,
    ]
}

/// tujuan gambar: raster atau PDF
trait Kertas {
    fn isi(&mut self, s: &[Seg], c: Cat);
    fn garis(&mut self, s: &[Seg], c: Cat, tebal: f64, putus: &[f64]);
    fn raster(&mut self, m: &[f64; 6], nx: usize, ny: usize, rgba: &[u8], alfa: f64);
    fn klip(&mut self, k: Option<[f64; 4]>);
}
fn lukis(o: &[Op], k: &mut impl Kertas) {
    for q in o {
        match q {
            Op::Isi { jalur: j, cat } => k.isi(&jalur(j), *cat),
            Op::Garis { jalur: j, cat, tebal, putus } => k.garis(&jalur(j), *cat, *tebal, putus),
            Op::Lingkar { c, r, cat, tebal } => k.garis(&lingkaran(*c, *r), *cat, *tebal, &[]),
            Op::Cakram { c, r, cat } => k.isi(&lingkaran(*c, *r), *cat),
            Op::Teks { s, p, sz, tebal, cat, rata, tegak, tengah, halo } => {
                let g = teks(s, *p, *sz, *tebal, *rata, *tegak, *tengah);
                if let Some((c, w)) = halo {
                    k.garis(&g, *c, *w, &[]);
                }
                k.isi(&g, *cat);
            }
            Op::Raster { m, nx, ny, rgba, alfa } => k.raster(m, *nx, *ny, rgba, *alfa),
            Op::Klip(r) => k.klip(Some(*r)),
            Op::Lepas => k.klip(None),
        }
    }
}

/// rata-rata kotak `b` × `b` piksel; sel tepi yang tidak penuh ikut menipis
fn kecilkan(g: &ts::Pixmap, b: usize) -> Option<ts::Pixmap> {
    let (w, h) = (g.width() as usize, g.height() as usize);
    let (nw, nh) = (w.div_ceil(b), h.div_ceil(b));
    let mut o = ts::Pixmap::new(nw as u32, nh as u32)?;
    let (s, n) = (g.data(), (b * b) as u32);
    for (q, d) in o.data_mut().chunks_exact_mut(4).enumerate() {
        let (x0, y0, mut a) = (q % nw * b, q / nw * b, [0u32; 4]);
        for y in y0..(y0 + b).min(h) {
            for p in s[(y * w + x0) * 4..(y * w + (x0 + b).min(w)) * 4].chunks_exact(4) {
                (0..4).for_each(|c| a[c] += p[c] as u32);
            }
        }
        (0..4).for_each(|c| d[c] = ((a[c] + n / 2) / n) as u8);
    }
    Some(o)
}

struct Gambar {
    p: ts::Pixmap,
    k: f32,
    m: Option<ts::Mask>,
}
impl Gambar {
    fn jalur(s: &[Seg]) -> Option<ts::Path> {
        let mut b = ts::PathBuilder::new();
        let f = |p: [f64; 2]| (p[0] as f32, p[1] as f32);
        for q in s {
            match *q {
                Seg::M(p) => b.move_to(f(p).0, f(p).1),
                Seg::L(p) => b.line_to(f(p).0, f(p).1),
                Seg::C(a, c, p) => b.cubic_to(f(a).0, f(a).1, f(c).0, f(c).1, f(p).0, f(p).1),
                Seg::Z => b.close(),
            }
        }
        b.finish()
    }
    fn cat(c: Cat) -> ts::Paint<'static> {
        let mut p = ts::Paint::default();
        p.set_color_rgba8((c.0 >> 16) as u8, (c.0 >> 8) as u8, c.0 as u8, (c.1 * 255.0).round() as u8);
        p
    }
    fn t(&self) -> ts::Transform {
        ts::Transform::from_scale(self.k, self.k)
    }
}
impl Kertas for Gambar {
    fn isi(&mut self, s: &[Seg], c: Cat) {
        if let Some(j) = Self::jalur(s) {
            self.p.fill_path(&j, &Self::cat(c), ts::FillRule::Winding, self.t(), self.m.as_ref());
        }
    }
    fn garis(&mut self, s: &[Seg], c: Cat, tebal: f64, putus: &[f64]) {
        if let Some(j) = Self::jalur(s) {
            let dash = if putus.is_empty() { None } else { ts::StrokeDash::new(putus.iter().map(|v| *v as f32).collect(), 0.0) };
            let st = ts::Stroke { width: tebal as f32, line_join: ts::LineJoin::Round, dash, ..Default::default() };
            self.p.stroke_path(&j, &Self::cat(c), &st, self.t(), self.m.as_ref());
        }
    }
    fn raster(&mut self, m: &[f64; 6], nx: usize, ny: usize, rgba: &[u8], alfa: f64) {
        let Some(mut g) = ts::Pixmap::new(nx as u32, ny as u32).filter(|_| rgba.len() == nx * ny * 4) else { return };
        for (d, s) in g.pixels_mut().iter_mut().zip(rgba.chunks_exact(4)) {
            *d = ts::ColorU8::from_rgba(s[0], s[1], s[2], s[3]).premultiply();
        }
        let k = self.k as f64;
        let mut m = *m;
        // gambar jauh lebih rapat daripada lembar (ortofoto): dirata-ratakan dulu supaya tidak bergerigi
        let rapat = 1.0 / (m[0].hypot(m[1]).max(m[2].hypot(m[3])) * k).max(1e-9);
        if rapat >= 2.0 {
            let b = (rapat as usize).min(nx.max(ny));
            if let Some(h) = kecilkan(&g, b) {
                g = h;
                m[..4].iter_mut().for_each(|v| *v *= b as f64);
            }
        }
        let quality = if rapat > 1.0 { ts::FilterQuality::Bilinear } else { ts::FilterQuality::Nearest };
        let q = ts::PixmapPaint { opacity: alfa as f32, blend_mode: ts::BlendMode::SourceOver, quality };
        let f = m.map(|v| (v * k) as f32);
        self.p.draw_pixmap(0, 0, g.as_ref(), &q, ts::Transform::from_row(f[0], f[1], f[2], f[3], f[4], f[5]), self.m.as_ref());
    }
    fn klip(&mut self, k: Option<[f64; 4]>) {
        self.m = k.and_then(|[x, y, w, h]| {
            let mut m = ts::Mask::new(self.p.width(), self.p.height())?;
            let r = ts::Rect::from_xywh(x as f32, y as f32, w as f32, h as f32)?;
            m.fill_path(&ts::PathBuilder::from_rect(r), ts::FillRule::Winding, true, self.t());
            Some(m)
        });
    }
}

/// gambar lembar `w` × `h` piksel pada pembesaran `k`: (lebar, tinggi, RGBA tak tembus pandang)
pub fn raster(o: &[Op], w: f64, h: f64, k: f64) -> Option<(usize, usize, Vec<u8>)> {
    let (pw, ph) = ((w * k).round().max(1.0) as u32, (h * k).round().max(1.0) as u32);
    let mut p = ts::Pixmap::new(pw, ph)?;
    p.fill(ts::Color::WHITE);
    let mut g = Gambar { p, k: k as f32, m: None };
    lukis(o, &mut g);
    Some((pw as usize, ph as usize, g.p.take()))
}
/// berkas PNG (resolusi tercatat: `dpi`)
pub fn png(w: usize, h: usize, rgba: &[u8], dpi: f64) -> Result<Vec<u8>, String> {
    let mut b = Vec::new();
    let mut e = png::Encoder::new(&mut b, w as u32, h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let ppm = (dpi / 0.0254).round() as u32;
    e.set_pixel_dims(Some(png::PixelDimensions { xppu: ppm, yppu: ppm, unit: png::Unit::Meter }));
    let mut t = e.write_header().map_err(|e| e.to_string())?;
    t.write_image_data(rgba).map_err(|e| e.to_string())?;
    t.finish().map_err(|e| e.to_string())?;
    Ok(b)
}

struct Pdf {
    s: String,
    /// keburaman yang dipakai (‰) → /G<n>
    alfa: Vec<u32>,
    /// lebar, tinggi, warna, keburaman, warna berupa JPEG
    gambar: Vec<(usize, usize, Vec<u8>, Vec<u8>, bool)>,
}
fn padat(b: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = e.write_all(b);
    e.finish().unwrap_or_default()
}
fn n(v: f64) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}
impl Pdf {
    fn alfa(&mut self, a: f64) {
        let q = (a.clamp(0.0, 1.0) * 1000.0).round() as u32;
        let i = self.alfa.iter().position(|&x| x == q).unwrap_or_else(|| {
            self.alfa.push(q);
            self.alfa.len() - 1
        });
        self.s += &format!("/G{i} gs ");
    }
    fn warna(&mut self, c: Cat, op: &str) {
        self.alfa(c.1);
        let f = |s: u32| n((c.0 >> s & 255) as f64 / 255.0);
        self.s += &format!("{} {} {} {op}\n", f(16), f(8), f(0));
    }
    fn jalur(&mut self, s: &[Seg]) {
        let p = |v: [f64; 2]| format!("{} {}", n(v[0]), n(v[1]));
        for q in s {
            self.s += &match *q {
                Seg::M(a) => format!("{} m\n", p(a)),
                Seg::L(a) => format!("{} l\n", p(a)),
                Seg::C(a, b, c) => format!("{} {} {} c\n", p(a), p(b), p(c)),
                Seg::Z => "h\n".into(),
            };
        }
    }
}
impl Kertas for Pdf {
    fn isi(&mut self, s: &[Seg], c: Cat) {
        if !s.is_empty() {
            self.warna(c, "rg");
            self.jalur(s);
            self.s += "f\n";
        }
    }
    fn garis(&mut self, s: &[Seg], c: Cat, tebal: f64, putus: &[f64]) {
        if !s.is_empty() {
            self.warna(c, "RG");
            self.s += &format!("{} w [{}] 0 d\n", n(tebal), putus.iter().map(|v| n(*v)).collect::<Vec<_>>().join(" "));
            self.jalur(s);
            self.s += "S\n";
        }
    }
    fn raster(&mut self, m: &[f64; 6], nx: usize, ny: usize, rgba: &[u8], alfa: f64) {
        if rgba.len() != nx * ny * 4 {
            return;
        }
        let (rgb, a): (Vec<[u8; 3]>, Vec<u8>) = rgba.chunks_exact(4).map(|c| ([c[0], c[1], c[2]], c[3])).unzip();
        let (mut warna, mut dct) = (padat(rgb.as_flattened()), false);
        // foto tidak bisa dimampatkan tanpa rugi: JPEG supaya PDF tidak puluhan MB (raster kelas tetap tajam)
        if warna.len() > 2_000_000
            && let Ok(j) = crate::foto::jpeg(nx, ny, rgba)
        {
            (warna, dct) = (j, true);
        }
        self.gambar.push((nx, ny, warna, padat(&a), dct));
        let (w, h) = (nx as f64, ny as f64);
        self.s += "q ";
        self.alfa(alfa);
        // gambar PDF menempati persegi satuan dengan y ke atas
        let q = [m[0] * w, m[1] * w, -m[2] * h, -m[3] * h, m[4] + m[2] * h, m[5] + m[3] * h].map(n).join(" ");
        self.s += &format!("{q} cm /I{} Do Q\n", self.gambar.len() - 1);
    }
    fn klip(&mut self, k: Option<[f64; 4]>) {
        self.s += &match k {
            Some(r) => format!("q {} re W n\n", r.map(n).join(" ")),
            None => "Q\n".into(),
        };
    }
}
/// PDF satu halaman: `kertas` = [lebar px, tinggi px, lebar mm, tinggi mm]
pub fn pdf(o: &[Op], kertas: [f64; 4]) -> Vec<u8> {
    let mut p = Pdf { s: String::new(), alfa: Vec::new(), gambar: Vec::new() };
    let (w, h) = (kertas[2] / 25.4 * 72.0, kertas[3] / 25.4 * 72.0);
    let k = w / kertas[0];
    p.s += &format!("1 j {k:.8} 0 0 {:.8} 0 {h:.4} cm\n", -h / kertas[1]);
    lukis(o, &mut p);
    let (mut b, mut off) = (b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec(), Vec::new());
    let mut obj = |kepala: String, isi: Option<&[u8]>| {
        let saring = if kepala.contains("/Filter") { "" } else { "/Filter /FlateDecode" };
        off.push(b.len());
        b.extend(format!("{} 0 obj\n", off.len()).bytes());
        match isi {
            None => b.extend(kepala.bytes()),
            Some(d) => {
                b.extend(format!("<< {kepala} {saring} /Length {} >>\nstream\n", d.len()).bytes());
                b.extend(d);
                b.extend(b"\nendstream");
            }
        }
        b.extend(b"\nendobj\n");
    };
    obj("<< /Type /Catalog /Pages 2 0 R >>".into(), None);
    obj("<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(), None);
    let gs: String = p.alfa.iter().enumerate().map(|(i, a)| format!("/G{i} << /ca {0} /CA {0} >> ", n(*a as f64 / 1000.0))).collect();
    let xo: String = (0..p.gambar.len()).map(|i| format!("/I{i} {} 0 R ", 5 + 2 * i)).collect();
    obj(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.2} {h:.2}] /Resources << /ExtGState << {gs}>> /XObject << {xo}>> >> /Contents 4 0 R >>"), None);
    obj(String::new(), Some(&padat(p.s.as_bytes())));
    for (i, (nx, ny, rgb, a, dct)) in p.gambar.iter().enumerate() {
        let k = format!("/Type /XObject /Subtype /Image /Width {nx} /Height {ny} /BitsPerComponent 8");
        obj(format!("{k} /ColorSpace /DeviceRGB /SMask {} 0 R{}", 6 + 2 * i, if *dct { " /Filter /DCTDecode" } else { "" }), Some(rgb));
        obj(format!("{k} /ColorSpace /DeviceGray"), Some(a));
    }
    let x = b.len();
    b.extend(format!("xref\n0 {}\n0000000000 65535 f \n", off.len() + 1).bytes());
    for q in &off {
        b.extend(format!("{q:010} 00000 n \n").bytes());
    }
    b.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{x}\n%%EOF", off.len() + 1).bytes());
    b
}

#[cfg(test)]
mod uji {
    use super::*;
    use std::sync::Arc;

    fn lembar() -> Vec<Op> {
        let r: Vec<u8> = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [0, 0, 0, 0]].concat();
        vec![
            Op::Klip([10.0, 10.0, 50.0, 50.0]),
            Op::Raster { m: [20.0, 0.0, 0.0, 20.0, 10.0, 10.0], nx: 2, ny: 2, rgba: Arc::new(r), alfa: 1.0 },
            Op::Isi { jalur: vec![vec![[0.0, 40.0], [100.0, 40.0], [100.0, 50.0], [0.0, 50.0], [0.0, 40.0]]], cat: Cat(0x102030, 1.0) },
            Op::Lepas,
            Op::Teks { s: "Uji ▲ A".into(), p: [90.0, 90.0], sz: 12.0, tebal: true, cat: Cat(0, 1.0), rata: Rata::Kanan, tegak: false, tengah: false, halo: None },
        ]
    }
    /// raster: baris pertama gambar di atas, klip berlaku lalu dilepas, teks tergambar di kiri titik rata kanan
    #[test]
    fn raster_klip_teks() {
        let (w, h, b) = super::raster(&lembar(), 100.0, 100.0, 1.0).unwrap();
        let px = |x: usize, y: usize| [b[(y * w + x) * 4], b[(y * w + x) * 4 + 1], b[(y * w + x) * 4 + 2]];
        assert_eq!((w, h), (100, 100));
        assert_eq!([px(15, 15), px(45, 15), px(15, 35), px(45, 35)], [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255; 3]]);
        assert_eq!((px(30, 45), px(5, 45), px(70, 45)), ([0x10, 0x20, 0x30], [255; 3], [255; 3]));
        let gelap = |x0: usize, x1: usize| (75..95).any(|y| (x0..x1).any(|x| px(x, y)[0] < 90));
        assert!(gelap(90 - lebar("Uji A", 12.0, true) as usize, 90) && !gelap(91, 100));
    }
    /// foto rapat dirata-ratakan (kotak-kotak 1 px hitam-putih → abu rata), transform miring tetap di tempatnya; PDF memakai JPEG bila besar
    #[test]
    fn foto_rapat() {
        let n = 800;
        let r: Vec<u8> = (0..n * n).flat_map(|q| [if (q % n + q / n) % 2 == 0 { 255 } else { 0 }; 3].into_iter().chain([255])).collect();
        let k = 50.0 / n as f64;
        let o = [Op::Raster { m: [0.0, k, -k, 0.0, 70.0, 20.0], nx: n, ny: n, rgba: Arc::new(r), alfa: 1.0 }];
        let (w, _, b) = super::raster(&o, 100.0, 100.0, 1.0).unwrap();
        let px = |x: usize, y: usize| b[(y * w + x) * 4];
        assert!([(22, 22), (45, 45), (67, 67)].iter().all(|&(x, y)| px(x, y).abs_diff(128) < 4), "{} {}", px(22, 22), px(67, 67));
        assert_eq!([px(18, 45), px(72, 45), px(45, 18), px(45, 72)], [255; 4]);
        let mut s = 7u32;
        let acak: Vec<u8> = (0..1000 * 1000 * 4).map(|i| if i % 4 == 3 { 255 } else { s = s.wrapping_mul(1664525).wrapping_add(1013904223); (s >> 24) as u8 }).collect();
        let b = pdf(&[Op::Raster { m: [k, 0.0, 0.0, k, 0.0, 0.0], nx: 1000, ny: 1000, rgba: Arc::new(acak), alfa: 1.0 }], [100.0, 100.0, 210.0, 210.0]);
        let s: String = b.iter().map(|&c| if c < 128 { c as char } else { '?' }).collect();
        assert!(s.contains("/Filter /DCTDecode") && b.len() < 2_000_000, "{}", b.len());
    }
    /// PDF: offset xref menunjuk awal tiap objek, ukuran halaman A4 lanskap
    #[test]
    fn pdf_sah() {
        let b = pdf(&lembar(), [1754.0, 1240.0, 297.0, 210.0]);
        // byte non-ASCII jadi '?' supaya offset tetap
        let s: String = b.iter().map(|&c| if c < 128 { c as char } else { '?' }).collect();
        assert!(s.contains("/MediaBox [0 0 841.89 595.28]") && s.contains("/SMask 6 0 R"));
        let x: usize = s[s.rfind("startxref\n").unwrap() + 10..].lines().next().unwrap().parse().unwrap();
        let mut l = s[x..].lines().skip(3);
        for i in 1..=6 {
            let o: usize = l.next().unwrap()[..10].parse().unwrap();
            assert!(s[o..].starts_with(&format!("{i} 0 obj")), "objek {i}");
        }
    }
}
