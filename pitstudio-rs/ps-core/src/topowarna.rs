//! Warna & hillshade topografi (a59 `tpcPaint` Pit Studio HTML): skema elevasi per titik, bayangan lereng dari arah matahari yang
//! dipanggang ke warna, sehingga lereng dan teras jelas dari sudut pandang mana pun.
use crate::{Mesh, TOPO, hex};
use glam::Vec3;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skema {
    Alami,
    Spektrum,
    Tanah,
    Abu,
    Satu,
}

/// `TPC`: pilihan warna topografi (kode skema & nama kunci sama dengan HTML `psTopoCol`)
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TopoWarna {
    pub sk: Skema,
    pub satu: u32,
    pub hs: bool,
    /// azimut & tinggi matahari (derajat), kekuatan 0..1
    pub az: f64,
    pub alt: f64,
    pub k: f64,
    pub kontur: bool,
    pub kc: u32,
}

impl Default for TopoWarna {
    fn default() -> Self {
        TopoWarna { sk: Skema::Alami, satu: 0xb7c49a, hs: true, az: 315.0, alt: 45.0, k: 0.6, kontur: true, kc: 0x5a4630 }
    }
}

impl Skema {
    pub const SEMUA: [(Skema, &'static str, &'static str); 5] = [
        (Skema::Alami, "alami", "Elevasi alami"),
        (Skema::Spektrum, "spektrum", "Spektrum elevasi"),
        (Skema::Tanah, "tanah", "Tanah"),
        (Skema::Abu, "abu", "Abu-abu"),
        (Skema::Satu, "satu", "Satu warna"),
    ];
    pub fn kode(self) -> &'static str {
        Self::SEMUA.iter().find(|x| x.0 == self).map_or("alami", |x| x.1)
    }
    pub fn dari_kode(k: &str) -> Skema {
        Self::SEMUA.iter().find(|x| x.1 == k).map_or(Skema::Alami, |x| x.0)
    }
    /// empat warna rendah → tinggi (`TPC_SK`); None = satu warna
    pub fn tingkat(self) -> Option<[[f32; 3]; 4]> {
        Some(match self {
            Skema::Alami => [[0.62, 0.70, 0.52], [0.72, 0.78, 0.58], [0.84, 0.82, 0.66], [0.93, 0.91, 0.84]],
            Skema::Spektrum => [[0.17, 0.40, 0.75], [0.20, 0.66, 0.45], [0.93, 0.84, 0.30], [0.86, 0.33, 0.22]],
            Skema::Tanah => [[0.55, 0.45, 0.33], [0.68, 0.57, 0.42], [0.80, 0.71, 0.56], [0.92, 0.87, 0.77]],
            Skema::Abu => [[0.45, 0.47, 0.50], [0.60, 0.62, 0.64], [0.76, 0.77, 0.78], [0.92, 0.92, 0.92]],
            Skema::Satu => return None,
        })
    }
}

impl TopoWarna {
    /// warna elevasi `z` pada rentang `z0..z1`, tanpa bayangan
    pub fn elevasi(&self, z: f32, z0: f32, z1: f32) -> [f32; 3] {
        let Some(r) = self.sk.tingkat() else { return hex(self.satu) };
        let t = ((z - z0) / (z1 - z0).max(1e-6)).clamp(0.0, 1.0) * 3.0;
        let a = (t.floor() as usize).min(2);
        let f = t - a as f32;
        [0, 1, 2].map(|j| r[a][j] + (r[a + 1][j] - r[a][j]) * f)
    }
    /// pengali hillshade untuk normal `n` (E, N, atas), belum tentu satuan
    pub fn bayangan(&self, n: Vec3) -> f32 {
        if !self.hs {
            return 1.0;
        }
        let (az, al, k) = (self.az.to_radians(), self.alt.to_radians(), self.k.clamp(0.0, 1.0) as f32);
        let s = Vec3::new((al.cos() * az.sin()) as f32, (al.cos() * az.cos()) as f32, al.sin() as f32);
        let n = n.normalize_or_zero();
        let n = if n.z < 0.0 { -n } else { n };
        let sh = 0.3 + 0.75 * n.dot(s).max(0.0);
        (1.0 - k + k * sh) * (1.0 - 0.12 * k)
    }
}

/// arah cahaya renderer: normal segitiga berbayang dibuat sejajar cahaya supaya bayangannya tidak dobel
pub const CAHAYA: [f32; 3] = [0.35, -0.55, 0.76];

/// Warnai ulang semua segitiga [`TOPO`] di mesh; normal titik = jumlah normal segitiga tertimbang luas (`computeVertexNormals`).
pub fn warnai(m: &mut Mesh, w: &TopoWarna) {
    let tri: Vec<usize> = (0..m.tri_blok.len()).filter(|&i| m.tri_blok[i] == TOPO).collect();
    let (mut z0, mut z1) = (f32::MAX, f32::MIN);
    let mut nt: HashMap<[u32; 3], Vec3> = HashMap::new();
    let kunci = |p: &[f32; 3]| p.map(|v| (v + 0.0).to_bits());
    for &i in &tri {
        let v = [0, 1, 2].map(|k| m.pos[i * 3 + k]);
        for p in &v {
            z0 = z0.min(p[2]);
            z1 = z1.max(p[2]);
        }
        if w.hs {
            let [a, b, c] = v.map(Vec3::from);
            let n = (b - a).cross(c - a);
            for p in &v {
                *nt.entry(kunci(p)).or_default() += n;
            }
        }
    }
    for i in tri {
        for k in i * 3..i * 3 + 3 {
            let p = m.pos[k];
            let b = if w.hs { w.bayangan(nt[&kunci(&p)]) } else { 1.0 };
            m.col[k] = w.elevasi(p[2], z0, z1).map(|v| (v * b).min(1.0));
            if w.hs {
                m.nrm[k] = CAHAYA;
            }
        }
    }
}
