//! a18 "Bandingkan ramp di luar poligon". Desain atas → bawah memotong jalan ke DALAM dinding sehingga lantai menyempit;
//! alternatifnya jalan mendorong dinding KELUAR poligon. Dua cara:
//! - **A** (`roRun`): lantai terbesar dari desain tanpa jalan dipakai sebagai dasar, pit dibangun naik dengan jalan; dinding
//!   lain dijepit ke desain tanpa jalan. Arah & pola jalan dicoba bergantian, yang paling rapi dipakai.
//! - **B** (`roRunB`): poligon diperluas hanya di jalur jalan, lalu dirancang ulang dengan mesin atas → bawah biasa (≤ 3 kali).
//!
//! Satu area; di Staging kedua cara dijepit ke batas pit final.
use super::bangkit::{Akhir, BenchK, Lantai, Mesin};
use super::halus::sm_dist;
use super::jalan::OpsiBs;
use super::klip::{c_area, hypot};
use super::string::{StrK, bench_strings, foot_of};
use super::{Base, Hasil, Konteks, Opsi, Poli};
use crate::clipper::{ClipType, Paths};
use std::rc::Rc;

/// tolok ukur kerapian: ujung menggantung, silang beda tinggi, bidang tidak dipatuhi
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rapi {
    pub d: usize,
    pub x: usize,
    pub n: usize,
}

impl Rapi {
    fn skor(t: Option<Rapi>) -> f64 {
        t.map_or(1e9, |t| t.d as f64 * 20.0 + t.x as f64 + 0.5 * t.n as f64)
    }
    fn lebih_buruk(&self, a: &Rapi) -> bool {
        self.d > a.d || self.x > a.x || self.n > a.n
    }
}

/// angka satu desain di tabel pembanding
#[derive(Clone, Copy, Debug)]
pub struct Sisi {
    pub vol: f64,
    pub luas_lantai: f64,
    pub z_lantai: f64,
    pub panjang: f64,
    pub z_atas: f64,
    pub rapi: Option<Rapi>,
    /// jalan tidak sampai ke lantai: RL terendah yang punya jalan (tak hingga = tanpa jalan); None = sampai
    pub buntu: Option<f64>,
}

/// batas baru cara B: cincin poligon + pintu masuk jalan terkunci (None = otomatis)
pub type BatasBaru = (Vec<[f64; 2]>, Option<[f64; 2]>);

pub struct Banding {
    pub dalam: Sisi,
    pub luar: Sisi,
    /// jarak terjauh dinding keluar (m)
    pub keluar: f64,
    pub label: String,
    pub coba: usize,
    /// jalan sampai bibir pit
    pub ok_atas: bool,
    /// RL crest teratas yang masih punya jalan
    pub z_jalan: f64,
    pub warn: Vec<String>,
    /// angka cara satunya: (luas lantai, kerapian, lulus)
    pub lain: Option<(f64, Option<Rapi>, bool)>,
    /// cara B: batas baru
    pub batas: Option<BatasBaru>,
    /// cara A: hasil siap pakai
    pub hasil: Option<Hasil>,
}

/// kesimpulan `roHtml`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saran {
    Pakai,
    KurangRapi,
    JalanPutus,
    /// jalan sampai bibir tetapi tidak sampai lantai
    JalanBuntu,
    CukupDalam,
}

impl Banding {
    /// volume belum sebanding (desain luar belum mencapai bibir pit di semua sisi)
    pub fn belum_sebanding(&self) -> bool {
        let (i, o) = (&self.dalam, &self.luar);
        o.z_atas < i.z_atas - 0.1 || (o.vol < i.vol && o.luas_lantai > i.luas_lantai)
    }
    pub fn saran(&self) -> Saran {
        let (i, o) = (&self.dalam, &self.luar);
        let buruk = matches!((i.rapi, o.rapi), (Some(a), Some(b)) if b.lebih_buruk(&a));
        if (o.luas_lantai > i.luas_lantai * 1.1 || o.z_lantai < i.z_lantai - 0.1) && !buruk && self.ok_atas && o.buntu.is_none() && !self.belum_sebanding() {
            Saran::Pakai
        } else if buruk {
            Saran::KurangRapi
        } else if !self.ok_atas {
            Saran::JalanPutus
        } else if o.buntu.is_some() {
            Saran::JalanBuntu
        } else {
            Saran::CukupDalam
        }
    }
}

struct LantaiBesar {
    ring: Vec<[f64; 2]>,
    z: f64,
    luas: f64,
}

/// `roFloor(fl)`: cincin lantai terluas
fn lantai_besar(m: &Mesin, f: &[Lantai]) -> Option<LantaiBesar> {
    let mut best = None;
    let mut ba = 0.0;
    for q in f {
        for r in q.p.iter() {
            let a = c_area(r).abs();
            if a > ba {
                ba = a;
                best = Some((r, q.z));
            }
        }
    }
    best.map(|(r, z)| LantaiBesar { ring: m.kl.ring_of(r), z, luas: ba })
}

/// `roRoadLen(B).L`
fn panjang_jalan(b: &[BenchK]) -> f64 {
    let mut l = 0.0;
    for r in b.iter().flat_map(|q| &q.roads).filter(|r| !r.fin) {
        for i in 1..r.inn.len() {
            l += hypot(r.inn[i][0] - r.inn[i - 1][0], r.inn[i][1] - r.inn[i - 1][1]);
        }
    }
    l
}

/// `roOutside(Fa,F0).D`: jarak terjauh bagian tapak `fa` yang keluar dari `f0`
fn keluar(m: &Mesin, fa: &[Vec<[f64; 2]>], f0: &[Vec<[f64; 2]>]) -> f64 {
    let c = |f: &[Vec<[f64; 2]>]| -> Paths { f.iter().map(|r| m.kl.to_c(r)).collect() };
    let mut dm = 0.0f64;
    for r in &m.kl.c_diff(&c(fa), &c(f0)) {
        for p in m.kl.ring_of(r) {
            let mut t = 1e18f64;
            for q in f0 {
                for i in 0..q.len() {
                    let (a, b) = (q[i], q[(i + 1) % q.len()]);
                    t = t.min(sm_dist(p, [a[0], a[1], 0.0], [b[0], b[1], 0.0]));
                }
            }
            if t < 1e17 {
                dm = dm.max(t);
            }
        }
    }
    dm
}

/// `__PS3.conn()` atas hasil
fn rapi(m: &Mesin, r: &Akhir) -> Option<Rapi> {
    let c = super::sahkan::conn(m, &r.s, r.surf.as_ref().map(|q| &q.tin), &r.foot);
    Some(Rapi { d: c.dang, x: c.cross_dz, n: c.no_reason })
}

fn z_atas(b: &[BenchK]) -> f64 {
    b.iter().map(|q| q.zc).fold(f64::NEG_INFINITY, f64::max)
}

/// pita jalan: tepi dalam lalu tepi luar dibalik
fn pita(r: &super::jalan::Road) -> Vec<[f64; 2]> {
    r.inn.iter().chain(r.out.iter().rev()).map(|p| [p[0], p[1]]).collect()
}

/// jalan sampai bibir pit / keluar ke permukaan
fn sampai_atas(m: &Mesin, b: &[BenchK]) -> bool {
    let mut q: Option<[f64; 3]> = None;
    for p in b.iter().flat_map(|x| &x.roads).flat_map(|r| &r.inn) {
        if q.is_none_or(|v| p[2] > v[2]) {
            q = Some(*p);
        }
    }
    let Some(q) = q else { return false };
    let zt = z_atas(b);
    let t = m.topo_z(q[0], q[1]);
    q[2] >= zt - tinggi(m, zt) - 0.1 || (t.is_finite() && q[2] >= t - 1.5)
}

/// `roBuntu(B)`: RL bench terendah yang punya jalan bila lebih dari satu bench di atas lantai (aturan peringatan "belum punya akses jalan")
fn buntu(m: &Mesin, b: &[BenchK]) -> Option<f64> {
    let zf = b.iter().map(|q| q.zt).fold(f64::INFINITY, f64::min);
    let zr = b.iter().filter(|q| !q.roads.is_empty()).map(|q| q.zt).fold(f64::INFINITY, f64::min);
    (zr > zf + m.pn().h + 0.1).then_some(zr)
}

/// `prmAt(z).H || 5`
fn tinggi(m: &Mesin, z: f64) -> f64 {
    let h = m.prm_at(z).h;
    if h == 0.0 || h.is_nan() { 5.0 } else { h }
}

/// lebar mendatar lereng keseluruhan per meter tinggi: (a + berm) / H
fn landai(m: &Mesin, z: f64) -> f64 {
    let p = m.prm_at(z);
    let or0 = |v: f64| if v.is_nan() { 0.0 } else { v };
    (or0(p.a) + or0(m.p_b(&p, z).b)) / tinggi(m, z)
}

fn lebar(m: &Mesin) -> f64 {
    let w = m.ramp_wg().0;
    if w == 0.0 || w.is_nan() { 12.0 } else { w }
}

/// jalankan *Buat pit* pada konteks dan ambil keadaan akhirnya
fn jalankan(k: &Konteks, op: &Opsi) -> Result<Akhir, String> {
    let m = Mesin::new(k, op);
    m.simpan_akhir.set(true);
    m.run_new(&mut |_| {})?;
    m.akhir.borrow_mut().take().ok_or_else(|| "tidak ada hasil".into())
}

struct DesainA {
    k: Konteks,
    r: Akhir,
    warn: Vec<String>,
    rapi: Option<Rapi>,
    ok: bool,
    label: String,
}

/// cara A: satu desain naik dari lantai terbesar `f0`, dijepit ke tingkat `lv` desain tanpa jalan; `zref` = RL poligon asal
/// (acuan berm)
fn bangun_naik(k: &Konteks, op: &Opsi, f0: &LantaiBesar, lv: &[(f64, Poli, bool)], zref: f64) -> Result<(Akhir, Vec<String>), String> {
    let m = Mesin::new(k, op);
    let base_p = m.base_p();
    let p0 = m.topo_fit(&base_p, f0.z);
    let (fin, snap) = (m.batas_fin(), k.snap);
    let floors = match &fin {
        Some(f) => m.start_set_cl(f, p0, f0.z)?.0,
        None => vec![Lantai { z: f0.z, p: p0 }],
    };
    let (p0, z0) = (floors[0].p.clone(), floors[0].z);
    let wj = lebar(&m) + 1.0;
    let jepit = |ribs: Option<&[(Paths, f64)]>, p: &Poli, zz: f64, toe: bool| -> Poli {
        let mut best: Option<&(f64, Poli, bool)> = None;
        let mut bd = 1e9;
        for l in lv {
            let d = (l.0 - zz).abs() + if l.2 != toe { 0.02 } else { 0.0 };
            if d < bd {
                bd = d;
                best = Some(l);
            }
        }
        let Some((_, bp, _)) = best else { return p.clone() };
        let kl = &m.kl;
        let Some(ribs) = ribs else { return Rc::new(kl.c_inter(p, &kl.c_off(bp, wj))) };
        let g = landai(&m, zz);
        let mut parts: Paths = Vec::new();
        for (r, z) in ribs {
            if *z <= zz + 0.01 {
                parts.extend(kl.c_off(r, 1.0 + 0f64.max(zz - z) * g));
            }
        }
        let cor = if parts.is_empty() { Vec::new() } else { kl.c_bool(&parts, &Vec::new(), ClipType::Union) };
        let lim = if cor.is_empty() { kl.c_off(bp, 0.3) } else { kl.c_union(&kl.c_off(bp, 0.3), &kl.c_inter(&kl.c_off(bp, wj), &cor)) };
        let mut q = kl.c_inter(p, &lim);
        if bd < 0.01 {
            let bx = if cor.is_empty() { (**bp).clone() } else { kl.c_diff(bp, &cor) };
            let u = if bx.is_empty() { q.clone() } else { kl.c_union(&q, &bx) };
            if !u.is_empty() {
                q = u;
            }
        }
        Rc::new(q)
    };
    let run = |ribs: Option<&[(Paths, f64)]>| {
        let cl = |p: &Poli, z: f64, toe: bool| {
            let q = if lv.is_empty() { p.clone() } else { jepit(ribs, p, z, toe) };
            fin.as_ref().map_or(q.clone(), |f| Rc::new(f.clamp(&m, snap, &q, z, if toe { "T" } else { "C" })))
        };
        let o = OpsiBs { zref, zmax: f64::NAN, zmin: f64::NAN, clamp: if lv.is_empty() && fin.is_none() { None } else { Some(&cl) }, inward: false, no_k: false, fin: fin.as_ref(), proj: None };
        m.gen_up_a92(p0.clone(), z0, m.ramps_init(&base_p), &o, &mut |_, _, _| {}).map(|x| x.0)
    };
    let mut r = run(None)?;
    // lintasan 2: koridor = pita jalan lintasan 1
    let mut ribs: Vec<(Paths, f64)> = Vec::new();
    for rd in r.b.iter().flat_map(|b| &b.roads) {
        if rd.fin || rd.inn.len() < 2 {
            continue;
        }
        ribs.push((vec![m.kl.to_c(&pita(rd))], rd.inn.iter().fold(-1e9, |t, p| f64::max(t, p[2]))));
    }
    if !ribs.is_empty()
        && let Ok(t) = run(Some(&ribs))
        && !t.b.is_empty()
    {
        r = t;
    }
    let mut b = r.b;
    b.sort_by(|x, y| x.zt.partial_cmp(&y.zt).unwrap_or(std::cmp::Ordering::Equal));
    if b.is_empty() {
        return Err(r.warn.first().cloned().unwrap_or_else(|| "tidak ada bench yang terbentuk".into()));
    }
    let s: Vec<StrK> = bench_strings(&m, &mut b, &floors);
    let foot = foot_of(&m, &s);
    let tz = |e: f64, n: f64| m.topo_z(e, n);
    let surf = crate::permukaan_pit::surf_of(s.iter().map(|q| (q.t, q.pts.as_slice())), &foot, 0.0, true, m.ada_topo(), &tz, k.o).ok();
    let vol = surf.as_ref().map_or(0.0, |q| m.vol_akhir(&foot, &q.g, f0.z));
    Ok((Akhir { b, s, foot, surf, floors, zmin: f0.z, vol }, r.warn))
}

/// konteks desain naik: dasar = lantai terbesar, arah & pola jalan yang dicoba
fn konteks_naik(k: &Konteks, f0: &LantaiBesar, pola: &str, arah: f64) -> Konteks {
    let mut k2 = k.clone();
    k2.base = Base {
        kind: "poly".into(),
        src: f0.ring.clone(),
        src3: Vec::new(),
        z: f0.z,
        mode: "bot".into(),
        vein: false,
        w: f64::NAN,
        z_top: f64::NAN,
        z_bot: f0.z,
        rs: None,
        rv: None,
        rx: Vec::new(),
        no_ramp: false,
        lock_entry: false,
        pref: None,
        rzmax: f64::NAN,
        extra: Vec::new(),
    };
    k2.rpat = pola.into();
    k2.rdir = arah;
    k2
}

/// cara A
fn cara_a(k: &Konteks, op: &Opsi, m: &Mesin) -> Result<(DesainA, LantaiBesar, usize), String> {
    // 1. desain tanpa jalan → lantai terbesar yang muat di poligon
    let mut kn = k.clone();
    kn.ron = false;
    let mn = Mesin::new(&kn, op);
    let base_p = mn.base_p();
    let z = k.base.z;
    let (fin, snap) = (mn.batas_fin(), k.snap);
    let jp = |q: &Poli, zz: f64, toe: bool| -> Poli { fin.as_ref().map_or(q.clone(), |f| Rc::new(f.clamp(&mn, snap, q, zz, if toe { "T" } else { "C" }))) };
    let (fl, b0) = if k.base.mode == "topo" {
        let d = mn.topo_design(fin.as_ref(), &base_p, &mut |_| {})?.0;
        (d.floor, d.b)
    } else {
        let o = OpsiBs { zref: z, zmax: f64::NAN, zmin: mn.a_bot(), clamp: if fin.is_some() { Some(&jp) } else { None }, inward: false, no_k: false, fin: None, proj: None };
        let d = mn.gen_down_a92(base_p.clone(), z, Vec::new(), &o, &mut |_, _, _| {})?.0;
        let mut b = d.b;
        // bagian di atas RL poligon sampai topografi (sama seperti Buat pit)
        let p = mn.prm_at(z + 0.01);
        let toe0 = if Mesin::is_berm(z, z, &p) { Rc::new(mn.kl.c_off(&base_p, p.b)) } else { base_p.clone() };
        if let Ok((u, _)) = mn.gen_up_a92(toe0, z, Vec::new(), &OpsiBs { zmin: f64::NAN, ..o }, &mut |_, _, _| {}) {
            b.extend(u.b);
        }
        (d.floor, b)
    };
    let fl: Vec<Lantai> = fl.into_iter().map(|(z, p)| Lantai { z, p }).collect();
    let f0 = lantai_besar(&mn, &fl).ok_or("Desain tanpa jalan tidak menghasilkan lantai.")?;
    let mut lv = Vec::new();
    for b in &b0 {
        for (zz, p, toe) in [(b.zc, &b.crest, false), (b.zt, &b.toe, true)] {
            if !p.is_empty() {
                lv.push((zz, p.clone(), toe));
            }
        }
    }
    // 2. coba arah & pola jalan: yang paling rapi, lalu yang jalannya sampai atas
    let pola: Vec<&str> = match k.rpat.as_str() {
        "free" => vec!["free"],
        "zig" => vec!["zig", "spiral"],
        _ => vec!["spiral", "zig"],
    };
    let nama = |p: &str| match p {
        "zig" => "lurus + switchback",
        "spiral" => "spiral",
        _ => "lurus",
    };
    let arah = [k.rdir, if k.rdir == 1.0 { -1.0 } else { 1.0 }];
    let (mut best, mut sb, mut coba): (Option<DesainA>, f64, usize) = (None, 1e18, 0);
    'l: for pv in &pola {
        for dv in arah {
            let k2 = konteks_naik(k, &f0, pv, dv);
            let Ok((r, warn)) = bangun_naik(&k2, op, &f0, &lv, z) else { continue };
            coba += 1;
            let t = rapi(m, &r);
            let ok = sampai_atas(m, &r.b);
            let v = Rapi::skor(t) + if ok { 0.0 } else { 50.0 } + if buntu(m, &r.b).is_none() { 0.0 } else { 50.0 };
            if v < sb {
                sb = v;
                let label = format!(
                    "{}, {}{}",
                    nama(pv),
                    if dv == 1.0 { "berlawanan jarum jam" } else { "searah jarum jam" },
                    if *pv == k.rpat && dv == k.rdir { " (setelan sekarang)" } else { "" }
                );
                best = Some(DesainA { k: k2, r, warn, rapi: t, ok, label });
            }
            if v == 0.0 {
                break 'l;
            }
        }
    }
    Ok((best.ok_or("Desain ramp di luar gagal dibentuk.")?, f0, coba))
}

struct DesainB {
    ring: Vec<[f64; 2]>,
    sisi: Sisi,
    pintu: Option<[f64; 2]>,
    keluar: f64,
    ke: usize,
}

fn sisi(m: &Mesin, r: &Akhir, luas: f64, t: Option<Rapi>) -> Sisi {
    Sisi { vol: r.vol, luas_lantai: luas, z_lantai: r.zmin, panjang: panjang_jalan(&r.b), z_atas: z_atas(&r.b), rapi: t, buntu: buntu(m, &r.b) }
}

/// batas dirapatkan 2 m (`BASE.src3` tanpa RL)
pub fn rapat(ring: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let l: Vec<[f64; 3]> = ring.iter().map(|p| [p[0], p[1], 0.0]).collect();
    crate::permukaan_pit::densify(&l, 2.0).iter().map(|p| [p[0], p[1]]).collect()
}

/// `roCorr(R,z)`: pita jalan tiap bench diproyeksikan ke permukaan
fn koridor(m: &Mesin, b: &[BenchK], base_p: &Poli, src: &[[f64; 2]]) -> Paths {
    let w = lebar(m);
    let z = m.k.base.z;
    let mut out: Paths = Vec::new();
    // BASE.src3: batas di-drape ke topografi
    let ke_topo = m.k.base.mode == "topo" || !(z > 0.0);
    let src3: Vec<[f64; 3]> = if ke_topo && m.ada_topo() {
        src.iter().map(|p| [p[0], p[1], m.topo_z(p[0], p[1])]).collect()
    } else {
        Vec::new()
    };
    for rd in b.iter().flat_map(|x| &x.roads) {
        if rd.inn.len() < 2 || rd.out.len() < 2 {
            continue;
        }
        let zr = rd.inn.iter().fold(-1e9, |t: f64, p| t.max(p[2]));
        let mut zs = z;
        if ke_topo {
            zs = -1e9;
            for q in &rd.inn {
                let t = m.topo_z(q[0], q[1]);
                if t.is_finite() {
                    zs = zs.max(t);
                }
            }
            for q in &src3 {
                if q[2].is_finite() && hypot(q[0] - rd.inn[0][0], q[1] - rd.inn[0][1]) < 150.0 {
                    zs = zs.max(q[2]);
                }
            }
        }
        // ruas di bench teratas (pintu masuk di bibir) tidak ikut
        if !(zs > -1e8) || zr > zs + 0.01 || zs - zr < tinggi(m, zr) + 0.5 {
            continue;
        }
        out.extend(m.kl.c_off(&vec![m.kl.to_c(&pita(rd))], landai(m, zr) * 0f64.max(zs - zr) + w + 0.5));
    }
    if out.is_empty() {
        return out;
    }
    m.kl.c_inter(&m.kl.c_bool(&out, &Vec::new(), ClipType::Union), &m.kl.c_off(base_p, w + 0.5))
}

fn terluas(p: &Paths) -> Option<crate::clipper::Path> {
    let (mut r, mut a) = (None, 0.0);
    for q in p {
        let x = c_area(q).abs();
        if x > a {
            a = x;
            r = Some(q.clone());
        }
    }
    r
}

/// cara B (`roRunB`); `pintu` = ujung atas jalan sekarang (dikunci) atau None (bebas)
fn cara_b(k: &Konteks, op: &Opsi, r0: &Akhir, pintu: Option<[f64; 2]>) -> Option<DesainB> {
    if k.base.kind != "poly" || !k.base.extra.is_empty() {
        return None;
    }
    let src0 = &k.base.src;
    let mut ki = k.clone();
    if let Some(e) = pintu {
        ki.base.rs = Some(e);
        ki.base.lock_entry = true;
    }
    let m0 = Mesin::new(k, op);
    let c0 = m0.kl.to_c(src0);
    let w = lebar(&m0);
    let mut acc: Paths = Vec::new();
    let mut hasil: Vec<DesainB> = Vec::new();
    let mut akhir: Option<Akhir> = None;
    for ke in 1..=3 {
        {
            let m = Mesin::new(&ki, op);
            let b = &akhir.as_ref().unwrap_or(r0).b;
            acc.extend(koridor(&m, b, &m.base_p(), ki.base.batas_topo()));
        }
        if acc.is_empty() {
            break;
        }
        let kl = &m0.kl;
        let mut u = vec![c0.clone()];
        u.extend(acc.iter().cloned());
        let Some(big) = terluas(&kl.c_bool(&u, &Vec::new(), ClipType::Union)) else { break };
        // tutup lalu buka: batas baru tanpa takik / taji antar-pita
        let rc = 6f64.max(w / 2.0);
        let sm = kl.c_off(&kl.c_off(&kl.c_off(&kl.c_off(&vec![big.clone()], rc), -rc), -rc), rc);
        let ring = kl.ring_of(&terluas(&sm).unwrap_or(big));
        // poligon benar-benar bertambah?
        if c_area(&kl.to_c(&ring)).abs() - c_area(&c0).abs() < 0.5 * w * w {
            break;
        }
        // mode Batas topo: batas dirapatkan 2 m seperti digitasi (ikut naik turunnya topografi)
        if k.base.mode == "topo" {
            ki.base.src3 = rapat(&ring);
        }
        ki.base.src = ring.clone();
        let Ok(r) = jalankan(&ki, op) else { break };
        let m = Mesin::new(&ki, op);
        let (t, f) = (rapi(&m, &r), lantai_besar(&m, &r.floors));
        let keluar = keluar(&m0, std::slice::from_ref(&ring), std::slice::from_ref(src0));
        hasil.push(DesainB { ring, sisi: sisi(&m, &r, f.map_or(0.0, |f| f.luas), t), pintu, keluar, ke });
        akhir = Some(r);
    }
    let mut best: Option<(f64, usize)> = None;
    for (i, h) in hasil.iter().enumerate() {
        // tiap meter keluar poligon dihargai 20 m² lantai
        let s = Rapi::skor(h.sisi.rapi) * 1e6 - h.sisi.luas_lantai + 20.0 * h.keluar;
        if best.is_none_or(|b| s < b.0) {
            best = Some((s, i));
        }
    }
    best.map(|b| hasil.swap_remove(b.1))
}

/// `roRun()` lengkap: bandingkan desain sekarang dengan ramp di luar poligon (cara A & B, yang lebih baik dilaporkan)
pub fn banding(k: &Konteks) -> Result<Banding, String> {
    if k.base.mode == "bot" {
        return Err("Mode bawah→atas: jalan dibangun ke dalam (bentuk luar pit tetap, lantai menyempit di bawah jalan) — tidak ada alternatif \"ramp di luar\".".into());
    }
    if !k.ron {
        return Err("Jalan dimatikan (langkah 3) — nyalakan \"Buat jalan\" dulu.".into());
    }
    if !k.base.extra.is_empty() {
        return Err("Rekomendasi ini baru untuk satu area. Untuk beberapa area, rancang tiap area terpisah.".into());
    }
    let op = Opsi::default();
    let m = Mesin::new(k, &op);
    let r0 = jalankan(k, &op)?;
    let t0 = rapi(&m, &r0);
    let fin = lantai_besar(&m, &r0.floors);
    let ada_lantai = fin.is_some();
    let luas0 = fin.as_ref().map_or(0.0, |f| f.luas);
    // pintu masuk = ujung atas jalan sekarang
    let mut ent: Option<[f64; 3]> = None;
    for rd in r0.b.iter().flat_map(|b| &b.roads) {
        for (a, o) in rd.inn.iter().zip(&rd.out) {
            if ent.is_none_or(|e| a[2] > e[2]) {
                ent = Some([(a[0] + o[0]) / 2.0, (a[1] + o[1]) / 2.0, a[2]]);
            }
        }
    }
    let ent = ent.map(|e| [e[0], e[1]]);
    let lulus = |t: Option<Rapi>| matches!((t, t0), (Some(t), Some(a)) if !t.lebih_buruk(&a));
    // ramp luar tidak boleh kehilangan akses ke lantai yang sekarang dimiliki
    let akses0 = buntu(&m, &r0.b).is_none();
    let ok_b = |b: &Option<DesainB>| b.as_ref().is_some_and(|b| lulus(b.sisi.rapi) && (b.sisi.buntu.is_none() || !akses0) && ada_lantai && b.sisi.luas_lantai > luas0 * 1.03);
    let (a, b) = std::thread::scope(|s| {
        // geometri kerja memakai Rc (tidak bisa pindah utas): cara B menghitung ulang desain sekarang di utasnya sendiri
        let hb = s.spawn(|| {
            let r = jalankan(k, &op).ok()?;
            let b = cara_b(k, &op, &r, ent);
            if ok_b(&b) {
                return b;
            }
            let b2 = cara_b(k, &op, &r, None);
            if ok_b(&b2) || b.is_none() { b2 } else { b }
        });
        (cara_a(k, &op, &m), hb.join().unwrap_or(None))
    });
    let dalam = sisi(&m, &r0, luas0, t0);
    let luas_b = b.as_ref().map_or(0.0, |b| b.sisi.luas_lantai);
    let pass_b = ok_b(&b);
    let pass_a = a.as_ref().is_ok_and(|(d, f, _)| lulus(d.rapi) && d.ok && (buntu(&m, &d.r.b).is_none() || !akses0) && z_atas(&d.r.b) >= dalam.z_atas - 0.1 && f.luas > luas0 * 1.03);
    let pakai_b = (pass_b && (!pass_a || luas_b * 1.05 >= a.as_ref().map_or(0.0, |x| x.1.luas))) || (a.is_err() && b.is_some());
    if pakai_b {
        let b = b.unwrap();
        return Ok(Banding {
            dalam,
            luar: b.sisi,
            keluar: b.keluar,
            label: format!("jalan sama seperti setelan sekarang (poligon diperluas di jalur jalan, {}× diulang)", b.ke),
            coba: b.ke,
            ok_atas: true,
            z_jalan: f64::NAN,
            warn: Vec::new(),
            lain: a.ok().map(|(d, f, _)| (f.luas, d.rapi, false)),
            batas: Some((b.ring, b.pintu)),
            hasil: None,
        });
    }
    let (d, f, coba) = a?;
    let jauh = keluar(&m, &d.r.foot, &r0.foot);
    let z_jalan = d.r.b.iter().filter(|q| !q.roads.is_empty()).map(|q| q.zc).fold(f64::NEG_INFINITY, f64::max);
    let luar = sisi(&m, &d.r, f.luas, d.rapi);
    // roApply: showResult pada dasar desain naik
    let ma = Mesin::new(&d.k, &op);
    let mut w = d.warn.clone();
    w.push(format!("ℹ Ramp di luar poligon: pit dibangun dari lantai terbesar ke atas, jalan mendorong dinding keluar poligon (maks {} m).", super::klip::f1(jauh)));
    let hasil = ma.show_result(d.r.b.clone(), &d.r.floors, w, d.r.zmin, (*ma.base_p()).clone(), ma.batas_fin().as_ref()).ok();
    Ok(Banding {
        dalam,
        luar,
        keluar: jauh,
        label: d.label,
        coba,
        ok_atas: d.ok,
        z_jalan,
        warn: d.warn,
        lain: b.map(|b| (luas_b, b.sisi.rapi, pass_b)),
        batas: None,
        hasil,
    })
}
