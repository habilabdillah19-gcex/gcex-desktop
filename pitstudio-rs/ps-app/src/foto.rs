//! Pembaca gambar ortofoto: JPG / PNG / WebP / GIF / BMP dengan world file, atau (Geo)TIFF. TIFF dibaca per potongan (tile / strip) dan
//! langsung dirata-ratakan ke ≤ 4096 px, jadi foto besar tidak dimuat utuh ke memori; overview dipakai bila ada.
use ps_core::orto::{self, Affine};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tiff::ColorType;
use tiff::decoder::{Decoder, DecodingResult as R, Limits};
use tiff::tags::Tag;

pub struct Gambar {
    pub nm: String,
    pub w: usize,
    pub h: usize,
    pub rgba: Arc<Vec<u8>>,
    pub aff: Affine,
    pub full: String,
    pub catatan: String,
}

fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
const WORLD: [&str; 9] = ["jgw", "pgw", "tfw", "wld", "jpgw", "pngw", "gfw", "bpw", "wgw"];
const GAMBAR: [&str; 6] = ["jpg", "jpeg", "png", "webp", "gif", "bmp"];
/// semua ekstensi untuk dialog berkas
pub fn ekstensi() -> Vec<&'static str> {
    [&GAMBAR[..], &["tif", "tiff"], &WORLD[..]].concat()
}

/// world file untuk `f`: yang ikut dipilih dengan nama sama, satu-satunya yang dipilih untuk satu gambar, atau di folder yang sama
fn cari_world(f: &Path, semua: &[PathBuf]) -> Option<PathBuf> {
    let batang = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().to_lowercase());
    let wf: Vec<&PathBuf> = semua.iter().filter(|p| WORLD.contains(&ext(p).as_str())).collect();
    if let Some(w) = wf.iter().find(|w| batang(w) == batang(f)) {
        return Some(w.to_path_buf());
    }
    if wf.len() == 1 && semua.len() == 2 {
        return Some(wf[0].clone());
    }
    let khas: &[&str] = match ext(f).as_str() {
        "jpg" | "jpeg" => &["jgw", "jpgw"],
        "png" => &["pgw", "pngw"],
        "tif" | "tiff" => &["tfw"],
        "gif" => &["gfw"],
        "bmp" => &["bpw"],
        _ => &["wgw"],
    };
    khas.iter().chain(&["wld"]).flat_map(|e| [e.to_string(), e.to_uppercase()]).map(|e| f.with_extension(e)).find(|p| p.is_file())
}

/// baca semua gambar di `fs`: hasil per berkas (nama, gambar / galat)
pub fn baca(fs: &[PathBuf]) -> Vec<(String, Result<Gambar, String>)> {
    fs.iter()
        .filter(|p| !WORLD.contains(&ext(p).as_str()))
        .map(|p| {
            let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let hasil = (|| {
                let a = match cari_world(p, fs) {
                    Some(w) => Some(orto::world(&String::from_utf8_lossy(&std::fs::read(w).map_err(|e| e.to_string())?))?),
                    None => None,
                };
                if ["tif", "tiff"].contains(&ext(p).as_str()) { tiff(p, &nm, a) } else { biasa(p, &nm, a) }
            })();
            (nm, hasil)
        })
        .collect()
}

fn biasa(p: &Path, nm: &str, a: Option<Affine>) -> Result<Gambar, String> {
    let a = a.ok_or("pilih juga world file-nya (.jgw / .pgw / .wld), tanpa itu posisi gambar tidak diketahui")?;
    let b = std::fs::read(p).map_err(|e| e.to_string())?;
    let g = dekode(&b)?;
    let u0 = (g.width() as usize, g.height() as usize);
    let u = orto::ukuran(u0.0, u0.1);
    let g = if u == u0 { g } else { image::imageops::resize(&g, u.0 as u32, u.1 as u32, image::imageops::FilterType::Triangle) };
    Ok(Gambar { nm: nm.into(), w: u.0, h: u.1, rgba: Arc::new(g.into_raw()), aff: if u == u0 { a } else { orto::skala(a, u0, u) }, full: format!("{}×{} px", u0.0, u0.1), catatan: String::new() })
}
/// isi berkas gambar → RGBA
pub fn dekode(b: &[u8]) -> Result<image::RgbaImage, String> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().map_err(|e| e.to_string())?;
    r.no_limits();
    r.decode().map(|g| g.into_rgba8()).map_err(|e| format!("gambar tidak bisa dibaca: {e}"))
}
/// RGBA → JPEG (kualitas 85) untuk disimpan di project
pub fn jpeg(w: usize, h: usize, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|c| [c[0], c[1], c[2]]).collect();
    let mut o = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, 85).encode(&rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
    Ok(o)
}

type Dek = Decoder<std::io::BufReader<std::fs::File>>;

/// sampel potongan sebagai f32
fn sampel(r: R) -> Vec<f32> {
    match r {
        R::U8(v) => v.into_iter().map(f32::from).collect(),
        R::I8(v) => v.into_iter().map(f32::from).collect(),
        R::U16(v) => v.into_iter().map(f32::from).collect(),
        R::I16(v) => v.into_iter().map(f32::from).collect(),
        R::U32(v) => v.into_iter().map(|x| x as f32).collect(),
        R::I32(v) => v.into_iter().map(|x| x as f32).collect(),
        R::U64(v) => v.into_iter().map(|x| x as f32).collect(),
        R::I64(v) => v.into_iter().map(|x| x as f32).collect(),
        R::F16(v) => v.into_iter().map(|x| x.to_f32()).collect(),
        R::F32(v) => v,
        R::F64(v) => v.into_iter().map(|x| x as f32).collect(),
    }
}
/// susunan potongan satu gambar TIFF
struct Susun {
    w: usize,
    h: usize,
    /// ukuran potongan, banyaknya mendatar / tegak / bidang, sampel per piksel di satu potongan
    cw: usize,
    ch: usize,
    nx: usize,
    ny: usize,
    np: usize,
    spp: usize,
}
fn susun(d: &mut Dek, sampel: usize) -> Result<Susun, String> {
    let e = |e: tiff::TiffError| e.to_string();
    let (w, h) = d.dimensions().map_err(e)?;
    let (cw, ch) = d.chunk_dimensions();
    let planar = d.find_tag_unsigned::<u16>(Tag::PlanarConfiguration).map_err(e)? == Some(2) && sampel > 1;
    let (w, h, cw, ch) = (w as usize, h as usize, cw as usize, ch as usize);
    Ok(Susun { w, h, cw, ch, nx: w.div_ceil(cw), ny: h.div_ceil(ch), np: if planar { sampel } else { 1 }, spp: if planar { 1 } else { sampel } })
}
impl Susun {
    /// panggil `f(x0, y0, lebar, tinggi, [sampel per bidang])` untuk tiap potongan di baris potongan `j`
    fn baris(&self, d: &mut Dek, j: usize, mut f: impl FnMut(usize, usize, usize, usize, &[Vec<f32>])) -> Result<(), String> {
        for i in 0..self.nx {
            let mut bid = Vec::with_capacity(self.np);
            let mut u = (0, 0);
            for p in 0..self.np {
                let q = (p * self.nx * self.ny + j * self.nx + i) as u32;
                u = d.chunk_data_dimensions(q);
                bid.push(sampel(d.read_chunk(q).map_err(|e| e.to_string())?));
            }
            let (uw, uh) = (u.0 as usize, u.1 as usize);
            if bid.iter().any(|b| b.len() < uw * uh * self.spp) {
                return Err("potongan GeoTIFF tidak lengkap".into());
            }
            f(i * self.cw, j * self.ch, uw, uh, &bid);
        }
        Ok(())
    }
}

/// `orTiff`
fn tiff(p: &Path, nm: &str, a: Option<Affine>) -> Result<Gambar, String> {
    let e = |e: tiff::TiffError| format!("GeoTIFF tidak bisa dibaca: {e}");
    let mut d = Decoder::new(std::io::BufReader::new(std::fs::File::open(p).map_err(|e| e.to_string())?)).map_err(e)?.with_limits(Limits::unlimited());
    let (w0, h0) = d.dimensions().map_err(e)?;
    let u0 = (w0 as usize, h0 as usize);
    let u = orto::ukuran(u0.0, u0.1);
    let mut catatan = String::new();
    let aff = match a {
        Some(a) => orto::skala(a, u0, u),
        None => {
            let [s, t, m] = [33550, 33922, 34264].map(|k| d.get_tag_f64_vec(Tag::Unknown(k)).ok());
            let s = s.or_else(|| d.get_tag_f64_vec(Tag::ModelPixelScaleTag).ok());
            let t = t.or_else(|| d.get_tag_f64_vec(Tag::ModelTiepointTag).ok());
            let m = m.or_else(|| d.get_tag_f64_vec(Tag::ModelTransformationTag).ok());
            let a = orto::geotiff(s.as_deref(), t.as_deref(), m.as_deref()).ok_or("GeoTIFF tanpa georeferensi. Sertakan file .tfw-nya, atau ekspor ulang dengan georeferensi.")?;
            match orto::geokey(&d.get_tag_u16_vec(Tag::GeoKeyDirectoryTag).unwrap_or_default()) {
                (Some(k), _) => catatan = format!("EPSG {k}"),
                (_, true) => catatan = "koordinat geografis (derajat), bukan UTM. Ekspor ulang ke sistem proyeksi data".into(),
                _ => {}
            }
            orto::skala(a, u0, u)
        }
    };
    // overview terkecil yang masih cukup (topeng transparansi dilewati)
    let (mut pilih, mut i) = ((0, u0.0), 0);
    while d.more_images() {
        if d.next_image().is_err() {
            break;
        }
        i += 1;
        let jenis = d.find_tag_unsigned::<u32>(Tag::NewSubfileType).ok().flatten().unwrap_or(0);
        if let Ok((w, h)) = d.dimensions()
            && jenis & 4 == 0
            && (w as usize) >= u.0
            && (h as usize) >= u.1
            && (w as usize) < pilih.1
        {
            pilih = (i, w as usize);
        }
    }
    d.seek_to_image(pilih.0).map_err(e)?;
    let warna = d.colortype().map_err(e)?;
    let ns = warna.num_samples() as usize;
    let s = susun(&mut d, ns)?;
    let penuh = 2f64.powi(warna.bit_depth().min(32) as i32) as f32 - 1.0;
    let peta = matches!(warna, ColorType::Palette(_)).then(|| d.get_tag_u16_vec(Tag::ColorMap)).transpose().map_err(e)?;
    // selain RGB / abu-abu 8 dan 16 bit: rentang nilai direntang ke 0..255 (dua kali baca)
    let pecahan = d.find_tag_unsigned::<u16>(Tag::SampleFormat).ok().flatten().unwrap_or(1) != 1;
    let rentang = if peta.is_none() && (pecahan || matches!(warna, ColorType::Multiband { .. }) || warna.bit_depth() > 16) {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for j in 0..s.ny {
            s.baris(&mut d, j, |_, _, _, _, b| {
                for v in b[0].iter().step_by(s.spp * 7).filter(|v| v.is_finite() && v.abs() < 1e30) {
                    (lo, hi) = (lo.min(*v), hi.max(*v));
                }
            })?;
        }
        (lo, if hi > lo { hi - lo } else { 1.0 })
    } else {
        (0.0, penuh)
    };
    let piksel = |b: &[Vec<f32>], q: usize| -> [f32; 4] {
        let v = |k: usize| if b.len() > 1 { b.get(k).map_or(0.0, |b| b[q]) } else { b[0][q * s.spp + k] };
        let n = |k: usize| ((v(k) - rentang.0) / rentang.1 * 255.0).clamp(0.0, 255.0);
        if let Some(m) = &peta {
            let (i, k) = (v(0) as usize, m.len() / 3);
            return std::array::from_fn(|c| if c == 3 { 255.0 } else { m.get(c * k + i).map_or(0.0, |x| *x as f32 / 257.0) });
        }
        match warna {
            ColorType::RGB(_) => [n(0), n(1), n(2), 255.0],
            ColorType::RGBA(_) => [n(0), n(1), n(2), n(3)],
            ColorType::GrayA(_) => [n(0), n(0), n(0), n(1)],
            ColorType::CMYK(_) | ColorType::CMYKA(_) => {
                let k = 255.0 - n(3);
                [(255.0 - n(0)) * k / 255.0, (255.0 - n(1)) * k / 255.0, (255.0 - n(2)) * k / 255.0, 255.0]
            }
            ColorType::YCbCr(_) => {
                let (y, cb, cr) = (n(0), n(1) - 128.0, n(2) - 128.0);
                [y + 1.402 * cr, y - 0.344136 * cb - 0.714136 * cr, y + 1.772 * cb, 255.0]
            }
            _ => {
                let bukan = |k: usize| !v(k).is_finite() || v(k).abs() >= 1e30;
                let k = |i: usize| if ns >= 3 { i } else { 0 };
                [n(0), n(k(1)), n(k(2)), if bukan(0) { 0.0 } else { 255.0 }]
            }
        }
    };
    // rata-rata tiap piksel keluaran; hanya baris yang belum selesai yang disimpan
    let (w, h) = u;
    let mut out = vec![0u8; w * h * 4];
    let (mut acc, mut dasar): (Vec<[f32; 5]>, usize) = (Vec::new(), 0);
    let kolom: Vec<usize> = (0..s.w).map(|x| x * w / s.w).collect();
    let mut tuang = |acc: &mut Vec<[f32; 5]>, dasar: &mut usize, sampai: usize| {
        let n = (sampai - *dasar) * w;
        for (q, a) in acc.drain(..n.min(acc.len())).enumerate() {
            let o = (*dasar * w + q) * 4;
            if a[4] > 0.0 {
                // warna ditimbang keburaman supaya tepi tembus pandang tidak menggelap
                let t = if a[3] > 0.0 { a[3] } else { 1.0 };
                (0..3).for_each(|c| out[o + c] = (a[c] / t).round().clamp(0.0, 255.0) as u8);
                out[o + 3] = (a[3] / a[4]).round().clamp(0.0, 255.0) as u8;
            }
        }
        *dasar = sampai;
    };
    for j in 0..s.ny {
        let akhir = (((j + 1) * s.ch).min(s.h) - 1) * h / s.h;
        acc.resize((akhir + 1 - dasar) * w, [0.0; 5]);
        s.baris(&mut d, j, |x0, y0, cw, ch, b| {
            for y in 0..ch {
                let r = ((y0 + y) * h / s.h - dasar) * w;
                for x in 0..cw {
                    let c = piksel(b, y * cw + x);
                    let q = &mut acc[r + kolom[x0 + x]];
                    (0..3).for_each(|k| q[k] += c[k] * c[3]);
                    q[3] += c[3];
                    q[4] += 1.0;
                }
            }
        })?;
        let selesai = if j + 1 == s.ny { h } else { (j + 1) * s.ch * h / s.h };
        tuang(&mut acc, &mut dasar, selesai);
    }
    let full = format!("{}×{} px{}", u0.0, u0.1, if pilih.0 > 0 { format!(" (overview {}×{})", s.w, s.h) } else { String::new() });
    Ok(Gambar { nm: nm.into(), w, h, rgba: Arc::new(out), aff, full, catatan })
}

#[cfg(test)]
mod uji {
    use super::*;
    use tiff::encoder::{TiffEncoder, colortype};

    fn folder(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ps_orto_{n}_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    /// GeoTIFF RGB dengan tag georeferensi: warna dan letak benar; yang lebar dikecilkan ke 4096 dengan sudut luar tetap
    #[test]
    fn geotiff_terbaca() {
        let d = folder("tif");
        for (w, h) in [(40usize, 30usize), (5000, 20)] {
            let p = d.join(format!("a{w}.tif"));
            let px: Vec<u8> = (0..w * h).flat_map(|q| if q % w < w / 2 { [200, 100, 50] } else { [10, 20, 30] }).collect();
            let mut e = TiffEncoder::new(std::fs::File::create(&p).unwrap()).unwrap();
            let mut g = e.new_image::<colortype::RGB8>(w as u32, h as u32).unwrap();
            let t = g.encoder();
            t.write_tag(Tag::ModelPixelScaleTag, &[0.5, 0.5, 0.0][..]).unwrap();
            t.write_tag(Tag::ModelTiepointTag, &[0.0, 0.0, 0.0, 1000.0, 2000.0, 0.0][..]).unwrap();
            t.write_tag(Tag::GeoKeyDirectoryTag, &[1u16, 1, 0, 1, 3072, 0, 1, 32751][..]).unwrap();
            g.write_data(&px).unwrap();
            let (nm, r) = baca(&[p]).pop().unwrap();
            let r = r.unwrap_or_else(|e| panic!("{nm}: {e}"));
            assert_eq!((r.w, r.h, r.catatan.as_str()), if w == 40 { (40, 30, "EPSG 32751") } else { (4096, 16, "EPSG 32751") });
            assert_eq!((&r.rgba[..4], &r.rgba[r.w * 4 - 4..r.w * 4]), (&[200, 100, 50, 255][..], &[10, 20, 30, 255][..]));
            let sudut = [r.aff[4] - r.aff[0] / 2.0, r.aff[5] - r.aff[3] / 2.0, r.aff[4] + r.aff[0] * (r.w as f64 - 0.5)];
            assert!((sudut[0] - 1000.0).abs() < 1e-9 && (sudut[1] - 2000.0).abs() < 1e-9 && (sudut[2] - 1000.0 - w as f64 * 0.5).abs() < 1e-6, "{sudut:?}");
        }
        std::fs::remove_dir_all(d).unwrap();
    }
    /// PNG + world file di folder yang sama; tanpa world file ditolak; JPEG project bolak-balik
    #[test]
    fn png_world_dan_jpeg() {
        let d = folder("png");
        let p = d.join("foto.png");
        let g = image::RgbaImage::from_fn(8, 4, |x, _| image::Rgba([x as u8 * 30, 90, 0, 255]));
        g.save(&p).unwrap();
        assert!(baca(std::slice::from_ref(&p))[0].1.as_ref().is_err_and(|e| e.contains("world file")));
        std::fs::write(d.join("foto.pgw"), "2\n0\n0\n-2\n101\n199\n").unwrap();
        let r = baca(&[p]).pop().unwrap().1.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((r.w, r.h, r.aff), (8, 4, [2.0, 0.0, 0.0, -2.0, 101.0, 199.0]));
        assert_eq!(&r.rgba[28..32], &[210, 90, 0, 255]);
        let j = dekode(&jpeg(8, 4, &r.rgba).unwrap()).unwrap();
        assert!(j.dimensions() == (8, 4) && j.get_pixel(7, 0)[0].abs_diff(210) < 12);
        std::fs::remove_dir_all(d).unwrap();
    }
}
