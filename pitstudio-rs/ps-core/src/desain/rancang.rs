//! a11 **Rancang Otomatis** (mode Batas topo): tiap pola jalan dirancang penuh, lalu dinilai (`auCands`, `auRunOne`, `auScore`, `auUse`),
//! termasuk ramp lurus dari bibir ke dasar (`auLine`, `lineRamps`) dan pintu masuk menuju jalan pit final (`searchFinEntry`).
use super::bangkit::{BenchK, Lantai, Mesin, road_check};
use super::batas::Fin;
use super::jalan::{HasilGen, Jepit, OpsiBs, Ramp};
use super::klip::{self, Sudut, c_area, f1, hypot, in_poly, ring_at};
use super::string;
use super::topo::AwalTopo;
use super::{Hasil, Konteks, Opsi};
use crate::jsmath;
use std::f64::consts::PI;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

type P2 = [f64; 2];

/// pola jalan yang diuji (centang di jendela Rancang Otomatis)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pilihan {
    pub acuan: bool,
    pub spiral: bool,
    pub zig: bool,
    pub lurus: bool,
    pub empat_sisi: bool,
}
impl Default for Pilihan {
    fn default() -> Self {
        Pilihan { acuan: true, spiral: true, zig: true, lurus: true, empat_sisi: true }
    }
}

/// titik & arah masuk ramp lurus yang dipilih pengguna (None = dicari)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lurus {
    pub at: Option<P2>,
    pub av: Option<P2>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Kandidat {
    /// bagian dipisah " · " (diterjemahkan per bagian di aplikasi)
    pub nama: String,
    /// "spiral" / "zig" / "free"; None = acuan tanpa jalan
    pub mode: Option<&'static str>,
    pub balik: bool,
    pub pt: Option<P2>,
    pub lurus: Option<Lurus>,
    pub ke_final: bool,
    /// pintu masuk yang sudah ditemukan (`c.entry`): dipakai lagi oleh [`pakai`] tanpa mencari ulang
    pub masuk: Option<Masuk>,
    /// titik & arah ramp lurus yang dibuat (`c.ln.rm`): ditulis ke project saat Pakai
    pub ramp: Option<(P2, P2)>,
}

/// hasil `searchFinEntry`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Masuk {
    pub pt: P2,
    pub dir: f64,
    pub e: f64,
    /// RL ujung atas jalan pit final
    pub hi: f64,
    pub dicoba: usize,
}

/// angka satu kandidat (`auRunOne`)
#[derive(Clone, Debug, Default)]
pub struct Nilai {
    pub lantai: f64,
    /// bench terdalam yang punya jalan (NaN = tanpa jalan)
    pub zr: f64,
    /// alat masuk langsung dari permukaan: RL bibir terendah
    pub langsung: Option<f64>,
    pub panjang: f64,
    pub grade: f64,
    pub tumpuk: usize,
    /// % titik jalan yang tidak rata dengan permukaan
    pub off: f64,
    pub sb: usize,
    pub putus: usize,
    /// bench di dasar tanpa akses jalan
    pub tanpa_akses: f64,
    /// jalan staging tidak bertemu jalan pit final
    pub miss: bool,
    pub vol: f64,
    pub warn: Vec<String>,
}

pub struct Baris {
    pub k: Kandidat,
    pub nilai: Result<Nilai, String>,
}

/// `auScore(r, base)`; None = acuan tanpa jalan
pub fn skor(b: &Baris, acuan: Option<&Nilai>, g: f64) -> Option<f64> {
    let Ok(r) = &b.nilai else { return Some(-1e9) };
    b.k.mode?;
    if r.langsung.is_some() {
        return Some(100.0);
    }
    let mut s = 100.0;
    s -= 12.0 * r.tanpa_akses;
    if r.miss {
        s -= 30.0;
    }
    s -= 25.0 * r.putus as f64;
    s -= 1.2 * r.sb as f64;
    s -= 0.15 * (r.tumpuk as f64).min(300.0);
    s -= 0.6 * r.off;
    if r.grade > g * 100.0 + 1.5 {
        s -= 10.0;
    }
    if let Some(a) = acuan.filter(|a| a.vol > 0.0) {
        s -= 0.4 * f64::max(0.0, (100.0 * (a.vol - r.vol)) / a.vol - 5.0);
    }
    Some(klip::js_round(s))
}

/// skor tiap baris + indeks terbaik
pub fn skor_semua(b: &[Baris], g: f64) -> (Vec<Option<f64>>, Option<usize>) {
    let acuan = b.iter().find(|r| r.k.mode.is_none() && r.nilai.is_ok()).and_then(|r| r.nilai.as_ref().ok());
    let s: Vec<Option<f64>> = b.iter().map(|r| skor(r, acuan, g)).collect();
    let (mut bi, mut bs) = (None, -1e9);
    for (i, v) in s.iter().enumerate() {
        if let Some(v) = v.filter(|v| *v > bs) {
            bs = v;
            bi = Some(i);
        }
    }
    (s, bi)
}

/// `auCands()`
pub fn kandidat(k: &Konteks, p: &Pilihan) -> Vec<Kandidat> {
    let mut o = Vec::new();
    let mut c = |nama: String, mode: Option<&'static str>, balik: bool, pt: Option<P2>, lurus: Option<Lurus>, ke_final: bool| {
        o.push(Kandidat { nama, mode, balik, pt, lurus, ke_final, masuk: None, ramp: None });
    };
    if p.acuan {
        c("Acuan tanpa jalan".into(), None, false, None, None, false);
    }
    let b = &k.base;
    let d0 = if b.rv.is_some() {
        "arah tarikan"
    } else if k.rdir > 0.0 {
        "berlawanan jarum jam"
    } else {
        "searah jarum jam"
    };
    if p.spiral {
        c(format!("Spiral · {d0}"), Some("spiral"), false, None, None, false);
        c("Spiral · arah dibalik".into(), Some("spiral"), true, None, None, false);
    }
    if k.stage && !k.fin_l.is_empty() {
        c("Spiral · menuju jalan final".into(), Some("spiral"), false, None, None, true);
        c("Lurus + switchback · menuju jalan final".into(), Some("zig"), false, None, None, true);
    }
    let r: Vec<P2> = b.src.iter().map(|q| [q[0], q[1]]).collect();
    let n = r.len();
    if p.empat_sisi && n >= 3 {
        let (mut cx, mut cy) = (0.0, 0.0);
        for q in &r {
            cx += q[0];
            cy += q[1];
        }
        cx /= n as f64;
        cy /= n as f64;
        let mut l = vec![0.0];
        for i in 0..n {
            let (a, e) = (r[i], r[(i + 1) % n]);
            l.push(l[i] + hypot(e[0] - a[0], e[1] - a[1]));
        }
        const NM: [&str; 8] = ["utara", "timur laut", "timur", "tenggara", "selatan", "barat daya", "barat", "barat laut"];
        for j in 0..4 {
            let s = (l[n] * (j as f64 + 0.5)) / 4.0;
            let mut i = 0;
            while i < n - 1 && l[i + 1] < s {
                i += 1;
            }
            let (a, e) = (r[i], r[(i + 1) % n]);
            let t = (s - l[i]) / f64::max(1e-9, l[i + 1] - l[i]);
            let pt = [a[0] + (e[0] - a[0]) * t, a[1] + (e[1] - a[1]) * t];
            let az = ((jsmath::atan2(pt[0] - cx, pt[1] - cy) * 180.0) / PI + 360.0) % 360.0;
            let d = NM[klip::js_round(az / 45.0) as usize % 8];
            c(format!("Pintu sisi {d} · spiral"), Some("spiral"), false, Some(pt), None, false);
            c(format!("Pintu sisi {d} · spiral dibalik"), Some("spiral"), true, Some(pt), None, false);
        }
    }
    if p.lurus && n >= 3 {
        c("Lurus bibir → dasar · bibir terendah".into(), Some("free"), false, None, Some(Lurus::default()), false);
        if b.rs.is_some() {
            c("Lurus bibir → dasar · titik pilihan".into(), Some("free"), false, None, Some(Lurus { at: b.rs, av: b.rv }), false);
        }
    }
    if p.zig {
        c(format!("Lurus + switchback · {d0}"), Some("zig"), false, None, None, false);
        c("Lurus + switchback · arah dibalik".into(), Some("zig"), true, None, None, false);
    }
    o
}

/// hasil `auLine` yang berhasil
enum JalurLurus {
    /// bibir terendah sudah setinggi lantai: tanpa ramp
    Langsung { zl: f64, zf: f64 },
    Ramp { rm: Box<Ramp>, msg: Vec<String> },
}

fn pesan_langsung(zl: f64, zf: f64) -> String {
    format!("ℹ Tidak perlu ramp: bibir pit terendah RL {} sudah setinggi / lebih rendah dari lantai RL {} — alat masuk langsung dari permukaan di sisi rendah.", f1(zl), f1(zf))
}

/// penjepit ke pit final (`clamp(P,z,kind)`)
fn jepit<'b>(m: &'b Mesin, fin: Option<&'b Fin>) -> Option<Box<dyn Fn(&super::Poli, f64, bool) -> super::Poli + 'b>> {
    let f = fin?;
    Some(Box::new(move |q, zz, toe| Rc::new(f.clamp(m, m.k.snap, q, zz, if toe { "T" } else { "C" }))))
}

impl<'a> Mesin<'a> {
    fn gen_mode(&self, ts: &AwalTopo, rs: Vec<Ramp>, o: &OpsiBs, mode: &str) -> Result<HasilGen, String> {
        let l = self.mode_o.replace(Some(mode.into()));
        let r = self.gen_down_a92(ts.c.clone(), ts.z, rs, o, &mut |_, _, _| {}).map(|x| x.0);
        self.mode_o.replace(l);
        r
    }
    /// `auLine(c, ts, CL, zt)`: pit tanpa jalan dirancang dulu; tiap titik bibir (± 4 m) × 36 arah diuji, ujung ramp di RL bench
    /// harus jatuh di dalam lantai bench itu. Dipilih RL terdalam yang terjangkau, lalu ramp terpendek & paling tegak lurus bibir.
    fn au_line(&self, b0: &HasilGen, ts_c: Lurus) -> Result<JalurLurus, String> {
        let (w, g) = self.ramp_wg();
        if b0.b.is_empty() {
            return Err("pit tanpa jalan tidak terbentuk".into());
        }
        let mut bs: Vec<&BenchK> = b0.b.iter().collect();
        bs.sort_by(|a, b| a.zt.total_cmp(&b.zt));
        let zf = bs[0].zt;
        let kl = &self.kl;
        let k0 = kl.cor.replace(Sudut::Round);
        let lv: Vec<(f64, Vec<Vec<P2>>)> = bs.iter().map(|b| (b.zt, kl.c_off(&b.toe, -(w / 2.0 + 1.0)).iter().filter(|r| c_area(r) > 0.0).map(|r| kl.ring_of(r)).collect())).collect();
        kl.cor.set(k0);
        let r0: Vec<P2> = self.k.base.src.iter().map(|q| [q[0], q[1]]).collect();
        let n0 = r0.len();
        struct Bibir {
            p: P2,
            z: f64,
            n: P2,
        }
        let mut s: Vec<Bibir> = Vec::new();
        for i in 0..n0 {
            let (a, b) = (r0[i], r0[(i + 1) % n0]);
            let l = hypot(b[0] - a[0], b[1] - a[1]);
            if l < 1e-6 {
                continue;
            }
            let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            let mut nn = [-t[1], t[0]];
            let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            if !in_poly([m[0] + nn[0] * 0.5, m[1] + nn[1] * 0.5], &r0) {
                nn = [-nn[0], -nn[1]];
            }
            let k = f64::max(1.0, klip::js_round(l / 4.0));
            for j in 0..k as usize {
                let u = j as f64 + 0.5;
                let p = [a[0] + (t[0] * l * u) / k, a[1] + (t[1] * l * u) / k];
                let z = self.topo_z(p[0], p[1]);
                if z.is_finite() {
                    s.push(Bibir { p, z, n: nn });
                }
            }
        }
        if s.is_empty() {
            return Err("batas bukaan tidak berada di atas topografi".into());
        }
        let zl = s.iter().fold(1e9f64, |t, q| t.min(q.z));
        if ts_c.at.is_none() && zl <= zf + 0.5 {
            return Ok(JalurLurus::Langsung { zl, zf });
        }
        if let Some(at) = ts_c.at {
            let d = |q: &Bibir| hypot(q.p[0] - at[0], q.p[1] - at[1]);
            let dm = s.iter().fold(1e18f64, |t, q| t.min(d(q)));
            s.retain(|q| d(q) <= dm + 12.0);
        }
        let arah: Vec<P2> = match ts_c.av {
            Some(v) => {
                let l = hypot(v[0], v[1]);
                let l = if l > 0.0 { l } else { 1.0 };
                vec![[v[0] / l, v[1] / l]]
            }
            None => (0..36)
                .map(|k| {
                    let t = (k as f64 * PI) / 18.0;
                    [jsmath::sin(t), jsmath::cos(t)]
                })
                .collect(),
        };
        struct Best<'q> {
            cost: f64,
            q: &'q Bibir,
            v: P2,
            reach: f64,
            len: f64,
        }
        let mut best: Option<Best> = None;
        for q in &s {
            if q.z <= zf + 0.5 {
                continue;
            }
            for &v in &arah {
                let dn = v[0] * q.n[0] + v[1] * q.n[1];
                if ts_c.av.is_none() && dn < 0.35 {
                    continue;
                }
                let mut reach = f64::NAN;
                for (z, r) in lv.iter().rev() {
                    if *z >= q.z - 0.01 {
                        continue;
                    }
                    let t = (q.z - z) / g;
                    let e = [q.p[0] + v[0] * (t + 1.0), q.p[1] + v[1] * (t + 1.0)];
                    if r.iter().any(|r| in_poly(e, r)) {
                        reach = *z;
                    } else {
                        break;
                    }
                }
                if !reach.is_finite() {
                    continue;
                }
                let len = (q.z - reach) / g;
                let mut t = 4.0;
                let mut muat = true;
                while t < len {
                    if !in_poly([q.p[0] + v[0] * t, q.p[1] + v[1] * t], &r0) {
                        muat = false;
                        break;
                    }
                    t += 6.0;
                }
                if !muat {
                    continue;
                }
                let cost = reach * 1e4 + len * (1.0 + 0.4 * (1.0 - dn));
                if best.as_ref().is_none_or(|b| cost < b.cost) {
                    best = Some(Best { cost, q, v, reach, len });
                }
            }
        }
        let Some(b) = best else { return Err("tidak ada arah lurus dari bibir yang muat satu bench pun — pakai Spiral atau Lurus + switchback".into()) };
        let need = (b.q.z - zf) / g;
        let mut msg = vec![format!(
            "Jalan lurus dari bibir RL {} di ({}, {}), arah {}°, panjang {} m pada {}%.",
            f1(b.q.z),
            f1(b.q.p[0]),
            f1(b.q.p[1]),
            f1(((jsmath::atan2(b.v[0], b.v[1]) * 180.0) / PI + 360.0) % 360.0),
            f1(b.len),
            f1(g * 100.0)
        )];
        if b.reach > zf + 0.01 {
            msg.push(format!(
                "⚠ Jalan lurus tidak muat sampai dasar: dari bibir RL {} ke lantai RL {} butuh {} m lurus pada {}%, ruang yang ada hanya ±{} m. Jalan berhenti di RL {}. Saran: (1) pakai Spiral atau Lurus + switchback; (2) naikkan RL dasar ke {}; atau (3) perpanjang bukaan searah jalan ±{} m.",
                f1(b.q.z),
                f1(zf),
                f1(need),
                f1(g * 100.0),
                f1(b.len),
                f1(b.reach),
                f1(b.reach),
                f1(need - b.len)
            ));
        }
        let mut rm = Ramp::baru("A");
        rm.free = true;
        rm.spur = true;
        rm.first = Some(false);
        rm.p0 = Some(b.q.p);
        rm.pt = Some(b.q.p);
        rm.v = Some(b.v);
        rm.zs = b.q.z;
        rm.zmin_r = if b.reach > zf + 0.01 { b.reach } else { f64::NAN };
        Ok(JalurLurus::Ramp { rm: Box::new(rm), msg })
    }
    /// `lineRamps(ts, CL, zt)`: pola "Lurus bebas" pada mode Batas topo. Tarikan yang tidak muat → arah dicari, lalu bibir terendah.
    pub(crate) fn line_ramps(&self, ts: &AwalTopo, o_na: &OpsiBs) -> Result<(Vec<Ramp>, Vec<String>), String> {
        let b0 = self.gen_mode(ts, Vec::new(), o_na, "spiral")?;
        let b = &self.k.base;
        let mut w = Vec::new();
        let mut pl = self.au_line(&b0, Lurus { at: b.rs, av: b.rv });
        if pl.is_err() && b.rv.is_some() {
            let p2 = self.au_line(&b0, Lurus { at: b.rs, av: None });
            if p2.is_ok() {
                pl = p2;
                w.push("ℹ Arah tarikan tidak muat untuk ramp lurus; arah dicari otomatis dari titik masuk yang sama.".to_string());
            }
        }
        if pl.is_err() && b.rs.is_some() {
            let p3 = self.au_line(&b0, Lurus::default());
            if p3.is_ok() {
                pl = p3;
                w.push("ℹ Dari titik masuk yang ditarik ramp lurus tidak muat; pintu masuk dipindah ke bibir terendah yang muat.".into());
            }
        }
        Ok(match pl {
            Err(e) => (Vec::new(), vec![format!("⚠ Jalan lurus: {e}.")]),
            Ok(JalurLurus::Langsung { zl, zf }) => (Vec::new(), vec![pesan_langsung(zl, zf)]),
            Ok(JalurLurus::Ramp { rm, msg }) => {
                w.extend(msg);
                (vec![*rm], w)
            }
        })
    }
    /// `searchFinEntry(ts, CL, ramps, zt, mode)`: pintu masuk jalan staging yang TIBA di ujung atas jalan pit final.
    /// Kasar: titik tiap ± 30 m sepanjang batas atas × 2 arah; halus di sekitar yang terbaik.
    fn search_fin_entry(&self, ts: &AwalTopo, o: &OpsiBs, rm0: &Ramp, mode: &str) -> Result<Option<Masuk>, String> {
        if o.clamp.is_none() {
            return Ok(None);
        }
        let Some(pl) = self.plan_to_fin_road(ts, o, &mut |_| {})? else { return Ok(None) };
        let hi = pl.path[0];
        let h = self.pn_h();
        let zs = f64::max(if o.zmin.is_finite() { o.zmin } else { -1e9 }, hi[2] - 2.0 * h);
        let Some(r) = self.ring_for(&ts.c, pl.entry) else { return Ok(None) };
        let per = r.c[r.c.len() - 1];
        struct Uji {
            sx: f64,
            dir: f64,
            e: f64,
            pt: P2,
        }
        let (s_awal, snap) = (r.s, (r.r.clone(), r.c.clone()));
        let uji = |m: &Mesin, ts: &AwalTopo, o2: &OpsiBs, sx: f64, dir: f64| -> Result<Uji, String> {
            let a = ring_at(&snap.0, &snap.1, s_awal + sx).0;
            let mut rm = rm0.clone();
            rm.pt = Some(a);
            rm.p0 = Some(a);
            rm.free = false;
            rm.straight = false;
            rm.dv = None;
            rm.dir = dir;
            rm.act = false;
            rm.first = Some(true);
            let d = m.gen_mode(ts, vec![rm], o2, mode)?;
            let mut best = 1e9f64;
            for rd in d.b.iter().flat_map(|b| &b.roads) {
                if rd.fin || rd.out.len() != rd.inn.len() {
                    continue;
                }
                for (p, q) in rd.inn.iter().zip(&rd.out).step_by(2) {
                    let c = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0, p[2]];
                    best = best.min(hypot(c[0] - hi[0], c[1] - hi[1]) + 4.0 * (c[2] - hi[2]).abs());
                }
            }
            let adopsi = d.b.iter().any(|b| b.fa.is_some());
            let miss = d.warn.iter().any(|w| w.contains("tidak bertemu ujung atas"));
            Ok(Uji { sx, dir, e: best + if adopsi { 0.0 } else { 200.0 } + if miss { 50.0 } else { 0.0 }, pt: a })
        };
        let step = f64::max(20.0, f64::min(40.0, per / 24.0));
        // geometri kerja memakai Rc (tidak bisa pindah utas): tiap utas membuat mesin & batas pit finalnya sendiri
        let semua = |q: &[(f64, f64)]| -> Result<Vec<Uji>, String> {
            const UTAS: usize = 2;
            let mut h: Vec<(usize, Result<Uji, String>)> = std::thread::scope(|t| {
                let uji = &uji;
                let j: Vec<_> = (0..UTAS)
                    .map(|w| {
                        let (k, op) = (self.k, self.op);
                        t.spawn(move || {
                            let m = Mesin::new(k, op);
                            m.cap_build();
                            let fin = m.batas_fin();
                            let ts = m.topo_start();
                            let jp = jepit(&m, fin.as_ref());
                            let o2 = OpsiBs { zref: k.base.z, zmax: f64::NAN, zmin: zs, clamp: jp.as_deref(), inward: false, no_k: false, fin: fin.as_ref(), proj: Some(&ts.proj) };
                            q.iter().enumerate().skip(w).step_by(UTAS).map(|(i, (sx, dir))| (i, uji(&m, &ts, &o2, *sx, *dir))).collect::<Vec<_>>()
                        })
                    })
                    .collect();
                j.into_iter().flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
            });
            h.sort_by_key(|x| x.0);
            h.into_iter().map(|x| x.1).collect()
        };
        let mut q = Vec::new();
        let mut sx = 0.0;
        while sx < per {
            q.extend([(sx, 1.0), (sx, -1.0)]);
            sx += step;
        }
        let mut res = semua(&q)?;
        res.sort_by(|a, b| a.e.total_cmp(&b.e));
        let (s0, d0) = (res[0].sx, res[0].dir);
        res.extend(semua(&[-3.0, -2.0, -1.0, 1.0, 2.0, 3.0].map(|k: f64| (s0 + (k * step) / 4.0, d0)))?);
        res.sort_by(|a, b| a.e.total_cmp(&b.e));
        let b = &res[0];
        Ok(Some(Masuk { pt: b.pt, dir: b.dir, e: b.e, hi: hi[2], dicoba: res.len() }))
    }
    /// `finClamp()`: batas pit final (staging), None bila tidak ada
    pub(crate) fn batas_fin(&self) -> Option<Fin> {
        if !self.k.stage || self.k.fin_l.is_empty() {
            return None;
        }
        let mut f = Fin::dari_l(self, &self.k.fin_l);
        f.pasang_sektor(self, self.k.snap, self.k.base.batas_topo());
        Some(f).filter(|f| !f.lv.is_empty())
    }
    /// `auRunOne(c)`: bench jadi (terdalam dulu), lantai, angka, RL mulai & batas pit final
    pub(super) fn au_run_one(&self, c: &mut Kandidat, nilai: bool) -> Result<(Vec<BenchK>, Vec<Lantai>, f64, Option<Fin>, Nilai), String> {
        self.cap_build();
        let base_p = self.base_p();
        let fin = self.batas_fin();
        let ts = self.topo_start();
        let zt = self.a_bot();
        let jp = jepit(self, fin.as_ref());
        let jpr: Option<Jepit> = jp.as_deref();
        let o = OpsiBs { zref: self.k.base.z, zmax: f64::NAN, zmin: zt, clamp: jpr, inward: false, no_k: false, fin: fin.as_ref(), proj: Some(&ts.proj) };
        let o_na = OpsiBs { fin: None, ..o };
        let mut ramps: Vec<Ramp> = if c.mode.is_some() { self.ramps_init(&base_p) } else { Vec::new() };
        for r in &mut ramps {
            r.dir *= if c.balik { -1.0 } else { 1.0 };
            r.free = false;
            r.straight = false;
            r.pt = r.p0.or(r.pt);
        }
        let mut pw = Vec::new();
        if let Some(p) = c.pt {
            if let Some(r) = ramps.first_mut() {
                r.pt = Some(p);
                r.p0 = Some(p);
                r.dv = None;
                r.auto_lip = false;
                r.z_e = f64::NAN;
            }
            pw.push(format!("Pintu masuk jalan di ({}, {}).", f1(p[0]), f1(p[1])));
        }
        if c.ke_final {
            let sr = match (c.masuk, ramps.first()) {
                (Some(m), _) => Some(m),
                (None, Some(r)) => self.search_fin_entry(&ts, &o, r, c.mode.unwrap_or("spiral"))?,
                _ => None,
            };
            let Some(sr) = sr else { return Err("tidak ada jalan pit final di dalam staging".into()) };
            let r = &mut ramps[0];
            r.pt = Some(sr.pt);
            r.p0 = Some(sr.pt);
            r.dir = sr.dir;
            r.dv = None;
            pw.push(format!("Pintu masuk dicari otomatis ({} percobaan): ({}, {}), selisih tiba {} — ujung atas jalan final RL {}.", sr.dicoba, f1(sr.pt[0]), f1(sr.pt[1]), f1(sr.e), f1(sr.hi)));
            c.masuk = Some(sr);
        }
        let mut langsung = None;
        if let Some(l) = c.lurus {
            let b0 = self.gen_mode(&ts, Vec::new(), &o_na, "spiral")?;
            match self.au_line(&b0, l)? {
                JalurLurus::Langsung { zl, zf } => {
                    langsung = Some(zl);
                    ramps = Vec::new();
                    pw.push(pesan_langsung(zl, zf));
                }
                JalurLurus::Ramp { rm, msg } => {
                    c.ramp = rm.p0.zip(rm.v);
                    ramps = vec![*rm];
                    pw.extend(msg);
                }
            }
        }
        let d = self.gen_mode(&ts, ramps, if c.lurus.is_some() { &o_na } else { &o }, c.mode.unwrap_or("spiral"))?;
        let floors: Vec<Lantai> = d.floor.iter().map(|(z, p)| Lantai { z: *z, p: p.clone() }).collect();
        let zmin = d.floor.as_ref().map_or(ts.z, |f| f.0);
        let mut b = self.rl_trim(d.b.into_iter().rev().collect(), &mut Vec::new());
        b.sort_by(|x, y| x.zt.total_cmp(&y.zt));
        if b.is_empty() {
            return Err(d.warn.first().cloned().unwrap_or_else(|| "tidak ada bench".into()));
        }
        let miss = d.warn.iter().any(|w| w.contains("tidak bertemu ujung atas jalan pit final"));
        pw.extend(d.warn);
        let mut n = Nilai { lantai: b[0].zt, langsung, miss, warn: pw, ..Default::default() };
        if nilai {
            let s = string::bench_strings(self, &mut b, &floors);
            let foot = string::foot_of(self, &s);
            let tz = |e: f64, n: f64| self.topo_z(e, n);
            let g = crate::permukaan_pit::surf_of(s.iter().map(|q| (q.t, q.pts.as_slice())), &foot, 0.0, true, self.ada_topo(), &tz, self.k.o)?.g;
            n.vol = self.vol_akhir(&foot, &g, b[0].zt);
            n.zr = b.iter().filter(|q| !q.roads.is_empty()).map(|q| q.zt).fold(f64::NAN, f64::min);
            if c.mode.is_some() && langsung.is_none() {
                n.tanpa_akses = if n.zr.is_finite() { f64::max(0.0, klip::js_round((n.zr - n.lantai) / self.pn_h())) } else { b.len() as f64 };
                let w = self.ramp_wg().0;
                // tanpa ruas jalan sama sekali roadCheck kosong: hanya bench tanpa akses yang mengurangi skor
                if let Some(q) = road_check(&b, &g, w) {
                    n.sb = q.gaps.iter().filter(|&&x| x > 1.5 && x < w * 1.15).count();
                    n.putus = q.gaps.iter().filter(|&&x| x >= w * 1.15).count();
                    n.off = if q.pts_surf > 0 { (100.0 * q.off_surf as f64) / q.pts_surf as f64 } else { 0.0 };
                    n.panjang = q.len;
                    n.grade = q.grade_max;
                    n.tumpuk = q.ovl;
                }
            }
        }
        drop(jp);
        Ok((b, floors, zmin, fin, n))
    }
    /// cabang `rpat free` `topoDesign0`: ramp lurus dari bibir ke dasar, tanpa adopsi jalan final
    pub(crate) fn topo_lurus(&self, ts: &AwalTopo, o_na: &OpsiBs) -> Result<HasilGen, String> {
        let (rs, warn) = self.line_ramps(ts, o_na)?;
        let mut d = self.gen_mode(ts, rs, o_na, "spiral")?;
        d.warn.splice(0..0, warn);
        Ok(d)
    }
}

fn siap(k: &Konteks) -> Result<Konteks, String> {
    if k.base.mode != "topo" || k.topo.is_empty() {
        return Err("Lengkapi dulu: topografi dan batas terluar mode \"Batas topo (atas → bawah)\".".into());
    }
    let mut k = k.clone();
    k.ron = true;
    k.balik = false;
    Ok(k)
}

/// Rancang & nilai semua [`kandidat`] (`utas` sekaligus). `maju` = jumlah selesai; `batal` = berhenti sesudah yang sedang diuji.
pub fn jalankan(k: &Konteks, p: &Pilihan, utas: usize, maju: &AtomicUsize, batal: &AtomicBool) -> Result<Vec<Baris>, String> {
    let k = siap(k)?;
    let c = kandidat(&k, p);
    let op = Opsi::default();
    // kandidat yang mencari pintu masuk jauh lebih lama: dimulai paling awal
    let mut giliran: Vec<usize> = (0..c.len()).collect();
    giliran.sort_by_key(|&i| !c[i].ke_final);
    let urut = AtomicUsize::new(0);
    let mut hasil: Vec<(usize, Baris)> = std::thread::scope(|t| {
        let h: Vec<_> = (0..utas.max(1))
            .map(|_| {
                t.spawn(|| {
                    let mut o = Vec::new();
                    loop {
                        let Some((i, q)) = giliran.get(urut.fetch_add(1, Ordering::Relaxed)).map(|&i| (i, &c[i])).filter(|_| !batal.load(Ordering::Relaxed)) else { return o };
                        let mut q = q.clone();
                        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            let r = Mesin::new(&k, &op).au_run_one(&mut q, true).map(|x| x.4);
                            (q, r)
                        }));
                        let (k2, nilai) = r.unwrap_or_else(|_| (c[i].clone(), Err("galat internal".into())));
                        o.push((i, Baris { k: k2, nilai }));
                        maju.fetch_add(1, Ordering::Relaxed);
                    }
                })
            })
            .collect();
        h.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    hasil.sort_by_key(|q| q.0);
    Ok(hasil.into_iter().map(|q| q.1).collect())
}

/// `auUse(i)`: rancang kandidat terpilih sebagai hasil *Buat pit*
pub fn pakai(k: &Konteks, c: &Kandidat) -> Result<Hasil, String> {
    let k = siap(k)?;
    let op = Opsi::default();
    let m = Mesin::new(&k, &op);
    let (b, floors, zmin, fin, n) = m.au_run_one(&mut c.clone(), false)?;
    let mut h = m.show_result(b, &floors, n.warn, zmin, (*m.base_p()).clone(), fin.as_ref())?;
    h.info.push(format!("Dari Rancang Otomatis: {}.", c.nama));
    Ok(h)
}

/// pengaturan kandidat ditulis ke project (`auUse`): *Buat pit* berikutnya memakai pola, arah & pintu yang sama
pub fn ke_project(c: &Kandidat, pj: &mut serde_json::Value) {
    use serde_json::json;
    let Some(m) = c.mode else { return };
    pj["rOn"] = true.into();
    pj["rpat"] = m.into();
    let mut pintu = |rs: P2, rv: Option<P2>| {
        pj["base"]["rs"] = json!(rs);
        match rv {
            Some(v) => pj["base"]["rv"] = json!(v),
            None => {
                if let Some(o) = pj["base"].as_object_mut() {
                    o.remove("rv");
                }
            }
        }
    };
    if c.lurus.is_some() {
        if let Some((p, v)) = c.ramp {
            pintu(p, Some(v));
        }
        return;
    }
    if let Some(p) = c.pt {
        pintu(p, None);
    }
    pj["rFlip"] = c.balik.into();
}
