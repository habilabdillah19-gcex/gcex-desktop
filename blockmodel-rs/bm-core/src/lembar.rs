//! Lembar Layout & Plot PDF: dig plan / oreblock per flitch (`lyPage`, `lySummary`, `layx_bm.js`) dan penulis PDF-nya (`lyPdf`).
//! Satuan lembar = mm, sumbu Y ke atas. Pratinjau di jendela dan PDF memakai daftar unsur yang sama.
use crate::digblock::dicetak;
use crate::ekspor::{Bahan as BahanEkspor, Hasil, aman};
use crate::flitch::Komposit;
use crate::js::{self, angka, to_fixed};
use crate::orto::Orto;
use crate::pilih::rgb;
use crate::poligon::{P2, batas, dalam};
use crate::satuan::{SatuanPengguna, el_f, el_met, el_met_f, el_met_u, el_unit};
use crate::strdb::Garis;
use crate::tin::js_hypot;
use crate::tonase::{Butir, Gabung, Hitung, Tonase, butir, fmt, rl_nama, zona_nama};
use crate::{tonase, waktu};
use indexmap::IndexMap;
use serde_json::{Map, Value, json};
use std::sync::Arc;

pub type Warna = [u8; 3];
pub(crate) const fn w(h: u32) -> Warna {
    [(h >> 16) as u8, (h >> 8) as u8, h as u8]
}
pub(crate) const HITAM: Warna = [0; 3];
pub(crate) const PUTIH: Warna = [255; 3];
pub(crate) const BINGKAI: Warna = w(0x2c3b57);
const CATATAN: Warna = w(0xb3261e);

pub const KERTAS: [(&str, [f64; 2]); 3] = [("A4", [297.0, 210.0]), ("A3", [420.0, 297.0]), ("A2", [594.0, 420.0])];
const SKALA: [f64; 22] = [50., 75., 100., 125., 150., 200., 250., 300., 400., 500., 600., 750., 1000., 1250., 1500., 2000., 2500., 3000., 4000., 5000., 7500., 10000.];

// ---------------------------------------------------------------- setelan
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Halaman {
    /// dig block yang berdempetan digabung di satu halaman
    Gabung,
    Satuan,
    Semua,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GayaGrid {
    Garis,
    Tambah,
    Tepi,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Catatan {
    pub teks: String,
    /// letak teks dan ujung panah, koordinat lapangan
    pub di: P2,
    pub ujung: P2,
    pub panah: bool,
}
/// Bagian `lay` untuk lembar; bagian flitch dan nama ada di `Setelan`.
#[derive(Debug, Clone, PartialEq)]
pub struct Tata {
    pub kertas: String,
    pub mendatar: bool,
    /// kosong = otomatis
    pub skala: Option<f64>,
    pub grid: Option<f64>,
    pub judul: String,
    pub perusahaan: String,
    pub departemen: String,
    pub nomor: String,
    pub logo: String,
    pub warna: String,
    /// `true` = warna mengikuti nomor string
    pub warna_string: bool,
    pub tebal: f64,
    pub halaman: Halaman,
    pub jarak: f64,
    pub titik: bool,
    pub blok: bool,
    pub pit: bool,
    pub topo: bool,
    pub orto: bool,
    pub bor: bool,
    pub lain: bool,
    pub utara: bool,
    pub batang: bool,
    pub legenda: bool,
    pub ringkasan: bool,
    pub label_elemen: bool,
    // ---- pengayaan (`lx`)
    pub kaya: bool,
    pub inset: bool,
    pub inset_topo: bool,
    pub kop: bool,
    pub dibuat: String,
    pub diperiksa: String,
    pub disetujui: String,
    pub revisi: String,
    pub koordinat: String,
    pub sumber: String,
    pub gaya_grid: GayaGrid,
    pub label_dalam: bool,
    pub patok: bool,
    pub geser: bool,
    /// geseran unsur, bagian dari lebar / tinggi bingkai
    pub letak: IndexMap<String, P2>,
    pub catatan: Vec<Catatan>,
}
impl Tata {
    /// `lay` project; yang tidak ada memakai bawaan `lyDef`
    pub fn dari(lay: Option<&Value>) -> Tata {
        let kosong = Map::new();
        let o = lay.and_then(Value::as_object).unwrap_or(&kosong);
        let t = |k: &str, b: &str| match o.get(k) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => angka(n.as_f64().unwrap()),
            _ => b.into(),
        };
        let ya = |k: &str, b: bool| o.get(k).map_or(b, |v| v.as_bool().unwrap_or(!v.is_null() && *v != json!(0) && *v != json!("")));
        let n = |v: &Value| v.as_f64().unwrap_or_else(|| v.as_str().map_or(f64::NAN, js::parse_float));
        // "auto" atau angka; angka yang tidak terbaca = nilai cadangan HTML
        let auto = |k: &str, min: f64, cadangan: f64| o.get(k).filter(|v| **v != "auto").map(|v| Some(n(v)).filter(|x| x.is_finite() && *x != 0.0).unwrap_or(cadangan).max(min));
        Tata {
            kertas: t("paper", "A4"),
            mendatar: o.get("orient").is_none_or(|v| v == "L"),
            skala: auto("scale", 1.0, 500.0),
            grid: auto("grid", 0.5, 10.0),
            judul: t("title", "Peta Oreblock {ZONE} {TOP} - {BOT}"),
            perusahaan: t("company", ""),
            departemen: t("dept", ""),
            nomor: t("planNo", ""),
            logo: t("logo", ""),
            warna: t("col", "#3ddc3d"),
            warna_string: o.get("colMode").is_none_or(|v| v == "str"),
            tebal: o.get("lw").map(n).filter(|v| v.is_finite()).unwrap_or(0.6),
            halaman: match o.get("mode").and_then(Value::as_str) {
                Some("one") => Halaman::Semua,
                Some("each") => Halaman::Satuan,
                _ => Halaman::Gabung,
            },
            jarak: o.get("gap").map_or(1.5, |v| Some(n(v)).filter(|v| v.is_finite()).unwrap_or(0.0).max(0.0)),
            titik: ya("num", true),
            blok: ya("blk", true),
            pit: ya("pit", true),
            topo: ya("topo", true),
            orto: ya("ortho", false),
            bor: ya("holes", true),
            lain: ya("others", true),
            utara: ya("north", true),
            batang: ya("bar", true),
            legenda: ya("legend", true),
            ringkasan: ya("sum", true),
            label_elemen: o.get("lblEl").is_none_or(|v| *v != false),
            kaya: o.get("lx").is_none_or(|v| *v != false),
            inset: ya("inset", true),
            inset_topo: o.get("insetSrc").is_some_and(|v| v == "topo"),
            kop: ya("kopX", true),
            dibuat: t("by", ""),
            diperiksa: t("chk", ""),
            disetujui: t("apr", ""),
            revisi: t("rev", "0"),
            koordinat: t("crs", ""),
            sumber: t("src", ""),
            gaya_grid: match o.get("gridStyle").and_then(Value::as_str) {
                Some("plus") => GayaGrid::Tambah,
                Some("edge") => GayaGrid::Tepi,
                _ => GayaGrid::Garis,
            },
            label_dalam: ya("lblIn", true),
            patok: ya("tKoord", true),
            geser: ya("drag", true),
            letak: o.get("pos").and_then(Value::as_object).into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), [v[0].as_f64()?, v[1].as_f64()?]))).collect(),
            catatan: o.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(|v| {
                let n = |k: &str| v[k].as_f64().unwrap_or(0.0);
                Some(Catatan { teks: v.as_object()?.get("txt").and_then(Value::as_str).unwrap_or("").into(), di: [n("x"), n("y")], ujung: [n("ax"), n("ay")], panah: v["arrow"] == true })
            }).collect(),
        }
    }
    /// Tulis ke `lay`; bidang milik `Setelan` tidak disentuh.
    pub fn catat(&self, l: &mut Map<String, Value>) {
        let auto = |v: Option<f64>| v.map_or(json!("auto"), |v| json!(angka(v)));
        let titik = |p: P2| p.map(js::nilai);
        for (k, v) in [
            ("paper", json!(self.kertas)),
            ("orient", json!(if self.mendatar { "L" } else { "P" })),
            ("scale", auto(self.skala)),
            ("grid", auto(self.grid)),
            ("title", json!(self.judul)),
            ("company", json!(self.perusahaan)),
            ("dept", json!(self.departemen)),
            ("planNo", json!(self.nomor)),
            ("logo", json!(self.logo)),
            ("col", json!(self.warna)),
            ("colMode", json!(if self.warna_string { "str" } else { "one" })),
            ("lw", js::nilai(self.tebal)),
            ("mode", json!(match self.halaman { Halaman::Gabung => "auto", Halaman::Satuan => "each", Halaman::Semua => "one" })),
            ("gap", js::nilai(self.jarak)),
            ("num", json!(self.titik)),
            ("blk", json!(self.blok)),
            ("pit", json!(self.pit)),
            ("topo", json!(self.topo)),
            ("ortho", json!(self.orto)),
            ("holes", json!(self.bor)),
            ("others", json!(self.lain)),
            ("north", json!(self.utara)),
            ("bar", json!(self.batang)),
            ("legend", json!(self.legenda)),
            ("sum", json!(self.ringkasan)),
            ("lblEl", json!(self.label_elemen)),
            ("lx", json!(self.kaya)),
            ("inset", json!(self.inset)),
            ("insetSrc", json!(if self.inset_topo { "topo" } else { "pit" })),
            ("kopX", json!(self.kop)),
            ("by", json!(self.dibuat)),
            ("chk", json!(self.diperiksa)),
            ("apr", json!(self.disetujui)),
            ("rev", json!(self.revisi)),
            ("crs", json!(self.koordinat)),
            ("src", json!(self.sumber)),
            ("gridStyle", json!(match self.gaya_grid { GayaGrid::Garis => "line", GayaGrid::Tambah => "plus", GayaGrid::Tepi => "edge" })),
            ("lblIn", json!(self.label_dalam)),
            ("tKoord", json!(self.patok)),
            ("drag", json!(self.geser)),
            ("pos", self.letak.iter().map(|(k, p)| (k.clone(), json!(titik(*p)))).collect::<Map<_, _>>().into()),
            ("notes", self.catatan.iter().map(|c| json!({"txt": c.teks, "x": js::nilai(c.di[0]), "y": js::nilai(c.di[1]), "ax": js::nilai(c.ujung[0]), "ay": js::nilai(c.ujung[1]), "arrow": c.panah})).collect()),
        ] {
            l.insert(k.into(), v);
        }
    }
    /// lebar × tinggi kertas, mm
    pub fn ukuran(&self) -> [f64; 2] {
        let p = KERTAS.iter().find(|k| k.0 == self.kertas).unwrap_or(&KERTAS[0]).1;
        if self.mendatar { p } else { [p[1], p[0]] }
    }
    fn ada(&self, v: bool) -> bool {
        self.kaya && v
    }
}

// ---------------------------------------------------------------- unsur
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Huruf {
    Biasa,
    Tebal,
    Times,
    TimesTebal,
    Courier,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Jangkar {
    Awal,
    Tengah,
    Akhir,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Teks {
    pub p: P2,
    pub s: f64,
    pub t: String,
    pub warna: Warna,
    pub huruf: Huruf,
    pub jangkar: Jangkar,
    /// derajat, berlawanan jarum jam
    pub putar: f64,
    /// tepi putih supaya terbaca di atas warna
    pub halo: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Kotak { r: [f64; 4], isi: Option<Warna>, alfa: Option<f64>, tepi: Option<(Warna, f64)> },
    Petak { r: Vec<[f64; 4]>, isi: Warna, alfa: f64 },
    /// `grid`: 1 = garis Easting, 2 = garis Northing
    Garis { p: Vec<P2>, warna: Warna, tebal: f64, putus: Option<[f64; 2]>, grid: u8 },
    Poli { p: Vec<P2>, isi: Warna },
    Lingkar { p: P2, r: f64, isi: Warna },
    Jepit([f64; 4]),
    Lepas,
    Gambar { r: [f64; 4], g: Arc<Gambar> },
    Teks(Teks),
}
#[derive(Debug, PartialEq)]
pub struct Gambar {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Unsur {
    pub op: Op,
    /// nama unsur yang bisa digeser di pratinjau
    pub el: String,
    /// hanya di pratinjau, tidak ikut PDF
    pub pratinjau: bool,
}
impl From<Op> for Unsur {
    fn from(op: Op) -> Unsur {
        Unsur { op, el: String::new(), pratinjau: false }
    }
}
pub(crate) fn garis(p: Vec<P2>, warna: Warna, tebal: f64) -> Op {
    Op::Garis { p, warna, tebal, putus: None, grid: 0 }
}
pub(crate) fn isi(r: [f64; 4], c: Warna) -> Op {
    Op::Kotak { r, isi: Some(c), alfa: None, tepi: None }
}
pub(crate) fn teks(x: f64, y: f64, s: f64, t: impl Into<String>, warna: Warna, huruf: Huruf) -> Teks {
    Teks { p: [x, y], s, t: t.into(), warna, huruf, jangkar: Jangkar::Awal, putar: 0.0, halo: false }
}
impl Teks {
    fn tengah(self) -> Teks {
        Teks { jangkar: Jangkar::Tengah, ..self }
    }
    pub(crate) fn akhir(self) -> Teks {
        Teks { jangkar: Jangkar::Akhir, ..self }
    }
    fn halo(self) -> Teks {
        Teks { halo: true, ..self }
    }
}
impl From<Teks> for Unsur {
    fn from(t: Teks) -> Unsur {
        Op::Teks(t).into()
    }
}
impl Op {
    fn geser(&mut self, d: P2) {
        let g = |p: &mut P2| *p = [p[0] + d[0], p[1] + d[1]];
        let k = |r: &mut [f64; 4]| (r[0], r[1]) = (r[0] + d[0], r[1] + d[1]);
        match self {
            Op::Garis { p, .. } | Op::Poli { p, .. } => p.iter_mut().for_each(g),
            Op::Petak { r, .. } => r.iter_mut().for_each(k),
            Op::Kotak { r, .. } | Op::Jepit(r) | Op::Gambar { r, .. } => k(r),
            Op::Lingkar { p, .. } => g(p),
            Op::Teks(t) => g(&mut t.p),
            Op::Lepas => {}
        }
    }
}

impl Default for Tata {
    fn default() -> Tata {
        Tata::dari(None)
    }
}
/// Hubungan koordinat lapangan dengan lembar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bidang {
    /// bingkai: x, y, lebar, tinggi
    pub f: [f64; 4],
    kop: [f64; 2],
    gabung: bool,
    /// mm per meter
    pub k: f64,
    /// jangkauan lapangan: E min, E maks, N min, N maks
    pub x: [f64; 4],
    pusat: P2,
}
impl Bidang {
    pub fn gx(&self, x: f64) -> f64 {
        self.f[0] + self.f[2] / 2.0 + (x - self.pusat[0]) * self.k
    }
    pub fn gy(&self, y: f64) -> f64 {
        self.f[1] + self.f[3] / 2.0 + (y - self.pusat[1]) * self.k
    }
    fn g(&self, p: P2) -> P2 {
        [self.gx(p[0]), self.gy(p[1])]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Lembar {
    pub w: f64,
    pub h: f64,
    pub isi: Vec<Unsur>,
    /// 0 = halaman ringkasan
    pub skala: f64,
    pub bidang: Option<Bidang>,
}

// ---------------------------------------------------------------- pembantu
/// `lyNice`
fn bulat(v: f64, l: &[f64]) -> f64 {
    let z = l[l.len() - 1];
    l.iter().copied().find(|a| *a >= v).unwrap_or((v / z).ceil() * z)
}
/// Perkiraan lebar huruf Helvetica
fn lebar(t: &str, s: f64, kecil: &str) -> f64 {
    let mut r = 0.0;
    for c in t.encode_utf16() {
        let c = char::from_u32(c as u32).unwrap_or('a');
        r += if kecil.contains(c) {
            0.28
        } else if "mwMW@".contains(c) {
            0.85
        } else if c.is_ascii_uppercase() || c.is_ascii_digit() {
            0.64
        } else {
            0.5
        };
    }
    r * s
}
const KECIL: &str = "il.,:;|!'1";
/// Bagian terdekat titik `p` di ruas a–b
fn jarak_ruas(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 != 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    js_hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy)
}
/// `lyLabelPt`: titik di dalam poligon yang paling jauh dari garisnya
pub fn titik_label(r: &[P2]) -> P2 {
    let b = batas(r);
    let (mut baik, mut bd, n) = (None, -1.0, 14);
    for i in 0..=n {
        for j in 0..=n {
            let (x, y) = (b[0] + (b[1] - b[0]) * i as f64 / n as f64, b[2] + (b[3] - b[2]) * j as f64 / n as f64);
            if !dalam(r, x, y) {
                continue;
            }
            let d = (0..r.len()).fold(1e18f64, |d, k| d.min(jarak_ruas([x, y], r[k], r[(k + 1) % r.len()])));
            if d > bd {
                (bd, baik) = (d, Some([x, y]));
            }
        }
    }
    baik.unwrap_or([(b[0] + b[1]) / 2.0, (b[2] + b[3]) / 2.0])
}
/// `lyDist`: jarak dua poligon; 0 bila bersinggungan atau bertumpuk
fn jarak(a: &[P2], b: &[P2]) -> f64 {
    let (p, q) = (batas(a), batas(b));
    if p[0] > q[1] + 50.0 || q[0] > p[1] + 50.0 || p[2] > q[3] + 50.0 || q[2] > p[3] + 50.0 {
        return 1e9;
    }
    let mut d = 1e18f64;
    for (a, b) in [(a, b), (b, a)] {
        for v in a {
            if dalam(b, v[0], v[1]) {
                return 0.0;
            }
            d = (0..b.len()).fold(d, |d, i| d.min(jarak_ruas(*v, b[i], b[(i + 1) % b.len()])));
        }
    }
    d
}
/// `lyGroups`
pub(crate) fn kelompokkan(r: &[Vec<P2>], jarak_maks: f64) -> Vec<Vec<usize>> {
    let mut induk: Vec<usize> = (0..r.len()).collect();
    fn akar(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for i in 0..r.len() {
        for j in i + 1..r.len() {
            let (a, b) = (akar(&mut induk, i), akar(&mut induk, j));
            if a != b && jarak(&r[i], &r[j]) <= jarak_maks {
                induk[a] = b;
            }
        }
    }
    let mut g = IndexMap::<usize, Vec<usize>>::new();
    for i in 0..r.len() {
        g.entry(akar(&mut induk, i)).or_default().push(i);
    }
    g.into_values().collect()
}
/// Urutan kunci objek JavaScript: bilangan bulat menaik dahulu, sisanya menurut kemunculan.
pub fn urut_kunci<V>(m: &mut IndexMap<String, V>) {
    let n = |k: &str| k.parse::<u32>().ok().filter(|v| *v != u32::MAX && v.to_string() == k);
    m.sort_by(|a, _, b, _| match (n(a), n(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        _ => std::cmp::Ordering::Equal,
    });
}
fn kelompok(l: &[&Butir], kunci: impl Fn(&Butir) -> String) -> IndexMap<String, Gabung> {
    let mut r = tonase::kelompok(l.iter().copied(), kunci);
    urut_kunci(&mut r);
    r
}
/// `lyTxtCol`: warna teks di atas kertas putih, digelapkan bila terlalu terang
fn warna_teks(c: Warna) -> Warna {
    let [r, g, b] = c.map(f64::from);
    if 0.299 * r + 0.587 * g + 0.114 * b > 150.0 { c.map(|v| v.div_ceil(2)) } else { c }
}
fn warna_garis(c: &str, bila_kosong: u32) -> Warna {
    if c.is_empty() { w(bila_kosong) } else { rgb(c) }
}
fn dua(v: f64) -> String {
    if v.is_finite() { to_fixed(v, 2) } else { "-".into() }
}
pub(crate) fn kepala(a: &str, u: &SatuanPengguna) -> String {
    let s = el_unit(a, u);
    if s.is_empty() { a.into() } else { format!("{a} ({s})") }
}

// ---------------------------------------------------------------- lembar
/// Semua yang digambar di lembar.
pub struct Bahan<'a> {
    pub e: BahanEkspor<'a>,
    pub t: &'a Tata,
    /// flitch aktif
    pub b: [f64; 2],
    /// garis topografi dan desain pit, koordinat lapangan
    pub topo: &'a [Vec<P2>],
    pub pit: &'a [Vec<P2>],
    pub bor: &'a [(String, P2)],
    pub orto: Option<&'a Orto>,
    /// sumber data otomatis di kop, mis. "BM model | topografi a.str"
    pub sumber: String,
    pub jam: i64,
}
struct Susun<'a> {
    a: &'a Bahan<'a>,
    h: Hitung<'a>,
    /// kelas tiap sel komposit
    petak: Option<(Komposit<'a>, Vec<i16>)>,
    it: Vec<Butir>,
    /// nomor butir yang dicetak dan poligonnya
    cetak: Vec<(usize, Vec<P2>)>,
    /// nomor urut dig block pertama, dikurangi satu
    awal: usize,
}

/// `lyBuild`: semua halaman, ditambah tanda hak cipta. Kosong = belum ada dig block tercentang.
pub fn susun(a: &Bahan) -> Vec<Lembar> {
    let e = &a.e;
    let h = Hitung::baru(e.m, e.u, e.s, e.zix, a.b);
    let it = butir(&h, e.l, e.off, e.zona);
    let pakai: Vec<usize> = dicetak(e.s, e.l, &it).into_iter().map(|q| q.i).collect();
    let cetak: Vec<(usize, Vec<P2>)> = it.iter().enumerate().filter(|(_, q)| pakai.contains(&q.i)).map(|(k, q)| (k, e.l[q.i].cincin(e.off))).collect();
    if cetak.is_empty() {
        return vec![];
    }
    let petak = a.t.blok.then(|| Komposit::baru(e.m, e.u, h.isi().clone())).flatten().map(|k| {
        let c = k.kelas(e.u);
        (k, c)
    });
    let s = Susun { a, h, petak, it, cetak, awal: 0 };
    let n = s.cetak.len();
    let nama = |k: usize| s.it[s.cetak[k].0].nama.clone();
    let mut o: Vec<Lembar> = match a.t.halaman {
        Halaman::Semua => vec![s.halaman(&(0..n).collect::<Vec<_>>(), &format!("dig_plan_{}_{}_{}", zona_nama(e.s, e.zona), rl_nama(a.b[0]), rl_nama(a.b[1])), 1)],
        Halaman::Satuan => (0..n).map(|k| s.halaman(&[k], &nama(k), k + 1)).collect(),
        Halaman::Gabung => {
            let r: Vec<Vec<P2>> = s.cetak.iter().map(|c| c.1.clone()).collect();
            let g = kelompokkan(&r, a.t.jarak);
            g.iter().enumerate().map(|(k, g)| s.halaman(g, &if g.len() > 1 { format!("{} (+{})", nama(g[0]), g.len() - 1) } else { nama(g[0]) }, k + 1)).collect()
        }
    };
    if a.t.ringkasan {
        o.extend(s.ringkasan());
    }
    o.iter_mut().for_each(tanda);
    o
}
/// Tabel yang bersambung ke halaman berikutnya bila tidak muat; kepala, tajuk kolom, dan kaki diulang di tiap halaman.
pub(crate) struct Sambung {
    ukuran: [f64; 2],
    awal: Vec<Unsur>,
    kaki: Vec<Unsur>,
    y0: f64,
    y: f64,
    /// isi halaman yang sedang disusun
    pub o: Vec<Unsur>,
    jadi: Vec<Lembar>,
}
impl Sambung {
    /// `y0` = letak tajuk kolom
    pub fn baru(ukuran: [f64; 2], awal: Vec<Unsur>, kaki: Vec<Unsur>, y0: f64) -> Sambung {
        Sambung { ukuran, o: awal.clone(), awal, kaki, y0, y: y0, jadi: vec![] }
    }
    fn tutup(&mut self) {
        let mut isi = std::mem::replace(&mut self.o, self.awal.clone());
        isi.extend(self.kaki.iter().cloned());
        self.jadi.push(Lembar { w: self.ukuran[0], h: self.ukuran[1], isi, skala: 0.0, bidang: None });
        self.y = self.y0;
    }
    /// Turun `d` mm; ganti halaman bila hasilnya di bawah `bawah`
    pub fn turun(&mut self, d: f64, bawah: f64) -> f64 {
        if self.y - d < bawah {
            self.tutup();
        }
        self.y -= d;
        self.y
    }
    /// `x` = tepi kanan nomor halaman, ditulis hanya bila lebih dari satu halaman
    pub fn selesai(mut self, x: f64) -> Vec<Lembar> {
        self.tutup();
        let n = self.jadi.len();
        if n > 1 {
            for (i, h) in self.jadi.iter_mut().enumerate() {
                h.isi.push(teks(x, h.h - 15.0, 3.0, format!("Halaman ringkasan {} / {n}", i + 1), w(0x444444), Huruf::Biasa).akhir().into());
            }
        }
        self.jadi
    }
}
/// `srcTxt`: "BM model | topografi a.str | pit b.dxf"; nama berkas spasial disimpan di data project (`spNama`)
pub fn sumber(model: &str, data: &serde_json::Value) -> String {
    let mut o = format!("BM {model}");
    for (k, n) in [("topo", "topografi"), ("pit", "pit")] {
        let l: Vec<&str> = data["spNama"][k].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect();
        if !l.is_empty() {
            o += &format!(" | {n} {}", l.join(", "));
        }
    }
    o
}
/// `lyUn`: satuan unsur dengan spasi di depannya, kosong bila tidak bersatuan
pub fn berspasi(a: &str, s: &crate::satuan::SatuanPengguna) -> String {
    let u = crate::satuan::el_unit(a, s);
    if u.is_empty() { u } else { format!(" {u}") }
}
/// Bahan khusus lembar as-mined
pub struct AsMined<'a> {
    pub k: crate::asmined::register::Konteks<'a>,
    /// flitch aktif saja, atau semua flitch di register
    pub semua: bool,
}
/// `amLyBuild`: peta as-mined per flitch dengan mesin lembar dig block, ditambah ringkasan register.
/// `Err` = belum ada poligon tercentang yang sudah dihitung.
pub fn susun_asmined(a: &Bahan, am: &AsMined) -> Result<Vec<Lembar>, String> {
    let (e, r, attr) = (&a.e, &am.k.am.reg, &am.k.am.par.attr);
    let info: Vec<_> = am.k.semua().into_iter().filter(|i| i.cetak() && i.st().is_some() && (am.semua || i.x.di_flitch(a.b))).collect();
    if info.is_empty() {
        return Err("Belum ada poligon as-mined yang dicentang dan sudah dihitung.".into());
    }
    let mut fl = IndexMap::<String, Vec<usize>>::new();
    for (n, i) in info.iter().enumerate() {
        fl.entry(format!("{}_{}", fmt(i.x.b[0]), fmt(i.x.b[1]))).or_default().push(n);
    }
    let mut fl: Vec<Vec<usize>> = fl.into_values().collect();
    fl.sort_by(|p, q| info[q[0]].x.b[0].total_cmp(&info[p[0]].x.b[0]));
    let lain = am.k.elemen_rekap();
    let mut t = Tata { judul: format!("Peta As-Mined {} RL {{TOP}} - {{BOT}}", if r.pit.is_empty() { "{ZONE}" } else { &r.pit }), pit: r.ly_pit, topo: r.ly_topo, blok: r.ly_blok, ..a.t.clone() };
    // elemen utama di label dan tabel adalah kadar as-mined
    t.kaya = a.t.kaya;
    let (mut o, mut urut) = (vec![], vec![]);
    for f in fl {
        let b = info[f[0]].x.b;
        let mut l = e.l.to_vec();
        let mut it = vec![];
        for i in f.iter().map(|&n| &info[n]) {
            let mut el = vec![(attr.clone(), i.ga, i.ton)];
            el.extend(lain.iter().filter(|a| i.st().is_some_and(|s| s.n > 0 && s.el.contains_key(*a))).map(|a| (a.clone(), i.el(a), i.ton)));
            it.push(Butir {
                i: l.len(),
                nama: i.kode.clone(),
                tujuan: if i.lokasi.is_empty() { i.tujuan.clone() } else { i.lokasi.clone() },
                luas: i.luas,
                sarang: 0,
                ton: Some(Tonase { ton: i.ton, vol: i.bcm, kadar: i.ga, el, ..Default::default() }),
            });
            let mut g = am.k.garis(std::slice::from_ref(i)).remove(0);
            // digambar sebagai poligon lembar, bukan sebagai string lain
            g.tampil = false;
            l.push(g);
        }
        let mut h = Hitung::baru(e.m, e.u, e.s, e.zix, b);
        h.utama = attr.clone();
        let petak = t.blok.then(|| Komposit::baru(e.m, e.u, h.isi().clone())).flatten().map(|k| {
            let c = k.kelas(e.u);
            (k, c)
        });
        let cetak: Vec<(usize, Vec<P2>)> = f.iter().enumerate().map(|(k, &n)| (k, info[n].x.titik.clone())).collect();
        let g: Vec<Vec<usize>> = match t.halaman {
            Halaman::Semua => vec![(0..f.len()).collect()],
            Halaman::Satuan => (0..f.len()).map(|k| vec![k]).collect(),
            Halaman::Gabung => kelompokkan(&cetak.iter().map(|c| c.1.clone()).collect::<Vec<_>>(), t.jarak.max(0.0)),
        };
        let ba = Bahan { e: BahanEkspor { l: &l, ..*e }, t: &t, b, topo: a.topo, pit: a.pit, bor: a.bor, orto: a.orto, sumber: a.sumber.clone(), jam: a.jam };
        let s = Susun { a: &ba, h, petak, it, cetak, awal: urut.len() };
        for g in g {
            let n = &s.butir(g[0]).nama;
            let mut p = s.halaman(&g, &if g.len() > 1 { format!("{n} (+{})", g.len() - 1) } else { n.clone() }, o.len() + 1);
            for u in &mut p.isi {
                let Op::Teks(q) = &mut u.op else { continue };
                if q.t == "Keterangan dig block" {
                    q.t = "Keterangan poligon as-mined".into();
                } else if q.t.starts_with("TOTAL (") && q.t.ends_with(" dig block)") {
                    q.t = q.t.replace("dig block", "poligon");
                } else if q.t.starts_with("Ton = ") {
                    q.t = format!(
                        "Metode: {}; {}. Ton & kadar {attr} dari sub-blok yang sama (model GC + koreksi data sampel), flitch RL {}-{}",
                        crate::asmined::register::cara_teks(e.s.surpac), am.k.sg_teks(), fmt(b[0]), fmt(b[1])
                    );
                } else if q.t.starts_with("GC-Ex  BLOCK MODEL") {
                    q.t = q.t.replacen("BLOCK MODEL", "AS-MINED", 1);
                }
            }
            o.push(p);
        }
        urut.extend(f);
    }
    if t.ringkasan {
        o.extend(crate::asmined::cetak::ringkasan(&am.k, a.t, &urut.iter().map(|&n| &info[n]).collect::<Vec<_>>()));
    }
    o.iter_mut().for_each(tanda);
    Ok(o)
}
/// Hak cipta di setiap halaman PDF
pub fn tanda(l: &mut Lembar) {
    l.isi.push(teks(l.w - 4.0, 2.2, 2.0, "Copyright Habil Abdillah 2026", w(0x8a94a3), Huruf::Biasa).akhir().into());
}
/// Nama file PDF
pub fn nama_pdf(zona: &str, b: [f64; 2]) -> String {
    format!("DigPlan_{}_{}-{}.pdf", aman(zona), rl_nama(b[0]), rl_nama(b[1]))
}

impl Susun<'_> {
    fn judul(&self) -> String {
        let (s, b) = (self.a.e.s, self.a.b);
        self.a.t.judul.replacen("{ZONE}", &zona_nama(s, self.a.e.zona), 1).replacen("{TOP}", &fmt(b[0]), 1).replacen("{BOT}", &fmt(b[1]), 1).replacen("{DATE}", &s.tanggal, 1)
    }
    fn garis(&self, k: usize) -> &Garis {
        &self.a.e.l[self.it[self.cetak[k].0].i]
    }
    fn butir(&self, k: usize) -> &Butir {
        &self.it[self.cetak[k].0]
    }
    /// `lyPage`; `g` = nomor urut dig block tercetak di halaman ini
    fn halaman(&self, g: &[usize], samping: &str, plan: usize) -> Lembar {
        use Huruf::*;
        let (a, t, e) = (self.a, self.a.t, &self.a.e);
        let [lw, lh] = t.ukuran();
        let mg = 10.0;
        let (fx, fy, fw, fh) = (mg, mg, lw - 2.0 * mg, lh - 2.0 * mg - 4.0);
        let (tbw, tbh) = (105f64.min(fw * 0.4), if t.ada(t.kop) { 54.0 } else { 34.0 });
        let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
        for p in g.iter().flat_map(|&k| &self.cetak[k].1) {
            (x0, x1, y0, y1) = (x0.min(p[0]), x1.max(p[0]), y0.min(p[1]), y1.max(p[1]));
        }
        let grp = g.len() > 1;
        let (ax0, ay0, aw, ah) = (fx, if grp { fy } else { fy + tbh + 2.0 }, if grp { fw - tbw - 3.0 } else { fw }, if grp { fh } else { fh - tbh - 2.0 });
        let (mut cx, mut cy, r) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, if grp { 1.25 } else { 1.45 });
        let (ew, eh) = ((x1 - x0).max(5.0) * r, (y1 - y0).max(5.0) * r);
        let sk = t.skala.unwrap_or_else(|| bulat((ew / aw).max(eh / ah) * 1000.0, &SKALA));
        let k = 1000.0 / sk;
        cx -= (ax0 + aw / 2.0 - (fx + fw / 2.0)) / k;
        cy -= (ay0 + ah / 2.0 - (fy + fh / 2.0)) / k;
        let d = Bidang { f: [fx, fy, fw, fh], kop: [tbw, tbh], gabung: grp, k, x: [cx - fw / 2.0 / k, cx + fw / 2.0 / k, cy - fh / 2.0 / k, cy + fh / 2.0 / k], pusat: [cx, cy] };
        let [bx0, bx1, by0, by1] = d.x;
        let mut o: Vec<Unsur> = vec![];
        macro_rules! t {
            ($($x:expr),+ ; $($m:ident)*) => { o.push(teks($($x),+)$(.$m())*.into()) };
        }
        o.push(Op::Kotak { r: d.f, isi: None, alfa: None, tepi: Some((BINGKAI, 0.35)) }.into());
        o.push(Op::Jepit(d.f).into());
        if let Some(q) = a.orto.filter(|_| t.orto) {
            o.push(Op::Gambar { r: d.f, g: Arc::new(ambil_orto(q, d.x, fw, fh)) }.into());
        }
        let mut kelas = vec![];
        if let Some((q, c)) = &self.petak {
            let mut r: std::collections::BTreeMap<u32, Vec<[f64; 4]>> = Default::default();
            for p in q.persegi(c, Some([bx0 - 2.0, bx1 + 2.0, by0 - 2.0, by1 + 2.0]), |_, _| {}) {
                r.entry(p.kelas).or_default().push([d.gx(p.r[0]), d.gy(p.r[1]), p.r[2] * k, p.r[3] * k]);
            }
            for (c, r) in r {
                kelas.push(c);
                o.push(Op::Petak { r, isi: e.u.info(e.m, c as usize).1, alfa: 0.45 }.into());
            }
        }
        let mut lintas = |l: &[Vec<P2>], c: Warna, tebal: f64| {
            for p in l {
                let mut kini = vec![];
                for q in p.iter().map(Some).chain([None]) {
                    match q.filter(|q| !(q[0] < bx0 - 50.0 || q[0] > bx1 + 50.0 || q[1] < by0 - 50.0 || q[1] > by1 + 50.0)) {
                        Some(q) => kini.push(d.g(*q)),
                        None => {
                            let p = std::mem::take(&mut kini);
                            if p.len() > 1 {
                                o.push(garis(p, c, tebal).into());
                            }
                        }
                    }
                }
            }
        };
        if t.topo {
            lintas(a.topo, w(0x9a7b5a), 0.18);
        }
        if t.pit {
            lintas(a.pit, w(0x1c8fd6), 0.3);
        }
        let gr = t.grid.unwrap_or_else(|| bulat((bx1 - bx0) / 6.0, &[1., 2., 5., 10., 20., 25., 50., 100., 200., 250., 500., 1000.]));
        // penjumlahan berulang seperti HTML, jadi nilainya disimpan
        let deret = |a: f64, b: f64| {
            let mut l = vec![];
            let mut v = (a / gr).ceil() * gr;
            while v <= b {
                l.push(v);
                v += gr;
            }
            l
        };
        let (gxs, gys) = (deret(bx0, bx1), deret(by0, by1));
        for x in gxs.iter().map(|x| d.gx(*x)) {
            o.push(Op::Garis { p: vec![[x, fy], [x, fy + fh]], warna: HITAM, tebal: 0.25, putus: None, grid: 1 }.into());
        }
        for y in gys.iter().map(|y| d.gy(*y)) {
            o.push(Op::Garis { p: vec![[fx, y], [fx + fw, y]], warna: HITAM, tebal: 0.25, putus: None, grid: 2 }.into());
        }
        if t.bor {
            for (n, p) in a.bor.iter().filter(|(_, p)| !(p[0] < bx0 || p[0] > bx1 || p[1] < by0 || p[1] > by1)) {
                let q = d.g(*p);
                o.push(Op::Lingkar { p: q, r: 0.6, isi: w(0x333333) }.into());
                t!(q[0] + 1.0, q[1] + 0.8, 1.8, n.clone(), w(0x333333), Biasa;);
            }
        }
        if t.lain {
            for (i, s) in e.l.iter().enumerate().filter(|s| s.1.tampil && !s.1.titik.is_empty()) {
                if g.iter().any(|&q| self.butir(q).i == i || s.induk.as_ref().is_some_and(|p| *p == self.garis(q).id)) {
                    continue;
                }
                let mut p: Vec<P2> = s.titik.iter().map(|q| d.g([q[0] + e.off[0], q[1] + e.off[1]])).collect();
                if s.tutup {
                    p.push(p[0]);
                }
                o.push(garis(p, w(0x9aa3ad), 0.25).into());
            }
        }
        for &q in g {
            let (s, b) = (self.garis(q), self.butir(q));
            let p: Vec<P2> = self.cetak[q].1.iter().map(|v| d.g(*v)).collect();
            let pc = if t.warna_string && !s.warna.is_empty() { rgb(&s.warna) } else { rgb(&t.warna) };
            let tc = warna_teks(pc);
            let tutup = |p: &[P2]| p.iter().chain(p.first()).copied().collect::<Vec<_>>();
            o.push(garis(tutup(&p), pc, t.tebal).into());
            for i in e.l.iter().filter(|i| i.induk.as_ref().is_some_and(|n| !n.is_empty() && *n == s.id)) {
                let p: Vec<P2> = i.titik.iter().map(|q| d.g([q[0] + e.off[0], q[1] + e.off[1]])).collect();
                let c = i.flag_warna.as_ref().filter(|c| !c.is_empty()).map_or(pc, |c| rgb(c));
                o.push(Op::Garis { p: tutup(&p), warna: c, tebal: t.tebal * 0.8, putus: Some([1.2, 0.8]), grid: 0 }.into());
            }
            let mut sisi: Vec<f64> = (0..p.len()).map(|i| js_hypot(p[i][0] - p[(i + 1) % p.len()][0], p[i][1] - p[(i + 1) % p.len()][1])).collect();
            sisi.sort_by(f64::total_cmp);
            let ns = (sisi[sisi.len() / 2] * 0.55).min(3.6).max(1.8);
            let cr = 1.2f64.min(ns * 0.35);
            if t.titik {
                for (j, q) in p.iter().enumerate() {
                    o.push(garis(vec![[q[0] - cr, q[1]], [q[0] + cr, q[1]]], pc, 0.3).into());
                    o.push(garis(vec![[q[0], q[1] - cr], [q[0], q[1] + cr]], pc, 0.3).into());
                    if !grp {
                        t!(q[0] + cr + 0.2, q[1] + 0.4, ns, (j + 1).to_string(), tc, Times; halo);
                    }
                }
            }
            if grp {
                let c = d.g(titik_label(&self.cetak[q].1));
                o.push(Op::Lingkar { p: c, r: 2.4, isi: PUTIH }.into());
                o.push(Op::Lingkar { p: c, r: 2.0, isi: warna_garis(&s.warna, 0x222222) }.into());
                t!(c[0], c[1] - 1.05, 3.0, (self.awal + q + 1).to_string(), PUTIH, Tebal; tengah);
                continue;
            }
            let ax = p.iter().fold(0.0, |a, q| a + q[0]) / p.len() as f64;
            let (bw, at) = p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[1]), b.max(q[1])));
            t!(ax, at + ns + 2.5, 4.2, b.nama.clone(), tc, Times; tengah halo);
            if let Some(n) = b.ton.as_ref().filter(|n| n.ton > 0.0) {
                let f = if n.flag.is_empty() { String::new() } else { format!("  ({})", n.flag.join(", ")) };
                t!(ax, bw - 6.0, 4.4, format!("{} Ton @ {} {}{}{f}", fmt(n.ton), self.h.utama, dua(n.kadar), berspasi(&self.h.utama, &self.a.e.u.satuan())), HITAM, TimesTebal; tengah halo);
                let l = if t.label_elemen { self.h.teks_elemen(n, "  |  ") } else { String::new() };
                if !l.is_empty() {
                    t!(ax, bw - 11.0, 3.4, l, HITAM, Times; tengah halo);
                }
            }
        }
        o.push(Op::Lepas.into());
        let lab = |v: f64| angka((v * 100.0 + 0.5).floor() / 100.0);
        for v in &gxs {
            let x = d.gx(*v);
            if x < fx + 4.0 || x > fx + fw - 4.0 || (grp && x > fx + fw - tbw - 6.0) {
                continue;
            }
            let l = lab(*v) + "E";
            o.push(Teks { putar: -90.0, ..teks(x - 0.7, fy + fh - 2.0, 1.9, l.clone(), HITAM, Biasa) }.into());
            if x < fx + fw - tbw - 3.0 {
                o.push(Teks { putar: 90.0, ..teks(x - 0.7, fy + 2.0, 1.9, l, HITAM, Biasa) }.into());
            }
        }
        for v in &gys {
            let y = d.gy(*v);
            if y > fy + fh - 3.0 || y < fy + 3.0 {
                continue;
            }
            let (l, bebas) = (lab(*v) + "N", y > fy + tbh + 3.0);
            if bebas || grp {
                t!(fx + 1.5, y + 0.9, 1.9, l.clone(), HITAM, Biasa;);
            }
            if !grp && bebas {
                t!(fx + fw - 1.5, y + 0.9, 1.9, l, HITAM, Biasa; akhir);
            } else if grp {
                t!(fx + fw - tbw - 4.5, y + 0.9, 1.9, l, HITAM, Biasa; akhir);
            }
        }
        let mut leg_y = 0.0;
        if grp {
            leg_y = self.tabel(&mut o, g, &d);
        }
        let (tx, ty) = (fx + fw - tbw, fy);
        o.push(Op::Kotak { r: [tx, ty, tbw, tbh], isi: Some(PUTIH), alfa: None, tepi: Some((BINGKAI, 0.35)) }.into());
        for p in [[[tx, ty + tbh - 7.0], [tx + tbw, ty + tbh - 7.0]], [[tx, ty + 6.0], [tx + tbw, ty + 6.0]], [[tx + tbw * 0.33, ty], [tx + tbw * 0.33, ty + 6.0]], [[tx + tbw * 0.64, ty], [tx + tbw * 0.64, ty + 6.0]]] {
            o.push(garis(p.into(), BINGKAI, 0.25).into());
        }
        t!(tx + 4.0, ty + tbh - 5.0, 3.6, if t.logo.is_empty() { "GC-Ex" } else { &t.logo }, BINGKAI, Tebal;);
        for (i, s) in [self.judul(), t.perusahaan.clone(), t.departemen.clone()].into_iter().enumerate().filter(|s| !s.1.is_empty()) {
            t!(tx + tbw / 2.0, ty + tbh - 12.5 - i as f64 * 5.0, 3.1, s, HITAM, Times; tengah);
        }
        t!(tx + 2.0, ty + 2.0, 2.2, format!("Scale 1:  {}", angka(sk)), HITAM, Times;);
        t!(tx + tbw * 0.33 + 2.0, ty + 2.0, 2.2, format!("Plan No.  {}", if t.nomor.is_empty() { plan.to_string() } else { t.nomor.clone() }), HITAM, Times;);
        t!(tx + tbw * 0.64 + 2.0, ty + 2.0, 2.2, format!("Date:  {}", waktu::lembar(a.jam)), HITAM, Times;);
        let mut awal = o.len();
        let mut beri = |o: &mut Vec<Unsur>, n: &str| {
            o[awal..].iter_mut().for_each(|u| u.el = n.into());
            awal = o.len();
        };
        if t.utara {
            let (nx, ny) = (if grp { fx + fw - tbw - 12.0 } else { fx + fw - 12.0 }, fy + fh - 20.0);
            o.push(Op::Poli { p: vec![[nx, ny + 9.0], [nx + 3.0, ny], [nx, ny + 2.5], [nx - 3.0, ny]], isi: w(0x222222) }.into());
            o.push(teks(nx, ny + 10.5, 3.2, "U", w(0x222222), Tebal).tengah().into());
            beri(&mut o, "north");
        }
        if t.batang {
            let bl = bulat(fw * 0.18 / k, &[1., 2., 5., 10., 20., 25., 50., 100., 200., 500., 1000.]);
            let (bx, by, bw) = (fx + 6.0, if grp { fy + 6.0 } else { fy + tbh + 6.0 }, bl * k);
            for q in 0..4 {
                o.push(Op::Kotak { r: [bx + q as f64 * bw / 4.0, by, bw / 4.0, 1.2], isi: Some(if q % 2 == 1 { PUTIH } else { w(0x222222) }), alfa: None, tepi: Some((w(0x222222), 0.2)) }.into());
            }
            o.push(teks(bx, by + 2.2, 2.0, "0", w(0x222222), Biasa).tengah().into());
            o.push(teks(bx + bw, by + 2.2, 2.0, format!("{} m", angka(bl)), w(0x222222), Biasa).tengah().into());
            beri(&mut o, "bar");
        }
        if t.legenda && !kelas.is_empty() {
            let n = kelas.len() as f64;
            let (lx, ly) = if grp { (fx + fw - tbw + 3.0, (fy + tbh + 3.0).max(leg_y - 4.0 - n * 4.0)) } else { (fx + fw - tbw, fy + tbh + 3.0) };
            o.push(Op::Kotak { r: [lx, ly, 42.0, 4.0 + n * 4.0], isi: Some(PUTIH), alfa: None, tepi: Some((w(0x9aa3ad), 0.2)) }.into());
            for (i, c) in kelas.iter().enumerate() {
                let (n, c) = e.u.info(e.m, *c as usize);
                let i = i as f64;
                o.push(Op::Kotak { r: [lx + 2.0, ly + 1.6 + i * 4.0, 4.0, 2.6], isi: Some(c), alfa: Some(0.6), tepi: None }.into());
                o.push(teks(lx + 8.0, ly + 2.2 + i * 4.0, 2.3, format!("{} {n}", e.u.attr), w(0x222222), Biasa).into());
            }
            beri(&mut o, "legend");
        }
        o.push(Teks { putar: 90.0, ..teks(mg - 3.5, fy + 2.0, 2.2, samping, w(0x555555), Courier) }.into());
        t!(fx + 2.0, mg - 4.5, 2.2, format!("GC-Ex  BLOCK MODEL - {}", e.zona.to_uppercase()), w(0x555555), Courier;);
        if t.kaya {
            self.perkaya(&mut o, g, &d);
        }
        Lembar { w: lw, h: lh, isi: o, skala: sk, bidang: Some(d) }
    }
    /// Tabel keterangan di sisi kanan halaman gabungan; hasil: batas atas legenda
    fn tabel(&self, o: &mut Vec<Unsur>, g: &[usize], d: &Bidang) -> f64 {
        use Huruf::*;
        let ([fx, fy, fw, fh], [tbw, tbh], s, b) = (d.f, d.kop, self.a.e.s, self.a.b);
        let cx = fx + fw - tbw - 3.0;
        let (rh, top, x, bw) = (4.1, fy + fh - 16.0, cx + 3.0, tbw - 3.0);
        let maks = ((top - (fy + tbh + 20.0) - 8.0) / rh).floor().max(0.0) as usize;
        o.push(isi([cx, fy, tbw + 3.0, fh], PUTIH).into());
        o.push(garis(vec![[cx, fy], [cx, fy + fh]], BINGKAI, 0.35).into());
        o.push(teks(x, top, 3.0, "Keterangan dig block", HITAM, Tebal).into());
        let mut y = top - 5.5;
        o.push(isi([x - 1.0, y - 1.5, bw + 1.0, 4.6], w(0xe8edf5)).into());
        for (c, n) in [(0.0, "No"), (6.0, "Nama"), (bw - 44.0, "Tujuan"), (bw - 30.0, "Ton"), (bw - 12.0, "Kadar")] {
            o.push(teks(x + c, y, 2.2, n, HITAM, Tebal).into());
        }
        let nol = Tonase { kadar: f64::NAN, ..Default::default() };
        let (mut tt, mut tm, mut tujuan) = (0.0, 0.0, IndexMap::<String, (usize, f64, f64, f64)>::new());
        let mut tw = 0.0;
        for (i, &q) in g.iter().enumerate() {
            let (b, s) = (self.butir(q), self.garis(q));
            let n = b.ton.as_ref().unwrap_or(&nol);
            let bk = n.ton_berkadar();
            let m = if bk > 0.0 { n.kadar * bk } else { 0.0 };
            tt += n.ton;
            tw += bk;
            tm += m;
            let e = tujuan.entry(if b.tujuan.is_empty() { "-".into() } else { b.tujuan.clone() }).or_default();
            *e = (e.0 + 1, e.1 + n.ton, e.2 + m, e.3 + bk);
            if i >= maks {
                continue;
            }
            y -= rh;
            o.push(Op::Lingkar { p: [x + 1.4, y + 0.7], r: 1.5, isi: warna_garis(&s.warna, 0x222222) }.into());
            o.push(teks(x + 1.4, y - 0.1, 2.0, (self.awal + q + 1).to_string(), PUTIH, Tebal).tengah().into());
            o.push(teks(x + 6.0, y, 1.85, format!("{}{}", b.nama, if n.ganda { " *" } else { "" }), HITAM, Courier).into());
            o.push(teks(x + bw - 44.0, y, 2.1, if b.tujuan.is_empty() { "-" } else { &b.tujuan }, HITAM, Tebal).into());
            o.push(teks(x + bw - 30.0, y, 2.1, if n.ton != 0.0 { fmt(n.ton) } else { "-".into() }, HITAM, Biasa).into());
            o.push(teks(x + bw - 12.0, y, 2.1, dua(n.kadar), HITAM, Biasa).into());
            o.push(garis(vec![[x - 1.0, y - 1.4], [x + bw, y - 1.4]], w(0xd5dbe3), 0.12).into());
        }
        if g.len() > maks {
            y -= rh;
            o.push(teks(x + 6.0, y, 2.0, format!("... {} lainnya: lihat halaman ringkasan", g.len() - maks), w(0x555555), Biasa).into());
        }
        y -= rh + 0.6;
        let rata = |m: f64, t: f64| if t != 0.0 { to_fixed(m / t, 2) } else { "-".into() };
        o.push(teks(x + 6.0, y, 2.3, format!("TOTAL ({} dig block)", g.len()), HITAM, Tebal).into());
        o.push(teks(x + bw - 30.0, y, 2.3, fmt(tt), HITAM, Tebal).into());
        o.push(teks(x + bw - 12.0, y, 2.3, rata(tm, tw), HITAM, Tebal).into());
        urut_kunci(&mut tujuan);
        if tujuan.len() > 1 {
            for (k, (n, t, m, bk)) in &tujuan {
                y -= rh * 0.85;
                o.push(teks(x + 6.0, y, 2.0, format!("ke {k} ({n})"), BINGKAI, Tebal).into());
                o.push(teks(x + bw - 30.0, y, 2.0, fmt(*t), BINGKAI, Biasa).into());
                o.push(teks(x + bw - 12.0, y, 2.0, rata(*m, *bk), BINGKAI, Biasa).into());
            }
        }
        let ket = if s.komposit {
            format!("Ton = luas x tebal blok di flitch x SG; kadar ({}) komposit flitch RL {}-{}", self.h.utama, fmt(b[0]), fmt(b[1]))
        } else {
            format!("Ton = luas x {} m x SG; kadar ({}) dari sayatan BM RL {}", fmt(b[0] - b[1]), self.h.utama, fmt(self.h.zs()))
        };
        let flag = g.iter().any(|&q| self.butir(q).ton.as_ref().is_some_and(|t| t.ganda));
        o.push(teks(x, y - 5.0, 1.9, ket + if flag { ".  * sulfida: string ganda (garis putus)" } else { "" }, w(0x555555), Biasa).into());
        y - 12.0
    }
    /// `lySummary`: tabel semua dig block tercetak dengan kolom per elemen
    fn ringkasan(&self) -> Vec<Lembar> {
        use Huruf::*;
        let (e, b, t, el) = (&self.a.e, self.a.b, self.a.t, &self.h.elemen);
        let u = e.u.satuan();
        let [lw, lh] = t.ukuran();
        let mut o: Vec<Unsur> = vec![];
        let it: Vec<&Butir> = self.cetak.iter().map(|c| &self.it[c.0]).collect();
        let tujuan = kelompok(&it, |b| b.tujuan.clone());
        o.push(teks(15.0, lh - 15.0, 5.0, format!("Ringkasan dig block - {}", self.judul()), HITAM, Tebal).into());
        let pt = if t.perusahaan.is_empty() { String::new() } else { format!("{}  |  ", t.perusahaan) };
        let sg = if e.u.sg_kol.is_empty() { angka(e.u.sg) } else { format!("kolom {}", e.u.sg_kol) };
        o.push(teks(15.0, lh - 20.5, 2.8, format!("{pt}Flitch RL {} - {} (sayatan BM {})  |  SG {sg}  |  {}", fmt(b[0]), fmt(b[1]), fmt(self.h.zs()), waktu::lembar(self.a.jam)), w(0x444444), Biasa).into());
        // lebar nama dan tinggi baris menyesuaikan isi; yang tetap tidak muat bersambung ke halaman berikutnya
        let nt = 2.0 + tujuan.len() as f64;
        let rh = ((lh - 32.0 - 16.0) / (it.len() as f64 + nt * 1.1).max(1.0)).min(6.2).max(3.3);
        let mut fs = (if el.len() > 4 { 2.3f64 } else { 2.7 }).min(rh * 0.47);
        let mx = it.iter().fold(12, |a, q| a.max(q.nama.encode_utf16().count())) as f64;
        let (tetap, ne) = (8.0 + 18.0 + 18.0 + 17.0 + 19.0 + 19.0, el.len() as f64 + 1.0);
        let mut nw = 110f64.min(mx * fs * 0.62 + 3.0);
        let mut we = (lw - 30.0 - tetap - nw) / ne;
        if we < 12.0 {
            we = 12.0;
            nw = 30f64.max(lw - 30.0 - tetap - we * ne);
            fs = fs.min((nw - 3.0) / (mx * 0.62));
        }
        we = we.min(24.0);
        let (mut kol, mut x) = (vec![], 15.0);
        for (n, l) in [("No", 8.0), ("Nama polygon", nw), ("Material", 18.0), ("Tujuan", 18.0), ("Luas (m2)", 17.0), ("Volume (m3)", 19.0), ("Ton", 19.0)] {
            kol.push((x, n.to_string()));
            x += l;
        }
        for a in el {
            kol.push((x, kepala(a, &u)));
            x += we;
        }
        kol.push((x, el.first().map_or("Metal".into(), |a| format!("{a} ({})", Some(el_met_u(a, &u)).filter(|s| !s.is_empty()).unwrap_or("metal")))));
        let y = lh - 32.0;
        o.push(isi([13.0, y - 1.8, lw - 26.0, 6.0], w(0xe8edf5)).into());
        for (x, n) in &kol {
            o.push(teks(*x, y, 2.8f64.min(fs + 0.2), n.clone(), HITAM, Tebal).into());
        }
        let cara = if e.s.komposit {
            format!("Tonase = luas blok di dalam polygon x tebal blok di dalam flitch x SG; komposit seluruh tebal flitch {} - {}.", fmt(b[0]), fmt(b[1]))
        } else {
            format!("Tonase = luas blok di dalam polygon x tinggi flitch {} m x SG; blok dari sayatan block model di RL {} (flitch {} - {}).", fmt(b[0] - b[1]), fmt(self.h.zs()), fmt(b[0]), fmt(b[1]))
        };
        let kaki = vec![teks(15.0, 10.0, 2.2, cara + " Kadar tiap elemen = rata-rata tertimbang tonase dari blok yang sama.", w(0x555555), Biasa).into()];
        let mut h = Sambung::baru([lw, lh], o, kaki, y);
        let total = Gabung::dari(it.iter().copied());
        for (i, q) in it.iter().enumerate() {
            let y = h.turun(rh, 15.0);
            let n = q.ton.clone().unwrap_or(Tonase { kadar: f64::NAN, ..Default::default() });
            let ada = |v: f64, d: usize| if v != 0.0 { to_fixed(v, d) } else { "-".into() };
            let mut v = vec![(i + 1).to_string(), q.nama.clone(), e.l[q.i].ket.clone(), q.tujuan.clone(), to_fixed(q.luas, 1), ada(n.vol, 1), ada(n.ton, 2)];
            v.extend(el.iter().map(|a| el_f(a, n.kadar_el(a), &u)));
            v.push(el.first().map_or("-".into(), |a| el_met_f(a, el_met(a, n.kadar_el(a), n.berat_el(a), &u), &u)));
            for (k, s) in v.into_iter().enumerate() {
                h.o.push(teks(kol[k].0, y, fs, s, HITAM, if k == 1 { Courier } else { Biasa }).into());
            }
            h.o.push(garis(vec![[13.0, y - rh * 0.33], [lw - 13.0, y - rh * 0.33]], w(0xd5dbe3), 0.15).into());
        }
        let mut tot = |n: String, g: &Gabung, vol: bool, c: Option<Warna>| {
            let y = h.turun(if c.is_some() { 3.6f64.max(rh * 0.9) } else { 4.6f64.max(rh * 1.1) }, 14.0);
            let mut v = vec![String::new(), n, String::new(), String::new(), to_fixed(g.luas, 1), if vol { to_fixed(g.vol, 1) } else { String::new() }, to_fixed(g.ton, 2)];
            v.extend(el.iter().map(|a| el_f(a, g.kadar(a), &u)));
            v.push(el.first().map_or(String::new(), |a| el_met_f(a, g.logam(a, &u), &u)));
            for (k, s) in v.into_iter().enumerate().filter(|s| !s.1.is_empty()) {
                h.o.push(teks(kol[k].0, y, if c.is_some() { 2.6f64.min(fs) } else { 2.9f64.min(fs + 0.2) }, s, c.unwrap_or(HITAM), Tebal).into());
            }
        };
        tot("TOTAL".into(), &total, true, None);
        for (k, g) in &tujuan {
            tot(format!("Tujuan {k} ({} dig block)", g.n), g, false, Some(BINGKAI));
        }
        if el.len() > 1 {
            let d = 4.5f64.max(rh);
            let y = h.turun(d, 18.0 - d);
            h.o.push(teks(25.0, y, 2.5, format!("Metal total: {}", el.iter().map(|a| format!("{a} {} {}", el_met_f(a, total.logam(a, &u), &u), el_met_u(a, &u))).collect::<Vec<_>>().join("   |   ")), BINGKAI, Tebal).into());
        }
        h.selesai(lw - 15.0)
    }

    // ---------------------------------------------------------------- pengayaan (`LX.enrich`)
    fn perkaya(&self, o: &mut Vec<Unsur>, g: &[usize], d: &Bidang) {
        let t = self.a.t;
        if t.kop {
            self.kop(o, d);
        }
        gaya_grid(o, d, t.gaya_grid);
        let mut tambah = vec![];
        if t.label_dalam && d.gabung {
            self.label(&mut tambah, g, d);
        }
        catatan(&mut tambah, t, d);
        let i = o.iter().position(|u| u.op == Op::Lepas).unwrap_or(o.len());
        o.splice(i..i, tambah);
        if t.patok && g.len() == 1 {
            self.patok(o, &self.cetak[g[0]].1, d);
        }
        if t.inset {
            self.inset(o, d);
        }
        for u in o.iter_mut() {
            if let Some(q) = t.letak.get(&u.el) {
                u.op.geser([q[0] * d.f[2], q[1] * d.f[3]]);
            }
        }
    }
    fn kop(&self, o: &mut Vec<Unsur>, d: &Bidang) {
        use Huruf::*;
        let (t, l) = (self.a.t, d.kop[0]);
        let (tx, ty) = (d.f[0] + d.f[2] - l, d.f[1]);
        for y in [13.0, 19.0, 27.0] {
            o.push(garis(vec![[tx, ty + y], [tx + l, ty + y]], BINGKAI, 0.25).into());
        }
        for i in [1.0, 2.0] {
            o.push(garis(vec![[tx + l * i / 3.0, ty + 6.0], [tx + l * i / 3.0, ty + 13.0]], BINGKAI, 0.25).into());
        }
        for (i, (n, v)) in [("Dibuat", &t.dibuat), ("Diperiksa", &t.diperiksa), ("Disetujui", &t.disetujui)].into_iter().enumerate() {
            let x = tx + l * i as f64 / 3.0 + 1.5;
            o.push(teks(x, ty + 10.6, 1.6, n, w(0x555555), Biasa).into());
            o.push(teks(x, ty + 7.4, 2.3, v.clone(), HITAM, Tebal).into());
        }
        o.push(garis(vec![[tx + l / 3.0, ty + 13.0], [tx + l / 3.0, ty + 19.0]], BINGKAI, 0.25).into());
        o.push(teks(tx + 1.5, ty + 14.8, 2.2, format!("Revisi  {}", if t.revisi.is_empty() { "0" } else { &t.revisi }), HITAM, Times).into());
        o.push(teks(tx + l / 3.0 + 1.5, ty + 14.8, 2.2, format!("Koordinat  {}", if t.koordinat.is_empty() { "-" } else { &t.koordinat }), HITAM, Times).into());
        let s = [&t.sumber, &self.a.sumber].into_iter().find(|s| !s.is_empty()).map_or("-", String::as_str);
        let (mut baris, mut kini) = (vec![], String::new());
        for k in format!("Sumber data: {s}").split(' ') {
            if lebar(&format!("{kini} {k}"), 1.75, KECIL) > l - 3.0 && !kini.is_empty() {
                baris.push(std::mem::replace(&mut kini, k.into()));
            } else {
                kini = if kini.is_empty() { k.into() } else { format!("{kini} {k}") };
            }
        }
        if !kini.is_empty() {
            baris.push(kini);
        }
        for (i, s) in baris.into_iter().take(3).enumerate() {
            o.push(teks(tx + 1.5, ty + 24.6 - i as f64 * 2.4, 1.75, s, w(0x333333), Biasa).into());
        }
    }
    fn label(&self, o: &mut Vec<Unsur>, g: &[usize], d: &Bidang) {
        for &q in g {
            let (b, s, r) = (self.butir(q), self.garis(q), &self.cetak[q].1);
            let k = batas(r);
            let (bw, bh) = ((k[1] - k[0]) * d.k, (k[3] - k[2]) * d.k);
            let l1 = [&s.ket, &b.tujuan].into_iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" - ");
            let l2 = b.ton.as_ref().filter(|t| t.ton != 0.0).map_or(String::new(), |t| format!("{} t @ {}", fmt(t.ton), dua(t.kadar)));
            let l: Vec<String> = [l1, l2].into_iter().filter(|s| !s.is_empty()).collect();
            let mw = l.iter().fold(0.0f64, |a, s| a.max(lebar(s, 1.0, KECIL)));
            let z = 3f64.min(bw * 0.82 / mw).min((bh - 6.0) / (l.len() as f64 * 1.25));
            if l.is_empty() || !(z >= 1.3) {
                continue;
            }
            let c = d.g(titik_label(r));
            for (i, t) in l.into_iter().enumerate() {
                o.push(teks(c[0], c[1] - 2.9 - (i + 1) as f64 * z * 1.15, z, t, HITAM, if i > 0 { Huruf::Biasa } else { Huruf::Tebal }).tengah().halo().into());
            }
        }
    }
    /// tabel koordinat patok di halaman satu dig block
    fn patok(&self, o: &mut Vec<Unsur>, r: &[P2], d: &Bidang) {
        let (b, rh, cw, awal) = (self.a.b, 2.6, 39.0, o.len());
        let baris = ((d.kop[1] - 9.0) / rh).floor().max(3.0);
        let n = r.len() as f64;
        let kol = ((d.f[2] - d.kop[0] - 6.0) / cw).floor().min((n / baris).ceil()).max(1.0);
        let muat = (kol * baris) as usize;
        let (l, h) = (kol * cw + 2.0, baris.min((n / kol).ceil()) * rh + 8.0);
        let (bx, by) = (d.f[0] + 2.0, d.f[1] + 2.0);
        o.push(Op::Kotak { r: [bx, by, l, h], isi: Some(PUTIH), alfa: None, tepi: Some((BINGKAI, 0.3)) }.into());
        o.push(teks(bx + 1.5, by + h - 3.2, 2.2, format!("Koordinat patok  (RL {} - {})", fmt(b[0]), fmt(b[1])), HITAM, Huruf::Tebal).into());
        let per = (r.len().min(muat) as f64 / kol).ceil() as usize;
        for q in 0..kol as usize {
            o.push(teks(bx + 1.5 + q as f64 * cw, by + h - 6.4, 1.7, "No     Easting      Northing", w(0x555555), Huruf::Courier).into());
        }
        for (i, p) in r.iter().enumerate().take(muat) {
            let (x, y) = (bx + 1.5 + (i / per) as f64 * cw, by + h - 6.4 - (i % per + 1) as f64 * rh);
            let s = if i + 1 >= muat && r.len() > muat { format!("... {} titik lagi: lihat export STR", r.len() - muat + 1) } else { format!("{:>2}{:>12}{:>13}", i + 1, to_fixed(p[0], 2), to_fixed(p[1], 2)) };
            o.push(teks(x, y, 1.7, s, HITAM, Huruf::Courier).into());
        }
        o[awal..].iter_mut().for_each(|u| u.el = "koord".into());
    }
    fn inset(&self, o: &mut Vec<Unsur>, d: &Bidang) {
        let a = self.a;
        let n = |l: &[Vec<P2>]| l.iter().map(Vec::len).sum::<usize>() + l.len().saturating_sub(1);
        let pilih = if a.t.inset_topo { a.topo } else { a.pit };
        let l = if n(pilih) > 0 { pilih } else if n(a.pit) > 0 { a.pit } else { a.topo };
        let n = n(l);
        if n < 3 {
            return;
        }
        let [mut x0, mut x1, mut y0, mut y1] = d.x;
        for p in l.iter().flatten() {
            (x0, x1, y0, y1) = (x0.min(p[0]), x1.max(p[0]), y0.min(p[1]), y1.max(p[1]));
        }
        let lw = (d.f[2] * 0.2).min(52.0).max(34.0);
        let (lh, th, px, py) = (lw * 0.74, 4.0, (x1 - x0) * 0.05, (y1 - y0) * 0.05);
        (x0, x1, y0, y1) = (x0 - px, x1 + px, y0 - py, y1 + py);
        let ki = (lw / (x1 - x0)).min((lh - th) / (y1 - y0));
        let (bx, by, mx, my) = (d.f[0] + 14.0, d.f[1] + d.f[3] - 4.0 - lh, (x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let g = |p: P2| [bx + lw / 2.0 + (p[0] - mx) * ki, by + (lh - th) / 2.0 + (p[1] - my) * ki];
        let awal = o.len();
        o.push(Op::Kotak { r: [bx, by, lw, lh], isi: Some(PUTIH), alfa: None, tepi: Some((BINGKAI, 0.3)) }.into());
        o.push(isi([bx, by + lh - th, lw, th], BINGKAI).into());
        o.push(teks(bx + 1.5, by + lh - th + 1.2, 2.1, format!("Lokasi lembar   1 : {}", angka(bulat(1000.0 / ki, &SKALA))), PUTIH, Huruf::Tebal).into());
        o.push(Op::Jepit([bx, by, lw, lh - th]).into());
        let st = n.div_ceil(6000).max(1);
        let c = if a.t.inset_topo { w(0x9a7b5a) } else { w(0x5b6577) };
        for q in l {
            let p: Vec<P2> = q.iter().enumerate().filter(|(i, _)| i % st == 0 || i + 1 == q.len()).map(|(_, p)| g(*p)).collect();
            if p.len() > 1 {
                o.push(garis(p, c, 0.15).into());
            }
        }
        let (rw, rh) = (((d.x[1] - d.x[0]) * ki).max(1.2), ((d.x[3] - d.x[2]) * ki).max(1.2));
        let p = g([(d.x[0] + d.x[1]) / 2.0, (d.x[2] + d.x[3]) / 2.0]);
        let r = [p[0] - rw / 2.0, p[1] - rh / 2.0, rw, rh];
        o.push(Op::Kotak { r, isi: Some(w(0xd93a2b)), alfa: Some(0.2), tepi: None }.into());
        o.push(Op::Kotak { r, isi: None, alfa: None, tepi: Some((w(0xc22a1c), 0.45)) }.into());
        o.push(Op::Lepas.into());
        o[awal..].iter_mut().for_each(|u| u.el = "inset".into());
    }
}
fn gaya_grid(o: &mut Vec<Unsur>, d: &Bidang, s: GayaGrid) {
    let grid = |u: &Unsur| if let Op::Garis { grid, .. } = u.op { grid } else { 0 };
    let Some(di) = o.iter().position(|u| grid(u) > 0).filter(|_| s != GayaGrid::Garis) else { return };
    let (mut xs, mut ys) = (vec![], vec![]);
    for u in o.iter().rev() {
        if let Op::Garis { p, grid: g @ 1..=2, .. } = &u.op {
            if *g == 1 { xs.push(p[0][0]) } else { ys.push(p[0][1]) }
        }
    }
    o.retain(|u| grid(u) == 0);
    let [fx, fy, fw, fh] = d.f;
    let mut t = vec![];
    let mut l = |p: [P2; 2], tebal: f64| t.push(Unsur::from(garis(p.into(), HITAM, tebal)));
    let a = if s == GayaGrid::Tambah { 1.3 } else { 2.2 };
    if s == GayaGrid::Tambah {
        for &x in &xs {
            for &y in &ys {
                l([[x - a, y], [x + a, y]], 0.25);
                l([[x, y - a], [x, y + a]], 0.25);
            }
        }
    }
    for &x in &xs {
        l([[x, fy], [x, fy + a]], 0.3);
        l([[x, fy + fh - a], [x, fy + fh]], 0.3);
    }
    for &y in &ys {
        l([[fx, y], [fx + a, y]], 0.3);
        let xr = if d.gabung { fx + fw - d.kop[0] - 3.0 } else { fx + fw };
        l([[xr - a, y], [xr, y]], 0.3);
    }
    o.splice(di..di, t);
}
fn catatan(o: &mut Vec<Unsur>, t: &Tata, d: &Bidang) {
    for (i, c) in t.catatan.iter().enumerate() {
        if c.teks.is_empty() || c.di[0] < d.x[0] || c.di[0] > d.x[1] || c.di[1] < d.x[2] || c.di[1] > d.x[3] {
            continue;
        }
        let (p, el) = (d.g(c.di), format!("note:{i}"));
        if c.panah {
            let q = d.g(c.ujung);
            let l = Some(js_hypot(q[0] - p[0], q[1] - p[1])).filter(|l| *l != 0.0).unwrap_or(1.0);
            let (ux, uy, hl, hw) = ((q[0] - p[0]) / l, (q[1] - p[1]) / l, 2.4, 0.9);
            let ekor = [q[0] - ux * hl, q[1] - uy * hl];
            o.push(Unsur { el: el.clone(), ..garis(vec![p, ekor], CATATAN, 0.4).into() });
            let tip = format!("tip:{i}");
            o.push(Unsur { el: tip.clone(), ..Op::Poli { p: vec![q, [ekor[0] - uy * hw, ekor[1] + ux * hw], [ekor[0] + uy * hw, ekor[1] - ux * hw]], isi: CATATAN }.into() });
            if t.geser {
                o.push(Unsur { op: Op::Lingkar { p: q, r: 1.6, isi: w(0xf08a4b) }, el: tip, pratinjau: true });
            }
        }
        o.push(Unsur { el, ..teks(p[0], p[1] + 1.0, 3.0, c.teks.clone(), CATATAN, Huruf::Tebal).tengah().halo().into() });
    }
}
/// `lyOrthoImg`: piksel ortofoto terdekat; di luar foto putih
fn ambil_orto(m: &Orto, b: [f64; 4], fw: f64, fh: f64) -> Gambar {
    let bulat = |v: f64| (v + 0.5).floor();
    let pw = 1600f64.min(bulat(fw * 6.0));
    let ph = bulat(pw * fh / fw);
    let (w, h) = (pw as usize, ph as usize);
    let mut o = vec![255; w * h * 3];
    for r in 0..h {
        let y = b[3] - (r as f64 + 0.5) / ph * (b[3] - b[2]);
        let rr = bulat((m.n0 - y) / m.dy);
        for c in 0..w {
            let x = b[0] + (c as f64 + 0.5) / pw * (b[1] - b[0]);
            let cc = bulat((x - m.e0) / m.dx);
            if rr >= 0.0 && cc >= 0.0 && rr < m.h as f64 && cc < m.w as f64 {
                let p = (rr as usize * m.w + cc as usize) * 3;
                o[(r * w + c) * 3..][..3].copy_from_slice(&m.px[p..p + 3]);
            }
        }
    }
    Gambar { w, h, rgb: o }
}

// ---------------------------------------------------------------- PDF
/// `lyPdf`: PDF 1.4 dengan huruf bawaan; ortofoto disimpan sebagai JPEG mutu 85
pub fn pdf(l: &[Lembar], zona: &str) -> Vec<u8> {
    const HURUF: [(Huruf, &str, &str); 5] = [(Huruf::Biasa, "H", "Helvetica"), (Huruf::Tebal, "B", "Helvetica-Bold"), (Huruf::Times, "T", "Times-Roman"), (Huruf::TimesTebal, "TB", "Times-Bold"), (Huruf::Courier, "C", "Courier")];
    let n = |v: f64| to_fixed(v * (72.0 / 25.4), 2);
    let warna = |c: Warna| c.map(|v| to_fixed(v as f64 / 255.0, 3)).join(" ");
    let esc = |s: &str| {
        let mut o = String::new();
        for c in s.encode_utf16() {
            match c {
                0x5c => o += "\\\\",
                0x28 => o += "\\(",
                0x29 => o += "\\)",
                0x20..=0x7e => o.push(c as u8 as char),
                0x2265 => o += ">=",
                0x2264 => o += "<=",
                _ => o.push('-'),
            }
        }
        o
    };
    let titik = |p: &[P2]| p.iter().enumerate().map(|(i, q)| format!("{} {} {}", n(q[0]), n(q[1]), if i > 0 { "l" } else { "m" })).collect::<Vec<_>>().join(" ");
    let empat = |r: &[f64; 4]| r.map(n).join(" ");
    let mut objek: Vec<Vec<u8>> = HURUF.iter().map(|h| format!("<< /Type /Font /Subtype /Type1 /BaseFont /{} /Encoding /WinAnsiEncoding >>", h.2).into_bytes()).collect();
    let induk = objek.len() + 1;
    objek.push(vec![]);
    let mut gs = IndexMap::<String, ()>::new();
    let mut gambar: Vec<Arc<Gambar>> = vec![];
    // nomor objek halaman, ukuran, nomor objek isinya, gambar yang dipakai
    let mut halaman = vec![];
    for h in l {
        let mut c: Vec<String> = vec![];
        let mut xo = vec![];
        for u in h.isi.iter().filter(|u| !u.pratinjau) {
            let mut buram = |a: f64| {
                gs.insert(angka(a), ());
                format!("q /GA{} gs", angka(a).replacen('.', "_", 1))
            };
            match &u.op {
                Op::Kotak { r, isi, alfa, tepi } => {
                    if let Some(i) = isi {
                        c.extend(alfa.map(&mut buram));
                        c.push(format!("{} rg {} re f", warna(*i), empat(r)));
                        c.extend(alfa.map(|_| "Q".into()));
                    }
                    if let Some((t, l)) = tepi {
                        c.push(format!("{} RG {} w {} re S", warna(*t), n(*l), empat(r)));
                    }
                }
                Op::Petak { r, isi, alfa } => {
                    c.push(format!("{} {} rg", buram(*alfa), warna(*isi)));
                    c.extend(r.iter().map(|r| format!("{} re", empat(r))));
                    c.push("f Q".into());
                }
                Op::Garis { p, warna: w, tebal, putus, .. } => {
                    let d = putus.map_or(String::new(), |d| format!("[{}] 0 d ", d.map(n).join(" ")));
                    c.push(format!("{} RG {} w 1 J 1 j {d}{} S{}", warna(*w), n(*tebal), titik(p), if putus.is_some() { " [] 0 d" } else { "" }));
                }
                Op::Poli { p, isi } => c.push(format!("{} rg {} h f", warna(*isi), titik(p))),
                Op::Lingkar { p: [x, y], r, isi } => {
                    let k = 0.5523 * r;
                    let q: [(&[f64], &str); 5] = [
                        (&[x + r, *y], "m"),
                        (&[x + r, y + k, x + k, y + r, *x, y + r], "c"),
                        (&[x - k, y + r, x - r, y + k, x - r, *y], "c"),
                        (&[x - r, y - k, x - k, y - r, *x, y - r], "c"),
                        (&[x + k, y - r, x + r, y - k, x + r, *y], "c"),
                    ];
                    c.push(format!("{} rg {} f", warna(*isi), q.iter().map(|(v, o)| format!("{} {o}", v.iter().map(|v| n(*v)).collect::<Vec<_>>().join(" "))).collect::<Vec<_>>().join(" ")));
                }
                Op::Jepit(r) => c.push(format!("q {} re W n", empat(r))),
                Op::Lepas => c.push("Q".into()),
                Op::Gambar { r, g } => {
                    let i = gambar.len();
                    gambar.push(g.clone());
                    xo.push(i);
                    c.push(format!("q {} 0 0 {} {} {} cm /Im{i} Do Q", n(r[2]), n(r[3]), n(r[0]), n(r[1])));
                }
                Op::Teks(t) => {
                    let f = HURUF.iter().find(|h| h.0 == t.huruf).unwrap().1;
                    let lb = lebar(&t.t, t.s, KECIL) * if t.huruf == Huruf::Courier { 1.15 } else { 1.0 };
                    let dx = match t.jangkar {
                        Jangkar::Awal => 0.0,
                        Jangkar::Tengah => -lb / 2.0,
                        Jangkar::Akhir => -lb,
                    };
                    let a = t.putar * std::f64::consts::PI / 180.0;
                    let (ca, sa) = (crate::jsmath::cos(a), crate::jsmath::sin(a));
                    let tm = format!("{} {} {} Tm ({}) Tj ET", [ca, sa, -sa, ca].map(|v| to_fixed(v, 4)).join(" "), n(t.p[0] + dx * ca), n(t.p[1] + dx * sa), esc(&t.t));
                    if t.halo {
                        c.push(format!("q 1 1 1 RG {} w 2 Tr BT /{f} {} Tf {tm} Q", n(t.s * 0.25), n(t.s)));
                    }
                    c.push(format!("{} rg BT /{f} {} Tf {tm}", warna(t.warna), n(t.s)));
                }
            }
        }
        let c = c.join("\n");
        objek.push(format!("<< /Length {} >>\nstream\n{c}\nendstream", c.len()).into_bytes());
        objek.push(vec![]);
        halaman.push((objek.len(), h.w, h.h, xo));
    }
    let awal_gs = objek.len() + 1;
    objek.extend(gs.keys().map(|a| format!("<< /Type /ExtGState /ca {a} /CA {a} >>").into_bytes()));
    let awal_im = objek.len() + 1;
    for g in &gambar {
        let mut j = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut j, 85).encode(&g.rgb, g.w as u32, g.h as u32, image::ExtendedColorType::Rgb8).expect("ukuran gambar sesuai");
        let mut o = format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", g.w, g.h, j.len()).into_bytes();
        o.append(&mut j);
        o.extend(b"\nendstream");
        objek.push(o);
    }
    let huruf = HURUF.iter().enumerate().map(|(i, h)| format!("/{} {} 0 R", h.1, i + 1)).collect::<Vec<_>>().join(" ");
    let gsr = gs.keys().enumerate().map(|(i, a)| format!("/GA{} {} 0 R", a.replacen('.', "_", 1), awal_gs + i)).collect::<Vec<_>>().join(" ");
    for (i, lw, lh, xo) in &halaman {
        let x = if xo.is_empty() { String::new() } else { format!(" /XObject << {} >>", xo.iter().map(|k| format!("/Im{k} {} 0 R", awal_im + k)).collect::<Vec<_>>().join(" ")) };
        objek[i - 1] = format!("<< /Type /Page /Parent {induk} 0 R /MediaBox [0 0 {} {}] /Contents {} 0 R /Resources << /Font << {huruf} >> /ExtGState << {gsr} >>{x} >> >>", n(*lw), n(*lh), i - 1).into_bytes();
    }
    objek[induk - 1] = format!("<< /Type /Pages /Kids [{}] /Count {} >>", halaman.iter().map(|h| format!("{} 0 R", h.0)).collect::<Vec<_>>().join(" "), halaman.len()).into_bytes();
    objek.push(format!("<< /Type /Catalog /Pages {induk} 0 R >>").into_bytes());
    objek.push(format!("<< /Producer (GC-Ex Grade Control Excellence) /Title ({}) >>", esc(&format!("Dig plan {zona}"))).into_bytes());
    let mut o = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut letak = vec![];
    for (i, b) in objek.iter().enumerate() {
        letak.push(o.len());
        o.extend(format!("{} 0 obj\n", i + 1).bytes());
        o.extend(b);
        o.extend(b"\nendobj\n");
    }
    let (xref, m) = (o.len(), objek.len());
    o.extend(format!("xref\n0 {}\n0000000000 65535 f \n", m + 1).bytes());
    letak.iter().for_each(|l| o.extend(format!("{l:010} 00000 n \n").bytes()));
    o.extend(format!("trailer\n<< /Size {} /Root {} 0 R /Info {m} 0 R >>\nstartxref\n{xref}\n%%EOF\n", m + 1, m - 1).bytes());
    o
}

// ---------------------------------------------------------------- ringkasan harian (`dayDlg`)
/// Rekap satu flitch per material dan per tujuan (kunci urut abjad), dan totalnya.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Harian {
    pub b: [f64; 2],
    pub elemen: Vec<String>,
    pub bahan: Vec<(String, Gabung)>,
    pub tujuan: Vec<(String, Gabung)>,
    pub total: Gabung,
    /// as-mined flitch yang sama
    pub aktual: Option<Gabung>,
}
/// `None` = belum ada dig block di flitch itu
pub fn harian(e: &BahanEkspor, b: [f64; 2]) -> Option<Harian> {
    let (b, _) = e.flitch().into_iter().find(|f| crate::strdb::sama(f.0, b))?;
    Some(Harian::dari(b, Hitung::baru(e.m, e.u, e.s, None, b).elemen, &e.hitung_flitch(b), e.l))
}
impl Harian {
    pub fn dari(b: [f64; 2], elemen: Vec<String>, it: &[Butir], l: &[Garis]) -> Harian {
    let it: Vec<&Butir> = it.iter().collect();
    let urut = |m: IndexMap<String, Gabung>| {
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
        v
    };
    Harian {
        b,
        elemen,
        bahan: urut(kelompok(&it, |q| l[q.i].ket.clone())),
        tujuan: urut(kelompok(&it, |q| q.tujuan.clone())),
        total: Gabung::dari(it.iter().copied()),
        aktual: None,
    }
    }
    pub fn csv(&self, ms: i64) -> Hasil {
        let q = |v: String| if v.contains(['"', ',', '\n']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v };
        let baris = |v: Vec<String>| v.into_iter().map(q).collect::<Vec<_>>().join(",");
        let r = |k: &str, n: &str, g: &Gabung| {
            let mut v = vec![k.to_string(), n.into(), g.n.to_string(), angka((g.ton + 0.5).floor())];
            v.extend(self.elemen.iter().map(|a| Some(g.kadar(a)).filter(|v| v.is_finite()).map_or(String::new(), |v| to_fixed(v, 4))));
            baris(v)
        };
        let mut o = vec![format!("Ringkasan harian,RL {} - {}", angka(self.b[0]), angka(self.b[1])), format!("Dibuat,{}", waktu::id(ms)), String::new()];
        o.push(baris(["Kelompok", "Nama", "Blok", "Ton"].map(String::from).into_iter().chain(self.elemen.iter().cloned()).collect()));
        o.extend(self.bahan.iter().map(|(k, g)| r("Material", k, g)));
        o.extend(self.tujuan.iter().map(|(k, g)| r("Tujuan", k, g)));
        o.push(r("Total", "RENCANA", &self.total));
        o.extend(self.aktual.iter().map(|g| r("Total", "AKTUAL as-mined", g)));
        (format!("GCEx_RingkasanHarian_RL{}.csv", angka(self.b[0])), format!("\u{feff}{}", o.join("\r\n")).into_bytes())
    }
}
