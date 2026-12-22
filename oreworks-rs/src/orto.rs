//! Impor ortofoto (port panel **Ortofoto** HTML): gambar JPG / PNG / WebP / GIF / BMP + world file (`orWorld`),
//! batas manual (`orxok`), dan GeoTIFF (`orTiff`: georeferensi dari tag ModelTiepoint + ModelPixelScale /
//! ModelTransformation atau world file `.tfw`; dibaca turun-resolusi sampai sisi terpanjang 4.096 px, memakai
//! overview bila ada). Sumber gambar disimpan di project sebagai data URL JPEG 0,85 (`orSrc`).
use anyhow::{anyhow, bail, Context, Result};
use base64::Engine;
use image::RgbaImage;
use serde_json::{json, Map, Value as J};
use std::fs::File;
use std::io::BufReader;
use crate::lapangan::Ortofoto;
use std::path::Path;
use tiff::decoder::{Decoder, DecodingResult, Limits};
use tiff::tags::Tag;
use tiff::ColorType;

/// Ekstensi world file dan gambar yang diterima panel Ortofoto HTML.
pub const EXT_WORLD: [&str; 8] = ["jgw", "pgw", "tfw", "wld", "jpgw", "pngw", "gfw", "bpw"];
pub const EXT_GAMBAR: [&str; 6] = ["jpg", "jpeg", "png", "webp", "gif", "bmp"];
pub const EXT_TIFF: [&str; 2] = ["tif", "tiff"];
const LIM: u32 = 4096;

/// `orWorld`: enam angka pertama world file → `[A, D, B, E, C, F]`.
pub fn world(t: &str) -> Result<[f64; 6]> {
    let v: Vec<f64> = t.split_whitespace().filter_map(|s| js_number(s)).filter(|n| n.is_finite()).collect();
    if v.len() < 6 {
        bail!("world file tidak lengkap");
    }
    Ok([v[0], v[1], v[2], v[3], v[4], v[5]])
}

/// `Number(s)` JS untuk satu token (tanpa spasi): desimal / eksponen / heksadesimal; selain itu NaN.
fn js_number(s: &str) -> Option<f64> {
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u64::from_str_radix(h, 16).ok().map(|v| v as f64);
    }
    match s {
        "Infinity" | "+Infinity" => return Some(f64::INFINITY),
        "-Infinity" => return Some(f64::NEG_INFINITY),
        _ => {}
    }
    if s.chars().any(|c| c.is_ascii_alphabetic() && c != 'e' && c != 'E') {
        return None;
    }
    s.parse::<f64>().ok()
}

/// Tombol **Terapkan batas** (`orxok`): E min, N min, E max, N max → affine (pusat piksel).
pub fn aff_batas(v: [f64; 4], w: u32, h: u32) -> Result<[f64; 6]> {
    if v.iter().any(|x| !x.is_finite()) || v[2] <= v[0] || v[3] <= v[1] {
        bail!("Isi E min < E max dan N min < N max.");
    }
    let (px, py) = ((v[2] - v[0]) / w as f64, (v[3] - v[1]) / h as f64);
    Ok([px, 0.0, 0.0, -py, v[0] + px / 2.0, v[3] - py / 2.0])
}

/// Empat sudut (E, N) (`orCorners`).
pub fn sudut(aff: &[f64; 6], w: u32, h: u32) -> [[f64; 2]; 4] {
    let [a, d, b, e, c, f] = *aff;
    let pt = |cc: f64, r: f64| [a * cc + b * r + c, d * cc + e * r + f];
    let (w, h) = (w as f64, h as f64);
    [pt(-0.5, -0.5), pt(w - 0.5, -0.5), pt(w - 0.5, h - 0.5), pt(-0.5, h - 0.5)]
}

/// Ukuran piksel (m) `Math.hypot(aff[0], aff[1])`.
pub fn piksel(aff: &[f64; 6]) -> f64 {
    aff[0].hypot(aff[1])
}

/// Jarak pusat citra ke origin project (untuk peringatan "berjarak … km dari data").
pub fn jarak_pusat(aff: &[f64; 6], w: u32, h: u32, origin: [f64; 3]) -> f64 {
    let k = sudut(aff, w, h);
    let cx = k.iter().map(|q| q[0]).sum::<f64>() / 4.0;
    let cy = k.iter().map(|q| q[1]).sum::<f64>() / 4.0;
    (cx - origin[0]).hypot(cy - origin[1])
}

/// Citra siap ditambahkan ke project.
pub struct Citra {
    pub nm: String,
    pub w: u32,
    pub h: u32,
    pub aff: [f64; 6],
    pub rgba: RgbaImage,
    /// GeoTIFF: "W0×H0 px (overview …)"
    pub full: Option<String>,
    pub note: String,
    /// GeoTIFF: ukuran asli (`gtW`, `gtH`) — kualitas "Tajam" memerlukannya
    pub gt: Option<(u32, u32)>,
    /// `alpha` HTML (tidak pernah diisi oleh impor ortofoto; dipertahankan untuk item lama)
    pub alpha: bool,
}

/// Gambar biasa (tanpa georeferensi bila `aff` None → batas manual).
pub fn baca_gambar(path: &Path) -> Result<RgbaImage> {
    let b = std::fs::read(path).with_context(|| format!("membaca {}", path.display()))?;
    Ok(image::load_from_memory(&b).map_err(|_| anyhow!("gambar tidak bisa dibaca (pakai JPG / PNG / WebP)"))?.to_rgba8())
}

/// `orSrc`: turunkan ke ≤ 4.096 px lalu JPEG kualitas 0,85 → data URL (alfa dikomposit ke hitam seperti kanvas).
pub fn src_jpeg(im: &RgbaImage) -> Result<String> {
    let k = (LIM as f64 / im.width().max(im.height()) as f64).min(1.0);
    let (w, h) = ((im.width() as f64 * k).round() as u32, (im.height() as f64 * k).round() as u32);
    let im2;
    let r = if (w, h) != im.dimensions() {
        im2 = image::imageops::resize(im, w.max(1), h.max(1), image::imageops::FilterType::Triangle);
        &im2
    } else {
        im
    };
    let rgb: Vec<u8> = r.pixels().flat_map(|p| {
        let a = p[3] as u32;
        [0, 1, 2].map(|i| ((p[i] as u32 * a + 127) / 255) as u8)
    }).collect();
    let mut out = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85);
    enc.encode(&rgb, r.width(), r.height(), image::ExtendedColorType::Rgb8)?;
    Ok(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(out)))
}

impl Citra {
    /// Ortofoto baru (`orAdd`): tampil, opasitas 1, relief; GeoTIFF berkualitas "seimbang".
    pub fn ke_ortofoto(self, src: String, tg: String, rl: f64) -> Ortofoto {
        Ortofoto {
            nm: self.nm,
            on: true,
            target: tg,
            rl,
            aff: self.aff,
            w: self.w,
            h: self.h,
            op: 1.0,
            shade: true,
            src,
            asal: usize::MAX,
            mode: self.gt.map(|_| "seimbang".to_string()),
            gt: self.gt,
            alpha: self.alpha,
            dihapus: false,
        }
    }
}

/// Angka JSON seperti `JSON.stringify` (bilangan bulat tanpa ".0").
fn num(x: f64) -> J {
    if x.fract() == 0.0 && x.abs() < 9e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

/// Item `orto` project (`orSave`): urutan kunci sama dengan HTML; `rl` hanya bila terisi.
pub fn json_orto(o: &Ortofoto) -> J {
    let mut m = Map::new();
    m.insert("nm".into(), json!(o.nm));
    m.insert("src".into(), json!(o.src));
    m.insert("w".into(), json!(o.w));
    m.insert("h".into(), json!(o.h));
    m.insert("aff".into(), J::Array(o.aff.iter().map(|&x| num(x)).collect()));
    m.insert("tg".into(), json!(o.target));
    if o.rl.is_finite() {
        m.insert("rl".into(), num(o.rl));
    }
    m.insert("op".into(), num(tetap(o.op)));
    m.insert("on".into(), json!(o.on));
    m.insert("shade".into(), json!(o.shade));
    if o.alpha {
        m.insert("alpha".into(), json!(true));
    }
    if let Some(md) = &o.mode {
        m.insert("mode".into(), json!(md));
    }
    if let Some((w, h)) = o.gt {
        m.insert("gtW".into(), json!(w));
        m.insert("gtH".into(), json!(h));
    }
    J::Object(m)
}

/// Opasitas f32 → f64 tanpa ekor biner (0.7f32 → 0.7).
pub fn tetap(op: f32) -> f64 {
    format!("{op}").parse().unwrap_or(op as f64)
}

// ------------------------------------------------------------------ GeoTIFF
struct Ifd {
    w: u32,
    h: u32,
}

fn buka(path: &Path) -> Result<Decoder<BufReader<File>>> {
    let f = File::open(path).with_context(|| format!("membuka {}", path.display()))?;
    Ok(Decoder::new(BufReader::new(f))?.with_limits(Limits::unlimited()))
}

fn f64s(d: &mut Decoder<BufReader<File>>, t: u16) -> Option<Vec<f64>> {
    d.find_tag(Tag::Unknown(t)).ok().flatten().and_then(|v| v.into_f64_vec().ok())
}

/// GeoKeyDirectory: nilai kunci SHORT yang tersimpan langsung (lokasi 0).
fn geokey(d: &mut Decoder<BufReader<File>>, kunci: u16) -> Option<u16> {
    let v = d.find_tag(Tag::Unknown(34735)).ok().flatten()?.into_u16_vec().ok()?;
    let n = *v.get(3)? as usize;
    (0..n).map(|i| &v[4 + i * 4..4 + i * 4 + 4]).find(|k| k[0] == kunci && k[1] == 0).map(|k| k[3])
}

/// `orTiff(f, aff)`: `aff` dari world file pasangannya (bila ada).
pub fn baca_geotiff(path: &Path, aff_wf: Option<[f64; 6]>) -> Result<Citra> {
    let nm = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut d = buka(path)?;
    let mut ifd = Vec::new();
    loop {
        let (w, h) = d.dimensions()?;
        ifd.push(Ifd { w, h });
        if !d.more_images() {
            break;
        }
        if d.next_image().is_err() {
            break;
        }
    }
    let (w0, h0) = (ifd[0].w, ifd[0].h);
    let k = (LIM as f64 / w0.max(h0) as f64).min(1.0);
    let w = ((w0 as f64 * k).round() as u32).max(1);
    let h = ((h0 as f64 * k).round() as u32).max(1);
    let mut si = 0;
    for (i, x) in ifd.iter().enumerate().skip(1) {
        if x.w >= w && x.w < ifd[si].w {
            si = i;
        }
    }
    d.seek_to_image(0)?;
    let (fw, fh) = (w0 as f64 / w as f64, h0 as f64 / h as f64);
    let mut note = String::new();
    let aff = match aff_wf {
        None => {
            let tie = f64s(&mut d, 33922);
            let skala = f64s(&mut d, 33550);
            let tr = f64s(&mut d, 34264);
            let o = match (&tie, &tr) {
                (Some(t), _) if t.len() == 6 => Some([t[3], t[4]]),
                (_, Some(t)) if t.len() >= 12 => Some([t[3], t[7]]),
                _ => None,
            };
            let r = match (&skala, &tr) {
                (Some(s), _) if s.len() >= 2 => Some([s[0], -s[1]]),
                (_, Some(t)) if t.len() >= 6 => Some(if t[1] == 0.0 && t[4] == 0.0 { [t[0], -t[5]] } else { [t[0].hypot(t[4]), -(t[1].hypot(t[5]))] }),
                _ => None,
            };
            let (Some(o), Some(r)) = (o, r) else {
                bail!("GeoTIFF tanpa georeferensi. Sertakan file .tfw-nya, atau ekspor ulang dengan georeferensi.");
            };
            let (px, py) = (r[0] * fw, r[1] * fh);
            if let Some(e) = geokey(&mut d, 3072) {
                note = format!("EPSG {e}");
            } else if geokey(&mut d, 2048).is_some() {
                note = "koordinat geografis (derajat), bukan UTM — ekspor ulang ke sistem proyeksi data".into();
            }
            [px, 0.0, 0.0, py, o[0] + px / 2.0, o[1] + py / 2.0]
        }
        Some(a) => [
            a[0] * fw,
            a[1] * fw,
            a[2] * fh,
            a[3] * fh,
            a[4] - a[0] / 2.0 - a[2] / 2.0 + a[0] * fw / 2.0 + a[2] * fh / 2.0,
            a[5] - a[1] / 2.0 - a[3] / 2.0 + a[1] * fw / 2.0 + a[3] * fh / 2.0,
        ],
    };
    d.seek_to_image(si)?;
    let (sw, sh) = (ifd[si].w, ifd[si].h);
    let (rgba, _alfa) = if foto(&mut d) == Some(3) {
        (baca_palet(&mut d, sw, sh, w, h)?, false)
    } else if (sw as f64) * (sh as f64) > 4e7 { baca_bertahap(&mut d, sw, sh, w, h)? } else { baca_utuh(&mut d, sw, sh, w, h)? };
    let full = format!("{}×{} px{}", w0, h0, if si != 0 { format!(" (overview {}×{})", sw, sh) } else { String::new() });
    Ok(Citra { nm, w, h, aff, rgba, full: Some(full), note, gt: Some((w0, h0)), alpha: false })
}

fn foto(d: &mut Decoder<BufReader<File>>) -> Option<u16> {
    d.find_tag_unsigned::<u16>(Tag::PhotometricInterpretation).ok().flatten()
}

fn u64s(d: &mut Decoder<BufReader<File>>, t: Tag) -> Option<Vec<u64>> {
    d.find_tag(t).ok().flatten().and_then(|v| v.into_u64_vec().ok())
}

/// Raster berpalet 8-bit (crate `tiff` menolak RGBPalette): potongan dibaca & didekompresi sendiri
/// (tanpa kompresi, Deflate, LZW, PackBits; prediktor horizontal), lalu indeks diresample bilinear dan dipetakan
/// lewat ColorMap seperti `readRGB` geotiff.js.
fn baca_palet(d: &mut Decoder<BufReader<File>>, sw: u32, sh: u32, w: u32, h: u32) -> Result<RgbaImage> {
    use std::io::{Read, Seek, SeekFrom};
    let bit = d.find_tag_unsigned::<u16>(Tag::BitsPerSample).ok().flatten().unwrap_or(8);
    if bit != 8 {
        bail!("GeoTIFF berpalet {bit}-bit belum didukung (ekspor ulang sebagai RGB 8-bit)");
    }
    let kom = d.find_tag_unsigned::<u16>(Tag::Compression).ok().flatten().unwrap_or(1);
    let pred = d.find_tag_unsigned::<u16>(Tag::Predictor).ok().flatten().unwrap_or(1);
    let peta = d.find_tag(Tag::ColorMap).ok().flatten().and_then(|v| v.into_u16_vec().ok()).filter(|p| p.len() >= 3).ok_or_else(|| anyhow!("GeoTIFF berpalet tanpa ColorMap"))?;
    let tile = d.find_tag_unsigned::<u32>(Tag::TileWidth).ok().flatten();
    let (cw, chh, ofs, cnt) = match tile {
        Some(tw) => {
            let th = d.find_tag_unsigned::<u32>(Tag::TileLength).ok().flatten().unwrap_or(tw);
            (tw, th, u64s(d, Tag::TileOffsets), u64s(d, Tag::TileByteCounts))
        }
        None => {
            let rps = d.find_tag_unsigned::<u32>(Tag::RowsPerStrip).ok().flatten().unwrap_or(sh).min(sh);
            (sw, rps, u64s(d, Tag::StripOffsets), u64s(d, Tag::StripByteCounts))
        }
    };
    let (ofs, cnt) = (ofs.ok_or_else(|| anyhow!("GeoTIFF tanpa offset data"))?, cnt.ok_or_else(|| anyhow!("GeoTIFF tanpa jumlah byte data"))?);
    let nx = sw.div_ceil(cw);
    let mut idx = vec![0u8; (sw * sh) as usize];
    let r = d.inner();
    for (ci, (&o, &n)) in ofs.iter().zip(&cnt).enumerate() {
        r.seek(SeekFrom::Start(o))?;
        let mut z = vec![0u8; n as usize];
        r.read_exact(&mut z)?;
        let mut v = match kom {
            1 => z,
            8 | 32946 => {
                let mut o = Vec::new();
                flate2::read::ZlibDecoder::new(&z[..]).read_to_end(&mut o)?;
                o
            }
            5 => weezl::decode::Decoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8).decode(&z).map_err(|e| anyhow!("LZW: {e}"))?,
            32773 => {
                let (mut o, mut i) = (Vec::new(), 0);
                while i < z.len() {
                    let k = z[i] as i8;
                    i += 1;
                    if k >= 0 {
                        let e = (i + k as usize + 1).min(z.len());
                        o.extend_from_slice(&z[i..e]);
                        i = e;
                    } else if k != -128 && i < z.len() {
                        o.extend(std::iter::repeat_n(z[i], (1 - k as i32) as usize));
                        i += 1;
                    }
                }
                o
            }
            k => bail!("kompresi GeoTIFF berpalet {k} belum didukung"),
        };
        let (x0, y0) = ((ci as u32 % nx) * cw, (ci as u32 / nx) * chh);
        let lebar = cw as usize;
        if pred == 2 {
            for baris in v.chunks_mut(lebar) {
                for i in 1..baris.len() {
                    baris[i] = baris[i].wrapping_add(baris[i - 1]);
                }
            }
        }
        for yy in 0..chh {
            let y = y0 + yy;
            if y >= sh {
                break;
            }
            for xx in 0..cw {
                let x = x0 + xx;
                let s = yy as usize * lebar + xx as usize;
                if x < sw && s < v.len() {
                    idx[(y * sw + x) as usize] = v[s];
                }
            }
        }
    }
    let f: Vec<f64> = idx.into_iter().map(f64::from).collect();
    let r = bilinear_f(&f, 1, sw, sh, w, h, true);
    let k = peta.len() / 3;
    let rgba = r.iter().flat_map(|&v| {
        let i = (v as usize).min(k - 1);
        [ke_u8(peta[i] as f64 / 65536.0 * 256.0), ke_u8(peta[i + k] as f64 / 65536.0 * 256.0), ke_u8(peta[i + 2 * k] as f64 / 65536.0 * 256.0), 255]
    }).collect();
    RgbaImage::from_raw(w, h, rgba).ok_or_else(|| anyhow!("ukuran raster tidak cocok"))
}

/// Hasil dekode → kanal per piksel (u8 bila bisa; selain itu nilai mentah untuk peregangan).
enum Px {
    U8(Vec<u8>),
    Lain(Vec<f64>),
}

fn ke_px(r: DecodingResult) -> Px {
    match r {
        DecodingResult::U8(v) => Px::U8(v),
        DecodingResult::U16(v) => Px::Lain(v.into_iter().map(f64::from).collect()),
        DecodingResult::U32(v) => Px::Lain(v.into_iter().map(f64::from).collect()),
        DecodingResult::U64(v) => Px::Lain(v.into_iter().map(|x| x as f64).collect()),
        DecodingResult::I8(v) => Px::Lain(v.into_iter().map(f64::from).collect()),
        DecodingResult::I16(v) => Px::Lain(v.into_iter().map(f64::from).collect()),
        DecodingResult::I32(v) => Px::Lain(v.into_iter().map(f64::from).collect()),
        DecodingResult::I64(v) => Px::Lain(v.into_iter().map(|x| x as f64).collect()),
        DecodingResult::F32(v) => Px::Lain(v.into_iter().map(f64::from).collect()),
        DecodingResult::F64(v) => Px::Lain(v),
        DecodingResult::F16(v) => Px::Lain(v.into_iter().map(f64::from).collect()),
    }
}

/// Jumlah kanal + apakah warna asli 8-bit (RGB / abu-abu, dengan / tanpa alfa).
fn kanal(ct: ColorType) -> (usize, bool, bool) {
    match ct {
        ColorType::RGB(8) => (3, true, false),
        ColorType::RGBA(8) => (4, true, true),
        ColorType::Gray(8) => (1, true, false),
        ColorType::GrayA(8) => (2, true, true),
        ColorType::RGB(_) => (3, false, false),
        ColorType::RGBA(_) => (4, false, true),
        ColorType::Gray(_) => (1, false, false),
        ColorType::GrayA(_) => (2, false, true),
        ColorType::CMYK(_) => (4, false, false),
        ColorType::CMYKA(_) => (5, false, false),
        ColorType::YCbCr(_) => (3, false, false),
        ColorType::Palette(_) => (1, false, false),
        ColorType::Multiband { num_samples, .. } => (num_samples as usize, false, false),
        _ => (1, false, false),
    }
}

/// Raster u8 ch-kanal → RGBA.
fn ke_rgba(src: &[u8], ch: usize, n: usize, out: &mut [u8]) {
    for i in 0..n {
        let s = &src[i * ch..i * ch + ch];
        let (r, g, b, a) = match ch {
            1 => (s[0], s[0], s[0], 255),
            2 => (s[0], s[0], s[0], s[1]),
            3 => (s[0], s[1], s[2], 255),
            _ => (s[0], s[1], s[2], s[3]),
        };
        out[i * 4..i * 4 + 4].copy_from_slice(&[r, g, b, a]);
    }
}

/// `readRasters`→peregangan min–maks kanal pertama (cabang cadangan HTML untuk data non-RGB 8-bit).
fn regang(v: &[f64], ch: usize, n: usize) -> Vec<u8> {
    let (mut lo, mut hi) = (1e18f64, -1e18f64);
    let mut i = 0;
    while i < n {
        let x = v[i * ch];
        if x.is_finite() {
            lo = lo.min(x);
            hi = hi.max(x);
        }
        i += 7;
    }
    let rg = if hi - lo != 0.0 { hi - lo } else { 1.0 };
    let sc = |x: f64| ((x - lo) / rg * 255.0).round().clamp(0.0, 255.0) as u8;
    let mut out = vec![0u8; n * 4];
    for i in 0..n {
        let b0 = v[i * ch];
        let b1 = if ch > 1 { v[i * ch + 1] } else { b0 };
        let b2 = if ch > 2 { v[i * ch + 2] } else { b0 };
        out[i * 4..i * 4 + 4].copy_from_slice(&[sc(b0), sc(b1), sc(b2), 255]);
    }
    out
}

/// Bilinear geotiff.js (`resampleBilinearInterleaved`): sumber y = (H/h)·i, nilai dipotong ke bilangan bulat.
fn bilinear(a: &[u8], sw: u32, sh: u32, w: u32, h: u32) -> Vec<u8> {
    if (sw, sh) == (w, h) {
        return a.to_vec();
    }
    let (sw_, sh_) = (sw as usize, sh as usize);
    let (rx, ry) = (sw as f64 / w as f64, sh as f64 / h as f64);
    let mut g = vec![0u8; (w * h * 4) as usize];
    let lerp = |p: f64, q: f64, t: f64| p + (q - p) * t;
    for i in 0..h as usize {
        let s = ry * i as f64;
        let b = s.floor() as usize;
        let c = (s.ceil() as usize).min(sh_ - 1);
        for f in 0..w as usize {
            let cc = rx * f as f64;
            let u = cc % 1.0;
            let q = cc.floor() as usize;
            let e = (cc.ceil() as usize).min(sw_ - 1);
            for l in 0..4 {
                let v = |y: usize, x: usize| a[(y * sw_ + x) * 4 + l] as f64;
                let p = lerp(lerp(v(b, q), v(b, e), u), lerp(v(c, q), v(c, e), u), s % 1.0);
                g[(i * w as usize + f) * 4 + l] = p as u8;
            }
        }
    }
    g
}

/// Bilinear geotiff.js untuk raster bukan u8 (`potong` = larik bertipe bilangan bulat: nilai dipotong).
fn bilinear_f(a: &[f64], ch: usize, sw: u32, sh: u32, w: u32, h: u32, potong: bool) -> Vec<f64> {
    if (sw, sh) == (w, h) {
        return a.to_vec();
    }
    let (sw_, sh_) = (sw as usize, sh as usize);
    let (rx, ry) = (sw as f64 / w as f64, sh as f64 / h as f64);
    let mut g = vec![0f64; w as usize * h as usize * ch];
    let lerp = |p: f64, q: f64, t: f64| p + (q - p) * t;
    for i in 0..h as usize {
        let s = ry * i as f64;
        let b = s.floor() as usize;
        let c = (s.ceil() as usize).min(sh_ - 1);
        for f in 0..w as usize {
            let cc = rx * f as f64;
            let (u, q, e) = (cc % 1.0, cc.floor() as usize, (cc.ceil() as usize).min(sw_ - 1));
            for l in 0..ch {
                let v = |y: usize, x: usize| a[(y * sw_ + x) * ch + l];
                let p = lerp(lerp(v(b, q), v(b, e), u), lerp(v(c, q), v(c, e), u), s % 1.0);
                g[(i * w as usize + f) * ch + l] = if potong { p.trunc() } else { p };
            }
        }
    }
    g
}

/// `readRGB` geotiff.js lalu kanvas: RGB(A) 8-bit apa adanya; abu-abu `v / 2^bit · 256` (sesudah resample);
/// palet lewat ColorMap; RGB > 8-bit diskalakan sama seperti abu-abu (HTML memotongnya ke 255 — putih);
/// selain itu peregangan min–maks kanal pertama (cabang cadangan HTML).
fn baca_utuh(d: &mut Decoder<BufReader<File>>, sw: u32, sh: u32, w: u32, h: u32) -> Result<(RgbaImage, bool)> {
    let ct = d.colortype()?;
    let (ch, _, alfa) = kanal(ct);
    let n = (sw * sh) as usize;
    let m = (w * h) as usize;
    let mentah = d.read_image()?;
    let potong = !matches!(mentah, DecodingResult::F16(_) | DecodingResult::F32(_) | DecodingResult::F64(_));
    let px = ke_px(mentah);
    let rgba = match (ct, px) {
        (ColorType::RGB(8) | ColorType::RGBA(8), Px::U8(v)) => {
            let mut o = vec![0u8; n * 4];
            ke_rgba(&v, ch, n, &mut o);
            bilinear(&o, sw, sh, w, h)
        }
        (ColorType::Gray(8) | ColorType::GrayA(8), Px::U8(v)) => {
            let g: Vec<u8> = v.iter().step_by(ch).copied().collect();
            let mut o = vec![0u8; n * 4];
            ke_rgba(&g, 1, n, &mut o);
            bilinear(&o, sw, sh, w, h)
        }
        (ColorType::Gray(b) | ColorType::GrayA(b), px) => {
            let f: Vec<f64> = match px {
                Px::U8(v) => v.iter().step_by(ch).map(|&x| x as f64).collect(),
                Px::Lain(v) => v.iter().step_by(ch).copied().collect(),
            };
            let r = bilinear_f(&f, 1, sw, sh, w, h, potong);
            let mx = 2f64.powi(b as i32);
            r.iter().flat_map(|&v| {
                let t = ke_u8(v / mx * 256.0);
                [t, t, t, 255]
            }).collect()
        }
        (ColorType::RGB(b) | ColorType::RGBA(b), Px::Lain(v)) => {
            let r = bilinear_f(&v, ch, sw, sh, w, h, potong);
            let mx = 2f64.powi(b as i32);
            (0..m).flat_map(|i| {
                let q = &r[i * ch..i * ch + ch];
                let a = if ch >= 4 { ke_u8(q[3] / mx * 256.0) } else { 255 };
                [ke_u8(q[0] / mx * 256.0), ke_u8(q[1] / mx * 256.0), ke_u8(q[2] / mx * 256.0), a]
            }).collect()
        }
        (_, Px::U8(v)) => {
            let f: Vec<f64> = v.into_iter().map(f64::from).collect();
            let r = bilinear_f(&f, ch, sw, sh, w, h, true);
            regang(&r, ch, m)
        }
        (_, Px::Lain(v)) => {
            let r = bilinear_f(&v, ch, sw, sh, w, h, potong);
            regang(&r, ch, m)
        }
    };
    Ok((RgbaImage::from_raw(w, h, rgba).ok_or_else(|| anyhow!("ukuran raster tidak cocok"))?, alfa))
}

/// Penugasan ke `Uint8Array` JS: dipotong lalu modulo 256 (NaN → 0).
fn ke_u8(v: f64) -> u8 {
    if !v.is_finite() {
        return 0;
    }
    (v.trunc() as i64).rem_euclid(256) as u8
}

/// GeoTIFF besar tanpa overview: dibaca per potongan (strip / tile) dan dirata-rata ke ukuran tampil,
/// memori tetap kecil (pengganti pembacaan per pita baris HTML).
fn baca_bertahap(d: &mut Decoder<BufReader<File>>, sw: u32, sh: u32, w: u32, h: u32) -> Result<(RgbaImage, bool)> {
    let (ch, asli, alfa) = kanal(d.colortype()?);
    if !asli {
        // data non-RGB 8-bit sebesar ini jarang; baca utuh lalu regangkan
        return baca_utuh(d, sw, sh, w, h);
    }
    let (cw, chh) = d.chunk_dimensions();
    let (nx, ny) = (sw.div_ceil(cw), sh.div_ceil(chh));
    let n_chunk = match d.get_chunk_type() {
        tiff::decoder::ChunkType::Strip => d.strip_count()?,
        tiff::decoder::ChunkType::Tile => d.tile_count()?,
    };
    let mut jum = vec![0u64; (w * h * 4) as usize];
    let mut cacah = vec![0u32; (w * h) as usize];
    let (kx, ky) = (w as f64 / sw as f64, h as f64 / sh as f64);
    for ci in 0..n_chunk.min(nx * ny) {
        let (dw, dh) = d.chunk_data_dimensions(ci);
        let v = match d.read_chunk(ci)? {
            DecodingResult::U8(v) => v,
            _ => bail!("raster GeoTIFF bukan 8-bit"),
        };
        let (x0, y0) = ((ci % nx) * cw, (ci / nx) * chh);
        // tile: lebar baris buffer = lebar tile penuh; strip: lebar gambar
        let stride = (v.len() / (dh.max(1) as usize * ch)).max(dw as usize);
        for yy in 0..dh {
            let ty = (((y0 + yy) as f64 + 0.5) * ky) as u32;
            if ty >= h {
                continue;
            }
            for xx in 0..dw {
                let tx = (((x0 + xx) as f64 + 0.5) * kx) as u32;
                if tx >= w {
                    continue;
                }
                let s = (yy as usize * stride + xx as usize) * ch;
                let p = &v[s..s + ch];
                let q = match ch {
                    1 => [p[0], p[0], p[0], 255],
                    2 => [p[0], p[0], p[0], p[1]],
                    3 => [p[0], p[1], p[2], 255],
                    _ => [p[0], p[1], p[2], p[3]],
                };
                let t = (ty * w + tx) as usize;
                cacah[t] += 1;
                for l in 0..4 {
                    jum[t * 4 + l] += q[l] as u64;
                }
            }
        }
    }
    let out: Vec<u8> = (0..(w * h) as usize).flat_map(|t| {
        let n = cacah[t].max(1) as u64;
        [0, 1, 2, 3].map(|l| if cacah[t] == 0 { 0 } else { ((jum[t * 4 + l] + n / 2) / n) as u8 })
    }).collect();
    Ok((RgbaImage::from_raw(w, h, out).ok_or_else(|| anyhow!("ukuran raster tidak cocok"))?, alfa))
}

/// ukuran gambar penuh (IFD 0) sebuah TIFF
pub fn ukuran_tiff(path: &Path) -> Result<(u32, u32)> {
    Ok(buka(path)?.dimensions()?)
}

/// Potongan GeoTIFF asli untuk tile ortofoto **Tajam** (`readRGB({window, width, height})` geotiff.js):
/// `win` = [x0, y0, x1, y1] dalam piksel gambar penuh (IFD 0); dipilih overview terkecil yang masih ≥ resolusi
/// yang diminta, hanya potongan (strip / tile) yang beririsan yang didekode, lalu diresample bilinear ke `tw × th`.
pub fn baca_jendela(path: &Path, win: [f64; 4], tw: u32, th: u32) -> Result<RgbaImage> {
    let mut d = buka(path)?;
    let mut ifd = Vec::new();
    loop {
        ifd.push(d.dimensions()?);
        if !d.more_images() || d.next_image().is_err() {
            break;
        }
    }
    let (w0, h0) = ifd[0];
    let need = w0 as f64 * tw as f64 / (win[2] - win[0]).max(1e-9);
    let mut si = 0;
    for (i, x) in ifd.iter().enumerate() {
        let sebanding = ((x.0 as f64 / x.1 as f64) - (w0 as f64 / h0 as f64)).abs() < 0.02 * (w0 as f64 / h0 as f64);
        if sebanding && x.0 as f64 >= need * 0.999 && x.0 < ifd[si].0 {
            si = i;
        }
    }
    d.seek_to_image(si)?;
    let (sw, sh) = ifd[si];
    let s = sw as f64 / w0 as f64;
    let (ch, asli, _) = kanal(d.colortype()?);
    if !asli {
        bail!("tile Tajam hanya untuk GeoTIFF 8-bit RGB / abu-abu");
    }
    let (fx0, fy0, fx1, fy1) = (win[0] * s, win[1] * s, win[2] * s, win[3] * s);
    let (x0, y0) = ((fx0.floor().max(0.0)) as u32, (fy0.floor().max(0.0)) as u32);
    let (x1, y1) = ((fx1.ceil() as u32).min(sw).max(x0 + 1), (fy1.ceil() as u32).min(sh).max(y0 + 1));
    let (ww, wh) = (x1 - x0, y1 - y0);
    let mut buf = vec![0u8; (ww * wh * 4) as usize];
    let (cw, chh) = d.chunk_dimensions();
    let nx = sw.div_ceil(cw);
    let n_chunk = match d.get_chunk_type() {
        tiff::decoder::ChunkType::Strip => d.strip_count()?,
        tiff::decoder::ChunkType::Tile => d.tile_count()?,
    };
    for ci in 0..n_chunk.min(nx * sh.div_ceil(chh)) {
        let (cx, cy) = ((ci % nx) * cw, (ci / nx) * chh);
        if cx >= x1 || cy >= y1 || cx + cw <= x0 || cy + chh <= y0 {
            continue;
        }
        let (dw, dh) = d.chunk_data_dimensions(ci);
        let v = match d.read_chunk(ci)? {
            DecodingResult::U8(v) => v,
            _ => bail!("raster GeoTIFF bukan 8-bit"),
        };
        let stride = (v.len() / (dh.max(1) as usize * ch)).max(dw as usize);
        for yy in cy.max(y0)..(cy + dh).min(y1) {
            for xx in cx.max(x0)..(cx + dw).min(x1) {
                let p = &v[((yy - cy) as usize * stride + (xx - cx) as usize) * ch..][..ch];
                let q = match ch {
                    1 => [p[0], p[0], p[0], 255],
                    2 => [p[0], p[0], p[0], p[1]],
                    3 => [p[0], p[1], p[2], 255],
                    _ => [p[0], p[1], p[2], p[3]],
                };
                let t = (((yy - y0) * ww + (xx - x0)) * 4) as usize;
                buf[t..t + 4].copy_from_slice(&q);
            }
        }
    }
    // bilinear: pusat piksel keluaran → koordinat jendela
    let mut out = vec![0u8; (tw * th * 4) as usize];
    let (kx, ky) = ((fx1 - fx0) / tw as f64, (fy1 - fy0) / th as f64);
    for ty in 0..th {
        let sy = (fy0 + (ty as f64 + 0.5) * ky - 0.5 - y0 as f64).clamp(0.0, (wh - 1) as f64);
        let (ya, fy) = (sy.floor() as u32, sy.fract());
        let yb = (ya + 1).min(wh - 1);
        for tx in 0..tw {
            let sx = (fx0 + (tx as f64 + 0.5) * kx - 0.5 - x0 as f64).clamp(0.0, (ww - 1) as f64);
            let (xa, fx) = (sx.floor() as u32, sx.fract());
            let xb = (xa + 1).min(ww - 1);
            let px = |x: u32, y: u32, l: usize| buf[((y * ww + x) * 4) as usize + l] as f64;
            for l in 0..4 {
                let a = px(xa, ya, l) * (1.0 - fx) + px(xb, ya, l) * fx;
                let b = px(xa, yb, l) * (1.0 - fx) + px(xb, yb, l) * fx;
                out[((ty * tw + tx) * 4) as usize + l] = (a * (1.0 - fy) + b * fy).round() as u8;
            }
        }
    }
    RgbaImage::from_raw(tw, th, out).ok_or_else(|| anyhow!("ukuran tile tidak cocok"))
}

#[cfg(test)]
mod uji_jendela {
    use super::*;

    #[test]
    fn jendela_geotiff_tepat_dan_turun_resolusi() {
        let dir = std::env::temp_dir().join(format!("ow-jendela-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("sintetis.tif");
        let (w, h) = (3000u32, 2000u32);
        let mut px = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                px.extend([(x % 256) as u8, (y % 256) as u8, ((x / 256 + y / 256) * 10) as u8]);
            }
        }
        let mut e = tiff::encoder::TiffEncoder::new(std::fs::File::create(&f).unwrap()).unwrap();
        e.write_image::<tiff::encoder::colortype::RGB8>(w, h, &px).unwrap();
        // resolusi penuh: piksel keluaran (0,0) = sumber (1000, 500)
        let g = baca_jendela(&f, [1000.0, 500.0, 2024.0, 1524.0], 1024, 1024).unwrap();
        assert_eq!(g.get_pixel(0, 0).0, [232, 244, 40, 255]);
        assert_eq!(g.get_pixel(10, 3).0, [242, 247, 40, 255]);
        // setengah resolusi: rata-rata dua piksel bertetangga (bilinear)
        let g = baca_jendela(&f, [1000.0, 500.0, 2024.0, 1524.0], 512, 512).unwrap();
        let p = g.get_pixel(0, 0).0;
        assert!((p[0] as i32 - 233).abs() <= 1 && (p[1] as i32 - 245).abs() <= 1, "{p:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
