//! NPV & sensitivitas (port `npvFaktor` / `npvAlir` / `npvBench` / `hitungNPV` / `hitungSensitivitas` + `eksporRingkas`).
use crate::ekspor::fmt_fixed;
use crate::optim::Shell;

#[derive(Debug, Clone, Copy)]
pub struct NpvPar { pub kap_tambang: f64, pub kap_proses: f64, pub diskon: f64, pub modal: f64 }
impl Default for NpvPar { fn default() -> Self { NpvPar { kap_tambang: 3e6, kap_proses: 6e5, diskon: 8.0, modal: 0.0 } } }

/// Pengali sensitivitas: harga, biaya proses, biaya tambang.
#[derive(Debug, Clone, Copy)]
pub struct Faktor { pub h: f64, pub cp: f64, pub ct: f64 }
pub const NETRAL: Faktor = Faktor { h: 1.0, cp: 1.0, ct: 1.0 };

#[derive(Debug, Clone, Copy)]
pub struct Bench { pub tot: f64, pub ore: f64, pub v: f64 }

#[derive(Debug, Clone, Default)]
pub struct Alir { pub npv: f64, pub tahun: f64, pub total: f64, pub tahunan: Vec<f64> }

#[derive(Debug, Clone, Default)]
pub struct NpvShell { pub terbaik: f64, pub terburuk: f64, pub tahun: f64, pub tahunan: Vec<f64>, pub total: f64 }

pub fn npv_faktor(t0: f64, t1: f64, r: f64) -> f64 {
    if r > 0.0 { ((1.0 + r).powf(-t0) - (1.0 + r).powf(-t1)) / ((t1 - t0) * (1.0 + r).ln()) } else { 1.0 }
}

pub fn npv_alir(l: &[Bench], q: &NpvPar) -> Alir {
    let (r, rr, p) = (q.diskon / 100.0, q.kap_tambang, q.kap_proses);
    let (mut t, mut npv, mut total) = (0.0f64, -q.modal, -q.modal);
    let mut tahunan: Vec<f64> = Vec::new();
    for x in l {
        if !(x.tot > 0.0) { continue; }
        let d = (if rr > 0.0 { x.tot / rr } else { 0.0 }).max(if p > 0.0 { x.ore / p } else { 0.0 });
        if !(d > 0.0) { continue; }
        let t1 = t + d;
        npv += x.v * npv_faktor(t, t1, r);
        total += x.v;
        let mut a = t;
        while a < t1 - 1e-12 {
            let y = (a + 1e-12).floor();
            let b = t1.min(y + 1.0);
            let yi = y as usize;
            if tahunan.len() <= yi { tahunan.resize(yi + 1, 0.0); }
            tahunan[yi] += x.v * (b - a) / d;
            a = b;
        }
        t = t1;
    }
    Alir { npv, tahun: t, total, tahunan }
}

/// Bench dari atas ke bawah (k = nz-1 .. 0); `sebelum` = bangku shell dalam (inkremen).
pub fn npv_bench(b: &crate::optim::Bangku, sebelum: Option<&crate::optim::Bangku>, f: Faktor, nz: usize) -> Vec<Bench> {
    let mut l = Vec::with_capacity(nz);
    for k in (0..nz).rev() {
        let g = |a: &[f64], s: Option<&[f64]>| a[k] - s.map_or(0.0, |s| s[k]);
        let (tot, ore) = (g(&b.tot, sebelum.map(|s| &s.tot[..])), g(&b.ore, sebelum.map(|s| &s.ore[..])));
        let (rv, pc, tb) = (g(&b.rv, sebelum.map(|s| &s.rv[..])), g(&b.pc, sebelum.map(|s| &s.pc[..])), g(&b.tb, sebelum.map(|s| &s.tb[..])));
        l.push(Bench { tot, ore, v: rv * f.h - pc * f.cp - tb * f.ct });
    }
    l
}

pub fn hitung_npv(shell: &[Shell], bersarang: bool, q: &NpvPar, f: Faktor) -> Option<Vec<NpvShell>> {
    if shell.is_empty() || shell.iter().any(|s| s.bangku.tot.is_empty()) { return None; }
    let nz = shell[0].bangku.tot.len();
    Some(shell.iter().enumerate().map(|(i, s)| {
        let buruk = npv_alir(&npv_bench(&s.bangku, None, f, nz), q);
        let baik = if bersarang && i > 0 {
            let mut l = Vec::new();
            for j in 0..=i { l.extend(npv_bench(&shell[j].bangku, if j > 0 { Some(&shell[j - 1].bangku) } else { None }, f, nz)); }
            npv_alir(&l, q)
        } else { buruk.clone() };
        NpvShell { terbaik: baik.npv, terburuk: buruk.npv, tahun: buruk.tahun, tahunan: baik.tahunan, total: buruk.total }
    }).collect())
}

pub const SENS_D: [f64; 7] = [-0.3, -0.2, -0.1, 0.0, 0.1, 0.2, 0.3];
pub const SENS_ID: [&str; 5] = ["harga", "proses", "tambang", "diskon", "kapasitas"];

#[derive(Debug, Clone)]
pub struct Sensitivitas { pub shell: usize, pub terbaik: bool, pub dasar: f64, pub garis: Vec<(&'static str, Vec<f64>)> }

/// `pilih` < 0 -> shell terakhir. `terbaik` = kasus (true: terbaik, false: terburuk).
pub fn hitung_sensitivitas(shell: &[Shell], bersarang: bool, q: &NpvPar, pilih: i64, terbaik: bool) -> Option<Sensitivitas> {
    if shell.is_empty() { return None; }
    let i = if pilih >= 0 { pilih as usize } else { shell.len() - 1 };
    let ambil = |n: &NpvShell| if terbaik { n.terbaik } else { n.terburuk };
    let dasar = ambil(&hitung_npv(shell, bersarang, q, NETRAL)?[i]);
    let mut garis = Vec::new();
    for id in SENS_ID {
        let mut v = Vec::new();
        for d in SENS_D {
            let (mut f, mut qq) = (NETRAL, *q);
            match id {
                "harga" => f.h = 1.0 + d,
                "proses" => f.cp = 1.0 + d,
                "tambang" => f.ct = 1.0 + d,
                "diskon" => qq.diskon = q.diskon * (1.0 + d),
                _ => { qq.kap_tambang = q.kap_tambang * (1.0 + d); qq.kap_proses = q.kap_proses * (1.0 + d); }
            }
            v.push(ambil(&hitung_npv(shell, bersarang, &qq, f)?[i]));
        }
        garis.push((id, v));
    }
    Some(Sensitivitas { shell: i, terbaik, dasar, garis })
}

/// CSV ringkasan shell (`eksporRingkas`). `per_gram` = gram per satuan harga.
pub fn ekspor_ringkas(shell: &[Shell], per_gram: f64, npv: Option<&[NpvShell]>) -> String {
    let mut s = String::from("shell,harga,total_t,ore_t,kadar,logam,limbah_t,limbah_bcm,sr,nilai_usd,nilai_harga_dasar_usd,npv_terbaik_usd,npv_terburuk_usd,umur_tahun\n");
    for (i, x) in shell.iter().enumerate() {
        let t = &x.st;
        let n = npv.and_then(|v| v.get(i));
        s += &format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n", x.label, fmt_js(x.harga), fmt_fixed(t.tot, 0), fmt_fixed(t.ore, 0), fmt_fixed(t.kadar, 3), fmt_fixed(t.logam_gram / per_gram, 1),
            fmt_fixed(t.limbah, 0), fmt_fixed(t.limbah_bcm, 0), fmt_fixed(t.sr, 2), fmt_fixed(t.nilai, 0), fmt_fixed(t.nilai_dasar, 0),
            n.map_or(String::new(), |n| fmt_fixed(n.terbaik, 0)), n.map_or(String::new(), |n| fmt_fixed(n.terburuk, 0)), n.map_or(String::new(), |n| fmt_fixed(n.tahun, 2)));
    }
    s
}

/// Angka ke teks ala JS (`String(x)`): bilangan bulat tanpa ".0", selain itu bentuk terpendek yang bolak-balik.
fn fmt_js(v: f64) -> String { if v.fract() == 0.0 && v.abs() < 1e21 { format!("{}", v as i64) } else { format!("{v}") } }
