//! a12 `a12_plan.js` — Edit ▸ Front galian bulanan (rangkaian bulan).
//! Tiap bulan = beberapa poligon front; tiap front digali dari PERMUKAAN KERJA (topografi − pit dasar − bulan sebelumnya)
//! turun sampai RL bawahnya, dijepit pit final, jalan masuk dari titik sambung. Volume = tambahan galian bulan itu.
//! Perbedaan sengaja: batas pit final dibangun ulang tiap desain (HTML menyimpan potongan raster `FIN.rc` yang dihitung
//! terhadap permukaan kerja bulan lama).
use super::bangkit::{BenchK, Mesin, hyp as hypot, nf0};
use super::batas::Fin;
use super::halus::densify;
use super::jalan::{Jepit, OpsiBs, orient_all};
use super::klip::{self, CS, Sudut, c_area, c_clean, f1, in_poly, js_round};
use super::string::{self, StrK};
use super::{Base, Konteks, Opsi};
use crate::clipper::{self, ClipType, Paths};
use crate::tin_pit::Grid;
use std::rc::Rc;
use std::sync::Arc;

type P2 = [f64; 2];
type P3 = [f64; 3];

fn jmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}
fn jmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

/// Isian panel langkah 6.
#[derive(Clone, Debug)]
pub struct Isian {
    /// "Jangan melewati pit final" (`epfin`)
    pub jaga_final: bool,
    /// Dinding runcing (`epwOn`): muka bench A, rentang izin, berm B, tiap N bench; `kotak` (`epwBox`)
    pub runcing: Option<Runcing>,
    pub target: f64,
    pub toleransi: f64,
    /// "Sesuaikan ukuran poligon otomatis ke target"
    pub otomatis: bool,
    /// beda antar bulan maksimum (%), NaN = tidak diperiksa
    pub beda_maks: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Runcing {
    pub a: f64,
    pub izin: (f64, f64),
    pub b: f64,
    pub n: f64,
    pub kotak: bool,
}

/// Satu front yang diminta (`PLAN.fronts[i]`).
#[derive(Clone, Debug)]
pub struct Front {
    /// poligon front (kosong untuk drop cut)
    pub ring: Vec<P2>,
    /// RL bawah sendiri (NaN = RL base bulan ini)
    pub zb: f64,
    /// porsi volume % (NaN = rata)
    pub porsi: f64,
    pub drop: Option<Drop>,
}

/// Drop cut: titik awal (None = ujung bawah jalan bulan lalu), arah (None = otomatis), panjang lantai (NaN = otomatis).
#[derive(Clone, Debug)]
pub struct Drop {
    pub s: Option<P2>,
    pub v: Option<P2>,
    pub lf: f64,
}

/// Badan jalan rancangan (bukan pinjaman pit final) untuk akses & pita: tepi dalam, tepi luar.
type Pita = (Vec<P3>, Vec<P3>);

/// Desain satu front (tanpa `Rc`, boleh pindah utas).
#[derive(Clone)]
pub struct Desain {
    pub(crate) s: Vec<StrK>,
    pub foot: Vec<Vec<P2>>,
    pub permukaan: Arc<crate::permukaan_pit::Permukaan>,
    pub zmin: f64,
    pub warn: Vec<String>,
    pub vol: f64,
    pub jalan: Vec<Pita>,
    ring: Vec<P2>,
    cek: Option<CekFront>,
}

#[derive(Clone, Debug)]
struct CekFront {
    len: f64,
    potong: usize,
    kemiringan: f64,
    celah: Vec<f64>,
}

/// Hasil akses dari titik sambung sampai lantai front (`accessCheck` + `accAnalyze`).
#[derive(Clone, Debug, Default)]
pub struct Akses {
    pub ok: bool,
    /// titik sambung berada di permukaan yang bisa dilalui
    pub mulai: bool,
    pub len: f64,
    pub kemiringan: f64,
    pub lintasan: Vec<P3>,
    pub z0: f64,
    pub zf: f64,
    pub curam: bool,
    pub timbunan: f64,
    /// terputus: jarak ke lantai, titik ujung lintasan, sudah masuk front
    pub celah: f64,
    pub di: Option<P3>,
    pub dalam_front: bool,
    pub ruas: Option<RuasAkses>,
}

/// Ruas jalan lama vs rancangan pada lintasan akses.
#[derive(Clone, Debug, Default)]
pub struct RuasAkses {
    pub lama: f64,
    pub baru: f64,
    pub g_lama: f64,
    pub g_baru: f64,
    pub w_lama: f64,
    /// sumbu jalan lama yang dipakai
    pub sumbu: Vec<Vec<P3>>,
}

/// Satu percobaan ukuran poligon (`ev(d)`).
#[derive(Clone, Default)]
struct Coba {
    d: f64,
    v: f64,
    r: Option<Arc<Desain>>,
    ring: Vec<P2>,
    pendek: bool,
    galat: Option<String>,
    /// hasil `accTry` (undefined = belum dihitung)
    acc: Option<Option<bool>>,
    mentok: bool,
    lebih: bool,
}

/// Ringkasan satu front dalam satu bulan (`M.fr[k]`).
#[derive(Clone)]
pub struct HasilFront {
    pub drop: bool,
    pub lebih: bool,
    pub pushback: bool,
    pub varian: &'static str,
    pub v: f64,
    /// geseran poligon (m)
    pub d: f64,
    pub zb: f64,
    pub zf: f64,
    pub luas: f64,
    pub mentok: bool,
    pub warn: Vec<String>,
    pub ring: Vec<P2>,
}

/// `finCheck`: titik galian di luar tapak / lebih dalam dari pit final
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CekFinal {
    pub n: usize,
    pub luar: usize,
    pub dalam: usize,
    pub maks: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Syarat {
    /// true = tidak terpenuhi (`bad`), false = catatan (`warn`)
    pub gagal: bool,
    pub pesan: String,
    pub saran: String,
}

/// Satu bulan (`PLAN.cur` / `PLAN.months[k]`).
#[derive(Clone)]
pub struct Bulan {
    pub(crate) s: Vec<StrK>,
    pub foot: Vec<Vec<P2>>,
    pub permukaan: Arc<crate::permukaan_pit::Permukaan>,
    pub vol: f64,
    pub zmin: f64,
    pub zbase: f64,
    pub zreach: f64,
    pub target: f64,
    pub toleransi: f64,
    pub jumlah: f64,
    pub fr: Vec<HasilFront>,
    pub runcing: Option<Runcing>,
    pub final_: Option<CekFinal>,
    /// ujung bawah jalan (awal bulan berikutnya)
    pub ujung: Option<P2>,
    pub jalan: Vec<Pita>,
    /// panjang, jumlah potong, kemiringan maks %, celah
    pub cek: Option<(f64, usize, f64, Vec<f64>)>,
    pub akses: Option<Vec<Akses>>,
    pub sambung: Option<P2>,
    pub syarat: Vec<Syarat>,
}

impl Bulan {
    pub fn layak(&self) -> bool {
        !self.syarat.iter().any(|c| c.gagal)
    }
    pub fn string(&self) -> Vec<super::Str> {
        self.s.iter().map(|s| super::Str { t: s.t.to_string(), z: s.z, pts: s.pts.clone() }).collect()
    }
}

/// Rangkaian bulan (`PLAN`): pit dasar + bulan-bulan yang sudah diterima.
#[derive(Clone)]
pub struct Rangkaian {
    pub dasar_foot: Vec<Vec<P2>>,
    pub dasar_g: Arc<Grid>,
    /// volume pit dasar (pembanding bulan pertama), NaN = tidak ada
    pub dasar_vol: f64,
    pub bulan: Vec<Bulan>,
    /// titik sambung jalan utama
    pub sambung: Option<P2>,
}

fn luas_ring(r: &[P2]) -> f64 {
    let mut a = 0.0;
    for i in 0..r.len() {
        let (p, q) = (r[i], r[(i + 1) % r.len()]);
        a += p[0] * q[1] - q[0] * p[1];
    }
    a.abs() / 2.0
}
fn terluas(u: &Paths) -> &crate::clipper::Path {
    let mut b = &u[0];
    for q in u {
        if c_area(q) > c_area(b) {
            b = q;
        }
    }
    b
}
fn rapat(r: &[P2], d: f64) -> Vec<P2> {
    densify(&r.iter().map(|p| [p[0], p[1], 0.0]).collect::<Vec<_>>(), d).iter().map(|p| [p[0], p[1]]).collect()
}
fn di_tapak(f: &[Vec<P2>], x: f64, y: f64) -> bool {
    f.iter().any(|r| in_poly([x, y], r))
}
fn kotak_batas(q: &[P2]) -> (f64, f64, f64, f64) {
    let (mut a0, mut a1, mut b0, mut b1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for p in q {
        a0 = a0.min(p[0]);
        a1 = a1.max(p[0]);
        b0 = b0.min(p[1]);
        b1 = b1.max(p[1]);
    }
    (a0, a1, b0, b1)
}

/// Keadaan kerja satu bulan yang sedang dihitung; `k.ws` = tumpukan permukaan kerja (WS).
struct Kerja<'a> {
    k: Konteks,
    op: Opsi,
    is: &'a Isian,
    r: &'a Rangkaian,
    sambung: Option<P2>,
    medan: Option<Medan>,
    /// front bulan ini yang sudah selesai
    jadi: Vec<Coba>,
}

impl Runcing {
    /// `wallOv()`: periksa isian
    pub fn periksa(&self) -> Result<(), String> {
        let (a0, a1) = self.izin;
        if !self.a.is_finite() {
            return Err("Dinding runcing: isi sudut muka bench.".into());
        }
        if (a0.is_finite() && self.a < a0 - 1e-9) || (a1.is_finite() && self.a > a1 + 1e-9) {
            return Err(format!("Dinding runcing: sudut muka bench {}° di luar rentang yang diizinkan ({}–{}°).", klip::js_angka(self.a), klip::js_angka(a0), klip::js_angka(a1)));
        }
        if self.a > 90.0 {
            return Err("Dinding runcing: sudut muka bench maksimum 90°.".into());
        }
        Ok(())
    }
}

impl Kerja<'_> {
    /// konteks dengan geometri dinding sementara (`wallOv`) dan sudut tajam (`CORNER='miter'`, `__BOXY=1`)
    fn dinding(&self, tajam: bool) -> Konteks {
        let mut k = self.k.clone();
        k.set_isian("pZmax", "");
        if let Some(w) = self.is.runcing {
            k.set_isian("pA", &klip::js_angka(w.a));
            if w.b.is_finite() && w.b >= 0.0 {
                k.set_isian("pB", &klip::js_angka(w.b));
            }
            if w.n >= 1.0 {
                k.set_isian("pN", &klip::js_angka(js_round(w.n)));
            }
            k.ovr.clear();
            if tajam {
                k.corner = Sudut::Miter;
                k.kotak = true;
            }
        }
        k.sudut_cache = k.corner;
        k
    }
    fn final_(&self, m: &Mesin) -> Option<Fin> {
        if !self.is.jaga_final || self.k.fin_l.is_empty() {
            return None;
        }
        // FIN dibangun saat berkas dimuat: dengan sudut project, bukan sudut dinding runcing
        let c = m.kl.cor.replace(self.k.corner);
        let f = Fin::dari_l(m, &self.k.fin_l);
        m.kl.cor.set(c);
        Some(f).filter(|f| !f.lv.is_empty())
    }
    fn selesai(&self, m: &Mesin, mut b: Vec<BenchK>, lantai: &[super::bangkit::Lantai], warn: Vec<String>, zmin: Option<f64>, ring: Vec<P2>) -> Result<Desain, String> {
        b.sort_by(|x, y| x.zt.partial_cmp(&y.zt).unwrap_or(std::cmp::Ordering::Equal));
        if b.is_empty() {
            return Err(warn.first().cloned().unwrap_or_else(|| if zmin.is_some() { "tidak ada bench yang terbentuk".into() } else { "tidak ada bench yang terbentuk di poligon ini".into() }));
        }
        let s = string::bench_strings(m, &mut b, lantai);
        let foot = string::foot_of(m, &s);
        let p = permukaan(m, &s, &foot)?;
        let zmin = zmin.unwrap_or(b[0].zt);
        let vol = m.vol_akhir(&foot, &p.g, zmin);
        let w = m.ramp_wg().0;
        let cek = super::bangkit::road_check(&b, &p.g, w).map(|q| CekFront { len: q.len, potong: b.iter().flat_map(|x| &x.roads).filter(|r| r.inn.len() > 1 && r.inn.len() == r.out.len()).count(), kemiringan: q.grade_max, celah: q.gaps });
        let jalan = b.iter().flat_map(|q| &q.roads).filter(|r| !r.fin).map(|r| (r.inn.clone(), r.out.clone())).collect();
        Ok(Desain { s, foot, permukaan: Arc::new(p), zmin, warn, vol, jalan, ring, cek })
    }
    /// `frontGen`: atas → bawah dari permukaan kerja di dalam poligon sampai RL `zb`. `dasar` = jalan mulai di bibir terendah
    fn gen_turun(&self, ring: &[P2], zb: f64, zref: f64, dasar: bool) -> Result<Desain, String> {
        let mut k = self.dinding(true);
        let mut b = Base { kind: "poly".into(), src: ring.to_vec(), src3: rapat(ring, 2.0), z: zref, mode: "topo".into(), vein: false, w: f64::NAN, z_top: f64::NAN, z_bot: zb, rs: None, rv: None, rx: Vec::new(), lock_entry: false, pref: self.sambung, rzmax: f64::NAN, no_ramp: false, extra: Vec::new() };
        if let Some(pf) = self.sambung {
            // pintu masuk = tempat akses lama tiba di tepi poligon
            let en = self.medan.as_ref().and_then(|f| f.masuk(ring));
            let ep = en.map_or(pf, |e| [e[0], e[1]]);
            b.pref = Some(ep);
            if !dasar {
                b.rs = Some(ep);
                b.lock_entry = en.is_some();
            }
        }
        k.base = b;
        let m = Mesin::new(&k, &self.op);
        let fin = self.final_(&m);
        let (d, _) = m.topo_design(fin.as_ref(), &m.base_p(), &mut |_| {})?;
        let lantai: Vec<super::bangkit::Lantai> = d.floor.iter().map(|(z, p)| super::bangkit::Lantai { z: *z, p: p.clone() }).collect();
        self.selesai(&m, d.b, &lantai, d.warn, None, ring.to_vec())
    }
    /// genUp dari lantai `k.base` (bagian bersama `frontGenUp` & `dropGen`)
    fn gen_naik(&self, k: &Konteks, zb: f64, ring: Vec<P2>) -> Result<Desain, String> {
        let m = Mesin::new(k, &self.op);
        let fin = self.final_(&m);
        let snap = k.snap;
        let jpf = |q: &super::Poli, zz: f64, toe: bool| -> super::Poli { Rc::new(fin.as_ref().unwrap().clamp(&m, snap, q, zz, if toe { "T" } else { "C" })) };
        let jp: Option<Jepit> = if fin.is_some() { Some(&jpf) } else { None };
        let bp = m.base_p();
        let lantai = match &fin {
            Some(f) => {
                let z = m.area_z();
                m.start_set_cl(f, m.topo_fit(&bp, z), z)?.0
            }
            None => m.start_set(),
        };
        let Some(l0) = lantai.first() else { return Err("tidak ada area".into()) };
        let o = OpsiBs { zref: l0.z, zmax: f64::NAN, zmin: f64::NAN, clamp: jp, inward: false, no_k: false, fin: fin.as_ref(), proj: None };
        *m.pend0.borrow_mut() = lantai[1..].to_vec();
        let r = m.gen_up_a92(l0.p.clone(), l0.z, m.ramps_init(&bp), &o, &mut |_, _, _| {});
        m.pend0.borrow_mut().clear();
        let r = r?.0;
        self.selesai(&m, r.b, &lantai, r.warn, Some(zb), ring)
    }
    /// `frontGenUp`: poligon = LANTAI di RL bawah, bench dari lantai ke atas bersudut tajam
    fn gen_kotak(&self, ring: &[P2], zb: f64, sp: Option<P2>, dir: f64) -> Result<Desain, String> {
        let mut k = self.dinding(true);
        k.rdir = if dir < 0.0 { -1.0 } else { 1.0 };
        k.ron = true;
        k.corner = Sudut::Miter;
        k.sudut_cache = k.corner;
        k.kotak = true;
        k.base = Base { kind: "poly".into(), src: ring.to_vec(), src3: rapat(ring, 2.0), z: zb, mode: "bot".into(), vein: false, w: f64::NAN, z_top: f64::NAN, z_bot: zb, rs: sp, rv: None, rx: Vec::new(), lock_entry: false, pref: None, rzmax: f64::NAN, no_ramp: false, extra: Vec::new() };
        self.gen_naik(&k, zb, ring.to_vec())
    }
    fn kotak(&self) -> bool {
        self.is.runcing.is_some_and(|w| w.kotak)
    }
    /// `CORNER` sementara front (`SHARP() ? 'miter' : 'round'`)
    fn kl(&self, c: Sudut) -> klip::Kl {
        klip::Kl { o: self.k.o, cor: std::cell::Cell::new(c), ujung_bulat: self.k.ujung_bulat }
    }
    /// `frontRing(fr, d)`: poligon digeser d m
    fn geser(&self, ring: &[P2], d: f64) -> Option<Vec<P2>> {
        if d == 0.0 {
            return Some(ring.to_vec());
        }
        let kl = self.kl(if self.is.runcing.is_some() { Sudut::Miter } else { Sudut::Round });
        let p: Paths = kl.c_off(&vec![kl.to_c(ring)], d).into_iter().filter(|q| c_area(q) > 0.0).collect();
        if p.is_empty() { None } else { Some(kl.ring_of(terluas(&p))) }
    }
    /// `frontBase`: front yang menutupi jalan bulan lalu = pushback (dinding berjalan dimundurkan selebar jalan + 2 m)
    fn dasar_pushback(&self, ring: &[P2]) -> Option<Vec<P2>> {
        if self.r.bulan.is_empty() {
            return None;
        }
        let kl = self.kl(Sudut::Round);
        let wd = self.wg().0;
        let mut kk: Paths = Vec::new();
        for (inn, out) in self.r.bulan.iter().flat_map(|b| &b.jalan) {
            if out.len() != inn.len() || inn.len() < 2 {
                continue;
            }
            let ins = inn.iter().filter(|q| in_poly([q[0], q[1]], ring)).count();
            if (ins as f64) < 0.3 * inn.len() as f64 {
                continue;
            }
            kk.push(kl.to_c(&pita(inn, out)));
        }
        if kk.is_empty() {
            return None;
        }
        let u = kl.c_union(&vec![kl.to_c(ring)], &kl.c_off(&orient_all(&kk), wd + 2.0));
        let u: Paths = kl.c_off(&kl.c_off(&u, 8.0), -8.0).into_iter().filter(|q| c_area(q) > 0.0).collect();
        if u.is_empty() { None } else { Some(kl.ring_of(terluas(&u))) }
    }
    fn wg(&self) -> (f64, f64) {
        Mesin::new(&self.k, &self.op).ramp_wg()
    }
    /// `accTry(R)`: akses bila front `R` jadi digali
    fn coba_akses(&self, d: &Desain) -> Option<Akses> {
        let m = self.sambung?;
        let mut k = self.k.clone();
        k.ws.push(Arc::new(d.permukaan.g.clone()));
        let mut feet: Vec<&Vec<P2>> = self.r.dasar_foot.iter().chain(self.r.bulan.iter().flat_map(|b| &b.foot)).collect();
        feet.extend(self.jadi.iter().filter_map(|x| x.r.as_ref()).flat_map(|r| &r.foot));
        feet.extend(&d.foot);
        let mut jl = self.jalan_lama();
        jl.extend(&d.jalan);
        akses(&Mesin::new(&k, &self.op), m, &[d], &feet, &jl).into_iter().next()
    }
    /// badan jalan bulan-bulan sebelumnya + front bulan ini yang sudah selesai
    fn jalan_lama(&self) -> Vec<&Pita> {
        self.r.bulan.iter().flat_map(|b| &b.jalan).chain(self.jadi.iter().filter_map(|x| x.r.as_ref()).flat_map(|r| &r.jalan)).collect()
    }
    /// skor pintu masuk: tersambung & pendek paling baik; kalau putus, yang masuk paling dalam
    fn skor_akses(a: Option<Akses>) -> Option<f64> {
        a.map(|a| if a.ok { -1e6 + a.len } else if a.dalam_front { a.di.map_or(f64::NAN, |p| p[2]) } else { 1e6 })
    }
    /// `frontSolve`: geseran poligon agar volume front = porsi (dan, untuk front penentu RL base, lantainya sampai & jalannya tersambung)
    fn cari(&self, ring0: &[P2], zb: f64, zref: f64, target: f64, must: bool) -> (Coba, bool, &'static str) {
        let bx = self.kotak();
        let auto = self.is.otomatis;
        let pb = if !bx && self.sambung.is_some() { self.dasar_pushback(ring0) } else { None };
        let ring = pb.clone().unwrap_or_else(|| ring0.to_vec());
        let (mut bsp, mut bdir) = (None, 1.0);
        if bx {
            // titik awal & arah jalan di lantai: yang aksesnya tersambung dan paling pendek
            let st = jmax(1.0, js_round(ring.len() as f64 / 4.0)) as usize;
            let mut bs: Option<f64> = None;
            for i in (0..ring.len()).step_by(st) {
                for dr in [1.0, -1.0] {
                    if let Ok(r) = self.gen_kotak(&ring, zb, Some(ring[i]), dr) {
                        let sc = Self::skor_akses(self.coba_akses(&r)).unwrap_or(-(r.jalan.len() as f64));
                        if bs.is_none_or(|b| sc < b) {
                            bs = Some(sc);
                            bsp = Some(ring[i]);
                            bdir = dr;
                        }
                    }
                }
                if self.sambung.is_none() {
                    break;
                }
            }
        }
        // varian pintu masuk dipilih sekali per front (pada poligon gambar)
        let mut dasar = false;
        if !bx && self.sambung.is_some() {
            let mut bs: Option<f64> = None;
            for v in [false, true] {
                if let Ok(r) = self.gen_turun(&ring, zb, zref, v) {
                    let sc = Self::skor_akses(self.coba_akses(&r)).unwrap_or(0.0);
                    if bs.is_none_or(|b| sc < b) {
                        bs = Some(sc);
                        dasar = v;
                    }
                }
            }
        }
        let pbk = pb.is_some();
        let varian = if bx { "kotak" } else if dasar { "dasar" } else { "tepi" };
        let ev = |d: f64| -> Coba {
            // pushback: tidak boleh lebih kecil dari poligon dasar
            let d = if pbk && d < 0.0 { 0.0 } else { d };
            let Some(rg) = self.geser(&ring, d).filter(|r| r.len() >= 3) else { return Coba { d, ..Default::default() } };
            match if bx { self.gen_kotak(&rg, zb, bsp, bdir) } else { self.gen_turun(&rg, zb, zref, dasar) } {
                Ok(r) => Coba { d, v: r.vol, pendek: r.zmin > zb + 0.01, r: Some(Arc::new(r)), ring: rg, ..Default::default() },
                Err(e) => Coba { d, galat: Some(e), ..Default::default() },
            }
        };
        let a = ev(0.0);
        if must && auto {
            let h = self.cari_penentu(&ev, &a, target, true, pbk).or_else(|| self.cari_penentu(&ev, &a, target, false, pbk));
            return (h.unwrap_or(a), pbk, varian);
        }
        if !auto || !(target > 0.0) {
            return (a, pbk, varian);
        }
        let ok = |x: &Coba| (x.v - target).abs() <= 0.02 * target;
        if ok(&a) {
            return (a, pbk, varian);
        }
        let mut best = a.clone();
        let better = |best: &mut Coba, x: &Coba| {
            if x.r.is_some() && (x.v - target).abs() < (best.v - target).abs() {
                *best = x.clone();
            }
        };
        let (mut lo, mut hi): (Option<Coba>, Option<Coba>) = (None, None);
        if a.v < target {
            lo = Some(a.clone());
            let (mut d, mut pv) = (8.0, a.v);
            for k in 0..6 {
                let x = ev(d);
                better(&mut best, &x);
                if x.v >= target {
                    hi = Some(x);
                    break;
                }
                // tidak bertambah lagi: tertahan pit final
                if k > 1 && x.v < pv * 1.01 {
                    break;
                }
                pv = x.v;
                lo = Some(x);
                d *= 1.8;
            }
        } else {
            hi = Some(a.clone());
            let mut d = -6.0;
            for _ in 0..6 {
                let x = ev(d);
                better(&mut best, &x);
                if x.v <= target {
                    lo = Some(x);
                    break;
                }
                hi = Some(x);
                d *= 1.8;
            }
        }
        let mentok = hi.is_none();
        if let (Some(mut lo), Some(mut hi)) = (lo, hi) {
            for _ in 0..7 {
                if ok(&best) {
                    break;
                }
                let t = (target - lo.v) / jmax(1.0, hi.v - lo.v);
                let x = ev(lo.d + (hi.d - lo.d) * jmax(0.15, jmin(0.85, t)));
                better(&mut best, &x);
                if x.v < target {
                    lo = x;
                } else {
                    hi = x;
                }
                if (hi.d - lo.d).abs() < 0.3 {
                    break;
                }
            }
        }
        best.mentok = mentok;
        (best, pbk, varian)
    }
    /// front penentu RL base: poligon TERKECIL yang lantainya sampai RL base dan jalannya tersambung, lalu diperbesar sampai porsi
    fn cari_penentu(&self, ev: &dyn Fn(f64) -> Coba, a: &Coba, target: f64, perlu_akses: bool, pbk: bool) -> Option<Coba> {
        let ok_r = |x: &mut Coba| -> bool {
            let Some(r) = x.r.clone().filter(|_| !x.pendek) else { return false };
            if !perlu_akses || self.sambung.is_none() {
                return true;
            }
            if x.acc.is_none() {
                x.acc = Some(self.coba_akses(&r).map(|a| a.ok));
            }
            x.acc == Some(Some(true))
        };
        let mut a = a.clone();
        let (mut lo, mut hi): (f64, Option<Coba>);
        if ok_r(&mut a) {
            hi = Some(a);
            if pbk {
                lo = -1.0;
            } else {
                let mut l = None;
                let mut d = -5.0;
                for _ in 0..6 {
                    let mut x = ev(d);
                    if ok_r(&mut x) {
                        hi = Some(x);
                        d *= 1.7;
                    } else {
                        l = Some(d);
                        break;
                    }
                }
                lo = l.unwrap_or_else(|| hi.as_ref().unwrap().d - 3.0);
            }
        } else {
            lo = 0.0;
            hi = None;
            for k in 1..=12 {
                let mut x = ev(6.0 * k as f64);
                if ok_r(&mut x) {
                    hi = Some(x);
                    break;
                }
                lo = 6.0 * k as f64;
            }
        }
        let mut hi = hi?;
        for _ in 0..3 {
            if !(hi.d - lo > 1.2) {
                break;
            }
            let m = (lo + hi.d) / 2.0;
            let mut x = ev(m);
            if ok_r(&mut x) {
                hi = x;
            } else {
                lo = m;
            }
        }
        if !(target > 0.0) || hi.v >= 0.98 * target {
            return Some(hi);
        }
        let hd = hi.d;
        let mut c = vec![hi];
        for dd in [4.0, 8.0, 12.0, 16.0, 22.0, 28.0, 36.0, 46.0] {
            let mut x = ev(hd + dd);
            let (o, v) = (ok_r(&mut x), x.v);
            if o {
                c.push(x);
            }
            if v > 1.25 * target {
                break;
            }
        }
        let urut = |c: &mut Vec<Coba>| c.sort_by(|p, q| p.d.partial_cmp(&q.d).unwrap_or(std::cmp::Ordering::Equal));
        urut(&mut c);
        // indeks `best` dilacak lewat geserannya (C unik per d)
        let mut best: Option<usize> = None;
        for (i, x) in c.iter().enumerate() {
            if x.v <= 1.1 * target && best.is_none_or(|b| x.v > c[b].v) {
                best = Some(i);
            }
        }
        let Some(mut bi) = best else {
            let mut b = 0;
            for (i, x) in c.iter().enumerate() {
                if x.v < c[b].v {
                    b = i;
                }
            }
            return Some(c.swap_remove(b));
        };
        for _ in 0..3 {
            if !((c[bi].v - target).abs() > 0.03 * target) {
                break;
            }
            let nb = if c[bi].v < target { c.get(bi + 1) } else { bi.checked_sub(1).and_then(|i| c.get(i)) };
            let Some(nb) = nb.filter(|n| (n.v - target) * (c[bi].v - target) <= 0.0) else { break };
            let mut x = ev((c[bi].d + nb.d) / 2.0);
            if !ok_r(&mut x) {
                break;
            }
            let d = if (x.v - target).abs() < (c[bi].v - target).abs() { x.d } else { c[bi].d };
            c.push(x);
            urut(&mut c);
            bi = c.iter().position(|q| q.d == d).unwrap_or(bi);
        }
        Some(c.swap_remove(bi))
    }
}

fn pita(inn: &[P3], out: &[P3]) -> Vec<P2> {
    inn.iter().chain(out.iter().rev()).map(|q| [q[0], q[1]]).collect()
}
fn permukaan(m: &Mesin, s: &[StrK], foot: &[Vec<P2>]) -> Result<crate::permukaan_pit::Permukaan, String> {
    let tz = |e: f64, n: f64| m.topo_z(e, n);
    crate::permukaan_pit::surf_of(s.iter().map(|q| (q.t, q.pts.as_slice())), foot, 0.0, true, m.ada_topo(), &tz, m.k.o)
}

// ===== akses dari titik sambung lewat permukaan yang bisa dilalui alat =====

type Lintas = (Vec<f64>, Vec<i32>);

/// `accGrid`: raster 1 m permukaan kerja dihaluskan 5×5; sel dilalui bila kemiringan ≤ 25 % (3×3 sel)
struct Medan {
    x0: f64,
    y0: f64,
    nx: i64,
    ny: i64,
    /// f32 seperti Float32Array di HTML (nilai ikut menentukan lintasan)
    z: Vec<f32>,
    z0: Vec<f32>,
    ok: Vec<bool>,
    st: Option<usize>,
    lims: [f64; 4],
    flds: std::cell::RefCell<[Option<Rc<Lintas>>; 4]>,
}

impl Medan {
    fn baru(m: &Mesin, p: P2, x0: f64, y0: f64, x1: f64, y1: f64) -> Medan {
        let mg = 40.0;
        let (x0, y0) = (x0.min(p[0]) - mg, y0.min(p[1]) - mg);
        let (x1, y1) = (x1.max(p[0]) + mg, y1.max(p[1]) + mg);
        let (nx, ny) = ((x1 - x0).ceil() as i64 + 1, (y1 - y0).ceil() as i64 + 1);
        let n = (nx * ny) as usize;
        let mut z0 = vec![0f32; n];
        for j in 0..ny {
            for i in 0..nx {
                z0[(j * nx + i) as usize] = m.topo_z(x0 + i as f64, y0 + j as f64) as f32;
            }
        }
        let mut z = vec![f32::NAN; n];
        for j in 0..ny {
            for i in 0..nx {
                let k = (j * nx + i) as usize;
                if z0[k].is_nan() {
                    continue;
                }
                let (mut sm, mut c) = (0.0f64, 0);
                for jj in (j - 2).max(0)..=(j + 2).min(ny - 1) {
                    for ii in (i - 2).max(0)..=(i + 2).min(nx - 1) {
                        let v = z0[(jj * nx + ii) as usize];
                        if !v.is_nan() {
                            sm += v as f64;
                            c += 1;
                        }
                    }
                }
                z[k] = (sm / c as f64) as f32;
            }
        }
        let mut ok0 = vec![false; n];
        let w = nx as usize;
        for j in 2..ny - 2 {
            for i in 2..nx - 2 {
                let k = (j * nx + i) as usize;
                if z[k].is_nan() {
                    continue;
                }
                let gx = (z[k + 1] as f64 - z[k - 1] as f64) / 2.0;
                let gy = (z[k + w] as f64 - z[k - w] as f64) / 2.0;
                ok0[k] = gx.is_finite() && gy.is_finite() && hypot(gx, gy) <= 0.25;
            }
        }
        let mut ok = vec![false; n];
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let k = (j * nx + i) as usize;
                ok[k] = [k - w, k, k + w].iter().all(|&q| ok0[q - 1] && ok0[q] && ok0[q + 1]);
            }
        }
        let mut f = Medan { x0, y0, nx, ny, z, z0, ok, st: None, lims: [m.ramp_wg().1 + 0.04, 0.16, 0.20, 0.25], flds: Default::default() };
        let (ci, cj) = f.sel(p[0], p[1]);
        let mut bd = 1e9;
        for dj in -20..=20i64 {
            for di in -20..=20i64 {
                let Some(k) = f.idx(ci + di, cj + dj).filter(|&k| f.ok[k]) else { continue };
                let d = hypot(di as f64, dj as f64);
                if d < bd {
                    bd = d;
                    f.st = Some(k);
                }
            }
        }
        f
    }
    fn sel(&self, x: f64, y: f64) -> (i64, i64) {
        (js_round(x - self.x0) as i64, js_round(y - self.y0) as i64)
    }
    /// indeks sel di dalam raster (tanpa tepi)
    fn idx(&self, i: i64, j: i64) -> Option<usize> {
        if i < 1 || j < 1 || i >= self.nx - 1 || j >= self.ny - 1 { None } else { Some((j * self.nx + i) as usize) }
    }
    fn ij(&self, k: usize) -> (i64, i64) {
        (k as i64 % self.nx, k as i64 / self.nx)
    }
    fn xy(&self, k: usize) -> P2 {
        let (i, j) = self.ij(k);
        [self.x0 + i as f64, self.y0 + j as f64]
    }
    /// lintasan terpendek (Dijkstra 8 arah) dengan batas kemiringan searah jalan
    fn lintas(&self, li: usize) -> Rc<Lintas> {
        if let Some(f) = &self.flds.borrow()[li] {
            return f.clone();
        }
        let gmax = self.lims[li];
        let mut d = vec![f64::INFINITY; self.z.len()];
        let mut p = vec![-1i32; self.z.len()];
        if let Some(st) = self.st {
            d[st] = 0.0;
            // heap biner persis seperti HTML: urutan sel berjarak sama ikut menentukan lintasan
            let mut h: Vec<(f64, usize)> = vec![(0.0, st)];
            while let Some(&(d0, k)) = h.first() {
                let last = h.pop().unwrap();
                let n = h.len();
                if n > 0 {
                    let mut i = 0;
                    loop {
                        let mut l = 2 * i + 1;
                        if l >= n {
                            break;
                        }
                        if l + 1 < n && h[l + 1].0 < h[l].0 {
                            l += 1;
                        }
                        if h[l].0 >= last.0 {
                            break;
                        }
                        h[i] = h[l];
                        i = l;
                    }
                    h[i] = last;
                }
                if d0 > d[k] {
                    continue;
                }
                let (i, j) = self.ij(k);
                for dj in -1..=1i64 {
                    for di in -1..=1i64 {
                        if di == 0 && dj == 0 {
                            continue;
                        }
                        let Some(q) = self.idx(i + di, j + dj).filter(|&q| self.ok[q]) else { continue };
                        let l = hypot(di as f64, dj as f64);
                        if (self.z[q] as f64 - self.z[k] as f64).abs() / l > gmax {
                            continue;
                        }
                        let nd = d0 + l;
                        if nd < d[q] {
                            d[q] = nd;
                            p[q] = k as i32;
                            let mut i = h.len();
                            h.push((nd, q));
                            while i > 0 {
                                let r = (i - 1) >> 1;
                                if h[r].0 <= nd {
                                    break;
                                }
                                h[i] = h[r];
                                i = r;
                            }
                            h[i] = (nd, q);
                        }
                    }
                }
            }
        }
        let r = Rc::new((d, p));
        self.flds.borrow_mut()[li] = Some(r.clone());
        r
    }
    /// `accEntry`: tempat akses dari jalan utama pertama kali tiba di tepi poligon
    fn masuk(&self, ring: &[P2]) -> Option<P3> {
        self.st?;
        let mut r = ring.to_vec();
        r.push(ring[0]);
        let tepi = rapat(&r, 1.5);
        for li in 0..4 {
            let fl = self.lintas(li);
            let (mut bd, mut bp) = (f64::INFINITY, None);
            for p in &tepi {
                let (ci, cj) = self.sel(p[0], p[1]);
                for dj in -3..=3i64 {
                    for di in -3..=3i64 {
                        let Some(k) = self.idx(ci + di, cj + dj) else { continue };
                        let v = fl.0[k] + hypot(di as f64, dj as f64);
                        if v < bd {
                            bd = v;
                            bp = Some([p[0], p[1], self.z[k] as f64]);
                        }
                    }
                }
            }
            if bp.is_some() {
                return bp;
            }
        }
        None
    }
    /// `accForce`: badan jalan rancangan bisa dilalui pada RL rancangannya (timbunan ≤ 2 m) → timbunan terbesar
    fn paksa(&mut self, jalan: &[&Pita]) -> f64 {
        let mut isi = 0.0;
        let mut fc: Vec<usize> = Vec::new();
        for (inn, out) in jalan {
            if out.len() != inn.len() {
                continue;
            }
            for t in 0..inn.len().saturating_sub(1) {
                let q: Vec<P2> = [inn[t], inn[t + 1], out[t + 1], out[t]].iter().map(|p| [p[0], p[1]]).collect();
                let (za, zb) = (inn[t][2], inn[t + 1][2]);
                let ma = [(inn[t][0] + out[t][0]) / 2.0, (inn[t][1] + out[t][1]) / 2.0];
                let mb = [(inn[t + 1][0] + out[t + 1][0]) / 2.0, (inn[t + 1][1] + out[t + 1][1]) / 2.0];
                let (ux, uy) = (mb[0] - ma[0], mb[1] - ma[1]);
                let ul = ux * ux + uy * uy;
                let ul = if ul == 0.0 || ul.is_nan() { 1.0 } else { ul };
                let (a0, a1, b0, b1) = kotak_batas(&q);
                let mut y = b0.floor();
                while y <= b1 + 1.0 {
                    let mut x = a0.floor();
                    while x <= a1 + 1.0 {
                        let (i, j) = self.sel(x, y);
                        x += 1.0;
                        let Some(k) = self.idx(i, j) else { continue };
                        let [xx, yy] = self.xy(k);
                        if !in_poly([xx, yy], &q) {
                            continue;
                        }
                        // RL rancangan diinterpolasi sepanjang ruas
                        let uu = jmax(0.0, jmin(1.0, ((xx - ma[0]) * ux + (yy - ma[1]) * uy) / ul));
                        let zd = za + (zb - za) * uu;
                        let z0 = self.z0[k] as f64;
                        if z0.is_nan() || z0 < zd - 2.0 || z0 > zd + 0.7 {
                            continue;
                        }
                        self.ok[k] = true;
                        self.z[k] = zd as f32;
                        fc.push(k);
                        if zd - z0 > isi {
                            isi = zd - z0;
                        }
                    }
                    y += 1.0;
                }
            }
        }
        // apron: tanah yang rata dengan badan jalan (±0,8 m) dalam 3 m dari tepinya ikut bisa dilalui
        for k in fc {
            let (i, j) = self.ij(k);
            let zd = self.z[k] as f64;
            for dj in -3..=3i64 {
                for di in -3..=3i64 {
                    let Some(q) = self.idx(i + di, j + dj).filter(|&q| !self.ok[q]) else { continue };
                    let z0 = self.z0[q];
                    if !z0.is_nan() && (z0 as f64 - zd).abs() <= 0.8 {
                        self.ok[q] = true;
                        self.z[q] = z0;
                    }
                }
            }
        }
        isi
    }
}

/// `accessCheck(M, fronts, feet, roadsB)`: kosong bila tanpa topografi
fn akses(m: &Mesin, mt: P2, fronts: &[&Desain], feet: &[&Vec<P2>], jalan: &[&Pita]) -> Vec<Akses> {
    if !m.ada_topo() {
        return Vec::new();
    }
    let (mut x0, mut x1, mut y0, mut y1) = (mt[0], mt[0], mt[1], mt[1]);
    for p in feet.iter().flat_map(|r| r.iter()) {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    let mut f = Medan::baru(m, mt, x0, y0, x1, y1);
    let isi = f.paksa(jalan);
    let g = m.ramp_wg().1;
    // sasaran tiap front: sel lantai (RL lantai ±0,8 m)
    let sasaran: Vec<Vec<usize>> = fronts
        .iter()
        .map(|r| {
            let mut o = Vec::new();
            for s in r.s.iter().filter(|s| s.t == "floor") {
                let rg: Vec<P2> = s.pts.iter().map(|p| [p[0], p[1]]).collect();
                let (a0, a1, b0, b1) = kotak_batas(&rg);
                let mut y = b0;
                while y <= b1 {
                    let mut x = a0;
                    while x <= a1 {
                        if in_poly([x, y], &rg) {
                            let (i, j) = f.sel(x, y);
                            if let Some(k) = f.idx(i, j)
                                && f.ok[k]
                                && (f.z[k] as f64 - r.zmin).abs() < 0.8
                            {
                                o.push(k);
                            }
                        }
                        x += 2.0;
                    }
                    y += 2.0;
                }
            }
            o
        })
        .collect();
    let mut out: Vec<Akses> = vec![Akses::default(); fronts.len()];
    for li in 0..4 {
        let fl = f.lintas(li);
        for (fi, r) in fronts.iter().enumerate() {
            if out[fi].ok {
                continue;
            }
            let (mut best, mut bd) = (None, f64::INFINITY);
            for &k in &sasaran[fi] {
                if fl.0[k] < bd {
                    bd = fl.0[k];
                    best = Some(k);
                }
            }
            // titik terendah yang terjangkau di dalam tapak front (`atas` = batas RL)
            let terendah = |atas: f64| {
                let (mut lk, mut lz) = (None, 1e18f64);
                for k in 0..f.z.len() {
                    let z = f.z[k] as f64;
                    if !fl.0[k].is_finite() || z > atas || !(z < lz) {
                        continue;
                    }
                    let [x, y] = f.xy(k);
                    if di_tapak(&r.foot, x, y) {
                        lz = z;
                        lk = Some(k);
                    }
                }
                lk
            };
            if best.is_none() {
                // lantai dianggap tercapai bila lintasan sampai ke RL lantai di dalam tapak front
                best = terendah(r.zmin + 0.6);
                if let Some(k) = best {
                    bd = fl.0[k];
                }
            }
            let mulai = f.st.is_some();
            if let Some(b) = best {
                let (mut lintasan, mut gm, mut k) = (Vec::new(), 0.0, b as i32);
                while k >= 0 {
                    let u = k as usize;
                    let [x, y] = f.xy(u);
                    lintasan.push([x, y, f.z[u] as f64]);
                    let p = fl.1[u];
                    if p >= 0 {
                        let ((i, j), (pi, pj)) = (f.ij(u), f.ij(p as usize));
                        gm = jmax(gm, (f.z[u] as f64 - f.z[p as usize] as f64).abs() / hypot((i - pi) as f64, (j - pj) as f64));
                    }
                    k = p;
                }
                lintasan.reverse();
                out[fi] = Akses { ok: true, mulai, len: bd, kemiringan: gm, lintasan, z0: f.st.map_or(f64::NAN, |s| f.z[s] as f64), zf: r.zmin, curam: f.lims[li] > g + 0.045, timbunan: isi, celah: f64::NAN, ..Default::default() };
            } else {
                let (mut tx, mut ty, mut n) = (0.0, 0.0, 0.0);
                for p in r.s.iter().filter(|s| s.t == "floor").flat_map(|s| &s.pts) {
                    tx += p[0];
                    ty += p[1];
                    n += 1.0;
                }
                tx /= jmax(1.0, n);
                ty /= jmax(1.0, n);
                let (mut bk, mut bb) = (None, 1e18f64);
                for k in 0..f.z.len() {
                    if fl.0[k].is_finite() {
                        let [x, y] = f.xy(k);
                        let d = hypot(x - tx, y - ty);
                        if d < bb {
                            bb = d;
                            bk = Some(k);
                        }
                    }
                }
                let lk = terendah(f64::INFINITY);
                out[fi] = Akses {
                    ok: false,
                    mulai,
                    celah: bb,
                    di: lk.or(bk).map(|k| {
                        let [x, y] = f.xy(k);
                        [x, y, f.z[k] as f64]
                    }),
                    dalam_front: lk.is_some(),
                    zf: r.zmin,
                    ..Default::default()
                };
            }
        }
        if out.iter().all(|o| o.ok) {
            break;
        }
    }
    out
}

/// `rdpL(P, tol)`: penyederhanaan Douglas–Peucker di denah
fn sederhana(p: &[P3], tol: f64) -> Vec<P3> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut keep = vec![false; p.len()];
    keep[0] = true;
    keep[p.len() - 1] = true;
    let mut st = vec![(0, p.len() - 1)];
    while let Some((i0, i1)) = st.pop() {
        if i1 - i0 < 2 {
            continue;
        }
        let (a, b) = (p[i0], p[i1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l2 = dx * dx + dy * dy;
        let l2 = if l2 == 0.0 { 1.0 } else { l2 };
        let (mut m, mut mi) = (-1.0, i0);
        for (i, q) in p.iter().enumerate().take(i1).skip(i0 + 1) {
            let t = jmax(0.0, jmin(1.0, ((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / l2));
            let (ex, ey) = (q[0] - a[0] - t * dx, q[1] - a[1] - t * dy);
            let d = ex * ex + ey * ey;
            if d > m {
                m = d;
                mi = i;
            }
        }
        if m > tol * tol {
            keep[mi] = true;
            st.push((i0, mi));
            st.push((mi, i1));
        }
    }
    p.iter().zip(keep).filter(|x| x.1).map(|x| *x.0).collect()
}

/// `accAnalyze`: ruas jalan lama vs rancangan; kemiringan di sumbu, lebar jalan lama melintang
fn ruas_akses(m: &Mesin, a: &mut Akses, jalan: &[&Pita]) {
    if !a.ok || a.lintasan.len() < 4 {
        return;
    }
    struct T {
        x: f64,
        y: f64,
        z: f64,
        px: f64,
        py: f64,
        ux: f64,
        uy: f64,
        s: f64,
        nw: bool,
        g: f64,
        w: f64,
    }
    let w = m.ramp_wg().0;
    let p = &a.lintasan;
    let rp: Vec<Vec<P2>> = jalan.iter().filter(|(i, o)| o.len() == i.len() && i.len() > 1).map(|(i, o)| pita(i, o)).collect();
    let ax = sederhana(p, jmax(3.0, w * 0.4));
    let mut s: Vec<T> = Vec::new();
    let mut pi = 0;
    for k in 0..ax.len() - 1 {
        let (aa, b) = (ax[k], ax[k + 1]);
        let l = hypot(b[0] - aa[0], b[1] - aa[1]);
        let n = jmax(1.0, js_round(l / 5.0)) as usize;
        for t in 0..if k + 2 == ax.len() { n + 1 } else { n } {
            let x = aa[0] + (b[0] - aa[0]) * t as f64 / n as f64;
            let y = aa[1] + (b[1] - aa[1]) * t as f64 / n as f64;
            let (mut bd, mut bi) = (1e18, pi);
            for (i, q) in p.iter().enumerate().skip(pi) {
                let d = (q[0] - x) * (q[0] - x) + (q[1] - y) * (q[1] - y);
                if d < bd {
                    bd = d;
                    bi = i;
                }
                if d > bd + 900.0 {
                    break;
                }
            }
            pi = bi;
            let l1 = if l == 0.0 { 1.0 } else { l };
            s.push(T { x, y, z: p[bi][2], px: p[bi][0], py: p[bi][1], ux: (b[0] - aa[0]) / l1, uy: (b[1] - aa[1]) / l1, s: 0.0, nw: false, g: f64::NAN, w: 0.0 });
        }
    }
    if s.len() < 3 {
        return;
    }
    let mut cum = 0.0;
    for i in 0..s.len() {
        if i > 0 {
            cum += hypot(s[i].x - s[i - 1].x, s[i].y - s[i - 1].y);
        }
        s[i].s = cum;
        s[i].nw = rp.iter().any(|r| in_poly([s[i].px, s[i].py], r));
    }
    // kemiringan sumbu pada jendela 15 m
    for i in 0..s.len() {
        let mut j = i;
        while j < s.len() - 1 && s[j].s - s[i].s < 15.0 {
            j += 1;
        }
        let d = s[j].s - s[i].s;
        s[i].g = if d >= 10.0 { (s[j].z - s[i].z).abs() / d } else { f64::NAN };
    }
    // lebar melintang jalan lama: ke kiri & kanan selama permukaan masih setinggi badan jalan
    for q in s.iter_mut().filter(|q| !q.nw) {
        let mut wd = 1.0;
        for sd in [1.0, -1.0] {
            for o in 1..=25 {
                let o = o as f64;
                let t = m.topo_z(q.px - q.uy * o * sd, q.py + q.ux * o * sd);
                if !t.is_finite() || (t - q.z).abs() > 0.8 + 0.05 * o {
                    break;
                }
                wd += 1.0;
            }
        }
        q.w = wd;
    }
    let mut seg: Vec<(bool, Vec<P3>, f64, f64)> = Vec::new();
    for q in &s {
        match seg.last_mut().filter(|c| c.0 == q.nw) {
            Some(c) => {
                let e = c.1[c.1.len() - 1];
                c.2 += hypot(q.x - e[0], q.y - e[1]);
            }
            None => seg.push((q.nw, Vec::new(), 0.0, 0.0)),
        }
        let c = seg.last_mut().unwrap();
        c.1.push([q.x, q.y, q.z]);
        if q.g.is_finite() && q.g > c.3 {
            c.3 = q.g;
        }
    }
    // lebar tersempit: median bergerak 3 sampel
    let lm: Vec<f64> = s.iter().filter(|q| !q.nw).map(|q| q.w).collect();
    let mut wmin = 1e9f64;
    for v in lm.windows(3) {
        wmin = wmin.min(v[0].max(v[1]).min(v[0].min(v[1]).max(v[2])));
    }
    let mut r = RuasAkses { w_lama: if wmin < 1e8 { wmin } else { f64::NAN }, ..Default::default() };
    for (nw, pts, len, g) in seg {
        if nw {
            r.baru += len;
            r.g_baru = r.g_baru.max(g);
        } else {
            r.lama += len;
            r.g_lama = r.g_lama.max(g);
            if pts.len() > 1 {
                r.sumbu.push(pts);
            }
        }
    }
    a.ruas = Some(r);
}

// ===== drop cut: ramp turun di lantai lama =====

/// `dropAxis`: titik awal, RL, arah, panjang lantai
struct Poros {
    s: P2,
    zs: f64,
    u: P2,
    run: f64,
}

fn jalan_lantai(m: &Mesin, s: P2, u: P2, zs: f64, lmax: f64) -> f64 {
    let hw = m.ramp_wg().0 / 2.0 + 2.0;
    let n = [-u[1], u[0]];
    let mut t = 2.0;
    while t <= lmax {
        let ok = [-hw, 0.0, hw].iter().all(|o| {
            let z = m.topo_z(s[0] + u[0] * t + n[0] * o, s[1] + u[1] * t + n[1] * o);
            z.is_finite() && z <= zs + 1.5 && z >= zs - 2.5
        });
        if !ok {
            break;
        }
        t += 2.0;
    }
    t - 2.0
}
fn poros_lantai(m: &Mesin, s0: P2, z0: f64, perlu: f64) -> Option<Poros> {
    let arah = |k: usize| {
        let a = (k * 5) as f64 * std::f64::consts::PI / 180.0;
        [crate::jsmath::cos(a), crate::jsmath::sin(a)]
    };
    let mut best: Option<(f64, Poros)> = None;
    for ix in -10..=10 {
        for iy in -10..=10 {
            let (dx, dy) = ((3 * ix) as f64, (3 * iy) as f64);
            let sh = hypot(dx, dy);
            if sh > 30.5 {
                continue;
            }
            let s = [s0[0] + dx, s0[1] + dy];
            let zs = m.topo_z(s[0], s[1]);
            if !zs.is_finite() || (zs - z0).abs() > 0.75 {
                continue;
            }
            let run: Vec<f64> = (0..72).map(|k| jalan_lantai(m, s, arah(k), zs, perlu + 10.0)).collect();
            for k in 0..72 {
                let r = |j: usize| run[k].min(run[(k + j) % 72]);
                let sc = run[k] + 0.5 * (r(71) + r(1)) + 0.25 * (r(70) + r(2)) - 0.4 * sh;
                if best.as_ref().is_none_or(|b| sc > b.0) {
                    best = Some((sc, Poros { s, zs, u: arah(k), run: run[k] }));
                }
            }
        }
    }
    best.map(|b| b.1)
}

/// `floorRegion`: poligon lantai lama di sekitar S (sel ber-RL ≈ zs yang tersambung), digeser masuk selebar satu muka bench
fn lantai_lama(m: &Mesin, s: P2, zs: f64, tol: f64) -> Option<Vec<P2>> {
    const RM: usize = 140;
    const N: usize = 2 * RM + 1;
    let (x0, y0) = (s[0] - RM as f64, s[1] - RM as f64);
    let mut ok = vec![false; N * N];
    for j in 0..N {
        for i in 0..N {
            let z = m.topo_z(x0 + i as f64, y0 + j as f64);
            ok[j * N + i] = z.is_finite() && (z - zs).abs() <= tol;
        }
    }
    let mut s0 = RM * N + RM;
    if !ok[s0] {
        let mut bd = 1e9;
        for j in RM - 12..=RM + 12 {
            for i in RM - 12..=RM + 12 {
                if ok[j * N + i] {
                    let d = hypot(i as f64 - RM as f64, j as f64 - RM as f64);
                    if d < bd {
                        bd = d;
                        s0 = j * N + i;
                    }
                }
            }
        }
        if bd > 1e8 {
            return None;
        }
    }
    let mut seen = vec![false; N * N];
    seen[s0] = true;
    let mut q = vec![s0];
    while let Some(k) = q.pop() {
        let (i, j) = (k % N, k / N);
        let mut coba = |m: usize| {
            if !seen[m] && ok[m] {
                seen[m] = true;
                q.push(m);
            }
        };
        if i + 1 < N {
            coba(k + 1);
        }
        if i > 0 {
            coba(k - 1);
        }
        if j + 1 < N {
            coba(k + N);
        }
        if j > 0 {
            coba(k - N);
        }
    }
    let kl = klip::Kl { o: m.k.o, cor: std::cell::Cell::new(Sudut::Round), ujung_bulat: m.k.ujung_bulat };
    let mut rs: Paths = Vec::new();
    for j in 0..N {
        let mut xs: Option<usize> = None;
        for i in 0..=N {
            let on = i < N && seen[j * N + i];
            match (on, xs) {
                (true, None) => xs = Some(i),
                (false, Some(a)) => {
                    let (a, b, c, d) = (x0 + (a as f64 - 0.5), x0 + (i as f64 - 0.5), y0 + (j as f64 - 0.5), y0 + (j as f64 + 0.5));
                    rs.push(kl.to_c(&[[a, c], [b, c], [b, d], [a, d]]));
                    xs = None;
                }
                _ => {}
            }
        }
    }
    if rs.is_empty() {
        return None;
    }
    let p = m.pn();
    let ain = p.h / crate::jsmath::tan(jmin(p.aa, 88.9) * std::f64::consts::PI / 180.0);
    let u = kl.c_bool(&rs, &Vec::new(), ClipType::Union);
    let u = kl.c_off(&kl.c_off(&u, -2.5), 1.5 - ain);
    let u: Paths = c_clean(&clipper::clean_polygons(&u, 0.3 * CS), 2.0).into_iter().filter(|r| c_area(r) > 0.0).collect();
    if u.is_empty() { None } else { Some(kl.ring_of(terluas(&u))) }
}

impl Kerja<'_> {
    /// `dropStart`
    fn awal_drop(&self, d: &Drop) -> Option<P2> {
        d.s.or_else(|| self.r.bulan.last().and_then(|b| b.ujung))
    }
    /// `dropGen` (ukuran tetap: ramp + lantai awal)
    fn gen_drop(&self, p: &Poros, zb: f64, lf: f64) -> Result<Desain, String> {
        let (w, g) = self.wg();
        let (s, u, zs) = (p.s, p.u, p.zs);
        let l = (zs - zb) / g;
        let n = [-u[1], u[0]];
        let hw = jmax(w / 2.0, 7.5);
        let p0 = [s[0] + u[0] * l, s[1] + u[1] * l];
        let q = |t: f64, o: f64| [p0[0] + u[0] * t + n[0] * o, p0[1] + u[1] * t + n[1] * o];
        let ring = vec![q(0.0, -hw), q(lf, -hw), q(lf, hw), q(0.0, hw)];
        let mut k = self.dinding(self.kotak());
        k.set_isian("rL", "0");
        k.rpat = "free".into();
        k.ron = true;
        k.base = Base { kind: "poly".into(), src: ring.clone(), src3: rapat(&ring, 2.0), z: zb, mode: "bot".into(), vein: false, w: f64::NAN, z_top: f64::NAN, z_bot: zb, rs: Some(p0), rv: Some([-u[0], -u[1]]), rx: Vec::new(), lock_entry: false, pref: None, rzmax: zs, no_ramp: false, extra: Vec::new() };
        self.gen_naik(&k, zb, ring)
    }
    /// `dropSpiral`: lantai lama terlalu pendek untuk ramp lurus → ramp mengikuti tepi lantai lama
    fn gen_lingkar(&self, s: P2, zs: f64, zb: f64) -> Option<Desain> {
        let k = self.dinding(false);
        let ring = lantai_lama(&Mesin::new(&k, &self.op), s, zs, 0.75).filter(|r| r.len() >= 4)?;
        let dasar = || self.gen_turun(&ring, zb, zb, true);
        match self.gen_turun(&ring, zb, zb, false) {
            Ok(r) if r.zmin <= zb + 0.01 => Some(r),
            // galat di percobaan kedua membuang hasil pertama (perilaku HTML)
            Ok(r) => dasar().ok().map(|r2| if r2.zmin < r.zmin { r2 } else { r }),
            Err(_) => dasar().ok(),
        }
    }
    /// `dropSolve`
    fn cari_drop(&self, dr: &Drop, zb: f64, porsi: f64) -> Result<Coba, String> {
        let m = Mesin::new(&self.k, &self.op);
        let (w, g) = m.ramp_wg();
        let s0 = self.awal_drop(dr).ok_or("drop cut: belum ada titik awal ramp (klik ujung bawah jalan lama di lantai pit)")?;
        let z0 = m.topo_z(s0[0], s0[1]);
        if !z0.is_finite() {
            return Err("drop cut: titik awal ramp di luar topografi".into());
        }
        if z0 - zb < 1.0 {
            return Err(format!("drop cut: titik awal ramp (RL {}) sudah berada di RL bawah {} atau lebih rendah", f1(z0), f1(zb)));
        }
        let lf = if dr.lf > 0.0 { dr.lf } else { jmax(15.0, w) };
        let l = (z0 - zb) / g;
        let p = match dr.v {
            Some(v) => {
                let q = hypot(v[0], v[1]);
                let q = if q == 0.0 { 1.0 } else { q };
                let u = [v[0] / q, v[1] / q];
                Poros { s: s0, zs: z0, u, run: jalan_lantai(&m, s0, u, z0, l + lf + 10.0) }
            }
            None => poros_lantai(&m, s0, z0, l + lf).ok_or("drop cut: titik awal ramp tidak berada di lantai yang rata")?,
        };
        let (zb0, mut zb, mut batas) = (zb, zb, None);
        let perlu = (p.zs - zb) / g + lf;
        if dr.v.is_none() && p.run < perlu - 1.0 {
            if let Some(mut r) = self.gen_lingkar(s0, z0, zb) {
                let tersambung = self.sambung.is_none() || self.coba_akses(&r).is_none_or(|a| a.ok);
                if r.zmin <= zb + 0.01 && tersambung {
                    r.warn.insert(
                        0,
                        format!("ℹ Drop cut melingkar: lantai lama (RL {}) terlalu pendek untuk ramp lurus (±{} m, butuh {} m), jadi ramp turun mengikuti tepi lantai lama dan seluruh lantai lama diturunkan ke RL {}.", f1(z0), f1(p.run), f1(perlu), f1(r.zmin)),
                    );
                    return Ok(Coba { d: 0.0, v: r.vol, ring: r.ring.clone(), lebih: porsi > 0.0 && r.vol > 1.1 * porsi, r: Some(Arc::new(r)), ..Default::default() });
                }
            }
            // galian harus muat di lantai lama: beda RL dikurangi ke kelipatan bench yang masih muat
            let h = m.pn().h;
            let nb = (((p.run - lf) * g + 0.25) / h).floor();
            if nb < 1.0 {
                return Err(format!(
                    "drop cut: lantai lama terlalu pendek — arah terpanjangnya hanya ±{} m, sedangkan turun 1 bench ({} m) butuh ≥ {} m dan turun ke RL {} butuh ≥ {} m. Perpanjang lantai dulu dengan front poligon, atau klik sendiri titik awal dan arah turun (dinding lama ikut dipotong).",
                    f1(p.run), f1(h), f1(h / g + lf), f1(zb), f1(perlu)
                ));
            }
            zb = p.zs - nb * h;
            batas = Some(format!("RL bawah {} tidak tercapai dengan drop cut: lantai lama hanya ±{} m searah terpanjang (butuh {} m). Ramp dibuat turun {} m ke RL {}.", f1(zb0), f1(p.run), f1((p.zs - zb0) / g + lf), f1(nb * h), f1(zb)));
        }
        let mut r = match self.gen_drop(&p, zb, lf) {
            Ok(r) => r,
            Err(e) => return Ok(Coba { galat: Some(e), ..Default::default() }),
        };
        let az = (crate::jsmath::atan2(p.u[0], p.u[1]) * 180.0 / std::f64::consts::PI + 360.0) % 360.0;
        let sisi = |i: usize| hypot(r.ring[i][0] - r.ring[0][0], r.ring[i][1] - r.ring[0][1]);
        let (ll, lw) = (sisi(1), sisi(3));
        r.warn.insert(
            0,
            format!("ℹ Drop cut: ramp turun dari RL {} (E {} N {}) arah {}°, panjang {} m, ke lantai RL {} berukuran {} × {} m.", f1(p.zs), f1(p.s[0]), f1(p.s[1]), crate::js::to_fixed(az, 0), f1((p.zs - zb) / g), f1(zb), f1(lw), f1(ll)),
        );
        if let Some(b) = batas {
            r.warn.push(b);
        } else if p.run < l + lf - 1.0 {
            r.warn.push(format!("Lantai lama searah ramp hanya ±{} m, sedangkan ramp + lantai baru butuh {} m: ujung galian memotong dinding lama (volume bertambah). Pilih arah lain, kurangi beda RL, atau perlebar lantai dulu.", f1(p.run), f1(l + lf)));
        }
        if porsi > 0.0 && r.vol < 0.9 * porsi {
            r.warn.push(format!("ℹ Volume drop cut ({} m³) di bawah porsinya ({} m³): ukuran drop cut tetap, sisanya diambil front lain — kosongkan porsi front ini agar sisa target dibagi ke front poligon.", nf0(r.vol), nf0(porsi)));
        }
        Ok(Coba { d: 0.0, v: r.vol, ring: r.ring.clone(), lebih: porsi > 0.0 && r.vol > 1.1 * porsi, r: Some(Arc::new(r)), ..Default::default() })
    }
}

/// `finCheck(S)`: titik galian di luar tapak pit final atau lebih dalam dari permukaan final
fn cek_final(m: &Mesin, fin: &Fin, s: &[StrK]) -> Option<CekFinal> {
    let g = fin.g.as_ref()?;
    let ff: Vec<Vec<P2>> = fin.foot_p.iter().map(|r| m.kl.ring_of(r)).collect();
    let mut c = CekFinal { n: 0, luar: 0, dalam: 0, maks: 0.0 };
    for p in s.iter().flat_map(|q| densify(&q.pts, 3.0)) {
        let t = m.topo_z(p[0], p[1]);
        if !t.is_finite() || p[2] > t - 0.5 {
            continue;
        }
        c.n += 1;
        if !di_tapak(&ff, p[0], p[1]) {
            c.luar += 1;
            continue;
        }
        let f = crate::tin_pit::grid_z(g, p[0], p[1]);
        if f.is_finite() && p[2] < f - 1.0 {
            c.dalam += 1;
            c.maks = c.maks.max(f - p[2]);
        }
    }
    Some(c)
}

/// `planFeas(M)`: syarat yang tidak terpenuhi + saran
fn kelayakan(m: &Mesin, r: &Rangkaian, b: &Bulan, beda_maks: f64) -> Vec<Syarat> {
    let mut c: Vec<Syarat> = Vec::new();
    let mut add = |gagal: bool, pesan: String, saran: String| c.push(Syarat { gagal, pesan, saran });
    let (w, g) = m.ramp_wg();
    let h = m.pn().h;
    let tf = |v: f64, n: usize| crate::js::to_fixed(v, n);
    let pct = |v: f64| format!("{}{}%", if v >= 0.0 { "+" } else { "" }, tf(v, 1));
    let ang = klip::js_angka;
    let prev = r.pembanding();
    let zprev = r.bulan.last().map_or(f64::NAN, |q| q.zreach);
    let dt = if b.target > 0.0 { 100.0 * (b.jumlah - b.target) / b.target } else { f64::NAN };
    let dp = if prev.is_finite() && prev > 0.0 { 100.0 * (b.jumlah - prev) / prev } else { f64::NAN };
    let drop = b.fr.iter().any(|f| f.drop);
    let ln = if zprev.is_finite() { (zprev - b.zbase) / g + 15.0 } else { f64::NAN };
    if b.zreach > b.zbase + 0.01 {
        add(true, format!("RL base {} tidak tercapai — lantai terdalam yang terbentuk RL {}.", f1(b.zbase), f1(b.zreach)), format!("Lantai di bawahnya lebih sempit dari lantai minimum, atau ramp tidak muat. Perbesar poligon front penentu RL base searah panjang pit, naikkan target volume, atau kurangi beda RL bulan ini (coba RL base {}).", f1(b.zreach)));
    }
    if dt.is_finite() && dt > b.toleransi {
        let mut o = vec![format!("naikkan target bulan ini ke ±{} m³ (dengan armada yang sama ≈ {} bulan kerja, atau tambah alat)", nf0(b.jumlah), tf(b.jumlah / b.target, 1)), format!("kurangi beda RL bulan ini — coba RL base {}", f1(b.zbase + h))];
        if !drop && ln.is_finite() {
            o.push(format!("pakai \"Ramp turun di lantai (drop cut)\" bila lantai lama panjangnya ≥ {} m", nf0(ln)));
        }
        if b.runcing.is_none() {
            o.push("centang \"Dinding runcing\" (muka bench lebih curam) bila geoteknik mengizinkan".into());
        }
        let o: Vec<String> = o.iter().enumerate().map(|(i, t)| format!("{}) {t}", i + 1)).collect();
        add(
            true,
            format!("Volume {} m³ melebihi target {} m³ sebesar {} (toleransi ±{}%).", nf0(b.jumlah), nf0(b.target), pct(dt), ang(b.toleransi)),
            format!("Ini galian terkecil yang lantainya sampai RL base dan jalannya masih tersambung; memperkecil poligon akan memutus jalan atau menaikkan lantai. Pilihan: ({}.", o.join("; (")),
        );
    } else if dt.is_finite() && dt < -b.toleransi {
        add(
            true,
            format!("Volume {} m³ kurang dari target {} m³ ({}, toleransi ±{}%).", nf0(b.jumlah), nf0(b.target), pct(dt), ang(b.toleransi)),
            "Tambah front baru atau perbesar poligon yang belum mentok. Front bertanda \"mentok\" sudah tertahan pit final dan tidak bisa bertambah. Drop cut ukurannya tetap — sisakan porsinya untuk front poligon.".into(),
        );
    }
    if dp.is_finite() && beda_maks.is_finite() && dp.abs() > beda_maks {
        add(
            true,
            format!("Beda volume terhadap {} ({} m³) {} — melebihi batas ±{}%.", if r.bulan.is_empty() { "pit dasar" } else { "bulan sebelumnya" }, nf0(prev), pct(dp), ang(beda_maks)),
            format!("Agar lolos, volume bulan ini harus {}–{} m³. Isi target dengan angka di rentang itu; bila RL base tidak tercapai dengan volume itu, beda RL-nya yang harus dikurangi.", nf0(prev * (1.0 - beda_maks / 100.0)), nf0(prev * (1.0 + beda_maks / 100.0))),
        );
    }
    match b.final_ {
        Some(f) if f.luar + f.dalam > 0 => add(true, format!("{} titik galian melewati pit final (maks {} m).", f.luar + f.dalam, f1(f.maks)), "Pastikan \"Jangan melewati pit final\" dicentang, lalu geser atau perkecil poligon di sisi yang menempel pit final.".into()),
        Some(_) => {}
        None => add(false, "Pit final belum dimuat — batas pit final tidak diperiksa.".into(), "Muat pit final dengan tombol \"Muat pit final…\".".into()),
    }
    match &b.akses {
        None => add(false, "Titik sambung jalan belum diisi — sambungan ke jalan utama tidak diperiksa.".into(), "Klik \"Titik sambung jalan\" lalu klik ujung jalan utama.".into()),
        Some(l) => {
            for (k, a) in l.iter().enumerate() {
                let k = k + 1;
                if !a.ok {
                    if !a.mulai {
                        add(true, format!("Front {k}: titik sambung jalan tidak berada di permukaan yang bisa dilalui."), "Pindahkan titik sambung ke badan jalan utama.".into());
                    } else if a.dalam_front {
                        let z = a.di.map_or(f64::NAN, |p| p[2]);
                        add(true, format!("Front {k}: jalan TERPUTUS di dalam front — berhenti di RL {}, lantai RL {} belum tercapai.", f1(z), f1(a.zf)), format!("Ramp masih butuh ±{} m lagi. Perbesar poligon searah panjang pit, ganti pola jalan (spiral ↔ lurus + switchback), atau turunkan lantai dengan drop cut.", nf0(jmax(0.0, z - a.zf) / g)));
                    } else {
                        let di = a.di.map_or(String::new(), |p| format!(" (berhenti di E {} N {}, RL {})", f1(p[0]), f1(p[1]), f1(p[2])));
                        add(true, format!("Front {k}: jalan dari titik sambung TERPUTUS sebelum masuk front{di}."), "Biasanya front lain memotong jalan itu, atau ada beda tinggi > 2 m di bibir pit. Geser front yang memotong jalan, atau pindahkan poligon agar tepinya menyentuh ujung jalan lama.".into());
                    }
                    continue;
                }
                let Some(x) = &a.ruas else { continue };
                if x.lama > 20.0 && x.g_lama > g + 0.02 {
                    add(
                        false,
                        format!("Front {k}: ruas jalan lama ({} m) lebih curam dari jalan rencana — {}% di sumbunya (rencana {}%).", nf0(x.lama), tf(x.g_lama * 100.0, 0), tf(g * 100.0, 0)),
                        format!("Pastikan alat angkut mampu di kemiringan itu. Untuk melandaikan ke {}%, ramp lama harus diperpanjang ±{} kali panjangnya (front tersendiri di ramp lama).", tf(g * 100.0, 0), tf(x.g_lama / g, 1)),
                    );
                }
                if x.lama > 20.0 && x.w_lama.is_finite() && x.w_lama < w - 0.5 {
                    add(false, format!("Front {k}: bagian tersempit jalan lama ±{} m, kurang dari lebar jalan rencana {} m.", nf0(x.w_lama), nf0(w)), "Lebarkan ruas itu (front kecil di sisi dinding), atau isi lebar jalan sesuai alat yang benar-benar lewat.".into());
                }
            }
        }
    }
    let putus = b.putus(w);
    if putus > 0 {
        add(true, format!("{putus} sambungan jalan rancangan putus (celah ≥ {} m).", f1(w * 1.15)), "Ganti pola jalan (spiral ↔ lurus + switchback) atau perbesar poligon agar tikungan muat.".into());
    }
    for (k, f) in b.fr.iter().enumerate() {
        let k = k + 1;
        if b.target > 0.0 && f.v < 0.1 * b.target && b.fr.len() > 1 && !f.drop {
            add(false, format!("Front {k} hanya {} m³ ({}% target) — terlalu kecil untuk satu alat gali sebulan.", nf0(f.v), tf(100.0 * f.v / b.target, 0)), "Isi kolom porsi (%) front itu, atau perbesar / geser poligonnya. Bila tertahan pit final, pilih lokasi bukaan lain.".into());
        }
        if f.zb.is_finite() && f.zf > f.zb + 0.01 && f.zb > b.zbase + 0.01 {
            add(false, format!("Front {k} berhenti di RL {}; RL bawahnya ({}) tidak tercapai.", f1(f.zf), f1(f.zb)), format!("Bench di bawahnya lebih sempit dari lantai minimum atau sudah di luar pit final. Perbesar poligon, atau isi RL bawah front itu = {}.", f1(f.zf)));
        }
    }
    c
}

/// `wallMeasure(S)`: sudut muka bench pit dasar (median): pasangan string datar beda satu bench, jarak datar terdekat
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UkurDinding {
    pub curam: f64,
    pub n_curam: usize,
    pub landai: f64,
    pub n_landai: usize,
}

pub fn ukur_dinding(l: &[Vec<P3>]) -> UkurDinding {
    let mut datar: Vec<(f64, Vec<P3>)> = Vec::new();
    for s in l.iter().filter(|s| s.len() >= 3) {
        let (a, b) = s.iter().fold((1e9f64, -1e9f64), |(a, b), p| (a.min(p[2]), b.max(p[2])));
        if b - a < 0.3 {
            datar.push(((a + b) / 2.0, crate::permukaan_pit::densify(s, 1.5)));
        }
    }
    let (mut st, mut fl) = (Vec::new(), Vec::new());
    for (zs, ds) in &datar {
        for (zt, dt) in &datar {
            let dz = zt - zs;
            if !(2.0..=6.5).contains(&dz) {
                continue;
            }
            for p in ds {
                let m = dt.iter().fold(1e18f64, |m, q| m.min((p[0] - q[0]) * (p[0] - q[0]) + (p[1] - q[1]) * (p[1] - q[1]))).sqrt();
                if m > dz {
                    continue;
                }
                let an = dz.atan2(m) * 180.0 / std::f64::consts::PI;
                if an >= 65.0 { st.push(an) } else { fl.push(an) }
            }
        }
    }
    let med = |a: &mut Vec<f64>| {
        a.sort_by(f64::total_cmp);
        a.get(a.len() >> 1).copied().unwrap_or(f64::NAN)
    };
    UkurDinding { curam: med(&mut st), n_curam: st.len(), landai: med(&mut fl), n_landai: fl.len() }
}

/// `planAdvice(msg)`: saran untuk galat hitungan
pub fn saran_galat(m: &str) -> &'static str {
    let ada = |s: &str| m.contains(s);
    if ada("di luar pit final") {
        "RL bawah lebih dalam dari pit final di lokasi itu, atau poligonnya di luar pit final. Geser poligon ke dalam pit final atau naikkan RL bawah."
    } else if ada("drop cut") {
        ""
    } else if ada("menutupi titik sambung") {
        "Front tidak boleh menggali titik sambung jalan utama. Kecilkan poligon di sisi itu."
    } else if ada("tidak ada galian") || ada("tidak ada bench") {
        "Poligon berada di tempat yang sudah lebih rendah dari RL bawah, atau seluruhnya di luar pit final. Periksa RL bawah dan letak poligon."
    } else if ada("terlalu sempit") {
        "Poligon terlalu kecil, atau hampir seluruhnya berada di luar pit final sehingga tersisa terlalu sempit. Perbesar poligon atau pindahkan ke dalam pit final."
    } else if ada("Dinding runcing") {
        "Ubah sudut muka bench ke dalam rentang izin, atau lebarkan rentang izinnya bila geoteknik menyetujui."
    } else {
        "Periksa letak poligon, RL bawah, dan batas pit final; bila perlu perbesar poligon atau kurangi beda RL."
    }
}

impl Bulan {
    /// sambungan jalan rancangan yang putus (celah ≥ 1,15 W)
    pub fn putus(&self, w: f64) -> usize {
        self.cek.as_ref().map_or(0, |c| c.3.iter().filter(|&&g| g >= w * 1.15).count())
    }
}

impl Rangkaian {
    /// Pit dasar: string pit `l` (hasil Desain baru / Staging / impor, `edLoad`) dan grid permukaannya
    pub fn baru(pj: &serde_json::Value, l: &[Vec<P3>], g: Grid) -> Result<Rangkaian, String> {
        let h = super::edit::dari_l(pj, l)?;
        let k = Konteks::dari_pit(pj)?;
        let op = Opsi::default();
        let vol = Mesin::new(&k, &op).vol_akhir(&h.foot, &g, h.zmin);
        Ok(Rangkaian { dasar_foot: h.foot, dasar_g: Arc::new(g), dasar_vol: vol, bulan: Vec::new(), sambung: None })
    }
    /// volume pembanding (bulan sebelumnya / pit dasar)
    pub fn pembanding(&self) -> f64 {
        self.bulan.last().map_or(self.dasar_vol, |b| b.jumlah)
    }
    /// permintaan yang pasti tidak mungkin: `Err`; perlu konfirmasi pengguna: `Ok(Some(pesan))`
    pub fn periksa(&self, pj: &serde_json::Value, fronts: &[Front], zbase: f64, is: &Isian) -> Result<Option<String>, String> {
        if fronts.is_empty() {
            return Err("Gambar minimal satu poligon front dulu.".into());
        }
        if !zbase.is_finite() {
            return Err("Isi RL base bulan ini.".into());
        }
        if let Some(r) = is.runcing {
            r.periksa()?;
        }
        let k = Konteks::dari_pit(pj)?;
        let op = Opsi::default();
        let m = Mesin::new(&k, &op);
        if is.jaga_final && !k.fin_l.is_empty() {
            let f = Fin::dari_l(&m, &k.fin_l);
            if let Some(l0) = f.lv.first() {
                let low = fronts.iter().filter(|f| f.zb.is_finite()).fold(zbase, |a, f| a.min(f.zb));
                if low < l0.z - 0.01 {
                    return Err(format!("Tidak mungkin: RL {} lebih dalam dari dasar pit final (RL {}).\n\nSaran: isi RL base ≥ {}, atau muat pit final yang lebih dalam.", f1(low), f1(l0.z), f1(l0.z)));
                }
            }
        }
        if let Some(b) = self.bulan.last().filter(|b| fronts.iter().any(|f| !f.zb.is_finite()) && zbase >= b.zreach - 0.01) {
            let zp = b.zreach;
            return Ok(Some(format!("RL base {} tidak lebih dalam dari lantai bulan sebelumnya (RL {}).\n\nFront tanpa RL bawah sendiri tidak akan menurunkan lantai. Saran: isi RL base < {} (mis. {}), atau beri tiap front RL bawahnya sendiri bila bulan ini memang hanya melebarkan.\n\nLanjutkan?", f1(zbase), f1(zp), f1(zp), f1(zp - m.pn().h))));
        }
        Ok(None)
    }
    /// `planRun`: hitung satu bulan (front tanpa RL bawah sendiri dihitung lebih dulu); `lapor(i, n)` = kemajuan
    pub fn hitung(&self, pj: &serde_json::Value, fronts: &[Front], zbase: f64, is: &Isian, lapor: &dyn Fn(usize, usize)) -> Result<Bulan, String> {
        self.periksa(pj, fronts, zbase, is)?;
        let mut k = Konteks::dari_pit(pj)?;
        // mode Edit: tanpa staging, RL atas, lantai bertingkat, maupun jalan penghubung
        k.stage = false;
        k.ter = None;
        k.lnk = None;
        k.set_isian("pZmax", "");
        k.ws = std::iter::once(self.dasar_g.clone()).chain(self.bulan.iter().map(|b| Arc::new(b.permukaan.g.clone()))).collect();
        let n0 = k.ws.len();
        let mut fr: Vec<&Front> = fronts.iter().collect();
        fr.sort_by_key(|f| f.zb.is_finite());
        // titik sambung bawaan: ujung bawah jalan bulan lalu
        let sambung = self.sambung.or_else(|| self.bulan.last().and_then(|b| b.ujung));
        let mut kj = Kerja { k, op: Opsi::default(), is, r: self, sambung, medan: None, jadi: Vec::new() };
        let mut info: Vec<(bool, &'static str, f64)> = Vec::new();
        let mut got = 0.0;
        for (i, f) in fr.iter().enumerate() {
            lapor(i + 1, fr.len());
            kj.medan = None;
            if let Some(pf) = sambung {
                if f.drop.is_none() && in_poly(pf, &f.ring) {
                    return Err(format!("Poligon Front {} menutupi titik sambung jalan utama — geser poligon atau titik sambungnya.", i + 1));
                }
                let q: Vec<P2> = match &f.drop {
                    Some(d) => kj.awal_drop(d).map_or(Vec::new(), |s| vec![[s[0] - 160.0, s[1] - 160.0], [s[0] + 160.0, s[1] + 160.0]]),
                    None => f.ring.clone(),
                };
                let (a0, a1, b0, b1) = kotak_batas(&q);
                let m = Mesin::new(&kj.k, &kj.op);
                if m.ada_topo() {
                    let mut md = Medan::baru(&m, pf, a0 - 70.0, b0 - 70.0, a1 + 70.0, b1 + 70.0);
                    md.paksa(&kj.jalan_lama());
                    drop(m);
                    kj.medan = Some(md);
                }
            }
            let zb = if f.zb.is_finite() { f.zb } else { zbase };
            // target dibagi rata; front yang mentok di pit final dikompensasi front berikutnya
            let nw = fr[i..].iter().filter(|q| !(q.porsi > 0.0)).count() as f64;
            let wsum = fr[i..].iter().fold(0.0, |s, q| s + if q.porsi > 0.0 { q.porsi } else { 0.0 });
            let t = is.target;
            let share = if t > 0.0 { if f.porsi > 0.0 { t * f.porsi / 100.0 } else { jmax(0.0, (t - got - t * wsum / 100.0) / jmax(1.0, nw)) } } else { 0.0 };
            let (x, pb, varian) = match &f.drop {
                Some(d) => (kj.cari_drop(d, zb, share)?, false, "drop"),
                None => kj.cari(&f.ring, zb, zbase, share, !f.zb.is_finite()),
            };
            let Some(r) = &x.r else {
                return Err(format!("Front {}: {}", i + 1, x.galat.as_deref().unwrap_or("tidak ada galian yang terbentuk (poligon di luar pit final atau sudah di bawah RL bawah)")));
            };
            got += x.v;
            kj.k.ws.push(Arc::new(r.permukaan.g.clone()));
            info.push((pb, varian, zb));
            kj.jadi.push(x);
        }
        let mut kf = kj.k.clone();
        kf.ws.truncate(n0);
        let m = Mesin::new(&kf, &kj.op);
        let res: Vec<Arc<Desain>> = kj.jadi.iter().map(|x| x.r.clone().unwrap()).collect();
        let s: Vec<StrK> = res.iter().flat_map(|r| r.s.iter().cloned()).collect();
        let foot = string::foot_of(&m, &s);
        let p = permukaan(&m, &s, &foot)?;
        let zmin = res.iter().map(|r| r.zmin).fold(f64::INFINITY, f64::min);
        let vol = m.vol_akhir(&foot, &p.g, zmin);
        let final_ = if kf.fin_l.is_empty() { None } else { cek_final(&m, &Fin::dari_l(&m, &kf.fin_l), &s) };
        let jalan: Vec<Pita> = res.iter().flat_map(|r| r.jalan.iter().cloned()).collect();
        let (mut ujung, mut rz) = (None, 1e9);
        for (inn, out) in jalan.iter().filter(|q| !q.1.is_empty()) {
            for i in [0, inn.len() - 1] {
                if inn[i][2] < rz {
                    rz = inn[i][2];
                    ujung = Some([(inn[i][0] + out[i][0]) / 2.0, (inn[i][1] + out[i][1]) / 2.0]);
                }
            }
        }
        // cek jalan per front (front terpisah tidak saling disambungkan)
        let mut cek = None;
        for c in res.iter().filter_map(|r| r.cek.as_ref()) {
            let q = cek.get_or_insert((0.0, 0, 0.0, Vec::new()));
            q.0 += c.len;
            q.1 += c.potong;
            q.2 = f64::max(q.2, c.kemiringan);
            q.3.extend(&c.celah);
        }
        // akses dari titik sambung sampai lantai tiap front (permukaan kerja + galian bulan ini)
        let ak = sambung.map(|pf| {
            let ma = Mesin::new(&kj.k, &kj.op);
            let feet: Vec<&Vec<P2>> = self.dasar_foot.iter().chain(self.bulan.iter().flat_map(|b| &b.foot)).chain(&foot).collect();
            let jl: Vec<&Pita> = self.bulan.iter().flat_map(|b| &b.jalan).chain(&jalan).collect();
            let rr: Vec<&Desain> = res.iter().map(|r| r.as_ref()).collect();
            let mut a = akses(&ma, pf, &rr, &feet, &jl);
            for q in &mut a {
                ruas_akses(&ma, q, &jl);
            }
            a
        });
        let fr = kj
            .jadi
            .iter()
            .zip(&info)
            .zip(&res)
            .map(|((x, &(pushback, varian, zb)), r)| HasilFront { drop: varian == "drop", lebih: x.lebih, pushback, varian, v: x.v, d: x.d, zb, zf: r.zmin, luas: luas_ring(&x.ring), mentok: x.mentok, warn: r.warn.clone(), ring: x.ring.clone() })
            .collect();
        let mut b = Bulan {
            s,
            foot,
            permukaan: Arc::new(p),
            vol,
            zmin,
            zbase,
            zreach: zmin,
            target: is.target,
            toleransi: is.toleransi,
            jumlah: kj.jadi.iter().fold(0.0, |a, x| a + x.v),
            fr,
            runcing: is.runcing,
            final_,
            ujung,
            jalan,
            cek,
            akses: ak.filter(|a| !a.is_empty()),
            sambung,
            syarat: Vec::new(),
        };
        b.syarat = kelayakan(&m, self, &b, is.beda_maks);
        Ok(b)
    }
}
