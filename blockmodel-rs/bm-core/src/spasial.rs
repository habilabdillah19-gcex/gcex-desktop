//! Topografi dan desain pit: penyederhanaan garis, permukaan segitiga untuk tampilan (`tinhr.js`), Z topografi (`tinz.js`),
//! potongan penampang, hillshade, dan "buka atap".
use crate::area::Area;
use crate::berkas::{P3, Ruas};
use crate::js;
use crate::jsmath::{cos, sin};
use crate::mesh::Mesh;
use crate::model::Model;
use crate::permukaan::segitiga_asli;
use crate::proyek::koord_ok;
use crate::sayatan::{Geom, Slab, sd};
use crate::tin::{Tin, delaunay, js_hypot, tinz, tinz_tri};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub type Garis = Vec<Vec<P3>>;

// ---------- impor ----------
/// `dpKeep`: Douglas-Peucker; jarak ke garis dengan parameter dari bidang datar.
pub fn sederhana(p: &[P3], tol: f64) -> Vec<bool> {
    let n = p.len();
    if n <= 2 || !(tol > 0.0) {
        return vec![true; n];
    }
    let mut k = vec![false; n];
    (k[0], k[n - 1]) = (true, true);
    let mut st = vec![(0, n - 1)];
    while let Some((a, b)) = st.pop() {
        let v: P3 = std::array::from_fn(|i| p[b][i] - p[a][i]);
        let l2 = v[0] * v[0] + v[1] * v[1];
        let (mut dm, mut im) = (-1.0, 0);
        for i in a + 1..b {
            let q: P3 = std::array::from_fn(|c| p[i][c] - p[a][c]);
            let t = if l2 > 0.0 { ((q[0] * v[0] + q[1] * v[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let d: P3 = std::array::from_fn(|c| q[c] - t * v[c]);
            let d = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if d > dm {
                (dm, im) = (d, i);
            }
        }
        if dm > tol {
            k[im] = true;
            st.extend([(a, im), (im, b)]);
        }
    }
    k
}
fn segitiga_tertutup(p: &[P3]) -> bool {
    matches!(p.len(), 4 | 5) && p[0] == p[p.len() - 1]
}

#[derive(Debug, Default)]
pub struct Masuk {
    pub garis: Garis,
    /// titik terbaca, titik disimpan
    pub n: [usize; 2],
    /// titik berkoordinat rusak yang dibuang
    pub buang: usize,
    pub kotak: [f64; 6],
}
pub const KOTAK_KOSONG: [f64; 6] = [1e18, -1e18, 1e18, -1e18, 1e18, -1e18];
pub fn perluas(k: &mut [f64; 6], p: P3) {
    for i in 0..3 {
        if p[i].is_finite() {
            k[2 * i] = k[2 * i].min(p[i]);
            k[2 * i + 1] = k[2 * i + 1].max(p[i]);
        }
    }
}

/// `SA.readLinesInto`
pub fn masukkan(r: Vec<Ruas>, tol: f64) -> Result<Masuk, String> {
    let mut o = Masuk { kotak: KOTAK_KOSONG, ..Default::default() };
    let mut total = 0;
    for r in r {
        total += r.p.len();
        let mut p: Vec<P3> = r.p.into_iter().filter(|p| koord_ok(p[0], p[1], p[2])).collect();
        o.n[0] += p.len();
        p.iter().for_each(|q| perluas(&mut o.kotak, *q));
        if !segitiga_tertutup(&p) {
            let mut k = sederhana(&p, tol).into_iter();
            p.retain(|_| k.next().unwrap());
        }
        o.n[1] += p.len();
        if !p.is_empty() {
            o.garis.push(p);
        }
    }
    o.buang = total - o.n[0];
    if o.buang * 2 > total {
        return Err(format!("{} dari {} titik berkoordinat tidak masuk akal, jadi file ini tidak terbaca benar. Bila ini STR biner Surpac, simpan ulang sebagai STR teks (ASCII) atau DXF lalu import lagi.", js::ribuan(o.buang), js::ribuan(total)));
    }
    if o.n[0] == 0 {
        return Err("tidak ada titik terbaca".into());
    }
    Ok(o)
}
/// Bentuk `topoData` / `pitData`: titik, dipisah null. Z yang tidak terbaca ditulis null.
pub fn ke_json(g: &[Vec<P3>]) -> Vec<Value> {
    g.iter().flat_map(|p| p.iter().map(|q| json!(js::larik(q))).chain([Value::Null])).collect()
}

// ---------- tampilan ----------
/// `prep`: koordinat lokal; `batas` = hanya di sekitar data (150 m). String yang keluar masuk batas terpotong.
pub fn lokal(g: &[Vec<P3>], a: &Area, batas: bool) -> Garis {
    let mut o = vec![];
    let k = &a.g;
    for p in g {
        let mut c = vec![];
        for q in p {
            let (x, y) = (q[0] - a.off[0], q[1] - a.off[1]);
            if batas && (x < k[0] - 150.0 || x > k[1] + 150.0 || y < k[2] - 150.0 || y > k[3] + 150.0) {
                if !c.is_empty() {
                    o.push(std::mem::take(&mut c));
                }
            } else {
                c.push([x, y, q[2]]);
            }
        }
        if !c.is_empty() {
            o.push(c);
        }
    }
    o
}
/// `TIN.rapat`: string desain dirapatkan tiap `jarak` m supaya jenjangnya tidak bergerigi. Segitiga DTM asli tidak diubah.
pub fn rapat(g: &[Vec<P3>], jarak: f64) -> Garis {
    if segitiga_asli(g).is_some() {
        return g.to_vec();
    }
    g.iter()
        .map(|p| {
            let mut o: Vec<P3> = vec![];
            let mut akhir: Option<P3> = None;
            for q in p.iter().filter(|q| q.iter().all(|v| v.is_finite())) {
                if let Some(a) = akhir {
                    let m = (js_hypot(q[0] - a[0], q[1] - a[1]) / jarak).ceil() as usize;
                    o.extend((1..m).map(|k| std::array::from_fn(|c| a[c] + (q[c] - a[c]) * (k as f64 / m as f64))));
                }
                o.push(*q);
                akhir = Some(*q);
            }
            o
        })
        .collect()
}

/// `TIN.build`: semua titik (dibatasi 400.000) ditriangulasi; segitiga panjang dikupas dari tepi luar saja.
pub fn tin_tampil(g: &[Vec<P3>]) -> Option<Mesh> {
    const BATAS: usize = 400_000;
    let mesh = |v: Vec<P3>, t: &[u32], buang: usize| Mesh { nama: String::new(), v, t: t.as_chunks().0.to_vec(), buang };
    if let Some((x, y, z, t)) = segitiga_asli(g) {
        return Some(mesh((0..x.len()).map(|i| [x[i], y[i], z[i]]).collect(), &t, 0));
    }
    let titik = || g.iter().flatten().filter(|p| p.iter().all(|v| v.is_finite()));
    let nn = titik().count();
    let mut k = KOTAK_KOSONG;
    titik().for_each(|p| perluas(&mut k, *p));
    let sel = if nn > BATAS { (((k[1] - k[0]) * (k[3] - k[2])).max(1.0) / BATAS as f64).sqrt() } else { 0.0 };
    let bulat = |v: f64| (v * 1000.0 + 0.5).floor() as i64;
    let (mut ada, mut terisi) = (HashSet::new(), HashSet::new());
    let v: Vec<P3> = titik()
        .filter(|p| ada.insert((bulat(p[0]), bulat(p[1]))) && (sel == 0.0 || terisi.insert((((p[0] - k[0]) / sel).floor() as i64, ((p[1] - k[2]) / sel).floor() as i64))))
        .copied()
        .collect();
    if v.len() < 3 {
        return None;
    }
    let d = delaunay(&v.iter().flat_map(|p| [p[0], p[1]]).collect::<Vec<_>>())?;
    let t = &d.triangles;
    let nt = t.len() / 3;
    if nt == 0 {
        return None;
    }
    let sisi = |a: u32, b: u32| {
        let (p, q) = (v[a as usize], v[b as usize]);
        let (dx, dy) = (p[0] - q[0], p[1] - q[1]);
        dx * dx + dy * dy
    };
    let l: Vec<f64> = t.as_chunks::<3>().0.iter().map(|s| sisi(s[0], s[1]).max(sisi(s[1], s[2])).max(sisi(s[2], s[0]))).collect();
    let mut u = l.clone();
    u.sort_by(f64::total_cmp);
    let batas = u[nt / 2] * 64.0;
    let mut buang = vec![false; nt];
    if batas > 0.0 {
        let h = &d.halfedges;
        let mut antre: Vec<usize> = (0..nt).filter(|&q| l[q] > batas && (0..3).any(|e| h[3 * q + e] < 0)).collect();
        antre.iter().for_each(|&q| buang[q] = true);
        while let Some(q) = antre.pop() {
            for e in 0..3 {
                let o = h[3 * q + e];
                if o >= 0 && !buang[o as usize / 3] && l[o as usize / 3] > batas {
                    buang[o as usize / 3] = true;
                    antre.push(o as usize / 3);
                }
            }
        }
    }
    let pakai: Vec<u32> = t.as_chunks::<3>().0.iter().zip(&buang).filter(|x| !x.1).flat_map(|x| *x.0).collect();
    let n = nt - pakai.len() / 3;
    Some(mesh(v, &pakai, n))
}

// ---------- Z topografi ----------
/// `topoZ`: TIN linear; di luar cakupannya IDW dari titik dalam 10–30 m.
pub struct TopoZ {
    tin: Option<Tin>,
    p: Vec<P3>,
    sel: HashMap<(i64, i64), Vec<u32>>,
}
const SEL: f64 = 10.0;
impl TopoZ {
    /// `g` dalam koordinat lokal
    pub fn dari(g: &[Vec<P3>]) -> TopoZ {
        let p: Vec<P3> = g.concat();
        let mut sel: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
        for (i, q) in p.iter().enumerate() {
            sel.entry(((q[0] / SEL).floor() as i64, (q[1] / SEL).floor() as i64)).or_default().push(i as u32);
        }
        let tin = match segitiga_asli(g) {
            Some((x, y, z, t)) => tinz_tri(&x, &y, &z, &t),
            None => tinz(&p, 8.0, false),
        };
        TopoZ { tin, p, sel }
    }
    pub fn kosong(&self) -> bool {
        self.p.is_empty()
    }
    pub fn z(&self, x: f64, y: f64) -> Option<f64> {
        self.tin.as_ref().and_then(|t| t.z(x, y)).filter(|z| z.is_finite()).or_else(|| self.idw(x, y))
    }
    pub fn idw(&self, x: f64, y: f64) -> Option<f64> {
        let (cx, cy) = ((x / SEL).floor() as i64, (y / SEL).floor() as i64);
        for r in 1..=3i64 {
            let (mut sw, mut sz, mut n, rm) = (0.0, 0.0, 0, (r as f64 * SEL).powi(2));
            for i in cx - r..=cx + r {
                for j in cy - r..=cy + r {
                    for &q in self.sel.get(&(i, j)).into_iter().flatten() {
                        let p = self.p[q as usize];
                        let d2 = (p[0] - x).powi(2) + (p[1] - y).powi(2);
                        if d2 > rm {
                            continue;
                        }
                        if d2 < 1e-4 {
                            return Some(p[2]);
                        }
                        sw += 1.0 / d2;
                        sz += p[2] / d2;
                        n += 1;
                    }
                }
            }
            if n >= 3 {
                return Some(sz / sw);
            }
        }
        None
    }
}

// ---------- penampang ----------
fn lerp(a: P3, b: P3, t: f64) -> P3 {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}
/// `clipSeg`: bagian ruas di dalam semua lempeng.
pub fn potong_ruas(a: P3, b: P3, k: &[Slab]) -> Option<[P3; 2]> {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for s in k {
        let (d1, d2) = (s.jarak(a), s.jarak(b));
        let d = d2 - d1;
        if d.abs() < 1e-9 {
            if d1 < s.lo || d1 > s.hi {
                return None;
            }
            continue;
        }
        let (ta, tb) = ((s.lo - d1) / d, (s.hi - d1) / d);
        t0 = t0.max(ta.min(tb));
        t1 = t1.min(ta.max(tb));
        if t0 >= t1 {
            return None;
        }
    }
    Some([lerp(a, b, t0), lerp(a, b, t1)])
}
/// Titik potong garis dengan bidang (`da`, `db` = jarak kedua ujung).
fn silang(a: P3, b: P3, da: f64, db: f64) -> Option<P3> {
    (!((da > 0.0 && db > 0.0) || (da < 0.0 && db < 0.0) || da == db)).then(|| lerp(a, b, da / (da - db)))
}
/// `profile`: titik potong string dengan bidang sayatan, berurutan sepanjang strike.
pub fn profil(g: &[Vec<P3>], b: &Geom, pos: f64, batas: Option<[f64; 2]>) -> Vec<P3> {
    let d = |p: P3| sd(b.n, b.c, p) - pos;
    let mut o: Vec<(f64, P3)> = g
        .iter()
        .flat_map(|s| s.windows(2))
        .filter_map(|w| silang(w[0], w[1], d(w[0]), d(w[1])))
        .map(|p| (sd(b.u, b.c, p), p))
        .filter(|x| batas.is_none_or(|k| x.0 >= k[0] && x.0 <= k[1]))
        .collect();
    o.sort_by(|a, b| a.0.total_cmp(&b.0));
    o.into_iter().map(|x| x.1).collect()
}
/// `profilTin`: irisan bidang sayatan dengan segitiga permukaannya. String yang sejajar penampang dan titik XYZ lepas pun punya garis.
pub fn profil_muka(m: &Mesh, g: &Geom, pos: f64, batas: &[Slab]) -> Vec<[P3; 2]> {
    let ruas = m.t.iter().filter_map(|t| crate::sayatan::iris_segitiga(t.map(|i| m.v[i as usize]), g, pos));
    ruas.filter_map(|r| potong_ruas(r[0], r[1], batas)).collect()
}
/// `mdSection`: ruas potongan permukaan dengan bidang tengah lempeng pertama, dibatasi lempeng lainnya. Titik lokal.
pub fn iris(m: &Mesh, off: [f64; 2], k: &[Slab]) -> Vec<[P3; 2]> {
    let Some(s) = k.first() else { return vec![] };
    let pos = (s.lo + s.hi) / 2.0;
    let v: Vec<P3> = m.v.iter().map(|p| [p[0] - off[0], p[1] - off[1], p[2]]).collect();
    let d: Vec<f64> = v.iter().map(|p| s.jarak(*p) - pos).collect();
    m.t.iter()
        .filter_map(|t| {
            let i = t.map(|x| x as usize);
            let mut p = [(0, 1), (1, 2), (2, 0)].into_iter().filter_map(|(a, b)| silang(v[i[a]], v[i[b]], d[i[a]], d[i[b]]));
            potong_ruas(p.next()?, p.next()?, &k[1..])
        })
        .collect()
}

// ---------- warna ----------
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bayang {
    Kuat,
    Lembut,
    Rata,
}
pub type Skala = &'static [(f64, [f64; 3])];
pub const BUMI: Skala = &[(0.0, [0.0, 0.0, 130.0]), (0.1, [0.0, 180.0, 180.0]), (0.2, [40.0, 210.0, 40.0]), (0.4, [230.0, 230.0, 50.0]), (0.6, [120.0, 70.0, 20.0]), (1.0, [255.0; 3])];
/// gradasi permukaan gabungan Topo × Pit
pub const GAB_TOPO: Skala = &[(0.0, [158.0, 179.0, 133.0]), (0.33, [184.0, 199.0, 148.0]), (0.67, [214.0, 209.0, 168.0]), (1.0, [237.0, 232.0, 214.0])];
pub const GAB_PIT: Skala = &[(0.0, [115.0, 140.0, 199.0]), (1.0, [204.0, 217.0, 237.0])];
pub const TANAH: Skala = &[(0.0, [107.0, 79.0, 51.0]), (0.5, [184.0, 147.0, 106.0]), (1.0, [236.0, 217.0, 184.0])];
#[derive(Debug, Clone, Copy)]
pub enum Warna {
    Satu([u8; 3]),
    /// menurut elevasi
    Gradasi(Skala),
}
fn ambil(s: Skala, u: f64) -> [f64; 3] {
    if !(u > 0.0) {
        return s[0].1;
    }
    for w in s.windows(2) {
        if u <= w[1].0 {
            let f = (u - w[0].0) / (w[1].0 - w[0].0);
            return std::array::from_fn(|k| w[0].1[k] + (w[1].1[k] - w[0].1[k]) * f);
        }
    }
    s[s.len() - 1].1
}
/// `TIN.hillshade`: warna tiap segitiga, cahaya dari barat laut setinggi 45°.
pub fn bayangan(m: &Mesh, w: Warna, b: Bayang) -> Vec<[u8; 3]> {
    let amb = match b {
        Bayang::Kuat => 0.32,
        Bayang::Lembut => 0.55,
        Bayang::Rata => 1.0,
    };
    let (az, al) = (315.0 * std::f64::consts::PI / 180.0, 45.0 * std::f64::consts::PI / 180.0);
    let l = [cos(al) * sin(az), cos(al) * cos(az), sin(al)];
    let (z0, z1) = m.v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[2]), b.max(p[2])));
    let rz = if z1 > z0 { z1 - z0 } else { 1.0 };
    m.t.iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| m.v[i as usize]);
            let (u, v): (P3, P3) = (std::array::from_fn(|k| b[k] - a[k]), std::array::from_fn(|k| c[k] - a[k]));
            let mut n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let p = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let p = if p > 0.0 { p } else { 1.0 };
            if n[2] < 0.0 {
                n = n.map(|v| -v);
            }
            let d = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]) / p;
            let f = amb + (1.0 - amb) * d.max(0.0);
            let dasar = match w {
                Warna::Satu(c) => c.map(f64::from),
                Warna::Gradasi(s) => ambil(s, ((a[2] + b[2] + c[2]) / 3.0 - z0) / rz),
            };
            dasar.map(|c| (c * f + 0.5).floor() as u8)
        })
        .collect()
}

// ---------- buka atap ----------
/// `TP.jejak`: atap blok yang tampil per sel; permukaan di atasnya disembunyikan.
pub struct Atap {
    x0: f64,
    y0: f64,
    c: f64,
    nx: usize,
    ny: usize,
    z: Vec<f32>,
}
impl Atap {
    pub fn dari(m: &Model, idx: &[u32], off: [f64; 2], tepi: f64) -> Option<Atap> {
        // blok terotasi: kotak pembatasnya
        let h = |i: usize| {
            let (a, b) = (m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0);
            m.rot.as_ref().map_or([a, b], |r| [r.ex[0].abs() * a + r.ey[0].abs() * b, r.ex[1].abs() * a + r.ey[1].abs() * b])
        };
        let kotak = |i: usize| {
            let (x, y, h) = (m.x[i] - off[0], m.y[i] - off[1], h(i));
            [x - h[0], x + h[0], y - h[1], y + h[1]]
        };
        let mut k = [1e18, -1e18, 1e18, -1e18];
        for &i in idx {
            let b = kotak(i as usize);
            k = [b[0].min(k[0]), b[1].max(k[1]), b[2].min(k[2]), b[3].max(k[3])];
        }
        let c = idx.iter().take(2000).fold(1e9, |c: f64, &i| c.min(m.sx[i as usize] as f64).min(m.sy[i as usize] as f64));
        let mut c = (c / 2.0).max(0.25);
        if k[0] > 1e17 {
            return None;
        }
        let (x0, x1, y0, y1) = (k[0] - tepi, k[1] + tepi, k[2] - tepi, k[3] + tepi);
        while (x1 - x0) / c * (y1 - y0) / c > 2e7 {
            c *= 1.5;
        }
        let (nx, ny) = (((x1 - x0) / c).ceil() as usize + 1, ((y1 - y0) / c).ceil() as usize + 1);
        let mut z = vec![f32::NEG_INFINITY; nx * ny];
        for &i in idx {
            let i = i as usize;
            let b = kotak(i);
            let sel = |v: f64, o: f64, n: usize| (((v - o) / c).floor().max(0.0) as usize).min(n - 1);
            let atas = (m.z[i] + m.sz[i] as f64 / 2.0) as f32;
            for w in sel(b[2] - tepi, y0, ny)..=sel(b[3] + tepi, y0, ny) {
                for u in sel(b[0] - tepi, x0, nx)..=sel(b[1] + tepi, x0, nx) {
                    let q = &mut z[w * nx + u];
                    *q = q.max(atas);
                }
            }
        }
        Some(Atap { x0, y0, c, nx, ny, z })
    }
    /// Titik ini berada di atas blok yang tampil.
    pub fn tertutup(&self, p: P3) -> bool {
        let (u, w) = (((p[0] - self.x0) / self.c).floor(), ((p[1] - self.y0) / self.c).floor());
        u >= 0.0 && w >= 0.0 && u < self.nx as f64 && w < self.ny as f64 && p[2] > self.z[w as usize * self.nx + u as usize] as f64 - 0.01
    }
}
