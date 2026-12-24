//! Layout peta (a7 `lyDraw` / `lyExt` / `lyFit` / `lyFrame` Pit Studio HTML): peta siap cetak A4 / A3 dengan kontur permukaan akhir,
//! grid koordinat, string pit, label RL, bingkai, blok judul gaya peta tambang. Keluarannya daftar perintah gambar ([`Op`]) dalam
//! piksel kertas, dirender aplikasi menjadi pratinjau, PNG, dan PDF vektor.
use crate::desain::Str;
use crate::desain::klip::{f1, js_round};
use crate::ekspor_pit::{Lingkungan, cut_pieces};
use crate::permukaan_pit::in_foot;
use crate::pit_final::PitFinal;
use crate::tin_pit::{Grid, grid_z, topo_z};
use serde_json::Value;
use std::sync::Arc;

type P2 = [f64; 2];

/// warna 0xRRGGBB + keburaman
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cat(pub u32, pub f64);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rata {
    Kiri,
    Tengah,
    Kanan,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Op {
    Garis { jalur: Vec<Vec<P2>>, cat: Cat, tebal: f64, putus: Vec<f64> },
    Isi { jalur: Vec<Vec<P2>>, cat: Cat },
    /// lingkaran (panah utara): pusat, jari-jari
    Lingkar { c: P2, r: f64, cat: Cat, tebal: f64 },
    /// `tegak` = diputar 90° berlawanan jarum jam; `tengah` = `y` di tengah tinggi huruf (selain itu garis dasar)
    Teks { s: String, p: P2, sz: f64, tebal: bool, cat: Cat, rata: Rata, tegak: bool, tengah: bool, halo: Option<(Cat, f64)> },
    /// batasi gambar ke persegi [x, y, w, h] sampai `Lepas`
    Klip([f64; 4]),
    Lepas,
    /// cakram terisi: pusat, jari-jari
    Cakram { c: P2, r: f64, cat: Cat },
    /// gambar nx × ny RGBA; `m` memetakan (kolom, baris) piksel gambar ke lembar: x = m0·i + m2·j + m4, y = m1·i + m3·j + m5
    Raster { m: [f64; 6], nx: usize, ny: usize, rgba: Arc<Vec<u8>>, alfa: f64 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kertas {
    A4L,
    A4P,
    A3L,
    A3P,
}
impl Kertas {
    pub const SEMUA: [(Kertas, &'static str); 4] = [(Kertas::A4L, "A4 lanskap"), (Kertas::A4P, "A4 potret"), (Kertas::A3L, "A3 lanskap"), (Kertas::A3P, "A3 potret")];
    /// `PAP`: lebar, tinggi piksel; lebar, tinggi mm
    pub fn ukuran(self) -> [f64; 4] {
        match self {
            Kertas::A4L => [1754.0, 1240.0, 297.0, 210.0],
            Kertas::A4P => [1240.0, 1754.0, 210.0, 297.0],
            Kertas::A3L => [2480.0, 1754.0, 420.0, 297.0],
            Kertas::A3P => [1754.0, 2480.0, 297.0, 420.0],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Baru,
    Staging,
    Edit,
}

/// pusat peta dan skala 1 : S (`LY.v`)
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pandang {
    pub cx: f64,
    pub cy: f64,
    pub s: f64,
}

/// `lyFrame`: bingkai peta x, y, w, h dan panel judul px, py, pw, ph, m
#[derive(Clone, Copy, Debug)]
pub struct Bingkai {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub px: f64,
    pub py: f64,
    pub pw: f64,
    pub ph: f64,
    pub m: f64,
}

pub fn bingkai(k: Kertas) -> Bingkai {
    let [w, h, ..] = k.ukuran();
    let (m, lw) = (js_round(w * 0.025), js_round(w.max(h) * 0.2));
    if w > h {
        Bingkai { x: m, y: m, w: w - 3.0 * m - lw, h: h - 2.0 * m, px: w - m - lw, py: m, pw: lw, ph: h - 2.0 * m, m }
    } else {
        Bingkai { x: m, y: m, w: w - 2.0 * m, h: h - 3.0 * m - lw * 0.9, px: m, py: h - m - lw * 0.9, pw: w - 2.0 * m, ph: lw * 0.9, m }
    }
}

/// proyeksi dunia → piksel kertas
#[derive(Clone, Copy, Debug)]
pub struct Peta {
    pub fr: Bingkai,
    pub v: Pandang,
    /// piksel per meter
    pub k: f64,
}
impl Peta {
    pub fn baru(kertas: Kertas, v: Pandang) -> Peta {
        let [w, _, mm, _] = kertas.ukuran();
        Peta { fr: bingkai(kertas), v, k: 1000.0 * (w / mm) / v.s }
    }
    pub fn x(&self, e: f64) -> f64 {
        self.fr.x + self.fr.w / 2.0 + (e - self.v.cx) * self.k
    }
    pub fn y(&self, n: f64) -> f64 {
        self.fr.y + self.fr.h / 2.0 - (n - self.v.cy) * self.k
    }
}

/// yang dipetakan: pit (boleh belum ada), topografi, bentuk awal, batas pit final, parameter
pub struct Bahan {
    pub pit: Option<Arc<PitFinal>>,
    pub mode: Mode,
    /// topografi bila belum ada pit (dengan pit: miliknya)
    pub topo: Vec<Grid>,
    pub nama_topo: Vec<String>,
    /// (titik, poligon tertutup)
    pub area: Vec<(Vec<P2>, bool)>,
    pub fin: Vec<Vec<[f64; 3]>>,
    pub nama: String,
    /// tinggi bench, sudut muka, berm, bench per berm
    pub prm: [f64; 4],
    /// lebar dan kemiringan jalan bila jalan aktif
    pub jalan: Option<(f64, f64)>,
    pub n_ovr: usize,
}

impl Bahan {
    /// `pj` = project aktif (staging: sudah berisi batas pit final)
    pub fn baru(pj: &Value, pit: Option<Arc<PitFinal>>, mode: Mode) -> Bahan {
        let isi = crate::proyek_pit::isi(pj);
        let topo = if pit.is_some() { Vec::new() } else { crate::pit_final::grid_topo(&isi) };
        let mut q = Bahan {
            pit,
            mode,
            topo,
            nama_topo: isi.topo.iter().filter(|t| t.tampil).map(|t| t.nama.clone()).collect(),
            area: Vec::new(),
            fin: Vec::new(),
            nama: isi.nama.trim().to_string(),
            prm: [5.0, 68.0, 0.0, 1.0],
            jalan: None,
            n_ovr: 0,
        };
        let ada = pj["base"].is_object() || pj["stg"].is_object();
        let p2 = crate::proyek_pit::untuk_edit(pj);
        if let Ok(k) = crate::desain::Konteks::dari_pit(&p2) {
            let k = if mode == Mode::Staging { k.staging().unwrap_or_else(|_| crate::desain::Konteks::dari_pit(&p2).expect("sudah terbaca")) } else { k };
            let op = crate::desain::Opsi::default();
            let m = crate::desain::bangkit::Mesin::new(&k, &op);
            if ada {
                q.area = m.areas().iter().map(|a| (a.src.clone(), a.kind == "poly")).collect();
            }
            let p = m.pn();
            q.prm = [p.h, p.aa, p.b, p.n];
            q.jalan = k.ron.then(|| m.ramp_wg());
            q.n_ovr = k.ovr.len();
            if mode == Mode::Staging {
                q.fin = m.old_s(&k.fin_l).into_iter().map(|s| s.pts).collect();
            }
        }
        q
    }
    fn grid(&self) -> Vec<&Grid> {
        self.pit.as_ref().map_or(&self.topo, |p| &p.topo_g).iter().collect()
    }
    /// `lyExt`
    pub fn luas(&self) -> Option<[f64; 4]> {
        let mut b = [1e18f64, 1e18, -1e18, -1e18];
        let mut add = |e: f64, n: f64| b = [b[0].min(e), b[1].min(n), b[2].max(e), b[3].max(n)];
        if let Some(p) = self.pit.as_ref().filter(|p| !p.hasil.foot.is_empty()) {
            p.hasil.foot.iter().flatten().for_each(|q| add(q[0], q[1]));
        } else if !self.area.is_empty() {
            self.area.iter().flat_map(|a| &a.0).for_each(|q| add(q[0], q[1]));
        } else {
            for g in self.grid() {
                add(g.x0, g.y0);
                add(g.x0 + g.nx as f64 * g.cell, g.y0 + g.ny as f64 * g.cell);
            }
        }
        if b[0] > b[2] {
            return None;
        }
        let m = (b[2] - b[0]).max(b[3] - b[1]) * 0.12 + 20.0;
        Some([b[0] - m, b[1] - m, b[2] + m, b[3] + m])
    }
    /// `lyFit`: pusat dan skala bulat yang memuat seluruh desain
    pub fn pas(&self, kertas: Kertas) -> Option<Pandang> {
        let e = self.luas()?;
        let ([w, _, mm, _], fr) = (kertas.ukuran(), bingkai(kertas));
        let k = (fr.w / (e[2] - e[0])).min(fr.h / (e[3] - e[1]));
        let s = 1000.0 * (w / mm) / k;
        const RAPI: [f64; 13] = [250.0, 500.0, 750.0, 1000.0, 1250.0, 1500.0, 2000.0, 2500.0, 3000.0, 4000.0, 5000.0, 7500.0, 10000.0];
        let s = RAPI.into_iter().find(|&n| n >= s).unwrap_or_else(|| (s / 1000.0).ceil() * 1000.0);
        Some(Pandang { cx: (e[0] + e[2]) / 2.0, cy: (e[1] + e[3]) / 2.0, s })
    }
}

/// isian jendela Layout peta
#[derive(Clone, Debug)]
pub struct Isian {
    pub kertas: Kertas,
    pub judul: String,
    pub subjudul: String,
    pub dibuat: String,
    pub diperiksa: String,
    pub disetujui: String,
    pub perusahaan: String,
    pub nomor: String,
    /// interval kontur (m), 0 = tanpa kontur
    pub kontur: f64,
    pub label_rl: bool,
    pub tanggal: String,
}

/// tambahan legenda dari modul lain: menggambar mulai y, mengembalikan y akhir
pub type LegendaTambahan<'a> = &'a dyn Fn(&mut Vec<Op>, &Alat, f64, f64, f64, f64) -> f64;

/// pembantu gambar: warna string (`COL`), lebar teks (ukuran px, tebal), terjemahan, dan sisipan modul lain
pub struct Alat<'a> {
    pub warna: &'a dyn Fn(&str) -> u32,
    pub lebar: &'a dyn Fn(&str, f64, bool) -> f64,
    pub tr: &'a dyn Fn(&'static str) -> &'static str,
    /// latar peta (ortofoto) di bawah kontur; tidak kosong = baris legenda Ortofoto
    pub latar: &'a [Op],
    pub legenda: Option<LegendaTambahan<'a>>,
}

const NV: u32 = 0x1b2a4e;
const GR: u32 = 0x5b6478;
const TX: u32 = 0x2b3445;

fn c(u: u32) -> Cat {
    Cat(u, 1.0)
}
fn kotak(x: f64, y: f64, w: f64, h: f64) -> Vec<P2> {
    vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]]
}
/// ribuan dengan pemisah `p`
fn ribu(v: f64, p: char) -> String {
    let s = format!("{:.0}", v.abs());
    let mut o = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(p);
        }
        o.push(ch);
    }
    if v < 0.0 && s != "0" { format!("-{o}") } else { o }
}
/// `nf(v)` = `toLocaleString('id-ID')` tanpa desimal
fn nf(v: f64) -> String {
    ribu(crate::js::to_fixed(v, 0).parse().unwrap_or(v), '.')
}
/// angka JS apa adanya (`'' + v`)
fn js(v: f64) -> String {
    format!("{v}")
}

/// permukaan akhir (`surfZf`): topografi, di dalam tapak pit = yang lebih rendah
fn akhir(b: &Bahan, g: &[&Grid], e: f64, n: f64) -> f64 {
    let t = topo_z(g, e, n);
    if let Some(p) = &b.pit
        && in_foot(&p.hasil.foot, e, n)
    {
        let z = grid_z(&p.surf.g, e, n);
        if z.is_finite() {
            return if t.is_finite() { t.min(z) } else { z };
        }
    }
    t
}

struct Kanvas<'a, 'b> {
    o: Vec<Op>,
    f: f64,
    a: &'a Alat<'b>,
}
impl Kanvas<'_, '_> {
    fn isi(&mut self, p: Vec<P2>, cat: Cat) {
        self.o.push(Op::Isi { jalur: vec![p], cat });
    }
    fn garis(&mut self, jalur: Vec<Vec<P2>>, w: f64, cat: Cat) {
        self.o.push(Op::Garis { jalur, cat, tebal: w * self.f, putus: Vec::new() });
    }
    fn putus(&mut self, jalur: Vec<Vec<P2>>, w: f64, cat: Cat, d: [f64; 2]) {
        self.o.push(Op::Garis { jalur, cat, tebal: w * self.f, putus: d.map(|v| v * self.f).to_vec() });
    }
    fn teks(&mut self, s: impl Into<String>, x: f64, y: f64, sz: f64, tebal: bool, u: u32, rata: Rata) {
        self.o.push(Op::Teks { s: s.into(), p: [x, y], sz: sz * self.f, tebal, cat: c(u), rata, tegak: false, tengah: false, halo: None });
    }
    fn lebar(&self, s: &str, sz: f64, tebal: bool) -> f64 {
        (self.a.lebar)(s, sz * self.f, tebal)
    }
    fn datar(&mut self, x: f64, y: f64, w: f64, lw: f64) {
        self.garis(vec![vec![[x, y], [x + w, y]]], lw, c(NV));
    }
    fn tegak(&mut self, x: f64, y0: f64, y1: f64, lw: f64) {
        self.garis(vec![vec![[x, y0], [x, y1]]], lw, c(NV));
    }
    fn kepala(&mut self, s: &str, x: f64, y: f64, w: f64) -> f64 {
        let f = self.f;
        self.isi(kotak(x, y, w, 19.0 * f), c(0xeef1f6));
        self.datar(x, y + 19.0 * f, w, 0.8);
        self.teks(s, x + 12.0 * f, y + 13.5 * f, 10.5, true, NV, Rata::Kiri);
        y + 19.0 * f
    }
    fn bungkus(&mut self, s: &str, x: f64, y0: f64, w: f64, sz: f64, tebal: bool, u: u32) -> f64 {
        let (mut ln, mut y) = (String::new(), y0);
        for wd in s.split(' ') {
            let tt = if ln.is_empty() { wd.to_string() } else { format!("{ln} {wd}") };
            if self.lebar(&tt, sz, tebal) > w && !ln.is_empty() {
                self.teks(std::mem::replace(&mut ln, wd.to_string()), x, y, sz, tebal, u, Rata::Kiri);
                y += sz * self.f * 1.25;
            } else {
                ln = tt;
            }
        }
        if !ln.is_empty() {
            self.teks(ln, x, y, sz, tebal, u, Rata::Kiri);
            y += sz * self.f * 1.25;
        }
        y
    }
}

/// kelipatan `s` di selang [a, b)
fn kelipatan(a: f64, b: f64, s: f64) -> Vec<f64> {
    let mut v = Vec::new();
    let mut q = (a / s).ceil() * s;
    while q < b {
        v.push(q);
        q += s;
    }
    v
}

/// kontur permukaan akhir: (RL, ruas) menurut urutan pertama kali ditemukan
fn kontur(b: &Bahan, p: &Peta, ci: f64) -> Vec<(f64, Vec<[P2; 2]>)> {
    let (fr, k) = (p.fr, p.k);
    let (e0, n1, st) = (p.v.cx - fr.w / 2.0 / k, p.v.cy + fr.h / 2.0 / k, fr.w.max(fr.h) / k / 360.0);
    let (nx, ny) = ((fr.w / k / st).ceil() as usize + 1, (fr.h / k / st).ceil() as usize + 1);
    let g = b.grid();
    let z: Vec<f64> = (0..nx * ny).map(|q| akhir(b, &g, e0 + (q % nx) as f64 * st, n1 - (q / nx) as f64 * st) as f32 as f64).collect();
    let mut o: Vec<(f64, Vec<[P2; 2]>)> = Vec::new();
    for j in 0..ny - 1 {
        for i in 0..nx - 1 {
            let v = [z[j * nx + i], z[j * nx + i + 1], z[(j + 1) * nx + i + 1], z[(j + 1) * nx + i]];
            if v.iter().any(|x| !x.is_finite()) {
                continue;
            }
            let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
            const S: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            for lv in kelipatan(lo, hi, ci) {
                let mut pts: Vec<P2> = Vec::new();
                for q in 0..4 {
                    let (u, w, a, c) = (v[q], v[(q + 1) % 4], S[q], S[(q + 1) % 4]);
                    if (u - lv) * (w - lv) < 0.0 {
                        let t = (lv - u) / (w - u);
                        pts.push([e0 + (i as f64 + a[0] + (c[0] - a[0]) * t) * st, n1 - (j as f64 + a[1] + (c[1] - a[1]) * t) * st]);
                    }
                }
                if pts.len() >= 2 {
                    let g = match o.iter().position(|x| x.0 == lv) {
                        Some(g) => g,
                        None => {
                            o.push((lv, Vec::new()));
                            o.len() - 1
                        }
                    };
                    o[g].1.push([pts[0], pts[1]]);
                    if pts.len() == 4 {
                        o[g].1.push([pts[2], pts[3]]);
                    }
                }
            }
        }
    }
    o
}

/// `lyDraw`: seluruh lembar. `v` = pandangan (sudah memuat skala isian pengguna).
pub fn gambar(b: &Bahan, u: &Isian, v: Option<Pandang>, a: &Alat) -> Vec<Op> {
    let [w, h, ..] = u.kertas.ukuran();
    let f = w / 1754.0;
    let mut x = Kanvas { o: Vec::new(), f, a };
    let t = a.tr;
    x.isi(kotak(0.0, 0.0, w, h), c(0xffffff));
    let Some(v) = v else {
        let fr = bingkai(u.kertas);
        x.o.push(Op::Teks { s: t("Belum ada data untuk dipetakan.").into(), p: [fr.x + 20.0, fr.y + 40.0], sz: 28.0, tebal: false, cat: c(0x667085), rata: Rata::Kiri, tegak: false, tengah: false, halo: None });
        return x.o;
    };
    let p = Peta::baru(u.kertas, v);
    let (fr, k, s) = (p.fr, p.k, v.s);
    let g = b.grid();
    let ada_topo = !g.is_empty();
    let ci = if u.kontur.is_finite() { u.kontur } else { 0.0 };
    x.o.push(Op::Klip([fr.x, fr.y, fr.w, fr.h]));
    x.o.extend(a.latar.iter().cloned());
    if ci > 0.0 && ada_topo {
        for (lv, sg) in kontur(b, &p, ci) {
            let idx = js_round(lv / ci) % 5.0 == 0.0;
            let jalur = sg.iter().map(|q| q.map(|r| [p.x(r[0]), p.y(r[1])]).to_vec()).collect();
            x.garis(jalur, if idx { 1.3 } else { 0.7 }, c(if idx { 0xa08a6a } else { 0xd6cbb8 }));
        }
    }
    // grid koordinat
    let gs = [10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 250.0, 500.0, 1000.0, 2000.0].into_iter().find(|g| g * k > fr.w / 7.0).unwrap_or(2000.0);
    let ge = kelipatan(v.cx - fr.w / 2.0 / k, v.cx + fr.w / 2.0 / k, gs);
    let gn = kelipatan(v.cy - fr.h / 2.0 / k, v.cy + fr.h / 2.0 / k, gs);
    let tipis = Cat(0x3c4860, 0.22);
    for &e in &ge {
        x.garis(vec![vec![[p.x(e), fr.y], [p.x(e), fr.y + fr.h]]], 0.6, tipis);
    }
    for &n in &gn {
        x.garis(vec![vec![[fr.x, p.y(n)], [fr.x + fr.w, p.y(n)]]], 0.6, tipis);
    }
    for &e in &ge {
        for &n in &gn {
            let (q, r) = (p.x(e), p.y(n));
            x.garis(vec![vec![[q - 6.0 * f, r], [q + 6.0 * f, r]], vec![[q, r - 6.0 * f], [q, r + 6.0 * f]]], 1.1, c(NV));
        }
    }
    // string pit
    let gaya = |t: &str| match t {
        "crest" => ((a.warna)("crest"), 2.2),
        "toe" => ((a.warna)("toe"), 1.6),
        "road" => ((a.warna)("road"), 2.0),
        "floor" => ((a.warna)("floor"), 2.4),
        "day" => (0x0b7285, 2.6),
        _ => ((a.warna)("old"), 1.2),
    };
    let tz = |e: f64, n: f64| topo_z(&g, e, n);
    let lk = Lingkungan { topo_z: if ada_topo { Some(&tz) } else { None }, potong: true, tutup: true, kait: true };
    let ke = |q: &[[f64; 3]]| q.iter().map(|r| [p.x(r[0]), p.y(r[1])]).collect::<Vec<P2>>();
    if let Some(r) = &b.pit {
        let luar: Vec<Str> = r.jalan_luar().map(|j| j.s.iter().map(|q| Str { t: q.0.into(), z: q.1, pts: q.2.clone() }).collect()).unwrap_or_default();
        for q in r.hasil.s.iter().chain(&luar).chain(&r.day) {
            let (u, w) = gaya(&q.t);
            for pc in if q.t == "day" { vec![q.pts.clone()] } else { cut_pieces(q, false, &lk).pcs } {
                if pc.len() < 2 {
                    continue; // satu titik: tidak terlihat
                }
                x.garis(vec![ke(&pc)], w, c(u));
            }
        }
    }
    for q in &b.fin {
        let s0 = Str { t: "old".into(), z: q[0][2], pts: q.clone() };
        for pc in cut_pieces(&s0, false, &lk).pcs {
            x.putus(vec![ke(&pc)], 1.0, c(0x868e96), [5.0, 4.0]);
        }
    }
    if !b.area.is_empty() && b.mode != Mode::Edit {
        let jalur = b
            .area
            .iter()
            .map(|(s, poli)| {
                let mut q: Vec<P2> = s.iter().map(|r| [p.x(r[0]), p.y(r[1])]).collect();
                if *poli {
                    q.extend(q.first().copied());
                }
                q
            })
            .collect();
        x.putus(jalur, 1.4, c((a.warna)("ref")), [8.0, 6.0]);
    }
    if let Some(r) = b.pit.as_ref().filter(|_| u.label_rl) {
        let mut sudah: Vec<f64> = Vec::new();
        let mut lb: Vec<[f64; 4]> = Vec::new();
        for q in r.hasil.s.iter().filter(|q| q.t == "crest" || q.t == "floor") {
            let kk = js_round(q.z * 10.0);
            if sudah.contains(&kk) {
                continue;
            }
            sudah.push(kk);
            let g = q.pts.iter().fold(q.pts[0], |g, r| if r[0] > g[0] { *r } else { g });
            let z = js(crate::js::r_fixed(q.z, 1));
            let tx = if q.t == "floor" { format!("{} {z}", t("Lantai")) } else { z };
            let bx = [p.x(g[0]) + 4.0 * f, p.y(g[1]) - 12.0 * f, x.lebar(&tx, 13.0, true) + 6.0 * f, 16.0 * f];
            // label yang menimpa label lain dilewati
            if lb.iter().any(|q| bx[0] < q[0] + q[2] + 4.0 * f && q[0] < bx[0] + bx[2] + 4.0 * f && bx[1] < q[1] + q[3] && q[1] < bx[1] + bx[3]) {
                continue;
            }
            lb.push(bx);
            x.isi(kotak(bx[0], bx[1], bx[2], bx[3]), Cat(0xffffff, 0.85));
            x.teks(tx, p.x(g[0]) + 7.0 * f, p.y(g[1]) + 1.0 * f, 13.0, true, if q.t == "floor" { (a.warna)("floor") } else { NV }, Rata::Kiri);
        }
    }
    x.o.push(Op::Lepas);
    // bingkai & angka koordinat
    x.garis(vec![kotak(fr.x, fr.y, fr.w, fr.h)], 2.2, c(NV));
    x.garis(vec![kotak(fr.m * 0.35, fr.m * 0.35, w - fr.m * 0.7, h - fr.m * 0.7)], 1.0, c(NV));
    let tag = |x: &mut Kanvas, s: String, cx: f64, cy: f64, tegak: bool| {
        let (w, h) = (x.lebar(&s, 11.5, false) + 8.0 * f, 15.0 * f);
        let ke = |q: P2| if tegak { [cx + q[1], cy - q[0]] } else { [cx + q[0], cy + q[1]] };
        x.isi(kotak(-w / 2.0, -h / 2.0, w, h).into_iter().map(ke).collect(), Cat(0xffffff, 0.9));
        x.o.push(Op::Teks { s, p: ke([0.0, 0.5 * f]), sz: 11.5 * f, tebal: false, cat: c(NV), rata: Rata::Tengah, tegak, tengah: true, halo: None });
    };
    for &e in &ge {
        let q = p.x(e);
        if q < fr.x + 45.0 * f || q > fr.x + fr.w - 45.0 * f {
            continue;
        }
        x.garis(vec![vec![[q, fr.y], [q, fr.y + 7.0 * f]], vec![[q, fr.y + fr.h], [q, fr.y + fr.h - 7.0 * f]]], 1.4, c(NV));
        for y in [fr.y + 17.0 * f, fr.y + fr.h - 17.0 * f] {
            tag(&mut x, format!("{} E", ribu(js_round(e), ' ')), q, y, false);
        }
    }
    for &n in &gn {
        let q = p.y(n);
        if q < fr.y + 45.0 * f || q > fr.y + fr.h - 45.0 * f {
            continue;
        }
        x.garis(vec![vec![[fr.x, q], [fr.x + 7.0 * f, q]], vec![[fr.x + fr.w, q], [fr.x + fr.w - 7.0 * f, q]]], 1.4, c(NV));
        for y in [fr.x + 17.0 * f, fr.x + fr.w - 17.0 * f] {
            tag(&mut x, format!("{} N", ribu(js_round(n), ' ')), y, q, true);
        }
    }
    // blok judul
    let (px, py, pw, ph, pad, land) = (fr.px, fr.py, fr.pw, fr.ph, 12.0 * f, w > h);
    x.isi(kotak(px, py, pw, ph), c(0xffffff));
    x.garis(vec![kotak(px, py, pw, ph)], 2.2, c(NV));
    let sl = [5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 250.0, 500.0, 1000.0].into_iter().find(|q| q * k > (if land { pw } else { pw * 0.2125 }) * 0.3).unwrap_or(1000.0);
    let orient = |x: &mut Kanvas, x0: f64, y0: f64, w: f64| -> f64 {
        let y = x.kepala(t("ORIENTASI & SKALA"), x0, y0, w);
        let (cx, cy, r) = (x0 + w - pad - 26.0 * f, y + 44.0 * f, 24.0 * f);
        x.o.push(Op::Lingkar { c: [cx, cy], r, cat: c(NV), tebal: f });
        let panah = |s: f64| vec![[cx, cy - r + 3.0 * f], [cx + s * 8.0 * f, cy + 10.0 * f], [cx, cy + 4.0 * f], [cx, cy - r + 3.0 * f]];
        x.isi(panah(1.0), c(NV));
        x.isi(panah(-1.0), c(0xffffff));
        x.garis(vec![panah(-1.0)], 1.0, c(NV));
        x.teks(t("U"), cx, cy - r - 5.0 * f, 12.0, true, NV, Rata::Tengah);
        x.teks(t("SKALA"), x0 + pad, y + 20.0 * f, 8.5, false, GR, Rata::Kiri);
        x.teks(format!("1 : {}", nf(s)), x0 + pad, y + 41.0 * f, 18.0, true, NV, Rata::Kiri);
        let kertas = Kertas::SEMUA.iter().find(|q| q.0 == u.kertas).expect("kertas").1;
        x.teks(format!("{} {}", t("Kertas"), t(kertas)), x0 + pad, y + 56.0 * f, 9.0, false, GR, Rata::Kiri);
        let (sx, sy, bw) = (x0 + pad, y + 78.0 * f, sl * k);
        for i in 0..4 {
            let (p, q) = if i % 2 == 1 { (0xffffff, NV) } else { (NV, 0xffffff) };
            x.isi(kotak(sx + i as f64 * bw / 4.0, sy, bw / 4.0, 5.0 * f), c(p));
            x.isi(kotak(sx + i as f64 * bw / 4.0, sy + 5.0 * f, bw / 4.0, 5.0 * f), c(q));
        }
        x.garis(vec![kotak(sx, sy, bw, 10.0 * f)], 0.8, c(NV));
        for i in [0.0, 2.0, 4.0] {
            x.teks(js(sl * i / 4.0), sx + i * bw / 4.0, sy + 23.0 * f, 9.0, false, NV, Rata::Tengah);
        }
        x.teks("m", sx + bw + (js(sl).len() as f64 * 2.8 + 5.0) * f, sy + 23.0 * f, 9.0, false, GR, Rata::Kiri);
        sy + 34.0 * f
    };
    let legenda = |x: &mut Kanvas, x0: f64, y0: f64, w: f64| -> f64 {
        let mut y = x.kepala(t("LEGENDA"), x0, y0, w) + 8.0 * f;
        let mut lg = vec![
            ((a.warna)("crest"), "Crest (puncak lereng)", false),
            ((a.warna)("toe"), "Toe (kaki lereng)", false),
            ((a.warna)("road"), "Tepi jalan", false),
            ((a.warna)("floor"), "Lantai pit", false),
            (0x0b7285, "Garis potong topografi", false),
        ];
        if b.mode == Mode::Edit {
            lg.push(((a.warna)("old"), "Pit lama (tetap)", false));
        }
        if !b.fin.is_empty() {
            lg.push((0x868e96, "Batas pit final", true));
        }
        if !b.area.is_empty() && b.mode != Mode::Edit {
            lg.push(((a.warna)("ref"), "Bentuk awal", true));
        }
        let contoh = |y: f64| vec![vec![[x0 + pad, y + 6.0 * f], [x0 + pad + 34.0 * f, y + 6.0 * f]]];
        let nama = |x: &mut Kanvas, s: String, y: f64| x.teks(s, x0 + pad + 44.0 * f, y + 10.0 * f, 10.5, false, TX, Rata::Kiri);
        for (u, s, d) in lg {
            if d {
                x.putus(contoh(y), 2.6, c(u), [6.0, 4.0]);
            } else {
                x.garis(contoh(y), 2.6, c(u));
            }
            nama(x, t(s).into(), y);
            y += 17.0 * f;
        }
        if ci > 0.0 && ada_topo {
            x.garis(contoh(y), 1.3, c(0xa08a6a));
            nama(x, t("Kontur indeks (tiap {} m)").replace("{}", &js(ci * 5.0)), y);
            y += 17.0 * f;
            x.garis(contoh(y), 0.8, c(0xd6cbb8));
            nama(x, t("Kontur permukaan akhir ({} m)").replace("{}", &js(ci)), y);
            y += 17.0 * f;
        }
        let q = x0 + pad;
        x.garis(vec![vec![[q + 11.0 * f, y + 6.0 * f], [q + 23.0 * f, y + 6.0 * f]], vec![[q + 17.0 * f, y], [q + 17.0 * f, y + 12.0 * f]]], 1.1, c(NV));
        nama(x, t("Grid koordinat ({} m)").replace("{}", &nf(gs)), y);
        y += 17.0 * f;
        if !a.latar.is_empty() {
            for (i, u) in [0x5b7a3a, 0x899060, 0xb79a6a, 0x8aa0ad].into_iter().enumerate() {
                x.isi(kotak(q + i as f64 * 8.5 * f, y, 8.5 * f, 12.0 * f), c(u));
            }
            x.garis(vec![kotak(q, y, 34.0 * f, 12.0 * f)], 0.6, c(0x8a94a3));
            nama(x, t("Ortofoto").into(), y);
            y += 17.0 * f;
        }
        y += 4.0 * f;
        if let Some(g) = a.legenda {
            y = g(&mut x.o, a, q, y, f, w - 2.0 * pad);
        }
        y + 6.0 * f
    };
    let [ph_, pa, pb, pn] = b.prm;
    let mut baris = vec![
        (t("Tinggi bench"), format!("{} m", js(ph_))),
        (t("Sudut muka"), format!("{}°", js(pa))),
        (t("Berm"), t("{} m tiap {} bench").replacen("{}", &js(pb), 1).replacen("{}", &js(pn), 1)),
    ];
    if let Some((w, g)) = b.jalan {
        baris.push((t("Jalan"), format!("{} m · {} %", js(w), f1(g * 100.0))));
    }
    if b.n_ovr > 0 {
        baris.push((t("Parameter khusus"), t("{} rentang RL").replace("{}", &b.n_ovr.to_string())));
    }
    if let Some(r) = &b.pit {
        if r.hasil.zmin != 0.0 {
            baris.push((t("Lantai pit"), format!("RL {}", f1(r.hasil.zmin))));
        }
        if ada_topo {
            baris.push((t("Volume galian"), format!("{} m³", nf(r.vol.tot))));
        }
    }
    let param = |x: &mut Kanvas, x0: f64, y0: f64, w: f64| -> f64 {
        let mut y = x.kepala(t("PARAMETER DESAIN"), x0, y0, w) + 6.0 * f;
        for (a, b) in &baris {
            x.teks(*a, x0 + pad, y + 10.0 * f, 10.0, false, GR, Rata::Kiri);
            x.teks(b.as_str(), x0 + w - pad, y + 10.0 * f, 10.5, true, NV, Rata::Kanan);
            y += 16.0 * f;
        }
        y + 6.0 * f
    };
    let catatan = |x: &mut Kanvas, x0: f64, y0: f64, w: f64| {
        let mut y = x.kepala(t("CATATAN"), x0, y0, w) + 15.0 * f;
        y = x.bungkus(t("Koordinat dalam meter (sistem koordinat data)."), x0 + pad, y, w - 2.0 * pad, 9.0, false, GR);
        if !b.nama_topo.is_empty() {
            y = x.bungkus(&format!("{}: {}", t("Topografi"), b.nama_topo.join(", ")), x0 + pad, y, w - 2.0 * pad, 9.0, false, GR);
        }
        x.bungkus(t("Elevasi dalam meter RL."), x0 + pad, y, w - 2.0 * pad, 9.0, false, GR);
    };
    let judul = |x: &mut Kanvas, x0: f64, y0: f64, w: f64, h: f64| {
        let org = [u.perusahaan.trim(), &b.nama, "Pit Studio"].into_iter().find(|s| !s.is_empty()).unwrap_or_default().to_string();
        x.isi(kotak(x0, y0, w, 26.0 * f), c(NV));
        let mut o: Vec<char> = org.to_uppercase().chars().collect();
        while x.lebar(&o.iter().collect::<String>(), 11.5, true) > w - 2.0 * pad && o.len() > 4 {
            o.truncate(o.len() - 2);
        }
        x.teks(o.into_iter().collect::<String>(), x0 + pad, y0 + 17.5 * f, 11.5, true, 0xffffff, Rata::Kiri);
        let mut y = y0 + 26.0 * f + 20.0 * f;
        let jd = u.judul.trim();
        y = x.bungkus(if jd.is_empty() { t("Peta desain pit") } else { jd }, x0 + pad, y, w - 2.0 * pad, 15.0, true, NV);
        x.bungkus(u.subjudul.trim(), x0 + pad, y + 1.0 * f, w - 2.0 * pad, 10.0, false, GR);
        let (t0, cw) = (y0 + h - 86.0 * f, w / 3.0);
        x.datar(x0, t0, w, 1.0);
        for (i, (a, b)) in [("DIBUAT", &u.dibuat), ("DIPERIKSA", &u.diperiksa), ("DISETUJUI", &u.disetujui)].into_iter().enumerate() {
            let xi = x0 + i as f64 * cw;
            x.teks(t(a), xi + 6.0 * f, t0 + 11.0 * f, 7.5, false, GR, Rata::Kiri);
            x.teks(b.trim(), xi + 6.0 * f, t0 + 27.0 * f, 10.0, true, NV, Rata::Kiri);
            if i > 0 {
                x.tegak(xi, t0, t0 + 36.0 * f, 0.8);
            }
        }
        x.datar(x0, t0 + 36.0 * f, w, 0.8);
        let no = u.nomor.trim();
        for (i, (a, b)) in [("TANGGAL", u.tanggal.clone()), ("SKALA", format!("1 : {}", nf(s))), ("NO. GAMBAR", if no.is_empty() { "-".into() } else { no.to_string() })].into_iter().enumerate() {
            let xi = x0 + i as f64 * cw;
            x.teks(t(a), xi + 6.0 * f, t0 + 47.0 * f, 7.5, false, GR, Rata::Kiri);
            x.teks(b, xi + 6.0 * f, t0 + 62.0 * f, 10.0, true, NV, Rata::Kiri);
            if i > 0 {
                x.tegak(xi, t0 + 36.0 * f, t0 + 70.0 * f, 0.8);
            }
        }
        x.datar(x0, t0 + 70.0 * f, w, 0.8);
        x.teks(t("Dibuat dengan Pit Studio"), x0 + pad, t0 + 81.0 * f, 7.5, false, 0x98a2b3, Rata::Kiri);
        x.teks(t("Lembar 1 / 1"), x0 + w - pad, t0 + 81.0 * f, 7.5, false, 0x98a2b3, Rata::Kanan);
    };
    if land {
        let tbh = 196.0 * f;
        let mut y = orient(&mut x, px, py, pw);
        x.datar(px, y, pw, 1.0);
        y = legenda(&mut x, px, y, pw);
        x.datar(px, y, pw, 1.0);
        y = param(&mut x, px, y, pw);
        x.datar(px, y, pw, 1.0);
        let tb = py + ph - tbh;
        if y + 60.0 * f < tb {
            catatan(&mut x, px, y, pw);
        }
        x.datar(px, tb, pw, 2.2);
        judul(&mut x, px, tb, pw, tbh);
    } else {
        // potret: panel mendatar di bawah, empat kolom
        let cw = pw / 4.0;
        judul(&mut x, px, py, cw * 1.25, ph);
        legenda(&mut x, px + cw * 1.25, py, cw * 1.05);
        let y2 = param(&mut x, px + cw * 2.3, py, cw * 0.85);
        x.datar(px + cw * 2.3, y2, cw * 0.85, 1.0);
        catatan(&mut x, px + cw * 2.3, y2, cw * 0.85);
        orient(&mut x, px + cw * 3.15, py, cw * 0.85);
        for q in [1.25, 2.3, 3.15] {
            x.tegak(px + cw * q, py, py + ph, 1.0);
        }
    }
    x.garis(vec![kotak(px, py, pw, ph)], 2.2, c(NV));
    x.o
}
