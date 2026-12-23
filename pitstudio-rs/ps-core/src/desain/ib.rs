//! Desain bench demi bench (a9 `IB`: `ibStart`/`ibPreview`/`ibok`/`ibun`/`ibauto`/`ibCommit`/`ibAddSb`/`ibdr`, Bench
//! Break) dan hitungan desain terpandu (a13: `gdBenchVol`, `gdLook`, `gdWidth`, `gdFinDist`, `gdSuggest`).
//! Satu `Ib` hidup di satu utas (memakai `Mesin`, tidak `Send`); aplikasi menjalankannya di utas pekerja dan hanya
//! menerima salinan (`Pratinjau`, `Pandangan`, `Hasil`).
use super::bangkit::{BenchK, Lantai, Mesin};
use super::batas::Fin;
use super::jalan::{HasilBs, OpsiBs, Ramp, Road, St, orient_all};
use super::klip::{self, CS, Sudut, c_area, c_clean, in_poly, js_round, ring_at, ring_near};
use super::topo::Proyeksi;
use super::{Hasil, Konteks, Opsi, Poli};
use crate::clipper::{self, IntPoint, Paths};
use std::rc::Rc;

type P2 = [f64; 2];

struct Langkah {
    cur: St,
    ramps: Vec<Ramp>,
    brk: Option<Paths>,
    zona: Vec<(Vec<P2>, f64)>,
}

pub struct Ib<'a> {
    m: Mesin<'a>,
    fin: Option<Fin>,
    pub up: bool,
    cur: St,
    pub ramps: Vec<Ramp>,
    b: Vec<BenchK>,
    hist: Vec<Langkah>,
    zref: f64,
    floors: Vec<Lantai>,
    warn: Vec<String>,
    proj: Option<Proyeksi>,
    /// zona turun (Bench Break): poligon dan RL mulainya
    pub zona: Vec<(Vec<P2>, f64)>,
    brk: Option<Paths>,
    mask: Option<Paths>,
    /// bentuk yang diubah terlalu kecil → bentuk usulan yang dipakai (alasan berhenti)
    pub mask_gagal: Option<&'static str>,
    no_adopt: bool,
    pv: Option<HasilBs>,
    base_p: Poli,
    /// bench teratas di udara yang dilewati otomatis (tidak bisa dibatalkan)
    pub lewat: usize,
}

/// salinan pratinjau bench berikutnya
#[derive(Clone, Debug, Default)]
pub struct Pratinjau {
    pub n: usize,
    pub z: f64,
    pub up: bool,
    pub bench: Option<BenchP>,
    pub stop: Option<&'static str>,
    pub warn: Vec<String>,
    /// crest sudah di atas permukaan (desain naik)
    pub keluar: bool,
    pub ramps: Vec<RampP>,
    pub zona: Vec<(Vec<P2>, f64)>,
    pub diubah: bool,
    pub mask_gagal: Option<&'static str>,
    pub bisa_batal: bool,
    /// perkiraan volume bench ini terhadap permukaan kerja
    pub vol: f64,
    pub target_z: f64,
    pub h: f64,
    pub g: f64,
}
#[derive(Clone, Debug, Default)]
pub struct BenchP {
    pub zt: f64,
    pub zc: f64,
    pub berm: bool,
    pub b: f64,
    pub toe: Vec<Vec<P2>>,
    pub crest: Vec<Vec<P2>>,
    pub jalan: Vec<(Vec<[f64; 3]>, Vec<[f64; 3]>)>,
    pub luas: f64,
    pub lebar: f64,
}
#[derive(Clone, Debug, Default)]
pub struct RampP {
    pub nm: String,
    pub dir: f64,
    pub on: bool,
    pub sb_end: bool,
    pub sbs: usize,
    pub pt: Option<P2>,
}

/// `gdLook`: diteruskan apa adanya dari keadaan ini
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pandangan {
    pub n: usize,
    pub z: f64,
    pub stop: &'static str,
    pub lantai: Vec<Vec<P2>>,
    pub luas: f64,
    pub lebar: f64,
    pub jalan: bool,
    /// jarak terdekat ke batas pit final di RL bench ini: utara, timur, selatan, barat (None = tidak ada)
    pub jarak: Option<[f64; 4]>,
}

/// pilihan jalan yang lebih baik (`gdSuggest`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pilihan {
    Balik(usize),
    SbUjung(usize),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Saran {
    /// volume sudah di rentang target bila bench ini diterima
    CukupTerima,
    /// volume sudah cukup; bench ini membuatnya sekian % di atas target
    CukupSelesai(f64),
    /// bench ini membuat volume sekian % di atas target
    TerlaluBesar(f64),
    /// RL yang tercapai, RL target, tambahan lebar lantai
    Lebarkan(f64, f64, f64),
    /// RL yang tercapai, RL target
    TertahanFinal(f64, f64),
    LantaiMinimum,
    TanpaJalan,
    /// pilihan, RL baru, RL sekarang, luas baru, luas sekarang
    JalanLain(Pilihan, f64, f64, f64, f64),
}

fn luas(p: &Paths) -> f64 {
    p.iter().fold(0.0, |s, r| s + c_area(r).max(0.0))
}

impl<'a> Ib<'a> {
    /// `ibStart()`
    pub fn mulai(k: &'a Konteks, op: &'a Opsi) -> Result<Ib<'a>, String> {
        let m = Mesin::new(k, op);
        let base_p = m.base_p();
        let up = k.base.mode == "bot";
        let fin = if k.stage {
            let mut f = Fin::dari_l(&m, &k.fin_l);
            f.pasang_sektor(&m, k.snap, &k.base.src);
            if f.lv.is_empty() { None } else { Some(f) }
        } else {
            None
        };
        let (mut p, mut z0) = (base_p.clone(), k.base.z);
        let (mut pend, mut floors, mut proj) = (Vec::new(), Vec::new(), None);
        let jepit = |p: Poli, z: f64| match &fin {
            Some(f) => Rc::new(f.clamp(&m, k.snap, &p, z, "C")),
            None => p,
        };
        let mut ts0 = None;
        if up {
            floors = match &fin {
                Some(f) => {
                    let z = m.area_z();
                    m.start_set_cl(f, m.topo_fit(&base_p, z), z)?.0
                }
                None => m.start_set(),
            };
            let f0 = floors.first().ok_or("tidak ada area")?;
            z0 = f0.z;
            p = f0.p.clone();
            pend = floors[1..].to_vec();
        } else if k.base.mode == "topo" {
            let ts = m.topo_start();
            z0 = ts.z;
            p = jepit(ts.c.clone(), z0);
            ts0 = Some(ts);
        } else {
            p = jepit(p, z0);
        }
        let mut ramps = if k.ron { m.ramps_init(&base_p) } else { Vec::new() };
        let (mut warn, mut no_adopt) = (Vec::new(), false);
        if let Some(ts) = ts0 {
            // atas → bawah + Lurus bebas: ramp lurus dari bibir ke dasar
            if k.ron && k.rpat == "free" {
                let snap = k.snap;
                let jpf = |q: &Poli, zz: f64, toe: bool| -> Poli { Rc::new(fin.as_ref().unwrap().clamp(&m, snap, q, zz, if toe { "T" } else { "C" })) };
                let o = OpsiBs { zref: k.base.z, zmax: f64::NAN, zmin: m.a_bot(), clamp: if fin.is_some() { Some(&jpf) } else { None }, inward: false, no_k: false, fin: None, proj: Some(&ts.proj) };
                if let Ok((r, w)) = m.line_ramps(&ts, &o) {
                    ramps = r;
                    warn = w;
                    no_adopt = true;
                }
            }
            proj = Some(ts.proj);
        }
        let zref = if k.base.mode == "topo" { k.base.z } else { z0 };
        let cur = St { up, p, z: z0, k: None, fc: None, pend: Rc::new(pend) };
        let mut i = Ib { m, fin, up, cur, ramps, b: Vec::new(), hist: Vec::new(), zref, floors, warn, proj, zona: Vec::new(), brk: None, mask: None, mask_gagal: None, no_adopt, pv: None, base_p, lewat: 0 };
        i.pratinjau()?;
        Ok(i)
    }

    fn langkah(&self, st: &St, ramps: &[Ramp], brk: Option<Paths>) -> Result<HasilBs, String> {
        let m = &self.m;
        *m.brk.borrow_mut() = brk;
        let snap = m.k.snap;
        let jp = |q: &Poli, zz: f64, toe: bool| -> Poli { Rc::new(self.fin.as_ref().unwrap().clamp(m, snap, q, zz, if toe { "T" } else { "C" })) };
        let o = OpsiBs {
            zref: self.zref,
            zmax: f64::NAN,
            zmin: f64::NAN,
            clamp: if self.fin.is_some() { Some(&jp) } else { None },
            inward: false,
            no_k: false,
            fin: if self.no_adopt { None } else { self.fin.as_ref() },
            proj: self.proj.as_ref(),
        };
        let r = m.bench_step_j(st, ramps, &o);
        *m.brk.borrow_mut() = None;
        r
    }
    /// bench berikutnya melewati RL target (`aBot`)
    fn lewat_target(&self, z: f64) -> bool {
        let zt = self.m.a_bot();
        zt.is_finite() && z - self.m.prm_at(z - 0.01).h < zt - 1e-6
    }
    fn irisan_mask(&self, m: &Paths) -> Paths {
        match self.brk.as_ref().filter(|b| !b.is_empty()) {
            Some(b) => self.m.kl.c_inter(b, m),
            None => m.clone(),
        }
    }

    /// `ibPreview()`
    fn pratinjau(&mut self) -> Result<(), String> {
        let mut r = self.langkah(&self.cur, &self.ramps, self.brk.clone())?;
        if let (Some(mask), Some(bench), false) = (&self.mask, &r.bench, self.up) {
            // bentuk yang diubah = batas toe bench ini; badan jalan bench ini tetap utuh
            let kl = &self.m.kl;
            let bd: Paths = bench
                .roads
                .iter()
                .filter(|q| q.out.len() == q.inn.len() && q.inn.len() >= 2)
                .map(|q| kl.to_c(&q.inn.iter().chain(q.out.iter().rev()).map(|p| [p[0], p[1]]).collect::<Vec<_>>()))
                .collect();
            let mut mm = mask.clone();
            if !bd.is_empty() {
                let k0 = kl.cor.get();
                kl.cor.set(Sudut::Round);
                let q = kl.c_off(&orient_all(&bd), self.m.prm_at(self.cur.z - 0.01).a + 1.5);
                kl.cor.set(k0);
                mm = kl.c_union(&mm, &q);
            }
            let r2 = self.langkah(&self.cur, &self.ramps, Some(self.irisan_mask(&mm)))?;
            if r2.bench.is_some() {
                r = r2;
            } else {
                self.mask_gagal = Some(r2.stop.unwrap_or("habis"));
            }
        }
        if !self.up && self.lewat_target(self.cur.z) {
            r.bench = None;
            r.stop = Some("target");
        }
        self.pv = Some(r);
        Ok(())
    }

    fn cincin(&self, p: &Paths) -> Vec<Vec<P2>> {
        p.iter().map(|r| self.m.kl.ring_of(r)).collect()
    }
    /// salinan keadaan untuk layar
    pub fn lihat(&self) -> Pratinjau {
        let pv = self.pv.as_ref();
        let m = &self.m;
        let bench = pv.and_then(|r| r.bench.as_ref()).map(|b| BenchP {
            zt: b.zt,
            zc: b.zc,
            berm: b.berm,
            b: m.prm_at(if self.up { b.zt + 0.01 } else { b.zc - 0.01 }).b,
            toe: self.cincin(&b.toe),
            crest: self.cincin(&b.crest),
            jalan: b.roads.iter().map(|q: &Road| (q.inn.clone(), q.out.clone())).collect(),
            luas: luas(&b.toe),
            lebar: self.lebar(&b.toe),
        });
        Pratinjau {
            n: self.b.len(),
            z: self.cur.z,
            up: self.up,
            keluar: self.up && pv.and_then(|r| r.bench.as_ref()).is_some_and(|b| m.ada_topo() && m.crest_out(&b.crest, b.zc)),
            bench,
            stop: pv.and_then(|r| r.stop),
            warn: pv.map(|r| r.warn.clone()).unwrap_or_default(),
            ramps: self.ramps.iter().map(|r| RampP { nm: r.nm.clone(), dir: r.dir, on: r.on, sb_end: r.sb_end, sbs: r.sbs.len(), pt: r.pt }).collect(),
            zona: self.zona.clone(),
            diubah: self.mask.is_some(),
            mask_gagal: self.mask_gagal,
            bisa_batal: !self.hist.is_empty(),
            vol: self.vol_bench(),
            target_z: m.a_bot(),
            h: m.prm_at(self.cur.z - 0.01).h,
            g: m.ramp_wg().1,
        }
    }

    fn simpan(&mut self) {
        self.hist.push(Langkah { cur: self.cur.clone(), ramps: self.ramps.clone(), brk: self.brk.clone(), zona: self.zona.clone() });
    }
    /// `ibok`: terima bench pratinjau. `false` = tidak ada bench.
    pub fn terima(&mut self) -> Result<bool, String> {
        if self.pv.as_ref().is_none_or(|r| r.bench.is_none()) {
            return Ok(false);
        }
        self.simpan();
        let r = self.pv.take().unwrap();
        self.b.push(r.bench.unwrap());
        for w in r.warn {
            if !self.warn.contains(&w) {
                self.warn.push(w);
            }
        }
        self.cur = r.next.ok_or("bench tanpa langkah berikutnya")?;
        self.ramps = r.ramps;
        self.mask = None;
        self.mask_gagal = None;
        self.pratinjau()?;
        Ok(true)
    }
    /// `ibun`: batalkan bench terakhir
    pub fn batalkan(&mut self) -> Result<bool, String> {
        let Some(h) = self.hist.pop() else { return Ok(false) };
        self.b.pop();
        (self.cur, self.ramps, self.brk, self.zona) = (h.cur, h.ramps, h.brk, h.zona);
        self.mask = None;
        self.mask_gagal = None;
        self.pratinjau()?;
        Ok(true)
    }
    /// `ibauto`: teruskan otomatis sampai berhenti
    pub fn otomatis(&mut self) -> Result<usize, String> {
        let n0 = self.b.len();
        let tops: Vec<f64> = self.m.areas().iter().map(|a| self.m.a_top_of(a)).collect();
        let top = if tops.iter().all(|t| t.is_finite()) { tops.iter().copied().fold(f64::MIN, f64::max) } else { f64::NAN };
        for _ in 0..150 {
            let r = self.langkah(&self.cur, &self.ramps, self.brk.clone())?;
            let Some(b) = r.bench else { break };
            self.simpan();
            let (zt, zc, crest) = (b.zt, b.zc, b.crest.clone());
            self.b.push(b);
            self.ramps = r.ramps;
            self.cur = r.next.ok_or("bench tanpa langkah berikutnya")?;
            let zb = self.m.a_bot();
            if !self.up && zb.is_finite() && zt <= zb + 1e-6 || r.stop.is_some() {
                break;
            }
            // tanpa topografi dan tanpa RL atas: 10 bench seperti Buat pit (HTML terus sampai 150)
            let henti = if self.m.ada_topo() { self.m.crest_out(&crest, zc) } else { !top.is_finite() && self.b.len() >= 10 };
            if self.up && (henti || (top.is_finite() && zc >= top)) {
                break;
            }
        }
        self.mask = None;
        self.mask_gagal = None;
        self.pratinjau()?;
        Ok(self.b.len() - n0)
    }
    /// bench teratas yang seluruhnya masih di udara dilewati (a13 `gwgo`)
    pub fn lewati_udara(&mut self) -> Result<(), String> {
        let mut k = 0;
        while k < 40 && self.pv.as_ref().is_some_and(|r| r.bench.is_some()) && self.vol_bench() < 1.0 {
            k += 1;
            self.terima()?;
        }
        self.hist.clear();
        self.lewat = self.b.len();
        Ok(())
    }
    /// `ibCommit()`: pit dari bench yang sudah diterima
    pub fn hasil(&self) -> Result<Hasil, String> {
        if self.b.is_empty() {
            return Err("belum ada bench yang diterima".into());
        }
        let mut b = self.b.clone();
        b.sort_by(|x, y| x.zt.total_cmp(&y.zt));
        let mut warn = self.warn.clone();
        let floors = if self.up { self.floors.clone() } else { vec![Lantai { z: b[0].zt, p: b[0].toe.clone() }] };
        let zmin = floors[0].z;
        let b = self.m.rl_trim(b, &mut warn);
        self.m.show_result(b, &floors, warn, zmin, (*self.base_p).clone(), self.fin.as_ref())
    }

    // ------------------------------------------------------------ jalan
    pub fn ramp_aktif(&mut self, i: usize, on: bool) -> Result<(), String> {
        self.ramps[i].on = on;
        self.pratinjau()
    }
    pub fn ramp_pilih(&mut self, p: Pilihan) -> Result<(), String> {
        ganti(&mut self.ramps, p);
        self.pratinjau()
    }
    pub fn ramp_sb_hapus(&mut self, i: usize) -> Result<(), String> {
        self.ramps[i].sbs.clear();
        self.pratinjau()
    }
    /// `ibAddSb(p)`: switchback di titik yang diklik
    pub fn tambah_sb(&mut self, p: P2) -> Result<(), String> {
        let m = &self.m;
        let lr = m.prm_at(self.cur.z).h / m.ramp_wg().1;
        let mut best: Option<(usize, f64, f64)> = None;
        for (i, rm) in self.ramps.iter().enumerate().filter(|q| q.1.on) {
            let Some(r) = rm.pt.and_then(|pt| m.ring_for(&self.cur.p, pt)) else { continue };
            let (s, d) = ring_near(&r.r, &r.c, p);
            let per = r.c[r.c.len() - 1];
            if d > 40.0 {
                continue;
            }
            let dist = (((s - r.s) * rm.dir) % per + per) % per;
            if best.is_none_or(|b| d < b.2) {
                best = Some((i, dist, d));
            }
        }
        let Some((i, dist, _)) = best else { return Err("Klik lebih dekat ke dinding bench yang sedang dipratinjau.".into()) };
        if dist < 2.0 || dist >= lr - 1.0 {
            self.ramps[i].sb_end = true;
        } else {
            self.ramps[i].sbs.push(dist);
        }
        self.pratinjau()
    }
    fn ramp_dekat(&self, p: P2) -> Option<usize> {
        let mut b = (None, 1e18);
        for (i, r) in self.ramps.iter().enumerate() {
            if let Some(q) = r.pt {
                let d = klip::hypot(q[0] - p[0], q[1] - p[1]);
                if d < b.1 {
                    b = (Some(i), d);
                }
            }
        }
        b.0.filter(|_| b.1 <= 150.0)
    }
    fn ramp_baru(&self) -> Ramp {
        let n = self.ramps.len();
        let mut r = Ramp::baru(&((b'A' + (n % 26) as u8) as char).to_string());
        r.ai = n;
        r
    }
    /// `ibdr`: tarik arah jalan dari `a` ke `b` mulai bench ini
    pub fn arah_jalan(&mut self, a: P2, b: P2) -> Result<(), String> {
        let l = klip::hypot(b[0] - a[0], b[1] - a[1]);
        if l < 2.0 {
            return Err("Tarik garis lebih panjang (titik 2 terlalu dekat).".into());
        }
        let v = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let i = self.ramp_dekat(a);
        let mut r = i.map_or_else(|| self.ramp_baru(), |i| self.ramps[i].clone());
        r.sbs.clear();
        r.strike = Some(v);
        if self.m.k.rpat == "free" {
            let p0 = self.m.free_start(&self.cur.p, a);
            r.free = true;
            r.p0 = Some(p0);
            r.pt = Some(p0);
            r.v = Some(v);
            r.zs = self.cur.z;
            r.done = false;
            r.sb_end = false;
            r.on = true;
            r.dir = 1.0;
        } else {
            let (pt, dir) = self.m.dir_from_vec(&self.cur.p, a, v);
            r.pt = Some(pt);
            r.dir = dir;
        }
        match i {
            Some(i) => self.ramps[i] = r,
            None => self.ramps.push(r),
        }
        self.pratinjau()
    }

    // ------------------------------------------------------------ zona turun & bentuk bench
    fn zona_satukan(&mut self) {
        let kl = &self.m.kl;
        self.brk = self.zona.iter().fold(None, |p: Option<Paths>, (r, _)| {
            let q = c_clean(&vec![kl.to_c(r)], 0.0);
            Some(match p {
                Some(p) => kl.c_inter(&p, &q),
                None => q,
            })
        });
    }
    /// Bench Break: mulai bench berikutnya hanya di dalam poligon. `Ok(true)` = titik jalan berada di luar zona.
    pub fn zona_tambah(&mut self, ring: Vec<P2>) -> Result<bool, String> {
        if self.up {
            return Err("Bench Break dipakai pada desain dari atas ke bawah (Puncak pit / Batas topo).".into());
        }
        self.zona.push((ring, self.cur.z));
        self.zona_satukan();
        self.pratinjau()?;
        let luar = match (self.ramps.iter().find(|r| r.on).and_then(|r| r.pt), &self.brk) {
            (Some(pt), Some(b)) => !self.cincin(b).iter().any(|q| in_poly(pt, q)),
            _ => false,
        };
        Ok(luar)
    }
    pub fn zona_hapus(&mut self, i: usize) -> Result<(), String> {
        self.zona.remove(i);
        self.zona_satukan();
        self.pratinjau()
    }
    /// `gdApply`: bentuk toe bench ini diubah (None = kembali ke usulan)
    pub fn ubah_bentuk(&mut self, ring: Option<&[Vec<P2>]>) -> Result<(), String> {
        let p: Paths = ring.unwrap_or(&[]).iter().filter(|r| r.len() >= 3).map(|r| self.m.kl.to_c(r)).collect();
        let p = orient_all(&p);
        self.mask = (!p.is_empty()).then_some(p);
        self.mask_gagal = None;
        self.pratinjau()
    }
    /// `gdEdStart`: cincin toe bench pratinjau yang disederhanakan untuk diseret
    pub fn bentuk_awal(&self) -> Vec<Vec<P2>> {
        let Some(b) = self.pv.as_ref().and_then(|r| r.bench.as_ref()) else { return Vec::new() };
        b.toe.iter().filter(|r| c_area(r) > 0.0).map(|r| self.m.kl.ring_of(&super::batas::rdp_c(r, 1.2))).collect()
    }

    // ------------------------------------------------------------ a13 hitungan pemandu
    /// `gdWidth(P)`
    fn lebar(&self, p: &Paths) -> f64 {
        if p.is_empty() {
            return 0.0;
        }
        let (mut lo, mut hi) = (0.0, 150.0);
        for _ in 0..11 {
            let m = (lo + hi) / 2.0;
            if self.m.kl.c_off(p, -m).is_empty() { hi = m } else { lo = m }
        }
        2.0 * lo
    }
    fn di_dalam(&self, p: &Paths, x: f64, y: f64) -> bool {
        let o = self.m.k.o;
        let q = IntPoint { x: js_round((x - o[0]) * CS) as _, y: js_round((y - o[1]) * CS) as _ };
        p.iter().filter(|r| clipper::point_in_polygon(q, r) != 0).map(|r| if clipper::orientation(r) { 1 } else { -1 }).sum::<i32>() > 0
    }
    /// `gdBenchVol(b)`: perkiraan volume bench pratinjau terhadap permukaan kerja
    pub fn vol_bench(&self) -> f64 {
        let Some(b) = self.pv.as_ref().and_then(|r| r.bench.as_ref()).filter(|_| self.m.ada_topo()) else { return 0.0 };
        let o = self.m.k.o;
        let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        for q in b.crest.iter().flatten() {
            let (x, y) = (q.x as f64 / CS + o[0], q.y as f64 / CS + o[1]);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        if !(x1 > x0) {
            return 0.0;
        }
        let c = 1.5f64.max(((x1 - x0) * (y1 - y0) / 7000.0).sqrt());
        let mut v = 0.0;
        let mut y = y0 + c / 2.0;
        while y < y1 {
            let mut x = x0 + c / 2.0;
            while x < x1 {
                if self.di_dalam(&b.crest, x, y) {
                    let t = self.m.topo_z(x, y);
                    let h = t.min(b.zc) - b.zt;
                    if t.is_finite() && h > 0.0 {
                        v += h * if self.di_dalam(&b.toe, x, y) { 1.0 } else { 0.5 } * c * c;
                    }
                }
                x += c;
            }
            y += c;
        }
        v
    }
    fn teruskan(&self, mut cur: St, mut ramps: Vec<Ramp>, maks: usize) -> Pandangan {
        let zt = self.m.a_bot();
        let (mut n, mut stop, mut akhir) = (0, None, None);
        for _ in 0..maks {
            if self.lewat_target(cur.z) {
                stop = Some("target");
                break;
            }
            let Ok(r) = self.langkah(&cur, &ramps, self.brk.clone()) else {
                stop = Some("galat");
                break;
            };
            let Some(b) = r.bench else {
                stop = Some(r.stop.unwrap_or("habis"));
                break;
            };
            n += 1;
            akhir = Some(b);
            let Some(nx) = r.next else { break };
            cur = nx;
            ramps = r.ramps;
            if r.stop.is_some() {
                stop = r.stop;
                break;
            }
        }
        let (fl, z, jalan) = match &akhir {
            Some(b) => (b.toe.clone(), b.zt, !b.roads.is_empty()),
            None => (cur.p.clone(), cur.z, false),
        };
        if zt.is_finite() && z <= zt + 0.01 {
            stop = Some("target");
        }
        Pandangan { n, z, stop: stop.unwrap_or("batas hitung"), luas: luas(&fl), lebar: self.lebar(&fl), lantai: self.cincin(&fl), jalan, jarak: None }
    }
    /// pandangan ke depan bila bench pratinjau diterima lalu diteruskan apa adanya (hanya atas → bawah)
    pub fn pandang(&self) -> Option<Pandangan> {
        let r = self.pv.as_ref().filter(|r| r.bench.is_some() && !self.up)?;
        let nx = r.next.as_ref()?;
        let mut l = self.teruskan(nx.clone(), r.ramps.clone(), 24);
        l.jarak = self.jarak_final(&nx.p, r.bench.as_ref()?.zt);
        Some(l)
    }
    /// `gdFinDist(I,P,z)`: jarak terdekat ke batas pit final per sisi (U, T, S, B)
    fn jarak_final(&self, p: &Paths, z: f64) -> Option<[f64; 4]> {
        let l = self.fin.as_ref()?.lim_at(&self.m, z, "");
        if l.is_empty() || p.is_empty() {
            return None;
        }
        let mut seg = Vec::new();
        for q in self.cincin(&l) {
            for i in 0..q.len() {
                let (a, b) = (q[i], q[(i + 1) % q.len()]);
                seg.push([a[0], a[1], b[0], b[1]]);
            }
        }
        let mut v: Vec<P2> = Vec::new();
        for q in self.cincin(p) {
            for i in 0..q.len() {
                let (a, b) = (q[i], q[(i + 1) % q.len()]);
                let m = js_round(klip::hypot(b[0] - a[0], b[1] - a[1]) / 5.0).max(1.0);
                for t in 0..m as usize {
                    let t = t as f64;
                    v.push([a[0] + (b[0] - a[0]) * t / m, a[1] + (b[1] - a[1]) * t / m]);
                }
            }
        }
        if v.is_empty() {
            return None;
        }
        let n = v.len() as f64;
        let c = v.iter().fold([0.0, 0.0], |c, q| [c[0] + q[0], c[1] + q[1]]).map(|q| q / n);
        let mut d4 = [1e9f64; 4];
        for q in v {
            let mut d = 1e18f64;
            for g in &seg {
                let (dx, dy) = (g[2] - g[0], g[3] - g[1]);
                let l2 = dx * dx + dy * dy;
                let l2 = if l2 == 0.0 { 1e-9 } else { l2 };
                let t = (((q[0] - g[0]) * dx + (q[1] - g[1]) * dy) / l2).clamp(0.0, 1.0);
                d = d.min((q[0] - g[0] - t * dx).powi(2) + (q[1] - g[1] - t * dy).powi(2));
            }
            let az = (crate::jsmath::atan2(q[0] - c[0], q[1] - c[1]) * 180.0 / std::f64::consts::PI + 360.0) % 360.0;
            let k = if az < 45.0 || az >= 315.0 { 0 } else if az < 135.0 { 1 } else if az < 225.0 { 2 } else { 3 };
            d4[k] = d4[k].min(d.sqrt());
        }
        Some(d4)
    }
    /// `gdSuggest`: saran dari keadaan sekarang. `v0` = volume yang sudah diterima, `tv` = target (≤ 0 = tanpa target).
    pub fn saran(&self, l: &Pandangan, v0: f64, tv: f64) -> Vec<Saran> {
        let mut s = Vec::new();
        let tol = 10.0;
        let vb = self.vol_bench();
        let p = self.m.prm_at(self.cur.z - 0.01);
        let zt = self.m.a_bot();
        if tv > 0.0 {
            let (p0, p1) = (100.0 * v0 / tv, 100.0 * (v0 + vb) / tv);
            if p1 >= 100.0 - tol && p1 <= 100.0 + tol {
                s.push(Saran::CukupTerima);
            } else if p1 > 100.0 + tol {
                s.push(if p0 >= 100.0 - tol { Saran::CukupSelesai(p1 - 100.0) } else { Saran::TerlaluBesar(p1 - 100.0) });
            }
        }
        if zt.is_finite() && l.z > zt + 0.01 {
            let k = js_round((l.z - zt) / p.h);
            if l.stop == "lantai" {
                s.push(Saran::Lebarkan(l.z, zt, 2.0 * k * (p.a + if p.b > 0.0 { p.b / p.n.max(1.0) } else { 0.0 })));
            } else if l.stop == "final" {
                s.push(Saran::TertahanFinal(l.z, zt));
            }
        }
        if self.pv.as_ref().is_some_and(|r| r.stop == Some("lantai")) && s.is_empty() {
            s.push(Saran::LantaiMinimum);
        }
        if !self.ramps.is_empty() && !self.ramps.iter().any(|q| q.on) {
            s.push(Saran::TanpaJalan);
        }
        s
    }
    /// `gdSuggest`: bandingkan satu pilihan jalan di bench ini; `Some` bila lebih dalam atau lantainya jelas lebih luas
    pub fn bandingkan(&self, l: &Pandangan, p: Pilihan) -> Option<Saran> {
        let mut r2 = self.ramps.clone();
        ganti(&mut r2, p);
        let brk = match &self.mask {
            Some(m) => Some(self.irisan_mask(m)),
            None => self.brk.clone(),
        };
        let r = self.langkah(&self.cur, &r2, brk).ok()?;
        r.bench.as_ref()?;
        let l2 = self.teruskan(r.next?, r.ramps, 24);
        let baik = l2.z < l.z - 0.01 || ((l2.z - l.z).abs() < 0.01 && l2.luas > 1.2 * l.luas && l2.luas - l.luas > 150.0);
        baik.then_some(Saran::JalanLain(p, l2.z, l.z, l2.luas, l.luas))
    }
    /// pilihan jalan yang perlu dibandingkan (kosong bila target sudah tercapai atau tidak ada jalan aktif)
    pub fn pilihan(&self, l: &Pandangan) -> Vec<Pilihan> {
        match self.ramps.iter().position(|r| r.on) {
            Some(i) if l.stop != "target" => vec![Pilihan::Balik(i), Pilihan::SbUjung(i)],
            _ => Vec::new(),
        }
    }
}

fn ganti(r: &mut [Ramp], p: Pilihan) {
    match p {
        Pilihan::Balik(i) => {
            r[i].dir = -r[i].dir;
            r[i].sbs.clear();
        }
        Pilihan::SbUjung(i) => r[i].sb_end = !r[i].sb_end,
    }
}
