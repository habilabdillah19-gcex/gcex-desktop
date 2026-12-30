//! Tonase, kadar, flag, nama, dan tujuan tiap dig block (`lyTon`, `lyTonS`, `afEval`, `lyItems`).
use crate::elemen;
use crate::flitch::{Isi, calon, tengah};
use crate::js;
use crate::model::{KOSONG, Model};
use crate::pilih::{Atur, IndeksZ};
use crate::poligon::{P2, batas, dalam, di_garis, luas, potong};
use crate::satuan::{el_f, el_met, el_unit};
use crate::setelan::{Flag, Setelan, Sulfida, kode_besar};
use crate::strdb::Garis;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tonase {
    pub n: usize,
    pub vol: f64,
    pub ton: f64,
    /// luas yang tertutup blok
    pub luas_blok: f64,
    /// kadar utama; NaN = tidak ada
    pub kadar: f64,
    pub cakupan: f64,
    /// area tanpa blok yang dihitung waste (cara potong)
    pub waste_luas: f64,
    pub waste_ton: f64,
    pub flag: Vec<String>,
    /// poligon ber-flag dan garis ganda aktif
    pub ganda: bool,
    /// per elemen laporan: nama, kadar, berat (ton berkadar)
    pub el: Vec<(String, f64, f64)>,
}
impl Tonase {
    pub fn kadar_el(&self, a: &str) -> f64 {
        self.el.iter().find(|e| e.0 == a).map_or(f64::NAN, |e| e.1)
    }
    /// ton yang punya nilai `a`; tanpa rincian = seluruh ton (`elW`)
    pub fn berat_el(&self, a: &str) -> f64 {
        self.el.iter().find(|e| e.0 == a).map_or(self.ton, |e| e.2)
    }
    /// `lyGw`: ton yang berkadar utama. Blok tanpa kadar ikut tonase, tetapi tidak ikut pembagi kadar rata-rata.
    pub fn ton_berkadar(&self) -> f64 {
        if !self.kadar.is_finite() {
            return 0.0;
        }
        self.el.first().map(|e| e.2).filter(|w| *w > 0.0).map_or(self.ton, |w| w.min(self.ton))
    }
}

/// Semua yang diperlukan untuk menghitung poligon di satu flitch.
pub struct Hitung<'a> {
    pub m: &'a Model,
    pub u: &'a Atur,
    pub s: &'a Setelan,
    pub b: [f64; 2],
    /// atribut kadar utama
    pub utama: String,
    pub elemen: Vec<String>,
    /// blok yang titik tengahnya di dalam flitch (cara Surpac dan flag)
    titik: Vec<u32>,
    /// blok beserta tebalnya di flitch (cara potong)
    isi: Isi,
    lolos: Box<dyn Fn(usize) -> bool + 'a>,
    sg: Box<dyn Fn(usize) -> f64 + 'a>,
}
struct Jumlah {
    n: usize,
    vol: f64,
    ton: f64,
    luas: f64,
    g: f64,
    gt: f64,
    el: Vec<[f64; 2]>,
}
/// Cincin dan luasnya; lubang = poligon lain di dalamnya.
pub struct Cincin {
    pub p: Vec<P2>,
    pub b: [f64; 4],
    pub a: f64,
}
impl Cincin {
    pub fn baru(p: Vec<P2>) -> Cincin {
        Cincin { b: batas(&p), a: luas(&p), p }
    }
    /// Cincin yang sama di kerangka model
    pub fn di_model(&self, m: &Model) -> Cincin {
        Cincin { a: self.a, ..Cincin::baru(self.p.iter().map(|p| m.ke_model(*p)).collect()) }
    }
}

impl<'a> Hitung<'a> {
    pub fn baru(m: &'a Model, u: &'a Atur, s: &'a Setelan, zix: Option<&IndeksZ>, b: [f64; 2]) -> Hitung<'a> {
        let utama = u.utama(m).to_string();
        let mut elemen = elemen::daftar(m, &u.sg_kol, &utama, &u.centang(m));
        // unsur kedua kelas ikut dihitung dan tampil walaupun tidak dicentang
        if m.num.contains_key(&s.attr_kelas2) && !elemen.contains(&s.attr_kelas2) {
            elemen.push(s.attr_kelas2.clone());
        }
        let titik = calon(m, zix, b).into_iter().filter(|&i| m.z[i as usize] > b[1] + 1e-9 && m.z[i as usize] <= b[0] + 1e-9).collect();
        let isi = Isi::baru(m, zix, b, s.komposit);
        Hitung { m, u, s, b, utama, elemen, titik, isi, lolos: Box::new(u.lolos(m)), sg: Box::new(u.sg_blok(m)) }
    }
    pub fn isi(&self) -> &Isi {
        &self.isi
    }
    /// blok yang titik tengahnya di dalam poligon tetapi tidak di dalam lubangnya
    fn di_dalam<'b>(&'b self, p: &'b Cincin, lubang: &'b [&'b Cincin]) -> impl Iterator<Item = usize> + 'b {
        let (m, b) = (self.m, p.b);
        self.titik.iter().map(|&i| i as usize).filter(move |&i| {
            let (x, y) = (m.x[i], m.y[i]);
            !(x < b[0] - 1e-6 || x > b[1] + 1e-6 || y < b[2] - 1e-6 || y > b[3] + 1e-6)
                && (!self.s.lolos_saja || (self.lolos)(i))
                && (di_garis(&p.p, x, y) || dalam(&p.p, x, y))
                && !lubang.iter().any(|q| dalam(&q.p, x, y) && !di_garis(&q.p, x, y))
        })
    }
    /// luas blok di dalam poligon dikurangi lubangnya; cincinnya di kerangka model (`Cincin::di_model`)
    pub fn luas_potong(&self, i: usize, p: &Cincin, lubang: &[&Cincin]) -> f64 {
        let m = self.m;
        let (hx, hy) = (m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0);
        let [x, y] = m.pusat(i);
        let r = [x - hx, x + hx, y - hy, y + hy];
        let mut a = potong(&p.p, r);
        if a <= 1e-6 {
            return 0.0;
        }
        for q in lubang {
            if !(r[1] < q.b[0] || r[0] > q.b[1] || r[3] < q.b[2] || r[2] > q.b[3]) {
                a -= potong(&q.p, r);
            }
        }
        if a <= 1e-6 { 0.0 } else { a }
    }
    /// `lyTon`. Model terotasi dihitung di kerangka model; HTML tidak menghitungnya.
    pub fn poligon(&self, p: &Cincin, lubang: &[&Cincin]) -> Option<Tonase> {
        let (m, s) = (self.m, self.s);
        let tinggi = self.b[0] - self.b[1];
        let nilai: Vec<Option<&Vec<f32>>> = self.elemen.iter().map(|a| m.num.get(a)).collect();
        let g = m.num.get(&self.utama);
        let mut j = Jumlah { n: 0, vol: 0.0, ton: 0.0, luas: 0.0, g: 0.0, gt: 0.0, el: vec![[0.0; 2]; nilai.len()] };
        let mut catat = |i: usize, v: f64, a: f64| {
            let t = v * (self.sg)(i);
            j.n += 1;
            j.vol += v;
            j.ton += t;
            j.luas += a;
            for (e, a) in j.el.iter_mut().zip(&nilai) {
                let v = a.map_or(f64::NAN, |a| a[i] as f64);
                if v.is_finite() {
                    e[0] += v * t;
                    e[1] += t;
                }
            }
            let v = g.map_or(f64::NAN, |g| g[i] as f64);
            if v.is_finite() {
                j.g += v * t;
                j.gt += t;
            }
        };
        if s.surpac {
            for i in self.di_dalam(p, lubang) {
                let v = m.volume(i);
                catat(i, v, v / tinggi);
            }
        } else {
            let q = p.di_model(m);
            let lubang: Vec<Cincin> = lubang.iter().map(|q| q.di_model(m)).collect();
            let lubang: Vec<&Cincin> = lubang.iter().collect();
            for (&i, &ov) in self.isi.idx.iter().zip(&self.isi.tebal) {
                let (i, ov) = (i as usize, ov as f64);
                let (hx, hy) = (m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0);
                let [x, y] = m.pusat(i);
                if x + hx < q.b[0] || x - hx > q.b[1] || y + hy < q.b[2] || y - hy > q.b[3] || (s.lolos_saja && !(self.lolos)(i)) {
                    continue;
                }
                let a = self.luas_potong(i, &q, &lubang);
                if a > 0.0 {
                    catat(i, a * ov, a * ov / tinggi);
                }
            }
        }
        let mut r = Tonase { n: j.n, vol: j.vol, ton: j.ton, luas_blok: j.luas, ..Default::default() };
        if !s.surpac && s.waste {
            let w = lubang.iter().fold(p.a, |a, q| a - q.a) - j.luas;
            if w > 1e-3 {
                r.waste_luas = w;
                r.waste_ton = w * tinggi * s.waste_sg.unwrap_or(self.u.sg);
                r.ton += r.waste_ton;
                r.vol += w * tinggi;
                j.g += s.waste_kadar * r.waste_ton;
                j.gt += r.waste_ton;
            }
        }
        let bagi = |s: f64, w: f64| if w != 0.0 { s / w } else { f64::NAN };
        r.kadar = bagi(j.g, j.gt);
        r.cakupan = j.luas / (p.a - lubang.iter().fold(0.0, |a, q| a + q.a)).max(1e-9);
        r.el = self.elemen.iter().zip(&j.el).enumerate().map(|(k, (a, e))| {
            let w = if k > 0 && r.waste_ton > 0.0 { e[1] + r.waste_ton } else { e[1] };
            let utama = k == 0 && r.kadar.is_finite();
            (a.clone(), if utama { r.kadar } else { bagi(e[0], w) }, if utama && j.gt != 0.0 { j.gt } else { w })
        }).collect();
        self.beri_flag(&mut r, p, lubang);
        r.ganda = s.ganda && !r.flag.is_empty();
        Some(r)
    }
    /// `afEval`
    fn beri_flag(&self, r: &mut Tonase, p: &Cincin, lubang: &[&Cincin]) {
        let aturan: Vec<&Flag> = self.s.flag.iter().filter(|q| q.aktif && !q.attr.is_empty() && (q.kategori || q.batas.is_some())).collect();
        if aturan.is_empty() || !(r.ton > 0.0) {
            return;
        }
        let m = self.m;
        let ada = |q: &Flag| !q.kategori && r.kadar_el(&q.attr).is_finite();
        let mut hasil: Vec<f64> = aturan.iter().map(|q| if ada(q) { r.kadar_el(&q.attr) } else { f64::NAN }).collect();
        // unsur yang tidak ada di elemen laporan dihitung sendiri, cara titik tengah
        let perlu: Vec<usize> = (0..aturan.len()).filter(|&k| !ada(aturan[k])).collect();
        if !perlu.is_empty() {
            let kode: Vec<Option<Vec<bool>>> = perlu.iter().map(|&k| {
                let c = m.kat.get(&aturan[k].attr).filter(|_| aturan[k].kategori)?;
                let l = kode_besar(&aturan[k].kode);
                Some(c.kamus.iter().map(|d| l.contains(&d.to_uppercase())).collect())
            }).collect();
            let mut o = vec![[0.0f64; 2]; perlu.len()];
            for i in self.di_dalam(p, lubang) {
                let t = m.volume(i) * (self.sg)(i);
                for ((o, &k), kode) in o.iter_mut().zip(&perlu).zip(&kode) {
                    if let Some(kode) = kode {
                        let c = m.kat[&aturan[k].attr].kode[i];
                        if c != KOSONG && kode[c as usize] {
                            o[0] += t;
                        }
                        o[1] += t;
                    } else if !aturan[k].kategori
                        && let Some(v) = m.num.get(&aturan[k].attr).map(|a| a[i] as f64).filter(|v| v.is_finite())
                    {
                        o[0] += v * t;
                        o[1] += t;
                    }
                }
            }
            for (o, &k) in o.iter().zip(&perlu) {
                let v = if o[1] != 0.0 { o[0] / o[1] } else { f64::NAN };
                hasil[k] = if aturan[k].kategori { v * 100.0 } else { v };
            }
        }
        for (q, v) in aturan.iter().zip(hasil) {
            let kena = if q.kategori { v >= 50.0 } else if q.op == ">=" { v >= q.batas.unwrap() } else { v > q.batas.unwrap() };
            if v.is_finite() && kena {
                r.flag.push(q.nama.clone());
            }
        }
    }
    /// `elTxt`: elemen tambahan, mis. "AG 12.6 · CU_PPM 223 ppm"
    pub fn teks_elemen(&self, t: &Tonase, pisah: &str) -> String {
        teks_elemen(self.u, t, pisah)
    }
}
pub fn teks_elemen(u: &Atur, t: &Tonase, pisah: &str) -> String {
        let s = u.satuan();
        t.el.iter().skip(1).map(|(a, g, _)| {
            let u = el_unit(a, &s);
            format!("{a} {}{}", el_f(a, *g, &s), if u.is_empty() || u == "g/t" { String::new() } else { format!(" {u}") })
        }).collect::<Vec<_>>().join(pisah)
}

/// Satu dig block di flitch aktif.
#[derive(Debug, Clone, PartialEq)]
pub struct Butir {
    /// nomor urut di daftar string
    pub i: usize,
    pub nama: String,
    pub tujuan: String,
    pub luas: f64,
    /// banyaknya poligon lain di dalamnya, yang areanya dikurangkan
    pub sarang: usize,
    pub ton: Option<Tonase>,
}
/// Nomor poligon yang menjadi lubang poligon `k`: lebih kecil dan seluruh titiknya di dalam `k`
pub fn lubang(r: &[Cincin], k: usize) -> Vec<&Cincin> {
    let p = &r[k];
    r.iter().enumerate().filter(|(j, q)| *j != k && q.a < p.a && !(q.b[0] < p.b[0] || q.b[1] > p.b[1] || q.b[2] < p.b[2] || q.b[3] > p.b[3]) && q.p.iter().all(|v| dalam(&p.p, v[0], v[1]))).map(|(_, q)| q).collect()
}
/// `lyFmt`
pub fn fmt(v: f64) -> String {
    js::angka(js::r_fixed(v, 2))
}
/// `lyNum`: RL tanpa titik desimal untuk nama
pub fn rl_nama(v: f64) -> String {
    fmt(v).replace('.', "")
}
/// `lyDestRule`
pub fn tujuan_aturan(s: &Setelan, ket: &str, ganda: bool) -> String {
    let m = ket.trim().to_uppercase();
    let kena = s.aturan.iter().find(|q| {
        let b = q.bahan.trim().to_uppercase();
        !q.tujuan.is_empty() && (b.is_empty() || b == "*" || b == m) && !(q.flag == Sulfida::Ya && !ganda) && !(q.flag == Sulfida::Tidak && ganda)
    });
    kena.map_or(&s.tujuan, |q| &q.tujuan).trim().into()
}
/// `lyDest`
pub fn tujuan(s: &Setelan, g: &Garis, t: Option<&Tonase>) -> String {
    if g.tujuan.trim().is_empty() { tujuan_aturan(s, &g.ket, t.is_some_and(|t| t.ganda)) } else { g.tujuan.trim().into() }
}
/// `lyName`: `k` = nomor urut (mulai 0), `km` = nomor urut dalam materialnya
fn nama(s: &Setelan, zona: &str, b: [f64; 2], g: &Garis, k: usize, km: usize, tujuan: &str) -> String {
    if let Some(n) = s.nama.get(&g.kunci()) {
        return n.clone();
    }
    // dua angka terakhir saja, seperti HTML
    let dua = |n: usize| format!("{:02}", n % 100);
    let ganti = |t: String, k: &str, v: &str| t.replacen(k, v, 1);
    [
        ("{DATE}", s.tanggal.as_str()),
        ("{SHIFT}", &s.shift),
        ("{ZONE}", &zona_nama(s, zona)),
        ("{MAT}", if g.ket.is_empty() { "ORE" } else { &g.ket }),
        ("{TOP}", &rl_nama(b[0])),
        ("{BOT}", &rl_nama(b[1])),
        ("{DEST}", tujuan),
        ("{NO}", &dua(k + 1)),
        ("{NOM}", &dua(km)),
        ("{STR}", &g.no.to_string()),
    ]
    .iter()
    .fold(s.templat.clone(), |t, (k, v)| ganti(t, k, v))
}
/// `lyZone`
pub fn zona_nama(s: &Setelan, zona: &str) -> String {
    if s.zona.is_empty() { zona.split_whitespace().collect::<Vec<_>>().join("_") } else { s.zona.clone() }
}
/// `lyItems`: semua dig block di flitch beserta tonasenya
pub fn butir(h: &Hitung, l: &[Garis], off: P2, zona: &str) -> Vec<Butir> {
    let p: Vec<usize> = (0..l.len()).filter(|&i| l[i].di_flitch(h.b)).collect();
    let r: Vec<Cincin> = p.iter().map(|&i| Cincin::baru(l[i].cincin(off))).collect();
    let mut nomor = std::collections::HashMap::<String, usize>::new();
    p.iter().enumerate().map(|(k, &i)| {
        let g = &l[i];
        let n = nomor.entry(if g.ket.is_empty() { "ORE".into() } else { g.ket.to_uppercase() }).or_default();
        *n += 1;
        let ex = lubang(&r, k);
        let ton = h.poligon(&r[k], &ex);
        let tujuan = tujuan(h.s, g, ton.as_ref());
        Butir { i, nama: nama(h.s, zona, h.b, g, k, *n, &tujuan), tujuan, luas: r[k].a - ex.iter().fold(0.0, |a, q| a + q.a), sarang: ex.len(), ton }
    }).collect()
}

/// `elAgg`: gabungan beberapa poligon
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Gabung {
    pub ton: f64,
    pub n: usize,
    pub luas: f64,
    pub vol: f64,
    /// Σ kadar utama × ton berkadar, dan Σ ton berkadar
    m: f64,
    w: f64,
    s: indexmap::IndexMap<String, [f64; 2]>,
}
impl Gabung {
    pub fn tambah(&mut self, b: &Butir) {
        self.luas += b.luas;
        self.n += 1;
        let Some(t) = &b.ton else { return };
        self.vol += t.vol;
        self.ton += t.ton;
        let w = t.ton_berkadar();
        if w > 0.0 {
            self.m += t.kadar * w;
            self.w += w;
        }
        for (a, g, w) in &t.el {
            let w = if t.ton != 0.0 { w.min(t.ton) } else { *w };
            if g.is_finite() && w > 0.0 {
                let e = self.s.entry(a.clone()).or_default();
                e[0] += g * w;
                e[1] += w;
            }
        }
    }
    /// Poligon as-mined; kadar elemen ditimbang ton yang punya nilai (`amFl`)
    pub fn tambah_aktual<'a>(&mut self, ton: f64, kadar: f64, luas: f64, vol: f64, el: impl IntoIterator<Item = (&'a str, f64, f64)>) {
        self.n += 1;
        self.ton += ton;
        self.luas += luas;
        self.vol += vol;
        if kadar.is_finite() {
            self.m += kadar * ton;
            self.w += ton;
        }
        for (a, g, w) in el {
            let w = if ton != 0.0 { w.min(ton) } else { w };
            if g.is_finite() && w > 0.0 {
                let e = self.s.entry(a.to_string()).or_default();
                e[0] += g * w;
                e[1] += w;
            }
        }
    }
    pub fn dari<'a>(l: impl IntoIterator<Item = &'a Butir>) -> Gabung {
        l.into_iter().fold(Gabung::default(), |mut g, b| {
            g.tambah(b);
            g
        })
    }
    pub fn kadar(&self, a: &str) -> f64 {
        self.s.get(a).map_or(f64::NAN, |e| e[0] / e[1])
    }
    /// `flCalc`: rata-rata tertimbang ton yang berkadar
    pub fn kadar_ton(&self) -> f64 {
        if self.w > 0.0 { self.m / self.w } else { f64::NAN }
    }
    pub fn logam(&self, a: &str, s: &crate::satuan::SatuanPengguna) -> f64 {
        self.s.get(a).map_or(f64::NAN, |e| el_met(a, e[0] / e[1], e[1], s))
    }
}
/// Kelompokkan menurut material atau tujuan, urut kemunculan.
pub fn kelompok<'a>(l: impl IntoIterator<Item = &'a Butir>, kunci: impl Fn(&Butir) -> String) -> indexmap::IndexMap<String, Gabung> {
    let mut r = indexmap::IndexMap::<String, Gabung>::new();
    for b in l {
        let k = kunci(b);
        r.entry(if k.is_empty() { "-".into() } else { k }).or_default().tambah(b);
    }
    r
}
/// RL tengah flitch ini
impl Hitung<'_> {
    pub fn zs(&self) -> f64 {
        tengah(self.b)
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    fn kotak(x0: f64, y0: f64, x1: f64, y1: f64) -> Cincin {
        Cincin::baru(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
    }
    #[test]
    fn lubang_besar_tetap_lubang() {
        // lubang 64% luas luarnya, dan kotak luar bukan lubang dari isinya
        let r = [kotak(0., 0., 10., 10.), kotak(1., 1., 9., 9.), kotak(20., 0., 30., 10.)];
        assert_eq!([0, 1, 2].map(|k| lubang(&r, k).len()), [1, 0, 0]);
    }
}
