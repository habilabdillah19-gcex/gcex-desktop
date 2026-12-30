//! Kunci tanggal-shift, laporan harian / periode, dan tampalan dengan poligon terkunci (`amkunci.js`).
//!
//! Poligon yang laporannya sudah keluar dibekukan: tidak dihitung ulang, tidak bisa diedit, sampai kuncinya dibuka.
use super::register::{Info, Konteks};
use super::{AsMined, Kunci, Poligon};
use crate::ekspor;
use crate::js::{banding_lokal, to_fixed};
use crate::poligon::{P2, batas};
use crate::tin::js_hypot;
use crate::tonase::rl_nama;
use crate::waktu;
use chrono::{Datelike, Days, NaiveDate};
use indexmap::IndexMap;
use serde_json::json;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Periode {
    #[default]
    Harian,
    /// Senin–Minggu
    Mingguan,
    Bulanan,
    Rentang,
}
impl Periode {
    pub const SEMUA: [(Periode, &str); 4] = [(Periode::Harian, "Harian"), (Periode::Mingguan, "Mingguan (Sen–Min)"), (Periode::Bulanan, "Bulanan"), (Periode::Rentang, "Rentang tanggal")];
}
/// Cakupan register: tanggal kosong = semua (dan tidak mengunci). Shift kosong = DS + NS.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Saring {
    pub periode: Periode,
    pub tanggal: String,
    pub sampai: String,
    pub shift: String,
}
fn iso(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}
impl Saring {
    /// `AMK.range`
    pub fn rentang(&self) -> Option<[String; 2]> {
        let d = NaiveDate::parse_from_str(&self.tanggal, "%Y-%m-%d").ok()?;
        Some(match self.periode {
            Periode::Harian => [self.tanggal.clone(), self.tanggal.clone()],
            Periode::Mingguan => {
                let a = d - Days::new(d.weekday().num_days_from_monday() as u64);
                [iso(a), iso(a + Days::new(6))]
            }
            Periode::Bulanan => {
                let a = d.with_day(1).unwrap();
                [iso(a), iso(a + chrono::Months::new(1) - Days::new(1))]
            }
            Periode::Rentang => [self.tanggal.clone(), if self.sampai > self.tanggal { &self.sampai } else { &self.tanggal }.clone()],
        })
    }
    pub(crate) fn kena(&self, r: &[String; 2], x: &Poligon) -> bool {
        x.tanggal >= r[0] && x.tanggal <= r[1] && (self.shift.is_empty() || x.shift == self.shift)
    }
}

impl<'a> Konteks<'a> {
    /// `AMK.rows`: poligon aktif di dalam cakupan, termasuk yang belum dihitung
    pub fn laporan(&self, s: &Saring) -> Vec<Info<'a>> {
        let Some(r) = s.rentang() else { return vec![] };
        let mut l: Vec<Info> = self.semua().into_iter().filter(|i| i.x.aktif && s.kena(&r, i.x)).collect();
        l.sort_by(|a, b| {
            a.x.tanggal.cmp(&b.x.tanggal).then_with(|| a.x.shift.cmp(&b.x.shift)).then_with(|| b.x.b[0].total_cmp(&a.x.b[0])).then_with(|| banding_lokal(&a.kode, &b.kode))
        });
        l
    }
    /// `AMK.tsv`: untuk ditempel; baris pertama judul
    pub fn laporan_tabel(&self, s: &Saring) -> Vec<Vec<String>> {
        let l = self.laporan(s);
        let el = elemen_dari(&l);
        let mut o = vec![["Tanggal", "Shift", "Kode", "Flitch", "Ore", "Tujuan", "BCM", "Ton"].iter().map(|t| t.to_string()).chain(el.iter().cloned()).chain(["Status".into()]).collect()];
        o.extend(l.iter().map(|i| {
            let (x, ada) = (i.x, i.st().is_some());
            let q = |v: f64| if ada { to_fixed(v, 1) } else { String::new() };
            let mut r = vec![x.tanggal.clone(), x.shift.clone(), i.kode.clone(), format!("{}-{}", rl_nama(x.b[0]), rl_nama(x.b[1])), i.ore.clone(), i.tujuan.clone(), q(i.bcm), q(i.ton)];
            r.extend(el.iter().map(|e| i.el(e)).map(|v| if v.is_finite() { to_fixed(v, 3) } else { String::new() }));
            r.push(status(i));
            r
        }));
        o
    }
    /// `AMK.csv`
    pub fn laporan_csv(&self, s: &Saring) -> ekspor::Hasil {
        let q = |v: &String| if v.contains([';', '"', '\n']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.clone() };
        let t: Vec<String> = self.laporan_tabel(s).iter().map(|r| r.iter().map(q).collect::<Vec<_>>().join(";")).collect();
        let sh = if s.shift.is_empty() { String::new() } else { format!("_{}", s.shift) };
        (format!("Report_AsMined_{}{sh}.csv", if s.tanggal.is_empty() { "tanggal" } else { &s.tanggal }), format!("\u{feff}{}\r\n", t.join("\r\n")).into_bytes())
    }
}
pub fn status(i: &Info) -> String {
    let s = if i.terkunci {
        "TERKUNCI"
    } else if i.st().is_none() {
        "BELUM DIHITUNG"
    } else if i.susulan {
        "ditambah setelah dikunci"
    } else {
        "belum dikunci"
    };
    format!("{s}{}", if i.nominal() { " | LANTAI NOMINAL (titik pick-up < 3)" } else { "" })
}
/// elemen semua poligon, urut kemunculan
pub fn elemen_dari(l: &[Info]) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    for e in l.iter().flat_map(|i| i.elemen()) {
        if !o.contains(e) {
            o.push(e.clone());
        }
    }
    o
}
/// Jumlah laporan: ton, BCM, kadar rata-rata per elemen
pub fn jumlah(l: &[Info], el: &[String]) -> (f64, f64, Vec<f64>) {
    let h: Vec<&Info> = l.iter().filter(|i| i.st().is_some()).collect();
    let rata = |e: &String| {
        let (s, w) = h.iter().map(|i| (i.el(e), i.ton)).filter(|q| q.0.is_finite()).fold((0.0, 0.0), |a, q| (a.0 + q.0 * q.1, a.1 + q.1));
        if w != 0.0 { s / w } else { f64::NAN }
    };
    (h.iter().fold(0.0, |a, i| a + i.ton), h.iter().fold(0.0, |a, i| a + i.bcm), el.iter().map(rata).collect())
}

impl AsMined {
    /// `AMK.lockRows`: `l` = tanggal-shift, id, dan tonase poligon yang laporannya baru keluar. Hasil: banyaknya yang baru terkunci.
    pub fn kunci_laporan(&mut self, s: &Saring, l: &[(String, String, f64)], lewat: &str, ms: i64) -> usize {
        if s.tanggal.is_empty() || s.periode != Periode::Harian {
            return 0;
        }
        let mut n = 0;
        let mut g: IndexMap<&str, Vec<&(String, String, f64)>> = IndexMap::new();
        l.iter().for_each(|q| g.entry(&q.0).or_default().push(q));
        for (k, l) in g {
            let mut o = self.data.kunci.get(k).cloned().unwrap_or_default();
            let n0 = o.ids.len();
            for q in l {
                if !o.ids.contains(&q.1) {
                    o.ids.push(q.1.clone());
                    o.ton += q.2;
                }
            }
            if o.ids.len() > n0 {
                n += o.ids.len() - n0;
                self.data.kunci.insert(k.into(), Kunci { waktu: waktu::iso(ms), n: o.ids.len(), lewat: lewat.into(), ..o });
            }
        }
        n
    }
    /// Pasang hasil `Konteks::perlu_beku`
    pub fn bekukan(&mut self, l: Vec<(String, super::Beku)>) {
        for (id, b) in l {
            if let Some(x) = self.data.poligon.iter_mut().find(|x| x.id == id) {
                x.beku = Some(b);
            }
        }
    }
    /// `AMK.unlock`, dicatat di riwayat
    pub fn buka_kunci(&mut self, k: &str, ms: i64) -> bool {
        let Some(r) = self.data.kunci.shift_remove(k) else { return false };
        self.data.poligon.iter_mut().filter(|x| r.ids.contains(&x.id)).for_each(|x| x.beku = None);
        self.data.riwayat_kunci.push(json!({"k": k, "kunci": r.waktu, "buka": waktu::iso(ms), "n": r.n, "ton": crate::js::nilai(r.ton)}));
        true
    }
    /// `AMK.cekTampal`: poligon terkunci yang bertampalan dengan poligon `i`, beserta luas tampalannya
    pub fn tampalan(&self, i: usize) -> Vec<(usize, f64)> {
        let x = &self.data.poligon[i];
        if self.data.terkunci(x) {
            return vec![];
        }
        let batas = f64::max(0.5, 0.002 * sepatu(&x.titik).abs());
        let l = self.data.poligon.iter().enumerate().filter(|(k, q)| *k != i && q.di_flitch(x.b) && self.data.terkunci(q));
        l.map(|(k, q)| (k, tampal(&x.titik, &q.titik))).filter(|q| q.1 > batas).collect()
    }
    /// Kurangi poligon `i` dengan poligon-poligon terkunci. Bagian terbesar tetap di poligon itu, sisanya menjadi poligon baru.
    /// `None` = bentuknya akan berlubang atau rumit; `Some(0)` = seluruhnya di dalam poligon terkunci, jadi dihapus.
    pub fn kurangi(&mut self, i: usize, oleh: &[usize], id: &mut dyn FnMut() -> String) -> Option<usize> {
        let mut p = vec![self.data.poligon[i].titik.clone()];
        for &k in oleh {
            let b = &self.data.poligon[k].titik;
            p = p.iter().map(|a| selisih(a, b)).collect::<Option<Vec<_>>>()?.concat();
        }
        p.retain(|l| sepatu(l) > 0.5);
        p.sort_by(|a, b| sepatu(b).total_cmp(&sepatu(a)));
        if p.is_empty() {
            self.data.poligon.remove(i);
            return Some(0);
        }
        let n = p.len();
        let mut p = p.into_iter();
        let x = &mut self.data.poligon[i];
        x.titik = p.next().unwrap();
        x.st = None;
        x.tampal.clear();
        let asal = x.clone();
        for (k, titik) in p.enumerate() {
            let nama = format!("{}_{}", if asal.nama.is_empty() { "P" } else { &asal.nama }, char::from_u32(98 + k as u32).unwrap_or('z'));
            self.data.poligon.push(Poligon { id: id(), nama, titik, ..asal.clone() });
        }
        Some(n)
    }
}

// ---------------------------------------------------------------- geometri
/// luas bertanda; positif = berlawanan jarum jam
fn sepatu(p: &[P2]) -> f64 {
    (0..p.len()).fold(0.0, |a, i| a + p[i][0] * p[(i + 1) % p.len()][1] - p[(i + 1) % p.len()][0] * p[i][1]) / 2.0
}
fn di_dalam(p: &[P2], x: f64, y: f64) -> bool {
    let mut c = false;
    let mut j = p.len() - 1;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}
/// `AMK.overlap`: luas A ∩ B dari 160 × 160 titik contoh
pub fn tampal(a: &[P2], b: &[P2]) -> f64 {
    let (p, q) = (batas(a), batas(b));
    let (x0, x1, y0, y1) = (p[0].max(q[0]), p[1].min(q[1]), p[2].max(q[2]), p[3].min(q[3]));
    if x1 <= x0 || y1 <= y0 {
        return 0.0;
    }
    let (dx, dy) = ((x1 - x0) / 160.0, (y1 - y0) / 160.0);
    let mut k = 0;
    for i in 0..160 {
        for j in 0..160 {
            let (x, y) = (x0 + (i as f64 + 0.5) * dx, y0 + (j as f64 + 0.5) * dy);
            k += (di_dalam(a, x, y) && di_dalam(b, x, y)) as usize;
        }
    }
    k as f64 * dx * dy
}
fn jarak(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
    js_hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy)
}
type Ruas = [P2; 2];
/// ruas-ruas `a` dipotong di setiap perpotongan dengan `b`
fn potong(a: &[P2], b: &[P2]) -> Vec<Ruas> {
    let mut o = vec![];
    for i in 0..a.len() {
        let (p, q) = (a[i], a[(i + 1) % a.len()]);
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let l2 = dx * dx + dy * dy;
        if l2 < 1e-12 {
            continue;
        }
        let mut t = vec![0.0, 1.0];
        for j in 0..b.len() {
            let (c, d) = (b[j], b[(j + 1) % b.len()]);
            if jarak(c, p, q) <= 1e-6 {
                t.push(((c[0] - p[0]) * dx + (c[1] - p[1]) * dy) / l2);
            }
            let (ex, ey) = (d[0] - c[0], d[1] - c[1]);
            let den = dx * ey - dy * ex;
            if den.abs() > 1e-12 {
                let s = ((c[0] - p[0]) * ey - (c[1] - p[1]) * ex) / den;
                let u = ((c[0] - p[0]) * dy - (c[1] - p[1]) * dx) / den;
                if s > 1e-9 && s < 1.0 - 1e-9 && u > -1e-9 && u < 1.0 + 1e-9 {
                    t.push(s);
                }
            }
        }
        t.retain(|t| (0.0..=1.0).contains(t));
        t.sort_by(f64::total_cmp);
        for k in 1..t.len() {
            if t[k] - t[k - 1] >= 1e-9 {
                o.push([t[k - 1], t[k]].map(|t| [p[0] + dx * t, p[1] + dy * t]));
            }
        }
    }
    o
}
/// 1 = di dalam, 0 = di luar, 2 = di sisi yang searah, -2 = di sisi berlawanan
fn letak(s: Ruas, p: &[P2]) -> i32 {
    let m = [(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0];
    for j in 0..p.len() {
        let (c, d) = (p[j], p[(j + 1) % p.len()]);
        if jarak(m, c, d) <= 1e-5 {
            return if (s[1][0] - s[0][0]) * (d[0] - c[0]) + (s[1][1] - s[0][1]) * (d[1] - c[1]) >= 0.0 { 2 } else { -2 };
        }
    }
    di_dalam(p, m[0], m[1]) as i32
}
/// `AMK.diff`: A − B. `None` = tidak bisa dirangkai (B di dalam A menjadi lubang), diperiksa dengan luas.
pub fn selisih(a: &[P2], b: &[P2]) -> Option<Vec<Vec<P2>>> {
    let searah = |p: &[P2]| if sepatu(p) < 0.0 { p.iter().rev().copied().collect() } else { p.to_vec() };
    let (a, b): (Vec<P2>, Vec<P2>) = (searah(a), searah(b));
    let mut s: Vec<Ruas> = potong(&a, &b).into_iter().filter(|s| matches!(letak(*s, &b), 0 | -2)).collect();
    s.extend(potong(&b, &a).into_iter().filter(|s| letak(*s, &a) == 1).map(|s| [s[1], s[0]]));
    if s.len() < 3 {
        return if s.is_empty() { Some(vec![]) } else { None };
    }
    let kunci = |q: P2| format!("{},{}", to_fixed(q[0], 4), to_fixed(q[1], 4));
    let mut dari = HashMap::<String, Vec<usize>>::new();
    s.iter().enumerate().for_each(|(i, q)| dari.entry(kunci(q[0])).or_default().push(i));
    let mut pakai = vec![false; s.len()];
    let mut o = vec![];
    for i in 0..s.len() {
        if pakai[i] {
            continue;
        }
        let (mut l, mut kini, k0) = (vec![], i, kunci(s[i][0]));
        loop {
            pakai[kini] = true;
            l.push(s[kini][0]);
            let k = kunci(s[kini][1]);
            if k == k0 {
                o.push(l);
                break;
            }
            let c = s[kini];
            let (bx, by) = (c[1][0] - c[0][0], c[1][1] - c[0][1]);
            // di persimpangan: belokan paling kanan
            let sudut = |j: usize| {
                let (cx, cy) = (s[j][1][0] - s[j][0][0], s[j][1][1] - s[j][0][1]);
                crate::jsmath::atan2(bx * cy - by * cx, bx * cx + by * cy)
            };
            let Some(j) = dari.get(&k).into_iter().flatten().copied().filter(|&j| !pakai[j]).min_by(|&a, &b| sudut(a).total_cmp(&sudut(b))) else { break };
            kini = j;
        }
    }
    o.retain(|l: &Vec<P2>| l.len() >= 3 && sepatu(l) > 1e-6);
    let la = sepatu(&a).abs();
    let jum = o.iter().fold(0.0, |s, l| s + sepatu(l));
    ((jum - (la - tampal(&a, &b))).abs() <= 0.02 * la + 0.5).then_some(o)
}
