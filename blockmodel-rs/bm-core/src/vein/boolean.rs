//! Boolean solid (`mfbool.js`) dengan algoritma Manifold versi Rust. Koordinat digeser ke pusat bersama lalu float32, seperti HTML.
use super::geometri::P3;
use crate::mesh::Mesh;
use crate::poligon::P2;
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;
use manifold_rust::types::{Error, MeshGL, OpType};

#[derive(Debug, Clone, Default)]
pub struct Tubuh {
    /// bagian terhubung dan volumenya, terbesar dulu
    pub isi: Vec<(Mesh, f64)>,
    pub vol: f64,
    /// bagian bervolume praktis nol yang dibuang
    pub serpih: usize,
}
#[derive(Debug, Clone, Default)]
pub struct Irisan {
    pub a_dan_b: Tubuh,
    pub a_tanpa_b: Tubuh,
    pub b_tanpa_a: Tubuh,
    pub vol_a: f64,
    /// volume B di dalam zona
    pub vol_b: f64,
}
/// Satu lapis zona penilaian: poligon koordinat dunia, RL atas dan bawah
#[derive(Debug, Clone)]
pub struct Lapis {
    pub b: [f64; 2],
    pub poligon: Vec<Vec<P2>>,
}

fn pusat<'a>(l: impl Iterator<Item = &'a Mesh>) -> P3 {
    let (mut c, mut n) = ([0.0; 3], 0.0);
    for p in l.flat_map(|m| m.v.iter().step_by(5)) {
        (0..3).for_each(|k| c[k] += p[k]);
        n += 1.0;
    }
    if n > 0.0 { c.map(|v| v / n) } else { c }
}
fn ke_mf(m: &Mesh, c: P3) -> Result<Manifold, String> {
    let v: Vec<f32> = m.v.iter().flat_map(|p| [0, 1, 2].map(|k| (p[k] - c[k]) as f32)).collect();
    let p = |i: u32| [0, 1, 2].map(|k| v[3 * i as usize + k] as f64);
    let vol = m.t.iter().fold(0.0, |s, t| {
        let [a, b, d] = t.map(p);
        s + (a[0] * (b[1] * d[2] - b[2] * d[1]) - a[1] * (b[0] * d[2] - b[2] * d[0]) + a[2] * (b[0] * d[1] - b[1] * d[0]))
    });
    let t: Vec<u32> = m.t.iter().flat_map(|t| if vol < 0.0 { [t[0], t[2], t[1]] } else { *t }).collect();
    let mut g = MeshGL { num_prop: 3, vert_properties: v, tri_verts: t, ..Default::default() };
    let baik = |g: &MeshGL| Some(Manifold::from_mesh_gl(g)).filter(|f| f.status() == Error::NoError);
    baik(&g).or_else(|| (g.merge()).then(|| baik(&g)).flatten()).ok_or_else(|| format!("{} bukan mesh tertutup (manifold)", if m.nama.is_empty() { "solid" } else { &m.nama }))
}
fn satukan(mut l: Vec<Manifold>) -> Option<Manifold> {
    if l.len() < 2 { l.pop() } else { Some(Manifold::batch_boolean(&l, OpType::Add)) }
}
fn satu(l: &[&Mesh], c: P3) -> Result<Option<Manifold>, String> {
    Ok(satukan(l.iter().map(|m| ke_mf(m, c)).collect::<Result<_, _>>()?))
}
fn pecah(u: &Manifold, c: P3) -> Result<Tubuh, String> {
    if u.status() != Error::NoError {
        return Err(format!("operasi boolean gagal ({:?})", u.status()));
    }
    let batas = (1e-7 * u.volume().abs()).max(1e-3);
    let mut o = Tubuh::default();
    for p in u.decompose() {
        let vol = p.volume();
        if vol.abs() <= batas {
            o.serpih += 1;
            continue;
        }
        let g = p.get_mesh_gl(-1);
        let v = g.vert_properties.chunks(g.num_prop as usize).map(|q| [0, 1, 2].map(|k| q[k] as f64 + c[k])).collect();
        o.isi.push((Mesh { v, t: g.tri_verts.as_chunks().0.to_vec(), ..Default::default() }, vol));
    }
    o.isi.sort_by(|a, b| b.1.total_cmp(&a.1));
    o.vol = o.isi.iter().fold(0.0, |s, b| s + b.1);
    Ok(o)
}
/// `MFB.union`
pub fn gabung(l: &[&Mesh]) -> Result<Tubuh, String> {
    let c = pusat(l.iter().copied());
    satu(l, c)?.map_or(Ok(Tubuh::default()), |u| pecah(&u, c))
}
/// `MFB.zona`: gabungan poligon tiap lapis dilebarkan `d` meter (sudut bulat) lalu ditegakkan
fn zona(l: &[Lapis], d: f64, c: P3) -> Option<Manifold> {
    let badan = l.iter().filter(|l| l.b[0] > l.b[1] && !l.poligon.is_empty()).map(|l| {
        let p = l.poligon.iter().map(|p| {
            let mut q: Vec<Vec2> = p.iter().map(|q| Vec2::new(q[0] - c[0], q[1] - c[1])).collect();
            let s = (0..q.len()).fold(0.0, |s, i| s + q[i].x * q[(i + 1) % q.len()].y - q[(i + 1) % q.len()].x * q[i].y);
            if s < 0.0 {
                q.reverse();
            }
            CrossSection::from_polygon_with_fill_rule(q, 1)
        });
        let cs = CrossSection::batch_boolean(&p.collect::<Vec<_>>(), OpType::Add);
        let cs = if d > 0.0 { cs.offset_with_params(d, 1, 2.0, 24) } else { cs };
        Manifold::extrude(&cs.to_polygons(), l.b[0] - l.b[1], 0, 0.0, Vec2::new(1.0, 1.0)).translate(Vec3::new(0.0, 0.0, l.b[1] - c[2]))
    });
    satukan(badan.collect())
}
/// `MFB.ops`: zona hanya membatasi B − A (ore loss); A ∩ B dan A − B memakai B utuh
pub fn iris(a: &[&Mesh], b: &[&Mesh], z: &[Lapis], lebar: f64) -> Result<Irisan, String> {
    let c = pusat(a.iter().chain(b).copied());
    let (ma, mb) = (satu(a, c)?, satu(b, c)?);
    let bz = mb.as_ref().map(|b| zona(z, lebar, c).map_or_else(|| b.clone(), |z| b.intersection(&z)));
    let p = |m: Option<Manifold>| m.map_or(Ok(Tubuh::default()), |m| pecah(&m, c));
    Ok(Irisan {
        a_dan_b: p(ma.as_ref().zip(mb.as_ref()).map(|(a, b)| a.intersection(b)))?,
        a_tanpa_b: p(ma.as_ref().map(|a| mb.as_ref().map_or_else(|| a.clone(), |b| a.difference(b))))?,
        b_tanpa_a: p(bz.as_ref().map(|b| ma.as_ref().map_or_else(|| b.clone(), |a| b.difference(a))))?,
        vol_a: ma.map_or(0.0, |m| m.volume()),
        vol_b: bz.map_or(0.0, |m| m.volume()),
    })
}
