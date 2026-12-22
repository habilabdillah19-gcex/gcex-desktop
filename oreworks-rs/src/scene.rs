//! Mesh di CPU (siap diunggah ke GPU), dibangun dari model data.
//! Koordinat: x = E, y = N, z = RL, relatif terhadap origin project (meter, f32).

use crate::lapangan::SetKampanye;
use crate::model::{Dataset, Permukaan, Wireframe};
use crate::tin::Tin;
use crate::warna::{warna_elev, warna_segmen};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub col: [f32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topologi {
    Segitiga,
    Garis,
    /// titik layar (billboard) dengan ukuran tetap dalam piksel
    Titik,
}

#[derive(Clone, Debug)]
pub struct MeshCpu {
    pub v: Vec<Vertex>,
    pub i: Vec<u32>,
    pub topo: Topologi,
    pub transparan: bool,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// koordinat tekstur per verteks (kosong = tanpa tekstur)
    pub uv: Vec<[f32; 2]>,
    /// geser kedalaman ke depan (polygonOffset): untuk ortofoto / isian di atas permukaan
    pub bias: bool,
    /// tanpa pencahayaan (MeshBasicMaterial)
    pub datar: bool,
    /// ukuran titik (px) dan gaya (0 = bulat polos, 1 = bulat bercincin gelap)
    pub ukuran_titik: f32,
    pub gaya_titik: f32,
}

impl MeshCpu {
    pub fn baru(topo: Topologi, transparan: bool) -> Self {
        MeshCpu { v: Vec::new(), i: Vec::new(), topo, transparan, min: [f32::MAX; 3], max: [f32::MIN; 3], uv: Vec::new(), bias: false, datar: false, ukuran_titik: 6.0, gaya_titik: 0.0 }
    }
    pub fn hitung_batas(&mut self) {
        for v in &self.v {
            for k in 0..3 {
                self.min[k] = self.min[k].min(v.pos[k]);
                self.max[k] = self.max[k].max(v.pos[k]);
            }
        }
    }
    pub fn segitiga(&self) -> usize {
        match self.topo {
            Topologi::Segitiga => self.i.len() / 3,
            _ => 0,
        }
    }
    pub fn kosong(&self) -> bool {
        match self.topo {
            Topologi::Titik => self.v.is_empty(),
            _ => self.i.is_empty(),
        }
    }
}

pub fn rgb(c: [u8; 3]) -> [f32; 3] {
    c.map(|x| x as f32 / 255.0)
}

/// Permukaan: segitiga TIN + (terpisah) garis sumber.
pub fn mesh_permukaan(s: &Permukaan, t: &Tin, origin: [f64; 3]) -> MeshCpu {
    let mut m = MeshCpu::baru(Topologi::Segitiga, s.opasitas < 0.999);
    let zr = (t.z1 - t.z0).max(1.0);
    let w = rgb(s.warna);
    m.v = (0..t.x.len())
        .map(|i| {
            let c = if s.warna_elev { warna_elev((t.z[i] - t.z0) / zr) } else { w };
            Vertex {
                pos: [(t.x[i] - origin[0]) as f32, (t.y[i] - origin[1]) as f32, (t.z[i] - origin[2]) as f32],
                col: [c[0], c[1], c[2], s.opasitas],
            }
        })
        .collect();
    m.i = t.t.clone();
    m.hitung_batas();
    m
}

pub fn mesh_garis_permukaan(s: &Permukaan, origin: [f64; 3]) -> MeshCpu {
    let mut m = MeshCpu::baru(Topologi::Garis, false);
    let c = rgb(s.jenis.warna_garis());
    for l in &s.garis {
        let b = m.v.len() as u32;
        for q in l {
            m.v.push(Vertex {
                pos: [(q[0] - origin[0]) as f32, (q[1] - origin[1]) as f32, (q[2] - origin[2]) as f32 + 0.05],
                col: [c[0], c[1], c[2], 1.0],
            });
        }
        for k in 1..l.len() as u32 {
            m.i.extend([b + k - 1, b + k]);
        }
    }
    m.hitung_batas();
    m
}

/// Kontur poligon permukaan (`terap(s)` HTML): garis kontur (indeks tiap 5 interval lebih gelap),
/// potongan batas area pada RL level tidak digambar; batas area TIN digambar sekali pada RL TIN.
pub fn mesh_kontur_permukaan(s: &Permukaan, t: &Tin, r: &crate::kontur::HasilKontur, origin: [f64; 3]) -> MeshCpu {
    let mut m = MeshCpu::baru(Topologi::Garis, false);
    let c0 = rgb(s.jenis.warna_garis());
    let c1 = c0.map(|v| v + (1.0 - v) * 0.35);
    let seg = |m: &mut MeshCpu, a: [f64; 3], b: [f64; 3], c: [f32; 3]| {
        let n = m.v.len() as u32;
        for q in [a, b] {
            m.v.push(Vertex { pos: [(q[0] - origin[0]) as f32, (q[1] - origin[1]) as f32, (q[2] - origin[2]) as f32 + 0.05], col: [c[0], c[1], c[2], 0.85] });
        }
        m.i.extend([n, n + 1]);
    };
    for k in &r.k {
        let q = k.z / (r.d * 5.0);
        let c = if (q - (q + 0.5).floor()).abs() < 1e-6 { c0 } else { c1 };
        let n = k.pts.len();
        for i in 0..n {
            let j = (i + 1) % n;
            if k.b[i] || k.b[j] {
                continue;
            }
            seg(&mut m, k.pts[i], k.pts[j], c);
        }
    }
    for &[p, q] in &r.b {
        let (p, q) = (p as usize, q as usize);
        seg(&mut m, [t.x[p], t.y[p], t.z[p]], [t.x[q], t.y[q], t.z[q]], c0);
    }
    m.hitung_batas();
    m
}

pub fn mesh_wireframe(w: &Wireframe, origin: [f64; 3]) -> MeshCpu {
    let mut m = MeshCpu::baru(Topologi::Segitiga, w.opasitas < 0.999);
    let c = rgb(w.warna);
    m.v = w
        .v
        .chunks_exact(3)
        .map(|p| Vertex {
            pos: [(p[0] - origin[0]) as f32, (p[1] - origin[1]) as f32, (p[2] - origin[2]) as f32],
            col: [c[0], c[1], c[2], w.opasitas],
        })
        .collect();
    let n = m.v.len() as u32;
    // buang segitiga yang merujuk verteks di luar larik (berkas rusak)
    m.i = w.t.chunks_exact(3).filter(|t| t.iter().all(|&x| x < n)).flatten().copied().collect();
    m.hitung_batas();
    m
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GayaBor {
    /// jari-jari tabung lintasan (m)
    pub r_lubang: f32,
    /// jari-jari bola collar (m)
    pub r_collar: f32,
    pub sisi: u32,
    /// `hshp` = line: lintasan sebagai garis (bukan silinder)
    pub garis: bool,
    /// `cshp` = pt: collar sebagai titik layar 7 px (bukan bola)
    pub collar_titik: bool,
    /// `htrj` / `hcol`: tampilkan trajektori / collar
    pub trj: bool,
    pub col: bool,
    /// `hclb`: label collar (Hole ID)
    pub label: bool,
}

impl Default for GayaBor {
    fn default() -> Self {
        GayaBor { r_lubang: 0.5, r_collar: 1.5, sisi: 6, garis: false, collar_titik: false, trj: true, col: true, label: false }
    }
}

/// Hasil bangun dataset bor: silinder / garis lintasan, collar (bola di `tabung`, atau titik), label Hole ID.
pub struct MeshBor {
    pub tabung: MeshCpu,
    pub garis: MeshCpu,
    pub titik: MeshCpu,
    /// (posisi collar, Hole_ID) lubang tampil
    pub collar: Vec<([f32; 3], String)>,
    pub n: usize,
}

impl MeshBor {
    pub fn semua(self) -> Vec<MeshCpu> {
        [self.tabung, self.garis, self.titik].into_iter().filter(|m| !m.kosong()).collect()
    }
}

pub fn tabung(m: &mut MeshCpu, a: [f32; 3], b: [f32; 3], r: f32, sisi: u32, col: [f32; 4]) {
    let d = glam::Vec3::from(b) - glam::Vec3::from(a);
    if d.length_squared() < 1e-8 {
        return;
    }
    let d = d.normalize();
    let ref_ = if d.z.abs() < 0.9 { glam::Vec3::Z } else { glam::Vec3::X };
    let u = d.cross(ref_).normalize();
    let v = d.cross(u);
    let b0 = m.v.len() as u32;
    for k in 0..sisi {
        let t = k as f32 / sisi as f32 * std::f32::consts::TAU;
        let o = (u * t.cos() + v * t.sin()) * r;
        m.v.push(Vertex { pos: (glam::Vec3::from(a) + o).into(), col });
        m.v.push(Vertex { pos: (glam::Vec3::from(b) + o).into(), col });
    }
    for k in 0..sisi {
        let (p, q) = (b0 + 2 * k, b0 + 2 * ((k + 1) % sisi));
        m.i.extend([p, q, p + 1, q, q + 1, p + 1]);
    }
}

pub fn bola(m: &mut MeshCpu, c: [f32; 3], r: f32, col: [f32; 4]) {
    // oktahedron dibagi sekali (32 segitiga): cukup halus untuk penanda collar
    let ax = [[1., 0., 0.], [-1., 0., 0.], [0., 1., 0.], [0., -1., 0.], [0., 0., 1.], [0., 0., -1.]].map(glam::Vec3::from);
    let faces = [(0, 2, 4), (2, 1, 4), (1, 3, 4), (3, 0, 4), (2, 0, 5), (1, 2, 5), (3, 1, 5), (0, 3, 5)];
    let pc = glam::Vec3::from(c);
    for (a, b, d) in faces {
        let (a, b, d) = (ax[a], ax[b], ax[d]);
        let (ab, bd, da) = ((a + b).normalize(), (b + d).normalize(), (d + a).normalize());
        for [p, q, s] in [[a, ab, da], [ab, b, bd], [da, bd, d], [ab, bd, da]] {
            let b0 = m.v.len() as u32;
            for x in [p, q, s] {
                m.v.push(Vertex { pos: (pc + x * r).into(), col });
            }
            m.i.extend([b0, b0 + 1, b0 + 2]);
        }
    }
}

/// Lubang bor satu dataset: tabung per segmen diwarnai Au + bola collar.
/// Hanya lubang milik kampanye yang menyala; warna collar menurut mode KP.cw.
/// Filter per segmen (`holesBuild`): potong di topografi (`FL.topo`) dan rentang kadar (`gfPrep`).
pub struct SaringSegmen<'a> {
    /// tinggi segmen di atas topografi (`above`; koordinat relatif origin), NaN = di luar topografi
    pub di_atas: Option<&'a dyn Fn([f64; 3]) -> f64>,
    /// (lo, hi, abu-abu): di luar rentang disembunyikan atau diwarnai abu-abu
    pub kadar: Option<(f64, f64, bool)>,
    /// nilai per segmen per Hole_ID untuk filter kadar unsur selain Au (`gfVal` cabang kolom assay)
    pub kadar_nilai: Option<&'a std::collections::HashMap<String, Vec<f64>>>,
    /// filter posisi (`passPos` di titik tengah segmen, mode gabungan `gfPrep`): (uji(lubang, segmen), abu-abu)
    pub pos: Option<(&'a dyn Fn(&crate::model::Lubang, usize) -> bool, bool)>,
    /// unsur aktif selain Au: (nilai per segmen per Hole_ID, lo, hi) untuk warna (`UEV` / `UCL`)
    pub ue: Option<(&'a std::collections::HashMap<String, Vec<f64>>, f64, f64)>,
}

pub fn mesh_dataset(d: &Dataset, g: GayaBor, kp: &SetKampanye, kp_on: &[bool], saring: &dyn Fn(&crate::model::Lubang) -> bool, sg: &SaringSegmen) -> MeshBor {
    let mut m = MeshCpu::baru(Topologi::Segitiga, false);
    let mut gl = MeshCpu::baru(Topologi::Garis, false);
    let mut tt = MeshCpu::baru(Topologi::Titik, false);
    tt.ukuran_titik = 7.0;
    let mut collar = Vec::new();
    let mut n = 0;
    for h in &d.lubang {
        if h.p.len() < 2 || !saring(h) || !kp.tampil(h, kp_on) {
            continue;
        }
        let mut ada = false;
        for (k, w) in h.p.windows(2).enumerate() {
            let (mut a, mut b) = (w[0], w[1]);
            if let Some(atas) = sg.di_atas {
                let (fa, fb) = (atas(a), atas(b));
                let (ua, ub) = (fa > 0.0, fb > 0.0);
                if ua && ub {
                    continue;
                }
                if ua != ub && !fa.is_nan() && !fb.is_nan() {
                    let t = fa / (fa - fb);
                    let c = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
                    if ua {
                        a = c;
                    } else {
                        b = c;
                    }
                }
            }
            let au = h.au.get(k).copied().unwrap_or(f64::NAN);
            let mut c = match sg.ue {
                None => warna_segmen(au, &h.src),
                Some((m, lo, hi)) => {
                    let v = m.get(&h.id).and_then(|a| a.get(k)).copied().unwrap_or(f64::NAN);
                    if v >= lo {
                        crate::warna::col_r(v, lo, hi)
                    } else if h.src == "GC" {
                        [0.72, 0.72, 0.72]
                    } else {
                        [0.15, 0.15, 0.15]
                    }
                }
            };
            let gv = match sg.kadar_nilai {
                Some(m) => m.get(&h.id).and_then(|a| a.get(k)).copied().unwrap_or(f64::NAN),
                None => au,
            };
            let lolos_kadar = sg.kadar.is_none_or(|(lo, hi, _)| gv >= lo && gv <= hi);
            let lolos = lolos_kadar && sg.pos.is_none_or(|(f, _)| f(h, k));
            if !lolos {
                let abu = sg.pos.map(|x| x.1).or(sg.kadar.map(|x| x.2)).unwrap_or(false);
                if !abu {
                    continue;
                }
                c = [0.86, 0.86, 0.86];
            }
            let f = |p: [f64; 3]| [p[0] as f32, p[1] as f32, p[2] as f32];
            ada = true;
            if !g.trj {
                continue;
            }
            if g.garis {
                let k = gl.v.len() as u32;
                gl.v.push(Vertex { pos: f(a), col: [c[0], c[1], c[2], 1.0] });
                gl.v.push(Vertex { pos: f(b), col: [c[0], c[1], c[2], 1.0] });
                gl.i.extend([k, k + 1]);
            } else {
                tabung(&mut m, f(a), f(b), g.r_lubang, g.sisi, [c[0], c[1], c[2], 1.0]);
            }
        }
        if !ada {
            continue;
        }
        n += 1;
        let c = rgb(kp.warna_collar(h, kp_on));
        let p = h.p[0];
        let q = [p[0] as f32, p[1] as f32, p[2] as f32];
        collar.push(([q[0], q[1], q[2] + 0.5], h.id.clone()));
        if !g.col {
            continue;
        }
        if g.collar_titik {
            tt.v.push(Vertex { pos: q, col: [c[0], c[1], c[2], 1.0] });
        } else {
            bola(&mut m, q, g.r_collar, [c[0], c[1], c[2], 1.0]);
        }
    }
    for x in [&mut m, &mut gl, &mut tt] {
        x.hitung_batas();
    }
    MeshBor { tabung: m, garis: gl, titik: tt, collar, n }
}

/// Garis sisi segitiga (setiap sisi sekali) di atas mesh segitiga: `wie` HTML (garis segitiga wireframe) dan
/// sisi segitiga DTM permukaan. `dz` mengangkat garis sedikit agar tidak tertutup permukaannya sendiri.
pub fn mesh_sisi(m: &MeshCpu, warna: [f32; 4], dz: f32) -> MeshCpu {
    let mut g = MeshCpu::baru(Topologi::Garis, warna[3] < 0.999);
    g.datar = true;
    if m.topo != Topologi::Segitiga {
        return g;
    }
    g.v = m.v.iter().map(|v| Vertex { pos: [v.pos[0], v.pos[1], v.pos[2] + dz], col: warna }).collect();
    let mut ada = std::collections::HashSet::with_capacity(m.i.len());
    for t in m.i.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if a != b && ada.insert((a.min(b), a.max(b))) {
                g.i.extend([a, b]);
            }
        }
    }
    g.hitung_batas();
    g
}

#[cfg(test)]
mod uji_sisi {
    use super::*;
    #[test]
    fn sisi_bersama_dihitung_sekali() {
        let mut m = MeshCpu::baru(Topologi::Segitiga, false);
        for p in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]] {
            m.v.push(Vertex { pos: p, col: [1.0; 4] });
        }
        m.i = vec![0, 1, 2, 0, 2, 3];
        let g = mesh_sisi(&m, [0.1, 0.1, 0.1, 0.2], 0.5);
        assert_eq!(g.topo, Topologi::Garis);
        assert_eq!(g.i.len() / 2, 5, "2 segitiga berbagi 1 sisi → 5 sisi");
        assert!(g.transparan);
        assert_eq!(g.v[2].pos[2], 0.5);
    }
}
