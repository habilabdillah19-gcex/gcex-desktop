//! Keluaran Solid Vein: ekspor DTM + STR / DXF / CSV, report block model di dalam solid, dan rekonsiliasi dengan wireframe model.
use super::boolean::{self, Lapis, Tubuh};
use super::geometri::{P3, Tri};
use super::{Bangun, Periode, Vein, f2};
use crate::asmined::teks;
use crate::ekspor::{Hasil, dxf_bungkus};
use crate::js::{self, to_fixed};
use crate::mesh::Mesh;
use crate::model::Model;
use crate::pilih::Atur;
use crate::poligon::P2;
use crate::setelan::angka;
use crate::spasial::{KOTAK_KOSONG, perluas};
use crate::{elemen, waktu};
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;

fn aman(t: &str) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new("[^A-Za-z0-9_-]+").unwrap());
    R.replace_all(t, "_").into()
}
fn f3(v: f64) -> String {
    to_fixed(v, 3)
}
fn nama_periode(p: &Periode, awal: &str) -> String {
    aman(&format!("{awal}{}", if p.nama.is_empty() { "periode" } else { &p.nama }))
}
/// Baris CSV dengan semua sel dikutip
fn kutip(l: &[String]) -> String {
    l.iter().map(|v| format!("\"{}\"", v.replace('"', "\"\""))).collect::<Vec<_>>().join(",")
}
fn teks_crlf(l: Vec<String>) -> Vec<u8> {
    (l.join("\r\n") + "\r\n").into_bytes()
}

// ---------------------------------------------------------------- ekspor solid
/// DTM + STR Surpac: satu TRISOLATION per solid, dengan nomor segitiga tetangga. `solid`: nomor, segitiga, tertutup
fn dtm_str<'a>(dasar: &str, solid: impl Iterator<Item = (usize, &'a [Tri], bool)>, titik: &dyn Fn(usize) -> P3, ms: i64) -> [Hasil; 2] {
    let kepala = [format!("{dasar},{},,ssi_styles:styles.ssi", waktu::surpac(ms)), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into()];
    let (mut s, mut d) = (kepala.to_vec(), kepala.to_vec());
    d.push("OBJECT, 1,".into());
    let mut no: HashMap<usize, usize> = HashMap::new();
    let mut nt = 0;
    for (n, tri, tutup) in solid {
        for &i in tri.iter().flatten() {
            let b = no.len() + 1;
            no.entry(i).or_insert_with(|| {
                let p = titik(i);
                s.push(format!("1, {}, {}, {},", f3(p[1]), f3(p[0]), f3(p[2])));
                b
            });
        }
        let sisi = |t: &Tri, e: usize| (t[e].min(t[(e + 1) % 3]), t[e].max(t[(e + 1) % 3]));
        let mut em: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (i, t) in tri.iter().enumerate() {
            (0..3).for_each(|e| em.entry(sisi(t, e)).or_default().push(i));
        }
        d.push(format!("TRISOLATION, {n}, neighbours=yes, validated={tutup}, closed={tutup}, solid=true,"));
        for (i, t) in tri.iter().enumerate() {
            let q = t.map(|i| no[&i]);
            let nb = [0, 1, 2].map(|e| em[&sisi(t, e)].iter().find(|&&j| j != i).map_or(0, |j| nt + j + 1));
            d.push(format!("{}, {}, {}, {}, {}, {}, {},", nt + i + 1, q[0], q[1], q[2], nb[0], nb[1], nb[2]));
        }
        nt += tri.len();
    }
    s.extend(["0, 0.000, 0.000, 0.000,".into(), "0, 0.000, 0.000, 0.000, END".into()]);
    d.push("END".into());
    [(format!("{dasar}.dtm"), teks_crlf(d)), (format!("{dasar}.str"), teks_crlf(s))]
}
/// `SV.expDtm`
pub fn dtm(p: &Periode, r: &Bangun, off: P2, ms: i64) -> [Hasil; 2] {
    let titik = |i: usize| [r.v[i][0] + off[0], r.v[i][1] + off[1], r.v[i][2]];
    dtm_str(&nama_periode(p, "VeinAktual_"), r.pulau.iter().map(|s| (s.n, &s.tri[..], s.tertutup)), &titik, ms)
}
/// `SV.expDxf`
pub fn dxf(p: &Periode, r: &Bangun, off: P2) -> Hasil {
    let (mut e, mut k, mut lapis) = (vec![], KOTAK_KOSONG, vec![]);
    for s in &r.pulau {
        let ly = aman(&format!("VEIN_{}_{}", p.nama, s.n));
        lapis.push((ly.clone(), 7));
        for t in &s.tri {
            e.extend(["0", "3DFACE", "8", &ly].map(String::from));
            for (q, i) in [t[0], t[1], t[2], t[2]].into_iter().enumerate() {
                let c = [r.v[i][0] + off[0], r.v[i][1] + off[1], r.v[i][2]].map(f3);
                perluas(&mut k, std::array::from_fn(|j| js::number(&c[j])));
                for (j, c) in c.into_iter().enumerate() {
                    e.extend([(10 * (j + 1) + q).to_string(), c]);
                }
            }
        }
    }
    (nama_periode(p, "VeinAktual_") + ".dxf", dxf_bungkus(lapis.into_iter(), k, e))
}
/// `SV.expCsv`
pub fn csv(p: &Periode, h: &super::Hasil) -> Hasil {
    let sg = p.par.sg;
    let mut o = vec!["Periode,Pulau,RL atas,RL bawah,Jumlah flitch,Jumlah poligon,Segitiga,Tertutup,Luas permukaan (m2),Volume (m3),SG,Tonase (t)".to_string()];
    o.extend(h.pulau.iter().map(|s| {
        let tutup = if s.tertutup { "ya".into() } else { format!("TIDAK ({} sisi terbuka)", s.terbuka) };
        kutip(&[p.nama.clone(), s.n.to_string(), f3(s.top), f3(s.bot), s.n_flitch.to_string(), s.n_poligon.to_string(), s.n_tri.to_string(), tutup, to_fixed(s.luas, 2), if s.tertutup { f3(s.vol) } else { String::new() }, js::angka(sg), if s.tertutup { to_fixed(s.vol * sg, 1) } else { String::new() }])
    }));
    (nama_periode(p, "VeinAktual_") + ".csv", teks_crlf(o))
}

// ---------------------------------------------------------------- titik di dalam solid
/// `inSolid`: sinar tegak ke atas, segitiga yang dilewati ganjil = di dalam
pub struct Dalam<'a> {
    v: &'a [P3],
    tri: &'a [Tri],
    b: [f64; 6],
    cs: f64,
    g: HashMap<(i64, i64), Vec<u32>>,
}
impl<'a> Dalam<'a> {
    pub fn baru(v: &'a [P3], tri: &'a [Tri]) -> Dalam<'a> {
        let mut b = KOTAK_KOSONG;
        tri.iter().flatten().for_each(|&i| perluas(&mut b, v[i]));
        let cs = (((b[1] - b[0]) * (b[3] - b[2])).max(1.0) / (tri.len() as f64 / 4.0).max(1.0)).sqrt().max(0.5);
        let mut g: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
        for (k, t) in tri.iter().enumerate() {
            let r = |e: usize| {
                let q = t.map(|i| v[i][e]);
                let sel = |v: f64| ((v - b[2 * e]) / cs).floor() as i64;
                sel(q[0].min(q[1]).min(q[2]))..=sel(q[0].max(q[1]).max(q[2]))
            };
            for i in r(0) {
                for j in r(1) {
                    g.entry((i, j)).or_default().push(k as u32);
                }
            }
        }
        Dalam { v, tri, b, cs, g }
    }
    pub fn memuat(&self, p: P3) -> bool {
        if (0..3).any(|k| p[k] < self.b[2 * k] || p[k] > self.b[2 * k + 1]) {
            return false;
        }
        let (x, y) = (p[0] + 1.37e-7, p[1] + 2.71e-7);
        let sel = |v: f64, k: usize| ((v - self.b[2 * k]) / self.cs).floor() as i64;
        let n = self.g.get(&(sel(x, 0), sel(y, 1))).into_iter().flatten().filter(|&&k| {
            let [a, b, c] = self.tri[k as usize].map(|i| self.v[i]);
            let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if den.abs() < 1e-12 {
                return false;
            }
            let wa = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
            let wb = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
            let wc = 1.0 - wa - wb;
            wa >= 0.0 && wb >= 0.0 && wc >= 0.0 && wa * a[2] + wb * b[2] + wc * c[2] > p[2]
        });
        n.count() % 2 == 1
    }
}

// ---------------------------------------------------------------- report block model
/// Blok, volume, ton, dan kadar tertimbang ton
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Isi {
    pub n: usize,
    pub vol: f64,
    pub ton: f64,
    pub kadar: Vec<f64>,
}
#[derive(Debug, Clone)]
pub struct Report {
    pub id: String,
    pub nama: String,
    pub tanggal: [String; 2],
    pub kumulatif: bool,
    pub elemen: Vec<String>,
    /// atribut cut-off
    pub attr: String,
    pub cutoff: Vec<(f64, Isi)>,
    pub semua: Isi,
    pub pulau: Vec<(usize, Isi)>,
    pub flitch: Vec<(String, Isi)>,
    pub vol_solid: f64,
    /// pulau yang tidak tertutup
    pub terbuka: usize,
}
/// Elemen laporan; model tanpa atribut utama memakai kolom angka pertama
fn elemen_laporan(m: &Model, u: &Atur) -> Vec<String> {
    let l: Vec<String> = elemen::daftar(m, &u.sg_kol, &u.attr, &u.centang(m)).into_iter().filter(|a| m.num.contains_key(a)).collect();
    if l.is_empty() { m.num.keys().take(1).cloned().collect() } else { l }
}
/// Isian cut-off: angka dipisah titik koma, koma, atau spasi
pub fn cutoff(t: &str) -> Vec<f64> {
    // sel kosong di tepi terbaca 0, sama dengan HTML
    let mut o: Vec<f64> = PISAH.split(if t.is_empty() { "0" } else { t }).map(js::number).filter(|v| v.is_finite()).collect();
    if o.is_empty() {
        o.push(0.0);
    }
    o.sort_by(f64::total_cmp);
    o
}
static PISAH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[;,\s]+").unwrap());

/// `SV.repHitung`: blok utuh yang titik pusatnya di dalam solid periode `i`; pulau yang tidak tertutup tidak ikut
pub fn report(d: &Vein, i: usize, r: &Bangun, m: &Model, u: &Atur, off: P2, cuts: &str, attr: &str) -> Report {
    let p = &d.periode[i];
    let mut el = elemen_laporan(m, u);
    let gr = if m.num.contains_key(attr) { attr.to_string() } else { el.first().cloned().unwrap_or_default() };
    if !el.contains(&gr) && m.num.contains_key(&gr) {
        el.insert(0, gr.clone());
    }
    let solid: Vec<(usize, Dalam)> = r.pulau.iter().filter(|s| s.tertutup).map(|s| (s.n, Dalam::baru(&r.v, &s.tri))).collect();
    let tingkat = d.tingkat(i);
    let sg = u.sg_blok(m);
    struct Blok {
        i: usize,
        pulau: usize,
        lv: Option<usize>,
        vol: f64,
        ton: f64,
    }
    let mut b: Vec<Blok> = vec![];
    for i in 0..m.n {
        let q = [m.x[i] - off[0], m.y[i] - off[1], m.z[i]];
        let Some((n, _)) = solid.iter().find(|s| s.1.memuat(q)) else { continue };
        let vol = m.sx[i] as f64 * m.sy[i] as f64 * m.sz[i] as f64;
        let lv = tingkat.iter().position(|(b, _)| q[2] <= b[0] + 1e-9 && q[2] > b[1] - 1e-9);
        b.push(Blok { i, pulau: *n, lv, vol, ton: vol * sg(i) });
    }
    let isi = |l: &mut dyn Iterator<Item = &Blok>| {
        let mut o = Isi { kadar: vec![0.0; el.len()], ..Default::default() };
        let mut w = vec![0.0; el.len()];
        for b in l {
            o.n += 1;
            o.vol += b.vol;
            o.ton += b.ton;
            for (k, e) in el.iter().enumerate() {
                let v = m.num[e][b.i] as f64;
                if v.is_finite() {
                    o.kadar[k] += v * b.ton;
                    w[k] += b.ton;
                }
            }
        }
        o.kadar.iter_mut().zip(w).for_each(|(g, w)| *g = if w != 0.0 { *g / w } else { f64::NAN });
        o
    };
    let g = m.num.get(&gr);
    let lolos = |b: &Blok, c: f64| g.is_some_and(|g| (g[b.i] as f64) >= c && g[b.i].is_finite());
    let cuts = cutoff(cuts);
    let l0: Vec<&Blok> = b.iter().filter(|b| lolos(b, cuts[0])).collect();
    let (mut pulau, mut flitch): (IndexMap<usize, Vec<&Blok>>, IndexMap<Option<usize>, Vec<&Blok>>) = Default::default();
    for b in l0 {
        pulau.entry(b.pulau).or_default().push(b);
        flitch.entry(b.lv).or_default().push(b);
    }
    pulau.sort_keys();
    // flitch tertinggi dulu, blok di luar flitch poligon terakhir
    flitch.sort_by(|a, _, b, _| a.unwrap_or(usize::MAX).cmp(&b.unwrap_or(usize::MAX)));
    Report {
        id: p.id.clone(),
        nama: p.nama.clone(),
        tanggal: [p.dari.clone(), p.sampai.clone()],
        kumulatif: p.par.kumulatif,
        cutoff: cuts.iter().map(|&c| (c, isi(&mut b.iter().filter(|b| lolos(b, c))))).collect(),
        semua: isi(&mut b.iter()),
        pulau: pulau.into_iter().map(|(k, l)| (k, isi(&mut l.into_iter()))).collect(),
        flitch: flitch.into_iter().map(|(k, l)| (k.map_or("di luar flitch poligon".into(), |k| format!("{} – {}", f2(tingkat[k].0[0]), f2(tingkat[k].0[1]))), isi(&mut l.into_iter()))).collect(),
        vol_solid: r.volume(),
        terbuka: r.pulau.iter().filter(|s| !s.tertutup).count(),
        elemen: el,
        attr: gr,
    }
}
impl Report {
    pub fn cutoff_pertama(&self) -> String {
        js::angka(self.cutoff[0].0)
    }
    fn baris(&self) -> Vec<Vec<String>> {
        let kepala = |k: String| [k, "Blok".into(), "Volume (m3)".into(), "Ton".into()].into_iter().chain(self.elemen.iter().cloned()).collect::<Vec<_>>();
        let isi = |k: String, a: &Isi| [k, a.n.to_string(), to_fixed(a.vol, 1), to_fixed(a.ton, 1)].into_iter().chain(a.kadar.iter().map(|g| if g.is_finite() { to_fixed(*g, 4) } else { String::new() })).collect::<Vec<_>>();
        let c0 = self.cutoff_pertama();
        let mut o = vec![vec!["Periode".into(), self.nama.clone(), "Cut-off date".into(), format!("{} s/d {}", self.tanggal[0], self.tanggal[1])], vec![], kepala(format!("Cut-off {}", self.attr))];
        o.extend(self.cutoff.iter().map(|(c, a)| isi(format!(">= {}", js::angka(*c)), a)));
        o.extend([vec![], kepala(format!("Pulau (cut-off {c0})"))]);
        o.extend(self.pulau.iter().map(|(n, a)| isi(format!("#{n}"), a)));
        o.extend([vec![], kepala(format!("Flitch RL (cut-off {c0})"))]);
        o.extend(self.flitch.iter().map(|(k, a)| isi(k.clone(), a)));
        o
    }
    /// Untuk ditempel ke Excel
    pub fn tsv(&self) -> String {
        self.baris().iter().map(|r| r.join("\t")).collect::<Vec<_>>().join("\r\n")
    }
    /// CSV titik koma dengan koma desimal
    pub fn csv(&self) -> Hasil {
        let sel = |v: &String| if v.contains([';', '"']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.replacen('.', ",", 1) };
        let t = self.baris().iter().map(|r| r.iter().map(sel).collect::<Vec<_>>().join(";")).collect::<Vec<_>>().join("\r\n");
        (aman(&format!("Report_BM_SolidVein_{}", if self.nama.is_empty() { "periode" } else { &self.nama })) + ".csv", format!("\u{feff}{t}\r\n").into_bytes())
    }
}

// ---------------------------------------------------------------- rekonsiliasi
pub struct Bagian {
    pub kode: &'static str,
    pub nama: &'static str,
    pub arti: &'static str,
    pub warna: &'static str,
    berkas: &'static str,
}
pub const BAGIAN: [Bagian; 3] = [
    Bagian { kode: "tg", nama: "Ore tergali", arti: "aktual ∩ model", warna: "#2f9e44", berkas: "tergali" },
    Bagian { kode: "dil", nama: "Dilusi", arti: "aktual − model", warna: "#1971c2", berkas: "dilusi" },
    Bagian { kode: "loss", nama: "Ore loss", arti: "model ∩ zona − aktual", warna: "#e03131", berkas: "oreloss" },
];
/// Blok utuh yang titik pusatnya di dalam satu bagian
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Blok {
    pub n: usize,
    pub vol: f64,
    pub ton: f64,
    pub kadar: f64,
    pub attr: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Angka {
    pub vol: f64,
    pub ton: f64,
    /// banyak tubuh
    pub n: usize,
    pub blok: Option<Blok>,
}
/// Ringkasan rekonsiliasi yang disimpan di project
#[derive(Debug, Clone, PartialEq)]
pub struct Rekon {
    pub waktu: String,
    pub model: Vec<String>,
    pub lebar: f64,
    pub vol_a: f64,
    pub vol_model: f64,
    /// tergali, dilusi, ore loss
    pub bagian: [Angka; 3],
}
impl Rekon {
    pub(super) fn dari(v: &Value) -> Option<Rekon> {
        let f = |v: &Value, k: &str| angka(v.get(k)).unwrap_or(f64::NAN);
        v["part"].is_object().then(|| Rekon {
            waktu: teks(v.get("date")),
            model: super::daftar_teks(&v["mods"]),
            lebar: f(v, "buf"),
            vol_a: f(v, "volA"),
            vol_model: f(v, "volMZ"),
            bagian: BAGIAN.map(|b| {
                let q = &v["part"][b.kode];
                let bm = &q["bm"];
                let blok = bm.is_object().then(|| Blok { n: f(bm, "n") as usize, vol: f(bm, "v"), ton: f(bm, "t"), kadar: f(bm, "g"), attr: teks(bm.get("gr")) });
                Angka { vol: f(q, "vol"), ton: f(q, "t"), n: f(q, "n") as usize, blok }
            }),
        })
    }
    pub(super) fn ke(&self) -> Value {
        let n = js::nilai;
        let part: Map<String, Value> = BAGIAN
            .iter()
            .zip(&self.bagian)
            .map(|(b, q)| {
                let bm = q.blok.as_ref().map(|b| json!({"n": b.n, "v": n(b.vol), "t": n(b.ton), "g": n(b.kadar), "gr": b.attr}));
                (b.kode.into(), json!({"vol": n(q.vol), "t": n(q.ton), "n": q.n, "bm": bm}))
            })
            .collect();
        json!({"date": self.waktu, "mods": self.model, "buf": n(self.lebar), "volA": n(self.vol_a), "volMZ": n(self.vol_model), "part": part})
    }
    /// Atribut kadar kolom "Blok BM"
    pub fn attr(&self) -> &str {
        self.bagian.iter().rev().filter_map(|q| q.blok.as_ref()).map(|b| b.attr.as_str()).find(|a| !a.is_empty()).unwrap_or("")
    }
    /// Persen dilusi dari volume aktual dan persen ore loss dari model di zona
    pub fn persen(&self) -> [f64; 2] {
        let [tg, dil, loss] = [0, 1, 2].map(|k| self.bagian[k].vol);
        [dil, loss].map(|v| if tg + v != 0.0 { 100.0 * v / (tg + v) } else { f64::NAN })
    }
    /// `SVK.csv`
    pub fn csv(&self, p: &Periode) -> Hasil {
        let mut o = vec![format!("Periode,Bagian,Definisi,Jumlah tubuh,Volume solid (m3),SG,Ton solid (t),Blok BM,Volume blok (m3),Ton blok (t),{} (tertimbang ton),Wireframe model,Lebar zona (m)", self.attr())];
        o.extend(BAGIAN.iter().zip(&self.bagian).map(|(b, q)| {
            let kosong = Blok { kadar: f64::NAN, ..Default::default() };
            let k = q.blok.as_ref().unwrap_or(&kosong);
            let kadar = if k.kadar.is_finite() { to_fixed(k.kadar, 4) } else { String::new() };
            kutip(&[p.nama.clone(), b.nama.into(), b.arti.into(), q.n.to_string(), f3(q.vol), js::angka(p.par.sg), to_fixed(q.ton, 1), k.n.to_string(), to_fixed(k.vol, 1), to_fixed(k.ton, 1), kadar, self.model.join(" + "), js::angka(self.lebar)])
        }));
        (nama_periode(p, "rekonsiliasi_") + ".csv", teks_crlf(o))
    }
}
/// `SVK.hitung`: ringkasan dan tubuh ketiga bagian (koordinat dunia)
#[allow(clippy::too_many_arguments)]
pub fn rekonsiliasi(d: &Vein, i: usize, r: &Bangun, model: &[&Mesh], m: &Model, u: &Atur, off: P2, attr: &str, ms: i64) -> Result<(Rekon, [Tubuh; 3]), String> {
    let p = &d.periode[i];
    let terbuka = r.pulau.iter().filter(|s| !s.tertutup).count();
    if terbuka > 0 {
        return Err(format!("{terbuka} pulau tidak tertutup. Betulkan poligonnya, lalu bangun solid lagi."));
    }
    let aktual: Vec<Mesh> = r.pulau.iter().map(|s| r.mesh(&s.tri, off, String::new())).collect();
    let lapis: Vec<Lapis> = d
        .tingkat(i)
        .into_iter()
        .map(|(b, l)| Lapis { b, poligon: l.iter().filter(|x| x.aktif && x.p.len() >= 3).map(|x| x.p.iter().map(|q| [q[0] + off[0], q[1] + off[1]]).collect()).collect() })
        .collect();
    let x = boolean::iris(&aktual.iter().collect::<Vec<_>>(), model, &lapis, p.rek.lebar)?;
    let el = elemen_laporan(m, u);
    let gr = if m.num.contains_key(attr) { attr } else { el.first().map_or("", String::as_str) };
    let (g, sg) = (m.num.get(gr), u.sg_blok(m));
    let bagian = [x.a_dan_b, x.a_tanpa_b, x.b_tanpa_a];
    let hitung = |t: &Tubuh| {
        let lokal: Vec<(Vec<P3>, Vec<Tri>)> = t.isi.iter().map(|(m, _)| (m.v.iter().map(|q| [q[0] - off[0], q[1] - off[1], q[2]]).collect(), m.t.iter().map(|t| t.map(|i| i as usize)).collect())).collect();
        let s: Vec<Dalam> = lokal.iter().map(|(v, t)| Dalam::baru(v, t)).collect();
        let mut o = Blok { attr: gr.into(), ..Default::default() };
        let (mut gt, mut w) = (0.0, 0.0);
        for i in 0..m.n {
            let q = [m.x[i] - off[0], m.y[i] - off[1], m.z[i]];
            if !s.iter().any(|s| s.memuat(q)) {
                continue;
            }
            let vol = m.sx[i] as f64 * m.sy[i] as f64 * m.sz[i] as f64;
            let ton = vol * sg(i);
            o.n += 1;
            o.vol += vol;
            o.ton += ton;
            if let Some(k) = g.map(|g| g[i] as f64).filter(|k| k.is_finite()) {
                gt += k * ton;
                w += ton;
            }
        }
        o.kadar = if w != 0.0 { gt / w } else { f64::NAN };
        Angka { vol: t.vol, ton: t.vol * p.par.sg, n: t.isi.len(), blok: (!t.isi.is_empty()).then_some(o) }
    };
    let angka = [0, 1, 2].map(|k| hitung(&bagian[k]));
    Ok((Rekon { waktu: waktu::iso(ms), model: model.iter().map(|m| m.nama.clone()).collect(), lebar: p.rek.lebar, vol_a: x.vol_a, vol_model: x.vol_b, bagian: angka }, bagian))
}
/// `SVK.ekspor`: DTM + STR satu bagian; `None` = bagian itu kosong
pub fn dtm_bagian(p: &Periode, k: usize, t: &Tubuh, ms: i64) -> Option<[Hasil; 2]> {
    if t.isi.is_empty() {
        return None;
    }
    let nama = format!("rek_{}_{}", if p.nama.is_empty() { "periode" } else { &p.nama }, BAGIAN[k].berkas).to_lowercase();
    // titik semua tubuh dijajarkan supaya nomornya tidak bertabrakan
    let mut v: Vec<P3> = vec![];
    let tri: Vec<Vec<Tri>> = t
        .isi
        .iter()
        .map(|(m, _)| {
            let o = v.len();
            v.extend(&m.v);
            m.t.iter().map(|t| t.map(|i| o + i as usize)).collect()
        })
        .collect();
    Some(dtm_str(&aman(&nama), tri.iter().enumerate().map(|(i, t)| (i + 1, &t[..], true)), &|i| v[i], ms))
}
