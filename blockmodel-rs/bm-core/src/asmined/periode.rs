//! Laporan periode (mingguan / bulanan) dan model gabungan semua flitch.
use super::hitung::Sel;
use super::register::{Info, Konteks};
use crate::ekspor::{self, aman};
use crate::flitch::bulat;
use crate::js::{angka, to_fixed};
use crate::tonase::fmt;
use crate::waktu;
use chrono::{Datelike, Days, Months, NaiveDate};
use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Rentang {
    Minggu,
    MingguLalu,
    #[default]
    Bulan,
    BulanLalu,
    Kustom,
}
impl Rentang {
    pub const SEMUA: [(Rentang, &str); 5] = [(Rentang::Minggu, "Minggu ini"), (Rentang::MingguLalu, "Minggu lalu"), (Rentang::Bulan, "Bulan ini"), (Rentang::BulanLalu, "Bulan lalu"), (Rentang::Kustom, "Kustom")];
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Grup {
    #[default]
    Tanggal,
    Minggu,
    Shift,
    Flitch,
    Tujuan,
    Ore,
    Pit,
    Total,
}
impl Grup {
    /// nilai, kode di CSV, judul
    pub const SEMUA: [(Grup, &str, &str); 8] = [
        (Grup::Tanggal, "tgl", "Per tanggal"),
        (Grup::Minggu, "minggu", "Per minggu"),
        (Grup::Shift, "shift", "Per shift (DS / NS)"),
        (Grup::Flitch, "fl", "Per flitch (RL)"),
        (Grup::Tujuan, "dest", "Per tujuan material"),
        (Grup::Ore, "ore", "Per kode ore"),
        (Grup::Pit, "pit", "Per pit"),
        (Grup::Total, "none", "Total saja"),
    ];
    pub fn judul(self) -> &'static str {
        Grup::SEMUA.iter().find(|g| g.0 == self).unwrap().2
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Atur {
    pub rentang: Rentang,
    pub dari: String,
    pub sampai: String,
    pub grup: Grup,
    pub banding: bool,
    pub tren: bool,
    pub target: Option<f64>,
    pub target_kadar: Option<f64>,
}
impl Default for Atur {
    fn default() -> Atur {
        Atur { rentang: Rentang::Bulan, dari: String::new(), sampai: String::new(), grup: Grup::Tanggal, banding: true, tren: true, target: None, target_kadar: None }
    }
}
fn iso(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}
fn tgl(t: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(t, "%Y-%m-%d").ok()
}
fn pekan(t: &str) -> String {
    tgl(t).map_or_else(|| t.to_string(), |d| format!("{}-W{:02}", d.iso_week().year(), d.iso_week().week()))
}
impl Atur {
    /// tanggal awal, akhir, dan sebutannya
    pub fn batas(&self, jam: i64) -> ([String; 2], String) {
        let kini = waktu::tanggal(jam);
        let d = tgl(&kini).unwrap_or_default();
        let nama = Rentang::SEMUA.iter().find(|r| r.0 == self.rentang).unwrap().1;
        match self.rentang {
            Rentang::Minggu | Rentang::MingguLalu => {
                let a = d - Days::new(d.weekday().num_days_from_monday() as u64 + if self.rentang == Rentang::Minggu { 0 } else { 7 });
                ([iso(a), iso(a + Days::new(6))], format!("{nama} ({})", pekan(&iso(a))))
            }
            Rentang::Bulan | Rentang::BulanLalu => {
                let a = d.with_day(1).unwrap() - Months::new(if self.rentang == Rentang::Bulan { 0 } else { 1 });
                ([iso(a), iso(a + Months::new(1) - Days::new(1))], format!("{nama} ({})", &iso(a)[..7]))
            }
            Rentang::Kustom => ([&self.dari, &self.sampai].map(|t| if t.is_empty() { kini.clone() } else { t.clone() }), nama.into()),
        }
    }
}
/// Gabungan beberapa poligon: ton, BCM, kadar tertimbang tonase
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Jumlah {
    pub n: usize,
    pub ton: f64,
    pub bcm: f64,
    s: IndexMap<String, [f64; 2]>,
}
impl Jumlah {
    fn dari(l: &[&Info]) -> Jumlah {
        let mut j = Jumlah::default();
        for i in l {
            let Some(st) = i.st() else { continue };
            j.n += 1;
            j.ton += i.ton;
            j.bcm += i.bcm;
            for (a, g) in &st.el {
                let w = st.elw.get(a).filter(|w| w.is_finite()).map_or(i.ton, |w| w.min(i.ton));
                if g.is_finite() && w > 0.0 {
                    let q = j.s.entry(a.clone()).or_default();
                    *q = [q[0] + g * w, q[1] + w];
                }
            }
        }
        j
    }
    pub fn kadar(&self, a: &str) -> f64 {
        self.s.get(a).map_or(f64::NAN, |q| q[0] / q[1])
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Laporan {
    pub batas: [String; 2],
    pub nama: String,
    pub grup: Grup,
    pub baris: Vec<(String, Jumlah)>,
    pub total: Jumlah,
    /// periode sebelumnya dengan panjang yang sama
    pub banding: Option<([String; 2], Jumlah)>,
    pub tren: Vec<(String, f64)>,
    pub per_minggu: bool,
    /// target ton, pencapaian %, selisih ton
    pub capai: Option<[f64; 3]>,
    /// poligon dan flitch di rentang ini yang belum dihitung, tidak ikut dijumlahkan
    pub belum: [usize; 2],
    pub elemen: Vec<String>,
}
impl<'a> Konteks<'a> {
    /// `PRD.run`
    pub fn periode_laporan(&self, a: &Atur) -> Laporan {
        let (r, nama) = a.batas(self.jam);
        let semua = self.semua();
        let di = |r: &[String; 2]| -> Vec<&Info> { semua.iter().filter(|i| i.x.tanggal >= r[0] && i.x.tanggal <= r[1] && i.st().is_some() && i.ton.is_finite() && i.ton > 0.0).collect() };
        let l = di(&r);
        let ada = |t: &str, d: &str| if t.is_empty() { d.to_string() } else { t.to_string() };
        let kunci = |i: &Info| match a.grup {
            Grup::Tanggal => ada(&i.x.tanggal, "(tanpa tanggal)"),
            Grup::Minggu => ada(&pekan(&i.x.tanggal), "(tanpa tanggal)"),
            Grup::Shift => if i.x.shift.to_uppercase().starts_with('N') { "NS (malam)" } else { "DS (siang)" }.into(),
            Grup::Flitch => format!("RL {} – {}", crate::js::ribuan_id(i.x.b[0], 1), crate::js::ribuan_id(i.x.b[1], 1)),
            Grup::Tujuan => ada(&ada(&i.lokasi, &i.tujuan), "(tanpa tujuan)"),
            Grup::Ore => ada(&i.ore, "(tanpa kode)"),
            Grup::Pit => ada(&i.x.pit, "(tanpa pit)"),
            Grup::Total => "Total".into(),
        };
        let mut g = BTreeMap::<String, Vec<&Info>>::new();
        l.iter().for_each(|i| g.entry(kunci(i)).or_default().push(i));
        let total = Jumlah::dari(&l);
        let banding = tgl(&r[0]).zip(tgl(&r[1])).filter(|_| a.banding).and_then(|(p, q)| {
            let n = (q - p).num_days() + 1;
            let r2 = [iso(p - chrono::Duration::days(n)), iso(p - Days::new(1))];
            let j = Jumlah::dari(&di(&r2));
            Some((r2, j))
        });
        let per_minggu = matches!(a.rentang, Rentang::Bulan | Rentang::BulanLalu);
        let mut tren = BTreeMap::<String, f64>::new();
        for i in &l {
            *tren.entry(if per_minggu { pekan(&i.x.tanggal) } else { i.x.tanggal.clone() }).or_default() += i.ton;
        }
        let belum: Vec<&Info> = semua.iter().filter(|i| i.x.aktif && i.st().is_none() && i.x.tanggal >= r[0] && i.x.tanggal <= r[1]).collect();
        let fl: BTreeSet<[String; 2]> = belum.iter().map(|i| i.x.b.map(|v| to_fixed(v, 3))).collect();
        Laporan {
            batas: r,
            nama,
            grup: a.grup,
            baris: g.into_iter().map(|(k, l)| (k, Jumlah::dari(&l))).collect(),
            capai: a.target.filter(|t| *t > 0.0).map(|t| [t, 100.0 * total.ton / t, total.ton - t]),
            total,
            banding,
            tren: tren.into_iter().collect(),
            per_minggu,
            belum: [belum.len(), fl.len()],
            elemen: self.elemen_rekap(),
        }
    }
    /// `PRD.csv`
    pub fn periode_csv(&self, s: &Laporan) -> ekspor::Hasil {
        let q = |v: &str| if v.contains([',', '"', '\n']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.to_string() };
        let el: Vec<&String> = std::iter::once(&self.am.par.attr).filter(|a| !a.is_empty()).chain(&s.elemen).collect();
        let baris = |n: &str, j: &Jumlah| {
            let k = |a: &&String| Some(j.kadar(a)).filter(|v| v.is_finite()).map_or(String::new(), |v| to_fixed(v, 4));
            [q(n), j.n.to_string(), angka(bulat(j.ton)), angka(bulat(j.bcm))].into_iter().chain(el.iter().map(k)).collect::<Vec<_>>().join(",")
        };
        let mut o = vec![
            format!("Laporan periode,{}", q(&s.nama)),
            format!("Rentang,{} s/d {}", s.batas[0], s.batas[1]),
            format!("Block model,{}", q(&self.m.nama)),
            format!("Dibuat,{}", q(&waktu::id(self.jam))),
            format!("Dikelompokkan,{}", Grup::SEMUA.iter().find(|g| g.0 == s.grup).unwrap().1),
            String::new(),
            ["Grup", "Poligon", "Ton", "BCM"].into_iter().map(String::from).chain(el.iter().map(|a| q(a))).collect::<Vec<_>>().join(","),
        ];
        o.extend(s.baris.iter().map(|(k, j)| baris(k, j)));
        o.push(baris("TOTAL", &s.total));
        if let Some((r, j)) = &s.banding {
            o.extend([String::new(), format!("Periode sebelumnya,{} s/d {}", r[0], r[1]), baris("TOTAL sebelumnya", j)]);
        }
        if let Some([t, p, d]) = s.capai {
            o.extend([String::new(), format!("Target ton,{}", angka(bulat(t))), format!("Aktual ton,{}", angka(bulat(s.total.ton))), format!("Pencapaian persen,{}", to_fixed(p, 1)), format!("Selisih ton,{}", angka(bulat(d)))]);
        }
        if !s.tren.is_empty() {
            o.extend([String::new(), "Tren,Ton".into()]);
            o.extend(s.tren.iter().map(|(k, t)| format!("{},{}", q(k), angka(bulat(*t)))));
        }
        if s.belum[0] > 0 {
            o.extend([String::new(), format!("Belum dihitung,{} poligon di {} flitch (tidak ikut dijumlahkan)", s.belum[0], s.belum[1])]);
        }
        (format!("GCEx_LaporanPeriode_{}_{}.csv", s.batas[0], s.batas[1]), format!("\u{feff}{}", o.join("\r\n")).into_bytes())
    }
    /// `am3Cells`: semua sub-blok semua flitch; sel yang sama diambil dari hitungan terakhir
    pub fn sel_gabungan(&self) -> Vec<&'a Sel> {
        let mut m = IndexMap::<[i32; 3], &Sel>::new();
        self.hasil.iter().flat_map(|h| &h.sel).for_each(|c| {
            m.insert(c.i, c);
        });
        m.into_values().collect()
    }
    /// `am3Csv`
    pub fn gabungan_csv(&self) -> Option<ekspor::Hasil> {
        let mut c = self.sel_gabungan();
        if c.is_empty() {
            return None;
        }
        c.sort_by(|a, b| b.p[2].total_cmp(&a.p[2]).then(a.p[1].total_cmp(&b.p[1])).then(a.p[0].total_cmp(&b.p[0])));
        let a = &self.am.par.attr;
        let (d, v) = (self.kisi.d.map(angka).join(","), self.kisi.volume());
        let g = |v: f64| if v.is_finite() { to_fixed(v, 4) } else { String::new() };
        let mut o = format!("X,Y,Z,DX,DY,DZ,FRAKSI,VOLUME,{a}_ASMINED,{a}_MODEL,TON,DATA_BARU,FLITCH\r\n");
        for c in c {
            let fl = self.hasil.iter().find(|h| c.p[2] <= h.b[0] + 1e-6 && c.p[2] >= h.b[1] - 1e-6).map_or(String::new(), |h| format!("{}_{}", fmt(h.b[0]), fmt(h.b[1])));
            o += &format!("{},{d},{},{},{},{},{},{},{fl}\r\n", c.p.map(|v| to_fixed(v, 3)).join(","), to_fixed(c.f, 6), to_fixed(v * c.f, 4), g(c.g), g(c.go), to_fixed(c.t, 3), c.est as u8);
        }
        let z = if self.am.reg.pit.is_empty() { self.zona_nama() } else { self.am.reg.pit.clone() };
        Some((format!("asmined_gabungan_{}.csv", aman(&z)), o.into_bytes()))
    }
}
