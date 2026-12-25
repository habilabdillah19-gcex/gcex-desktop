//! Ortofoto: GeoTIFF dan JPG / PNG + world file, dipotong ke area project (`readGeoTiff`, `readImgWorld`).
use crate::berkas::{ekstensi, pangkal};
use crate::js;
use crate::model::{baca_ta, ta};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Read;

pub const RASTER: [&str; 5] = ["tif", "tiff", "jpg", "jpeg", "png"];
pub const WORLD: [&str; 7] = ["tfw", "jgw", "pgw", "wld", "tifw", "jpgw", "pngw"];
/// batas piksel yang disimpan di project
pub const MAKS: usize = 2_500_000;

/// Nama dan isi berkas (raster besar dipetakan ke memori oleh pemanggil, tidak disalin).
pub type Berkas<'a> = (String, &'a [u8]);

/// `orthoImg`: `e0`, `n0` = pusat piksel kiri atas
#[derive(Debug, Clone, PartialEq)]
pub struct Orto {
    pub nama: String,
    pub w: usize,
    pub h: usize,
    pub e0: f64,
    pub n0: f64,
    pub dx: f64,
    pub dy: f64,
    pub px: Vec<u8>,
    pub info: String,
}
impl Orto {
    pub fn dari_json(v: &Value) -> Option<Orto> {
        let n = |k: &str| v[k].as_f64();
        let (w, h) = (n("w")? as usize, n("h")? as usize);
        let px: Vec<u8> = match v.get("b64").and_then(Value::as_str) {
            Some(b) => baca_ta(&json!({"__ta": "Uint8Array", "b": b})).ok()?.into_iter().map(|x| x as u8).collect(),
            None => baca_ta(&v["px"]).ok()?.into_iter().map(|x| x as u8).collect(),
        };
        (w > 0 && h > 0 && px.len() == w * h * 3).then_some(())?;
        Some(Orto { nama: v["src"].as_str().unwrap_or("ortofoto").into(), w, h, e0: n("e0")?, n0: n("n0")?, dx: n("dx")?, dy: n("dy")?, px, info: String::new() })
    }
    pub fn ke_json(&self) -> Value {
        json!({"src": self.nama, "w": self.w, "h": self.h, "e0": js::nilai(self.e0), "n0": js::nilai(self.n0),
            "dx": js::nilai(js::r_fixed(self.dx, 4)), "dy": js::nilai(js::r_fixed(self.dy, 4)), "px": ta("Uint8Array", &self.px)})
    }
}

/// Ukuran piksel dan sudut kiri atas gambar.
#[derive(Clone, Copy)]
struct Letak {
    sx: f64,
    sy: f64,
    x: f64,
    y: f64,
    putar: bool,
}

fn world(nama: &str, f: &[Berkas]) -> Option<Letak> {
    let w: Vec<&Berkas> = f.iter().filter(|b| WORLD.contains(&ekstensi(&b.0).as_str())).collect();
    let b = pangkal(nama).to_lowercase();
    let w = w.iter().find(|x| pangkal(&x.0).to_lowercase() == b).or(w.first().filter(|_| w.len() == 1))?;
    let v: Vec<f64> = String::from_utf8_lossy(w.1).lines().map(|l| js::parse_float(&l.replacen(',', ".", 1))).filter(|x| x.is_finite()).collect();
    let &[sx, a, b, sy, x, y, ..] = &v[..] else { return None };
    Some(Letak { sx, sy: -sy, x: x - sx / 2.0, y: y - sy / 2.0, putar: a != 0.0 || b != 0.0 })
}

struct Potong {
    c0: usize,
    c1: usize,
    r0: usize,
    r1: usize,
    lompat: usize,
    w: usize,
    h: usize,
}
fn potong(g: &Letak, w: usize, h: usize, bb: [f64; 4], res: f64, maks: usize) -> Option<Potong> {
    let c0 = ((bb[0] - g.x) / g.sx).floor().max(0.0);
    let c1 = ((bb[1] - g.x) / g.sx).floor().min(w as f64 - 1.0);
    let r0 = ((g.y - bb[3]) / g.sy).floor().max(0.0);
    let r1 = ((g.y - bb[2]) / g.sy).floor().min(h as f64 - 1.0);
    if !(c1 >= c0 && r1 >= r0) {
        return None;
    }
    let (c0, c1, r0, r1) = (c0 as usize, c1 as usize, r0 as usize, r1 as usize);
    let mut lompat = ((res / g.sx + 0.5).floor() as usize).max(1);
    loop {
        let (w, h) = ((c1 - c0) / lompat + 1, (r1 - r0) / lompat + 1);
        if w * h <= maks {
            return Some(Potong { c0, c1, r0, r1, lompat, w, h });
        }
        lompat += 1;
    }
}
/// Isi file yang dipetakan ke memori: hanya bagian yang dipakai yang dibaca dari disk.
pub struct Peta(Option<memmap2::Mmap>);
impl Peta {
    pub fn buka(p: &std::path::Path) -> std::io::Result<Peta> {
        let f = std::fs::File::open(p)?;
        if f.metadata()?.len() == 0 {
            return Ok(Peta(None));
        }
        // SAFETY: hanya dibaca; file yang dipotong program lain selagi dibaca = galat sistem, sama seperti pembaca peta lain
        Ok(Peta(Some(unsafe { memmap2::Mmap::map(&f)? })))
    }
}
impl std::ops::Deref for Peta {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.0.as_deref().unwrap_or(&[])
    }
}
const MAKS_GAMBAR: u64 = 3 << 30;
const LUAR: &str = "tidak overlap dengan area proyek (cek sistem koordinat)";

/// Dari berkas yang dipilih, ambil raster pertama; `bb` = batas area (E0 E1 N0 N1), `res` = m/piksel.
pub fn baca(f: &[Berkas], bb: [f64; 4], res: f64, maks: usize) -> Result<Orto, String> {
    let r = f.iter().find(|b| RASTER.contains(&ekstensi(&b.0).as_str())).ok_or("pilih file GeoTIFF / JPG / PNG (boleh bersama world file-nya)")?;
    let o = if ekstensi(&r.0).starts_with("tif") { geotiff(r.1, &r.0, world(&r.0, f), bb, res, maks)? } else { gambar(r.1, &r.0, world(&r.0, f), bb, res, maks)? };
    if !crate::proyek::koord_ok(o.e0, o.n0, f64::NAN) {
        return Err(format!("georeferensi orthofoto tidak masuk akal (E {}, N {})", js::angka(o.e0), js::angka(o.n0)));
    }
    Ok(o)
}

fn dekode(b: &[u8], f: image::ImageFormat) -> Result<image::RgbImage, String> {
    // batas bawaan pustaka (512 MB) terlalu kecil untuk mosaik drone; di atas ini memang harus GeoTIFF
    let mut r = image::ImageReader::with_format(std::io::Cursor::new(b), f);
    let mut l = image::Limits::default();
    l.max_alloc = Some(MAKS_GAMBAR);
    r.limits(l);
    r.decode().map(image::DynamicImage::into_rgb8).map_err(|e| match e {
        image::ImageError::Limits(_) => "gambar terlalu besar untuk JPG / PNG; simpan sebagai GeoTIFF".into(),
        e => format!("gambar tidak terbaca ({e})"),
    })
}

fn gambar(u: &[u8], nama: &str, g: Option<Letak>, bb: [f64; 4], res: f64, maks: usize) -> Result<Orto, String> {
    let g = g.ok_or("world file belum diimport (.jgw / .pgw / .wld); bila ada beberapa, beri nama sama dengan rasternya")?;
    if !(g.sx > 0.0 && g.sy > 0.0) {
        return Err("ukuran piksel tidak valid".into());
    }
    let im = dekode(u, image::guess_format(u).map_err(|_| "gambar tidak terbaca")?)?;
    let (w, h) = (im.width() as usize, im.height() as usize);
    let p = potong(&g, w, h, bb, res, maks).ok_or(LUAR)?;
    let (sw, sh) = (p.c1 - p.c0 + 1, p.r1 - p.r0 + 1);
    let bagian = image::imageops::crop_imm(&im, p.c0 as u32, p.r0 as u32, sw as u32, sh as u32).to_image();
    let px = if (sw, sh) == (p.w, p.h) { bagian } else { image::imageops::resize(&bagian, p.w as u32, p.h as u32, image::imageops::FilterType::Triangle) }.into_raw();
    let (dx, dy) = (g.sx * sw as f64 / p.w as f64, g.sy * sh as f64 / p.h as f64);
    let info = format!("{w}x{h} px{}", if g.putar { " (rotasi world file diabaikan)" } else { "" });
    Ok(Orto { nama: nama.into(), w: p.w, h: p.h, e0: g.x + p.c0 as f64 * g.sx + dx / 2.0, n0: g.y - p.r0 as f64 * g.sy - dy / 2.0, dx, dy, px, info })
}

// ---------- TIFF ----------
struct Tiff<'a> {
    u: &'a [u8],
    le: bool,
}
type Ifd = HashMap<u16, (u16, usize, usize)>; // jenis, jumlah, letak
impl Tiff<'_> {
    fn n(&self, o: usize, b: usize) -> Option<u64> {
        let s = self.u.get(o..o.checked_add(b)?)?;
        let f = |a: u64, x: &u8| a << 8 | *x as u64;
        Some(if self.le { s.iter().rev().fold(0, f) } else { s.iter().fold(0, f) })
    }
    fn nilai(&self, d: &Ifd, kode: u16) -> Option<Vec<f64>> {
        let &(ty, n, o) = d.get(&kode)?;
        let b = besar(ty);
        if n.checked_mul(b)? > 1 << 26 {
            return None;
        }
        (0..n)
            .map(|k| {
                let p = o + k * b;
                let v = self.n(p, b)?;
                Some(match ty {
                    8 => v as u16 as i16 as f64,
                    9 => v as u32 as i32 as f64,
                    5 => self.n(p, 4)? as f64 / self.n(p + 4, 4).filter(|x| *x > 0).unwrap_or(1) as f64,
                    11 => f32::from_bits(v as u32) as f64,
                    12 => f64::from_bits(v),
                    _ => v as f64,
                })
            })
            .collect()
    }
    fn satu(&self, d: &Ifd, kode: u16, bawaan: usize) -> usize {
        self.nilai(d, kode).and_then(|v| v.first().copied()).map_or(bawaan, |v| v as usize)
    }
    fn ifd(&self) -> Result<Vec<Ifd>, String> {
        let versi = self.n(2, 2);
        let besar_ = versi == Some(43);
        if !besar_ && versi != Some(42) {
            return Err("versi TIFF tidak dikenal".into());
        }
        let (bn, be, bo) = if besar_ { (8, 20, 8) } else { (2, 12, 4) };
        let mut o = self.n(if besar_ { 8 } else { 4 }, bo).unwrap_or(0) as usize;
        let mut l: Vec<Ifd> = vec![];
        let mut lewat = std::collections::HashSet::new();
        while o > 0 && l.len() < 64 && lewat.insert(o) {
            let Some(n) = self.n(o, bn).filter(|n| (1..=4000).contains(n)) else { break };
            let mut d = Ifd::new();
            for i in 0..n as usize {
                let e = o + bn + i * be;
                let (Some(k), Some(t), Some(c)) = (self.n(e, 2), self.n(e + 2, 2), self.n(e + 4, bo)) else { return Err("file TIFF terpotong".into()) };
                let p = e + 4 + bo;
                let muat = (c as usize).saturating_mul(besar(t as u16)) <= bo;
                d.insert(k as u16, (t as u16, c as usize, if muat { p } else { self.n(p, bo).unwrap_or(0) as usize }));
            }
            l.push(d);
            o = self.n(o + bn + n as usize * be, bo).unwrap_or(0) as usize;
        }
        if l.is_empty() { Err("file TIFF kosong".into()) } else { Ok(l) }
    }
}
fn besar(ty: u16) -> usize {
    match ty {
        3 | 8 => 2,
        4 | 9 | 11 | 13 => 4,
        5 | 10 | 12 | 16.. => 8,
        _ => 1,
    }
}

/// LZW TIFF (MSB dulu, kode melebar satu kode lebih awal)
fn lzw(src: &[u8], perlu: usize) -> Vec<u8> {
    let mut o: Vec<u8> = Vec::with_capacity(perlu);
    // (awal, panjang) tiap kode di keluaran
    let mut kamus: Vec<(usize, usize)> = vec![];
    let (mut bit, mut w, mut lama) = (0usize, 9usize, None::<(usize, usize)>);
    while bit + w <= src.len() * 8 && o.len() < perlu {
        let k = (0..w).fold(0usize, |k, j| k << 1 | (src[(bit + j) >> 3] >> (7 - ((bit + j) & 7)) & 1) as usize);
        bit += w;
        if k == 257 {
            break;
        }
        if k == 256 {
            (w, lama) = (9, None);
            kamus.clear();
            continue;
        }
        let di = o.len();
        match (k, lama) {
            (0..256, _) => o.push(k as u8),
            (_, Some((a, p))) => {
                let (a, p) = match kamus.get(k - 258) {
                    Some(&x) => x,
                    None if k - 258 == kamus.len() => (a, p + 1),
                    None => break,
                };
                for t in a..a + p {
                    o.push(o[t]);
                }
            }
            _ => break,
        }
        if let Some((a, p)) = lama
            && kamus.len() + 258 < 4096
        {
            // kode sebelumnya + byte pertama kode ini, bersambung di keluaran
            kamus.push((a, p + 1));
        }
        lama = Some((di, o.len() - di));
        if kamus.len() + 258 + 1 >= 1 << w && w < 12 {
            w += 1;
        }
    }
    o.resize(perlu, 0);
    o
}
fn packbits(s: &[u8], perlu: usize) -> Vec<u8> {
    let mut o = Vec::with_capacity(perlu);
    let mut i = 0;
    while i < s.len() && o.len() < perlu {
        let n = s[i] as usize;
        i += 1;
        if n < 128 {
            o.extend(&s[i.min(s.len())..(i + n + 1).min(s.len())]);
            i += n + 1;
        } else if n > 128 {
            o.extend(std::iter::repeat_n(s.get(i).copied().unwrap_or(0), 257 - n));
            i += 1;
        }
    }
    o.resize(perlu, 0);
    o
}

struct Kepingan<'a> {
    /// boleh lebih pendek dari ukuran potongannya; sisanya dianggap 0
    d: Cow<'a, [u8]>,
    /// sampel per piksel dan lebar baris
    s: usize,
    w: usize,
}

fn geotiff(u: &[u8], nama: &str, wf: Option<Letak>, bb: [f64; 4], res: f64, maks: usize) -> Result<Orto, String> {
    let le = u.starts_with(b"II");
    if !le && !u.starts_with(b"MM") {
        return Err("bukan file TIFF".into());
    }
    let t = Tiff { u, le };
    let ifd = t.ifd()?;
    let i0 = &ifd[0];
    let (w0, h0) = (t.satu(i0, 256, 0), t.satu(i0, 257, 0));
    if w0 == 0 || h0 == 0 {
        return Err("ukuran gambar tidak terbaca".into());
    }
    let v = |k| t.nilai(i0, k).unwrap_or_default();
    let (ps, tp, mt) = (v(33550), v(33922), v(34264));
    let g = if ps.len() >= 2 && tp.len() >= 5 && ps[0] > 0.0 {
        Some(Letak { sx: ps[0], sy: ps[1], x: tp[3] - tp[0] * ps[0], y: tp[4] + tp[1] * ps[1], putar: false })
    } else if mt.len() >= 8 {
        Some(Letak { sx: mt[0], sy: -mt[5], x: mt[3], y: mt[7], putar: false })
    } else {
        wf
    };
    let g = g.ok_or("tidak ada georeferensi: GeoTIFF tanpa tag geo, import juga world file-nya (.tfw)")?;
    if !(g.sx > 0.0 && g.sy > 0.0) {
        return Err("ukuran piksel tidak valid".into());
    }
    // overview yang masih sehalus `res`
    let mut calon: Vec<(usize, usize, usize, f64)> = vec![];
    for (i, d) in ifd.iter().enumerate() {
        let (sub, w, h) = (t.satu(d, 254, 0), t.satu(d, 256, 0), t.satu(d, 257, 0));
        if w > 0 && h > 0 && sub & 4 == 0 && (i == 0 || sub & 1 == 1) {
            calon.push((i, w, h, g.sx * w0 as f64 / w as f64));
        }
    }
    calon.sort_by(|a, b| a.3.total_cmp(&b.3));
    let &(i, w, h, _) = calon.iter().rfind(|c| c.3 <= res * 1.0001).or(calon.first()).ok_or("ukuran gambar tidak terbaca")?;
    let d = &ifd[i];
    let g = Letak { sx: g.sx * w0 as f64 / w as f64, sy: g.sy * h0 as f64 / h as f64, ..g };
    let s = |k, b| t.satu(d, k, b);
    let (bps, komp, foto, spp, susun, pred, jenis) = (s(258, 8), s(259, 1), s(262, 2), s(277, 1).max(1), s(284, 1), s(317, 1), s(339, 1));
    let info = format!("{w}x{h} px{}, kompresi {komp}", if i > 0 { " (overview)" } else { "" });
    let tolak = |t: String| Err(format!("{t} [{info}]"));
    if bps != 8 && bps != 16 {
        return tolak("hanya 8/16-bit yang didukung".into());
    }
    if jenis == 3 {
        return tolak("data float belum didukung".into());
    }
    if susun != 1 && spp > 1 {
        return tolak("PlanarConfiguration=2 belum didukung".into());
    }
    if ![1, 5, 8, 32946, 32773, 7, 50001].contains(&komp) {
        return tolak(format!("kompresi {komp} belum didukung"));
    }
    if foto == 5 {
        return Err("warna CMYK belum didukung".into());
    }
    let peta = if foto == 3 { t.nilai(d, 320).filter(|p| p.len() >= 768) } else { None };
    let bagi = if peta.iter().flatten().take(768).any(|v| *v > 255.0) { 256.0 } else { 1.0 };
    let ubin = d.contains_key(&322);
    let (cw, ch, letak, panjang) = if ubin {
        (s(322, 256), s(323, 256), t.nilai(d, 324), t.nilai(d, 325))
    } else {
        (w, Some(s(278, h)).filter(|r| (1..=h).contains(r)).unwrap_or(h), t.nilai(d, 273), t.nilai(d, 279))
    };
    let letak = letak.ok_or("letak data gambar tidak terbaca")?;
    let panjang = panjang.unwrap_or_default();
    if cw == 0 || ch == 0 || cw.saturating_mul(ch).saturating_mul(spp * bps / 8) > if komp == 1 { u.len().max(1 << 30) } else { 1 << 30 } {
        return tolak("ukuran potongan gambar tidak valid".into());
    }
    let p = potong(&g, w, h, bb, res, maks).ok_or(format!("{LUAR} [{info}]"))?;
    let tabel_jpeg = d.get(&347).and_then(|x| u.get(x.2..x.2 + x.1)).filter(|j| j.len() > 4);
    let melintang = w.div_ceil(cw);
    let kepingan = |k: usize, tinggi: usize| -> Result<Kepingan<'_>, String> {
        let perlu = cw * tinggi * spp * bps / 8;
        let kosong = Kepingan { d: Cow::Borrowed(&[]), s: spp, w: cw };
        let (Some(&o), n) = (letak.get(k), panjang.get(k).copied()) else { return Ok(kosong) };
        let (o, n) = (o as usize, n.map_or(perlu, |n| n as usize));
        if o == 0 || n == 0 {
            return Ok(kosong);
        }
        let src = u.get(o..).map(|x| &x[..n.min(x.len())]).ok_or("file TIFF terpotong")?;
        if komp == 7 || komp == 50001 {
            let im = if komp == 7 {
                let b = tabel_jpeg.map(|j| [&j[..j.len() - 2], src.get(2..).unwrap_or(&[])].concat());
                dekode(b.as_deref().unwrap_or(src), image::ImageFormat::Jpeg)?
            } else {
                dekode(src, image::ImageFormat::WebP)?
            };
            return Ok(Kepingan { s: 3, w: im.width() as usize, d: im.into_raw().into() });
        }
        if komp == 1 && bps == 8 && pred != 2 {
            return Ok(Kepingan { d: src.into(), s: spp, w: cw });
        }
        let mut raw = match komp {
            1 => src.to_vec(),
            5 => lzw(src, perlu),
            32773 => packbits(src, perlu),
            _ => {
                let mut z = vec![];
                flate2::read::ZlibDecoder::new(src).take(perlu as u64).read_to_end(&mut z).map_err(|e| format!("data Deflate rusak ({e})"))?;
                z
            }
        };
        raw.resize(perlu, 0);
        let baris = cw * spp;
        if bps == 16 {
            let mut a: Vec<u16> = raw.as_chunks().0.iter().map(|c| if le { u16::from_le_bytes(*c) } else { u16::from_be_bytes(*c) }).collect();
            if pred == 2 {
                a.chunks_mut(baris).for_each(|b| (spp..b.len()).for_each(|k| b[k] = b[k].wrapping_add(b[k - spp])));
            }
            raw = a.into_iter().map(|v| (v >> 8) as u8).collect();
        } else if pred == 2 {
            raw.chunks_mut(baris).for_each(|b| (spp..b.len()).for_each(|k| b[k] = b[k].wrapping_add(b[k - spp])));
        }
        Ok(Kepingan { d: raw.into(), s: spp, w: cw })
    };
    let mut px = Vec::with_capacity(p.w * p.h * 3);
    let mut simpan: HashMap<usize, Kepingan> = HashMap::new();
    let mut baris_kini = usize::MAX;
    let sudah_warna = komp == 7 || komp == 50001;
    for rr in 0..p.h {
        let r = p.r0 + rr * p.lompat;
        let cr = r / ch;
        if cr != baris_kini {
            simpan.clear();
            baris_kini = cr;
        }
        for cc in 0..p.w {
            let c = p.c0 + cc * p.lompat;
            let kol = c / cw;
            if let std::collections::hash_map::Entry::Vacant(e) = simpan.entry(kol) {
                e.insert(kepingan(cr * melintang + kol, if ubin { ch } else { ch.min(h - cr * ch) })?);
            }
            let k = &simpan[&kol];
            let q = ((r % ch) * k.w + c % cw) * k.s;
            let x = |i: usize| k.d.get(q + i).copied().unwrap_or(0);
            px.extend(if sudah_warna || k.s == 4 || foto == 2 && k.s >= 3 {
                [x(0), x(1), x(2)]
            } else if let Some(m) = &peta {
                [0, 256, 512].map(|b| (m[b + x(0) as usize] / bagi) as u8)
            } else if foto == 0 {
                [255 - x(0); 3]
            } else {
                [x(0); 3]
            });
        }
    }
    let l = p.lompat as f64;
    Ok(Orto { nama: nama.into(), w: p.w, h: p.h, e0: g.x + (p.c0 as f64 + 0.5) * g.sx, n0: g.y - (p.r0 as f64 + 0.5) * g.sy, dx: l * g.sx, dy: l * g.sy, px, info })
}
