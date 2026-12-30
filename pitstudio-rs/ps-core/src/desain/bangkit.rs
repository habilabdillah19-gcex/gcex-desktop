//! Mesin bench: `prmAt`/`pB`/`isBerm` (a4 + a62), `offS`/`tidy`/`topoFit`/`inTopo`/`topoMask`/`crestOut`/`startSet`/
//! `benchStep`/`genUp` (a9) + pemoles a27:36, `rlTrim` & `runNew`/`showResult` (a5).
use super::klip::{self, CS, Kl, Sudut, c_area, c_clean, hypot};
use super::string::{self, StrK};
use super::{Bench, Hasil, Jejak, Konteks, Opsi, Ovr, Poli, Sektor};
use crate::clipper::{self, ClipType, Paths};
use crate::tin_pit::{self, Grid};
use super::halus::densify;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

/// parameter geoteknik pada satu RL (`prmAt`): H tinggi, A sudut muka, B berm, N tiap N bench, a = proyeksi muka
#[derive(Clone, Debug)]
pub(crate) struct Prm {
    pub h: f64,
    pub aa: f64,
    pub b: f64,
    pub n: f64,
    pub a: f64,
}

/// bench kerja (objek `b` di JS; toe/crest dibagi lewat Rc supaya uji identitas `===` sama)
#[derive(Clone)]
pub(crate) struct BenchK {
    pub zt: f64,
    pub zc: f64,
    pub toe: Poli,
    pub crest: Poli,
    pub berm: bool,
    pub a: f64,
    /// `_toe0` (diisi nestFix)
    pub toe0: Option<Poli>,
    /// `_sp0` (toe sebelum dipotong taji, a9 spur) — dipakai benchStrings untuk mengenali lantai
    pub sp0: Option<Poli>,
    /// badan jalan bench ini (`b.roads`, sesudah clipRoads)
    pub roads: Vec<super::jalan::Road>,
    /// `b.join` (staging): RL tempat jalan staging menyambung ke jalan pit final; NaN = tidak ada
    pub join: f64,
    /// `b.fa` (staging turun): bench memakai jalan pit final (dnest a27 tidak menjepit crest-nya); ujung jalan final untuk planToFinRoad
    pub fa: Option<FaInfo>,
}

/// hasil a9 `planToFinRoad`: pintu masuk, arah turun di pintu, RL ujung atas jalan final, lintasan, poligon bench pintu
pub(crate) struct RencanaFin {
    pub entry: [f64; 2],
    pub dv: Option<[f64; 2]>,
    pub zh: f64,
    pub path: Vec<[f64; 3]>,
    pub p: Paths,
}

/// `b.fa = {hi, lo, dirv}` (a9 benchStep turun dengan FA_)
#[derive(Clone, Copy)]
pub(crate) struct FaInfo {
    pub hi: Option<[f64; 3]>,
    pub dirv: Option<[f64; 2]>,
}

#[derive(Clone)]
pub(crate) struct Lantai {
    pub z: f64,
    pub p: Poli,
}

struct Langkah {
    bench: Option<BenchK>,
    next: Option<(Poli, f64)>,
    warn: Vec<String>,
    stop: Option<&'static str>,
}

/// `Math.max(a, ...)` JS (NaN menular)
fn jmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}
fn jmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

pub(crate) fn rc_eq(a: &Poli, b: &Poli) -> bool {
    Rc::ptr_eq(a, b)
}

pub(crate) struct Mesin<'a> {
    pub k: &'a Konteks,
    pub op: &'a Opsi,
    pub kl: Kl,
    grids: Vec<&'a Grid>,
    tmk: RefCell<Option<Paths>>,
    /// a14 CAPG (dibangun di awal runNew bila ≥ 2 area dan ada RL atas)
    pub(crate) capg: RefCell<Option<super::cap::CapG>>,
    /// `o.pend` genUp berjalan (startSet multi-area) — lantai awal st.pend di gen_up_j
    pub(crate) pend0: RefCell<Vec<Lantai>>,
    ta: RefCell<HashMap<i64, Paths>>,
    /// `RDTMP` (a92: putaran jalan bulat) dan `RDINW` (jalan ke dalam sedang dibangun)
    pub rdtmp: std::cell::Cell<bool>,
    pub rdinw: std::cell::Cell<bool>,
    /// `window.__SMX`: jalan final pinjaman (joinRoads) untuk strSmooth berikutnya — penghalang, tidak diubah
    pub smx: RefCell<Option<Vec<StrK>>>,
    /// `roadCheck(R).zj.length` showResult terakhir (dipakai deteksi pembungkus FOLD a11)
    pub cek_zj: std::cell::Cell<usize>,
    /// `FOLD_ON` (a9): pembungkus FOLD a11 sedang mencoba ulang dengan lipatan pita jalan ditolak
    pub fold_on: std::cell::Cell<bool>,
    /// `FIN_HITOP` (a8): ujung atas jalan final = puncak potongan miring (dipakai topoDesign bila sambungan beda tinggi)
    pub fin_hitop: std::cell::Cell<bool>,
    /// `R.vol.tot` showResult terakhir (permukaan sebelum smVerify, seperti HTML) — hanya mode topo dengan jalan
    pub cek_vol: std::cell::Cell<f64>,
    /// gaps ≥ 1,15 W showResult terakhir (roadCheck)
    pub cek_putus: std::cell::Cell<usize>,
    /// jalan melompat pertama (`zj[0]`: d, z, z2) dan lipatan pertama (`foldCount[0]`: z0, z1, a, c) showResult terakhir
    pub cek_j: RefCell<(Option<[f64; 3]>, Option<[f64; 4]>)>,
    /// `o.rp` / `o.mode` benchStep · downRamp (Edit pit meniru jalan lama: rampMeasure); None = `RAMP()` / `rpat()`
    pub rp_o: std::cell::Cell<Option<(f64, f64)>>,
    /// acuan arah dinding untuk lereng menurut azimut (`azimut.rs`)
    pub(crate) az_acuan: RefCell<Option<Rc<Vec<Vec<[f64; 2]>>>>>,
    /// a52: (RL lantai lama, tinggi bench di bawahnya) saat Perdalam bukan kelipatan tinggi bench
    pub(crate) h_bawah: std::cell::Cell<Option<(f64, f64)>>,
    /// RL acuan bench sendiri ber-berm: Edit pit (acuan = berm terbawah pit lama). Desain baru: acuan = lantai / bibir, tanpa berm.
    pub(crate) berm0: std::cell::Cell<bool>,
    pub mode_o: RefCell<Option<String>>,
    /// `o.F` / `o.FA` genDown (Perdalam sump: lantai minimum = isian edzf, FA 0); None = PN().F / pFA
    pub f_o: std::cell::Cell<Option<(f64, f64)>>,
    /// `o.brk` benchStep turun (bench demi bench: irisan zona turun / bentuk yang diubah)
    pub brk: RefCell<Option<Paths>>,
    /// a23 `TER.z0` (RL lantai teratas, diselaraskan tiap genDown) dan tembolok `TER.rc` (terDown)
    pub ter_z0: std::cell::Cell<f64>,
    pub ter_rc: RefCell<HashMap<i64, Paths>>,
    /// simpan keadaan akhir showResult di `akhir` (a18 membandingkan beberapa desain)
    pub simpan_akhir: std::cell::Cell<bool>,
    pub akhir: RefCell<Option<Akhir>>,
}

/// hasil *Buat pit* dalam bentuk kerja (`curR()`): dipakai a18
pub(crate) struct Akhir {
    pub b: Vec<BenchK>,
    pub s: Vec<StrK>,
    pub foot: Vec<Vec<[f64; 2]>>,
    pub surf: Option<crate::permukaan_pit::Permukaan>,
    pub floors: Vec<Lantai>,
    pub zmin: f64,
    /// `R.vol.tot` (permukaan sebelum smVerify, seperti HTML)
    pub vol: f64,
}

impl<'a> Mesin<'a> {
    pub fn new(k: &'a Konteks, op: &'a Opsi) -> Self {
        Mesin {
            k,
            op,
            kl: Kl { o: k.o, cor: std::cell::Cell::new(k.corner), ujung_bulat: k.ujung_bulat },
            grids: k.topo.iter().collect(),
            tmk: RefCell::new(None),
            capg: RefCell::new(None),
            pend0: RefCell::new(Vec::new()),
            ta: RefCell::new(HashMap::new()),
            rdtmp: std::cell::Cell::new(false),
            rdinw: std::cell::Cell::new(false),
            smx: RefCell::new(None),
            cek_zj: std::cell::Cell::new(0),
            fold_on: std::cell::Cell::new(false),
            fin_hitop: std::cell::Cell::new(false),
            cek_vol: std::cell::Cell::new(f64::NAN),
            cek_putus: std::cell::Cell::new(0),
            cek_j: RefCell::new((None, None)),
            rp_o: std::cell::Cell::new(None),
            az_acuan: RefCell::new(None),
            h_bawah: std::cell::Cell::new(None),
            berm0: std::cell::Cell::new(false),
            mode_o: RefCell::new(None),
            f_o: std::cell::Cell::new(None),
            brk: RefCell::new(None),
            ter_z0: std::cell::Cell::new(f64::NAN),
            ter_rc: RefCell::new(HashMap::new()),
            simpan_akhir: std::cell::Cell::new(false),
            akhir: RefCell::new(None),
        }
    }
    pub fn ada_topo(&self) -> bool {
        !self.grids.is_empty()
    }
    /// `topoZ(E,N)` (topografi dikurangi permukaan kerja WS) dibungkus a14: dijepit ke CAPG bila ada
    pub fn topo_z(&self, e: f64, n: f64) -> f64 {
        let mut t = tin_pit::topo_z(&self.grids, e, n);
        if !t.is_finite() {
            return t;
        }
        for g in &self.k.ws {
            let z = tin_pit::grid_z(g, e, n);
            if z < t {
                t = z;
            }
        }
        match self.capg.borrow().as_ref() {
            Some(g) => {
                let c = g.z(e, n);
                if c < t { c } else { t }
            }
            None => t,
        }
    }
    /// a14 `capBuild()` (tanpa `__CAPOLD`, bukan mode edit): ≥ 2 area, area dengan RL atas berhingga
    pub(crate) fn cap_build(&self) {
        *self.capg.borrow_mut() = None;
        let ar = self.areas();
        if ar.len() < 2 {
            return;
        }
        let kl = &self.kl;
        let mut l: Vec<(f64, Vec<Vec<[f64; 2]>>, f64)> = Vec::new();
        let pas: Vec<Poli> = self.area_pa();
        for (ai, a) in ar.iter().enumerate() {
            let pa = pas[ai].clone();
            let t = self.a_top_of(a);
            if !t.is_finite() {
                continue;
            }
            let pa: Paths = pa.iter().filter(|r| c_area(r) > 0.0).cloned().collect();
            if pa.is_empty() {
                continue;
            }
            let zb = self.area_z_of(a);
            let p0 = self.prm_at(zb + 0.01);
            let o = if t > zb { kl.c_off(&pa, super::jalan::proj_dist(t - zb, &p0)) } else { pa };
            let p = self.prm_at(t + 0.01);
            let k = p.h / (p.a + p.b / p.n.max(1.0)).max(0.1);
            l.push((t, o.iter().filter(|r| c_area(r) > 0.0).map(|r| kl.ring_of(r)).collect(), k));
        }
        if l.is_empty() {
            return;
        }
        let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        for pa in &pas {
            for r in pa.iter() {
                for q in kl.ring_of(r) {
                    x0 = jmin(x0, q[0]);
                    x1 = jmax(x1, q[0]);
                    y0 = jmin(y0, q[1]);
                    y1 = jmax(y1, q[1]);
                }
            }
        }
        let (m, c) = (500.0, 2.0);
        x0 -= m;
        y0 -= m;
        x1 += m;
        y1 += m;
        let nx = ((x1 - x0) / c).ceil() as usize + 1;
        let ny = ((y1 - y0) / c).ceil() as usize + 1;
        let mut z = vec![0f32; nx * ny];
        for j in 0..ny {
            for i in 0..nx {
                let (x, y) = (x0 + i as f64 * c, y0 + j as f64 * c);
                let mut v = f64::INFINITY;
                for q in &l {
                    let w = q.0 + q.2 * super::cap::jarak(&q.1, x, y);
                    if w < v {
                        v = w;
                    }
                }
                z[j * nx + i] = v as f32;
            }
        }
        *self.capg.borrow_mut() = Some(super::cap::CapG { x0, y0, c, nx, ny, z, l: l.iter().map(|q| (q.0, q.2)).collect() });
    }

    // ------------------------------------------------------------ parameter (a4 + a62)

    /// `PN()`
    pub(crate) fn pn(&self) -> Prm {
        let k = self.k;
        let or = |v: f64, d: f64| if v == 0.0 || v.is_nan() { d } else { v };
        Prm { h: or(k.num("pH"), 5.0), aa: or(k.num("pA"), 68.0), b: 0f64.max(or(k.num("pB"), 0.0)), n: 1f64.max(klip::js_round(or(k.num("pN"), 1.0))), a: 0.0 }
    }
    /// `PN().H` (`H0()`)
    pub(crate) fn pn_h(&self) -> f64 {
        self.pn().h
    }
    /// `PN().F` (lebar lantai minimum)
    pub(crate) fn pn_f(&self) -> f64 {
        let v = self.k.num("pF");
        if v.is_nan() { 0.0 } else { v }
    }
    pub(crate) fn proj(h: f64, aa: f64) -> f64 {
        h / crate::jsmath::tan(jmin(aa, 88.9) * PI / 180.0)
    }
    fn sect_nm(&self, nm: &str) -> Option<&Sektor> {
        self.k.sect.iter().find(|s| s.nm == nm)
    }
    /// gbB (a62): lebar berm tipe Standar / Catch (GBH bawaan sesi baru: Standar = pB, Catch = maks(2·pB, 8))
    fn gb_b(&self, o: &Ovr) -> f64 {
        let b = {
            let v = self.k.num("pB");
            if v == 0.0 || v.is_nan() { 4.0 } else { v }
        };
        match (o.bt.as_str(), self.k.gbh) {
            ("std", Some(g)) => return g[0],
            ("catch", Some(g)) => return g[1],
            _ => {}
        }
        match o.bt.as_str() {
            "std" => b,
            "catch" => jmax(b * 2.0, 8.0),
            "none" => 0.0,
            _ => f64::NAN,
        }
    }
    /// `prmAt(z)` = a4 prmAt dibungkus a62 (baris per bench: zona, tipe berm, muka)
    pub fn prm_at(&self, z: f64) -> Prm {
        let mut p = self.pn();
        for o in &self.k.ovr {
            if o.z0.is_finite() && o.z1.is_finite() && z >= o.z0.min(o.z1) - 1e-6 && z < o.z0.max(o.z1) - 1e-6 {
                if o.a.is_finite() && o.a > 0.0 {
                    p.aa = o.a;
                }
                if o.b.is_finite() && o.b >= 0.0 {
                    p.b = o.b;
                }
                if o.n.is_finite() && o.n >= 1.0 {
                    p.n = klip::js_round(o.n);
                }
            }
        }
        p.a = Self::proj(p.h, p.aa);
        // a62
        for o in &self.k.ovr {
            if !o.bench || !(z >= o.z0 - 1e-6 && z < o.z1 - 1e-6) {
                continue;
            }
            if !o.zn.is_empty()
                && let Some(s) = self.sect_nm(&o.zn)
            {
                if !o.a.is_finite() && s.a.is_finite() && s.a > 0.0 {
                    p.aa = s.a;
                }
                if o.bt.is_empty() && s.b.is_finite() && s.b >= 0.0 {
                    p.b = s.b;
                }
                if o.bt.is_empty() && s.n.is_finite() && s.n >= 1.0 {
                    p.n = klip::js_round(s.n);
                }
            }
            if !o.bt.is_empty() {
                p.b = if o.bt == "none" {
                    0.0
                } else if o.b_.is_finite() && o.b_ >= 0.0 {
                    o.b_
                } else {
                    self.gb_b(o)
                };
                p.n = 1.0;
            }
            if o.a.is_finite() && o.a > 0.0 {
                p.aa = o.a;
            }
        }
        p.a = Self::proj(p.h, p.aa);
        if let Some((fz, h)) = self.h_bawah.get()
            && z < fz + 0.01
        {
            p.h = h;
            p.a = Self::proj(h, p.aa);
        }
        p
    }
    /// a52 (`runDeepen`): tinggi bench supaya `n` bench tepat sampai RL target; None = tinggi bench biasa sudah pas
    pub(crate) fn bagi_rata(&self, z: f64, zt: f64) -> Option<f64> {
        let (h, d) = (self.prm_at(z - 0.01).h, z - zt);
        let h2 = d / (d / h - 1e-6).ceil().max(1.0);
        (h2.is_finite() && (h2 - h).abs() >= 0.01).then_some(h2)
    }
    pub(crate) fn gb_row_at(&self, z: f64) -> Option<&Ovr> {
        self.k.ovr.iter().find(|o| o.bench && z >= o.z0 - 1e-6 && z < o.z1 - 1e-6)
    }
    pub(crate) fn gb_row_a(&self, o: Option<&Ovr>) -> f64 {
        let Some(o) = o else { return f64::NAN };
        if o.a.is_finite() && o.a > 0.0 {
            return o.a;
        }
        if !o.zn.is_empty()
            && let Some(s) = self.sect_nm(&o.zn)
            && s.a.is_finite()
            && s.a > 0.0
        {
            return s.a;
        }
        f64::NAN
    }
    pub(crate) fn gb_row_b(&self, o: Option<&Ovr>) -> f64 {
        let Some(o) = o else { return f64::NAN };
        if !o.bt.is_empty() {
            return if o.bt == "none" {
                0.0
            } else if o.b_.is_finite() && o.b_ >= 0.0 {
                o.b_
            } else {
                self.gb_b(o)
            };
        }
        if !o.zn.is_empty()
            && let Some(s) = self.sect_nm(&o.zn)
            && s.b.is_finite()
            && s.b >= 0.0
        {
            return s.b;
        }
        f64::NAN
    }
    /// `secAt(z)`
    pub(crate) fn sec_at(&self, z: f64) -> Vec<&Sektor> {
        self.k.sect.iter().filter(|s| !(s.z0.is_finite() && z < s.z0 - 1e-6) && !(s.z1.is_finite() && z >= s.z1 - 1e-6)).collect()
    }
    /// `pB(p,z)` = a9 pB dibungkus a62
    pub fn p_b(&self, p: &Prm, z: f64) -> Prm {
        if let Some(o) = self.gb_row_at(z - 0.01) {
            let b = self.gb_row_b(Some(o));
            if !b.is_nan() {
                let mut q = p.clone();
                q.b = b;
                q.n = 1.0;
                return q;
            }
        }
        if let Some(up) = self.gb_row_at(z + 0.01)
            && (!up.bt.is_empty() || !up.zn.is_empty())
        {
            let bs = self.prm_at(z - 0.01);
            let mut q = p.clone();
            q.b = bs.b;
            q.n = bs.n;
            return self.p_b0(&q, z);
        }
        self.p_b0(p, z)
    }
    fn p_b0(&self, p: &Prm, z: f64) -> Prm {
        let s = self.sec_at(z);
        let mut m = p.b;
        for x in &s {
            m = jmax(m, if x.b.is_finite() { x.b } else { 0.0 });
        }
        for x in self.k.saz.iter().filter(|x| x.di_rl(z - 0.01)) {
            m = jmax(m, if x.b.is_finite() { x.b } else { 0.0 });
        }
        let n: Vec<f64> = s.iter().map(|x| x.n).filter(|v| v.is_finite() && *v >= 1.0).collect();
        let mut q = p.clone();
        if m > p.b {
            q.b = m;
        }
        if !n.is_empty() {
            q.n = klip::js_round(n.iter().fold(p.n, |a, &b| jmin(a, b)));
        }
        q
    }
    /// `isBerm(zc,zref,p)`
    pub fn is_berm(&self, zc: f64, zref: f64, p: &Prm) -> bool {
        let k = klip::js_round((zc - zref) / p.h);
        p.b > 0.0 && (k != 0.0 || self.berm0.get() || self.k.base.mode == "topo") && k % p.n == 0.0
    }

    // ------------------------------------------------------------ operasi poligon (a9)

    /// `tidy(P)`: tutup takik & buang taji kecil (radius psm, bulat bila > 0,65 m)
    pub fn tidy(&self, p: &Poli) -> Poli {
        if p.is_empty() {
            return p.clone();
        }
        let v = self.k.num("psm");
        let r = jmax(0.3, if v == 0.0 || v.is_nan() { 0.0 } else { v });
        let k0 = self.kl.cor.get();
        self.kl.cor.set(if r > 0.65 { Sudut::Round } else { k0 });
        let kl = &self.kl;
        let q = kl.c_off(&kl.c_off(p, r), -r);
        let q = kl.c_off(&kl.c_off(&q, -r), r);
        self.kl.cor.set(k0);
        if q.is_empty() { p.clone() } else { Rc::new(q) }
    }
    /// `offS(P,sg,z,which,p)` = a9 offS dibungkus a62 (muka / berm per bench)
    pub fn off_s(&self, p: &Poli, sg: f64, z: f64, which_a: bool, pr: &Prm) -> Poli {
        let kl = &self.kl;
        if !which_a {
            let b = self.gb_row_b(self.gb_row_at(z - 0.01));
            if !b.is_nan() {
                let x = if b > 0.0 { Rc::new(kl.c_off(p, sg * b)) } else { Rc::new((**p).clone()) };
                return self.tidy(&x);
            }
        } else {
            let zz = if sg > 0.0 { z + 0.01 } else { z - 0.01 };
            let aa = self.gb_row_a(self.gb_row_at(zz));
            if !aa.is_nan() {
                let h = self.prm_at(zz).h;
                let a = Self::proj(h, aa);
                let x = if a > 0.0 { Rc::new(kl.c_off(p, sg * a)) } else { Rc::new((**p).clone()) };
                return self.tidy(&x);
            }
        }
        if self.az_aktif() {
            let zz = if which_a && sg > 0.0 { z + 0.01 } else { z - 0.01 };
            return self.off_var(p, sg, zz, which_a, pr.h, if which_a { pr.a } else { pr.b });
        }
        // a9 offS
        let dflt = if which_a { pr.a } else { pr.b };
        let mut r: Poli = if dflt > 0.0 { Rc::new(kl.c_off(p, sg * dflt)) } else { Rc::new((**p).clone()) };
        let s = self.sec_at(z);
        if s.is_empty() {
            return r;
        }
        for x in s {
            let v = if which_a && x.a.is_finite() && x.a > 0.0 {
                Some(pr.h / crate::jsmath::tan(jmin(x.a, 88.9) * PI / 180.0))
            } else if !which_a && x.b.is_finite() && x.b >= 0.0 {
                Some(x.b)
            } else {
                None
            };
            let Some(v) = v else { continue };
            let reg = vec![kl.to_c(&x.ring)];
            let ri: Paths = if v > 0.0 { kl.c_off(p, sg * v) } else { (**p).clone() };
            r = Rc::new(kl.c_union(&kl.c_diff(&r, &reg), &kl.c_inter(&ri, &reg)));
        }
        self.tidy(&r)
    }
    /// `topoFit(P,z)`: garis bench dekat kontur topo RL z (≤ ptf) mengikuti topo
    pub fn topo_fit(&self, p: &Poli, z: f64) -> Poli {
        let d = {
            let v = self.k.num("ptf");
            if v.is_nan() { 0.0 } else { v }
        };
        if d <= 0.0 || p.is_empty() || !self.ada_topo() {
            return p.clone();
        }
        let c = 0.5f64.max(1.5f64.min(self.grids[0].cell));
        let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        for r in p.iter() {
            for q in r {
                let (x, y) = (q.x as f64 / CS + self.k.o[0], q.y as f64 / CS + self.k.o[1]);
                if x < x0 {
                    x0 = x;
                }
                if x > x1 {
                    x1 = x;
                }
                if y < y0 {
                    y0 = y;
                }
                if y > y1 {
                    y1 = y;
                }
            }
        }
        x0 -= d + 2.0;
        x1 += d + 2.0;
        y0 -= d + 2.0;
        y1 += d + 2.0;
        let kl = &self.kl;
        let mut rs: Paths = Vec::new();
        let mut y = y0;
        while y < y1 {
            let mut xs: Option<f64> = None;
            let mut x = x0;
            while x <= x1 + c {
                let mut ok = false;
                if x <= x1 {
                    let tz = self.topo_z(x + c / 2.0, y + c / 2.0);
                    ok = tz.is_finite() && tz < z - 0.05;
                }
                if ok && xs.is_none() {
                    xs = Some(x);
                } else if !ok && let Some(a) = xs {
                    rs.push(kl.to_c(&[[a, y], [x, y], [x, y + c], [a, y + c]]));
                    xs = None;
                }
                x += c;
            }
            y += c;
        }
        if rs.is_empty() {
            return p.clone();
        }
        let k0 = kl.cor.get();
        kl.cor.set(Sudut::Round);
        let a = kl.c_bool(&rs, &Vec::new(), ClipType::Union);
        let pd = kl.c_off(p, d);
        let a = kl.c_inter(&a, &pd);
        if a.is_empty() {
            kl.cor.set(k0);
            return p.clone();
        }
        let u = kl.c_union(p, &a);
        let u = kl.c_off(&kl.c_off(&u, d / 2.0), -d / 2.0);
        let u = kl.c_inter(&u, &pd);
        let u = kl.c_off(&kl.c_off(&u, -0.5), 0.5);
        kl.cor.set(k0);
        let u = c_clean(&clipper::clean_polygons(&u, 0.2 * CS), 2.0);
        if u.is_empty() { p.clone() } else { Rc::new(kl.c_union(&u, p)) }
    }
    /// `topoMask()`: batas sel grid topografi yang punya RL (cache TMK; sudut = sudut saat cache pertama dihitung)
    fn topo_mask(&self) -> Paths {
        if let Some(m) = self.tmk.borrow().as_ref() {
            return m.clone();
        }
        let kl = &self.kl;
        let k0 = kl.cor.get();
        kl.cor.set(self.k.sudut_cache);
        let mut u: Paths = Vec::new();
        for g in &self.grids {
            let mut r: Paths = Vec::new();
            for j in 0..g.ny {
                let mut i0: i64 = -1;
                for i in 0..=g.nx {
                    let ok = i < g.nx && !g.z[j * g.nx + i].is_nan();
                    if ok && i0 < 0 {
                        i0 = i as i64;
                    } else if !ok && i0 >= 0 {
                        let x0 = g.x0 + (i0 as f64 - 0.5) * g.cell;
                        let x1 = g.x0 + (i as f64 - 0.5) * g.cell;
                        let y0 = g.y0 + (j as f64 - 0.5) * g.cell;
                        r.push(kl.to_c(&[[x0, y0], [x1, y0], [x1, y0 + g.cell], [x0, y0 + g.cell]]));
                        i0 = -1;
                    }
                }
            }
            let p = if r.is_empty() { Vec::new() } else { kl.c_bool(&r, &Vec::new(), ClipType::Union) };
            let p = kl.c_off(&p, -g.cell);
            u = if u.is_empty() { p } else { kl.c_union(&u, &p) };
        }
        kl.cor.set(k0);
        *self.tmk.borrow_mut() = Some(u.clone());
        u
    }
    /// `inTopo(P,z,warn)`
    pub(crate) fn in_topo(&self, p: &Poli, z: f64, warn: &mut Vec<String>) -> Poli {
        if !self.ada_topo() {
            return p.clone();
        }
        let m = self.topo_mask();
        if m.is_empty() {
            return p.clone();
        }
        let q = self.kl.c_inter(p, &m);
        let (mut a0, mut a1) = (0.0, 0.0);
        for r in p.iter() {
            a0 += c_area(r);
        }
        for r in &q {
            a1 += c_area(r);
        }
        if a0 - a1 > 5.0 {
            let w = format!(
                "Pit mencapai tepi data topografi mulai RL {} — dinding dipotong di batas topo. Perluas topografi agar desain benar.",
                klip::js_angka(z)
            );
            if !warn.iter().any(|x| x.contains("tepi data topografi")) {
                warn.push(w);
            }
        }
        Rc::new(q)
    }
    /// `topoAbove(z)`: daerah yang topo-nya ≥ z − 0,3 (cache BASE._ta)
    pub fn topo_above(&self, z: f64) -> Paths {
        let key = klip::js_round(z * 100.0) as i64;
        if let Some(u) = self.ta.borrow().get(&key) {
            return u.clone();
        }
        let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        // a9:292 kotak batas dari src SEMUA area (areas())
        for p in self.areas().iter().flat_map(|a| a.src.iter()) {
            x0 = jmin(x0, p[0]);
            x1 = jmax(x1, p[0]);
            y0 = jmin(y0, p[1]);
            y1 = jmax(y1, p[1]);
        }
        let m = 20.0;
        x0 -= m;
        y0 -= m;
        x1 += m;
        y1 += m;
        let c = 1.5;
        let nx = ((x1 - x0) / c).ceil() as i64;
        let ny = ((y1 - y0) / c).ceil() as i64;
        let kl = &self.kl;
        let mut r: Paths = Vec::new();
        for j in 0..ny {
            let y = y0 + (j as f64 + 0.5) * c;
            let mut i0: i64 = -1;
            for i in 0..=nx {
                let mut ok = false;
                if i < nx {
                    let t = self.topo_z(x0 + (i as f64 + 0.5) * c, y);
                    ok = t.is_finite() && t >= z - 0.3;
                }
                if ok && i0 < 0 {
                    i0 = i;
                } else if !ok && i0 >= 0 {
                    let (xa, xb) = (x0 + i0 as f64 * c, x0 + i as f64 * c);
                    r.push(kl.to_c(&[[xa, y - c / 2.0], [xb, y - c / 2.0], [xb, y + c / 2.0], [xa, y + c / 2.0]]));
                    i0 = -1;
                }
            }
        }
        let k0 = kl.cor.get();
        kl.cor.set(self.k.sudut_cache);
        let mut u = if r.is_empty() { Vec::new() } else { kl.c_bool(&r, &Vec::new(), ClipType::Union) };
        if !u.is_empty() {
            u = kl.c_off(&kl.c_off(&u, 1.0), -1.0);
            u = c_clean(&kl.simplify(&u), 0.0);
            u.retain(|r| c_area(r) > 50.0);
        }
        kl.cor.set(k0);
        self.ta.borrow_mut().insert(key, u.clone());
        u
    }
    /// `crestOut(P,zc)`: crest seluruhnya di atas topo (setiap titik genap)
    pub(crate) fn crest_out(&self, p: &Paths, zc: f64) -> bool {
        if !self.ada_topo() {
            return false;
        }
        for r in p {
            let mut k = 0;
            while k < r.len() {
                let q = r[k];
                let tz = self.topo_z(q.x as f64 / CS + self.k.o[0], q.y as f64 / CS + self.k.o[1]);
                if tz.is_finite() && tz > zc - 0.01 {
                    return false;
                }
                k += 2;
            }
        }
        true
    }

    // ------------------------------------------------------------ bentuk awal & bench

    /// `areaP(a)` (a3): garis urat → cLineBuf selebar `a.w` (urat tambahan) / `vw`; poligon → SimplifyPolygons + cClean
    pub(crate) fn area_p(&self, b: &super::Base) -> Poli {
        let kl = &self.kl;
        let w = if b.vein && b.w > 0.0 {
            b.w
        } else {
            let v = self.k.num("vw");
            if v == 0.0 || v.is_nan() { 10.0 } else { v }
        };
        Rc::new(if b.kind == "line" { kl.c_line_buf(&b.src, w) } else { c_clean(&kl.simplify(&vec![kl.to_c(&b.src)]), 0.0) })
    }
    /// `a.PA` tiap area sesudah `baseApply` = areaP lalu `veinMerge` (a3): dasar urat (BASE + urat tambahan) pada RL sama
    /// digabung (closing morfologi selebar `vgap`, bawaan 20 m — tidak tersimpan di project); tiap lantai terpisah dimiliki
    /// urat yang punya jalan (selain itu anggota pertama), urat lain mendapat PA kosong.
    pub(crate) fn area_pa(&self) -> Vec<Poli> {
        let ar = self.areas();
        let mut pa: Vec<Poli> = ar.iter().map(|a| self.area_p(a)).collect();
        if !ar.iter().any(|a| a.vein) {
            return pa;
        }
        let kl = &self.kl;
        // `+$('vgap').value||0`: isian tidak tersimpan di project → nilai bawaan input 20 m
        let g = if self.k.isian.iter().any(|(k, _)| k == "vgap") { self.k.num("vgap") } else { 20.0 };
        let g = if g.is_nan() { 0.0 } else { g };
        let mut grp: Vec<(i64, Vec<usize>)> = Vec::new();
        for (i, a) in ar.iter().enumerate() {
            if i > 0 && !a.vein {
                continue;
            }
            let k = klip::js_round(self.area_z_of(a) * 100.0) as i64;
            match grp.iter_mut().find(|q| q.0 == k) {
                Some(q) => q.1.push(i),
                None => grp.push((k, vec![i])),
            }
        }
        for (_, l) in grp {
            if l.len() < 2 {
                continue;
            }
            let mut u: Paths = Vec::new();
            for &i in &l {
                u = if u.is_empty() { (*pa[i]).clone() } else { kl.c_union(&u, &pa[i]) };
            }
            if g > 0.0 {
                let c0 = kl.cor.get();
                kl.cor.set(Sudut::Round);
                let m = kl.c_off(&kl.c_off(&u, g / 2.0), -g / 2.0);
                kl.cor.set(c0);
                if !m.is_empty() {
                    u = kl.c_union(&u, &m);
                }
            }
            let own: Vec<(usize, Poli)> = l.iter().map(|&i| (i, self.area_p(ar[i]))).collect();
            let mut baru: Vec<Paths> = vec![Vec::new(); l.len()];
            let outs: Vec<&crate::clipper::Path> = u.iter().filter(|r| c_area(r) > 0.0).collect();
            let holes: Vec<&crate::clipper::Path> = u.iter().filter(|r| c_area(r) <= 0.0).collect();
            for r in outs {
                let rr = kl.ring_of(r);
                let mut comp: Paths = vec![r.clone()];
                for h in &holes {
                    let p0 = kl.ring_of(&vec![h[0]])[0];
                    if klip::in_poly(p0, &rr) {
                        comp.push((*h).clone());
                    }
                }
                let mem: Vec<usize> = (0..own.len()).filter(|&j| !kl.c_inter(&own[j].1, &vec![r.clone()]).is_empty()).collect();
                let host = mem.iter().copied().find(|&j| !ar[own[j].0].no_ramp).or(mem.first().copied()).unwrap_or(0);
                baru[host].extend(comp);
            }
            for (j, &i) in l.iter().enumerate() {
                pa[i] = Rc::new(std::mem::take(&mut baru[j]));
            }
        }
        pa
    }
    /// `areas()` = [BASE, ...BASE.extra]
    pub(crate) fn areas(&self) -> Vec<&super::Base> {
        std::iter::once(&self.k.base).chain(self.k.base.extra.iter()).collect()
    }
    /// `baseApply` (a3): BASE.P = gabungan areaP semua area (satu area → areaP BASE)
    pub fn base_p(&self) -> Poli {
        let mut pu: Option<Poli> = None;
        for a in self.areas() {
            let pa = self.area_p(a);
            pu = Some(match pu {
                Some(u) if !u.is_empty() => Rc::new(self.kl.c_union(&u, &pa)),
                _ => pa,
            });
        }
        pu.unwrap_or_default()
    }
    /// `areaZ(a)`: area tambahan tanpa z → BASE.z; dari dasar: RL bawah area yang lebih tinggi menaikkan lantai
    pub(crate) fn area_z_of(&self, a: &super::Base) -> f64 {
        let base = &self.k.base;
        let z = if std::ptr::eq(a, base) || !a.z.is_finite() { base.z } else { a.z };
        if base.mode == "bot" {
            let b = self.a_bot_of(a);
            if b.is_finite() && b > z {
                return b;
            }
        }
        z
    }
    pub(crate) fn a_bot_of(&self, a: &super::Base) -> f64 {
        let v = if a.z_bot.is_finite() { a.z_bot } else { self.k.pfloat("pZmin") };
        if v.is_finite() { v } else { f64::NAN }
    }
    pub(crate) fn a_top_of(&self, a: &super::Base) -> f64 {
        let v = if a.z_top.is_finite() { a.z_top } else { self.k.pfloat("pZmax") };
        if v.is_finite() { v } else { f64::NAN }
    }
    /// `startSet()` tanpa CL: lantai per area (topoFit), digabung per RL (dibulatkan 0,01 m), urut naik
    pub(crate) fn start_set(&self) -> Vec<Lantai> {
        let mut g: Vec<(i64, Lantai)> = Vec::new();
        let pas = self.area_pa();
        for (ai, a) in self.areas().into_iter().enumerate() {
            let pa = pas[ai].clone();
            if pa.is_empty() {
                continue;
            }
            let z = self.area_z_of(a);
            let p = self.topo_fit(&pa, z);
            let k = (z * 100.0).round() as i64;
            match g.iter_mut().find(|q| q.0 == k) {
                Some(q) => q.1.p = Rc::new(self.kl.c_union(&q.1.p, &p)),
                None => g.push((k, Lantai { z, p })),
            }
        }
        let mut l: Vec<Lantai> = g.into_iter().map(|q| q.1).collect();
        l.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap_or(std::cmp::Ordering::Equal));
        l
    }
    /// `areaZ(a)` untuk BASE
    pub(crate) fn area_z(&self) -> f64 {
        let z = self.k.base.z;
        let b = self.a_bot();
        if b.is_finite() && b > z { b } else { z }
    }
    pub(crate) fn a_bot(&self) -> f64 {
        let b = &self.k.base;
        let v = if b.z_bot.is_finite() { b.z_bot } else { self.k.pfloat("pZmin") };
        if v.is_finite() { v } else { f64::NAN }
    }
    pub(crate) fn a_top(&self) -> f64 {
        let b = &self.k.base;
        let v = if b.z_top.is_finite() { b.z_top } else { self.k.pfloat("pZmax") };
        if v.is_finite() { v } else { f64::NAN }
    }

    /// `benchStep(st,ramps,o)` naik, tanpa jalan / batas pit final
    fn bench_step(&self, p0: &Poli, z: f64, zref: f64) -> Langkah {
        let p = self.prm_at(z + 0.01);
        let (a, h) = (p.a, p.h);
        let mut warn = Vec::new();
        let (z0, z1) = (z, z + h);
        let _ = a;
        let main = self.off_s(p0, 1.0, z, true, &p);
        if main.is_empty() {
            return Langkah { bench: None, next: None, warn, stop: Some("habis") };
        }
        // tanpa jalan: add = [] → crest = main
        let crest = self.topo_fit(&main, z1);
        let crest = self.in_topo(&crest, z1, &mut warn);
        if crest.is_empty() {
            return Langkah { bench: None, next: None, warn, stop: Some("topo") };
        }
        let berm = self.is_berm(z1, zref, &self.p_b(&p, z1));
        let bench = BenchK { zt: z0, zc: z1, toe: p0.clone(), crest: crest.clone(), berm, a: p.aa, toe0: None, sp0: None, roads: Vec::new(), join: f64::NAN, fa: None };
        let nt = if berm { self.off_s(&crest, 1.0, z1, false, &p) } else { crest };
        Langkah { bench: Some(bench), next: Some((nt, z1)), warn, stop: None }
    }

    /// `genUp(P0,z0,o)` + pemoles a27 (__NOPOL)
    fn gen_up(&self, p0: Poli, z0: f64, zmax: f64, kait: &mut dyn FnMut(&Jejak)) -> (Vec<BenchK>, Vec<String>) {
        self.gen_up_pend(p0, z0, zmax, Vec::new(), kait)
    }
    /// genUp dengan `o.pend` (startSet multi-area): lantai area yang lebih tinggi digabung ke bench saat RL-nya tercapai
    /// (benchStep a9: `q.z <= st.z + 0.01` → cUnion)
    pub(crate) fn gen_up_pend(&self, p0: Poli, z0: f64, zmax: f64, mut pend: Vec<Lantai>, kait: &mut dyn FnMut(&Jejak)) -> (Vec<BenchK>, Vec<String>) {
        if self.lnk().is_some() {
            // a26 jalan penghubung: jepitan hanya ada di jalur benchStep lengkap
            let o = super::jalan::OpsiBs { zref: z0, zmax, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
            *self.pend0.borrow_mut() = pend;
            let r = self.gen_up_pol(p0, z0, Vec::new(), &o, &mut |st, _, r| kait(&jejak_bs(st, r)));
            self.pend0.borrow_mut().clear();
            return r.map(|r| (r.b, r.warn)).unwrap_or_else(|e| (Vec::new(), vec![e]));
        }
        let mut b: Vec<BenchK> = Vec::new();
        let mut warn: Vec<String> = Vec::new();
        let (mut st_p, mut st_z) = (p0, z0);
        for i in 0..150 {
            if !pend.is_empty() {
                let mut keep = Vec::new();
                for q in pend.drain(..) {
                    if q.z <= st_z + 0.01 {
                        st_p = if st_p.is_empty() { q.p } else { Rc::new(self.kl.c_union(&st_p, &q.p)) };
                    } else {
                        keep.push(q);
                    }
                }
                pend = keep;
            }
            let r = self.bench_step(&st_p, st_z, z0);
            kait(&Jejak {
                up: true,
                z: st_z,
                p: &st_p,
                pend: pend.len(),
                stop: r.stop,
                toe: r.bench.as_ref().map(|x| &*x.toe),
                crest: r.bench.as_ref().map(|x| &*x.crest),
                berm: r.bench.as_ref().map(|x| x.berm),
                next: r.next.as_ref().map(|x| &*x.0),
                warn: &r.warn,
                fc: None,
                next_fc: None,
            });
            for w in &r.warn {
                let k = hapus_rl(w);
                if !warn.iter().any(|x| hapus_rl(x) == k) {
                    warn.push(w.clone());
                }
            }
            if r.stop.is_some() {
                break;
            }
            let bench = r.bench.unwrap();
            let zc = bench.zc;
            let crest = bench.crest.clone();
            b.push(bench);
            if zmax.is_finite() && zc >= zmax - 1e-6 {
                break;
            }
            if self.ada_topo() {
                if self.crest_out(&crest, zc) {
                    break;
                }
            } else if i >= 9 {
                warn.push("Tanpa topografi dan tanpa batas RL atas: dibuat 10 bench.".into());
                break;
            }
            let (np, nz) = r.next.unwrap();
            if np.is_empty() {
                break;
            }
            st_p = np;
            st_z = nz;
        }
        // regrade & taji jalan (a9:124-144): tanpa jalan tidak berbuat apa-apa
        if !self.op.no_pol {
            self.polish(&mut b);
        }
        (b, warn)
    }
    /// a27:36 pemoles cincin: tutup-buka morfologi r = 1,5 m (miter) pada toe & crest, cache per objek
    pub(crate) fn polish(&self, b: &mut [BenchK]) {
        let r = 1.5;
        let kl = &self.kl;
        let k0 = kl.cor.get();
        kl.cor.set(Sudut::Miter);
        let mut done: HashMap<*const Paths, Poli> = HashMap::new();
        let mut pol = |x: &Poli| -> Poli {
            if x.is_empty() {
                return x.clone();
            }
            if let Some(v) = done.get(&Rc::as_ptr(x)) {
                return v.clone();
            }
            let y = kl.c_off(&kl.c_off(x, r), -r);
            let y = kl.c_off(&kl.c_off(&y, -r), r);
            let a0: f64 = x.iter().fold(0.0, |t, q| t + c_area(q));
            let a1: f64 = y.iter().fold(0.0, |t, q| t + c_area(q));
            let out = if !y.is_empty() && (a1 - a0).abs() < 0.03 * a0.abs() + 50.0 { Rc::new(y) } else { x.clone() };
            done.insert(Rc::as_ptr(x), out.clone());
            out
        };
        for q in b.iter_mut() {
            q.toe = pol(&q.toe);
            q.crest = pol(&q.crest);
        }
        kl.cor.set(k0);
    }

    /// `runNew()` cabang dari dasar (tanpa jalan) → `rlTrim` → `showResult`
    pub fn run_new(&self, kait: &mut dyn FnMut(&Jejak)) -> Result<Hasil, String> {
        // a14 pembungkus runNew: capBuild
        self.cap_build();
        // a23 pembungkus runNew: ringkasan lantai bertingkat di atas info hasil
        if self.ter().is_some() {
            let inf = self.ter_info();
            // terZ0(): RL lantai teratas awal (genDown menyetel ulang); dari dasar genDown tidak jalan, terRoad tetap memakainya
            self.ter_z0.set(self.ter_z0_awal());
            return self.run_new0(kait).map(|mut h| {
                h.info.insert(0, inf);
                h
            });
        }
        self.run_new0(kait).map(|mut h| {
            if let Some([l, g, z0, zt]) = self.lnk_info() {
                h.info.insert(0, format!("Jalan penghubung dua lantai: {} m, naik {}% dari RL {} sampai RL {} di tengah, lalu turun ke lantai seberang.", klip::f1(l), klip::f1(g), klip::f1(z0), klip::f1(zt)));
            }
            h
        })
    }
    fn run_new0(&self, kait: &mut dyn FnMut(&Jejak)) -> Result<Hasil, String> {
        let base_p = self.base_p();
        let top = self.a_top();
        let zmax = if top.is_finite() { top } else { f64::NAN };
        if self.k.base.mode == "top" {
            return self.run_top(base_p, zmax, kait);
        }
        if self.k.base.mode == "topo" {
            return self.run_topo(base_p, kait);
        }
        if self.k.base.mode != "bot" {
            return Err(format!("belum diport: mode bentuk awal \"{}\"", self.k.base.mode));
        }
        if !self.k.base.extra.is_empty() {
            return self.run_multi(base_p, kait);
        }
        // startSet
        let z = self.area_z();
        let p = self.topo_fit(&base_p, z);
        if let Some(fin) = self.batas_fin() {
            return self.run_stage(&fin, p, z, zmax, base_p, kait);
        }
        let floors = vec![Lantai { z, p: p.clone() }];
        if self.k.ron {
            return self.run_new_jalan(p, z, zmax, floors, base_p);
        }
        let (b, mut warn) = self.gen_up(p, z, zmax, kait);
        let zmin = z;
        // jalan ke dalam (rampInward) hanya bila ada jalan
        let b = self.rl_trim(b, &mut warn);
        self.show_result(b, &floors, warn, zmin, (*base_p).clone(), None)
    }
    /// `runNew()` ≥ 2 area (BASE.extra) dari dasar: startSet (lantai per RL area) → genUp dengan pend (± jalan per area,
    /// ± staging) → rlTrim → showResult. Mode puncak / topo ditangani run_top / run_topo.
    fn run_multi(&self, base_p: Poli, kait: &mut dyn FnMut(&Jejak)) -> Result<Hasil, String> {
        let ar = self.areas();
        if let Some(fin) = self.batas_fin() {
            let z = self.area_z();
            let tops: Vec<f64> = ar.iter().map(|a| self.a_top_of(a)).collect();
            let zmax = if tops.iter().all(|t| t.is_finite()) { tops.iter().cloned().fold(f64::MIN, f64::max) } else { f64::NAN };
            return self.run_stage(&fin, Rc::new(Vec::new()), z, zmax, base_p, kait);
        }
        let floors = self.start_set();
        let Some(f0) = floors.first() else {
            return Err("tidak ada area".into());
        };
        let (z0, p0) = (f0.z, f0.p.clone());
        let pend: Vec<Lantai> = floors[1..].iter().map(|q| Lantai { z: q.z, p: q.p.clone() }).collect();
        let tops: Vec<f64> = ar.iter().map(|a| self.a_top_of(a)).collect();
        let zmax = if tops.iter().all(|t| t.is_finite()) { tops.iter().cloned().fold(f64::MIN, f64::max) } else { f64::NAN };
        if self.k.ron && ar.iter().any(|a| !a.no_ramp) {
            // jalan per area (rampsInit semua area) — genUp / rampInward dengan o.pend = ss.pend
            *self.pend0.borrow_mut() = pend;
            let r = self.run_new_jalan(p0, z0, zmax, floors, base_p);
            self.pend0.borrow_mut().clear();
            return r;
        }
        let (b, mut warn) = self.gen_up_pend(p0, z0, zmax, pend, kait);
        let b = self.rl_trim(b, &mut warn);
        self.show_result(b, &floors, warn, z0, (*base_p).clone(), None)
    }
    /// `runNew()` cabang dari dasar DENGAN jalan: genUp (a92) → jalan ke dalam (rampInward; gagal → jalan ke luar
    /// dengan peringatan) → rlTrim → showResult
    fn run_new_jalan(&self, p: Poli, z: f64, zmax: f64, floors: Vec<Lantai>, base_p: Poli) -> Result<Hasil, String> {
        use super::jalan::OpsiBs;
        let ramps = self.ramps_init(&base_p);
        let o = OpsiBs { zref: z, zmax, zmin: f64::NAN, clamp: None, inward: false, no_k: false, fin: None, proj: None };
        let (r, _) = self.gen_up_a92(p.clone(), z, ramps, &o, &mut |_, _, _| {})?;
        let (mut b, mut warn, mut floors, mut zmin) = (r.b, r.warn, floors, z);
        if b.iter().any(|q| !q.roads.is_empty()) {
            match self.ramp_inward(&p, z, &floors, &base_p, &b, zmax, &mut |_, _, _| {}) {
                Ok(Some((b2, w2, f2, z2))) => {
                    b = b2;
                    warn = w2;
                    floors = f2;
                    zmin = z2;
                }
                Ok(None) => {}
                Err(e) => warn.push(format!("ℹ Jalan ke dalam gagal dibuat di bentuk ini ({e}) — dipakai jalan ke luar (lantai tetap).")),
            }
        }
        let b = self.rl_trim(b, &mut warn);
        self.show_result(b, &floors, warn, zmin, (*base_p).clone(), None)
    }
    /// `runNew()` mode staging dari dasar: `CL = finClamp()`, `startSet(CL)` (lantai dijepit ke pit final + mundur sejauh
    /// proyeksi lereng dari batas tiap RL di atasnya, `__FLCW`), genUp dengan clamp + adopsi jalan final, tanpa rampInward
    fn run_stage(&self, fin: &super::batas::Fin, p: Poli, z: f64, zmax: f64, base_p: Poli, kait: &mut dyn FnMut(&Jejak)) -> Result<Hasil, String> {
        use super::jalan::OpsiBs;
        let snap = self.k.snap;
        let jp = |q: &Poli, zz: f64, toe: bool| -> Poli { Rc::new(fin.clamp(self, snap, q, zz, if toe { "T" } else { "C" })) };
        let (floors, flcw) = self.start_set_cl(fin, p, z)?;
        let (z, p0) = (floors[0].z, floors[0].p.clone());
        *self.pend0.borrow_mut() = floors[1..].to_vec();
        let o = OpsiBs { zref: z, zmax, zmin: f64::NAN, clamp: Some(&jp), inward: false, no_k: false, fin: Some(fin), proj: None };
        let ramps = if self.k.ron { self.ramps_init(&base_p) } else { Vec::new() };
        let r = self.gen_up_a92(p0, z, ramps, &o, &mut |st, _, r| kait(&jejak_bs(st, r)));
        self.pend0.borrow_mut().clear();
        let (r, _) = r?;
        let mut warn = r.warn;
        for w in flcw {
            warn.insert(0, format!("ℹ {w}"));
        }
        let b = self.rl_trim(r.b, &mut warn);
        self.show_result(b, &floors, warn, z, (*base_p).clone(), Some(fin))
    }
    /// `startSet(CL)` → lantai per RL dan `__FLCW` (lantai yang dikecilkan)
    pub(crate) fn start_set_cl(&self, fin: &super::batas::Fin, p: Poli, z: f64) -> Result<(Vec<Lantai>, Vec<String>), String> {
        use super::jalan::proj_dist;
        let (kl, snap) = (&self.kl, self.k.snap);
        // startSet(CL): tiap area (multi-area: PA sesudah veinMerge, PA kosong dilewati) → topoFit → CL → mundur lereng (FLC),
        // lalu digabung per RL area
        let mut flcw: Vec<String> = Vec::new();
        let mut daftar: Vec<(f64, Poli)> = Vec::new();
        if self.k.base.extra.is_empty() {
            daftar.push((z, p.clone()));
        } else {
            let pas = self.area_pa();
            for (i, a) in self.areas().into_iter().enumerate() {
                if pas[i].is_empty() {
                    continue;
                }
                let za = self.area_z_of(a);
                daftar.push((za, self.topo_fit(&pas[i], za)));
            }
        }
        let mut grp: Vec<(i64, Lantai)> = Vec::new();
        for (z, p) in daftar {
            let mut pp: Paths = fin.clamp(self, snap, &p, z, "C");
            if pp.is_empty() {
                return Err(format!("Lantai area pada RL {} berada di luar pit final.", klip::js_angka(z)));
            }
            if !self.op.no_flc {
                let pr = self.prm_at(z + 0.01);
                let a0 = pp.iter().map(c_area).sum::<f64>().abs();
                let mut q = pp.clone();
                let mut d = pr.h;
                while d <= 60.0 + 1e-6 {
                    let l = fin.lim_at(self, z + d, "C");
                    if l.is_empty() {
                        break;
                    }
                    let sh = kl.c_off(&l, -proj_dist(d, &pr));
                    if sh.is_empty() {
                        q = Vec::new();
                        break;
                    }
                    q = kl.c_inter(&q, &sh);
                    if q.is_empty() {
                        break;
                    }
                    d += pr.h;
                }
                let a1 = q.iter().map(c_area).sum::<f64>().abs();
                if q.is_empty() || a1 < 20.0 {
                    return Err(format!(
                        "Lantai area pada RL {} tidak muat: batas pit final di atasnya terlalu sempit untuk dinding dengan geoteknik aktif. Saran: naikkan RL dasar, atau perlebar pit final.",
                        klip::js_angka(z)
                    ));
                }
                if a0 - a1 > 1.0 {
                    pp = q;
                    flcw.push(format!(
                        "Lantai RL {} dikecilkan {} m² ({}%) agar dinding staging yang naik dari lantai tidak keluar dari pit final (tanpa ini dinding menggantung di bawah batas pit final).",
                        klip::f1(z),
                        nf0(a0 - a1),
                        crate::js::to_fixed(100.0 * (a0 - a1) / a0, 1)
                    ));
                }
            }
            let k = klip::js_round(z * 100.0) as i64;
            match grp.iter_mut().find(|q| q.0 == k) {
                Some(q) => q.1.p = Rc::new(kl.c_union(&q.1.p, &pp)),
                None => grp.push((k, Lantai { z, p: Rc::new(pp) })),
            }
        }
        let mut floors: Vec<Lantai> = grp.into_iter().map(|q| q.1).collect();
        floors.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap());
        Ok((floors, flcw))
    }
    /// a9 `joinRoads(B)`: potongan string jalan pit final dari RL sambung terendah sampai crest teratas, di dalam crest teratas
    fn join_roads(&self, b: &[BenchK], fin: &super::batas::Fin) -> Vec<StrK> {
        let zj = b.iter().filter(|q| q.join.is_finite()).map(|q| q.join).fold(f64::INFINITY, f64::min);
        if !zj.is_finite() || fin.lv.is_empty() {
            return Vec::new();
        }
        let top = &b[b.len() - 1];
        self.join_roads_z(zj, &top.crest, top.zc, fin)
    }
    pub(crate) fn join_roads_z(&self, zj: f64, crest: &Paths, zc: f64, fin: &super::batas::Fin) -> Vec<StrK> {
        let rings: Vec<Vec<[f64; 2]>> = crest.iter().filter(|r| c_area(r) > 0.0).map(|r| self.kl.ring_of(r)).collect();
        let mut out = Vec::new();
        for s in fin.road_strings() {
            let mut cur: Vec<[f64; 3]> = Vec::new();
            for p in s.iter() {
                let ok = p[2] >= zj - 0.05 && p[2] <= zc + 0.05 && rings.iter().any(|r| klip::in_poly([p[0], p[1]], r));
                if ok {
                    cur.push(*p);
                } else {
                    if cur.len() > 1 {
                        out.push(StrK::new("road", cur[0][2], std::mem::take(&mut cur)));
                    }
                    cur.clear();
                }
            }
            if cur.len() > 1 {
                out.push(StrK::new("road", cur[0][2], cur));
            }
        }
        out
    }
    /// `runNew()` mode Puncak pit (crest atas → bawah): genDown dari poligon crest sampai RL bawah (aBot); bila topografi
    /// lebih tinggi dari RL crest, bench di atasnya dibuat naik (genUp tanpa jalan)
    fn run_top(&self, base_p: Poli, zmax: f64, kait: &mut dyn FnMut(&Jejak)) -> Result<Hasil, String> {
        use super::jalan::OpsiBs;
        // staging: CL = finClamp() (genDown & genUp dijepit ke pit final, adopsi jalan final FA_)
        let fin = self.batas_fin();
        let snap = self.k.snap;
        let jpf = |q: &Poli, zz: f64, toe: bool| -> Poli { Rc::new(fin.as_ref().unwrap().clamp(self, snap, q, zz, if toe { "T" } else { "C" })) };
        let jp: Option<super::jalan::Jepit> = if fin.is_some() { Some(&jpf) } else { None };
        let z = self.k.base.z;
        let ramps = if self.k.ron { self.ramps_init(&base_p) } else { Vec::new() };
        let o = OpsiBs { zref: z, zmax: f64::NAN, zmin: self.a_bot(), clamp: jp, inward: false, no_k: false, fin: fin.as_ref(), proj: None };
        let (d, _) = self.gen_down_a92(base_p.clone(), z, ramps, &o, &mut |st, _, r| kait(&jejak_bs(st, r)))?;
        let mut b: Vec<BenchK> = d.b.into_iter().rev().collect();
        let mut warn = d.warn;
        let floors: Vec<Lantai> = d.floor.iter().map(|(z, p)| Lantai { z: *z, p: p.clone() }).collect();
        let zmin = d.floor.as_ref().map_or(z, |f| f.0);
        let mut need = false;
        if self.ada_topo() {
            'l: for r in base_p.iter() {
                for q in r {
                    let [e, n] = self.kl.w(q);
                    if self.topo_z(e, n) > z + 0.5 {
                        need = true;
                        break 'l;
                    }
                }
            }
        }
        if need {
            let p = self.prm_at(z + 0.01);
            let toe0 = if self.is_berm(z, z, &p) { Rc::new(self.kl.c_off(&base_p, p.b)) } else { base_p.clone() };
            let ou = OpsiBs { zref: z, zmax, zmin: f64::NAN, clamp: jp, inward: false, no_k: false, fin: fin.as_ref(), proj: None };
            let (u, _) = self.gen_up_a92(toe0, z, Vec::new(), &ou, &mut |st, _, r| kait(&jejak_bs(st, r)))?;
            b.extend(u.b);
            warn.extend(u.warn);
        }
        let b = self.rl_trim(b, &mut warn);
        self.show_result(b, &floors, warn, zmin, (*base_p).clone(), fin.as_ref())
    }
    /// `roadAir(B)` → (n, air): titik tengah badan jalan (bukan jalan final) yang > 1 m di atas topografi
    fn road_air(&self, b: &[BenchK]) -> (usize, usize) {
        let (mut n, mut air) = (0usize, 0usize);
        for x in b {
            for r in &x.roads {
                if r.fin || r.out.len() != r.inn.len() {
                    continue;
                }
                for (a, o) in r.inn.iter().zip(&r.out) {
                    let t = self.topo_z((a[0] + o[0]) / 2.0, (a[1] + o[1]) / 2.0);
                    if !t.is_finite() {
                        continue;
                    }
                    n += 1;
                    if t < (a[2] + o[2]) / 2.0 - 1.0 {
                        air += 1;
                    }
                }
            }
        }
        (n, air)
    }
    /// a14 `airAdvice(true)`: bench dengan jalan terbanyak di atas topografi (tanpa itu: bench berjalan pertama) → busur dinding yang
    /// masih berupa batuan. Teks HTML tanpa tag.
    fn saran_udara(&self, b: &[BenchK]) -> Option<String> {
        if !self.ada_topo() {
            return None;
        }
        let (mut wb, mut wn): (Option<&BenchK>, usize) = (None, 0);
        for q in b {
            let (n, a) = self.road_air(std::slice::from_ref(q));
            if a > wn || (wb.is_none() && n > 0) {
                wn = wn.max(a);
                wb = Some(q);
            }
        }
        let wb = wb?;
        let ring = (wb.crest.iter().map(|p| self.kl.ring_of(p)).filter(|r| r.len() > 2)).map(|r| (klip::c_area(&self.kl.to_c(&r)).abs(), r)).reduce(|a, b| if b.0 > a.0 { b } else { a })?.1;
        let (z, (w, g)) = (wb.zc, self.ramp_wg());
        let mut p: Vec<[f64; 3]> = ring.iter().chain(ring.first()).map(|p| [p[0], p[1], 0.0]).collect();
        p = densify(&p, 2.0);
        p.pop();
        let ok: Vec<bool> = p.iter().map(|q| self.topo_z(q[0], q[1])).map(|t| t.is_finite() && t >= z - 0.5).collect();
        let n = p.len();
        if n == 0 {
            return None;
        }
        let fr = ok.iter().filter(|x| **x).count() as f64 / n as f64;
        let mut best: Option<(usize, usize)> = None;
        for s in 0..n {
            if !ok[s] || ok[(s + n - 1) % n] {
                continue;
            }
            let k = (0..n).take_while(|k| ok[(s + k) % n]).count();
            if best.is_none_or(|b| k > b.1) {
                best = Some((s, k));
            }
        }
        if best.is_none() && fr == 1.0 {
            best = Some((0, n));
        }
        let h = format!("Saran (dihitung dari dinding bench RL {}–{}): ", klip::f1(wb.zt), klip::f1(z));
        let Some((s, k)) = best.filter(|b| (b.1 * 2) as f64 >= w * 3.0) else {
            return Some(format!(
                "{h}hampir seluruh dinding bench ini ({}%) berada di atas topografi — bench ini terbuka ke lereng, jalan tidak diperlukan di sini. Pakai bentuk awal Batas topo (atas → bawah) di langkah 1: di sisi rendah bench dibuka ke lereng dan jalan otomatis masuk dari bibir terendah, atau mulai jalan dari bench yang lebih rendah.",
                klip::js_round(100.0 * (1.0 - fr))
            ));
        };
        let (c, pr) = (p[(s + k / 2) % n], klip::js_round(100.0 * fr));
        Some(format!(
            "{h}{} (tanah ≥ RL {}). Busur batuan terpanjang ±{} m berpusat di E {}, N {}. Pindahkan titik awal jalan / klik Tarik arah jalan di dinding itu supaya jalan menempel pada batuan. Bila busur itu lebih pendek dari ±{} m (panjang jalan satu bench pada {:.0}%), jalan perlu switchback di sana, atau pakai Batas topo (atas → bawah) agar sisi rendah dibuka ke lereng.",
            if fr < 0.95 { format!("hanya {pr}% dinding bench ini yang masih berupa batuan") } else { format!("{pr}% dinding bench ini masih berupa batuan") },
            klip::f1(z),
            nf0((k * 2) as f64),
            klip::f1(c[0]),
            klip::f1(c[1]),
            nf0(self.prm_at(z).h / g.max(0.01)),
            g * 100.0
        ))
    }
    /// `runNew()` cabang `BASE.mode==='topo'` = `topoDesign0(null, z)` (tanpa staging): genDown dari proyeksi batas topo;
    /// titik masuk tarikan yang menggantung di atas topografi → pintu masuk dipindah ke bibir terendah (autoLip)
    /// `runNew()` mode topo inti: `topoDesign(CL, z)` lalu rlTrim + showResult
    fn topo_sekali(&self, base_p: Poli, kait: &mut dyn FnMut(&Jejak)) -> Result<Hasil, String> {
        let fin = self.batas_fin();
        let (d, tsz) = self.topo_design(fin.as_ref(), &base_p, kait)?;
        let b: Vec<BenchK> = d.b.into_iter().rev().collect();
        let mut warn = d.warn;
        let floors: Vec<Lantai> = d.floor.iter().map(|(z, p)| Lantai { z: *z, p: p.clone() }).collect();
        let zmin = d.floor.as_ref().map_or(tsz, |f| f.0);
        let b = self.rl_trim(b, &mut warn);
        self.show_result(b, &floors, warn, zmin, (*base_p).clone(), fin.as_ref())
    }
    /// a5 `topoDesign(CL, z)`: bila jalan staging tiba beda tinggi dengan jalan final di sampingnya (roadStepB),
    /// coba sekali lagi dengan sasaran puncak ramp jalan final (FIN_HITOP)
    pub(crate) fn topo_design(&self, fin: Option<&super::batas::Fin>, base_p: &Poli, kait: &mut dyn FnMut(&Jejak)) -> Result<(super::jalan::HasilGen, f64), String> {
        let mut r = self.topo_design0(fin, base_p, kait)?;
        if fin.is_none() {
            return Ok(r);
        }
        let Some(st) = self.road_step_b(&r.0.b) else { return Ok(r) };
        self.fin_hitop.set(true);
        let r2 = self.topo_design0(fin, base_p, kait);
        self.fin_hitop.set(false);
        let r2 = match r2 {
            Ok(x) => Some(x),
            Err(e) if e.starts_with("belum diport") => return Err(e),
            Err(_) => None,
        };
        if let Some(mut r2) = r2.filter(|x| !x.0.b.is_empty()) {
            let fz = |x: &(super::jalan::HasilGen, f64)| x.0.floor.as_ref().map_or(1e9, |f| f.0);
            let s2 = self.road_step_b(&r2.0.b);
            if s2.is_none() && fz(&r2) <= fz(&r) + 0.01 {
                r2.0.warn.push(format!(
                    "ℹ Sambungan ke jalan pit final diperiksa: cara biasa membuat jalan staging tiba di RL {} sementara jalan final di sampingnya sudah di RL {} (beda {} m). Desain ini memakai sambungan yang rata.",
                    klip::f1(st.2),
                    klip::f1(st.3),
                    klip::f1(st.0.abs())
                ));
                return Ok(r2);
            }
        }
        r.0.warn.push(format!(
            "⚠ Sambungan ke jalan pit final tidak rata: jalan staging tiba di RL {}, jalan final di sampingnya di RL {} (beda {} m). Saran: pindahkan pintu masuk jalan staging, atau matikan Pakai jalan pit final.",
            klip::f1(st.2),
            klip::f1(st.3),
            klip::f1(st.0.abs())
        ));
        Ok(r)
    }
    /// a5 `roadStepB(B)` → (dz, d, z, zf): ujung terendah jalan staging vs jalan final miring terdekat (< 1,5 W), beda > 1 m
    fn road_step_b(&self, b: &[BenchK]) -> Option<(f64, f64, f64, f64)> {
        let mut e: Option<[f64; 3]> = None;
        let mut f: Vec<[f64; 3]> = Vec::new();
        for q in b {
            for rd in &q.roads {
                if rd.inn.len() < 2 {
                    continue;
                }
                if rd.fin {
                    let (mut a, mut c) = (1e9f64, -1e9f64);
                    for p in &rd.inn {
                        a = a.min(p[2]);
                        c = c.max(p[2]);
                    }
                    if c - a > 0.3 {
                        f.extend(rd.inn.iter().copied());
                    }
                } else {
                    for p in [rd.inn[0], rd.inn[rd.inn.len() - 1]] {
                        if e.is_none_or(|x| p[2] < x[2]) {
                            e = Some(p);
                        }
                    }
                }
            }
        }
        let e = e?;
        if f.is_empty() {
            return None;
        }
        let (mut bd, mut bz) = (1e9f64, f64::NAN);
        for p in &f {
            let d = hypot(p[0] - e[0], p[1] - e[1]);
            if d < bd {
                bd = d;
                bz = p[2];
            }
        }
        if !(bd < 1.5 * self.ramp_wg().0) {
            return None;
        }
        let dz = e[2] - bz;
        if dz.abs() > 1.0 { Some((dz, bd, e[2], bz)) } else { None }
    }
    /// a5 `topoDesign0(CL, z)` (pola lurus bebas: `lineRamps`)
    fn topo_design0(&self, fin: Option<&super::batas::Fin>, base_p: &Poli, kait: &mut dyn FnMut(&Jejak)) -> Result<(super::jalan::HasilGen, f64), String> {
        use super::jalan::{OpsiBs, Ramp};
        let ts = self.topo_start();
        let zt = self.a_bot();
        let r0 = if self.k.ron { self.ramps_init(base_p) } else { Vec::new() };
        let snap = self.k.snap;
        let jpf = |q: &Poli, zz: f64, toe: bool| -> Poli { Rc::new(fin.unwrap().clamp(self, snap, q, zz, if toe { "T" } else { "C" })) };
        let jp: Option<super::jalan::Jepit> = if fin.is_some() { Some(&jpf) } else { None };
        let o = OpsiBs { zref: self.k.base.z, zmax: f64::NAN, zmin: zt, clamp: jp, inward: false, no_k: false, fin, proj: Some(&ts.proj) };
        // noAdopt: tanpa adopsi jalan final (FA_ hanya dari o.fin)
        let o_na = OpsiBs { zref: self.k.base.z, zmax: f64::NAN, zmin: zt, clamp: jp, inward: false, no_k: false, fin: None, proj: Some(&ts.proj) };
        if self.k.ron && self.k.rpat == "free" {
            return Ok((self.topo_lurus(&ts, &o_na)?, ts.z));
        }
        let run = |rs: Vec<Ramp>, o: &OpsiBs, kait: &mut dyn FnMut(&Jejak)| self.gen_down_a92(ts.c.clone(), ts.z, rs, o, &mut |st, _, r| kait(&jejak_bs(st, r))).map(|x| x.0);
        let mut pw: Vec<String> = Vec::new();
        let kunci = self.k.base.lock_entry;
        let rs = if kunci { r0.clone() } else { self.stg_ramps(&ts, fin, &o, r0.clone(), &mut pw, kait)? };
        let planned = rs.iter().any(|r| r.to_fin);
        let miss = |w: &String| w.contains("tidak bertemu ujung atas jalan pit final") || w.contains("belum tepat tiba");
        let mut d = run(rs, &o, kait)?;
        let mut base = r0.clone();
        let mut moved: Option<String> = None;
        let auto = |rs: &[Ramp]| -> Vec<Ramp> {
            rs.iter()
                .map(|r| {
                    let mut r = r.clone();
                    r.auto_lip = true;
                    r
                })
                .collect()
        };
        if self.ada_topo() && !planned && !kunci && r0.iter().any(|r| !r.auto_lip) {
            let (n0, a0) = self.road_air(&d.b);
            if n0 == 0 || a0 as f64 / n0 as f64 > 0.15 {
                let r1 = auto(&r0);
                let d2 = run(r1.clone(), &o, kait)?;
                let (n1, a1) = self.road_air(&d2.b);
                if n1 > 0 && (n0 == 0 || (a1 as f64 / n1 as f64) < (0.5 * a0 as f64) / n0 as f64) {
                    moved = Some(if n0 > 0 {
                        format!(
                            "Titik masuk jalan yang ditarik ada di sisi tinggi lereng: {}% jalannya akan menggantung di atas topografi. Pintu masuk dipindah otomatis ke bibir terendah pit.",
                            klip::js_round(100.0 * a0 as f64 / n0 as f64)
                        )
                    } else {
                        "Dari titik masuk yang ditarik jalan tidak bisa dibentuk (topografi di titik itu tidak lebih tinggi dari lantai). Pintu masuk dipindah otomatis ke bibir terendah pit.".into()
                    });
                    d = d2;
                    base = r1;
                }
            }
        }
        // jalan staging tidak bisa dipertemukan dengan jalan final → dibuat sendiri sampai lantai (noAdopt)
        if fin.is_some() && !r0.is_empty() && (d.warn.iter().any(miss) || (planned && pw.iter().any(miss))) {
            d = run(base.clone(), &o_na, kait)?;
            if self.ada_topo() && !kunci && base.iter().any(|r| !r.auto_lip) {
                let rl = |x: &super::jalan::HasilGen| {
                    let mut l = 0.0;
                    for b in &x.b {
                        for r in &b.roads {
                            for i in 1..r.inn.len() {
                                l += hypot(r.inn[i][0] - r.inn[i - 1][0], r.inn[i][1] - r.inn[i - 1][1]);
                            }
                        }
                    }
                    l
                };
                let fz = |x: &super::jalan::HasilGen| x.floor.as_ref().map_or(1e9, |f| f.0);
                match run(auto(&base), &o_na, kait) {
                    Ok(d2) => {
                        if !d2.b.is_empty() && (fz(&d2) < fz(&d) - 0.01 || ((fz(&d2) - fz(&d)).abs() < 0.01 && rl(&d2) > 1.0 && rl(&d2) < 0.7 * rl(&d))) {
                            let (f1_, l1) = (fz(&d), rl(&d));
                            moved = Some(format!(
                                "Dari titik masuk yang ditarik, jalan staging sendiri sepanjang {} m hanya mencapai lantai RL {}. Pintu masuk dipindah otomatis ke bibir terendah pit: jalan {} m, lantai RL {}.",
                                nf0(l1),
                                klip::f1(f1_),
                                nf0(rl(&d2)),
                                klip::f1(fz(&d2))
                            ));
                            d = d2;
                        }
                    }
                    Err(e) if e.starts_with("belum diport") => return Err(e),
                    Err(_) => {}
                }
            }
            d.warn.push("Jalan pit final tidak bisa disambung dari permukaan di dalam poligon staging ini (ujung atasnya masih di bawah tanah / tidak terjangkau jalan staging). Jalan staging dibuat sendiri dari bibir pit sampai lantai; bentuk jalan final tidak dipakai di staging ini. Agar memakai jalan final, perluas poligon sampai jalan final keluar ke permukaan.".into());
        } else if planned {
            for w in pw {
                d.warn.push(format!("ℹ {w}"));
            }
        }
        if let Some(m) = moved {
            d.warn.push(m);
        }
        Ok((d, ts.z))
    }
    /// a5 `stgRamps(ts, CL, ramps, zt, warn)`: pintu masuk jalan staging direncanakan menuju ujung atas jalan pit final
    /// (planToFinRoad), lalu digeser iteratif (secant, ≤ 5×) sampai jalan staging tiba di sana
    fn stg_ramps(&self, ts: &super::topo::AwalTopo, fin: Option<&super::batas::Fin>, o: &super::jalan::OpsiBs, ramps: Vec<super::jalan::Ramp>, warn: &mut Vec<String>, kait: &mut dyn FnMut(&Jejak)) -> Result<Vec<super::jalan::Ramp>, String> {
        use super::jalan::tan_at;
        if fin.is_none() || ramps.is_empty() || self.op.no_sfroad || !self.k.sfroad {
            return Ok(ramps);
        }
        let pl = match self.plan_to_fin_road(ts, o, kait) {
            Ok(Some(p)) => p,
            Ok(None) => return Ok(ramps),
            Err(e) if e.starts_with("belum diport") => return Err(e),
            Err(_) => return Ok(ramps),
        };
        let mk = |e: [f64; 2]| {
            let mut rm = ramps[0].clone();
            rm.pt = Some(e);
            rm.p0 = Some(e);
            rm.free = false;
            rm.straight = false;
            rm.dv = pl.dv;
            rm.dir = 1.0;
            rm.to_fin = true;
            rm.auto_lip = false;
            rm
        };
        let (w, g) = self.ramp_wg();
        let hi = pl.path[0];
        let mut e = pl.entry;
        let mut best: Option<(f64, [f64; 2], f64, f64)> = None;
        let mut sh = 0.0f64;
        let mut hist: Vec<(f64, f64)> = Vec::new();
        for _it in 0..5 {
            let mut rs = vec![mk(e)];
            rs.extend(ramps[1..].iter().cloned());
            let d = self.gen_down_a92(ts.c.clone(), ts.z, rs, o, &mut |st, _, r| kait(&jejak_bs(st, r)))?.0;
            let (mut dh, mut zc) = (1e9f64, f64::NAN);
            for b in &d.b {
                for r in &b.roads {
                    if r.fin || r.out.len() != r.inn.len() {
                        continue;
                    }
                    for i in 0..r.inn.len() {
                        let c = [(r.inn[i][0] + r.out[i][0]) / 2.0, (r.inn[i][1] + r.out[i][1]) / 2.0, r.inn[i][2]];
                        let h = hypot(c[0] - hi[0], c[1] - hi[1]);
                        if c[2] >= hi[2] - 0.3 && h < dh + 0.01 && (h < dh - 0.5 || c[2] < zc) {
                            dh = h;
                            zc = c[2];
                        }
                    }
                }
            }
            let adopt = d.b.iter().any(|b| b.fa.is_some());
            let err = if zc.is_finite() { zc - hi[2] } else { 99.0 };
            let sc = err.abs() * 2.0 + if dh > 2.0 * w { dh } else { 0.0 } + if adopt { 0.0 } else { 50.0 };
            if best.is_none_or(|b| sc < b.0) {
                best = Some((sc, e, err, dh));
            }
            if err.abs() < 1.2 && dh < 2.0 * w && adopt {
                break;
            }
            hist.push((sh, err));
            let mut nsh = if hist.len() >= 2 {
                let (a1, e1) = hist[hist.len() - 2];
                let (a2, e2) = hist[hist.len() - 1];
                if (e2 - e1).abs() > 0.3 { a2 - (e2 * (a2 - a1)) / (e2 - e1) } else { a2 + if zc.is_finite() { err / g } else { 2.0 * w } }
            } else {
                sh + if zc.is_finite() { err / g } else { 2.0 * w }
            };
            nsh = jmax(sh - 200.0, jmin(sh + 200.0, nsh));
            let Some(rr) = self.ring_for(&pl.p, pl.entry) else { break };
            let t = tan_at(&rr.r, &rr.c, rr.s, 4.0);
            let dn = if pl.dv.is_some_and(|dv| t[0] * dv[0] + t[1] * dv[1] < 0.0) { -1.0 } else { 1.0 };
            sh = nsh;
            e = klip::ring_at(&rr.r, &rr.c, rr.s - dn * sh).0;
        }
        let best = best.unwrap();
        let rm = mk(best.1);
        if best.3 > 2.0 * w {
            warn.push(format!("⚠ Jalan staging belum tepat tiba di jalan pit final (selisih {} m, beda RL {} m).", klip::f1(best.3), klip::f1(best.2)));
        }
        warn.push(format!(
            "Jalan staging direncanakan menuju ujung atas jalan pit final (RL {}): pintu masuk di ({}, {}), {} ruas.",
            klip::f1(pl.zh),
            klip::f1(pl.entry[0]),
            klip::f1(pl.entry[1]),
            pl.path.len() - 1
        ));
        let mut out = vec![rm];
        out.extend(ramps[1..].iter().cloned());
        Ok(out)
    }
    /// a9 `planToFinRoad(ts, o)`: dari ujung atas jalan final (bench adopsi teratas tanpa jalan staging) naik bench demi bench
    /// menyusuri crest berlawanan arah turunnya, sepanjang H/g per bench, sampai titik berikutnya di udara → pintu masuk
    pub(crate) fn plan_to_fin_road(&self, ts: &super::topo::AwalTopo, o: &super::jalan::OpsiBs, kait: &mut dyn FnMut(&Jejak)) -> Result<Option<RencanaFin>, String> {
        use super::jalan::tan_at;
        if o.fin.is_none() || o.clamp.is_none() {
            return Ok(None);
        }
        let d = self.gen_down_a92(ts.c.clone(), ts.z, Vec::new(), o, &mut |st, _, r| kait(&jejak_bs(st, r)))?.0;
        let b = &d.b;
        let Some(i) = b.iter().position(|q| q.fa.is_some_and(|f| f.hi.is_some())) else { return Ok(None) };
        let fa = b[i].fa.unwrap();
        let hi = fa.hi.unwrap();
        let (w, g) = self.ramp_wg();
        let mut q = [hi[0], hi[1]];
        let mut v = fa.dirv.map(|d| [-d[0], -d[1]]);
        let mut path = vec![[q[0], q[1], hi[2]]];
        let mut entry: Option<[f64; 2]> = None;
        let mut ent: Option<([f64; 2], Paths)> = None;
        for k in (0..i).rev() {
            let p = &b[k].crest;
            let zc = b[k].zc;
            let h = b[k].zc - b[k].zt;
            let pr = self.prm_at(zc);
            let pi: Paths = self.kl.c_off(p, -(pr.h / crate::jsmath::tan(jmin(pr.aa, 88.9) * PI / 180.0) / 2.0 + w / 2.0)).into_iter().filter(|r| c_area(r) > 0.0).collect();
            let Some(rr) = self.ring_for(if pi.is_empty() { &**p } else { &pi }, q) else { break };
            let mut sgn = 1.0;
            if let Some(v) = v {
                let t = tan_at(&rr.r, &rr.c, rr.s, 4.0);
                sgn = if t[0] * v[0] + t[1] * v[1] >= 0.0 { 1.0 } else { -1.0 };
            }
            let l = h / g;
            let a = klip::ring_at(&rr.r, &rr.c, rr.s + sgn * l).0;
            let tz = self.topo_z(a[0], a[1]);
            if self.ada_topo() && tz.is_finite() && tz < zc - 0.3 {
                entry = Some(q);
                break;
            }
            let t2 = tan_at(&rr.r, &rr.c, rr.s + sgn * l, 4.0);
            let vv = [t2[0] * sgn, t2[1] * sgn];
            v = Some(vv);
            q = a;
            path.push([q[0], q[1], zc]);
            entry = Some(q);
            ent = Some(([-vv[0], -vv[1]], (**p).clone()));
        }
        let Some(entry) = entry else { return Ok(None) };
        let (dv, p) = match ent {
            Some((dv, p)) => (Some(dv), p),
            None => (fa.dirv, (*ts.c).clone()),
        };
        Ok(Some(RencanaFin { entry, dv, zh: hi[2], path, p }))
    }
    /// `runNew()` mode topo dibungkus a11 (FOLD): bila jalan melompat (roadCheck.zj) atau pita jalan terlipat (foldCount),
    /// coba sekali lagi dengan lipatan ditolak (FOLD_ON); dipakai bila tidak lebih buruk, kalau tidak dibuat ulang cara biasa
    fn run_topo(&self, base_p: Poli, kait: &mut dyn FnMut(&Jejak)) -> Result<Hasil, String> {
        let r = self.topo_sekali(base_p.clone(), kait)?;
        let (jz, jf) = *self.cek_j.borrow();
        if self.k.lipatan || (self.cek_zj.get() == 0 && jf.is_none()) {
            return Ok(r);
        }
        let (v0, z0, putus0) = (self.cek_vol.get(), r.zmin, self.cek_putus.get());
        // j = zj[0] bila ada, kalau tidak lipatan pertama
        let (jzz, jz2, jd, fold) = match (jz, jf) {
            (Some(z), _) => (z[1], z[2], z[0], None),
            (None, Some(f)) => (f[0], f[1], 0.0, Some((f[2], f[3]))),
            _ => unreachable!(),
        };
        self.fold_on.set(true);
        let r2 = self.topo_sekali(base_p.clone(), kait);
        self.fold_on.set(false);
        let (mut v1, mut z1) = (f64::NAN, f64::NAN);
        let ok = match &r2 {
            Ok(h) => {
                v1 = self.cek_vol.get();
                z1 = h.zmin;
                self.cek_zj.get() == 0 && self.cek_j.borrow().1.is_none() && z1 <= z0 + 0.01 && v1 >= 0.98 * v0 && self.cek_putus.get() <= putus0
            }
            Err(e) if e.starts_with("belum diport") => return Err(e.clone()),
            Err(_) => false,
        };
        let pct = |v1: f64| crate::js::to_fixed((100.0 * (v1 - v0)) / v0, 1);
        if ok {
            let mut h = r2?;
            let mut s = String::from("ℹ Jalan diperbaiki otomatis. ");
            s += &match fold {
                Some((a, c)) => format!("Cara biasa membuat pita jalan RL {}–{} terlipat (tepi dalam {} m, tepi luar {} m)", klip::f1(jzz), klip::f1(jz2), klip::f1(a), klip::f1(c)),
                None => format!("Cara biasa membuat jalan melompat dari RL {} ke RL {} dalam jarak {} m (pita jalan terlipat di ujung pit yang sempit)", klip::f1(jzz), klip::f1(jz2), klip::f1(jd)),
            };
            s += &format!(
                ". Desain ini membalik arah jalan di tempat itu: {}, {}, volume {} rb m³ ({}%).",
                if fold.is_some() { "pita jalan tidak terlipat" } else { "tanpa lompatan" },
                if z1 < z0 - 0.01 { format!("lantai mencapai RL {} (sebelumnya berhenti di RL {})", klip::f1(z1), klip::f1(z0)) } else { format!("lantai tetap RL {}", klip::f1(z1)) },
                nf0(v1 / 1000.0),
                pct(v1)
            );
            h.info.push(s);
            return Ok(h);
        }
        let mut h = self.topo_sekali(base_p, kait)?;
        let mut s = String::from("⚠ ");
        s += &match fold {
            Some((a, c)) => format!("Pita jalan RL {}–{} terlipat (tepi dalam {} m, tepi luar {} m)", klip::f1(jzz), klip::f1(jz2), klip::f1(a), klip::f1(c)),
            None => format!("Jalan melompat dari RL {} ke RL {} dalam jarak {} m", klip::f1(jzz), klip::f1(jz2), klip::f1(jd)),
        };
        s += ": pita jalan terlipat di tikungan / ujung pit yang sempit. Membalik arah jalan di tempat itu ";
        s += &if z1.is_finite() { format!("memberi lantai RL {} dan volume {} rb m³ ({}%)", klip::f1(z1), nf0(v1 / 1000.0), pct(v1)) } else { "tidak berhasil".into() };
        s += ", jadi tidak dipakai otomatis. Saran: lebarkan ujung pit di tempat itu, atau centang Tolak lipatan jalan di langkah 3 bila perubahan itu dapat diterima.";
        h.info.push(s);
        Ok(h)
    }
    /// `rlTrim(B,warn)` satu area: bench di atas RL atas dibuang
    pub(crate) fn rl_trim(&self, b: Vec<BenchK>, warn: &mut Vec<String>) -> Vec<BenchK> {
        // a14: dengan CAPG bench tidak dibuang (bagian di atas RL atas sudah dipotong lewat topoZ), hanya keterangan
        if self.capg.borrow().is_some() {
            let d: Vec<String> = self
                .areas()
                .iter()
                .enumerate()
                .filter_map(|(k, a)| {
                    let t = self.a_top_of(a);
                    t.is_finite().then(|| format!("{} {} ≤ RL {}", if a.kind == "line" { "Urat" } else { "Area" }, k + 1, klip::f1(t)))
                })
                .collect();
            warn.push(format!("ℹ RL atas per area: {} — dianggap sudah tergali (tahap sebelumnya, lereng sesuai geoteknik); bench di atasnya dipotong seperti bibir pit.", d.join(", ")));
            return b;
        }
        let t = self.a_top();
        if !t.is_finite() {
            return b;
        }
        let n0 = b.len();
        let out: Vec<BenchK> = b.into_iter().filter(|q| q.zc <= t + 1e-6).collect();
        let _ = n0;
        let nm = if self.k.base.kind == "line" { "Urat 1" } else { "Area 1" };
        warn.push(format!("Batas RL atas: {nm} ≤ RL {} — bench di atasnya tidak dibuat, volume dihitung sampai RL atas.", klip::f1(t)));
        out
    }
    /// `volOf(R).tot` dengan batas RL atas (rlCap) satu area
    pub(crate) fn vol_akhir(&self, foot: &[Vec<[f64; 2]>], g: &Grid, zmin: f64) -> f64 {
        if !self.ada_topo() {
            return 0.0;
        }
        let tz = |e: f64, n: f64| self.topo_z(e, n);
        let zt = self.a_top();
        let cap = move |_: f64, _: f64| zt;
        let capr: Option<&dyn Fn(f64, f64) -> f64> = if zt.is_finite() { Some(&cap) } else { None };
        crate::permukaan_pit::vol_of(foot, g, zmin, self.k.num("pH"), &tz, capr).tot
    }
    /// `showResult` sampai string, tapak & peringatan
    pub(crate) fn show_result(&self, mut b: Vec<BenchK>, floors: &[Lantai], mut warn: Vec<String>, zmin: f64, base_p: Paths, fin: Option<&super::batas::Fin>) -> Result<Hasil, String> {
        b.sort_by(|x, y| x.zt.partial_cmp(&y.zt).unwrap_or(std::cmp::Ordering::Equal));
        if b.is_empty() {
            return Err(warn.first().cloned().unwrap_or_else(|| "tidak ada bench yang terbentuk".into()));
        }
        // staging: jalan final pinjaman (joinRoads) — ikut tampil/ekspor & jadi penghalang strSmooth, tidak ikut triangulasi
        let jr = fin.map(|f| self.join_roads(&b, f)).unwrap_or_default();
        if fin.is_some() {
            *self.smx.borrow_mut() = Some(jr.clone());
        }
        let mut s0: Vec<StrK> = string::bench_strings(self, &mut b, floors);
        let mut foot = string::foot_of(self, &s0);
        let foot0 = foot.clone();
        // smVerify (a16, pembungkus showResult): hanya bila ada string yang dihaluskan
        let (mut surf, mut smv) = (None, Vec::new());
        // R.tin showResult inti (sebelum smVerify, yang membungkus showResult di a16) — untuk roadCheck
        let mut g0: Option<Grid> = None;
        if s0.iter().any(|q| q.sm && q.pts0.is_some()) {
            let tz = |e: f64, n: f64| self.topo_z(e, n);
            let sf = |s: &[StrK], f: &[Vec<[f64; 2]>]| {
                crate::permukaan_pit::surf_of(s.iter().map(|q| (q.t, q.pts.as_slice())), f, 0.0, self.k.base.mode == "topo", self.ada_topo(), &tz, self.k.o).ok()
            };
            surf = sf(&s0, &foot);
            g0 = surf.as_ref().map(|q| q.g.clone());
            let n0 = s0.len();
            s0.extend(jr.iter().cloned());
            let (_, log) = super::sahkan::sm_verify(self, &mut s0, &mut foot, &mut surf, &sf);
            s0.truncate(n0);
            smv = log;
        }
        // a5 showResult: QA jalan mode puncak pit / topografi (roadCheck, a10) + akses lantai
        if matches!(self.k.base.mode.as_str(), "top" | "topo") {
            let g = match g0.clone() {
                Some(g) => Some(g),
                None => {
                    let tz = |e: f64, n: f64| self.topo_z(e, n);
                    crate::permukaan_pit::surf_of(s0.iter().map(|q| (q.t, q.pts.as_slice())), &foot0, 0.0, self.k.base.mode == "topo", self.ada_topo(), &tz, self.k.o).ok().map(|p| p.g)
                }
            };
            let w = self.ramp_wg().0;
            let cq = g.as_ref().and_then(|g| road_check(&b, g, w));
            self.cek_zj.set(cq.as_ref().map_or(0, |q| q.zj));
            self.cek_putus.set(cq.as_ref().map_or(0, |q| q.gaps.iter().filter(|&&x| x >= 1.15 * w).count()));
            *self.cek_j.borrow_mut() = (cq.as_ref().and_then(|q| q.zj0), fold_count(&b).first().copied());
            // R.vol (volOf dari R.tin/R.foot showResult, sebelum smVerify) — dibandingkan pembungkus FOLD a11
            self.cek_vol.set(f64::NAN);
            if self.k.base.mode == "topo" && self.ada_topo() {
                if let Some(g) = g.as_ref() {
                    self.cek_vol.set(self.vol_akhir(&foot0, g, zmin.min(b[0].zt)));
                }
            }
            if let Some(q) = cq {
                let jb = q.gaps.iter().filter(|&&g| g > 1.5 && g < w * 1.15).count();
                let gap = q.gaps.iter().filter(|&&g| g >= w * 1.15).count();
                let mut s = format!("Cek jalan: {} m · kemiringan maks {}% · lebar {}–{} m · ", nf0(q.len), q.grade_max, q.wmin, q.wmax);
                s += &if gap > 0 { format!("{gap} sambungan putus") } else { "tersambung".into() };
                if jb > 0 {
                    s += &format!(" · {jb} switchback");
                }
                if q.ovl > 20 {
                    s += &format!(" · ⚠ {} titik jalan bertumpuk", q.ovl);
                }
                if q.off_surf as f64 / (q.pts_surf.max(1) as f64) > 0.15 {
                    s += &format!(" · ⚠ {}% badan jalan tidak rata dengan permukaan", klip::js_round(100.0 * q.off_surf as f64 / q.pts_surf as f64));
                }
                warn.push(s);
                let zr = b.iter().filter(|x| !x.roads.is_empty()).map(|x| x.zt).fold(f64::INFINITY, f64::min);
                let zf = b[0].zt;
                if zr.is_finite() && zr > zf + self.pn().h + 0.1 {
                    warn.push(format!("⚠ Lantai RL {} s/d RL {} belum punya akses jalan — ubah arah/pola jalan, tambah Bench Break, atau naikkan RL target.", klip::f1(zf), klip::f1(zr)));
                }
            }
        }
        // roadAir: badan jalan di atas topografi
        if self.ada_topo() {
            let (n, air) = self.road_air(&b);
            if n > 0 && air as f64 / n as f64 > 0.1 {
                warn.push(format!(
                    "{}% badan jalan berada di atas topografi (menggantung di udara) — pindahkan titik masuk/arah jalan ke sisi yang masih berupa batuan.",
                    klip::js_round(100.0 * air as f64 / n as f64)
                ));
            }
        }
        if !jr.is_empty() {
            let zj = b.iter().filter(|q| q.join.is_finite()).map(|q| q.join).fold(f64::INFINITY, f64::min);
            warn.push(format!("Jalan staging menyambung ke jalan pit final mulai RL {} ({} potong string jalan final dipakai).", klip::f1(zj), jr.len()));
        }
        s0.extend(jr);
        let zmin = zmin.min(b[0].zt);
        if self.simpan_akhir.get() {
            let sf = match &surf {
                Some(q) => Some(q.clone()),
                None => {
                    let tz = |e: f64, n: f64| self.topo_z(e, n);
                    crate::permukaan_pit::surf_of(s0.iter().map(|q| (q.t, q.pts.as_slice())), &foot, 0.0, self.k.base.mode == "topo", self.ada_topo(), &tz, self.k.o).ok()
                }
            };
            let vol = g0.as_ref().or(sf.as_ref().map(|q| &q.g)).map_or(0.0, |g| self.vol_akhir(&foot0, g, zmin));
            *self.akhir.borrow_mut() = Some(Akhir { b: b.clone(), s: s0.clone(), foot: foot.clone(), surf: sf, floors: floors.to_vec(), zmin, vol });
        }
        Ok(Hasil {
            cap: self.capg.borrow().clone(),
            base_p,
            bench: b.iter().map(|q| Bench { zt: q.zt, zc: q.zc, berm: q.berm, a: q.a, toe: (*q.toe).clone(), crest: (*q.crest).clone() }).collect(),
            s: s0.into_iter().map(|s| super::Str { t: s.t.to_string(), z: s.z, pts: s.pts }).collect(),
            foot,
            warn,
            zmin,
            surf,
            smv,
            info: Vec::new(),
            stg: fin.map(|f| f.info()),
            saran_udara: self.saran_udara(&b),
            jalan: b.iter().flat_map(|q| q.roads.iter()).filter(|r| !r.fin).map(|r| (r.inn.clone(), r.out.clone())).collect(),
        })
    }
}

/// hasil `roadCheck(R)` (a10) yang dipakai showResult
pub(crate) struct CekJalan {
    pub len: f64,
    /// `gaps.slice(0,15)`
    pub gaps: Vec<f64>,
    pub grade_max: f64,
    pub wmin: f64,
    pub wmax: f64,
    pub ovl: usize,
    pub off_surf: usize,
    pub pts_surf: usize,
    /// `zj.length` (jalan melompat)
    pub zj: usize,
    /// `zj[0]` = [d, z, z2] (dibulatkan 0,1 seperti HTML)
    pub zj0: Option<[f64; 3]>,
}

/// `foldCount(B)` a11: ruas jalan yang tepi dalam/luarnya selisih panjang > 1,6× (pita terlipat)
fn fold_count(b: &[BenchK]) -> Vec<[f64; 4]> {
    let l = |p: &[[f64; 3]]| {
        let mut s = 0.0;
        for i in 1..p.len() {
            s += hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]);
        }
        s
    };
    let mut o = Vec::new();
    for x in b {
        for rd in &x.roads {
            if rd.fin || rd.inn.len() < 2 || rd.out.len() < 2 {
                continue;
            }
            let (a, c) = (l(&rd.inn), l(&rd.out));
            if a.min(c) > 8.0 && a.max(c) > 1.6 * a.min(c) {
                o.push([rd.inn[0][2], rd.inn[rd.inn.len() - 1][2], a, c]);
            }
        }
    }
    o
}

/// `+x.toFixed(1)`
fn tf1(x: f64) -> f64 {
    crate::js::to_fixed(x, 1).parse().unwrap_or(f64::NAN)
}

/// `roadCheck(R)` a10 (dengan landasan putar; pembungkus LNK a26 = `Mesin::lnk_saring`)
pub(crate) fn road_check(b: &[BenchK], g: &Grid, w_: f64) -> Option<CekJalan> {
    struct Pc {
        c: Vec<[f64; 3]>,
        l: f64,
        wmin: f64,
        wmax: f64,
    }
    // landasan putar (titik balik switchback antar bench): [cx, cy, r, z]
    let mut ld: Vec<[f64; 4]> = Vec::new();
    for x in b {
        for r in &x.roads {
            if !r.landing || r.inn.len() < 4 {
                continue;
            }
            let n = r.inn.len() - 1;
            let (mut cx, mut cy) = (0.0, 0.0);
            for p in &r.inn[..n] {
                cx += p[0];
                cy += p[1];
            }
            cx /= n as f64;
            cy /= n as f64;
            ld.push([cx, cy, hypot(r.inn[0][0] - cx, r.inn[0][1] - cy), r.inn[0][2]]);
        }
    }
    let mut ps: Vec<Pc> = Vec::new();
    for x in b {
        for r in &x.roads {
            if r.inn.len() < 2 || r.inn.len() != r.out.len() {
                continue;
            }
            let c: Vec<[f64; 3]> = r.inn.iter().zip(&r.out).map(|(p, o)| [(p[0] + o[0]) / 2.0, (p[1] + o[1]) / 2.0, (p[2] + o[2]) / 2.0]).collect();
            let mut l = 0.0;
            for i in 1..c.len() {
                l += hypot(c[i][0] - c[i - 1][0], c[i][1] - c[i - 1][1]);
            }
            let w: Vec<f64> = r.inn.iter().zip(&r.out).map(|(p, o)| hypot(p[0] - o[0], p[1] - o[1])).collect();
            ps.push(Pc { c, l, wmin: w.iter().cloned().fold(f64::INFINITY, f64::min), wmax: w.iter().cloned().fold(f64::NEG_INFINITY, f64::max) });
        }
    }
    if ps.is_empty() {
        return None;
    }
    let top = |p: &Pc| if p.c[0][2] >= p.c[p.c.len() - 1][2] { p.c[0] } else { p.c[p.c.len() - 1] };
    let bot = |p: &Pc| if p.c[0][2] >= p.c[p.c.len() - 1][2] { p.c[p.c.len() - 1] } else { p.c[0] };
    let mut gaps = Vec::new();
    let mut zj = 0;
    let mut zj0: Option<[f64; 3]> = None;
    for (i, p) in ps.iter().enumerate() {
        let e = bot(p);
        let mut bd = 1e9f64;
        for (j, q) in ps.iter().enumerate() {
            if j == i {
                continue;
            }
            let t = top(q);
            if (t[2] - e[2]).abs() < 0.6 {
                bd = bd.min(hypot(t[0] - e[0], t[1] - e[1]));
            }
        }
        if bd > 1e8 {
            // ujung bawah tanpa ujung atas pada RL sama: ujung atas ruas lain di dekatnya tetapi lebih RENDAH → jalan melompat
            let mut zb: Option<[f64; 3]> = None;
            for (j, q) in ps.iter().enumerate() {
                if j == i {
                    continue;
                }
                let t = top(q);
                let (dz, d) = (e[2] - t[2], hypot(t[0] - e[0], t[1] - e[1]));
                if dz > 0.6 && d < 2.5 * w_ && zb.is_none_or(|z| d < z[0]) {
                    zb = Some([tf1(d), tf1(e[2]), tf1(t[2])]);
                }
            }
            if let Some(z) = zb {
                zj += 1;
                if zj0.is_none() {
                    zj0 = Some(z);
                }
            }
        } else if bd > 1.5 {
            // kedua ujung berada di satu landasan putar → tersambung lewat landasan
            let mut on_l = false;
            if !ld.is_empty() {
                let (mut tb, mut td): (Option<[f64; 3]>, f64) = (None, 1e9);
                for (j, q) in ps.iter().enumerate() {
                    if j == i {
                        continue;
                    }
                    let t = top(q);
                    if (t[2] - e[2]).abs() < 0.6 {
                        let d = hypot(t[0] - e[0], t[1] - e[1]);
                        if d < td {
                            td = d;
                            tb = Some(t);
                        }
                    }
                }
                if let Some(tb) = tb {
                    on_l = ld.iter().any(|l| (l[3] - e[2]).abs() < 0.8 && hypot(e[0] - l[0], e[1] - l[1]) <= l[2] + w_ + 1.0 && hypot(tb[0] - l[0], tb[1] - l[1]) <= l[2] + w_ + 1.0);
                }
            }
            gaps.push(tf1(if on_l { bd.min(1.1 * w_) } else { bd }));
        }
    }
    let mut gmax = 0.0f64;
    for p in &ps {
        for i in 1..p.c.len() {
            let h = hypot(p.c[i][0] - p.c[i - 1][0], p.c[i][1] - p.c[i - 1][1]);
            if h > 0.5 {
                gmax = gmax.max((p.c[i][2] - p.c[i - 1][2]).abs() / h);
            }
        }
    }
    let (mut off, mut n) = (0usize, 0usize);
    for p in &ps {
        for q in &p.c {
            let z = tin_pit::grid_z(g, q[0], q[1]);
            if !z.is_finite() {
                continue;
            }
            n += 1;
            if (z - q[2]).abs() > 1.0 {
                off += 1;
            }
        }
    }
    let mut g2: HashMap<(i64, i64), Vec<[f64; 3]>> = HashMap::new();
    for p in &ps {
        for q in &p.c {
            g2.entry(((q[0] / 6.0).floor() as i64, (q[1] / 6.0).floor() as i64)).or_default().push(*q);
        }
    }
    let mut ovl = 0;
    for p in &ps {
        for q in &p.c {
            let (gx, gy) = ((q[0] / 6.0).floor() as i64, (q[1] / 6.0).floor() as i64);
            let mut hit = false;
            'h: for i in -1..=1 {
                for j in -1..=1 {
                    for r in g2.get(&(gx + i, gy + j)).map(|v| v.as_slice()).unwrap_or(&[]) {
                        if (r[2] - q[2]).abs() > 2.0 && hypot(r[0] - q[0], r[1] - q[1]) < 5.0 {
                            hit = true;
                            break 'h;
                        }
                    }
                }
            }
            if hit {
                ovl += 1;
            }
        }
    }
    gaps.truncate(15);
    Some(CekJalan {
        len: klip::js_round(ps.iter().fold(0.0, |s, p| s + p.l)),
        gaps,
        grade_max: tf1(gmax * 100.0),
        wmin: tf1(ps.iter().map(|p| p.wmin).fold(f64::INFINITY, f64::min)),
        wmax: tf1(ps.iter().map(|p| p.wmax).fold(f64::NEG_INFINITY, f64::max)),
        ovl,
        off_surf: off,
        pts_surf: n,
        zj,
        zj0,
    })
}

/// `w.replace(/RL [\d.]+/,'')`
fn hapus_rl(w: &str) -> String {
    let b = w.as_bytes();
    let mut i = 0;
    while i + 3 < b.len() + 1 {
        if b[i..].starts_with(b"RL ") {
            let mut j = i + 3;
            while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'.') {
                j += 1;
            }
            if j > i + 3 {
                return format!("{}{}", &w[..i], &w[j..]);
            }
        }
        i += 1;
    }
    w.to_string()
}

#[allow(dead_code)]
pub(crate) fn hyp(a: f64, b: f64) -> f64 {
    hypot(a, b)
}

/// `nf(v)` (a1): `toLocaleString('id-ID')` tanpa desimal — ribuan '.'
pub(crate) fn nf0(v: f64) -> String {
    let t = crate::js::to_fixed(v.abs(), 0);
    let mut r = String::new();
    for (i, c) in t.chars().enumerate() {
        if i > 0 && (t.len() - i) % 3 == 0 {
            r.push('.');
        }
        r.push(c);
    }
    if v < 0.0 && t != "0" { format!("-{r}") } else { r }
}

/// [`Jejak`] dari satu panggilan benchStep jalur jalan (`St`, `HasilBs`)
fn jejak_bs<'x>(st: &'x super::jalan::St, r: &'x super::jalan::HasilBs) -> Jejak<'x> {
    Jejak {
        up: st.up,
        z: st.z,
        p: &st.p,
        pend: 0,
        stop: r.stop,
        toe: r.bench.as_ref().map(|x| &*x.toe),
        crest: r.bench.as_ref().map(|x| &*x.crest),
        berm: r.bench.as_ref().map(|x| x.berm),
        next: r.next.as_ref().map(|x| &*x.p),
        warn: &r.warn,
        fc: st.fc.as_deref(),
        next_fc: r.next.as_ref().and_then(|x| x.fc.as_deref()),
    }
}
