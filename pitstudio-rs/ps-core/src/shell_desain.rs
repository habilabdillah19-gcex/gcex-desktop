//! Shell → desain mode Push Back / Perdalam — port a99c `pshDesign` + `pshEval` (Pit Studio HTML 0.1.39):
//! 1. lantai shell di bawah lantai pit → Perdalam ke RL bench terdekat (zona sump = jejak shell bila tidak menutup ≥ 80 % lantai);
//! 2. blok shell yang belum tergali → jarak lateral ke kolom tergali pada level sama; Push Back di zona dinding shell dengan jarak
//!    persentil 50 / 70 / 85 / 95, dipilih yang nilai desainnya terbesar.
//! Komponen mesin (runDeepen + sump, runResize + zona, kisi shell) diuji paritas masing-masing; perekat ini mengikuti JS baris demi baris.

use crate::clipper::{ClipType, Paths};
use crate::desain::bangkit::Mesin;
use crate::desain::edit::{HasilEdit, ed_floor};
use crate::desain::klip::{self, c_area};
use crate::desain::kt::KtM;
use crate::desain::{Konteks, Opsi};
use crate::pit_final::{self, PitFinal};
use crate::pitshell::{Isian, Kisi, NilaiA, Voxel, sel_poligon};
use serde_json::Value;

type P3 = [f64; 3];

/// `nf(v)`: bilangan bulat dengan pemisah ribuan titik (id-ID)
fn nf(x: f64, _d: usize) -> String {
    let r = klip::js_round(x);
    let neg = r < 0.0;
    let t = format!("{}", r.abs() as i64);
    let mut o = String::new();
    for (i, ch) in t.chars().enumerate() {
        if i > 0 && (t.len() - i) % 3 == 0 {
            o.push('.');
        }
        o.push(ch);
    }
    if neg { format!("-{o}") } else { o }
}

/// `pshEval(R,surf)`: tonase / nilai voxel calon (st = 1) di atas permukaan desain `surf`
pub fn psh_eval(v: &Voxel, g: &Kisi, p: &Isian, mk: Option<&[f64]>, surf: &dyn Fn(f64, f64) -> f64) -> NilaiA {
    let (nx, ny, nz, b) = (g.nx, g.ny, g.nz, g.b);
    let a = nx * ny;
    let rv = p.rec * p.price / 31.1035;
    let po = p.proc_ + p.mo;
    let mut zs = vec![0.0; a];
    for j in 0..ny {
        for i in 0..nx {
            zs[j * nx + i] = surf(g.x0 + (i as f64 + 0.5) * b, g.y0 + (j as f64 + 0.5) * b);
        }
    }
    let (mut ton, mut ore, mut met, mut wv, mut val) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for k in 0..nz {
        let zc = g.zb + (k as f64 + 0.5) * b;
        for c in 0..a {
            let q = k * a + c;
            if v.st[q] != 1 || !(zc > zs[c]) {
                continue;
            }
            ton += v.ton[q];
            ore += v.ore[q];
            met += v.met[q];
            wv += v.wv[q];
            let kq = mk.map_or(p.mine, |m| m[k]);
            val += v.met[q] * rv - v.ore[q] * po - v.ton[q] * kq;
        }
    }
    NilaiA { ton, ore, g: if ore > 0.0 { met / ore } else { 0.0 }, sr: if ore > 0.0 { wv / ore } else { f64::INFINITY }, val }
}

/// hasil shell → desain
pub struct HasilShellDesain {
    pub pf: PitFinal,
    pub pesan: Vec<String>,
    pub eval: NilaiA,
    /// (RL target, pakai zona sump)
    pub deep: Option<(f64, bool)>,
    /// (jarak terpilih, jumlah blok, jarak dicoba)
    pub push: Option<(f64, usize, Vec<f64>)>,
}

/// `pshDesign()` cara Push Back / Perdalam. `cur` = pit sekarang, `cells` = sel shell terpilih, `poly` = wilayah shell (cincin dunia),
/// `edzr` = jalan ke sump (Edit pit), `ktm` = catatan tali mulut jalan sesi.
#[allow(clippy::too_many_arguments)]
pub fn desain_push(
    pj: &Value,
    cur: &PitFinal,
    g: &Kisi,
    v: &Voxel,
    p: &Isian,
    mk: Option<&[f64]>,
    cells: &[usize],
    poly: &[Vec<[f64; 2]>],
    edzr: bool,
    ktm: &mut Vec<KtM>,
) -> Result<HasilShellDesain, String> {
    let k = Konteks::dari_pit(pj)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let kl = &m.kl;
    let (nx, ny, nz, b) = (g.nx, g.ny, g.nz, g.b);
    let h = b;
    let a = nx * ny;
    let mut msk = vec![false; a * nz];
    for &c in cells {
        msk[c] = true;
    }
    let mut msg: Vec<String> = Vec::new();
    let mut l: Vec<Vec<P3>> = cur.hasil.s.iter().map(|q| q.pts.clone()).collect();
    let mut base: Option<PitFinal> = None;
    let mut deep = None;
    // 1. pendalaman
    let kb = cells.iter().map(|&c| c / a).min().unwrap_or(usize::MAX);
    let zs = g.zb + kb as f64 * h;
    let s0 = m.old_s(&l);
    if let Some((fz, fl)) = ed_floor(&s0) {
        if zs < fz - h / 2.0 {
            let hb0 = m.prm_at(fz - 0.01).h;
            let hb = if hb0 == 0.0 || hb0.is_nan() { h } else { hb0 };
            let n = 1f64.max(klip::js_round((fz - zs) / hb));
            let zt = fz - n * hb;
            let kf = 0f64.max((nz as f64 - 1.0).min(((fz - h / 2.0 - g.zb) / h).floor())) as usize;
            let foot: Vec<(usize, usize)> = (0..a).filter(|&c| msk[kf * a + c]).map(|c| (c % nx, c / nx)).collect();
            let mut cc: Paths = Vec::new();
            for &i in &fl {
                let q = &s0[i];
                let r = vec![kl.to_c(&q.pts[..q.pts.len() - 1])];
                cc = if cc.is_empty() { r } else { kl.c_union(&cc, &r) };
            }
            let a_f: f64 = cc.iter().map(|r| c_area(r).abs()).sum();
            let sz = kl.c_bool(&sel_poligon(kl, g, &foot, b / 2.0), &cc, ClipType::Intersection);
            let a_s: f64 = sz.iter().map(|r| c_area(r).abs()).sum();
            let pakai = !foot.is_empty() && a_s < 0.8 * a_f;
            let (pf, e): (PitFinal, HasilEdit) = if pakai {
                let zona: Vec<Vec<[f64; 2]>> = sz.iter().map(|r| kl.ring_of(r)).collect();
                pit_final::perdalam_sump(pj, &l, zt, &zona, edzr, p.w)?
            } else {
                pit_final::perdalam(pj, &l, zt)?
            };
            deep = Some((zt, pakai));
            msg.push(if pakai {
                format!("Perdalam lantai RL {} → {} di jejak shell (sump {} m²).", klip::f1(fz), klip::f1(zt), nf(a_s, 0))
            } else {
                format!("Perdalam lantai RL {} → {} seluruh lantai.", klip::f1(fz), klip::f1(zt))
            });
            if e.zmin > zt + 0.5 {
                msg.push(format!("⚠ Pendalaman berhenti di RL {} (lantai / jalan tidak muat sampai RL {}).", klip::f1(e.zmin), klip::f1(zt)));
            }
            l = e.s.iter().map(|q| q.2.clone()).collect();
            base = Some(pf);
        }
    }
    // 2. pushback: blok shell yang belum tergali → jarak lateral ke kolom tergali pada level sama
    let bref: &PitFinal = base.as_ref().unwrap_or(cur);
    let mut zsf = vec![0.0; a];
    for j in 0..ny {
        for i in 0..nx {
            zsf[j * nx + i] = bref.surf_zf(g.x0 + (i as f64 + 0.5) * b, g.y0 + (j as f64 + 0.5) * b);
        }
    }
    let dug = |k: usize, c: usize| -> bool {
        let zc = g.zb + (k as f64 + 0.5) * h;
        zc > zsf[c] && zc < g.topo[c]
    };
    let rmax = (200.0 / b).ceil() as i64;
    let mut lat: Vec<(usize, usize)> = Vec::new();
    let mut dist: Vec<f64> = Vec::new();
    for k in 0..nz {
        let o = k * a;
        for j in 0..ny {
            for i in 0..nx {
                let c = j * nx + i;
                if !msk[o + c] || dug(k, c) {
                    continue;
                }
                lat.push((i, j));
                let mut bd = 1e9f64;
                let mut r = 1i64;
                while r <= rmax && (r as f64) < bd {
                    for dj in -r..=r {
                        for di in -r..=r {
                            if di.abs().max(dj.abs()) != r {
                                continue;
                            }
                            let (ii, jj) = (i as i64 + di, j as i64 + dj);
                            if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                                continue;
                            }
                            if dug(k, jj as usize * nx + ii as usize) {
                                let d = crate::tin::js_hypot(di as f64, dj as f64);
                                if d < bd {
                                    bd = d;
                                }
                            }
                        }
                    }
                    r += 1;
                }
                if bd < 1e9 {
                    dist.push(bd * b);
                }
            }
        }
    }
    let mut hasil_push: Option<(PitFinal, f64, usize, Vec<f64>)> = None;
    if dist.len() >= 3 {
        dist.sort_by(|x, y| x.partial_cmp(y).unwrap());
        let wil: Paths = poly.iter().map(|r| kl.to_c(r)).collect();
        let z: Paths = kl.c_bool(&sel_poligon(kl, g, &lat, b), &wil, ClipType::Intersection).into_iter().filter(|r| c_area(r).abs() > 1.0).collect();
        let pc = |q: f64| -> f64 {
            let i = ((dist.len() as f64 * q).floor() as usize).min(dist.len() - 1);
            2f64.max(klip::js_round(dist[i] - b / 2.0))
        };
        let mut cand: Vec<f64> = Vec::new();
        for q in [0.5, 0.7, 0.85, 0.95] {
            let x = pc(q);
            if !cand.contains(&x) {
                cand.push(x);
            }
        }
        if !z.is_empty() && cand.iter().any(|&x| x >= 2.0) {
            let zona: Vec<Vec<[f64; 2]>> = z.iter().map(|r| kl.ring_of(r)).collect();
            let mut terbaik: Option<(PitFinal, f64, f64)> = None;
            let mut coba: Vec<String> = Vec::new();
            for &x in &cand {
                let (pf, _) = pit_final::ubah_ukuran(pj, &l, true, x, Some(&zona), ktm)?;
                let ev = psh_eval(v, g, p, mk, &|e, n| pf.surf_zf(e, n));
                coba.push(format!("{} m → {} jt", nf(x, 0), crate::js::to_fixed(ev.val / 1e6, 1)));
                if terbaik.as_ref().is_none_or(|t| ev.val > t.2) {
                    terbaik = Some((pf, x, ev.val));
                }
            }
            let (pf, x, _) = terbaik.unwrap();
            msg.push(format!("Push Back {} m di zona dinding shell yang belum tergali ({} blok; dicoba {} USD).", nf(x, 0), nf(lat.len() as f64, 0), coba.join(", ")));
            hasil_push = Some((pf, x, lat.len(), cand.clone()));
        }
    }
    if hasil_push.is_none() && deep.is_none() {
        return Err("Shell terpilih tidak mengubah pit (tidak ada blok di luar pit eksisting).".into());
    }
    let (pf, push) = match hasil_push {
        Some((pf, x, n, c)) => (pf, Some((x, n, c))),
        None => (base.unwrap(), None),
    };
    let ev = psh_eval(v, g, p, mk, &|e, n| pf.surf_zf(e, n));
    Ok(HasilShellDesain { pf, pesan: msg, eval: ev, deep, push })
}

// ------------------------------------------------------------ kaji ulang pit final (a99c, a100)

/// `pshSudutRL(z)`: sudut keseluruhan antar-jalan dari geoteknik desain (aturan per RL & per bench ikut dihitung)
pub fn sudut_geo(k: &Konteks) -> impl Fn(f64) -> f64 + use<> {
    // satu nilai per potong RL: aturan hanya berganti di batas z0 / z1
    let op = Opsi::default();
    let m = Mesin::new(k, &op);
    let nilai = |z: f64| {
        let p = m.prm_at(z);
        crate::pitshell::sudut_rl(p.h, p.a, p.b, p.n)
    };
    let mut bt: Vec<f64> = k.ovr.iter().flat_map(|o| [o.z0 - 1e-6, o.z1 - 1e-6]).filter(|z| z.is_finite()).collect();
    bt.sort_by(f64::total_cmp);
    bt.dedup();
    let mut v = vec![nilai(bt.first().map_or(0.0, |z| z - 1.0))];
    v.extend(bt.iter().map(|&z| nilai(z)));
    move |z| v[bt.partition_point(|&b| b <= z)]
}

/// tombol *Gambar poligon area* (`pshpg`): cincin baru digabung ke wilayah yang sudah ada
pub fn wilayah_tambah(kl: &klip::Kl, wil: &[Vec<[f64; 2]>], ring: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
    let p = klip::c_clean(&kl.simplify(&vec![kl.to_c(ring)]), 0.0);
    let p = if wil.is_empty() { p } else { kl.c_union(&wil.iter().map(|r| kl.to_c(r)).collect(), &p) };
    p.iter().map(|r| kl.ring_of(r)).collect()
}

/// `g.pitD`: permukaan pit final per kolom (min topografi / desain; NaN = di luar data)
pub fn kolom_final(g: &Kisi, pit_z: &dyn Fn(f64, f64) -> f64) -> Vec<f64> {
    (0..g.nx * g.ny)
        .map(|c| {
            let t = g.topo[c];
            let s = pit_z(g.x0 + ((c % g.nx) as f64 + 0.5) * g.b, g.y0 + ((c / g.nx) as f64 + 0.5) * g.b);
            if t > -1e29 && !s.is_nan() { t.min(s) } else { f64::NAN }
        })
        .collect()
}

/// `pshDalamFinal`: sel calon di dalam sisa pit final (di bawah as-built, di atas permukaan desain)
pub fn dalam_final(g: &Kisi, v: &Voxel, pit_d: &[f64]) -> Vec<bool> {
    let a = g.nx * g.ny;
    (0..a * g.nz).map(|q| v.st[q] == 1 && g.zb + ((q / a) as f64 + 0.5) * g.b > pit_d[q % a]).collect()
}

/// `pshBanding`: sisa pit final, shell terpilih, yang dipangkas (final − shell), yang ditambah (shell − final)
pub fn banding(g: &Kisi, v: &Voxel, p: &Isian, mk: Option<&[f64]>, dalam: &[bool], cells: &[usize]) -> [(usize, NilaiA); 4] {
    let mut s = vec![false; dalam.len()];
    cells.iter().for_each(|&c| s[c] = true);
    let hit = |f: &dyn Fn(usize) -> bool| {
        let l: Vec<usize> = (0..s.len()).filter(|&q| f(q)).collect();
        (l.len(), crate::pitshell::nilai_a(v, g, p, mk, &l))
    };
    [hit(&|q| dalam[q]), hit(&|q| s[q]), hit(&|q| dalam[q] && !s[q]), hit(&|q| s[q] && !dalam[q])]
}

/// `pshRek`: sebab tidak ada shell terbaik
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SebabKosong {
    TanpaLantai,
    SemuaRugi,
    /// SR terkecil dan SR maksimum yang disarankan (dibulatkan ke atas 0,1)
    LewatSr(f64, f64),
}

pub fn sebab_kosong(r: &crate::pitshell::HasilRun) -> Option<SebabKosong> {
    if r.best >= 0 {
        return None;
    }
    if r.kand.is_empty() {
        return Some(SebabKosong::TanpaLantai);
    }
    if r.kand.iter().all(|k| !(k.ore > 0.0) || k.val <= 0.0) {
        return Some(SebabKosong::SemuaRugi);
    }
    let m = r.kand.iter().filter(|k| k.ore > 0.0).fold(f64::INFINITY, |m, k| m.min(k.sr));
    Some(SebabKosong::LewatSr(m, (m * 10.0).ceil() / 10.0))
}
