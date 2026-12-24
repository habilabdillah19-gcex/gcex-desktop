//! Mesh tahap 2: ortofoto (tekstur), bidang struktur, fitur pemetaan, titik pick-up, arsip GIS.
//! Port dari orBuild, stDraw, fmDraw (+ fmVeinAdd), fmpDraw dan bangun() GIS versi HTML.

use crate::lapangan::{fmk, hex_rgb, BerkasTitik, Fitur, Ortofoto, Pemetaan, Struktur, TabelGis, FMPAL};
use crate::medan::Drape;
use crate::scene::{bola, rgb, tabung, MeshCpu, Topologi, Vertex};
use crate::tin::Tin;
use anyhow::{anyhow, bail, Result};
use base64::Engine;

/// Label teks yang digambar di atas viewport (selalu di depan, seperti sprite depthTest:false).
#[derive(Clone, Debug)]
pub struct Label {
    pub pos: [f32; 3],
    pub teks: String,
    pub warna: [u8; 3],
}

/// Gambar RGBA beserta rantai mipmap.
pub struct Gambar {
    pub mips: Vec<(u32, u32, Vec<u8>)>,
}

#[derive(Default)]
pub struct HasilLap {
    pub mesh: Vec<MeshCpu>,
    pub label: Vec<Label>,
    pub info: String,
    pub gambar: Option<Gambar>,
}

fn rel(p: [f64; 3], o: [f64; 3]) -> [f32; 3] {
    [(p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32]
}

fn rgba(c: [u8; 3], a: f32) -> [f32; 4] {
    let c = rgb(c);
    [c[0], c[1], c[2], a]
}

fn kumulatif(p: &[[f64; 3]]) -> Vec<f64> {
    let mut c = vec![0.0];
    for k in 1..p.len() {
        let d = ((p[k][0] - p[k - 1][0]).powi(2) + (p[k][1] - p[k - 1][1]).powi(2) + (p[k][2] - p[k - 1][2]).powi(2)).sqrt();
        c.push(c[k - 1] + d);
    }
    c
}

/// titik pada jarak d di sepanjang lintasan (`pathAt`)
fn titik_di(p: &[[f64; 3]], cum: &[f64], d: f64) -> [f64; 3] {
    if d <= 0.0 {
        return p[0];
    }
    for k in 1..p.len() {
        if d <= cum[k] || k == p.len() - 1 {
            let l = cum[k] - cum[k - 1];
            let l = if l == 0.0 { 1.0 } else { l };
            let t = ((d - cum[k - 1]) / l).clamp(0.0, 1.0);
            let (a, b) = (p[k - 1], p[k]);
            return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
        }
    }
    p[p.len() - 1]
}

fn dalam_poligon<P: AsRef<[f64]>>(ring: &[P], x: f64, y: f64) -> bool {
    let mut c = false;
    let n = ring.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (ring[i].as_ref(), ring[j].as_ref());
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// triangulasi poligon 2D (cincin luar + lubang) → indeks ke gabungan titik
pub fn earcut2(luar: &[[f64; 2]], lubang: &[Vec<[f64; 2]>]) -> Vec<usize> {
    let (x0, y0) = luar.first().map(|p| (p[0], p[1])).unwrap_or((0.0, 0.0));
    let mut data: Vec<f64> = luar.iter().flat_map(|p| [p[0] - x0, p[1] - y0]).collect();
    let mut idx = Vec::new();
    for h in lubang {
        idx.push(data.len() / 2);
        data.extend(h.iter().flat_map(|p| [p[0] - x0, p[1] - y0]));
    }
    earcutr::earcut(&data, &idx, 2).unwrap_or_default()
}

fn tutup<T: Clone>(mut v: Vec<T>) -> Vec<T> {
    if let Some(a) = v.first().cloned() {
        v.push(a);
    }
    v
}

// ------------------------------------------------------------------ ortofoto
pub fn dekode_orto(o: &Ortofoto, maks: u32) -> Result<Gambar> {
    dekode_data(&o.src, maks)
}

/// Data URL gambar → mipmap RGBA (≤ `maks` px).
pub fn dekode_data(src: &str, maks: u32) -> Result<Gambar> {
    let b64 = src.split_once("base64,").map(|x| x.1).ok_or_else(|| anyhow!("sumber gambar ortofoto bukan data URL base64"))?;
    let byte = base64::engine::general_purpose::STANDARD.decode(b64.trim())?;
    let mut img = image::load_from_memory(&byte)?.to_rgba8();
    if img.width().max(img.height()) > maks {
        let k = maks as f64 / img.width().max(img.height()) as f64;
        img = image::imageops::resize(&img, ((img.width() as f64 * k).round() as u32).max(1), ((img.height() as f64 * k).round() as u32).max(1), image::imageops::FilterType::Triangle);
    }
    Ok(gambar_dari(img))
}

/// Citra RGBA → rantai mipmap
pub fn gambar_dari(mut img: image::RgbaImage) -> Gambar {
    let mut mips = Vec::new();
    loop {
        let (w, h) = img.dimensions();
        let lanjut = w > 1 || h > 1;
        let berikut = lanjut.then(|| image::imageops::resize(&img, (w / 2).max(1), (h / 2).max(1), image::imageops::FilterType::Triangle));
        mips.push((w, h, img.into_raw()));
        match berikut {
            Some(b) => img = b,
            None => break,
        }
    }
    Gambar { mips }
}

/// Ortofoto di-drape ke TIN permukaan target (segitiga yang seluruhnya di dalam citra) atau datar di RL.
pub fn mesh_orto(o: &Ortofoto, target: Option<(&str, &Tin)>, origin: [f64; 3]) -> Result<(MeshCpu, String)> {
    if o.w == 0 || o.h == 0 {
        bail!("ukuran ortofoto tidak diketahui");
    }
    let mut m = MeshCpu::baru(Topologi::Segitiga, o.op < 0.999 || o.alpha);
    m.bias = true;
    m.datar = !o.shade;
    let info;
    if let Some((nm, t)) = target {
        let n = t.x.len();
        let mut dalam = vec![false; n];
        for i in 0..n {
            let uv = o.uv(t.x[i], t.y[i]);
            dalam[i] = (-0.002..=1.002).contains(&uv[0]) && (-0.002..=1.002).contains(&uv[1]);
            m.uv.push([uv[0] as f32, uv[1] as f32]);
            m.v.push(Vertex { pos: rel([t.x[i], t.y[i], t.z[i]], origin), col: [1.0, 1.0, 1.0, o.op] });
        }
        m.i = t.t.chunks_exact(3).filter(|s| s.iter().all(|&k| dalam[k as usize])).flatten().copied().collect();
        if m.i.is_empty() {
            bail!("tidak bertampalan dengan {nm}");
        }
        info = format!("drape di {nm} · {} segitiga", crate::fmt_ribu(m.i.len() / 3));
    } else {
        let z = if o.rl.is_finite() { o.rl } else { origin[2].round() };
        for (k, q) in o.sudut().iter().enumerate() {
            m.v.push(Vertex { pos: rel([q[0], q[1], z], origin), col: [1.0, 1.0, 1.0, o.op] });
            m.uv.push([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][k]);
        }
        m.i = vec![0, 2, 1, 0, 3, 2];
        info = format!("datar di RL {z}");
    }
    m.hitung_batas();
    Ok((m, info))
}

/// Penampang geofisika tegak (`bangunV`): bidang bertekstur di sepanjang garis, dua sisi, tanpa bayangan.
pub fn mesh_geov(v: &crate::georef::GeoV, origin: [f64; 3]) -> MeshCpu {
    let mut m = MeshCpu::baru(Topologi::Segitiga, true);
    m.datar = true;
    for (k, q) in v.sudut().iter().enumerate() {
        m.v.push(Vertex { pos: rel(*q, origin), col: [1.0, 1.0, 1.0, v.op as f32] });
        m.uv.push([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][k]);
    }
    m.i = vec![0, 2, 1, 0, 3, 2];
    m.hitung_batas();
    m
}

// ------------------------------------------------------------------ struktur
pub fn mesh_struktur(s: &Struktur, origin: [f64; 3], lab: bool) -> HasilLap {
    let mut h = HasilLap::default();
    let mut bid = MeshCpu::baru(Topologi::Segitiga, true);
    bid.datar = true;
    let c = rgba(s.col, if s.usulan { 0.12 } else { 0.24 });
    let atas;
    if let Some((v, t)) = &s.mesh {
        bid.v = v.chunks_exact(3).map(|p| Vertex { pos: rel([p[0], p[1], p[2]], origin), col: c }).collect();
        let n = bid.v.len() as u32;
        bid.i = t.chunks_exact(3).filter(|q| q.iter().all(|&x| x < n)).flatten().copied().collect();
        atas = [s.e, s.n, s.z];
    } else {
        let q = s.quad();
        bid.v = q.iter().map(|p| Vertex { pos: rel(*p, origin), col: c }).collect();
        bid.i = vec![0, 1, 2, 0, 2, 3];
        let mut g = MeshCpu::baru(Topologi::Garis, false);
        g.v = q.iter().map(|p| Vertex { pos: rel(*p, origin), col: rgba(s.col, 1.0) }).collect();
        g.i = vec![0, 1, 1, 2, 2, 3, 3, 0];
        g.hitung_batas();
        h.mesh.push(g);
        atas = q.into_iter().fold(q[0], |a, p| if p[2] > a[2] { p } else { a });
    }
    bid.hitung_batas();
    h.mesh.push(bid);
    let mut p = rel(atas, origin);
    p[2] += 2.0;
    if lab {
        h.label.push(Label { pos: p, teks: format!("{}{}{}", if s.usulan { "? " } else { "" }, s.nm, if s.warn { " (!)" } else { "" }), warna: s.col });
    }
    h.info = format!("strike {:.0}° / dip {:.0}° · {:.0} × {:.0} m{}", s.strike, s.dip, s.l, s.h, if s.usulan { " · usulan" } else { "" });
    h
}

// ------------------------------------------------------------------ pemetaan
/// pengaturan tampilan pemetaan (panel "Ukuran & perbesar", "Bentuk vein 3D", "Warna kadar channel & grab", label)
#[derive(Debug, Clone, PartialEq)]
pub struct GayaFm {
    /// `fmlab`, `fmsid`, `fmgrd`, `fmdrp`
    pub lab: bool,
    pub sid: bool,
    pub grd: bool,
    pub drp: bool,
    /// `fmchw` (cm), `fmlnw` (m), `fmsk` (×)
    pub chw: f64,
    pub lnw: f64,
    pub sk: f64,
    /// `fmvm` "urat" / "tube", `fmvnw`, `fmvdep`, `fmvdip`, `fmvamp` (%)
    pub vm: String,
    pub vnw: f64,
    pub vdep: f64,
    pub vdip: f64,
    pub vamp: f64,
    /// `fmgel` (kosong = Au otomatis), `fmgcl` (1–6 batas), `fmgm` gradasi
    pub gel: String,
    pub gcl: Vec<f64>,
    pub grad: bool,
}

impl Default for GayaFm {
    fn default() -> Self {
        GayaFm { lab: true, sid: false, grd: true, drp: true, chw: 30.0, lnw: 0.15, sk: 1.0, vm: "urat".into(), vnw: 1.0, vdep: 15.0, vdip: 80.0, vamp: 30.0, gel: String::new(), gcl: crate::lapangan::KELAS_KADAR.to_vec(), grad: false }
    }
}

impl std::hash::Hash for GayaFm {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        format!("{self:?}").hash(h);
    }
}

/// `FMGPAL`
const FMGPAL: [&str; 7] = ["#5c6bc0", "#26a69a", "#ffd54f", "#ff9800", "#e53935", "#c2185b", "#6a1b9a"];

impl GayaFm {
    /// `fmGcls`: "0.4; 0.5; 1; 3" → batas terurut (1–6 angka), selain itu bawaan
    pub fn kelas_dari(t: &str) -> Vec<f64> {
        let mut c: Vec<f64> = regex::Regex::new(r"[;\s]+").unwrap().split(t).map(|x| crate::pemetaan::parse_float(&x.replace(',', "."))).filter(|x| x.is_finite()).collect();
        c.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if (1..=6).contains(&c.len()) { c } else { crate::lapangan::KELAS_KADAR.to_vec() }
    }
    /// `fmGK`: unsur pilihan bila ada di daftar, selain itu Au
    pub fn kunci<'a>(&self, pm: &'a Pemetaan) -> Option<&'a str> {
        let v = self.gel.trim().to_lowercase();
        if !v.is_empty() {
            if let Some(k) = pm.unsur.iter().find(|x| x.to_lowercase() == v) {
                return Some(k.as_str());
            }
        }
        pm.kunci_au()
    }
    /// `fmGpal`
    pub fn palet(&self) -> Vec<[u8; 3]> {
        let n = self.gcl.len() + 1;
        if n == 5 {
            return crate::lapangan::PTC.iter().map(|h| hex_rgb(h).unwrap_or([128; 3])).collect();
        }
        let m: &[usize] = match n {
            2 => &[0, 4],
            3 => &[0, 2, 4],
            4 => &[0, 2, 3, 4],
            6 => &[0, 1, 2, 3, 4, 5],
            _ => &[0, 1, 2, 3, 4, 5, 6],
        };
        m.iter().map(|&i| hex_rgb(FMGPAL[i]).unwrap_or([128; 3])).collect()
    }
    /// `fmGhex`
    pub fn warna(&self, v: f64) -> Option<[u8; 3]> {
        if !v.is_finite() {
            return None;
        }
        if self.grad {
            let lo = { let x = self.gcl[0] / 4.0; if x == 0.0 || !x.is_finite() { 0.1 } else { x } };
            let hi = { let x = *self.gcl.last().unwrap(); if x == 0.0 { 3.0 } else { x } };
            let c = crate::warna::col_r64(v.max(1e-4), lo, hi);
            // THREE `getHex`: 255*r<<16 (dipotong, bukan dibulatkan)
            return Some(c.map(|x| (x * 255.0) as u8));
        }
        let i = self.gcl.iter().filter(|&&c| v >= c).count();
        self.palet().get(i).copied()
    }
}

/// `fmRad`
fn jari_fitur(f: &Fitur, g: &GayaFm) -> f64 {
    let pos = |x: f64, d: f64| if x > 0.0 { x } else { d };
    let k = pos(g.sk, 1.0);
    match f.k.as_str() {
        "ch" => (if f.attr_n("lebar") > 0.0 { f.attr_n("lebar") } else { pos(g.chw, 30.0) }) / 200.0 * k,
        "vein" => (if f.attr_n("tebal") > 0.0 { f.attr_n("tebal") } else { pos(g.vnw, 1.0) }) / 2.0 * k,
        _ => pos(g.lnw, 0.15) / 2.0 * k,
    }
}

/// `fmDrpLine`: sisip titik tiap ±1 m, RL dari permukaan (+0,1 m)
fn drape_garis(p: &[[f64; 3]], tertutup: bool, d: &Drape) -> Vec<[f64; 3]> {
    let n = p.len();
    let m = if tertutup { n } else { n - 1 };
    let mut o = Vec::new();
    for i in 0..m {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let k = (l.ceil() as usize).max(1);
        for j in 0..k {
            let t = j as f64 / k as f64;
            let (e, nn) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
            let z = d.z_permukaan(e, nn);
            o.push([e, nn, if z.is_finite() { z + 0.1 } else { a[2] + (b[2] - a[2]) * t }]);
        }
    }
    let e = if tertutup { p[0] } else { p[n - 1] };
    let z = d.z_permukaan(e[0], e[1]);
    o.push([e[0], e[1], if z.is_finite() { z + 0.1 } else { e[2] }]);
    o
}

fn fmt_kadar(v: f64) -> String {
    let s = if v >= 100.0 {
        format!("{}", v.round())
    } else if v >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    };
    s.replace('.', ",")
}

fn gelapkan(c: [u8; 3]) -> [u8; 3] {
    let l = (c[0] as f64 * 299.0 + c[1] as f64 * 587.0 + c[2] as f64 * 114.0) / 1000.0;
    let k = if l > 150.0 { 0.55 } else { 0.85 };
    c.map(|x| (x as f64 * k).round() as u8)
}

/// Lembaran urat (`fmVeinAdd`, mode "urat"): tebal + kedalaman, mengikuti dip/dip-direction.
fn lembar_vein(f: &Fitur, col: [u8; 3], origin: [f64; 3], h: &mut HasilLap, g: &GayaFm) -> bool {
    let p = &f.pts;
    if g.vm == "tube" || p.len() < 2 {
        return false;
    }
    let c = kumulatif(p);
    let tt = c[c.len() - 1];
    if tt < 0.05 {
        return false;
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let mut st = (b[0] - a[0]).atan2(b[1] - a[1]).to_degrees();
    if !st.is_finite() || ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt() < 1e-6 {
        st = 0.0;
    }
    let (dd0, dip0) = (f.attr_n("dd"), f.attr_n("dip"));
    let dd = if dd0.is_finite() { dd0.rem_euclid(360.0) } else { (st + 90.0).rem_euclid(360.0) };
    let dip = if dip0.is_finite() { dip0.clamp(1.0, 90.0) } else if g.vdip > 0.0 { g.vdip.clamp(1.0, 90.0) } else { 80.0 };
    let r = std::f64::consts::PI / 180.0;
    let (ddr, dpr) = (dd * r, dip * r);
    let sv = [(ddr - std::f64::consts::FRAC_PI_2).sin(), (ddr - std::f64::consts::FRAC_PI_2).cos(), 0.0];
    let dv = [ddr.sin() * dpr.cos(), ddr.cos() * dpr.cos(), -dpr.sin()];
    let mut nv = [sv[1] * dv[2] - sv[2] * dv[1], sv[2] * dv[0] - sv[0] * dv[2], sv[0] * dv[1] - sv[1] * dv[0]];
    let nl = (nv[0] * nv[0] + nv[1] * nv[1] + nv[2] * nv[2]).sqrt();
    let nl = if nl == 0.0 { 1.0 } else { nl };
    nv = nv.map(|x| x / nl);
    let dalam = f.attr_n("dalam");
    let dep = if dalam.is_finite() && dalam > 0.0 { dalam } else if g.vdep > 0.0 { g.vdep } else { 15.0 };
    let atas = f.attr_n("atas");
    let up = if atas.is_finite() { atas.max(0.0) } else { 0.0 };
    let th = if f.attr_n("tebal") > 0.0 { f.attr_n("tebal") } else if g.vnw > 0.0 { g.vnw } else { 1.0 };
    let amp = if g.vamp.is_finite() { g.vamp.max(0.0) / 100.0 } else { 0.30 };
    let j = f.attr_s("jenis").to_lowercase();
    let ns = ((tt / 0.5).ceil() as usize).clamp(8, 260);
    let nd = (((dep + up) / 1.0).ceil() as usize).clamp(5, 70);
    let seed = f.id as f64 * 1.731;
    let al: Vec<f64> = (0..=ns).map(|i| tt * i as f64 / ns as f64).collect();
    let tr: Vec<[f64; 3]> = al.iter().map(|&d| titik_di(p, &c, d)).collect();
    let hw = |i: usize, v: f64| {
        let s = al[i];
        let u = i as f64 / ns as f64;
        let w = if v >= 0.0 { v / dep } else if up > 0.0 { -v / up } else { 0.0 };
        let n = 0.55 * (s / 4.3 + seed).sin() + 0.3 * (s / 1.7 + v / 3.1 + seed * 1.7).sin() + 0.15 * (v / 2.3 - s / 2.9 + seed * 0.7).sin();
        let ta = 0.3 + 0.7 * (std::f64::consts::PI * u).sin().max(0.0).powf(0.3);
        let td = 0.15 + 0.85 * (1.0 - w.min(1.0).powf(2.2)).max(0.0).sqrt();
        ((th * 0.03).max(th / 2.0 * ta * td * (1.0 + amp * n)), th * amp * 0.9 * (s / 5.7 + v / 4.1 + seed * 2.3).sin())
    };
    let op = if j.contains("zone") || j.contains("stockwork") {
        0.5
    } else if j.contains("breksi") {
        0.85
    } else {
        1.0
    };
    let mut m = MeshCpu::baru(Topologi::Segitiga, op < 1.0);
    let base = rgb(col);
    let qz = rgb([0xff, 0xf4, 0xd6]);
    let (nx, ny) = (ns + 1, nd + 1);
    for side in [1.0, -1.0] {
        for jj in 0..=nd {
            let v = -up + (dep + up) * jj as f64 / nd as f64;
            for i in 0..=ns {
                let (hh, off) = hw(i, v);
                let q = tr[i];
                let k = off + side * hh;
                let pt = [q[0] + dv[0] * v + nv[0] * k, q[1] + dv[1] * v + nv[1] * k, q[2] + dv[2] * v + nv[2] * k];
                let bb = 0.5 + 0.5 * (v * 0.9 + al[i] * 0.7 + seed).sin() * (al[i] * 0.33 - v * 0.55 + seed * 2.0 + side).sin();
                let t = (0.06 + 0.34 * bb * bb * bb) as f32;
                let mut cc = [0, 1, 2].map(|z| base[z] + (qz[z] - base[z]) * t);
                if side < 0.0 {
                    cc = cc.map(|x| x * 0.82);
                }
                m.v.push(Vertex { pos: rel(pt, origin), col: [cc[0], cc[1], cc[2], op as f32] });
            }
        }
    }
    let ix = |s: usize, i: usize, j: usize| (s * nx * ny + j * nx + i) as u32;
    for jj in 0..nd {
        for i in 0..ns {
            let (a, b, c2, d) = (ix(0, i, jj), ix(0, i + 1, jj), ix(0, i + 1, jj + 1), ix(0, i, jj + 1));
            m.i.extend([a, b, c2, a, c2, d]);
            let (a, b, c2, d) = (ix(1, i, jj), ix(1, i + 1, jj), ix(1, i + 1, jj + 1), ix(1, i, jj + 1));
            m.i.extend([a, c2, b, a, d, c2]);
        }
    }
    let mut rim = |e: Vec<(usize, usize)>| {
        for k in 0..e.len() - 1 {
            let ((i0, j0), (i1, j1)) = (e[k], e[k + 1]);
            let (a, b, c2, d) = (ix(0, i0, j0), ix(0, i1, j1), ix(1, i1, j1), ix(1, i0, j0));
            m.i.extend([a, d, c2, a, c2, b]);
        }
    };
    rim((0..=ns).map(|i| (i, 0)).collect());
    rim((0..=nd).map(|j| (ns, j)).collect());
    rim((0..=ns).map(|i| (ns - i, nd)).collect());
    rim((0..=nd).map(|j| (0, nd - j)).collect());
    m.hitung_batas();
    h.mesh.push(m);
    let mut g = MeshCpu::baru(Topologi::Garis, false);
    g.v = tr.iter().map(|q| Vertex { pos: rel(*q, origin), col: [0.133, 0.133, 0.133, 1.0] }).collect();
    g.i = (1..g.v.len() as u32).flat_map(|k| [k - 1, k]).collect();
    g.hitung_batas();
    h.mesh.push(g);
    true
}

/// Satu fitur pemetaan (`fmDraw`). `drape` kosong = tidak ditempel.
pub fn mesh_fitur(pm: &Pemetaan, f: &Fitur, drape: &Drape, origin: [f64; 3], g: &GayaFm) -> HasilLap {
    let mut h = HasilLap::default();
    if f.pts.is_empty() {
        h.info = "tanpa titik".into();
        return h;
    }
    let col = pm.warna(f);
    let geom = f.geom();
    let auk = g.kunci(pm);
    let mut tb = MeshCpu::baru(Topologi::Segitiga, false);
    let r = jari_fitur(f, g) as f32;
    let sisi = 8;
    if geom == "pt" {
        let p = rel(f.pts[0], origin);
        bola(&mut tb, p, if f.k == "grab" { 0.9 } else { 0.7 }, rgba(col, 1.0));
    } else {
        let drp = g.drp && drape.aktif() && (geom == "poly" || f.k == "kon" || f.k == "sl");
        let poly = geom == "poly";
        let pts = if drp {
            drape_garis(&f.pts, poly, drape)
        } else if poly {
            tutup(f.pts.clone())
        } else {
            f.pts.clone()
        };
        let mut seg: Vec<([f64; 3], [f64; 3], [u8; 3])> = Vec::new();
        if f.k == "ch" && !f.iv.is_empty() {
            let c = kumulatif(&f.pts);
            for v in &f.iv {
                let a = titik_di(&f.pts, &c, v.f);
                let b = titik_di(&f.pts, &c, v.t);
                let cc = auk.and_then(|k| v.v.get(k)).and_then(|&x| g.warna(x)).unwrap_or(col);
                seg.push((a, b, cc));
            }
        } else {
            for w in pts.windows(2) {
                seg.push((w[0], w[1], col));
            }
        }
        if poly {
            for hl in f.hol.iter().filter(|x| x.len() >= 3) {
                let hp = if drp { drape_garis(hl, true, drape) } else { tutup(hl.clone()) };
                for w in hp.windows(2) {
                    seg.push((w[0], w[1], col));
                }
            }
        }
        let vein = f.k == "vein" && lembar_vein(f, col, origin, &mut h, g);
        if !vein {
            for (a, b, c) in &seg {
                tabung(&mut tb, rel(*a, origin), rel(*b, origin), r, sisi, rgba(*c, 1.0));
            }
        }
        if f.k == "ch" {
            // manik hitam di batas interval (`fmChB`)
            let c = kumulatif(&f.pts);
            let mut d: Vec<f64> = f.iv.iter().flat_map(|v| [v.f, v.t]).collect();
            d.dedup();
            let titik: Vec<[f64; 3]> = if f.iv.is_empty() { f.pts.clone() } else { d.iter().map(|&x| titik_di(&f.pts, &c, x)).collect() };
            for q in titik {
                bola(&mut tb, rel(q, origin), (r * 1.15).max(0.03), [0.067, 0.067, 0.067, 1.0]);
            }
            // label kadar (fmgrd) dan / atau Sample_ID (fmsid) per interval
            for v in &f.iv {
                let val = auk.and_then(|k| v.v.get(k)).copied().unwrap_or(f64::NAN);
                let hv = g.grd && val.is_finite();
                let sd = g.sid && !v.sid.is_empty();
                if !hv && !sd {
                    continue;
                }
                let vt = if hv { fmt_kadar(val) } else { String::new() };
                let t = if sd { if vt.is_empty() { v.sid.clone() } else { format!("{} · {vt}", v.sid) } } else { vt };
                let mut q = rel(titik_di(&f.pts, &c, (v.f + v.t) / 2.0), origin);
                q[2] += 0.6;
                h.label.push(Label { pos: q, teks: t, warna: if hv { gelapkan(g.warna(val).unwrap_or([0x1f, 0x2d, 0x6b])) } else { [0x1f, 0x2d, 0x6b] } });
            }
        }
        if poly && f.pts.len() >= 3 {
            let mut isi = MeshCpu::baru(Topologi::Segitiga, true);
            isi.bias = true;
            isi.datar = true;
            let ca = rgba(col, pm.opasitas_poligon(f));
            let ring2 = |r: &Vec<[f64; 3]>| r.iter().map(|p| [p[0], p[1]]).collect::<Vec<[f64; 2]>>();
            let luar = ring2(&f.pts);
            let lubang: Vec<Vec<[f64; 2]>> = f.hol.iter().filter(|x| x.len() > 2).map(ring2).collect();
            let di_dalam = |x: f64, y: f64| dalam_poligon(&luar, x, y) && !lubang.iter().any(|l| dalam_poligon(l, x, y));
            if drp {
                // segitiga TIN yang pusatnya di dalam poligon (versi HTML memotong tepi persis)
                let (mut x0, mut y0, mut x1, mut y1) = (1e18f64, 1e18f64, -1e18f64, -1e18f64);
                for p in &luar {
                    x0 = x0.min(p[0]);
                    x1 = x1.max(p[0]);
                    y0 = y0.min(p[1]);
                    y1 = y1.max(p[1]);
                }
                let md = drape.topo.iter().chain(drape.pit.iter()).find(|m| f.pts.iter().any(|p| !m.z(p[0], p[1]).is_nan()));
                if let Some(md) = md {
                    let t = &md.tin;
                    for s in md.kandidat(x0, y0, x1, y1) {
                        let v = [t.t[s] as usize, t.t[s + 1] as usize, t.t[s + 2] as usize];
                        let cx = (t.x[v[0]] + t.x[v[1]] + t.x[v[2]]) / 3.0;
                        let cy = (t.y[v[0]] + t.y[v[1]] + t.y[v[2]]) / 3.0;
                        if !di_dalam(cx, cy) {
                            continue;
                        }
                        for k in v {
                            isi.i.push(isi.v.len() as u32);
                            isi.v.push(Vertex { pos: rel([t.x[k], t.y[k], t.z[k] + 0.05], origin), col: ca });
                        }
                    }
                }
            } else {
                let semua: Vec<[f64; 3]> = f.pts.iter().chain(f.hol.iter().filter(|x| x.len() > 2).flatten()).copied().collect();
                isi.v = semua.iter().map(|p| Vertex { pos: rel(*p, origin), col: ca }).collect();
                isi.i = earcut2(&luar, &lubang).into_iter().map(|x| x as u32).collect();
            }
            isi.hitung_batas();
            if !isi.kosong() {
                h.mesh.push(isi);
            }
        }
    }
    tb.hitung_batas();
    if !tb.kosong() {
        h.mesh.push(tb);
    }
    // label nama (fmlab)
    if g.lab {
        let mut q = rel(f.pts[0], origin);
        q[0] += 0.5;
        q[2] += 1.2;
        let mut t = f.nm.clone();
        if f.k == "grab" {
            if let Some(v) = auk.map(|k| f.attr_v(k)).filter(|v| v.is_finite()) {
                t = format!("{t} {}", crate::komposit::to_fixed_s(v, 2));
            }
        }
        h.label.push(Label { pos: q, teks: t, warna: col });
    }
    let panjang = kumulatif(&f.pts).last().copied().unwrap_or(0.0);
    h.info = format!("{} · {} titik{}{}", fmk(&f.k).0, f.pts.len(), if geom == "pt" { String::new() } else { format!(" · {:.1} m", panjang) }, if !f.iv.is_empty() { format!(" · {} interval", f.iv.len()) } else { String::new() });
    h
}

/// Titik pick-up satu berkas (`fmpDraw`): warna per kode, label z/kode/id.
pub fn mesh_titik(bt: &BerkasTitik, kode: &[String], origin: [f64; 3]) -> HasilLap {
    let mut h = HasilLap::default();
    let mut tt = MeshCpu::baru(Topologi::Titik, false);
    tt.ukuran_titik = 7.0;
    tt.gaya_titik = 0.0;
    let warna = |c: &str| hex_rgb(FMPAL[kode.iter().position(|k| k == c).unwrap_or(0) % FMPAL.len()]).unwrap_or([0, 0, 0]);
    let mut g = MeshCpu::baru(Topologi::Garis, false);
    let mut per_kode: Vec<(&str, Vec<usize>)> = Vec::new();
    for (i, p) in bt.p.iter().enumerate() {
        match per_kode.iter_mut().find(|x| x.0 == p.2) {
            Some(e) => e.1.push(i),
            None => per_kode.push((&p.2, vec![i])),
        }
    }
    for (kd, ix) in &per_kode {
        let c = rgba(warna(kd), 1.0);
        let b = g.v.len() as u32;
        for &i in ix {
            let v = Vertex { pos: rel(bt.p[i].1, origin), col: c };
            tt.v.push(v);
            if bt.garis {
                g.v.push(v);
            }
        }
        if bt.garis {
            for k in 1..ix.len() as u32 {
                g.i.extend([b + k - 1, b + k]);
            }
        }
        if bt.lab != "none" && ix.len() <= 2500 {
            for &i in ix {
                let p = &bt.p[i];
                let t = match bt.lab.as_str() {
                    "code" => p.2.clone(),
                    "z" => format!("{:.1}", p.1[2]),
                    _ => p.0.clone(),
                };
                if !t.is_empty() {
                    let mut q = rel(p.1, origin);
                    q[0] += 0.3;
                    q[2] += 0.3;
                    h.label.push(Label { pos: q, teks: t, warna: [0x33, 0x33, 0x33] });
                }
            }
        }
    }
    tt.hitung_batas();
    h.mesh.push(tt);
    if !g.kosong() {
        g.hitung_batas();
        h.mesh.push(g);
    }
    h.info = format!("{} titik · {} kode", bt.p.len(), per_kode.len());
    h
}

// ------------------------------------------------------------------ GIS
/// Satu tabel GIS (`bangun`): titik, garis (RL dari topografi tiap ±5 m), isian poligon.
pub fn mesh_gis(t: &TabelGis, drape: &Drape, origin: [f64; 3], pudar: bool) -> HasilLap {
    let mut h = HasilLap::default();
    let op = if pudar { 0.62 } else { 1.0 };
    let z_of = |e: f64, n: f64, i: Option<usize>| -> f64 {
        if let Some(z) = i.and_then(|i| t.z_kolom(i)) {
            return z;
        }
        let z = drape.z_topo(e, n);
        if z.is_finite() { z + 0.5 } else { t.z0 }
    };
    let mut pt = MeshCpu::baru(Topologi::Titik, true);
    pt.ukuran_titik = t.sz;
    pt.gaya_titik = 1.0;
    let mut ln = MeshCpu::baru(Topologi::Garis, false);
    let mut isi = MeshCpu::baru(Topologi::Segitiga, true);
    isi.bias = true;
    isi.datar = true;
    let (mut n_pt, mut n_ln, mut n_pg) = (0, 0, 0);
    for (i, g) in t.geom.iter().enumerate() {
        let Some(g) = g else { continue };
        if g.c.is_empty() || g.c[0].is_empty() {
            continue;
        }
        let c = t.warna(i);
        let anc: [f64; 2];
        match g.t.as_str() {
            "tx" => {
                if let (true, Some((s, w))) = (t.tk, &g.tx) {
                    let q = g.c[0][0];
                    h.label.push(Label { pos: rel([q[0], q[1], z_of(q[0], q[1], Some(i))], origin), teks: s.clone(), warna: *w });
                }
                continue;
            }
            "pt" => {
                n_pt += 1;
                for r in &g.c {
                    if let Some(q) = r.first() {
                        pt.v.push(Vertex { pos: rel([q[0], q[1], z_of(q[0], q[1], Some(i))], origin), col: rgba(c, op) });
                    }
                }
                anc = g.c[0][0];
            }
            _ => {
                if g.t == "pg" {
                    n_pg += 1;
                    let r0 = &g.c[0];
                    anc = [r0.iter().map(|q| q[0]).sum::<f64>() / r0.len() as f64, r0.iter().map(|q| q[1]).sum::<f64>() / r0.len() as f64];
                } else {
                    n_ln += 1;
                    anc = g.c[0][g.c[0].len() / 2];
                }
                for r in &g.c {
                    let mut p: Vec<[f64; 3]> = Vec::new();
                    for (k, a) in r.iter().enumerate() {
                        if k > 0 {
                            let p0 = r[k - 1];
                            let d = ((a[0] - p0[0]).powi(2) + (a[1] - p0[1]).powi(2)).sqrt();
                            let n = ((d / 5.0).floor() as usize).min(200);
                            for s in 1..n {
                                let tt = s as f64 / n as f64;
                                let (e, nn) = (p0[0] + (a[0] - p0[0]) * tt, p0[1] + (a[1] - p0[1]) * tt);
                                p.push([e, nn, z_of(e, nn, None)]);
                            }
                        }
                        p.push([a[0], a[1], z_of(a[0], a[1], None)]);
                    }
                    let b = ln.v.len() as u32;
                    ln.v.extend(p.iter().map(|q| Vertex { pos: rel(*q, origin), col: rgba(c, op) }));
                    for k in 1..p.len() as u32 {
                        ln.i.extend([b + k - 1, b + k]);
                    }
                }
                if g.t == "pg" && t.isi {
                    let dep: Vec<usize> = g.c.iter().enumerate().map(|(k, r)| g.c.iter().enumerate().filter(|(j, o)| *j != k && !r.is_empty() && dalam_poligon(o, r[0][0], r[0][1])).count()).collect();
                    for (k, r) in g.c.iter().enumerate() {
                        if dep[k] % 2 == 1 || r.len() < 3 {
                            continue;
                        }
                        let holes: Vec<Vec<[f64; 2]>> = g.c.iter().enumerate().filter(|(j, o)| dep[*j] == dep[k] + 1 && o.len() > 2 && dalam_poligon(r, o[0][0], o[0][1])).map(|(_, o)| o.clone()).collect();
                        let semua: Vec<[f64; 2]> = r.iter().chain(holes.iter().flatten()).copied().collect();
                        let b = isi.v.len() as u32;
                        isi.v.extend(semua.iter().map(|q| Vertex { pos: rel([q[0], q[1], z_of(q[0], q[1], None) + 0.3], origin), col: rgba(c, if pudar { 0.22 } else { 0.35 }) }));
                        isi.i.extend(earcut2(r, &holes).into_iter().map(|x| b + x as u32));
                    }
                }
            }
        }
        if !t.lk.is_empty() {
            if let Some(v) = t.nilai(i, &t.lk) {
                let s = crate::lapangan::teks_nilai(v);
                if !s.trim().is_empty() {
                    let z = if g.t == "pt" { z_of(anc[0], anc[1], Some(i)) } else { z_of(anc[0], anc[1], None) };
                    h.label.push(Label { pos: rel([anc[0], anc[1], z], origin), teks: s, warna: [0x11, 0x11, 0x11] });
                }
            }
        }
    }
    for mut m in [pt, ln, isi] {
        if !m.kosong() {
            m.hitung_batas();
            h.mesh.push(m);
        }
    }
    let mut bag = Vec::new();
    for (n, s) in [(n_pt, "titik"), (n_ln, "garis"), (n_pg, "poligon")] {
        if n > 0 {
            bag.push(format!("{} {s}", crate::fmt_ribu(n)));
        }
    }
    h.info = if bag.is_empty() { "tanpa geometri".into() } else { bag.join(" · ") };
    h
}

// ------------------------------------------------------------------ titik struktur (stpDraw)

/// silinder bertutup (CylinderGeometry): pusat c, sumbu satuan ax, jari-jari r, tinggi h
fn silinder(m: &mut MeshCpu, c: glam::Vec3, ax: glam::Vec3, r: f32, h: f32, sisi: u32, col: [f32; 4]) {
    let (a, b) = (c - ax * h / 2.0, c + ax * h / 2.0);
    tabung(m, a.into(), b.into(), r, sisi, col);
    kerucut_tutup(m, a, ax, r, sisi, col, 0.0);
    kerucut_tutup(m, b, ax, r, sisi, col, 0.0);
}

/// kipas dari cincin (pusat c, normal ax, jari-jari r) ke puncak c + ax·tinggi (tinggi 0 = tutup datar)
fn kerucut_tutup(m: &mut MeshCpu, c: glam::Vec3, ax: glam::Vec3, r: f32, sisi: u32, col: [f32; 4], tinggi: f32) {
    let ref_ = if ax.z.abs() < 0.9 { glam::Vec3::Z } else { glam::Vec3::X };
    let u = ax.cross(ref_).normalize();
    let v = ax.cross(u);
    let b0 = m.v.len() as u32;
    m.v.push(Vertex { pos: (c + ax * tinggi).into(), col });
    for k in 0..sisi {
        let t = k as f32 / sisi as f32 * std::f32::consts::TAU;
        m.v.push(Vertex { pos: (c + (u * t.cos() + v * t.sin()) * r).into(), col });
    }
    for k in 0..sisi {
        m.i.extend([b0, b0 + 1 + k, b0 + 1 + (k + 1) % sisi]);
    }
}

/// ConeGeometry: pusat c (tengah tinggi), sumbu ax ke puncak
fn kerucut(m: &mut MeshCpu, c: glam::Vec3, ax: glam::Vec3, r: f32, h: f32, sisi: u32, col: [f32; 4]) {
    let dasar = c - ax * h / 2.0;
    kerucut_tutup(m, dasar, ax, r, sisi, col, h);
    kerucut_tutup(m, dasar, ax, r, sisi, col, 0.0);
}

/// simbol peta (`stpGlyph`) direbahkan mendatar di 3D: pusat c, skala s (meter per piksel kanvas)
fn simbol_datar(m: &mut MeshCpu, label: &mut Vec<Label>, prim: &[crate::struktur::Prim], c: glam::Vec3, s: f32, col: [f32; 4], warna: [u8; 3]) {
    use crate::struktur::Prim;
    let w = |p: [f64; 2]| glam::Vec3::new(c.x + p[0] as f32 * s, c.y - p[1] as f32 * s, c.z);
    let mut tri = |a: glam::Vec3, b: glam::Vec3, d: glam::Vec3| {
        let b0 = m.v.len() as u32;
        for x in [a, b, d] {
            m.v.push(Vertex { pos: x.into(), col });
        }
        m.i.extend([b0, b0 + 1, b0 + 2]);
    };
    let garis = |a: [f64; 2], b: [f64; 2], lebar: f64, tri: &mut dyn FnMut(glam::Vec3, glam::Vec3, glam::Vec3)| {
        let (pa, pb) = (w(a), w(b));
        let d = pb - pa;
        if d.length_squared() < 1e-12 {
            return;
        }
        // ujung bulat (lineCap round) didekati dengan memperpanjang setengah lebar
        let dn = d.normalize();
        let h = lebar as f32 * s / 2.0;
        let n = glam::Vec3::new(-dn.y, dn.x, 0.0) * h;
        let (pa, pb) = (pa - dn * h, pb + dn * h);
        tri(pa - n, pa + n, pb + n);
        tri(pa - n, pb + n, pb - n);
    };
    for p in prim {
        match p {
            Prim::Garis(a, b, lb, putus) => {
                if *putus {
                    let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                    let (on, off) = (3.0, 2.4);
                    let mut t = 0.0;
                    while t < l {
                        let t1 = (t + on).min(l);
                        let q = |x: f64| [a[0] + (b[0] - a[0]) * x / l, a[1] + (b[1] - a[1]) * x / l];
                        garis(q(t), q(t1), *lb, &mut tri);
                        t += on + off;
                    }
                } else {
                    garis(*a, *b, *lb, &mut tri);
                }
            }
            Prim::Isi(q) => {
                for k in 1..q.len().saturating_sub(1) {
                    tri(w(q[0]), w(q[k]), w(q[k + 1]));
                }
            }
            Prim::Tepi(q, lb) => {
                for k in 0..q.len() {
                    garis(q[k], q[(k + 1) % q.len()], *lb, &mut tri);
                }
            }
            Prim::Lingkar(o, r, lb) => {
                for k in 0..24 {
                    garis(lingkar_titik(*o, *r, k), lingkar_titik(*o, *r, k + 1), *lb, &mut tri);
                }
            }
            Prim::Bulat(o, r) => {
                for k in 0..24 {
                    tri(w(*o), w(lingkar_titik(*o, *r, k)), w(lingkar_titik(*o, *r, k + 1)));
                }
            }
            Prim::Teks(q, t) => {
                let x = w(*q);
                label.push(Label { pos: x.into(), teks: t.clone(), warna });
            }
        }
    }
}

fn lingkar_titik(o: [f64; 2], r: f64, k: usize) -> [f64; 2] {
    let t = k as f64 / 24.0 * std::f64::consts::TAU;
    [o[0] + r * t.cos(), o[1] + r * t.sin()]
}

/// Titik struktur di 3D (`stpDraw`): cakram / bidang 3D / panah lineasi, tick strike & dip, simbol peta, label.
pub fn mesh_stp(list: &[crate::struktur::Stp], g: &crate::struktur::GayaStp, origin: [f64; 3]) -> HasilLap {
    use glam::Vec3;
    let mut h = HasilLap::default();
    let r = g.sz.max(0.2) as f32;
    let mut padat = MeshCpu::baru(Topologi::Segitiga, false);
    let mut tembus = MeshCpu::baru(Topologi::Segitiga, true);
    let mut sim = MeshCpu::baru(Topologi::Segitiga, false);
    sim.datar = true;
    sim.bias = true;
    let mut tepi = MeshCpu::baru(Topologi::Garis, false);
    let hitam = [0x11 as f32 / 255.0, 0x11 as f32 / 255.0, 0x11 as f32 / 255.0, 1.0];
    let mut n_tampil = 0;
    for p in list {
        if !p.on || !g.kat_on(&p.kat) || !p.z.is_finite() || !p.e.is_finite() || !p.n.is_finite() {
            continue;
        }
        n_tampil += 1;
        let warna = hex_rgb(&p.warna()).unwrap_or([0xd3, 0x2f, 0x2f]);
        let col = rgba(warna, 1.0);
        let c = Vec3::from(rel([p.e, p.n, p.z], origin));
        let (t, dp) = (p.dd.to_radians() as f32, p.dip.to_radians() as f32);
        let sm = g.mode.as_str();
        let pl = sm == "pl" || sm == "plsym";
        if matches!(sm, "both" | "sym" | "plsym") {
            let prim = crate::struktur::glyph(&p.jenis, &p.kat, p.dip, p.dd, !g.lab);
            let naik = if sm == "both" || sm == "plsym" { r * 0.9 } else { (r * 0.04).max(0.05) };
            simbol_datar(&mut sim, &mut h.label, &prim, c + Vec3::Z * naik, 5.2 * r * 3.0 / 256.0, col, warna);
        }
        if sm != "sym" {
            let d = Vec3::new(t.sin() * dp.cos(), t.cos() * dp.cos(), -dp.sin());
            if p.lin() {
                let v = d.normalize();
                silinder(&mut padat, c - v * 0.2 * r, v, r * 0.08, r * 1.6, 8, col);
                kerucut(&mut padat, c + v * 0.9 * r, v, r * 0.25, r * 0.6, 12, col);
            } else {
                let s = (p.dd - 90.0).to_radians() as f32;
                let u = Vec3::new(s.sin(), s.cos(), 0.0);
                let n = u.cross(d).normalize();
                if pl {
                    let (lp, hp) = (g.pl.max(0.5) as f32, g.ph.max(0.5) as f32);
                    let op = g.op.clamp(0.1, 1.0) as f32;
                    let th = if p.kat == "vein" && p.tebal.is_some_and(|x| x > 0.0) { p.tebal.unwrap() as f32 } else { (r * 0.02).max(0.04) };
                    let up = -d;
                    let zz = u.cross(up).normalize();
                    let off = match g.pm.as_str() {
                        "d" => -hp / 2.0,
                        "u" => hp / 2.0,
                        _ => 0.0,
                    };
                    let pc = c + up * off;
                    let sudut: Vec<Vec3> = (0..8).map(|k| pc + u * lp / 2.0 * if k & 1 == 0 { -1.0 } else { 1.0 } + up * hp / 2.0 * if k & 2 == 0 { -1.0 } else { 1.0 } + zz * th / 2.0 * if k & 4 == 0 { -1.0 } else { 1.0 }).collect();
                    let m = if op < 1.0 { &mut tembus } else { &mut padat };
                    let b0 = m.v.len() as u32;
                    let cc = [col[0], col[1], col[2], op];
                    m.v.extend(sudut.iter().map(|q| Vertex { pos: (*q).into(), col: cc }));
                    for f in [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]] {
                        m.i.extend([b0 + f[0], b0 + f[1], b0 + f[2], b0 + f[0], b0 + f[2], b0 + f[3]]);
                    }
                    let ce = [col[0] * 0.6, col[1] * 0.6, col[2] * 0.6, 1.0];
                    let e0 = tepi.v.len() as u32;
                    tepi.v.extend(sudut.iter().map(|q| Vertex { pos: (*q).into(), col: ce }));
                    for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
                        tepi.i.extend([e0 + a, e0 + b]);
                    }
                } else {
                    silinder(&mut tembus, c, n, r, r * 0.06, 28, [col[0], col[1], col[2], 0.85]);
                }
                silinder(&mut padat, c, u, r * 0.05, r * 2.2, 6, hitam);
                silinder(&mut padat, c + d * 0.4 * r, d, r * 0.06, r * 0.8, 6, hitam);
            }
        }
        if g.lab {
            h.label.push(Label { pos: (c + Vec3::new(r, 0.0, r)).into(), teks: format!("{} {}", p.nm, p.fmt()), warna });
        }
    }
    for mut m in [padat, tembus, sim, tepi] {
        if !m.kosong() {
            m.hitung_batas();
            h.mesh.push(m);
        }
    }
    let ng = list.iter().filter(|p| p.kat == "geologi").count();
    h.info = format!("{} titik struktur ({} geologi, {} vein) · {} tampil", list.len(), ng, list.len() - ng, n_tampil);
    h
}
