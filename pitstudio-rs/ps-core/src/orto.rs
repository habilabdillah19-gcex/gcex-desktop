//! Ortofoto (a96 Pit Studio HTML): georeferensi gambar (world file / GeoTIFF) dan tempelannya pada segitiga topografi, tetap dengan
//! bayangan relief (hillshade dari Warna topografi). Pembacaan berkas gambar ada di aplikasi.
use crate::topowarna::TopoWarna;
use crate::{Mesh, TOPO};
use glam::Vec3;
use std::collections::HashMap;

/// sisi terpanjang gambar yang dipakai (piksel)
pub const MAKS: usize = 4096;
/// [A, D, B, E, C, F] urutan world file: x = A·kol + B·brs + C, y = D·kol + E·brs + F; C, F = pusat piksel kiri-atas
pub type Affine = [f64; 6];

/// `orWorld`
pub fn world(t: &str) -> Result<Affine, String> {
    let v: Vec<f64> = t.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|s| !s.is_empty()).take(6).map_while(|s| s.parse().ok().filter(|v: &f64| v.is_finite())).collect();
    v.try_into().map_err(|_| "world file tidak sah (butuh 6 angka)".into())
}
/// ukuran terpakai untuk gambar `w0` × `h0`
pub fn ukuran(w0: usize, h0: usize) -> (usize, usize) {
    let k = (MAKS as f64 / w0.max(h0) as f64).min(1.0);
    let f = |v: usize| (crate::desain::klip::js_round(v as f64 * k) as usize).max(1);
    (f(w0), f(h0))
}
/// affine setelah gambar `w0` × `h0` diubah menjadi `w` × `h` (sudut luar tetap)
pub fn skala(a: Affine, (w0, h0): (usize, usize), (w, h): (usize, usize)) -> Affine {
    let (p, q) = (w0 as f64 / w as f64, h0 as f64 / h as f64);
    [a[0] * p, a[1] * p, a[2] * q, a[3] * q, a[4] - a[0] / 2.0 - a[2] / 2.0 + a[0] * p / 2.0 + a[2] * q / 2.0, a[5] - a[1] / 2.0 - a[3] / 2.0 + a[1] * p / 2.0 + a[3] * q / 2.0]
}
/// affine dari tag GeoTIFF: ModelPixelScale + ModelTiepoint, atau ModelTransformation (tag bereferensi sudut piksel)
pub fn geotiff(scale: Option<&[f64]>, tie: Option<&[f64]>, trans: Option<&[f64]>) -> Option<Affine> {
    let pusat = |a: f64, d: f64, b: f64, e: f64, c: f64, f: f64| [a, d, b, e, c + (a + b) / 2.0, f + (d + e) / 2.0];
    if let (Some(s), Some(t)) = (scale, tie)
        && s.len() >= 2
        && t.len() >= 5
        && s[0] != 0.0
        && s[1] != 0.0
    {
        return Some(pusat(s[0], 0.0, 0.0, -s[1], t[3] - t[0] * s[0], t[4] + t[1] * s[1]));
    }
    trans.filter(|m| m.len() >= 8 && m[0] * m[5] - m[1] * m[4] != 0.0).map(|m| pusat(m[0], m[4], m[1], m[5], m[3], m[7]))
}
/// (kode EPSG proyeksi, koordinat geografis derajat) dari GeoKeyDirectory
pub fn geokey(k: &[u16]) -> (Option<u16>, bool) {
    let cari = |id: u16| k.get(4..).unwrap_or_default().chunks_exact(4).find(|q| q[0] == id && q[1] == 0).map(|q| q[3]);
    let p = cari(3072);
    (p, p.is_none() && cari(2048).is_some())
}

/// `orUV`: koordinat gambar 0..1 (v dari bawah) untuk titik (x, y)
pub fn uv(a: &Affine, w: usize, h: usize, x: f64, y: f64) -> [f64; 2] {
    let (dx, dy, det) = (x - a[4], y - a[5], a[0] * a[3] - a[2] * a[1]);
    [((a[3] * dx - a[2] * dy) / det + 0.5) / w as f64, 1.0 - ((-a[1] * dx + a[0] * dy) / det + 0.5) / h as f64]
}
/// pengali cerah foto (`orMesh`): bayangan minimum 35 % supaya lereng selalu terbaca
pub fn cerah(w: &TopoWarna, n: Vec3) -> f32 {
    let (az, al, k) = (w.az.to_radians(), w.alt.to_radians(), w.k.clamp(0.35, 1.0) as f32);
    let s = Vec3::new((al.cos() * az.sin()) as f32, (al.cos() * az.cos()) as f32, al.sin() as f32);
    let n = n.normalize_or_zero();
    let d = (if n.z < 0.0 { -n } else { n }).dot(s).max(0.0);
    ((1.0 - k + k * (0.3 + 0.75 * d)) * 1.12).min(1.0)
}

/// Segitiga topografi yang tertimpa foto: pos(3) uv(2) cerah(1) per titik, v dari atas; `n` = banyaknya segitiga.
/// Segitiga di tepi foto ikut (sisanya dibuang per piksel), jadi foto tidak bergerigi seperti di HTML.
pub fn tempel(m: &Mesh, o: &[f64; 3], a: &Affine, w: usize, h: usize, warna: Option<&TopoWarna>) -> Vec<f32> {
    let tri: Vec<usize> = (0..m.tri_blok.len()).filter(|&i| m.tri_blok[i] == TOPO).collect();
    let kunci = |p: &[f32; 3]| p.map(|v| (v + 0.0).to_bits());
    let mut nt: HashMap<[u32; 3], Vec3> = HashMap::new();
    if warna.is_some() {
        for &i in &tri {
            let [p, q, r] = [0, 1, 2].map(|k| Vec3::from(m.pos[i * 3 + k]));
            let n = (q - p).cross(r - p);
            (0..3).for_each(|k| *nt.entry(kunci(&m.pos[i * 3 + k])).or_default() += n);
        }
    }
    let mut v = Vec::new();
    for i in tri {
        let q = [0, 1, 2].map(|k| {
            let p = m.pos[i * 3 + k];
            uv(a, w, h, p[0] as f64 + o[0], p[1] as f64 + o[1])
        });
        if (0..2).any(|j| q.iter().all(|u| u[j] < 0.0) || q.iter().all(|u| u[j] > 1.0)) {
            continue;
        }
        for k in 0..3 {
            let p = m.pos[i * 3 + k];
            v.extend_from_slice(&p);
            v.extend([q[k][0] as f32, (1.0 - q[k][1]) as f32, warna.map_or(1.0, |w| cerah(w, nt[&kunci(&p)]))]);
        }
    }
    v
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// kebalikan [`ke_base64`]; karakter di luar abjad (spasi, `=`) dilewati
pub fn dari_base64(s: &str) -> Vec<u8> {
    let (mut o, mut a, mut n) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        a = a << 6 | u32::from(v);
        n += 6;
        if n >= 8 {
            n -= 8;
            o.push((a >> n) as u8);
        }
    }
    o
}

/// base64 (gambar di dalam project)
pub fn ke_base64(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}
/// isi `data:…;base64,…`
pub fn dari_data_url(s: &str) -> Option<Vec<u8>> {
    let t = s.strip_prefix("data:")?.split_once(";base64,")?.1;
    let mut o = Vec::with_capacity(t.len() / 4 * 3);
    let (mut a, mut n) = (0u32, 0);
    for c in t.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        a = a << 6 | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            o.push((a >> n) as u8);
        }
    }
    Some(o)
}
