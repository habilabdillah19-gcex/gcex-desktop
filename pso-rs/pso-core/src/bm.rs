//! Pembangun block model (`bangunBM` pada mesin HTML): subcell di dalam solid + IDW per solid (batas keras),
//! block model konseptual dari bor (`domainKonsep`) dan vein konseptual dari intercept (`domainVein`).
use crate::model::Grid;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
pub struct SolidBm {
    #[serde(default)]
    pub nama: String,
    pub v: Vec<f64>,
    pub t: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Konsep {
    pub cutoff: f64,
    pub radius: f64,
    pub min_s: f64,
    pub k: f64,
    pub pangkat: f64,
}

/// Satu domain: solid-solidnya + sampel [x,y,z,kadar,...]; `konsep` = domain KBM tanpa solid.
#[derive(Debug, Clone, Deserialize)]
pub struct DomBm {
    pub nama: String,
    #[serde(default)]
    pub solids: Vec<SolidBm>,
    pub sampel: Vec<f64>,
    pub konsep: Option<Konsep>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VeinPar {
    pub garis: Vec<[f64; 2]>,
    pub lebar: f64,
    pub cutoff: f64,
    pub luar_wf: bool,
    pub mmw: f64,
    pub top: f64,
    pub tmin: f64,
    pub tmaks: f64,
    pub bin: f64,
    pub radius: f64,
    pub k: f64,
    pub min_s: f64,
    pub pangkat: f64,
    /// 7 nilai per intercept: x, y, z, kadar, panjang, dir_x, dir_y.
    pub intercept: Vec<f64>,
    #[serde(default)]
    pub semua_solid: Vec<SolidBm>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EPar {
    pub nsub: f64,
    pub pangkat: f64,
    pub k: f64,
    pub radius: f64,
    pub min_s: f64,
    pub cap_pct: f64,
    pub vein: Option<VeinPar>,
}

#[derive(Debug, Clone, Default)]
pub struct Lap {
    pub nama: String,
    pub subcell: f64,
    pub vol: f64,
    pub sampel: f64,
    pub rata: f64,
    pub cap: f64,
    pub tidak: f64,
}

#[derive(Debug, Clone)]
pub struct DomHasil {
    pub nama: String,
    pub frac: Vec<f32>,
    pub grade: Vec<f32>,
    pub lap: Vec<Lap>,
    pub info: Option<String>,
}

// ---------- indeks (y,z) segitiga dan perpotongan sinar sejajar sumbu X ----------
pub struct IndeksYz {
    tri: Vec<f64>,
    sel: Vec<Vec<u32>>,
    y0: f64,
    z0: f64,
    cy: f64,
    cz: f64,
    ny: i64,
    nz: i64,
    gy: f64,
    gz: f64,
}

fn atau1(v: f64) -> f64 {
    if v == 0.0 || v.is_nan() { 1.0 } else { v }
}

pub fn indeks_yz(v: &[f64], t: &[u32]) -> IndeksYz {
    let nt = t.len() / 3;
    let mut tri = vec![0.0; nt * 9];
    for ti in 0..nt {
        for c in 0..3 {
            let a = t[ti * 3 + c] as usize * 3;
            for k in 0..3 {
                tri[ti * 9 + c * 3 + k] = v[a + k];
            }
        }
    }
    let (mut y0, mut y1, mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for i in (0..v.len()).step_by(3) {
        y0 = y0.min(v[i + 1]);
        y1 = y1.max(v[i + 1]);
        z0 = z0.min(v[i + 2]);
        z1 = z1.max(v[i + 2]);
    }
    let ny = (((nt as f64).sqrt().ceil()).min(256.0)).max(1.0) as i64;
    let nz = ny;
    let cy = atau1((y1 - y0) / ny as f64);
    let cz = atau1((z1 - z0) / nz as f64);
    let mut sel: Vec<Vec<u32>> = vec![Vec::new(); (ny * nz) as usize];
    for ti in 0..nt {
        let o = ti * 9;
        let a0 = tri[o + 1].min(tri[o + 4]).min(tri[o + 7]);
        let a1 = tri[o + 1].max(tri[o + 4]).max(tri[o + 7]);
        let b0 = tri[o + 2].min(tri[o + 5]).min(tri[o + 8]);
        let b1 = tri[o + 2].max(tri[o + 5]).max(tri[o + 8]);
        let i0 = (((a0 - y0) / cy).floor() as i64).max(0);
        let i1 = (((a1 - y0) / cy).floor() as i64).min(ny - 1);
        let j0 = (((b0 - z0) / cz).floor() as i64).max(0);
        let j1 = (((b1 - z0) / cz).floor() as i64).min(nz - 1);
        for j in j0..=j1 {
            for i in i0..=i1 {
                sel[(i + ny * j) as usize].push(ti as u32);
            }
        }
    }
    IndeksYz { tri, sel, y0, z0, cy, cz, ny, nz, gy: 1.37e-7 * (cy + cz), gz: 2.71e-7 * (cy + cz) }
}

/// Koordinat x tempat garis sejajar sumbu X di (y,z) menembus permukaan solid (terurut).
pub fn silang(ix: &IndeksYz, y: f64, z: f64) -> Vec<f64> {
    let (y, z) = (y + ix.gy, z + ix.gz);
    let i = ((y - ix.y0) / ix.cy).floor() as i64;
    let j = ((z - ix.z0) / ix.cz).floor() as i64;
    let mut out = Vec::new();
    if i < 0 || j < 0 || i >= ix.ny || j >= ix.nz {
        return out;
    }
    let tr = &ix.tri;
    for &t in &ix.sel[(i + ix.ny * j) as usize] {
        let o = t as usize * 9;
        let (ay, az, by, bz, cy, cz) = (tr[o + 1], tr[o + 2], tr[o + 4], tr[o + 5], tr[o + 7], tr[o + 8]);
        let d = (by - ay) * (cz - az) - (cy - ay) * (bz - az);
        if d.abs() < 1e-12 {
            continue;
        }
        let u = ((y - ay) * (cz - az) - (cy - ay) * (z - az)) / d;
        let v = ((by - ay) * (z - az) - (y - ay) * (bz - az)) / d;
        if u < 0.0 || v < 0.0 || u + v > 1.0 {
            continue;
        }
        out.push(tr[o] + u * (tr[o + 3] - tr[o]) + v * (tr[o + 6] - tr[o]));
    }
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

fn batas(v: &[f64]) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for i in (0..v.len()).step_by(3) {
        for k in 0..3 {
            lo[k] = lo[k].min(v[i + k]);
            hi[k] = hi[k].max(v[i + k]);
        }
    }
    (lo, hi)
}

fn persentil_cap(au: &[f64], cap_pct: f64) -> f64 {
    if au.is_empty() { 0.0 } else { au[(au.len() - 1).min((cap_pct / 100.0 * (au.len() - 1) as f64 + 1e-9).floor() as usize)] }
}

/// IDW dari kandidat (jarak² , kadar) — K terdekat, bobot 1/max(d,1)^pangkat. NaN bila < minS.
fn idw_dari(dd: &[f64], gg: &[f64], k: usize, min_s: usize, pw: f64) -> f64 {
    if dd.len() < min_s {
        return f64::NAN;
    }
    let mut idx: Vec<usize> = (0..dd.len()).collect();
    if idx.len() > k {
        idx.sort_by(|&i, &j| dd[i].partial_cmp(&dd[j]).unwrap());
        idx.truncate(k);
    }
    let (mut sw, mut sg) = (0.0, 0.0);
    for i in idx {
        let wt = 1.0 / dd[i].sqrt().max(1.0).powf(pw);
        sw += wt;
        sg += wt * gg[i];
    }
    sg / sw
}

fn tambah_f32(a: &mut f32, v: f64) {
    *a = (*a as f64 + v) as f32;
}

fn selesai(frac: &mut [f32], gs: &[f32]) -> Vec<f32> {
    let mut grade = vec![0f32; frac.len()];
    for q in 0..frac.len() {
        if frac[q] > 0.0 {
            grade[q] = (gs[q] as f64 / frac[q] as f64) as f32;
            if frac[q] > 1.0 {
                frac[q] = 1.0;
            }
        }
    }
    grade
}

pub fn bangun_bm(g: &Grid, doms: &[DomBm], e: &EPar, progres: &dyn Fn(&str, f64)) -> Vec<DomHasil> {
    let (nx, ny, nz, dx, dy, dz, x0, y0, z0) = (g.nx, g.ny, g.nz, g.dx, g.dy, g.dz, g.x0, g.y0, g.z0);
    let n = nx * ny * nz;
    let ns = (e.nsub.round() as i64).max(1);
    let (sx, sy, sz) = (dx / ns as f64, dy / ns as f64, dz / ns as f64);
    let w = 1.0 / (ns * ns * ns) as f64;
    let (r, r2) = (e.radius, e.radius * e.radius);
    let k = (e.k.round() as i64).max(1) as usize;
    let min_s = (e.min_s.round() as i64).max(1) as usize;
    let pw = e.pangkat;
    let jumlah_solid: usize = doms.iter().map(|d| d.solids.len()).sum();
    let mut ke = 0usize;
    let mut hasil = Vec::new();
    for d in doms {
        if let Some(c) = &d.konsep {
            hasil.push(domain_konsep(g, d, c, e, progres));
            continue;
        }
        let mut frac = vec![0f32; n];
        let mut gs = vec![0f32; n];
        let mut lap = Vec::new();
        let s = &d.sampel;
        let n_s = s.len() / 4;
        for sol in &d.solids {
            ke += 1;
            progres(&format!("{} {} ({}/{})", d.nama, sol.nama, ke, jumlah_solid), (ke - 1) as f64 / jumlah_solid as f64);
            let (lo, hi) = batas(&sol.v);
            let ix = indeks_yz(&sol.v, &sol.t);
            let mut pil: Vec<usize> = Vec::new();
            for q in 0..n_s {
                let (x, y, z) = (s[q * 4], s[q * 4 + 1], s[q * 4 + 2]);
                if x < lo[0] - 1.0 || x > hi[0] + 1.0 || y < lo[1] - 1.0 || y > hi[1] + 1.0 || z < lo[2] - 1.0 || z > hi[2] + 1.0 {
                    continue;
                }
                let c = silang(&ix, y, z).iter().filter(|&&v| v < x).count();
                if c % 2 == 1 {
                    pil.push(q);
                }
            }
            let mut au: Vec<f64> = pil.iter().map(|&q| s[q * 4 + 3]).collect();
            au.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let cap = persentil_cap(&au, e.cap_pct);
            let rata = if au.is_empty() { 0.0 } else { au.iter().sum::<f64>() / au.len() as f64 };
            let hx = ((hi[0] - lo[0] + 2.0 * r) / r).ceil() as i64 + 1;
            let hy = ((hi[1] - lo[1] + 2.0 * r) / r).ceil() as i64 + 1;
            let hz = ((hi[2] - lo[2] + 2.0 * r) / r).ceil() as i64 + 1;
            let kunci = |a: i64, b: i64, c: i64| a + hx * (b + hy * c);
            let mut h: HashMap<i64, Vec<usize>> = HashMap::new();
            for &q in &pil {
                let a = ((s[q * 4] - lo[0] + r) / r).floor() as i64;
                let b = ((s[q * 4 + 1] - lo[1] + r) / r).floor() as i64;
                let c = ((s[q * 4 + 2] - lo[2] + r) / r).floor() as i64;
                h.entry(kunci(a, b, c)).or_default().push(q);
            }
            let (mut dd, mut gg) = (Vec::new(), Vec::new());
            let mut idw = |x: f64, y: f64, z: f64| -> f64 {
                dd.clear();
                gg.clear();
                let a = ((x - lo[0] + r) / r).floor() as i64;
                let b = ((y - lo[1] + r) / r).floor() as i64;
                let c = ((z - lo[2] + r) / r).floor() as i64;
                for cc in c - 1..=c + 1 {
                    for bb in b - 1..=b + 1 {
                        for aa in a - 1..=a + 1 {
                            if aa < 0 || bb < 0 || cc < 0 || aa >= hx || bb >= hy || cc >= hz {
                                continue;
                            }
                            let Some(l) = h.get(&kunci(aa, bb, cc)) else { continue };
                            for &q in l {
                                let (ex, ey, ez) = (s[q * 4] - x, s[q * 4 + 1] - y, s[q * 4 + 2] - z);
                                let d2 = ex * ex + ey * ey + ez * ez;
                                if d2 < r2 {
                                    dd.push(d2);
                                    gg.push(s[q * 4 + 3].min(cap));
                                }
                            }
                        }
                    }
                }
                idw_dari(&dd, &gg, k, min_s, pw)
            };
            let a0 = (((lo[0] - x0) / sx - 0.5).ceil() as i64).max(0);
            let a1 = (((hi[0] - x0) / sx - 0.5).floor() as i64).min(nx as i64 * ns - 1);
            let b0 = (((lo[1] - y0) / sy - 0.5).ceil() as i64).max(0);
            let b1 = (((hi[1] - y0) / sy - 0.5).floor() as i64).min(ny as i64 * ns - 1);
            let c0 = (((lo[2] - z0) / sz - 0.5).ceil() as i64).max(0);
            let c1 = (((hi[2] - z0) / sz - 0.5).floor() as i64).min(nz as i64 * ns - 1);
            let (mut nsub, mut nest) = (0usize, 0usize);
            for c in c0..=c1 {
                if (c - c0) % 20 == 0 {
                    progres(&format!("{} {} ({}/{})", d.nama, sol.nama, ke, jumlah_solid), (ke - 1) as f64 / jumlah_solid as f64 + (c - c0) as f64 / (c1 - c0 + 1).max(1) as f64 / jumlah_solid as f64);
                }
                let z = z0 + (c as f64 + 0.5) * sz;
                let kk = c / ns;
                for b in b0..=b1 {
                    let y = y0 + (b as f64 + 0.5) * sy;
                    let xs = silang(&ix, y, z);
                    if xs.len() < 2 {
                        continue;
                    }
                    let j = b / ns;
                    let mut m = 0;
                    while m + 1 < xs.len() {
                        let aa = a0.max(((xs[m] - x0) / sx - 0.5).ceil() as i64);
                        let ab = a1.min(((xs[m + 1] - x0) / sx - 0.5).floor() as i64);
                        let mut a = aa;
                        while a <= ab {
                            let x = x0 + (a as f64 + 0.5) * sx;
                            nsub += 1;
                            let gv = if !pil.is_empty() { idw(x, y, z) } else { f64::NAN };
                            if !gv.is_nan() {
                                let q = (a / ns) as usize + nx * (j as usize + ny * kk as usize);
                                tambah_f32(&mut frac[q], w);
                                tambah_f32(&mut gs[q], gv * w);
                                nest += 1;
                            }
                            a += 1;
                        }
                        m += 2;
                    }
                }
            }
            lap.push(Lap { nama: sol.nama.clone(), subcell: nsub as f64, vol: nsub as f64 * sx * sy * sz, sampel: pil.len() as f64, rata, cap,
                tidak: if nsub > 0 { 1.0 - nest as f64 / nsub as f64 } else { 0.0 } });
        }
        let grade = selesai(&mut frac, &gs);
        hasil.push(DomHasil { nama: d.nama.clone(), frac, grade, lap, info: None });
    }
    if let Some(v) = &e.vein {
        hasil.push(domain_vein(g, v, progres));
    }
    hasil
}

/// Block model konseptual: selubung bijih dari sampel bor saja.
fn domain_konsep(g: &Grid, d: &DomBm, c: &Konsep, e: &EPar, progres: &dyn Fn(&str, f64)) -> DomHasil {
    let (nx, ny, nz, dx, dy, dz, x0, y0, z0) = (g.nx, g.ny, g.nz, g.dx, g.dy, g.dz, g.x0, g.y0, g.z0);
    let n = nx * ny * nz;
    let ns = (e.nsub.round() as i64).max(1);
    let (sx, sy, sz) = (dx / ns as f64, dy / ns as f64, dz / ns as f64);
    let w = 1.0 / (ns * ns * ns) as f64;
    let (r, r2) = (c.radius, c.radius * c.radius);
    let k = (c.k.round() as i64).max(1) as usize;
    let min_s = (c.min_s.round() as i64).max(1) as usize;
    let s = &d.sampel;
    let n_s = s.len() / 4;
    progres("Block model konseptual dari bor", 0.05);
    let mut au: Vec<f64> = (0..n_s).map(|q| s[q * 4 + 3]).collect();
    au.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let cap = persentil_cap(&au, e.cap_pct);
    let rata = if au.is_empty() { 0.0 } else { au.iter().sum::<f64>() / au.len() as f64 };
    let (bx0, by0, bz0) = (x0 - r, y0 - r, z0 - r);
    let hx = ((nx as f64 * dx + 2.0 * r) / r).ceil() as i64 + 3;
    let hy = ((ny as f64 * dy + 2.0 * r) / r).ceil() as i64 + 3;
    let hz = ((nz as f64 * dz + 2.0 * r) / r).ceil() as i64 + 3;
    let kunci = |a: i64, b: i64, cc: i64| a + hx * (b + hy * cc);
    let mut h: HashMap<i64, Vec<usize>> = HashMap::new();
    let mut cand = vec![0u8; n];
    let mut n_terpakai = 0usize;
    for q in 0..n_s {
        let (x, y, z) = (s[q * 4], s[q * 4 + 1], s[q * 4 + 2]);
        let a = ((x - bx0) / r).floor() as i64;
        let b = ((y - by0) / r).floor() as i64;
        let cc = ((z - bz0) / r).floor() as i64;
        if a < 0 || b < 0 || cc < 0 || a >= hx || b >= hy || cc >= hz {
            continue;
        }
        n_terpakai += 1;
        h.entry(kunci(a, b, cc)).or_default().push(q);
        let i0 = (((x - r - x0) / dx).floor() as i64).max(0);
        let i1 = (((x + r - x0) / dx).floor() as i64).min(nx as i64 - 1);
        let j0 = (((y - r - y0) / dy).floor() as i64).max(0);
        let j1 = (((y + r - y0) / dy).floor() as i64).min(ny as i64 - 1);
        let k0 = (((z - r - z0) / dz).floor() as i64).max(0);
        let k1 = (((z + r - z0) / dz).floor() as i64).min(nz as i64 - 1);
        for kk in k0..=k1 {
            for j in j0..=j1 {
                for i in i0..=i1 {
                    cand[i as usize + nx * (j as usize + ny * kk as usize)] = 1;
                }
            }
        }
    }
    let (mut dd, mut gg) = (Vec::new(), Vec::new());
    let mut idw = |x: f64, y: f64, z: f64| -> f64 {
        dd.clear();
        gg.clear();
        let a = ((x - bx0) / r).floor() as i64;
        let b = ((y - by0) / r).floor() as i64;
        let cc = ((z - bz0) / r).floor() as i64;
        for c3 in cc - 1..=cc + 1 {
            for b3 in b - 1..=b + 1 {
                for a3 in a - 1..=a + 1 {
                    if a3 < 0 || b3 < 0 || c3 < 0 || a3 >= hx || b3 >= hy || c3 >= hz {
                        continue;
                    }
                    let Some(l) = h.get(&kunci(a3, b3, c3)) else { continue };
                    for &q in l {
                        let (ex, ey, ez) = (s[q * 4] - x, s[q * 4 + 1] - y, s[q * 4 + 2] - z);
                        let d2 = ex * ex + ey * ey + ez * ez;
                        if d2 < r2 {
                            dd.push(d2);
                            gg.push(s[q * 4 + 3].min(cap));
                        }
                    }
                }
            }
        }
        idw_dari(&dd, &gg, k, min_s, c.pangkat)
    };
    let mut frac = vec![0f32; n];
    let mut gs = vec![0f32; n];
    let (mut nsub, mut nsel) = (0usize, 0usize);
    for kz in 0..nz {
        if kz % 4 == 0 {
            progres("Block model konseptual dari bor", 0.05 + 0.9 * kz as f64 / nz as f64);
        }
        for j in 0..ny {
            for i in 0..nx {
                let q = i + nx * (j + ny * kz);
                if cand[q] == 0 {
                    continue;
                }
                for c3 in 0..ns {
                    for b3 in 0..ns {
                        for a3 in 0..ns {
                            nsub += 1;
                            let gv = idw(x0 + ((i as i64 * ns + a3) as f64 + 0.5) * sx, y0 + ((j as i64 * ns + b3) as f64 + 0.5) * sy, z0 + ((kz as i64 * ns + c3) as f64 + 0.5) * sz);
                            if !(gv >= c.cutoff) {
                                continue;
                            }
                            tambah_f32(&mut frac[q], w);
                            tambah_f32(&mut gs[q], gv * w);
                            nsel += 1;
                        }
                    }
                }
            }
        }
    }
    let grade = selesai(&mut frac, &gs);
    DomHasil {
        nama: "KBM".into(), frac, grade, info: None,
        lap: vec![Lap { nama: "selubung".into(), subcell: nsub as f64, vol: nsel as f64 * sx * sy * sz, sampel: n_terpakai as f64, rata, cap,
            tidak: if nsub > 0 { 1.0 - nsel as f64 / nsub as f64 } else { 0.0 } }],
    }
}

/// Format angka bulat gaya id-ID (titik pemisah ribuan), seperti `fmtA` di mesin HTML.
pub fn fmt_a(v: f64) -> String {
    let r = v.round();
    let s = format!("{}", r.abs() as u64);
    let mut o = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push('.');
        }
        o.push(ch);
    }
    if r < 0.0 { format!("-{o}") } else { o }
}

struct Proy {
    d: f64,
    s: f64,
    off: f64,
    tx: f64,
    ty: f64,
    luar: bool,
}

/// Vein konseptual dari intercept.
fn domain_vein(g: &Grid, c: &VeinPar, progres: &dyn Fn(&str, f64)) -> DomHasil {
    progres("Vein konseptual dari intercept", 0.97);
    let (nx, ny, nz, dx, dy, dz, x0, y0, z0) = (g.nx, g.ny, g.nz, g.dx, g.dy, g.dz, g.x0, g.y0, g.z0);
    let n = nx * ny * nz;
    let bsz = dx.min(dy);
    let sv = &c.intercept;
    let ni = sv.len() / 7;
    let mut dalam_wf = vec![0u8; ni];
    if c.luar_wf {
        for sol in &c.semua_solid {
            let (lo, hi) = batas(&sol.v);
            let ix = indeks_yz(&sol.v, &sol.t);
            for q in 0..ni {
                if dalam_wf[q] != 0 {
                    continue;
                }
                let (x, y, z) = (sv[q * 7], sv[q * 7 + 1], sv[q * 7 + 2]);
                if x < lo[0] || x > hi[0] || y < lo[1] || y > hi[1] || z < lo[2] || z > hi[2] {
                    continue;
                }
                let k = silang(&ix, y, z).iter().filter(|&&v| v < x).count();
                if k % 2 == 1 {
                    dalam_wf[q] = 1;
                }
            }
        }
    }
    let pg = &c.garis;
    let mut cum = vec![0.0f64];
    for i in 1..pg.len() {
        let l = (pg[i][0] - pg[i - 1][0]).hypot(pg[i][1] - pg[i - 1][1]);
        cum.push(cum[i - 1] + l);
    }
    let ltot = *cum.last().unwrap();
    let proyeksi = |x: f64, y: f64| -> Option<Proy> {
        let mut best: Option<Proy> = None;
        for i in 1..pg.len() {
            let (ax, ay) = (pg[i - 1][0], pg[i - 1][1]);
            let (vx, vy) = (pg[i][0] - ax, pg[i][1] - ay);
            let l2 = { let v = vx * vx + vy * vy; if v == 0.0 { 1.0 } else { v } };
            let t = ((x - ax) * vx + (y - ay) * vy) / l2;
            let tc = t.max(0.0).min(1.0);
            let (px, py) = (ax + tc * vx, ay + tc * vy);
            let d = (x - px).hypot(y - py);
            if best.as_ref().is_none_or(|b| d < b.d) {
                let l = l2.sqrt();
                let (tx, ty) = (vx / l, vy / l);
                best = Some(Proy { d, s: cum[i - 1] + tc * l, off: (x - ax) * (-ty) + (y - ay) * tx, tx, ty, luar: (i == 1 && t < 0.0) || (i == pg.len() - 1 && t > 1.0) });
            }
        }
        best
    };
    let titik_di = |s: f64| -> (f64, f64, f64, f64) {
        let s = s.max(0.0).min(ltot);
        let mut i = 1;
        while i < pg.len() - 1 && cum[i] < s {
            i += 1;
        }
        let l = { let v = cum[i] - cum[i - 1]; if v == 0.0 { 1.0 } else { v } };
        let t = (s - cum[i - 1]) / l;
        let (tx, ty) = ((pg[i][0] - pg[i - 1][0]) / l, (pg[i][1] - pg[i - 1][1]) / l);
        (pg[i - 1][0] + t * (pg[i][0] - pg[i - 1][0]), pg[i - 1][1] + t * (pg[i][1] - pg[i - 1][1]), -ty, tx)
    };
    struct Pil { s: f64, z: f64, g: f64, tt: f64, off: f64 }
    let mut pil: Vec<Pil> = Vec::new();
    for q in 0..ni {
        if dalam_wf[q] != 0 || sv[q * 7 + 3] < c.cutoff {
            continue;
        }
        let Some(pr) = proyeksi(sv[q * 7], sv[q * 7 + 1]) else { continue };
        if pr.luar || pr.off.abs() > c.lebar {
            continue;
        }
        let (nhx, nhy) = (pr.ty, -pr.tx);
        let tt = c.tmaks.min(c.tmin.max(sv[q * 7 + 4] * (sv[q * 7 + 5] * nhx + sv[q * 7 + 6] * nhy).abs()));
        pil.push(Pil { s: pr.s, z: sv[q * 7 + 2], g: sv[q * 7 + 3], tt, off: pr.off });
    }
    // panjang interval L per intercept dipertahankan terpisah (bobot trace)
    let mut lens: Vec<f64> = Vec::new();
    for q in 0..ni {
        if dalam_wf[q] != 0 || sv[q * 7 + 3] < c.cutoff { continue; }
        let Some(pr) = proyeksi(sv[q * 7], sv[q * 7 + 1]) else { continue };
        if pr.luar || pr.off.abs() > c.lebar { continue; }
        lens.push(sv[q * 7 + 4]);
    }
    let mut frac = vec![0f32; n];
    let mut grade = vec![0f32; n];
    let min_s = f64::max(1.0, c.min_s);
    if (pil.len() as f64) < min_s {
        return DomHasil { nama: "Vein".into(), frac, grade, lap: vec![], info: Some(format!("Vein konseptual: hanya {} intercept di koridor (di luar wireframe, ≥ cut-off); domain kosong.", pil.len())) };
    }
    let mut bins: HashMap<u64, (f64, f64)> = HashMap::new();
    for (t, &l) in pil.iter().zip(&lens) {
        let b = (t.s / c.bin).floor() * c.bin + c.bin / 2.0;
        let o = bins.entry(b.to_bits()).or_insert((0.0, 0.0));
        o.0 += l * t.g;
        o.1 += l * t.g * t.off;
    }
    let mut bs: Vec<f64> = bins.keys().map(|&k| f64::from_bits(k)).collect();
    bs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let off0: Vec<f64> = bs.iter().map(|b| { let o = bins[&b.to_bits()]; o.1 / o.0 }).collect();
    let off: Vec<f64> = (0..off0.len()).map(|i| {
        let (mut a, mut m) = (0.0, 0.0);
        for j in i as i64 - 1..=i as i64 + 1 {
            if j >= 0 && (j as usize) < off0.len() { a += off0[j as usize]; m += 1.0; }
        }
        a / m
    }).collect();
    let off_di = |s: f64| -> f64 {
        if s <= bs[0] { return off[0]; }
        if s >= bs[bs.len() - 1] { return off[off.len() - 1]; }
        let mut i = 1;
        while bs[i] < s { i += 1; }
        let t = (s - bs[i - 1]) / (bs[i] - bs[i - 1]);
        off[i - 1] + t * (off[i] - off[i - 1])
    };
    let r2 = c.radius * c.radius;
    let kk = (c.k.round() as i64).max(1) as usize;
    let (mut nb, mut vol_ore, mut sg) = (0usize, 0.0f64, 0.0f64);
    let langkah = bsz / 2.0;
    let mut s = (bs[0] - c.bin / 2.0).max(0.0);
    while s <= ltot.min(bs[bs.len() - 1] + c.bin / 2.0) {
        let (tx_, ty_, nxx, nyy) = titik_di(s);
        let o = off_di(s);
        let (x, y) = (tx_ + o * nxx, ty_ + o * nyy);
        let (i, j) = (((x - x0) / dx).floor() as i64, ((y - y0) / dy).floor() as i64);
        if i >= 0 && j >= 0 && (i as usize) < nx && (j as usize) < ny {
            for k in 0..nz {
                let z = z0 + (k as f64 + 0.5) * dz;
                let mut cand: Vec<(f64, usize)> = Vec::new();
                for (pi, p) in pil.iter().enumerate() {
                    let (ds, dzz) = (p.s - s, p.z - z);
                    let d2 = ds * ds + dzz * dzz;
                    if d2 < r2 { cand.push((d2, pi)); }
                }
                if (cand.len() as f64) < min_s { continue; }
                cand.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                cand.truncate(kk);
                let (mut sw, mut gw, mut tw) = (0.0, 0.0, 0.0);
                for (d2, pi) in &cand {
                    let p = &pil[*pi];
                    let wt = 1.0 / d2.sqrt().max(2.0).powf(c.pangkat);
                    sw += wt;
                    gw += wt * p.g.min(c.top);
                    tw += wt * p.tt;
                }
                let (gv, th) = (gw / sw, tw / sw);
                let wm = th.max(c.mmw);
                let f = (wm / bsz).min(1.0);
                let q = i as usize + nx * (j as usize + ny * k);
                if f > frac[q] as f64 {
                    if frac[q] == 0.0 { nb += 1; }
                    frac[q] = f as f32;
                    grade[q] = (gv * th / wm) as f32;
                }
            }
        }
        s += langkah;
    }
    for q in 0..n {
        if frac[q] > 0.0 {
            vol_ore += frac[q] as f64 * dx * dy * dz;
            sg += frac[q] as f64 * grade[q] as f64;
        }
    }
    let fs: f64 = frac.iter().fold(0.0f64, |a, &b| a + b as f64);
    let info = format!("Vein konseptual: {} intercept di koridor, {} blok, volume lebar ore {} m³, kadar terdilusi rata-rata {}.", pil.len(), fmt_a(nb as f64), fmt_a(vol_ore), if fs != 0.0 { format!("{:.2}", sg / fs) } else { "0".into() });
    DomHasil { nama: "Vein".into(), frac, grade, lap: vec![], info: Some(info) }
}
