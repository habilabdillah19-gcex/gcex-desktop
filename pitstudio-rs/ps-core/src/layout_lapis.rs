//! Lapisan modul lain di Layout peta: raster + legenda Rainbow Contour (a93 `lyLegExtra` / `rbLegendCv`) dan catchment (a97 `ctPeta` /
//! `ctLegPeta`, label poligon a98 `cpPetaLab`). Raster digambar sesudah lembar ([`crate::layout::gambar`]), legendanya di blok judul.
use crate::catchment::{self, Jenis, PAL};
use crate::catchment_poligon::{Poligon, cincin, titik_label};
use crate::layout::{Alat, Cat, Op, Peta, Rata};
use crate::rainbow;
use std::sync::Arc;

const TX: u32 = 0x14203a;
const TEPI: Cat = Cat(0x8a94a3, 1.0);

/// `toLocaleString('id-ID')` dengan `d` desimal tetap
pub fn angka(v: f64, d: usize) -> String {
    let s = crate::js::to_fixed(v.abs(), d);
    let (a, b) = s.split_once('.').unwrap_or((&s, ""));
    let mut o = String::new();
    if v < 0.0 && s.bytes().any(|c| (b'1'..=b'9').contains(&c)) {
        o.push('-');
    }
    for (i, ch) in a.chars().enumerate() {
        if i > 0 && (a.len() - i) % 3 == 0 {
            o.push('.');
        }
        o.push(ch);
    }
    if !b.is_empty() {
        o.push(',');
        o.push_str(b);
    }
    o
}
fn kotak(x: f64, y: f64, w: f64, h: f64) -> Vec<[f64; 2]> {
    vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]]
}
fn klip(p: &Peta) -> Op {
    Op::Klip([p.fr.x, p.fr.y, p.fr.w, p.fr.h])
}
/// garis bingkai tertimpa raster → digambar ulang
fn bingkai_ulang(o: &mut Vec<Op>, p: &Peta, f: f64) {
    o.push(Op::Lepas);
    o.push(Op::Garis { jalur: vec![kotak(p.fr.x, p.fr.y, p.fr.w, p.fr.h)], cat: Cat(0x1b2a4e, 1.0), tebal: 2.2 * f, putus: Vec::new() });
}
fn raster(p: &Peta, [x0, y0, x1, y1]: [f64; 4], nx: usize, ny: usize, rgba: Arc<Vec<u8>>, alfa: f64) -> Op {
    let m = [(x1 - x0) * p.k / nx as f64, 0.0, 0.0, (y1 - y0) * p.k / ny as f64, p.x(x0), p.y(y1)];
    Op::Raster { m, nx, ny, rgba, alfa }
}
struct Tulis<'a, 'b> {
    o: &'a mut Vec<Op>,
    f: f64,
    a: &'a Alat<'b>,
}
impl Tulis<'_, '_> {
    #[allow(clippy::too_many_arguments)]
    fn t(&mut self, s: &str, x: f64, y: f64, sz: f64, tebal: bool, u: u32, rata: Rata, tengah: bool) {
        self.o.push(Op::Teks { s: s.into(), p: [x, y], sz: sz * self.f, tebal, cat: Cat(u, 1.0), rata, tegak: false, tengah, halo: None });
    }
    fn garis(&mut self, a: [f64; 2], b: [f64; 2], cat: Cat, w: f64) {
        self.o.push(Op::Garis { jalur: vec![vec![a, b]], cat, tebal: w * self.f, putus: Vec::new() });
    }
}

/// gambar RGBA selisih per sel (sel kosong tembus pandang)
pub fn gambar_rainbow(r: &rainbow::Hasil, step: f64) -> Arc<Vec<u8>> {
    let mut v = Vec::with_capacity(r.d.len() * 4);
    for q in 0..r.d.len() {
        v.extend(r.warna_sel(q, step).map_or([0; 4], |c| [c[0], c[1], c[2], 255]));
    }
    Arc::new(v)
}
pub fn rainbow_peta(o: &mut Vec<Op>, p: &Peta, f: f64, r: &rainbow::Hasil, gambar: Arc<Vec<u8>>, op: f64) {
    o.push(klip(p));
    o.push(raster(p, [r.x0, r.y0, r.x1, r.y1], r.nx, r.ny, gambar, op.min(0.75)));
    bingkai_ulang(o, p, f);
}

pub struct LegRainbow<'a> {
    pub r: &'a rainbow::Hasil,
    pub step: f64,
    pub nama: [&'a str; 2],
}
/// lebar × tinggi kartu legenda Rainbow (`RBLG`)
pub const RBLG: [f64; 2] = [158.0, 236.0];

/// `rbLegendCv`: judul, bilah warna bertingkat, angka batas kelas (±7), nama kedua permukaan
pub fn rainbow_kartu(o: &mut Vec<Op>, a: &Alat, l: &LegRainbow, x: f64, y: f64, f: f64) {
    let (r, t) = (l.r, a.tr);
    let cus = !r.br.is_empty();
    let n = r.k1 - r.k0 + 1;
    let (bx, by, bw, bh) = (x + 14.0 * f, y + 50.0 * f, 16.0 * f, 128.0 * f);
    let ch = bh / n as f64;
    let mut w = Tulis { o, f, a };
    let k = Rata::Kiri;
    w.t("Rainbow Contour", x + 14.0 * f, y + 21.0 * f, 11.5, true, TX, k, false);
    w.t((w.a.tr)("selisih elevasi A − B (m)"), x + 14.0 * f, y + 35.0 * f, 8.6, false, 0x6b7480, k, false);
    for q in 0..n {
        let c = r.kelas.iter().find(|c| c.k == r.k1 - q).map_or_else(|| rainbow::warna_pelangi(if n > 1 { (n - 1 - q) as f64 / (n - 1) as f64 } else { 0.5 }), |c| c.rgb);
        w.o.push(Op::Isi { jalur: vec![kotak(bx, by + q as f64 * ch, bw, ch + 0.6)], cat: Cat(u32::from_be_bytes([0, c[0], c[1], c[2]]), 1.0) });
    }
    w.o.push(Op::Garis { jalur: vec![kotak(bx, by, bw, bh)], cat: TEPI, tebal: 0.6 * f, putus: Vec::new() });
    // angka di batas kelas, selalu termasuk ujung atas & bawah (dan nol bila ada)
    let e_lo = |c: i64| match (cus, c) {
        (true, c) if c <= 0 => f64::NEG_INFINITY,
        (true, c) => r.br.get(c as usize - 1).copied().unwrap_or(f64::INFINITY),
        _ => (r.k0 + c) as f64 * l.step,
    };
    let sp = ((n as f64 / if cus { 12.0 } else { 6.0 }).ceil() as i64).max(1);
    let mut tt = vec![0, n];
    let mut q = 0;
    while q <= n {
        if (n - q) as f64 >= sp as f64 * 0.6 && !tt.contains(&q) {
            tt.push(q);
        }
        q += sp;
    }
    if !cus && r.k0 < 0 && r.k1 >= 0 && !tt.contains(&(r.k1 + 1)) {
        tt.push(r.k1 + 1);
    }
    let bulat = |q: &i64| !e_lo(n - q).is_finite() || e_lo(n - q).fract() == 0.0;
    let dg = if cus { if tt.iter().all(bulat) { 0 } else { 2 } } else if l.step < 1.0 { 2 } else { 0 };
    for q in tt {
        let (v, yy) = (e_lo(n - q), by + q as f64 * ch);
        if v.is_finite() {
            w.garis([bx + bw, yy], [bx + bw + 4.0 * f, yy], TEPI, 0.6);
            w.t(&format!("{}{}", if v > 0.0 { "+" } else { "" }, angka(v, dg)), bx + bw + 8.0 * f, yy, 9.0, false, TX, k, true);
        }
    }
    for (i, nm) in l.nama.iter().enumerate() {
        let nm = nm.split_once(" · ").filter(|p| [t("Topografi"), t("Desain")].contains(&p.0)).map_or(*nm, |p| p.1);
        let s = if nm.chars().count() > 30 { nm.chars().take(29).chain(['…']).collect() } else { nm.to_string() };
        w.t(&format!("{}  {s}", ["A", "B"][i]), x + 14.0 * f, by + bh + (20.0 + 12.0 * i as f64) * f, 8.0, false, 0x6b7480, k, false);
    }
    w.t(t("+ A di atas B   − A di bawah B"), x + 14.0 * f, by + bh + 46.0 * f, 7.4, false, 0x9aa3af, k, false);
}

/// *Ekspor PNG* Rainbow (`rbPng`): (lebar, tinggi, perintah). Raster dipotong ke kotak data + tepi 8 %, dengan judul, kaki, dan legenda.
pub fn rainbow_lembar(a: &Alat, l: &LegRainbow, gambar: &[u8]) -> (f64, f64, Vec<Op>) {
    let r = l.r;
    let mg = ((r.bb[2] - r.bb[0]).max(r.bb[3] - r.bb[1]) as f64 * 0.08).ceil() as i64 + 2;
    let (a0, b0) = ((r.bb[0] - mg).max(0) as usize, (r.bb[1] - mg).max(0) as usize);
    let (a1, b1) = (r.nx.min((r.bb[2] + 1 + mg) as usize), r.ny.min((r.bb[3] + 1 + mg) as usize));
    let (sw, sh) = (a1 - a0, b1 - b0);
    let k = (1400.0 / sw as f64).ceil().max(1.0);
    let (m, lf) = (44.0, 1.7);
    let (w, h) = (sw as f64 * k, sh as f64 * k);
    let (lw, th) = (w + 2.0 * m + RBLG[0] * lf + 30.0, h.max((RBLG[1] * lf).floor()) + 2.0 * m + 34.0);
    let (lw, th) = (lw.floor(), th.floor());
    let mut o = vec![Op::Isi { jalur: vec![kotak(0.0, 0.0, lw, th)], cat: Cat(0xffffff, 1.0) }];
    let mut t = Tulis { o: &mut o, f: 1.0, a };
    t.t(&format!("Rainbow Contour — {} − {}", l.nama[0], l.nama[1]), m, 32.0, 22.0, true, TX, Rata::Kiri, false);
    let potong: Vec<u8> = if gambar.is_empty() { Vec::new() } else { (b0..b1).flat_map(|j| &gambar[(j * r.nx + a0) * 4..(j * r.nx + a1) * 4]).copied().collect() };
    t.o.push(Op::Raster { m: [k, 0.0, 0.0, k, m, m + 10.0], nx: sw, ny: sh, rgba: Arc::new(potong), alfa: 1.0 });
    t.o.push(Op::Garis { jalur: vec![kotak(m, m + 10.0, w, h)], cat: Cat(0x1b2a4e, 1.0), tebal: 1.0, putus: Vec::new() });
    let c = r.cell;
    let e = |i: usize| angka(r.x0 + i as f64 * c, 0);
    let n = |j: usize| angka(r.y1 - j as f64 * c, 0);
    let mut kaki = (a.tr)("E {} – {} · N {} – {} · sel {} m · positif = A di atas B · volume +{} / {} m³").to_string();
    for v in [e(a0), e(a1), n(b1), n(b0), format!("{c}"), angka(r.vp, 0), angka(r.vn, 0)] {
        kaki = kaki.replacen("{}", &v, 1);
    }
    t.t(&kaki, m, m + 10.0 + h + 24.0, 14.0, false, TX, Rata::Kiri, false);
    // kartu legenda
    let (x, y) = (m + w + 20.0, m + 10.0);
    let kartu = vec![kotak(x, y, RBLG[0] * lf, RBLG[1] * lf)];
    o.push(Op::Isi { jalur: kartu.clone(), cat: Cat(0xffffff, 0.94) });
    o.push(Op::Garis { jalur: kartu, cat: Cat(0xc5ccd6, 1.0), tebal: 0.8 * lf, putus: Vec::new() });
    rainbow_kartu(&mut o, a, l, x, y, lf);
    (lw, th, o)
}

/// gambar RGBA catchment per sel; sel di batas dua catchment digelapkan (`ctCalc` kanvas)
pub fn gambar_catchment(r: &catchment::Hasil) -> Arc<Vec<u8>> {
    let mut v = Vec::with_capacity(r.lb.len() * 4);
    for (q, &l) in r.lb.iter().enumerate() {
        let (i, j) = (q % r.nx, q / r.nx);
        let lain = |ada: bool, q: usize| ada && r.lb[q] != l && r.lb[q] >= 0;
        let batas = lain(i + 1 < r.nx, q + 1) || lain(j + 1 < r.ny, q + r.nx);
        v.extend(usize::try_from(l).ok().and_then(|l| r.c.get(l)).map_or([0; 4], |c| {
            let u = PAL[c.warna % PAL.len()];
            let g = |s: u32| ((u >> s & 255) as f64 * if batas { 0.45 } else { 1.0 }).round() as u8;
            [g(16), g(8), g(0), if batas { 255 } else { 200 }]
        }));
    }
    Arc::new(v)
}
/// raster, alur air (tebal menurut luas hulu), titik keluaran, dan label poligon bila ada
#[allow(clippy::too_many_arguments)]
pub fn catchment_peta(o: &mut Vec<Op>, a: &Alat, p: &Peta, f: f64, r: &catchment::Hasil, gambar: Arc<Vec<u8>>, op: f64, pg: Option<&Poligon>, label: bool) {
    let putih = Cat(0xffffff, 1.0);
    o.push(klip(p));
    let op = op.min(0.6);
    if let Some(g) = pg {
        // isian mengikuti poligon (`cpRaster`), digambar sebagai vektor
        let ke = |v: &usize| [p.x(g.v[*v][0]), p.y(g.v[*v][1])];
        for (l, c) in r.c.iter().enumerate() {
            let jalur: Vec<_> = cincin(g, l as i32).iter().map(|q| q.iter().chain(q.first()).map(ke).collect()).collect();
            o.push(Op::Isi { jalur, cat: Cat(PAL[c.warna % PAL.len()], 0.78 * op) });
        }
        let jalur = g.a.iter().filter(|a| a.l >= 0 || a.r >= 0).map(|a| a.v.iter().map(ke).collect()).collect();
        o.push(Op::Garis { jalur, cat: Cat(0x1b2a4e, op), tebal: 0.55 * r.cell * p.k, putus: Vec::new() });
    } else {
        o.push(raster(p, [r.x0, r.y0, r.x1, r.y1], r.nx, r.ny, gambar, op));
    }
    let amax = r.lines.iter().fold(1.0f64, |m, l| m.max(l.a));
    for l in &r.lines {
        let q = l.a / amax;
        let (u, w) = if q >= 0.35 { (0x0b3d91, 2.6) } else if q >= 0.08 { (0x1c7ed6, 1.8) } else { (0x4dabf7, 1.1) };
        o.push(Op::Garis { jalur: vec![l.p.iter().map(|q| [p.x(q[0]), p.y(q[1])]).collect()], cat: Cat(u, 1.0), tebal: w * f, putus: Vec::new() });
    }
    for c in &r.c {
        let (m, rr) = ([p.x(c.xy[0]), p.y(c.xy[1])], 4.0 * f);
        o.push(Op::Cakram { c: m, r: rr, cat: Cat(if c.k == Jenis::Titik { 0xe03131 } else { 0x0b3d91 }, 1.0) });
        o.push(Op::Lingkar { c: m, r: rr, cat: putih, tebal: f });
    }
    if let Some(g) = pg.filter(|_| label) {
        let halo = Some((Cat(0xffffff, 0.88), 3.2 * f));
        let mut b: Vec<[f64; 4]> = Vec::new();
        for (l, c) in r.c.iter().enumerate() {
            let q = titik_label(g, l, c.xy);
            let (px, py) = (p.x(q[0]), p.y(q[1]));
            let hw = (a.lebar)(&c.nm, 10.0 * f, true).max(34.0 * f) / 2.0 + 2.0 * f;
            let bx = [px - hw, py - 10.0 * f, px + hw, py + 14.0 * f];
            if b.iter().any(|q| bx[0] < q[2] && bx[2] > q[0] && bx[1] < q[3] && bx[3] > q[1]) {
                continue;
            }
            b.push(bx);
            for (s, dy, sz, u) in [(c.nm.clone(), 0.0, 10.0, 0x1b2a4e), (format!("{} ha", angka(c.area / 1e4, 2)), 11.0, 9.5, PAL[c.warna % PAL.len()])] {
                o.push(Op::Teks { s, p: [px, py + dy * f], sz: sz * f, tebal: true, cat: Cat(u, 1.0), rata: Rata::Tengah, tegak: false, tengah: false, halo });
            }
        }
    }
    bingkai_ulang(o, p, f);
}
fn catchment_legenda(o: &mut Vec<Op>, a: &Alat, r: &catchment::Hasil, x0: f64, mut y: f64, f: f64, w: f64) -> f64 {
    let t = a.tr;
    let mut k = Tulis { o, f, a };
    let (kiri, kanan) = (Rata::Kiri, Rata::Kanan);
    k.garis([x0, y + 6.0 * f], [x0 + 34.0 * f, y + 6.0 * f], Cat(0x1c7ed6, 1.0), 2.0);
    k.t(t("Alur air"), x0 + 44.0 * f, y + 10.0 * f, 10.5, false, 0x2b3445, kiri, false);
    y += 19.0 * f;
    k.t(t("Catchment area"), x0, y + 8.0 * f, 10.0, true, 0x1b2a4e, kiri, false);
    k.t("ha", x0 + w, y + 8.0 * f, 8.5, false, 0x5b6478, kiri, false);
    y += 14.0 * f;
    for c in r.c.iter().take(8) {
        let q = kotak(x0, y, 22.0 * f, 11.0 * f);
        k.o.push(Op::Isi { jalur: vec![q.clone()], cat: Cat(PAL[c.warna % PAL.len()], 0.75) });
        k.o.push(Op::Garis { jalur: vec![q], cat: TEPI, tebal: 0.6 * f, putus: Vec::new() });
        let mut nm: Vec<char> = c.nm.chars().collect();
        while (a.lebar)(&nm.iter().collect::<String>(), 9.5 * f, false) > w - 80.0 * f && nm.len() > 6 {
            nm.truncate(nm.len() - 2);
        }
        k.t(&nm.into_iter().collect::<String>(), x0 + 30.0 * f, y + 9.0 * f, 9.5, false, 0x2b3445, kiri, false);
        k.t(&angka(c.area / 1e4, 2), x0 + w, y + 9.0 * f, 9.5, true, 0x1b2a4e, kanan, false);
        y += 15.0 * f;
    }
    if r.c.len() > 8 {
        k.t(&t("+ {} catchment lain").replace("{}", &(r.c.len() - 8).to_string()), x0 + 30.0 * f, y + 9.0 * f, 9.0, false, 0x5b6478, kiri, false);
        y += 15.0 * f;
    }
    y + 4.0 * f
}

/// legenda tambahan di blok judul: Rainbow lalu catchment
#[allow(clippy::too_many_arguments)]
pub fn legenda(o: &mut Vec<Op>, a: &Alat, rb: Option<&LegRainbow>, ct: Option<&catchment::Hasil>, x: f64, mut y: f64, f: f64, w: f64) -> f64 {
    if let Some(l) = rb {
        rainbow_kartu(o, a, l, x - 14.0 * f, y - 6.0 * f, f * 0.92);
        y += (RBLG[1] - 14.0) * f * 0.92;
    }
    match ct {
        Some(r) => catchment_legenda(o, a, r, x, y, f, w),
        None => y,
    }
}
