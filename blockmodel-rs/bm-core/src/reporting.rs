//! Reporting block model: tonase × kadar per cut-off dan per RL / kategori dengan constraint (`rpbm.js`, `rpsub.js`, `rpsfrac.js`),
//! perbandingan metode tonase (`rpmetode.js`), dan laporan per desain pit / progres topo-ke-topo (`rppit.js`).
use crate::js;
use crate::mesh::Mesh;
use crate::model::{KOSONG, Model, baca_ta};
use crate::permukaan::{P3, segitiga_asli};
use crate::pilih::Atur as AturBlok;
use crate::poligon::P2;
use crate::rujukan::{Muka, Rujukan};
use crate::satuan::el_unit;
use crate::spasial::{Garis, TopoZ, rapat};
use crate::tin::{tinz, tinz_tri};
use indexmap::IndexMap;
use regex::Regex;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, LazyLock, Mutex};

/// Z permukaan di koordinat lokal; `None` = di luar jangkauannya.
pub type Fz = Arc<dyn Fn(f64, f64) -> Option<f64> + Send + Sync>;

// ---------- permukaan ----------
/// `rpSurf`: TIN yang sama dengan tampilan; IDW hanya bila TIN tidak bisa dibuat.
pub fn z_garis(g: &[Vec<P3>]) -> Option<Fz> {
    if g.iter().all(Vec::is_empty) {
        return None;
    }
    if let Some((x, y, z, t)) = segitiga_asli(g) {
        return tinz_tri(&x, &y, &z, &t).map(|t| Arc::new(move |x, y| t.z(x, y).filter(|z| z.is_finite())) as Fz);
    }
    let r = rapat(g, 2.0).concat();
    let bertambah = r.len() > g.iter().map(Vec::len).sum::<usize>();
    Some(match tinz(&r, 8.0, bertambah) {
        Some(t) => Arc::new(move |x, y| t.z(x, y).filter(|z| z.is_finite())),
        None => {
            let i = TopoZ::dari(&[r]);
            Arc::new(move |x, y| i.idw(x, y))
        }
    })
}
/// Titik lepas (survei): ditriangulasi apa adanya, tanpa dirapatkan.
fn z_titik(p: &[P3]) -> Option<Fz> {
    let t = tinz(p, 8.0, false)?;
    Some(Arc::new(move |x, y| t.z(x, y).filter(|z| z.is_finite())))
}
/// `rpTinFn`: segitiga wireframe / DTM apa adanya (koordinat dunia) → Z terendah dan tertinggi di (x, y).
pub struct SegitigaZ {
    m: Arc<Mesh>,
    k: [f64; 4],
    b: f64,
    sel: HashMap<(i64, i64), Vec<u32>>,
}
impl SegitigaZ {
    pub fn baru(m: Arc<Mesh>) -> SegitigaZ {
        let k = m.v.iter().fold([1e18, -1e18, 1e18, -1e18], |k: [f64; 4], p| [k[0].min(p[0]), k[1].max(p[0]), k[2].min(p[1]), k[3].max(p[1])]);
        let b = (((k[1] - k[0]) * (k[3] - k[2])).max(1.0) / (m.t.len().max(1)) as f64).sqrt() * 2.0;
        let b = b.clamp(1.0, 100.0);
        let mut sel: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
        for (i, t) in m.t.iter().enumerate() {
            let q = t.map(|i| m.v[i as usize]);
            let r = |c: usize, o: f64| {
                let (a, z) = (q[0][c].min(q[1][c]).min(q[2][c]), q[0][c].max(q[1][c]).max(q[2][c]));
                ((a - o) / b).floor() as i64..=((z - o) / b).floor() as i64
            };
            for x in r(0, k[0]) {
                for y in r(1, k[2]) {
                    sel.entry((x, y)).or_default().push(i as u32);
                }
            }
        }
        SegitigaZ { m, k, b, sel }
    }
    pub fn z(&self, x: f64, y: f64) -> Option<[f64; 2]> {
        let k = &self.k;
        if x < k[0] || x > k[1] || y < k[2] || y > k[3] {
            return None;
        }
        let l = self.sel.get(&(((x - k[0]) / self.b).floor() as i64, ((y - k[2]) / self.b).floor() as i64))?;
        let mut o = [f64::INFINITY, f64::NEG_INFINITY];
        for &t in l {
            let [p, q, r] = self.m.t[t as usize].map(|i| self.m.v[i as usize]);
            let d = (q[1] - r[1]) * (p[0] - r[0]) + (r[0] - q[0]) * (p[1] - r[1]);
            if d.abs() < 1e-12 {
                continue;
            }
            let a = ((q[1] - r[1]) * (x - r[0]) + (r[0] - q[0]) * (y - r[1])) / d;
            let b = ((r[1] - p[1]) * (x - r[0]) + (p[0] - r[0]) * (y - r[1])) / d;
            let c = 1.0 - a - b;
            if a < -1e-9 || b < -1e-9 || c < -1e-9 {
                continue;
            }
            let z = a * p[2] + b * q[2] + c * r[2];
            o = [o[0].min(z), o[1].max(z)];
        }
        (o[1] > f64::NEG_INFINITY).then_some(o)
    }
}
/// `rpInside`: titik di dalam solid tertutup, dihitung dari jumlah segitiga di atasnya. Koordinat lokal presisi tunggal, seperti HTML.
struct Dalam {
    v: Vec<P3>,
    t: Vec<[u32; 3]>,
    k: [f64; 2],
    c: f64,
    n: [usize; 2],
    sel: Vec<Vec<u32>>,
}
impl Dalam {
    fn baru(m: &Mesh, off: [f64; 2]) -> Dalam {
        let v = lokal32(m, off);
        let k = v.iter().fold([1e18, -1e18, 1e18, -1e18], |k: [f64; 4], p| [k[0].min(p[0]), k[1].max(p[0]), k[2].min(p[1]), k[3].max(p[1])]);
        let (w, h) = (k[1] - k[0], k[3] - k[2]);
        let mut c = (w * h / (m.t.len() as f64 / 3.0).max(1.0)).sqrt().max(0.5);
        let sel_n = |c: f64| [(w / c).ceil().max(1.0) as usize, (h / c).ceil().max(1.0) as usize];
        while (sel_n(c)[0] * sel_n(c)[1]) as f64 > 2e6 {
            c *= 1.5;
        }
        let n = sel_n(c);
        let mut sel = vec![vec![]; n[0] * n[1]];
        for (i, t) in m.t.iter().enumerate() {
            let q = t.map(|i| v[i as usize]);
            let r = |a: usize, o: f64, n: usize| {
                let (lo, hi) = (q[0][a].min(q[1][a]).min(q[2][a]), q[0][a].max(q[1][a]).max(q[2][a]));
                (((lo - o) / c).floor() as i64).max(0)..=(((hi - o) / c).floor() as i64).min(n as i64 - 1)
            };
            for y in r(1, k[2], n[1]) {
                for x in r(0, k[0], n[0]) {
                    sel[y as usize * n[0] + x as usize].push(i as u32);
                }
            }
        }
        Dalam { v, t: m.t.clone(), k: [k[0], k[2]], c, n, sel }
    }
    fn di(&self, x: f64, y: f64, z: f64) -> bool {
        let (x, y) = (x + 1.37e-6, y + 2.71e-6);
        let (i, j) = (((x - self.k[0]) / self.c).floor(), ((y - self.k[1]) / self.c).floor());
        if !(i >= 0.0 && j >= 0.0 && i < self.n[0] as f64 && j < self.n[1] as f64) {
            return false;
        }
        let atas = self.sel[j as usize * self.n[0] + i as usize].iter().filter(|&&t| {
            let [p, q, r] = self.t[t as usize].map(|i| self.v[i as usize]);
            let d = (q[1] - r[1]) * (p[0] - r[0]) + (r[0] - q[0]) * (p[1] - r[1]);
            if d.abs() < 1e-12 {
                return false;
            }
            let a = ((q[1] - r[1]) * (x - r[0]) + (r[0] - q[0]) * (y - r[1])) / d;
            let b = ((r[1] - p[1]) * (x - r[0]) + (p[0] - r[0]) * (y - r[1])) / d;
            let c = 1.0 - a - b;
            a >= 0.0 && b >= 0.0 && c >= 0.0 && a * p[2] + b * q[2] + c * r[2] > z
        });
        atas.count() % 2 == 1
    }
}
/// `mdLocal`: titik permukaan di koordinat lokal, presisi tunggal.
pub fn lokal32(m: &Mesh, off: [f64; 2]) -> Vec<P3> {
    m.v.iter().map(|p| [(p[0] - off[0]) as f32 as f64, (p[1] - off[1]) as f32 as f64, p[2] as f32 as f64]).collect()
}
/// Titik asli survei yang diimport dari Pit & progres, koordinat lokal.
pub fn titik_survei(m: &Muka) -> Option<Vec<P3>> {
    let p = m.lain.get("pts")?;
    let k = |n: &str| baca_ta(&p[n]).ok();
    let (x, y, z) = (k("x")?, k("y")?, k("z")?);
    (!x.is_empty() && x.len() == y.len() && y.len() == z.len()).then(|| (0..x.len()).map(|i| [x[i], y[i], z[i]]).collect())
}

/// Permukaan yang dipakai sebagai batas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Asal {
    Topo,
    Pit,
    /// urutan di Data Referensi / wireframe
    Muka(usize),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Poligon {
    pub id: String,
    pub label: String,
    pub cincin: Vec<Vec<P2>>,
}
/// Data project yang dipakai laporan. Permukaan disusun sekali lalu dipakai ulang.
#[derive(Clone)]
pub struct Sumber {
    /// koordinat lokal, tanpa dibatasi area data
    pub topo: Arc<Garis>,
    pub pit: Arc<Garis>,
    pub ruj: Arc<Rujukan>,
    pub off: [f64; 2],
    pub poligon: Vec<Poligon>,
    #[allow(clippy::type_complexity)]
    pub memo: Arc<Mutex<HashMap<(Asal, bool), Option<Fz>>>>,
}
impl Sumber {
    pub fn muka(&self, i: usize) -> Option<&Muka> {
        self.ruj.muka.get(i)
    }
    /// `zf`: `atas` = sisi atas permukaan yang bertumpuk, selain itu sisi bawahnya
    pub fn z(&self, a: Asal, atas: bool) -> Option<Fz> {
        if let Some(f) = self.memo.lock().unwrap().get(&(a, atas)) {
            return f.clone();
        }
        let f = match a {
            Asal::Topo => z_garis(&self.topo),
            Asal::Pit => z_garis(&self.pit),
            Asal::Muka(i) => self.muka(i).and_then(|m| match titik_survei(m) {
                Some(p) => z_titik(&p),
                None => {
                    let (s, o) = (SegitigaZ::baru(m.m.clone()), self.off);
                    Some(Arc::new(move |x: f64, y: f64| s.z(x + o[0], y + o[1]).map(|z| z[atas as usize])) as Fz)
                }
            }),
        };
        self.memo.lock().unwrap().insert((a, atas), f.clone());
        f
    }
    /// Nama di daftar pilihan (`srcs`)
    pub fn label(&self, a: Asal) -> String {
        match a {
            Asal::Topo => "Topografi aktif".into(),
            Asal::Pit => "Desain pit aktif".into(),
            Asal::Muka(i) => self.muka(i).map_or("?".into(), |w| {
                let j = if w.lain.get("survei").is_some_and(|v| *v == true) { "Survei (Data Referensi): " } else if w.lain.contains_key("gab") { "Data Spasial: " } else if w.permukaan { "Permukaan DTM: " } else { "Wireframe: " };
                format!("{j}{}", w.m.nama)
            }),
        }
    }
    /// Nama di hasil (`zf().n`)
    fn nama(&self, a: Asal) -> String {
        match a {
            Asal::Topo => "topografi aktif".into(),
            Asal::Pit => "desain pit aktif".into(),
            Asal::Muka(i) => self.muka(i).map_or("?".into(), |w| if titik_survei(w).is_some() { format!("survei {}", w.m.nama) } else { format!("{}{}", if w.permukaan { "Permukaan DTM " } else { "Wireframe " }, w.m.nama) }),
        }
    }
    /// Semua permukaan yang bisa dipilih
    pub fn daftar(&self) -> Vec<Asal> {
        let ada = |g: &Garis| g.iter().any(|p| !p.is_empty());
        let mut o = vec![];
        o.extend(ada(&self.topo).then_some(Asal::Topo));
        o.extend(ada(&self.pit).then_some(Asal::Pit));
        o.extend((0..self.ruj.muka.len()).map(Asal::Muka));
        o
    }
    /// Permukaan ini garis / titik yang disusun segitiganya sendiri, bukan DTM (`rpDtmJenis`).
    pub fn bukan_dtm(&self, a: Asal) -> bool {
        match a {
            Asal::Topo => segitiga_asli(&self.topo).is_none(),
            Asal::Pit => segitiga_asli(&self.pit).is_none(),
            Asal::Muka(_) => false,
        }
    }
}
/// `rpPolySrc`. `dig` = string digitasi tertutup (nomor, titik lokal), `am` = poligon as-mined aktif.
pub fn poligon_tersedia(r: &Rujukan, dig: &[(i64, Vec<P2>)], am: Vec<Vec<P2>>, off: [f64; 2]) -> Vec<Poligon> {
    let mut o = vec![];
    for (i, s) in r.tali.iter().enumerate() {
        let g: Vec<_> = s.g.iter().filter(|q| q.p.len() >= 3).collect();
        let mut no: Vec<f64> = g.iter().map(|q| q.sn.unwrap_or(0.0)).collect();
        no.sort_by(f64::total_cmp);
        no.dedup();
        if no.is_empty() {
            continue;
        }
        let ambil = |n: Option<f64>| g.iter().filter(|q| n.is_none_or(|n| q.sn.unwrap_or(0.0) == n)).map(|q| q.p.iter().map(|p| [p[0] - off[0], p[1] - off[1]]).collect()).collect();
        o.push(Poligon { id: format!("st:{i}:*"), label: format!("String {}{} · {} segmen", s.nama, if no.len() > 1 { " (semua nomor)" } else { "" }, g.len()), cincin: ambil(None) });
        if no.len() > 1 {
            o.extend(no.iter().map(|&n| Poligon { id: format!("st:{i}:{}", js::angka(n)), label: format!("String {} · nomor {}", s.nama, js::angka(n)), cincin: ambil(Some(n)) }));
        }
    }
    let dig: Vec<_> = dig.iter().filter(|d| d.1.len() >= 3).collect();
    if !dig.is_empty() {
        o.push(Poligon { id: "dg:*".into(), label: format!("String digitasi / dig block (semua tertutup) · {}", dig.len()), cincin: dig.iter().map(|d| d.1.clone()).collect() });
        let mut by: BTreeMap<i64, Vec<Vec<P2>>> = BTreeMap::new();
        dig.iter().for_each(|d| by.entry(d.0).or_default().push(d.1.clone()));
        if by.len() > 1 {
            o.extend(by.into_iter().map(|(n, c)| Poligon { id: format!("dg:{n}"), label: format!("String digitasi nomor {n} · {} poligon", c.len()), cincin: c }));
        }
    }
    let am: Vec<_> = am.into_iter().filter(|p| p.len() >= 3).collect();
    if !am.is_empty() {
        o.push(Poligon { id: "am:*".into(), label: format!("Boundary as-mined (semua aktif) · {}", am.len()), cincin: am });
    }
    o
}
/// Titik di dalam salah satu cincin (`rpPip`).
fn di_poligon(c: &[(Vec<P2>, [f64; 4])], x: f64, y: f64) -> bool {
    c.iter().any(|(p, b)| {
        if x < b[0] || x > b[1] || y < b[2] || y > b[3] {
            return false;
        }
        let (mut d, mut j) = (false, p.len() - 1);
        for i in 0..p.len() {
            let (a, b) = (p[i], p[j]);
            if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
                d = !d;
            }
            j = i;
        }
        d
    })
}

// ---------- blok induk octree ----------
/// Ukuran yang mungkin dipakai sebagai sub-blok minimum (`rpSubInfo`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Calon {
    /// blok terkecil yang termuat
    pub muat: [f64; 3],
    /// akar / 2^L menurut kepala `.mdl`
    pub kepala: Option<[f64; 3]>,
    /// blok terkecil di seluruh berkas `.mdl`, atau di model bila bukan dari `.mdl`
    pub berkas: Option<[f64; 3]>,
    pub mdl: bool,
}
impl Calon {
    pub fn dari(m: &Model) -> Calon {
        let muat = [&m.sx, &m.sy, &m.sz].map(|s| s.iter().map(|&v| v as f64).filter(|v| *v > 0.0).fold(f64::INFINITY, f64::min));
        let Some(akar) = m.mdl["root"].as_array().filter(|a| a.len() == 3).map(|a| [0, 1, 2].map(|k| a[k].as_f64().unwrap_or(f64::NAN))) else {
            return Calon { muat, kepala: None, berkas: Some(muat), mdl: false };
        };
        let ukuran = |l: usize| akar.map(|r| r * 2f64.powi(-(l as i32)));
        // tidak ada blok termuat yang lebih kecil daripada ukuran itu
        let wajar = |s: &[f64; 3]| !(0..3).any(|k| muat[k] < s[k] * (1.0 - 1e-6));
        let terdalam = m.mdl["fL"].as_u64().unwrap_or(0) as usize;
        let mentah: Vec<u8> = crate::model::baca_ta(&m.mdl["hraw"]).unwrap_or_default().into_iter().map(|v| v as u8).collect();
        let l = crate::mdl::tingkat(&mentah, m.mdl["nmB"].as_u64().unwrap_or(0) as usize);
        Calon { muat, kepala: l.filter(|l| terdalam <= *l).map(ukuran).filter(wajar), berkas: (terdalam > 0).then(|| ukuran(terdalam)).filter(wajar), mdl: true }
    }
    /// Urutan: isian pemakai, kepala `.mdl`, blok terkecil di berkas, blok terkecil yang termuat (dengan peringatan).
    pub fn pilih(&self, u: &AturBlok) -> SubMin {
        let cara = u.sub_cara();
        let di_berkas = if self.mdl { "blok terkecil di berkas .mdl" } else { "blok terkecil di model" };
        let (s, asal) = match (cara, u.sub_isian(), self.berkas, self.kepala) {
            ("isi", Some(s), ..) => (s, "isian pemakai"),
            ("berkas", _, Some(s), _) => (s, di_berkas),
            (.., Some(s)) => (s, "header .mdl"),
            (_, _, Some(s), _) => (s, di_berkas),
            _ => (self.muat, "blok terkecil yang termuat"),
        };
        let awas = match (self.kepala, self.berkas) {
            _ if asal == "blok terkecil yang termuat" => "PERHATIAN: ukuran sub-blok minimum berkas tidak diketahui, dipakai blok terkecil yang termuat; import ulang .mdl atau isi ukurannya di Block Model › Sub-blok minimum".into(),
            (Some(h), Some(b)) if asal == "header .mdl" && cara != "header" && cara != "berkas" && h[0] < b[0] * (1.0 - 1e-6) => {
                format!("PERHATIAN: sub-blok minimum menurut header {}, blok terkecil di berkas {}; pilih salah satu di Block Model › Sub-blok minimum", ukuran_sub(h), ukuran_sub(b))
            }
            _ => String::new(),
        };
        SubMin { s, asal, awas }
    }
}
/// `rpSubD`: 5×5×2,5 m
pub fn ukuran_sub(s: [f64; 3]) -> String {
    s.map(|v| js::angka(js::r_fixed(v, 4)).replace('.', ",")).join("×") + " m"
}
/// `rpSubMin`: ukuran sub-blok minimum yang dipakai, sumbernya, dan peringatannya
#[derive(Debug, Clone, PartialEq)]
pub struct SubMin {
    pub s: [f64; 3],
    pub asal: &'static str,
    pub awas: String,
}
/// Paling banyak kolom sub-blok dari satu blok; di atas ini ukurannya hampir pasti salah isi.
const KOLOM_MAKS: usize = 1 << 24;
impl SubMin {
    pub fn dari(m: &Model, u: &AturBlok) -> SubMin {
        Calon::dari(m).pilih(u)
    }
    /// `rpSubN`: banyak sub-blok per sumbu
    pub fn bagi(&self, s: [f64; 3]) -> [usize; 3] {
        std::array::from_fn(|k| {
            let r = (s[k] / self.s[k] + 0.5).floor();
            if r.is_finite() && r > 1.0 { r as usize } else { 1 }
        })
    }
    pub fn periksa(&self, b: [f64; 3], n: [usize; 3]) -> Result<(), String> {
        if n[0].saturating_mul(n[1]) <= KOLOM_MAKS {
            return Ok(());
        }
        Err(format!("Sub-blok minimum terlalu kecil: satu blok {} menjadi {} kolom. Perbesar di Block Model › Sub-blok minimum.", ukuran_sub(b), js::ribuan(n[0].saturating_mul(n[1]))))
    }
    /// `rpSubTeks`: keterangan untuk hasil dan CSV
    pub fn teks(&self, n_induk: usize) -> String {
        let a = if n_induk > 0 { format!("{} blok induk dipecah ke ", js::ribuan(n_induk)) } else { String::new() };
        let w = if self.awas.is_empty() { String::new() } else { format!(" · {}", self.awas) };
        format!("{a}sub-blok minimum {} ({}){w}", ukuran_sub(self.s), self.asal)
    }
}

// ---------- setelan ----------
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Batas {
    Tidak,
    /// di bawah topografi
    Topo,
    /// di antara desain pit dan topografi
    Pit,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Domain {
    Semua,
    Kategori(String),
    /// di dalam wireframe ke-
    Solid(usize),
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kelompok {
    Tanpa,
    Bench,
    Kategori,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Banding {
    Ge,
    Le,
    Eq,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Atur {
    pub kadar: String,
    pub atribut: Vec<String>,
    pub satuan: HashMap<String, String>,
    pub domain: Domain,
    /// kategori yang dimatikan
    pub kat_mati: Vec<String>,
    pub batas: Batas,
    /// isian RL; kosong = tanpa batas
    pub z0: String,
    pub z1: String,
    /// id poligon; kosong = tanpa
    pub poligon: String,
    pub poli_luar: bool,
    pub f_attr: String,
    pub f_op: Banding,
    pub f_nilai: String,
    pub cutoff: String,
    pub grup: Kelompok,
    pub tinggi: f64,
    pub acuan: f64,
    pub kat_attr: String,
    /// batas DTM tambahan: permukaan ke-, di atasnya (`true`) atau di bawahnya
    pub dtm: Vec<(usize, bool)>,
    /// timbang dengan `sb_frac`
    pub frac: bool,
    /// timbang dengan proporsi volume terhadap permukaan, telapak dibagi n × n
    pub proporsi: bool,
    pub kolom: usize,
}
static BUKAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(x|y|z|xc|yc|zc|x_?cent|y_?cent|z_?cent|dx|dy|dz|xinc|yinc|zinc|sg|dens|density|bd|rock|class|kelas|est_|domain|id$|ijk)").unwrap());
static PERSEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(cu|zn|pb|fe|s|stot|scis|c|mn)(_|pct|$)|pct$").unwrap());
static TT_BUKAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(sb_frac|est_.*|sg|dens|density|bd|x|y|z|xc|yc|zc|dx|dy|dz)$").unwrap());
/// `rpUnitDef`
pub fn satuan_bawaan(a: &str, u: &AturBlok) -> String {
    let s = el_unit(a, &u.satuan());
    if !s.is_empty() { s } else if PERSEN.is_match(a) { "%".into() } else { "g/t".into() }
}
impl Atur {
    /// `rpDef`. `flitch` = RL atas dan bawah flitch aktif.
    pub fn bawaan(m: &Model, u: &AturBlok, flitch: Option<[f64; 2]>, ada_topo: bool) -> Atur {
        let g: Vec<&String> = m.num.keys().filter(|a| !BUKAN.is_match(a)).collect();
        let k = g.iter().find(|a| ***a == u.attr).or_else(|| g.iter().find(|a| a.to_lowercase().starts_with("au"))).or(g.first()).copied().or(m.num.keys().next()).cloned().unwrap_or_default();
        let mut l = vec![k.clone()];
        for a in g {
            if l.len() < 4 && !l.contains(a) {
                l.push(a.clone());
            }
        }
        let f = flitch.filter(|f| f[0] > f[1]);
        Atur {
            satuan: l.iter().map(|a| (a.clone(), satuan_bawaan(a, u))).collect(),
            kadar: k,
            atribut: l,
            domain: Domain::Semua,
            kat_mati: vec![],
            batas: if ada_topo { Batas::Topo } else { Batas::Tidak },
            z0: String::new(),
            z1: String::new(),
            poligon: String::new(),
            poli_luar: false,
            f_attr: String::new(),
            f_op: Banding::Ge,
            f_nilai: String::new(),
            cutoff: "0, 0.3, 0.5, 1, 2".into(),
            grup: Kelompok::Bench,
            tinggi: f.map_or(5.0, |f| js::r_fixed(f[0] - f[1], 3)),
            acuan: f.map_or(0.0, |f| f[0]),
            kat_attr: String::new(),
            dtm: vec![],
            frac: false,
            proporsi: false,
            kolom: 4,
        }
    }
    pub fn satuan_dari(&self, a: &str) -> &str {
        self.satuan.get(a).filter(|s| !s.is_empty()).map_or("g/t", String::as_str)
    }
    pub fn centang(&mut self, a: &str, on: bool, u: &AturBlok) {
        self.atribut.retain(|b| b != a);
        if on {
            self.atribut.push(a.into());
            self.satuan.entry(a.into()).or_insert_with(|| satuan_bawaan(a, u));
        }
    }
    /// Permukaan ke-`i` dihapus dari Data Referensi: batas yang memakainya ikut lepas, urutan sesudahnya bergeser.
    /// String ke-`i` dilepas: poligon `st:<urutan>:<nomor>` yang memakainya ikut lepas, urutan sesudahnya bergeser.
    pub fn hapus_tali(&mut self, i: usize) {
        let Some((k, no)) = self.poligon.strip_prefix("st:").and_then(|p| p.split_once(':')) else { return };
        match k.parse::<usize>() {
            Ok(k) if k == i => self.poligon.clear(),
            Ok(k) if k > i => self.poligon = format!("st:{}:{no}", k - 1),
            _ => {}
        }
    }
    pub fn hapus_muka(&mut self, i: usize) {
        self.dtm.retain(|d| d.0 != i);
        self.dtm.iter_mut().filter(|d| d.0 > i).for_each(|d| d.0 -= 1);
        match &mut self.domain {
            Domain::Solid(k) if *k == i => self.domain = Domain::Semua,
            Domain::Solid(k) if *k > i => *k -= 1,
            _ => {}
        }
    }
}
fn cutoff(t: &str) -> Vec<f64> {
    let mut c: Vec<f64> = t.split([';', ',', ' ']).map(js::parse_float).filter(|v| v.is_finite()).collect();
    c.sort_by(f64::total_cmp);
    if c.is_empty() { vec![0.0] } else { c }
}

// ---------- hasil ----------
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Grup {
    Total,
    Bench(i64),
    Kat(String),
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Isi {
    pub n: i64,
    pub vol: f64,
    pub ton: f64,
    /// per atribut: Σ kadar × ton, dan ton yang berkadar
    pub s: Vec<[f64; 2]>,
}
impl Isi {
    pub fn kadar(&self, k: usize) -> f64 {
        let [s, w] = self.s[k];
        if w != 0.0 { s / w } else { f64::NAN }
    }
    fn tambah(&mut self, b: &Isi) {
        self.n += b.n;
        self.vol += b.vol;
        self.ton += b.ton;
        self.s.resize(b.s.len(), [0.0; 2]);
        for (a, b) in self.s.iter_mut().zip(&b.s) {
            *a = [a[0] + b[0], a[1] + b[1]];
        }
    }
}
/// `rpMetal`
pub fn logam(ton: f64, kadar: f64, satuan: &str) -> f64 {
    match satuan {
        "%" => ton * kadar / 100.0,
        "ppb" => ton * kadar / 1000.0,
        _ => ton * kadar,
    }
}
/// Blok yang tidak dilaporkan, menurut alasannya.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Alasan {
    Domain,
    Permukaan,
    LuarDtm,
    Elevasi,
    Poligon,
    Saring,
    KadarKosong,
    Sg,
    Frac,
}
pub const ALASAN: [(&str, &str); 9] =
    [("dom", "domain"), ("surf", "permukaan"), ("ext", "di luar DTM"), ("z", "elevasi"), ("poly", "poligon"), ("f", "filter"), ("nan", "kadar kosong"), ("sg", "SG 0"), ("frac", "proporsi sub-blok 0")];

#[derive(Debug, Clone)]
pub struct Hasil {
    pub bm: String,
    pub cut: Vec<f64>,
    /// per cut-off
    pub baris: Vec<IndexMap<Grup, Isi>>,
    pub atribut: Vec<String>,
    pub satuan: Vec<String>,
    pub kadar: String,
    /// blok yang lolos, dan blok model
    pub n: [usize; 2],
    pub keluar: [usize; 9],
    pub label: String,
    pub grup: Kelompok,
    pub tinggi: f64,
    pub acuan: f64,
    /// uraian constraint selain domain
    pub uraian: Vec<String>,
    pub sg: String,
    pub frac: String,
    /// blok sebagian karena `sb_frac`, dan karena permukaan
    pub sebagian: [usize; 2],
    pub n_induk: usize,
    pub topeng: Vec<bool>,
    /// permukaan yang bukan DTM
    pub bukan_dtm: Vec<&'static str>,
}
pub type Ganti = (Option<Fz>, Option<Fz>);

enum Nasib {
    Buang(Alasan),
    Lolos(f64),
}
/// `rpRun`. `ganti` = permukaan atas dan bawah dari luar (per pit, topo-ke-topo).
pub fn hitung(m: &Model, u: &AturBlok, o: &Atur, src: &Sumber, ganti: Option<&Ganti>) -> Result<Hasil, String> {
    let cut = cutoff(&o.cutoff);
    let g = m.num.get(&o.kadar).ok_or("Pilih atribut kadar untuk cut-off.")?;
    let mut atribut: Vec<String> = o.atribut.iter().filter(|a| m.num.contains_key(*a)).cloned().collect();
    if !atribut.contains(&o.kadar) {
        atribut.insert(0, o.kadar.clone());
    }
    // domain
    type Uji<'a> = Box<dyn Fn(usize, f64, f64, f64) -> bool + 'a>;
    let (dalam, label): (Option<Uji>, String) = match &o.domain {
        Domain::Semua => (None, "semua blok".into()),
        Domain::Kategori(k) => match m.kat.get(k) {
            None => (None, String::new()),
            Some(c) => {
                let on: Vec<bool> = c.kamus.iter().map(|d| !o.kat_mati.contains(d)).collect();
                let l: Vec<&str> = c.kamus.iter().zip(&on).filter(|x| *x.1).map(|x| x.0.as_str()).collect();
                let l = format!("{k} = {}", l.join(", "));
                (Some(Box::new(move |i, _, _, _| c.kode[i] != KOSONG && on[c.kode[i] as usize])), l)
            }
        },
        Domain::Solid(i) => {
            let w = src.muka(*i).ok_or("Wireframe tidak ditemukan.")?;
            let d = Dalam::baru(&w.m, src.off);
            (Some(Box::new(move |_, x, y, z| d.di(x, y, z))), format!("di dalam wireframe {}", w.m.nama))
        }
    };
    // permukaan
    let (mut tz, mut pz) = (None, None);
    if o.batas != Batas::Tidak {
        tz = Some(src.z(Asal::Topo, true).ok_or("Topografi belum ada (Data Spasial › Topografi).")?);
    }
    if o.batas == Batas::Pit {
        pz = Some(src.z(Asal::Pit, false).ok_or("Desain pit belum ada (Data Spasial › Desain pit).")?);
    }
    if let Some((t, p)) = ganti {
        (tz, pz) = (t.clone(), p.clone());
    }
    let sx: Vec<(SegitigaZ, bool)> = o.dtm.iter().map(|&(i, a)| Some((SegitigaZ::baru(src.muka(i)?.m.clone()), a))).collect::<Option<_>>().ok_or("Batas DTM tambahan tidak ditemukan. Hapus barisnya atau import ulang.")?;
    let (z0, z1) = (js::parse_float(&o.z0), js::parse_float(&o.z1));
    let kotak = |p: &Vec<P2>| p.iter().fold([1e18, -1e18, 1e18, -1e18], |b: [f64; 4], q| [b[0].min(q[0]), b[1].max(q[0]), b[2].min(q[1]), b[3].max(q[1])]);
    let poli = if o.poligon.is_empty() { None } else { Some(src.poligon.iter().find(|p| p.id == o.poligon && !p.cincin.is_empty()).ok_or("Poligon area tidak ditemukan.")?) };
    let cincin: Option<Vec<_>> = poli.map(|p| p.cincin.iter().map(|c| (c.clone(), kotak(c))).collect());
    let fa = m.num.get(&o.f_attr);
    let fv = js::parse_float(&o.f_nilai);
    let sg = u.sg_blok(m);
    let ada_batas = tz.is_some() || pz.is_some() || !sx.is_empty();
    let sf = (o.proporsi && ada_batas).then(|| Proporsi { tz: tz.clone(), pz: pz.clone(), sx: &sx, off: src.off, n: if o.kolom == 0 { 4 } else { o.kolom.min(10) }, memo: HashMap::new() });
    let mut sf = sf;
    let tinggi = if o.tinggi == 0.0 || o.tinggi.is_nan() { 5.0 } else { o.tinggi }.max(0.1);
    let acuan = if o.acuan.is_nan() { 0.0 } else { o.acuan };
    let kat = (o.grup == Kelompok::Kategori).then(|| m.kat.get(&o.kat_attr)).flatten();
    let fr = m.num.get("sb_frac").filter(|_| o.frac);

    let bergantung_letak = matches!(o.domain, Domain::Solid(_));
    let mut kolom = Kolom::baru(tz.clone(), pz.clone(), &sx);
    let gagal_saring = |i: usize| {
        fa.is_some_and(|a| {
            let v = a[i] as f64;
            !v.is_finite()
                || match o.f_op {
                    Banding::Ge => v < fv,
                    Banding::Le => v > fv,
                    Banding::Eq => (v - fv).abs() > 1e-9,
                }
        })
    };
    let kadar_kosong = |i: usize| !(g[i] as f64).is_finite() || g[i] as f64 <= -90.0;
    // satu titik: blok berukuran minimum, atau sub-blok pertama blok induk (alasannya dipakai bila tidak ada yang lolos)
    let nasib = |i: usize, [x, y, z]: P3, w: P2, s: P3, kolom: &mut Kolom, sf: &mut Option<Proporsi>| -> Nasib {
        use Nasib::*;
        if z < z0 || z > z1 {
            return Buang(Alasan::Elevasi);
        }
        if let Some(c) = &cincin
            && di_poligon(c, x, y) == o.poli_luar
        {
            return Buang(Alasan::Poligon);
        }
        if gagal_saring(i) {
            return Buang(Alasan::Saring);
        }
        let mut f = 1.0;
        if let Some(p) = sf {
            let (b, luar) = p.hitung(x, y, z, s);
            if !(b > 0.0) {
                return Buang(if luar { Alasan::LuarDtm } else { Alasan::Permukaan });
            }
            f = b;
        } else if ada_batas
            && let Some(r) = kolom.di([x, y], w).uji(z)
        {
            return Buang(r);
        }
        if dalam.as_ref().is_some_and(|d| !d(i, x, y, z)) {
            return Buang(Alasan::Domain);
        }
        if kadar_kosong(i) { Buang(Alasan::KadarKosong) } else { Lolos(f) }
    };
    // SG dan sb_frac, sama untuk semua sub-blok
    let milik = |i: usize| -> Result<(f64, f64), Alasan> {
        let s = sg(i);
        if !(s >= 0.0) {
            return Err(Alasan::Sg);
        }
        let f = fr.map_or(1.0, |a| Some(a[i] as f64).filter(|f| (0.0..=1.0).contains(f)).unwrap_or(1.0));
        if f <= 0.0 { Err(Alasan::Frac) } else { Ok((s, f)) }
    };
    let kunci = |i: usize, z: f64| match o.grup {
        Kelompok::Bench => Grup::Bench(((z - acuan) / tinggi + 1e-9).floor() as i64),
        Kelompok::Kategori => Grup::Kat(kat.filter(|c| c.kode[i] != KOSONG).map_or("(kosong)", |c| c.kamus[c.kode[i] as usize].as_str()).into()),
        Kelompok::Tanpa => Grup::Total,
    };
    let perlu = z0.is_finite() || z1.is_finite() || poli.is_some() || ada_batas || o.domain_membatasi(m) || o.grup == Kelompok::Bench;
    let sub = perlu.then(|| SubMin::dari(m, u));
    // bagian terlapor: (blok, grup, ton, proporsi, dihitung sebagai blok)
    let mut l: Vec<(u32, u32, f64, f64, bool)> = vec![];
    let mut grup: IndexMap<Grup, ()> = IndexMap::new();
    let mut keluar = [0usize; 9];
    let (mut topeng, mut sebagian, mut n_induk, mut nb) = (vec![false; m.n], [0usize; 2], 0, 0);
    // dipakai ulang tiap blok induk: Z tiap lapis, grupnya, dan selisih kumulatif jumlah kolom
    let (mut zc, mut grup_z, mut beda) = (Vec::<f64>::new(), Vec::<usize>::new(), Vec::<i64>::new());
    for i in 0..m.n {
        let b = [m.sx[i], m.sy[i], m.sz[i]].map(f64::from);
        let c = [m.x[i], m.y[i], m.z[i]];
        let vol = b[0] * b[1] * b[2];
        let n = sub.as_ref().map_or([1; 3], |s| s.bagi(b));
        let nc = n[0] * n[1] * n[2];
        n_induk += (nc > 1) as usize;
        let d: P3 = std::array::from_fn(|k| b[k] / n[k] as f64);
        let asal: P3 = std::array::from_fn(|k| c[k] - b[k] / 2.0 + d[k] / 2.0);
        let p1: P3 = std::array::from_fn(|k| if n[k] > 1 { asal[k] } else { c[k] });
        let pertama = nasib(i, [p1[0] - src.off[0], p1[1] - src.off[1], p1[2]], [p1[0], p1[1]], d, &mut kolom, &mut sf);
        // bagian volume yang lolos per grup; alasan sub-blok pertama bila tidak ada yang lolos
        let mut lolos: Vec<(Grup, f64)> = vec![];
        let (mut alasan, mut punya, mut potong) = (None, None, false);
        if let Nasib::Buang(r) = &pertama {
            alasan = Some(*r);
        }
        if nc == 1 {
            if let Nasib::Lolos(f) = pertama {
                potong = f < 1.0;
                lolos.push((kunci(i, p1[2]), f));
            }
        } else if !gagal_saring(i) && !kadar_kosong(i) && (bergantung_letak || dalam.as_ref().is_none_or(|d| d(i, 0.0, 0.0, 0.0))) {
            // blok induk per KOLOM: permukaan sekali per kolom, lalu lapis yang lolos dihitung dari selangnya (`rpSubBlok`)
            sub.as_ref().unwrap().periksa(b, n)?;
            zc.clear();
            zc.extend((0..n[2]).map(|e| if n[2] > 1 { asal[2] + e as f64 * d[2] } else { c[2] }));
            let (mut lo, mut hi) = (0, n[2]); // [lo, hi)
            while lo < hi && zc[lo] < z0 {
                lo += 1;
            }
            while hi > lo && zc[hi - 1] > z1 {
                hi -= 1;
            }
            grup_z.clear();
            let mut kg: Vec<Grup> = vec![];
            for &z in &zc[lo..hi] {
                let k = kunci(i, z);
                if kg.last() != Some(&k) {
                    kg.push(k);
                }
                grup_z.push(kg.len() - 1);
            }
            beda.clear();
            beda.resize(hi - lo + 1, 0);
            let (mut urut, mut ada, mut jumlah) = (vec![], vec![false; kg.len()], vec![0.0; kg.len()]);
            let sama = cincin.is_none() && !ada_batas && !bergantung_letak;
            let (nx, ny, kali) = if lo >= hi { (0, 0, 0) } else if sama { (1, 1, n[0] * n[1]) } else { (n[0], n[1], 1) };
            let cacah = sf.is_none() && !bergantung_letak;
            for a in 0..nx {
                let xw = if n[0] > 1 { asal[0] + a as f64 * d[0] } else { c[0] };
                for q in 0..ny {
                    let yw = if n[1] > 1 { asal[1] + q as f64 * d[1] } else { c[1] };
                    let (x, y) = (xw - src.off[0], yw - src.off[1]);
                    if cincin.as_ref().is_some_and(|c| di_poligon(c, x, y) == o.poli_luar) {
                        continue;
                    }
                    let (mut p, mut r) = (lo, hi);
                    if sf.is_none() && ada_batas {
                        (p, r) = kolom.di([x, y], [xw, yw]).selang(&zc, asal[2], d[2], lo, hi);
                        if p >= r {
                            continue;
                        }
                    }
                    if cacah {
                        beda[p - lo] += 1;
                        beda[r - lo] -= 1;
                        for k in grup_z[p - lo]..=grup_z[r - 1 - lo] {
                            if !std::mem::replace(&mut ada[k], true) {
                                urut.push(k);
                            }
                        }
                        continue;
                    }
                    let w = sf.as_mut().map(|s| s.kolom(x, y, d));
                    for e in p..r {
                        let f = w.as_ref().map_or(1.0, |w| Proporsi::nilai(w, zc[e], d[2]).0);
                        if !(f > 0.0) || bergantung_letak && dalam.as_ref().is_some_and(|q| !q(i, x, y, zc[e])) {
                            continue;
                        }
                        potong |= f < 1.0;
                        let k = grup_z[e - lo];
                        if !std::mem::replace(&mut ada[k], true) {
                            urut.push(k);
                        }
                        jumlah[k] += f;
                    }
                }
            }
            if cacah {
                let mut s = 0i64;
                for (e, &k) in grup_z.iter().enumerate() {
                    s += beda[e];
                    jumlah[k] += (s * kali as i64) as f64;
                }
            }
            lolos.extend(urut.into_iter().map(|k| (kg[k].clone(), jumlah[k])));
        }
        if !lolos.is_empty() {
            punya = Some(milik(i));
            if let Some(Err(r)) = punya {
                alasan.get_or_insert(r);
            }
        }
        let Some(Ok((s, f))) = punya else {
            keluar[alasan.unwrap_or(Alasan::Permukaan) as usize] += 1;
            continue;
        };
        sebagian[0] += (fr.is_some() && f < 0.999) as usize;
        sebagian[1] += potong as usize;
        topeng[i] = true;
        nb += 1;
        for (q, (k, a)) in lolos.into_iter().enumerate() {
            let f = if nc > 1 { f * a / nc as f64 } else { f * a };
            let e = grup.entry(k);
            let j = e.index() as u32;
            e.or_insert(());
            l.push((i as u32, j, vol * s * f, f, q == 0));
        }
    }
    let nilai: Vec<&Vec<f32>> = atribut.iter().map(|a| &m.num[a]).collect();
    let baris = cut.iter().map(|&c| {
        let mut r: Vec<Option<Isi>> = vec![None; grup.len()];
        let mut urut = vec![];
        for &(i, k, t, f, blok) in l.iter().filter(|x| g[x.0 as usize] as f64 >= c) {
            let i = i as usize;
            let e = r[k as usize].get_or_insert_with(|| {
                urut.push(k as usize);
                Isi { s: vec![[0.0; 2]; nilai.len()], ..Default::default() }
            });
            e.n += blok as i64;
            e.ton += t;
            e.vol += m.volume(i) * f;
            for (s, a) in e.s.iter_mut().zip(&nilai) {
                let v = a[i] as f64;
                if v.is_finite() && v > -90.0 {
                    *s = [s[0] + t * v, s[1] + t];
                }
            }
        }
        urut.into_iter().map(|k| (grup.get_index(k).unwrap().0.clone(), r[k].take().unwrap())).collect()
    });
    let baris: Vec<IndexMap<Grup, Isi>> = baris.collect();
    let rn = |n: usize| js::ribuan(n);
    let kol = if o.kolom == 0 { 4 } else { o.kolom };
    let mut frac = vec![];
    if fr.is_some() {
        frac.push(format!("proporsi volume sub-blok (sb_frac): {} blok sebagian", rn(sebagian[0])));
    } else if m.num.contains_key("sb_frac") {
        frac.push("sb_frac tidak dipakai (cara Surpac)".into());
    }
    if o.proporsi && ada_batas {
        frac.push(format!("proporsi volume terhadap permukaan, kolom {kol}×{kol}: {} blok sebagian", rn(sebagian[1])));
    }
    if let Some(s) = &sub {
        frac.push(s.teks(n_induk));
    }
    // uraian mengikuti isian; permukaan dari luar tidak disebut di sini
    let mut uraian = vec![];
    match o.batas {
        Batas::Topo => uraian.push("di bawah topografi (sisa)".to_string()),
        Batas::Pit => uraian.push("di dalam desain pit & di bawah topografi".into()),
        Batas::Tidak => {}
    }
    if !o.dtm.is_empty() {
        uraian.push(o.dtm.iter().map(|&(i, a)| format!("{}{}", if a { "di atas " } else { "di bawah " }, src.muka(i).map_or("", |w| &w.m.nama))).collect::<Vec<_>>().join(", "));
    }
    if !o.z0.is_empty() || !o.z1.is_empty() {
        let t = |s: &String| if s.is_empty() { "…".to_string() } else { s.clone() };
        uraian.push(format!("RL {} – {}", t(&o.z0), t(&o.z1)));
    }
    if let Some(p) = poli {
        let n = p.label.split(" · ").next().unwrap();
        uraian.push(format!("poligon {}{n}", if o.poli_luar { "di luar " } else { "di dalam " }));
    }
    if fa.is_some() {
        uraian.push(format!("{} {} {}", o.f_attr, match o.f_op { Banding::Ge => "≥", Banding::Le => "≤", Banding::Eq => "=" }, o.f_nilai));
    }
    let mut bukan_dtm = vec![];
    if o.batas != Batas::Tidak && src.bukan_dtm(Asal::Topo) {
        bukan_dtm.push("topografi");
    }
    if o.batas == Batas::Pit && src.bukan_dtm(Asal::Pit) {
        bukan_dtm.push("desain pit");
    }
    Ok(Hasil {
        bm: m.nama.clone(),
        satuan: atribut.iter().map(|a| o.satuan_dari(a).to_string()).collect(),
        atribut,
        cut,
        baris,
        kadar: o.kadar.clone(),
        n: [nb, m.n],
        keluar,
        label,
        grup: o.grup,
        tinggi,
        acuan,
        uraian,
        sg: if m.num.contains_key(&u.sg_kol) { format!("SG kolom {}", u.sg_kol) } else { format!("SG {}", js::angka(if u.sg == 0.0 { 2.6 } else { u.sg })) },
        frac: frac.join(" · "),
        sebagian,
        n_induk,
        topeng,
        bukan_dtm,
    })
}
impl Atur {
    fn domain_membatasi(&self, m: &Model) -> bool {
        match &self.domain {
            Domain::Semua => false,
            Domain::Kategori(k) => m.kat.contains_key(k),
            Domain::Solid(_) => true,
        }
    }
}

/// Paling banyak kolom yang diingat sekaligus.
const MEMO_MAKS: usize = 2_000_000;
/// Batas permukaan di satu kolom XY (`rpKolom`): `None` = di luar jangkauan.
struct Batasan {
    t: Option<Option<f64>>,
    p: Option<Option<f64>>,
    /// Z terendah dan tertinggi tiap DTM tambahan, dan apakah yang dipakai sisi atasnya
    s: Vec<(Option<[f64; 2]>, bool)>,
}
impl Batasan {
    /// Alasan titik setinggi `z` terbuang (`rpKolomUji`).
    fn uji(&self, z: f64) -> Option<Alasan> {
        match self.t {
            Some(None) => return Some(Alasan::LuarDtm),
            Some(Some(t)) if z > t => return Some(Alasan::Permukaan),
            _ => {}
        }
        match self.p {
            Some(None) => return Some(Alasan::LuarDtm),
            Some(Some(p)) if z < p => return Some(Alasan::Permukaan),
            _ => {}
        }
        for (r, atas) in &self.s {
            match r {
                None => return Some(Alasan::LuarDtm),
                Some(r) if (if *atas { z <= r[0] } else { z >= r[1] }) => return Some(Alasan::Permukaan),
                _ => {}
            }
        }
        None
    }
    /// Lapis `[a, b)` yang pusatnya lolos (`rpSelang`). `zc` = Z pusat tiap lapis, naik mulai `z0` tiap `dz`.
    fn selang(&self, zc: &[f64], z0: f64, dz: f64, mut a: usize, mut b: usize) -> (usize, usize) {
        let di_luar = matches!(self.t, Some(None)) || matches!(self.p, Some(None)) || self.s.iter().any(|s| s.0.is_none());
        if di_luar {
            return (0, 0);
        }
        let (hi, lo) = (self.t.flatten().unwrap_or(f64::INFINITY), self.p.flatten().unwrap_or(f64::NEG_INFINITY)); // inklusif
        let (mut hx, mut lx) = (f64::INFINITY, f64::NEG_INFINITY); // tidak inklusif
        for (r, atas) in &self.s {
            let r = r.unwrap();
            if *atas { lx = lx.max(r[0]) } else { hx = hx.min(r[1]) }
        }
        let i = |z: f64| ((z - z0) / dz).floor();
        b = b.min((i(hi.min(hx)) + 2.0).max(0.0) as usize);
        while b > a && (zc[b - 1] > hi || zc[b - 1] >= hx) {
            b -= 1;
        }
        a = a.max((i(lo.max(lx)) - 1.0).max(0.0) as usize);
        while a < b && (zc[a] < lo || zc[a] <= lx) {
            a += 1;
        }
        (a, b)
    }
}
/// Batas permukaan per kolom, disimpan per koordinat XY yang sebenarnya.
struct Kolom<'a> {
    tz: Option<Fz>,
    pz: Option<Fz>,
    sx: &'a [(SegitigaZ, bool)],
    memo: HashMap<(u64, u64), Batasan>,
}
impl<'a> Kolom<'a> {
    fn baru(tz: Option<Fz>, pz: Option<Fz>, sx: &'a [(SegitigaZ, bool)]) -> Self {
        // lantai pit hanya berlaku bersama atapnya
        let pz = pz.filter(|_| tz.is_some());
        Kolom { tz, pz, sx, memo: HashMap::new() }
    }
    /// `l` koordinat lokal, `w` dunia
    fn di(&mut self, l: P2, w: P2) -> &Batasan {
        if self.memo.len() > MEMO_MAKS {
            self.memo.clear();
        }
        let (tz, pz, sx) = (&self.tz, &self.pz, self.sx);
        self.memo.entry((l[0].to_bits(), l[1].to_bits())).or_insert_with(|| Batasan { t: tz.as_ref().map(|t| t(l[0], l[1])), p: pz.as_ref().map(|p| p(l[0], l[1])), s: sx.iter().map(|(q, a)| (q.z(w[0], w[1]), *a)).collect() })
    }
}
/// `RPSF.make`: bagian volume blok yang lolos semua batas permukaan.
struct Proporsi<'a> {
    tz: Option<Fz>,
    pz: Option<Fz>,
    sx: &'a [(SegitigaZ, bool)],
    off: [f64; 2],
    n: usize,
    memo: HashMap<(u64, u64), Option<[f64; 2]>>,
}
impl Proporsi<'_> {
    fn selang(&mut self, x: f64, y: f64) -> Option<[f64; 2]> {
        // per koordinat sebenarnya (dulu dibulatkan ke 0,05 m)
        if self.memo.len() > MEMO_MAKS {
            self.memo.clear();
        }
        *self.memo.entry((x.to_bits(), y.to_bits())).or_insert_with(|| {
            let mut r = [f64::NEG_INFINITY, f64::INFINITY];
            if let Some(t) = &self.tz {
                r[1] = t(x, y)?;
            }
            if let Some(p) = &self.pz {
                r[0] = p(x, y)?;
            }
            for (q, atas) in self.sx {
                let z = q.z(x + self.off[0], y + self.off[1])?;
                if *atas { r[0] = r[0].max(z[0]) } else { r[1] = r[1].min(z[1]) }
            }
            Some(r)
        })
    }
    /// selang Z tiap kolom kecil di telapak sel
    fn kolom(&mut self, x: f64, y: f64, b: P3) -> Vec<Option<[f64; 2]>> {
        let n = self.n;
        let t = |k: usize| (k as f64 + 0.5) / n as f64 - 0.5;
        (0..n * n).map(|k| self.selang(x + t(k / n) * b[0], y + t(k % n) * b[1])).collect()
    }
    /// proporsi 0–1, dan apakah seluruh telapaknya di luar jangkauan permukaan
    fn nilai(w: &[Option<[f64; 2]>], z: f64, tebal: f64) -> (f64, bool) {
        let (lo, hi) = (z - tebal / 2.0, z + tebal / 2.0);
        let mut s = 0.0;
        for r in w.iter().flatten() {
            let d = r[1].min(hi) - r[0].max(lo);
            if d > 0.0 {
                s += d.min(tebal);
            }
        }
        let f = s / (w.len() as f64 * tebal);
        (if f > 0.9999 { 1.0 } else if f < 1e-6 { 0.0 } else { f }, w.iter().all(Option::is_none))
    }
    fn hitung(&mut self, x: f64, y: f64, z: f64, b: P3) -> (f64, bool) {
        Self::nilai(&self.kolom(x, y, b), z, b[2])
    }
}

// ---------- tabel dan berkas ----------
/// Urutan `Object.keys`: kunci bilangan bulat ≥ 0 menaik dulu, sisanya menurut kemunculannya. Menentukan urutan penjumlahan.
fn urutan_js(g: &IndexMap<Grup, Isi>) -> Vec<&Isi> {
    let bulat = |k: &Grup| match k {
        Grup::Bench(b) => u32::try_from(*b).ok(),
        Grup::Kat(t) => t.parse::<u32>().ok().filter(|n| n.to_string() == *t),
        Grup::Total => None,
    };
    let mut l: Vec<_> = g.iter().map(|(k, v)| (bulat(k).map_or((1, 0), |n| (0, n)), v)).collect();
    l.sort_by_key(|x| x.0);
    l.into_iter().map(|x| x.1).collect()
}
/// `rpTot`
pub fn total(g: &IndexMap<Grup, Isi>) -> Isi {
    let mut o = Isi::default();
    urutan_js(g).into_iter().for_each(|i| o.tambah(i));
    o
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gaya {
    Biasa,
    Jumlah,
    Samar,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tabel {
    pub kepala: Vec<String>,
    pub isi: Vec<(Gaya, Vec<String>)>,
}
fn id(v: f64, d: usize) -> String {
    js::ribuan_id(v, d)
}
fn satuan_logam(u: &str) -> &'static str {
    if u == "%" { "t" } else { "g" }
}
impl Hasil {
    /// Grup satu cut-off, dari atas ke bawah atau menurut abjad.
    pub fn grup_urut(&self, ci: usize) -> Vec<(&Grup, &Isi)> {
        let mut l: Vec<_> = self.baris.get(ci).or(self.baris.first()).into_iter().flatten().collect();
        l.sort_by(|a, b| match (a.0, b.0) {
            (Grup::Bench(a), Grup::Bench(b)) => b.cmp(a),
            (Grup::Kat(a), Grup::Kat(b)) => js::banding_lokal(a, b),
            _ => std::cmp::Ordering::Equal,
        });
        l
    }
    pub fn nama_grup(&self, g: &Grup) -> String {
        match g {
            Grup::Total => "Total".into(),
            Grup::Kat(k) => k.clone(),
            Grup::Bench(k) => {
                let lo = self.acuan + *k as f64 * self.tinggi;
                format!("RL {} – {}", id(lo + self.tinggi, 1), id(lo, 1))
            }
        }
    }
    /// `rpDesc`
    pub fn deskripsi(&self) -> String {
        [self.label.clone()].into_iter().chain(self.uraian.clone()).chain([self.sg.clone(), self.frac.clone()]).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ")
    }
    pub fn dikeluarkan(&self) -> String {
        let l: Vec<String> = ALASAN.iter().zip(self.keluar).filter(|x| x.1 > 0).map(|(a, n)| format!("{} {}", a.1, js::ribuan(n))).collect();
        if l.is_empty() { "—".into() } else { l.join(" · ") }
    }
    fn kepala(&self, awal: &[&str], logam: bool) -> Vec<String> {
        let mut k: Vec<String> = awal.iter().map(|t| t.to_string()).collect();
        for (a, u) in self.atribut.iter().zip(&self.satuan) {
            k.push(format!("{a} ({u})"));
            if logam {
                k.push(format!("Logam ({})", satuan_logam(u)));
            }
        }
        k
    }
    fn kadar_logam(&self, i: &Isi) -> Vec<String> {
        (0..self.atribut.len()).flat_map(|k| { let (g, u) = (i.s.get(k).map_or(f64::NAN, |_| i.kadar(k)), &self.satuan[k]); [id(g, 3), id(logam(i.ton, g, u), if u == "%" { 1 } else { 0 })] }).collect()
    }
    /// `rpTable`
    pub fn tabel_cutoff(&self) -> Tabel {
        let isi = self.cut.iter().zip(&self.baris).map(|(c, g)| {
            let t = total(g);
            (Gaya::Biasa, [format!("≥ {}", js::angka(*c)), id(t.n as f64, 0), id(t.vol, 0), id(t.ton, 0)].into_iter().chain(self.kadar_logam(&t)).collect())
        });
        Tabel { kepala: self.kepala(&["Cut-off", "Blok", "Volume (m³)", "Tonase (t)"], true), isi: isi.collect() }
    }
    /// `rpGroupTable`
    pub fn tabel_grup(&self, ci: usize) -> Tabel {
        let b = |t: String, i: &Isi| [t, id(i.n as f64, 0), id(i.ton, 0)].into_iter().chain(self.kadar_logam(i)).collect();
        let mut isi: Vec<_> = self.grup_urut(ci).into_iter().map(|(k, i)| (Gaya::Biasa, b(self.nama_grup(k), i))).collect();
        if let Some(g) = self.baris.get(ci).or(self.baris.first()) {
            isi.push((Gaya::Jumlah, b("Total".into(), &total(g))));
        }
        Tabel { kepala: self.kepala(&[if self.grup == Kelompok::Bench { "RL (atas – bawah)" } else { "Kategori" }, "Blok", "Tonase (t)"], true), isi }
    }
    /// Kolom kadar lalu logam satu baris CSV
    fn csv_kadar(&self, i: &Isi) -> Vec<String> {
        let g: Vec<f64> = (0..self.atribut.len()).map(|k| i.s.get(k).map_or(f64::NAN, |_| i.kadar(k))).collect();
        let t = |v: f64, d: usize| if v.is_nan() { String::new() } else { js::to_fixed(v, d) };
        g.iter().map(|&v| t(v, 4)).chain(g.iter().zip(&self.satuan).map(|(&v, u)| t(logam(i.ton, v, u), 2))).collect()
    }
    fn kepala_kadar(&self) -> impl Iterator<Item = String> + '_ {
        self.atribut.iter().zip(&self.satuan).map(|(a, u)| format!("{a}_{}", u.replacen('/', "_", 1)))
    }
    fn kepala_logam(&self) -> impl Iterator<Item = String> + '_ {
        self.atribut.iter().zip(&self.satuan).map(|(a, u)| format!("LOGAM_{a}_{}", satuan_logam(u).to_uppercase()))
    }
    /// `rpCsv`. `jam` = waktu lokal gaya Indonesia, `tgl` = yyyy-mm-dd.
    pub fn csv(&self, jam: &str, tgl: &str) -> (String, String) {
        let mut l = vec!["# Reporting block model GC-Ex Block Model".into(), format!("# Block model: {}", self.bm), format!("# Constraint: {}", self.deskripsi()), format!("# Tanggal: {jam}")];
        l.push(["CUTOFF", "GRUP", "BLOK", "VOLUME_M3", "TONASE_T"].map(String::from).into_iter().chain(self.kepala_kadar()).chain(self.kepala_logam()).collect::<Vec<_>>().join(","));
        for (c, (ci, g)) in self.cut.iter().zip(self.baris.iter().enumerate()) {
            let mut b = |n: String, i: &Isi| l.push([js::angka(*c), n, i.n.to_string(), js::to_fixed(i.vol, 1), js::to_fixed(i.ton, 1)].into_iter().chain(self.csv_kadar(i)).collect::<Vec<_>>().join(","));
            self.grup_urut(ci).into_iter().for_each(|(k, i)| b(format!("\"{}\"", self.nama_grup(k)), i));
            let t = total(g);
            b("TOTAL".into(), &Isi { s: if t.s.is_empty() { vec![[0.0; 2]; self.atribut.len()] } else { t.s.clone() }, ..t });
        }
        (format!("Reporting_BM_{}_{tgl}.csv", nama_berkas(&self.bm)), l.join("\r\n") + "\r\n")
    }
}
/// `replace(/[^A-Za-z0-9_-]+/g, '_')`
pub fn nama_berkas(t: &str) -> String {
    let mut o = String::new();
    for c in t.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            o.push(c);
        } else if !o.ends_with('\u{1}') {
            o.push('\u{1}');
        }
    }
    o.replace('\u{1}', "_")
}

// ---------- metode tonase ----------
/// Sebaran `sb_frac` di seluruh model: di luar solid, di perbatasan, di dalam, tanpa nilai.
#[derive(Debug, Clone, PartialEq)]
pub struct Rinci {
    pub attr: String,
    pub nol: usize,
    pub tepi: usize,
    pub penuh: usize,
    pub lain: usize,
    pub n: usize,
}
pub struct Metode {
    pub surpac: Hasil,
    pub gcex: Option<Hasil>,
    pub ada_batas: bool,
    pub kolom: usize,
    pub rinci: Option<Rinci>,
}
/// `fracAttr`
pub fn attr_frac(m: &Model) -> Option<&String> {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new("(?i)frac|prop").unwrap());
    m.num.keys().find(|a| *a == "sb_frac").or_else(|| m.num.keys().find(|a| R.is_match(a)))
}
/// `RPM.run`: laporan yang sama dihitung dengan cara Surpac dan cara GC-Ex.
pub fn metode(m: &Model, u: &AturBlok, o: &Atur, src: &Sumber) -> Result<Metode, String> {
    let ada_batas = o.batas != Batas::Tidak || !o.dtm.is_empty();
    let jalan = |on: bool| hitung(m, u, &Atur { frac: on, proporsi: on, ..o.clone() }, src, None);
    let a = attr_frac(m);
    let rinci = a.map(|a| {
        let mut r = Rinci { attr: a.clone(), nol: 0, tepi: 0, penuh: 0, lain: 0, n: m.n };
        for v in m.num[a].iter().map(|&v| v as f64) {
            *(if !v.is_finite() || v < 0.0 { &mut r.lain } else if v == 0.0 { &mut r.nol } else if v >= 0.999 { &mut r.penuh } else { &mut r.tepi }) += 1;
        }
        r
    });
    Ok(Metode { surpac: jalan(false)?, gcex: if a.is_some() || ada_batas { Some(jalan(true)?) } else { None }, ada_batas, kolom: if o.kolom == 0 { 4 } else { o.kolom }, rinci })
}
impl Metode {
    pub fn cara_gcex(&self) -> String {
        let mut l = vec![];
        if let Some(r) = &self.rinci {
            l.push(format!("timbang {}", r.attr));
        }
        if self.ada_batas {
            l.push(format!("proporsi permukaan {0}×{0}", self.kolom));
        }
        l.join(" + ")
    }
    pub fn tabel(&self) -> Tabel {
        let s = &self.surpac;
        let mut isi = vec![];
        for (i, c) in s.cut.iter().enumerate() {
            let a = total(&s.baris[i]);
            let kadar = |t: &Isi, k: usize| t.s.get(k).map_or(f64::NAN, |_| t.kadar(k));
            let b = |c: String, n: String, t: &Isi| [c, n, id(t.n as f64, 0), id(t.vol, 0), id(t.ton, 0)].into_iter().chain((0..s.atribut.len()).map(|k| id(kadar(t, k), 3))).collect::<Vec<_>>();
            isi.push((Gaya::Biasa, b(format!("≥ {}", js::angka(*c)), "Cara Surpac (blok utuh, bawaan)".into(), &a)));
            if let Some(p) = &self.gcex {
                let t = total(&p.baris[i]);
                isi.push((Gaya::Biasa, b(String::new(), format!("Cara GC-Ex ({})", self.cara_gcex()), &t)));
                let pr = |d: f64, a: f64| format!("{} ({}%)", id(d, 0), if a != 0.0 { js::to_fixed(d / a * 100.0, 1) } else { "0".into() });
                let beda = (0..s.atribut.len()).map(|k| id(kadar(&t, k) - kadar(&a, k), 3));
                isi.push((Gaya::Jumlah, [String::new(), "Selisih".into(), (t.n - a.n).to_string(), pr(t.vol - a.vol, a.vol), pr(t.ton - a.ton, a.ton)].into_iter().chain(beda).collect()));
            }
        }
        Tabel { kepala: s.kepala(&["Cut-off", "Metode", "Blok", "Volume (m³)", "Tonase (t)"], false), isi }
    }
    pub fn csv(&self, jam: &str) -> (String, String) {
        let s = &self.surpac;
        let ket = [s.label.clone(), s.sg.clone()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
        let mut l = vec![
            "# Reporting BM - perbandingan metode tonase (Surpac vs presisi GC-Ex)".to_string(),
            format!("# Block model: {}", s.bm),
            format!("# Constraint: {ket}"),
            format!("# Tanggal: {jam}"),
            "# Cara Surpac (bawaan, audit) = blok dihitung utuh menurut titik pusatnya".into(),
            format!("# Cara GC-Ex = blok perbatasan ditimbang proporsi volume: {}", self.cara_gcex()),
        ];
        if self.gcex.is_none() {
            l.push("# CATATAN: tidak ada sb_frac maupun batas permukaan, jadi kedua metode identik.".into());
        }
        l.push(["CUTOFF", "METODE", "BLOK", "VOLUME_M3", "TONASE_T"].map(String::from).into_iter().chain(s.kepala_kadar()).collect::<Vec<_>>().join(","));
        let n = s.atribut.len();
        for (i, c) in s.cut.iter().enumerate() {
            let c = js::angka(*c);
            let b = |n2: &str, t: &Isi| [c.clone(), format!("\"{n2}\""), t.n.to_string(), js::to_fixed(t.vol, 1), js::to_fixed(t.ton, 1)].into_iter().chain((0..n).map(|k| t.s.get(k).map(|_| t.kadar(k)).filter(|g| g.is_finite()).map_or(String::new(), |g| js::to_fixed(g, 4)))).collect::<Vec<_>>().join(",");
            let a = total(&s.baris[i]);
            l.push(b("Cara Surpac", &a));
            if let Some(p) = &self.gcex {
                let t = total(&p.baris[i]);
                l.push(b("Cara GC-Ex", &t));
                l.push(format!("{c},\"Selisih (GC-Ex - Surpac)\",{},{},{}{}", t.n - a.n, js::to_fixed(t.vol - a.vol, 1), js::to_fixed(t.ton - a.ton, 1), ",".repeat(n)));
            }
        }
        (format!("Reporting_BM_metode_tonase_{}.csv", nama_berkas(&s.bm)), l.join("\r\n") + "\r\n")
    }
}

// ---------- per desain pit, topo-ke-topo ----------
#[derive(Debug, Clone, PartialEq)]
pub enum Progres {
    /// topografi yang sama untuk beberapa desain pit
    Pit { topo: Option<Asal>, pit: Vec<Asal> },
    /// survei lebih awal (atas) dan lebih baru (bawah); laporkan semua atribut kadar
    Topo { atas: Option<Asal>, bawah: Option<Asal>, semua: bool },
}
pub struct HasilPit {
    /// `None` = topo-ke-topo
    pub topo: Option<String>,
    pub antara: [String; 2],
    pub baris: Vec<(String, Hasil)>,
}
/// `RPX.run`
pub fn progres(m: &Model, u: &AturBlok, o: &Atur, src: &Sumber, p: &Progres) -> Result<HasilPit, String> {
    let sekali = |o: &Atur, t: &Fz, b: &Fz| hitung(m, u, o, src, Some(&(Some(t.clone()), Some(b.clone()))));
    let polos = Atur { batas: Batas::Tidak, ..o.clone() };
    match p {
        Progres::Pit { topo, pit } => {
            let (a, t) = topo.and_then(|a| Some((a, src.z(a, true)?))).ok_or("Pilih topografi dulu (permukaan atas untuk semua pit).")?;
            if pit.is_empty() {
                return Err("Centang minimal satu desain pit.".into());
            }
            let baris = pit.iter().map(|&k| Ok((src.label(k), sekali(&polos, &t, &src.z(k, false).ok_or_else(|| format!("Desain pit tidak terbaca: {}", src.label(k)))?)?))).collect::<Result<_, String>>()?;
            Ok(HasilPit { topo: Some(src.nama(a)), antara: Default::default(), baris })
        }
        Progres::Topo { atas, bawah, semua } => {
            let f = |a: &Option<Asal>, hi: bool| a.and_then(|a| Some((a, src.z(a, hi)?)));
            let ((a, t), (b, w)) = f(atas, true).zip(f(bawah, false)).ok_or("Pilih topografi atas (lama) dan bawah (baru).")?;
            if a == b {
                return Err("Topografi atas dan bawah sama: tidak ada material di antaranya.".into());
            }
            let mut q = polos;
            if *semua {
                q.atribut = m.num.keys().filter(|n| !TT_BUKAN.is_match(n)).take(14).cloned().collect();
            }
            let r = sekali(&q, &t, &w)?;
            Ok(HasilPit { topo: None, antara: [src.nama(a), src.nama(b)], baris: vec![(format!("{} → {}", src.label(a), src.label(b)), r)] })
        }
    }
}
impl HasilPit {
    fn r0(&self) -> &Hasil {
        &self.baris[0].1
    }
    pub fn total(&self, r: &Hasil, ci: usize) -> Isi {
        let mut t = r.baris.get(ci).or(r.baris.first()).map(total).unwrap_or_default();
        t.s.resize(r.atribut.len(), [0.0; 2]);
        t
    }
    pub fn keterangan(&self) -> String {
        match &self.topo {
            Some(t) => format!("Topografi: {t}"),
            None => format!("Atas: {} · bawah: {}", self.antara[0], self.antara[1]),
        }
    }
    /// Satu baris per pit, disusul tambahannya terhadap pit sebelumnya.
    pub fn tabel(&self, ci: usize) -> Tabel {
        let r = self.r0();
        let mut isi = vec![];
        let mut lalu: Option<Isi> = None;
        for (n, h) in &self.baris {
            let t = self.total(h, ci);
            isi.push((Gaya::Biasa, [n.clone(), id(t.n as f64, 0), id(t.vol, 0), id(t.ton, 0)].into_iter().chain(h.kadar_logam(&t)).collect()));
            if let Some(p) = lalu {
                let dt = t.ton - p.ton;
                let k = (0..r.atribut.len()).flat_map(|k| {
                    let u = r.satuan[k].as_str();
                    let d = logam(t.ton, t.kadar(k), u) - logam(p.ton, p.kadar(k), u);
                    let g = if dt > 0.0 { match u { "%" => d * 100.0 / dt, "ppb" => d * 1000.0 / dt, _ => d / dt } } else { f64::NAN };
                    [id(g, 3), id(d, if u == "%" { 1 } else { 0 })]
                });
                isi.push((Gaya::Samar, ["↳ tambahan".to_string(), id((t.n - p.n) as f64, 0), id(t.vol - p.vol, 0), id(dt, 0)].into_iter().chain(k).collect()));
            }
            lalu = Some(t);
        }
        Tabel { kepala: r.kepala(&[if self.topo.is_some() { "Desain pit" } else { "Periode" }, "Blok", "Volume (m³)", "Tonase (t)"], true), isi }
    }
    /// Rincian per RL / kategori; hanya untuk topo-ke-topo
    pub fn tabel_grup(&self, ci: usize) -> Option<Tabel> {
        let r = self.r0();
        let l = r.grup_urut(ci);
        if self.topo.is_some() || r.grup == Kelompok::Tanpa || l.is_empty() {
            return None;
        }
        let isi = l.into_iter().map(|(k, i)| (Gaya::Biasa, [r.nama_grup(k), id(i.n as f64, 0), id(i.ton, 0)].into_iter().chain((0..r.atribut.len()).map(|k| id(i.kadar(k), 3))).collect())).collect();
        Some(Tabel { kepala: r.kepala(&[if r.grup == Kelompok::Bench { "RL" } else { "Kategori" }, "Blok", "Tonase (t)"], false), isi })
    }
    pub fn csv(&self, ci: usize, jam: &str, tgl: &str) -> (String, String) {
        let r = self.r0();
        let judul = match &self.topo {
            Some(t) => format!("per desain pit (topografi sama: {t})"),
            None => format!("progres topo-ke-topo ({} → {})", self.antara[0], self.antara[1]),
        };
        let mut l = vec![
            format!("# Reporting {judul}"),
            format!("# Block model: {}", r.bm),
            format!("# Cut-off: >= {}", js::angka(r.cut[ci.min(r.cut.len() - 1)])),
            format!("# Batasan lain: {} · {}", if r.label.is_empty() { "-" } else { &r.label }, r.sg),
            format!("# Tanggal: {jam}"),
        ];
        l.push(["TARGET", "BLOK", "VOLUME_M3", "TONASE_T"].map(String::from).into_iter().chain(r.kepala_kadar()).chain(r.kepala_logam()).collect::<Vec<_>>().join(","));
        for (n, h) in &self.baris {
            let t = self.total(h, ci);
            l.push([format!("\"{n}\""), t.n.to_string(), js::to_fixed(t.vol, 1), js::to_fixed(t.ton, 1)].into_iter().chain(h.csv_kadar(&t)).collect::<Vec<_>>().join(","));
        }
        if self.topo.is_none() {
            l.extend([String::new(), format!("# Rincian per {}", match r.grup { Kelompok::Bench => "RL", Kelompok::Kategori => "kategori", Kelompok::Tanpa => "grup" })]);
            l.push(["GRUP", "BLOK", "TONASE_T"].map(String::from).into_iter().chain(r.atribut.clone()).collect::<Vec<_>>().join(","));
            for (k, i) in r.grup_urut(ci) {
                let n = match k {
                    Grup::Bench(b) => format!("RL {} - {}", js::to_fixed(r.acuan + (*b as f64 + 1.0) * r.tinggi, 1), js::to_fixed(r.acuan + *b as f64 * r.tinggi, 1)),
                    _ => r.nama_grup(k),
                };
                l.push([format!("\"{n}\""), i.n.to_string(), js::to_fixed(i.ton, 1)].into_iter().chain((0..r.atribut.len()).map(|k| Some(i.kadar(k)).filter(|g| g.is_finite()).map_or(String::new(), |g| js::to_fixed(g, 4)))).collect::<Vec<_>>().join(","));
            }
        }
        (format!("{}{tgl}.csv", if self.topo.is_some() { "Reporting_per_pit_" } else { "Reporting_progres_topo_" }), l.join("\r\n") + "\r\n")
    }
}
