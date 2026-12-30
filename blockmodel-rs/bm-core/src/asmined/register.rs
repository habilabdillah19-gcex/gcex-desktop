//! Register poligon as-mined: kode, kelas, tujuan, tonase per poligon, dan berkas yang keluar darinya (CSV, STR, DXF, `.mdl`).
use super::hitung::{Hasil, Kisi, sg_teks};
use super::kunci::Saring;
use super::sampel::Sampel;
use super::{AsMined, Poligon, Stat, Tujuan};
use crate::ekspor::{self, aman};
use crate::js::{self, angka, banding_lokal, r_fixed, to_fixed};
use crate::mesh::Mesh;
use crate::model::{KOSONG, Model};
use crate::pilih::Atur;
use crate::satuan::{SatuanPengguna, el_met, el_met_u, el_unit};
use crate::setelan::Setelan;
use crate::strdb::Garis;
use crate::tonase::{fmt, rl_nama, zona_nama};
use crate::{elemen, waktu, warna};
use indexmap::IndexMap;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

const BULAN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// `amF`
pub fn f(v: f64, d: usize) -> String {
    if v.is_finite() { to_fixed(v, d) } else { "-".into() }
}
/// `amDateTxt`: 24-Dec-26
pub fn tanggal_teks(d: &str) -> String {
    let p: Vec<&str> = d.split('-').collect();
    if p.len() < 3 {
        return d.into();
    }
    let b = js::number(p[1]);
    let b = if b >= 1.0 { BULAN[(b as usize - 1) % 12] } else { "" };
    format!("{}-{b}-{}", angka(js::number(p[2])), p[0].get(2..).unwrap_or(""))
}
/// `amDDMM`
fn ddmm(d: &str) -> String {
    let p: Vec<&str> = d.split('-').collect();
    if p.len() < 3 { String::new() } else { format!("{}{}", p[2], p[1]) }
}
pub fn shift_teks(s: &str) -> &'static str {
    if s.to_uppercase().starts_with('N') { "Malam" } else { "Siang" }
}
/// `amCMTxt`
pub fn cara_teks(surpac: bool) -> &'static str {
    if surpac { "Seperti Surpac (blok utuh, titik tengah)" } else { "Presisi GC-Ex (dipotong di garis boundary)" }
}

/// Register satu poligon (`amInfo`)
#[derive(Debug, Clone)]
pub struct Info<'a> {
    pub x: &'a Poligon,
    pub ore: String,
    pub ore_otomatis: String,
    pub jenis: String,
    pub tujuan: String,
    pub lokasi: String,
    pub jenis_lokasi: String,
    pub dens: f64,
    pub sg: f64,
    pub luas: f64,
    pub bcm: f64,
    pub ton: f64,
    pub ton_model: f64,
    pub ga: f64,
    pub go: f64,
    pub ag: f64,
    pub sx: f64,
    pub no: i64,
    pub warna: String,
    /// bagian tonase yang diperbarui data sampel, %
    pub pct: f64,
    pub kode: String,
    pub kembar: bool,
    /// dihitung dengan setelan lama
    pub lama: bool,
    pub terkunci: bool,
    /// ditambahkan setelah tanggal-shift-nya dikunci
    pub susulan: bool,
}
impl Info<'_> {
    pub fn st(&self) -> Option<&Stat> {
        self.x.st.as_ref()
    }
    pub fn el(&self, a: &str) -> f64 {
        self.st().filter(|s| s.n > 0).and_then(|s| s.el.get(a)).copied().unwrap_or(f64::NAN)
    }
    pub fn elemen(&self) -> &[String] {
        self.st().map_or(&[], |s| &s.elemen)
    }
    /// lantai jatuh ke RL bawah flitch karena titik pick-up kurang dari 3
    pub fn nominal(&self) -> bool {
        self.st().is_some_and(|s| s.lantai.as_ref().is_some_and(|l| l.med.is_none()))
    }
    /// ikut layout, register, dan ekspor string
    pub fn cetak(&self) -> bool {
        self.x.cetak && self.x.aktif
    }
}

/// Isi satu sel register
#[derive(Debug, Clone, PartialEq)]
pub enum Isi {
    T(String),
    N(f64),
}
impl Isi {
    fn teks(&self, koma: bool, pisah: char) -> String {
        match self {
            Isi::N(v) if koma => angka(*v).replacen('.', ",", 1),
            Isi::N(v) => angka(*v),
            Isi::T(t) if t.contains([pisah, '"', '\r', '\n']) => format!("\"{}\"", t.replace('"', "\"\"")),
            Isi::T(t) => t.clone(),
        }
    }
}
pub const JUDUL: [&str; 36] = [
    "Kode Poligon GC", "Volume As-mined (BCM)", "Densitas Override", "GC Au (g/t)", "GC Ag (g/t)", "GC SxS (%)", "Model Tonnes (ops)", "Model Au g/t (ops)", "Ritase Truck Count", "TF (wt/rit, ops)", "Keterangan", "Pit",
    "Flitch / Elevasi", "Block", "Tgl+Shift", "Kode Ore", "Kode Tujuan", "Tanggal", "Shift", "Jenis Ore", "Tujuan (Lokasi)", "Jenis Lokasi", "Densitas Dipakai", "Tonase As-mined (t)", "Luas (m2)", "RL Atas", "RL Bawah", "String ID",
    "Warna", "Sub-blok", "Data Baru (% ton)", "Metal (g)", "Dihitung", "Metode Tonase", "Aturan SG", "Perlu Hitung Ulang",
];

/// Rekap satu flitch (`amRows`)
#[derive(Debug, Clone)]
pub struct Rekap {
    pub b: [f64; 2],
    pub np: usize,
    pub vol: f64,
    pub vol_pol: f64,
    pub t: f64,
    pub go: f64,
    pub ga: f64,
    pub mo: f64,
    pub ma: f64,
    pub tu: f64,
    pub ne: usize,
    pub nf: usize,
    pub n: usize,
    pub nama: Vec<String>,
    pub penuh: bool,
    pub el: IndexMap<String, f64>,
    pub elw: IndexMap<String, f64>,
}
fn bagi(a: f64, b: f64) -> f64 {
    if b != 0.0 { a / b } else { f64::NAN }
}
impl Rekap {
    fn dari(r: &Hasil) -> Rekap {
        let s = &r.jum;
        Rekap {
            b: r.b,
            np: r.poligon.len(),
            vol: s.vol,
            vol_pol: r.vol_pol,
            t: s.t,
            go: bagi(s.go, s.t),
            ga: bagi(s.ga, s.t),
            mo: s.go,
            ma: s.ga,
            tu: s.tu,
            ne: s.ne,
            nf: s.nf,
            n: r.sel.len(),
            nama: r.poligon.iter().map(|p| p.1.clone()).collect(),
            penuh: r.penuh,
            el: s.el.clone(),
            elw: s.elw.clone(),
        }
    }
    /// `amTot`
    pub fn total(l: &[Rekap]) -> Rekap {
        let j = |f: fn(&Rekap) -> f64| l.iter().fold(0.0, |a, r| a + f(r));
        let n = |f: fn(&Rekap) -> usize| l.iter().map(f).sum();
        let (t, mo, ma) = (j(|r| r.t), j(|r| r.mo), j(|r| r.ma));
        let mut s = IndexMap::<String, [f64; 2]>::new();
        for r in l {
            for (a, g) in &r.el {
                // nol dianggap belum ada, seperti `elw` di HTML
                let w = r.elw.get(a).filter(|w| w.is_finite()).map_or(r.t, |w| if r.t != 0.0 { w.min(r.t) } else { *w });
                if g.is_finite() && w > 0.0 {
                    let q = s.entry(a.clone()).or_default();
                    *q = [q[0] + g * w, q[1] + w];
                }
            }
        }
        Rekap {
            b: [f64::NAN; 2],
            np: n(|r| r.np),
            vol: j(|r| r.vol),
            vol_pol: j(|r| r.vol_pol),
            t,
            go: bagi(mo, t),
            ga: bagi(ma, t),
            mo,
            ma,
            tu: j(|r| r.tu),
            ne: n(|r| r.ne),
            nf: n(|r| r.nf),
            n: n(|r| r.n),
            nama: vec![],
            penuh: false,
            el: s.iter().map(|(a, q)| (a.clone(), q[0] / q[1])).collect(),
            elw: s.iter().map(|(a, q)| (a.clone(), q[1])).collect(),
        }
    }
    pub fn pct(&self) -> f64 {
        if self.t != 0.0 { self.tu / self.t * 100.0 } else { 0.0 }
    }
    pub fn selisih(&self) -> f64 {
        self.ga - self.go
    }
    pub fn selisih_pct(&self) -> f64 {
        if self.go >= 0.01 { (self.ga - self.go) / self.go * 100.0 } else { f64::NAN }
    }
    /// `amD2`
    pub fn selisih_teks(&self) -> String {
        let q = |v: f64, d: usize| format!("{}{}", if v > 0.0 { "+" } else { "" }, to_fixed(v, d));
        let (a, p) = (self.selisih(), self.selisih_pct());
        let kiri = if a.is_finite() { q(a, 3) } else { "-".into() };
        if p.is_finite() { format!("{kiri} ({}%)", q(p, 0)) } else { kiri }
    }
    pub fn kadar(&self, a: &str) -> f64 {
        self.el.get(a).copied().unwrap_or(f64::NAN)
    }
}

/// Semua yang dibutuhkan register dan ekspornya.
#[derive(Clone, Copy)]
pub struct Konteks<'a> {
    pub am: &'a AsMined,
    pub m: &'a Model,
    pub u: &'a Atur,
    pub s: &'a Setelan,
    pub zona: &'a str,
    pub mesh: &'a [Arc<Mesh>],
    pub hasil: &'a [Hasil],
    pub sampel: &'a Sampel,
    pub kisi: Kisi,
    pub jam: i64,
}
impl<'a> Konteks<'a> {
    pub fn zona_nama(&self) -> String {
        zona_nama(self.s, self.zona)
    }
    /// setelan SG, lantai, dan atap saat ini
    pub fn kunci_kini(&self) -> String {
        let r = &self.am.reg;
        self.am.kunci_hitung(self.s.surpac, self.u, self.m, self.mesh.iter().find(|x| r.atap == super::Atap::Dtm && x.nama == r.rf_model).map(|x| &**x))
    }
    fn info(&self, x: &'a Poligon, kini: &str, nomor: &BTreeMap<i64, String>) -> Info<'a> {
        let (r, s) = (&self.am.reg, x.st.as_ref());
        let terkunci = self.am.data.terkunci(x);
        let beku = x.beku.as_ref().filter(|_| terkunci);
        let sn = s.filter(|s| s.n > 0);
        let q = |f: fn(&Stat) -> f64| sn.map_or(f64::NAN, f);
        let (g, sx) = (q(|s| s.ga), q(|s| s.sx));
        let oto = r.kode_otomatis(x.st.as_ref());
        let (ore, akhir, dr) = if let Some(b) = beku {
            (b.ore.clone(), super::akhiran(&b.ore), Tujuan { kode: b.tujuan.clone(), lokasi: b.lokasi.clone(), jenis: b.jenis_lokasi.clone(), ..Default::default() })
        } else {
            let (ore, akhir, t) = r.kode_ore(x);
            (ore, akhir, t.unwrap_or_default())
        };
        let cm = &ore[..ore.len() - akhir.len()];
        let c = s.filter(|_| g.is_finite()).and_then(|s| r.kelas_untuk(g, &s.syarat));
        let cc = r.kelas_kode(cm).or(c).unwrap_or(&r.waste);
        let luas = x.luas();
        let sv = s.filter(|s| s.v > 0.0);
        // sudah dihitung dan volumenya nol = 0 t; HTML memakai luas × tebal flitch. Yang belum dihitung tetap perkiraan.
        let bcm = s.map_or(luas * (x.b[0] - x.b[1]), |s| if s.v > 0.0 { s.v } else { 0.0 });
        let sg = sv.map(|s| s.t / s.v).or(s.map(|s| s.sg).filter(|v| *v >= 0.0)).unwrap_or(self.u.sg_pengganti());
        let ton_model = sv.map_or(bcm * sg, |s| s.t);
        let no = beku.map_or(x.no.unwrap_or(cc.no), |b| b.no);
        let mut o = Info {
            x,
            jenis: if akhir.is_empty() { cm.into() } else { format!("{akhir}-{cm}") },
            ore_otomatis: oto,
            tujuan: dr.kode,
            lokasi: dr.lokasi,
            jenis_lokasi: dr.jenis,
            dens: x.dens.unwrap_or(sg),
            sg,
            luas,
            bcm,
            ton: x.dens.map_or(ton_model, |d| bcm * d),
            ton_model,
            ga: g,
            go: q(|s| s.go),
            ag: q(|s| s.ag),
            sx,
            no,
            warna: if x.warna.is_empty() { nomor.get(&no).unwrap_or(&cc.warna).clone() } else { x.warna.clone() },
            pct: s.filter(|s| s.t != 0.0 && !s.t.is_nan()).map_or(0.0, |s| s.tu / s.t * 100.0),
            kode: String::new(),
            kembar: false,
            lama: s.is_some_and(|s| s.kunci != format!("{kini}{}", self.am.kunci_bawah(x))),
            terkunci,
            susulan: false,
            ore,
        };
        o.lama &= !o.terkunci;
        o.susulan = !o.terkunci && self.am.data.kunci.contains_key(&x.hari_shift());
        o.kode = beku.map_or_else(|| self.kode(&o), |b| b.kode.clone());
        o
    }
    /// `amCode`
    fn kode(&self, o: &Info) -> String {
        let x = o.x;
        if !x.kode.trim().is_empty() {
            return x.kode.trim().into();
        }
        let ada = |v: &str, d: &str| if v.is_empty() { d.to_string() } else { v.to_string() };
        let t = [
            ("{PIT}", ada(&x.pit, &self.zona_nama())),
            ("{RL}", rl_nama(x.b[0])),
            ("{TOP}", rl_nama(x.b[0])),
            ("{BOT}", rl_nama(x.b[1])),
            ("{BLOCK}", ada(&x.blok, "?")),
            ("{DDMM}", ddmm(&x.tanggal)),
            ("{DATE}", x.tanggal.replace('-', "").chars().skip(2).collect()),
            ("{SHIFT}", x.shift.clone()),
            ("{ORE}", o.ore.clone()),
            ("{DEST}", ada(&o.tujuan, "?")),
            ("{SID}", o.no.to_string()),
        ]
        .iter()
        .fold(self.am.reg.templat.clone(), |t, (k, v)| t.replacen(k, v, 1));
        t.split_whitespace().collect()
    }
    /// `amAllInfo`: semua poligon; kode kembar diberi akhiran _2, _3, …
    pub fn semua(&self) -> Vec<Info<'a>> {
        let (kini, nomor) = (self.kunci_kini(), self.daftar_nomor());
        let mut l: Vec<Info<'a>> = self.am.data.poligon.iter().map(|x| self.info(x, &kini, &nomor)).collect();
        let beku = |o: &Info| o.terkunci && o.x.beku.is_some();
        // kode yang sudah dilaporkan tidak bergeser; poligon lain yang mengalah
        let mut lihat: HashMap<String, usize> = l.iter().filter(|o| beku(o)).map(|o| (o.kode.to_uppercase(), 1)).collect();
        for o in l.iter_mut().filter(|o| !beku(o)) {
            let k = o.kode.to_uppercase();
            if !lihat.contains_key(&k) {
                lihat.insert(k, 1);
                continue;
            }
            o.kembar = true;
            let asal = std::mem::take(&mut o.kode);
            while o.kode.is_empty() || lihat.contains_key(&o.kode.to_uppercase()) {
                let n = lihat.get_mut(&k).unwrap();
                *n += 1;
                o.kode = format!("{asal}_{n}");
            }
        }
        l
    }
    /// `AMK.bekukan`: poligon terkunci yang isian laporannya belum dibekukan
    pub fn perlu_beku(&self) -> Vec<(String, super::Beku)> {
        let l = self.semua().into_iter().filter(|o| o.terkunci && o.x.beku.is_none() && o.st().is_some());
        l.map(|o| (o.x.id.clone(), super::Beku { kode: o.kode, ore: o.ore, tujuan: o.tujuan, lokasi: o.lokasi, jenis_lokasi: o.jenis_lokasi, no: o.no })).collect()
    }
    /// contoh kode untuk templat yang sedang ditulis
    pub fn contoh_kode(&self) -> String {
        let r = &self.am.reg;
        let ada = |v: &str, d: &str| if v.is_empty() { d.to_string() } else { v.to_string() };
        let x = Poligon { pit: ada(&r.pit, "P1"), b: [240.0, 238.5], blok: "15".into(), tanggal: r.tanggal.clone(), shift: r.shift.clone(), ..Default::default() };
        let q = Konteks { ..*self };
        let mut o = q.info_contoh(&x);
        (o.ore, o.tujuan, o.no) = ("LGSF".into(), "SPL".into(), 14);
        q.kode(&o)
    }
    fn info_contoh<'b>(&self, x: &'b Poligon) -> Info<'b>
    where
        'a: 'b,
    {
        let k: Konteks<'b> = *self;
        k.info(x, "", &BTreeMap::new())
    }
    /// `SWN.am`: daftar nomor → warna untuk as-mined
    pub fn daftar_nomor(&self) -> BTreeMap<i64, String> {
        daftar_nomor(self.am, self.s)
    }
    /// poligon tercetak yang sudah dihitung, urutan register (`amRegRows`)
    pub fn register(&self, saring: &Saring) -> Vec<Info<'a>> {
        let r = saring.rentang();
        let mut l: Vec<Info> = self
            .semua()
            .into_iter()
            .filter(|i| i.cetak() && i.st().is_some())
            .filter(|i| r.as_ref().is_none_or(|r| saring.kena(r, i.x)))
            .collect();
        l.sort_by(|a, b| b.x.b[0].total_cmp(&a.x.b[0]).then_with(|| banding_lokal(&a.kode, &b.kode)));
        l
    }
    /// elemen laporan selain kadar utama
    fn elemen_lain(&self) -> Vec<String> {
        elemen::daftar(self.m, &self.u.sg_kol, &self.am.par.attr, &self.u.centang(self.m)).split_off(1)
    }
    /// `amElReg`: kolom tambahan register, di luar Ag dan sulfida
    pub fn elemen_register(&self) -> Vec<String> {
        self.elemen_lain().into_iter().filter(|a| *a != self.am.reg.ag && *a != self.am.reg.sulfida).collect()
    }
    /// `amElCols`: elemen di ringkasan PDF
    pub(crate) fn elemen_ringkasan(&self) -> Vec<String> {
        let mut l = elemen::daftar(self.m, &self.u.sg_kol, &self.am.par.attr, &self.u.centang(self.m));
        for a in [&self.am.reg.ag, &self.am.reg.sulfida] {
            if !a.is_empty() && !l.contains(a) && self.m.num.contains_key(a) {
                l.insert(1, a.clone());
            }
        }
        l
    }
    pub fn sg_teks(&self) -> String {
        sg_teks(self.u, self.m)
    }
    pub(crate) fn nama_model(&self) -> &str {
        self.m.mdl["file"].as_str().filter(|f| !f.is_empty()).unwrap_or(&self.m.nama)
    }
    pub fn judul(&self) -> Vec<String> {
        let u = self.u.satuan();
        let satu = |a: &String| {
            let s = el_unit(a, &u);
            if s.is_empty() { format!("GC {a}") } else { format!("GC {a} ({s})") }
        };
        JUDUL.iter().map(|j| j.to_string()).chain(self.elemen_register().iter().map(satu)).collect()
    }
    pub fn baris(&self, l: &[Info]) -> Vec<Vec<Isi>> {
        use Isi::{N, T};
        let (el, sg, z) = (self.elemen_register(), self.sg_teks(), self.zona_nama());
        let ada = |v: f64, d: usize| if v.is_finite() { N(r_fixed(v, d)) } else { T(String::new()) };
        l.iter()
            .map(|i| {
                let (x, s) = (i.x, i.st().unwrap());
                let nominal = if i.nominal() { format!("{}[LANTAI NOMINAL]", if x.ket.is_empty() { "" } else { " " }) } else { String::new() };
                let t = |v: &str| T(v.into());
                let mut r = vec![
                    T(i.kode.clone()), N(r_fixed(i.bcm, 1)), x.dens.map_or(t(""), N), N(if i.ga.is_finite() { r_fixed(i.ga, 2) } else { 0.0 }), ada(i.ag, 2), ada(i.sx, 2), N(r_fixed(i.ton_model, 0)), ada(i.go, 2), t(""), t(""),
                    T(format!("{}{nominal}", x.ket)), T(if x.pit.is_empty() { z.clone() } else { x.pit.clone() }), T(fmt(x.b[0])), t(&x.blok), T(format!("{}{}", ddmm(&x.tanggal), x.shift)), t(&i.ore), t(&i.tujuan),
                    T(tanggal_teks(&x.tanggal)), t(shift_teks(&x.shift)), t(&i.jenis), t(&i.lokasi), t(&i.jenis_lokasi), N(r_fixed(i.dens, 2)), N(r_fixed(i.ton, 1)), N(r_fixed(i.luas, 1)), N(x.b[0]), N(x.b[1]), N(i.no as f64), t(&i.warna),
                    N(s.n as f64), N(r_fixed(i.pct, 0)), ada(i.ga * i.ton, 1), T(s.waktu.chars().take(16).collect::<String>().replacen('T', " ", 1)), t(cara_teks(s.surpac)), T(sg.clone()), t(if i.lama { "YA" } else { "" }),
                ];
                r.extend(el.iter().map(|a| ada(i.el(a), 4)));
                r
            })
            .collect()
    }
    fn akhiran(&self) -> String {
        let p = &self.am.par.periode;
        format!("{}_{}", aman(&if self.am.reg.pit.is_empty() { self.zona_nama() } else { self.am.reg.pit.clone() }), if p.is_empty() { waktu::tanggal(self.jam) } else { aman(p) })
    }
    fn periode(&self) -> String {
        aman(if self.am.par.periode.is_empty() { "periode" } else { &self.am.par.periode })
    }
    /// `amRegCsv`
    pub fn register_csv(&self, l: &[Info]) -> ekspor::Hasil {
        let (koma, p) = (self.am.reg.sep_id, if self.am.reg.sep_id { ';' } else { ',' });
        let satu = |r: Vec<Isi>| r.iter().map(|v| v.teks(koma, p)).collect::<Vec<_>>().join(&p.to_string()) + "\r\n";
        let t: String = std::iter::once(self.judul().into_iter().map(Isi::T).collect()).chain(self.baris(l)).map(satu).collect();
        (format!("Register_AsMined_{}.csv", self.akhiran()), format!("\u{feff}{t}").into_bytes())
    }
    /// `amRegCopy`: kolom isian A–H untuk ditempel ke Excel
    pub fn register_tempel(&self, l: &[Info]) -> String {
        let satu = |v: &Isi| match v {
            Isi::N(_) => v.teks(self.am.reg.sep_id, '\t'),
            Isi::T(t) => regex::Regex::new(r"[\t\r\n]+").unwrap().replace_all(t, " ").into_owned(),
        };
        self.baris(l).iter().map(|r| r[..8].iter().map(satu).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\r\n")
    }
    fn tercetak(&self) -> Vec<Info<'a>> {
        let mut l: Vec<Info> = self.semua().into_iter().filter(Info::cetak).collect();
        l.sort_by_key(|i| i.no);
        l
    }
    /// `amStr`: string tertutup di RL bawah, D1 = kode, D2 = ore, D3 = tujuan; ditambah `.ssi`
    pub fn str(&self) -> Vec<ekspor::Hasil> {
        let l = self.tercetak();
        if l.is_empty() {
            return vec![];
        }
        let n = format!("AsMined_{}", self.akhiran());
        let hari = waktu::tanggal(self.jam);
        let p = &self.am.par.periode;
        let mut t = format!("AsMined_{},{},,", if p.is_empty() { &hari } else { p }, waktu::lembar(self.jam));
        if self.s.ssi_ikut && t.matches(',').count() == 3 {
            t += &format!("SSI_STYLES:{n}.ssi");
        }
        t += "\r\n0,           0.000,           0.000,           0.000,           0.000,           0.000,           0.000\r\n";
        for i in &l {
            for q in i.x.titik.iter().chain(i.x.titik.first()) {
                t += &format!("{}, {}, {}, {}, {}, {}, {}\r\n", i.no, to_fixed(q[1], 3), to_fixed(q[0], 3), to_fixed(i.x.b[1], 3), i.kode, i.ore, i.tujuan);
            }
            t += "0, 0.000, 0.000, 0.000,\r\n";
        }
        t += "0, 0.000, 0.000, 0.000, END\r\n";
        let mut o = vec![(format!("{n}.str"), t.into_bytes())];
        let g = self.garis(&l);
        o.extend(ekspor::ssi(self.s, &g.iter().collect::<Vec<_>>(), &n));
        o
    }
    /// poligon sebagai string di RL bawah flitch
    pub(crate) fn garis(&self, l: &[Info]) -> Vec<Garis> {
        l.iter().map(|i| Garis::baru(i.no, i.ore.clone(), true, i.x.titik.iter().map(|q| [q[0], q[1], i.x.b[1]]).collect(), i.warna.clone(), format!("am_{}", i.x.id), serde_json::Value::Null)).collect()
    }
    /// `amDxf`
    pub fn dxf(&self) -> Option<ekspor::Hasil> {
        let l = self.tercetak();
        let g = self.garis(&l);
        (!l.is_empty()).then(|| (format!("AsMined_{}.dxf", self.akhiran()), ekspor::dxf(&g.iter().collect::<Vec<_>>(), [0.0; 2], true)))
    }

    // ---------------------------------------------------------------- rekonsiliasi
    pub fn rekap(&self) -> Vec<Rekap> {
        let mut l: Vec<Rekap> = self.hasil.iter().map(Rekap::dari).collect();
        l.sort_by(|a, b| b.b[0].total_cmp(&a.b[0]));
        l
    }
    /// `amSrcTxt`
    pub(crate) fn sumber(&self) -> String {
        let d = &self.am.data;
        let l: Vec<String> = [("Channel sampling", &d.channel), ("Bor grade control", &d.bor)]
            .iter()
            .filter(|s| s.1 != &super::sampel::Set::default())
            .map(|(n, s)| format!("{n}: {}", s.berkas.iter().filter(|n| !n.is_empty()).cloned().collect::<Vec<_>>().join(" / ")))
            .collect();
        if l.is_empty() { "-".into() } else { l.join("; ") }
    }
    pub(crate) fn elemen_rekap(&self) -> Vec<String> {
        self.elemen_lain()
    }
    /// `amCsv`
    pub fn rekon_csv(&self) -> ekspor::Hasil {
        let (l, p, u) = (self.rekap(), &self.am.par, self.u.satuan());
        let (el, t) = (self.elemen_lain(), Rekap::total(&l));
        let logam: Vec<&String> = el.iter().filter(|a| !el_met_u(a, &u).is_empty()).collect();
        let a = &p.attr;
        let mut o = format!(
            "Periode,Flitch_RL_atas,Flitch_RL_bawah,Boundary,Metode,Sub_blok,Diperbarui,Warisan_GC,Ton_diperbarui_pct,Volume_m3,Ton,{a}_resmi,{a}_asmined,Selisih_grade,Selisih_grade_pct,Metal_resmi_g,Metal_asmined_g"
        );
        for a in &el {
            let s = el_unit(a, &u);
            o += &format!(",{a}{}", if s.is_empty() { String::new() } else { format!("_{}", s.replacen('/', "p", 1).replacen('%', "pct", 1)) });
        }
        logam.iter().for_each(|a| o += &format!(",Metal_{a}_{}", el_met_u(a, &u)));
        let elemen = |r: &Rekap, w: &dyn Fn(&str) -> f64| {
            let q = |v: f64, d: usize| if v.is_finite() { to_fixed(v, d) } else { String::new() };
            el.iter().map(|a| q(r.kadar(a), 4)).chain(logam.iter().map(|a| q(el_met(a, r.kadar(a), w(a), &u), 3))).map(|v| format!(",{v}")).collect::<String>()
        };
        let angka_ = |r: &Rekap| {
            [
                r.n.to_string(), r.ne.to_string(), r.nf.to_string(), to_fixed(r.pct(), 1), to_fixed(r.vol, 2), to_fixed(r.t, 2), f(r.go, 4), f(r.ga, 4), f(r.selisih(), 4), f(r.selisih_pct(), 1), to_fixed(r.mo, 2), to_fixed(r.ma, 2),
            ]
            .join(",")
        };
        for r in &l {
            let w = |a: &str| r.elw.get(a).copied().filter(|w| *w != 0.0 && !w.is_nan()).unwrap_or(r.t);
            o += &format!("\r\n{},{},{},\"{}\",{},{}{}", p.periode, angka(r.b[0]), angka(r.b[1]), r.nama.join("; "), if r.penuh { "Estimasi ulang penuh" } else { "Update model GC" }, angka_(r), elemen(r, &w));
        }
        let w = |a: &str| t.elw.get(a).copied().unwrap_or(f64::NAN);
        o += &format!("\r\nTOTAL,,,{},,{}{}\r\n", t.np, angka_(&t), elemen(&t, &w));
        let q = angka;
        o += &format!(
            "\r\nParameter,{},sferis isotropik,C0={},C1={},a={} m,radius={} m,min={},maks={},komposit={} m,top-cut={},diskretisasi={}^3\r\nData,{} lubang/channel,{} komposit,\"{}\"\r\n",
            if p.penuh { "Ordinary Kriging penuh" } else { "Update model GC (simple kriging residual)" },
            q(p.c0), q(p.c1), q(p.a), q(p.radius), q(p.min), q(p.maks), q(p.komposit),
            p.top_cut.filter(|t| *t != 0.0).map_or("tidak".into(), q),
            q(p.nd), self.sampel.lubang.len(), self.sampel.komposit.len(), self.sumber()
        );
        (format!("AsMined_Report_{}.csv", self.periode()), o.into_bytes())
    }
    /// `amCells`: fraksi dan volume ikut, karena DX/DY/DZ adalah ukuran sel penuh
    pub fn sel_csv(&self) -> ekspor::Hasil {
        let a = &self.am.par.attr;
        let mut o = format!("X,Y,Z,DX,DY,DZ,FRAKSI,VOLUME,Flitch,{a}_resmi,{a}_asmined,Sumber,Koreksi,N_sampel,Jarak_terdekat,KV,Ton\r\n");
        let (d, v) = (self.kisi.d.map(angka).join(","), self.kisi.volume());
        for r in self.hasil {
            let k = format!("{}_{}", fmt(r.b[0]), fmt(r.b[1]));
            for c in &r.sel {
                let sumber = match (c.est, r.penuh) {
                    (false, _) => "warisan GC",
                    (_, true) => "estimasi",
                    _ => "diperbarui",
                };
                o += &format!(
                    "{},{d},{},{},{k},{},{},{sumber},{},{},{},{},{}\r\n",
                    c.p.map(|v| to_fixed(v, 3)).join(","), to_fixed(c.f, 6), to_fixed(v * c.f, 4), f(c.go, 4), f(c.g, 4), f(c.koreksi, 4), c.ns, f(c.dmin, 2), f(c.kv, 4), to_fixed(c.t, 3)
                );
            }
        }
        (format!("AsMined_SubBlok_{}.csv", self.periode()), o.into_bytes())
    }
    /// `amAuditCsv`: tiap blok model yang menyusun poligon
    pub fn audit_csv(&self) -> Option<ekspor::Hasil> {
        let l: Vec<Info> = self.semua().into_iter().filter(|i| i.cetak() && i.st().is_some()).collect();
        if l.is_empty() {
            return None;
        }
        let (m, u, r) = (self.m, self.u, &self.am.reg);
        let p = if r.sep_id { ";" } else { "," };
        let g = |v: f64, d: usize| {
            let t = if v.is_finite() { to_fixed(v, d) } else { String::new() };
            if r.sep_id { t.replacen('.', ",", 1) } else { t }
        };
        let no: HashMap<&str, usize> = l.iter().enumerate().map(|(k, i)| (i.x.id.as_str(), k)).collect();
        #[derive(Default)]
        struct A {
            q: usize,
            blok: Option<u32>,
            n: usize,
            f: f64,
            v: f64,
            t: f64,
            ga: f64,
            go: f64,
            ne: usize,
        }
        let mut a = IndexMap::<String, A>::new();
        let v0 = self.kisi.volume();
        for h in self.hasil {
            for c in &h.sel {
                let id = h.id(c);
                let Some(&q) = no.get(id) else { continue };
                let o = a.entry(format!("{id}|{}", c.blok.map_or("-1".into(), |b| b.to_string()))).or_insert_with(|| A { q, blok: c.blok, ..Default::default() });
                o.n += 1;
                o.v += v0 * c.f;
                o.t += c.t;
                o.f += c.f;
                if c.g.is_finite() {
                    o.ga += c.g * c.t;
                }
                if c.go.is_finite() {
                    o.go += c.go * c.t;
                }
                o.ne += c.est as usize;
            }
        }
        a.sort_keys();
        let (sg_asli, sg, at) = (m.num.get(&u.sg_kol), u.sg_blok(m), &self.am.par.attr);
        let mut o = vec![[
            "Kode Poligon", "X blok", "Y blok", "Z blok", "DX", "DY", "DZ", &format!("{} asli", if u.sg_kol.is_empty() { "SG" } else { &u.sg_kol }), "SG dipakai", "Sub-blok", "Fraksi sub-blok", "Volume (m3)", "Ton", &format!("{at} model"),
            &format!("{at} as-mined"), "Sub-blok data baru", "Titik tengah blok di dalam (Surpac)", "Catatan",
        ]
        .join(p)];
        for s in a.values() {
            let q = &l[s.q];
            let Some(i) = s.blok.map(|b| b as usize) else {
                o.push([&q.kode, "", "", "", "", "", "", "", "", &s.n.to_string(), &g(s.f, 4), &g(s.v, 4), &g(s.t, 4), "", "", "0", "", "Di luar sebaran BM GC (tanpa kadar)"].join(p));
                continue;
            };
            let raw = sg_asli.map_or(f64::NAN, |s| s[i] as f64);
            let di = (crate::poligon::di_garis(&q.x.titik, m.x[i], m.y[i]) || crate::poligon::dalam(&q.x.titik, m.x[i], m.y[i])) && m.z[i] > q.x.b[1] + 1e-9 && m.z[i] <= q.x.b[0] + 1e-9;
            let mut r = vec![q.kode.clone()];
            r.extend([m.x[i], m.y[i], m.z[i], m.sx[i] as f64, m.sy[i] as f64, m.sz[i] as f64].map(|v| g(v, 3)));
            r.extend([g(raw, 4), g(sg(i), 4), s.n.to_string(), g(s.f, 4), g(s.v, 4), g(s.t, 4), g(bagi(s.go, s.t), 4), g(bagi(s.ga, s.t), 4), s.ne.to_string()]);
            r.push(if di { "Ya" } else { "Tidak" }.into());
            r.push(if sg_asli.is_some() && !(raw > 0.0 && raw.is_finite()) { "SG<=0" } else { "" }.into());
            o.push(r.join(p));
        }
        o.push(String::new());
        o.push(["RINGKASAN", "Flitch", "BCM", "Ton", "Densitas", "Densitas override", &format!("{at} model"), &format!("{at} as-mined"), "Metal (g)", "Metode tonase", "Aturan SG", "Perlu hitung ulang"].join(p));
        for q in &l {
            let b = q.x.b;
            o.push(
                [
                    q.kode.clone(), format!("{}-{}", fmt(b[0]), fmt(b[1])), g(q.bcm, 2), g(q.ton, 2), g(q.ton / q.bcm, 4), q.x.dens.map_or(String::new(), angka), g(q.go, 4), g(q.ga, 4), g(q.ga * q.ton, 2),
                    cara_teks(q.st().unwrap().surpac).into(), self.sg_teks(), if q.lama { "YA" } else { "" }.into(),
                ]
                .join(p),
            );
        }
        o.push(String::new());
        o.push(format!(
            "Model: {}{p}grid sub-blok {} m{p}metode estimasi: {}{p}dibuat {}",
            self.nama_model(), self.kisi.d.map(angka).join("x"), if self.am.par.penuh { "OK penuh" } else { "Update model GC" }, waktu::id(self.jam)
        ));
        Some((format!("Audit_AsMined_{}.csv", self.akhiran()), format!("\u{feff}{}\r\n", o.join("\r\n")).into_bytes()))
    }
    /// `amMdl` bisa dibuat: model resmi dari `.mdl` dan sub-bloknya kelipatan blok induk
    pub fn bisa_mdl(&self) -> bool {
        self.kisi.tingkat.is_some() && crate::model::baca_ta(&self.m.mdl["hraw"]).is_ok()
    }
    /// `amMdl`: sub-blok as-mined semua flitch dengan atribut block model; kadar utama = hasil as-mined
    pub fn mdl(&self) -> Option<ekspor::Hasil> {
        let (m, l0) = (self.m, self.kisi.tingkat?);
        let kepala: Vec<u8> = crate::model::baca_ta(&m.mdl["hraw"]).ok()?.into_iter().map(|v| v as u8).collect();
        let ada = |k: &str| m.mdl[k].as_u64().map(|v| v as usize);
        let (na, nb) = (ada("nmA")?, ada("nmB")?);
        let asal = m.mdl["file"].as_str().filter(|f| !f.is_empty()).unwrap_or(if m.nama.is_empty() { "bm" } else { &m.nama });
        let asal = if asal.to_lowercase().ends_with(".mdl") { &asal[..asal.len() - 4] } else { asal };
        let p = &self.am.par.periode;
        let nm = format!("asmined_{}_{asal}", if p.is_empty() { waktu::iso(self.jam)[..7].to_string() } else { p.clone() });
        let nm = regex::Regex::new("[^A-Za-z0-9_.-]+").unwrap().replace_all(&nm, "_").into_owned();
        let mut o: Vec<u8> = vec![];
        o.extend(&kepala[..na]);
        o.extend(format!("{nm}.mdl").bytes());
        o.extend(&kepala[nb..]);
        // Surpac hanya membaca 1 blok bila tingkat octree kurang dari 10: induk dibesarkan, posisi dan ukuran blok tetap
        let p = na + nm.len() + 4 + 2;
        let tertulis = i32::from_be_bytes(o[p + 4..p + 8].try_into().unwrap()).max(0) as u32;
        let naik = 10u32.saturating_sub(tertulis.max(l0));
        let l = l0 + naik;
        if naik > 0 {
            o[p + 4..p + 8].copy_from_slice(&10i32.to_be_bytes());
            o[p + 8..p + 12].copy_from_slice(&10i32.to_be_bytes());
            for r in o[p + 36..p + 60].chunks_exact_mut(8) {
                let v = f64::from_be_bytes((&*r).try_into().unwrap()) * 2f64.powi(naik as i32);
                r.copy_from_slice(&v.to_be_bytes());
            }
        }
        // sel yang sama di dua flitch / poligon: yang terakhir dipakai
        let mut sel = IndexMap::<[i32; 3], &super::hitung::Sel>::new();
        self.hasil.iter().flat_map(|h| &h.sel).for_each(|c| {
            sel.insert(c.i, c);
        });
        if sel.is_empty() {
            return None;
        }
        let digit = |c: &super::hitung::Sel, t: u32| {
            let s = l - t;
            ((c.i[0] >> s & 1) << 2 | (c.i[1] >> s & 1) << 1 | (c.i[2] >> s & 1)) as u64
        };
        let mut c: Vec<(u128, &super::hitung::Sel)> = sel.into_values().map(|c| ((1..=l).fold(0u128, |k, t| k * 8 + digit(c, t) as u128), c)).collect();
        c.sort_by_key(|q| q.0);
        struct Kolom<'a> {
            tipe: i64,
            bawaan: f64,
            teks: String,
            utama: bool,
            num: Option<&'a Vec<f32>>,
            kat: Option<&'a crate::model::Kategori>,
        }
        let kolom: Vec<Kolom> = m.mdl["st"]
            .as_array()?
            .iter()
            .map(|a| {
                let n = a["name"].as_str().unwrap_or_default();
                Kolom { tipe: a["type"].as_i64().unwrap_or(2), bawaan: super::nan(a.get("def")), teks: super::teks(a.get("def")), utama: n == self.am.par.attr, num: m.num.get(n), kat: m.kat.get(n) }
            })
            .collect();
        let mut kode = HashMap::<String, i32>::new();
        for (_, c) in &c {
            let (mut dg, mut d49, mut lo) = (0u64, 0u64, 0u64);
            for t in 1..=l {
                let d = digit(c, t);
                match t {
                    1..=3 => dg |= d << (3 * (t - 1)),
                    4..=9 => d49 += d << (3 * (t - 4)),
                    _ => lo += d << (3 * (t - 10)),
                }
            }
            o.extend(((d49 * 16384 + dg * 32 + l as u64) as u32).to_be_bytes());
            o.extend((lo as u32).to_be_bytes());
            for a in &kolom {
                if a.tipe == 3 {
                    let s = match (a.kat, c.blok) {
                        (Some(k), Some(b)) if k.kode[b as usize] != KOSONG => k.kamus[k.kode[b as usize] as usize].clone(),
                        _ => a.teks.clone(),
                    };
                    let n = kode.len() as i32 + 1;
                    match kode.get(&s) {
                        Some(k) => o.extend(k.to_be_bytes()),
                        None => {
                            o.extend((-n).to_be_bytes());
                            o.extend(s.bytes());
                            o.push(0);
                            kode.insert(s, n);
                        }
                    }
                    continue;
                }
                let v = if a.utama { c.g } else { a.num.zip(c.blok).map_or(f64::NAN, |(n, b)| n[b as usize] as f64) };
                let v = if v.is_finite() { v } else if a.bawaan.is_nan() { 0.0 } else { a.bawaan };
                if a.tipe == 1 { o.extend((crate::flitch::bulat(v) as i32).to_be_bytes()) } else { o.extend(v.to_be_bytes()) }
            }
        }
        o.extend([255, 255, 255, 224, 255, 255, 255, 255]);
        Some((format!("{nm}.mdl"), o))
    }
}

/// `SWN.am`
pub fn daftar_nomor(am: &AsMined, s: &Setelan) -> BTreeMap<i64, String> {
    let mut m = BTreeMap::new();
    let r = &am.reg;
    let situs = s.situs();
    let l = r.kelas.iter().chain([&r.waste]).map(|q| (q.no, &q.warna)).chain(r.warna_nomor.iter().map(|(n, c)| (*n, c))).chain(situs.iter().flat_map(|g| g.nomor.iter().map(|(n, c)| (*n, c))));
    for (n, c) in l.filter(|q| q.0 > 0 && !q.1.is_empty()) {
        m.entry(n).or_insert_with(|| c.trim().to_lowercase());
    }
    m
}
impl AsMined {
    /// `SWN.setAm`: warna sebuah nomor
    pub fn setel_nomor(&mut self, n: i64, c: &str) {
        if n <= 0 {
            return;
        }
        let mut kena = false;
        for q in self.reg.kelas.iter_mut().chain([&mut self.reg.waste]).filter(|q| q.no == n) {
            q.warna = c.into();
            kena = true;
        }
        if !kena || self.reg.warna_nomor.contains_key(&n) {
            self.reg.warna_nomor.insert(n, c.into());
        }
    }
}
/// `SWN.cek` untuk poligon yang diekspor: nomor yang dipakai lebih dari satu warna
pub fn bentrok(k: &Konteks) -> BTreeMap<i64, IndexMap<String, usize>> {
    let g = k.garis(&k.semua().into_iter().filter(Info::cetak).collect::<Vec<_>>());
    warna::bentrok(&g, &(0..g.len()).collect::<Vec<_>>())
}
/// `SWN.perbaiki` as-mined: `(id poligon, nomor baru)` dan nomor-warna yang harus didaftarkan
pub fn perbaikan(k: &Konteks) -> (Vec<(String, i64)>, Vec<(i64, String)>) {
    let l: Vec<Info> = k.semua().into_iter().filter(Info::cetak).collect();
    let asal: Vec<(i64, String)> = l.iter().map(|i| (i.no, i.warna.trim().to_lowercase())).collect();
    let (g, d) = warna::pisahkan(&asal, &bentrok(k), &k.daftar_nomor(), &k.s.gaya());
    (l.iter().zip(g).filter_map(|(i, n)| Some((i.x.id.clone(), n?))).collect(), d)
}
/// satuan elemen untuk tampilan
pub fn satuan(k: &Konteks) -> SatuanPengguna {
    k.u.satuan()
}
