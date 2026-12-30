//! Sub-blok as-mined sebagai benda 3D (`AMN.bmCells`): sebesar bagian yang benar-benar dihitung, dipotong di garis poligon dan di
//! permukaan atap / lantai. Cara Surpac: sub-blok utuh.
use super::atap::{Bentuk, IndeksMesh, Permukaan};
use super::hitung::{Hasil, Kisi};
use super::{AsMined, Atap, Poligon};
use crate::mesh::Mesh;
use crate::poligon::{P2, potongan};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Prisma tegak: alas `q`, dari `bawah` ke `atas`
#[derive(Debug, Clone, PartialEq)]
pub struct Prisma {
    pub q: Vec<P2>,
    pub atas: f64,
    pub bawah: f64,
    pub g: f64,
    pub t: f64,
}

struct Batas<'a> {
    x: &'a Poligon,
    atap: Option<Permukaan<'a>>,
    lantai: Option<Permukaan<'a>>,
}
impl Batas<'_> {
    fn z(p: &Option<Permukaan>, q: P2, nominal: f64) -> f64 {
        p.as_ref().map(|p| p.z(q[0], q[1])).filter(|z| z.is_finite()).unwrap_or(nominal)
    }
}

pub fn prisma(am: &AsMined, kisi: Kisi, hasil: &[Hasil], surpac: bool, mesh: &[Arc<Mesh>]) -> Vec<Prisma> {
    let im = mesh.iter().find(|m| am.reg.atap == Atap::Dtm && m.nama == am.reg.rf_model).map(|m| IndeksMesh::baru(m));
    let mut batas: HashMap<&str, Batas> = HashMap::new();
    for x in am.data.poligon.iter().filter(|x| x.aktif) {
        let o = Bentuk { p: &x.titik, b: x.batas(), tgl: &x.tanggal };
        let atap = am.atap(&o, x.b, im.as_ref()).filter(|p| p.ok);
        let lantai = am.reg.lantai_pickup.then(|| am.lantai(&o, x.b, im.as_ref())).filter(|p| p.dipakai());
        batas.insert(&x.id, Batas { x, atap, lantai });
    }
    let (mut lihat, mut o) = (HashSet::new(), vec![]);
    let d = kisi.d;
    for h in hasil {
        for s in &h.sel {
            let id = h.id(s);
            // poligon yang sudah dihapus atau dimatikan tidak digambar
            let Some(b) = batas.get(id).filter(|_| lihat.insert((s.i, id))) else { continue };
            let a: [f64; 3] = std::array::from_fn(|k| kisi.o[k] + s.i[k] as f64 * d[k]);
            let (x0, x1, y0, y1) = (a[0], a[0] + d[0], a[1], a[1] + d[1]);
            let (mut q, mut atas, mut bawah) = (vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]], a[2] + d[2], a[2]);
            if !surpac {
                q = potongan(&b.x.titik, [x0, x1, y0, y1]);
                q.dedup();
                if q.len() > 1 && q[0] == q[q.len() - 1] {
                    q.pop();
                }
                let c = [x0 + d[0] / 2.0, y0 + d[1] / 2.0];
                atas = atas.min(Batas::z(&b.atap, c, b.x.b[0]));
                bawah = bawah.max(Batas::z(&b.lantai, c, b.x.b[1]));
                if q.len() < 3 || atas - bawah <= 1e-6 {
                    continue;
                }
            }
            o.push(Prisma { q, atas, bawah, g: s.g, t: s.t });
        }
    }
    o
}

/// `earTri`: segitiga penutup poligon sederhana, berlawanan jarum jam
pub fn segitiga(q: &[P2]) -> Vec<[usize; 3]> {
    let n = q.len();
    let a: f64 = (0..n).map(|i| (q[i], q[(i + 1) % n])).map(|(p, r)| p[0] * r[1] - r[0] * p[1]).sum();
    let mut v: Vec<usize> = if a > 0.0 { (0..n).collect() } else { (0..n).rev().collect() };
    let cr = |a: usize, b: usize, c: usize| (q[b][0] - q[a][0]) * (q[c][1] - q[a][1]) - (q[b][1] - q[a][1]) * (q[c][0] - q[a][0]);
    let mut t = vec![];
    while v.len() > 3 {
        let m = v.len();
        let Some(i) = (0..m).find(|&i| {
            let (a, b, c) = (v[(i + m - 1) % m], v[i], v[(i + 1) % m]);
            cr(a, b, c) > 1e-12 && v.iter().filter(|p| ![a, b, c].contains(p)).all(|&p| !(cr(a, b, p) >= 0.0 && cr(b, c, p) >= 0.0 && cr(c, a, p) >= 0.0))
        }) else {
            break;
        };
        t.push([v[(i + m - 1) % m], v[i], v[(i + 1) % m]]);
        v.remove(i);
    }
    t.extend((1..v.len().saturating_sub(1)).map(|i| [v[0], v[i], v[i + 1]]));
    t
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn segitiga_menutup_poligon_cekung() {
        let q = [[0.0, 0.0], [4.0, 0.0], [4.0, 1.0], [1.0, 1.0], [1.0, 4.0], [0.0, 4.0]];
        let mut balik = q;
        balik.reverse();
        for q in [q, balik] {
            let t = segitiga(&q);
            assert_eq!(t.len(), 4);
            let l: f64 = t.iter().map(|t| crate::poligon::luas(&t.map(|i| q[i]))).sum();
            assert!((l - 7.0).abs() < 1e-9, "{l}");
        }
    }
}
