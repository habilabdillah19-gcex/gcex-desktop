//! Blok tambang dari pit yang sedang didesain: batas fase → kotak hitung → lantai → strip × blok, lalu `Proyek` + masukan
//! jadwal. Port Pit Studio HTML 0.1.45: `mbAuto` / `mbFloor` / paruh pertama `mbCalc` (a40), `schGridFit` (a31),
//! `uxBndDesign` (a41), `plCal` (a54 + hari libur a67), pustaka unit alat `SCHA` / `ulDef` / `ulCap` (a53).
//! Cadangan per blok dihitung `cadangan::hitung` (paruh kedua `mbCalc`).

use crate::cadangan::{self, AturanData, DataHitung, DesainData, HasilCadangan, ParamGrid, TinData};
use crate::jadwal::{BlokJ, GridJ, InputJadwal, PeriodeKal};
use crate::pit_final::PitFinal;
use crate::tin::js_hypot;
use crate::{Blok, Proyek};
use serde::{Deserialize, Serialize};

type P2 = [f64; 2];

/// isian Pit Schedule: ukuran blok tambang & kotak hitung
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ukuran {
    /// tinggi bench (m)
    pub bench: f64,
    /// lebar strip (m)
    pub strip: f64,
    /// panjang blok searah strip (m)
    pub blok: f64,
    /// azimut strip (°)
    pub az: f64,
    /// kotak hitung otomatis (¼ strip, ¼ bench)
    pub otomatis: bool,
    /// sisi kotak hitung & tebal lapis (m)
    pub kotak: f64,
    pub lapis: f64,
    /// jarak tambahan di luar batas (m)
    pub tepi: f64,
}

impl Default for Ukuran {
    fn default() -> Self {
        Ukuran { bench: 10.0, strip: 20.0, blok: 40.0, az: 90.0, otomatis: true, kotak: 5.0, lapis: 2.5, tepi: 10.0 }
    }
}

pub(crate) fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}
/// `+v||d`
fn atau(v: f64, d: f64) -> f64 {
    if v.is_nan() || v == 0.0 { d } else { v }
}

impl Ukuran {
    /// `mbAuto()`: kotak hitung menurut ukuran blok tambang; `Some((sisi, lapis))` bila isian manual disesuaikan
    pub fn sesuaikan(&mut self, bnd: &[P2]) -> Option<(f64, f64)> {
        let sw = atau(self.strip, 20.0).max(1.0);
        let bl = atau(self.blok, 40.0).max(sw);
        let bh = atau(self.bench, 10.0).max(0.5);
        if self.otomatis {
            let pas = |v: f64, c: f64| (v / c - js_round(v / c)).abs() < 1e-6;
            let ok = |c: f64| pas(sw, c) && pas(bl, c);
            let mut c = [25.0, 20.0, 12.5, 10.0, 5.0, 4.0, 2.5, 2.0, 1.0].into_iter().find(|&v| v <= sw / 4.0 + 1e-9 && ok(v)).unwrap_or(sw / 4.0);
            if !bnd.is_empty() {
                let [x0, x1, y0, y1] = rentang(bnd);
                while (x1 - x0 + 40.0) * (y1 - y0 + 40.0) / (c * c) > 250000.0 && ok(c * 2.0) && c * 2.0 <= sw {
                    c *= 2.0;
                }
            }
            self.kotak = c;
            self.lapis = if bh / 4.0 >= 1.0 {
                bh / 4.0
            } else if bh / 2.0 >= 0.5 {
                bh / 2.0
            } else {
                bh
            };
            return None;
        }
        let fit = |v: f64, lim: f64| {
            let v = if v > 0.0 { v.min(lim) } else { lim / 4.0 };
            lim / js_round(lim / v).max(1.0)
        };
        let c = fit(atau(self.kotak, 5.0), sw);
        let c2 = bl / js_round(bl / c).max(1.0);
        let cc = if (c2 - c).abs() < 1e-6 { c } else { fit(c, sw) };
        let h = fit(atau(self.lapis, 2.5), bh);
        let beda = (cc - self.kotak).abs() > 1e-6 || (h - self.lapis).abs() > 1e-6;
        (self.kotak, self.lapis) = (cc, h);
        beda.then_some((cc, h))
    }
}

fn rentang(p: &[P2]) -> [f64; 4] {
    p.iter().fold([1e18, -1e18, 1e18, -1e18], |b, p| [b[0].min(p[0]), b[1].max(p[0]), b[2].min(p[1]), b[3].max(p[1])])
}

/// `schPip`
pub(crate) fn di_dalam<const N: usize>(p: &[[f64; N]], x: f64, y: f64) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// lantai galian: permukaan pit, RL tetap, atau 30 m di bawah topografi (belum ada desain)
pub enum Dasar<'a> {
    Pit(&'a PitFinal),
    Rl(f64),
    Bawah,
}

/// hasil `bentuk`: proyek tanpa cadangan (blok kosong) + ukuran yang dipakai
pub struct Bentuk {
    pub proyek: Proyek,
    pub ukuran: Ukuran,
}

/// `uxBndDesign()`: batas fase dari tapak galian pit (selubung cembung sel yang lebih rendah dari topografi)
pub fn batas_dari_pit(p: &PitFinal, topo: &dyn Fn(f64, f64) -> f64) -> Result<Vec<P2>, String> {
    let g = &p.surf.g;
    let st = (js_round(((g.nx * g.ny) as f64 / 60000.0).sqrt()) as usize).max(1);
    let mut l: Vec<P2> = Vec::new();
    for j in (0..g.ny).step_by(st) {
        for i in (0..g.nx).step_by(st) {
            let z = g.z[j * g.nx + i] as f64;
            let (x, y) = (g.x0 + i as f64 * g.cell, g.y0 + j as f64 * g.cell);
            if !z.is_nan() && topo(x, y) - z > 0.5 {
                l.push([x, y]);
            }
        }
    }
    if l.len() < 3 {
        return Err("Desain tidak punya galian di bawah topografi aktif.".into());
    }
    l.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let cr = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let sisi = |it: &mut dyn Iterator<Item = &P2>| {
        let mut s: Vec<P2> = Vec::new();
        for p in it {
            while s.len() >= 2 && cr(s[s.len() - 2], s[s.len() - 1], *p) <= 0.0 {
                s.pop();
            }
            s.push(*p);
        }
        s.pop();
        s
    };
    let mut h = sisi(&mut l.iter());
    h.extend(sisi(&mut l.iter().rev()));
    let n = h.len() as f64;
    let (cx, cy) = h.iter().fold((0.0, 0.0), |c, p| (c.0 + p[0], c.1 + p[1]));
    let (cx, cy) = (cx / n, cy / n);
    let pad = g.cell * st as f64 + 2.0;
    for p in &mut h {
        let (dx, dy) = (p[0] - cx, p[1] - cy);
        let r = atau(js_hypot(dx, dy), 1.0);
        *p = [p[0] + dx / r * pad, p[1] + dy / r * pad];
    }
    // titik disimpan bila arah berbelok > 10° sejak titik terakhir, atau sudah > 150 m
    let mut q = vec![h[0]];
    for k in 1..h.len() {
        let (a, b, c) = (q[q.len() - 1], h[k], h[(k + 1) % h.len()]);
        let mut da = ((c[1] - b[1]).atan2(c[0] - b[0]) - (b[1] - a[1]).atan2(b[0] - a[0])).abs();
        if da > std::f64::consts::PI {
            da = 2.0 * std::f64::consts::PI - da;
        }
        if da > 0.175 || js_hypot(b[0] - a[0], b[1] - a[1]) > 150.0 {
            q.push(b);
        }
    }
    Ok(if q.len() >= 3 { q } else { h })
}

/// `mbCalc` sampai pembagian strip × blok. `topo` = `topoZ`; `topo_l` = string topografi aktif (untuk TIN presisi).
pub fn bentuk(bnd: &[P2], u: &Ukuran, topo: &dyn Fn(f64, f64) -> f64, topo_l: Option<&[Vec<[f64; 3]>]>, dasar: &Dasar, aturan: AturanData, bm: Option<String>) -> Result<Bentuk, String> {
    if bnd.len() < 3 {
        return Err("Gambar Batas fase dulu — blok tambang dibuat di dalam batas itu.".into());
    }
    let mut u = u.clone();
    u.sesuaikan(bnd);
    // schGridFit
    let (bx, by, h) = (u.kotak, u.kotak, u.lapis.max(0.1));
    let mg = atau(u.tepi, 0.0).max(0.0);
    let az = atau(u.az, 0.0) * std::f64::consts::PI / 180.0;
    let (ux, uy) = (crate::jsmath::sin(az), crate::jsmath::cos(az));
    let (vx, vy) = (-uy, ux);
    let (mut s0, mut s1, mut t0, mut t1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for p in bnd {
        let (s, q) = (p[0] * ux + p[1] * uy, p[0] * vx + p[1] * vy);
        s0 = s0.min(s - mg);
        s1 = s1.max(s + mg);
        t0 = t0.min(q - mg);
        t1 = t1.max(q + mg);
    }
    s0 = (s0 / bx).floor() * bx;
    t0 = (t0 / by).floor() * by;
    let (nx, ny) = (((s1 - s0) / bx).ceil() as usize, ((t1 - t0) / by).ceil() as usize);
    if nx * ny > 400000 {
        return Err(format!("Grid terlalu besar ({nx} × {ny} blok). Perbesar ukuran blok atau perkecil area."));
    }
    let n = nx * ny;
    let pusat = |c: usize| {
        let (s, q) = (s0 + ((c % nx) as f64 + 0.5) * bx, t0 + ((c / nx) as f64 + 0.5) * by);
        [s * ux + q * vx, s * uy + q * vy]
    };
    // ukuran efektif (kelipatan kotak hitung)
    let kb = js_round(atau(u.bench, 10.0) / h).max(1.0);
    let ns = js_round(atau(u.strip, 20.0) / by).max(1.0);
    let nk = js_round(atau(u.blok, 40.0) / bx).max(ns);
    (u.bench, u.strip, u.blok) = (kb * h, ns * by, nk * bx);
    // mbFloor
    let tin = match dasar {
        Dasar::Pit(p) => {
            let t = &p.surf.tin;
            crate::tin::tinz_tri(&t.x, &t.y, &t.z, &t.t)
        }
        _ => None,
    };
    let mut z0 = vec![f32::NAN; n];
    let mut fl = vec![f32::NAN; n];
    let mut ada = false;
    for c in 0..n {
        let [x, y] = pusat(c);
        z0[c] = topo(x, y) as f32;
        let z = z0[c] as f64;
        if z.is_nan() {
            continue;
        }
        let f = match dasar {
            Dasar::Pit(p) => {
                let zd = tin.as_ref().and_then(|t| t.z(x, y)).unwrap_or_else(|| crate::tin_pit::grid_z(&p.surf.g, x, y));
                if zd.is_nan() { z } else { z.min(zd) }
            }
            Dasar::Rl(v) => z.min(*v),
            Dasar::Bawah => z - 30.0,
        };
        fl[c] = f as f32;
        ada |= f < z - 0.05;
    }
    if !ada {
        return Err("Tidak ada volume di antara topografi dan lantai desain di area ini.".into());
    }
    // strip / blok untuk semua kotak di dalam batas (juga yang tanpa volume)
    let (i0, j0) = (js_round(s0 / bx) as i64, js_round(t0 / by) as i64);
    let (mut cs, mut cb): (Vec<Option<i32>>, Vec<Option<i32>>) = (vec![None; n], vec![None; n]);
    let mut ada = false;
    for c in 0..n {
        let [x, y] = pusat(c);
        if z0[c].is_nan() || !di_dalam(bnd, x, y) {
            continue;
        }
        cs[c] = Some((j0 + (c / nx) as i64).div_euclid(ns as i64) as i32);
        cb[c] = Some((i0 + (c % nx) as i64).div_euclid(nk as i64) as i32);
        ada |= (fl[c] as f64) < z0[c] as f64 - 0.05;
    }
    let (Some(smin), Some(bmin), true) = (cs.iter().flatten().min().copied(), cb.iter().flatten().min().copied(), ada) else {
        return Err("Tidak ada kotak hitung di dalam Batas fase yang punya volume.".into());
    };
    for (a, m) in [(&mut cs, smin), (&mut cb, bmin)] {
        a.iter_mut().flatten().for_each(|v| *v += 1 - m);
    }
    let mut nodes = Vec::with_capacity((nx + 1) * (ny + 1) * 2);
    for j in 0..=ny {
        for i in 0..=nx {
            let (s, q) = (s0 + i as f64 * bx, t0 + j as f64 * by);
            nodes.extend([s * ux + q * vx, s * uy + q * vy]);
        }
    }
    let opsi = |v: &[f32]| v.iter().map(|z| (!z.is_nan()).then_some(*z as f64)).collect::<Vec<_>>();
    let (tz, lz) = (opsi(&z0), opsi(&fl));
    let hitung = DataHitung {
        hb: match dasar {
            Dasar::Pit(p) => Some(p.prm[0]),
            _ => None,
        },
        grid: ParamGrid { bx, by, ux, uy, vx, vy, s0, t0, h },
        z0: tz.clone(),
        fl: lz.clone(),
        topo_l: topo_l.map(|l| l.iter().map(|g| g.iter().map(|p| p.map(Some)).collect()).collect()),
        desain: match dasar {
            Dasar::Pit(p) => {
                let t = &p.surf.tin;
                Some(DesainData { nama: if p.staging { "Staging" } else { "Pit final" }.into(), tin: Some(TinData { x: t.x.clone(), y: t.y.clone(), z: t.z.clone(), t: t.t.clone() }), l: None })
            }
            _ => None,
        },
        aturan,
        bm,
    };
    Ok(Bentuk {
        proyek: Proyek { versi: "native".into(), nx, ny, bh: u.bench, nodes, topo: tz, lantai: lz, strip: cs, blokx: cb, blok: Vec::new(), periode: Vec::new(), hitung: Some(hitung) },
        ukuran: u,
    })
}

/// blok tambang hasil cadangan ke proyek (`plBlocks`: blok bervolume atau berisi blok model)
pub fn isi_blok(p: &mut Proyek, h: &HasilCadangan) {
    p.blok = h.blok.iter().filter(|o| o.vol > 1.0 || o.nb > 0.0).map(|o| Blok { key: o.key(), k: o.k, s: o.s, b: o.b, vol: o.vol, ore: o.ore, g: h.ada_bm.then_some(o.g), periode: 0 }).collect();
}

/// masukan mesin jadwal dari blok tambang; `sulfur` = kolom atribut untuk kuncian oksida / sulfida
pub fn masukan_jadwal(p: &Proyek, h: &HasilCadangan, sulfur: &str, jalan: Vec<[f64; 3]>) -> Result<InputJadwal, String> {
    let s = cadangan::siapkan(p)?;
    let g = &s.grid;
    let opsi = |v: &[f64]| v.iter().map(|x| Some(*x)).collect::<Vec<_>>();
    let xn: Vec<String> = h.blok.iter().find(|o| !o.xa.is_empty()).map_or(Vec::new(), |o| o.xa.keys().cloned().collect());
    let sulfur = crate::jadwal::kolom_sulfur(sulfur, &xn);
    Ok(InputJadwal {
        blok: h
            .blok
            .iter()
            .filter(|o| o.vol > 1.0 || o.nb > 0.0)
            .map(|o| BlokJ {
                key: o.key(),
                k: o.k,
                s: o.s,
                b: o.b,
                vol: o.vol,
                ore: o.ore,
                met: o.met,
                g: Some(o.g),
                waste: o.waste,
                wv: Some(o.wv),
                i0: o.i0,
                i1: o.i1,
                j0: o.j0,
                j1: o.j1,
                s_attr: o.xa.get(&sulfur).copied().filter(|v| v.is_finite()),
            })
            .collect(),
        grid: GridJ { nx: g.nx, ny: g.ny, cx: opsi(&g.cx), cy: opsi(&g.cy), ux: Some(g.ux), uy: Some(g.uy), vx: Some(g.vx), vy: Some(g.vy), bx: Some(g.bx), by: Some(g.by) },
        bh: p.bh,
        xn,
        jalan,
    })
}

// ---------------------------------------------------------------- pustaka unit alat (a53)

/// `SCHA`: kode, nama, bucket (m³), cycle (dtk)
pub const ALAT: [(&str, &str, f64, f64); 9] = [
    ("ex20", "Excavator 20 t (PC200)", 0.9, 18.0),
    ("ex40", "Excavator 40 t (PC400)", 1.9, 21.0),
    ("ex80", "Excavator 80 t (PC850)", 3.4, 24.0),
    ("ex120", "Excavator 120 t (PC1250)", 6.7, 27.0),
    ("ex200", "Excavator 200 t (PC2000)", 11.0, 29.0),
    ("ex350", "Excavator 350 t (PC3000)", 15.0, 30.0),
    ("wl5", "Wheel loader 5 m³", 5.0, 35.0),
    ("wl10", "Wheel loader 10 m³", 10.0, 40.0),
    ("man", "(manual: isi BCM/jam)", 0.0, 0.0),
];

/// satu unit alat gali di pustaka
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub id: String,
    pub nm: String,
    pub alat: String,
    /// bucket (m³), fill factor, cycle (dtk), efisiensi, swell (%)
    pub bkt: f64,
    pub ff: f64,
    pub cyc: f64,
    pub eff: f64,
    pub sw: f64,
    /// jam jadwal per shift, PA (%), UA (%)
    pub sch: f64,
    pub pa: f64,
    pub ua: f64,
    /// BCM/jam (jenis alat `man`)
    pub prod: f64,
}

impl Unit {
    /// `ulDef()`: pustaka bawaan
    pub fn bawaan() -> Vec<Unit> {
        ALAT.iter()
            .filter(|a| a.0 != "man")
            .map(|a| Unit { id: format!("u_{}", a.0), nm: a.1.into(), alat: a.0.into(), bkt: a.2, ff: 0.85, cyc: a.3, eff: 0.83, sw: 30.0, sch: 11.0, pa: 90.0, ua: 80.0, prod: 0.0 })
            .collect()
    }
    /// ganti jenis alat: bucket & cycle mengikuti jenisnya
    pub fn ganti_alat(&mut self, kode: &str) {
        self.alat = kode.into();
        if let Some(a) = ALAT.iter().find(|a| a.0 == kode && a.2 > 0.0) {
            (self.bkt, self.cyc) = (a.2, a.3);
        }
    }
    /// `ulCap()`: BCM per shift per unit
    pub fn kapasitas(&self) -> f64 {
        let prd = if self.alat == "man" {
            self.prod
        } else if self.cyc > 0.0 {
            self.bkt * self.ff * (3600.0 / self.cyc) * self.eff / (1.0 + self.sw / 100.0)
        } else {
            0.0
        };
        prd * (self.sch.max(0.0) * self.pa.max(0.0) / 100.0 * self.ua.max(0.0) / 100.0)
    }
}

// ---------------------------------------------------------------- kalender (a54 plCal, a67)

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kalender {
    /// `shift` / `hari` / `minggu` / `bulan`
    pub t: String,
    /// tanggal mulai (yyyy-mm-dd)
    pub start: String,
    pub sh: u32,
    /// hari libur mingguan (0 = Minggu)
    pub off: Vec<u32>,
    /// tanggal libur, dipisah koma / spasi
    pub lib: String,
}
impl Default for Kalender {
    fn default() -> Self {
        Kalender { t: "hari".into(), start: "2026-12-01".into(), sh: 2, off: Vec::new(), lib: String::new() }
    }
}

const BULAN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];

/// hari sejak 1970-01-01 ↔ tanggal (Howard Hinnant)
pub fn hari_dari(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let e = y.div_euclid(400);
    let yoe = y - e * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    e * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}
pub fn tanggal(h: i64) -> (i64, i64, i64) {
    let z = h + 719468;
    let e = z.div_euclid(146097);
    let doe = z - e * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + e * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1)
}

impl Kalender {
    pub fn mulai(&self) -> Option<i64> {
        let p: Vec<i64> = self.start.split('-').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
        let [y, m, d] = p[..] else { return None };
        let h = hari_dari(y, m, d);
        ((1..=12).contains(&m) && tanggal(h) == (y, m, d)).then_some(h)
    }
    fn libur(&self, h: i64) -> bool {
        let (y, m, d) = tanggal(h);
        let iso = format!("{y}-{m:02}-{d:02}");
        self.off.contains(&((h + 4).rem_euclid(7) as u32)) || self.lib.split([',', ';', ' ', '\t', '\n', '\r']).any(|x| x == iso)
    }
    /// jumlah periode yang disiapkan mesin (`plRun`)
    pub fn sediaan(&self) -> usize {
        match self.t.as_str() {
            "shift" => 5000,
            "hari" => 3000,
            "minggu" => 600,
            _ => 150,
        }
    }
    /// `plCal(N)`: (periode, hari awal, hari akhir)
    pub fn susun(&self, n: usize) -> Result<Vec<(PeriodeKal, i64, i64)>, String> {
        let st = self.mulai().ok_or("Tanggal mulai kalender tidak sah (yyyy-mm-dd).")?;
        let sh = self.sh.max(1);
        let hr = |h: i64| {
            let (_, m, d) = tanggal(h);
            format!("{d} {}", BULAN[m as usize - 1])
        };
        let mut p = Vec::new();
        if self.t == "shift" {
            let (mut d, mut s, mut g) = (st, 0, 0);
            while p.len() < n && g < 50000 {
                if !self.libur(d) {
                    p.push((PeriodeKal { lab: format!("S{} {}", s + 1, hr(d)), shifts: 1.0 }, d, d));
                }
                s += 1;
                if s >= sh {
                    s = 0;
                    d += 1;
                }
                g += 1;
            }
            return Ok(p);
        }
        let mut a = st;
        for i in 0..n {
            let (y, m, _) = tanggal(a);
            let (b, lab) = match self.t.as_str() {
                "hari" => (a + 1, hr(a)),
                "minggu" => (a + 7, format!("Mg {} ({})", i + 1, hr(a))),
                _ => (if m == 12 { hari_dari(y + 1, 1, 1) } else { hari_dari(y, m + 1, 1) }, format!("{} {y}", BULAN[m as usize - 1])),
            };
            let hari = (a..b).filter(|&x| !self.libur(x)).count() as u32;
            p.push((PeriodeKal { lab, shifts: f64::from(hari * sh) }, a, b - 1));
            a = b;
        }
        Ok(p)
    }
}
