//! Georeferensi gambar geofisika (HTML 0.15.0, `#grw`): titik kontrol → transformasi afin (2 titik = sejajar
//! sumbu, ≥ 3 = kuadrat terkecil + residu), gambar olahan (kotak potong, putih → transparan, ≤ 4.096 px),
//! world file, dan penampang vertikal di 3D (bagian `geov`).
use anyhow::{anyhow, Result};
use base64::Engine;
use image::RgbaImage;
use serde_json::{json, Map, Value as J};

/// `num` jendela georeferensi: spasi dibuang, koma desimal "12,5" dikenali, koma ribuan dibuang.
pub fn num(v: &str) -> f64 {
    let s: String = v.trim().chars().filter(|c| !c.is_whitespace()).collect();
    if s.is_empty() {
        return f64::NAN;
    }
    static KD: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r",(\d{1,3})$").unwrap());
    let s = KD.replace(&s, ".$1").replace(',', "");
    crate::pemetaan::parse_float(&s)
}

/// Titik kontrol: piksel (kolom, baris) + koordinat dunia (E / N, atau jarak / RL pada penampang).
#[derive(Clone, Debug, Default)]
pub struct Tk {
    pub c: f64,
    pub r: f64,
    pub x: String,
    pub y: String,
}

#[derive(Clone, Debug)]
pub struct Fit {
    /// world file: [A, D, B, E, C, F] — x = A·kolom + B·baris + C, y = D·kolom + E·baris + F (pusat piksel 0)
    pub aff: [f64; 6],
    pub res: Vec<f64>,
    pub rms: f64,
    pub n: usize,
}

/// `fit(P)`: `None` = kurang dari 2 titik; `Some(Err)` = pesan galat seperti HTML.
pub fn fit(p: &[(f64, f64, f64, f64)]) -> Option<Result<Fit, String>> {
    if p.len() < 2 {
        return None;
    }
    let c: Vec<f64> = p.iter().map(|q| q.0 - 0.5).collect();
    let rr: Vec<f64> = p.iter().map(|q| q.1 - 0.5).collect();
    let (a, b, cc, d, e, f);
    if p.len() == 2 {
        let (dc, dr) = (c[1] - c[0], rr[1] - rr[0]);
        if dc.abs() < 1.0 || dr.abs() < 1.0 {
            return Some(Err("2 titik harus berbeda kolom DAN baris (letakkan diagonal)".into()));
        }
        a = (p[1].2 - p[0].2) / dc;
        e = (p[1].3 - p[0].3) / dr;
        b = 0.0;
        d = 0.0;
        cc = p[0].2 - a * c[0];
        f = p[0].3 - e * rr[0];
    } else {
        let (mut mx, mut ex) = (0f64, 1f64);
        let n = p.len();
        for i in 0..n {
            for j in i + 1..n {
                ex = ex.max((c[i] - c[j]).hypot(rr[i] - rr[j]));
                for k in j + 1..n {
                    mx = mx.max(((c[j] - c[i]) * (rr[k] - rr[i]) - (c[k] - c[i]) * (rr[j] - rr[i])).abs() / 2.0);
                }
            }
        }
        if mx < 0.02 * ex * ex {
            return Some(Err("titik kontrol hampir segaris — sebar titik di tiga sudut gambar (bukan satu garis lurus)".into()));
        }
        let mut s = [[0f64; 3]; 3];
        let (mut bx, mut by) = ([0f64; 3], [0f64; 3]);
        for (i, q) in p.iter().enumerate() {
            let v = [c[i], rr[i], 1.0];
            for a in 0..3 {
                for k in 0..3 {
                    s[a][k] += v[a] * v[k];
                }
                bx[a] += v[a] * q.2;
                by[a] += v[a] * q.3;
            }
        }
        let sol = |y: [f64; 3]| -> Option<[f64; 3]> {
            let mut m: Vec<[f64; 4]> = (0..3).map(|i| [s[i][0], s[i][1], s[i][2], y[i]]).collect();
            for i in 0..3 {
                let mut pv = i;
                for k in i + 1..3 {
                    if m[k][i].abs() > m[pv][i].abs() {
                        pv = k;
                    }
                }
                m.swap(i, pv);
                if m[i][i].abs() < 1e-12 {
                    return None;
                }
                for k in 0..3 {
                    if k != i {
                        let f = m[k][i] / m[i][i];
                        for j in i..4 {
                            m[k][j] -= f * m[i][j];
                        }
                    }
                }
            }
            Some([m[0][3] / m[0][0], m[1][3] / m[1][1], m[2][3] / m[2][2]])
        };
        let (Some(sx), Some(sy)) = (sol(bx), sol(by)) else {
            return Some(Err("titik kontrol segaris — sebar titik di tiga sudut gambar".into()));
        };
        [a, b, cc] = sx;
        [d, e, f] = sy;
    }
    let res: Vec<f64> = p.iter().enumerate().map(|(i, q)| (a * c[i] + b * rr[i] + cc - q.2).hypot(d * c[i] + e * rr[i] + f - q.3)).collect();
    let rms = (res.iter().map(|v| v * v).sum::<f64>() / res.len() as f64).sqrt();
    Some(Ok(Fit { aff: [a, d, b, e, cc, f], res, rms, n: p.len() }))
}

/// Ringkasan transformasi (`#grinf`): (teks, RMS buruk?)
pub fn info(t: &Fit) -> (String, bool) {
    let [a, d, b, e, ..] = t.aff;
    let px = (a * e - b * d).abs().sqrt();
    let rot = d.atan2(a).to_degrees();
    let mut s = if t.n == 2 { "2 titik: sejajar sumbu (tanpa rotasi)".to_string() } else { format!("{} titik: affine", t.n) };
    s += &format!(" · piksel ≈ {} m", crate::komposit::to_fixed_s(px, if px < 1.0 { 3 } else { 2 }));
    if rot.abs() > 0.05 && t.n > 2 {
        s += &format!(" · rotasi {}°", crate::komposit::to_fixed_s(rot, 2));
    }
    if t.n > 2 {
        s += &format!(" · RMS {} m", crate::komposit::to_fixed_s(t.rms, 2));
    }
    (s, t.n > 2 && t.rms > px * 3.0)
}

/// World file (`grwf`): enam baris `toFixed(10)` dengan CRLF.
pub fn world_file(aff: &[f64; 6]) -> String {
    aff.iter().map(|v| crate::komposit::to_fixed_s(*v, 10)).collect::<Vec<_>>().join("\r\n") + "\r\n"
}

/// Ekstensi world file menurut ekstensi gambar.
pub fn ext_world(ext: &str) -> &'static str {
    let e = ext.to_lowercase();
    if e == "jpg" || e == "jpeg" || e.contains("jpe") {
        "jgw"
    } else if e == "png" {
        "pgw"
    } else {
        "wld"
    }
}

/// `olah()`: potong, perkecil ≤ `lim`, putih → transparan (ambang `thr`), afin disesuaikan ke gambar hasil.
pub fn olah(img: &RgbaImage, crop: Option<[f64; 4]>, putih: Option<u8>, aff: &[f64; 6], lim: u32) -> (RgbaImage, [f64; 6]) {
    let (w, h) = img.dimensions();
    let cr = crop.unwrap_or([0.0, 0.0, w as f64, h as f64]);
    let c0 = (cr[0].floor().max(0.0) as u32).min(w - 1);
    let r0 = (cr[1].floor().max(0.0) as u32).min(h - 1);
    let cw = ((cr[2].ceil() as i64 - c0 as i64).max(1) as u32).min(w - c0);
    let ch = ((cr[3].ceil() as i64 - r0 as i64).max(1) as u32).min(h - r0);
    let k = (lim as f64 / cw.max(ch) as f64).min(1.0);
    let (nw, nh) = (((cw as f64 * k).round() as u32).max(1), ((ch as f64 * k).round() as u32).max(1));
    let sub = image::imageops::crop_imm(img, c0, r0, cw, ch).to_image();
    let mut cn = if (nw, nh) != (cw, ch) { image::imageops::resize(&sub, nw, nh, image::imageops::FilterType::Triangle) } else { sub };
    if let Some(thr) = putih {
        let thr = thr as i32;
        for p in cn.pixels_mut() {
            let m = p[0].min(p[1]).min(p[2]) as i32;
            if m >= thr {
                p[3] = 0;
            } else if m > thr - 12 {
                p[3] = (255.0 * (thr - m) as f64 / 12.0).round() as u8;
            }
        }
    }
    let [a, d, b, e, cc, f] = *aff;
    let (kx, ky) = (cw as f64 / nw as f64, ch as f64 / nh as f64);
    let (oc, or) = (c0 as f64 + kx / 2.0 - 0.5, r0 as f64 + ky / 2.0 - 0.5);
    (cn, [a * kx, d * kx, b * ky, e * ky, cc + a * oc + b * or, f + d * oc + e * or])
}

/// Data URL PNG (gambar dengan transparansi) — `toDataURL('image/png')`.
pub fn src_png(im: &RgbaImage) -> Result<String> {
    let mut out = std::io::Cursor::new(Vec::new());
    im.write_to(&mut out, image::ImageFormat::Png)?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(out.into_inner())))
}

/// Data URL JPEG kualitas 0,9 tanpa alfa — `toDataURL('image/jpeg', 0.9)`.
pub fn src_jpeg(im: &RgbaImage) -> Result<String> {
    let rgb: Vec<u8> = im.pixels().flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90).encode(&rgb, im.width(), im.height(), image::ExtendedColorType::Rgb8)?;
    Ok(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(out)))
}

/// Penampang geofisika tegak di 3D (`GEOV`).
#[derive(Clone, Debug)]
pub struct GeoV {
    pub nm: String,
    pub src: String,
    pub w: u32,
    pub h: u32,
    /// kolom/baris → (jarak sepanjang garis, RL)
    pub aff: [f64; 6],
    /// E1, N1, E2, N2
    pub line: [f64; 4],
    pub op: f64,
    pub on: bool,
}

fn n(x: f64) -> J {
    if x.fract() == 0.0 && x.abs() < 9e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}

impl GeoV {
    /// `gvSave` item
    pub fn json(&self) -> J {
        let mut m = Map::new();
        m.insert("nm".into(), json!(self.nm));
        m.insert("src".into(), json!(self.src));
        m.insert("w".into(), json!(self.w));
        m.insert("h".into(), json!(self.h));
        m.insert("aff".into(), J::Array(self.aff.iter().map(|&x| n(x)).collect()));
        m.insert("line".into(), J::Array(self.line.iter().map(|&x| n(x)).collect()));
        m.insert("op".into(), n(self.op));
        m.insert("on".into(), json!(self.on));
        J::Object(m)
    }
    pub fn dari(j: &J) -> Option<GeoV> {
        let a = |k: &str| -> Option<Vec<f64>> { j.get(k)?.as_array()?.iter().map(|x| x.as_f64()).collect() };
        let aff = a("aff")?;
        let line = a("line")?;
        if aff.len() != 6 || line.len() != 4 {
            return None;
        }
        Some(GeoV {
            nm: j.get("nm").and_then(J::as_str).unwrap_or("").to_string(),
            src: j.get("src").and_then(J::as_str)?.to_string(),
            w: j.get("w").and_then(J::as_u64).unwrap_or(0) as u32,
            h: j.get("h").and_then(J::as_u64).unwrap_or(0) as u32,
            aff: aff.try_into().ok()?,
            line: line.try_into().ok()?,
            op: j.get("op").and_then(J::as_f64).unwrap_or(0.85),
            on: j.get("on").and_then(J::as_bool).unwrap_or(true),
        })
    }
    /// sudut dunia (E, N, RL) urutan kiri-atas, kanan-atas, kanan-bawah, kiri-bawah (`bangunV`)
    pub fn sudut(&self) -> [[f64; 3]; 4] {
        let [a, d, b, e, cc, f] = self.aff;
        let pt = |c: f64, r: f64| [a * c + b * r + cc, d * c + e * r + f];
        let (w, h) = (self.w as f64, self.h as f64);
        let k = [pt(-0.5, -0.5), pt(w - 0.5, -0.5), pt(w - 0.5, h - 0.5), pt(-0.5, h - 0.5)];
        let [e1, n1, e2, n2] = self.line;
        let l = (e2 - e1).hypot(n2 - n1);
        let (ux, uy) = ((e2 - e1) / l, (n2 - n1) / l);
        k.map(|q| [e1 + ux * q[0], n1 + uy * q[0], q[1]])
    }
    /// zoom (`.z`): dua titik ujung garis di RL atas / bawah
    pub fn kotak(&self) -> [[f64; 3]; 2] {
        let [_, d, _, e, _, f] = self.aff;
        [[self.line[0], self.line[1], f], [self.line[2], self.line[3], d * (self.w as f64 - 1.0) + e * (self.h as f64 - 1.0) + f]]
    }
}

pub fn daftar_dari(j: &J) -> Vec<GeoV> {
    j.as_array().map(|a| a.iter().filter_map(GeoV::dari).collect()).unwrap_or_default()
}

/// Dekode data URL gambar.
pub fn dekode_src(src: &str) -> Result<RgbaImage> {
    let b64 = src.split_once("base64,").map(|x| x.1).ok_or_else(|| anyhow!("sumber gambar bukan data URL base64"))?;
    let byte = base64::engine::general_purpose::STANDARD.decode(b64.trim())?;
    Ok(image::load_from_memory(&byte)?.to_rgba8())
}

/// Panjang & azimut garis penampang (`garisInfo`).
pub fn garis_info(l: &[f64; 4]) -> String {
    let p = (l[2] - l[0]).hypot(l[3] - l[1]);
    let az = ((l[2] - l[0]).atan2(l[3] - l[1]).to_degrees() + 360.0) % 360.0;
    format!("panjang {} m · azimut {}°", crate::komposit::to_fixed_s(p, 1), crate::komposit::to_fixed_s(az, 1))
}
