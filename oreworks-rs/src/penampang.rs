//! Penampang (slicing) 2D — port `scPar/scProj/scDist/scCollect/scCut` versi HTML.
//! Mode vertikal: sumbu-x = jarak sepanjang garis azimut dari pusat, sumbu-y = RL.
//! Mode horizontal (Peta level): sumbu-x = E, sumbu-y = N, slab di sekitar RL.

use crate::model::Project;
use crate::tin::Tin;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Vertikal,
    Level,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sayatan {
    pub nm: String,
    pub m: Mode,
    /// pusat (absolut)
    pub e: f64,
    pub n: f64,
    /// azimut garis penampang (°)
    pub azd: f64,
    /// geser tegak lurus (m)
    pub off: f64,
    /// panjang garis (0 = tanpa batas)
    pub len: f64,
    pub rl: f64,
    /// tebal slab ± (m)
    pub t: f64,
    /// langkah maju/mundur (m)
    pub st: f64,
}

impl Default for Sayatan {
    fn default() -> Self {
        Sayatan { nm: String::new(), m: Mode::Vertikal, e: 0.0, n: 0.0, azd: 90.0, off: 0.0, len: 0.0, rl: 0.0, t: 5.0, st: 10.0 }
    }
}

const DIR16: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];

/// nama arah 16 mata angin (`dirN`)
pub fn arah_nama(a: f64) -> &'static str {
    DIR16[((a.rem_euclid(360.0) / 22.5).round() as usize) % 16]
}

impl Sayatan {
    pub fn u(&self) -> [f64; 2] {
        let a = self.azd.to_radians();
        [a.sin(), a.cos()]
    }
    pub fn nr(&self) -> [f64; 2] {
        let a = self.azd.to_radians();
        [a.cos(), -a.sin()]
    }
    /// `scProj`
    pub fn proj(&self, e: f64, n: f64, z: f64) -> [f64; 2] {
        match self.m {
            Mode::Vertikal => {
                let u = self.u();
                [(e - self.e) * u[0] + (n - self.n) * u[1], z]
            }
            Mode::Level => [e, n],
        }
    }
    /// `scDist`: jarak bertanda dari bidang sayatan
    pub fn dist(&self, e: f64, n: f64, z: f64) -> f64 {
        match self.m {
            Mode::Vertikal => {
                let r = self.nr();
                (e - self.e) * r[0] + (n - self.n) * r[1] - self.off
            }
            Mode::Level => z - self.rl,
        }
    }
    /// kebalikan `proj` (mode vertikal: titik pada bidang sayatan)
    pub fn ke_dunia(&self, x: f64, y: f64) -> [f64; 3] {
        match self.m {
            Mode::Vertikal => {
                let (u, r) = (self.u(), self.nr());
                [self.e + u[0] * x + r[0] * self.off, self.n + u[1] * x + r[1] * self.off, y]
            }
            Mode::Level => [x, y, self.rl],
        }
    }
    fn lh(&self) -> f64 {
        if self.m == Mode::Vertikal && self.len > 0.0 {
            self.len / 2.0
        } else {
            f64::INFINITY
        }
    }
    /// maju (+1) / mundur (-1) satu langkah
    pub fn langkah(&mut self, arah: f64) {
        match self.m {
            Mode::Vertikal => self.off += arah * self.st,
            Mode::Level => self.rl += arah * self.st,
        }
    }
    /// judul untuk kanvas / berkas
    pub fn judul(&self) -> String {
        match self.m {
            Mode::Vertikal => format!("Penampang az {}° · geser {}{} m · ±{} m", fmt(self.azd), if self.off >= 0.0 { "+" } else { "" }, fmt(self.off), fmt(self.t)),
            Mode::Level => format!("Level RL {} · ±{} m", fmt(self.rl), fmt(self.t)),
        }
    }
    /// alat "✎ Tarik garis sayatan" (HTML `slpk`): garis a → b (E, N) jadi penampang vertikal — azimut a→b, pusat di
    /// tengah, geser 0, panjang = |ab|. `false` bila garis < 1 m (tidak diubah).
    pub fn dari_tarik(&mut self, a: [f64; 2], b: [f64; 2]) -> bool {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy);
        if len < 1.0 {
            return false;
        }
        let r1 = |v: f64| (v * 10.0).round() / 10.0;
        let r2 = |v: f64| (v * 100.0).round() / 100.0;
        self.m = Mode::Vertikal;
        self.azd = r1(dx.atan2(dy).to_degrees().rem_euclid(360.0));
        self.e = r2((a[0] + b[0]) / 2.0);
        self.n = r2((a[1] + b[1]) / 2.0);
        self.off = 0.0;
        self.len = r1(len);
        true
    }
    /// bidang potong "Potong 3D" (Slicing, `scUpd` HTML) di koordinat lokal (dikurangi `o`): titik p tampil bila
    /// n·p + d ≥ 0 untuk semua bidang. Vertikal: slab ±t di sekitar garis (+ batas panjang bila len > 0); Level: RL ± t.
    pub fn klip(&self, o: [f64; 3]) -> Vec<[f32; 4]> {
        let f = |a: f64, b: f64, c: f64, d: f64| [a as f32, b as f32, c as f32, d as f32];
        match self.m {
            Mode::Vertikal => {
                let (u, r) = (self.u(), self.nr());
                let s = (self.e - o[0]) * r[0] + (self.n - o[1]) * r[1] + self.off;
                let mut k = vec![f(r[0], r[1], 0.0, -(s - self.t)), f(-r[0], -r[1], 0.0, s + self.t)];
                if self.len > 0.0 {
                    let sa = (self.e - o[0]) * u[0] + (self.n - o[1]) * u[1];
                    k.push(f(u[0], u[1], 0.0, -(sa - self.len / 2.0)));
                    k.push(f(-u[0], -u[1], 0.0, sa + self.len / 2.0));
                }
                k
            }
            Mode::Level => vec![f(0.0, 0.0, 1.0, -(self.rl - self.t - o[2])), f(0.0, 0.0, -1.0, self.rl + self.t - o[2])],
        }
    }
    /// ujung garis sayatan untuk tampilan 3D/peta (mode vertikal); panjang 0 → `cadangan`
    pub fn ujung(&self, cadangan: f64) -> ([f64; 2], [f64; 2]) {
        let h = if self.len > 0.0 { self.len / 2.0 } else { cadangan / 2.0 };
        let (u, r) = (self.u(), self.nr());
        let c = [self.e + r[0] * self.off, self.n + r[1] * self.off];
        ([c[0] - u[0] * h, c[1] - u[1] * h], [c[0] + u[0] * h, c[1] + u[1] * h])
    }
}

fn fmt(v: f64) -> String {
    let s = format!("{:.1}", v);
    s.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

#[derive(Clone, Debug)]
pub struct GayaPotong {
    pub c: [u8; 3],
    pub w: f32,
    /// garis putus-putus (panjang garis, celah)
    pub dash: Option<[f32; 2]>,
    pub nm: String,
}

#[derive(Default)]
pub struct Kumpulan {
    /// segmen bor: (a, b, au, src)
    pub segs: Vec<([f64; 2], [f64; 2], f64, bool)>,
    /// potongan: (a, b, indeks gaya)
    pub cuts: Vec<([f64; 2], [f64; 2], usize)>,
    pub gaya: Vec<GayaPotong>,
    /// label lubang: posisi teratas yang masuk slab
    pub labs: Vec<(String, [f64; 2])>,
    /// Hole ID yang punya segmen tampil dengan titik tengah di dalam slab (`diSlab`), urut pertama dijumpai
    pub slab: Vec<String>,
    /// segmen bor terpotong slab tanpa dijepit ke panjang sayatan (pita log geologi): lubang = indeks `id_lubang`
    pub log: Vec<SegLog>,
    /// deret segmen berkadar sama yang titik tengahnya di slab (label kadar), belum disaring cut-off
    pub kadar: Vec<([f64; 2], f64)>,
    pub id_lubang: Vec<String>,
    /// segmen bor 3D (absolut) yang titik tengahnya di slab: (Hole ID, indeks segmen, a, b) — intercept miring
    pub seg3: Vec<(String, usize, [f64; 3], [f64; 3])>,
}

#[derive(Debug, Clone)]
pub struct SegLog {
    pub lubang: usize,
    pub p0: [f64; 2],
    pub p1: [f64; 2],
    pub d0: f64,
    pub d1: f64,
}

impl Kumpulan {
    /// kotak batas isi (`scDraw`: lubang + envelope; bila kosong, semua potongan)
    pub fn batas(&self) -> Option<[f64; 4]> {
        let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        let ex = |b: &mut [f64; 4], p: [f64; 2]| {
            b[0] = b[0].min(p[0]);
            b[1] = b[1].min(p[1]);
            b[2] = b[2].max(p[0]);
            b[3] = b[3].max(p[1]);
        };
        for s in &self.segs {
            ex(&mut b, s.0);
            ex(&mut b, s.1);
        }
        if b[0] > b[2] {
            for c in &self.cuts {
                ex(&mut b, c.0);
                ex(&mut b, c.1);
            }
        }
        (b[0] <= b[2]).then_some(b)
    }
}

/// batasi segmen [0,1] ke slab |d| ≤ t
fn klip_slab(da: f64, db: f64, t: f64) -> Option<(f64, f64)> {
    if da == db {
        return (da.abs() <= t).then_some((0.0, 1.0));
    }
    let (mut ta, mut tb) = ((-t - da) / (db - da), (t - da) / (db - da));
    if ta > tb {
        std::mem::swap(&mut ta, &mut tb);
    }
    let (t0, t1) = (ta.max(0.0), tb.min(1.0));
    (t0 < t1).then_some((t0, t1))
}

/// `scCut`: potong mesh segitiga (verteks absolut E,N,RL datar) dengan bidang sayatan
pub fn potong(q: &Sayatan, v: &[f64], t: &[u32], gaya: usize, out: &mut Vec<([f64; 2], [f64; 2], usize)>) {
    let n = v.len() / 3;
    let d: Vec<f64> = (0..n).map(|i| q.dist(v[i * 3], v[i * 3 + 1], v[i * 3 + 2])).collect();
    let lh = q.lh();
    let pt = |a: usize, b: usize| {
        let s = d[a] / (d[a] - d[b]);
        let l = |k: usize| v[a * 3 + k] + (v[b * 3 + k] - v[a * 3 + k]) * s;
        q.proj(l(0), l(1), l(2))
    };
    for k in t.chunks_exact(3) {
        let (a, b, c) = (k[0] as usize, k[1] as usize, k[2] as usize);
        if a >= n || b >= n || c >= n {
            continue;
        }
        let (sa, sb, sc) = (d[a] > 0.0, d[b] > 0.0, d[c] > 0.0);
        if sa == sb && sb == sc {
            continue;
        }
        let mut r: [[f64; 2]; 3] = [[0.0; 2]; 3];
        let mut m = 0;
        for (x, y, s1, s2) in [(a, b, sa, sb), (b, c, sb, sc), (c, a, sc, sa)] {
            if s1 != s2 {
                r[m] = pt(x, y);
                m += 1;
            }
        }
        if m == 2 && !((r[0][0] < -lh && r[1][0] < -lh) || (r[0][0] > lh && r[1][0] > lh)) {
            out.push((r[0], r[1], gaya));
        }
    }
}

/// `potong` untuk TIN permukaan (x, y, z terpisah)
pub fn potong_tin(q: &Sayatan, tin: &Tin, gaya: usize, out: &mut Vec<([f64; 2], [f64; 2], usize)>) {
    let mut v = Vec::with_capacity(tin.x.len() * 3);
    for i in 0..tin.x.len() {
        v.extend_from_slice(&[tin.x[i], tin.y[i], tin.z[i]]);
    }
    potong(q, &v, &tin.t, gaya, out);
}

/// Apa yang tampil (mengikuti centang di Project Tree).
pub struct Tampil<'a> {
    /// lubang bor yang tampil (sudah termasuk kampanye & jenis GC/eksplorasi)
    pub lubang: &'a dyn Fn(usize, usize) -> bool,
    pub permukaan: Vec<(usize, std::sync::Arc<Tin>)>,
    pub wireframe: Vec<usize>,
    pub struktur: Vec<usize>,
    /// unsur aktif selain Au: nilai per segmen per Hole_ID (`UEV`)
    pub ue: Option<std::sync::Arc<std::collections::HashMap<String, Vec<f64>>>>,
}

/// `scCollect`
pub fn kumpul(p: &Project, q: &Sayatan, tp: &Tampil) -> Kumpulan {
    let mut k = Kumpulan::default();
    let lh = q.lh();
    let o = p.origin;
    let mut dalam: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let luar = |a: [f64; 2], b: [f64; 2]| (a[0] < -lh && b[0] < -lh) || (a[0] > lh && b[0] > lh);
    for (di, d) in p.dataset.iter().enumerate() {
        if d.pemetaan {
            continue;
        }
        for (hi, h) in d.lubang.iter().enumerate() {
            if !(tp.lubang)(di, hi) {
                continue;
            }
            let mut atas: Option<[f64; 2]> = None;
            let mut cum: Option<Vec<f64>> = None;
            let mut li: Option<usize> = None;
            // deret kadar (`lab`): [awal, akhir, nilai]
            let mut run: Option<([f64; 3], [f64; 3], f64)> = None;
            let tutup = |run: &mut Option<([f64; 3], [f64; 3], f64)>, k: &mut Kumpulan| {
                if let Some((a, b, v)) = run.take() {
                    if v.is_finite() && v > 0.0 {
                        let p = q.proj((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0);
                        if !(p[0].abs() > lh) {
                            k.kadar.push((p, v));
                        }
                    }
                }
            };
            for (s, w) in h.p.windows(2).enumerate() {
                let a = [w[0][0] + o[0], w[0][1] + o[1], w[0][2] + o[2]];
                let b = [w[1][0] + o[0], w[1][1] + o[1], w[1][2] + o[2]];
                let au = match &tp.ue {
                    None => h.au.get(s).copied(),
                    Some(m) => m.get(&h.id).and_then(|v| v.get(s)).copied(),
                }
                .unwrap_or(f64::NAN);
                if q.dist((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0).abs() <= q.t {
                    if dalam.insert(h.id.as_str()) {
                        k.slab.push(h.id.clone());
                    }
                    k.seg3.push((h.id.clone(), s, a, b));
                    match &mut run {
                        Some((_, rb, v)) if *v == au => *rb = b,
                        _ => {
                            tutup(&mut run, &mut k);
                            run = Some((a, b, au));
                        }
                    }
                } else {
                    tutup(&mut run, &mut k);
                }
                let Some((t0, t1)) = klip_slab(q.dist(a[0], a[1], a[2]), q.dist(b[0], b[1], b[2]), q.t) else { continue };
                let pp = |t: f64| q.proj(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t);
                let (mut p0, mut p1) = (pp(t0), pp(t1));
                if luar(p0, p1) {
                    continue;
                }
                let c = cum.get_or_insert_with(|| crate::ekspor::cum_p(&h.p));
                let l = *li.get_or_insert_with(|| {
                    k.id_lubang.push(h.id.clone());
                    k.id_lubang.len() - 1
                });
                k.log.push(SegLog { lubang: l, p0, p1, d0: c[s] + (c[s + 1] - c[s]) * t0, d1: c[s] + (c[s + 1] - c[s]) * t1 });
                if lh.is_finite() && p0[0] != p1[0] {
                    let cl = |p: [f64; 2], o2: [f64; 2]| {
                        let x = p[0].clamp(-lh, lh);
                        [x, p[1] + (o2[1] - p[1]) * (x - p[0]) / (o2[0] - p[0])]
                    };
                    let (a0, a1) = (p0, p1);
                    p0 = cl(a0, a1);
                    p1 = cl(a1, a0);
                }
                k.segs.push((p0, p1, au, h.src == "GC"));
                let top = if q.m == Mode::Vertikal { if p0[1] > p1[1] { p0 } else { p1 } } else { p0 };
                match &mut atas {
                    None => atas = Some(top),
                    Some(l) if q.m == Mode::Vertikal && top[1] > l[1] => *l = top,
                    _ => {}
                }
            }
            tutup(&mut run, &mut k);
            if let Some(a) = atas {
                k.labs.push((h.id.clone(), a));
            }
        }
    }
    for (i, tin) in &tp.permukaan {
        let s = &p.permukaan[*i];
        k.gaya.push(GayaPotong { c: s.jenis.warna_garis(), w: 2.0, dash: None, nm: s.nm.clone() });
        potong_tin(q, tin, k.gaya.len() - 1, &mut k.cuts);
    }
    for &i in &tp.wireframe {
        let w = &p.wireframe[i];
        k.gaya.push(GayaPotong { c: w.warna, w: 1.8, dash: None, nm: w.nm.clone() });
        potong(q, &w.v, &w.t, k.gaya.len() - 1, &mut k.cuts);
    }
    for &i in &tp.struktur {
        let s = &p.lap.struktur[i];
        let dash = if s.usulan { [4.0, 4.0] } else { [8.0, 3.0] };
        k.gaya.push(GayaPotong { c: s.col, w: 1.8, dash: Some(dash), nm: format!("{}{}", if s.usulan { "? " } else { "" }, s.nm) });
        let g = k.gaya.len() - 1;
        match &s.mesh {
            Some((v, t)) => potong(q, v, t, g, &mut k.cuts),
            None => {
                let v: Vec<f64> = s.quad().iter().flatten().copied().collect();
                potong(q, &v, &[0, 1, 2, 0, 2, 3], g, &mut k.cuts);
            }
        }
    }
    // buang gaya yang tidak menghasilkan potongan (legenda kanvas hanya yang terpotong)
    k
}

/// `scNice`: jarak grid yang enak dibaca untuk rentang r
pub fn grid_nice(r: f64) -> f64 {
    let p = 10f64.powf((r / 6.0).log10().floor());
    let m = r / 6.0 / p;
    p * if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn proj_dist_vertikal() {
        let q = Sayatan { e: 100.0, n: 200.0, azd: 90.0, ..Default::default() };
        // azimut 90: garis menuju timur, normal ke selatan
        let p = q.proj(110.0, 200.0, 50.0);
        assert!((p[0] - 10.0).abs() < 1e-9 && p[1] == 50.0);
        assert!((q.dist(100.0, 190.0, 0.0) - 10.0).abs() < 1e-9);
        let w = q.ke_dunia(10.0, 50.0);
        assert!((w[0] - 110.0).abs() < 1e-9 && (w[1] - 200.0).abs() < 1e-9);
    }

    #[test]
    fn potong_segitiga() {
        let q = Sayatan { m: Mode::Level, rl: 5.0, ..Default::default() };
        let v = [0.0, 0.0, 0.0, 10.0, 0.0, 10.0, 0.0, 10.0, 10.0];
        let mut out = Vec::new();
        potong(&q, &v, &[0, 1, 2], 0, &mut out);
        assert_eq!(out.len(), 1);
        let (a, b, _) = out[0];
        assert!((a[0] - 5.0).abs() < 1e-9 && (b[1] - 5.0).abs() < 1e-9);
    }

    #[test]
    fn nama_arah() {
        assert_eq!(arah_nama(270.0), "W");
        assert_eq!(arah_nama(60.6), "ENE");
        assert_eq!(grid_nice(600.0), 100.0);
    }
}

// ---------------- sumber snap "Kontak bor" (`SG`, 0.27.0 / 0.36.0) ----------------

fn tambah_d(d: &mut Vec<f64>, v: f64) {
    let v = (v * 1000.0).round() / 1000.0;
    if !d.contains(&v) {
        d.push(v);
    }
}

/// kontak log geologi kolom `kol`: batas interval tempat nilainya berganti (nilai kosong / '-' dilewati)
pub fn kontak_geo(iv: &[crate::model::Iv], kol: &str) -> Vec<f64> {
    let mut s: Vec<&crate::model::Iv> = iv.iter().collect();
    s.sort_by(|a, b| a.f.partial_cmp(&b.f).unwrap_or(std::cmp::Ordering::Equal));
    let val = |x: &crate::model::Iv| crate::implisit::teks_iv(x, kol);
    let kosong = |v: &str| v.is_empty() || v == "-";
    let mut d = Vec::new();
    for i in 0..s.len() {
        let v = val(s[i]);
        if kosong(&v) {
            continue;
        }
        if i == 0 || val(s[i - 1]) != v || (s[i - 1].t - s[i].f).abs() > 1e-6 {
            tambah_d(&mut d, s[i].f);
        }
        if i + 1 == s.len() || val(s[i + 1]) != v || (s[i + 1].f - s[i].t).abs() > 1e-6 {
            tambah_d(&mut d, s[i].t);
        }
    }
    d
}

/// batas interval ore set komposit aktif (`KM.batas`): baris dengan penanda ore (kolom 2), dipotong di kedalaman `mx`
pub fn kontak_komp(rows: &[crate::komposit::Baris], mx: f64) -> Vec<f64> {
    let mut d = Vec::new();
    for r in rows.iter().filter(|r| r[2] != 0.0) {
        if r[0] >= mx {
            continue;
        }
        tambah_d(&mut d, r[0]);
        tambah_d(&mut d, r[1].min(mx));
    }
    d
}

/// titik kedalaman di lintasan lubang (relatif origin `o`) → penampang; hanya yang di dalam slab & panjang sayatan
pub fn titik_kedalaman(q: &Sayatan, p: &[[f64; 3]], o: [f64; 3], d: &[f64]) -> Vec<[f64; 2]> {
    if p.len() < 2 {
        return vec![];
    }
    let cum = crate::ekspor::cum_p(p);
    let mx = *cum.last().unwrap_or(&0.0);
    let lh = q.lh();
    let mut out = Vec::new();
    for &x in d {
        if x > mx + 1e-9 {
            continue;
        }
        let w = crate::ekspor::pos_at(p, &cum, x);
        let w = [w[0] + o[0], w[1] + o[1], w[2] + o[2]];
        if q.dist(w[0], w[1], w[2]).abs() > q.t {
            continue;
        }
        let a = q.proj(w[0], w[1], w[2]);
        if a[0].abs() > lh {
            continue;
        }
        out.push(a);
    }
    out
}

#[cfg(test)]
mod uji_sumber_snap {
    use super::*;
    use crate::model::Iv;

    fn iv(f: f64, t: f64, v: &str) -> Iv {
        let mut m = serde_json::Map::new();
        m.insert("VT".into(), serde_json::Value::String(v.into()));
        Iv { f, t, v: m }
    }

    #[test]
    fn kontak_geo_batas_nilai_berganti() {
        // tidak urut di berkas; '-' dilewati; celah 12..13 memutus VS1
        let l = vec![iv(10.0, 12.0, "VS1"), iv(0.0, 5.0, "-"), iv(5.0, 10.0, "VS1"), iv(13.0, 15.0, "VS1"), iv(15.0, 20.0, "VS2")];
        assert_eq!(kontak_geo(&l, "VT"), vec![5.0, 12.0, 13.0, 15.0, 20.0]);
        assert!(kontak_geo(&l, "TIDAK").is_empty());
    }

    #[test]
    fn kontak_komp_hanya_ore_dan_dipotong() {
        let r: Vec<crate::komposit::Baris> = vec![[0.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [4.0, 7.5, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0], [9.0, 30.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0], [40.0, 41.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]];
        assert_eq!(kontak_komp(&r, 25.0), vec![4.0, 7.5, 9.0, 25.0]);
    }

    #[test]
    fn titik_kedalaman_di_slab() {
        let q = Sayatan { m: Mode::Vertikal, e: 1000.0, n: 2000.0, azd: 90.0, t: 5.0, ..Default::default() };
        // lubang tegak di E 1010, N 2000, collar RL 300 (relatif origin)
        let o = [1000.0, 2000.0, 0.0];
        let p = vec![[10.0, 0.0, 300.0], [10.0, 0.0, 250.0]];
        assert_eq!(titik_kedalaman(&q, &p, o, &[5.0, 20.0, 60.0]), vec![[10.0, 295.0], [10.0, 280.0]]);
        // di luar slab
        let p2 = vec![[10.0, 9.0, 300.0], [10.0, 9.0, 250.0]];
        assert!(titik_kedalaman(&q, &p2, o, &[5.0]).is_empty());
    }
}

/// hasil `awalHitung` (Studio — setelan awal untuk pemula)
#[derive(Clone, Debug, PartialEq)]
pub struct SetelanAwal {
    /// azimut penampang (tegak lurus jurus)
    pub az: f64,
    pub jurus: f64,
    pub e: f64,
    pub n: f64,
    /// langkah = jarak pagar bor (10–50 m, kelipatan 5)
    pub st: f64,
    pub slab: f64,
    /// jumlah lubang kadar tinggi
    pub nl: usize,
}

/// `awalHitung`: segmen bor (Hole ID, a, b absolut, nilai) ≥ `cut` → arah jurus (PCA titik tengah di peta),
/// pusat, dan jarak pagar bor (median celah proyeksi lubang pada jurus)
pub fn setelan_awal<'a>(seg: impl Iterator<Item = (&'a str, [f64; 3], [f64; 3], f64)>, cut: f64) -> Option<SetelanAwal> {
    let mut p: Vec<[f64; 2]> = Vec::new();
    let mut h: Vec<(&str, [f64; 2])> = Vec::new();
    for (id, a, b, v) in seg {
        if !(v >= cut) || !(v > 0.0) {
            continue;
        }
        let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        p.push(m);
        if !h.iter().any(|x| x.0 == id) {
            h.push((id, m));
        }
    }
    if p.len() < 4 || h.len() < 2 {
        return None;
    }
    let nf = p.len() as f64;
    let (mx, my) = p.iter().fold((0.0, 0.0), |q, r| (q.0 + r[0], q.1 + r[1]));
    let (mx, my) = (mx / nf, my / nf);
    let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
    for r in &p {
        let (dx, dy) = (r[0] - mx, r[1] - my);
        a += dx * dx;
        b += dx * dy;
        c += dy * dy;
    }
    let th = 0.5 * (2.0 * b).atan2(a - c);
    let u = [th.cos(), th.sin()];
    let jurus = ((u[0].atan2(u[1]).to_degrees() % 180.0) + 180.0) % 180.0;
    let az = ((jurus + 90.0) % 180.0).round();
    let mut pr: Vec<f64> = h.iter().map(|x| (x.1[0] - mx) * u[0] + (x.1[1] - my) * u[1]).collect();
    pr.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let mut gp: Vec<f64> = pr.windows(2).map(|w| w[1] - w[0]).filter(|d| *d > 4.0).collect();
    gp.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let st = if gp.is_empty() { 20.0 } else { gp[gp.len() / 2] };
    let r5 = (st / 5.0).round() * 5.0;
    let st = (if r5 == 0.0 || r5.is_nan() { 20.0 } else { r5 }).clamp(10.0, 50.0);
    Some(SetelanAwal { az, jurus: jurus.round(), e: mx.round(), n: my.round(), st, slab: st / 2.0, nl: h.len() })
}

#[cfg(test)]
mod uji_setelan_awal {
    use super::*;

    #[test]
    fn jurus_dan_pagar_bor() {
        // vein berjurus 030°: lubang tegak tiap 25 m sepanjang jurus, kadar tinggi di kedalaman 40–50 m
        let (s, c) = (30f64.to_radians().sin(), 30f64.to_radians().cos());
        let mut seg = Vec::new();
        let ids: Vec<String> = (0..6).map(|i| format!("H{i}")).collect();
        for (i, id) in ids.iter().enumerate() {
            let (e, n) = (5000.0 + s * 25.0 * i as f64, 8000.0 + c * 25.0 * i as f64);
            for d in 0..10 {
                let z = 300.0 - 40.0 - d as f64;
                seg.push((id.as_str(), [e, n, z], [e, n, z - 1.0], 2.0));
            }
            // kadar rendah dilewati
            seg.push((id.as_str(), [e + 100.0, n, 0.0], [e + 100.0, n, -1.0], 0.1));
        }
        let r = setelan_awal(seg.iter().copied(), 0.5).unwrap();
        assert_eq!(r.jurus, 30.0);
        assert_eq!(r.az, 120.0);
        assert_eq!(r.st, 25.0);
        assert_eq!(r.slab, 12.5);
        assert_eq!(r.nl, 6);
        assert_eq!((r.e, r.n), ((5000.0 + s * 62.5).round(), (8000.0 + c * 62.5).round()));
        // terlalu sedikit data
        assert!(setelan_awal(seg.iter().take(3).copied(), 0.5).is_none());
    }
}

#[cfg(test)]
mod uji_klip {
    use super::*;
    fn lolos(k: &[[f32; 4]], p: [f32; 3]) -> bool {
        k.iter().all(|b| b[0] * p[0] + b[1] * p[1] + b[2] * p[2] + b[3] >= 0.0)
    }
    #[test]
    fn slab_vertikal_dan_level() {
        let o = [500_000.0, 9_100_000.0, 100.0];
        // garis az 90 (barat–timur) di N = 9 100 050, tebal ±5 → tampil hanya |N − 9 100 050| ≤ 5
        let q = Sayatan { e: 500_010.0, n: 9_100_050.0, azd: 90.0, t: 5.0, ..Default::default() };
        let k = q.klip(o);
        assert_eq!(k.len(), 2);
        assert!(lolos(&k, [123.0, 50.0, 7.0]));
        assert!(lolos(&k, [-900.0, 54.9, -50.0]));
        assert!(!lolos(&k, [0.0, 56.0, 0.0]));
        assert!(!lolos(&k, [0.0, 44.0, 0.0]));
        // geser +10 (normal az 90 = (0, −1)) → slab pindah ke N = 9 100 040
        let g = Sayatan { off: 10.0, ..q.clone() };
        assert!(lolos(&g.klip(o), [0.0, 40.0, 0.0]) && !lolos(&g.klip(o), [0.0, 50.0, 0.0]));
        // panjang 40 → |E − 500 010| ≤ 20
        let p = Sayatan { len: 40.0, ..q.clone() };
        let kp = p.klip(o);
        assert_eq!(kp.len(), 4);
        assert!(lolos(&kp, [29.0, 50.0, 0.0]) && !lolos(&kp, [31.0, 50.0, 0.0]) && !lolos(&kp, [-11.0, 50.0, 0.0]));
        // level RL 120 ± 2 → z lokal 18..22
        let l = Sayatan { m: Mode::Level, rl: 120.0, t: 2.0, ..Default::default() };
        let kl = l.klip(o);
        assert!(lolos(&kl, [1e4, -1e4, 20.0]) && lolos(&kl, [0.0, 0.0, 18.0]) && !lolos(&kl, [0.0, 0.0, 17.0]) && !lolos(&kl, [0.0, 0.0, 23.0]));
    }

    #[test]
    fn tarik_garis_jadi_penampang() {
        let mut q = Sayatan { off: 7.0, m: Mode::Level, ..Default::default() };
        assert!(!q.dari_tarik([10.0, 10.0], [10.5, 10.5]));
        assert_eq!(q.m, Mode::Level);
        assert!(q.dari_tarik([100.0, 200.0], [100.0, 300.0]));
        assert_eq!((q.m, q.azd, q.e, q.n, q.off, q.len), (Mode::Vertikal, 0.0, 100.0, 250.0, 0.0, 100.0));
        assert!(q.dari_tarik([0.0, 0.0], [-30.0, -40.0]));
        assert_eq!((q.azd, q.len), (216.9, 50.0));
    }
}
