//! PDF as-mined di luar peta: ringkasan register (`amLySummary`) dan report rekonsiliasi (`amPdf`, `elAmPage`).
use super::register::{Info, Konteks, Rekap, cara_teks, f};
use crate::ekspor::{self, aman};
use crate::js::{angka, ribuan, to_fixed};
use crate::lembar::{BINGKAI, HITAM, Huruf, KERTAS, Lembar, Op, PUTIH, Sambung, Tata, Unsur, Warna, garis, isi, kepala, pdf, tanda, teks, urut_kunci, w};
use crate::satuan::{el_f, el_met, el_met_f, el_met_u};
use crate::tonase::{fmt, rl_nama};
use crate::waktu;
use indexmap::IndexMap;

const ABU: Warna = w(0x555555);
const LATAR: Warna = w(0xe8edf5);
const PEMISAH: Warna = w(0xd5dbe3);

/// `elAgg` untuk poligon: beratnya tonase poligon
#[derive(Default)]
struct Agg {
    n: usize,
    t: f64,
    s: IndexMap<String, [f64; 2]>,
}
impl Agg {
    fn tambah(&mut self, el: &[(String, f64)], t: f64) {
        self.n += 1;
        self.t += t;
        for (a, g) in el.iter().filter(|e| e.1.is_finite() && t > 0.0) {
            let q = self.s.entry(a.clone()).or_default();
            *q = [q[0] + g * t, q[1] + t];
        }
    }
    fn kadar(&self, a: &str) -> f64 {
        self.s.get(a).map_or(f64::NAN, |q| q[0] / q[1])
    }
    fn berat(&self, a: &str) -> f64 {
        self.s.get(a).map_or(f64::NAN, |q| q[1])
    }
}
/// Nama file layout PDF (`amLyName`)
pub fn nama_layout(k: &Konteks, semua: bool, b: [f64; 2]) -> String {
    let p = &k.am.par.periode;
    let z = if k.am.reg.pit.is_empty() { k.zona_nama() } else { k.am.reg.pit.clone() };
    let fl = if semua { "semua".into() } else { format!("{}-{}", rl_nama(b[0]), rl_nama(b[1])) };
    format!("AsMined_Layout_{}_{fl}{}.pdf", aman(&z), if p.is_empty() { String::new() } else { format!("_{}", aman(p)) })
}
/// `amLySummary`
pub(crate) fn ringkasan(k: &Konteks, t: &Tata, l: &[&Info]) -> Vec<Lembar> {
    use Huruf::*;
    let (r, u, attr) = (&k.am.reg, k.u.satuan(), &k.am.par.attr);
    let ps = KERTAS.iter().find(|q| q.0 == t.kertas).map_or(KERTAS[0].1, |q| q.1);
    let (lw, lh) = (ps[0].max(ps[1]), ps[0].min(ps[1]));
    let sc = lw / 297.0;
    let mut o: Vec<Unsur> = vec![];
    macro_rules! tx {
        ($x:expr, $y:expr, $s:expr, $t:expr, $f:expr, $c:expr) => {
            o.push(teks($x * sc, $y, $s, $t, $c, $f).into())
        };
        (di $h:expr; $x:expr, $y:expr, $s:expr, $t:expr, $f:expr, $c:expr) => {
            $h.o.push(teks($x * sc, $y, $s, $t, $c, $f).into())
        };
    }
    let p = &k.am.par.periode;
    let imbuh = if p.is_empty() { String::new() } else { format!(" - {p}") };
    tx!(15.0, lh - 15.0, 5.0, format!("Register poligon as-mined{imbuh}"), Tebal, HITAM);
    let pt = if t.perusahaan.is_empty() { String::new() } else { format!("{}  |  ", t.perusahaan) };
    tx!(15.0, lh - 20.5, 2.8, format!("{pt}Zona {}  |  model {}  |  {}", k.zona_nama(), k.nama_model(), waktu::lembar(k.jam)), Biasa, w(0x444444));
    let el = k.elemen_ringkasan();
    let n = el.len();
    let ew = if n > 5 { 11.0 } else { 13.0 };
    let kw = 40f64.max(62.0 - 0f64.max(n as f64 * ew - 65.0));
    let fs = if n > 5 { 2.1 } else { 2.4 };
    let mut x = 13.0;
    let mut kol: Vec<(f64, String)> = vec![];
    let tetap = [("No", 7.0), ("Kode poligon", kw), ("Ore", 13.0), ("Tujuan", 18.0), ("Luas m2", 17.0), ("BCM", 16.0), ("Dens", 12.0), ("Ton", 17.0)];
    for (j, l) in tetap.iter().map(|q| (q.0.to_string(), q.1)).chain(el.iter().map(|a| (a.clone(), ew))).chain([("Model t".into(), 18.0), (format!("Model {attr}"), 18.0), ("Shift".into(), 12.0)]) {
        kol.push((x, j));
        x += l;
    }
    let y = lh - 24.0 - 8.0;
    o.push(isi([11.0 * sc, y - 1.8, lw - 22.0 * sc, 6.0], LATAR).into());
    for (x, j) in &kol {
        tx!(*x, y, fs + 0.1, j.clone(), Tebal, HITAM);
    }
    let awal = std::mem::take(&mut o);
    tx!(15.0, 13.5, 2.1, format!("Metode tonase: {}  |  {}", cara_teks(k.s.surpac), k.sg_teks()), Tebal, BINGKAI);
    tx!(15.0, 10.0, 2.1, format!("Ton & BCM = jumlah sub-blok di dalam poligon (atau BCM x densitas override). {attr} = as-mined (model GC + koreksi channel / bor GC); elemen lain dari model GC pada sub-blok yang sama (rata-rata tertimbang ton)."), Biasa, ABU);
    tx!(15.0, 7.0, 2.1, format!("Model t & {attr} = model resmi sebelum koreksi (F1). Kode ore = kelas + OX / TR / SF (TR bila SxS >= {}, SF bila SxS > {}).", angka(r.batas_transisi.unwrap_or(r.batas_sulfida)), angka(r.batas_sulfida)), Biasa, ABU);
    let mut h = Sambung::baru([lw, lh], awal, o, y);
    let kadar = |i: &Info, a: &str| {
        if a == attr {
            i.ga
        } else if i.st().is_some_and(|s| s.n > 0 && s.el.contains_key(a)) {
            i.el(a)
        } else if a == r.ag {
            i.ag
        } else if a == r.sulfida {
            i.sx
        } else {
            f64::NAN
        }
    };
    let (mut tot, mut tujuan) = (Agg::default(), IndexMap::<String, Agg>::new());
    let (mut luas, mut bcm, mut tm, mut mm) = (0.0, 0.0, 0.0, 0.0);
    for (n, i) in l.iter().enumerate() {
        let y = h.turun(5.6, 16.0);
        let v: Vec<(String, f64)> = el.iter().map(|a| (a.clone(), kadar(i, a))).collect();
        tot.tambah(&v, i.ton);
        luas += i.luas;
        bcm += i.bcm;
        tm += i.ton_model;
        if i.go.is_finite() {
            mm += i.go * i.ton_model;
        }
        let d = [&i.lokasi, &i.tujuan].into_iter().find(|t| !t.is_empty()).map_or("-", String::as_str);
        tujuan.entry(d.into()).or_default().tambah(&v, i.ton);
        h.o.push(Op::Lingkar { p: [14.5 * sc, y + 0.7], r: 1.4, isi: crate::pilih::rgb(&i.warna) }.into());
        let mut s = vec![(n + 1).to_string(), i.kode.clone(), i.ore.clone(), i.tujuan.clone(), to_fixed(i.luas, 1), to_fixed(i.bcm, 1), f(i.dens, 2), to_fixed(i.ton, 1)];
        s.extend(v.iter().map(|(a, g)| el_f(a, *g, &u)));
        s.extend([to_fixed(i.ton_model, 1), f(i.go, 2), i.x.shift.clone()]);
        for (k, s) in s.into_iter().enumerate() {
            tx!(di h; kol[k].0 + if k == 0 { 4.0 } else { 0.0 }, y, if k == 1 { 2.1 } else { fs }, s, if k == 1 { Courier } else { Biasa }, HITAM);
        }
        h.o.push(garis(vec![[11.0 * sc, y - 1.9], [lw - 11.0 * sc, y - 1.9]], PEMISAH, 0.12).into());
    }
    let mut jum = |j: String, a: &Agg, kecil: bool| {
        let y = h.turun(if kecil { 5.0 } else { 6.5 }, 16.0);
        let (c, hf) = if kecil { (BINGKAI, Biasa) } else { (HITAM, Tebal) };
        tx!(di h; 20.0, y, if kecil { 2.4 } else { 2.7 }, j, Tebal, c);
        if !kecil {
            tx!(di h; kol[4].0, y, 2.6, to_fixed(luas, 1), Tebal, HITAM);
            tx!(di h; kol[5].0, y, 2.6, to_fixed(bcm, 1), Tebal, HITAM);
        }
        tx!(di h; kol[7].0, y, if kecil { 2.4 } else { 2.6 }, to_fixed(a.t, 1), hf, c);
        for (k, e) in el.iter().enumerate() {
            tx!(di h; kol[8 + k].0, y, if kecil { 2.3 } else { 2.5 }, el_f(e, a.kadar(e), &u), hf, c);
        }
        if !kecil {
            tx!(di h; kol[8 + n].0, y, 2.6, to_fixed(tm, 1), Tebal, HITAM);
            tx!(di h; kol[9 + n].0, y, 2.6, if tm != 0.0 { to_fixed(mm / tm, 2) } else { "-".into() }, Tebal, HITAM);
        }
    };
    jum(format!("TOTAL ({} poligon)", l.len()), &tot, false);
    urut_kunci(&mut tujuan);
    for (k, a) in &tujuan {
        jum(format!("ke {k} ({} poligon)", a.n), a, true);
    }
    let y = h.turun(6.0, 20.0);
    let m: Vec<String> = el.iter().filter(|a| !el_met_u(a, &u).is_empty()).map(|a| format!("{a} {} {}", el_met_f(a, el_met(a, tot.kadar(a), tot.berat(a), &u), &u), el_met_u(a, &u))).collect();
    tx!(di h; 20.0, y, 2.4, format!("Metal total: {}", m.join("   |   ")), Tebal, BINGKAI);
    h.selesai(lw - 11.0 * sc)
}

fn kop(o: &mut Vec<Unsur>, judul: String, jam: i64) {
    o.push(isi([0.0, 198.0, 297.0, 12.0], BINGKAI).into());
    o.push(teks(12.0, 202.0, 5.0, "GC-Ex", w(0xc49a4c), Huruf::Tebal).into());
    o.push(teks(32.0, 202.0, 4.0, judul, PUTIH, Huruf::Tebal).into());
    o.push(teks(285.0, 202.0, 2.8, waktu::lembar(jam), PUTIH, Huruf::Biasa).akhir().into());
}
/// `amPdf`: report rekonsiliasi as-mined terhadap model resmi
pub fn report(k: &Konteks, perusahaan: &str) -> ekspor::Hasil {
    use Huruf::*;
    let (l, u, a) = (k.rekap(), &k.am.par, &k.am.par.attr);
    let t = Rekap::total(&l);
    let imbuh = if u.periode.is_empty() { String::new() } else { format!(" - {}", u.periode) };
    let mut o: Vec<Unsur> = vec![];
    kop(&mut o, format!("Report Estimasi Model As-Mined{imbuh}"), k.jam);
    macro_rules! tx {
        ($x:expr, $y:expr, $s:expr, $t:expr, $f:expr, $c:expr) => {
            o.push(teks($x, $y, $s, $t, $c, $f).into())
        };
    }
    let mut y = 192.0;
    let pt = if perusahaan.is_empty() { String::new() } else { format!("   |   {perusahaan}") };
    tx!(12.0, y - 2.0, 3.0, format!("Block model resmi: {}   |   Zona: {}{pt}", k.nama_model(), k.zona_nama()), Biasa, w(0x333333));
    y -= 9.0;
    o.push(isi([10.0, y - 1.8, 277.0, 6.0], LATAR).into());
    let x = [12.0, 40.0, 95.0, 115.0, 140.0, 162.0, 185.0, 210.0, 232.0, 262.0];
    let j = ["Flitch (RL)", "Boundary", "Sub-blok", "Volume (m3)", "Ton", &format!("{a} resmi"), &format!("{a} as-mined"), "Selisih kadar", "Metal resmi (g)", "Metal as-mined (g)"];
    x.iter().zip(j).for_each(|(x, j)| tx!(*x, y, 2.7, j, Tebal, HITAM));
    let isi_ = |r: &Rekap| [ribuan(r.n), to_fixed(r.vol, 1), to_fixed(r.t, 2), f(r.go, 3), f(r.ga, 3), r.selisih_teks(), to_fixed(r.mo, 1), to_fixed(r.ma, 1)];
    for r in &l {
        y -= 6.0;
        if y < 40.0 {
            continue;
        }
        let v = [format!("{} - {}", fmt(r.b[0]), fmt(r.b[1])), r.nama.join(", ").chars().take(34).collect()].into_iter().chain(isi_(r));
        for (n, v) in v.enumerate() {
            tx!(x[n], y, 2.6, v, if n == 6 { Tebal } else if n == 1 { Courier } else { Biasa }, HITAM);
        }
        o.push(garis(vec![[10.0, y - 2.0], [287.0, y - 2.0]], PEMISAH, 0.15).into());
    }
    y -= 7.0;
    tx!(12.0, y, 2.8, "TOTAL", Tebal, HITAM);
    isi_(&t).into_iter().enumerate().for_each(|(n, v)| tx!(x[n + 2], y, 2.8, v, Tebal, HITAM));
    y -= 7.0;
    tx!(12.0, y, 2.6, format!("{} % tonase diperbarui data baru; {} % mewarisi model grade control (tidak ada data baru dalam radius search).", to_fixed(t.pct(), 0), to_fixed(100.0 - t.pct(), 0)), Biasa, BINGKAI);
    y -= 9.0;
    tx!(12.0, y, 3.0, "Parameter estimasi", Tebal, HITAM);
    y -= 5.0;
    let q = angka;
    let cara = if u.penuh { "Metode: Ordinary Kriging penuh dari data yang diimport. " } else { "Metode: Update model GC - kadar model GC + simple kriging selisih (data baru - model GC), rerata 0. " };
    let nd = q(u.nd);
    tx!(12.0, y, 2.6, format!("{cara}Variogram isotropik sferis satu zona: C0 = {}, C1 = {}, range = {} m. Radius search {} m, sampel {} - {}, diskretisasi {nd}x{nd}x{nd}.", q(u.c0), q(u.c1), q(u.a), q(u.radius), q(u.min), q(u.maks)), Biasa, HITAM);
    y -= 4.5;
    let tc = u.top_cut.filter(|t| *t != 0.0).map_or("tidak dipakai".into(), q);
    tx!(12.0, y, 2.6, format!("Komposit {} m dari collar (tertimbang panjang), top-cut: {tc}. Data: {} lubang/channel, {} komposit ({}).", q(u.komposit), k.sampel.lubang.len(), k.sampel.komposit.len(), k.sumber()), Biasa, HITAM);
    y -= 4.5;
    tx!(12.0, y, 2.6, format!("Volume: boundary aktual per flitch pada grid sub-blok terkecil model resmi ({} m), sub-blok dihitung bila titik tengahnya di dalam boundary dan rentang RL flitch.", k.kisi.d.map(q).join(" x ")), Biasa, HITAM);
    y -= 4.5;
    let sg = if k.u.sg_kol.is_empty() { format!("SG {}", q(k.u.sg)) } else { format!("kolom {}", k.u.sg_kol) };
    tx!(12.0, y, 2.6, format!("Tonase = volume sub-blok x SG ({sg}); kadar resmi = {a} blok model resmi pada sub-blok yang sama; sub-blok tanpa data baru dalam radius mewarisi grade & atribut model resmi ({} sub-blok).", ribuan(t.nf)), Biasa, HITAM);
    let mut p = vec![Lembar { w: 297.0, h: 210.0, isi: o, skala: 0.0, bidang: None }];
    p.extend(halaman_elemen(k, &l, &t, &imbuh));
    p.iter_mut().for_each(tanda);
    (format!("AsMined_Report_{}.pdf", aman(if u.periode.is_empty() { "periode" } else { &u.periode })), pdf(&p, k.zona))
}
/// `elAmPage`
fn halaman_elemen(k: &Konteks, l: &[Rekap], t: &Rekap, imbuh: &str) -> Option<Lembar> {
    use Huruf::*;
    let (el, u) = (k.elemen_rekap(), k.u.satuan());
    if el.is_empty() || l.is_empty() {
        return None;
    }
    let mut o: Vec<Unsur> = vec![];
    kop(&mut o, format!("Report As-Mined - elemen lain{imbuh}"), k.jam);
    let mut y = 183.0;
    let logam: Vec<&String> = el.iter().filter(|a| !el_met_u(a, &u).is_empty()).collect();
    let ew = 28f64.min(213.0 / (el.len() as f64 * 2.0));
    let mut kol = vec![(12.0, "Flitch (RL)".to_string()), (40.0, "Ton".into())];
    let mut x = 62.0;
    for j in el.iter().map(|a| kepala(a, &u)).chain(logam.iter().map(|a| format!("Metal {a} ({})", el_met_u(a, &u)))) {
        kol.push((x, j));
        x += ew;
    }
    let fs = if el.len() > 4 { 2.2 } else { 2.6 };
    o.push(isi([10.0, y - 1.8, 277.0, 6.0], LATAR).into());
    kol.iter().for_each(|(x, j)| o.push(teks(*x, y, fs + 0.1, j.clone(), HITAM, Tebal).into()));
    let mut baris = |y: f64, j: String, r: &Rekap, tebal: bool| {
        if y < 30.0 {
            return;
        }
        let berat = |a: &str| r.elw.get(a).copied().filter(|w| *w != 0.0 && !w.is_nan()).unwrap_or(if tebal { 0.0 } else { r.t });
        let v = [j, to_fixed(r.t, 2)].into_iter().chain(el.iter().map(|a| el_f(a, r.kadar(a), &u))).chain(logam.iter().map(|a| el_met_f(a, el_met(a, r.kadar(a), berat(a), &u), &u)));
        for (n, v) in v.enumerate() {
            o.push(teks(kol[n].0, y, fs, v, HITAM, if tebal { Tebal } else { Biasa }).into());
        }
        if !tebal {
            o.push(garis(vec![[10.0, y - 2.0], [287.0, y - 2.0]], PEMISAH, 0.15).into());
        }
    };
    for r in l {
        y -= 6.0;
        baris(y, format!("{} - {}", fmt(r.b[0]), fmt(r.b[1])), r, false);
    }
    y -= 7.0;
    baris(y, "TOTAL".into(), t, true);
    y -= 8.0;
    o.push(teks(12.0, y, 2.6, format!("Kadar elemen lain = rata-rata tertimbang ton dari model GC pada sub-blok as-mined yang sama (hanya {} yang dikoreksi data sampel baru). Elemen dipilih di daftar \"Elemen laporan\".", k.am.par.attr), ABU, Biasa).into());
    Some(Lembar { w: 297.0, h: 210.0, isi: o, skala: 0.0, bidang: None })
}
