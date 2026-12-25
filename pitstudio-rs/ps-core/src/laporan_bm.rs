//! Laporan block model per bench — port Pit Studio HTML 0.1.39 jendela "Block model":
//! `gtDesign` (a36_gt.js: blok di antara topografi dan desain), `gtTopo` (a108_bm_topo.js: tanpa desain, semua blok di
//! bawah topografi), batas poligon dalam / luar (a87), `gtAgg` (jumlah per bench × kelas), serta permukaan raster
//! `gridOf` / `gridZ` dan TIN HTML `tinFrom` (a1_core.js).
//!
//! Aturan blok sama dengan `cadangan`: cara pusat (Surpac; blok induk octree dipecah ke sub-blok minimum, bench dari pusat
//! sub-blok) atau proporsional (4 × 4 kolom, `pxFrac`). Ruang galian desain tanpa blok = waste (SG konstanta).

use crate::cadangan::{Aturan, Rinci, Cakupan, each_sub, px_frac, sub_min, sub_n};
use crate::mdl::ModelBlok;
use crate::tin::{Tin, delaunay, js_hypot};
use std::collections::HashMap;

// ---------------------------------------------------------------- raster & TIN HTML

/// Raster permukaan (`G` HTML): simpul (x0 + i·cell, y0 + j·cell), Z Float32 (NaN = kosong).
#[derive(Clone, Debug)]
pub struct Raster {
    pub x0: f64,
    pub y0: f64,
    pub cell: f64,
    pub nx: usize,
    pub ny: usize,
    pub z: Vec<f32>,
}

impl Raster {
    /// `gridZ`: interpolasi bilinear dari simpul yang terisi.
    pub fn z(&self, e: f64, n: f64) -> f64 {
        let (fx, fy) = ((e - self.x0) / self.cell, (n - self.y0) / self.cell);
        let (i, j) = (fx.floor(), fy.floor());
        if i < 0.0 || j < 0.0 || i >= self.nx as f64 - 1.0 || j >= self.ny as f64 - 1.0 || i.is_nan() || j.is_nan() {
            return f64::NAN;
        }
        let (tx, ty) = (fx - i, fy - j);
        let (i, j) = (i as usize, j as usize);
        let (mut s, mut w) = (0.0, 0.0);
        for (di, dj, q) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
            let z = self.z[(j + dj) * self.nx + i + di];
            if !z.is_nan() {
                s += z as f64 * q;
                w += q;
            }
        }
        if w > 1e-9 { s / w } else { f64::NAN }
    }

    /// `gridOf`: raster dari TIN; `cell` kosong = max(1, ⌈lebar terbesar / 800⌉).
    pub fn dari_tin(x: &[f64], y: &[f64], z: &[f64], t: &[u32], cell: Option<f64>) -> Raster {
        let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        for i in 0..x.len() {
            if x[i] < x0 {
                x0 = x[i];
            }
            if x[i] > x1 {
                x1 = x[i];
            }
            if y[i] < y0 {
                y0 = y[i];
            }
            if y[i] > y1 {
                y1 = y[i];
            }
        }
        let cell = cell.unwrap_or_else(|| ((x1 - x0).max(y1 - y0) / 800.0).ceil().max(1.0));
        let nx = ((x1 - x0) / cell).floor() as usize + 2;
        let ny = ((y1 - y0) / cell).floor() as usize + 2;
        let mut g = vec![f32::NAN; nx * ny];
        for q in t.chunks_exact(3) {
            let (a, b, c) = (q[0] as usize, q[1] as usize, q[2] as usize);
            let (ax, ay, bx, by, cx, cy) =
                ((x[a] - x0) / cell, (y[a] - y0) / cell, (x[b] - x0) / cell, (y[b] - y0) / cell, (x[c] - x0) / cell, (y[c] - y0) / cell);
            let det = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
            if det == 0.0 || det.is_nan() {
                continue;
            }
            let i0 = ax.min(bx).min(cx).ceil().max(0.0) as i64;
            let i1 = (ax.max(bx).max(cx).floor()).min(nx as f64 - 1.0) as i64;
            let j0 = ay.min(by).min(cy).ceil().max(0.0) as i64;
            let j1 = (ay.max(by).max(cy).floor()).min(ny as f64 - 1.0) as i64;
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let (fi, fj) = (i as f64, j as f64);
                    let l1 = ((by - cy) * (fi - cx) + (cx - bx) * (fj - cy)) / det;
                    let l2 = ((cy - ay) * (fi - cx) + (ax - cx) * (fj - cy)) / det;
                    let l3 = 1.0 - l1 - l2;
                    if l1 >= -1e-6 && l2 >= -1e-6 && l3 >= -1e-6 {
                        g[j as usize * nx + i as usize] = (l1 * z[a] + l2 * z[b] + l3 * z[c]) as f32;
                    }
                }
            }
        }
        Raster { x0, y0, cell, nx, ny, z: g }
    }
}

/// TIN HTML (`tinFrom(L, maxE)` tanpa garis patah): titik kembar (dibulatkan 1 cm) disatukan, Delaunay dari koordinat
/// dikurangi origin `o`, segitiga bersisi > `max_e` (bila > 0) dibuang. Hasil: (X, Y, Z, T).
pub fn tin_html(l: &[Vec<[f64; 3]>], o: [f64; 2], max_e: f64) -> Option<(Vec<f64>, Vec<f64>, Vec<f64>, Vec<u32>)> {
    let mut key: HashMap<(i64, i64), usize> = HashMap::new();
    let (mut x, mut y, mut z) = (Vec::new(), Vec::new(), Vec::new());
    for g in l {
        for q in g {
            if !(q[0].is_finite() && q[1].is_finite()) {
                continue;
            }
            let k = ((q[0] * 100.0 + 0.5).floor() as i64, (q[1] * 100.0 + 0.5).floor() as i64); // Math.round
            key.entry(k).or_insert_with(|| {
                x.push(q[0]);
                y.push(q[1]);
                z.push(q[2]);
                x.len() - 1
            });
        }
    }
    let n = x.len();
    if n < 3 {
        return None;
    }
    let mut c = vec![0.0; n * 2];
    for i in 0..n {
        c[i * 2] = x[i] - o[0];
        c[i * 2 + 1] = y[i] - o[1];
    }
    let d = delaunay(&c)?;
    let mut t = Vec::with_capacity(d.triangles.len());
    for q in d.triangles.chunks_exact(3) {
        if max_e > 0.0 {
            let mut m = 0f64;
            for (a, b) in [(q[0], q[1]), (q[1], q[2]), (q[2], q[0])] {
                m = m.max(js_hypot(x[a as usize] - x[b as usize], y[a as usize] - y[b as usize]));
            }
            if m > max_e {
                continue;
            }
        }
        t.extend_from_slice(q);
    }
    Some((x, y, z, t))
}

/// `inPoly`: titik di dalam cincin (ray casting).
pub fn in_poly(p: [f64; 2], r: &[[f64; 2]]) -> bool {
    let mut c = false;
    let n = r.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (r[i], r[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

// ---------------------------------------------------------------- laporan

/// Permukaan: raster (selalu) + TIN presisi (bila ada).
#[derive(Clone, Copy)]
pub struct Permukaan<'a> {
    pub raster: &'a Raster,
    pub tin: Option<&'a Tin>,
}

#[derive(Clone, Debug, Default)]
pub struct OpsiLaporan {
    /// tinggi bench laporan (m)
    pub hb: f64,
    /// batas poligon (daftar cincin); kosong = tanpa batas
    pub poli: Vec<Vec<[f64; 2]>>,
    /// constraint OUTSIDE: hanya yang di luar semua poligon
    pub luar: bool,
    /// TIN presisi aktif (PX.on)
    pub presisi: bool,
}

/// Satu rekaman: bench `bi` (0 = teratas), kelas `kc` (-1 = waste), ton, kadar, volume BCM.
#[derive(Clone, Debug)]
pub struct Rekaman {
    pub bi: usize,
    pub kc: i32,
    pub t: f64,
    pub g: f64,
    pub vol: f64,
    /// indeks kategori ore (0 bila kategori mati)
    pub kat: usize,
    /// nilai unsur lain, urut `Isi::unsur` (NaN = kosong)
    pub x: Box<[f64]>,
}

/// Unsur lain & kategori ore saat laporan dihitung (tabel lama tetap berlabel benar bila aturan diganti).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Isi {
    pub unsur: Vec<String>,
    /// nama kategori termasuk "tanpa kategori"; kosong = mati
    pub kat: Vec<String>,
}

/// Pembaca kategori dan unsur lain satu blok (`gtExCols`, `gtCat`).
pub(crate) struct Ambil<'a> {
    pub isi: Isi,
    r: &'a Rinci,
    sx: Option<&'a Vec<f32>>,
    v: Vec<&'a Vec<f32>>,
}

impl<'a> Ambil<'a> {
    pub(crate) fn baru(m: &'a ModelBlok, a: &'a Aturan) -> Ambil<'a> {
        let unsur: Vec<String> = a.rinci.unsur.iter().filter(|n| m.num.contains_key(*n) && **n != a.attr).cloned().collect();
        let v = unsur.iter().map(|n| &m.num[n]).collect();
        Ambil { isi: Isi { unsur, kat: a.rinci.nama() }, r: &a.rinci, sx: a.rinci.atribut.as_ref().and_then(|n| m.num.get(n)), v }
    }
    pub(crate) fn blok(&self, b: usize) -> (usize, Box<[f64]>) {
        let x = self.v.iter().map(|c| c[b] as f64).map(|v| if v > -1e29 && v < 1e29 { v } else { f64::NAN }).collect();
        (self.r.cari(self.sx.map_or(f64::NAN, |c| c[b] as f64)), x)
    }
    /// galian tanpa blok
    pub(crate) fn kosong(&self) -> (usize, Box<[f64]>) {
        (self.r.aktif().len(), vec![f64::NAN; self.v.len()].into())
    }
}

#[derive(Clone, Debug)]
pub struct HasilLaporan {
    pub rek: Vec<Rekaman>,
    pub isi: Isi,
    /// jumlah bench; bench `i` dari RL `atas[i]` ke `atas[i] - hb`
    pub np: usize,
    pub atas: Vec<f64>,
    pub hb: f64,
    /// blok block model yang dilaporkan
    pub n_in: usize,
    /// ruang galian tanpa blok (BCM, dihitung waste)
    pub unc: f64,
    /// blok di luar cakupan DTM topografi (mode tanpa desain)
    pub n_ext: usize,
    /// permukaan TIN presisi dipakai
    pub presisi: bool,
    pub tanpa_desain: bool,
}

struct Poli<'a> {
    r: Vec<&'a [[f64; 2]]>,
    luar: bool,
}
impl<'a> Poli<'a> {
    fn baru(o: &'a OpsiLaporan) -> Option<Poli<'a>> {
        let r: Vec<&[[f64; 2]]> = o.poli.iter().filter(|r| r.len() >= 3).map(|r| r.as_slice()).collect();
        (!r.is_empty()).then_some(Poli { r, luar: o.luar })
    }
    fn masuk(&self, x: f64, y: f64) -> bool {
        self.r.iter().any(|r| in_poly([x, y], r)) != self.luar
    }
}

fn sg_dari(a: &Aturan, sga: Option<&Vec<f32>>, b: usize) -> f64 {
    let sg = sga.map_or(a.sgc, |v| v[b] as f64);
    if sg >= 0.0 { sg } else { a.sgc }
}

fn tambah(w: &mut Vec<(i64, f64)>, k: i64, v: f64) {
    match w.iter_mut().find(|q| q.0 == k) {
        Some(q) => q.1 += v,
        None => w.push((k, v)),
    }
}

fn kolom_atribut<'a>(m: &'a ModelBlok, a: &Aturan) -> Result<(&'a Vec<f32>, Option<&'a Vec<f32>>), String> {
    let gr = m.num.get(&a.attr).ok_or_else(|| format!("Atribut kadar \"{}\" tidak ada di block model.", a.attr))?;
    Ok((gr, a.sg.as_ref().and_then(|s| m.num.get(s))))
}

/// Jendela baca HTML (`gtEnsure` + saringan pembaca GC-Ex `SA.readMDL`): kotak AOI `k` = [x0, x1, y0, y1] diperlebar
/// setengah blok akar (≤ 64 m); blok dibuang bila di luar rentang RL [zlo − 10, zhi + 0,01], pusatnya di luar kotak
/// (grid `c` m), atau dasarnya tidak di bawah raster topografi di pusatnya (`SA.surfAt`, sel terdekat-bawah).
pub fn jendela(m: &ModelBlok, k: [f64; 4], zlo: f64, zhi: f64, c: f64, topo: &Raster) -> ModelBlok {
    let r = m.kepala.root;
    let pd = if r[0] > 0.0 || r[1] > 0.0 { (r[0].max(r[1]) / 2.0).min(64.0) } else { 0.0 };
    let (x0, x1, y0, y1) = if pd > 0.0 { (k[0] - pd, k[1] + pd, k[2] - pd, k[3] + pd) } else { (k[0], k[1], k[2], k[3]) };
    let (zl, zh) = (zlo - 10.0, zhi + 0.01);
    let (nx, ny) = (((x1 - x0) / c).ceil() as i64, ((y1 - y0) / c).ceil() as i64);
    let zp = (zl - 1.0) as f32 as f64;
    let surf = |x0: f64, y0: f64, c: f64, nx: i64, ny: i64, x: f64, y: f64| {
        let (i, j) = (((x - x0) / c).floor(), ((y - y0) / c).floor());
        (i >= 0.0 && j >= 0.0 && i < nx as f64 && j < ny as f64).then_some((i as usize, j as usize))
    };
    let mut idx = Vec::new();
    for b in 0..m.n {
        let (cx, cy, cz, hz) = (m.x[b], m.y[b], m.z[b], m.sz[b] as f64 / 2.0);
        if cz + hz <= zl || cz - hz >= zh {
            continue;
        }
        if surf(x0, y0, c, nx, ny, cx, cy).is_none() || !(zp < cz + hz) {
            continue;
        }
        if let Some((i, j)) = surf(topo.x0, topo.y0, topo.cell, topo.nx as i64, topo.ny as i64, cx, cy) {
            let zt = topo.z[j * topo.nx + i] as f64;
            if !zt.is_nan() && !(cz - hz < zt) {
                continue;
            }
        }
        idx.push(b);
    }
    m.pilih(&idx)
}

/// `gtDesign`: blok di antara topografi dan desain, per bench.
pub fn laporan_desain(m: &ModelBlok, topo: Permukaan, des: Permukaan, a: &Aturan, o: &OpsiLaporan) -> Result<HasilLaporan, String> {
    let g = des.raster;
    let hb = o.hb.max(0.5);
    let pg = Poli::baru(o);
    let masuk = |x: f64, y: f64| pg.as_ref().is_none_or(|p| p.masuk(x, y));
    let (mut zlo, mut zhi) = (1e18f64, -1e18f64);
    // jendela baca = galian SELURUH desain (tanpa poligon), seperti jendela HTML yang dipakai ulang lintas poligon
    let mut w = [1e18f64, -1e18, 1e18, -1e18, 1e18, -1e18];
    for j in 0..g.ny {
        for i in 0..g.nx {
            let z = g.z[j * g.nx + i] as f64;
            if z.is_nan() {
                continue;
            }
            let (x, y) = (g.x0 + i as f64 * g.cell, g.y0 + j as f64 * g.cell);
            let zt = topo.raster.z(x, y);
            if zt.is_nan() || !(z < zt - 0.05) {
                continue;
            }
            w = [w[0].min(x), w[1].max(x), w[2].min(y), w[3].max(y), w[4].min(z), w[5].max(zt)];
            if !masuk(x, y) {
                continue;
            }
            zlo = zlo.min(z);
            zhi = zhi.max(zt);
        }
    }
    if !(zlo < 1e17) {
        return Err(match &pg {
            Some(p) if p.luar => "Tidak ada galian desain di luar poligon batas.".into(),
            Some(_) => "Poligon batas tidak mengenai galian desain.".into(),
            None => "Desain tidak memotong topografi aktif.".into(),
        });
    }
    let c = g.cell;
    let mw = jendela(m, [w[0] - c, w[1] + c, w[2] - c, w[3] + c], w[4], w[5], c.max(1.0), topo.raster);
    let m = &mw;
    let (gr, sga) = kolom_atribut(m, a)?;
    let prop = a.proporsional;
    let kt = (zhi / hb).ceil() as i64;
    let nb = (kt - (zlo / hb).floor() as i64 + 1) as usize;
    let bi_dari = |z: f64| (kt - 1 - (z / hb).floor() as i64).clamp(0, nb as i64 - 1) as usize;
    let (ft, fd) = match (o.presisi, topo.tin, des.tin) {
        (true, Some(t), Some(d)) => (Some(t), Some(d)),
        _ => (None, None),
    };
    let px_on = ft.is_some();
    let nan = |v: Option<f64>| v.unwrap_or(f64::NAN);
    let mut rek = Vec::new();
    let mut n_in = 0;
    let smin = sub_min(m);
    let am = Ambil::baru(m, a);
    for b in 0..m.n {
        let (x, y, cz) = (m.x[b], m.y[b], m.z[b]);
        let (sx, sy, sz) = (m.sx[b] as f64, m.sy[b] as f64, m.sz[b] as f64);
        let hz = sz / 2.0;
        let n = sub_n(m, &smin, b);
        if !prop && n[0] * n[1] * n[2] > 1 {
            let mut w: Vec<(i64, f64)> = Vec::new();
            let (mut lx, mut ly, mut ok, mut zd, mut zt) = (f64::NAN, f64::NAN, false, f64::NAN, f64::NAN);
            each_sub(m, n, b, |ssx, ssy, ssz, wt| {
                if ssx != lx || ssy != ly {
                    lx = ssx;
                    ly = ssy;
                    ok = masuk(ssx, ssy);
                    if ok {
                        if px_on {
                            zd = nan(fd.unwrap().z(ssx, ssy));
                            zt = if zd.is_nan() { f64::NAN } else { nan(ft.unwrap().z(ssx, ssy)) };
                            ok = !zd.is_nan() && !zt.is_nan();
                        } else {
                            zd = g.z(ssx, ssy);
                            zt = topo.raster.z(ssx, ssy);
                            ok = !zd.is_nan() && !zt.is_nan() && zd < zt - 0.05;
                        }
                    }
                }
                if !ok || (if px_on { ssz > zt || ssz < zd } else { !(ssz > zd && ssz < zt) }) {
                    return;
                }
                tambah(&mut w, bi_dari(ssz) as i64, wt);
            });
            if !w.is_empty() {
                let sg = sg_dari(a, sga, b);
                let gb = gr[b] as f64;
                let v = sx * sy * sz;
                let kc = a.kelas_dari(gb);
                for (bi, fw) in w {
                    let (kat, x) = am.blok(b);
                    rek.push(Rekaman { bi: bi as usize, kc, t: v * sg * fw, g: gb, vol: v * fw, kat, x });
                }
                n_in += 1;
            }
            continue;
        }
        if !masuk(x, y) {
            continue;
        }
        let mut f = 1.0;
        if px_on {
            let (t, d) = (ft.unwrap(), fd.unwrap());
            if !prop {
                let zd = nan(d.z(x, y));
                if zd.is_nan() {
                    continue;
                }
                let zt = nan(t.z(x, y));
                if zt.is_nan() || cz > zt || cz < zd {
                    continue;
                }
            } else {
                f = px_frac(t, Some(d), x, y, cz, sx, sy, sz);
                if !(f > 0.0) {
                    continue;
                }
            }
        } else {
            let zd = g.z(x, y);
            if zd.is_nan() {
                continue;
            }
            let zt = topo.raster.z(x, y);
            if zt.is_nan() || !(zd < zt - 0.05) {
                continue;
            }
            if !prop {
                if !(cz > zd && cz < zt) {
                    continue;
                }
            } else {
                let (top, bot) = (zt.min(cz + hz), zd.max(cz - hz));
                if !(top > bot) {
                    continue;
                }
                f = (top - bot) / (2.0 * hz);
            }
        }
        let sg = sg_dari(a, sga, b);
        let gb = gr[b] as f64;
        let (kat, ex) = am.blok(b);
        rek.push(Rekaman { bi: bi_dari(cz), kc: a.kelas_dari(gb), t: sx * sy * sz * sg * f, g: gb, vol: sx * sy * sz * f, kat, x: ex });
        n_in += 1;
    }
    // ruang galian desain tanpa blok → waste (volume × SG konstanta)
    let mut uv = vec![0f64; nb];
    let a2 = g.cell * g.cell;
    let cov = Cakupan::baru(m);
    for j in 0..g.ny {
        for i in 0..g.nx {
            let (x, y) = (g.x0 + i as f64 * g.cell, g.y0 + j as f64 * g.cell);
            if !masuk(x, y) {
                continue;
            }
            let (zd, zt) = if px_on { (nan(fd.unwrap().z(x, y)), nan(ft.unwrap().z(x, y))) } else { (g.z[j * g.nx + i] as f64, topo.raster.z(x, y)) };
            if zd.is_nan() || zt.is_nan() || !(zd < zt - 0.05) {
                continue;
            }
            let mut iv = cov.kolom(m, x, y);
            let mut gaps: Vec<(f64, f64)> = Vec::new();
            if iv.is_empty() {
                gaps.push((zd, zt));
            } else {
                iv.sort_by(|p, q| (p.0 - q.0).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
                let mut cur = zd;
                for (lo, hi) in iv {
                    if lo > cur && cur < zt {
                        gaps.push((cur, lo.min(zt)));
                    }
                    cur = cur.max(hi);
                    if cur >= zt {
                        break;
                    }
                }
                if cur < zt && zt - cur > cov.mz + 1e-6 {
                    gaps.push((cur, zt));
                }
            }
            for (ga, gb) in gaps {
                let (k0, k1) = ((ga / hb).floor() as i64, ((gb - 1e-9) / hb).floor() as i64);
                for k in k0..=k1 {
                    let (top, bot) = (gb.min((k + 1) as f64 * hb), ga.max(k as f64 * hb));
                    if top > bot {
                        let bi = (kt - 1 - k).clamp(0, nb as i64 - 1) as usize;
                        uv[bi] += (top - bot) * a2;
                    }
                }
            }
        }
    }
    let sgc = if a.sgc != 0.0 && !a.sgc.is_nan() { a.sgc } else { 2.6 };
    let mut unc = 0.0;
    for (bi, &u) in uv.iter().enumerate() {
        if u > 0.5 {
            let (kat, x) = am.kosong();
            rek.push(Rekaman { bi, kc: -1, t: u * sgc, g: f64::NAN, vol: u, kat, x });
            unc += u;
        }
    }
    let atas = (0..nb).map(|i| (kt - i as i64) as f64 * hb).collect();
    Ok(HasilLaporan { rek, isi: am.isi, np: nb, atas, hb, n_in, unc, n_ext: 0, presisi: px_on, tanpa_desain: false })
}

/// `gtTopo`: tanpa desain — semua blok di bawah topografi (bisa dibatasi poligon).
pub fn laporan_topo(m: &ModelBlok, topo: Permukaan, a: &Aturan, o: &OpsiLaporan) -> Result<HasilLaporan, String> {
    let mw: ModelBlok;
    let mut m = m;
    let tg = topo.raster;
    let hb = o.hb.max(0.5);
    let pg = Poli::baru(o);
    let masuk = |x: f64, y: f64| pg.as_ref().is_none_or(|p| p.masuk(x, y));
    let (mut x0, mut y0) = (tg.x0, tg.y0);
    let (mut x1, mut y1) = (tg.x0 + (tg.nx - 1) as f64 * tg.cell, tg.y0 + (tg.ny - 1) as f64 * tg.cell);
    if let Some(p) = pg.as_ref().filter(|p| !p.luar) {
        (x0, y0, x1, y1) = (1e18, 1e18, -1e18, -1e18);
        for r in &p.r {
            for q in r.iter() {
                x0 = x0.min(q[0]);
                x1 = x1.max(q[0]);
                y0 = y0.min(q[1]);
                y1 = y1.max(q[1]);
            }
        }
    }
    let mut zhi = -1e18f64;
    // jendela baca = luas topografi aktif (tanpa poligon)
    let (mut whi, mut wlo) = (-1e18f64, 1e18f64);
    let (w0, w1, v0, v1) = (tg.x0, tg.x0 + (tg.nx - 1) as f64 * tg.cell, tg.y0, tg.y0 + (tg.ny - 1) as f64 * tg.cell);
    for j in 0..tg.ny {
        for i in 0..tg.nx {
            let z = tg.z[j * tg.nx + i] as f64;
            if z.is_nan() {
                continue;
            }
            let (x, y) = (tg.x0 + i as f64 * tg.cell, tg.y0 + j as f64 * tg.cell);
            whi = whi.max(z);
            wlo = wlo.min(z);
            if x < x0 || x > x1 || y < y0 || y > y1 || !masuk(x, y) {
                continue;
            }
            zhi = zhi.max(z);
        }
    }
    if !(zhi > -1e17) {
        return Err(match &pg {
            Some(p) if p.luar => "Tidak ada topografi di luar poligon batas.".into(),
            Some(_) => "Poligon batas tidak mengenai topografi aktif.".into(),
            None => "Topografi aktif kosong.".into(),
        });
    }
    if whi > -1e17 {
        let c = tg.cell;
        mw = jendela(m, [w0 - c, w1 + c, v0 - c, v1 + c], wlo - 2000.0, whi, c.max(1.0), tg);
        m = &mw;
    }
    let (gr, sga) = kolom_atribut(m, a)?;
    let prop = a.proporsional;
    let ft = if o.presisi { topo.tin } else { None };
    let zt = |x: f64, y: f64| match ft {
        Some(t) => t.z(x, y).unwrap_or(f64::NAN),
        None => tg.z(x, y),
    };
    let smin = sub_min(m);
    let mut l: Vec<(usize, f64, f64)> = Vec::new();
    let mut bmin = 1e18f64;
    let mut n_ext = 0;
    for b in 0..m.n {
        let (x, y, cz) = (m.x[b], m.y[b], m.z[b]);
        let (sx, sy, sz) = (m.sx[b] as f64, m.sy[b] as f64, m.sz[b] as f64);
        let (hz, ex, ey) = (sz / 2.0, sx / 2.0, sy / 2.0);
        if x + ex < x0 - 1e-6 || x - ex > x1 + 1e-6 || y + ey < y0 - 1e-6 || y - ey > y1 + 1e-6 {
            continue;
        }
        let n = sub_n(m, &smin, b);
        if !prop && n[0] * n[1] * n[2] > 1 {
            let mut w: Vec<(i64, f64)> = Vec::new();
            let (mut lx, mut ly, mut ok, mut z, mut in_p, mut in_d) = (f64::NAN, f64::NAN, false, f64::NAN, false, false);
            each_sub(m, n, b, |ssx, ssy, ssz, wt| {
                if ssx != lx || ssy != ly {
                    lx = ssx;
                    ly = ssy;
                    ok = masuk(ssx, ssy);
                    if ok {
                        in_p = true;
                        z = zt(ssx, ssy);
                        if !z.is_nan() {
                            in_d = true;
                        } else {
                            ok = false;
                        }
                    }
                }
                if !ok || ssz > z {
                    return;
                }
                tambah(&mut w, (ssz / hb).floor() as i64, wt);
            });
            if in_p && !in_d {
                n_ext += 1;
            }
            for (kb, fw) in w {
                let zc = (kb as f64 + 0.5) * hb;
                l.push((b, fw, zc));
                bmin = bmin.min(zc);
            }
            continue;
        }
        if !masuk(x, y) {
            continue;
        }
        let mut f = 1.0;
        if !prop {
            let z = zt(x, y);
            if z.is_nan() {
                n_ext += 1;
                continue;
            }
            if cz > z {
                continue;
            }
        } else if let Some(t) = ft {
            f = px_frac(t, None, x, y, cz, sx, sy, sz);
            if !(f > 0.0) {
                continue;
            }
        } else {
            let z = zt(x, y);
            if z.is_nan() {
                n_ext += 1;
                continue;
            }
            let (top, bot) = (z.min(cz + hz), cz - hz);
            if !(top > bot) {
                continue;
            }
            f = ((top - bot) / (2.0 * hz)).min(1.0);
        }
        l.push((b, f, cz));
        bmin = bmin.min(cz);
    }
    if l.is_empty() {
        return Err(match &pg {
            Some(p) if p.luar => "Tidak ada blok model di bawah topografi di luar poligon batas.".into(),
            Some(_) => "Tidak ada blok model di bawah topografi di dalam poligon batas.".into(),
            None => "Tidak ada blok model di bawah topografi.".into(),
        });
    }
    let kt = (zhi / hb).ceil() as i64;
    let nb = (kt - (bmin / hb).floor() as i64 + 1) as usize;
    let mut rek = Vec::with_capacity(l.len());
    let am = Ambil::baru(m, a);
    for (b, f, cz) in l {
        let sg = sg_dari(a, sga, b);
        let gb = gr[b] as f64;
        let bi = (kt - 1 - (cz / hb).floor() as i64).clamp(0, nb as i64 - 1) as usize;
        let v = m.sx[b] as f64 * m.sy[b] as f64 * m.sz[b] as f64;
        let (kat, x) = am.blok(b);
        rek.push(Rekaman { bi, kc: a.kelas_dari(gb), t: v * sg * f, g: gb, vol: v * f, kat, x });
    }
    let n_in = rek.len();
    let atas = (0..nb).map(|i| (kt - i as i64) as f64 * hb).collect();
    Ok(HasilLaporan { rek, isi: am.isi, np: nb, atas, hb, n_in, unc: 0.0, n_ext, presisi: ft.is_some(), tanpa_desain: true })
}

// ---------------------------------------------------------------- agregasi (gtAgg)

/// Jumlah per kelas (indeks terakhir = waste): ton, logam (ton × kadar), volume BCM.
#[derive(Clone, Debug, Default)]
pub struct Jumlah {
    pub t: Vec<f64>,
    pub gt: Vec<f64>,
    pub v: Vec<f64>,
    /// unsur lain × kelas: Σ ton × nilai, dan Σ ton yang nilainya ada
    pub xm: Vec<f64>,
    pub xt: Vec<f64>,
    /// jumlah per kategori ore (urut `Isi::kat`)
    pub kat: Vec<Jumlah>,
}

impl Jumlah {
    pub(crate) fn baru(k: usize) -> Jumlah {
        Jumlah { t: vec![0.0; k + 1], gt: vec![0.0; k + 1], v: vec![0.0; k + 1], ..Default::default() }
    }
    /// dengan unsur lain & kategori `i`
    pub(crate) fn rinci(k: usize, i: &Isi) -> Jumlah {
        let n = i.unsur.len() * (k + 1);
        let j = Jumlah { xm: vec![0.0; n], xt: vec![0.0; n], ..Jumlah::baru(k) };
        Jumlah { kat: vec![j.clone(); i.kat.len()], ..j }
    }
    pub(crate) fn tambah(&mut self, kk: usize, r: &Rekaman) {
        self.t[kk] += r.t;
        self.gt[kk] += r.t * if r.g.is_nan() { 0.0 } else { r.g };
        self.v[kk] += r.vol;
        let n = self.t.len();
        for (e, &v) in r.x.iter().enumerate().filter(|(_, v)| !v.is_nan()) {
            if let Some(m) = self.xm.get_mut(e * n + kk) {
                *m += r.t * v;
                self.xt[e * n + kk] += r.t;
            }
        }
        if let Some(j) = self.kat.get_mut(r.kat) {
            j.tambah(kk, r);
        }
    }
    fn k(&self) -> usize {
        self.t.len() - 1
    }
    /// `gtExAvg`: rata-rata tertimbang tonase unsur `e` pada kelas `k` (None = seluruh ore)
    pub fn unsur(&self, e: usize, k: Option<usize>) -> Option<f64> {
        let (n, r) = (self.t.len(), k.map_or(0..self.k(), |k| k..k + 1));
        let j = |v: &[f64]| r.clone().fold(0.0, |s, k| s + v[e * n + k]);
        let t = j(&self.xt);
        (t > 0.0).then(|| j(&self.xm) / t)
    }
    /// ton ore (semua kelas kadar)
    pub fn ore(&self) -> f64 {
        self.t[..self.k()].iter().sum()
    }
    /// logam (g bila kadar g/t)
    pub fn logam(&self) -> f64 {
        self.gt[..self.k()].iter().sum()
    }
    /// kadar rata-rata ore
    pub fn kadar(&self) -> Option<f64> {
        let o = self.ore();
        (o > 0.0).then(|| self.logam() / o)
    }
    /// waste BCM
    pub fn waste(&self) -> f64 {
        self.v[self.k()]
    }
    /// SR = BCM waste / ton ore
    pub fn sr(&self) -> Option<f64> {
        let o = self.ore();
        (o > 0.0).then(|| self.waste() / o)
    }
}

pub struct BarisBench {
    /// RL atas bench
    pub atas: f64,
    pub bawah: f64,
    pub j: Jumlah,
}

pub struct Ringkasan {
    /// hanya bench yang berisi
    pub baris: Vec<BarisBench>,
    pub total: Jumlah,
}

/// `gtAgg` + saringan baris kosong.
pub fn agregasi(h: &HasilLaporan, k: usize) -> Ringkasan {
    let mut rows: Vec<Jumlah> = (0..h.np).map(|_| Jumlah::rinci(k, &h.isi)).collect();
    let mut total = Jumlah::rinci(k, &h.isi);
    for r in &h.rek {
        let kk = if r.kc < 0 { k } else { r.kc as usize };
        rows[r.bi].tambah(kk, r);
        total.tambah(kk, r);
    }
    let baris = rows
        .into_iter()
        .enumerate()
        .filter(|(_, j)| j.t.iter().sum::<f64>() > 0.0)
        .map(|(i, j)| BarisBench { atas: h.atas[i], bawah: h.atas[i] - h.hb, j })
        .collect();
    Ringkasan { baris, total }
}

/// Jumlah per tujuan material (`gtAgg` `dl`): (tujuan, jumlah, satuan) — ton, atau BCM untuk waste; urut kemunculan.
pub fn tujuan(rek: &[Rekaman], isi: &Isi, a: &Aturan) -> Vec<(String, f64, &'static str)> {
    let w = if a.rinci.waste.is_empty() { "Waste dump" } else { &a.rinci.waste };
    // kelas × kategori → tujuan
    let nk = isi.kat.len().max(1);
    let sulf = |c: usize| {
        let s = isi.kat.get(c).map_or(String::new(), |s| s.to_lowercase());
        s.contains("sulf") || s.contains("sulp")
    };
    let peta: Vec<&str> = a.kelas.iter().flat_map(|k| (0..nk).map(move |c| (k, c))).map(|(k, c)| a.rinci.tujuan_dari(&k.nama, sulf(c))).collect();
    let mut o: Vec<(String, f64, &'static str)> = Vec::new();
    let mut bcm = 0.0;
    for r in rek {
        let d = if r.kc < 0 { w } else { peta[r.kc as usize * nk + r.kat.min(nk - 1)] };
        bcm += if r.kc < 0 { r.vol } else { 0.0 };
        match o.iter_mut().find(|q| q.0 == d) {
            Some(q) => q.1 += r.t,
            None => o.push((d.into(), r.t, "t")),
        }
    }
    if let Some(q) = o.iter_mut().find(|q| q.0 == w && bcm > 0.0) {
        (q.1, q.2) = (bcm, "BCM");
    }
    o
}

/// Preset kelas kadar GC-Ex Block Model (`gtPreset`, gcex_project.json): kelas, tujuan, kategori, atribut kadar.
pub struct Preset {
    pub nama: String,
    /// kosong = kelas tidak diganti
    pub kelas: Vec<crate::cadangan::Kelas>,
    pub tujuan: Vec<crate::cadangan::Tujuan>,
    pub umum: String,
    /// batas Oxide / Sulfide
    pub batas: Option<f64>,
    /// kategori dinyalakan
    pub kategori: Option<bool>,
    pub atribut: Option<String>,
}

/// Semua preset dalam berkas project GC-Ex Block Model; yang pertama = pengaturan aktif.
pub fn preset_gcex(j: &serde_json::Value) -> Result<Vec<Preset>, String> {
    use serde_json::Value;
    fn cari(o: &Value, d: usize) -> Option<&Value> {
        if d > 8 {
            return None;
        }
        if let Some(b) = o.get("bxui").filter(|b| b.is_object() || b.is_array()) {
            return Some(b);
        }
        if o["rules"].is_array() && (o.get("rAttr").is_some() || o.get("pst").is_some()) {
            return Some(o);
        }
        match o {
            Value::Object(m) => m.values().find_map(|v| cari(v, d + 1)),
            Value::Array(m) => m.iter().find_map(|v| cari(v, d + 1)),
            _ => None,
        }
    }
    let u = cari(j, 0).ok_or("Tidak ada pengaturan kelas kadar di file ini (bukan gcex_project.json GC-Ex Block Model?).")?;
    let num = |v: &Value| v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()));
    let teks = |v: &Value, b: &str| v.as_str().filter(|s| !s.is_empty()).unwrap_or(b).to_string();
    let baca = |nama: String, p: &Value, d: &Value| Preset {
        nama,
        kelas: p["rules"].as_array().into_iter().flatten().map(|r| crate::cadangan::Kelas { nama: teks(&r["m"], "ORE"), lo: num(&r["lo"]).unwrap_or(0.0), hi: num(&r["hi"]) }).collect(),
        tujuan: d
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| crate::cadangan::Tujuan { kelas: teks(&r["m"], ""), sulfida: [("yes", true), ("no", false)].iter().find(|q| r["sf"] == q.0).map(|q| q.1), ke: teks(&r["d"], "") })
            .collect(),
        umum: teks(&p["dest"], ""),
        batas: p.get("sxsThr").map(|v| num(v).unwrap_or(0.0)),
        kategori: p.get("sfOn").map(|v| v.as_bool().unwrap_or(num(v).is_some_and(|v| v != 0.0))),
        atribut: p["rAttr"].as_str().filter(|s| !s.is_empty()).map(Into::into),
    };
    let mut l = Vec::new();
    if u["rules"].is_array() {
        let d = &j["work"]["ly"]["destR"];
        l.push(baca("(aktif di proyek)".into(), u, if d.is_null() { &u["destR"] } else { d }));
    }
    l.extend(u["pst"].as_array().into_iter().flatten().map(|x| baca(teks(&x["name"], ""), &x["p"], &x["p"]["destR"])));
    Ok(l)
}

// ---------------------------------------------------------------- dari proyek

/// Raster topografi (`gridOf(tinFrom(L, 0))`, sel bawaan) dan desain (`gridOf(d.tin, 1)`) dari bagian `hitung` proyek.
/// Origin TIN = titik pertama topografi dibulatkan (`setO`).
pub fn raster_proyek(d: &crate::cadangan::DataHitung) -> (Option<Raster>, Option<Raster>) {
    let topo = d.topo_l.as_ref().and_then(|l| {
        let l = crate::cadangan::garis(l);
        let p = l.iter().flat_map(|g| g.iter()).next()?;
        let o = [(p[0] + 0.5).floor(), (p[1] + 0.5).floor()];
        let (x, y, z, t) = tin_html(&l, o, 0.0)?;
        Some(Raster::dari_tin(&x, &y, &z, &t, None))
    });
    let des = d.desain.as_ref().and_then(|ds| ds.tin.as_ref()).map(|t| Raster::dari_tin(&t.x, &t.y, &t.z, &t.t, Some(1.0)));
    (topo, des)
}

// ---------------------------------------------------------------- label & CSV (gtCsvX)

/// Angka gaya id-ID (`toLocaleString('id-ID')`): ribuan '.', desimal ','.
pub(crate) fn id(v: f64, d: usize) -> String {
    let s = format!("{:.*}", d, v.abs());
    let (ip, fp) = s.split_once('.').map_or((s.as_str(), ""), |(a, b)| (a, b));
    let mut r = String::new();
    for (i, c) in ip.chars().enumerate() {
        if i > 0 && (ip.len() - i) % 3 == 0 {
            r.push('.');
        }
        r.push(c);
    }
    if !fp.is_empty() {
        r.push(',');
        r.push_str(fp);
    }
    if v < 0.0 && r.chars().any(|c| c.is_ascii_digit() && c != '0') { format!("-{r}") } else { r }
}

/// Label baris HTML: "Bench RL 370,0 → 365,0".
pub fn label_bench(b: &BarisBench) -> String {
    label_rl(b.atas, b.bawah)
}

/// Label bench dari RL atas & bawah.
pub fn label_rl(atas: f64, bawah: f64) -> String {
    format!("Bench RL {} → {}", id(atas, 1), id(bawah, 1))
}

/// CSV laporan (format `gtCsvX` HTML, BOM + CRLF): per bench, total, baris keterangan.
pub fn csv(r: &Ringkasan, kelas: &[crate::cadangan::Kelas], total: &str, keterangan: &str) -> String {
    let baris: Vec<(String, &Jumlah)> = r.baris.iter().map(|b| (label_bench(b), &b.j)).collect();
    csv_tabel("Bench", &baris, (total, &r.total), kelas, keterangan)
}

/// CSV tabel umum: kolom pertama `kol0` (Bench / Periode), baris (label, jumlah), baris total, keterangan.
pub fn csv_tabel(kol0: &str, rows: &[(String, &Jumlah)], total: (&str, &Jumlah), kelas: &[crate::cadangan::Kelas], keterangan: &str) -> String {
    let baris: Vec<([&str; 1], &Jumlah)> = rows.iter().map(|(l, j)| ([l.as_str()], *j)).collect();
    csv_kolom([kol0], &baris, ([total.0], total.1), kelas, &Isi::default(), &[], keterangan)
}

/// `gtCsvX` dengan `N` kolom label (mis. Periode, Fleet), kategori ore, unsur lain, dan tabel tujuan.
pub fn csv_kolom<const N: usize>(kol: [&str; N], rows: &[([&str; N], &Jumlah)], total: ([&str; N], &Jumlah), kelas: &[crate::cadangan::Kelas], isi: &Isi, tujuan: &[(String, f64, &str)], keterangan: &str) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut l = Vec::new();
    let mut h: Vec<String> = kol.iter().map(|s| q(s)).collect();
    let kat = !isi.kat.is_empty();
    if kat {
        h.insert(1, q("Kategori"));
    }
    for k in kelas {
        h.push(q(&format!("{} t", k.nama)));
        h.push(q(&format!("{} g/t", k.nama)));
    }
    for s in ["Total ore t", "Total ore g/t", "Waste BCM", "SR (BCM waste / t ore)", "Logam g", "Logam oz"] {
        h.push(q(s));
    }
    for u in &isi.unsur {
        h.extend(kelas.iter().map(|k| q(&format!("{} {u}", k.nama))));
        h.push(q(&format!("{u} ore")));
    }
    l.push(h.join(","));
    let satu = |lab: &[&str; N], ka: &str, j: &Jumlah, l: &mut Vec<String>| {
        let (ot, om, kk) = (j.ore(), j.logam(), j.k());
        if !(ot + j.t[kk] > 0.0) {
            return;
        }
        let mut c: Vec<String> = lab.iter().map(|s| q(s)).collect();
        if kat {
            c.insert(1, q(ka));
        }
        for k in 0..kk {
            c.push(format!("{:.1}", j.t[k]));
            c.push(if j.t[k] > 0.0 { format!("{:.3}", j.gt[k] / j.t[k]) } else { String::new() });
        }
        c.push(format!("{ot:.1}"));
        c.push(if ot > 0.0 { format!("{:.3}", om / ot) } else { String::new() });
        c.push(format!("{:.1}", j.v[kk]));
        c.push(if ot > 0.0 { format!("{:.3}", j.v[kk] / ot) } else { String::new() });
        c.push(format!("{om:.1}"));
        c.push(format!("{:.2}", om / 31.1035));
        for e in 0..isi.unsur.len() {
            for k in (0..kk).map(Some).chain([None]) {
                // gtExCsv: 4 desimal tanpa nol di ekor
                c.push(j.unsur(e, k).map_or(String::new(), |v| crate::js::to_fixed(v, 4).parse::<f64>().map_or(String::new(), |v| v.to_string())));
            }
        }
        l.push(c.join(","));
    };
    let baris = |lab: &[&str; N], j: &Jumlah, l: &mut Vec<String>| {
        satu(lab, "Semua", j, l);
        if j.ore() + j.t[j.k()] > 0.0 {
            isi.kat.iter().zip(&j.kat).for_each(|(n, j)| satu(lab, n, j, l));
        }
    };
    for (lab, j) in rows {
        baris(lab, j, &mut l);
    }
    baris(&total.0, total.1, &mut l);
    l.push(String::new());
    l.push(q(keterangan));
    if !tujuan.is_empty() {
        l.push([q("Tujuan"), q("Jumlah"), q("Satuan")].join(","));
        l.extend(tujuan.iter().map(|(d, v, s)| format!("{},{v:.1},{s}", q(d))));
    }
    format!("\u{feff}{}", l.join("\r\n"))
}

// ---------------------------------------------------------------- grade × tonase per periode (jadwal)

/// Grade × tonase per periode dari blok tambang hasil cadangan: `alok[p]` = (indeks blok di `blok`, fraksi volume) yang digali
/// di periode p (`PeriodeHasil::frac` jadwal otomatis; blok bisa digali sebagian di beberapa periode). Ton per kelas & logam
/// dari blok × fraksi; waste = ton waste (termasuk galian tanpa blok) dan BCM. Hasil: (per periode, belum tergali, total).
pub fn per_periode(blok: &[crate::cadangan::BlokCadangan], k: usize, alok: &[Vec<(usize, f64)>]) -> (Vec<Jumlah>, Jumlah, Jumlah) {
    let tambah = |j: &mut Jumlah, o: &crate::cadangan::BlokCadangan, f: f64| {
        for c in 0..k {
            j.t[c] += o.t[c] * f;
            j.gt[c] += o.gt[c] * f;
        }
        j.t[k] += o.waste * f;
        j.v[k] += o.wv * f;
    };
    let mut gali = vec![0f64; blok.len()];
    let mut rows = Vec::with_capacity(alok.len());
    for a in alok {
        let mut j = Jumlah::baru(k);
        for &(i, f) in a {
            if let Some(o) = blok.get(i) {
                tambah(&mut j, o, f);
                gali[i] += f;
            }
        }
        rows.push(j);
    }
    let (mut sisa, mut total) = (Jumlah::baru(k), Jumlah::baru(k));
    for (o, g) in blok.iter().zip(&gali) {
        tambah(&mut total, o, 1.0);
        if 1.0 - g > 1e-6 {
            tambah(&mut sisa, o, 1.0 - g);
        }
    }
    (rows, sisa, total)
}

// ---------------------------------------------------------------- ringkasan otomatis per desain (a46)

impl From<&crate::tin_pit::Grid> for Raster {
    fn from(g: &crate::tin_pit::Grid) -> Raster {
        Raster { x0: g.x0, y0: g.y0, cell: g.cell, nx: g.nx, ny: g.ny, z: g.z.clone() }
    }
}

/// `agSum`: satu baris ringkasan grade × tonnage sebuah desain
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RingkasDesain {
    pub ore: f64,
    pub kadar: f64,
    /// waste ton dan BCM
    pub waste_t: f64,
    pub waste: f64,
    /// ruang galian di luar block model (BCM)
    pub luar: f64,
    pub sr: Option<f64>,
    pub oz: f64,
    pub n: usize,
}

impl RingkasDesain {
    pub fn baru(h: &HasilLaporan, k: usize) -> RingkasDesain {
        let t = agregasi(h, k).total;
        RingkasDesain { ore: t.ore(), kadar: t.kadar().unwrap_or(0.0), waste_t: t.t[k], waste: t.waste(), luar: h.unc, sr: t.sr(), oz: t.logam() / 31.1035, n: h.n_in }
    }
    /// angka berubah cukup besar untuk diberitahukan
    pub fn beda(&self, o: &RingkasDesain) -> bool {
        [(self.ore, o.ore), (self.waste_t, o.waste_t), (self.waste, o.waste)].iter().any(|(a, b)| (a - b).abs() > 0.5)
    }
}

/// Ringkasan seluruh desain hasil *Buat pit* / Staging / Edit pit (tanpa batas poligon).
pub fn ringkas_pit(m: &ModelBlok, topo: Permukaan, p: &crate::permukaan_pit::Permukaan, a: &Aturan, hb: f64) -> Result<RingkasDesain, String> {
    let (r, q) = (Raster::from(&p.g), &p.tin);
    let tin = crate::tin::tinz_tri(&q.x, &q.y, &q.z, &q.t);
    ringkas_desain(m, topo, Permukaan { raster: &r, tin: tin.as_ref() }, a, hb)
}

pub fn ringkas_desain(m: &ModelBlok, topo: Permukaan, des: Permukaan, a: &Aturan, hb: f64) -> Result<RingkasDesain, String> {
    let h = laporan_desain(m, topo, des, a, &OpsiLaporan { hb, presisi: true, ..Default::default() })?;
    Ok(RingkasDesain::baru(&h, a.kelas.len()))
}
